gpui::div().flex().items_center().gap_2().children(
    [
        ("Small", ButtonSize::Small),
        ("Medium", ButtonSize::Medium),
        ("Large", ButtonSize::Large),
    ]
    .into_iter()
    .map(|(label, size)| {
        Button::new(label, label)
            .size(size)
            .variant(ButtonVariant::Outline)
            .on_click(move |_, _, _| println!("{label}"))
    }),
)
