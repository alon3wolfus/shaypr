use crate::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{Native, gdk, gio, glib, glib::clone, graphene};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Clone, Copy)]
struct Contact {
    point: graphene::Point,
    closest: Option<(f32, f32)>,
}

#[derive(Default)]
struct Sample {
    contacts: HashMap<usize, Contact>,
    tip: Option<usize>,
    placements: Vec<(f32, f32)>,
    ink: Vec<graphene::Point>,
}

impl Sample {
    fn measurements(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        self.placements.iter().copied().chain(
            self.contacts.values().filter_map(|contact| contact.closest),
        )
    }
}

fn palm_measurement(tip: graphene::Point, palm: graphene::Point, right_handed: bool) -> Option<(f32, f32)> {
    let horizontal = (palm.x() - tip.x()) * if right_handed { 1.0 } else { -1.0 };
    let vertical = (palm.y() - tip.y()).abs();
    (horizontal >= 12.0 && horizontal.hypot(vertical) >= 18.0)
        .then_some((horizontal, vertical))
}

pub(super) fn apply_accent(window: &RnAppWindow, accent: &str) {
    window.add_css_class("shaypr");
    window.remove_css_class("devel");
    for class in ["accent-sky", "accent-indigo", "accent-teal", "accent-coral"] {
        window.remove_css_class(class);
    }
    window.add_css_class(match accent {
        "teal" => "accent-teal",
        "coral" => "accent-coral",
        "indigo" => "accent-indigo",
        _ => "accent-sky",
    });
}

pub(super) fn present(window: &RnAppWindow, settings: gio::Settings) {
    let editor = AdwApplicationWindowExt::content(window);
    let fields = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    fields.add_css_class("shaypr-setup");
    let header = adw::HeaderBar::new();
    header.add_css_class("shaypr-header");
    header.set_title_widget(Some(&adw::WindowTitle::new("Shaypr", &gettext("Set Up"))));
    fields.append(&header);
    let steps = gtk4::Stack::builder()
        .transition_type(gtk4::StackTransitionType::SlideLeftRight)
        .vexpand(true)
        .build();
    fields.append(&steps);
    let rail = gtk4::Box::new(gtk4::Orientation::Vertical, 15);
    rail.add_css_class("shaypr-setup-rail");
    rail.set_width_request(310);
    rail.set_valign(gtk4::Align::Center);
    let clamp = adw::Clamp::builder()
        .maximum_size(510)
        .tightening_threshold(370)
        .child(&rail)
        .build();
    let rail_scroll = gtk4::ScrolledWindow::builder()
        .hscrollbar_policy(gtk4::PolicyType::Never)
        .hexpand(true)
        .child(&clamp)
        .build();
    let preview_panel = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    preview_panel.add_css_class("shaypr-preview-panel");
    preview_panel.set_hexpand(true);
    preview_panel.set_vexpand(true);
    steps.add_named(&rail_scroll, Some("preferences"));
    steps.add_named(&preview_panel, Some("calibration"));
    let brand = gtk4::Label::new(Some(&gettext("SETUP 1 OF 2")));
    brand.set_xalign(0.0);
    brand.add_css_class("shaypr-wordmark");
    rail.append(&brand);
    let name = settings.string("display-name");
    let heading = if name.is_empty() { gettext("Your notebook") } else { format!("{}, {name}", gettext("Welcome back")) };
    let title = gtk4::Label::new(Some(&heading));
    title.add_css_class("shaypr-heading");
    title.set_xalign(0.0);
    title.set_wrap(true);
    title.set_max_width_chars(15);
    rail.append(&title);
    let instructions = gtk4::Label::new(Some(&gettext(
        "Name, save folder, and accent are optional.",
    )));
    instructions.set_wrap(true);
    instructions.set_max_width_chars(28);
    instructions.set_xalign(0.0);
    rail.append(&instructions);
    let preferences = gtk4::Box::new(gtk4::Orientation::Vertical, 9);
    preferences.add_css_class("shaypr-preferences");
    let name = gtk4::Entry::builder().placeholder_text(gettext("Your name (optional)")).hexpand(true).build();
    name.set_text(&settings.string("display-name"));
    preferences.append(&name);
    let folder_path = Rc::new(RefCell::new(settings.string("default-save-folder").to_string()));
    let folder = gtk4::Button::with_label(&gettext("Choose save folder"));
    if let Some(path) = std::path::Path::new(folder_path.borrow().as_str()).file_name() {
        folder.set_label(&path.to_string_lossy());
    }
    folder.connect_clicked(clone!(
        #[weak] window,
        #[strong] folder_path,
        move |button| {
            let button = button.clone();
            let folder_path = folder_path.clone();
            glib::spawn_future_local(async move {
                let chooser = gtk4::FileDialog::builder().title(gettext("Choose default save folder")).modal(true).build();
                if let Ok(file) = chooser.select_folder_future(Some(&window)).await
                    && let Some(path) = file.path()
                    && let Some(path_str) = path.to_str()
                {
                    *folder_path.borrow_mut() = path_str.to_owned();
                    button.set_label(&file.basename().as_deref().unwrap_or(&path).to_string_lossy());
                    button.set_tooltip_text(Some(path_str));
                }
            });
        }
    ));
    preferences.append(&folder);
    let sky = gettext("Sky blue");
    let indigo = gettext("Indigo");
    let teal = gettext("Teal");
    let coral = gettext("Coral");
    let accent = gtk4::DropDown::from_strings(&[&sky, &indigo, &teal, &coral]);
    let colors = ["sky", "indigo", "teal", "coral"];
    let prior_accent = settings.string("editor-accent");
    accent.set_selected(colors.iter().position(|value| *value == prior_accent.as_str()).unwrap_or(0) as u32);
    accent.connect_selected_notify(clone!(#[weak] window, move |picker| {
        apply_accent(&window, colors.get(picker.selected() as usize).copied().unwrap_or("sky"));
    }));
    preferences.append(&accent);
    rail.append(&preferences);
    let hand_buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 16);
    let left = gtk4::CheckButton::with_label(&gettext("Left-handed"));
    let right = gtk4::CheckButton::with_label(&gettext("Right-handed"));
    right.set_group(Some(&left));
    right.set_active(window.righthanded());
    left.set_active(!window.righthanded());
    hand_buttons.append(&left);
    hand_buttons.append(&right);
    let writing_hand = gtk4::Label::new(Some(&gettext("Writing hand")));
    writing_hand.set_xalign(0.0);
    writing_hand.add_css_class("shaypr-section-heading");
    rail.append(&writing_hand);
    rail.append(&hand_buttons);

    let continue_button = gtk4::Button::with_label(&gettext("Continue to Calibration"));
    continue_button.add_css_class("suggested-action");
    continue_button.connect_clicked(clone!(#[weak] steps, move |_| {
        steps.set_visible_child_name("calibration");
    }));
    rail.append(&continue_button);

    let calibration_step = gtk4::Label::new(Some(&gettext("SETUP 2 OF 2")));
    calibration_step.set_xalign(0.0);
    calibration_step.add_css_class("shaypr-wordmark");
    preview_panel.append(&calibration_step);
    let preview_title = gtk4::Label::new(Some(&gettext("Find your writing space")));
    preview_title.set_xalign(0.0);
    preview_title.add_css_class("shaypr-preview-title");
    preview_panel.append(&preview_title);
    let help = gtk4::Label::new(Some(&gettext(
        "Write in the shaded area with your finger or stylus. Lift and rest your palm in a few natural positions.",
    )));
    help.set_xalign(0.0);
    help.set_wrap(true);
    preview_panel.append(&help);
    let status = gtk4::Label::new(Some(&gettext("Waiting for a separate palm contact")));
    status.set_wrap(true);

    let pad = gtk4::DrawingArea::builder()
        .hexpand(true)
        .vexpand(true)
        .content_height(240)
        .build();
    let sample = Rc::new(RefCell::new(Sample::default()));
    let preview = sample.clone();
    let preview_hand = right.clone();
    let preview_accent = accent.clone();
    right.connect_toggled(clone!(
        #[weak]
        pad,
        #[weak]
        status,
        #[strong]
        sample,
        move |_| {
            *sample.borrow_mut() = Sample::default();
            status.set_label(&gettext("Waiting for a separate palm contact"));
            pad.queue_draw();
        }
    ));
    pad.set_draw_func(move |_, context, width, height| {
        context.set_source_rgb(0.99, 0.98, 0.95);
        context.rectangle(0.0, 0.0, f64::from(width), f64::from(height));
        let _ = context.fill();
        context.set_line_width(1.0);
        context.set_source_rgba(0.34, 0.39, 0.52, 0.11);
        for line in (40..height).step_by(32) {
            context.move_to(0.0, f64::from(line) + 0.5);
            context.line_to(f64::from(width), f64::from(line) + 0.5);
        }
        let _ = context.stroke();
        let guide_x = if preview_hand.is_active() { 0.08 } else { 0.52 };
        let (red, green, blue) = match preview_accent.selected() {
            1 => (0.412, 0.341, 0.835),
            2 => (0.086, 0.545, 0.502),
            3 => (0.718, 0.318, 0.388),
            _ => (0.078, 0.373, 0.553),
        };
        context.set_source_rgba(red, green, blue, 0.22);
        context.rectangle(f64::from(width) * guide_x, f64::from(height) * 0.30, f64::from(width) * 0.40, f64::from(height) * 0.32);
        let _ = context.fill();
        context.set_source_rgba(red, green, blue, 0.95);
        for point in &preview.borrow().ink {
            context.new_sub_path();
            context.arc(f64::from(point.x()), f64::from(point.y()), 2.0, 0.0, std::f64::consts::TAU);
        }
        let _ = context.fill();
    });
    pad.add_css_class("shaypr-calibration-pad");
    preview_panel.append(&pad);
    status.set_xalign(0.0);
    status.add_css_class("shaypr-calibration-status");
    preview_panel.append(&status);


    let controller = gtk4::EventControllerLegacy::new();
    controller.connect_event(clone!(
        #[weak]
        pad,
        #[strong]
        sample,
        #[weak]
        status,
        #[weak]
        right,
        #[upgrade_or]
        gtk4::glib::Propagation::Proceed,
        move |_, event| {
            use gdk::EventType::*;
            let phase = event.event_type();
            if !matches!(phase, TouchBegin | TouchUpdate | TouchEnd | TouchCancel) {
                return gtk4::glib::Propagation::Proceed;
            }
            let id = event.event_sequence().as_ptr() as usize;
            let mut state = sample.borrow_mut();
            if matches!(phase, TouchEnd | TouchCancel) {
                if let Some(measurement) = state.contacts.remove(&id).and_then(|contact| contact.closest) {
                    state.placements.push(measurement);
                }
                if state.tip == Some(id) {
                    state.tip = None;
                }
            } else if let Some(point) = event.position().and_then(|(x, y)| {
                let native = Native::for_surface(&event.surface()?)?;
                let (offset_x, offset_y) = native.surface_transform();
                native.compute_point(
                    &pad,
                    &graphene::Point::new((x - offset_x) as f32, (y - offset_y) as f32),
                )
            }) {
                let height = pad.height() as f32;
                let width = pad.width() as f32;
                let guide_x = if right.is_active() { 0.08 } else { 0.52 };
                if phase == TouchBegin && state.tip.is_none()
                    && point.x() >= width * guide_x && point.x() <= width * (guide_x + 0.40)
                    && point.y() >= height * 0.30 && point.y() <= height * 0.62
                {
                    state.tip = Some(id);
                }
                if state.tip == Some(id) {
                    state.ink.push(point);
                    pad.queue_draw();
                }
                state.contacts.entry(id).and_modify(|contact| contact.point = point)
                    .or_insert(Contact { point, closest: None });
                if let Some(tip_id) = state.tip
                    && let Some(tip) = state.contacts.get(&tip_id).map(|contact| contact.point)
                {
                    for (&id, contact) in &mut state.contacts {
                        if id != tip_id
                            && let Some(measurement) = palm_measurement(tip, contact.point, right.is_active())
                            && contact.closest.is_none_or(|previous| measurement.0 < previous.0)
                        {
                            contact.closest = Some(measurement);
                        }
                    }
                }
            }
            let count = state.measurements().count();
            if count > 0 {
                status.set_label(&format!("{} {}", gettext("Palm placements measured:"), count));
            }
            gtk4::glib::Propagation::Stop
        }
    ));
    pad.add_controller(controller);

    let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    buttons.set_halign(gtk4::Align::End);
    let back = gtk4::Button::with_label(&gettext("Back"));
    back.connect_clicked(clone!(#[weak] steps, move |_| {
        steps.set_visible_child_name("preferences");
    }));
    buttons.append(&back);
    let skip = gtk4::Button::with_label(&gettext("Skip setup"));
    skip.add_css_class("flat");
    skip.connect_clicked(clone!(
        #[weak] window,
        #[strong] settings,
        #[strong] editor,
        move |_| {
            apply_accent(&window, &settings.string("editor-accent"));
            if let Err(error) = settings.set_boolean("toolbar-setup-complete", true) {
                tracing::warn!(?error, "Failed to save skipped setup");
            }
            AdwApplicationWindowExt::set_content(&window, editor.as_ref());
        }
    ));

    for (label, advanced) in [(gettext("Start simple"), false), (gettext("Start advanced"), true)] {
        let button = gtk4::Button::with_label(&label);
        if !advanced {
            button.add_css_class("suggested-action");
        }
        buttons.append(&button);
        button.connect_clicked(clone!(
            #[weak]
            window,
            #[weak]
            right,
            #[strong]
            sample,
            #[strong]
            settings,
            #[strong]
            editor,
            #[weak]
            name,
            #[weak]
            accent,
            #[strong]
            folder_path,
            move |_| {
                let _ = settings.set_string("display-name", name.text().trim());
                let _ = settings.set_string("default-save-folder", &folder_path.borrow());
                let _ = settings.set_string("editor-accent", colors.get(accent.selected() as usize).copied().unwrap_or("sky"));
                AdwApplicationWindowExt::set_content(&window, editor.as_ref());
                window.set_advanced_toolbar(advanced);
                window.set_righthanded(right.is_active());
                if let Some((dx, dy)) = sample.borrow().measurements().min_by(|a, b| a.0.total_cmp(&b.0)) {
                    let width = (dx * 1.8 + 260.0).clamp(420.0, 760.0);
                    let height = (dy * 1.5 + 120.0).clamp(180.0, 320.0);
                    let _ = settings.set_double("writing-palm-offset-x", f64::from(dx));
                    let _ = settings.set_double("writing-palm-offset-y", f64::from(dy));
                    let _ = settings.set_double("writing-region-width", f64::from(width));
                    let _ = settings.set_double("writing-region-height", f64::from(height));
                }
                window.set_touch_drawing(true);
                if let Err(error) = settings.set_boolean("toolbar-setup-complete", true) {
                    tracing::warn!(?error, "Failed to save setup");
                }
            }
        ));
    }
    header.pack_end(&skip);
    let open = gtk4::Button::with_label(&gettext("Open Existing Notebook…"));
    open.add_css_class("flat");
    open.connect_clicked(clone!(#[weak] window, #[weak] skip, move |_| {
        skip.emit_clicked();
        if let Some(action) = window.lookup_action("show-editor") {
            action.activate(None);
        }
        if let Some(action) = window.lookup_action("open-doc") {
            action.activate(None);
        }
    }));
    rail.append(&open);
    preview_panel.append(&buttons);
    steps.set_visible_child_name("preferences");
    AdwApplicationWindowExt::set_content(window, Some(&fields));
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_palm_on_the_selected_side_and_distinguishes_closer_placements() {
        let tip = graphene::Point::new(100.0, 60.0);
        let far = graphene::Point::new(240.0, 100.0);
        let near = graphene::Point::new(155.0, 85.0);
        assert_eq!(palm_measurement(tip, far, true), Some((140.0, 40.0)));
        assert_eq!(palm_measurement(tip, near, true), Some((55.0, 25.0)));
        assert_eq!(palm_measurement(tip, far, false), None);
    }
}
