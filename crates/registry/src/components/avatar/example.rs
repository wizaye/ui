use gpui::{App, Window, div, prelude::*, rgb};

use crate::components::avatar::{Avatar, AvatarGroup};
use crate::primitives::theme::ActiveTheme;

pub fn avatar_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let online = if cx.theme().background.l < 0.5 {
        rgb(0x166534)
    } else {
        rgb(0x16a34a)
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_12()
        .child(Avatar::new("CN").grayscale(true))
        .child(Avatar::new("ER").badge_color(online))
        .child(
            AvatarGroup::new()
                .child(Avatar::new("CN").grayscale(true))
                .child(Avatar::new("LR").grayscale(true))
                .child(Avatar::new("ER").grayscale(true))
                .count(3),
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
        let content = avatar_demo(window, cx);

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
