{
    let setting = window.use_state(cx, |_, _| true);
    let checked = *setting.read(cx);
    Switch::new("sync", "Sync changes", checked).small()
        .on_change(move |checked, _, cx| setting.write(cx, *checked))
}
