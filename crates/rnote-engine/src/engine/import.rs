// Imports
use super::StrokeContent;
use crate::document::Layout;
use crate::engine_view_mut;
use crate::pens::Pen;
use crate::pens::PenStyle;
use crate::store::StrokeKey;
use crate::store::chrono_comp::StrokeLayer;
use crate::strokes::{BitmapImage, Stroke, VectorImage};
use crate::strokes::{Resize, resize::ImageSizeOption, resize::calculate_resize_ratio};
use crate::{Engine, WidgetFlags};
use futures::channel::oneshot;
use rnote_compose::ext::Vector2Ext;
use rnote_compose::shapes::Shapeable;
use rnote_compose::transform::Transformable;
use serde::{Deserialize, Serialize};
use std::ops::Range;
use std::time::Instant;
use tracing::error;

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, num_derive::FromPrimitive, num_derive::ToPrimitive,
)]
#[serde(rename = "pdf_import_pages_type")]
pub enum PdfImportPagesType {
    #[serde(rename = "bitmap")]
    Bitmap = 0,
    #[serde(rename = "vector")]
    Vector,
}

impl Default for PdfImportPagesType {
    fn default() -> Self {
        Self::Vector
    }
}

impl TryFrom<u32> for PdfImportPagesType {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        num_traits::FromPrimitive::from_u32(value).ok_or_else(|| {
            anyhow::anyhow!(
                "PdfImportPagesType try_from::<u32>() for value {} failed",
                value
            )
        })
    }
}

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, num_derive::FromPrimitive, num_derive::ToPrimitive,
)]
#[serde(rename = "pdf_import_page_spacing")]
pub enum PdfImportPageSpacing {
    #[serde(rename = "continuous")]
    Continuous = 0,
    #[serde(rename = "one_per_document_page")]
    OnePerDocumentPage,
    #[serde(rename = "facing_pages")]
    FacingPages,
}

/// Places imported pages in left-to-right pairs, then advances by the taller page.
#[derive(Default)]
pub(crate) struct FacingPages {
    left_size: Option<na::Vector2<f64>>,
    y_offset: f64,
}

impl FacingPages {
    pub(crate) fn place(&mut self, size: na::Vector2<f64>, gap: f64) -> na::Vector2<f64> {
        let y = self.y_offset;
        if let Some(left) = self.left_size.take() {
            self.y_offset += left.y.max(size.y) + gap;
            na::vector![left.x + gap, y]
        } else {
            self.left_size = Some(size);
            na::vector![0.0, y]
        }
    }
}

#[cfg(test)]
mod layout_tests {
    use super::FacingPages;

    #[test]
    fn adjusted_pdf_places_mixed_sizes_on_separate_sheets() {
        use super::{PdfImportPagesType, PdfImportPrefs};
        use crate::Engine;
        use futures::executor::block_on;
        use rnote_compose::shapes::Shapeable;

        let pdf = cairo::PdfSurface::for_stream(200.0, 100.0, Vec::<u8>::new()).unwrap();
        let context = cairo::Context::new(&pdf).unwrap();
        for height in [100.0, 280.0, 140.0] {
            pdf.set_size(200.0, height).unwrap();
            context.show_page().unwrap();
        }
        drop(context);
        let bytes = pdf
            .finish_output_stream()
            .unwrap()
            .downcast::<Vec<u8>>()
            .unwrap();
        for pages_type in [PdfImportPagesType::Vector, PdfImportPagesType::Bitmap] {
            let mut engine = Engine::default();
            let prefs = PdfImportPrefs {
                pages_type,
                adjust_document: true,
                bitmap_scalefactor: 0.25,
                ..Default::default()
            };
            let pages = block_on(engine.generate_pdf_pages_with_prefs(
                bytes.to_vec(),
                na::vector![25.0, 90.0],
                None,
                None,
                prefs,
            ))
            .unwrap()
            .unwrap();
            let _ = engine.import_generated_content(pages, true);
            assert_eq!(engine.document.fixed_page_count(), Some(3));
            let height = engine.document.config.format.height();
            let strokes = engine
                .store
                .get_strokes_arc(&engine.store.stroke_keys_as_rendered());
            assert_eq!(strokes.len(), 3);
            for (i, stroke) in strokes.iter().enumerate() {
                let y = i as f64 * height;
                assert!((stroke.bounds().mins.y - y).abs() < 0.001);
                assert!(stroke.bounds().maxs.y <= y + height + 0.001);
            }
        }
    }

    #[test]
    fn facing_pages_use_left_width_and_tallest_page_in_each_pair() {
        let mut layout = FacingPages::default();
        assert_eq!(layout.place(na::vector![100.0, 150.0], 10.0), na::vector![0.0, 0.0]);
        assert_eq!(layout.place(na::vector![80.0, 200.0], 10.0), na::vector![110.0, 0.0]);
        assert_eq!(layout.place(na::vector![200.0, 100.0], 10.0), na::vector![0.0, 210.0]);
    }
}

impl Default for PdfImportPageSpacing {
    fn default() -> Self {
        Self::Continuous
    }
}

impl TryFrom<u32> for PdfImportPageSpacing {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        num_traits::FromPrimitive::from_u32(value).ok_or_else(|| {
            anyhow::anyhow!(
                "PdfImportPageSpacing try_from::<u32>() for value {} failed",
                value
            )
        })
    }
}

/// Pdf import preferences.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename = "pdf_import_prefs")]
pub struct PdfImportPrefs {
    /// Pdf page width in percentage to the format width.
    #[serde(rename = "page_width_perc")]
    pub page_width_perc: f64,
    /// Pdf page spacing.
    #[serde(rename = "page_spacing")]
    pub page_spacing: PdfImportPageSpacing,
    /// Pdf pages import type.
    #[serde(rename = "pages_type")]
    pub pages_type: PdfImportPagesType,
    /// The scalefactor when importing as bitmap image
    #[serde(rename = "bitmap_scalefactor")]
    pub bitmap_scalefactor: f64,
    /// Whether the document layout should be adjusted to the Pdf
    #[serde(rename = "adjust_document")]
    pub adjust_document: bool,
}

impl Default for PdfImportPrefs {
    fn default() -> Self {
        Self {
            pages_type: PdfImportPagesType::default(),
            page_width_perc: 50.0,
            page_spacing: PdfImportPageSpacing::default(),
            bitmap_scalefactor: 1.8,
            adjust_document: false,
        }
    }
}

/// Xournal++ `.xopp` file import preferences.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename = "xopp_import_prefs")]
pub struct XoppImportPrefs {
    /// Import DPI.
    #[serde(rename = "pages_type")]
    pub dpi: f64,
}

impl Default for XoppImportPrefs {
    fn default() -> Self {
        Self { dpi: 96.0 }
    }
}

/// Import preferences.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default, rename = "import_prefs")]
pub struct ImportPrefs {
    /// Pdf import preferences
    #[serde(rename = "pdf_import_prefs")]
    pub pdf_import_prefs: PdfImportPrefs,
    /// Xournal++ `.xopp` file import preferences
    #[serde(rename = "xopp_import_prefs")]
    pub xopp_import_prefs: XoppImportPrefs,
}

impl Engine {
    /// Generate a vectorimage from the bytes.
    ///
    /// The bytes are expected to be from a valid UTF-8 encoded Svg string.
    pub fn generate_vectorimage_from_bytes(
        &self,
        pos: na::Vector2<f64>,
        bytes: Vec<u8>,
        respect_borders: bool,
    ) -> oneshot::Receiver<anyhow::Result<VectorImage>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<VectorImage>>();

        let resize_struct = Resize {
            width: self.document.config.format.width(),
            height: self.document.config.format.height(),
            layout_fixed_width: self.document.config.layout.is_fixed_width(),
            max_viewpoint: Some(self.camera.viewport().maxs),
            restrain_to_viewport: true,
            respect_borders,
        };
        rayon::spawn(move || {
            let result = || -> anyhow::Result<VectorImage> {
                let svg_str = String::from_utf8(bytes)?;

                VectorImage::from_svg_str(
                    &svg_str,
                    pos,
                    ImageSizeOption::ResizeImage(resize_struct),
                )
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver while generating VectorImage from bytes failed. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Generate a bitmapimage for the bytes.
    ///
    /// The bytes are expected to be from a valid bitmap image (Png/Jpeg).
    pub fn generate_bitmapimage_from_bytes(
        &self,
        pos: na::Vector2<f64>,
        bytes: Vec<u8>,
        respect_borders: bool,
    ) -> oneshot::Receiver<anyhow::Result<BitmapImage>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<BitmapImage>>();

        let resize_struct = Resize {
            width: self.document.config.format.width(),
            height: self.document.config.format.height(),
            layout_fixed_width: self.document.config.layout.is_fixed_width(),
            max_viewpoint: Some(self.camera.viewport().maxs),
            restrain_to_viewport: true,
            respect_borders,
        };
        rayon::spawn(move || {
            let result = || -> anyhow::Result<BitmapImage> {
                BitmapImage::from_image_bytes(
                    &bytes,
                    pos,
                    ImageSizeOption::ResizeImage(resize_struct),
                )
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver while generating BitmapImage from bytes failed. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Generate image strokes for each page for the bytes.
    ///
    /// The bytes are expected to be from a valid Pdf.
    ///
    /// Note: `insert_pos` does not have an effect when the `adjust_document` import pref is set true.
    #[allow(clippy::type_complexity)]
    pub fn generate_pdf_pages_from_bytes(
        &self,
        bytes: Vec<u8>,
        insert_pos: na::Vector2<f64>,
        page_range: Option<Range<usize>>,
        password: Option<String>,
    ) -> oneshot::Receiver<anyhow::Result<Vec<(Stroke, Option<StrokeLayer>)>>> {
        let prefs = self.config.read().import_prefs.pdf_import_prefs;
        self.generate_pdf_pages_with_prefs(bytes, insert_pos, page_range, password, prefs)
    }

    /// Use a copy of the options confirmed for this import, independent of other tabs.
    #[allow(clippy::type_complexity)]
    pub fn generate_pdf_pages_with_prefs(
        &self,
        bytes: Vec<u8>,
        insert_pos: na::Vector2<f64>,
        page_range: Option<Range<usize>>,
        password: Option<String>,
        pdf_import_prefs: PdfImportPrefs,
    ) -> oneshot::Receiver<anyhow::Result<Vec<(Stroke, Option<StrokeLayer>)>>> {
        let (oneshot_sender, oneshot_receiver) =
            oneshot::channel::<anyhow::Result<Vec<(Stroke, Option<StrokeLayer>)>>>();
        let format = self.document.config.format;
        let insert_pos = if pdf_import_prefs.adjust_document {
            na::Vector2::<f64>::zeros()
        } else {
            insert_pos
        };

        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<(Stroke, Option<StrokeLayer>)>> {
                use sha2::{Digest, Sha256};
                let digest = Sha256::digest(&bytes).into();
                let start = page_range.as_ref().map_or(0, |range| range.start);
                let origin = |index| super::pdf_overlay::PdfOrigin { digest, index: start + index };
                match pdf_import_prefs.pages_type {
                    PdfImportPagesType::Bitmap => {
                        let bitmapimages = BitmapImage::from_pdf_bytes(
                            &bytes,
                            pdf_import_prefs,
                            insert_pos,
                            page_range,
                            &format,
                            password,
                        )?
                        .into_iter()
                        .enumerate()
                        .map(|(index, mut page)| {
                            page.pdf_origin = Some(origin(index));
                            (Stroke::BitmapImage(page), Some(StrokeLayer::Document))
                        })
                        .collect::<Vec<(Stroke, Option<StrokeLayer>)>>();
                        Ok(bitmapimages)
                    }
                    PdfImportPagesType::Vector => {
                        let vectorimages = VectorImage::from_pdf_bytes(
                            &bytes,
                            pdf_import_prefs,
                            insert_pos,
                            page_range,
                            &format,
                            password,
                        )?
                        .into_iter()
                        .enumerate()
                        .map(|(index, mut page)| {
                            page.pdf_origin = Some(origin(index));
                            (Stroke::VectorImage(page), Some(StrokeLayer::Document))
                        })
                        .collect::<Vec<(Stroke, Option<StrokeLayer>)>>();
                        Ok(vectorimages)
                    }
                }
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver while importing Pdf bytes failed. Receiver already dropped"
                );
            }
        });

        oneshot_receiver
    }

    /// Import the generated strokes into the store.
    pub fn import_generated_content(
        &mut self,
        mut strokes: Vec<(Stroke, Option<StrokeLayer>)>,
        adjust_document: bool,
    ) -> WidgetFlags {
        let mut widget_flags = WidgetFlags::default();
        if strokes.is_empty() {
            return widget_flags;
        }
        let mut minimum_pages = self.document.fixed_page_count().unwrap_or(1);
        let select = !adjust_document;

        // we need to always deselect all strokes. Even tough changing the pen style deselects too, it does only when
        // the pen is actually different.
        let all_strokes = self.store.stroke_keys_as_rendered();
        self.store.set_selected_keys(&all_strokes, false);

        if select {
            widget_flags |= self.change_pen_style(PenStyle::Selector);
        }

        if adjust_document {
            let max_size = strokes
                .iter()
                .map(|(stroke, _)| stroke.bounds().extents())
                .fold(na::Vector2::<f64>::zeros(), |acc, x| acc.maxs(&x));
            // Each page gets one sheet even when the PDF mixes page sizes.
            widget_flags |= self.set_doc_layout(Layout::FixedSize);
            let mut format = self.document.config.format;
            format.set_width(max_size.x);
            format.set_height(max_size.y);
            widget_flags |= self.set_doc_format(format);
            self.document.pages_before_reformat = None;
            minimum_pages = self
                .document
                .fixed_page_count()
                .unwrap_or(1)
                .max(strokes.len());
            for (index, (stroke, _)) in strokes.iter_mut().enumerate() {
                let offset = index as f64 * format.height() - stroke.bounds().mins.y;
                stroke.translate(na::vector![0.0, offset]);
            }
        }

        let inserted = strokes
            .into_iter()
            .map(|(stroke, layer)| self.store.insert_stroke(stroke, layer))
            .collect::<Vec<StrokeKey>>();

        // resize after the strokes are inserted, but before they are set selected
        widget_flags |= self.resize_to_include_content(minimum_pages);
        if select {
            self.store.set_selected_keys(&inserted, true);
        }
        widget_flags |= self.current_pen_update_state();
        widget_flags |= self.store.record(Instant::now());
        widget_flags.resize = true;
        widget_flags.store_modified = true;
        widget_flags.refresh_ui = true;

        widget_flags
    }

    /// Insert at the visible top left without landing in the initial overshoot
    /// outside the paper. Panning into negative space on an infinite canvas
    /// still allows inserting there.
    pub fn default_import_pos(&self) -> na::Vector2<f64> {
        let center = self.camera.viewport().center();
        let min = na::vector![
            if center.x >= 0.0 {
                0.0
            } else {
                self.document.x
            },
            if center.y >= 0.0 {
                0.0
            } else {
                self.document.y
            },
        ];
        self.camera
            .transform()
            .inverse()
            .transform_point(&na::Point2::from(Stroke::IMPORT_OFFSET_DEFAULT))
            .coords
            .maxs(&min)
    }

    /// Insert text.
    pub fn insert_text(&mut self, text: String, pos: Option<na::Vector2<f64>>) -> WidgetFlags {
        let pos = pos.unwrap_or_else(|| self.default_import_pos());
        let mut widget_flags = WidgetFlags::default();

        // we need to always deselect all strokes. Even tough changing the pen style deselects too, but only when the pen is actually changed.
        let all_strokes = self.store.stroke_keys_as_rendered();
        self.store.set_selected_keys(&all_strokes, false);

        widget_flags |= self.change_pen_style(PenStyle::Typewriter);

        if let Pen::Typewriter(typewriter) = self.penholder.current_pen_mut() {
            widget_flags |= typewriter.insert_text(text, pos, &mut engine_view_mut!(self));
        }

        widget_flags |= self.store.record(Instant::now());
        widget_flags.redraw = true;
        widget_flags
    }

    /// Insert the stroke content.
    ///
    /// The data usually comes from the clipboard, drag-and-drop, ..
    pub fn insert_stroke_content(
        &mut self,
        content: StrokeContent,
        pos: na::Vector2<f64>,
        resize: ImageSizeOption,
    ) -> WidgetFlags {
        let mut widget_flags = WidgetFlags::default();

        // we need to always deselect all strokes
        // even though changing the pen style deselects too, but only when the pen is actually different.
        let all_strokes = self.store.stroke_keys_as_rendered();
        self.store.set_selected_keys(&all_strokes, false);
        widget_flags |= self.change_pen_style(PenStyle::Selector);

        // calculate ratio
        let ratio = match resize {
            ImageSizeOption::ResizeImage(resize) => {
                calculate_resize_ratio(resize, content.size().unwrap(), pos)
            }
            _ => 1.0f64,
        };
        let inserted_keys = self.store.insert_stroke_content(content, ratio, pos);

        // re generate view
        self.store.update_geometry_for_strokes(&inserted_keys);
        self.store.regenerate_rendering_in_viewport_threaded(
            self.tasks_tx.clone(),
            false,
            self.camera.viewport(),
            self.camera.image_scale(),
        );

        widget_flags |= self
            .penholder
            .current_pen_update_state(&mut engine_view_mut!(self));

        widget_flags |= self.store.record(Instant::now());
        widget_flags.redraw = true;

        widget_flags
    }
}
