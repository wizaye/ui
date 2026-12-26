gpui::div().flex().children(
    ["Day", "Week", "Month"]
        .into_iter()
        .enumerate()
        .map(|(index, label)| {
            Button::new(label, label)
                .variant(ButtonVariant::Outline)
                .joined(index > 0, index < 2)
        }),
)
