gpui::div()
    .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Arabic"))
    .child(
        Calendar::new("arabic")
            .arabic()
            .default_selected(chrono::Local::now().date_naive()),
    )
