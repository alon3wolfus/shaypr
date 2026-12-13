use super::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{
    cairo,
    glib::{self, clone},
};
use rnote_engine::document::{
    DocumentConfig, Layout,
    background::PatternStyle,
    format::{MeasureUnit, Orientation, PredefinedFormat},
};

impl RnAppWindow {
    pub(crate) fn choose_notebook_layout(&self) {
        if self.app().app_settings().is_some_and(|settings| !settings.boolean("toolbar-setup-complete")) {
            return;
        }

        self.notebook_layout_dialog().present(Some(self));
    }

    pub(super) fn notebook_layout_dialog(&self) -> adw::Dialog {
        let dialog = adw::Dialog::builder()
            .title(gettext("New Notebook"))
            .content_width(620)
            .build();
        let header = adw::HeaderBar::new();
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&header);

        let content = gtk4::Box::new(gtk4::Orientation::Vertical, 14);
        content.set_margin_top(16);
        content.set_margin_bottom(16);
        content.set_margin_start(16);
        content.set_margin_end(16);
        // Let the radio buttons receive keyboard focus directly. FlowBox
        // children otherwise take the arrow keys without selecting a layout.
        let choices = gtk4::Grid::builder()
            .column_homogeneous(true)
            .row_homogeneous(true)
            .row_spacing(14)
            .column_spacing(14)
            .build();
        let mut buttons = Vec::new();
        for (layout, title, description) in [
            (
                Layout::FixedSize,
                gettext("A4 pages"),
                gettext("Add separate portrait pages. A good fit for printing or a paginated PDF."),
            ),
            (
                Layout::ContinuousVertical,
                gettext("Vertical scroll"),
                gettext("Write down one long sheet that grows as you go."),
            ),
            (
                Layout::SemiInfinite,
                gettext("Semi-infinite"),
                gettext("Start at the top left and expand right or down for diagrams and notes."),
            ),
            (
                Layout::Infinite,
                gettext("Infinite canvas"),
                gettext("Pan and write in any direction for freeform sketches and maps."),
            ),
        ] {
            let card = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
            card.set_hexpand(true);
            let illustration = gtk4::DrawingArea::builder().content_height(64).build();
            illustration.set_draw_func(move |area, context, width, height| {
                let color = area.color();
                context.set_source_rgba(
                    color.red().into(),
                    color.green().into(),
                    color.blue().into(),
                    color.alpha().into(),
                );
                context.translate(f64::from(width) * 0.5 - 46.0, f64::from(height) * 0.5 - 32.0);
                draw_layout(context, layout);
            });
            card.append(&illustration);
            let title_label = gtk4::Label::new(Some(&title));
            title_label.set_xalign(0.0);
            title_label.set_wrap(true);
            title_label.add_css_class("heading");
            card.append(&title_label);
            let detail = gtk4::Label::new(Some(&description));
            detail.set_xalign(0.0);
            detail.set_wrap(true);
            detail.set_wrap_mode(gtk4::pango::WrapMode::WordChar);
            detail.set_max_width_chars(26);
            card.append(&detail);

            let button = gtk4::CheckButton::builder().child(&card).build();
            button.add_css_class("notebook-layout-choice");
            button.update_property(&[
                gtk4::accessible::Property::Label(&title),
                gtk4::accessible::Property::Description(&description),
            ]);
            if let Some((_, first)) = buttons.first() {
                button.set_group(Some(first));
            } else {
                button.set_active(true);
            }
            let index = buttons.len() as i32;
            choices.attach(&button, index % 2, index / 2, 1, 1);
            buttons.push((layout, button));
        }
        let templates = super::templates::TemplatePicker::append(self, &content, &choices);

        let buttons_row = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
        buttons_row.set_halign(gtk4::Align::End);
        buttons_row.set_margin_top(8);
        buttons_row.set_margin_bottom(12);
        buttons_row.set_margin_end(16);
        let cancel = gtk4::Button::with_label(&gettext("Cancel"));
        cancel.connect_clicked(clone!(#[weak] dialog, move |_| {
            dialog.close();
        }));
        buttons_row.append(&cancel);
        let create = gtk4::Button::with_label(&gettext("Create Notebook"));
        create.add_css_class("suggested-action");
        dialog.set_focus(Some(&buttons[0].1));
        let keys = gtk4::EventControllerKey::new();
        keys.set_propagation_phase(gtk4::PropagationPhase::Capture);
        keys.connect_key_pressed(clone!(
            #[weak]
            create,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, key, _, _| {
                if matches!(key, gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter) {
                    create.emit_clicked();
                    glib::Propagation::Stop
                } else {
                    glib::Propagation::Proceed
                }
            }
        ));
        choices.add_controller(keys);
        create.connect_clicked(clone!(
            #[weak(rename_to = window)] self,
            #[weak] dialog,
            move |_| {
                if let Some((layout, _)) = buttons.iter().find(|(_, button)| button.is_active()) {
                    window.create_notebook(*layout, templates.selection());
                    dialog.close();
                }
            }
        ));
        buttons_row.append(&create);
        toolbar.add_bottom_bar(&buttons_row);
        let scroller = gtk4::ScrolledWindow::builder()
            .hscrollbar_policy(gtk4::PolicyType::Never)
            .propagate_natural_height(true)
            .child(&content)
            .build();
        toolbar.set_content(Some(&scroller));
        dialog.set_child(Some(&toolbar));
        dialog.set_default_widget(Some(&create));
        dialog
    }

    fn create_notebook(&self, layout: Layout, template: Option<DocumentConfig>) {
        self.overview().set_open(false);
        if let Some(action) = self.lookup_action("show-editor") {
            action.activate(None);
        }
        let canvas = self
            .active_tab_canvas()
            .filter(|canvas| canvas.empty() && !canvas.unsaved_changes() && canvas.output_file().is_none())
            .unwrap_or_else(|| {
                let wrapper = self.new_canvas_wrapper();
                self.append_wrapper_new_tab(&wrapper);
                wrapper.canvas()
            });

        let mut engine = canvas.engine_mut();
        engine.document.config.layout = layout;
        if let Some(template) = template {
            engine.document.config = template;
        } else if layout == Layout::FixedSize {
            let config = &mut engine.document.config;
            let a4 = PredefinedFormat::A4.size_mm(Orientation::Portrait).expect("A4 has a standard size");
            let to_pixels = |mm| {
                MeasureUnit::convert_measurement(
                    mm,
                    MeasureUnit::Mm,
                    config.format.dpi(),
                    MeasureUnit::Px,
                    config.format.dpi(),
                )
            };
            let (width, height) = (to_pixels(a4.x), to_pixels(a4.y));
            config.format.set_width(width);
            config.format.set_height(height);
            config.format.show_borders = true;
            config.background.pattern = PatternStyle::None;
        }
        let mut flags = engine.doc_resize_to_fit_content() | engine.background_rendering_regenerate();
        flags.store_modified = true;
        flags.refresh_ui = true;
        flags.redraw = true;
        drop(engine);
        self.handle_widget_flags(flags, &canvas);
        self.refresh_page_rail();
    }
}

fn draw_layout(context: &cairo::Context, layout: Layout) {
    context.set_line_width(1.5);
    match layout {
        Layout::FixedSize => {
            for x in [13.0, 37.0, 61.0] {
                context.rectangle(x, 19.0, 19.0, 27.0);
                context.move_to(x + 4.0, 27.0);
                context.rel_line_to(11.0, 0.0);
                context.move_to(x + 4.0, 32.0);
                context.rel_line_to(9.0, 0.0);
            }
        }
        Layout::ContinuousVertical => {
            context.rectangle(32.0, 3.0, 28.0, 45.0);
            for y in [12.0, 20.0, 28.0, 36.0] {
                context.move_to(37.0, y);
                context.rel_line_to(18.0, 0.0);
            }
            draw_arrow(context, 46.0, 48.0, 0.0, 13.0);
        }
        Layout::SemiInfinite => {
            context.rectangle(25.0, 9.0, 34.0, 31.0);
            context.move_to(28.0, 13.0);
            context.rel_line_to(7.0, 0.0);
            context.move_to(28.0, 13.0);
            context.rel_line_to(0.0, 7.0);
            draw_arrow(context, 59.0, 25.0, 18.0, 0.0);
            draw_arrow(context, 42.0, 40.0, 0.0, 17.0);
        }
        Layout::Infinite => {
            context.rectangle(32.0, 20.0, 28.0, 24.0);
            draw_arrow(context, 32.0, 32.0, -16.0, 0.0);
            draw_arrow(context, 60.0, 32.0, 16.0, 0.0);
            draw_arrow(context, 46.0, 20.0, 0.0, -16.0);
            draw_arrow(context, 46.0, 44.0, 0.0, 16.0);
        }
    }
    let _ = context.stroke();
}

fn draw_arrow(context: &cairo::Context, x: f64, y: f64, dx: f64, dy: f64) {
    let length = dx.hypot(dy);
    let (ux, uy) = (dx / length, dy / length);
    let (end_x, end_y) = (x + dx, y + dy);
    context.move_to(x, y);
    context.line_to(end_x, end_y);
    context.rel_line_to(-4.0 * ux + 3.0 * uy, -4.0 * uy - 3.0 * ux);
    context.move_to(end_x, end_y);
    context.rel_line_to(-4.0 * ux - 3.0 * uy, -4.0 * uy + 3.0 * ux);
}
