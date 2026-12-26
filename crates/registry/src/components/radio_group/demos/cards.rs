{
    let choice = window.use_state(cx, |_, _| Some(0));
    let current = *choice.read(cx);
    gpui::div().w(gpui::px(280.)).child(
        RadioGroup::new("delivery", current).cards(true)
            .option_with_description("Standard", "Arrives in 3 to 5 days")
            .option_with_description("Express", "Arrives tomorrow")
            .on_change(move |index, _, cx| choice.write(cx, Some(*index))),
    )
}
