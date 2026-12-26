use std::time::Duration;

use gpui::{App, FontWeight, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::hover_card::HoverCard;
use crate::primitives::theme::ActiveTheme;

pub fn hover_card_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    HoverCard::new("hover-card-demo")
        .open_delay(Duration::from_millis(10))
        .close_delay(Duration::from_millis(100))
        .trigger(Button::new("hover-card-demo-trigger", "Hover Here").variant(ButtonVariant::Link))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .line_height(px(20.0))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("@nextjs"))
                .child("The React Framework – created and maintained by @vercel.")
                .child(
                    div()
                        .mt_1()
                        .text_xs()
                        .line_height(px(16.0))
                        .text_color(theme.muted_foreground)
                        .child("Joined December 2021"),
                ),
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
        let content = hover_card_demo(window, cx);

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
