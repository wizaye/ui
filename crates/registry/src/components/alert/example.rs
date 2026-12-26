use gpui::{div, prelude::*, px};

use crate::components::alert::{Alert, AlertIcon};

pub fn alert_demo() -> impl IntoElement {
    div()
        .w_full().max_w(px(448.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Alert::new("Payment successful")
                .description(
                    "Your payment of $29.99 has been processed. A receipt has been sent to your email address.",
                )
                .icon(AlertIcon::CircleCheck),
        )
        .child(
            Alert::new("New feature available")
                .description("We've added dark mode support. You can enable it in your account settings.")
                .icon(AlertIcon::Info),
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
        let content = alert_demo();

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
