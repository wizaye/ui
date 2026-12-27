use gpui::{ClipboardItem, Context, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::data_table::{DataColumn, DataTable, DataTableState};
use crate::components::dropdown_menu::{DropdownMenu, MenuItem};
use crate::components::input::TextInput;
use crate::components::popover::Align;
use crate::primitives::icons::{ELLIPSIS, icon};
use crate::primitives::theme::ActiveTheme;

struct Payment {
    id: &'static str,
    amount: u32,
    status: &'static str,
    email: &'static str,
}

const PAYMENTS: [Payment; 5] = [
    Payment {
        id: "m5gr84i9",
        amount: 316,
        status: "success",
        email: "ken99@example.com",
    },
    Payment {
        id: "3u1reuv4",
        amount: 242,
        status: "success",
        email: "Abe45@example.com",
    },
    Payment {
        id: "derv1ws0",
        amount: 837,
        status: "processing",
        email: "Monserrat44@example.com",
    },
    Payment {
        id: "5kma53ae",
        amount: 874,
        status: "success",
        email: "Silas22@example.com",
    },
    Payment {
        id: "bhqecj4p",
        amount: 721,
        status: "failed",
        email: "carmella@example.com",
    },
];

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

#[derive(Default)]
pub struct View {
    table: DataTableState,

    actions_open: Option<&'static str>,
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let filter = window.use_keyed_state("data-table-demo-filter", cx, |_, cx| {
                TextInput::new(cx).placeholder("Filter emails...")
            });
            let view = cx.entity().downgrade();
            let actions_open = self.actions_open;
            let fg = cx.theme().foreground;

            let actions = move |payment: &Payment| {
                let id = payment.id;
                let view = view.clone();
                let set_open = move |open: bool, cx: &mut gpui::App| {
                    view.update(cx, |this, cx| {
                        this.actions_open = open.then_some(id);
                        cx.notify();
                    })
                    .ok();
                };
                let close = set_open.clone();

                let trigger = Button::new(SharedString::from(format!("actions-{id}")), "")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::ExtraSmall)
                    .icon_only(icon(ELLIPSIS).text_color(fg));
                DropdownMenu::new(
                    SharedString::from(format!("actions-menu-{id}")),
                    actions_open == Some(id),
                )
                .trigger(trigger)
                .align(Align::End)
                .width(px(176.0))
                .on_open_change(move |open: &bool, _, cx| set_open(*open, cx))
                .label("Actions")
                .item(MenuItem::new("Copy payment ID").on_select(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(id.to_string()));
                    close(false, cx);
                }))
                .separator()
                .item(MenuItem::new("View customer"))
                .item(MenuItem::new("View payment details"))
            };

            let table = DataTable::new(
                "data-table-demo",
                PAYMENTS,
                |payment: &Payment| SharedString::from(payment.id),
                self.table.clone(),
            )
            .selectable(true)
            .column_menu(true)
            .filter(filter, |payment, query| {
                payment.email.to_lowercase().contains(&query.to_lowercase())
            })
            .column(DataColumn::new("status", "Status", |payment: &Payment| {
                capitalize(payment.status)
            }))
            .column(
                DataColumn::new("email", "Email", |payment: &Payment| {
                    payment.email.to_lowercase()
                })
                .sort_by_key(|payment| payment.email.to_lowercase()),
            )
            .column(
                DataColumn::new("amount", "Amount", |payment: &Payment| {
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(format!("${}.00", payment.amount))
                })
                .align_end(),
            )
            .column(DataColumn::new("actions", "", actions).hideable(false))
            .on_change(cx.listener(|this, state: &DataTableState, _, cx| {
                this.table = state.clone();
                cx.notify();
            }));

            div().w_full().max_w(px(574.0)).child(table)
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
