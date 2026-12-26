use gpui::{Context, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::dropdown_menu::{DropdownMenu, MenuItem, Submenu};

#[derive(Default)]
pub struct View {
    open: bool,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            div().child(
                DropdownMenu::new("account-menu", self.open)
                    .trigger(
                        Button::new("account-trigger", "Open")
                            .variant(ButtonVariant::Outline)
                            .expanded(self.open),
                    )
                    .width(px(160.0))
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .label("My Account")
                    .item(MenuItem::new("Profile").shortcut("⇧⌘P"))
                    .item(MenuItem::new("Billing").shortcut("⌘B"))
                    .item(MenuItem::new("Settings").shortcut("⌘S"))
                    .separator()
                    .item(MenuItem::new("Team"))
                    .submenu(
                        Submenu::new("Invite users")
                            .item(MenuItem::new("Email"))
                            .item(MenuItem::new("Message"))
                            .separator()
                            .item(MenuItem::new("More...")),
                    )
                    .item(MenuItem::new("New Team").shortcut("⌘+T"))
                    .separator()
                    .item(MenuItem::new("GitHub"))
                    .item(MenuItem::new("Support"))
                    .item(MenuItem::new("API").disabled(true))
                    .separator()
                    .item(MenuItem::new("Log out").shortcut("⇧⌘Q")),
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
