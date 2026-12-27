use gpui::{Context, Entity, SharedString, Window, div, prelude::*, px};

use crate::components::input::TextInput;
use crate::components::questionnaire::{
    Questionnaire, QuestionnaireChoice, QuestionnaireQuestion, QuestionnaireShortcuts,
    QuestionnaireState,
};
use crate::components::toast::{Toast, Toaster, toast};

pub struct View {
    state: QuestionnaireState,
    another: Option<Entity<TextInput>>,
}

impl Default for View {
    fn default() -> Self {
        Self {
            state: QuestionnaireState::default(),
            another: None,
        }
    }
}

fn picked(state: &QuestionnaireState, ix: usize) -> SharedString {
    let answer = state.answer(ix);
    if answer.is_empty() {
        "None".into()
    } else {
        answer.join(", ").into()
    }
}

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = crate::primitives::theme::Theme::current(cx).palette();
        let content = {
            let _ = &window;
            let another = self
                .another
                .get_or_insert_with(|| {
                    cx.new(|cx| TextInput::new(cx).placeholder("Describe another feature…"))
                })
                .clone();
            let questions = vec![
                QuestionnaireQuestion::new("What should the agent build next?")
                    .description("Choose a direction or describe another task.")
                    .choice(
                        QuestionnaireChoice::new("tool-calls", "Tool call timeline")
                            .description("Show what the agent ran and what came back.")
                            .medium(),
                    )
                    .choice(
                        QuestionnaireChoice::new("approvals", "Approval checkpoints")
                            .description("Ask before sensitive or destructive actions.")
                            .medium(),
                    )
                    .choice(
                        QuestionnaireChoice::new("handoffs", "Sub-agent handoffs")
                            .description("Make delegated work and results easier to follow.")
                            .medium(),
                    )
                    .input(another.clone()),
                QuestionnaireQuestion::new("What should every progress update include?")
                    .description("Select all that apply, or skip this question.")
                    .choice(QuestionnaireChoice::new("progress", "Progress").medium())
                    .choice(QuestionnaireChoice::new("decisions", "Decisions").medium())
                    .choice(QuestionnaireChoice::new("risks", "Risks").medium())
                    .choice(QuestionnaireChoice::new("next-step", "Next step").medium())
                    .multiple(true)
                    .required(false),
                QuestionnaireQuestion::new("When should work begin?")
                    .description("Choose when the agent should begin the work.")
                    .choice(QuestionnaireChoice::new("now", "Start now").medium())
                    .choice(
                        QuestionnaireChoice::new("next-cycle", "Next development cycle").medium(),
                    )
                    .choice(QuestionnaireChoice::new("backlog", "Add it to the backlog").medium()),
            ];
            let questionnaire = Questionnaire::new("View", questions, &self.state)
                .shortcuts(QuestionnaireShortcuts::Letters)
                .submit_label("Save plan")
                .on_change(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                    this.state = state.clone();

                    cx.notify();
                }))
                .on_submit(cx.listener(|this, state: &QuestionnaireState, _, cx| {
                    let _ = this;
                    toast(
                        Toast::new("Agent plan saved").description(SharedString::from(format!(
                            "Direction: {} · Progress signals: {} · Timing: {}",
                            picked(state, 0),
                            picked(state, 1),
                            picked(state, 2)
                        ))),
                        cx,
                    );
                }));

            div()
                .w(px(448.0))
                .h(px(496.0))
                .flex()
                .flex_col()
                .justify_end()
                .child(questionnaire)
                .child(Toaster::new())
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
