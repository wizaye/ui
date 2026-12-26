{
    let styles = window.use_state(cx, |_, _| vec![0usize]);
    let selected = styles.read(cx).clone();
    ToggleGroup::new("styles", ToggleGroupMode::Multiple)
        .item("Bold").item("Italic").item("Underline")
        .selected(selected)
        .on_change(move |next, _, cx| styles.write(cx, next.clone()))
}
