{
    use gpui::{PathBuilder, canvas, point, px};
    let start = window.use_state(cx, |_, cx| cx.background_executor().now());
    let spinner = canvas(
        |_, _, _| (),
        move |bounds, _, window, cx| {
            let angle = cx
                .background_executor()
                .now()
                .duration_since(*start.read(cx))
                .as_secs_f32()
                * std::f32::consts::TAU;
            let mut path = PathBuilder::stroke(px(1.5));
            for step in 0..=24 {
                let (sin, cos) = (angle + step as f32 * 0.2).sin_cos();
                let p = bounds.center() + point(px(6. * cos), px(6. * sin));
                if step == 0 {
                    path.move_to(p);
                } else {
                    path.line_to(p);
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, window.text_style().color);
            }
            window.request_animation_frame();
        },
    )
    .size(px(16.))
    .flex_none();

    Button::new("saving", "Saving")
        .leading(spinner)
        .disabled(true)
}
