gpui::div()
    .w_full()
    .max_w(gpui::px(416.))
    .px_4()
    .min_h(gpui::px(228.))
    .child(
        Accordion::new("borders")
            .bordered()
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
    )
