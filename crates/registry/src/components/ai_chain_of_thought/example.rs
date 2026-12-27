use crate::components::ai_chain_of_thought::ChainOfThoughtPattern;
use crate::primitives::theme::ActiveTheme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = window.use_state(cx, |_, _| ChainOfThoughtPattern::default());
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
