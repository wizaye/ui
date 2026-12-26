use gpui::prelude::*;
use gpui::{App, Window, px};

use crate::components::command::{Command, CommandGroup, CommandItem};
use crate::primitives::icons::{CALCULATOR, CALENDAR, CREDIT_CARD, SETTINGS, SMILE, USER};

pub fn command_demo(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    gpui::div().w(px(384.0)).child(
        Command::new("command-demo")
            .bordered(true)
            .placeholder("Type a command or search...")
            .group(
                CommandGroup::new("Suggestions")
                    .item(CommandItem::new("Calendar").icon(CALENDAR))
                    .item(CommandItem::new("Search Emoji").icon(SMILE))
                    .item(
                        CommandItem::new("Calculator")
                            .icon(CALCULATOR)
                            .disabled(true),
                    ),
            )
            .group(
                CommandGroup::new("Settings")
                    .item(CommandItem::new("Profile").icon(USER).shortcut("⌘P"))
                    .item(CommandItem::new("Billing").icon(CREDIT_CARD).shortcut("⌘B"))
                    .item(CommandItem::new("Settings").icon(SETTINGS).shortcut("⌘S")),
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
        let content = command_demo(window, cx);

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
