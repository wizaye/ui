use crate::components::badge::{Badge, BadgeVariant};
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_center()
            .gap_2()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(Badge::new("Badge"))
            .child(Badge::new("Secondary").variant(BadgeVariant::Secondary))
            .child(Badge::new("Destructive").variant(BadgeVariant::Destructive))
            .child(Badge::new("Outline").variant(BadgeVariant::Outline))
    }
}
