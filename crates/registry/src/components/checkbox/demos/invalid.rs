{
    let value = window.use_state(cx, |_, _| false);
    let checked = *value.read(cx);
    gpui::div()
        .w_full()
        .max_w(gpui::px(340.))
        .px_3()
        .flex()
        .justify_center()
        .child(
            Checkbox::new("setting", "Accept the terms", checked)
                .invalid(!checked)
                .on_change(move |next, _, cx| value.write(cx, *next)),
        )
}
