use crate::components::checkbox::Checkbox;
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View {
    checked: bool,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(
                Checkbox::new("terms", "Accept terms and conditions", self.checked).on_change(
                    cx.listener(|view, checked, _, cx| {
                        view.checked = *checked;
                        cx.notify();
                    }),
                ),
            )
    }
}
