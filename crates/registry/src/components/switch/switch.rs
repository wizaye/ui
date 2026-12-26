use crate::primitives::{motion::progress, theme::Theme};
use gpui::{App, BoxShadow, ElementId, Role, SharedString, Window, div, prelude::*, px, rgb};

type Change = Box<dyn Fn(&bool, &mut Window, &mut App)>;

/// A controlled setting. Pass the current value on each render.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    label: SharedString,
    checked: bool,
    small: bool,
    disabled: bool,
    on_change: Option<Change>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
            small: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn small(mut self) -> Self {
        self.small = true;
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
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let colors = theme.palette();
        let offset = progress(self.id.clone(), self.checked, 160, window, cx);
        let (width, thumb) = if self.small { (24., 12.) } else { (32., 16.) };
        let thumb_color = if theme == Theme::Dark {
            colors.foreground.blend(colors.background.opacity(offset))
        } else {
            colors.background
        };
        let track = div()
            .flex_none()
            .flex()
            .items_center()
            .w(px(width))
            .h(px(thumb + 2.))
            .p(px(1.))
            .rounded_full()
            .bg(colors.border.blend(colors.foreground.opacity(offset)))
            .child(
                div()
                    .size(px(thumb))
                    .rounded_full()
                    .bg(thumb_color)
                    .ml(px((width - thumb - 2.) * offset)),
            );
        let row = div()
            .id(self.id)
            .role(Role::Switch)
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .flex()
            .items_center()
            .gap_2()
            .py_1()
            .text_size(px(14.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(colors.foreground)
            .child(track)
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
            .on_click(move |_, window, cx| handler(&!self.checked, window, cx))
    }
}
