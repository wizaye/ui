use crate::components::accordion::Accordion;
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*, px};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(40.))
            .px_4()
            .bg(Theme::current(cx).palette().background)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(div().w_full().max_w(px(384.)).child(
                Accordion::new("faq")
                    .default_open("shipping")
                    .item("shipping", "What are your shipping options?",
                        "Choose standard delivery in 5–7 days, express in 2–3 days, or overnight shipping. International delivery is free.")
                    .item("returns", "What is your return policy?",
                        "Return unused items in their original packaging within 30 days. Refunds take 5–7 business days.")
                    .item("support", "How can I contact customer support?",
                        "Contact us by email, phone, or live chat. We reply within one business day.")
            ))
    }
}
