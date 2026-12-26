use std::sync::Arc;

use gpui::{
    AnimationExt, App, BoxShadow, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla,
    Interpolate, KeyboardButton, SharedString, SpringAnimation, Window, div, point, prelude::*, px,
};

use crate::primitives::theme::{ActiveTheme, FocusRing, focus_visible};

type ToggleHandler = Box<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

use crate::primitives::motion::CONTROL_SPRING;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SwitchSize {
    /// A 24x14 track, for dense lists and toolbars.
    Sm,
    /// A 32x18 track.
    #[default]
    Default,
}

/// A controlled on/off switch: the parent view owns `on` and updates it in `on_change`.
/// It is a tab stop; Space toggles it once focused, and a focus ring shows for keyboard use.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    description: Option<SharedString>,
    rtl: bool,
    disabled: bool,
    invalid: bool,
    size: SwitchSize,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ToggleHandler>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            label: Some(label.into()),
            description: None,
            rtl: false,
            disabled: false,
            invalid: false,
            size: SwitchSize::default(),
            focus_handle: None,
            on_change: None,
        }
    }

    pub fn small(self) -> Self {
        self.size(SwitchSize::Sm)
    }

    pub fn rtl(mut self) -> Self {
        self.rtl = true;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Muted helper text under the label. With a description the switch moves to the end of
    /// the row, like a settings item.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Sets the track and thumb size; see `SwitchSize`.
    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Focus the switch through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// Receives the *next* on value.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.on;
        let disabled = self.disabled;
        let readonly = self.on_change.is_none();
        let accessible = self.label.clone().unwrap_or_default();
        let invalid = self.invalid;
        let focus = control_focus(
            &self.id,
            self.focus_handle,
            disabled || readonly,
            window,
            cx,
        );
        // Like CSS `:focus-visible`: the ring shows for keyboard use and after the form moves focus
        // here, not after a click.
        let focus_visible = focus_visible(&focus, window, cx);
        let theme = cx.theme();

        // that fills its height and slides by its own width less 2px.
        let (width, height, thumb) = match self.size {
            SwitchSize::Sm => (px(24.0), px(14.0), px(12.0)),
            SwitchSize::Default => (px(32.0), px(18.4), px(16.0)),
        };
        let rtl = self.rtl;
        let travel = width - px(2.0) - thumb;
        let dark = theme.background.l < 0.5;
        // `dark:data-unchecked:bg-input/80`.
        // Blended onto the background, since GPUI paints a ring's shadow under the whole shape.
        let track_off = if dark {
            theme.background.blend(theme.input.opacity(0.8))
        } else {
            theme.input
        };
        let track_on = theme.primary;
        // The thumb is the background color; in dark mode it is the foreground until checked.
        let (thumb_off, thumb_on) = if dark {
            (theme.foreground, theme.primary_foreground)
        } else {
            (theme.background, theme.background)
        };
        let border = if invalid {
            theme.destructive
        } else if focus_visible {
            theme.ring
        } else {
            gpui::transparent_black()
        };
        let ring = if invalid {
            Some(theme.destructive.opacity(if dark { 0.4 } else { 0.2 }))
        } else {
            focus_visible.then(|| theme.ring.opacity(0.5))
        };

        let track = div()
            .w(width)
            .h(height)
            .flex()
            .flex_none()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(border)
            .when_some(ring, |this, color| {
                this.shadow(vec![BoxShadow {
                    color,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(3.),
                    inset: false,
                }])
            })
            .with_spring(
                "switch-on",
                SpringAnimation::new(CONTROL_SPRING).to(on),
                move |this, phase| {
                    let t = phase.interpolate_clamped(0.0, 1.0);
                    this.bg(Hsla::interpolate(track_off, track_on, t)).child(
                        div()
                            .flex_none()
                            .ml(travel * if rtl { 1. - t } else { t })
                            .size(thumb)
                            .rounded_full()
                            .bg(Hsla::interpolate(thumb_off, thumb_on, t)),
                    )
                },
            );

        let label = self.label.map(|label| {
            div()
                .font_weight(FontWeight::MEDIUM)
                .when(invalid, |this| this.text_color(theme.destructive))
                .child(label)
        });

        div()
            .id(self.id)
            .aria_label(accessible)
            .role(gpui::Role::Switch)
            .aria_toggled(on.into())
            .when(self.rtl, |s| {
                s.flex_row_reverse().text_align(gpui::TextAlign::Right)
            })
            .when_some(self.description.clone(), |s, text| s.aria_description(text))
            .when(!disabled && !readonly, |this| {
                this.track_focus(&focus)
                    .end_visible_focus_on_press(&focus, cx)
            })
            .flex()
            .gap_2()
            .text_sm()
            .text_color(theme.foreground)
            .when(disabled, |this| this.opacity(0.5).cursor_not_allowed())
            .when(!disabled && !readonly, |this| this.cursor_pointer())
            .map(|this| match self.description {
                Some(description) => this
                    .w_full()
                    .items_start()
                    .child(
                        div()
                            .flex_1()
                            // Lets long text wrap instead of pushing the switch out of its row.
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .children(label.map(|label| label.line_height(px(19.25))))
                            .child(
                                div()
                                    .line_height(px(21.0))
                                    .text_color(theme.muted_foreground)
                                    .child(description),
                            ),
                    )
                    .child(track),
                None => this
                    .items_center()
                    .child(track)
                    .children(label.map(|label| label.line_height(px(19.25)))),
            })
            .when_some(self.on_change.filter(|_| !disabled), |this, handler| {
                this.on_click(move |event, window, cx| {
                    // GPUI clicks a focused element on Space and Enter; a switch, like a
                    // checkbox, only toggles on Space.
                    if !is_enter(event) {
                        handler(&!on, window, cx)
                    }
                })
            })
    }
}

/// The handle the caller gave, or one kept across frames under the control's id: a RenderOnce
/// control is rebuilt every frame, but focus has to stay on the same handle. Disabled controls
/// drop out of the Tab order.
fn control_focus(
    id: &ElementId,
    handle: Option<FocusHandle>,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> FocusHandle {
    let handle = handle.unwrap_or_else(|| {
        let key = ElementId::NamedChild(Arc::new(id.clone()), "focus".into());
        window
            .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
    });
    handle.tab_stop(!disabled)
}

fn is_enter(event: &ClickEvent) -> bool {
    matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
}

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
