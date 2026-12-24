use crate::primitives::theme::Theme;
use gpui::{App, ElementId, Role, Toggled, div, prelude::*, px};

/// Switch the application's palette without depending on a browser or host view.
pub fn theme_toggle(id: impl Into<ElementId>, cx: &App) -> impl IntoElement {
    let mode = Theme::current(cx);
    let colors = mode.palette();
    let dark = mode == Theme::Dark;

    let track = div()
        .flex()
        .items_center()
        .w(px(32.))
        .h(px(18.))
        .p(px(2.))
        .rounded_full()
        .bg(colors.muted)
        .when(dark, |el| el.justify_end().bg(colors.focus))
        .child(div().size(px(14.)).rounded_full().bg(colors.surface));

    div()
        .id(id)
        .aria_label("Dark mode")
        .focusable()
        .tab_stop(true)
        .on_click(|_, _, cx| Theme::current(cx).opposite().set(cx))
        .role(Role::Switch)
        .aria_toggled(if dark { Toggled::True } else { Toggled::False })
        .flex()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded_lg()
        .bg(colors.surface)
        .border_1()
        .border_color(colors.border)
        .text_size(px(13.))
        .text_color(colors.foreground)
        .cursor_pointer()
        .hover(move |style| style.border_color(colors.muted))
        .focus_visible(move |style| style.border_color(colors.focus))
        .child("Dark mode")
        .child(track)
}
