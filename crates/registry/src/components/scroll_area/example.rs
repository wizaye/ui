use gpui::{App, FontWeight, Window, div, prelude::*, px};

use crate::components::scroll_area::ScrollArea;
use crate::components::separator::Separator;
use crate::primitives::theme::ActiveTheme;

pub fn scroll_area_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    ScrollArea::new("scroll-area-demo")
        .h(px(288.0))
        .w(px(192.0))
        .rounded(theme.radius - px(2.0))
        .border_1()
        .border_color(theme.border)
        .child(
            div()
                .p_4()
                .text_sm()
                .line_height(px(20.0))
                .child(
                    div()
                        .mb_4()
                        .line_height(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .child("Tags"),
                )
                .children((1..=50).rev().map(|n| {
                    div()
                        .child(div().child(format!("v1.2.0-beta.{n}")))
                        .child(div().my_2().child(Separator::horizontal()))
                })),
        )
}

#[derive(Default)]
pub struct View;

impl gpui::Render for View {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = scroll_area_demo(window, cx);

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
