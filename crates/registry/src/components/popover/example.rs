use gpui::{Context, Focusable, FontWeight, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::input::TextInput;
use crate::components::label::Label;
use crate::components::popover::Popover;
use crate::primitives::theme::ActiveTheme;

const FIELDS: [(&str, &str); 4] = [
    ("Width", "100%"),
    ("Max. width", "300px"),
    ("Height", "25px"),
    ("Max. height", "none"),
];

#[derive(Default)]
pub struct View {
    open: bool,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let rows: Vec<_> = FIELDS
                .iter()
                .enumerate()
                .map(|(ix, (label, value))| {
                    let input = window.use_keyed_state(("popover-demo-input", ix), cx, |_, cx| {
                        TextInput::new(cx).default_value(*value)
                    });

                    div()
                        .flex()
                        .items_center()
                        .gap_4()
                        .child(div().w(px(89.33)).flex_none().child(Label::new(*label)))
                        .child(div().flex_1().child(input))
                })
                .collect();

            let first = window
                .use_keyed_state(("popover-demo-input", 0usize), cx, |_, cx| {
                    TextInput::new(cx)
                })
                .read(cx)
                .focus_handle(cx);
            let theme = cx.theme();

            Popover::new("popover-demo", self.open)
                .width(px(320.0))
                .trigger(
                    Button::new("popover-demo-trigger", "Open popover")
                        .variant(ButtonVariant::Outline),
                )
                .initial_focus(first)
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .line_height(px(14.0))
                                        .child("Dimensions"),
                                )
                                .child(
                                    div()
                                        .text_color(theme.muted_foreground)
                                        .child("Set the dimensions for the layer."),
                                ),
                        )
                        .child(div().flex().flex_col().gap_2().children(rows)),
                )
        };

        gpui::div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .px_3()
            .bg(palette.background)
            .text_color(palette.foreground)
            .when(cfg!(target_family = "wasm"), |s| s.font_family("Geist"))
            .child(content)
    }
}

// MIT License
//
// Copyright (c) 2026 hyuskui
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
