{
    let count = window.use_state(cx, |_, _| 0_u32);
    Button::new("increment", format!("Clicks: {}", count.read(cx)))
        .on_click(move |_, _, cx| {
            count.update(cx, |value, cx| {
                *value += 1;
                cx.notify();
            });
        })
}
