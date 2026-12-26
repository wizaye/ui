{
    use crate::components::button::{Button, ButtonSize, ButtonVariant};
    use chrono::Local;

    let date = window.use_state(cx, |_, _| Local::now().date_naive());
    let hour = window.use_state(cx, |_, _| 10);
    let chosen = *hour.read(cx);
    let day = *date.read(cx);
    let appointment = day.and_hms_opt(chosen, 0, 0).unwrap();

    gpui::div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .text_sm()
        .text_color(crate::primitives::theme::Theme::current(cx).palette().foreground)
        .child(Calendar::new("day").selected(Some(day)).on_select(move |next, _, cx| {
            date.write(cx, next);
        }))
        .child(gpui::div().flex().gap_1().children([9, 10, 11, 12].map(|slot| {
            let hour = hour.clone();
            Button::new(("slot", slot as usize), format!("{slot:02}:00"))
                .size(ButtonSize::ExtraSmall)
                .variant(if chosen == slot { ButtonVariant::Primary } else { ButtonVariant::Outline })
                .on_click(move |_, _, cx| hour.write(cx, slot))
        })))
        .child(appointment.format("%b %-d, %Y at %H:%M").to_string())
}
