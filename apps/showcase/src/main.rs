use gpui::App;
use gpui_ui_registry::{EXAMPLES, open_example};

fn main() {
    let name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| EXAMPLES[0].into());
    if !EXAMPLES.contains(&name.as_str()) {
        eprintln!("Choose one of: {}", EXAMPLES.join(", "));
        std::process::exit(1);
    }
    gpui_platform::application().run(move |cx: &mut App| {
        cx.observe_keystrokes(|event, window, cx| {
            let key = &event.keystroke;
            let mut modifiers = key.modifiers;
            modifiers.shift = false;
            if key.key == "tab" && !modifiers.modified() {
                if key.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
            }
        })
        .detach();
        open_example(&name, cx);
    });
}
