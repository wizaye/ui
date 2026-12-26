{
    let selected = window.use_state(cx, |_, _| None::<chrono::NaiveDate>);
    let date = *selected.read(cx);
    gpui::div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .text_sm()
        .text_color(crate::primitives::theme::Theme::current(cx).palette().foreground)
        .child(
            Calendar::new("booking")
                .selected(date)
                .on_select(move |day, _, cx| selected.write(cx, Some(day))),
        )
        .child(date.map_or_else(
            || "Choose a date".to_string(),
            |day| day.format("%A, %B %-d").to_string(),
        ))
}
