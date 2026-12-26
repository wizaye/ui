use crate::primitives::theme::Theme;
use gpui::{App, SharedString, Window, div, prelude::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
}

/// A short, non-interactive status label.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        let base = div()
            .rounded_full()
            .px_2()
            .h(gpui::px(21.))
            .flex()
            .items_center()
            .font_weight(gpui::FontWeight::MEDIUM)
            .border_1()
            .border_color(gpui::transparent_black())
            .text_xs()
            .text_color(colors.foreground)
            .child(self.label);

        match self.variant {
            BadgeVariant::Primary => base.bg(colors.foreground).text_color(colors.background),
            BadgeVariant::Secondary => base.bg(colors.secondary),
            BadgeVariant::Outline => base.border_color(colors.border),
        }
    }
}
