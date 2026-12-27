use gpui::App;
use gpui_ui_registry::primitives::theme::Theme;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::MessageEvent;

// Only the preview host knows about the docs. The component uses GPUI globals.
pub fn connect(cx: &mut App) {
    let window = web_sys::window().unwrap();
    let Some(parent) = window.parent().ok().flatten().filter(|p| p != &window) else {
        return;
    };
    // The same-origin iframe element lets the host handle a toggle in the
    // current input turn, before the browser can paint a mismatched frame.
    let Ok(Some(frame)) = window.frame_element() else {
        return;
    };
    let origin = window.location().origin().unwrap();
    let last_host_mode = Rc::new(Cell::new(None));
    let receive = Closure::<dyn Fn(MessageEvent)>::new({
        let app = cx.to_async();
        let parent = parent.clone();
        let origin = origin.clone();
        let last_host_mode = last_host_mode.clone();
        move |event: MessageEvent| {
            if event.origin() != origin || event.source().as_ref() != Some(parent.as_ref()) {
                return;
            }
            if let Ok(bytes) = event.data().dyn_into::<js_sys::Uint8Array>() {
                if bytes.length() <= 1_000_000 {
                    app.update(|cx| {
                        let _ = cx
                            .text_system()
                            .add_fonts(vec![std::borrow::Cow::Owned(bytes.to_vec())]);
                    });
                }
                return;
            }
            let data = event.data().as_string();
            if let Some(config) = data.as_deref().and_then(|s| s.strip_prefix("gpui:design:")) {
                if let Some(style) = dashboard_style(config) {
                    app.update(|cx| {
                        cx.set_global(style);
                        cx.refresh_windows();
                    });
                }
                return;
            }
            let mode = match data.as_deref() {
                Some("gpui:light") => Theme::Light,
                Some("gpui:dark") => Theme::Dark,
                _ => return,
            };
            last_host_mode.set(Some(mode));
            app.update(|cx| mode.set(cx));
        }
    });
    window
        .add_event_listener_with_callback("message", receive.as_ref().unchecked_ref())
        .unwrap();
    // The listener lives for the lifetime of this iframe.
    receive.forget();
    let _ = parent.post_message(&"gpui:ready".into(), &origin);
    cx.observe_global::<Theme>(move |cx| {
        let mode = Theme::current(cx);
        // Do not echo a resolved system theme back as an explicit preference.
        if last_host_mode.replace(Some(mode)) != Some(mode) {
            let message = match mode {
                Theme::Light => "gpui:light",
                Theme::Dark => "gpui:dark",
            };
            if let Ok(event) = web_sys::Event::new(message) {
                let _ = frame.dispatch_event(&event);
            }
        }
    })
    .detach();
}

pub fn first_frame() {
    let window = web_sys::window().unwrap();
    if let Ok(Some(parent)) = window.parent() {
        let _ = parent.post_message(&"gpui:painted".into(), &window.location().origin().unwrap());
    }
}

fn dashboard_style(
    config: &str,
) -> Option<gpui_ui_registry::components::block_dashboard::DashboardStyle> {
    let mut values = config.split(',');
    let family = values.next()?;
    let &(_, font) = gpui_ui_registry::FONT_NAMES
        .iter()
        .find(|(_, name)| *name == family)?;
    let accent = u32::from_str_radix(values.next()?, 16).ok()?;
    let radius = values.next()?.parse::<u8>().ok()?.min(24) as f32;
    let spacing = values.next()?.parse::<u8>().ok()?.clamp(10, 20) as f32;
    let bars = values.next()? == "bar";
    Some(
        gpui_ui_registry::components::block_dashboard::DashboardStyle {
            font,
            accent,
            radius,
            spacing,
            bars,
        },
    )
}
