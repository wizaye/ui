use crate::primitives::theme::Theme;
use gpui::{
    App, BoxShadow, ElementId, PathBuilder, Role, SharedString, Toggled, Window, canvas, div,
    point, prelude::*, px, rgb,
};

type Change = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// A controlled checkbox with a clickable text label.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    label: SharedString,
    checked: bool,
    mixed: bool,
    disabled: bool,
    on_change: Option<Change>,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            mixed: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    fn value(&self) -> Toggled {
        if self.mixed {
            Toggled::Mixed
        } else {
            self.checked.into()
        }
    }

    fn next(&self) -> bool {
        self.mixed || !self.checked
    }
}

impl RenderOnce for Checkbox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.palette();
        let mixed = self.mixed;
        let value = self.value();
        let next = self.next();
        let mark = div()
            .size(px(16.))
            .flex_none()
            .rounded(px(4.))
            .border_1()
            .border_color(colors.border)
            .when(theme == Theme::Dark, |s| s.bg(colors.surface))
            .when(mixed || self.checked, |s| {
                s.bg(colors.foreground)
                    .border_color(colors.foreground)
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                let center = bounds.center();
                                let at = |x, y| center + point(px(x), px(y));
                                let mut path = PathBuilder::stroke(px(1.75));
                                if mixed {
                                    path.move_to(at(-4., 0.));
                                    path.line_to(at(4., 0.));
                                } else {
                                    path.move_to(at(-4., 0.));
                                    path.line_to(at(-1., 3.));
                                    path.line_to(at(4., -3.));
                                }
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, colors.background);
                                }
                            },
                        )
                        .size_full(),
                    )
            });
        let row = div()
            .id(self.id)
            .role(Role::CheckBox)
            .aria_label(self.label.clone())
            .aria_toggled(value)
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .text_size(px(14.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.foreground)
            .child(mark)
            .child(self.label);
        if self.disabled {
            return row.opacity(0.5).aria_description("Disabled");
        }
        let Some(handler) = self.on_change else {
            return row;
        };
        row.focusable()
            .tab_stop(true)
            .cursor_pointer()
            .rounded_md()
            .focus_visible(move |s| {
                s.bg(colors.background).shadow(vec![
                    BoxShadow::new(px(0.), px(0.), rgb(0xa3a3a3).opacity(0.5).into())
                        .spread_radius(px(3.)),
                ])
            })
            .on_click(move |_, window, cx| handler(&next, window, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_activation_selects_all() {
        let partial = Checkbox::new("all", "Select all", false).indeterminate(true);
        assert_eq!(partial.value(), Toggled::Mixed);
        assert!(partial.next());
        assert!(!Checkbox::new("all", "Select all", true).next());
    }
}
