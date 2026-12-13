use super::RnAppWindow;
use crate::RnCanvas;
use adw::{prelude::*, subclass::prelude::ObjectSubclassIsExt};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gettextrs::gettext;
use gtk4::{gio, glib, glib::clone};
use rnote_compose::SplitOrder;
use rnote_engine::engine::pages::PageEdit;

#[derive(Debug, Default)]
pub(super) struct PageList {
    rows: gtk4::ListBox,
    positions: Vec<na::Vector2<f64>>,
    // The list can also contain attachment rows, so page numbers aren't row indices.
    pages: Vec<adw::ActionRow>,
}

impl PageList {
    fn positions(canvas: &RnCanvas) -> Vec<na::Vector2<f64>> {
        let engine = canvas.engine_ref();
        let doc = &engine.document;
        let size = doc.config.format.size();
        if let Some(count) = doc.fixed_page_count() {
            (0..count.min(10_000))
                .map(|index| na::vector![doc.x, doc.y + index as f64 * size.y])
                .collect()
        } else {
            engine
                .pages_bounds_w_content(SplitOrder::default())
                .iter()
                .map(|bounds| bounds.mins.coords)
                .collect()
        }
    }

    fn follow_view(&self, canvas: &RnCanvas) {
        let engine = canvas.engine_ref();
        let viewport = engine.camera.viewport();
        let center = viewport.center().coords;
        let size = engine.document.config.format.size();
        let nearest = self
            .positions
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.x < viewport.maxs.x
                    && p.y < viewport.maxs.y
                    && p.x + size.x > viewport.mins.x
                    && p.y + size.y > viewport.mins.y
            })
            .min_by(|(_, a), (_, b)| {
                let distance = |p: &na::Vector2<f64>| (p + size * 0.5 - center).norm_squared();
                distance(a).total_cmp(&distance(b))
            });
        drop(engine);
        if let Some((index, _)) = nearest {
            let row = &self.pages[index];
            if !row.is_selected() {
                self.rows.select_row(Some(row));
                if self.rows.is_mapped() {
                    Self::reveal_selection(&self.rows);
                }
            }
        } else {
            self.rows.unselect_all();
        }
    }

    fn reveal_selection(rows: &gtk4::ListBox) {
        if let Some(row) = rows.selected_row()
            && let Some(viewport) = rows.parent().and_downcast::<gtk4::Viewport>()
        {
            viewport.scroll_to(&row, None);
        }
    }
}

impl RnAppWindow {
    pub(super) fn setup_writing_desk(&self) {
        let palette = gio::SimpleAction::new_stateful("show-pen-palette", None, &true.to_variant());
        palette.connect_change_state(clone!(
            #[weak(rename_to = window)] self,
            move |action, state| {
                if let Some(visible) = state.and_then(glib::Variant::get::<bool>) {
                    action.set_state(&visible.to_variant());
                    window.imp().pen_palette_visible.set(visible);
                    window.refresh_toolbar();
                }
            }
        ));
        self.add_action(&palette);

        self.split_view().connect_show_sidebar_notify(clone!(
            #[weak(rename_to = window)] self,
            move |_| window.refresh_page_rail()
        ));
        self.split_view().connect_collapsed_notify(clone!(
            #[weak(rename_to = window)] self,
            move |_| window.refresh_page_rail()
        ));
        self.overlays().tabview().connect_selected_page_notify(clone!(
            #[weak(rename_to = window)] self,
            move |_| window.refresh_page_rail()
        ));

        self.connect_notify_local(Some("focus-mode"), |window, _| {
            window.refresh_page_rail();
        });

        let bar = &self.imp().page_bar;
        bar.append(&icon_button("zoom-out-symbolic", &gettext("Zoom Out"), "win.zoom-out"));
        bar.append(&icon_button("zoom-in-symbolic", &gettext("Zoom In"), "win.zoom-in"));
        bar.append(&icon_button("zoom-fit-width-symbolic", &gettext("Fit Width"), "win.zoom-fit-width"));

        let spacer = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        spacer.set_hexpand(true);
        bar.append(&spacer);

        let pages = gtk4::MenuButton::builder()
            .label(gettext("Pages"))
            .tooltip_text(gettext(
                "Go to a page, manage sheets or save an embedded file",
            ))
            .build();
        pages.set_create_popup_func(clone!(
            #[weak(rename_to = window)] self,
            move |button| {
                window.refresh_page_menu(button);
            }
        ));
        bar.append(&pages);
        bar.append(&icon_button("add-page-symbolic", &gettext("Add Page"), "win.add-page-to-doc"));
        bar.append(&icon_button("focus-mode-symbolic", &gettext("Toggle Focus Mode"), "win.focus-mode"));
    }

    // Coalesce changes while drawing or panning. Keep the existing widgets and
    // scroll position unless an edit actually changed the set of pages.
    pub(super) fn queue_page_list_update(&self, canvas: &RnCanvas, edited: bool) {
        let imp = self.imp();
        if !imp.page_rail.is_visible() || self.active_tab_canvas().as_ref() != Some(canvas) {
            return;
        }
        if edited {
            imp.page_list_dirty.set(true);
        }
        if imp.page_list_update_pending.replace(true) {
            return;
        }
        glib::timeout_add_local_once(
            std::time::Duration::from_millis(160),
            clone!(
                #[weak(rename_to = window)]
                self,
                move || {
                    let imp = window.imp();
                    imp.page_list_update_pending.set(false);
                    let dirty = imp.page_list_dirty.replace(false);
                    let Some(canvas) = window.active_tab_canvas() else {
                        return;
                    };
                    let current = imp.page_list.borrow();
                    let Some(list) = current.as_ref() else { return };
                    if dirty && list.positions != PageList::positions(&canvas) {
                        drop(current);
                        window.refresh_page_rail();
                    } else {
                        list.follow_view(&canvas);
                    }
                }
            ),
        );
    }

    pub(crate) fn refresh_page_rail(&self) {
        let fixed_count = self
            .active_tab_canvas()
            .and_then(|canvas| canvas.engine_ref().document.fixed_page_count());
        for (name, enabled) in [
            (
                "remove-page-from-doc",
                fixed_count.is_some_and(|count| count > 1),
            ),
            ("resize-to-fit-content", fixed_count.is_some()),
        ] {
            if let Some(action) = self.lookup_action(name).and_downcast::<gio::SimpleAction>() {
                action.set_enabled(enabled);
            }
        }

        let rail = &self.imp().page_rail;
        let split = self.split_view();
        let visible = split.shows_sidebar() && !split.is_collapsed() && !self.focus_mode();
        rail.set_visible(visible);
        self.imp().page_list.replace(None);
        self.imp().page_list_dirty.set(false);
        while let Some(child) = rail.first_child() {
            rail.remove(&child);
        }
        if visible {
            let title = gtk4::Label::new(Some(&gettext("Pages")));
            title.add_css_class("heading");
            title.set_xalign(0.0);
            rail.append(&title);
            let list = self.page_list();
            let scroller = gtk4::ScrolledWindow::builder()
                .hscrollbar_policy(gtk4::PolicyType::Never)
                .propagate_natural_height(true)
                .child(&list.rows)
                .build();
            rail.append(&scroller);
            rail.append(&self.add_page_button());
            self.imp().page_list.replace(Some(list));
        }
    }

    fn refresh_page_menu(&self, button: &gtk4::MenuButton) {
        let popover = gtk4::Popover::new();
        let scroller = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .max_content_height(340)
            .propagate_natural_height(true)
            .child(&self.page_list().rows)
            .build();
        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        content.set_width_request(240);
        content.append(&scroller);
        content.append(&self.add_page_button());
        popover.set_child(Some(&content));
        button.set_popover(Some(&popover));
        popover.connect_closed(clone!(#[weak] button, move |popover| {
            if button.popover().as_ref() == Some(popover) {
                button.set_popover(None::<&gtk4::Popover>);
            }
        }));
    }

    fn add_page_button(&self) -> gtk4::Button {
        let button = gtk4::Button::with_label(&gettext("Add Page"));
        button.set_tooltip_text(Some(&gettext("Append a blank page and go to it")));
        button.connect_clicked(clone!(#[weak(rename_to = window)] self, move |button| {
            if let Some(popover) = button.ancestor(gtk4::Popover::static_type()).and_downcast::<gtk4::Popover>() {
                popover.popdown();
            }
            window.add_notebook_page();
        }));
        button
    }

    pub(super) fn add_notebook_page(&self) {
        let Some(canvas) = self.active_tab_canvas() else { return };
        let (origin, flags) = canvas.engine_mut().append_notebook_page();
        canvas.set_unsaved_changes(true);
        canvas.set_empty(false);
        self.handle_widget_flags(flags, &canvas);
        Self::jump_to_page(&canvas, origin);
        self.refresh_page_rail();
    }

    fn jump_to_page(canvas: &RnCanvas, position: na::Vector2<f64>) {
        let mut engine = canvas.engine_mut();
        let zoom = engine.camera.total_zoom();
        let page = engine.document.config.format.size() * zoom;
        let spare = (engine.camera.size() - page).map(|d| d.max(0.0));
        let flags = engine.camera_set_offset_expand(position * zoom - spare * 0.5);
        drop(engine);
        canvas.emit_handle_widget_flags(flags);
    }

    fn show_page_options(
        &self,
        button: &gtk4::MenuButton,
        canvas: &RnCanvas,
        index: usize,
        count: usize,
    ) {
        let popover = gtk4::Popover::new();
        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
        let title = gtk4::Label::new(Some(&format!("{} {}", gettext("Page"), index + 1)));
        title.add_css_class("heading");
        title.set_margin_bottom(4);
        content.append(&title);
        let destination = gtk4::SpinButton::with_range(1., count as f64, 1.);
        destination.set_numeric(true);
        destination.set_value((index + 1) as f64);
        destination.set_tooltip_text(Some(&gettext("New page number")));

        let make_button = |label: &str, edit: Option<PageEdit>, enabled: bool| {
            let control = gtk4::Button::with_label(label);
            control.add_css_class("flat");
            control.set_sensitive(enabled);
            control.connect_clicked(clone!(
                #[weak(rename_to = window)]
                self,
                #[weak]
                canvas,
                #[weak]
                button,
                #[strong]
                destination,
                move |_| {
                    let edit = edit.unwrap_or_else(|| {
                        destination.update();
                        PageEdit::MoveTo((destination.value_as_int() - 1) as usize)
                    });
                    button.popdown();
                    if let Some(outer) = button
                        .ancestor(gtk4::Popover::static_type())
                        .and_downcast::<gtk4::Popover>()
                    {
                        outer.popdown();
                    }
                    if window.active_tab_canvas().as_ref() == Some(&canvas)
                        && canvas.engine_ref().document.fixed_page_count() == Some(count)
                    {
                        window.edit_notebook_page(&canvas, index, edit);
                    }
                }
            ));
            control
        };
        content.append(&make_button(
            &gettext("Move Up"),
            Some(PageEdit::MoveTo(index.saturating_sub(1))),
            index > 0,
        ));
        content.append(&make_button(
            &gettext("Move Down"),
            Some(PageEdit::MoveTo(index + 1)),
            index + 1 < count,
        ));
        if count > 2 {
            let row = gtk4::Box::new(gtk4::Orientation::Horizontal, 4);
            destination.set_hexpand(true);
            row.append(&destination);
            row.append(&make_button(&gettext("Move to Page"), None, true));
            content.append(&row);
        }
        content.append(&gtk4::Separator::new(gtk4::Orientation::Horizontal));
        content.append(&make_button(
            &gettext("Duplicate Page"),
            Some(PageEdit::Duplicate),
            true,
        ));
        let delete = make_button(&gettext("Delete Page"), Some(PageEdit::Delete), count > 1);
        delete.add_css_class("error");
        if count == 1 {
            delete.set_tooltip_text(Some(&gettext("A notebook needs at least one page")));
        }
        content.append(&delete);
        popover.set_child(Some(&content));
        button.set_popover(Some(&popover));
    }

    pub(super) fn edit_notebook_page(&self, canvas: &RnCanvas, index: usize, edit: PageEdit) {
        let Some((target, flags)) = canvas.engine_mut().edit_page(index, edit) else {
            return;
        };
        let origin = {
            let engine = canvas.engine_ref();
            let doc = &engine.document;
            na::vector![doc.x, doc.y + target as f64 * doc.config.format.height()]
        };
        self.handle_widget_flags(flags, canvas);
        Self::jump_to_page(canvas, origin);
        if edit == PageEdit::Delete {
            self.overlays()
                .toast_overlay()
                .add_toast(adw::Toast::new(&gettext(
                    "Page deleted. Use Undo to restore it.",
                )));
        }
    }

    fn page_list(&self) -> PageList {
        let mut list = PageList::default();
        let rows = list.rows.clone();
        rows.set_selection_mode(gtk4::SelectionMode::Single);
        rows.add_css_class("navigation-list");
        // At map time GTK may not have allocated the new rows yet.
        rows.add_tick_callback(|rows, _| {
            if rows.height() == 0 {
                return glib::ControlFlow::Continue;
            }
            PageList::reveal_selection(rows);
            glib::ControlFlow::Break
        });
        let Some(canvas) = self.active_tab_canvas() else {
            return list;
        };
        list.positions = PageList::positions(&canvas);
        let engine = canvas.engine_ref();
        let doc = &engine.document;
        let fixed = doc.fixed_page_count();
        let titles = doc.imported_page_titles.clone();
        let attachments = doc.embedded_attachments.clone();
        drop(engine);

        for (index, &position) in list.positions.iter().enumerate() {
            let fallback = format!("{} {}", gettext("Page"), index + 1);
            let full_title = titles
                .get(index)
                .filter(|t| !t.is_empty())
                .map_or(fallback.as_str(), String::as_str);
            let title = full_title
                .split_once(" / ")
                .map_or(full_title, |(_, page)| page);
            let row = adw::ActionRow::builder()
                .title(glib::markup_escape_text(title))
                .title_lines(1)
                .activatable(true)
                .tooltip_text(full_title)
                .build();
            if let Some(count) = fixed {
                let more = gtk4::MenuButton::builder()
                    .icon_name("view-more-symbolic")
                    .valign(gtk4::Align::Center)
                    .tooltip_text(format!(
                        "{} {}",
                        gettext("Page options for page"),
                        index + 1
                    ))
                    .css_classes(["flat"])
                    .build();
                // Construct the controls on demand, including for long imported notebooks.
                more.set_create_popup_func(clone!(
                    #[weak(rename_to = window)]
                    self,
                    #[weak]
                    canvas,
                    move |button| window.show_page_options(button, &canvas, index, count)
                ));
                row.add_suffix(&more);
            } else {
                row.add_suffix(&gtk4::Image::from_icon_name("go-next-symbolic"));
            }
            row.connect_activated(clone!(
                #[weak(rename_to = window)]
                self,
                #[weak]
                canvas,
                #[weak]
                rows,
                move |row| {
                    Self::jump_to_page(&canvas, position);
                    rows.select_row(Some(row));
                    if let Some(popover) = row
                        .ancestor(gtk4::Popover::static_type())
                        .and_downcast::<gtk4::Popover>()
                    {
                        popover.popdown();
                        window.refresh_page_rail();
                    }
                }
            ));
            rows.append(&row);
            list.pages.push(row);
            for attachment in attachments.iter().filter(|attachment| attachment.page == index) {
                let file = adw::ActionRow::builder()
                    .title(glib::markup_escape_text(&attachment.name))
                    .title_lines(1)
                    .subtitle(gettext("Embedded file"))
                    .build();
                let save = gtk4::Button::from_icon_name("document-save-symbolic");
                save.add_css_class("flat");
                save.set_valign(gtk4::Align::Center);
                save.set_tooltip_text(Some(&gettext("Save embedded file")));
                file.add_suffix(&save);
                file.set_activatable_widget(Some(&save));
                let attachment = attachment.clone();
                save.connect_clicked(clone!(
                    #[weak(rename_to = window)] self, #[strong] attachment,
                    move |_| {
                        let attachment = attachment.clone();
                        glib::spawn_future_local(async move {
                            let name = attachment.name.rsplit(['/', '\\']).next().unwrap_or("");
                            let name = if matches!(name, "" | "." | "..") { "attachment" } else { name };
                            let dialog = gtk4::FileDialog::builder().title(gettext("Save Embedded File")).initial_name(name).build();
                            if let Ok(destination) = dialog.save_future(Some(&window)).await {
                                let result = match STANDARD.decode(attachment.data.as_bytes()) {
                                    Ok(data) => destination.replace_contents_future(data, None, false, gio::FileCreateFlags::NONE)
                                        .await.map(|_| ()).map_err(|(_, err)| err.to_string()),
                                    Err(err) => Err(err.to_string()),
                                };
                                if let Err(error) = result {
                                    window.overlays().toast_overlay().add_toast(adw::Toast::new(&error));
                                }
                            }
                        });
                    }
                ));
                rows.append(&file);
            }
        }
        list.follow_view(&canvas);
        list
    }

    pub(super) fn show_settings(&self) {
        let mut settings = self.imp().settings_dialog.borrow_mut();
        let dialog = settings.get_or_insert_with(|| self.build_settings_dialog());
        let panel = self.sidebar().settings_panel();
        panel.refresh_ui(self);
        dialog.present(Some(self));
    }

    fn build_settings_dialog(&self) -> adw::Dialog {
        let panel = self.sidebar().settings_panel();
        let categories = panel.categories();
        let labels = [gettext("General"), gettext("Page Format"), gettext("Document"), gettext("Button Shortcuts")];

        let toolbar = adw::ToolbarView::new();
        toolbar.add_css_class("desk-settings");
        let header = adw::HeaderBar::new();
        header.set_title_widget(Some(&adw::WindowTitle::new(&gettext("Settings"), "")));
        toolbar.add_top_bar(&header);
        let content = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        let rail = gtk4::ListBox::new();
        rail.add_css_class("settings-rail");
        rail.set_width_request(192);
        rail.set_selection_mode(gtk4::SelectionMode::Single);
        for label in labels {
            rail.append(&adw::ActionRow::builder().title(label).build());
        }
        content.append(&rail);
        panel.set_hexpand(true);
        content.append(&panel);
        rail.connect_row_selected(move |_, row| {
            if let Some(row) = row {
                for (index, category) in categories.iter().enumerate() {
                    category.set_visible(index == row.index() as usize);
                }
            }
        });
        rail.select_row(rail.row_at_index(0).as_ref());
        toolbar.set_content(Some(&content));
        adw::Dialog::builder().title(gettext("Settings")).content_width(960).content_height(566)
            .child(&toolbar).build()
    }
}

fn icon_button(icon: &str, tooltip: &str, action: &str) -> gtk4::Button {
    let button = gtk4::Button::from_icon_name(icon);
    button.set_tooltip_text(Some(tooltip));
    button.set_action_name(Some(action));
    button.add_css_class("flat");
    button
}
