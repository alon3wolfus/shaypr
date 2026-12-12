// Imports
use super::RnCanvas;
use super::touch::{TouchMode, TouchPhase, TouchRoute};
use crate::RnAppWindow;
use gtk4::{
    EventControllerLegacy, Native, PropagationPhase, gdk, glib, glib::clone, graphene, prelude::*,
    subclass::prelude::ObjectSubclassIsExt,
};
use rnote_compose::penevent::{KeyboardKey, ModifierKey, PenEvent, PenState, ShortcutKey};
use rnote_compose::penpath::Element;
use rnote_engine::WidgetFlags;
use rnote_engine::ext::EventPropagationExt;
use rnote_engine::ext::GraphenePointExt;
use rnote_engine::pens::{PenMode, PenStyle};
use rnote_engine::pens::penholder::BacklogPolicy;
use std::cell::Cell;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tracing::trace;

// Returns whether the event should be inhibited from propagating, and the new pen state
pub(crate) fn handle_pointer_controller_event(
    canvas: &RnCanvas,
    event: &gdk::Event,
    mut pen_state: PenState,
) -> (glib::Propagation, PenState) {
    let now = Instant::now();
    let mut widget_flags = WidgetFlags::default();
    let gdk_event_type = event.event_type();
    let gdk_modifiers = event.modifier_state();
    let backlog_policy = canvas.engine_ref().penholder.backlog_policy();
    let is_stylus = event_is_stylus(event);

    //std::thread::sleep(std::time::Duration::from_millis(100));
    //super::input::debug_gdk_event(event);

    let mut handle_pen_event = false;
    let mut propagation = glib::Propagation::Proceed;

    match gdk_event_type {
        gdk::EventType::MotionNotify => {
            trace!(
                "canvas event MotionNotify - gdk_modifiers: {gdk_modifiers:?}, is_stylus: {is_stylus}"
            );
            handle_pen_event = true;

            if is_stylus {
                // like in gtk4 'gesturestylus.c:120' stylus proximity is detected this way,
                // in case ProximityIn & ProximityOut is not reported.
                if gdk_modifiers.contains(gdk::ModifierType::BUTTON1_MASK) {
                    pen_state = PenState::Down;
                } else {
                    pen_state = PenState::Proximity;
                }
            }
        }
        gdk::EventType::ButtonPress => {
            let button_event = event.downcast_ref::<gdk::ButtonEvent>().unwrap();
            let gdk_button = button_event.button();
            let mut handle_shortcut_key = false;

            trace!("canvas event ButtonPress - gdk_button: {gdk_button}, is_stylus: {is_stylus}");

            if is_stylus {
                if gdk_button == gdk::BUTTON_PRIMARY
                    || gdk_button == gdk::BUTTON_SECONDARY
                    || gdk_button == gdk::BUTTON_MIDDLE
                {
                    handle_pen_event = true;
                    handle_shortcut_key = true;
                }
            } else {
                #[allow(clippy::collapsible_else_if)]
                if gdk_button == gdk::BUTTON_PRIMARY || gdk_button == gdk::BUTTON_SECONDARY {
                    handle_pen_event = true;
                    handle_shortcut_key = true;
                    pen_state = PenState::Down;
                }
            }

            if handle_shortcut_key {
                let shortcut_key = retrieve_button_shortcut_key(gdk_button, is_stylus);

                if let Some(shortcut_key) = shortcut_key {
                    let (ep, wf) = canvas
                        .engine_mut()
                        .handle_pressed_shortcut_key(shortcut_key, now);
                    widget_flags |= wf;
                    propagation = ep.into_glib();
                }
            }
        }
        gdk::EventType::ButtonRelease => {
            let button_event = event.downcast_ref::<gdk::ButtonEvent>().unwrap();
            let gdk_button = button_event.button();

            trace!("canvas event ButtonRelease - gdk_button: {gdk_button}, is_stylus: {is_stylus}");

            if is_stylus {
                if gdk_button == gdk::BUTTON_PRIMARY
                    || gdk_button == gdk::BUTTON_SECONDARY
                    || gdk_button == gdk::BUTTON_MIDDLE
                {
                    handle_pen_event = true;
                }

                // again, this is the method to detect proximity on stylus.
                if gdk_button == gdk::BUTTON_PRIMARY {
                    pen_state = PenState::Up;
                } else {
                    // Workaround for https://github.com/flxzt/rnote/issues/785
                    // On window only one button release event is sent when the
                    // pen leaves the screen, and if the button is pressed this
                    // is not a gdk::BUTTON_PRIMARY
                    #[allow(clippy::collapsible_else_if)]
                    if cfg!(target_os = "windows") {
                        pen_state = PenState::Up;
                    } else {
                        pen_state = PenState::Proximity;
                    }
                }
            } else {
                #[allow(clippy::collapsible_else_if)]
                if gdk_button == gdk::BUTTON_PRIMARY || gdk_button == gdk::BUTTON_SECONDARY {
                    pen_state = PenState::Up;
                    handle_pen_event = true;
                }
            };
        }
        gdk::EventType::ProximityIn => {
            pen_state = PenState::Proximity;
            handle_pen_event = true;
        }
        gdk::EventType::ProximityOut => {
            pen_state = PenState::Up;
            handle_pen_event = true;
        }
        // Touch contacts reach this handler only after passing the wrapper's input filter.
        gdk::EventType::TouchBegin => {
            pen_state = PenState::Down;
            handle_pen_event = true;
        }
        gdk::EventType::TouchUpdate => {
            pen_state = PenState::Down;
            handle_pen_event = true;
        }
        gdk::EventType::TouchEnd => {
            pen_state = PenState::Up;
            handle_pen_event = true;
        }
        _ => {}
    };

    if handle_pen_event {
        let Some(elements) = retrieve_pointer_elements(canvas, now, event, backlog_policy) else {
            if gdk_event_type == gdk::EventType::TouchEnd {
                cancel_touch_stroke(canvas);
            }
            return (glib::Propagation::Proceed, pen_state);
        };
        let modifier_keys = retrieve_modifier_keys(event.modifier_state());
        let pen_mode = retrieve_pen_mode(event);

        for (element, event_time) in elements {
            trace!(?element, ?pen_state, ?modifier_keys, ?pen_mode, event_time_delta=?now.duration_since(event_time), msg="handle pen event element");

            // Workaround for https://github.com/flxzt/rnote/issues/785
            // only one event is sent when the pen approaches the screen
            // on Windows whereas rnote expects 2 (switch to proximity
            // then down). This forces the pen to be down when on the
            // screen
            #[cfg(target_os = "windows")]
            {
                if element.pressure > 0.0 && is_stylus {
                    pen_state = PenState::Down;
                }
            }

            match pen_state {
                PenState::Up => {
                    canvas.enable_drawing_cursor(false);

                    let (ep, wf) = canvas.engine_mut().handle_pen_event(
                        PenEvent::Up {
                            element,
                            modifier_keys: modifier_keys.clone(),
                        },
                        pen_mode,
                        event_time,
                    );
                    widget_flags |= wf;
                    propagation = ep.into_glib();
                }
                PenState::Proximity => {
                    canvas.enable_drawing_cursor(false);

                    let (ep, wf) = canvas.engine_mut().handle_pen_event(
                        PenEvent::Proximity {
                            element,
                            modifier_keys: modifier_keys.clone(),
                        },
                        pen_mode,
                        event_time,
                    );
                    widget_flags |= wf;
                    propagation = ep.into_glib();
                }
                PenState::Down => {
                    canvas.grab_focus();
                    canvas.enable_drawing_cursor(true);

                    let (ep, wf) = canvas.engine_mut().handle_pen_event(
                        PenEvent::Down {
                            element,
                            modifier_keys: modifier_keys.clone(),
                        },
                        pen_mode,
                        event_time,
                    );
                    widget_flags |= wf;
                    propagation = ep.into_glib();
                }
            }
        }
    }

    canvas.emit_handle_widget_flags(widget_flags);
    (propagation, pen_state)
}

pub(crate) fn handle_key_controller_key_pressed(
    canvas: &RnCanvas,
    gdk_key: gdk::Key,
    gdk_modifiers: gdk::ModifierType,
) -> glib::Propagation {
    trace!("canvas event key pressed - gdk_key: {gdk_key:?}, gdk_modifiers: {gdk_modifiers:?}");
    canvas.grab_focus();

    let now = Instant::now();
    let keyboard_key = retrieve_keyboard_key(gdk_key);
    let modifier_keys = retrieve_modifier_keys(gdk_modifiers);
    let shortcut_key = retrieve_keyboard_shortcut_key(gdk_key, gdk_modifiers);

    let (propagation, widget_flags) = if let Some(shortcut_key) = shortcut_key {
        canvas
            .engine_mut()
            .handle_pressed_shortcut_key(shortcut_key, now)
    } else {
        canvas.engine_mut().handle_pen_event(
            PenEvent::KeyPressed {
                keyboard_key,
                modifier_keys,
            },
            None,
            now,
        )
    };

    canvas.emit_handle_widget_flags(widget_flags);
    propagation.into_glib()
}

pub(crate) fn handle_key_controller_key_released(
    _canvas: &RnCanvas,
    gdk_key: gdk::Key,
    gdk_modifiers: gdk::ModifierType,
) {
    trace!("canvas event key released - gdk_key: {gdk_key:?}, gdk_modifiers: {gdk_modifiers:?}");
}

pub(crate) fn handle_imcontext_text_commit(canvas: &RnCanvas, text: &str) {
    let now = Instant::now();

    let (_ep, widget_flags) = canvas.engine_mut().handle_pen_event(
        PenEvent::Text {
            text: text.to_string(),
        },
        None,
        now,
    );
    canvas.emit_handle_widget_flags(widget_flags);
}

#[allow(unused)]
fn trace_gdk_event(event: &gdk::Event) {
    let pos = event
        .position()
        .map(|(x, y)| format!("x: {x:.1}, y: {y:.1}"));
    trace!(
        msg="Gdk event",
        pos=?pos,
        device=?event.device(),
        modifier=?event.modifier_state(),
        event_type=?event.event_type(),
        tool_type=?event.device_tool().map(|t| t.tool_type()),
        input_source=?event.device().map(|d| d.source())
    );
}

pub(crate) fn is_touch_pointer_event(event: &gdk::Event) -> bool {
    touch_phase(event.event_type()).is_some() || event.is_pointer_emulated()
}

fn touch_phase(event_type: gdk::EventType) -> Option<TouchPhase> {
    match event_type {
        gdk::EventType::TouchBegin => Some(TouchPhase::Begin),
        gdk::EventType::TouchUpdate => Some(TouchPhase::Update),
        gdk::EventType::TouchEnd => Some(TouchPhase::End),
        gdk::EventType::TouchCancel => Some(TouchPhase::Cancel),
        _ => None,
    }
}

impl RnCanvas {
    pub(crate) fn relocate_writing_region(&self) {
        self.imp().relocate_writing_region.set(true);
    }

    pub(crate) fn single_touch_stroke_active(&self) -> bool {
        self.imp().touch_router.borrow().single_stroke_active()
    }

    pub(crate) fn touch_controller(&self) -> EventControllerLegacy {
        let controller = EventControllerLegacy::builder()
            .name("canvas-touch-capture")
            .propagation_phase(PropagationPhase::Capture)
            .build();
        let pen_state = Cell::new(PenState::Up);
        let last_sample = Cell::new(None::<(graphene::Point, u32)>);
        let pending = Cell::new(None::<(usize, gdk::Event, na::Vector2<f64>, TouchRoute)>);
        let pair = Cell::new(None::<super::touch::PanPair>);
        let remaining = Cell::new(None::<(usize, na::Vector2<f64>)>);
        let draining = Cell::new(false);
        controller.connect_event(clone!(
            #[weak(rename_to=canvas)]
            self,
            #[upgrade_or]
            glib::Propagation::Proceed,
            move |_, event| {
                let phase = touch_phase(event.event_type());
                let emulated = event.is_pointer_emulated();
                if phase.is_none() && !emulated {
                    return glib::Propagation::Proceed;
                }

                let requested = canvas.requested_touch_mode();
                let mode = canvas.imp().touch_router.borrow().mode(requested);
                let Some(phase) = phase else {
                    return if mode != TouchMode::Navigate {
                        glib::Propagation::Stop
                    } else {
                        glib::Propagation::Proceed
                    };
                };
                let sequence = event.event_sequence().as_ptr() as usize;
                let position = event.position();
                let canvas_point = position
                    .and_then(|(x, y)| touch_canvas_position(&canvas, event, x, y));
                let relocate = phase == TouchPhase::Begin
                    && mode == TouchMode::Single
                    && canvas_point.is_some_and(|point| canvas.visible_touch_bounds().contains_point(&point))
                    && canvas.imp().relocate_writing_region.replace(false);
                if relocate {
                    canvas.imp().writing_anchor.set(canvas_point);
                }
                let inside = !relocate && phase == TouchPhase::Begin
                    && canvas_point
                        .is_some_and(|point| {
                            if mode == TouchMode::Single {
                                (canvas.imp().writing_anchor.get().is_none()
                                    && canvas.visible_touch_bounds().contains_point(&point))
                                    || canvas.writing_region().contains_point(&point)
                                    || canvas.is_next_line_touch(point)
                            } else {
                                canvas.visible_touch_bounds().contains_point(&point)
                            }
                        });
                let first = canvas.imp().touch_router.borrow().idle();
                // During the grace period GTK owns new gestures. It can claim
                // their end events, so don't latch them in the writing router.
                if first
                    && mode == TouchMode::Navigate
                    && canvas
                        .root()
                        .and_downcast::<RnAppWindow>()
                        .is_some_and(|window| window.navigating_by_touch())
                {
                    return glib::Propagation::Proceed;
                }
                let route = canvas.imp().touch_router.borrow_mut().route(
                    sequence, phase, requested, inside,
                );
                let pos = canvas_point.map(|p| p.to_na_vec());
                if draining.get() {
                    if phase == TouchPhase::Begin {
                        canvas.imp().touch_router.borrow_mut().reject_for_remainder(&sequence);
                    }
                    // Keep panning with the remaining finger, without ever
                    // handing a partial touch sequence to GTK or the pen.
                    if let Some((id, previous)) = remaining.get() {
                        if sequence == id && matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
                            remaining.set(None);
                        } else if sequence == id
                            && let Some(current) = pos
                        {
                            remaining.set(Some((id, current)));
                            let offset = canvas.engine_ref().camera.offset() + previous - current;
                            let flags = canvas.engine_mut().camera_set_offset_expand(offset);
                            canvas.emit_handle_widget_flags(flags);
                        } else if phase == TouchPhase::Begin
                            && let Some(current) = pos
                        {
                            let distance = (current - previous).norm();
                            if distance > 0.0 {
                                let engine = canvas.engine_ref();
                                pair.set(Some(super::touch::PanPair {
                                    points: [(id, previous), (sequence, current)],
                                    center: (previous + current) * 0.5,
                                    distance,
                                    zoom: engine.camera.total_zoom(),
                                    offset: engine.camera.offset(),
                                }));
                                remaining.set(None);
                            }
                        }
                    }
                    if let Some(mut gesture) = pair.get()
                        && let Some((_, point)) = gesture.points.iter_mut().find(|(id, _)| *id == sequence)
                    {
                        if matches!(phase, TouchPhase::End | TouchPhase::Cancel) {
                            pair.set(None);
                            if phase == TouchPhase::End {
                                remaining.set(
                                    gesture.points.into_iter().find(|(id, _)| *id != sequence),
                                );
                            }
                        } else if let Some(pos) = pos {
                            *point = pos;
                            pair.set(Some(gesture));
                            let blocked = canvas.root().and_downcast::<RnAppWindow>()
                                .is_some_and(|window| window.block_pinch_zoom());
                            let (zoom, offset) = gesture.transform(blocked);
                            let mut engine = canvas.engine_mut();
                            let mut flags = WidgetFlags::default();
                            if (engine.camera.total_zoom() - zoom).abs() > 0.001 {
                                flags |= engine.zoom_w_timeout(zoom);
                            }
                            flags |= engine.camera_set_offset_expand(offset);
                            drop(engine);
                            canvas.emit_handle_widget_flags(flags);
                        }
                    }
                    draining.set(!canvas.imp().touch_router.borrow().idle());
                    return glib::Propagation::Stop;
                }

                // Hold only the initial sample. A tap replays it on lift. Once ink
                // starts moving, a second contact can never take over that stroke.
                if let Some((id, begin, start, initial_route)) = pending.take() {
                    let elapsed = event.time().wrapping_sub(begin.time());
                    if phase == TouchPhase::Update && id == sequence && elapsed <= 180
                        && pos.is_some_and(|p| (p - start).norm() < 5.0)
                    {
                        pending.set(Some((id, begin, start, initial_route)));
                        return glib::Propagation::Stop;
                    }
                    if phase == TouchPhase::Begin && id != sequence
                        && canvas_point.is_some_and(|p| canvas.visible_touch_bounds().contains_point(&p))
                        && let Some(end) = pos
                    {
                        let palm = canvas.root().and_downcast::<RnAppWindow>()
                            .and_then(|w| w.app().app_settings())
                            .map_or(0.0, |s| s.double("writing-palm-offset-x")
                                .hypot(s.double("writing-palm-offset-y")));
                        let distance = (start - end).norm();
                        if super::touch::close_pair(distance, elapsed, palm) {
                            let mut router = canvas.imp().touch_router.borrow_mut();
                            router.reject_for_remainder(&id);
                            router.reject_for_remainder(&sequence);
                            let engine = canvas.engine_ref();
                            pair.set(Some(super::touch::PanPair {
                                points: [(id, start), (sequence, end)],
                                center: (start + end) * 0.5, distance,
                                zoom: engine.camera.total_zoom(), offset: engine.camera.offset(),
                            }));
                            draining.set(true);
                            drop(engine);
                            drop(router);
                            if let Some(window) = canvas.root().and_downcast::<RnAppWindow>() {
                                window.begin_touch_navigation(id, sequence);
                            }
                            return glib::Propagation::Stop;
                        }
                    }
                    if phase != TouchPhase::Cancel || id != sequence {
                        if initial_route == TouchRoute::Ink(TouchMode::Single) {
                            last_sample.set(Some((graphene::Point::from_na_vec(start), begin.time())));
                        }
                        if initial_route == TouchRoute::Ink(TouchMode::Multi)
                            || (canvas.shape_assist_enabled()
                                && canvas.engine_ref().current_pen_style_w_override() == PenStyle::Brush)
                        {
                            canvas.handle_multibrush_event(&begin, id, TouchPhase::Begin, false);
                        } else {
                            pen_state.set(handle_pointer_controller_event(&canvas, &begin, pen_state.get()).1);
                        }
                    } else {
                        return glib::Propagation::Stop;
                    }
                }
                if first && phase == TouchPhase::Begin && matches!(route, TouchRoute::Ink(_))
                    && let Some(start) = pos
                {
                    pending.set(Some((sequence, event.clone(), start, route)));
                    return glib::Propagation::Stop;
                }

                let outside_canvas = matches!(route, TouchRoute::Ink(_))
                    && matches!(phase, TouchPhase::Update | TouchPhase::End)
                    && canvas_point.is_some_and(|point| !canvas.visible_touch_bounds().contains_point(&point));
                let phase = if outside_canvas && phase == TouchPhase::Update {
                    canvas.imp().touch_router.borrow_mut().reject_for_remainder(&sequence);
                    TouchPhase::End
                } else {
                    phase
                };
                let mut reject_endpoint = outside_canvas;
                if route == TouchRoute::Ink(TouchMode::Single) {
                    let jumps = last_sample.get().is_some_and(|(previous, time)| {
                        canvas_point.is_none_or(|point| super::touch::is_touch_jump(
                            point.x() - previous.x(), point.y() - previous.y(),
                            event.time().wrapping_sub(time),
                        ))
                    });
                    match phase {
                        TouchPhase::Update if jumps => return glib::Propagation::Stop,
                        TouchPhase::Begin | TouchPhase::Update => {
                            last_sample.set(canvas_point.map(|point| (point, event.time())));
                        }
                        TouchPhase::End | TouchPhase::Cancel => {
                            reject_endpoint |= jumps;
                            last_sample.set(None);
                        }
                    }
                }

                if route == TouchRoute::Ink(TouchMode::Single)
                    && matches!(phase, TouchPhase::Begin | TouchPhase::Update)
                    && let Some(point) = canvas_point
                {
                    canvas.imp().writing_anchor.set(Some(point));
                    canvas.queue_draw();
                }
                if route == TouchRoute::Ink(TouchMode::Single) && phase == TouchPhase::Begin {
                    canvas.imp().writing_idle_deadline.set(None);
                }
                if route == TouchRoute::Ink(TouchMode::Single)
                    && matches!(phase, TouchPhase::End | TouchPhase::Cancel)
                {
                    let idle = Duration::from_millis(250);
                    let deadline = Instant::now() + idle;
                    canvas.imp().writing_idle_deadline.set(Some(deadline));
                    glib::timeout_add_local_once(idle, clone!(
                        #[weak]
                        canvas,
                        move || {
                            if canvas.imp().writing_idle_deadline.get() == Some(deadline) {
                                canvas.imp().writing_anchor.set(None);
                                canvas.imp().writing_idle_deadline.set(None);
                                canvas.queue_draw();
                            }
                        }
                    ));
                }
                trace!(sequence, ?phase, ?position, ?route, emulated, "Canvas touch");
                match route {
                    TouchRoute::Native => return glib::Propagation::Proceed,
                    TouchRoute::Ignore => {}
                    TouchRoute::Ink(TouchMode::Multi) => {
                        canvas.handle_multibrush_event(event, sequence, phase, reject_endpoint);
                    }
                    TouchRoute::Ink(TouchMode::Single)
                        if canvas.imp().multi_brush.borrow().contains(sequence)
                            || (phase == TouchPhase::Begin
                                && canvas.shape_assist_enabled()
                                && canvas.engine_ref().current_pen_style_w_override() == PenStyle::Brush) =>
                    {
                        canvas.handle_multibrush_event(event, sequence, phase, reject_endpoint);
                    }
                    TouchRoute::Ink(_) if phase == TouchPhase::Cancel || reject_endpoint => {
                        pen_state.set(PenState::Up);
                        cancel_touch_stroke(&canvas);
                    }
                    TouchRoute::Ink(_) => {
                        let (_, next_state) = handle_pointer_controller_event(
                            &canvas, event, pen_state.get(),
                        );
                        pen_state.set(next_state);
                    }
                }

                if phase != TouchPhase::Update {
                    canvas.queue_draw();
                }
                glib::Propagation::Stop
            }
        ));
        controller
    }

    pub(super) fn requested_touch_mode(&self) -> TouchMode {
        if !self.touch_drawing() {
            return TouchMode::Navigate;
        }
        if self
            .root()
            .and_downcast::<RnAppWindow>()
            .is_some_and(|window| window.allow_multitouch())
            && self.engine_ref().current_pen_style_w_override() == PenStyle::Brush
        {
            TouchMode::Multi
        } else {
            TouchMode::Single
        }
    }

    pub(super) fn writing_region(&self) -> graphene::Rect {
        let bounds = self.visible_touch_bounds();
        let window = self.root().and_downcast::<RnAppWindow>();
        let right_handed = window.as_ref().is_none_or(|window| window.righthanded());
        let profile = window
            .and_then(|window| window.app().app_settings())
            .map(|settings| (
                settings.double("writing-region-width") as f32,
                settings.double("writing-region-height") as f32,
                settings.double("writing-palm-offset-x") as f32,
            ));
        let (width, height, palm_offset) = profile
            .filter(|(width, height, _)| *width >= 420.0 && *height >= 180.0)
            .unwrap_or(((bounds.width() * 0.9).min(660.0), (bounds.height() * 0.64).min(250.0), 0.0));
        let (width, height) = (width.min(bounds.width()), height.min(bounds.height()));
        let anchor = self.imp().writing_anchor.get().unwrap_or_else(|| {
            graphene::Point::new(
                bounds.x() + bounds.width() * 0.5,
                bounds.y() + bounds.height() * 0.5,
            )
        });
        let palm_side = if palm_offset > 0.0 {
            (palm_offset - (palm_offset * 0.35).max(20.0)).clamp(10.0, 170.0)
        } else {
            125.0
        }.min(width * 0.5);
        let before = if right_handed { width - palm_side } else { palm_side };
        graphene::Rect::new(
            (anchor.x() - before).clamp(bounds.x(), bounds.x() + (bounds.width() - width)),
            (anchor.y() - height * 0.5).clamp(bounds.y(), bounds.y() + (bounds.height() - height)),
            width,
            height,
        )
    }

    fn is_next_line_touch(&self, point: graphene::Point) -> bool {
        let Some(anchor) = self.imp().writing_anchor.get() else {
            return false;
        };
        let right_handed = self.root().and_downcast::<RnAppWindow>()
            .is_none_or(|window| window.righthanded());
        self.visible_touch_bounds().contains_point(&point)
            && super::touch::is_next_line(
                point.x() - anchor.x(),
                point.y() - anchor.y(),
                right_handed,
            )
    }

    fn visible_touch_bounds(&self) -> graphene::Rect {
        let canvas = graphene::Rect::new(0.0, 0.0, self.width() as f32, self.height() as f32);
        self.parent()
            .and_then(|viewport| viewport.compute_bounds(self))
            .and_then(|viewport| canvas.intersection(&viewport))
            .unwrap_or(canvas)
    }
}

fn cancel_touch_stroke(canvas: &RnCanvas) {
    canvas.enable_drawing_cursor(false);
    let (_, flags) = canvas.engine_mut().handle_pen_event(
        PenEvent::Cancel, None, Instant::now(),
    );
    canvas.emit_handle_widget_flags(flags);
}

fn touch_canvas_position(
    canvas: &RnCanvas,
    event: &gdk::Event,
    x: f64,
    y: f64,
) -> Option<graphene::Point> {
    let native = Native::for_surface(&event.surface()?)?;
    let (surface_x, surface_y) = native.surface_transform();
    native.compute_point(
        canvas,
        &graphene::Point::new((x - surface_x) as f32, (y - surface_y) as f32),
    )
}

fn event_is_stylus(event: &gdk::Event) -> bool {
    // As in gtk4 'gtkgesturestylus.c:106' we detect if the pointer is a stylus when it has a device tool
    event.device_tool().is_some()
}

pub(super) fn retrieve_pointer_elements(
    canvas: &RnCanvas,
    now: Instant,
    event: &gdk::Event,
    backlog_policy: BacklogPolicy,
) -> Option<Vec<(Element, Instant)>> {
    // Retrieve the transform directly from the event, just like in `gtkgesturestylus.c`'s `get_backlog()`
    let event_native = Native::for_surface(&event.surface()?)?;
    let (surface_trans_x, surface_trans_y) = event_native.surface_transform();
    // retrieving the pressure only works when the event has a device tool (== is a stylus),
    // else we get SIGSEGV when trying to access (TODO: report this to gtk-rs)
    let is_stylus = event_is_stylus(event);
    let event_time = event.time();

    let mut elements = Vec::with_capacity(1);

    // Transforms the pos given in surface coordinate space to the canvas document coordinate space
    let transform_pos = |pos: na::Vector2<f64>| -> na::Vector2<f64> {
        event_native
            .compute_point(
                canvas,
                &graphene::Point::from_na_vec(pos - na::vector![surface_trans_x, surface_trans_y]),
            )
            .map(|p| {
                (canvas.engine_ref().camera.transform().inverse()
                    * na::point![p.x() as f64, p.y() as f64])
                .coords
            })
            .unwrap()
    };

    if event.event_type() == gdk::EventType::MotionNotify
        && backlog_policy != BacklogPolicy::Disable
    {
        let mut prev_delta = Duration::ZERO;

        let mut entries = vec![];
        for entry in event.history().into_iter().rev() {
            let available_axes = entry.flags();
            if !(available_axes.contains(gdk::AxisFlags::X)
                && available_axes.contains(gdk::AxisFlags::Y))
            {
                continue;
            }

            let entry_delta = Duration::from_millis(event_time.saturating_sub(entry.time()) as u64);
            let Some(entry_time) = now.checked_sub(entry_delta) else {
                continue;
            };

            if let BacklogPolicy::Limit(delta_limit) = backlog_policy {
                // We go back in time, so `entry_delta` will increase
                //
                // If the backlog input rate is higher than the limit, filter it out
                if entry_delta.saturating_sub(prev_delta) < delta_limit {
                    continue;
                }
            }
            prev_delta = entry_delta;

            let axes = entry.axes();
            let pos = transform_pos(na::vector![
                axes[crate::utils::axis_use_idx(gdk::AxisUse::X)],
                axes[crate::utils::axis_use_idx(gdk::AxisUse::Y)]
            ]);
            let pressure = if is_stylus {
                axes[crate::utils::axis_use_idx(gdk::AxisUse::Pressure)]
            } else {
                Element::PRESSURE_DEFAULT
            };

            entries.push((Element::new(pos, pressure), entry_time));
        }

        elements.extend(entries.into_iter().rev());
    }

    let pos = event
        .position()
        .map(|(x, y)| transform_pos(na::vector![x, y]))?;

    let pressure = if is_stylus {
        event.axis(gdk::AxisUse::Pressure).unwrap()
    } else {
        Element::PRESSURE_DEFAULT
    };

    elements.push((Element::new(pos, pressure), now));

    Some(elements)
}

pub(crate) fn retrieve_button_shortcut_key(
    gdk_button: u32,
    is_stylus: bool,
) -> Option<ShortcutKey> {
    match (is_stylus, gdk_button) {
        (_, gdk::BUTTON_PRIMARY) => None,
        (false, gdk::BUTTON_SECONDARY) => Some(ShortcutKey::MouseSecondaryButton),
        (true, gdk::BUTTON_SECONDARY) => Some(ShortcutKey::StylusPrimaryButton),
        (true, gdk::BUTTON_MIDDLE) => Some(ShortcutKey::StylusSecondaryButton),
        (_, _) => None,
    }
}

pub(crate) fn retrieve_modifier_keys(modifier: gdk::ModifierType) -> HashSet<ModifierKey> {
    let mut keys = HashSet::new();

    if modifier.contains(gdk::ModifierType::SHIFT_MASK) {
        keys.insert(ModifierKey::KeyboardShift);
    }
    if modifier.contains(gdk::ModifierType::CONTROL_MASK) {
        keys.insert(ModifierKey::KeyboardCtrl);
    }
    if modifier.contains(gdk::ModifierType::ALT_MASK) {
        keys.insert(ModifierKey::KeyboardAlt);
    }

    keys
}

fn retrieve_pen_mode(event: &gdk::Event) -> Option<PenMode> {
    let device_tool = event.device_tool()?;
    match device_tool.tool_type() {
        gdk::DeviceToolType::Pen => Some(PenMode::Pen),
        gdk::DeviceToolType::Eraser => Some(PenMode::Eraser),
        _ => None,
    }
}

pub(crate) fn retrieve_keyboard_shortcut_key(
    gdk_key: gdk::Key,
    modifier: gdk::ModifierType,
) -> Option<ShortcutKey> {
    match gdk_key {
        gdk::Key::space if modifier.contains(gdk::ModifierType::CONTROL_MASK) => {
            Some(ShortcutKey::KeyboardCtrlSpace)
        }
        _ => None,
    }
}

pub(crate) fn retrieve_keyboard_key(gdk_key: gdk::Key) -> KeyboardKey {
    if let Some(keychar) = gdk_key.to_unicode() {
        KeyboardKey::Unicode(keychar).filter_convert_unicode_control_chars()
    } else {
        // Mapping based on https://developer.mozilla.org/en-US/docs/Web/API/UI_Events/Keyboard_event_key_values
        match gdk_key {
            gdk::Key::BackSpace => KeyboardKey::BackSpace,
            gdk::Key::Tab => KeyboardKey::HorizontalTab,
            gdk::Key::KP_Tab => KeyboardKey::HorizontalTab,
            gdk::Key::ISO_Left_Tab => KeyboardKey::HorizontalTab,
            gdk::Key::Linefeed => KeyboardKey::Linefeed,
            gdk::Key::Return => KeyboardKey::CarriageReturn,
            gdk::Key::KP_Enter => KeyboardKey::CarriageReturn,
            gdk::Key::ISO_Enter => KeyboardKey::CarriageReturn,
            gdk::Key::_3270_Enter => KeyboardKey::CarriageReturn,
            gdk::Key::Escape => KeyboardKey::Escape,
            gdk::Key::Delete => KeyboardKey::Delete,
            gdk::Key::KP_Delete => KeyboardKey::Delete,
            gdk::Key::Down => KeyboardKey::NavDown,
            gdk::Key::KP_Down => KeyboardKey::NavDown,
            gdk::Key::Up => KeyboardKey::NavUp,
            gdk::Key::KP_Up => KeyboardKey::NavUp,
            gdk::Key::Left => KeyboardKey::NavLeft,
            gdk::Key::KP_Left => KeyboardKey::NavLeft,
            gdk::Key::Right => KeyboardKey::NavRight,
            gdk::Key::KP_Right => KeyboardKey::NavRight,
            gdk::Key::Shift_L => KeyboardKey::ShiftLeft,
            gdk::Key::Shift_R => KeyboardKey::ShiftRight,
            gdk::Key::Control_L => KeyboardKey::CtrlLeft,
            gdk::Key::Control_R => KeyboardKey::CtrlRight,
            gdk::Key::Home => KeyboardKey::Home,
            gdk::Key::KP_Home => KeyboardKey::Home,
            gdk::Key::End => KeyboardKey::End,
            gdk::Key::KP_End => KeyboardKey::End,
            _ => KeyboardKey::Unsupported,
        }
    }
}
