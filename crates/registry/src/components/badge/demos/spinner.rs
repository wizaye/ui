{
    use crate::primitives::motion::spinner;

    gpui::div()
        .flex()
        .gap_2()
        .child(
            Badge::new("Deleting")
                .variant(BadgeVariant::Destructive)
                .leading(spinner(12., window, cx)),
        )
        .child(
            Badge::new("Generating")
                .variant(BadgeVariant::Secondary)
                .trailing(spinner(12., window, cx)),
        )
}
