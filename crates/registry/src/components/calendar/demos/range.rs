{
    use chrono::{Datelike, Duration, Local};

    let start = Local::now().date_naive().with_day(12).unwrap();
    let range = window.use_state(cx, |_, _| {
        DateRange::new(Some(start), Some(start + Duration::days(30)))
    });
    let value = *range.read(cx);

    Calendar::new("stay")
        .months(2)
        .range(value)
        .on_range_change(move |next, _, cx| range.write(cx, next))
}
