{
    let email = window.use_state(cx, |_, cx| TextInput::new(cx).default_value("sam@").invalid(true));
    gpui::div().w(gpui::px(260.)).flex().flex_col().gap_2()
        .child(email)
        .child("Enter a complete email address.")
}
