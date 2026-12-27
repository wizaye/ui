use crate::primitives::motion::CONTROL_SPRING;
use crate::primitives::theme::Theme;
use chrono::{Datelike, Duration, Local, Months, NaiveDate};
use gpui::{
    AnimationExt, App, ElementId, Entity, FontWeight, PathBuilder, Rgba, Role, SpringAnimation,
    Window, canvas, div, point, prelude::*, px,
};
use std::rc::Rc;

type SelectHandler = Rc<dyn Fn(NaiveDate, &mut Window, &mut App)>;
type DisabledPredicate = Rc<dyn Fn(NaiveDate) -> bool>;

/// A date range being picked. `end` stays `None` until the second click.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DateRange {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

impl DateRange {
    pub fn new(start: Option<NaiveDate>, end: Option<NaiveDate>) -> Self {
        Self { start, end }
    }

    /// The range after clicking `day`: the first click starts a range, the second closes it
    /// (swapping ends if needed), and a click on a complete range starts over.
    pub fn extend(self, day: NaiveDate) -> Self {
        match (self.start, self.end) {
            (Some(start), None) if day >= start => Self::new(Some(start), Some(day)),
            (Some(start), None) => Self::new(Some(day), Some(start)),
            _ => Self::new(Some(day), None),
        }
    }

    pub fn contains(self, day: NaiveDate) -> bool {
        match (self.start, self.end) {
            (Some(start), Some(end)) => start <= day && day <= end,
            (Some(start), None) => start == day,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionLayout {
    #[default]
    Label,
    Dropdown,
}

type RangeHandler = Rc<dyn Fn(DateRange, &mut Window, &mut App)>;
type DayNote = Rc<dyn Fn(NaiveDate) -> Option<String>>;

const DAY_SIZE: f32 = 28.;
const GRID_GAP: f32 = 4.;

#[derive(IntoElement)]
pub struct Calendar {
    id: ElementId,
    initial: Option<NaiveDate>,
    controlled: Option<Option<NaiveDate>>,
    initial_month: Option<NaiveDate>,
    month: Option<NaiveDate>,
    on_month_change: Option<SelectHandler>,
    range: Option<DateRange>,
    initial_range: Option<DateRange>,
    on_range_change: Option<RangeHandler>,
    months: usize,
    caption: CaptionLayout,
    cell: f32,
    padding: f32,
    week_numbers: bool,
    fixed_weeks: bool,
    rtl: bool,
    arabic: bool,
    booked: Option<DisabledPredicate>,
    note: Option<DayNote>,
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
            month: None,
            on_month_change: None,
            range: None,
            initial_range: None,
            on_range_change: None,
            months: 1,
            caption: CaptionLayout::Label,
            cell: DAY_SIZE,
            padding: 8.,
            week_numbers: false,
            fixed_weeks: true,
            rtl: false,
            arabic: false,
            booked: None,
            note: None,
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

    pub fn month(mut self, date: NaiveDate) -> Self {
        self.month = Some(month_start(date));
        self
    }

    pub fn on_month_change(
        mut self,
        handler: impl Fn(NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }

    pub fn range(mut self, range: DateRange) -> Self {
        self.range = Some(range);
        self
    }

    pub fn default_range(mut self, range: DateRange) -> Self {
        self.initial_range = Some(range);
        self
    }

    pub fn on_range_change(
        mut self,
        handler: impl Fn(DateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(handler));
        self
    }

    pub fn months(mut self, count: usize) -> Self {
        self.months = count.clamp(1, 12);
        self
    }

    pub fn caption_layout(mut self, layout: CaptionLayout) -> Self {
        self.caption = layout;
        self
    }

    pub fn cell_size(mut self, size: impl Into<gpui::Pixels>) -> Self {
        self.cell = f32::from(size.into()).max(24.);
        self
    }

    pub fn padding(mut self, padding: impl Into<gpui::Pixels>) -> Self {
        self.padding = f32::from(padding.into()).max(0.);
        self
    }

    pub fn week_numbers(mut self, enabled: bool) -> Self {
        self.week_numbers = enabled;
        self
    }

    pub fn fixed_weeks(mut self, enabled: bool) -> Self {
        self.fixed_weeks = enabled;
        self
    }

    pub fn rtl(mut self) -> Self {
        self.rtl = true;
        self
    }

    /// Arabic labels for the Gregorian calendar.
    pub fn arabic(mut self) -> Self {
        self.arabic = true;
        self.rtl()
    }

    pub fn booked(mut self, predicate: impl Fn(NaiveDate) -> bool + 'static) -> Self {
        self.booked = Some(Rc::new(predicate));
        self
    }

    pub fn day_note(mut self, note: impl Fn(NaiveDate) -> Option<String> + 'static) -> Self {
        self.note = Some(Rc::new(note));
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

    pub fn disabled(mut self, predicate: impl Fn(NaiveDate) -> bool + 'static) -> Self {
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
    range: Option<DateRange>,
    picker: Option<(u32, bool)>,
    scroll: gpui::ScrollHandle,
}

impl CalendarState {
    fn new(month: NaiveDate, selected: Option<NaiveDate>) -> Self {
        Self {
            month: month_start(month),
            selected,
            focused: month,
            range: None,
            picker: None,
            scroll: gpui::ScrollHandle::new(),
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

    fn focus_date(&mut self, date: NaiveDate, months: u32) {
        self.focused = date;
        if date < self.month {
            self.month = month_start(date);
        } else if self
            .month
            .checked_add_months(Months::new(months))
            .is_some_and(|end| date >= end)
        {
            self.month = month_start(date)
                .checked_sub_months(Months::new(months - 1))
                .unwrap_or(month_start(date));
        }
    }
}

#[derive(Clone)]
struct SelectionConfig {
    controlled: bool,
    months: u32,
    range: Option<DateRange>,
    on_range_change: Option<RangeHandler>,
    on_month_change: Option<SelectHandler>,
    booked: Option<DisabledPredicate>,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
    disabled: Option<DisabledPredicate>,
    on_select: Option<SelectHandler>,
}

impl SelectionConfig {
    fn is_disabled(&self, date: NaiveDate) -> bool {
        self.is_unavailable(date) || self.booked.as_ref().is_some_and(|test| test(date))
    }

    fn is_unavailable(&self, date: NaiveDate) -> bool {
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

        let range = self
            .range
            .or(state.read(cx).range)
            .map(|range| range.extend(date));
        let previous = state.read(cx).month;
        state.update(cx, |state, cx| {
            state.focus_date(date, self.months);
            if self.range.is_none() {
                state.range = range;
            }
            if range.is_none() && !self.controlled {
                state.selected = Some(date);
            }
            cx.notify();
        });
        self.notify_month(previous, state, window, cx);
        if let Some(range) = range {
            if let Some(handler) = &self.on_range_change {
                handler(range, window, cx);
            }
        } else if let Some(handler) = &self.on_select {
            handler(date, window, cx);
        }
    }

    fn notify_month(
        &self,
        previous: NaiveDate,
        state: &Entity<CalendarState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let next = state.read(cx).month;
        if previous != next {
            if let Some(handler) = &self.on_month_change {
                handler(next, window, cx);
            }
        }
    }
}

impl RenderOnce for Calendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = Theme::current(cx).palette();
        let today = Local::now().date_naive();

        let initial_selection = self.controlled.unwrap_or(self.initial);

        let initial_month = self
            .month
            .or(self.initial_month)
            .or(self.range.or(self.initial_range).and_then(|r| r.start))
            .or(initial_selection)
            .unwrap_or(today);
        let cell_size = self.cell;
        let width = (7 + self.week_numbers as usize) as f32 * cell_size;
        let available = f32::from(window.viewport_size().width) - 2. * self.padding - 2.;
        let months = self
            .months
            .min(((available + 16.) / (width + 16.)).floor().max(1.) as usize)
            as u32;
        let rtl = self.rtl;

        let (state, focus, hovered, nav_hover) =
            window.with_element_namespace(self.id.clone(), |window| {
                let state = window.use_state(cx, |_, _| {
                    let mut state = CalendarState::new(initial_month, initial_selection);
                    state.range = self.initial_range;
                    state
                });

                let focus = window
                    .use_keyed_state("calendar-focus", cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone();

                let hovered = window.use_state(cx, |_, _| None::<NaiveDate>);
                let nav_hover = window.use_state(cx, |_, _| None::<bool>);
                (state, focus, hovered, nav_hover)
            });

        if let Some(month) = self.month.filter(|m| *m != state.read(cx).month) {
            state.update(cx, |s, _| {
                s.month = month;
                s.focused = month;
            });
        }
        let first = state.read(cx).month;

        let config = SelectionConfig {
            controlled: self.controlled.is_some(),
            months,
            range: self.range,
            on_range_change: self.on_range_change.clone(),
            on_month_change: self.on_month_change.clone(),
            booked: self.booked.clone(),
            min: self.min,
            max: self.max,
            disabled: self.disabled.clone(),
            on_select: self.on_select.clone(),
        };

        let mut panels = div()
            .flex()
            .gap(px(16.))
            .when(rtl, |s| s.flex_row_reverse());
        for index in 0..months {
            let Some(month) = first.checked_add_months(Months::new(index)) else {
                break;
            };
            let view = MonthView {
                calendar: &self,
                month,
                index,
                first,
                today,
                state: &state,
                config: &config,
                colors: &colors,
                focus: &focus,
                hovered: &hovered,
                nav_hover: &nav_hover,
            };
            let picker = state.read(cx).picker;
            let mut panel = div()
                .id(("panel", index as usize))
                .relative()
                .flex()
                .flex_col()
                .gap(px(GRID_GAP))
                .w(px(width))
                .child(view.header(cx))
                .child(view.weekdays())
                .child(view.grid(window, cx));
            if let Some((_, year)) = picker.filter(|(i, _)| *i == index) {
                panel = panel.child(view.options(year, cx));
            }
            panels = panels.child(panel);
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
            .gap(px(GRID_GAP))
            .p(px(self.padding))
            .w(px(months as f32 * (width + 16.) - 16.
                + 2. * self.padding
                + 2.))
            .rounded_lg()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .text_color(colors.foreground)
            .child(panels)
            .on_key_down(move |event, window, cx| {
                if keyboard_state.read(cx).picker.is_some() {
                    if event.keystroke.key == "escape" {
                        keyboard_state.update(cx, |s, cx| {
                            s.picker = None;
                            cx.notify();
                        });
                        focus.focus(window, cx);
                        cx.stop_propagation();
                    }
                    return;
                }
                if !focus.is_focused(window) || event.keystroke.modifiers.modified() {
                    return;
                }

                let current = keyboard_state.read(cx).focused;
                let key = match (rtl, event.keystroke.key.as_str()) {
                    (true, "left") => "right",
                    (true, "right") => "left",
                    (_, key) => key,
                };

                if matches!(key, "enter" | "space") {
                    keyboard_config.select(current, &keyboard_state, window, cx);

                    cx.stop_propagation();
                    return;
                }

                if let Some(date) = keyboard_target(current, key, monday_first) {
                    if keyboard_config
                        .min
                        .is_some_and(|min| date < min && date < current)
                        || keyboard_config
                            .max
                            .is_some_and(|max| date > max && date > current)
                    {
                        return;
                    }
                    keyboard_state.update(cx, |state, cx| {
                        state.focus_date(date, months);
                        cx.notify();
                    });
                    keyboard_config.notify_month(first, &keyboard_state, window, cx);
                    cx.stop_propagation();
                }
            })
    }
}

fn day_column(col: usize, rtl: bool, week_numbers: bool) -> usize {
    if rtl {
        6 - col
    } else {
        col + week_numbers as usize
    }
}

struct MonthView<'a> {
    calendar: &'a Calendar,
    month: NaiveDate,
    index: u32,
    first: NaiveDate,
    today: NaiveDate,
    colors: &'a crate::primitives::theme::Palette,
    config: &'a SelectionConfig,
    state: &'a Entity<CalendarState>,
    focus: &'a gpui::FocusHandle,
    hovered: &'a Entity<Option<NaiveDate>>,
    nav_hover: &'a Entity<Option<bool>>,
}

impl MonthView<'_> {
    fn header(&self, cx: &App) -> gpui::Div {
        let Self {
            state,
            config,
            colors,
            month,
            first,
            index,
            nav_hover,
            ..
        } = *self;
        let months = config.months;
        let rtl = self.calendar.rtl;
        let secondary = colors.secondary;
        let nav = |forward: bool| {
            let key = if forward { "next" } else { "previous" };
            let state = state.clone();
            let hover = nav_hover.clone();
            let config = config.clone();
            let enabled = can_navigate(month, forward, config.min, config.max);
            let over = enabled && *hover.read(cx) == Some(forward);
            navigation_button(key, forward, rtl, colors.foreground, colors.secondary)
                .when(!enabled, |s| s.opacity(0.35).aria_description("Disabled"))
                .when(enabled, |button| {
                    button
                        .focusable()
                        .tab_stop(true)
                        .cursor_pointer()
                        .on_hover(move |over, _, cx| {
                            if *over || *hover.read(cx) == Some(forward) {
                                hover.write(cx, over.then_some(forward));
                            }
                        })
                        .active(|s| s.relative().top(px(1.)))
                        .on_click(move |_, window, cx| {
                            state.update(cx, |state, cx| {
                                state.picker = None;
                                state.navigate(forward);
                                cx.notify();
                            });
                            config.notify_month(first, &state, window, cx);
                        })
                })
                .with_spring(
                    key,
                    SpringAnimation::new(CONTROL_SPRING).to(over as u8 as f32),
                    move |s, t| s.bg(secondary.opacity(t)),
                )
        };
        let month_label = month_name(month, self.calendar.arabic, false);
        let mut header = div()
            .flex()
            .items_center()
            .justify_between()
            .when(rtl, |s| s.flex_row_reverse())
            .text_size(px(14.))
            .font_weight(FontWeight::MEDIUM);
        header = if index == 0 {
            header.child(nav(false))
        } else {
            header.child(div().size(px(28.)))
        };
        let picker = state.read(cx).picker;
        let dropdown = |year: bool| {
            let label = if year {
                month.year().to_string()
            } else {
                month_name(month, self.calendar.arabic, true)
            };
            let state = state.clone();
            let active = picker == Some((index, year));
            div()
                .id(if year { "year" } else { "month" })
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_expanded(active)
                .focusable()
                .tab_stop(true)
                .flex()
                .items_center()
                .gap_1()
                .px_1()
                .h(px(26.))
                .text_size(px(13.))
                .border_1()
                .border_color(colors.border)
                .rounded_md()
                .cursor_pointer()
                .hover(|s| s.bg(colors.secondary))
                .focus_visible(|s| s.border_color(colors.focus))
                .child(label)
                .child(down_icon(colors.muted))
                .on_click(move |_, _, cx| {
                    state.update(cx, |s, cx| {
                        s.picker = (!active).then_some((index, year));
                        s.scroll = gpui::ScrollHandle::new();
                        let current = if year { 60 } else { month.month0() as usize };
                        s.scroll.scroll_to_top_of_item(current.saturating_sub(2));
                        cx.notify();
                    });
                })
        };
        header = match self.calendar.caption {
            CaptionLayout::Label => header.child(format!("{} {}", month_label, month.year())),
            CaptionLayout::Dropdown => header.child(
                div()
                    .flex()
                    .gap_1()
                    .when(rtl, |s| s.flex_row_reverse())
                    .child(dropdown(false))
                    .child(dropdown(true)),
            ),
        };
        header = if index + 1 == months {
            header.child(nav(true))
        } else {
            header.child(div().size(px(28.)))
        };

        header
    }

    fn weekdays(&self) -> gpui::Div {
        let colors = self.colors;
        let rtl = self.calendar.rtl;
        let cell_size = self.calendar.cell;
        let mut weekdays = if self.calendar.arabic {
            ["ح", "ن", "ث", "ر", "خ", "ج", "س"]
        } else {
            ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
        };
        if self.calendar.monday_first {
            weekdays.rotate_left(1);
        }
        let mut weekday_row = div()
            .flex()
            .when(rtl, |s| s.flex_row_reverse())
            .when(self.calendar.week_numbers, |s| {
                s.child(div().size(px(cell_size)))
            });
        for day in weekdays {
            weekday_row = weekday_row.child(
                div()
                    .size(px(cell_size))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.))
                    .text_color(colors.muted)
                    .child(day),
            );
        }

        weekday_row
    }

    fn grid(&self, window: &Window, cx: &App) -> gpui::Div {
        let Self {
            month,
            colors,
            focus,
            state,
            ..
        } = *self;
        let rtl = self.calendar.rtl;
        let cell_size = self.calendar.cell;
        let range = self.calendar.range.or(state.read(cx).range);
        let focused = state.read(cx).focused;
        let selected = self.calendar.controlled.unwrap_or(state.read(cx).selected);
        let outside_visible = self.calendar.show_outside_days && self.config.months == 1;
        let mut grid = div().flex().flex_col().gap(px(GRID_GAP));

        let dates = month_grid(month, self.calendar.monday_first);

        for (week_index, week) in dates.chunks(7).enumerate() {
            if !self.calendar.fixed_weeks && week[0] > month && week[0].month() != month.month() {
                break;
            }
            let mut row = div().relative().flex().when(rtl, |s| s.flex_row_reverse());
            let mut ring = None;
            if self.calendar.week_numbers {
                row = row.child(
                    div()
                        .size(px(cell_size))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.))
                        .text_color(colors.muted)
                        .child(format!(
                            "{:02}",
                            week_number(week[0], self.calendar.monday_first)
                        )),
                );
            }

            for (col, &date) in week.iter().enumerate() {
                let outside = date.month() != month.month();
                let in_range = range.is_some_and(|r| r.contains(date));
                let is_selected = range.map_or(selected == Some(date), |r| {
                    r.start == Some(date) || r.end == Some(date)
                });

                let is_focused = date == focused;

                if outside && !outside_visible {
                    row = row.child(div().size(px(cell_size)));
                    continue;
                }

                if is_focused && focus.is_focused(window) {
                    let x = day_column(col, rtl, self.calendar.week_numbers);
                    ring = Some(
                        div()
                            .absolute()
                            .left(px(x as f32 * cell_size - 2.))
                            .top(px(-2.))
                            .size(px(cell_size + 4.))
                            .border_2()
                            .border_color(colors.muted.opacity(0.5))
                            .rounded(px(9.)),
                    );
                }
                let cell = self.day(date, outside, is_selected, in_range, cx);
                let adjacent = |d: NaiveDate| {
                    (outside_visible || month_start(d) == month)
                        && range.is_some_and(|r| r.contains(d))
                };
                let before = in_range && col > 0 && adjacent(week[col - 1]);
                let after = in_range && col < 6 && adjacent(week[col + 1]);
                let (left, right) = if rtl {
                    (after, before)
                } else {
                    (before, after)
                };
                row = row.child(
                    div()
                        .size(px(cell_size))
                        .flex_none()
                        .when(in_range, |s| {
                            s.bg(colors.secondary)
                                .when(!left, |s| s.rounded_l(px(7.)))
                                .when(!right, |s| s.rounded_r(px(7.)))
                        })
                        .child(cell),
                );
            }
            // A final, transparent overlay keeps both edges above neighboring days.
            grid = grid.child(row.id(("week", week_index)).children(ring));
        }

        grid
    }

    fn day(
        &self,
        date: NaiveDate,
        outside: bool,
        is_selected: bool,
        in_range: bool,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let Self {
            state,
            config,
            colors,
            focus,
            hovered,
            today,
            ..
        } = *self;
        let cell_size = self.calendar.cell;
        let is_today = date == today;
        let booked = config.booked.as_ref().is_some_and(|test| test(date));
        let disabled = booked || config.is_unavailable(date);
        let day_state = state.clone();
        let day_config = config.clone();
        let day_focus = focus.clone();

        let hover = hovered.clone();
        let over = !disabled && *hover.read(cx) == Some(date);
        let key = date.format("%Y-%m-%d").to_string();
        let foreground = if outside || disabled {
            colors.muted
        } else {
            colors.foreground
        };
        // Independent springs let selection settle while the pointer moves to another day.
        let note = self
            .calendar
            .note
            .as_ref()
            .filter(|_| !outside)
            .and_then(|f| f(date));
        let primary = colors.foreground;
        let background = colors.background;
        let secondary = colors.secondary;
        let face = div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(7.))
            .flex_col()
            .text_size(px(13.))
            .line_height(px(16.))
            .when(booked, |s| s.line_through())
            .child(date.day().to_string())
            .when_some(note, |s, text| {
                s.child(div().text_size(px(10.)).line_height(px(12.)).child(text))
            })
            .with_spring(
                "selection",
                SpringAnimation::new(CONTROL_SPRING).to(is_selected as u8 as f32),
                move |s, t| {
                    s.bg(primary.opacity(t))
                        .text_color(foreground.blend(background.opacity(t)))
                },
            );
        let cell = div()
            .id(key.clone())
            .role(Role::Button)
            .aria_label(date.format("%A, %B %d, %Y").to_string())
            .aria_selected(is_selected || in_range)
            .size(px(cell_size))
            .flex_none()
            .rounded(px(7.))
            .when(disabled, |s| s.aria_description("Disabled"))
            .when(disabled && !booked, |s| s.opacity(0.5))
            .when(!disabled, |s| {
                s.cursor_pointer()
                    .on_hover(move |over, _, cx| {
                        if *over || *hover.read(cx) == Some(date) {
                            hover.write(cx, over.then_some(date));
                        }
                    })
                    .active(|s| s.relative().top(px(1.)))
                    .on_click(move |_, window, cx| {
                        day_focus.focus(window, cx);
                        day_config.select(date, &day_state, window, cx);
                    })
            })
            .child(face)
            .with_spring(
                key,
                SpringAnimation::new(CONTROL_SPRING)
                    .to(((over || is_today) && !in_range && !is_selected) as u8 as f32),
                move |s, t| s.bg(secondary.opacity(t)),
            );

        cell
    }

    fn options(&self, year: bool, cx: &App) -> gpui::Stateful<gpui::Div> {
        let Self {
            state,
            config,
            colors,
            month,
            index,
            first,
            ..
        } = *self;
        let close = state.clone();
        let mut list = div()
            .id("choices")
            .absolute()
            .top(px(32.))
            .left(px(12.))
            .right(px(12.))
            .h(px(176.))
            .overflow_y_scroll()
            .track_scroll(&state.read(cx).scroll)
            .occlude()
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .shadow_md()
            .text_size(px(13.))
            .on_mouse_down_out(move |_, _, cx| {
                close.update(cx, |s, cx| {
                    s.picker = None;
                    cx.notify();
                })
            });
        for n in 0..if year { 121 } else { 12 } {
            let target = if year {
                month.with_year(month.year() + n - 60)
            } else {
                month.with_month(n as u32 + 1)
            };
            let Some(target) = target else { continue };
            let Some(start) = target.checked_sub_months(Months::new(index)) else {
                continue;
            };
            let enabled = config.min.is_none_or(|min| target >= month_start(min))
                && config.max.is_none_or(|max| target <= max);
            let state = state.clone();
            let config = config.clone();
            let text = if year {
                target.year().to_string()
            } else {
                month_name(target, self.calendar.arabic, false)
            };
            list = list.child(
                div()
                    .id(("option", n as usize))
                    .role(Role::Button)
                    .aria_label(text.clone())
                    .h(px(28.))
                    .px_2()
                    .flex()
                    .items_center()
                    .rounded_md()
                    .child(text)
                    .when(target == month, |s| {
                        s.bg(colors.secondary).font_weight(FontWeight::MEDIUM)
                    })
                    .when(!enabled, |s| s.opacity(0.4))
                    .when(enabled, |s| {
                        s.focusable()
                            .tab_stop(true)
                            .cursor_pointer()
                            .hover(|s| s.bg(colors.secondary))
                            .focus_visible(|s| s.bg(colors.secondary))
                            .on_click(move |_, window, cx| {
                                state.update(cx, |s, cx| {
                                    s.month = start;
                                    s.focused = target;
                                    s.picker = None;
                                    cx.notify();
                                });
                                config.notify_month(first, &state, window, cx);
                            })
                    }),
            );
        }

        list
    }
}

fn can_navigate(
    month: NaiveDate,
    forward: bool,
    min: Option<NaiveDate>,
    max: Option<NaiveDate>,
) -> bool {
    if forward {
        month
            .checked_add_months(Months::new(1))
            .is_some_and(|next| max.is_none_or(|last| next <= last))
    } else {
        month.checked_sub_months(Months::new(1)).is_some() && min.is_none_or(|first| first < month)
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

    (0..42).map(|index| start + Duration::days(index)).collect()
}

fn keyboard_target(date: NaiveDate, key: &str, monday_first: bool) -> Option<NaiveDate> {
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

fn week_number(start: NaiveDate, monday_first: bool) -> i64 {
    let last = start + Duration::days(6);
    let jan = NaiveDate::from_ymd_opt(last.year(), 1, 1).unwrap();
    let first_week = keyboard_target(jan, "home", monday_first).unwrap_or(jan);
    (start - first_week).num_days() / 7 + 1
}

fn month_name(month: NaiveDate, arabic: bool, short: bool) -> String {
    if arabic {
        [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ][month.month0() as usize]
            .into()
    } else {
        month.format(if short { "%b" } else { "%B" }).to_string()
    }
}

fn down_icon(color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let center = bounds.center();
            let mut path = PathBuilder::stroke(px(1.3));
            path.move_to(center + point(px(-3.), px(-1.5)));
            path.line_to(center + point(px(0.), px(1.5)));
            path.line_to(center + point(px(3.), px(-1.5)));
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(10.))
}

fn navigation_button(
    id: &'static str,
    forward: bool,
    rtl: bool,
    foreground: Rgba,
    hover: Rgba,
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
        .focus_visible(move |style| style.bg(hover))
        .flex()
        .items_center()
        .justify_center()
        .child(chevron(forward != rtl, foreground))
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
    fn navigation_stops_at_months_outside_the_limits() {
        let month = date(2026, 12, 1);
        assert!(!can_navigate(month, false, Some(month), None));
        assert!(!can_navigate(month, true, None, Some(date(2026, 12, 31))));
        assert!(can_navigate(month, true, None, Some(date(2027, 1, 1))));
        assert!(can_navigate(month, false, Some(date(2026, 11, 30)), None));
    }

    #[test]
    fn range_orders_endpoints_and_restarts_after_completion() {
        let start = date(2026, 12, 27);
        let end = date(2027, 1, 5);
        let pending = DateRange::default().extend(end);
        assert_eq!(pending.end, None);
        let range = pending.extend(start);
        assert_eq!(range, DateRange::new(Some(start), Some(end)));
        assert!(range.contains(date(2027, 1, 1)));
        assert!(!range.contains(date(2026, 12, 26)));
        assert_eq!(range.extend(end), pending);
        assert_eq!(pending.extend(end).end, Some(end));
    }

    #[test]
    fn second_month_selection_keeps_the_first_month_in_view() {
        let mut state = CalendarState::new(date(2026, 12, 1), None);
        state.focus_date(date(2027, 1, 15), 2);
        assert_eq!(state.month, date(2026, 12, 1));
        state.focus_date(date(2027, 2, 1), 2);
        assert_eq!(state.month, date(2027, 1, 1));
    }

    #[test]
    fn focus_overlay_tracks_grid_direction_and_week_number_column() {
        for col in 0..7 {
            assert_eq!(day_column(col, false, false), col);
            assert_eq!(day_column(col, false, true), col + 1);
            assert_eq!(day_column(col, true, true), 6 - col);
            assert_eq!(day_column(col, true, false), 6 - col);
        }
    }

    #[test]
    fn first_week_includes_january_first_for_both_week_starts() {
        assert_eq!(week_number(date(2026, 12, 27), false), 1);
        assert_eq!(week_number(date(2026, 12, 28), true), 1);
        assert_eq!(week_number(date(2027, 1, 3), false), 2);
    }

    #[test]
    fn grid_contains_six_weeks() {
        assert_eq!(month_grid(date(2026, 12, 1), false).len(), 42);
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

        assert_eq!(grid.iter().filter(|d| d.month() == 2).count(), 28,);
    }

    #[test]
    fn next_month_crosses_year() {
        let mut state = CalendarState::new(date(2026, 12, 1), None);

        state.navigate(true);

        assert_eq!(state.month, date(2027, 1, 1));
    }

    #[test]
    fn previous_month_crosses_year() {
        let mut state = CalendarState::new(date(2026, 1, 1), None);

        state.navigate(false);

        assert_eq!(state.month, date(2025, 12, 1));
    }

    #[test]
    fn navigation_preserves_selection() {
        let selected = date(2026, 12, 23);

        let mut state = CalendarState::new(selected, Some(selected));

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
            months: 1,
            range: None,
            on_range_change: None,
            on_month_change: None,
            booked: None,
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
            months: 1,
            range: None,
            on_range_change: None,
            on_month_change: None,
            booked: None,
            min: None,
            max: None,
            disabled: Some(Rc::new(|date| {
                matches!(date.weekday(), chrono::Weekday::Sat | chrono::Weekday::Sun)
            })),
            on_select: None,
        };

        assert!(config.is_disabled(date(2026, 12, 26)));
        assert!(!config.is_disabled(date(2026, 12, 28)));
    }
}

// DateRange adapted from https://github.com/hyuskui/ui/blob/main/registry/ui/calendar.rs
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
