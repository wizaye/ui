gpui::div().w_full().max_w(gpui::px(380.)).px_4().child(
    Accordion::new("plans")
        .multiple(true)
        .item("personal", "Personal", "One workspace for private projects.")
        .item("team", "Team", "Shared projects and team permissions."),
)
