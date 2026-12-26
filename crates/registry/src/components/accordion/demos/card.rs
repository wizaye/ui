gpui::div()
    .w_full()
    .max_w(gpui::px(416.))
    .px_4()
    .min_h(gpui::px(292.))
    .child(
        gpui::div()
            .border_1()
            .border_color(
                crate::primitives::theme::Theme::current(cx)
                    .palette()
                    .border,
            )
            .rounded_xl()
            .p_5()
            .text_color(
                crate::primitives::theme::Theme::current(cx)
                    .palette()
                    .foreground,
            )
            .child(
                gpui::div()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .mb_3()
                    .child("Account settings"),
            )
            .child(
                Accordion::new("card")
                    .default_open("profile")
                    .item(
                        "profile",
                        "Profile",
                        "Edit your name, photo and public bio.",
                    )
                    .item(
                        "security",
                        "Security",
                        "Review active sessions and sign-in methods.",
                    )
                    .item(
                        "billing",
                        "Billing",
                        "Update your payment method and download invoices.",
                    ),
            ),
    )
