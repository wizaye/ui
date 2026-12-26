use crate::components::button::{Button, ButtonVariant, arrow_up};
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(Button::new("button", "Button").variant(ButtonVariant::Outline))
            .child(
                Button::new("submit", "Submit")
                    .variant(ButtonVariant::Outline)
                    .icon_only(arrow_up()),
            )
    }
}
