use super::{RnCanvas, input::retrieve_pointer_elements, touch::TouchPhase};
use gtk4::{gdk, glib, prelude::*, subclass::prelude::*};
use rnote_compose::penpath::Element;
use rnote_engine::{
    Engine,
    pens::{brush::TouchBrushStroke, penholder::BacklogPolicy},
};
use std::{collections::BTreeMap, time::{Duration, Instant}};

#[derive(Debug)]
struct ContactStroke {
    brush: TouchBrushStroke,
    began: Instant,
    last_motion: Instant,
    last_position: Element,
    checked: bool,
}

#[derive(Debug, Default)]
pub(super) struct MultiBrush {
    strokes: BTreeMap<usize, ContactStroke>,
}

impl MultiBrush {
    pub(super) fn contains(&self, sequence: usize) -> bool {
        self.strokes.contains_key(&sequence)
    }

    pub(super) fn draw(&self, snapshot: &gtk4::Snapshot, engine: &Engine) -> anyhow::Result<()> {
        for stroke in self.strokes.values() {
            engine.draw_touch_brush(&stroke.brush, snapshot)?;
        }
        Ok(())
    }
}

impl RnCanvas {
    pub(super) fn shape_assist_enabled(&self) -> bool {
        self.root().and_downcast::<crate::RnAppWindow>()
            .and_then(|window| window.app().app_settings())
            .is_some_and(|settings| settings.boolean("hold-to-shape"))
    }

    fn watch_shape_hold(&self, sequence: usize, began: Instant) {
        let canvas = self.downgrade();
        glib::timeout_add_local(Duration::from_millis(50), move || {
            let Some(canvas) = canvas.upgrade() else {
                return glib::ControlFlow::Break;
            };
            let zoom = canvas.engine_ref().camera.total_zoom();
            let snapped = {
                let mut state = canvas.imp().multi_brush.borrow_mut();
                let Some(stroke) = state.strokes.get_mut(&sequence).filter(|stroke| stroke.began == began) else {
                    return glib::ControlFlow::Break;
                };
                if stroke.checked || stroke.last_motion.elapsed() < Duration::from_millis(400) {
                    return glib::ControlFlow::Continue;
                }
                stroke.checked = true;
                stroke.brush.snap_held_shape(zoom)
            };
            if snapped {
                canvas.queue_draw();
                return glib::ControlFlow::Break;
            }
            glib::ControlFlow::Continue
        });
    }

    pub(super) fn handle_multibrush_event(
        &self,
        event: &gdk::Event,
        sequence: usize,
        phase: TouchPhase,
        ignore_position: bool,
    ) {
        let now = Instant::now();
        let element = (phase != TouchPhase::Cancel && !ignore_position)
            .then(|| retrieve_pointer_elements(self, now, event, BacklogPolicy::Disable))
            .flatten()
            .and_then(|mut elements| elements.pop().map(|(element, _)| element));

        match phase {
            TouchPhase::Begin => {
                let assist = self.shape_assist_enabled();
                if let Some(element) = element
                    && let Some(stroke) = self.engine_ref().begin_touch_brush(element, now, assist)
                {
                    self.imp().multi_brush.borrow_mut().strokes.insert(sequence, ContactStroke {
                        brush: stroke,
                        began: now,
                        last_motion: now,
                        last_position: element,
                        checked: false,
                    });
                    self.grab_focus();
                    if assist {
                        self.watch_shape_hold(sequence, now);
                    }
                }
            }
            TouchPhase::Update => {
                let zoom = self.engine_ref().camera.total_zoom();
                if let Some(element) = element
                    && let Some(stroke) = self.imp().multi_brush.borrow_mut().strokes.get_mut(&sequence)
                {
                    if (element.pos - stroke.last_position.pos).norm() * zoom >= 6.0 {
                        stroke.last_motion = now;
                        stroke.last_position = element;
                        stroke.checked = false;
                    }
                    stroke.brush.update(element, now);
                }
            }
            TouchPhase::End | TouchPhase::Cancel => {
                let stroke = self.imp().multi_brush.borrow_mut().strokes.remove(&sequence);
                if phase == TouchPhase::End
                    && let Some(stroke) = stroke
                {
                    let flags = self.engine_mut().commit_touch_brush(stroke.brush, element, now);
                    self.emit_handle_widget_flags(flags);
                }
            }
        }
        self.queue_draw();
    }
}
