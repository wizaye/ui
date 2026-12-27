use std::time::Duration;

use gpui::{Context, Task, Window, div, prelude::*, px};

use crate::components::bubble::{Bubble, BubbleAlign, BubbleVariant};
use crate::components::message::{Message, MessageAlign};
use crate::components::trace::{Trace, TraceCollapsible, TraceLine};
use crate::primitives::icons::{ARROW_UP_RIGHT, GLOBE};
use crate::primitives::theme::ActiveTheme;

/// The mock transport's pace: one word every 20ms.
const CHUNK: Duration = Duration::from_millis(20);

const QUESTION: &str = "How do I start an Astro project with pnpm?";
const ANSWER: &str = "Run pnpm create astro@latest and follow the prompts. It scaffolds the project and installs the dependencies.";

/// (url, title). The agent cited the Astro docs twice; the list keeps the first.
const SOURCES: [(&str, &str); 4] = [
    (
        "https://docs.astro.build/en/install-and-setup/",
        "Install Astro | docs.astro.build",
    ),
    (
        "https://www.npmjs.com/package/create-astro",
        "create-astro | npmjs.com",
    ),
    (
        "https://docs.astro.build/en/install-and-setup/",
        "Install Astro | docs.astro.build",
    ),
    ("https://pnpm.io/cli/create", "pnpm create | pnpm.io"),
];

pub struct SourcesPattern {
    /// Whether the assistant's turn has started.
    replied: bool,
    /// Words of the answer shown so far.
    words: usize,
    /// The sources arrive together, after the text.
    sourced: bool,
    open: bool,
    busy: bool,
    stream: Option<Task<()>>,
}

impl Default for SourcesPattern {
    /// Starts on the finished transcript.
    fn default() -> Self {
        Self {
            replied: true,
            words: ANSWER.split_inclusive(' ').count(),
            sourced: true,
            open: true,
            busy: false,
            stream: None,
        }
    }
}

impl SourcesPattern {
    fn replay(&mut self, cx: &mut Context<Self>) {
        // The trace row mounts again, so it opens again.
        *self = Self {
            replied: true,
            words: 0,
            sourced: false,
            open: true,
            busy: true,
            stream: None,
        };
        self.stream = Some(cx.spawn(async move |this, cx| {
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
                this.sourced = true;
                this.busy = false;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl Render for SourcesPattern {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Plays on load; the preview's corner button reloads it to play again.
        if self.stream.is_none() {
            self.replay(cx);
        }
        let theme = cx.theme();
        let answer: String = ANSWER.split_inclusive(' ').take(self.words).collect();

        let mut unique: Vec<(&str, &str)> = Vec::new();
        for (url, title) in SOURCES {
            if !unique.iter().any(|(seen, _)| *seen == url) {
                unique.push((url, title));
            }
        }

        let sources = self.sourced.then(|| {
            let links = unique.iter().enumerate().map(|(ix, (url, title))| {
                let url = url.to_string();
                TraceLine::new(("source", ix), *title)
                    .indicator(ARROW_UP_RIGHT)
                    .on_click(move |_, _, cx| cx.open_url(&url))
            });
            Trace::new().child(
                TraceCollapsible::new(
                    "sources",
                    self.open,
                    TraceLine::new("sources-title", format!("Used {} sources", unique.len()))
                        .icon(GLOBE),
                )
                .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                    this.open = *open;
                    cx.notify();
                }))
                .child(Trace::new().children(links)),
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
            .text_color(theme.foreground)
            .child(
                Message::new().align(MessageAlign::End).child(
                    Bubble::new("question")
                        .align(BubbleAlign::End)
                        .variant(BubbleVariant::Muted)
                        .child(QUESTION),
                ),
            )
            .when(self.replied, |this| {
                this.child(
                    Message::new().child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .w_full()
                            .line_height(px(20.0))
                            .when(!answer.is_empty(), |this| this.child(answer))
                            .children(sources),
                    ),
                )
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
