gpui::div()
    .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Arabic"))
    .child(
        Button::new("upload-rtl", "رفع ملف")
            .variant(ButtonVariant::Outline)
            .trailing(arrow_up()),
    )
