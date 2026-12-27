use gpui::{App, ElementId, Window};

// Critically damped springs reach about 90% displacement after 4 / omega.
// Match the web response tiers without depending on native refresh rate.
pub const FAST_MS: u64 = 80;
pub const MODERATE_MS: u64 = 160;
pub const SLOW_MS: u64 = 240;

const fn response(milliseconds: u64) -> gpui::SpringConfig {
    let omega = 4000. / milliseconds as f32;
    gpui::SpringConfig::new(omega * omega, 2. * omega, 1.)
}

pub const FAST_SPRING: gpui::SpringConfig = response(FAST_MS);
pub const CONTROL_SPRING: gpui::SpringConfig = response(MODERATE_MS);
pub const PANEL_SPRING: gpui::SpringConfig = response(SLOW_MS);
use std::{cell::Cell, time::Duration};

#[derive(Clone, Copy)]
struct Transition {
    from: f32,
    to: f32,
    start: Duration,
}

// Invert the horizontal part of cubic-bezier(x1, 0, x2, 1).
// Time is x, not the curve parameter.
fn ease(t: f32, x1: f32, x2: f32) -> f32 {
    if t <= 0. || t >= 1. {
        return t.clamp(0., 1.);
    }
    let (mut lo, mut hi) = (0., 1.);
    for _ in 0..16 {
        let u = (lo + hi) * 0.5;
        let v = 1. - u;
        let x = 3. * v * u * (v * x1 + u * x2) + u * u * u;
        if x < t {
            lo = u;
        } else {
            hi = u;
        }
    }
    let u = (lo + hi) * 0.5;
    u * u * (3. - 2. * u)
}

/// CSS ease-out for a normalized fraction of elapsed time.
pub fn ease_out(t: f32) -> f32 {
    ease(t, 0., 0.58)
}

impl Transition {
    fn sample(&self, now: Duration, duration: Duration) -> f32 {
        let elapsed = now.saturating_sub(self.start);
        if elapsed >= duration || self.from == self.to {
            return self.to;
        }
        let t = elapsed.as_secs_f32() / duration.as_secs_f32();
        self.from + (self.to - self.from) * ease(t, 0.4, 0.2)
    }

    fn advance(&mut self, target: f32, now: Duration, duration: Duration) -> f32 {
        let current = self.sample(now, duration);
        if target != self.to {
            *self = Self {
                from: current,
                to: target,
                start: now,
            };
        }
        current
    }
}

/// Ease between 0 and 1. The initial frame starts at its destination.
/// The GPUI clock works in both native windows and single-threaded WASM.
pub fn progress(
    id: impl Into<ElementId>,
    active: bool,
    milliseconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    transition(id, if active { 1. } else { 0. }, milliseconds, window, cx)
}

/// Follow a finite numeric target. Retarget from the current interpolated value.
pub fn transition(
    id: impl Into<ElementId>,
    target: f32,
    milliseconds: u64,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let target = if target.is_finite() { target } else { 0. };
    let now = cx.background_executor().now();
    let state = window.use_keyed_state(id, cx, |_, _| {
        (
            now,
            Cell::new(Transition {
                from: target,
                to: target,
                start: Duration::ZERO,
            }),
        )
    });
    let (origin, motion) = state.read(cx);
    let mut transition = motion.get();
    if cx.reduce_motion() || milliseconds == 0 {
        motion.set(Transition {
            from: target,
            to: target,
            start: Duration::ZERO,
        });
        return target;
    }
    let current = transition.advance(
        target,
        now.saturating_duration_since(*origin),
        Duration::from_millis(milliseconds),
    );
    motion.set(transition);
    if current != target {
        window.request_animation_frame();
    }
    current
}

/// Draw a rotating arc in the inherited text color. Size is in logical pixels.
pub fn spinner(size: f32, window: &mut Window, cx: &mut App) -> impl gpui::IntoElement {
    let size = size.max(6.);
    use gpui::{PathBuilder, canvas, point, prelude::*, px};
    let start = window.use_state(cx, |_, cx| cx.background_executor().now());
    canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let angle = cx
                .background_executor()
                .now()
                .duration_since(*start.read(cx))
                .as_secs_f32()
                * std::f32::consts::TAU;
            let mut path = PathBuilder::stroke(px(1.5));
            for step in 0..=24 {
                let (sin, cos) = (angle + step as f32 * 0.2).sin_cos();
                let p =
                    bounds.center() + point(px((size / 2. - 2.) * cos), px((size / 2. - 2.) * sin));
                if step == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, window.text_style().color);
            }
            window.request_animation_frame();
        },
    )
    .size(px(size))
    .flex_none()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_changes_start_from_the_visible_percentage() {
        let ms = Duration::from_millis;
        let mut t = Transition {
            from: 13.,
            to: 13.,
            start: ms(0),
        };
        assert_eq!(t.advance(66., ms(500), ms(150)), 13.);
        let visible = t.sample(ms(575), ms(150));
        assert!((visible - 54.105).abs() < 0.01);
        assert_eq!(t.advance(90., ms(575), ms(150)), visible);
        assert_eq!(t.advance(90., ms(725), ms(150)), 90.);
    }

    #[test]
    fn interrupted_motion_reverses_without_jumping() {
        let ms = Duration::from_millis;
        let mut t = Transition {
            from: 0.,
            to: 0.,
            start: ms(0),
        };
        assert_eq!(t.advance(1., ms(0), ms(200)), 0.);
        let halfway = t.sample(ms(100), ms(200));
        assert!((halfway - 0.77556).abs() < 0.0001);
        assert_eq!(t.advance(0., ms(100), ms(200)), halfway);
        assert!(t.advance(0., ms(200), ms(200)) < halfway);
        assert_eq!(t.advance(0., ms(300), ms(200)), 0.);
    }
}
