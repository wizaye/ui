use gpui::{Context, Focusable, Window, div, prelude::*};

use crate::components::button::{Button, ButtonVariant};
use crate::components::dialog::Dialog;
use crate::components::input::TextInput;
use crate::components::label::Label;

#[derive(Default)]
pub struct View {
    open: bool,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let name = window.use_keyed_state("dialog-demo-name", cx, |_, cx| {
                TextInput::new(cx).default_value("Alex Morgan")
            });
            let username = window.use_keyed_state("dialog-demo-username", cx, |_, cx| {
                TextInput::new(cx).default_value("@alex")
            });
            let first = name.read(cx).focus_handle(cx);
            let field = |label: &'static str, input| {
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Label::new(label))
                    .child(input)
            };

            Dialog::new("dialog-demo", self.open)
                .trigger(
                    Button::new("dialog-demo-trigger", "Open Dialog")
                        .variant(ButtonVariant::Outline),
                )
                .initial_focus(first)
                .title("Edit profile")
                .description("Make changes to your profile here. Click save when you're done.")
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_5()
                        .child(field("Name", name))
                        .child(field("Username", username)),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("dialog-demo-cancel", "Cancel")
                                .variant(ButtonVariant::Outline)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open = false;
                                    cx.notify();
                                })),
                        )
                        .child(Button::new("dialog-demo-save", "Save changes").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            }),
                        )),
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
