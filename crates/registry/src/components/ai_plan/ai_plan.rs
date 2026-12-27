use std::time::Duration;

use gpui::{Context, Task, Window, div, prelude::*, px, relative};

use crate::components::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::components::message::{Message, MessageAlign};
use crate::components::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};
use crate::primitives::icons::{CIRCLE, CIRCLE_CHECK, CIRCLE_DOT, ROUTE};
use crate::primitives::theme::ActiveTheme;

/// Each step takes 1.2s; the answer then streams a word every 20ms.
const STEP: Duration = Duration::from_millis(1200);
const CHUNK: Duration = Duration::from_millis(20);

const QUESTION: &str = "Migrate the dialog components to Base UI.";
const TITLE: &str = "Plan: migrate to Base UI";
const ANSWER: &str = "Migrated Dialog and AlertDialog. The type checker passes.";

const STEPS: [&str; 4] = [
    "Install @base-ui/react",
    "Replace the Radix imports",
    "Rename asChild to render",
    "Run the type checker",
];

pub struct PlanPattern {
    /// `None` until the plan arrives; then how many steps are done. The next one is running.
    done: Option<usize>,
    /// Words of the answer shown so far.
    words: usize,
    /// The plan opens when it arrives and stays open until the reader closes it.
    open: bool,
    busy: bool,
    stream: Option<Task<()>>,
}

impl Default for PlanPattern {
    /// Starts on the finished transcript.
    fn default() -> Self {
        Self {
            done: Some(STEPS.len()),
            words: ANSWER.split_inclusive(' ').count(),
            open: true,
            busy: false,
            stream: None,
        }
    }
}

impl PlanPattern {
    fn replay(&mut self, cx: &mut Context<Self>) {
        self.done = Some(0);
        self.words = 0;
        self.open = true;
        self.busy = true;
        self.stream = Some(cx.spawn(async move |this, cx| {
            for done in 1..=STEPS.len() {
                cx.background_executor().timer(STEP).await;
                if this
                    .update(cx, |this, cx| {
                        this.done = Some(done);
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            for _ in 0..ANSWER.split_inclusive(' ').count() {
                cx.background_executor().timer(CHUNK).await;
                if this
                    .update(cx, |this, cx| {
                        this.words += 1;
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.busy = false;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl Render for PlanPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Plays on load; the preview's corner button reloads it to play again.
        if self.stream.is_none() {
            self.replay(cx);
        }
        let fg = cx.theme().foreground;
        let answer: String = ANSWER.split_inclusive(' ').take(self.words).collect();

        let plan = self.done.map(|done| {
            let running = self.busy && done < STEPS.len();
            let line = TraceLine::new("plan", TITLE)
                .icon(ROUTE)
                .description(format!("{done} of {} done", STEPS.len()))
                .status(if running {
                    TraceStatus::Running
                } else {
                    TraceStatus::Done
                });
            let steps = STEPS.iter().enumerate().map(|(ix, title)| {
                let (icon, status) = if ix < done {
                    (CIRCLE_CHECK, TraceStatus::Done)
                } else if ix == done {
                    (
                        CIRCLE_DOT,
                        if self.busy {
                            TraceStatus::Running
                        } else {
                            TraceStatus::Done
                        },
                    )
                } else {
                    (CIRCLE, TraceStatus::Pending)
                };
                TraceLine::new(("step", ix), *title)
                    .icon(icon)
                    .status(status)
            });
            Trace::new().child(
                TraceCollapsible::new("row", self.open, line)
                    .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                        this.open = *open;
                        cx.notify();
                    }))
                    .child(Trace::new().children(steps)),
            )
        });

        div()
            .w(px(384.0))
            .min_h(px(288.0))
            .flex()
            .flex_col()
            .gap_4()
            .py_6()
            .text_sm()
            .child(
                Message::new().align(MessageAlign::End).child(
                    Bubble::new("question")
                        .align(BubbleAlign::End)
                        .variant(BubbleVariant::Muted)
                        .child(QUESTION),
                ),
            )
            .when_some(plan, |this, plan| {
                this.child(Message::new().child(
                    div().flex().flex_col().gap_4().w_full().child(plan).when(
                        !answer.is_empty(),
                        |this| {
                            this.child(
                                div()
                                    .line_height(relative(1.4286))
                                    .text_color(fg)
                                    .child(answer),
                            )
                        },
                    ),
                ))
            })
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
