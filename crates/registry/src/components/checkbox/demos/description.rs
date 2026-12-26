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
            Checkbox::new("setting", "Release notes", checked)
                .description("Send me a summary after each release.")
                .on_change(move |next, _, cx| value.write(cx, *next)),
        )
}
