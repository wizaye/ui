{
    let value = window.use_state(cx, |_, _| 25_f32);
    let percent = *value.read(cx);
    gpui::div()
        .id("upload-steps")
        .w_full()
        .max_w(gpui::px(368.))
        .p_4()
        .role(gpui::Role::Button)
        .aria_label("Advance upload by 25 percent or restart")
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .focus_visible(|s| s.underline())
        .child(Progress::new("upload", "Uploading files", percent).show_label())
        .on_click(move |_, _, cx| {
            value.write(cx, if percent >= 100. { 0. } else { percent + 25. });
        })
}
