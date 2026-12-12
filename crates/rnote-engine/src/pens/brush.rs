// Imports
use super::PenBehaviour;
use super::PenStyle;
use super::pensconfig::brushconfig::BrushStyle;
use crate::engine::{EngineView, EngineViewMut};
use crate::store::StrokeKey;
use crate::store::chrono_comp::StrokeLayer;
use crate::strokes::BrushStroke;
use crate::strokes::Stroke;
use crate::{Drawable, DrawableOnDoc, Engine, WidgetFlags};
use p2d::bounding_volume::{Aabb, BoundingVolume};
use piet::RenderContext;
use rnote_compose::Constraints;
use rnote_compose::{PenPath, Style};
use rnote_compose::builders::buildable::{Buildable, BuilderCreator, BuilderProgress};
use rnote_compose::builders::{
    PenPathBuilderType, PenPathCurvedBuilder, PenPathModeledBuilder, PenPathSimpleBuilder,
};
use rnote_compose::eventresult::{EventPropagation, EventResult};
use rnote_compose::penevent::{PenEvent, PenProgress};
use rnote_compose::penpath::{Element, Segment};
use rnote_compose::shapes::Shapeable;
use std::time::Instant;

#[derive(Debug)]
enum BrushState {
    Idle,
    Drawing {
        path_builder: Box<dyn Buildable<Emit = Segment>>,
        current_stroke_key: StrokeKey,
        preview_style: Style,
    },
}

#[derive(Debug)]
pub struct Brush {
    state: BrushState,
}

impl Default for Brush {
    fn default() -> Self {
        Self {
            state: BrushState::Idle,
        }
    }
}

impl PenBehaviour for Brush {
    fn init(&mut self, _engine_view: &EngineView) -> WidgetFlags {
        WidgetFlags::default()
    }

    fn deinit(&mut self) -> WidgetFlags {
        WidgetFlags::default()
    }

    fn style(&self) -> PenStyle {
        PenStyle::Brush
    }

    fn update_state(&mut self, _engine_view: &mut EngineViewMut) -> WidgetFlags {
        WidgetFlags::default()
    }

    fn handle_event(
        &mut self,
        event: PenEvent,
        now: Instant,
        engine_view: &mut EngineViewMut,
    ) -> (EventResult<PenProgress>, WidgetFlags) {
        let mut widget_flags = WidgetFlags::default();

        let event_result = match (&mut self.state, event) {
            (BrushState::Idle, PenEvent::Down { element, .. }) => {
                if !element.filter_by_bounds(
                    engine_view
                        .document
                        .bounds()
                        .loosened(Self::INPUT_OVERSHOOT),
                ) {
                    #[cfg(feature = "ui")]
                    {
                        if engine_view.config.pens_config.brush_config.style == BrushStyle::Marker {
                            play_marker_sound(engine_view);
                        } else {
                            trigger_brush_sound(engine_view);
                        }
                    }

                    engine_view
                        .config
                        .pens_config
                        .brush_config
                        .new_style_seeds();

                    let preview_style = Self::get_preview_style(&engine_view.as_im());
                    let brushstroke =
                        Stroke::BrushStroke(BrushStroke::new(element, preview_style.clone()));

                    let current_stroke_key = engine_view.store.insert_stroke(
                        brushstroke,
                        Some(
                            engine_view
                                .config
                                .pens_config
                                .brush_config
                                .layer_for_current_options(),
                        ),
                    );

                    engine_view.store.regenerate_rendering_for_stroke(
                        current_stroke_key,
                        engine_view.camera.viewport(),
                        engine_view.camera.image_scale(),
                    );

                    self.state = BrushState::Drawing {
                        path_builder: new_builder(
                            engine_view.config.pens_config.brush_config.builder_type,
                            element,
                            now,
                        ),
                        current_stroke_key,
                        preview_style,
                    };

                    EventResult {
                        handled: true,
                        propagate: EventPropagation::Stop,
                        progress: PenProgress::InProgress,
                    }
                } else {
                    EventResult {
                        handled: false,
                        propagate: EventPropagation::Proceed,
                        progress: PenProgress::Idle,
                    }
                }
            }
            (BrushState::Idle, _) => EventResult {
                handled: false,
                propagate: EventPropagation::Proceed,
                progress: PenProgress::Idle,
            },
            (
                BrushState::Drawing {
                    current_stroke_key, ..
                },
                PenEvent::Cancel,
            ) => {
                if let Some(Stroke::BrushStroke(brushstroke)) =
                    engine_view.store.get_stroke_mut(*current_stroke_key)
                {
                    brushstroke.style = engine_view
                        .config
                        .pens_config
                        .brush_config
                        .style_for_current_options();
                }

                // Finish up the last stroke
                engine_view
                    .store
                    .update_geometry_for_stroke(*current_stroke_key);
                engine_view.store.regenerate_rendering_for_stroke_threaded(
                    engine_view.tasks_tx.clone(),
                    *current_stroke_key,
                    engine_view.camera.viewport(),
                    engine_view.camera.image_scale(),
                );
                widget_flags |= engine_view
                    .document
                    .resize_autoexpand(engine_view.store, engine_view.camera);

                self.state = BrushState::Idle;

                widget_flags |= engine_view.store.record(Instant::now());
                widget_flags.store_modified = true;

                EventResult {
                    handled: true,
                    propagate: EventPropagation::Stop,
                    progress: PenProgress::Finished,
                }
            }
            (
                BrushState::Drawing {
                    path_builder,
                    current_stroke_key,
                    ..
                },
                pen_event,
            ) => {
                let builder_result =
                    path_builder.handle_event(pen_event, now, Constraints::default());
                let handled = builder_result.handled;
                let propagate = builder_result.propagate;

                let progress = match builder_result.progress {
                    BuilderProgress::InProgress => {
                        #[cfg(feature = "ui")]
                        {
                            if engine_view.config.pens_config.brush_config.style
                                != BrushStyle::Marker
                            {
                                trigger_brush_sound(engine_view);
                            }
                        }

                        PenProgress::InProgress
                    }
                    BuilderProgress::EmitContinue(segments) => {
                        #[cfg(feature = "ui")]
                        {
                            if engine_view.config.pens_config.brush_config.style
                                != BrushStyle::Marker
                            {
                                trigger_brush_sound(engine_view);
                            }
                        }

                        let n_segments = segments.len();

                        if n_segments != 0 {
                            if let Some(Stroke::BrushStroke(brushstroke)) =
                                engine_view.store.get_stroke_mut(*current_stroke_key)
                            {
                                brushstroke.extend_w_segments(segments);
                                widget_flags.store_modified = true;
                            }

                            engine_view.store.append_rendering_last_segments(
                                engine_view.tasks_tx.clone(),
                                *current_stroke_key,
                                n_segments,
                                engine_view.camera.viewport(),
                                engine_view.camera.image_scale(),
                            );
                        }

                        PenProgress::InProgress
                    }
                    BuilderProgress::Finished(segments) => {
                        let n_segments = segments.len();

                        if n_segments != 0 {
                            if let Some(Stroke::BrushStroke(brushstroke)) =
                                engine_view.store.get_stroke_mut(*current_stroke_key)
                            {
                                brushstroke.extend_w_segments(segments);
                                widget_flags.store_modified = true;
                            }

                            engine_view.store.append_rendering_last_segments(
                                engine_view.tasks_tx.clone(),
                                *current_stroke_key,
                                n_segments,
                                engine_view.camera.viewport(),
                                engine_view.camera.image_scale(),
                            );
                        }

                        if let Some(Stroke::BrushStroke(brushstroke)) =
                            engine_view.store.get_stroke_mut(*current_stroke_key)
                        {
                            brushstroke.style = engine_view
                                .config
                                .pens_config
                                .brush_config
                                .style_for_current_options();
                        }

                        // Finish up the last stroke
                        engine_view
                            .store
                            .update_geometry_for_stroke(*current_stroke_key);
                        engine_view.store.regenerate_rendering_for_stroke_threaded(
                            engine_view.tasks_tx.clone(),
                            *current_stroke_key,
                            engine_view.camera.viewport(),
                            engine_view.camera.image_scale(),
                        );
                        widget_flags |= engine_view
                            .document
                            .resize_autoexpand(engine_view.store, engine_view.camera);

                        self.state = BrushState::Idle;

                        widget_flags |= engine_view.store.record(Instant::now());
                        widget_flags.store_modified = true;

                        PenProgress::Finished
                    }
                };

                EventResult {
                    handled,
                    propagate,
                    progress,
                }
            }
        };

        (event_result, widget_flags)
    }
}

impl DrawableOnDoc for Brush {
    fn bounds_on_doc(&self, engine_view: &EngineView) -> Option<Aabb> {
        let style = engine_view
            .config
            .pens_config
            .brush_config
            .style_for_current_options();

        match &self.state {
            BrushState::Idle => None,
            BrushState::Drawing { path_builder, .. } => {
                path_builder.bounds(&style, engine_view.camera.zoom())
            }
        }
    }

    fn draw_on_doc(
        &self,
        cx: &mut piet_cairo::CairoRenderContext,
        engine_view: &EngineView,
    ) -> anyhow::Result<()> {
        cx.save().map_err(|e| anyhow::anyhow!("{e:?}"))?;

        match &self.state {
            BrushState::Idle => {}
            BrushState::Drawing {
                path_builder,
                preview_style,
                ..
            } => {
                match engine_view.config.pens_config.brush_config.style {
                    BrushStyle::Marker => {
                        // Don't draw the marker, as the pen would render on top of other strokes, while the stroke itself would render underneath them.
                    }
                    BrushStyle::Solid | BrushStyle::Textured => {
                        path_builder.draw_styled(
                            cx,
                            preview_style,
                            engine_view.camera.total_zoom(),
                        );
                    }
                }
            }
        }

        cx.restore().map_err(|e| anyhow::anyhow!("{e:?}"))?;
        Ok(())
    }
}

impl Brush {
    const INPUT_OVERSHOOT: f64 = 30.0;

    fn get_preview_style(engine_view: &EngineView) -> Style {
        let mut style = engine_view
            .config
            .pens_config
            .brush_config
            .style_for_current_options();

        if let Some(mut stroke_color) = style.stroke_color() {
            stroke_color.a = 1.0;
            style.set_stroke_color(stroke_color);
        }

        style
    }
}

#[derive(Debug)]
enum HeldShape {
    Line { start: Element },
    Arrow {
        start: Element,
        tip: na::Vector2<f64>,
        tip_handle: Option<na::Vector2<f64>>,
        head_ratio: f64,
    },
    ArrowHead {
        shaft: StrokeKey,
        tip: na::Vector2<f64>,
        back: na::Vector2<f64>,
        handle_radius: f64,
    },
    Ellipse {
        center: na::Vector2<f64>,
        axes: na::Vector2<f64>,
        handle_radius: f64,
    },
    Polygon {
        center: na::Vector2<f64>,
        vertices: Vec<na::Vector2<f64>>,
        handle_radius: f64,
    },
}

impl HeldShape {
    fn fit(samples: &[Element], zoom: f64) -> Option<Self> {
        let first = *samples.first()?;
        let last = *samples.last()?;
        if samples.len() < 3 {
            return None;
        }

        let span = last.pos - first.pos;
        let length = span.norm();
        let path_length: f64 = samples.windows(2)
            .map(|pair| (pair[1].pos - pair[0].pos).norm()).sum();
        if let Some(arrow) = fit_arrow(samples, zoom, false) {
            return Some(arrow);
        }

        if length * zoom >= 30.0 && path_length <= length * 1.30 {
            let tolerance = (length * 0.11).max(4.0 / zoom);
            if samples.iter().all(|point| {
                let offset = point.pos - first.pos;
                (span.x * offset.y - span.y * offset.x).abs() <= tolerance * length
            }) {
                return Some(Self::Line { start: first });
            }
        }

        // A head-first stroke finishes at the tail. Keep its tip anchored
        // while the user adjusts the shaft before lifting.
        if length * zoom >= 16.0 && path_length > length * 1.1 {
            let reversed: Vec<_> = samples.iter().rev().copied().collect();
            if let Some(arrow) = fit_arrow(&reversed, zoom, true) {
                return Some(arrow);
            }
        }

        let (min, max) = samples.iter().fold((first.pos, first.pos), |(min, max), point| {
            (min.inf(&point.pos), max.sup(&point.pos))
        });
        let size = max - min;
        let radius = (size.x + size.y) * 0.25;
        let center = (min + max) * 0.5;
        let handle_radius = (last.pos - center).norm();
        if size.x.min(size.y) * zoom >= 14.0
            && length <= size.norm() * 0.28
            && path_length >= (size.x + size.y) * 1.55
            && path_length <= (size.x + size.y) * 2.6
            && let Some(vertices) = fit_box(samples, min, max)
        {
            return Some(Self::Polygon {
                center,
                vertices,
                handle_radius,
            });
        }
        if size.x.min(size.y) * zoom >= 14.0
            && length <= (size.x.min(size.y) * 0.32).max(8.0 / zoom)
            && path_length >= (size.x + size.y) * 1.45
            && let Some(vertices) = fit_closed_polygon(samples, (size.norm() * 0.065).max(3.5 / zoom))
        {
            return Some(Self::Polygon { center, vertices, handle_radius });
        }

        if samples.len() < 7 || size.x.min(size.y) * zoom < 18.0
            || length > radius * 0.95 || path_length < 4.2 * radius
        {
            return None;
        }
        let mut axes = size * 0.5;
        let error = samples.iter().map(|point| {
            ((point.pos - center).component_div(&axes).norm() - 1.0).abs()
        }).sum::<f64>() / samples.len() as f64;
        if error > 0.19 {
            return None;
        }
        if axes.x.min(axes.y) >= axes.x.max(axes.y) * 0.85 {
            axes = na::Vector2::repeat(radius);
        }
        Some(Self::Ellipse { center, axes, handle_radius })
    }

    fn path(&self, endpoint: Element) -> PenPath {
        let scale = |center: &na::Vector2<f64>, handle_radius: f64| {
            if handle_radius > 0.0 {
                ((endpoint.pos - center).norm() / handle_radius).max(0.06)
            } else {
                1.0
            }
        };
        let point = |position| Element::new(position, endpoint.pressure);
        match self {
            Self::Line { start } => {
                PenPath::new_w_segments(*start, [Segment::LineTo { end: endpoint }])
            }
            Self::Arrow {
                start,
                tip,
                tip_handle,
                head_ratio,
            } => {
                let (start, tip) = match tip_handle {
                    Some(handle) => (*start, tip + (endpoint.pos - handle)),
                    None => (endpoint, *tip),
                };
                let shaft = tip - start.pos;
                let back = -shaft * *head_ratio;
                let side = na::vector![-back.y, back.x] * 0.55;
                PenPath::new_w_segments(
                    start,
                    [tip, tip + back + side, tip, tip + back - side]
                        .into_iter()
                        .map(|position| Segment::LineTo {
                            end: point(position),
                        }),
                )
            }
            Self::ArrowHead {
                shaft: _,
                tip,
                back,
                handle_radius,
            } => {
                let back = back * scale(tip, *handle_radius);
                let side = na::vector![-back.y, back.x] * 0.55;
                PenPath::new_w_segments(
                    point(tip + back + side),
                    [
                        Segment::LineTo { end: point(*tip) },
                        Segment::LineTo {
                            end: point(tip + back - side),
                        },
                    ],
                )
            }
            Self::Ellipse { center, axes, handle_radius } => {
                let zoom = scale(center, *handle_radius);
                let at = |index: usize| {
                    let angle = std::f64::consts::TAU * (index % 64) as f64 / 64.0;
                    point(center + na::vector![angle.cos(), angle.sin()].component_mul(axes) * zoom)
                };
                PenPath::new_w_segments(at(0), (1..=64).map(|i| Segment::LineTo { end: at(i) }))
            }
            Self::Polygon { center, vertices, handle_radius } => {
                let zoom = scale(center, *handle_radius);
                let at = |vertex: &na::Vector2<f64>| point(center + (vertex - center) * zoom);
                PenPath::new_w_segments(
                    at(&vertices[0]),
                    vertices[1..].iter().chain(&vertices[..1]).map(|vertex| Segment::LineTo { end: at(vertex) }),
                )
            }
        }
    }
}

// Match a separately drawn chevron to either end of a nearby straight stroke.
// Leave the shaft untouched so undoing the head restores the original ink.
fn fit_arrow_head(samples: &[Element], engine: &Engine) -> Option<HeldShape> {
    let zoom = engine.camera.total_zoom();
    let a = samples.first()?.pos;
    let b = samples.last()?.pos;
    let width = (b - a).norm();
    if samples.len() < 3 || width * zoom < 8.0 {
        return None;
    }
    let middle = (a + b) * 0.5;
    let bounds = Aabb::from_half_extents(middle.into(), na::Vector2::repeat(width * 1.8));
    let mut best = None;
    let mut distance = f64::INFINITY;
    for key in engine
        .store
        .stroke_keys_as_rendered_intersecting_bounds(bounds)
        .into_iter()
        .rev()
    {
        let Some(Stroke::BrushStroke(stroke)) = engine.store.get_stroke_ref(key) else {
            continue;
        };
        let path = &stroke.path;
        let Some(last) = path.segments.last() else {
            continue;
        };
        let first = path.start.pos;
        let last = last.end().pos;
        let length = (last - first).norm();
        if length * zoom < 30.0 || width > length * 0.85 {
            continue;
        }
        let (tail, tip) = if (middle - last).norm() < (middle - first).norm() {
            (first, last)
        } else {
            (last, first)
        };
        let axis = (tip - tail) / length;
        let side = na::vector![-axis.y, axis.x];
        // The two wings must straddle the shaft, with the bend near its end.
        if (a - tip).dot(&side) * (b - tip).dot(&side) >= 0.0
            || (a - b).dot(&axis).abs() > width * 0.5
            || (middle - tip).dot(&side).abs() > width * 0.25
            || path
                .segments
                .iter()
                .any(|s| (s.end().pos - tail).dot(&side).abs() > length * 0.07)
        {
            continue;
        }
        let (index, apex) = samples
            .iter()
            .enumerate()
            .max_by(|(_, p), (_, q)| p.pos.dot(&axis).total_cmp(&q.pos.dot(&axis)))?;
        let gap = (apex.pos - tip).norm();
        let depth = (apex.pos - middle).dot(&axis);
        if gap >= distance
            || gap > (width * 0.42).max(6.0 / zoom)
            || depth < width * 0.32
            || depth > width * 1.8
            || depth > length * 0.6
            || (apex.pos - middle).dot(&side).abs() > width * 0.25
            || index == 0
            || index + 1 == samples.len()
        {
            continue;
        }
        let straight = |wing: &[Element], end: na::Vector2<f64>| {
            let delta = end - apex.pos;
            wing.iter().all(|p| {
                let t = ((p.pos - apex.pos).dot(&delta) / delta.norm_squared()).clamp(0.0, 1.0);
                (p.pos - apex.pos - delta * t).norm() <= width * 0.16
            })
        };
        if straight(&samples[..index], a) && straight(&samples[index..], b) {
            distance = gap;
            best = Some(HeldShape::ArrowHead {
                shaft: key,
                tip,
                back: -axis * depth,
                handle_radius: (b - tip).norm(),
            });
        }
    }
    best
}

fn fit_arrow(samples: &[Element], zoom: f64, head_first: bool) -> Option<HeldShape> {
    let start = *samples.first()?;
    let handle = samples.last()?.pos;
    // A retraced head can overshoot the first tip. Use the first arrival
    // near the farthest point so both wings remain in the head samples.
    let far = samples
        .iter()
        .map(|p| (p.pos - start.pos).norm())
        .fold(0.0, f64::max);
    if far * zoom < 36.0 {
        return None;
    }
    let tip_index = samples
        .iter()
        .position(|p| (p.pos - start.pos).norm() >= far * 0.97)?;
    let tip = samples[tip_index].pos;
    let shaft = tip - start.pos;
    let length = shaft.norm();
    let forward = shaft / length;
    let side = na::vector![-forward.y, forward.x];
    if samples[..tip_index]
        .iter()
        .any(|p| (p.pos - start.pos).dot(&side).abs() > length * 0.1)
    {
        return None;
    }
    let mut wings = [0.0_f64; 2];
    for p in &samples[tip_index + 1..] {
        let offset = p.pos - tip;
        let depth = -offset.dot(&forward);
        let lateral = offset.dot(&side);
        if depth > length * 0.55 || lateral.abs() > length * 0.4 {
            return None;
        }
        if depth >= (length * 0.045).max(4.0 / zoom)
            && lateral.abs() >= (depth * 0.18).max(2.5 / zoom)
        {
            let wing = &mut wings[usize::from(lateral > 0.0)];
            *wing = wing.max(depth);
        }
    }
    let longest = wings[0].max(wings[1]);
    if longest == 0.0 || wings[0].min(wings[1]) < longest * 0.3 {
        return None;
    }
    Some(HeldShape::Arrow {
        start,
        tip,
        tip_handle: (!head_first).then_some(handle),
        head_ratio: ((wings[0] + wings[1]) * 0.5 / length).clamp(0.07, 0.4),
    })
}

// Match all four sides and corners even when the closing stroke stops
// short. Keep the entire drawn extent, including the bottom edge.
fn fit_box(
    samples: &[Element],
    min: na::Vector2<f64>,
    max: na::Vector2<f64>,
) -> Option<Vec<na::Vector2<f64>>> {
    let size = max - min;
    let corners = [
        min,
        na::vector![max.x, min.y],
        max,
        na::vector![min.x, max.y],
    ];
    let mut hits = [false; 4];
    for s in samples {
        let p = (s.pos - min).component_div(&size);
        let dx = p.x.min(1.0 - p.x);
        let dy = p.y.min(1.0 - p.y);
        if dx.min(dy) > 0.15 {
            return None;
        }
        if dx + dy <= 0.19 {
            hits[usize::from(p.x > 0.5) + 2 * usize::from(p.y > 0.5)] = true;
        }
    }
    hits.iter().all(|hit| *hit).then(|| corners.to_vec())
}

fn fit_closed_polygon(samples: &[Element], tolerance: f64) -> Option<Vec<na::Vector2<f64>>> {
    let start = samples.first()?.pos;
    let split = samples.iter().enumerate().max_by(|(_, a), (_, b)| {
        (a.pos - start).norm_squared().total_cmp(&(b.pos - start).norm_squared())
    })?.0;
    let mut points: Vec<_> = samples.iter().map(|sample| sample.pos).collect();
    if *points.last()? != start {
        points.push(start);
    }
    let mut corners = vec![start];
    simplify_edges(&points[..=split], tolerance, &mut corners)?;
    simplify_edges(&points[split..], tolerance, &mut corners)?;
    corners.pop();
    if corners.len() >= 4 {
        let before = corners[0] - *corners.last()?;
        let after = corners[1] - corners[0];
        if before.normalize().dot(&after.normalize()) > 0.87 {
            corners.remove(0);
        }
    }
    if !matches!(corners.len(), 3 | 4) {
        return None;
    }
    let edges: Vec<_> = (0..corners.len()).map(|i| corners[(i + 1) % corners.len()] - corners[i]).collect();
    let turns: Vec<_> = (0..edges.len()).map(|i| {
        let a = edges[i];
        let b = edges[(i + 1) % edges.len()];
        (a.x * b.y - a.y * b.x) / (a.norm() * b.norm())
    }).collect();
    if !(turns.iter().all(|turn| *turn > 0.30) || turns.iter().all(|turn| *turn < -0.30)) {
        return None;
    }
    if corners.len() == 3 {
        return Some(corners);
    }

    // Project onto a perpendicular basis to make the four corners exact right angles.
    if turns.iter().any(|turn| turn.abs() < 0.86) {
        return None;
    }
    let start = corners[0];
    let u = edges[0].normalize();
    let v = na::vector![-u.y, u.x] * turns[0].signum();
    let (width, height) = corners.iter().fold((0.0_f64, 0.0_f64), |(w, h), p| {
        let delta = p - start;
        (w.max(delta.dot(&u)), h.max(delta.dot(&v)))
    });
    (width > tolerance * 2.0 && height > tolerance * 2.0).then(|| vec![
        start, start + u * width, start + u * width + v * height, start + v * height,
    ])
}

fn simplify_edges(points: &[na::Vector2<f64>], tolerance: f64, output: &mut Vec<na::Vector2<f64>>) -> Option<()> {
    if points.len() < 2 || output.len() > 5 {
        return None;
    }
    let start = points[0];
    let end = *points.last()?;
    let axis = end - start;
    let length = axis.norm();
    let distance = |point: &na::Vector2<f64>| {
        let delta = point - start;
        if length == 0.0 { delta.norm() } else { (axis.x * delta.y - axis.y * delta.x).abs() / length }
    };
    let candidate = (1..points.len() - 1).map(|i| (i, distance(&points[i])))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((index, maximum)) = candidate && maximum > tolerance {
        simplify_edges(&points[..=index], tolerance, output)?;
        simplify_edges(&points[index..], tolerance, output)?;
    } else {
        output.push(end);
    }
    Some(())
}

/// An in-progress brush stroke owned by one touch contact.
///
/// Keep this outside the stroke store until the contact ends so undo and saving
/// cannot capture another contact's unfinished stroke.
#[derive(Debug)]
pub struct TouchBrushStroke {
    path_builder: Box<dyn Buildable<Emit = Segment>>,
    stroke: BrushStroke,
    layer: StrokeLayer,
    last_element: Element,
    samples: Option<Vec<Element>>,
    shape: Option<HeldShape>,
}

impl TouchBrushStroke {
    pub fn update(&mut self, element: Element, now: Instant) {
        self.last_element = element;
        if let Some(shape) = &self.shape {
            self.stroke.path = shape.path(element);
            return;
        }
        if let Some(samples) = self.samples.as_mut() {
            samples.push(element);
        }
        self.push(
            PenEvent::Down {
                element,
                modifier_keys: Default::default(),
            },
            now,
        );
    }

    pub fn snap_held_shape(&mut self, engine: &Engine) -> bool {
        let zoom = engine.camera.total_zoom();
        let Some(shape) = self.samples.as_deref().and_then(|samples| {
            HeldShape::fit(samples, zoom).or_else(|| fit_arrow_head(samples, engine))
        }) else {
            return false;
        };
        self.stroke.path = shape.path(self.last_element);
        self.shape = Some(shape);
        self.samples = None;
        true
    }

    fn push(&mut self, event: PenEvent, now: Instant) {
        let result = self
            .path_builder
            .handle_event(event, now, Constraints::default());
        if let BuilderProgress::EmitContinue(segments) | BuilderProgress::Finished(segments) =
            result.progress
        {
            self.stroke.extend_w_segments(segments);
        }
    }
}

impl DrawableOnDoc for TouchBrushStroke {
    fn bounds_on_doc(&self, view: &EngineView) -> Option<Aabb> {
        let bounds = self.stroke.bounds();
        if self.shape.is_some() {
            return Some(bounds);
        }
        Some(
            self.path_builder
                .bounds(&self.stroke.style, view.camera.total_zoom())
                .map_or(bounds, |tail| bounds.merged(&tail)),
        )
    }

    fn draw_on_doc(
        &self,
        cx: &mut piet_cairo::CairoRenderContext,
        view: &EngineView,
    ) -> anyhow::Result<()> {
        self.stroke.draw(cx, view.camera.image_scale())?;
        if self.shape.is_none() {
            self.path_builder.draw_styled(cx, &self.stroke.style, view.camera.total_zoom());
        }
        Ok(())
    }
}

impl Engine {
    pub fn begin_touch_brush(&self, element: Element, now: Instant, shape_assist: bool) -> Option<TouchBrushStroke> {
        if element.filter_by_bounds(self.document.bounds().loosened(Brush::INPUT_OVERSHOOT)) {
            return None;
        }

        let mut config = self.config.read().pens_config.brush_config.clone();
        config.new_style_seeds();
        Some(TouchBrushStroke {
            path_builder: new_builder(config.builder_type, element, now),
            stroke: BrushStroke::new(element, config.style_for_current_options()),
            layer: config.layer_for_current_options(),
            last_element: element,
            samples: shape_assist.then(|| vec![element]),
            shape: None,
        })
    }

    pub fn commit_touch_brush(
        &mut self,
        mut touch: TouchBrushStroke,
        element: Option<Element>,
        now: Instant,
    ) -> WidgetFlags {
        let endpoint = element.unwrap_or(touch.last_element);
        if let Some(shape) = &touch.shape {
            touch.stroke.path = shape.path(endpoint);
        } else {
            touch.push(PenEvent::Up {
                element: endpoint,
                modifier_keys: Default::default(),
            }, now);
        }
        let key = self
            .store
            .insert_stroke(Stroke::BrushStroke(touch.stroke), Some(touch.layer));
        self.store.update_geometry_for_stroke(key);
        self.store.regenerate_rendering_for_stroke_threaded(
            self.engine_tasks_tx(),
            key,
            self.camera.viewport(),
            self.camera.image_scale(),
        );
        let mut flags = self.document.resize_autoexpand(&self.store, &self.camera);
        flags |= self.store.record(now);
        if let Some(shape) = touch.shape {
            let mut keys = vec![key];
            if let HeldShape::ArrowHead { shaft, .. } = shape
                && self.store.trashed(shaft) == Some(false)
            {
                keys.push(shaft);
            }
            flags |= self.select_created_shapes(&keys);
        }
        flags.store_modified = true;
        flags.redraw = true;
        flags
    }

}

#[cfg(feature = "ui")]
fn play_marker_sound(engine_view: &mut EngineViewMut) {
    if let Some(audioplayer) = engine_view.audioplayer {
        audioplayer.play_random_marker_sound();
    }
}

#[cfg(feature = "ui")]
fn trigger_brush_sound(engine_view: &mut EngineViewMut) {
    if let Some(audioplayer) = engine_view.audioplayer.as_mut() {
        audioplayer.trigger_random_brush_sound();
    }
}

fn new_builder(
    builder_type: PenPathBuilderType,
    element: Element,
    now: Instant,
) -> Box<dyn Buildable<Emit = Segment>> {
    match builder_type {
        PenPathBuilderType::Simple => Box::new(PenPathSimpleBuilder::start(element, now)),
        PenPathBuilderType::Curved => Box::new(PenPathCurvedBuilder::start(element, now)),
        PenPathBuilderType::Modeled => Box::new(PenPathModeledBuilder::start(element, now)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_held_lines_and_closed_circles_without_snapping_a_zigzag() {
        let element = |x, y| Element::new(na::vector![x, y], Element::PRESSURE_DEFAULT);
        let line: Vec<_> = (0..10).map(|i| element(i as f64 * 12.0, (i % 3) as f64)).collect();
        let zigzag: Vec<_> = (0..10).map(|i| element(i as f64 * 12.0, (i % 2) as f64 * 35.0)).collect();
        let circle: Vec<_> = (0..=32).map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / 32.0;
            element(angle.cos() * 35.0, angle.sin() * 34.0)
        }).collect();
        assert!(matches!(HeldShape::fit(&line, 1.0), Some(HeldShape::Line { .. })));
        assert!(matches!(HeldShape::fit(&circle, 1.0), Some(HeldShape::Ellipse { .. })));
        assert!(HeldShape::fit(&zigzag, 1.0).is_none());
    }

    #[test]
    fn recovers_short_closure_and_retraced_arrowheads() {
        let fit = |pts: &[(f64, f64)]| {
            HeldShape::fit(
                &pts.iter()
                    .map(|&(x, y)| Element::new(na::vector![x, y], 0.5))
                    .collect::<Vec<_>>(),
                1.,
            )
        };
        let Some(HeldShape::Polygon { vertices, .. }) = fit(&[
            (0., 0.),
            (150., 3.),
            (147., 64.),
            (80., 68.),
            (1., 62.),
            (3., 25.),
        ]) else {
            panic!("expected a box")
        };
        assert_eq!(vertices.len(), 4);
        assert_eq!(vertices[2].y, 68.);
        assert_eq!(vertices[3].y, 68.);
        assert!(matches!(
            fit(&[
                (0., 0.),
                (100., 1.),
                (200., 0.),
                (185., -7.),
                (204., 0.),
                (184., 8.),
                (201., 0.)
            ]),
            Some(HeldShape::Arrow { .. })
        ));
    }

    #[test]
    fn snaps_an_arrow_with_two_arms_and_a_clear_shaft() {
        let points = [
            (0.0, 0.0), (25.0, 3.0), (60.0, -2.0), (100.0, 0.0),
            (90.0, -7.0), (79.0, -13.0), (91.0, -5.0), (99.0, 0.0),
            (89.0, 6.0), (80.0, 12.0),
        ];
        let samples: Vec<_> = points.into_iter().map(|(x, y)| {
            Element::new(na::vector![x, y], Element::PRESSURE_DEFAULT)
        }).collect();
        assert!(matches!(HeldShape::fit(&samples, 1.0), Some(HeldShape::Arrow { .. })));
        let reversed: Vec<_> = samples.iter().rev().copied().collect();
        let arrow = HeldShape::fit(&reversed, 1.0).unwrap();
        let tail = Element::new(na::vector![-10., 20.], 0.5);
        let adjusted = arrow.path(tail);
        assert_eq!(adjusted.start.pos, tail.pos);
        assert_eq!(adjusted.segments[0].end().pos, na::vector![100., 0.]);
    }

    #[test]
    fn fits_closed_rectangles_triangles_and_elongated_ellipses() {
        let polygon = |vertices: &[(f64, f64)]| {
            let points = vertices.windows(2).flat_map(|pair| (0..8).map(move |i| {
                let t = i as f64 / 8.0;
                na::vector![pair[0].0 * (1.0 - t) + pair[1].0 * t, pair[0].1 * (1.0 - t) + pair[1].1 * t]
            })).chain(std::iter::once(na::vector![vertices[0].0, vertices[0].1]));
            points.map(|point| Element::new(point, Element::PRESSURE_DEFAULT)).collect::<Vec<_>>()
        };
        for (vertices, corners) in [
            (&[(0.0, 0.0), (90.0, 0.0), (90.0, 55.0), (0.0, 54.0), (0.0, 0.0)][..], 4),
            (&[(0.0, 0.0), (70.0, 5.0), (40.0, 65.0), (0.0, 0.0)][..], 3),
        ] {
            let fitted = HeldShape::fit(&polygon(vertices), 1.0).unwrap();
            assert!(matches!(fitted, HeldShape::Polygon { vertices, .. } if vertices.len() == corners));
        }
        let ellipse: Vec<_> = (0..=40).map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / 40.0;
            Element::new(na::vector![55.0 * angle.cos(), 25.0 * angle.sin()], Element::PRESSURE_DEFAULT)
        }).collect();
        assert!(matches!(HeldShape::fit(&ellipse, 1.0), Some(HeldShape::Ellipse { axes, .. }) if axes.x > 2.0 * axes.y));
    }

    #[test]
    fn snapped_outlines_render_every_edge_including_the_closing_segment() {
        let point = |x, y| Element::new(na::vector![x, y], 1.);
        let ellipse = |ry: f64| {
            (0..=64)
                .map(|i| {
                    let angle = std::f64::consts::TAU * i as f64 / 64.;
                    point(128. + 110. * angle.cos(), 128. + ry * angle.sin())
                })
                .collect::<Vec<_>>()
        };
        for samples in [
            vec![
                point(30., 220.),
                point(30., 30.),
                point(220., 30.),
                point(220., 220.),
                point(30., 220.),
            ],
            vec![
                point(30., 220.),
                point(128., 30.),
                point(220., 220.),
                point(30., 220.),
            ],
            ellipse(110.),
            ellipse(60.),
        ] {
            let shape = HeldShape::fit(&samples, 1.).unwrap();
            let path = shape.path(*samples.last().unwrap());
            assert_eq!(path.segments.last().unwrap().end().pos, path.start.pos);
            let stroke = BrushStroke::from_penpath(path, Style::Smooth(Default::default()));
            let mut surface = cairo::ImageSurface::create(cairo::Format::ARgb32, 256, 256).unwrap();
            {
                let cx = cairo::Context::new(&surface).unwrap();
                let mut render = piet_cairo::CairoRenderContext::new(&cx);
                stroke.draw(&mut render, 1.).unwrap();
                render.finish().unwrap();
            }
            let stride = surface.stride() as usize;
            let data = surface.data().unwrap();
            let mut prev = stroke.path.start.pos;
            for seg in &stroke.path.segments {
                let mid = (prev + seg.end().pos) * 0.5;
                let index = mid.y as usize * stride + mid.x as usize * 4;
                assert!(
                    data[index..index + 4].iter().any(|&v| v != 0),
                    "missing ink at {mid:?}"
                );
                prev = seg.end().pos;
            }
        }
    }

    #[test]
    fn separate_chevron_snaps_to_either_shaft_end_and_undo_keeps_the_line() {
        let now = Instant::now();
        for angle in [0., 0.7, 1.57, 3.14, -1.57] {
            let rotation = na::Rotation2::new(angle);
            let point =
                |x, y| Element::new(na::vector![500., 500.] + rotation * na::vector![x, y], 0.5);
            let mut engine = Engine::default();
            let head = [
                point(-51., -59.),
                point(-18., -30.),
                point(25., 6.),
                point(-37., 54.),
            ];
            assert!(fit_arrow_head(&head, &engine).is_none());
            let mut shaft = [
                point(-343., 6.),
                point(-205., 8.),
                point(-90., 1.),
                point(0., 0.),
            ];
            if angle > 0. {
                shaft.reverse();
            }
            let mut line = engine.begin_touch_brush(shaft[0], now, false).unwrap();
            for &p in &shaft[1..] {
                line.update(p, now);
            }
            let _ = engine.commit_touch_brush(line, None, now);
            let mut stroke = engine.begin_touch_brush(head[0], now, true).unwrap();
            for &p in &head[1..] {
                stroke.update(p, now);
            }
            assert!(stroke.snap_held_shape(&engine));
            assert!(matches!(stroke.shape, Some(HeldShape::ArrowHead { .. })));
            assert!((stroke.stroke.path.segments[0].end().pos - point(0., 0.).pos).norm() < 2.);
            let _ = engine.commit_touch_brush(stroke, None, now);
            assert_eq!(engine.store.stroke_keys_as_rendered().len(), 2);
            assert_eq!(engine.store.selection_keys_unordered().len(), 2);
            let _ = engine.undo(now);
            assert_eq!(engine.store.stroke_keys_as_rendered().len(), 1);
            assert_eq!(engine.current_pen_style_w_override(), PenStyle::Brush);
            let away = head.map(|mut p| {
                p.pos.y += 700.;
                p
            });
            assert!(fit_arrow_head(&away, &engine).is_none());
        }
    }

    #[test]
    fn sparse_touch_outlines_snap_and_commit() {
        let now = Instant::now();
        let cases: &[(&[(f64, f64)], usize)] = &[
            (&[(40., 40.), (125., 44.), (117., 89.), (43., 95.), (41., 47.)], 4),
            (&[(40., 40.), (110., 46.), (67., 106.), (42., 46.)], 3),
            (&[(40., 60.), (120., 60.), (102., 49.), (101., 72.)], 4),
        ];
        for (points, segments) in cases {
            let samples = points.iter().map(|&(x, y)| Element::new(na::vector![x, y], 0.5)).collect::<Vec<_>>();
            let mut engine = Engine::default();
            let mut stroke = engine.begin_touch_brush(samples[0], now, true).unwrap();
            for &sample in &samples[1..] {
                stroke.update(sample, now);
            }
            assert!(stroke.snap_held_shape(&engine), "{points:?}");
            assert_eq!(stroke.stroke.path.segments.len(), *segments);
            let _ = engine.commit_touch_brush(stroke, None, now);
            assert_eq!(engine.store.stroke_keys_as_rendered().len(), 1);
        }
    }

    fn drag(engine: &mut Engine, start: na::Vector2<f64>, end: na::Vector2<f64>) {
        let now = Instant::now();
        for pos in [start, end] {
            let _ = engine.handle_pen_event(
                PenEvent::Down {
                    element: Element::new(pos, 0.5),
                    modifier_keys: Default::default(),
                },
                None,
                now,
            );
        }
        let _ = engine.handle_pen_event(
            PenEvent::Up {
                element: Element::new(end, 0.5),
                modifier_keys: Default::default(),
            },
            None,
            now,
        );
    }

    #[test]
    fn snapped_shape_moves_and_outside_tap_returns_to_brush() {
        let mut engine = Engine::default();
        let now = Instant::now();
        let point = |x, y| Element::new(na::vector![x, y], 0.5);
        let plain = engine
            .begin_touch_brush(point(30., 30.), now, true)
            .unwrap();
        let _ = engine.commit_touch_brush(plain, None, now);
        assert!(engine.store.selection_keys_unordered().is_empty());
        let mut stroke = engine
            .begin_touch_brush(point(100., 100.), now, true)
            .unwrap();
        for p in [
            point(300., 100.),
            point(300., 300.),
            point(100., 300.),
            point(100., 100.),
        ] {
            stroke.update(p, now);
        }
        assert!(stroke.snap_held_shape(&engine));
        let _ = engine.commit_touch_brush(stroke, None, now);
        assert_eq!(engine.store.selection_keys_unordered().len(), 1);
        assert_eq!(engine.current_pen_style_w_override(), PenStyle::Selector);
        let before = engine.store.selection_bounds().unwrap().center().coords;
        let offset = na::vector![70., 50.];
        drag(&mut engine, before, before + offset);
        let after = engine.store.selection_bounds().unwrap().center().coords;
        assert!((after - before - offset).norm() < 1.);
        let outside = na::vector![490., 490.];
        drag(&mut engine, outside, outside);
        assert_eq!(engine.current_pen_style_w_override(), PenStyle::Brush);
        assert!(engine.store.selection_keys_unordered().is_empty());
        assert_eq!(engine.store.stroke_keys_as_rendered().len(), 2);
    }

    #[test]
    fn finished_shaper_selects_all_parts_and_cancel_restores_tool() {
        use rnote_compose::builders::ShapeBuilderType;
        let mut engine = Engine::default();
        let _ = engine.change_pen_style(PenStyle::Shaper);
        for builder in [ShapeBuilderType::Rectangle, ShapeBuilderType::CoordSystem2D] {
            engine.config.write().pens_config.shaper_config.builder_type = builder;
            let old = engine.store.stroke_keys_as_rendered();
            drag(
                &mut engine,
                na::vector![100., 100.],
                na::vector![300., 280.],
            );
            let selected = engine.store.selection_keys_unordered();
            assert!(!selected.is_empty());
            assert!(selected.iter().all(|k| !old.contains(k)));
            assert_eq!(
                selected.len() + old.len(),
                engine.store.stroke_keys_as_rendered().len()
            );
            assert_eq!(engine.current_pen_style_w_override(), PenStyle::Selector);
            let _ = engine.handle_pen_event(PenEvent::Cancel, None, Instant::now());
            assert_eq!(engine.current_pen_style_w_override(), PenStyle::Shaper);
            assert!(engine.store.selection_keys_unordered().is_empty());
        }
    }

    #[test]
    fn a_snapped_touch_line_stays_adjustable_until_release() {
        let mut engine = Engine::default();
        let now = Instant::now();
        let point = |x, y| Element::new(na::vector![x, y], Element::PRESSURE_DEFAULT);
        let mut stroke = engine.begin_touch_brush(point(20.0, 60.0), now, true).unwrap();
        for i in 1..8 {
            stroke.update(point(20.0 + i as f64 * 11.0, 60.0 + (i % 2) as f64 * 3.0), now);
        }
        assert!(stroke.snap_held_shape(&engine));
        stroke.update(point(125.0, 80.0), now);
        let _ = engine.commit_touch_brush(stroke, Some(point(135.0, 85.0)), now);
        let keys = engine.store.stroke_keys_as_rendered();
        let Some(Stroke::BrushStroke(stroke)) = engine.store.get_stroke_ref(keys[0]) else {
            panic!("expected a brush stroke");
        };
        assert_eq!(stroke.path.segments.len(), 1);
        assert_eq!(stroke.path.segments[0].end().pos, na::vector![135.0, 85.0]);
    }

    #[test]
    fn concurrent_contacts_commit_separate_brush_paths() {
        let mut engine = Engine::default();
        engine.config.write().pens_config.brush_config.builder_type = PenPathBuilderType::Simple;
        let now = Instant::now();
        let element = |x, y| Element::new(na::vector![x, y], Element::PRESSURE_DEFAULT);

        let mut first = engine.begin_touch_brush(element(25.0, 30.0), now, false).unwrap();
        let mut second = engine.begin_touch_brush(element(150.0, 45.0), now, false).unwrap();
        first.update(element(25.0, 60.0), now);
        second.update(element(150.0, 65.0), now);
        assert!(engine.store.stroke_keys_unordered().is_empty());

        let _ = engine.commit_touch_brush(first, Some(element(25.0, 85.0)), now);
        assert_eq!(engine.store.stroke_keys_unordered().len(), 1);
        second.update(element(150.0, 90.0), now);
        let _ = engine.commit_touch_brush(second, None, now);

        let keys = engine.store.stroke_keys_as_rendered();
        assert_eq!(keys.len(), 2);
        for (key, expected_x) in keys.into_iter().zip([25.0, 150.0]) {
            let Some(Stroke::BrushStroke(stroke)) = engine.store.get_stroke_ref(key) else {
                panic!("expected a brush stroke");
            };
            assert_eq!(stroke.path.start.pos.x, expected_x);
            assert!(!stroke.path.segments.is_empty());
            assert!(
                stroke
                    .path
                    .segments
                    .iter()
                    .all(|segment| segment.end().pos.x == expected_x)
            );
        }
    }
}
