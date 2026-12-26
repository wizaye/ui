gpui::div().w_full().max_w(gpui::px(320.)).px_4()
    .child(Progress::new("upload", "Uploading files", 72.).show_label())
