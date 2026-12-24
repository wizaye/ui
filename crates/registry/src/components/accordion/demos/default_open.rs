gpui::div().w_full().max_w(gpui::px(380.)).px_4().child(
    Accordion::new("settings")
        .default_open("theme")
        .item("theme", "Appearance", "Follow the system theme.")
        .item("language", "Language", "English"),
)
