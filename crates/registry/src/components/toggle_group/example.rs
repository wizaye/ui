use gpui::{Context, Window, prelude::*, px, svg};

use crate::components::toggle::ToggleVariant;
use crate::components::toggle_group::{ToggleGroup, ToggleGroupMode};
use crate::primitives::icons::{BOLD, ITALIC, UNDERLINE};
use crate::primitives::theme::ActiveTheme;

#[derive(Default)]
pub struct View {
    styles: Vec<usize>,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let fg = cx.theme().foreground;
            let icon = |data: &'static [u8]| svg().data(data).size(px(16.0)).text_color(fg);
            ToggleGroup::new("text-style", ToggleGroupMode::Multiple)
                .variant(ToggleVariant::Outline)
                .selected(self.styles.clone())
                .item(icon(BOLD))
                .item(icon(ITALIC))
                .item(icon(UNDERLINE))
                .on_change(cx.listener(|this, styles: &Vec<usize>, _, cx| {
                    this.styles = styles.clone();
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
