use gpui::{Context, Entity, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::field::{Field, FieldSet};
use crate::components::input::TextInput;
use crate::components::select::{Select, SelectOption};
use crate::components::textarea::Textarea;
use crate::primitives::theme::ActiveTheme;

const MONTHS: [&str; 12] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
];
const YEARS: [&str; 6] = ["2024", "2025", "2026", "2027", "2028", "2029"];

#[derive(Default)]
pub struct View {
    inputs: Option<[Entity<TextInput>; 4]>,
    month: Option<SharedString>,
    year: Option<SharedString>,
    open: Option<&'static str>,
    same_as_shipping: Option<bool>,
}

impl View {
    fn select(
        &self,
        id: &'static str,
        placeholder: &'static str,
        values: &'static [&'static str],
        value: Option<SharedString>,
        cx: &mut Context<Self>,
    ) -> Select {
        values
            .iter()
            .fold(
                Select::new(id, value, self.open == Some(id))
                    .placeholder(placeholder)
                    .width(px(138.7)),
                |select, value| select.option(SelectOption::new(*value, *value)),
            )
            .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                this.open = open.then_some(id);
                cx.notify();
            }))
            .on_change(cx.listener(move |this, value: &SharedString, _, cx| {
                if id == "field-demo-month" {
                    this.month = Some(value.clone());
                } else {
                    this.year = Some(value.clone());
                }
                cx.notify();
            }))
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let [name, number, cvv, comments] = self
                .inputs
                .get_or_insert_with(|| {
                    [
                        cx.new(|cx| TextInput::new(cx).placeholder("Evil Rabbit")),
                        cx.new(|cx| TextInput::new(cx).placeholder("1234 5678 9012 3456")),
                        cx.new(|cx| TextInput::new(cx).placeholder("123")),
                        cx.new(|cx| Textarea::new(cx).placeholder("Add any additional comments")),
                    ]
                })
                .clone();
            let same = self.same_as_shipping.unwrap_or(true);
            let month = self.select("field-demo-month", "MM", &MONTHS, self.month.clone(), cx);
            let year = self.select("field-demo-year", "YYYY", &YEARS, self.year.clone(), cx);

            div()
                .w(px(448.))
                .flex()
                .flex_col()
                .gap_5()
                .child(
                    FieldSet::new()
                        .legend("Payment Method")
                        .description("All transactions are secure and encrypted")
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_5()
                                .child(Field::new().label("Name on Card").child(name))
                                .child(
                                    Field::new()
                                        .label("Card Number")
                                        .description("Enter your 16-digit card number")
                                        .child(number),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap_4()
                                        .child(
                                            div()
                                                .flex_1()
                                                .child(Field::new().label("Month").child(month)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .child(Field::new().label("Year").child(year)),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .child(Field::new().label("CVV").child(cvv)),
                                        ),
                                ),
                        ),
                )
                .child(
                    div()
                        .my(px(-8.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .child(div().w_full().h(px(1.)).bg(cx.theme().border)),
                )
                .child(
                    FieldSet::new()
                        .legend("Billing Address")
                        .description("The billing address associated with your payment method")
                        .child(
                            Checkbox::new(
                                "field-demo-same-as-shipping",
                                "Same as shipping address",
                                same,
                            )
                            .label_weight(FontWeight::NORMAL)
                            .on_change(cx.listener(
                                |this, checked: &bool, _, cx| {
                                    this.same_as_shipping = Some(*checked);
                                    cx.notify();
                                },
                            )),
                        ),
                )
                .child(Field::new().label("Comments").child(comments))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(Button::new("field-demo-submit", "Submit"))
                        .child(
                            Button::new("field-demo-cancel", "Cancel")
                                .variant(ButtonVariant::Outline),
                        ),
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
