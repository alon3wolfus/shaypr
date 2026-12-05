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
    let editor = AdwApplicationWindowExt::content(window);
    let fields = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
    fields.set_margin_top(20);
    fields.set_margin_bottom(16);
    fields.set_margin_start(24);
    fields.set_margin_end(24);
    let title = gtk4::Label::new(Some(&gettext("Set up Scriptum")));
    title.add_css_class("title-1");
    fields.append(&title);
    let instructions = gtk4::Label::new(Some(&gettext(
        "Choose your writing hand. Write inside the blue guide and rest your palm anywhere in the large sample area.",
    )));
    instructions.set_wrap(true);
    fields.append(&instructions);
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
    right.connect_toggled(clone!(#[weak] pad, move |_| pad.queue_draw()));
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

    let buttons = gtk4::Box::new(gtk4::Orientation::Horizontal, 10);
    buttons.set_halign(gtk4::Align::Center);
    for (label, advanced) in [(gettext("Simple"), false), (gettext("Advanced"), true)] {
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
            move |_| {
                AdwApplicationWindowExt::set_content(&window, editor.as_ref());
                window.set_advanced_toolbar(advanced);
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
    }
    fields.append(&buttons);
    AdwApplicationWindowExt::set_content(window, Some(&fields));
}
