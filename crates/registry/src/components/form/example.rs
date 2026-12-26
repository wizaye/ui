use gpui::{App, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::card::Card;
use crate::components::form::{Form, FormExt, Schema, debug_json, field, string};
use crate::components::input_group::InputGroup;
use crate::components::toast::{Toast, Toaster, toast};

#[derive(Clone, Default, Debug, PartialEq)]
struct BugReport {
    title: String,
    description: String,
}

fn bug_report_schema() -> Schema<BugReport> {
    Schema::<BugReport>::new()
        .field(
            field!(title),
            string()
                .min(5, "Bug title must be at least 5 characters.")
                .max(32, "Bug title must be at most 32 characters."),
        )
        .field(
            field!(description),
            string()
                .min(20, "Description must be at least 20 characters.")
                .max(100, "Description must be at most 100 characters."),
        )
}

pub fn form_demo(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let form = window.use_keyed_state("form-demo", cx, |_, _| {
        Form::new(BugReport::default())
            .schema(bug_report_schema())
            .on_success(|values, _, cx| {
                toast(
                    Toast::new("You submitted the following values:").code(debug_json(values)),
                    cx,
                )
            })
    });
    let title = form.input(field!(title), window, cx, |input| {
        input.placeholder("Login button not working on mobile")
    });
    let description = form.input(field!(description), window, cx, |input| {
        input
            .multi_line(4)
            .bare()
            .placeholder("I'm having an issue with the login button on mobile.")
    });

    let f = form.read(cx);
    let count = f.values().description.chars().count();

    div()
        .w(px(448.))
        .flex()
        .flex_col()
        .child(
            Card::new()
                .title("Bug Report")
                .description("Help us improve by reporting bugs you encounter.")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_6()
                        .child(f.field("title").label("Bug Title").child(title))
                        .child(
                            f.field("description")
                                .label("Description")
                                .description("Include steps to reproduce, expected behavior, and what actually happened.")
                                .child(InputGroup::new(description).block_end(format!("{count}/100 characters"))),
                        ),
                )
                .footer(
                    div()
                        .flex()
                        .gap_2()
                        .child(
                            Button::new("form-demo-reset", "Reset")
                                .variant(ButtonVariant::Outline)
                                .on_click(form.handle_reset()),
                        )
                        .child(Button::new("form-demo-submit", "Submit").on_click(form.handle_submit())),
                ),
        )
        .child(Toaster::new())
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
        let content = form_demo(window, cx);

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
