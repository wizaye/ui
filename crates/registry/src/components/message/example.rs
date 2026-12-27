use gpui::{App, Window, div, prelude::*, px, svg};

use crate::components::avatar::Avatar;
use crate::components::bubble::{Bubble, BubbleVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::marker::Marker;
use crate::components::message::{Message, MessageAlign};
use crate::components::spinner::Spinner;
use crate::primitives::icons::{COPY, REFRESH_CCW};
use crate::primitives::theme::ActiveTheme;

pub fn message_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    let action = |id: &'static str, icon: &'static [u8]| {
        Button::new(id, "Close")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::ExtraSmall)
            .icon_only(svg().data(icon).size(px(14.0)).text_color(muted))
    };

    div()
        .w(px(520.0))
        .flex()
        .flex_col()
        .gap_4()
        .child(
            Message::new()
                .align(MessageAlign::End)
                .avatar(Avatar::new("JL"))
                .child(
                    Bubble::new("question")
                        .child("Can you summarize what changed in the last release?"),
                ),
        )
        .child(
            Message::new()
                .avatar(Avatar::new("AI"))
                .header("Assistant")
                .footer(
                    div()
                        .flex()
                        .gap_1()
                        .child(action("copy", COPY))
                        .child(action("retry", REFRESH_CCW)),
                )
                .child(Bubble::new("answer").variant(BubbleVariant::Muted).child(
                    "Version 2.4 adds keyboard navigation to menus, fixes focus loss in \
                         dialogs and drops the deprecated theme API.",
                )),
        )
        .child(
            Message::new().child(
                Marker::new("status")
                    .icon(Spinner::new().color(muted))
                    .shimmer(true)
                    .label("Checking the changelog..."),
            ),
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
        let content = message_demo(window, cx);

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
