use crate::primitives::theme::Theme;
use gpui::{
    AnyElement, App, ElementId, FocusHandle, PathBuilder, Rgba, Role, SharedString, Window, canvas,
    div, point, prelude::*, px,
};

struct Item {
    key: SharedString,
    title: SharedString,
    content: AnyElement,
}

/// A group of disclosure buttons. Give each panel a key that survives reordering.
#[derive(IntoElement)]
pub struct Accordion {
    id: ElementId,
    items: Vec<Item>,
    multiple: bool,
    initial: Vec<SharedString>,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            multiple: false,
            initial: Vec::new(),
        }
    }

    pub fn item(
        mut self,
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        self.items.push(Item {
            key: key.into(),
            title: title.into(),
            content: content.into_any_element(),
        });
        self
    }

    pub fn multiple(mut self, enabled: bool) -> Self {
        self.multiple = enabled;
        self
    }

    /// Initial selection only. In single mode the first matching key wins.
    pub fn default_open(mut self, key: impl Into<SharedString>) -> Self {
        self.initial.push(key.into());
        self
    }
}

#[derive(Default)]
struct Selection(Vec<SharedString>);

impl Selection {
    fn toggle(&mut self, key: SharedString, multiple: bool) {
        if let Some(index) = self.0.iter().position(|current| *current == key) {
            self.0.remove(index);
        } else {
            if !multiple {
                self.0.clear();
            }
            self.0.push(key);
        }
    }
}

impl RenderOnce for Accordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        let multiple = self.multiple;
        let (selection, handles) = window.with_element_namespace(self.id.clone(), |window| {
            let selection = window.use_state(cx, |_, _| {
                let mut open = Selection::default();
                for key in self.initial {
                    if !open.0.contains(&key) && self.items.iter().any(|item| item.key == key) {
                        open.0.push(key);
                        if !multiple {
                            break;
                        }
                    }
                }
                open
            });
            let handles: Vec<_> = self
                .items
                .iter()
                .map(|item| {
                    window
                        .use_keyed_state(item.key.clone(), cx, |_, cx| {
                            cx.focus_handle().tab_stop(true)
                        })
                        .read(cx)
                        .clone()
                })
                .collect();
            (selection, handles)
        });

        let mut group = div().id(self.id).w_full().text_color(colors.foreground);
        for (index, item) in self.items.into_iter().enumerate() {
            let open = selection.read(cx).0.contains(&item.key);
            let selection = selection.clone();
            let key = item.key.clone();
            let trigger = div()
                .id("trigger")
                .track_focus(&handles[index])
                .role(Role::Button)
                .aria_label(item.title.clone())
                .aria_expanded(open)
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .py_3()
                .text_size(px(14.))
                .font_weight(gpui::FontWeight::MEDIUM)
                .hover(|style| style.underline())
                .focus_visible(move |style| style.text_color(colors.focus).underline())
                .child(item.title)
                .child(chevron(open, colors.muted))
                .on_click(move |_, _, cx| {
                    selection.update(cx, |state, cx| {
                        state.toggle(key.clone(), multiple);
                        cx.notify();
                    });
                });

            group = group.child(
                div()
                    .id(item.key)
                    .when(index > 0, |row| {
                        row.border_t_1().border_color(colors.border)
                    })
                    .child(trigger)
                    .when(open, |row| {
                        row.child(
                            div()
                                .pb_3()
                                .text_size(px(13.))
                                .line_height(px(20.))
                                .text_color(colors.muted)
                                .child(item.content),
                        )
                    }),
            );
        }

        group.on_key_down(move |event, window, cx| {
            if event.keystroke.modifiers.modified() {
                return;
            }
            move_focus(&handles, &event.keystroke.key, window, cx);
        })
    }
}

fn move_focus(handles: &[FocusHandle], key: &str, window: &mut Window, cx: &mut App) {
    let Some(current) = handles.iter().position(|h| h.is_focused(window)) else {
        return;
    };
    let next = match key {
        "up" => (current + handles.len() - 1) % handles.len(),
        "down" => (current + 1) % handles.len(),
        "home" => 0,
        "end" => handles.len() - 1,
        _ => return,
    };
    handles[next].focus(window, cx);
    cx.stop_propagation();
}

fn chevron(open: bool, color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let dy = px(if open { -2. } else { 2. });
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(center + point(px(-4.), -dy));
            path.line_to(center + point(px(0.), dy));
            path.line_to(center + point(px(4.), -dy));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_replaces_then_collapses() {
        let mut open = Selection::default();
        open.toggle("profile".into(), false);
        open.toggle("security".into(), false);
        assert_eq!(open.0, vec![SharedString::from("security")]);
        open.toggle("security".into(), false);
        assert!(open.0.is_empty());
    }

    #[test]
    fn multiple_preserves_other_panels() {
        let mut open = Selection::default();
        open.toggle("profile".into(), true);
        open.toggle("security".into(), true);
        assert_eq!(open.0.len(), 2);
        open.toggle("profile".into(), true);
        assert_eq!(open.0, vec![SharedString::from("security")]);
    }
}
