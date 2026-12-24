use gpui::{App, Global, Rgba, WindowAppearance, rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Global for Theme {}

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
