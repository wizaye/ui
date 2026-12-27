use gpui::{
    App, Bounds, FocusHandle, Global, Hsla, InteractiveElement, Pixels, Rgba, WeakFocusHandle,
    Window, WindowAppearance, px, rgb,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Global for Theme {}

#[derive(Clone, Copy)]
pub struct Design {
    pub font: &'static str,
    pub accent: u32,
    pub radius: f32,
    pub spacing: f32,
    pub bars: bool,
}
impl Global for Design {}
impl Default for Design {
    fn default() -> Self {
        Self {
            font: "Geist",
            accent: 0x3b82f6,
            radius: 12.,
            spacing: 16.,
            bars: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Controls {
    pub rtl: bool,
    pub pointer: bool,
}
impl Global for Controls {}
impl Controls {
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
}

pub struct Palette {
    pub background: Rgba,
    pub foreground: Rgba,
    pub muted: Rgba,
    pub surface: Rgba,
    pub border: Rgba,
    pub secondary: Rgba,
    pub destructive: Rgba,
    pub destructive_hover: Rgba,
    pub hover: Rgba,
    pub pressed: Rgba,
    pub focus: Rgba,
}

impl Theme {
    /// Use the platform appearance until the application makes a selection.
    pub fn current(cx: &App) -> Self {
        cx.try_global::<Self>()
            .copied()
            .unwrap_or_else(|| match cx.window_appearance() {
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::Dark,
                _ => Self::Light,
            })
    }

    pub fn set(self, cx: &mut App) {
        if cx.try_global::<Self>() != Some(&self) {
            cx.set_global(self);
            cx.set_window_appearance(Some(match self {
                Self::Light => WindowAppearance::Light,
                Self::Dark => WindowAppearance::Dark,
            }));
            cx.refresh_windows();
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::Light => Palette {
                background: rgb(0xffffff),
                foreground: rgb(0x171717),
                muted: rgb(0x737373),
                surface: rgb(0xffffff),
                border: rgb(0xe5e5e5),
                secondary: rgb(0xf5f5f5),
                destructive: rgb(0xdc2626),
                destructive_hover: rgb(0xb91c1c),
                hover: rgb(0x353535),
                pressed: rgb(0x484848),
                focus: rgb(0x2563eb),
            },
            Self::Dark => Palette {
                background: rgb(0x0a0a0a),
                foreground: rgb(0xfafafa),
                muted: rgb(0xa3a3a3),
                surface: rgb(0x171717),
                border: rgb(0x303030),
                secondary: rgb(0x262626),
                destructive: rgb(0xc52231),
                destructive_hover: rgb(0xb91c1c),
                hover: rgb(0xdcdcdc),
                pressed: rgb(0xc6c6c6),
                focus: rgb(0x93c5fd),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggling_twice_restores_the_mode() {
        for mode in [Theme::Light, Theme::Dark] {
            assert_ne!(mode, mode.opposite());
            assert_eq!(mode, mode.opposite().opposite());
            assert_ne!(
                mode.palette().background,
                mode.opposite().palette().background
            );
        }
    }
}

/// Semantic roles derived from the active palette, including in standalone apps.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub background: Hsla,
    pub foreground: Hsla,
    pub card: Hsla,
    pub card_foreground: Hsla,
    pub muted: Hsla,
    pub muted_foreground: Hsla,
    pub primary: Hsla,
    pub primary_foreground: Hsla,
    pub secondary: Hsla,
    pub secondary_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
    pub destructive: Hsla,
    pub destructive_foreground: Hsla,
    pub border: Hsla,
    pub input: Hsla,
    pub ring: Hsla,
    pub radius: Pixels,
}

impl Tokens {
    pub fn radius_sm(&self) -> Pixels {
        self.radius * 0.6
    }

    /// `rounded-md`: 8px by default.
    pub fn radius_md(&self) -> Pixels {
        self.radius * 0.8
    }

    /// `rounded-lg`, the radius itself: 10px by default.
    pub fn radius_lg(&self) -> Pixels {
        self.radius
    }

    /// `rounded-xl`: 14px by default.
    pub fn radius_xl(&self) -> Pixels {
        self.radius * 1.4
    }

    /// `rounded-2xl`: 18px by default.
    pub fn radius_2xl(&self) -> Pixels {
        self.radius * 1.8
    }

    /// `rounded-3xl`: 22px by default.
    pub fn radius_3xl(&self) -> Pixels {
        self.radius * 2.2
    }

    /// `rounded-4xl`: 26px by default.
    pub fn radius_4xl(&self) -> Pixels {
        self.radius * 2.6
    }
}

pub trait ActiveTheme {
    fn theme(&self) -> Tokens;
}

impl ActiveTheme for App {
    fn theme(&self) -> Tokens {
        let mode = Theme::current(self);
        let c = mode.palette();
        Tokens {
            background: c.background.into(),
            foreground: c.foreground.into(),
            card: c.surface.into(),
            card_foreground: c.foreground.into(),
            primary: c.foreground.into(),
            primary_foreground: c.background.into(),
            secondary: c.secondary.into(),
            secondary_foreground: c.foreground.into(),
            muted: c.secondary.into(),
            muted_foreground: c.muted.into(),
            accent: c.secondary.into(),
            accent_foreground: c.foreground.into(),
            destructive: if mode == Theme::Dark {
                rgb(0xff6467)
            } else {
                c.destructive
            }
            .into(),
            destructive_foreground: rgb(0xffffff).into(),
            border: c.border.into(),
            input: c.border.into(),
            ring: rgb(0xa3a3a3).into(),
            radius: px(10.),
        }
    }
}

/// How many full-window layers (modals, sheets, drawers, menus) drew this frame. Apps can
/// ignore it. A host that shows a GPUI view in a smaller frame, like the docs site's previews,
/// reads it to grow the frame to the whole page while an overlay is up.
#[derive(Default)]
pub struct OverlayCount(pub usize);

impl Global for OverlayCount {}

/// Set by a host that grows the view's frame to the whole page while an overlay is up, like the
/// docs site's previews. Overlays that anchor to a trigger, such as a hover card, wait for the
/// frame to grow before placing themselves. Apps leave it unset.
#[derive(Default)]
pub struct OverlayHost;

impl Global for OverlayHost {}

/// Called by overlay components each frame they are showing.
pub fn mark_overlay(cx: &mut App) {
    cx.default_global::<OverlayCount>().0 += 1;
}

/// Where the toasts drew this frame, in window coordinates. Apps can ignore it. A host like the
/// docs site's previews reads it to float toasts in the page's corner while the rest of the page
/// keeps working, since toasts, unlike a modal, don't block what's behind them.
#[derive(Default)]
pub struct ToastArea(pub Option<Bounds<Pixels>>);

impl Global for ToastArea {}

/// The control code focused with [`focus_visibly`]. Its focus ring shows even though the pointer
/// was used last, until the next pointer press.
#[derive(Default)]
struct VisibleFocus(Option<WeakFocusHandle>);

impl Global for VisibleFocus {}

/// Focuses `handle` and shows its focus ring, as a browser does when a script moves focus after
/// keyboard use. A form's `set_focus` uses it, so focus moved to an error is easy to find.
pub fn focus_visibly(handle: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(handle, cx);
    cx.set_global(VisibleFocus(Some(handle.downgrade())));
}

/// Whether a control draws its focus ring, like CSS `:focus-visible`: it has focus, and the
/// keyboard was used last or code moved focus there with [`focus_visibly`].
pub fn focus_visible(handle: &FocusHandle, window: &Window, cx: &App) -> bool {
    handle.is_focused(window) && (window.last_input_was_keyboard() || focused_visibly(handle, cx))
}

fn focused_visibly(handle: &FocusHandle, cx: &App) -> bool {
    cx.try_global::<VisibleFocus>()
        .and_then(|focus| focus.0.as_ref()?.upgrade())
        .is_some_and(|focused| &focused == handle)
}

/// Ends a ring from [`focus_visibly`] on the next pointer press, inside the control or out, as
/// `:focus-visible` ends. Focusable controls add it to the element that tracks their focus.
pub trait FocusRing: InteractiveElement {
    fn end_visible_focus_on_press(self, handle: &FocusHandle, cx: &App) -> Self {
        if !focused_visibly(handle, cx) {
            return self;
        }
        let end = |window: &mut Window, cx: &mut App| {
            cx.set_global(VisibleFocus(None));
            window.refresh();
        };
        self.capture_any_mouse_down(move |_, window, cx| end(window, cx))
            .on_mouse_down_out(move |_, window, cx| end(window, cx))
    }
}

impl<E: InteractiveElement> FocusRing for E {}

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
