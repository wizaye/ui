use std::time::Duration;

use gpui::{Context, FontWeight, Window, div, prelude::*, px, relative};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::hover_card::{HoverCard, HoverCardVariant};
use crate::primitives::theme::ActiveTheme;

const INPUT: u32 = 8_420;
const OUTPUT: u32 = 1_260;
const REASONING: u32 = 980;
const LIMIT: u32 = 128_000;

const OPEN_DELAY: Duration = Duration::from_millis(10);
const CLOSE_DELAY: Duration = Duration::from_millis(100);

#[derive(Default)]
pub struct ContextPattern;

impl Render for ContextPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let used = INPUT + OUTPUT + REASONING;
        let percent = (used as f32 / LIMIT as f32 * 100.0).round();

        let trigger = Button::new("context-trigger", format!("{percent:.0}% context"))
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .rounded_full();

        let row = |label: &'static str, value: u32| {
            div()
                .flex()
                .justify_between()
                .gap_3()
                .child(div().text_color(theme.muted_foreground).child(label))
                .child(div().child(tokens(value)))
        };

        // The bar's track is the muted fill, not a tint of the indicator.
        let progress = div()
            .w_full()
            .h(px(8.0))
            .rounded_full()
            .overflow_hidden()
            .bg(theme.muted)
            .child(
                div()
                    .h_full()
                    .w(relative(percent / 100.0))
                    .bg(theme.primary),
            );

        let card = div()
            .flex()
            .flex_col()
            .gap_3()
            .line_height(px(20.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_sm()
                    .child(div().font_weight(FontWeight::MEDIUM).child("Context"))
                    .child(div().text_color(theme.muted_foreground).child(format!(
                        "{} / {}",
                        tokens(used),
                        tokens(LIMIT)
                    ))),
            )
            .child(progress)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_sm()
                    .child(row("Input", INPUT))
                    .child(row("Output", OUTPUT))
                    .child(row("Reasoning", REASONING)),
            );

        div().flex().justify_center().py_12().child(
            HoverCard::new("context")
                .variant(HoverCardVariant::Rhea)
                .width(px(256.0))
                .open_delay(OPEN_DELAY)
                .close_delay(CLOSE_DELAY)
                .trigger(trigger)
                .child(card),
        )
    }
}

fn tokens(value: u32) -> String {
    if value < 1_000 {
        return value.to_string();
    }
    let k = format!("{:.1}", value as f32 / 1_000.0);
    format!("{}k", k.strip_suffix(".0").unwrap_or(&k))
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
