use gpui::{Context, Window, div, prelude::*, rgb};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0xf8fafc))
            .text_color(rgb(0x0f172a))
            .child("Hello, GPUI!")
    }
}
