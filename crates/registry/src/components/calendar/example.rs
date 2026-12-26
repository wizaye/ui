use crate::components::calendar::{Calendar, CaptionLayout};
use crate::primitives::theme::Theme;
use chrono::Local;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(
                Calendar::new("calendar-example")
                    .caption_layout(CaptionLayout::Dropdown)
                    .default_selected(Local::now().date_naive()),
            )
    }
}
