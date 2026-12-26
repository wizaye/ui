{
    use crate::primitives::motion::spinner;

    Button::new("saving", "Saving")
        .leading(spinner(16., window, cx))
        .disabled(true)
}
