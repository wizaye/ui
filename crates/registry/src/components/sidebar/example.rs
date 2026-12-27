use gpui::{
    App, Context, Div, FontWeight, SharedString, Stateful, Window, div, prelude::*, px, svg,
};

use crate::components::dropdown_menu::{DropdownMenu, MenuItem};
use crate::components::popover::{Align, Side};
use crate::components::sidebar::{Sidebar, SidebarGroup, SidebarMenuButton, SidebarTrigger};
use crate::primitives::icons::{
    AUDIO_WAVEFORM, BADGE_CHECK, BELL, BOOK_OPEN, BOT, CHART_PIE, CHEVRONS_UP_DOWN, COMMAND,
    CREDIT_CARD, ELLIPSIS, FRAME, GALLERY_VERTICAL_END, LOG_OUT, MAP, PLUS, SETTINGS_2, SPARKLES,
    SQUARE_TERMINAL,
};
use crate::primitives::theme::ActiveTheme;

const TEAMS: [(&str, &[u8], &str); 3] = [
    ("Acme Inc", GALLERY_VERTICAL_END, "Enterprise"),
    ("Acme Corp.", AUDIO_WAVEFORM, "Startup"),
    ("Evil Corp.", COMMAND, "Free"),
];

const PLATFORM: [(&str, &[u8], &[&str]); 4] = [
    (
        "Playground",
        SQUARE_TERMINAL,
        &["History", "Starred", "Settings"],
    ),
    ("Models", BOT, &["Genesis", "Explorer", "Quantum"]),
    (
        "Documentation",
        BOOK_OPEN,
        &["Introduction", "Get Started", "Tutorials", "Changelog"],
    ),
    (
        "Settings",
        SETTINGS_2,
        &["General", "Team", "Billing", "Limits"],
    ),
];
const PROJECTS: [(&str, &[u8]); 3] = [
    ("Design Engineering", FRAME),
    ("Sales & Marketing", CHART_PIE),
    ("Travel", MAP),
];

const USER: (&str, &str) = ("Alex Morgan", "alex@example.com");

#[derive(Default)]
pub struct View {
    collapsed: bool,
    team: usize,
    teams_open: bool,
    account_open: bool,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let collapsed = self.collapsed;

            let team = self.team;
            let (name, logo, plan) = TEAMS[team];
            let teams = TEAMS
                .iter()
                .enumerate()
                .fold(
                    DropdownMenu::new("teams", self.teams_open)
                        .full_width(true)
                        .side(Side::Right)
                        .width(px(239.0))
                        .label("Teams")
                        .trigger(large_row(
                            "team",
                            tile(logo, cx),
                            name.into(),
                            plan.into(),
                            collapsed,
                            cx,
                        ))
                        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                            this.teams_open = *open;
                            cx.notify();
                        })),
                    |menu, (ix, (name, logo, _))| {
                        menu.item(
                            MenuItem::new(*name)
                                .icon(
                                    svg()
                                        .data(*logo)
                                        .size(px(14.0))
                                        .text_color(cx.theme().foreground),
                                )
                                .shortcut(format!("⌘{}", ix + 1))
                                .on_select(cx.listener(move |this, _, _, cx| {
                                    this.team = ix;
                                    this.teams_open = false;
                                    cx.notify();
                                })),
                        )
                    },
                )
                .separator()
                .item(
                    MenuItem::new("Add team").icon(
                        svg()
                            .data(PLUS)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                );

            let platform = PLATFORM.iter().enumerate().fold(
                SidebarGroup::new().label("Platform"),
                |group, (ix, (name, icon, pages))| {
                    let row = pages.iter().enumerate().fold(
                        SidebarMenuButton::new(("platform", ix), *name)
                            .icon(icon)
                            .collapsible(ix == 0),
                        |row, (page_ix, page)| {
                            row.item(SidebarMenuButton::new(
                                ("platform-page", ix * 10 + page_ix),
                                *page,
                            ))
                        },
                    );
                    group.button(row)
                },
            );
            let mut sidebar = Sidebar::new("sidebar", collapsed)
                .header_child(teams)
                .group(platform);

            if !collapsed {
                let projects = PROJECTS
                    .iter()
                    .enumerate()
                    .fold(
                        SidebarGroup::new().label("Projects"),
                        |group, (ix, (name, icon))| {
                            group.button(SidebarMenuButton::new(("project", ix), *name).icon(icon))
                        },
                    )
                    .button(
                        SidebarMenuButton::new("more-projects", "More")
                            .icon(ELLIPSIS)
                            .dimmed(),
                    );
                sidebar = sidebar.group(projects);
            }

            let account = DropdownMenu::new("account-menu", self.account_open)
                .full_width(true)
                .side(Side::Right)
                .align(Align::End)
                .width(px(239.0))
                .trigger(large_row(
                    "account",
                    avatar(cx),
                    USER.0.into(),
                    USER.1.into(),
                    collapsed,
                    cx,
                ))
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.account_open = *open;
                    cx.notify();
                }))
                .label(format!("{} · {}", USER.0, USER.1))
                .separator()
                .item(
                    MenuItem::new("Upgrade to Pro").icon(
                        svg()
                            .data(SPARKLES)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                )
                .separator()
                .item(
                    MenuItem::new("Account").icon(
                        svg()
                            .data(BADGE_CHECK)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                )
                .item(
                    MenuItem::new("Billing").icon(
                        svg()
                            .data(CREDIT_CARD)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                )
                .item(
                    MenuItem::new("Notifications").icon(
                        svg()
                            .data(BELL)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                )
                .separator()
                .item(
                    MenuItem::new("Log out").icon(
                        svg()
                            .data(LOG_OUT)
                            .size(px(16.0))
                            .text_color(cx.theme().foreground),
                    ),
                );
            let sidebar = sidebar.footer_child(account);

            let trigger = SidebarTrigger::new("toggle").on_click(cx.listener(|this, _, _, cx| {
                this.collapsed = !this.collapsed;
                cx.notify();
            }));
            let theme = cx.theme();
            let (bg, fg) = (theme.background, theme.foreground);
            div()
                .size_full()
                .flex()
                .bg(bg)
                .text_color(fg)
                .child(sidebar)
                .child(page(trigger, collapsed, cx))
        };

        gpui::div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .px_3()
            .bg(palette.background)
            .text_color(palette.foreground)
            .when(cfg!(target_family = "wasm"), |s| s.font_family("Geist"))
            .child(content)
    }
}

fn tile(logo: &'static [u8], cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded(theme.radius)
        .bg(theme.primary)
        .child(
            svg()
                .data(logo)
                .size(px(16.0))
                .text_color(theme.primary_foreground),
        )
}

fn avatar(cx: &App) -> Div {
    let theme = cx.theme();
    let (muted, radius) = (theme.muted, theme.radius);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded(radius)
        .bg(muted)
        .text_sm()
        .child(div().child("AM"))
}

fn large_row(
    id: &'static str,
    leading: Div,
    title: SharedString,
    subtitle: SharedString,
    collapsed: bool,
    cx: &App,
) -> Stateful<Div> {
    let theme = cx.theme();
    let (accent, fg, radius) = (theme.accent, theme.foreground, theme.radius);
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .overflow_hidden()
        .rounded(radius - px(2.0))
        .text_sm()
        .text_color(fg)
        .cursor_pointer()
        .hover(move |style| style.bg(accent))
        .map(|this| {
            if collapsed {
                this.size(px(32.0))
            } else {
                this.w_full().h(px(48.0)).p_2()
            }
        })
        .child(leading)
        .when(!collapsed, |this| {
            this.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .line_height(px(17.5))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .line_height(px(15.0))
                            .child(subtitle),
                    ),
            )
            .child(
                svg()
                    .data(CHEVRONS_UP_DOWN)
                    .flex_none()
                    .size(px(16.0))
                    .text_color(fg),
            )
        })
}

fn page(trigger: impl IntoElement, collapsed: bool, _cx: &App) -> Div {
    div().flex_1().min_w_0().flex().flex_col().child(
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(if collapsed { 48.0 } else { 64.0 }))
            .px_4()
            .child(div().ml(px(-4.0)).child(trigger)),
    )
}

// MIT License
//
// Copyright (c) 2026 hyuskui
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
