use crate::{Engine, engine::StrokeContent, strokes::Stroke};
use futures::channel::oneshot;
use p2d::bounding_volume::BoundingVolume;
use rnote_compose::shapes::Shapeable;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use anyhow::{Context, ensure};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PdfOrigin {
    pub digest: [u8; 32],
    pub index: usize,
}

fn page_origin(stroke: &Stroke) -> Option<&PdfOrigin> {
    match stroke {
        Stroke::BitmapImage(image) => image.pdf_origin.as_ref(),
        Stroke::VectorImage(image) => image.pdf_origin.as_ref(),
        _ => None,
    }
}

impl Engine {
    /// Export ink over the original selectable PDF pages.
    pub fn export_over_original_pdf(&self, source: Vec<u8>) -> oneshot::Receiver<anyhow::Result<Vec<u8>>> {
        let strokes = self.store.get_strokes_arc(&self.store.stroke_keys_as_rendered());
        let (sender, receiver) = oneshot::channel();
        rayon::spawn(move || {
            let result = (|| {
                let digest: [u8; 32] = Sha256::digest(&source).into();
                let mut pages = BTreeMap::new();
                for stroke in &strokes {
                    if let Some(origin) = page_origin(stroke) {
                        ensure!(origin.digest == digest, "The source does not match the imported PDF pages");
                        let transform = match stroke.as_ref() {
                            Stroke::BitmapImage(image) => &image.rectangle.transform.affine,
                            Stroke::VectorImage(image) => &image.rectangle.transform.affine,
                            _ => unreachable!(),
                        }.matrix();
                        ensure!(
                            transform[(0, 0)] > 0.0 && transform[(1, 1)] > 0.0
                                && transform[(0, 1)].abs() < 0.00001 && transform[(1, 0)].abs() < 0.00001,
                            "Rotated or flipped imported pages are unsupported",
                        );
                        ensure!(pages.insert(origin.index, stroke.bounds()).is_none(), "An imported PDF page was duplicated");
                    }
                }
                ensure!(
                    !pages.is_empty() && pages.keys().copied().eq(0..pages.len()),
                    "Import all pages of a PDF before exporting over the original",
                );
                let surface = cairo::PdfSurface::for_stream(1.0, 1.0, Vec::<u8>::new())?;
                {
                    let context = cairo::Context::new(&surface)?;
                    for (_, bounds) in pages {
                        let size = bounds.extents();
                        surface.set_size(size.x, size.y)?;
                        let content = StrokeContent::default().with_bounds(bounds).with_strokes(
                            strokes.iter().filter(|stroke| {
                                page_origin(stroke).is_none() && stroke.bounds().intersects(&bounds)
                            }).cloned().collect(),
                        );
                        context.save()?;
                        context.translate(-bounds.mins.x, -bounds.mins.y);
                        content.draw_to_cairo(&context, false, false, false, 0.0, Engine::STROKE_EXPORT_IMAGE_SCALE)?;
                        context.show_page()?;
                        context.restore()?;
                    }
                }
                let overlay = surface.finish_output_stream()
                    .map_err(|error| anyhow::anyhow!("Finishing PDF annotation layer: {error:?}"))?
                    .downcast::<Vec<u8>>()
                    .map_err(|_| anyhow::anyhow!("Reading PDF annotation layer"))?;
                compose(&source, &overlay)
            })();
            let _ = sender.send(result);
        });
        receiver
    }
}

/// Overlay a Cairo-generated transparent PDF without re-rendering the source page contents.
pub fn compose(source: &[u8], overlay: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut source = Document::load_mem(source).context("Reading source PDF")?;
    let mut overlay = Document::load_mem(overlay).context("Reading annotation layer")?;
    ensure!(!source.is_encrypted(), "Encrypted source PDFs are unsupported");
    let source_pages = source.get_pages();
    let overlay_pages = overlay.get_pages();
    ensure!(
        !source_pages.is_empty() && source_pages.len() == overlay_pages.len(),
        "Source and annotation page counts differ"
    );
    overlay.renumber_objects_with(source.max_id.checked_add(1).context("PDF object ID overflow")?);
    let overlay_pages = overlay.get_pages();

    let mut forms = Vec::with_capacity(source_pages.len());
    for (source_id, overlay_id) in source_pages.values().copied().zip(overlay_pages.values().copied()) {
        let target = page_box(&source, source_id)?;
        let placement = page_box(&overlay, overlay_id)?;
        let (resources, ids) = overlay.get_page_resources(overlay_id)?;
        let resources = match resources {
            Some(dictionary) => Object::Dictionary(dictionary.clone()),
            None => ids.first().map_or_else(
                || Object::Dictionary(Dictionary::new()),
                |id| Object::Reference(*id),
            ),
        };
        let mut form = dictionary! {
            "Type" => "XObject",
            "Subtype" => "Form",
            "FormType" => 1,
            "Resources" => resources,
            "BBox" => placement.map(|value| Object::Real(f64::from(value))).to_vec(),
        };
        if let Ok(group) = overlay.get_dictionary(overlay_id)?.get(b"Group") {
            form.set("Group", group.clone());
        }
        let contents = overlay.get_page_content_with_limit(overlay_id, 32 * 1024 * 1024)?;
        let mut form = Stream::new(form, contents);
        form.compress()?;
        forms.push((source_id, target, placement, form));
    }

    source.max_id = overlay.max_id.max(source.max_id);
    source.objects.extend(overlay.objects);
    for (page, target, placement, form) in forms {
        let id = source.add_object(form);
        let name = format!("ShayprInk{}", id.0);
        source.add_xobject(page, name.as_bytes(), id)?;
        let sx = (target[2] - target[0]) / (placement[2] - placement[0]);
        let sy = (target[3] - target[1]) / (placement[3] - placement[1]);
        let tx = target[0] - placement[0] * sx;
        let ty = target[1] - placement[1] * sy;
        let previous = source.get_page_contents(page);
        let prefix = source.add_object(Stream::new(Dictionary::new(), b"q\n".to_vec()));
        let suffix = source.add_object(Stream::new(
            Dictionary::new(),
            format!("Q\nq\n{sx:.8} 0 0 {sy:.8} {tx:.8} {ty:.8} cm\n/{name} Do\nQ\n").into_bytes(),
        ));
        let contents = std::iter::once(prefix).chain(previous).chain([suffix])
            .map(Object::Reference).collect::<Vec<_>>();
        source.get_object_mut(page)?.as_dict_mut()?.set("Contents", contents);
    }
    source.prune_objects();
    let mut bytes = Vec::new();
    source.save_to(&mut bytes)?;
    Ok(bytes)
}

fn page_box(document: &Document, mut id: ObjectId) -> anyhow::Result<[f32; 4]> {
    let mut media = None;
    let mut crop = None;
    let mut rotation = None;
    for _ in 0..64 {
        let page = document.get_dictionary(id)?;
        if media.is_none() { media = page.get(b"MediaBox").ok(); }
        if crop.is_none() { crop = page.get(b"CropBox").ok(); }
        if rotation.is_none() { rotation = page.get(b"Rotate").ok(); }
        let Ok(parent) = page.get(b"Parent").and_then(Object::as_reference) else { break; };
        id = parent;
    }
    if let Some(rotation) = rotation {
        ensure!(rotation.as_i64()? % 360 == 0, "Rotated source pages are unsupported");
    }
    let object = crop.or(media).context("PDF page has no box")?;
    let object = if let Ok(id) = object.as_reference() { document.get_object(id)? } else { object };
    let values = object.as_array()?;
    ensure!(values.len() == 4, "Invalid PDF page box");
    let mut rect = [0.0; 4];
    for (coord, value) in rect.iter_mut().zip(values) {
        *coord = value.as_float()?;
    }
    ensure!(
        rect.iter().all(|value| value.is_finite()) && rect[2] > rect[0] && rect[3] > rect[1],
        "Invalid PDF page bounds"
    );
    Ok(rect)
}

#[cfg(test)]
mod tests {
    fn pdf(text: Option<&str>) -> Vec<u8> {
        let surface = cairo::PdfSurface::for_stream(200.0, 240.0, Vec::<u8>::new()).unwrap();
        {
            let context = cairo::Context::new(&surface).unwrap();
            if let Some(text) = text {
                context.set_font_size(15.0);
                context.move_to(15.0, 40.0);
                context.show_text(text).unwrap();
            } else {
                context.set_source_rgb(1.0, 0.0, 0.0);
                context.rectangle(80.0, 100.0, 25.0, 25.0);
                context.fill().unwrap();
            }
            context.show_page().unwrap();
        }
        *surface.finish_output_stream().unwrap().downcast::<Vec<u8>>().unwrap()
    }

    #[test]
    fn import_and_snapshot_can_export_only_ink_onto_matching_source() {
        use futures::executor::block_on;
        use crate::{Engine, strokes::{Stroke, shapestroke::ShapeStroke}};
        use rnote_compose::{Style, shapes::{Line, Shape}};

        let source = pdf(Some("Searchable source page"));
        let mut engine = Engine::default();
        let backgrounds = block_on(engine.generate_pdf_pages_from_bytes(
            source.clone(), na::vector![25.0, 40.0], None, None,
        )).unwrap().unwrap();
        let bounds = rnote_compose::shapes::Shapeable::bounds(&backgrounds[0].0);
        let _ = engine.import_generated_content(backgrounds, false);
        let line = Line::new(
            bounds.mins.coords + bounds.extents() * 0.5,
            bounds.mins.coords + bounds.extents() * 0.7,
        );
        let _ = engine.import_generated_content(
            vec![(Stroke::ShapeStroke(ShapeStroke::new(Shape::Line(line), Style::default())), None)], false,
        );
        let bytes = serde_json::to_vec(&engine.take_snapshot()).unwrap();
        let mut reopened = Engine::default();
        let _ = reopened.load_snapshot(serde_json::from_slice(&bytes).unwrap());
        let wrong_pdf = pdf(Some("Different source page"));
        assert!(block_on(reopened.export_over_original_pdf(wrong_pdf)).unwrap().is_err());
        let exported = block_on(reopened.export_over_original_pdf(source.clone())).unwrap().unwrap();
        let doc = lopdf::Document::load_mem(&exported).unwrap();
        assert!(doc.extract_text(&[1]).unwrap().contains("Searchable source page"));
        assert!(exported.len() < source.len() * 2, "overlay unexpectedly duplicates page content");
    }

    #[test]
    fn retains_selectable_text_and_renders_overlay_ink() {
        let original = pdf(Some("Original selectable text"));
        let ink = pdf(None);
        let output = super::compose(&original, &ink).unwrap();
        let parsed = lopdf::Document::load_mem(&output).unwrap();
        assert!(parsed.extract_text(&[1]).unwrap().contains("Original selectable text"));
        let pdf = hayro::hayro_syntax::Pdf::new(std::sync::Arc::new(output)).unwrap();
        let png = hayro::render(&pdf.pages()[0], &Default::default(), &Default::default())
            .into_png().unwrap();
        let image = image::load_from_memory(&png).unwrap().to_rgb8();
        let pixel = image.get_pixel(90, 110);
        assert!(pixel[0] > 230 && pixel[1] < 25 && pixel[2] < 25);
    }
}
