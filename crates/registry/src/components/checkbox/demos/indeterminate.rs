{
    let files = window.use_state(cx, |_, _| [true, false]);
    let [first, second] = *files.read(cx);
    let all = files.clone();
    gpui::div().flex().flex_col().gap_1()
        .child(Checkbox::new("all", "Select all", first && second)
            .indeterminate(first != second)
            .on_change(move |checked, _, cx| {
                all.update(cx, |values, cx| {
                    values.fill(*checked);
                    cx.notify();
                });
            }))
        .children(["README.md", "Cargo.toml"].into_iter().enumerate().map(|(i, name)| {
            let files = files.clone();
            let selected = files.read(cx)[i];
            gpui::div().pl_6().child(Checkbox::new(name, name, selected)
                .on_change(move |checked, _, cx| {
                    files.update(cx, |values, cx| {
                        values[i] = *checked;
                        cx.notify();
                    });
                }))
        }))
}
