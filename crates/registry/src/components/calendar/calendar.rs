use crate::primitives::theme::Theme;
use chrono::{Datelike, Duration, Local, Months, NaiveDate};
use gpui::{
    App, ElementId, Entity, FontWeight, PathBuilder, Rgba,
    Role, Window, canvas, div, point, prelude::*, px,
};
use std::rc::Rc;

type SelectHandler = Rc<dyn Fn(NaiveDate, &mut Window, &mut App)>;
type DisabledPredicate = Rc<dyn Fn(NaiveDate) -> bool>;

const DAY_SIZE: f32 = 32.;
const GRID_GAP: f32 = 4.;

#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    initial: Option<NaiveDate>,
    controlled: Option<Option<NaiveDate>>,
    initial_month: Option<NaiveDate>,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
    show_outside_days: bool,
    monday_first: bool,
    disabled: Option<DisabledPredicate>,
    on_select: Option<SelectHandler>,
}

impl Calendar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            initial: None,
            controlled: None,
            initial_month: None,
            min: None,
            max: None,
            show_outside_days: true,
            monday_first: false,
            disabled: None,
            on_select: None,
        }
    }

    /// Initial selection in uncontrolled mode.
    pub fn default_selected(mut self, date: NaiveDate) -> Self {
        self.initial = Some(date);
        self
    }

    /// Selection is owned by the parent.
    pub fn selected(mut self, date: Option<NaiveDate>) -> Self {
        self.controlled = Some(date);
        self
    }

    pub fn default_month(mut self, date: NaiveDate) -> Self {
        self.initial_month = Some(date);
        self
    }

    pub fn min_date(mut self, date: NaiveDate) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max_date(mut self, date: NaiveDate) -> Self {
        self.max = Some(date);
        self
    }

    pub fn show_outside_days(mut self, enabled: bool) -> Self {
        self.show_outside_days = enabled;
        self
    }

    pub fn monday_first(mut self, enabled: bool) -> Self {
        self.monday_first = enabled;
        self
    }

    pub fn disabled(
        mut self,
        predicate: impl Fn(NaiveDate) -> bool + 'static,
    ) -> Self {
        self.disabled = Some(Rc::new(predicate));
        self
    }

    pub fn on_select(
        mut self,
        handler: impl Fn(NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

struct CalendarState {
    month: NaiveDate,
    selected: Option<NaiveDate>,
    focused: NaiveDate,
}

impl CalendarState {
    fn new(month: NaiveDate, selected: Option<NaiveDate>) -> Self {
        Self {
            month: month_start(month),
            selected,
            focused: month,
        }
    }

    fn navigate(&mut self, forward: bool) {
        let next = if forward {
            self.month.checked_add_months(Months::new(1))
        } else {
            self.month.checked_sub_months(Months::new(1))
        };

        if let Some(next) = next {
            self.month = next;
            self.focused = next;
        }
    }

    fn focus_date(&mut self, date: NaiveDate) {
        self.focused = date;
        self.month = month_start(date);
    }
}

#[derive(Clone)]
struct SelectionConfig {
    controlled: bool,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
    disabled: Option<DisabledPredicate>,
    on_select: Option<SelectHandler>,
}

impl SelectionConfig {
    fn is_disabled(&self, date: NaiveDate) -> bool {
        self.min.is_some_and(|min| date < min)
            || self.max.is_some_and(|max| date > max)
            || self.disabled.as_ref().is_some_and(|f| f(date))
    }

    fn select(
        &self,
        date: NaiveDate,
        state: &Entity<CalendarState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.is_disabled(date) {
            return;
        }

        state.update(cx, |state, cx| {
            state.focus_date(date);

            if !self.controlled {
                state.selected = Some(date);
            }

            cx.notify();
        });

        if let Some(handler) = &self.on_select {
            handler(date, window, cx);
        }
    }
}

impl RenderOnce for Calendar {
    fn render(
        self,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        let today = Local::now().date_naive();

        let initial_selection = self.controlled.unwrap_or(self.initial);

        let initial_month = self
            .initial_month
            .or(initial_selection)
            .unwrap_or(today);

        let (state, focus) = window.with_element_namespace(
            self.id.clone(),
            |window| {
                let state = window.use_state(cx, |_, _| {
                    CalendarState::new(
                        initial_month,
                        initial_selection,
                    )
                });

                let focus = window
                    .use_keyed_state("calendar-focus", cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone();

                (state, focus)
            },
        );

        let month = state.read(cx).month;
        let focused = state.read(cx).focused;

        let selected = self
            .controlled
            .unwrap_or(state.read(cx).selected);

        let config = SelectionConfig {
            controlled: self.controlled.is_some(),
            min: self.min,
            max: self.max,
            disabled: self.disabled,
            on_select: self.on_select,
        };

        // Month navigation.

        let previous_state = state.clone();
        let next_state = state.clone();

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                navigation_button(
                    "previous",
                    false,
                    colors.foreground,
                    colors.border,
                )
                .on_click(move |_, _, cx| {
                    previous_state.update(cx, |state, cx| {
                        state.navigate(false);
                        cx.notify();
                    });
                }),
            )
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(month.format("%B %Y").to_string()),
            )
            .child(
                navigation_button(
                    "next",
                    true,
                    colors.foreground,
                    colors.border,
                )
                .on_click(move |_, _, cx| {
                    next_state.update(cx, |state, cx| {
                        state.navigate(true);
                        cx.notify();
                    });
                }),
            );

        // Weekday headings.

        let weekdays = if self.monday_first {
            ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        } else {
            ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
        };

        let mut weekday_row = div().flex().gap(px(GRID_GAP));

        for day in weekdays {
            weekday_row = weekday_row.child(
                div()
                    .size(px(DAY_SIZE))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(colors.muted)
                    .child(day),
            );
        }

        // Calendar grid.

        let mut grid = div().flex().flex_col().gap(px(GRID_GAP));

        let dates = month_grid(month, self.monday_first);

        for week in dates.chunks(7) {
            let mut row = div().flex().gap(px(GRID_GAP));

            for &date in week {
                let outside = date.month() != month.month();
                let is_selected = selected == Some(date);
                let is_today = date == today;
                let is_focused = date == focused;
                let disabled = config.is_disabled(date);

                if outside && !self.show_outside_days {
                    row = row.child(div().size(px(DAY_SIZE)));
                    continue;
                }

                let day_state = state.clone();
                let day_config = config.clone();
                let day_focus = focus.clone();

                let cell = div()
                    .id(date.format("%Y-%m-%d").to_string())
                    .role(Role::Button)
                    .aria_label(
                        date.format("%A, %B %d, %Y").to_string(),
                    )
                    .size(px(DAY_SIZE))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_md()
                    .border_1()
                    .border_color(gpui::rgba(0x00000000))
                    .text_size(px(13.))
                    .text_color(colors.foreground)
                    .when(outside, |cell| {
                        cell.text_color(colors.muted)
                    })
                    .when(is_today, |cell| {
                        cell.border_color(colors.border)
                            .font_weight(FontWeight::MEDIUM)
                    })
                    .when(is_selected, |cell| {
                        cell.bg(colors.foreground)
                            .text_color(colors.background)
                    })
                    .when(
                        is_focused && focus.is_focused(window),
                        |cell| cell.border_color(colors.focus),
                    )
                    .when(disabled, |cell| cell.opacity(0.35))
                    .when(!disabled, |cell| {
                        cell.cursor_pointer()
                            .hover(move |style| {
                                style.border_color(colors.focus)
                            })
                            .on_click(move |_, window, cx| {
                                day_focus.focus(window, cx);

                                day_config.select(
                                    date,
                                    &day_state,
                                    window,
                                    cx,
                                );
                            })
                    })
                    .child(date.day().to_string());

                row = row.child(cell);
            }

            grid = grid.child(row);
        }

        // Keyboard navigation.

        let keyboard_state = state.clone();
        let keyboard_config = config.clone();
        let monday_first = self.monday_first;

        div()
            .id(self.id)
            .track_focus(&focus)
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .w(px(7. * DAY_SIZE + 6. * GRID_GAP + 24.))
            .rounded_lg()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(header)
            .child(weekday_row)
            .child(grid)
            .on_key_down(move |event, window, cx| {
                if event.keystroke.modifiers.modified() {
                    return;
                }

                let current = keyboard_state.read(cx).focused;
                let key = event.keystroke.key.as_str();

                if matches!(key, "enter" | "space") {
                    keyboard_config.select(
                        current,
                        &keyboard_state,
                        window,
                        cx,
                    );

                    cx.stop_propagation();
                    return;
                }

                if let Some(date) =
                    keyboard_target(current, key, monday_first)
                {
                    keyboard_state.update(cx, |state, cx| {
                        state.focus_date(date);
                        cx.notify();
                    });

                    cx.stop_propagation();
                }
            })
    }
}

fn month_start(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("valid month")
}

/// Six weeks are always rendered to prevent layout shifts.
fn month_grid(month: NaiveDate, monday_first: bool) -> Vec<NaiveDate> {
    let first = month_start(month);

    let offset = if monday_first {
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };

    let start = first - Duration::days(offset as i64);

    (0..42)
        .map(|index| start + Duration::days(index))
        .collect()
}

fn keyboard_target(
    date: NaiveDate,
    key: &str,
    monday_first: bool,
) -> Option<NaiveDate> {
    let weekday = if monday_first {
        date.weekday().num_days_from_monday()
    } else {
        date.weekday().num_days_from_sunday()
    } as i64;

    match key {
        "left" => date.checked_sub_signed(Duration::days(1)),
        "right" => date.checked_add_signed(Duration::days(1)),
        "up" => date.checked_sub_signed(Duration::days(7)),
        "down" => date.checked_add_signed(Duration::days(7)),
        "home" => date.checked_sub_signed(Duration::days(weekday)),
        "end" => date.checked_add_signed(Duration::days(6 - weekday)),
        "pageup" => date.checked_sub_months(Months::new(1)),
        "pagedown" => date.checked_add_months(Months::new(1)),
        _ => None,
    }
}

fn navigation_button(
    id: &'static str,
    forward: bool,
    foreground: Rgba,
    border: Rgba,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(if forward {
            "Next month"
        } else {
            "Previous month"
        })
        .size(px(28.))
        .rounded_md()
        .border_1()
        .border_color(border)
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .hover(move |style| style.border_color(foreground))
        .child(chevron(forward, foreground))
}

fn chevron(forward: bool, color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let dx = px(if forward { 2. } else { -2. });

            let mut path = PathBuilder::stroke(px(1.5));

            path.move_to(center + point(-dx, px(-4.)));
            path.line_to(center + point(dx, px(0.)));
            path.line_to(center + point(-dx, px(4.)));

            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(16.))
    .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    #[test]
    fn grid_contains_six_weeks() {
        assert_eq!(
            month_grid(date(2026, 12, 1), false).len(),
            42
        );
    }

    #[test]
    fn sunday_first() {
        let grid = month_grid(date(2026, 12, 1), false);
        assert_eq!(grid[0], date(2026, 11, 29));
    }

    #[test]
    fn monday_first() {
        let grid = month_grid(date(2026, 12, 1), true);
        assert_eq!(grid[0], date(2026, 11, 30));
    }

    #[test]
    fn leap_year() {
        let grid = month_grid(date(2024, 2, 1), false);
        assert!(grid.contains(&date(2024, 2, 29)));
    }

    #[test]
    fn non_leap_year() {
        let grid = month_grid(date(2026, 2, 1), false);

        assert_eq!(
            grid.iter().filter(|d| d.month() == 2).count(),
            28,
        );
    }

    #[test]
    fn next_month_crosses_year() {
        let mut state = CalendarState::new(
            date(2026, 12, 1),
            None,
        );

        state.navigate(true);

        assert_eq!(state.month, date(2027, 1, 1));
    }

    #[test]
    fn previous_month_crosses_year() {
        let mut state = CalendarState::new(
            date(2026, 1, 1),
            None,
        );

        state.navigate(false);

        assert_eq!(state.month, date(2025, 12, 1));
    }

    #[test]
    fn navigation_preserves_selection() {
        let selected = date(2026, 12, 23);

        let mut state = CalendarState::new(
            selected,
            Some(selected),
        );

        state.navigate(true);

        assert_eq!(state.selected, Some(selected));
    }

    #[test]
    fn keyboard_crosses_month() {
        assert_eq!(
            keyboard_target(date(2026, 12, 31), "right", false),
            Some(date(2027, 1, 1)),
        );
    }

    #[test]
    fn keyboard_crosses_week() {
        assert_eq!(
            keyboard_target(date(2026, 12, 23), "down", false),
            Some(date(2026, 12, 30)),
        );
    }

    #[test]
    fn date_constraints_are_inclusive() {
        let config = SelectionConfig {
            controlled: false,
            min: Some(date(2026, 12, 10)),
            max: Some(date(2026, 12, 20)),
            disabled: None,
            on_select: None,
        };

        assert!(config.is_disabled(date(2026, 12, 9)));
        assert!(!config.is_disabled(date(2026, 12, 10)));
        assert!(!config.is_disabled(date(2026, 12, 20)));
        assert!(config.is_disabled(date(2026, 12, 21)));
    }

    #[test]
    fn custom_disabled_predicate() {
        let config = SelectionConfig {
            controlled: false,
            min: None,
            max: None,
            disabled: Some(Rc::new(|date| {
                matches!(
                    date.weekday(),
                    chrono::Weekday::Sat | chrono::Weekday::Sun
                )
            })),
            on_select: None,
        };

        assert!(config.is_disabled(date(2026, 12, 26)));
        assert!(!config.is_disabled(date(2026, 12, 28)));
    }
}
