Button::new("delete", "Delete project")
    .variant(ButtonVariant::Destructive)
    .on_click(|_, _, _| println!("Request confirmation"))
