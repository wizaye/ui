Calendar::new("calendar-disabled-dates").disabled(|date| {
    matches!(
        chrono::Datelike::weekday(&date),
        chrono::Weekday::Sat | chrono::Weekday::Sun
    )
})
