{
    use crate::components::button::{Button, ButtonSize, ButtonVariant};
    use chrono::{Duration, Local};

    let today = Local::now().date_naive();
    let date = window.use_state(cx, |_, _| today);
    let month = window.use_state(cx, |_, _| today);
    let calendar = Calendar::new("schedule")
        .month(*month.read(cx))
        .selected(Some(*date.read(cx)))
        .on_month_change({
            let month = month.clone();
            move |next, _, cx| month.write(cx, next)
        })
        .on_select({
            let date = date.clone();
            move |day, _, cx| date.write(cx, day)
        });

    let choices = [("Today", 0), ("Tomorrow", 1), ("In a week", 7)];
    gpui::div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(calendar)
        .child(gpui::div().flex().gap_1().children(choices.map(|(label, days)| {
            let month = month.clone();
            let date = date.clone();
            Button::new(label, label)
                .size(ButtonSize::ExtraSmall)
                .variant(ButtonVariant::Outline)
                .on_click(move |_, _, cx| {
                    let day = today + Duration::days(days);
                    month.write(cx, day);
                    date.write(cx, day);
                })
        })))
}
