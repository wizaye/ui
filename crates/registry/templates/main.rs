pub mod primitives;
pub mod components;
mod view;

use gpui::{App, AppContext, TaskExt, WindowOptions};
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| view::View::default())
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
