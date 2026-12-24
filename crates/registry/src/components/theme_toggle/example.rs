use crate::components::theme_toggle::theme_toggle;
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(colors.background)
            .text_color(colors.foreground)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(theme_toggle("appearance", cx))
    }
}
