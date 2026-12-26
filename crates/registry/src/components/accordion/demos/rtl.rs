gpui::div()
    .w_full()
    .max_w(gpui::px(416.))
    .px_4()
    .min_h(gpui::px(204.))
    .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Arabic"))
    .child(
        Accordion::new("rtl")
            .rtl()
            .default_open("profile")
            .item("profile", "الملف الشخصي", "حدّث اسمك وصورة ملفك الشخصي.")
            .item("security", "الأمان", "أدر طرق تسجيل الدخول.")
            .item("billing", "الفواتير", "نزّل فواتيرك السابقة."),
    )
