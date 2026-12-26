{
    let value = window.use_state(cx, |_, _| false);
    let checked = *value.read(cx);
    gpui::div()
        .w_full()
        .max_w(gpui::px(340.))
        .px_3()
        .flex()
        .justify_center()
        .when(cfg!(target_family = "wasm"), |s| s.font_family("Noto Sans Arabic"))
        .child(
            Checkbox::new("setting", "تفعيل الإشعارات", checked)
                .rtl()
                .on_change(move |next, _, cx| value.write(cx, *next)),
        )
}
