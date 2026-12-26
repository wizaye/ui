{
    let range = window.use_state(cx, |_, _| vec![20., 75.]);
    let values = range.read(cx).clone();
    gpui::div().w(gpui::px(260.)).flex().flex_col().gap_3()
        .child(format!("${:.0} – ${:.0}", values[0], values[1]))
        .child(Slider::new("price", values[0]).values(values).step(5.)
            .on_values_change(move |next, _, cx| range.write(cx, next.clone())))
}
