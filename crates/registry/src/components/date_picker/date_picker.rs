use std::{rc::Rc, sync::Arc};

use gpui::{
    App, BoxShadow, ElementId, FocusHandle, KeyDownEvent, Pixels, SharedString, Window, div, point,
    prelude::*, px, svg,
};

use crate::components::calendar::{Calendar, CaptionLayout, DateRange};
use crate::components::popover::{Align, Popover, Side, return_focus};
use crate::primitives::icons::{CALENDAR, CHEVRON_DOWN};
use crate::primitives::theme::{ActiveTheme, FocusRing, focus_visible};
use chrono::{Datelike, NaiveDate};

type DateHandler = Rc<dyn Fn(&NaiveDate, &mut Window, &mut App) + 'static>;
type RangeHandler = Rc<dyn Fn(&DateRange, &mut Window, &mut App) + 'static>;
type OpenHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type Formatter = Rc<dyn Fn(NaiveDate) -> SharedString + 'static>;

/// Where the trigger's icon sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DatePickerIcon {
    /// No icon.
    None,
    /// A calendar before the label.
    #[default]
    Calendar,
    /// A chevron at the far end, with the label pushed to the start.
    Chevron,
}

/// Full month, day and year, for example December 1, 2026.
pub fn format_long(date: NaiveDate) -> SharedString {
    date.format("%B %-d, %Y").to_string().into()
}

/// `format(date, "LLL dd, y")`: "Jan 20, 2026".
pub fn format_short(date: NaiveDate) -> SharedString {
    date.format("%b %d, %Y").to_string().into()
}

/// `date.toLocaleDateString()` in en-US: "12/1/2026".
pub fn format_numeric(date: NaiveDate) -> SharedString {
    format!("{}/{}/{}", date.month(), date.day(), date.year()).into()
}

/// A button showing the chosen date that opens a calendar in a popover. The parent view owns
/// `open`, the selected date and the month the calendar shows; picking a day closes it.
/// The trigger is a tab stop; Enter, Space or the down arrow open the calendar.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    open: bool,
    selected: Option<NaiveDate>,
    month: NaiveDate,

    monday_first: bool,
    placeholder: SharedString,
    width: Pixels,
    icon: DatePickerIcon,
    muted_placeholder: bool,
    format: Formatter,
    caption: CaptionLayout,
    months: usize,
    range: Option<DateRange>,
    on_range_change: Option<RangeHandler>,
    invalid: bool,
    focus_handle: Option<FocusHandle>,
    on_select: Option<DateHandler>,
    on_open_change: Option<OpenHandler>,
    on_month_change: Option<DateHandler>,
}

impl DatePicker {
    /// `month` is any day in the month the calendar shows when open.
    pub fn new(
        id: impl Into<ElementId>,
        open: bool,
        selected: Option<NaiveDate>,
        month: NaiveDate,
    ) -> Self {
        Self {
            id: id.into(),
            open,
            selected,
            month,

            monday_first: false,
            placeholder: "Pick a date".into(),
            width: px(212.0),
            icon: DatePickerIcon::default(),
            muted_placeholder: true,
            format: Rc::new(format_long),
            caption: CaptionLayout::default(),
            months: 1,
            range: None,
            on_range_change: None,
            invalid: false,
            focus_handle: None,
            on_select: None,
            on_open_change: None,
            on_month_change: None,
        }
    }

    pub fn monday_first(mut self, enabled: bool) -> Self {
        self.monday_first = enabled;
        self
    }
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Focus the trigger through this handle, such as `form.focus_handle(..)` or one from
    /// `cx.focus_handle()`, to move focus to it from code. Without one it keeps its own.
    pub fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    /// The trigger's icon: a leading calendar (the default), a trailing chevron, or none.
    pub fn icon(mut self, icon: DatePickerIcon) -> Self {
        self.icon = icon;
        self
    }

    /// (on by default). Off, it reads like a chosen value.
    pub fn muted_placeholder(mut self, muted: bool) -> Self {
        self.muted_placeholder = muted;
        self
    }

    /// How the trigger writes a date; [`format_long`] ("December 1st, 2026") by default.
    pub fn format(mut self, format: impl Fn(NaiveDate) -> SharedString + 'static) -> Self {
        self.format = Rc::new(format);
        self
    }

    /// The calendar's caption: a label, or month and year dropdowns.
    pub fn caption_layout(mut self, caption: CaptionLayout) -> Self {
        self.caption = caption;
        self
    }

    /// How many months the calendar shows side by side.
    pub fn months(mut self, months: usize) -> Self {
        self.months = months.max(1);
        self
    }

    /// Picks a range instead of a single date. The trigger shows "start - end".
    pub fn range(mut self, range: DateRange) -> Self {
        self.range = Some(range);
        self
    }

    /// Receives the *next* range. The picker stays open while a range is picked.
    pub fn on_range_change(
        mut self,
        handler: impl Fn(&DateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_range_change = Some(Rc::new(handler));
        self
    }

    /// The trigger's width.
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }

    /// Receives the picked day. The picker then asks to close through `on_open_change`.
    pub fn on_select(
        mut self,
        handler: impl Fn(&NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Receives the *next* open value.
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Receives the first day of the month to show next.
    pub fn on_month_change(
        mut self,
        handler: impl Fn(&NaiveDate, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_month_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A RenderOnce picker is rebuilt every frame, but focus has to stay on the same handle,
        // so it keeps its own under its id unless the caller passes one.
        let focus = self
            .focus_handle
            .unwrap_or_else(|| {
                let key = ElementId::NamedChild(Arc::new(self.id.clone()), "focus".into());
                window
                    .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .tab_stop(true);
        // Like CSS `:focus-visible`: the ring shows for keyboard use and after the form moves focus
        // here, not after a click.
        let focus_visible = focus_visible(&focus, window, cx);
        let theme = cx.theme();
        let ring = if self.invalid {
            Some(theme.destructive.opacity(0.2))
        } else {
            focus_visible.then(|| theme.ring.opacity(0.5))
        };
        let open = self.open;
        let open_handler = self.on_open_change.clone();

        let format = self.format.clone();
        let label = match self.range {
            Some(DateRange {
                start: Some(start),
                end: Some(end),
            }) => Some(SharedString::from(format!(
                "{} - {}",
                format(start),
                format(end)
            ))),
            Some(DateRange {
                start: Some(start),
                end: None,
            }) => Some(format(start)),
            Some(_) => None,
            None => self.selected.map(|date| format(date)),
        };
        let empty = label.is_none();
        let label = label.unwrap_or(self.placeholder);
        let label_color = if empty && self.muted_placeholder {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let chevron = self.icon == DatePickerIcon::Chevron;

        // icon), muted on hover, the label muted while empty.
        let trigger = div()
            .id("date-picker-trigger")
            .flex()
            .items_center()
            .gap_1p5()
            .w(self.width)
            .h(px(32.0))
            .pl(px(if self.icon == DatePickerIcon::Calendar {
                8.0
            } else {
                10.0
            }))
            .pr(px(if chevron { 8.0 } else { 10.0 }))
            .rounded(theme.radius_lg())
            .border_1()
            .border_color(match (self.invalid, focus_visible) {
                (true, _) => theme.destructive,
                (false, true) => theme.ring,
                (false, false) => theme.border,
            })
            .bg(theme.background)
            // The opaque background keeps the ring outside the border.
            .when_some(ring, |this, color| {
                this.shadow(vec![BoxShadow {
                    color,
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: px(3.),
                    inset: false,
                }])
            })
            .text_sm()
            .text_color(label_color)
            .cursor_pointer()
            .when(open, |this| {
                this.bg(theme.muted).text_color(theme.foreground)
            })
            .hover(|style| style.bg(theme.muted).text_color(theme.foreground))
            .when(self.icon == DatePickerIcon::Calendar, |this| {
                this.child(
                    svg()
                        .data(CALENDAR)
                        .flex_none()
                        .size(px(16.0))
                        .text_color(theme.foreground),
                )
            })
            .child(div().flex_1().min_w_0().truncate().child(label))
            .when(chevron, |this| {
                this.child(
                    svg()
                        .data(CHEVRON_DOWN)
                        .flex_none()
                        .size(px(16.0))
                        .text_color(theme.foreground),
                )
            });

        let on_select = self.on_select;
        let close = self.on_open_change.clone();
        let refocus = focus.clone();
        let mut calendar = Calendar::new("calendar")
            .month(self.month)
            .monday_first(self.monday_first)
            .caption_layout(self.caption)
            .months(self.months)
            .selected(self.selected)
            .on_select(move |date, window, cx| {
                if let Some(handler) = &on_select {
                    handler(&date, window, cx);
                }
                if let Some(close) = &close {
                    close(&false, window, cx);
                }
                // Back to the trigger, so the keyboard can reopen the calendar.
                window.focus(&refocus, cx);
            });
        if let Some(handler) = self.on_month_change {
            calendar =
                calendar.on_month_change(move |month, window, cx| handler(&month, window, cx));
        }
        if let Some(range) = self.range {
            calendar = calendar.range(range);
            if let Some(handler) = self.on_range_change {
                calendar =
                    calendar.on_range_change(move |range, window, cx| handler(&range, window, cx));
            }
        }

        let mut popover = Popover::new(self.id, self.open)
            .side(Side::Bottom)
            .align(Align::Start)
            // `w-auto`: as wide as the calendar. The popover's edge is a ring outside it.
            .width(px(28.0 * 7.0 * self.months as f32
                + 16.0 * (self.months as f32 - 1.0)
                + 16.0))
            .padded(false)
            .trigger(trigger)
            .child(calendar);
        if let Some(handler) = self.on_open_change {
            let focus = focus.clone();
            popover = popover.on_open_change(move |open, window, cx| {
                handler(open, window, cx);
                return_focus(*open, &focus, window, cx);
            });
        }

        // The trigger's focus is tracked around the whole popover, which the calendar renders
        // inside even though it floats elsewhere: focus in the calendar still counts as in the
        // picker, so a form doesn't see it blur when it opens.
        div()
            .flex()
            .track_focus(&focus)
            .end_visible_focus_on_press(&focus, cx)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                // Opening moves focus into the calendar, so the key's release can't also click
                // the trigger and close it again.
                if !open && matches!(event.keystroke.key.as_str(), "down" | "enter" | "space") {
                    if let Some(handler) = &open_handler {
                        handler(&true, window, cx);
                    }
                    cx.stop_propagation();
                }
            })
            .child(popover)
    }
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
