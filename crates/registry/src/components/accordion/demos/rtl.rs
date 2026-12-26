gpui::div()
    .w_full()
    .max_w(gpui::px(416.))
    .px_4()
    .min_h(gpui::px(204.))
    .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Hebrew"))
    .child(
        Accordion::new("rtl")
            .rtl()
            .default_open("profile")
            .item("profile", "פרופיל", "עדכון השם ותמונת הפרופיל")
            .item("security", "אבטחה", "ניהול אמצעי כניסה")
            .item("billing", "חיוב", "הורדת חשבוניות"),
    )
