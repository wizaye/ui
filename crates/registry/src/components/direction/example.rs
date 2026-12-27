use crate::components::direction::Direction;
use crate::primitives::theme::ActiveTheme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View {
    direction: Direction,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let rtl = self.direction.is_rtl();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .bg(theme.background)
            .text_color(theme.foreground)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(
                self.direction
                    .row()
                    .gap_3()
                    .items_center()
                    .child("01")
                    .child(if rtl { "←" } else { "→" })
                    .child("02"),
            )
            .child(
                div().flex().gap_1().children(
                    [(Direction::Ltr, "LTR"), (Direction::Rtl, "RTL")]
                        .into_iter()
                        .map(|(direction, label)| {
                            div()
                                .id(label)
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .cursor_pointer()
                                .when(direction == self.direction, |el| el.bg(theme.secondary))
                                .on_click(cx.listener(move |view, _, _, cx| {
                                    view.direction = direction;
                                    cx.notify();
                                }))
                                .child(label)
                        }),
                ),
            )
    }
}
