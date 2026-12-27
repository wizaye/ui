use crate::components::block_workspace::{Workspace, sample_projects};
use gpui::{Context, Window, prelude::*};

#[derive(Default)]
pub struct View;

impl Render for View {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.use_state(cx, |_, cx| {
            let projects = cx.new(|_| sample_projects());
            Workspace::new(projects, 0, true, None, cx)
        })
    }
}
