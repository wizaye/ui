use gpui::{App, FontWeight, Window, div, prelude::*, px, svg};

use crate::components::button::{Button, ButtonVariant};
use crate::components::empty::Empty;
use crate::primitives::icons::{ARROW_UP_RIGHT, TABLER_FOLDER_CODE};
use crate::primitives::theme::ActiveTheme;

pub fn empty_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let muted = cx.theme().muted_foreground;
    div().w_full().max_w(px(638.0)).child(
        Empty::new("No Projects Yet")
            .description(
                "You haven't created any projects yet. Get started by creating your first project.",
            )
            .icon(TABLER_FOLDER_CODE)
            .row()
            .child(Button::new("empty-create", "Create Project"))
            .child(Button::new("empty-import", "Import Project").variant(ButtonVariant::Outline))
            .footer(
                div()
                    .id("empty-learn-more")
                    .h(px(28.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .text_size(px(12.8))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(muted)
                    .cursor_pointer()
                    .hover(|style| style.underline())
                    .child("Learn More")
                    .child(svg().data(ARROW_UP_RIGHT).size(px(14.0)).text_color(muted)),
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
        let content = empty_demo(window, cx);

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
