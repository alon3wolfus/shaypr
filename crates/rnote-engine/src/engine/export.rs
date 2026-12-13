// Imports
use super::{Engine, StrokeContent, snapshot::Snapshotable};
use crate::fileformats::rnoteformat::RnoteFile;
use crate::fileformats::{FileFormatSaver, xoppformat};
use anyhow::Context;
use futures::channel::oneshot;
use p2d::bounding_volume::{Aabb, BoundingVolume};
use rayon::prelude::*;
use rnote_compose::SplitOrder;
use rnote_compose::transform::Transformable;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::error;

/// Document export format.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    num_derive::FromPrimitive,
    num_derive::ToPrimitive,
)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename = "doc_export_format")]
pub enum DocExportFormat {
    #[serde(rename = "svg")]
    Svg,
    #[serde(rename = "pdf")]
    Pdf,
    #[serde(rename = "xopp")]
    Xopp,
}

impl Default for DocExportFormat {
    fn default() -> Self {
        Self::Pdf
    }
}

impl TryFrom<u32> for DocExportFormat {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        num_traits::FromPrimitive::from_u32(value).ok_or_else(|| {
            anyhow::anyhow!(
                "DocExportFormat try_from::<u32>() for value {} failed",
                value
            )
        })
    }
}

impl DocExportFormat {
    /// File extension for the format.
    pub fn file_ext(self) -> String {
        match self {
            DocExportFormat::Svg => String::from("svg"),
            DocExportFormat::Pdf => String::from("pdf"),
            DocExportFormat::Xopp => String::from("xopp"),
        }
    }
}

/// Document export preferences.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename = "doc_export_prefs")]
pub struct DocExportPrefs {
    /// Whether the background should be exported.
    #[serde(rename = "with_background")]
    pub with_background: bool,
    /// Whether the background pattern should be exported.
    #[serde(rename = "with_pattern")]
    pub with_pattern: bool,
    /// Whether the background and stroke colors should be optimized for printing.
    #[serde(rename = "optimize_printing")]
    pub optimize_printing: bool,
    /// The export format.
    #[serde(rename = "export_format")]
    pub export_format: DocExportFormat,
    /// The page order when documents with layouts that expand in horizontal and vertical directions are cut into pages.
    #[serde(rename = "page_order")]
    pub page_order: SplitOrder,
}

impl Default for DocExportPrefs {
    fn default() -> Self {
        Self {
            with_background: true,
            with_pattern: true,
            optimize_printing: false,
            export_format: DocExportFormat::default(),
            page_order: SplitOrder::default(),
        }
    }
}

impl DocExportPrefs {
    const MARGIN: f64 = 0.0;
}

/// Document pages export format.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    num_derive::FromPrimitive,
    num_derive::ToPrimitive,
)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename = "doc_pages_export_format")]
pub enum DocPagesExportFormat {
    #[serde(rename = "svg")]
    Svg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "pdf")]
    Pdf,
}

impl Default for DocPagesExportFormat {
    fn default() -> Self {
        Self::Svg
    }
}

impl TryFrom<u32> for DocPagesExportFormat {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        num_traits::FromPrimitive::from_u32(value).ok_or_else(|| {
            anyhow::anyhow!(
                "DocPagesExportFormat try_from::<u32>() for value {} failed",
                value
            )
        })
    }
}

impl DocPagesExportFormat {
    pub fn file_ext(self) -> String {
        match self {
            Self::Svg => String::from("svg"),
            Self::Png => String::from("png"),
            Self::Jpeg => String::from("jpg"),
            Self::Pdf => String::from("pdf"),
        }
    }
}

/// Document pages export preferences.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename = "doc_pages_export_prefs")]
pub struct DocPagesExportPrefs {
    /// Whether the background should be exported.
    #[serde(rename = "with_background")]
    pub with_background: bool,
    /// Whether the background pattern should be exported.
    #[serde(rename = "with_pattern")]
    pub with_pattern: bool,
    /// Whether the background and stroke colors should be optimized for printing.
    #[serde(rename = "optimize_printing")]
    pub optimize_printing: bool,
    /// Export format
    #[serde(rename = "export_format")]
    pub export_format: DocPagesExportFormat,
    /// The page order when documents with layouts that expand in horizontal and vertical directions are cut into pages.
    #[serde(rename = "page_order")]
    pub page_order: SplitOrder,
    /// The bitmap scale-factor in relation to the actual size.
    #[serde(rename = "bitmap_scalefactor")]
    pub bitmap_scalefactor: f64,
    /// Quality when exporting as Jpeg.
    #[serde(rename = "jpg_quality")]
    pub jpeg_quality: u8,
}

impl DocPagesExportPrefs {
    const MARGIN: f64 = 0.0;
}

impl Default for DocPagesExportPrefs {
    fn default() -> Self {
        Self {
            with_background: true,
            with_pattern: true,
            optimize_printing: false,
            export_format: DocPagesExportFormat::default(),
            page_order: SplitOrder::default(),
            bitmap_scalefactor: 1.8,
            jpeg_quality: 85,
        }
    }
}

/// Selection export format.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    num_derive::FromPrimitive,
    num_derive::ToPrimitive,
)]
#[cfg_attr(feature = "cli", derive(clap::ValueEnum))]
#[serde(rename = "selection_export_format")]
pub enum SelectionExportFormat {
    #[serde(rename = "svg")]
    Svg,
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "jpeg")]
    Jpeg,
}

impl Default for SelectionExportFormat {
    fn default() -> Self {
        Self::Svg
    }
}

impl SelectionExportFormat {
    pub fn file_ext(self) -> String {
        match self {
            SelectionExportFormat::Svg => String::from("svg"),
            SelectionExportFormat::Png => String::from("png"),
            SelectionExportFormat::Jpeg => String::from("jpg"),
        }
    }
}

impl TryFrom<u32> for SelectionExportFormat {
    type Error = anyhow::Error;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        num_traits::FromPrimitive::from_u32(value).ok_or_else(|| {
            anyhow::anyhow!(
                "SelectionExportFormat try_from::<u32>() for value {} failed",
                value
            )
        })
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default, rename = "selection_export_prefs")]
pub struct SelectionExportPrefs {
    /// Whether the background should be exported.
    #[serde(rename = "with_background")]
    pub with_background: bool,
    /// Whether the background pattern should be exported.
    #[serde(rename = "with_pattern")]
    pub with_pattern: bool,
    /// Whether the background and stroke colors should be optimized for printing.
    #[serde(rename = "optimize_printing")]
    pub optimize_printing: bool,
    /// Export format.
    #[serde(rename = "export_format")]
    pub export_format: SelectionExportFormat,
    /// The bitmap scale-factor in relation to the actual size.
    #[serde(rename = "bitmap_scalefactor")]
    pub bitmap_scalefactor: f64,
    /// Quality when exporting as Jpeg.
    #[serde(rename = "jpg_quality")]
    pub jpeg_quality: u8,
    /// The margins of the export extending the bounds of the selection.
    #[serde(rename = "margin")]
    pub margin: f64,
}

impl Default for SelectionExportPrefs {
    fn default() -> Self {
        Self {
            with_background: true,
            with_pattern: false,
            optimize_printing: false,
            export_format: SelectionExportFormat::Svg,
            bitmap_scalefactor: 1.8,
            jpeg_quality: 85,
            margin: 12.0,
        }
    }
}

/// Export preferences.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default, rename = "export_prefs")]
pub struct ExportPrefs {
    /// Document export preferences.
    #[serde(rename = "doc_export_prefs")]
    pub doc_export_prefs: DocExportPrefs,
    //// Document pages export preferences.
    #[serde(rename = "doc_pages_export_prefs")]
    pub doc_pages_export_prefs: DocPagesExportPrefs,
    /// Selection export preferences.
    #[serde(rename = "selection_export_prefs")]
    pub selection_export_prefs: SelectionExportPrefs,
}

impl Engine {
    /// The used image scale-factor for any strokes that are converted to bitmap images on export.
    pub const STROKE_EXPORT_IMAGE_SCALE: f64 = 1.8;

    /// Save the current document as a .rnote file.
    pub fn save_as_rnote_bytes(
        &self,
        file_name: String,
    ) -> oneshot::Receiver<anyhow::Result<Vec<u8>>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<u8>>>();
        let engine_snapshot = self.take_snapshot();
        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<u8>> {
                let rnote_file = RnoteFile {
                    engine_snapshot: ijson::to_value(&engine_snapshot)?,
                };
                rnote_file.save_as_bytes(&file_name)
            };
            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while saving document as rnote bytes. Receiver already dropped."
                );
            }
        });
        oneshot_receiver
    }

    /// Exports typed text blocks as Markdown in page order.
    pub fn export_typed_markdown(&self) -> String {
        use crate::strokes::Stroke;
        use rnote_compose::shapes::Shapeable;

        let mut text: Vec<_> = self.store.stroke_keys_as_rendered().into_iter()
            .filter_map(|key| match self.store.get_stroke_ref(key)? {
                Stroke::TextStroke(text) => Some(text),
                _ => None,
            })
            .filter(|stroke| !stroke.full_text().trim().is_empty())
            .collect();
        text.sort_by(|first, second| {
            let a = first.bounds().mins;
            let b = second.bounds().mins;
            a.y.total_cmp(&b.y).then_with(|| a.x.total_cmp(&b.x))
        });
        let mut markdown = String::new();
        for stroke in text {
            for character in stroke.full_text().trim().chars() {
                if matches!(character, '\\' | '`' | '*' | '_' | '{' | '}' | '[' | ']' | '<' | '>' | '(' | ')' | '#' | '+' | '-' | '.' | '!' | '|' | '~' | '&') {
                    markdown.push('\\');
                }
                markdown.push(character);
            }
            markdown.push_str("\n\n");
        }
        markdown
    }

    pub fn extract_document_content(&self) -> StrokeContent {
        StrokeContent::default()
            .with_strokes(
                self.store
                    .get_strokes_arc(&self.store.stroke_keys_as_rendered()),
            )
            .with_bounds(
                if self.document.fixed_page_count().is_some() {
                    self.document.bounds()
                } else {
                    self.bounds_w_content_extended()
                        .unwrap_or(self.document.bounds())
                },
            )
            .with_background(self.document.config.background)
    }

    pub fn extract_pages_content(&self, page_order: SplitOrder) -> Vec<StrokeContent> {
        let bounds = if let Some(page_count) = self.document.fixed_page_count() {
            let size = self.document.config.format.size();
            (0..page_count)
                .map(|index| {
                    let origin = na::point![self.document.x, self.document.y + index as f64 * size.y];
                    Aabb::new(origin, origin + size)
                })
                .collect()
        } else {
            self.pages_bounds_w_content(page_order)
        };
        bounds.into_iter()
            .map(|bounds| {
                StrokeContent::default()
                    .with_strokes(
                        self.store.get_strokes_arc(
                            &self
                                .store
                                .stroke_keys_as_rendered_intersecting_bounds(bounds),
                        ),
                    )
                    .with_bounds(bounds)
                    .with_background(self.document.config.background)
            })
            .collect()
    }

    pub fn extract_selection_content(&self) -> Option<StrokeContent> {
        let selection_keys = self.store.selection_keys_as_rendered();
        if selection_keys.is_empty() {
            return None;
        }
        Some(
            StrokeContent::default()
                .with_strokes(self.store.get_strokes_arc(&selection_keys))
                .with_background(self.document.config.background),
        )
    }

    /// Extract thumbnail content.
    ///
    /// It is ensureed this [StrokeContent] has bounds and a background.
    /// Therefore it is ensured generating a SVG from it will never return `Ok(None)`.
    pub fn extract_thumbnail_content(&self, size: na::Vector2<f64>) -> StrokeContent {
        let scale_factor = self.camera.scale_factor();
        let (keys, bounds) = self.store.thumbnail_keys_as_rendered(size * scale_factor);
        let bounds = bounds.unwrap_or_else(|| self.document.bounds());
        StrokeContent::default()
            .with_strokes(self.store.get_strokes_arc(&keys))
            .with_bounds(bounds)
            .with_background(self.document.config.background)
    }

    /// Export the entire engine state as Json string.
    ///
    /// Only intended to be used for debugging.
    pub fn export_state_as_json(&self) -> anyhow::Result<String> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    /// Export the document.
    pub fn export_doc(
        &self,
        title: String,
        doc_export_prefs_override: Option<DocExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<u8>, anyhow::Error>> {
        let doc_export_prefs =
            doc_export_prefs_override.unwrap_or(self.config.read().export_prefs.doc_export_prefs);

        match doc_export_prefs.export_format {
            DocExportFormat::Svg => self.export_doc_as_svg_bytes(doc_export_prefs_override),
            DocExportFormat::Pdf => self.export_doc_as_pdf_bytes(title, doc_export_prefs_override),
            DocExportFormat::Xopp => {
                self.export_doc_as_xopp_bytes(title, doc_export_prefs_override)
            }
        }
    }

    /// Export the doc with the strokes as Svg.
    fn export_doc_as_svg_bytes(
        &self,
        doc_export_prefs_override: Option<DocExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<u8>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<u8>>>();
        let doc_export_prefs =
            doc_export_prefs_override.unwrap_or(self.config.read().export_prefs.doc_export_prefs);
        let doc_content = self.extract_document_content();

        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<u8>> {
                let doc_svg = doc_content
                    .gen_svg(
                        doc_export_prefs.with_background,
                        doc_export_prefs.with_pattern,
                        doc_export_prefs.optimize_printing,
                        DocExportPrefs::MARGIN,
                    )?
                    .ok_or(anyhow::anyhow!("Generating doc svg failed, returned None."))?;
                Ok(rnote_compose::utils::add_xml_header(
                    rnote_compose::utils::wrap_svg_root(
                        doc_svg.svg_data.as_str(),
                        Some(doc_svg.bounds),
                        Some(doc_svg.bounds),
                        false,
                    )
                    .as_str(),
                )
                .into_bytes())
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting document as Svg bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Export the doc with the strokes as Pdf.
    fn pdf_page_scale(&self) -> f64 {
        // Cairo uses points. Preserve the configured physical paper size on fixed pages.
        if self.document.fixed_page_count().is_some() {
            72.0 / self.document.config.format.dpi()
        } else {
            1.0
        }
    }

    fn export_doc_as_pdf_bytes(
        &self,
        title: String,
        doc_export_prefs_override: Option<DocExportPrefs>,
    ) -> oneshot::Receiver<anyhow::Result<Vec<u8>>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<u8>>>();
        let doc_export_prefs =
            doc_export_prefs_override.unwrap_or(self.config.read().export_prefs.doc_export_prefs);
        let pages_content = self.extract_pages_content(doc_export_prefs.page_order);
        let scale = self.pdf_page_scale();
        let format_size = self.document.config.format.size() * scale;

        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<u8>> {
                let target_surface =
                    cairo::PdfSurface::for_stream(format_size[0], format_size[1], Vec::<u8>::new())
                        .context("Creating Pdf target surface failed.")?;

                target_surface
                    .set_metadata(cairo::PdfMetadata::Title, title.as_str())
                    .context("Set pdf surface title metadata failed.")?;
                target_surface
                    .set_metadata(
                        cairo::PdfMetadata::CreateDate,
                        crate::utils::now_formatted_string().as_str(),
                    )
                    .context("Set pdf surface date metadata failed.")?;

                // New scope to avoid errors when flushing
                {
                    let cairo_cx = cairo::Context::new(&target_surface)
                        .context("Creating new cairo context for pdf target surface failed.")?;

                    for (i, page_content) in pages_content.into_iter().enumerate() {
                        let Some(page_bounds) = page_content.bounds() else {
                            continue;
                        };
                        cairo_cx.save()?;
                        cairo_cx.scale(scale, scale);
                        cairo_cx.translate(-page_bounds.mins[0], -page_bounds.mins[1]);
                        page_content.draw_to_cairo(
                            &cairo_cx,
                            doc_export_prefs.with_background,
                            doc_export_prefs.with_pattern,
                            doc_export_prefs.optimize_printing,
                            DocExportPrefs::MARGIN,
                            Engine::STROKE_EXPORT_IMAGE_SCALE,
                        )?;
                        cairo_cx.show_page().map_err(|e| {
                            anyhow::anyhow!(
                                "Showing page failed while exporting page {i} as pdf, Err: {e:?}"
                            )
                        })?;
                        cairo_cx.restore()?;
                    }
                }
                let data = *target_surface
                    .finish_output_stream()
                    .map_err(|e| anyhow::anyhow!("Finishing outputstream failed, Err: {e:?}"))?
                    .downcast::<Vec<u8>>()
                    .map_err(|e| {
                        anyhow::anyhow!("Downcasting finished output stream failed, Err: {e:?}")
                    })?;

                Ok(data)
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting document as Pdf bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Export the document as a Xournal++ .xopp file.
    fn export_doc_as_xopp_bytes(
        &self,
        title: String,
        doc_export_prefs_override: Option<DocExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<u8>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<u8>>>();
        let doc_export_prefs =
            doc_export_prefs_override.unwrap_or(self.config.read().export_prefs.doc_export_prefs);
        let pages_content = self.extract_pages_content(doc_export_prefs.page_order);
        let document = self.document.clone();

        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<u8>> {
                // Only one background for all pages
                let xopp_background = xoppformat::XoppBackground {
                    name: None,
                    bg_type: xoppformat::XoppBackgroundType::Solid {
                        color: crate::utils::xoppcolor_from_color(document.config.background.color),
                        style: xoppformat::XoppBackgroundSolidStyle::Plain,
                    },
                };

                // xopp spec needs at least one page in vec,
                // but it is fine because pages_bounds_w_content() always produces at least one.
                let pages = pages_content
                    .into_iter()
                    .filter_map(|page_content| {
                        let page_bounds = page_content.bounds()?;
                        // Translate strokes to to page mins and convert to XoppStrokStyle
                        let xopp_strokestyles = page_content
                            .strokes
                            .into_iter()
                            .filter_map(|mut stroke| {
                                let mut stroke = Arc::make_mut(&mut stroke).clone();
                                stroke.translate(-page_bounds.mins.coords);
                                stroke.into_xopp(document.config.format.dpi())
                            })
                            .collect::<Vec<xoppformat::XoppStrokeType>>();

                        // Extract the strokes
                        let xopp_strokes = xopp_strokestyles
                            .iter()
                            .filter_map(|stroke| {
                                if let xoppformat::XoppStrokeType::XoppStroke(xoppstroke) = stroke {
                                    Some(xoppstroke.clone())
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<xoppformat::XoppStroke>>();

                        // Extract the texts
                        let xopp_texts = xopp_strokestyles
                            .iter()
                            .filter_map(|stroke| {
                                if let xoppformat::XoppStrokeType::XoppText(xopptext) = stroke {
                                    Some(xopptext.clone())
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<xoppformat::XoppText>>();

                        // Extract the images
                        let xopp_images = xopp_strokestyles
                            .iter()
                            .filter_map(|stroke| {
                                if let xoppformat::XoppStrokeType::XoppImage(xoppstroke) = stroke {
                                    Some(xoppstroke.clone())
                                } else {
                                    None
                                }
                            })
                            .collect::<Vec<xoppformat::XoppImage>>();

                        // In Rnote images are always rendered below strokes and text.
                        // To match this behaviour accurately, images are separated into another layer.
                        let image_layer = xoppformat::XoppLayer {
                            name: None,
                            strokes: vec![],
                            texts: vec![],
                            images: xopp_images,
                        };

                        let strokes_layer = xoppformat::XoppLayer {
                            name: None,
                            strokes: xopp_strokes,
                            texts: xopp_texts,
                            images: vec![],
                        };

                        let page_dimensions = crate::utils::convert_coord_dpi(
                            page_bounds.extents(),
                            document.config.format.dpi(),
                            xoppformat::XoppFile::DPI,
                        );

                        Some(xoppformat::XoppPage {
                            width: page_dimensions[0],
                            height: page_dimensions[1],
                            background: xopp_background.clone(),
                            layers: vec![image_layer, strokes_layer],
                        })
                    })
                    .collect::<Vec<xoppformat::XoppPage>>();

                let xopp_title = String::from(
                    "Xournal++ document - see https://github.com/xournalpp/xournalpp (exported from Rnote - see https://github.com/flxzt/rnote)",
                );

                let xopp_root = xoppformat::XoppRoot {
                    title: xopp_title,
                    fileversion: String::from("4"),
                    preview: String::from(""),
                    pages,
                };
                let xopp_file = xoppformat::XoppFile { xopp_root };

                xopp_file.save_as_bytes(&title)
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting document as xopp bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Export the document pages.
    pub fn export_doc_pages(
        &self,
        doc_pages_export_prefs_override: Option<DocPagesExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<Vec<u8>>, anyhow::Error>> {
        let doc_pages_export_prefs = doc_pages_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.doc_pages_export_prefs);

        match doc_pages_export_prefs.export_format {
            DocPagesExportFormat::Pdf => self.export_doc_pages_as_pdfs(doc_pages_export_prefs),
            DocPagesExportFormat::Svg => {
                self.export_doc_pages_as_svgs_bytes(doc_pages_export_prefs_override)
            }
            DocPagesExportFormat::Png | DocPagesExportFormat::Jpeg => {
                self.export_doc_pages_as_bitmap_bytes(doc_pages_export_prefs_override)
            }
        }
    }

    /// Export each page as a standalone PDF.
    fn export_doc_pages_as_pdfs(
        &self,
        prefs: DocPagesExportPrefs,
    ) -> oneshot::Receiver<anyhow::Result<Vec<Vec<u8>>>> {
        let (sender, receiver) = oneshot::channel();
        let pages = self.extract_pages_content(prefs.page_order);
        let scale = self.pdf_page_scale();
        rayon::spawn(move || {
            let result = pages.into_par_iter().map(|page| {
                let bounds = page.bounds().context("PDF page has no bounds")?;
                let size = bounds.extents() * scale;
                let surface = cairo::PdfSurface::for_stream(size.x, size.y, Vec::<u8>::new())?;
                {
                    let context = cairo::Context::new(&surface)?;
                    context.scale(scale, scale);
                    context.translate(-bounds.mins.x, -bounds.mins.y);
                    page.draw_to_cairo(
                        &context, prefs.with_background, prefs.with_pattern, prefs.optimize_printing,
                        DocPagesExportPrefs::MARGIN, Engine::STROKE_EXPORT_IMAGE_SCALE,
                    )?;
                    context.show_page()?;
                }
                let stream = surface.finish_output_stream()
                    .map_err(|error| anyhow::anyhow!("Finishing page PDF: {error:?}"))?;
                Ok(*stream.downcast::<Vec<u8>>().map_err(|_| anyhow::anyhow!("Reading page PDF"))?)
            }).collect();
            let _ = sender.send(result);
        });
        receiver
    }

    /// Export the document as Svg.
    fn export_doc_pages_as_svgs_bytes(
        &self,
        doc_pages_export_prefs_override: Option<DocPagesExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<Vec<u8>>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<Vec<u8>>>>();
        let doc_pages_export_prefs = doc_pages_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.doc_pages_export_prefs);
        let pages_content = self.extract_pages_content(doc_pages_export_prefs.page_order);

        rayon::spawn(move || {
            let result = || -> anyhow::Result<Vec<Vec<u8>>> {
                pages_content
                    .into_par_iter()
                    .enumerate()
                    .map(|(i, page_content)| {
                        let page_svg = page_content
                            .gen_svg(
                                doc_pages_export_prefs.with_background,
                                doc_pages_export_prefs.with_pattern,
                                doc_pages_export_prefs.optimize_printing,
                                DocPagesExportPrefs::MARGIN,
                            )?
                            .ok_or(anyhow::anyhow!(
                                "Generating Svg for page {i} failed, returned None."
                            ))?;
                        Ok(rnote_compose::utils::add_xml_header(
                            rnote_compose::utils::wrap_svg_root(
                                page_svg.svg_data.as_str(),
                                Some(page_svg.bounds),
                                Some(page_svg.bounds),
                                false,
                            )
                            .as_str(),
                        )
                        .into_bytes())
                    })
                    .collect()
            };

            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting document pages as Svg bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Export the document pages as bitmap.
    ///
    /// Returns an error if the format pref is not set to a bitmap variant.
    fn export_doc_pages_as_bitmap_bytes(
        &self,
        doc_pages_export_prefs_override: Option<DocPagesExportPrefs>,
    ) -> oneshot::Receiver<Result<Vec<Vec<u8>>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) = oneshot::channel::<anyhow::Result<Vec<Vec<u8>>>>();
        let doc_pages_export_prefs = doc_pages_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.doc_pages_export_prefs);
        let pages_contents = self.extract_pages_content(doc_pages_export_prefs.page_order);

        rayon::spawn(move || {
            let result = || -> Result<Vec<Vec<u8>>, anyhow::Error> {
                let image_format = match doc_pages_export_prefs.export_format {
                    DocPagesExportFormat::Svg | DocPagesExportFormat::Pdf => {
                        return Err(anyhow::anyhow!(
                            "Extracting bitmap image format from doc pages export prefs failed, not set to a bitmap format."
                        ));
                    }
                    DocPagesExportFormat::Png => image::ImageFormat::Png,
                    DocPagesExportFormat::Jpeg => image::ImageFormat::Jpeg,
                };
                pages_contents
                    .into_par_iter()
                    .enumerate()
                    .map(|(i, page_content)| {
                        page_content
                            .gen_svg(
                                doc_pages_export_prefs.with_background,
                                doc_pages_export_prefs.with_pattern,
                                doc_pages_export_prefs.optimize_printing,
                                DocPagesExportPrefs::MARGIN,
                            )?
                            .ok_or(anyhow::anyhow!(
                                "Generating Svg for page {i} failed, returned None."
                            ))?
                            .gen_image(doc_pages_export_prefs.bitmap_scalefactor)?
                            .into_encoded_bytes(
                                image_format,
                                Some(doc_pages_export_prefs.jpeg_quality),
                            )
                    })
                    .collect()
            };
            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting document pages as bitmap bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Exports the current selection.
    pub fn export_selection(
        &self,
        selection_export_prefs_override: Option<SelectionExportPrefs>,
    ) -> oneshot::Receiver<Result<Option<Vec<u8>>, anyhow::Error>> {
        let selection_export_prefs = selection_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.selection_export_prefs);

        match selection_export_prefs.export_format {
            SelectionExportFormat::Svg => {
                self.export_selection_as_svg_bytes(selection_export_prefs_override)
            }
            SelectionExportFormat::Png | SelectionExportFormat::Jpeg => {
                self.export_selection_as_bitmap_bytes(selection_export_prefs_override)
            }
        }
    }

    /// Exports the selection as Svg.
    fn export_selection_as_svg_bytes(
        &self,
        selection_export_prefs_override: Option<SelectionExportPrefs>,
    ) -> oneshot::Receiver<Result<Option<Vec<u8>>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) =
            oneshot::channel::<anyhow::Result<Option<Vec<u8>>>>();
        let selection_export_prefs = selection_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.selection_export_prefs);
        let content = self.extract_selection_content();

        rayon::spawn(move || {
            let result = || -> Result<Option<Vec<u8>>, anyhow::Error> {
                let Some(content) = content else {
                    return Ok(None);
                };
                let Some(svg) = content.gen_svg(
                    selection_export_prefs.with_background,
                    selection_export_prefs.with_pattern,
                    selection_export_prefs.optimize_printing,
                    selection_export_prefs.margin,
                )?
                else {
                    return Ok(None);
                };

                Ok(Some(
                    rnote_compose::utils::add_xml_header(
                        rnote_compose::utils::wrap_svg_root(
                            svg.svg_data.as_str(),
                            Some(svg.bounds),
                            Some(svg.bounds),
                            false,
                        )
                        .as_str(),
                    )
                    .into_bytes(),
                ))
            };
            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting selection as Svg bytes. Receiver already dropped."
                );
            }
        });

        oneshot_receiver
    }

    /// Export the selection a bitmap bytes.
    ///
    /// Returns an error if the format pref is not set to a bitmap format
    fn export_selection_as_bitmap_bytes(
        &self,
        selection_export_prefs_override: Option<SelectionExportPrefs>,
    ) -> oneshot::Receiver<Result<Option<Vec<u8>>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) =
            oneshot::channel::<anyhow::Result<Option<Vec<u8>>>>();
        let selection_export_prefs = selection_export_prefs_override
            .unwrap_or(self.config.read().export_prefs.selection_export_prefs);
        let content = self.extract_selection_content();

        rayon::spawn(move || {
            let result = || -> Result<Option<Vec<u8>>, anyhow::Error> {
                let Some(content) = content else {
                    return Ok(None);
                };
                let Some(svg) = content.gen_svg(
                    selection_export_prefs.with_background,
                    selection_export_prefs.with_pattern,
                    selection_export_prefs.optimize_printing,
                    selection_export_prefs.margin,
                )?
                else {
                    return Ok(None);
                };
                let image_format = match selection_export_prefs.export_format {
                    SelectionExportFormat::Svg => {
                        return Err(anyhow::anyhow!(
                            "Extracting bitmap image format from doc pages export prefs failed, not set to a bitmap format."
                        ));
                    }
                    SelectionExportFormat::Png => image::ImageFormat::Png,
                    SelectionExportFormat::Jpeg => image::ImageFormat::Jpeg,
                };

                Ok(Some(
                    svg.gen_image(selection_export_prefs.bitmap_scalefactor)?
                        .into_encoded_bytes(
                            image_format,
                            Some(selection_export_prefs.jpeg_quality),
                        )?,
                ))
            };
            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending result to receiver failed while exporting selection as bitmap image bytes. Receiver already dropped"
                );
            }
        });

        oneshot_receiver
    }

    /// Generate a thumbnail without scheduling the editor's canvas rendering jobs.
    pub fn generate_snapshot_thumbnail(
        snapshot: &super::EngineSnapshot,
        size: u32,
        format: SelectionExportFormat,
    ) -> oneshot::Receiver<anyhow::Result<Option<Vec<u8>>>> {
        let mut engine = Self::default();
        engine.document = snapshot.document.extract_snapshot_data();
        engine.camera = snapshot.camera.extract_snapshot_data();
        let _ = engine.store.import_from_snapshot(snapshot);
        let _ = engine.document.resize_autoexpand(&engine.store, &engine.camera);
        engine.generate_thumbnail(size, format)
    }

    /// Generate a thumbnail with the supplied width and height limit in pixels.
    pub fn generate_thumbnail(
        &self,
        size: u32,
        export_format: SelectionExportFormat,
    ) -> oneshot::Receiver<Result<Option<Vec<u8>>, anyhow::Error>> {
        let (oneshot_sender, oneshot_receiver) =
            oneshot::channel::<anyhow::Result<Option<Vec<u8>>>>();
        let selection_export_prefs = SelectionExportPrefs {
            export_format,
            ..Default::default()
        };

        let content = self.extract_thumbnail_content(na::vector![size as f64, size as f64]);
        crate::tasks::spawn_render(move || {
            let result = || -> Result<Option<Vec<u8>>, anyhow::Error> {
                let image_format = match export_format {
                    SelectionExportFormat::Svg => {
                        return Err(anyhow::anyhow!("image format not set to a bitmap format."));
                    }
                    SelectionExportFormat::Png => image::ImageFormat::Png,
                    SelectionExportFormat::Jpeg => image::ImageFormat::Jpeg,
                };
                anyhow::ensure!(size > 0, "Thumbnail size must be positive.");
                let Some(bounds) = content.bounds() else {
                    return Ok(None);
                };
                let margin = selection_export_prefs.margin;
                let mut render_bounds = bounds.loosened(margin);
                // Image::gen_with_cairo adds one unit of padding on each side.
                let scale = f64::from(size) / (render_bounds.extents().max() + 2.0);
                for axis in 0..2 {
                    let padding = ((scale.recip() - render_bounds.extents()[axis]) / 2.0).max(0.0);
                    render_bounds.mins[axis] -= padding;
                    render_bounds.maxs[axis] += padding;
                }
                let image = crate::Image::gen_with_cairo(
                    |context| {
                        content.draw_to_cairo(
                            context,
                            selection_export_prefs.with_background,
                            selection_export_prefs.with_pattern,
                            selection_export_prefs.optimize_printing,
                            margin,
                            scale,
                        )
                    },
                    render_bounds,
                    scale,
                )?;
                Ok(Some(image.into_encoded_bytes(image_format, None)?))
            };
            if oneshot_sender.send(result()).is_err() {
                error!(
                    "Sending thumbnail rendering result to receiver failed: Receiver already dropped"
                );
            }
        });

        oneshot_receiver
    }
}

#[cfg(test)]
mod thumbnail_tests {
    use super::*;
    use rnote_compose::penpath::Element;
    use std::time::Instant;

    #[test]
    fn snapshot_thumbnail_retains_ink_at_the_requested_size() {
        let mut engine = Engine::default();
        let time = Instant::now();
        let start = Element::new(na::vector![40.0, 40.0], Element::PRESSURE_DEFAULT);
        let end = Element::new(na::vector![180.0, 80.0], Element::PRESSURE_DEFAULT);
        let mut stroke = engine.begin_touch_brush(start, time, false).unwrap();
        stroke.update(end, time);
        let _ = engine.commit_touch_brush(stroke, Some(end), time);
        let snapshot = engine.take_snapshot();

        for size in [1, 64] {
            let bytes = futures::executor::block_on(Engine::generate_snapshot_thumbnail(
                &snapshot,
                size,
                SelectionExportFormat::Png,
            ))
            .unwrap()
            .unwrap()
            .unwrap();
            let image = image::load_from_memory(&bytes).unwrap().to_rgba8();
            assert_eq!(image.width().max(image.height()), size);
            if size == 64 {
                assert!(image.pixels().any(|pixel| pixel[3] > 127 && pixel[0] < 220));
            }
        }
    }
}

#[cfg(test)]
mod markdown_tests {
    use super::*;
    use crate::strokes::{Stroke, textstroke::{TextStroke, TextStyle}};

    #[test]
    fn markdown_keeps_typed_blocks_in_page_order_and_escapes_literals() {
        let mut engine = Engine::default();
        for (text, y) in [("Second *literal*", 180.0), ("# First", 40.0)] {
            let stroke = TextStroke::new(text.into(), na::vector![40.0, y], TextStyle::default());
            engine.store.insert_stroke(Stroke::TextStroke(stroke), None);
        }
        assert_eq!(engine.export_typed_markdown(), "\\# First\n\nSecond \\*literal\\*\n\n");
    }
}

#[cfg(test)]
mod pdf_export_tests {
    use super::*;
    use rnote_compose::penpath::Element;
    use std::{sync::Arc, time::Instant};

    #[test]
    fn appended_sheets_survive_native_reopen_and_window_attachment() {
        use crate::document::Layout;
        use crate::engine::{EngineConfigShared, EngineSnapshot};
        for layout in [
            Layout::FixedSize,
            Layout::ContinuousVertical,
            Layout::SemiInfinite,
            Layout::Infinite,
        ] {
            let mut engine = Engine::default();
            let _ = engine.set_doc_layout(layout);
            let height = engine.document.config.format.height();
            for page in 1..=2 {
                let (origin, flags) = engine.append_notebook_page();
                assert!(flags.resize);
                assert!((origin.y - f64::from(page) * height).abs() < 0.001);
            }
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
            let _ = reopened.install_config(&EngineConfigShared::default(), None);
            assert_eq!(reopened.document.config.layout, layout);
            assert_eq!(
                reopened.extract_pages_content(SplitOrder::RowMajor).len(),
                3,
                "{layout:?}"
            );
            let bytes = futures::executor::block_on(reopened.export_doc(
                "Blank sheets".to_string(),
                Some(DocExportPrefs {
                    export_format: DocExportFormat::Pdf,
                    ..Default::default()
                }),
            ))
            .unwrap()
            .unwrap();
            let pdf = hayro::hayro_syntax::Pdf::new(Arc::new(bytes)).unwrap();
            assert_eq!(pdf.pages().len(), 3, "{layout:?}");
        }
    }

    #[test]
    fn growing_canvas_follows_ink_and_appends_below_the_lowest_row() {
        use crate::document::Layout;
        let mut engine = Engine::default();
        let _ = engine.set_doc_layout(Layout::Infinite);
        let size = engine.document.config.format.size();
        let now = Instant::now();
        for (column, row) in [(0, 0), (2, -1), (-2, 3)] {
            let origin = na::vector![f64::from(column) * size.x, f64::from(row) * size.y];
            let start = Element::new(origin + na::vector![10.0, 10.0], Element::PRESSURE_DEFAULT);
            let end = Element::new(origin + na::vector![40.0, 40.0], Element::PRESSURE_DEFAULT);
            let mut stroke = engine.begin_touch_brush(start, now, false).unwrap();
            stroke.update(end, now);
            let _ = engine.commit_touch_brush(stroke, Some(end), now);
        }
        let (new_page, _) = engine.append_notebook_page();
        assert_eq!(new_page, na::vector![0.0, size.y * 4.0]);
        let cells = |order| {
            engine
                .pages_bounds_w_content(order)
                .iter()
                .map(|bounds| {
                    (
                        (bounds.mins.x / size.x) as i32,
                        (bounds.mins.y / size.y) as i32,
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            cells(SplitOrder::RowMajor),
            [(2, -1), (0, 0), (-2, 3), (0, 4)]
        );
        assert_eq!(
            cells(SplitOrder::ColumnMajor),
            [(-2, 3), (0, 0), (0, 4), (2, -1)]
        );
    }

    #[test]
    fn restoring_paper_after_reopen_drops_only_temporary_overflow_sheets() {
        use crate::document::Layout;
        use crate::engine::EngineSnapshot;

        let mut engine = Engine::default();
        let _ = engine.set_doc_layout(Layout::FixedSize);
        let portrait = engine.document.config.format;
        for _ in 1..15 {
            let _ = engine.append_notebook_page();
        }
        let position = na::vector![32.0, 14.0 * portrait.height() + 32.0];
        let _ = engine.insert_text("Last sheet".into(), Some(position));
        let mut landscape = portrait;
        landscape.set_width(portrait.height());
        landscape.set_height(portrait.width());
        let _ = engine.set_doc_format(landscape);
        let expanded_count = engine.document.fixed_page_count().unwrap();
        assert!(expanded_count > 15);
        let snapshot = futures::executor::block_on(async {
            let bytes = engine
                .save_as_rnote_bytes("rotated.rnote".into())
                .await
                .unwrap()
                .unwrap();
            EngineSnapshot::load_from_rnote_bytes(bytes).await.unwrap()
        });
        let mut reopened = Engine::default();
        let _ = reopened.load_snapshot(snapshot);
        let _ = reopened.set_doc_format(portrait);
        assert_eq!(reopened.document.fixed_page_count(), Some(15));
        assert_eq!(reopened.take_snapshot().typed_text(), "Last sheet");

        // Manually appending a sheet after reformatting makes it an explicit page.
        let _ = engine.append_notebook_page();
        let _ = engine.set_doc_format(portrait);
        assert_eq!(engine.document.fixed_page_count(), Some(expanded_count + 1));
    }

    #[test]
    fn paper_changes_preserve_blank_sheets_until_explicitly_trimmed() {
        use crate::document::Layout;
        let mut engine = Engine::default();
        let _ = engine.set_doc_layout(Layout::FixedSize);
        for _ in 0..14 {
            let _ = engine.append_notebook_page();
        }
        let mut format = engine.document.config.format;
        format.set_height(800.0);
        format.set_width(1200.0);
        let flags = engine.set_doc_format(format);
        assert!(flags.store_modified);
        assert_eq!(engine.document.fixed_page_count(), Some(15));
        for layout in [
            Layout::Infinite,
            Layout::SemiInfinite,
            Layout::ContinuousVertical,
        ] {
            let _ = engine.set_doc_layout(layout);
            assert_eq!(engine.extract_pages_content(SplitOrder::RowMajor).len(), 15);
        }
        let _ = engine.set_doc_layout(Layout::FixedSize);
        assert_eq!(engine.document.fixed_page_count(), Some(15));
        let _ = engine.doc_resize_to_fit_content();
        assert_eq!(engine.document.fixed_page_count(), Some(1));
        assert!(!engine.doc_remove_page_fixed_size().resize);
    }

    #[test]
    fn fixed_size_notebook_exports_blank_pages_after_reopen() {
        let mut engine = Engine::default();
        engine.document.config.format.set_width(210.0 / 25.4 * 96.0);
        engine.document.config.format.set_height(297.0 / 25.4 * 96.0);
        let _ = engine.set_doc_layout(crate::document::Layout::FixedSize);
        let _ = engine.doc_add_page_fixed_size();
        let _ = engine.doc_add_page_fixed_size();
        let snapshot = engine.take_snapshot();
        let mut reopened = Engine::default();
        let _ = reopened.load_snapshot(snapshot);
        assert_eq!(reopened.document.fixed_page_count(), Some(3));

        let pages = futures::executor::block_on(reopened.export_doc_pages(Some(DocPagesExportPrefs {
            export_format: DocPagesExportFormat::Pdf,
            ..DocPagesExportPrefs::default()
        })))
        .unwrap()
        .unwrap();
        assert_eq!(pages.len(), 3);
        for bytes in pages {
            let pdf = hayro::hayro_syntax::Pdf::new(Arc::new(bytes)).unwrap();
            assert_eq!(pdf.pages().len(), 1);
            let media = pdf.pages()[0].media_box();
            assert!((media.width() - 595.28).abs() < 0.5);
            assert!((media.height() - 841.89).abs() < 0.5);
        }
    }

    #[test]
    fn exporting_an_annotated_pdf_keeps_ink_on_all_three_pages() {
        let original = cairo::PdfSurface::for_stream(200.0, 280.0, Vec::<u8>::new()).unwrap();
        {
            let cx = cairo::Context::new(&original).unwrap();
            for _ in 0..3 {
                cx.show_page().unwrap();
            }
        }
        let bytes = *original.finish_output_stream().unwrap().downcast::<Vec<u8>>().unwrap();
        let mut engine = Engine::default();
        engine.config.write().import_prefs.pdf_import_prefs.adjust_document = true;
        let pages = futures::executor::block_on(engine.generate_pdf_pages_from_bytes(
            bytes, na::vector![0.0, 0.0], None, None,
        )).unwrap().unwrap();
        assert_eq!(pages.len(), 3);
        let _ = engine.import_generated_content(pages, true);
        let format = engine.document.config.format;
        let now = Instant::now();
        for page in 0..3 {
            let x = format.width() * (0.2 + page as f64 * 0.26);
            let y = format.height() * (page as f64 + 0.4);
            let start = Element::new(na::vector![x, y], Element::PRESSURE_DEFAULT);
            let end = Element::new(na::vector![x, y + 25.0], Element::PRESSURE_DEFAULT);
            let mut stroke = engine.begin_touch_brush(start, now, false).unwrap();
            stroke.update(end, now);
            let _ = engine.commit_touch_brush(stroke, Some(end), now);
        }

        let page_files = futures::executor::block_on(engine.export_doc_pages(Some(DocPagesExportPrefs {
            export_format: DocPagesExportFormat::Pdf,
            ..DocPagesExportPrefs::default()
        }))).unwrap().unwrap();
        assert_eq!(page_files.len(), 3);
        for bytes in page_files {
            let page = hayro::hayro_syntax::Pdf::new(Arc::new(bytes)).unwrap();
            assert_eq!(page.pages().len(), 1);
        }

        let exported = futures::executor::block_on(engine.export_doc(
            "Three annotated pages".to_owned(),
            Some(DocExportPrefs {
                export_format: DocExportFormat::Pdf,
                with_background: false,
                with_pattern: false,
                ..DocExportPrefs::default()
            }),
        )).unwrap().unwrap();
        let pdf = hayro::hayro_syntax::Pdf::new(Arc::new(exported)).unwrap();
        assert_eq!(pdf.pages().len(), 3);
        for (index, page) in pdf.pages().iter().enumerate() {
            let png = hayro::render(page, &Default::default(), &Default::default()).into_png().unwrap();
            let image = image::load_from_memory(&png).unwrap().to_rgba8();
            let ink_x = image.enumerate_pixels().find_map(|(x, _, pixel)| {
                (pixel[3] > 127 && pixel[0] < 100 && pixel[1] < 100 && pixel[2] < 100).then_some(x)
            }).expect("exported page should contain annotation ink");
            let expected_x = f64::from(image.width()) * (0.2 + index as f64 * 0.26);
            assert!((f64::from(ink_x) - expected_x).abs() < 12.0);
        }
    }
}
