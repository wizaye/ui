use crate::components::checkbox::Checkbox;
use crate::primitives::theme::ActiveTheme;
use gpui::{App, ElementId, SharedString, Window, div, prelude::*, px};
use std::rc::Rc;

#[derive(Clone)]
pub struct Task {
    pub title: SharedString,
    pub category: SharedString,
    pub done: bool,
}

impl Task {
    pub fn new(
        title: impl Into<SharedString>,
        category: impl Into<SharedString>,
        done: bool,
    ) -> Self {
        Self {
            title: title.into(),
            category: category.into(),
            done,
        }
    }
}

type Change = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;

/// A controlled checklist. Filtering keeps the original indices for callbacks.
#[derive(IntoElement)]
pub struct TaskList {
    id: ElementId,
    tasks: Vec<Task>,
    remaining: bool,
    change: Option<Change>,
}

impl TaskList {
    pub fn new(id: impl Into<ElementId>, tasks: &[Task]) -> Self {
        Self {
            id: id.into(),
            tasks: tasks.to_vec(),
            remaining: false,
            change: None,
        }
    }

    pub fn remaining_only(mut self, enabled: bool) -> Self {
        self.remaining = enabled;
        self
    }

    pub fn on_change(
        mut self,
        change: impl Fn(usize, bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}

impl RenderOnce for TaskList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let compact = window.viewport_size().width < px(420.);
        let mut list = div()
            .id(self.id)
            .flex()
            .flex_col()
            .w_full()
            .rounded_xl()
            .border_1()
            .border_color(t.border)
            .bg(t.card)
            .text_color(t.card_foreground);
        let mut empty = true;
        for (index, task) in self.tasks.into_iter().enumerate() {
            if self.remaining && task.done {
                continue;
            }
            let mut check = Checkbox::new(("task", index), task.title, task.done).plain_label(true);
            if let Some(change) = self.change.clone() {
                check = check.on_change(move |done, window, cx| change(index, *done, window, cx));
            }
            list = list.child(
                div()
                    .min_h(px(50.))
                    .py_2()
                    .flex_none()
                    .px_4()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .when(!empty, |row| row.border_t_1().border_color(t.border))
                    .child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .when(task.done, |el| el.opacity(0.65))
                            .child(check),
                    )
                    .when(!compact, |row| {
                        row.child(
                            div()
                                .flex_none()
                                .rounded_md()
                                .py_1()
                                .px_2()
                                .text_xs()
                                .bg(t.muted)
                                .text_color(t.muted_foreground)
                                .child(task.category),
                        )
                    }),
            );
            empty = false;
        }
        list.when(empty, |list| {
            list.child(div().p_5().text_sm().text_color(t.muted_foreground).child(
                if self.remaining {
                    "All caught up"
                } else {
                    "No tasks yet"
                },
            ))
        })
    }
}
