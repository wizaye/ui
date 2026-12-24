Button::new("draft", "Save draft")
    .variant(ButtonVariant::Secondary)
    .on_click(|_, _, _| println!("Draft saved"))
