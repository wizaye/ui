use crate::components::ai_checkpoint::CheckpointPattern;
use crate::primitives::theme::ActiveTheme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = window.use_state(cx, |_, _| CheckpointPattern::default());
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .when(cfg!(target_family = "wasm"), |s| s.font_family("Geist"))
            .child(panel)
    }
}
