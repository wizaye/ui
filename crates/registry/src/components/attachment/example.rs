use std::time::Duration;

use gpui::{Context, Entity, Task, Window, div, prelude::*, px, svg};

use crate::components::attachment::{Attachment, AttachmentGroup, AttachmentState};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::TextInput;
use crate::components::spinner::Spinner;
use crate::primitives::icons::{ARROW_UP, FILE_CODE, FILE_TEXT, FILE_VIDEO, REFRESH_CCW, X};
use crate::primitives::theme::ActiveTheme;

const UPLOAD_TIME: Duration = Duration::from_millis(2500);

struct File {
    id: usize,
    name: &'static str,
    details: &'static str,
    icon: &'static [u8],
    state: AttachmentState,
}

#[derive(Default)]
pub struct View {
    files: Vec<File>,
    composer: Option<Entity<TextInput>>,
    uploads: Vec<Task<()>>,
}

impl View {
    fn upload(&mut self, id: usize, cx: &mut Context<Self>) {
        if let Some(file) = self.files.iter_mut().find(|file| file.id == id) {
            file.state = AttachmentState::Uploading;
        }
        self.uploads.push(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UPLOAD_TIME).await;
            this.update(cx, |this, cx| {
                if let Some(file) = this.files.iter_mut().find(|file| file.id == id) {
                    file.state = AttachmentState::Done;
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }
}

impl Render for View {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            if self.composer.is_none() {
                self.composer = Some(cx.new(|cx| {
                    TextInput::new(cx)
                        .placeholder("Ask about these files...")
                        .bare()
                }));
                self.files = vec![
                    File {
                        id: 0,
                        name: "q3-sales.pdf",
                        details: "PDF · 2.4 MB",
                        icon: FILE_TEXT,
                        state: AttachmentState::Done,
                    },
                    File {
                        id: 1,
                        name: "schema.ts",
                        details: "TypeScript · 18 KB",
                        icon: FILE_CODE,
                        state: AttachmentState::Done,
                    },
                    File {
                        id: 2,
                        name: "demo.mov",
                        details: "Upload failed",
                        icon: FILE_VIDEO,
                        state: AttachmentState::Error,
                    },
                ];
                self.upload(1, cx);
            }
            let theme = cx.theme();
            let (muted_fg, primary_fg) = (theme.muted_foreground, theme.primary_foreground);
            let icon =
                |data: &'static [u8], color| svg().data(data).size(px(14.0)).text_color(color);

            let attachments = self.files.iter().map(|file| {
                let id = file.id;
                let uploading = file.state == AttachmentState::Uploading;
                let failed = file.state == AttachmentState::Error;
                let attachment = Attachment::new(("file", id))
                    .title(file.name)
                    .description(if uploading {
                        "Uploading..."
                    } else {
                        file.details
                    })
                    .state(file.state)
                    .map(|this| {
                        if uploading {
                            this.media(Spinner::new().color(muted_fg))
                        } else {
                            this.icon(file.icon)
                        }
                    });
                let attachment = if failed {
                    attachment.action(
                        Button::new(("retry", id), "")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::ExtraSmall)
                            .icon_only(icon(REFRESH_CCW, muted_fg))
                            .on_click(cx.listener(move |this, _, _, cx| this.upload(id, cx))),
                    )
                } else {
                    attachment
                };
                attachment.action(
                    Button::new(("remove", id), "")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::ExtraSmall)
                        .icon_only(icon(X, muted_fg))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.files.retain(|file| file.id != id);
                            cx.notify();
                        })),
                )
            });

            let composer = self.composer.clone();
            div()
                .w_full()
                .max_w(px(648.0))
                .flex()
                .flex_col()
                .gap_3()
                .p_3()
                .rounded(theme.radius + px(4.0))
                .border_1()
                .border_color(theme.input)
                .bg(theme.background)
                .shadow_xs()
                .child(AttachmentGroup::new("files").children(attachments))
                .when(self.files.is_empty(), |this| {
                    this.child(
                        div()
                            .text_sm()
                            .text_color(muted_fg)
                            .child("No files attached."),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().min_w_0().children(composer))
                        .child(
                            Button::new("send", "")
                                .size(ButtonSize::Medium)
                                .rounded_full()
                                .icon_only(icon(ARROW_UP, primary_fg)),
                        ),
                )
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
