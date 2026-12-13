//! Fixed-size sheet edits. Objects that cross a page boundary belong to the
//! sheet containing their center, so a single stroke is never split or copied twice.
use crate::{Document, Engine, WidgetFlags, document::EmbeddedAttachment};
use rnote_compose::{penevent::PenEvent, shapes::Shapeable};
use std::time::Instant;

/// Page indices are zero-based. A move's destination is its final index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageEdit {
    MoveTo(usize),
    Duplicate,
    Delete,
}

/// Only page edits need document metadata in the stroke history. Do not revert
/// unrelated preferences such as the paper color when undoing a move.
#[derive(Debug, Clone)]
pub(crate) struct PageState {
    count: usize,
    pages_before_reformat: Option<usize>,
    titles: Vec<String>,
    attachments: Vec<EmbeddedAttachment>,
}

impl PageState {
    pub(super) fn capture(doc: &Document) -> Self {
        Self {
            count: doc.fixed_page_count().expect("fixed-size page edit"),
            pages_before_reformat: doc.pages_before_reformat,
            titles: doc.imported_page_titles.clone(),
            attachments: doc.embedded_attachments.clone(),
        }
    }

    pub(crate) fn restore(&self, doc: &mut Document) {
        if doc.fixed_page_count().is_some() {
            doc.height = self.count as f64 * doc.config.format.height();
            doc.pages_before_reformat = self.pages_before_reformat;
        } else {
            // The user switched to a growing layout after this edit.
            doc.added_page_rows = (0..self.count).collect();
        }
        doc.imported_page_titles.clone_from(&self.titles);
        doc.embedded_attachments.clone_from(&self.attachments);
    }
}

impl PageEdit {
    /// Destination of an existing object, excluding the extra copy.
    fn destination(self, source: usize, old: usize) -> Option<usize> {
        match self {
            Self::MoveTo(to) if old == source => Some(to),
            Self::MoveTo(to) if source < old && old <= to => Some(old - 1),
            Self::MoveTo(to) if to <= old && old < source => Some(old + 1),
            Self::Duplicate if old > source => Some(old + 1),
            Self::Delete if old == source => None,
            Self::Delete if old > source => Some(old - 1),
            _ => Some(old),
        }
    }
}

impl Engine {
    /// Edit a sheet and return the index to reveal. Ignore stale requests from
    /// an old page list, growing layouts, and removal of the only sheet.
    pub fn edit_page(&mut self, source: usize, edit: PageEdit) -> Option<(usize, WidgetFlags)> {
        let count = self.document.fixed_page_count()?;
        if source >= count {
            return None;
        }
        let (target, new_count) = match edit {
            PageEdit::MoveTo(to) if to < count && to != source => (to, count),
            PageEdit::Duplicate => (source + 1, count.checked_add(1)?),
            PageEdit::Delete if count > 1 => (source.min(count - 2), count - 1),
            _ => return None,
        };

        let now = Instant::now();
        let (_, mut flags) = self.handle_pen_event(PenEvent::Cancel, None, now);
        let before = PageState::capture(&self.document);
        let height = self.document.config.format.height();
        let origin = self.document.y;
        // Use drawing order so copies keep their stacking order within each layer.
        for key in self.store.stroke_keys_as_rendered() {
            let Some(stroke) = self.store.get_stroke_ref(key) else {
                continue;
            };
            let y = (stroke.bounds().center().y - origin) / height;
            if !(0.0..count as f64).contains(&y) {
                continue;
            }
            let old = y.floor() as usize;
            if edit == PageEdit::Duplicate && old == source {
                let copy = self.store.duplicate_stroke_in_layer(key);
                self.store
                    .translate_strokes(&[copy], na::vector![0., height]);
                self.store.update_geometry_for_stroke(copy);
            } else if let Some(new) = edit.destination(source, old) {
                if new != old {
                    let delta = na::vector![0., (new as f64 - old as f64) * height];
                    self.store.translate_strokes(&[key], delta);
                    self.store.update_geometry_for_stroke(key);
                }
            } else {
                self.store.set_trashed(key, true);
            }
        }

        let doc = &mut self.document;
        if !doc.imported_page_titles.is_empty() {
            let mut titles = Vec::new();
            let mut place = |index: usize, title: &str| {
                if !title.is_empty() {
                    if index >= titles.len() {
                        titles.resize(index + 1, String::new());
                    }
                    titles[index] = title.to_owned();
                }
            };
            for (old, title) in doc.imported_page_titles.iter().enumerate() {
                if let Some(new) = edit.destination(source, old) {
                    place(new, title);
                }
                if edit == PageEdit::Duplicate && old == source {
                    place(target, title);
                }
            }
            doc.imported_page_titles = titles;
        }
        doc.embedded_attachments = before
            .attachments
            .iter()
            .filter_map(|attachment| {
                let page = edit.destination(source, attachment.page)?;
                Some(EmbeddedAttachment {
                    page,
                    ..attachment.clone()
                })
            })
            .collect();
        if edit == PageEdit::Duplicate {
            doc.embedded_attachments.extend(
                before
                    .attachments
                    .iter()
                    .filter(|a| a.page == source)
                    .map(|a| EmbeddedAttachment {
                        page: target,
                        ..a.clone()
                    }),
            );
        }
        doc.embedded_attachments.sort_by_key(|a| a.page);
        doc.height = new_count as f64 * height;
        doc.pages_before_reformat = None;
        flags |= self.finish_page_edit(before);
        Some((target, flags))
    }

    /// Explicit trim from the page menu. A sheet with a title or an embedded
    /// file is not blank even when it has no ink or other rendered content.
    pub fn trim_empty_pages(&mut self) -> WidgetFlags {
        let Some(count) = self.document.fixed_page_count() else {
            return WidgetFlags::default();
        };
        let before = PageState::capture(&self.document);
        let titled = before.titles.iter().rposition(|title| !title.is_empty());
        let attached = before.attachments.iter().map(|a| a.page).max();
        let keep = titled
            .max(attached)
            .map_or(1, |page| page.saturating_add(1).min(count));

        self.document.pages_before_reformat = None;
        let mut flags = self.resize_to_include_content(keep);
        if self.document.fixed_page_count() != Some(count) {
            flags |= self.finish_page_edit(before);
        }
        flags
    }

    pub(super) fn finish_page_edit(&mut self, before: PageState) -> WidgetFlags {
        let after = PageState::capture(&self.document);
        let mut flags = self.store.record_page_edit(before, after)
            | self.current_pen_update_state()
            | self.update_rendering_current_viewport();
        flags.store_modified = true;
        flags.resize = true;
        flags.redraw = true;
        flags.refresh_ui = true;
        flags
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        document::Layout,
        engine::EngineSnapshot,
        store::chrono_comp::StrokeLayer,
        strokes::{BrushStroke, Stroke},
    };
    use rnote_compose::{Style, penpath::Element};

    fn notebook() -> Engine {
        let mut engine = Engine::default();
        let _ = engine.set_doc_layout(Layout::FixedSize);
        let h = engine.document.config.format.height();
        engine.document.height = h * 3.;
        for (page, name) in ["Marsh", "Lake", "Wood"].into_iter().enumerate() {
            engine.document.imported_page_titles.push(name.into());
            engine
                .document
                .embedded_attachments
                .push(EmbeddedAttachment {
                    page,
                    name: format!("{name}.txt"),
                    data: "YWJj".into(),
                });
            let start = Element::new(na::vector![20. + page as f64, page as f64 * h + 30.], 1.);
            engine.store.insert_stroke(
                Stroke::BrushStroke(BrushStroke::new(start, Style::Smooth(Default::default()))),
                Some(StrokeLayer::UserLayer(7)),
            );
        }
        let _ = engine.record(Instant::now());
        engine
    }

    fn assert_order(engine: &Engine, order: &[usize]) {
        let doc = &engine.document;
        let h = doc.config.format.height();
        let snapshot = engine.take_snapshot();
        assert_eq!(doc.fixed_page_count(), Some(order.len()));
        assert_eq!(doc.imported_page_titles.len(), order.len());
        assert_eq!(doc.embedded_attachments.len(), order.len());
        assert_eq!(snapshot.stroke_components.len(), order.len());
        for (i, &old) in order.iter().enumerate() {
            let title = ["Marsh", "Lake", "Wood"][old];
            assert_eq!(doc.imported_page_titles[i], title);
            let file = &doc.embedded_attachments[i];
            assert_eq!(file.page, i);
            assert_eq!(file.name, format!("{title}.txt"));
            assert_eq!(file.data.as_ref(), "YWJj");
            let pos = na::vector![20. + old as f64, i as f64 * h + 30.];
            let (key, _) = snapshot.stroke_components.iter().find(|(_, stroke)| {
                matches!(stroke.as_ref(), Stroke::BrushStroke(brush) if (brush.path.start.pos - pos).norm() < 0.02)
            }).unwrap();
            assert_eq!(
                snapshot.chrono_components[key].layer,
                StrokeLayer::UserLayer(7)
            );
        }
    }

    #[test]
    fn trimming_keeps_metadata_only_sheets_and_can_be_undone() {
        let mut engine = Engine::default();
        let _ = engine.set_doc_layout(Layout::FixedSize);
        engine.document.height = 5. * engine.document.config.format.height();
        engine.document.imported_page_titles = vec![String::new(), "Survey".into()];
        engine
            .document
            .embedded_attachments
            .push(EmbeddedAttachment {
                page: 3,
                name: "Logs.txt".into(),
                data: "YWJj".into(),
            });
        assert!(engine.trim_empty_pages().store_modified);
        assert_eq!(engine.document.fixed_page_count(), Some(4));
        assert!(!engine.trim_empty_pages().store_modified);
        let _ = engine.undo(Instant::now());
        assert_eq!(engine.document.fixed_page_count(), Some(5));
        let _ = engine.redo(Instant::now());
        assert_eq!(engine.document.fixed_page_count(), Some(4));
        assert_eq!(engine.document.embedded_attachments[0].page, 3);
        let _ = engine.edit_page(3, PageEdit::Delete).unwrap();
        assert!(engine.trim_empty_pages().store_modified);
        assert_eq!(engine.document.fixed_page_count(), Some(2));
        let _ = engine.undo(Instant::now());
        let _ = engine.undo(Instant::now());
        assert_eq!(engine.document.fixed_page_count(), Some(4));
        assert_eq!(engine.document.imported_page_titles[1], "Survey");
        assert_eq!(engine.document.embedded_attachments[0].page, 3);
    }

    #[test]
    fn ink_titles_layers_and_files_travel_together_through_history_and_native_save() {
        let mut engine = notebook();
        let now = Instant::now();
        for (page, edit, expected, focus) in [
            (0, PageEdit::MoveTo(2), &[1, 2, 0][..], 2),
            (1, PageEdit::Duplicate, &[1, 2, 2, 0], 2),
            (2, PageEdit::MoveTo(0), &[2, 1, 2, 0], 0),
            (1, PageEdit::Delete, &[2, 2, 0], 1),
            (2, PageEdit::Delete, &[2, 2], 1),
        ] {
            let (target, flags) = engine.edit_page(page, edit).unwrap();
            assert_eq!(target, focus);
            assert!(flags.store_modified && flags.resize);
            assert_order(&engine, expected);
        }
        let _ = engine.undo(now);
        assert_order(&engine, &[2, 2, 0]);
        let _ = engine.undo(now);
        assert_order(&engine, &[2, 1, 2, 0]);
        let _ = engine.redo(now);
        assert_order(&engine, &[2, 2, 0]);
        let snapshot = futures::executor::block_on(async {
            let bytes = engine
                .save_as_rnote_bytes("pages.rnote".into())
                .await
                .unwrap()
                .unwrap();
            EngineSnapshot::load_from_rnote_bytes(bytes).await.unwrap()
        });
        let mut reopened = Engine::default();
        let _ = reopened.load_snapshot(snapshot);
        assert_order(&reopened, &[2, 2, 0]);
        for _ in 0..4 {
            let _ = engine.undo(now);
        }
        assert_order(&engine, &[0, 1, 2]);
    }

    #[test]
    fn blank_page_history_survives_ink_and_rejects_invalid_requests() {
        let mut engine = Engine::default();
        let now = Instant::now();
        let _ = engine.set_doc_layout(Layout::FixedSize);
        assert!(engine.edit_page(0, PageEdit::Delete).is_none());
        assert!(engine.edit_page(0, PageEdit::MoveTo(0)).is_none());
        assert!(engine.edit_page(1, PageEdit::Duplicate).is_none());
        assert!(engine.edit_page(0, PageEdit::MoveTo(1)).is_none());
        let _ = engine.append_notebook_page();
        let _ = engine.edit_page(0, PageEdit::Duplicate).unwrap();
        assert_eq!(engine.document.fixed_page_count(), Some(3));
        let start = Element::new(na::vector![30., 30.], 1.);
        let plain = engine.begin_touch_brush(start, now, false).unwrap();
        let _ = engine.commit_touch_brush(plain, None, now);
        let _ = engine.undo(now);
        assert_eq!(engine.document.fixed_page_count(), Some(3));
        assert_eq!(engine.take_snapshot().stroke_components.len(), 0);
        let _ = engine.undo(now);
        assert_eq!(engine.document.fixed_page_count(), Some(2));
        let _ = engine.undo(now);
        assert_eq!(engine.document.fixed_page_count(), Some(1));
        let _ = engine.redo(now);
        assert_eq!(engine.document.fixed_page_count(), Some(2));
        let _ = engine.edit_page(1, PageEdit::Delete).unwrap();
        assert!(!engine.can_redo());
        let _ = engine.undo(now);
        assert_eq!(engine.document.fixed_page_count(), Some(2));
        let _ = engine.set_doc_layout(Layout::Infinite);
        assert!(engine.edit_page(0, PageEdit::Duplicate).is_none());
    }
}
