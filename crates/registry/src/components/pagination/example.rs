use gpui::{Context, Window, prelude::*};

use crate::components::pagination::{Pagination, PaginationSlot};

const TOTAL_PAGES: usize = 10;

pub struct View {
    page: usize,
}

impl Default for View {
    fn default() -> Self {
        Self { page: 2 }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let first = self
                .page
                .saturating_sub(1)
                .clamp(1, TOTAL_PAGES.saturating_sub(2).max(1));
            let last = (first + 2).min(TOTAL_PAGES);
            let mut slots: Vec<PaginationSlot> = (first..=last).map(PaginationSlot::Page).collect();
            if last < TOTAL_PAGES {
                slots.push(PaginationSlot::Ellipsis);
            }

            Pagination::new("pagination-demo", self.page, TOTAL_PAGES)
                .slots(slots)
                .on_change(cx.listener(|this, page: &usize, _, cx| {
                    this.page = *page;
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
