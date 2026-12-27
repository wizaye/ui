use crate::components::{
    button::{Button, ButtonVariant},
    field::Field,
    input::TextInput,
};
use crate::primitives::{
    icons::{LAYERS, icon},
    theme::ActiveTheme,
};
use gpui::{Context, Entity, FontWeight, Window, div, prelude::*, px};

/// Local form example. No credentials are sent or stored outside these fields.
#[derive(Default)]
pub struct AuthForm {
    signup: bool,
    feedback: Option<&'static str>,
}

impl AuthForm {
    pub fn signup() -> Self {
        Self {
            signup: true,
            feedback: None,
        }
    }

    fn submit(
        &mut self,
        name: &Entity<TextInput>,
        email: &Entity<TextInput>,
        password: &Entity<TextInput>,
        cx: &mut Context<Self>,
    ) {
        let address = email.read(cx).text();
        self.feedback = Some(if self.signup && name.read(cx).text().trim().is_empty() {
            "Enter your name."
        } else if !address
            .split_once('@')
            .is_some_and(|(user, domain)| !user.is_empty() && !domain.is_empty())
        {
            "Enter a valid email address."
        } else if password.read(cx).text().chars().count() < 8 {
            "Use at least 8 characters."
        } else {
            "Demo complete. Nothing was sent."
        });
        cx.notify();
    }
}

impl Render for AuthForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let signup = self.signup;
        let name = window.use_keyed_state("name", cx, |_, cx| {
            TextInput::new(cx).placeholder("Alex Morgan")
        });
        let email = window.use_keyed_state("email", cx, |_, cx| {
            TextInput::new(cx).placeholder("alex@example.com")
        });
        let password = window.use_keyed_state("password", cx, |_, cx| {
            TextInput::new(cx)
                .password()
                .placeholder("At least 8 characters")
        });
        let form =
            div()
                .w_full()
                .max_w(px(340.))
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(if signup {
                            "Create an account"
                        } else {
                            "Welcome back"
                        }),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(t.muted_foreground)
                        .child(if signup {
                            "Enter your details to join your team."
                        } else {
                            "Sign in to your workspace."
                        }),
                )
                .when(signup, |el| {
                    el.child(Field::new().label("Name").child(name.clone()))
                })
                .child(Field::new().label("Email").child(email.clone()))
                .child(Field::new().label("Password").child(password.clone()))
                .child(
                    Button::new("submit", if signup { "Create account" } else { "Sign in" })
                        .full_width()
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.submit(&name, &email, &password, cx)
                        })),
                )
                .when_some(self.feedback, |el, text| {
                    el.child(div().text_sm().text_color(t.muted_foreground).child(text))
                })
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .items_center()
                        .text_sm()
                        .child(if signup {
                            "Already have an account?"
                        } else {
                            "New to Orbit?"
                        })
                        .child(
                            Button::new("mode", if signup { "Sign in" } else { "Create account" })
                                .variant(ButtonVariant::Link)
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.signup = !view.signup;
                                    view.feedback = None;
                                    cx.notify();
                                })),
                        ),
                );
        div()
            .size_full()
            .flex()
            .bg(t.background)
            .text_color(t.foreground)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .when(window.viewport_size().width >= px(760.), |el| {
                el.child(
                    div()
                        .w(gpui::relative(0.5))
                        .h_full()
                        .bg(t.foreground)
                        .text_color(t.background)
                        .flex()
                        .flex_col()
                        .justify_between()
                        .p_8()
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .items_center()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(icon(LAYERS).text_color(t.background))
                                .child("Orbit"),
                        )
                        .child(div().flex().flex_col().gap_3().children((0..10).map(|i| {
                            div()
                                .ml(px(i as f32 * 10.))
                                .mr(px((9 - i) as f32 * 10.))
                                .h(px(10.))
                                .rounded_full()
                                .bg(t.background.opacity(0.12 + i as f32 * 0.085))
                        })))
                        .child(div().text_sm().child("One workspace for your team.")),
                )
            })
            .child(
                div()
                    .id("form-region")
                    .flex_1()
                    .h_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .min_h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .p_5()
                            .child(form),
                    ),
            )
    }
}
