use crate::components::button::{Button, ButtonVariant};
use crate::primitives::theme::Theme;
use gpui::{Context, Window, div, prelude::*};

#[derive(Default)]
pub struct View {
    count: u64,
    last: Option<&'static str>,
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        use ButtonVariant::*;
        let colors = Theme::current(cx).palette();
        let variants = [
            ("Primary", Primary),
            ("Secondary", Secondary),
            ("Outline", Outline),
            ("Ghost", Ghost),
            ("Destructive", Destructive),
            ("Link", Link),
        ];

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .p_3()
            .bg(colors.background)
            .text_color(colors.muted)
            .text_xs()
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(div().flex().flex_wrap().justify_center().gap_2().children(
                variants.into_iter().map(|(label, variant)| {
                    Button::new(label, label)
                        .variant(variant)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.count += 1;
                            view.last = Some(label);
                            cx.notify();
                        }))
                }),
            ))
            .child(match self.last {
                Some(label) => format!("{label} · Clicks: {}", self.count),
                None => "Press any button".to_string(),
            })
    }
}
