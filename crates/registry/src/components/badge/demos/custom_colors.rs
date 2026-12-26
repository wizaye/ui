{
    use crate::primitives::theme::Theme;
    use gpui::rgb;

    let dark = Theme::current(cx) == Theme::Dark;
    let status = |label: &'static str, light, shade| {
        let (bg, text) = if dark { (shade, light) } else { (light, shade) };
        Badge::new(label).colors(rgb(bg), rgb(text))
    };

    gpui::div()
        .flex()
        .gap_2()
        .child(status("Online", 0xdcfce7, 0x166534))
        .child(status("Pending", 0xfef3c7, 0x92400e))
        .child(status("Review", 0xe0f2fe, 0x075985))
        .child(status("Beta", 0xf3e8ff, 0x6b21a8))
}
