use crate::primitives::motion::progress;
use crate::primitives::theme::Theme;
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, ElementId, PathBuilder, Role, SharedString, Window,
    canvas, div, point, prelude::*, px, rgb,
};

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
    ExtraSmall,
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
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    icon_only: bool,
    pill: bool,
    full_width: bool,
    expanded: Option<bool>,
    joined: (bool, bool),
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
            leading: None,
            trailing: None,
            icon_only: false,
            pill: false,
            full_width: false,
            expanded: None,
            joined: (false, false),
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

    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(element.into_any_element());
        self
    }

    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(element.into_any_element());
        self
    }

    /// Keep the label for assistive technology while showing a square icon.
    pub fn icon_only(mut self, element: impl IntoElement) -> Self {
        self.icon_only = true;
        self.leading(element)
    }

    pub fn rounded_full(mut self) -> Self {
        self.pill = true;
        self
    }

    pub fn full_width(mut self) -> Self {
        self.full_width = true;
        self
    }

    /// Flatten the edges that touch adjacent buttons.
    pub fn joined(mut self, left: bool, right: bool) -> Self {
        self.joined = (left, right);
        self
    }

    /// Indicate whether the menu or panel controlled by this button is open.
    pub fn expanded(mut self, open: bool) -> Self {
        self.expanded = Some(open);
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.palette();
        let dark = theme == Theme::Dark;
        let hovered = window.use_keyed_state(self.id.clone(), cx, |_, _| false);
        let active = !self.disabled && *hovered.read(cx);
        let hover = progress(
            self.id.clone(),
            active,
            crate::primitives::motion::FAST_MS,
            window,
            cx,
        );
        let (height, padding, font, radius, gap) = match self.size {
            ButtonSize::ExtraSmall => (24., 8., 12., 6., 4.),
            ButtonSize::Small => (28., 10., 12.8, 6., 4.),
            ButtonSize::Medium => (32., 10., 14., 8., 6.),
            ButtonSize::Large => (36., 10., 14., 8., 6.),
        };
        let design = cx.try_global::<crate::primitives::theme::Design>().copied();
        let controls = crate::primitives::theme::Controls::current(cx);
        let radius = design.map_or(radius, |s| s.radius.min(height / 2.));
        let inset = if height < 32. { 6. } else { 8. };
        let danger = if dark {
            rgb(0xff6467)
        } else {
            colors.destructive
        };
        let mut base = div()
            .id(self.id)
            .role(Role::Button)
            .when(controls.pointer && !self.disabled, |d| d.cursor_pointer())
            .when(controls.rtl, |d| d.flex_row_reverse())
            .when_some(design, |d, s| d.font_family(s.font))
            .when_some(self.expanded, |s, open| s.aria_expanded(open))
            .aria_label(self.label.clone())
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(height))
            .gap(px(gap))
            .rounded(px(if self.pill { height / 2. } else { radius }))
            .when(self.joined.0, |s| s.rounded_l_none().ml(px(-1.)))
            .when(self.joined.1, |s| s.rounded_r_none())
            .border_1()
            .border_color(gpui::transparent_black())
            .text_size(px(font))
            .line_height(px(20.))
            .whitespace_nowrap()
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.foreground);
        if self.icon_only {
            base = base.w(px(height)).children(self.leading);
        } else {
            base = base
                .when(self.full_width, |s| s.w_full())
                .pl(px(if self.leading.is_some() {
                    inset
                } else {
                    padding
                }))
                .pr(px(if self.trailing.is_some() {
                    inset
                } else {
                    padding
                }))
                .children(self.leading)
                .child(self.label)
                .children(self.trailing);
        }
        let fill = match self.variant {
            ButtonVariant::Primary => colors.foreground.opacity(1. - 0.2 * hover),
            ButtonVariant::Secondary => colors
                .secondary
                .blend(colors.foreground.opacity(0.05 * hover)),
            ButtonVariant::Outline if dark => rgb(0xffffff).opacity(0.15 * (0.3 + 0.2 * hover)),
            ButtonVariant::Outline => colors.background.blend(colors.secondary.opacity(hover)),
            ButtonVariant::Ghost => {
                colors
                    .secondary
                    .opacity(if dark { hover * 0.5 } else { hover })
            }
            ButtonVariant::Link => gpui::transparent_black().into(),
            ButtonVariant::Destructive => danger.opacity(destructive_alpha(dark, hover)),
        };
        let base = match self.variant {
            ButtonVariant::Primary => base.text_color(colors.background),
            ButtonVariant::Outline if dark => base.border_color(rgb(0xffffff).opacity(0.15)),
            ButtonVariant::Outline => base.border_color(colors.border),
            ButtonVariant::Link if !self.disabled => base.hover(|style| style.underline()),
            ButtonVariant::Destructive => base.text_color(danger),
            _ => base,
        }
        .bg(fill);
        if self.disabled {
            return base.opacity(0.5).aria_description("Disabled");
        }
        let destructive = self.variant == ButtonVariant::Destructive;
        let ring = if destructive { danger } else { rgb(0xa3a3a3) };
        let alpha = if destructive {
            if dark { 0.4 } else { 0.2 }
        } else {
            0.5
        };
        let base = base
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| {
                // GPUI paints the shadow behind the entire control, including translucent fills.
                style
                    .bg(colors.background.blend(fill))
                    .border_color(if destructive { ring.opacity(0.4) } else { ring })
                    .shadow(vec![
                        BoxShadow::new(px(0.), px(0.), ring.opacity(alpha).into())
                            .spread_radius(px(3.)),
                    ])
            })
            .on_hover(move |over, _, cx| hovered.write(cx, *over))
            .active(|style| style.relative().top(px(1.)));
        match self.on_click {
            Some(handler) => base.on_click(handler),
            None => base,
        }
    }
}

fn destructive_alpha(dark: bool, hover: f32) -> f32 {
    (if dark { 0.2 } else { 0.1 }) + 0.1 * hover
}

/// A self-contained arrow matching the current button text color.
pub fn arrow_up() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let center = bounds.center();
            let mut path = PathBuilder::stroke(px(1.5));
            let at = |x, y| center + point(px(x), px(y));
            path.move_to(at(0., 5.));
            path.line_to(at(0., -5.));
            path.move_to(at(-4.5, -0.5));
            path.line_to(at(0., -5.));
            path.line_to(at(4.5, -0.5));
            if let Ok(path) = path.build() {
                window.paint_path(path, window.text_style().color);
            }
        },
    )
    .size(px(16.))
    .flex_none()
}

/// Shorthand for a primary button with an activation handler.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Button {
    Button::new(id, label).on_click(on_click)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destructive_tint_follows_theme_and_hover() {
        for (dark, idle, hovered) in [(false, 0.1, 0.2), (true, 0.2, 0.3)] {
            assert_eq!(destructive_alpha(dark, 0.), idle);
            assert_eq!(destructive_alpha(dark, 1.), hovered);
        }
    }

    #[test]
    fn omitting_a_callback_does_not_disable_a_button() {
        let button = Button::new("demo", "Button");
        assert!(!button.disabled);
        assert!(button.disabled(true).disabled);
    }
}
