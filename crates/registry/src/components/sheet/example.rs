use gpui::{Context, Focusable, Window, div, prelude::*};

use crate::components::button::{Button, ButtonVariant};
use crate::components::input::TextInput;
use crate::components::label::Label;
use crate::components::sheet::Sheet;

#[derive(Default)]
pub struct View {
    open: bool,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let name = window.use_keyed_state("sheet-demo-name", cx, |_, cx| {
                TextInput::new(cx).default_value("Alex Morgan")
            });
            let username = window.use_keyed_state("sheet-demo-username", cx, |_, cx| {
                TextInput::new(cx).default_value("@alex")
            });
            let first = name.read(cx).focus_handle(cx);
            let field = |label: &'static str, input| {
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(Label::new(label))
                    .child(input)
            };
            let close =
                |this: &mut Self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                    this.open = false;
                    cx.notify();
                };

            Sheet::new("sheet-demo", self.open)
                .trigger(Button::new("sheet-demo-trigger", "Open").variant(ButtonVariant::Outline))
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
                        .gap_6()
                        .child(field("Name", name))
                        .child(field("Username", username)),
                )
                .footer(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            Button::new("sheet-demo-save", "Save changes")
                                .on_click(cx.listener(close)),
                        )
                        .child(
                            Button::new("sheet-demo-close", "Close")
                                .variant(ButtonVariant::Outline)
                                .on_click(cx.listener(close)),
                        ),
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
