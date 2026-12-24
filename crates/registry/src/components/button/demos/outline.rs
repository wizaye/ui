Button::new("cancel", "Cancel")
    .variant(ButtonVariant::Outline)
    .on_click(|_, _, _| println!("Cancelled"))
