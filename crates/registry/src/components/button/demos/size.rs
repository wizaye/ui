gpui::div()
    .flex()
    .flex_wrap()
    .items_center()
    .justify_center()
    .gap_3()
    .children(
        [
            ("XS", ButtonSize::ExtraSmall),
            ("Small", ButtonSize::Small),
            ("Default", ButtonSize::Medium),
            ("Large", ButtonSize::Large),
        ]
        .into_iter()
        .map(|(label, size)| {
            let outline = |id| {
                Button::new(id, label)
                    .size(size)
                    .variant(ButtonVariant::Outline)
            };
            gpui::div()
                .flex()
                .gap_2()
                .child(outline((label, 0usize)))
                .child(outline((label, 1usize)).icon_only(arrow_up()))
        }),
    )
