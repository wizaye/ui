use crate::primitives::motion::transition;
use crate::primitives::theme::Theme;
use gpui::{App, ElementId, Role, SharedString, Window, div, prelude::*, px, relative};

/// A determinate progress bar. The value is a percentage from 0 to 100.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    percent: f32,
    show_label: bool,
    show_value: bool,
    rtl: bool,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, percent: f32) -> Self {
        let percent = if percent.is_finite() {
            percent.clamp(0., 100.)
        } else {
            0.
        };
        Self {
            id: id.into(),
            label: label.into(),
            percent,
            show_label: false,
            show_value: false,
            rtl: false,
        }
    }

    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self.show_value = true;
        self
    }

    pub fn show_value(mut self, enabled: bool) -> Self {
        self.show_value = enabled;
        self
    }

    pub fn rtl(mut self) -> Self {
        self.rtl = true;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let visible = transition(
            self.id.clone(),
            self.percent,
            crate::primitives::motion::MODERATE_MS,
            window,
            cx,
        );
        let colors = Theme::current(cx).palette();
        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value(self.percent.into())
            .when(self.show_label || self.show_value, |bar| {
                bar.child(
                    div()
                        .flex()
                        .justify_between()
                        .when(self.rtl, |s| s.flex_row_reverse())
                        .items_center()
                        .text_size(px(14.))
                        .text_color(colors.foreground)
                        .child(div().when(self.show_label, |s| s.child(self.label)))
                        .when(self.show_value, |s| {
                            s.child(
                                div()
                                    .text_color(colors.muted)
                                    .child(format!("{:.0}%", self.percent)),
                            )
                        }),
                )
            })
            .child(
                div()
                    .w_full()
                    .h(px(4.))
                    .bg(colors.secondary)
                    .rounded_full()
                    .flex()
                    .when(self.rtl, |s| s.flex_row_reverse())
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(visible / 100.))
                            .when(self.rtl || visible >= 100., |s| s.rounded_r_full())
                            .when(!self.rtl || visible >= 100., |s| s.rounded_l_full())
                            .bg(colors.foreground),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_stays_in_range() {
        for (input, expected) in [(-1., 0.), (123., 100.), (f32::NAN, 0.), (42.5, 42.5)] {
            assert_eq!(
                Progress::new("download", "Download", input).percent,
                expected
            );
        }
    }
}
