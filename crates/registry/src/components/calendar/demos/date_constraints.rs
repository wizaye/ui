Calendar::new("calendar-date-constraints")
    .min_date(chrono::Local::now().date_naive())
    .max_date(chrono::Local::now().date_naive() + chrono::Duration::days(14))
