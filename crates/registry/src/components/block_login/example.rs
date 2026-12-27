use crate::components::block_login::AuthForm;
use gpui::{Context, Window, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.use_state(cx, |_, _| AuthForm::default())
    }
}
