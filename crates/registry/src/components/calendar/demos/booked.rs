{
    use chrono::Datelike;

    Calendar::new("availability")
        .booked(|day| matches!(day.day(), 3 | 4 | 12 | 18 | 19 | 24))
}
