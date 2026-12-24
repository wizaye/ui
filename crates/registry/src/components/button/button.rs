use crate::primitives::theme::Theme;
use gpui::{App, ClickEvent, ElementId, Role, SharedString, Window, div, prelude::*, px, rgb};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
    Destructive,
    Link,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A text action. The caller owns the state changed by the click.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        let base = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(gpui::transparent_black())
            .text_size(px(13.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.foreground)
            .child(self.label);

        let base = match self.size {
            ButtonSize::Small => base.h(px(26.)).px(px(8.)).text_xs(),
            ButtonSize::Medium => base.h(px(30.)).px(px(10.)),
            ButtonSize::Large => base.h(px(36.)).px(px(14.)).text_sm(),
        };

        let base = match self.variant {
            ButtonVariant::Primary => base.bg(colors.foreground).text_color(colors.background),
            ButtonVariant::Secondary => base.bg(colors.secondary),
            ButtonVariant::Outline => base.border_color(colors.border).bg(colors.surface),
            ButtonVariant::Ghost => base,
            ButtonVariant::Link => base.underline(),
            ButtonVariant::Destructive => base.bg(colors.destructive).text_color(rgb(0xffffff)),
        };

        let Some(handler) = self.on_click.filter(|_| !self.disabled) else {
            return base.opacity(0.5);
        };

        base.focusable()
            .tab_stop(true)
            .cursor_pointer()
            .focus_visible(move |style| style.border_color(colors.focus))
            .hover(move |style| match self.variant {
                ButtonVariant::Primary => style.bg(colors.hover),
                ButtonVariant::Secondary => style.opacity(0.8),
                ButtonVariant::Outline | ButtonVariant::Ghost => style.bg(colors.secondary),
                ButtonVariant::Destructive => style.bg(colors.destructive_hover),
                ButtonVariant::Link => style.text_color(colors.muted),
            })
            .active(move |style| style.opacity(0.65))
            .on_click(handler)
    }
}

/// Shorthand for a primary button with an activation handler.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id, label).on_click(on_click)
}
