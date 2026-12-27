use crate::components::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::primitives::{icons::*, theme::ActiveTheme};
use gpui::{Context, FontWeight, Window, div, prelude::*, px};

#[derive(Default)]
pub struct Mailbox {
    collapsed: bool,
    selected: usize,
}

impl Render for Mailbox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let narrow = window.viewport_size().width < px(620.);
        let collapsed = self.collapsed || narrow;
        let folders = [
            (
                "Inbox",
                INBOX,
                ["Design review", "Onboarding notes", "Weekly digest"],
            ),
            (
                "Projects",
                FOLDER,
                ["Orbit launch", "Roadmap updates", "New brand assets"],
            ),
            (
                "Archive",
                LAYERS,
                ["Team offsite", "Workshop recap", "Release checklist"],
            ),
        ];
        let group = folders.iter().enumerate().fold(
            SidebarGroup::new().label("Mailbox"),
            |g, (i, (title, glyph, _))| {
                g.button(
                    SidebarMenuButton::new(("folder", i), *title)
                        .icon(glyph)
                        .active(self.selected == i)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.selected = i;
                            cx.notify();
                        })),
                )
            },
        );
        let (title, _, messages) = folders[self.selected];
        div()
            .size_full()
            .flex()
            .bg(t.background)
            .text_color(t.foreground)
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .child(
                Sidebar::new("mail", collapsed)
                    .header(SidebarMenuButton::new("account", "Orbit Mail").icon(COMMAND))
                    .group(group),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(56.))
                            .px_4()
                            .border_b_1()
                            .border_color(t.border)
                            .flex()
                            .items_center()
                            .gap_3()
                            .when(!narrow, |el| {
                                el.child(SidebarTrigger::new("collapse").on_click(cx.listener(
                                    |view, _, _, cx| {
                                        view.collapsed = !view.collapsed;
                                        cx.notify();
                                    },
                                )))
                            })
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(title)),
                    )
                    .children(messages.into_iter().enumerate().map(|(i, subject)| {
                        div()
                            .p_5()
                            .border_b_1()
                            .border_color(t.border)
                            .flex()
                            .flex_col()
                            .gap_1()
                            .text_sm()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.muted_foreground)
                                    .child(["Alex Morgan", "Sam Rivera", "Jamie Park"][i]),
                            )
                            .child(div().font_weight(FontWeight::MEDIUM).child(subject))
                    })),
            )
    }
}
