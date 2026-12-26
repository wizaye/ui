use gpui::{App, ClickEvent, Context, Window, div, prelude::*, px};

use crate::components::context_menu::ContextMenu;
use crate::components::dropdown_menu::{MenuItem, Submenu};
use crate::primitives::theme::ActiveTheme;

const PEOPLE: [&str; 2] = ["Alex Morgan", "Colm Tuite"];

pub struct View {
    open: bool,
    bookmarks: bool,
    full_urls: bool,
    person: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            open: false,
            bookmarks: true,
            full_urls: false,
            person: 0,
        }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let mut menu = ContextMenu::new("canvas-menu", self.open)
                .trigger(area(cx))
                .width(px(192.0))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .item(MenuItem::new("Back").shortcut("⌘["))
                .item(MenuItem::new("Forward").shortcut("⌘]").disabled(true))
                .item(MenuItem::new("Reload").shortcut("⌘R"))
                .submenu(
                    Submenu::new("More Tools")
                        .width(px(176.0))
                        .item(MenuItem::new("Save Page..."))
                        .item(MenuItem::new("Create Shortcut..."))
                        .item(MenuItem::new("Name Window..."))
                        .separator()
                        .item(MenuItem::new("Developer Tools"))
                        .separator()
                        .item(MenuItem::new("Delete").destructive(true)),
                )
                .separator()
                .item(
                    MenuItem::new("Show Bookmarks")
                        .checked(self.bookmarks)
                        .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.bookmarks = !this.bookmarks;
                            cx.notify();
                        })),
                )
                .item(
                    MenuItem::new("Show Full URLs")
                        .checked(self.full_urls)
                        .on_select(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.full_urls = !this.full_urls;
                            cx.notify();
                        })),
                )
                .separator()
                .label("People");
            for (ix, name) in PEOPLE.into_iter().enumerate() {
                menu = menu.item(MenuItem::new(name).radio(self.person == ix).on_select(
                    cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.person = ix;
                        cx.notify();
                    }),
                ));
            }
            menu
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

fn area(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .w(px(320.0))
        .h(px(180.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_xl())
        .border_1()
        .border_dashed()
        .border_color(theme.border)
        .text_sm()
        .child("Right click here")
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
