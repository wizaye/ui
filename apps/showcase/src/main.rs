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
        open_example(&name, cx);
    });
}
