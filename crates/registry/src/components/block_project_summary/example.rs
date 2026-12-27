use crate::components::block_project_summary::ProjectSummary;
use crate::primitives::theme::ActiveTheme;
use gpui::{Context, Window, div, prelude::*, px};
#[derive(Default)]
pub struct View;
impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(cx.theme().background)
            .flex()
            .items_center()
            .justify_center()
            .px_4()
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(div().w_full().max_w(px(560.)).child(ProjectSummary::new(
                "Product launch",
                2,
                5,
            )))
    }
}
