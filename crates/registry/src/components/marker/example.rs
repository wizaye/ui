use gpui::{App, Window, div, prelude::*, px};

use crate::components::marker::{Marker, MarkerVariant};
use crate::components::spinner::Spinner;
use crate::primitives::icons::{GIT_BRANCH, SEARCH, icon};
use crate::primitives::theme::ActiveTheme;

pub fn marker_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let icon = |data: &'static [u8]| icon(data).text_color(muted);

    div()
        .w(px(384.0))
        .flex()
        .flex_col()
        .gap(px(32.0))
        .py_12()
        .child(
            Marker::new("branch")
                .icon(icon(GIT_BRANCH))
                .label("Switched to a new branch"),
        )
        .child(
            Marker::new("thinking")
                .icon(Spinner::new().color(muted))
                .shimmer(true)
                .label("Thinking..."),
        )
        .child(
            Marker::new("compacted")
                .variant(MarkerVariant::Separator)
                .label("Conversation compacted"),
        )
        .child(
            Marker::new("explored")
                .icon(icon(SEARCH))
                .label("Explored 4 files"),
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
        let content = marker_demo(window, cx);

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
