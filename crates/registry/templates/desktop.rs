pub mod components;
pub mod primitives;
mod view;

use gpui::{
    App, AppContext, Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;
use view::{View, sample_projects};

fn options(title: &str, sidebar: bool, cx: &App) -> WindowOptions {
    let width = if sidebar { 980. } else { 600. };
    let bounds = Bounds::centered(None, size(px(width), px(700.)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(if sidebar { 770. } else { 450. }), px(420.))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.to_owned().into()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn main() {
    application().run(|cx: &mut App| {
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let projects = cx.new(|_| sample_projects());
        let open_project = None;
        cx.open_window(options(env!("CARGO_PKG_NAME"), true, cx), move |_, cx| {
            cx.new(|cx| View::new(projects, 0, true, open_project, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
