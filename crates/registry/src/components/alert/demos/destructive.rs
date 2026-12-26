gpui::div().w_full().max_w(gpui::px(380.)).px_3().child(
    Alert::new("Upload failed")
        .variant(AlertVariant::Destructive)
        .icon(AlertIcon::CircleAlert)
        .description("Check your connection and try again."),
)
