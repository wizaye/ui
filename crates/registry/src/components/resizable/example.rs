use gpui::{Axis, Context, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::components::resizable::ResizablePanelGroup;
use crate::primitives::theme::ActiveTheme;

pub struct View {
    columns: Vec<f32>,
    rows: Vec<f32>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            columns: vec![50.0, 50.0],
            rows: vec![25.0, 75.0],
        }
    }
}

fn pane(label: impl Into<SharedString>) -> gpui::Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_6()
        .text_size(px(15.0))
        .line_height(px(26.25))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label.into())
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let theme = cx.theme();

            let stacked = ResizablePanelGroup::new("resizable-demo-rows", Axis::Vertical)
                .sizes(self.rows.clone())
                .with_handle(true)
                .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                    this.rows = sizes.clone();
                    cx.notify();
                }))
                .panel(pane("Two"))
                .panel(pane("Three"));

            div()
                .w(px(384.0))
                .h(px(240.0))
                .rounded(theme.radius)
                .border_1()
                .border_color(theme.border)
                .overflow_hidden()
                .child(
                    ResizablePanelGroup::new("resizable-demo-columns", Axis::Horizontal)
                        .sizes(self.columns.clone())
                        .with_handle(true)
                        .on_resize(cx.listener(|this, sizes: &Vec<f32>, _, cx| {
                            this.columns = sizes.clone();
                            cx.notify();
                        }))
                        .panel(div().size_full().child(pane("One").h(px(200.0))))
                        .panel(stacked),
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
