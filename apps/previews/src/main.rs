#![cfg_attr(target_family = "wasm", no_main)]

#[cfg(target_family = "wasm")]
mod theme_sync;

use gpui_ui_registry::EXAMPLES;

#[cfg(not(target_family = "wasm"))]
fn main() {
    gpui_platform::application().run(|cx| gpui_ui_registry::open_example(EXAMPLES[0], cx));
}

#[cfg(target_family = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() -> Result<(), wasm_bindgen::JsValue> {
    gpui_platform::web_init();
    let query = web_sys::window().unwrap().location().search()?;
    let name = web_sys::UrlSearchParams::new_with_str(&query)?
        .get("component")
        .unwrap_or_else(|| EXAMPLES[0].into());
    if !EXAMPLES.contains(&name.as_str()) {
        return Err("Unknown component".into());
    }
    gpui_platform::single_threaded_web().run(move |cx: &mut gpui::App| {
        use std::borrow::Cow;
        let mut fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(gpui_ui_registry::GEIST),
            Cow::Borrowed(gpui_ui_registry::GEIST_MEDIUM),
        ];
        if name == "block_dashboard" {
            fonts.push(Cow::Borrowed(gpui_ui_registry::GEIST_MONO));
        }
        if name.ends_with("/rtl") {
            fonts.push(Cow::Borrowed(include_bytes!("../fonts/NotoSansArabic.ttf")));
        }
        cx.text_system()
            .add_fonts(fonts)
            .expect("could not load preview fonts");
        theme_sync::connect(cx);
        gpui_ui_registry::open_example_with(&name, cx, theme_sync::first_frame);
    });
    Ok(())
}
