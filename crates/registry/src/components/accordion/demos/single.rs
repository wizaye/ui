gpui::div().w_full().max_w(gpui::px(380.)).px_4().child(
    Accordion::new("delivery")
        .item("pickup", "Store pickup", "Ready within two hours.")
        .item("shipping", "Standard shipping", "Arrives in three to five days."),
)
