Button::new("docs", "Read the GPUI docs")
    .variant(ButtonVariant::Link)
    .on_click(|_, _, cx| cx.open_url("https://gpui.rs/docs/"))
