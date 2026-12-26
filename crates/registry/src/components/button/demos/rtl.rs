gpui::div()
    .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Hebrew"))
    .child(
        Button::new("upload-rtl", "העלאה")
            .variant(ButtonVariant::Outline)
            .trailing(arrow_up()),
    )
