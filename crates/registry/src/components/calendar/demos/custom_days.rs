{
    use chrono::Datelike;

    Calendar::new("rates")
        .cell_size(gpui::px(40.))
        .padding(gpui::px(10.))
        .day_note(|day| {
            let price = if day.weekday().number_from_monday() > 5 { 95 } else { 72 };
            Some(format!("${price}"))
        })
}
