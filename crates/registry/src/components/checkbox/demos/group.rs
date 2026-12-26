{
    let channels = window.use_state(cx, |_, _| [true, false, true]);
    gpui::div()
        .flex()
        .flex_col()
        .gap_3()
        .children(["Email", "Desktop", "Mobile"].into_iter().enumerate().map(|(i, name)| {
            let channels = channels.clone();
            let enabled = channels.read(cx)[i];
            Checkbox::new(name, name, enabled)
                .label_weight(gpui::FontWeight::NORMAL)
                .on_change(move |next, _, cx| {
                    channels.update(cx, |values, cx| {
                        values[i] = *next;
                        cx.notify();
                    });
                })
        }))
}
