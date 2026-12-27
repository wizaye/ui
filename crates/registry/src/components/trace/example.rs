use std::time::Duration;

use gpui::{Context, Task, Window, div, prelude::*, px};

use crate::components::trace::{Trace, TraceCollapsible, TraceLine, TraceStatus};
use crate::primitives::icons::{ARROW_UP_RIGHT, FILE, GLOBE, PENCIL, SEARCH, TERMINAL};

const STEP: Duration = Duration::from_millis(1100);
const MONO: &str = if cfg!(target_family = "wasm") {
    // The browser preview bundles Geist, without the optional Mono family.
    "Geist"
} else if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "monospace"
};

struct Step {
    icon: &'static [u8],
    title: &'static str,

    running_title: Option<&'static str>,
    description: Option<&'static str>,
    output: Option<&'static str>,
    failed: bool,
    link: bool,
}

const STEPS: [Step; 7] = [
    Step {
        icon: SEARCH,
        title: "Searched for minimumReleaseAge",
        running_title: None,
        description: Some("3 results"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: GLOBE,
        title: "Read the pnpm settings docs",
        running_title: None,
        description: None,
        output: None,
        failed: false,
        link: true,
    },
    Step {
        icon: FILE,
        title: "Read pnpm-workspace.yaml",
        running_title: None,
        description: Some("42 lines"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: PENCIL,
        title: "Edited pnpm-workspace.yaml",
        running_title: None,
        description: Some("+2 -1"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: TERMINAL,
        title: "Ran pnpm test, 1 failed",
        running_title: Some("Running pnpm test"),
        description: Some("4.2s"),
        output: Some(
            "FAIL  registry/resolve.test.ts\nExpected minimumReleaseAge to be 1440, got \"1440\"",
        ),
        failed: true,
        link: false,
    },
    Step {
        icon: PENCIL,
        title: "Edited pnpm-workspace.yaml",
        running_title: None,
        description: Some("+1 -1"),
        output: None,
        failed: false,
        link: false,
    },
    Step {
        icon: TERMINAL,
        title: "Ran pnpm test",
        running_title: None,
        description: Some("3.9s"),
        output: Some("Test Files  12 passed (12)\n     Tests  48 passed (48)"),
        failed: false,
        link: false,
    },
];

#[derive(Default)]
pub struct View {
    progress: usize,

    open: [Option<bool>; STEPS.len()],
    ticker: Option<Task<()>>,
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            if self.ticker.is_none() {
                self.ticker = Some(cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor().timer(STEP).await;
                        let finished = this
                            .update(cx, |this, cx| {
                                this.progress += 1;
                                cx.notify();
                                this.progress >= STEPS.len()
                            })
                            .unwrap_or(true);
                        if finished {
                            break;
                        }
                    }
                }));
            }

            let rows = STEPS.iter().enumerate().map(|(ix, step)| {
                let status = if ix < self.progress {
                    if step.failed {
                        TraceStatus::Error
                    } else {
                        TraceStatus::Done
                    }
                } else if ix == self.progress {
                    TraceStatus::Running
                } else {
                    TraceStatus::Pending
                };
                let title = match (status, step.running_title) {
                    (TraceStatus::Running | TraceStatus::Pending, Some(running)) => running,
                    _ => step.title,
                };
                let line = TraceLine::new(("line", ix), title)
                    .icon(step.icon)
                    .status(status)
                    .when_some(
                        step.description.filter(|_| status != TraceStatus::Pending),
                        |this, description| this.description(description),
                    );

                match step.output {
                    Some(output) => {
                        let open = self.open[ix].unwrap_or(status == TraceStatus::Running);
                        TraceCollapsible::new(("step", ix), open, line)
                            .on_open_change(cx.listener(move |this, open: &bool, _, cx| {
                                this.open[ix] = Some(*open);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .font_family(MONO)
                                    .text_xs()
                                    .children(output.lines().map(|line| div().child(line))),
                            )
                            .into_any_element()
                    }
                    None if step.link => line
                        .indicator(ARROW_UP_RIGHT)
                        .on_click(|_, _, _| {})
                        .into_any_element(),
                    None => line.into_any_element(),
                }
            });

            div()
                .w(px(440.0))
                .h(px(300.0))
                .child(Trace::new().children(rows))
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
