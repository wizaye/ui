use gpui::{Context, Window, div, prelude::*, px};

use crate::components::date_picker::{DatePicker, DatePickerIcon};
use chrono::NaiveDate;

pub struct View {
    open: bool,
    date: Option<NaiveDate>,
    month: NaiveDate,
}

impl Default for View {
    fn default() -> Self {
        Self {
            open: false,
            date: None,
            month: chrono::Local::now().date_naive(),
        }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            div().w(px(212.0)).child(
                DatePicker::new("date-picker-demo", self.open, self.date, self.month)
                    .icon(DatePickerIcon::Chevron)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;

                        if let Some(date) = this.date.filter(|_| *open) {
                            this.month = date;
                        }
                        cx.notify();
                    }))
                    .on_select(cx.listener(|this, date: &NaiveDate, _, cx| {
                        this.date = Some(*date);
                        cx.notify();
                    }))
                    .on_month_change(cx.listener(|this, month: &NaiveDate, _, cx| {
                        this.month = *month;
                        cx.notify();
                    })),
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
