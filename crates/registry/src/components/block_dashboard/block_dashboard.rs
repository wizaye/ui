use crate::components::chart::{Chart, ChartKind, ChartSeries};
use crate::primitives::{icons::*, theme::Theme};
use gpui::{Context, FontWeight, Hsla, Window, div, prelude::*, px, rgb};

pub use crate::primitives::theme::Design as DashboardStyle;

#[derive(Default)]
pub struct Dashboard {
    collapsed: bool,
    section: usize,
    week: bool,
    reverse: bool,
}

impl Render for Dashboard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let style = cx
            .try_global::<DashboardStyle>()
            .copied()
            .unwrap_or_default();
        let t = Theme::current(cx).palette();
        let icon = |data| crate::components::icon::Icon::new(data).text_color(t.foreground);
        let accent: Hsla = rgb(style.accent).into();
        let w = window.viewport_size().width;
        let small = w < px(640.);
        let wide = w >= px(920.);
        let side = wide && !self.collapsed;
        let pad = px(if small { 12. } else { style.spacing });
        let radius = px(style.radius);
        let rtl = crate::primitives::theme::Controls::current(cx).rtl;
        let row = || {
            div()
                .flex()
                .when(rtl, |d| d.flex_row_reverse())
                .items_center()
                .gap(px(8.))
        };
        let col = || div().flex().flex_col();
        let panel = || {
            col()
                .rounded(radius)
                .border_1()
                .border_color(t.border)
                .bg(t.background)
                .p(pad)
                .gap(px(6.))
        };
        let muted = |s: &'static str| div().text_size(px(12.)).text_color(t.muted).child(s);
        let pages = [
            ("Overview", LAYOUT_GRID),
            ("Traffic", CHART_PIE),
            ("Projects", FOLDER),
        ];
        let nav = col()
            .flex_none()
            .w(px(if side { 198. } else { 54. }))
            .p(px(10.))
            .gap(px(4.))
            .bg(t.surface)
            .border_r_1()
            .border_color(t.border)
            .child(
                row()
                    .h(px(38.))
                    .mb(px(14.))
                    .px(px(8.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(icon(COMMAND))
                    .when(side, |r| r.child("Orbit Studio")),
            )
            .children(pages.into_iter().enumerate().map(|(i, (title, glyph))| {
                row()
                    .id(("page", i))
                    .h(px(34.))
                    .px(px(8.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(self.section == i, |r| r.bg(t.secondary))
                    .hover(|r| r.bg(t.hover))
                    .on_click(cx.listener(move |v, _, _, cx| {
                        v.section = i;
                        cx.notify();
                    }))
                    .child(icon(glyph))
                    .when(side, |r| r.child(title))
            }))
            .child(div().flex_1())
            .child(
                row()
                    .px(px(4.))
                    .child(
                        row()
                            .size(px(26.))
                            .rounded_full()
                            .justify_center()
                            .bg(t.secondary)
                            .text_size(px(11.))
                            .child("JD"),
                    )
                    .when(side, |r| r.child("Jordan Davis")),
            );
        let cards = [
            ("Total revenue", "$12,450", "+12.5%"),
            ("Customers", "1,235", "+6.2%"),
            ("Active accounts", "8,942", "+18.4%"),
            ("Growth rate", "4.5%", "+2.1%"),
        ];
        let visits = [
            24., 55., 36., 58., 46., 52., 32., 44., 28., 61., 50., 67., 41., 44., 66., 51., 60.,
            83., 52., 64., 45., 66., 47., 71., 65., 90., 54., 76., 59., 84.,
        ];
        let start = if self.week { 23 } else { 0 };
        let data = &visits[start..];
        let chart = Chart::new(
            "traffic",
            if style.bars {
                ChartKind::Bar
            } else {
                ChartKind::Area
            },
        )
        .categories((start + 1..=30).map(|i| format!("Jun {i}")))
        .series(ChartSeries::new("Desktop", data.iter().map(|x| x * 38.)).color(accent))
        .series(
            ChartSeries::new(
                "Mobile",
                data.iter()
                    .enumerate()
                    .map(|(i, x)| x * (12. + (i % 3) as f64 * 6.)),
            )
            .color(accent.opacity(0.55)),
        )
        .legend(false)
        .y_axis(false)
        .x_label_every(if self.week {
            2
        } else if small {
            8
        } else {
            4
        })
        .bar_radius(px(3.))
        .height(px(if self.section == 1 { 330. } else { 150. }));
        let projects = [
            ("Website redesign", "In review", "Maya Chen"),
            ("Desktop release", "In progress", "Alex Morgan"),
            ("Icon library", "Complete", "Sam Rivera"),
            ("Launch notes", "In review", "Jordan Davis"),
            ("Documentation", "Complete", "Jamie Park"),
        ];
        let mut rows = projects.to_vec();
        rows.sort_by_key(|row| row.0);
        if self.reverse {
            rows.reverse();
        }
        let table = col()
            .border_1()
            .border_color(t.border)
            .rounded(radius)
            .overflow_hidden()
            .child(
                row()
                    .id("sort")
                    .cursor_pointer()
                    .bg(t.surface)
                    .px(pad)
                    .h(px(34.))
                    .font_weight(FontWeight::MEDIUM)
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.reverse = !v.reverse;
                        cx.notify();
                    }))
                    .child(row().flex_1().child("Project").child(
                        icon(if self.reverse { ARROW_DOWN } else { ARROW_UP }).size(px(12.)),
                    ))
                    .child(div().w(px(102.)).child("Status"))
                    .when(!small, |r| r.child(div().w(px(124.)).child("Owner"))),
            )
            .children(
                rows.into_iter()
                    .take(if self.section == 2 { 5 } else { 3 })
                    .map(|(title, status, owner)| {
                        row()
                            .h(px(38.))
                            .px(pad)
                            .border_t_1()
                            .border_color(t.border)
                            .child(div().flex_1().child(title))
                            .child(
                                row()
                                    .w(px(102.))
                                    .text_size(px(12.))
                                    .child(div().size(px(6.)).rounded_full().bg(
                                        if status == "Complete" {
                                            rgb(0x10b981)
                                        } else {
                                            rgb(style.accent)
                                        },
                                    ))
                                    .child(status),
                            )
                            .when(!small, |r| r.child(div().w(px(124.)).child(owner)))
                    }),
            );
        let mut body = col()
            .id("dashboard-body")
            .overflow_y_scroll()
            .flex_1()
            .min_w_0()
            .gap(pad)
            .p(pad);
        if self.section != 2 {
            body = body
                .child(
                    row().gap(pad).children(
                        cards
                            .into_iter()
                            .take(if small {
                                2
                            } else if !wide {
                                3
                            } else {
                                4
                            })
                            .map(|(label, value, delta)| {
                                panel()
                                    .flex_1()
                                    .child(muted(label))
                                    .child(
                                        div()
                                            .text_size(px(if small { 18. } else { 23. }))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(value),
                                    )
                                    .child(muted(delta))
                            }),
                    ),
                )
                .child(
                    panel()
                        .child(
                            row()
                                .justify_between()
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child("Total visitors"),
                                )
                                .child(
                                    row()
                                        .id("range")
                                        .cursor_pointer()
                                        .border_1()
                                        .border_color(t.border)
                                        .rounded(px(6.))
                                        .px(px(8.))
                                        .py(px(4.))
                                        .text_size(px(12.))
                                        .hover(|r| r.bg(t.hover))
                                        .on_click(cx.listener(|v, _, _, cx| {
                                            v.week = !v.week;
                                            cx.notify();
                                        }))
                                        .child(if self.week {
                                            "Last 7 days"
                                        } else {
                                            "Last 30 days"
                                        })
                                        .child(icon(ARROW_UP_DOWN).size(px(12.))),
                                ),
                        )
                        .child(chart),
                );
        }
        if self.section != 1 {
            body = body.child(table);
        }
        row()
            .size_full()
            .gap_0()
            .items_stretch()
            .font_family(style.font)
            .text_size(px(13.))
            .text_color(t.foreground)
            .bg(t.background)
            .when(!small, |r| r.child(nav))
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .h(px(50.))
                            .flex_none()
                            .gap(px(14.))
                            .px(pad)
                            .border_b_1()
                            .border_color(t.border)
                            .when(wide, |r| {
                                r.child(
                                    row()
                                        .id("panel")
                                        .cursor_pointer()
                                        .on_click(cx.listener(|v, _, _, cx| {
                                            v.collapsed = !v.collapsed;
                                            cx.notify();
                                        }))
                                        .child(icon(PANEL_LEFT)),
                                )
                            })
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(pages[self.section].0),
                            ),
                    )
                    .child(body),
            )
    }
}
