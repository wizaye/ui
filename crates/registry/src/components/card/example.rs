use gpui::{App, Context, Div, ElementId, Entity, Pixels, Window, div, prelude::*, px};

use crate::components::button::{Button, ButtonVariant};
use crate::components::card::Card;
use crate::components::input::TextInput;
use crate::components::label::Label;

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            div()
                .w_full()
                .max_w(px(384.0))
                .child(login_card("card-demo", None, window, cx))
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

pub fn login_card(
    id: &'static str,
    spacing: Option<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Card {
    let email = window.use_keyed_state(key(id, "email"), cx, |_, cx| {
        TextInput::new(cx).placeholder("m@example.com")
    });
    let password = window.use_keyed_state(key(id, "password"), cx, |_, cx| {
        TextInput::new(cx).password()
    });
    let card = Card::new()
        .title("Login to your account")
        .description("Enter your email below to login to your account")
        .action(Button::new(key(id, "sign-up"), "Sign Up").variant(ButtonVariant::Link))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .child(field("Email", None, email))
                .child(field(
                    "Password",
                    Some(
                        div()
                            .ml_auto()
                            .text_sm()
                            .cursor_pointer()
                            .hover(|style| style.underline())
                            .child("Forgot your password?"),
                    ),
                    password,
                )),
        )
        .footer(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_2()
                .child(Button::new(key(id, "login"), "Login"))
                .child(
                    Button::new(key(id, "google"), "Login with Google")
                        .variant(ButtonVariant::Outline),
                ),
        );
    match spacing {
        Some(spacing) => card.spacing(spacing),
        None => card,
    }
}

fn key(id: &str, part: &str) -> ElementId {
    ElementId::Name(format!("{id}-{part}").into())
}

fn field(label: &'static str, extra: Option<Div>, input: Entity<TextInput>) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .flex()
                .items_center()
                .child(Label::new(label))
                .children(extra),
        )
        .child(input)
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
