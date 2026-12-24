Button::new("publish", "Publish")
    .disabled(true)
    .on_click(|_, _, _| println!("Published"))
