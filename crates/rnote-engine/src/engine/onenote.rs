//! Convert OneNote's ordered section tree to native pages and editable strokes.

use crate::document::{EmbeddedAttachment, Format, Layout, background::PatternStyle};
use crate::strokes::{BitmapImage, BrushStroke, Stroke, TextStroke, resize::ImageSizeOption};
use crate::{Engine, engine::EngineSnapshot};
use anyhow::{Context, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use onenote_parser::{
    Parser,
    contents::{Content, EmbeddedFile, EmbeddedObject, FileDataStatus, Image, Ink, OutlineItem},
    page::{Page, PageContent},
    section::{Section, SectionEntry},
};
use rnote_compose::{
    Color,
    ext::Vector2Ext,
    penpath::{Element, PenPath},
    shapes::Shapeable,
    style::Style,
    transform::Transformable,
};
use std::{io::Read, path::Path};
use typed_path::TypedPath;

const MARGIN: f64 = 36.0;
const CSS_PX_PER_HALF_INCH: f64 = 48.0;
const CSS_PX_PER_INK_UNIT: f64 = 96.0 / 2540.0;
const MAX_PAYLOAD: u64 = 64 * 1024 * 1024;

#[derive(Debug)]
pub struct OneNoteImport {
    pub snapshot: EngineSnapshot,
    pub warnings: usize,
}

pub fn load(path: &Path) -> anyhow::Result<OneNoteImport> {
    let parser = Parser::new();
    let path_str = path.to_str().context("OneNote path is not valid UTF-8")?;
    let typed = TypedPath::derive(path_str.as_bytes());
    let mut pages = Vec::new();
    let mut warnings = 0;
    match path.extension().unwrap_or_default().to_ascii_lowercase().to_str() {
        Some("one") => collect_section(&parser.parse_section(typed)?, &mut pages, &mut warnings),
        Some("onetoc2" | "onepkg") => {
            let notebook = if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("onepkg")) {
                parser.parse_package(typed)?
            } else {
                parser.parse_notebook(typed)?
            };
            for warning in notebook.report().warnings() {
                tracing::warn!(?warning, "OneNote notebook import");
                warnings += 1;
            }
            collect_entries(notebook.entries(), &mut pages, &mut warnings);
        }
        _ => anyhow::bail!("Unsupported OneNote file extension"),
    }
    ensure!(!pages.is_empty(), "No pages found in the OneNote file");

    let mut engine = Engine::default();
    let mut page_size = engine.document.config.format.size();
    for page in &mut pages {
        let mut min = na::Vector2::<f64>::zeros();
        for stroke in &page.strokes {
            min = min.zip_map(&stroke.bounds().mins.coords, f64::min);
        }
        for stroke in &mut page.strokes {
            if min != na::Vector2::zeros() {
                stroke.translate(-min);
            }
            let bounds = stroke.bounds();
            page_size = page_size.maxs(&(bounds.maxs.coords + na::vector![MARGIN, MARGIN]));
        }
    }
    let scale = (Format::WIDTH_MAX / page_size.x).min(Format::HEIGHT_MAX / page_size.y).min(1.0);
    page_size *= scale;
    engine.document.config.layout = Layout::FixedSize;
    engine.document.config.background.pattern = PatternStyle::None;
    engine.document.config.format.set_width(page_size.x);
    engine.document.config.format.set_height(page_size.y);
    engine.document.width = page_size.x;
    engine.document.height = page_size.y * pages.len() as f64;
    for (index, page) in pages.into_iter().enumerate() {
        warnings += page.warnings;
        engine.document.imported_page_titles.push(page.title);
        engine.document.embedded_attachments.extend(page.attachments.into_iter().map(
            |(name, data)| EmbeddedAttachment { page: index, name, data: data.into() },
        ));
        for mut stroke in page.strokes {
            if scale < 1.0 {
                stroke.scale(na::vector![scale, scale]);
            }
            stroke.translate(na::vector![0.0, page_size.y * index as f64]);
            engine.store.insert_stroke(stroke, None);
        }
    }
    Ok(OneNoteImport { snapshot: engine.take_snapshot(), warnings })
}

fn collect_entries(entries: &[SectionEntry], pages: &mut Vec<ImportedPage>, warnings: &mut usize) {
    for entry in entries {
        match entry {
            SectionEntry::Section(section) => collect_section(section, pages, warnings),
            SectionEntry::SectionGroup(group) => collect_entries(group.entries(), pages, warnings),
        }
    }
}

fn collect_section(section: &Section, pages: &mut Vec<ImportedPage>, warnings: &mut usize) {
    for warning in section.report().warnings() {
        tracing::warn!(?warning, "OneNote section import");
        *warnings += 1;
    }
    for page in section.page_series().iter().flat_map(|series| series.pages()) {
        pages.push(ImportedPage::new(section.display_name(), page));
    }
}

struct ImportedPage {
    title: String,
    strokes: Vec<Stroke>,
    attachments: Vec<(String, String)>,
    warnings: usize,
}

impl ImportedPage {
    fn new(section: &str, page: &Page) -> Self {
        let title = page.title_text().filter(|title| !title.trim().is_empty()).unwrap_or("Untitled");
        let mut imported = Self {
            title: format!("{section} / {title}"),
            strokes: Vec::new(),
            attachments: Vec::new(),
            warnings: 0,
        };
        imported.text(title, na::vector![MARGIN, MARGIN], 24.0);
        let mut cursor = na::vector![MARGIN, MARGIN + 46.0];
        for content in page.contents() {
            match content {
                PageContent::Outline(outline) => {
                    let mut pos = page_position(outline.offset_horizontal(), outline.offset_vertical(), cursor);
                    imported.outline(outline.items(), &mut pos);
                    cursor.y = cursor.y.max(pos.y);
                }
                PageContent::Image(image) => {
                    let pos = page_position(image.offset_horizontal(), image.offset_vertical(), cursor);
                    cursor.y = cursor.y.max(imported.image(image, pos));
                }
                PageContent::EmbeddedFile(file) => {
                    let pos = page_position(file.offset_horizontal(), file.offset_vertical(), cursor);
                    cursor.y = cursor.y.max(imported.attachment(file, pos));
                }
                PageContent::Ink(ink) => imported.ink(ink, na::vector![MARGIN, MARGIN + 46.0], false),
                PageContent::Unknown => imported.warnings += 1,
            }
        }
        imported
    }

    fn outline(&mut self, items: &[OutlineItem], cursor: &mut na::Vector2<f64>) {
        for item in items {
            match item {
                OutlineItem::Element(element) => {
                    for content in element.contents() {
                        self.content(content, cursor);
                    }
                    let mut child = *cursor + na::vector![18.0, 0.0];
                    self.outline(element.children(), &mut child);
                    cursor.y = child.y;
                }
                OutlineItem::Group(group) => self.outline(group.outlines(), cursor),
            }
        }
    }

    fn content(&mut self, content: &Content, cursor: &mut na::Vector2<f64>) {
        cursor.y = match content {
            Content::RichText(text) => {
                let mut bottom = self.text(text.text(), *cursor, 17.0);
                for object in text.embedded_objects() {
                    if let EmbeddedObject::Ink(container) = object {
                        let start = self.strokes.len();
                        self.ink(container.ink(), na::vector![cursor.x, bottom], true);
                        for stroke in &self.strokes[start..] {
                            bottom = bottom.max(stroke.bounds().maxs.y + 6.0);
                        }
                    }
                }
                bottom
            }
            Content::Image(image) => self.image(image, *cursor),
            Content::EmbeddedFile(file) => self.attachment(file, *cursor),
            Content::Ink(ink) => {
                let start = self.strokes.len();
                self.ink(ink, *cursor, true);
                self.strokes[start..].iter().fold(cursor.y, |y, stroke| y.max(stroke.bounds().maxs.y + 6.0))
            }
            Content::Table(table) => {
                for row in table.contents() {
                    for cell in row.contents() {
                        for element in cell.contents() {
                            for content in element.contents() {
                                self.content(content, cursor);
                            }
                            self.outline(element.children(), cursor);
                        }
                    }
                }
                cursor.y
            }
            Content::Unknown => {
                self.warnings += 1;
                cursor.y
            }
        };
    }

    fn text(&mut self, text: &str, pos: na::Vector2<f64>, size: f64) -> f64 {
        if text.trim().is_empty() {
            return pos.y + size;
        }
        let mut style = crate::strokes::textstroke::TextStyle::default();
        style.font_size = size;
        style.set_max_width(Some(700.0));
        let stroke = TextStroke::new(text.replace('\u{fffc}', ""), pos, style);
        let bottom = stroke.bounds().maxs.y + 6.0;
        self.strokes.push(Stroke::TextStroke(stroke));
        bottom
    }

    fn image(&mut self, image: &Image, pos: na::Vector2<f64>) -> f64 {
        let pictures = [
            image.read(),
            image.web_picture().map(|picture| picture.read()),
        ];
        for reader in pictures.into_iter().flatten() {
            let size = image.layout_max_width().or(image.picture_width()).zip(image.layout_max_height().or(image.picture_height()))
                .filter(|(width, height)| width.is_finite() && height.is_finite() && *width > 0.0 && *height > 0.0)
                .map(|(width, height)| ImageSizeOption::ImposeSize(na::vector![
                    f64::from(width) * CSS_PX_PER_HALF_INCH, f64::from(height) * CSS_PX_PER_HALF_INCH
                ]))
                .unwrap_or(ImageSizeOption::RespectOriginalSize);
            if let Ok(stroke) = read_payload(reader).and_then(|bytes| BitmapImage::from_image_bytes(&bytes, pos, size)) {
                let bottom = stroke.bounds().maxs.y + 6.0;
                self.strokes.push(Stroke::BitmapImage(stroke));
                return bottom;
            }
        }
        self.warnings += 1;
        self.text(&format!("[Image: {}]", image.alt_text().or(image.image_filename()).unwrap_or("unavailable")), pos, 16.0)
    }

    fn attachment(&mut self, file: &EmbeddedFile, pos: na::Vector2<f64>) -> f64 {
        if file.data_status() == FileDataStatus::Available
            && let Ok(bytes) = read_payload(file.read())
        {
            self.attachments.push((file.filename().to_owned(), STANDARD.encode(bytes)));
        } else {
            self.warnings += 1;
        }
        self.text(&format!("[Attachment: {}]", file.filename()), pos, 16.0)
    }

    fn ink(&mut self, ink: &Ink, base: na::Vector2<f64>, inline: bool) {
        let pos = if inline {
            ink.bounding_box().map_or(base, |bounds| {
                base - na::vector![f64::from(bounds.x()), f64::from(bounds.y())] * CSS_PX_PER_INK_UNIT
            })
        } else {
            base + na::vector![half_inches(ink.offset_horizontal()), half_inches(ink.offset_vertical())]
        };
        for source in ink.ink_strokes() {
            let path = PenPath::try_from_elements(source.absolute_path().into_iter().filter_map(|point| {
                let point = na::vector![f64::from(point.x()), f64::from(point.y())] * CSS_PX_PER_INK_UNIT + pos;
                point.iter().all(|value| value.is_finite() && value.abs() < 100_000.0)
                    .then(|| Element::new(point, Element::PRESSURE_DEFAULT))
            }));
            let Some(path) = path else {
                self.warnings += 1;
                continue;
            };
            let [red, green, blue, _] = source.color().unwrap_or_default().to_le_bytes();
            let mut style = Style::Smooth(Default::default());
            style.set_stroke_width((f64::from(source.width().max(source.height())) * CSS_PX_PER_INK_UNIT).clamp(0.8, 48.0));
            style.set_stroke_color(Color::from((
                f64::from(red) / 255.0,
                f64::from(green) / 255.0,
                f64::from(blue) / 255.0,
                1.0 - f64::from(source.transparency().unwrap_or_default()) / 255.0,
            )));
            self.strokes.push(Stroke::BrushStroke(BrushStroke::from_penpath(path, style)));
        }
        for child in ink.child_groups() {
            self.ink(child, base, inline);
        }
    }
}

fn half_inches(value: Option<f32>) -> f64 {
    f64::from(value.filter(|value| value.is_finite()).unwrap_or_default()).clamp(0.0, 30_000.0) * CSS_PX_PER_HALF_INCH
}

fn page_position(x: Option<f32>, y: Option<f32>, fallback: na::Vector2<f64>) -> na::Vector2<f64> {
    na::vector![
        x.map_or(fallback.x, |x| MARGIN + half_inches(Some(x))),
        y.map_or(fallback.y, |y| MARGIN + 46.0 + half_inches(Some(y))),
    ]
}

fn read_payload(reader: impl Read) -> anyhow::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader.take(MAX_PAYLOAD + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() as u64 <= MAX_PAYLOAD, "OneNote payload exceeds 64 MiB");
    Ok(bytes)
}
