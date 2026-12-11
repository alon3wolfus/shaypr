use super::RnAppWindow;
use crate::RnCanvas;
use adw::{prelude::*, subclass::prelude::ObjectSubclassIsExt};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use gettextrs::gettext;
use gtk4::{gio, glib, glib::clone};
use rnote_compose::SplitOrder;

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
            .tooltip_text(gettext("Go to a page or save an embedded file"))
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

    pub(crate) fn refresh_page_rail(&self) {
        let rail = &self.imp().page_rail;
        let split = self.split_view();
        let visible = split.shows_sidebar() && !split.is_collapsed() && !self.focus_mode();
        rail.set_visible(visible);
        if visible {
            let content = gtk4::Box::new(gtk4::Orientation::Vertical, 4);
            let title = gtk4::Label::new(Some(&gettext("Pages")));
            title.add_css_class("heading");
            title.set_xalign(0.0);
            content.append(&title);
            content.append(&self.page_rows());
            content.append(&self.add_page_button());
            rail.set_child(Some(&content));
        }
    }

    fn refresh_page_menu(&self, button: &gtk4::MenuButton) {
        let popover = gtk4::Popover::new();
        let scroller = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .max_content_height(340)
            .propagate_natural_height(true)
            .child(&self.page_rows())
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
        button.set_tooltip_text(Some(&gettext("Add a blank page or learn which layout supports pages")));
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
        let mut engine = canvas.engine_mut();
        if engine.document.fixed_page_count().is_none() {
            drop(engine);
            let dialog = adw::AlertDialog::new(
                Some(&gettext("This layout grows as you write")),
                Some(&gettext("Add Page is available in Fixed Size notebooks. For this notebook, choose Fixed Size under Settings → Document → Document Layout if you want separate pages.")),
            );
            dialog.add_response("close", &gettext("Close"));
            dialog.add_response("settings", &gettext("Settings"));
            dialog.set_close_response("close");
            dialog.connect_response(Some("settings"), clone!(
                #[weak(rename_to = window)] self,
                move |_, _| window.show_settings()
            ));
            dialog.present(Some(self));
            return;
        }
        let new_page_y = engine.document.y + engine.document.height;
        let flags = engine.doc_add_page_fixed_size();
        drop(engine);
        if flags.resize {
            canvas.set_unsaved_changes(true);
            canvas.set_empty(false);
            self.handle_widget_flags(flags, &canvas);
            let x = canvas.engine_ref().camera.viewport().mins.x;
            Self::jump_to_page(&canvas, na::vector![x, new_page_y]);
            self.refresh_page_rail();
        }
    }

    fn jump_to_page(canvas: &RnCanvas, position: na::Vector2<f64>) {
        let mut engine = canvas.engine_mut();
        let zoom = engine.camera.total_zoom();
        let flags = engine.camera_set_offset_expand(position * zoom);
        drop(engine);
        canvas.emit_handle_widget_flags(flags);
    }

    fn page_rows(&self) -> gtk4::ListBox {
        let rows = gtk4::ListBox::new();
        rows.set_selection_mode(gtk4::SelectionMode::Single);
        rows.add_css_class("navigation-list");
        let Some(canvas) = self.active_tab_canvas() else { return rows };
        let engine = canvas.engine_ref();
        let doc = &engine.document;
        let size = doc.config.format.size();
        let positions = if let Some(page_count) = doc.fixed_page_count() {
            (0..page_count.min(10_000))
                .map(|index| na::vector![doc.x, doc.y + index as f64 * size.y])
                .collect::<Vec<_>>()
        } else {
            engine.pages_bounds_w_content(SplitOrder::default())
                .iter().map(|bounds| bounds.mins.coords).collect()
        };
        let center = engine.camera.viewport().center().coords;
        let selected = positions.iter().position(|position| {
            let relative = center - position;
            relative.x >= 0.0 && relative.x < size.x && relative.y >= 0.0 && relative.y < size.y
        });
        let titles = doc.imported_page_titles.clone();
        let attachments = doc.embedded_attachments.clone();
        drop(engine);

        for (index, position) in positions.into_iter().enumerate() {
            let fallback = format!("{} {}", gettext("Page"), index + 1);
            let full_title = titles.get(index).map_or(fallback.as_str(), String::as_str);
            let title = full_title.split_once(" / ").map_or(full_title, |(_, page)| page);
            let row = adw::ActionRow::builder()
                .title(glib::markup_escape_text(title))
                .title_lines(1)
                .tooltip_text(full_title)
                .build();
            let jump = gtk4::Button::from_icon_name("go-next-symbolic");
            jump.add_css_class("flat");
            jump.set_tooltip_text(Some(&gettext("Go to page")));
            jump.set_valign(gtk4::Align::Center);
            row.add_suffix(&jump);
            row.set_activatable_widget(Some(&jump));
            jump.connect_clicked(clone!(
                #[weak] canvas, #[weak] rows, #[weak] row,
                move |button| {
                    Self::jump_to_page(&canvas, position);
                    rows.select_row(Some(&row));
                    if let Some(popover) = button.ancestor(gtk4::Popover::static_type()).and_downcast::<gtk4::Popover>() {
                        popover.popdown();
                    }
                }
            ));
            rows.append(&row);
            if selected == Some(index) {
                rows.select_row(Some(&row));
            }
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
        rows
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
