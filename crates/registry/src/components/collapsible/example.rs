use gpui::{App, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::collapsible::Collapsible;
use crate::primitives::icons::{CHEVRONS_UP_DOWN, icon};
use crate::primitives::theme::ActiveTheme;

#[derive(Default)]
pub struct View {
    open: bool,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let theme = cx.theme();
            let header = div()
                .flex()
                .items_center()
                .justify_between()
                .gap_4()
                .px_4()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Order #4189"),
                )
                .child(
                    Button::new("order-toggle", "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .icon_only(icon(CHEVRONS_UP_DOWN).text_color(theme.foreground))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open = !this.open;
                            cx.notify();
                        })),
                );
            let status = box_row(cx)
                .flex()
                .items_center()
                .justify_between()
                .child(div().text_color(theme.muted_foreground).child("Status"))
                .child(div().font_weight(FontWeight::MEDIUM).child("Shipped"));

            div().w(px(350.0)).min_h(px(208.0)).child(
                Collapsible::new("order", self.open)
                    .child(header)
                    .child(div().mt_2().child(status))
                    .content(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .mt_2()
                            .child(detail(
                                "Shipping address",
                                "100 Market St, San Francisco",
                                cx,
                            ))
                            .child(detail("Items", "2x Studio Headphones", cx)),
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

fn box_row(cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .px_4()
        .py_2()
        .rounded(theme.radius_md())
        .border_1()
        .border_color(theme.border)
        .text_sm()
        .line_height(px(20.0))
}

fn detail(label: &'static str, value: impl Into<SharedString>, cx: &App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    box_row(cx)
        .child(div().font_weight(FontWeight::MEDIUM).child(label))
        .child(div().text_color(muted).child(value.into()))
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
