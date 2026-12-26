use gpui::{Context, Hsla, Svg, Window, prelude::*, px, svg};

use crate::components::button_group::{ButtonGroup, GroupButton};
use crate::components::dropdown_menu::{DropdownMenu, MenuItem, Submenu};
use crate::components::popover::Align;
use crate::primitives::icons::{
    ARCHIVE, ARROW_LEFT, CALENDAR_PLUS, CLOCK, ELLIPSIS, LIST_FILTER, MAIL_CHECK, TAG, TRASH_2,
};
use crate::primitives::theme::ActiveTheme;

const LABELS: [&str; 3] = ["Personal", "Work", "Other"];

pub struct View {
    open: bool,

    label: usize,
}

impl Default for View {
    fn default() -> Self {
        Self {
            open: false,
            label: 0,
        }
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let theme = cx.theme();
            let (fg, muted_fg, destructive) =
                (theme.foreground, theme.muted_foreground, theme.destructive);
            let item_icon = move |data: &'static [u8]| icon(data, muted_fg);

            let mut labels = Submenu::new("Label As...").icon(item_icon(TAG));
            for (ix, label) in LABELS.into_iter().enumerate() {
                labels = labels.item(MenuItem::new(label).radio(self.label == ix).on_select(
                    cx.listener(move |this, _, _, cx| {
                        this.label = ix;
                        cx.notify();
                    }),
                ));
            }
            let open = self.open;
            let on_open = cx.listener(|this, open: &bool, _, cx| {
                this.open = *open;
                cx.notify();
            });
            let more = GroupButton::new("")
                .icon_only()
                .leading(icon(ELLIPSIS, fg))
                .wrap(move |button| {
                    DropdownMenu::new("more-options", open)
                        .align(Align::End)
                        .width(px(160.0))
                        .trigger(button)
                        .on_open_change(on_open)
                        .item(MenuItem::new("Mark as Read").icon(item_icon(MAIL_CHECK)))
                        .item(MenuItem::new("Archive").icon(item_icon(ARCHIVE)))
                        .separator()
                        .item(MenuItem::new("Snooze").icon(item_icon(CLOCK)))
                        .item(MenuItem::new("Add to Calendar").icon(item_icon(CALENDAR_PLUS)))
                        .item(MenuItem::new("Add to List").icon(item_icon(LIST_FILTER)))
                        .submenu(labels)
                        .separator()
                        .item(
                            MenuItem::new("Trash")
                                .icon(icon(TRASH_2, destructive))
                                .destructive(true),
                        )
                        .into_any_element()
                });

            ButtonGroup::new("demo")
                .group(
                    ButtonGroup::new("back").child(
                        GroupButton::new("")
                            .icon_only()
                            .leading(icon(ARROW_LEFT, fg)),
                    ),
                )
                .group(
                    ButtonGroup::new("actions")
                        .child(GroupButton::new("Archive"))
                        .child(GroupButton::new("Report")),
                )
                .group(
                    ButtonGroup::new("snooze")
                        .child(GroupButton::new("Snooze"))
                        .child(more),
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

fn icon(data: &'static [u8], color: Hsla) -> Svg {
    svg()
        .data(data)
        .flex_none()
        .size(px(16.0))
        .text_color(color)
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
