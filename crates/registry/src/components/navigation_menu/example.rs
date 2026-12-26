use gpui::{Context, Window, div, prelude::*, px};

use crate::components::navigation_menu::{NavigationMenu, NavigationMenuItem, NavigationMenuLink};
use crate::primitives::icons::{CIRCLE_ALERT, CIRCLE_CHECK, CIRCLE_DASHED};

const GETTING_STARTED: [(&str, &str); 3] = [
    (
        "Introduction",
        "Re-usable components built with Tailwind CSS.",
    ),
    (
        "Installation",
        "How to install dependencies and structure your app.",
    ),
    ("Typography", "Styles for headings, paragraphs, lists...etc"),
];

const COMPONENTS: [(&str, &str); 6] = [
    (
        "Alert Dialog",
        "A modal dialog that interrupts the user with important content and expects a response.",
    ),
    (
        "Hover Card",
        "For sighted users to preview content available behind a link.",
    ),
    (
        "Progress",
        "Displays an indicator showing the completion progress of a task, typically displayed as a progress bar.",
    ),
    ("Scroll-area", "Visually or semantically separates content."),
    (
        "Tabs",
        "A set of layered sections of content—known as tab panels—that are displayed one at a time.",
    ),
    (
        "Tooltip",
        "A popup that displays information related to an element when the element receives keyboard focus or the mouse hovers over it.",
    ),
];

#[derive(Default)]
pub struct View {
    open: Option<usize>,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let getting_started =
                div()
                    .flex()
                    .flex_col()
                    .children(GETTING_STARTED.iter().enumerate().map(
                        |(ix, (title, description))| {
                            NavigationMenuLink::new(("start", ix), *title).description(*description)
                        },
                    ));

            let components_width = if window.viewport_size().width >= px(1024.0) {
                px(600.0)
            } else {
                px(500.0)
            };
            let components =
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(COMPONENTS.chunks(2).enumerate().map(|(row, pair)| {
                        div().flex().gap_2().children(pair.iter().enumerate().map(
                            move |(col, (title, description))| {
                                div().flex_1().min_w_0().child(
                                    NavigationMenuLink::new(("component", row * 2 + col), *title)
                                        .description(*description),
                                )
                            },
                        ))
                    }));

            let with_icon = div()
                .flex()
                .flex_col()
                .child(NavigationMenuLink::new("backlog", "Backlog").icon(CIRCLE_ALERT))
                .child(NavigationMenuLink::new("todo", "To Do").icon(CIRCLE_DASHED))
                .child(NavigationMenuLink::new("done", "Done").icon(CIRCLE_CHECK));

            div().child(
                NavigationMenu::new("navigation-menu-demo", self.open)
                    .on_open_change(cx.listener(|this, open: &Option<usize>, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .item(
                        NavigationMenuItem::new("Getting started")
                            .width(px(384.0))
                            .content(getting_started),
                    )
                    .item(
                        NavigationMenuItem::new("Components")
                            .width(components_width)
                            .content(components),
                    )
                    .item(
                        NavigationMenuItem::new("With Icon")
                            .width(px(200.0))
                            .content(with_icon),
                    )
                    .item(NavigationMenuItem::new("Docs")),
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
