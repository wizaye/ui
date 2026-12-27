use crate::components::block_task_list::{Task, TaskList};
use crate::primitives::theme::ActiveTheme;
use gpui::{Context, Window, div, prelude::*, px};
pub struct View {
    tasks: Vec<Task>,
}
impl Default for View {
    fn default() -> Self {
        Self {
            tasks: vec![
                Task::new("Review onboarding", "Design", true),
                Task::new("Write release notes", "Content", false),
                Task::new("Publish the build", "Release", false),
            ],
        }
    }
}
impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let tasks = TaskList::new("tasks", &self.tasks).on_change(move |index, done, _, cx| {
            let _ = view.update(cx, |view, cx| {
                view.tasks[index].done = done;
                cx.notify();
            });
        });
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .px_4()
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .bg(cx.theme().background)
            .child(div().w_full().max_w(px(520.)).child(tasks))
    }
}
