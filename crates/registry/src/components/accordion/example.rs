use crate::components::accordion::Accordion;
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*, px};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .p_6()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(div().w_full().max_w(px(420.)).child(
                Accordion::new("faq")
                    .default_open("source")
                    .item("source", "Where does the code live?", "The CLI copies each component into your app's src/components folder.")
                    .item("style", "Can I change the styling?", "Yes. Edit the component or update the shared palette in src/primitives/theme.rs.")
                    .item("keyboard", "Can I use the keyboard?", "Focus a heading, move with the arrow keys and press Enter or Space to toggle it.")
            ))
    }
}
