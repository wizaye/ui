use crate::components::progress::Progress;
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*, px};
use std::time::Duration;

#[derive(Default)]
pub struct View {
    percent: Option<f32>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let percent = *self.percent.get_or_insert_with(|| {
            cx.spawn(async move |view, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let _ = view.update(cx, |view, cx| {
                    view.percent = Some(66.);
                    cx.notify();
                });
            })
            .detach();
            13.
        });

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(Theme::current(cx).palette().background)
            .child(
                div()
                    .w_full()
                    .max_w(px(368.))
                    .px_4()
                    .child(Progress::new("upload", "Upload", percent)),
            )
    }
}
