use gpui::{App, Window, div, linear_color_stop, linear_gradient, prelude::*, px, rgb};

use crate::components::aspect_ratio::AspectRatio;
use crate::primitives::theme::ActiveTheme;

pub fn aspect_ratio_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();

    let (from, to) = if theme.background.l < 0.5 {
        (0x2b2b2b, 0x272727)
    } else {
        (0xd6d6d6, 0xc4c4c4)
    };
    div().w_full().max_w(px(384.0)).child(
        AspectRatio::new(16.0 / 9.0).child(
            div()
                .size_full()
                .rounded(theme.radius_lg())
                .bg(theme.muted)
                .child(
                    div()
                        .size_full()
                        .rounded(theme.radius_lg())
                        .bg(linear_gradient(
                            135.0,
                            linear_color_stop(rgb(from), 0.0),
                            linear_color_stop(rgb(to), 1.0),
                        )),
                ),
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
        let content = aspect_ratio_demo(window, cx);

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
