use gpui::{App, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::item::{Item, ItemSize, ItemVariant};
use crate::primitives::icons::{BADGE_CHECK, CHEVRON_RIGHT, icon};
use crate::primitives::theme::ActiveTheme;

pub fn item_demo(_window: &mut Window, cx: &mut App) -> impl IntoElement {
    let fg = cx.theme().foreground;
    div()
        .w(px(448.0))
        .flex()
        .flex_col()
        .gap_6()
        .child(
            Item::new("Basic Item")
                .description("A simple item with title and description.")
                .variant(ItemVariant::Outline)
                .actions(
                    Button::new("item-demo-action", "Action")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Small),
                ),
        )
        .child(
            Item::new("Your profile has been verified.")
                .variant(ItemVariant::Outline)
                .size(ItemSize::Sm)
                .media(icon(BADGE_CHECK).size(px(20.0)).text_color(fg))
                .actions(icon(CHEVRON_RIGHT).text_color(fg))
                .on_click(|_, _, _| {}),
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
        let content = item_demo(window, cx);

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
