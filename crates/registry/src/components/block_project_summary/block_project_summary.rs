use crate::primitives::theme::ActiveTheme;
use gpui::{
    App, FontWeight, SharedString, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
    relative, rgb,
};
/// A compact project cover. Counts are clamped so empty or stale data stays renderable.
#[derive(IntoElement)]
pub struct ProjectSummary {
    title: SharedString,
    done: usize,
    total: usize,
    colors: [u32; 2],
}

impl ProjectSummary {
    pub fn new(title: impl Into<SharedString>, done: usize, total: usize) -> Self {
        Self {
            title: title.into(),
            done: done.min(total),
            total,
            colors: [0x392989, 0x8862fa],
        }
    }

    pub fn colors(mut self, start: u32, end: u32) -> Self {
        self.colors = [start, end];
        self
    }
}

impl RenderOnce for ProjectSummary {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let fraction = self.done as f32 / self.total.max(1) as f32;
        let [start, end] = self.colors;
        div()
            .w_full()
            .flex_none()
            .flex()
            .flex_col()
            .gap_4()
            .p_5()
            .border_1()
            .border_color(t.border)
            .rounded(px(cx
                .try_global::<crate::primitives::theme::Design>()
                .map_or(12., |s| s.radius)))
            .bg(t.card)
            .text_color(t.card_foreground)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted_foreground)
                                    .child("Project overview"),
                            )
                            .child(
                                div()
                                    .text_xl()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(self.title),
                            ),
                    )
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{:.0}%", fraction * 100.)),
                    ),
            )
            .child(
                div().w_full().h(px(8.)).bg(t.muted).rounded_full().child(
                    div()
                        .h_full()
                        .rounded_full()
                        .w(relative(fraction))
                        .bg(linear_gradient(
                            90.,
                            linear_color_stop(rgb(start), 0.),
                            linear_color_stop(rgb(end), 1.),
                        )),
                ),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_xs()
                    .text_color(t.muted_foreground)
                    .child(format!("{} of {} complete", self.done, self.total))
                    .child(format!("{} remaining", self.total - self.done)),
            )
    }
}
