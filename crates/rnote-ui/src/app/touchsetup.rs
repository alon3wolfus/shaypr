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
    for class in ["accent-indigo", "accent-teal", "accent-coral"] {
        window.remove_css_class(class);
    }
    window.add_css_class(match accent {
        "teal" => "accent-teal",
        "coral" => "accent-coral",
        _ => "accent-indigo",
    });
}

pub(super) fn present(window: &RnAppWindow, settings: gio::Settings) {
    let editor = AdwApplicationWindowExt::content(window);
    let fields = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    fields.add_css_class("shaypr-setup");
    fields.set_margin_top(20);
    fields.set_margin_bottom(16);
    fields.set_margin_start(24);
    fields.set_margin_end(24);
    let name = settings.string("display-name");
    let heading = if name.is_empty() { gettext("Make Shaypr yours") } else { format!("{}, {name}", gettext("Welcome back")) };
    let title = gtk4::Label::new(Some(&heading));
    title.add_css_class("shaypr-heading");
    title.set_xalign(0.0);
    fields.append(&title);
    let instructions = gtk4::Label::new(Some(&gettext(
        "Choose your writing hand. Write inside the blue guide. Lift and rest your palm in a few natural positions as you write.",
    )));
    instructions.set_wrap(true);
    instructions.set_xalign(0.0);
    fields.append(&instructions);
    let preferences = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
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
    let indigo = gettext("Indigo");
    let teal = gettext("Teal");
    let coral = gettext("Coral");
    let accent = gtk4::DropDown::from_strings(&[&indigo, &teal, &coral]);
    let colors = ["indigo", "teal", "coral"];
    let prior_accent = settings.string("editor-accent");
    accent.set_selected(colors.iter().position(|value| *value == prior_accent.as_str()).unwrap_or(0) as u32);
    accent.connect_selected_notify(clone!(#[weak] window, move |picker| {
        apply_accent(&window, colors.get(picker.selected() as usize).copied().unwrap_or("indigo"));
    }));
    preferences.append(&accent);
    fields.append(&preferences);
    let hand_buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 16);
    let left = gtk4::CheckButton::with_label(&gettext("Left-handed"));
    let right = gtk4::CheckButton::with_label(&gettext("Right-handed"));
    right.set_group(Some(&left));
    right.set_active(window.righthanded());
    left.set_active(!window.righthanded());
    hand_buttons.append(&left);
    hand_buttons.append(&right);
    fields.append(&hand_buttons);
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
        context.set_source_rgba(0.30, 0.43, 0.65, 0.09);
        context.rectangle(0.0, 0.0, f64::from(width), f64::from(height));
        let _ = context.fill();
        let guide_x = if preview_hand.is_active() { 0.08 } else { 0.52 };
        context.set_source_rgba(0.25, 0.46, 0.85, 0.24);
        context.rectangle(f64::from(width) * guide_x, f64::from(height) * 0.30, f64::from(width) * 0.40, f64::from(height) * 0.32);
        let _ = context.fill();
        context.set_source_rgba(0.16, 0.39, 0.8, 0.95);
        for point in &preview.borrow().ink {
            context.new_sub_path();
            context.arc(f64::from(point.x()), f64::from(point.y()), 2.0, 0.0, std::f64::consts::TAU);
        }
        let _ = context.fill();
    });
    pad.add_css_class("shaypr-calibration-pad");
    fields.append(&pad);
    fields.append(&status);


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
    buttons.append(&skip);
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
                let _ = settings.set_string("editor-accent", colors.get(accent.selected() as usize).copied().unwrap_or("indigo"));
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
    fields.append(&buttons);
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
