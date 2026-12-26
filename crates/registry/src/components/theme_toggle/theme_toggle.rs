use crate::components::switch::Switch;
use crate::primitives::theme::Theme;
use gpui::{App, ElementId, prelude::*};

/// Switch the application's palette without depending on a browser or host view.
pub fn theme_toggle(id: impl Into<ElementId>, cx: &App) -> impl IntoElement {
    Switch::new(id, "Dark mode", Theme::current(cx) == Theme::Dark).on_change(|dark, _, cx| {
        let mode = if *dark { Theme::Dark } else { Theme::Light };
        mode.set(cx);
    })
}
