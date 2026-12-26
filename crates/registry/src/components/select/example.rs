use gpui::{Context, SharedString, Window, prelude::*, px};

use crate::components::select::{Select, SelectOption};

pub struct View {
    value: Option<SharedString>,
    open: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            value: None,
            open: false,
        }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            Select::new("fruitselect", self.value.clone(), self.open)
                .width(px(192.0))
                .placeholder("Select a fruit")
                .label("Fruits")
                .option(SelectOption::none("Select a fruit"))
                .option(SelectOption::new("apple", "Apple"))
                .option(SelectOption::new("banana", "Banana"))
                .option(SelectOption::new("blueberry", "Blueberry"))
                .option(SelectOption::new("grapes", "Grapes"))
                .option(SelectOption::new("pineapple", "Pineapple"))
                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    this.value = (!value.is_empty()).then(|| value.clone());
                    cx.notify();
                }))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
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
