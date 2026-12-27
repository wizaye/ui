use crate::primitives::motion::ease_out;
use crate::primitives::theme::Theme;
use gpui::{
    AnyElement, App, BoxShadow, ElementId, FocusHandle, PathBuilder, Rgba, Role, SharedString,
    TextAlign, Window, canvas, div, point, prelude::*, px, rgb,
};
use std::{cell::Cell, time::Duration};

const SLIDE: Duration = Duration::from_millis(crate::primitives::motion::SLOW_MS);

/// A panel's height transition, kept across frames. It starts at its target, so an item that
/// is open when it mounts doesn't slide open.
#[derive(Default)]
struct Slide {
    mounted: bool,
    open: bool,
    /// The share of the natural height shown when the current transition began.
    from: f32,
    since: Duration,
}

impl Slide {
    fn value(&self, now: Duration) -> f32 {
        let target = if self.open { 1.0 } else { 0.0 };
        let span = (target - self.from).abs();
        if span == 0.0 {
            return target;
        }
        // An interrupted slide only has the rest of the way to go.
        let t =
            (now.saturating_sub(self.since).as_secs_f32() / (SLIDE.as_secs_f32() * span)).min(1.0);
        self.from + (target - self.from) * ease_out(t)
    }

    fn update(&mut self, open: bool, now: Duration, window: &Window, cx: &App) -> f32 {
        if !self.mounted || cx.reduce_motion() {
            self.mounted = true;
            self.open = open;
            self.from = if open { 1.0 } else { 0.0 };
        } else if open != self.open {
            self.from = self.value(now);
            self.open = open;
            self.since = now;
        }
        let value = self.value(now);
        if value != if open { 1.0 } else { 0.0 } {
            window.request_animation_frame();
        }
        value
    }
}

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
    disabled: Vec<SharedString>,
    bordered: bool,
    rtl: bool,
}

impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            multiple: false,
            initial: Vec::new(),
            disabled: Vec::new(),
            bordered: false,
            rtl: false,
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

    /// Disable a trigger by its stable key and skip it during keyboard navigation.
    pub fn disabled_item(mut self, key: impl Into<SharedString>) -> Self {
        self.disabled.push(key.into());
        self
    }

    pub fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    pub fn rtl(mut self) -> Self {
        self.rtl = true;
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
                    if self.disabled.contains(&item.key) {
                        return None;
                    }
                    Some(
                        window
                            .use_keyed_state(item.key.clone(), cx, |_, cx| {
                                cx.focus_handle().tab_stop(true)
                            })
                            .read(cx)
                            .clone(),
                    )
                })
                .collect();
            (selection, handles)
        });

        let mut group = div()
            .id(self.id.clone())
            .w_full()
            .when(self.bordered, |s| {
                s.border_1().border_color(colors.border).rounded(px(10.))
            })
            .when(self.rtl, |s| s.text_align(TextAlign::Right))
            .text_color(colors.foreground);
        for (index, item) in self.items.into_iter().enumerate() {
            let open = selection.read(cx).0.contains(&item.key);
            let (fraction, height) = window.with_element_namespace(self.id.clone(), |window| {
                window.with_element_namespace(item.key.clone(), |window| {
                    let now = cx.background_executor().now();
                    let state = window.use_state(cx, |_, _| (now, Cell::new(Slide::default())));
                    let (start, saved) = state.read(cx);
                    let mut slide = saved.take();
                    let fraction =
                        slide.update(open, now.saturating_duration_since(*start), window, cx);
                    saved.set(slide);
                    let height = window.use_state(cx, |_, _| Cell::new(px(0.)));
                    (fraction, height)
                })
            });
            let selection = selection.clone();
            let key = item.key.clone();
            let trigger = div()
                .id("trigger")
                .role(Role::Button)
                .aria_label(item.title.clone())
                .aria_expanded(open)
                .when(self.rtl, |s| s.flex_row_reverse())
                .flex()
                .items_start()
                .justify_between()
                .gap_4()
                .rounded(px(8.))
                .border_1()
                .border_color(gpui::transparent_black())
                .py(px(10.))
                .line_height(px(20.))
                .text_size(px(14.))
                .font_weight(gpui::FontWeight::MEDIUM)
                // Size the underline to the title instead of the entire RTL text run.
                .child(div().min_w_0().relative().child(item.title).when(
                    handles[index].is_some(),
                    |label| {
                        label.child(
                            div()
                                .absolute()
                                .bottom_0()
                                .left_0()
                                .right_0()
                                .h(px(1.))
                                .group_hover("accordion-trigger", |s| s.bg(colors.foreground)),
                        )
                    },
                ))
                .child(
                    div()
                        .mt(px(2.))
                        .flex_none()
                        .child(chevron(open, colors.muted)),
                );
            let trigger = if let Some(handle) = &handles[index] {
                trigger
                    .track_focus(handle)
                    .cursor_pointer()
                    .group("accordion-trigger")
                    .focus_visible(|s| {
                        s.bg(colors.background)
                            .border_color(rgb(0xa3a3a3))
                            .shadow(vec![
                                BoxShadow::new(px(0.), px(0.), rgb(0xa3a3a3).opacity(0.5).into())
                                    .spread_radius(px(3.)),
                            ])
                    })
                    .on_click(move |_, _, cx| {
                        selection.update(cx, |state, cx| {
                            state.toggle(key.clone(), multiple);
                            cx.notify();
                        });
                    })
            } else {
                trigger.opacity(0.5).aria_description("Disabled")
            };

            group = group.child(
                div()
                    .id(item.key)
                    .when(self.bordered, |s| s.px_4())
                    .when(index > 0, |row| {
                        row.border_t_1().border_color(colors.border)
                    })
                    .child(trigger)
                    .when(open || fraction > 0., |row| {
                        // Measure the full child even while its parent clips the visible part.
                        let visible = height.read(cx).get() * fraction;
                        row.child(
                            div()
                                .flex()
                                .flex_col()
                                .overflow_hidden()
                                .when(fraction < 1., |panel| panel.h(visible))
                                .on_children_prepainted(move |bounds, _, cx| {
                                    if let Some(content) = bounds.first() {
                                        height.read(cx).set(content.size.height);
                                    }
                                })
                                .child(
                                    div()
                                        .flex_none()
                                        .w_full()
                                        .pb(px(10.))
                                        .text_size(px(14.))
                                        .line_height(px(20.))
                                        .text_color(colors.foreground)
                                        .child(item.content),
                                ),
                        )
                    }),
            );
        }

        let handles: Vec<_> = handles.into_iter().flatten().collect();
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
            let offset = if open { -2. } else { 2. };
            let mut path = PathBuilder::stroke(px(1.5));
            path.move_to(center + point(px(-4.), px(-offset)));
            path.line_to(center + point(px(0.), px(offset)));
            path.line_to(center + point(px(4.), px(-offset)));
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
    fn panel_reverses_from_visible_height_and_only_travels_remaining_distance() {
        let ms = Duration::from_millis;
        let mut slide = Slide {
            open: true,
            mounted: true,
            ..Slide::default()
        };
        assert_eq!(slide.value(ms(0)), 0.);
        let halfway = slide.value(ms(120));
        assert!((halfway - 0.68464).abs() < 0.0001);
        slide.open = false;
        slide.from = halfway;
        slide.since = ms(120);
        assert_eq!(slide.value(ms(120)), halfway);
        assert!(slide.value(ms(284)) > 0.);
        assert_eq!(slide.value(ms(285)), 0.);
    }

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

// Panel slide adapted from https://github.com/hyuskui/ui/blob/main/registry/ui/accordion.rs
// MIT License
//
// Copyright (c) 2026 hyuskui
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
