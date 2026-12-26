use gpui::{App, Context, FontWeight, Pixels, Window, div, prelude::*, px};

use crate::components::carousel::Carousel;
use crate::primitives::theme::ActiveTheme;

fn slide(number: usize, text: Pixels, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div().p_1().child(
        div()
            .py_4()
            .rounded(theme.radius_xl())
            .border_1()
            .border_color(theme.foreground.opacity(0.1))
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .child(
                div()
                    .h(px(310.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p_6()
                    .text_size(text)
                    .line_height(px(40.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(number.to_string()),
            ),
    )
}

#[derive(Default)]
pub struct View {
    index: usize,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            Carousel::new("carousel-demo", self.index)
                .size(px(320.0))
                .slides((1..=5).map(|number| slide(number, px(36.0), cx)))
                .on_change(cx.listener(|this, index: &usize, _, cx| {
                    this.index = *index;
                    cx.notify();
                }))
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
