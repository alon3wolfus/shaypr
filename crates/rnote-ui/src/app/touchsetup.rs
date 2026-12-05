use crate::RnAppWindow;
use adw::prelude::*;
use gettextrs::gettext;
use gtk4::{Native, gdk, gio, glib, glib::clone, graphene};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

#[derive(Default)]
struct Sample {
    contacts: HashMap<usize, graphene::Point>,
    tip: Option<usize>,
    nearest: Option<(f32, f32)>,
    ink: Vec<graphene::Point>,
}

pub(super) fn present(window: &RnAppWindow, settings: gio::Settings) {
    let dialog = adw::AlertDialog::new(
        Some(&gettext("Set up Scriptum")),
        Some(&gettext(
            "Choose your writing hand. Rest your palm in the sample area and write a short stroke inside the blue strip. Then choose your toolbar.",
        )),
    );
    let fields = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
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
        .content_width(390)
        .content_height(230)
        .build();
    let sample = Rc::new(RefCell::new(Sample::default()));
    let preview = sample.clone();
    pad.set_draw_func(move |_, context, width, height| {
        context.set_source_rgba(0.25, 0.46, 0.85, 0.24);
        context.rectangle(12.0, f64::from(height) * 0.3, f64::from(width) - 24.0, f64::from(height) * 0.4);
        let _ = context.fill();
        context.set_source_rgba(0.16, 0.39, 0.8, 0.95);
        for point in &preview.borrow().ink {
            context.new_sub_path();
            context.arc(f64::from(point.x()), f64::from(point.y()), 2.0, 0.0, std::f64::consts::TAU);
        }
        let _ = context.fill();
    });
    fields.append(&pad);
    fields.append(&status);
    dialog.set_extra_child(Some(&fields));

    let controller = gtk4::EventControllerLegacy::new();
    controller.connect_event(clone!(
        #[weak]
        pad,
        #[strong]
        sample,
        #[weak]
        status,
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
                state.contacts.remove(&id);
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
                if phase == TouchBegin && state.tip.is_none()
                    && point.y() >= height * 0.3 && point.y() <= height * 0.7
                {
                    state.tip = Some(id);
                }
                if state.tip == Some(id) {
                    state.ink.push(point);
                    pad.queue_draw();
                }
                state.contacts.insert(id, point);
                if let Some(tip_id) = state.tip
                    && let Some(tip) = state.contacts.get(&tip_id)
                {
                    let nearest = state.contacts.iter()
                        .filter(|(id, _)| **id != tip_id)
                        .map(|(_, palm)| ((palm.x() - tip.x()).abs(), (palm.y() - tip.y()).abs()))
                        .filter(|(dx, dy)| dx.hypot(*dy) >= 18.0)
                        .chain(state.nearest)
                        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
                    state.nearest = nearest;
                    if let Some((dx, dy)) = nearest {
                        status.set_label(&gettext("Palm contact measured"));
                        tracing::trace!(dx, dy, "Measured writing tip to palm separation");
                    }
                }
            }
            gtk4::glib::Propagation::Stop
        }
    ));
    pad.add_controller(controller);

    dialog.add_response("simple", &gettext("Simple"));
    dialog.add_response("advanced", &gettext("Advanced"));
    dialog.set_default_response(Some("simple"));
    dialog.set_close_response("simple");
    dialog.connect_response(None, clone!(
        #[weak]
        window,
        move |_, response| {
            window.set_advanced_toolbar(response == "advanced");
            window.set_righthanded(right.is_active());
            if let Some((dx, dy)) = sample.borrow().nearest {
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
    dialog.present(Some(window));
}
