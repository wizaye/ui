use crate::primitives::{motion::progress, theme::Theme};
use gpui::{
    AnyElement, App, ElementId, Rgba, Role, SharedString, Window, div, prelude::*, px, rgb,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Primary,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

/// A status label. Only badges with a URL participate in keyboard navigation.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    colors: Option<(Rgba, Rgba)>,
    link: Option<(ElementId, SharedString)>,
    rtl: bool,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
            leading: None,
            trailing: None,
            colors: None,
            link: None,
            rtl: false,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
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

    pub fn rtl(mut self) -> Self {
        self.rtl = true;
        self
    }

    pub fn colors(mut self, background: Rgba, foreground: Rgba) -> Self {
        self.colors = Some((background, foreground));
        self
    }

    pub fn link(mut self, id: impl Into<ElementId>, url: impl Into<SharedString>) -> Self {
        self.link = Some((id.into(), url.into()));
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.palette();
        let dark = theme == Theme::Dark;
        let danger = if dark { rgb(0xff6467) } else { c.destructive };
        let (fill, ink) = self.colors.unwrap_or_else(|| match self.variant {
            BadgeVariant::Primary => (c.foreground, c.background),
            BadgeVariant::Secondary => (c.secondary, c.foreground),
            BadgeVariant::Destructive => (danger.opacity(if dark { 0.2 } else { 0.1 }), danger),
            _ => (gpui::transparent_black().into(), c.foreground),
        });
        let (left, right) = if self.rtl {
            (self.trailing, self.leading)
        } else {
            (self.leading, self.trailing)
        };
        let base = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .h(px(20.))
            .gap(px(4.))
            .pl(px(if left.is_some() { 5. } else { 7. }))
            .pr(px(if right.is_some() { 5. } else { 7. }))
            .font_weight(gpui::FontWeight::MEDIUM)
            .border_1()
            .border_color(gpui::transparent_black())
            .when(self.variant == BadgeVariant::Outline, |s| {
                s.border_color(c.border)
            })
            .text_size(px(12.))
            .line_height(px(16.))
            .whitespace_nowrap()
            .text_color(ink)
            .bg(fill)
            .children(left)
            .child(self.label.clone())
            .children(right);
        let Some((id, url)) = self.link else {
            return base.into_any_element();
        };
        let hovered = window.use_keyed_state(id.clone(), cx, |_, _| false);
        let hover = progress(
            id.clone(),
            *hovered.read(cx),
            crate::primitives::motion::FAST_MS,
            window,
            cx,
        );
        base.id(id)
            .role(Role::Link)
            .aria_label(self.label)
            .focusable()
            .tab_stop(true)
            .cursor_pointer()
            .focus_visible(move |s| s.border_color(c.focus))
            .when(self.variant == BadgeVariant::Link, |s| {
                s.hover(|s| s.underline())
            })
            .when(self.variant != BadgeVariant::Link, |s| {
                s.bg(fill.blend(ink.opacity(0.1 * hover)))
            })
            .on_hover(move |over, _, cx| hovered.write(cx, *over))
            .on_click(move |_, _, cx| cx.open_url(&url))
            .into_any_element()
    }
}

/// Compact status icon that inherits the badge's text color.
pub fn checkmark() -> impl IntoElement {
    use gpui::{PathBuilder, canvas, point};
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let at = |x, y| bounds.center() + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(at(-4., 0.));
            path.line_to(at(-1., 3.));
            path.line_to(at(4., -3.));
            if let Ok(path) = path.build() {
                window.paint_path(path, window.text_style().color);
            }
        },
    )
    .size(px(12.))
    .flex_none()
}
