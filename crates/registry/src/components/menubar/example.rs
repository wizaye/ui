use gpui::{ClickEvent, Context, Window, div, prelude::*, px};

use crate::components::dropdown_menu::{MenuItem, Submenu};
use crate::components::menubar::{Menubar, MenubarMenu};

const PROFILES: [&str; 3] = ["Andy", "Benoit", "Luis"];

pub struct View {
    open: Option<usize>,
    bookmarks: bool,
    full_urls: bool,
    profile: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            open: None,
            bookmarks: false,
            full_urls: true,
            profile: 1,
        }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let mut profiles = MenubarMenu::new("Profiles");
            for (ix, name) in PROFILES.into_iter().enumerate() {
                profiles = profiles.item(MenuItem::new(name).radio(self.profile == ix).on_select(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.profile = ix;
                        cx.notify();
                    }),
                ));
            }
            let profiles = profiles
                .separator()
                .item(MenuItem::new("Edit...").inset(true))
                .separator()
                .item(MenuItem::new("Add Profile...").inset(true));

            div().child(
                Menubar::new("app-menubar", self.open)
                    .width(px(288.0))
                    .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .menu(
                        MenubarMenu::new("File")
                            .item(MenuItem::new("New Tab").shortcut("⌘T"))
                            .item(MenuItem::new("New Window").shortcut("⌘N"))
                            .item(MenuItem::new("New Incognito Window").disabled(true))
                            .separator()
                            .submenu(
                                Submenu::new("Share")
                                    .item(MenuItem::new("Email link"))
                                    .item(MenuItem::new("Messages"))
                                    .item(MenuItem::new("Notes")),
                            )
                            .separator()
                            .item(MenuItem::new("Print...").shortcut("⌘P")),
                    )
                    .menu(
                        MenubarMenu::new("Edit")
                            .item(MenuItem::new("Undo").shortcut("⌘Z"))
                            .item(MenuItem::new("Redo").shortcut("⇧⌘Z"))
                            .separator()
                            .submenu(
                                Submenu::new("Find")
                                    .item(MenuItem::new("Search the web"))
                                    .separator()
                                    .item(MenuItem::new("Find..."))
                                    .item(MenuItem::new("Find Next"))
                                    .item(MenuItem::new("Find Previous")),
                            )
                            .separator()
                            .item(MenuItem::new("Cut"))
                            .item(MenuItem::new("Copy"))
                            .item(MenuItem::new("Paste")),
                    )
                    .menu(
                        MenubarMenu::new("View")
                            .width(px(176.0))
                            .item(
                                MenuItem::new("Bookmarks Bar")
                                    .checked(self.bookmarks)
                                    .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.bookmarks = !this.bookmarks;
                                        cx.notify();
                                    })),
                            )
                            .item(
                                MenuItem::new("Full URLs")
                                    .checked(self.full_urls)
                                    .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                                        this.full_urls = !this.full_urls;
                                        cx.notify();
                                    })),
                            )
                            .separator()
                            .item(MenuItem::new("Reload").inset(true).shortcut("⌘R"))
                            .item(
                                MenuItem::new("Force Reload")
                                    .inset(true)
                                    .shortcut("⇧⌘R")
                                    .disabled(true),
                            )
                            .separator()
                            .item(MenuItem::new("Toggle Fullscreen").inset(true))
                            .separator()
                            .item(MenuItem::new("Hide Sidebar").inset(true)),
                    )
                    .menu(profiles),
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
