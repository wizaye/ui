use gpui::{div, prelude::*, px};

use crate::components::typography::Typography;

pub fn typography_demo() -> impl IntoElement {
    div()
        .flex()
        .gap(px(40.0))
        .child(
            div()
                .w(px(330.0))
                .flex()
                .flex_col()
                .gap_2()
                .child(Typography::h1("The Joke Tax"))
                .child(Typography::lead("A king with a very bad idea."))
                .child(Typography::h2("The King's Plan"))
                .child(Typography::p(
                    "The king thought long and hard, then came up with a plan: tax every joke.",
                ))
                .child(Typography::blockquote(
                    "\"Everyone enjoys a good joke,\" he said.",
                )),
        )
        .child(
            div()
                .w(px(270.0))
                .flex()
                .flex_col()
                .gap_2()
                .child(Typography::h3("The Joke Tax"))
                .child(Typography::h4("Jokes went quiet"))
                .child(Typography::list([
                    "1st level: 5 gold",
                    "2nd level: 10 gold",
                ]))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(Typography::small("Run"))
                        .child(Typography::inline_code("gpui-ui new reader")),
                )
                .child(Typography::large("Are you absolutely sure?"))
                .child(Typography::muted("Enter your email address.")),
        )
}

#[derive(Default)]
pub struct View;

impl gpui::Render for View {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = typography_demo();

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
