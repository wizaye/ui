use gpui::{Context, Window, prelude::*};

use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonVariant};
use crate::components::drawer::{Drawer, DrawerSide, DrawerStyle};
use crate::components::radio_group::RadioGroup;

const DELIVERY_TIMES: [(&str, &str); 5] = [
    ("Standard delivery", "25–35 min · Driver assigned now"),
    ("5:00 PM – 5:15 PM", "Prep starts at 4:45 PM"),
    ("5:30 PM – 5:45 PM", "Good if you're heading home"),
    ("6:00 PM – 6:15 PM", "Most popular · High demand"),
    ("6:30 PM – 6:45 PM", "Last slot before kitchen closes"),
];

#[derive(Default)]
pub struct View {
    open: bool,
    delivery_time: usize,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let close =
                |this: &mut Self, _: &gpui::ClickEvent, _: &mut Window, cx: &mut Context<Self>| {
                    this.open = false;
                    cx.notify();
                };

            Drawer::new("drawer-demo", self.open)
                .style(DrawerStyle::Rhea)
                .side(DrawerSide::Right)
                .trigger(
                    Button::new("drawer-demo-trigger", "Open Drawer")
                        .variant(ButtonVariant::Secondary),
                )
                .title("Pick a delivery time")
                .description("We'll prepare your order as soon as possible.")
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(
                    DELIVERY_TIMES
                        .iter()
                        .fold(
                            RadioGroup::new("drawer-demo-times", Some(self.delivery_time))
                                .cards(true)
                                .rhea(true),
                            |group, (label, description)| {
                                let group = group.option_with_description(*label, *description);

                                if *label == "Standard delivery" {
                                    group.suffix(
                                        Badge::new("Fastest").variant(BadgeVariant::Secondary),
                                    )
                                } else {
                                    group
                                }
                            },
                        )
                        .on_change(cx.listener(|this, index: &usize, _, cx| {
                            this.delivery_time = *index;
                            cx.notify();
                        })),
                )
                .footer(
                    gpui::div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            Button::new("drawer-demo-confirm", "Confirm Delivery Time")
                                .rounded_full()
                                .on_click(cx.listener(close)),
                        )
                        .child(
                            Button::new("drawer-demo-cancel", "Cancel")
                                .variant(ButtonVariant::Outline)
                                .rounded_full()
                                .on_click(cx.listener(close)),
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
