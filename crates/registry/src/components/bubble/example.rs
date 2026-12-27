use gpui::{App, Window, div, prelude::*, px, svg};

use crate::components::bubble::{Bubble, BubbleAlign, BubbleGroup, BubbleVariant};
use crate::primitives::icons::{HEART, THUMBS_UP};
use crate::primitives::theme::ActiveTheme;

pub fn bubble_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    let (fg, destructive) = (theme.foreground, theme.destructive);
    let reaction = |data: &'static [u8], color| svg().data(data).size(px(14.0)).text_color(color);

    div()
        .w_full()
        .max_w(px(480.0))
        .flex()
        .flex_col()
        .gap_3()
        .child(
            BubbleGroup::new()
                .child(
                    Bubble::new("question")
                        .variant(BubbleVariant::Muted)
                        .child("Did the registry build pass after the rename?"),
                )
                .child(
                    Bubble::new("follow-up")
                        .variant(BubbleVariant::Muted)
                        .child("The docs page still links to the old route."),
                ),
        )
        .child(
            div().pb(px(14.0)).flex().flex_col().child(
                Bubble::new("answer")
                    .align(BubbleAlign::End)
                    .reactions(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(reaction(THUMBS_UP, fg))
                            .child(reaction(HEART, destructive)),
                    )
                    .child("It passed. I checked the registry output and removed the stale route."),
            ),
        )
        .child(
            Bubble::new("tinted")
                .variant(BubbleVariant::Tinted)
                .child("Preview deployed to staging."),
        )
        .child(
            Bubble::new("failed")
                .align(BubbleAlign::End)
                .variant(BubbleVariant::Destructive)
                .on_click(|_, _, _| {})
                .child("Message failed to send. Click to retry."),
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
        let content = bubble_demo(window, cx);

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
