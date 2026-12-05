use super::{RnCanvas, input::retrieve_pointer_elements, touch::TouchPhase};
use gtk4::{gdk, prelude::*, subclass::prelude::*};
use rnote_engine::{
    Engine,
    pens::{brush::TouchBrushStroke, penholder::BacklogPolicy},
};
use std::{collections::BTreeMap, time::Instant};

#[derive(Debug, Default)]
pub(super) struct MultiBrush {
    strokes: BTreeMap<usize, TouchBrushStroke>,
}

impl MultiBrush {
    pub(super) fn draw(&self, snapshot: &gtk4::Snapshot, engine: &Engine) -> anyhow::Result<()> {
        for stroke in self.strokes.values() {
            engine.draw_touch_brush(stroke, snapshot)?;
        }
        Ok(())
    }
}

impl RnCanvas {
    pub(super) fn handle_multibrush_event(
        &self,
        event: &gdk::Event,
        sequence: usize,
        phase: TouchPhase,
    ) {
        let now = Instant::now();
        let element = (phase != TouchPhase::Cancel)
            .then(|| retrieve_pointer_elements(self, now, event, BacklogPolicy::Disable))
            .flatten()
            .and_then(|mut elements| elements.pop().map(|(element, _)| element));

        match phase {
            TouchPhase::Begin => {
                let stroke = element.and_then(|element| self.engine_ref().begin_touch_brush(element, now));
                if let Some(stroke) = stroke {
                    self.imp().multi_brush.borrow_mut().strokes.insert(sequence, stroke);
                    self.grab_focus();
                }
            }
            TouchPhase::Update => {
                if let Some(element) = element
                    && let Some(stroke) = self.imp().multi_brush.borrow_mut().strokes.get_mut(&sequence)
                {
                    stroke.update(element, now);
                }
            }
            TouchPhase::End | TouchPhase::Cancel => {
                let stroke = self.imp().multi_brush.borrow_mut().strokes.remove(&sequence);
                if phase == TouchPhase::End
                    && let Some(stroke) = stroke
                {
                    let flags = self.engine_mut().commit_touch_brush(stroke, element, now);
                    self.emit_handle_widget_flags(flags);
                }
            }
        }
        self.queue_draw();
    }
}
