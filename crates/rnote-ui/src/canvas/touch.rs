use std::collections::HashMap;
use std::hash::Hash;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TouchMode {
    Navigate,
    Single,
    Multi,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TouchPhase {
    Begin,
    Update,
    End,
    Cancel,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TouchRoute {
    Native,
    Ink(TouchMode),
    Ignore,
}

#[derive(Debug)]
pub(super) struct TouchRouter<T> {
    mode: Option<TouchMode>,
    contacts: HashMap<T, TouchRoute>,
}

impl<T> Default for TouchRouter<T> {
    fn default() -> Self {
        Self {
            mode: None,
            contacts: HashMap::new(),
        }
    }
}

impl<T: Eq + Hash> TouchRouter<T> {
    pub(super) fn mode(&self, requested: TouchMode) -> TouchMode {
        self.mode.unwrap_or(requested)
    }

    pub(super) fn idle(&self) -> bool { self.contacts.is_empty() }

    pub(super) fn single_stroke_active(&self) -> bool {
        self.contacts.values().any(|route| *route == TouchRoute::Ink(TouchMode::Single))
    }

    pub(super) fn reject_for_remainder(&mut self, sequence: &T) {
        if let Some(route) = self.contacts.get_mut(sequence) {
            *route = TouchRoute::Ignore;
        }
    }

    pub(super) fn route(
        &mut self,
        sequence: T,
        phase: TouchPhase,
        requested: TouchMode,
        inside: bool,
    ) -> TouchRoute {
        let mode = self.mode(requested);
        let untracked = if mode == TouchMode::Navigate {
            TouchRoute::Native
        } else {
            TouchRoute::Ignore
        };

        match phase {
            TouchPhase::Begin => {
                if let Some(&route) = self.contacts.get(&sequence) {
                    return route;
                }
                let route = match mode {
                    TouchMode::Navigate => TouchRoute::Native,
                    TouchMode::Multi if inside => TouchRoute::Ink(mode),
                    TouchMode::Single
                        if inside && !self.contacts.values().any(|r| *r == TouchRoute::Ink(mode)) =>
                    {
                        TouchRoute::Ink(mode)
                    }
                    _ => TouchRoute::Ignore,
                };
                self.mode = Some(mode);
                self.contacts.insert(sequence, route);
                route
            }
            TouchPhase::Update => self.contacts.get(&sequence).copied().unwrap_or(untracked),
            TouchPhase::End | TouchPhase::Cancel => {
                let route = self.contacts.remove(&sequence).unwrap_or(untracked);
                if self.contacts.is_empty() {
                    self.mode = None;
                }
                route
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palm_stays_ignored_even_if_it_moves_into_the_region() {
        let mut router = TouchRouter::default();
        let (mode, ink) = (TouchMode::Single, TouchRoute::Ink(TouchMode::Single));

        assert_eq!(
            router.route(1, TouchPhase::Begin, mode, false),
            TouchRoute::Ignore
        );
        assert_eq!(router.route(2, TouchPhase::Begin, mode, true), ink);
        assert_eq!(
            router.route(1, TouchPhase::Update, mode, true),
            TouchRoute::Ignore
        );
        assert_eq!(router.route(2, TouchPhase::Update, mode, false), ink);
        assert_eq!(router.route(2, TouchPhase::End, mode, false), ink);
        assert_eq!(router.route(3, TouchPhase::Begin, mode, true), ink);
        assert_eq!(
            router.route(1, TouchPhase::End, mode, true),
            TouchRoute::Ignore
        );
        assert_eq!(router.route(3, TouchPhase::End, mode, true), ink);
    }

    #[test]
    fn a_second_contact_is_rejected_until_it_lifts() {
        let mut router = TouchRouter::default();
        let (mode, ink) = (TouchMode::Single, TouchRoute::Ink(TouchMode::Single));

        assert_eq!(router.route(1, TouchPhase::Begin, mode, true), ink);
        assert_eq!(
            router.route(2, TouchPhase::Begin, mode, true),
            TouchRoute::Ignore
        );
        assert_eq!(router.route(1, TouchPhase::Cancel, mode, false), ink);
        assert_eq!(
            router.route(2, TouchPhase::Update, mode, true),
            TouchRoute::Ignore
        );
        assert_eq!(
            router.route(2, TouchPhase::End, mode, true),
            TouchRoute::Ignore
        );
        assert_eq!(router.route(2, TouchPhase::Begin, mode, true), ink);
    }

    #[test]
    fn navigation_starts_only_after_the_writing_tip_and_palm_release() {
        use TouchMode::{Navigate, Single};
        use TouchPhase::{Begin, End, Update};
        let mut router = TouchRouter::default();
        assert_eq!(router.route(1, Begin, Single, true), TouchRoute::Ink(Single));
        assert_eq!(router.route(2, Begin, Single, false), TouchRoute::Ignore);
        assert_eq!(router.route(1, Update, Navigate, true), TouchRoute::Ink(Single));
        assert_eq!(router.route(1, End, Navigate, true), TouchRoute::Ink(Single));
        assert_eq!(router.route(2, Update, Navigate, true), TouchRoute::Ignore);
        assert_eq!(router.route(2, End, Navigate, true), TouchRoute::Ignore);
        assert_eq!(router.route(3, Begin, Navigate, true), TouchRoute::Native);
    }

    #[test]
    fn returning_after_crossing_canvas_edge_does_not_resume_the_stroke() {
        let mut router = TouchRouter::default();
        let paint = TouchMode::Single;
        assert_eq!(router.route(4, TouchPhase::Begin, paint, true), TouchRoute::Ink(paint));
        assert!(router.single_stroke_active());
        router.reject_for_remainder(&4);
        assert!(!router.single_stroke_active());
        assert_eq!(router.route(4, TouchPhase::Update, paint, true), TouchRoute::Ignore);
        assert_eq!(router.route(4, TouchPhase::End, paint, true), TouchRoute::Ignore);
        assert_eq!(router.route(4, TouchPhase::Begin, paint, true), TouchRoute::Ink(paint));
    }

    #[test]
    fn multitouch_changes_take_effect_after_all_contacts_lift() {
        let mut router = TouchRouter::default();
        let (navigate, multi) = (TouchMode::Navigate, TouchMode::Multi);

        assert_eq!(
            router.route(1, TouchPhase::Begin, navigate, true),
            TouchRoute::Native
        );
        assert_eq!(
            router.route(2, TouchPhase::Begin, multi, true),
            TouchRoute::Native
        );
        assert_eq!(
            router.route(1, TouchPhase::End, multi, true),
            TouchRoute::Native
        );
        assert_eq!(
            router.route(2, TouchPhase::Cancel, multi, true),
            TouchRoute::Native
        );
        let ink = TouchRoute::Ink(multi);
        assert_eq!(router.route(1, TouchPhase::Begin, multi, true), ink);
        assert_eq!(router.route(2, TouchPhase::Begin, multi, true), ink);
        assert_eq!(router.route(1, TouchPhase::End, TouchMode::Single, true), ink);
        assert_eq!(
            router.route(2, TouchPhase::Update, TouchMode::Single, true),
            ink
        );
    }
}


pub(super) fn is_next_line(dx: f32, dy: f32, right_handed: bool) -> bool {
    let away_from_palm = if right_handed { -dx } else { dx };
    (away_from_palm >= 55.0 && (6.0..=220.0).contains(&dy))
        || (away_from_palm >= 140.0 && dy.abs() <= 30.0)
}

#[test]
fn newline_jump_mirrors_for_left_and_right_handed_writing() {
    assert!(is_next_line(-250.0, 35.0, true));
    assert!(!is_next_line(250.0, 35.0, true));
    assert!(is_next_line(250.0, 35.0, false));
    assert!(!is_next_line(-250.0, 35.0, false));
    assert!(is_next_line(-250.0, 0.0, true));
    assert!(is_next_line(-60.0, 9.0, true));
    assert!(!is_next_line(-65.0, 0.0, true));
}


pub(super) fn is_touch_jump(dx: f32, dy: f32, elapsed_ms: u32) -> bool {
    dx.hypot(dy) > 48.0 + elapsed_ms.min(40) as f32 * 2.0
}

#[test]
fn rejects_palm_jumps_and_allows_fast_writing() {
    assert!(is_touch_jump(510.0, 260.0, 8));
    assert!(is_touch_jump(220.0, 150.0, 200));
    assert!(!is_touch_jump(55.0, 18.0, 16));
}


/// Coordinates stay in logical screen pixels, independent of document zoom.
pub(super) fn close_pair(distance: f64, elapsed: u32, palm: f64) -> bool {
    let separation = if palm > 0.0 { palm } else { 125.0 };
    elapsed <= 180 && distance > 0.0 && distance <= separation * 0.60
}

#[derive(Clone, Copy)]
pub(super) struct PanPair {
    pub points: [(usize, na::Vector2<f64>); 2],
    pub center: na::Vector2<f64>,
    pub distance: f64,
    pub offset: na::Vector2<f64>,
    pub zoom: f64,
}

impl PanPair {
    pub fn transform(&self, block_zoom: bool) -> (f64, na::Vector2<f64>) {
        let [(_, a), (_, b)] = self.points;
        let span = (a - b).norm();
        let zoom = if block_zoom || (span - self.distance).abs() < 6.0 {
            self.zoom
        } else {
            (self.zoom * span / self.distance)
                .clamp(rnote_engine::Camera::ZOOM_MIN, rnote_engine::Camera::ZOOM_MAX)
        };
        (zoom, (self.offset + self.center) * (zoom / self.zoom) - (a + b) * 0.5)
    }
}

#[test]
fn close_navigation_uses_calibration_and_tracks_the_midpoint() {
    assert!(close_pair(60., 180, 100.));
    assert!(!close_pair(61., 50, 100.));
    assert!(!close_pair(40., 181, 100.));
    assert!(close_pair(55., 100, 0.));
    let pair = PanPair {
        points: [(1, na::vector![0., 35.]), (2, na::vector![80., 35.])],
        center: na::vector![30., 30.], distance: 40.,
        offset: na::vector![10., 10.], zoom: 1.,
    };
    assert_eq!(pair.transform(true), (1., na::vector![0., 5.]));
    assert_eq!(pair.transform(false), (2., na::vector![40., 45.]));
}
