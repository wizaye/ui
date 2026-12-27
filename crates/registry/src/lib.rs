//! Compile the registry directly from its source tree, including for WASM.
pub const GEIST: &[u8] = include_bytes!("../fonts/Geist-Regular.ttf");
pub const GEIST_MEDIUM: &[u8] = include_bytes!("../fonts/Geist-Medium.ttf");
pub const GEIST_MONO: &[u8] = include_bytes!("../fonts/GeistMono.ttf");
include!(concat!(env!("OUT_DIR"), "/fonts.rs"));
include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

#[cfg(feature = "starter")]
mod starter {
    pub struct Item {
        pub name: &'static str,
        pub group: &'static str,
        pub source: &'static str,
        pub dependencies: &'static [&'static str],
        pub crates: &'static [(&'static str, &'static str)],
    }

    // Keep the offline starter compatible with the same component sources.
    pub const MANIFEST: &str = include_str!("../templates/Cargo.toml.in");
    pub const TUI_MANIFEST: &str = include_str!("../templates/tui.toml.in");
    pub const TUI: &str = include_str!("../templates/tui.rs");
    pub const DASHBOARD: &str = include_str!("../templates/dashboard.rs");
    pub const MAIN: &str = include_str!("../templates/main.rs");
    pub const DESKTOP: &str = include_str!("../templates/desktop.rs");
    pub const WORKSPACE: &str = include_str!("../templates/workspace.rs");
    pub const WINDOWS: &str = include_str!("../templates/windows.rs");
    pub const MINIMAL: &str = include_str!("../templates/minimal.rs");
    pub const COUNTER: &str = include_str!("../templates/counter.rs");
}
#[cfg(feature = "starter")]
pub use starter::*;

#[cfg(feature = "preview")]
pub fn open_example(name: &str, cx: &mut gpui::App) {
    open_example_with(name, cx, || {});
}

#[cfg(feature = "preview")]
fn open<V: gpui::Render + Default + 'static>(cx: &mut gpui::App, on_frame: fn()) {
    launch(cx, on_frame, V::default);
}

#[cfg(feature = "preview")]
fn launch<V: gpui::Render + 'static>(
    cx: &mut gpui::App,
    on_frame: fn(),
    create: impl FnOnce() -> V + 'static,
) {
    use gpui::{AppContext, TaskExt, WindowOptions};
    cx.open_window(WindowOptions::default(), move |window, cx| {
        window.on_next_frame(move |_, _| on_frame());
        cx.new(|_| create())
    })
    .detach_and_log_err(cx);
    cx.activate(true);
}

// Keep the surrounding window and theme out of copyable documentation snippets.
#[cfg(feature = "preview")]
mod demo {
    use crate::primitives::theme::Theme;
    use gpui::{AnyElement, App, Context, Window, div, prelude::*};

    type Snippet = fn(&mut Window, &mut Context<Demo>) -> AnyElement;
    pub(super) struct Demo(Snippet);

    impl Render for Demo {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(Theme::current(cx).palette().background)
                .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
                .child((self.0)(window, cx))
        }
    }

    pub(super) fn open_demo(cx: &mut App, on_frame: fn(), snippet: Snippet) {
        super::launch(cx, on_frame, move || Demo(snippet));
    }
}

#[cfg(feature = "preview")]
use demo::open_demo;
