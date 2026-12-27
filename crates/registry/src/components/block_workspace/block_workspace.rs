use crate::components::block_project_summary::ProjectSummary;
use crate::components::block_task_list::{Task, TaskList};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::primitives::{icons::*, theme::Theme};
use gpui::{App, Context, Entity, FontWeight, Window, div, prelude::*, px, rgb};

pub struct Project {
    pub title: &'static str,
    pub colors: [u32; 2],
    pub tasks: Vec<Task>,
}

pub fn sample_projects() -> Vec<Project> {
    vec![
        Project {
            title: "Product launch",
            colors: [0x392989, 0x8862fa],
            tasks: vec![
                Task::new("Finalize the welcome flow", "Design", true),
                Task::new("Check keyboard navigation", "Engineering", true),
                Task::new("Record the walkthrough", "Content", false),
                Task::new("Invite the beta group", "Research", false),
                Task::new("Publish release notes", "Launch", false),
            ],
        },
        Project {
            title: "Brand studio",
            colors: [0x8c293e, 0xf07544],
            tasks: vec![
                Task::new("Choose a type scale", "Design", true),
                Task::new("Review the icon set", "Design", false),
                Task::new("Export the brand kit", "Assets", false),
            ],
        },
        Project {
            title: "Field research",
            colors: [0x104846, 0x189d86],
            tasks: vec![
                Task::new("Draft interview questions", "Planning", true),
                Task::new("Schedule interviews", "Research", true),
                Task::new("Tag recordings", "Research", true),
                Task::new("Share key findings", "Report", false),
            ],
        },
    ]
}

pub type Projects = Entity<Vec<Project>>;
pub type OpenProject = Box<dyn FnMut(usize, Projects, &mut App)>;

pub struct Workspace {
    projects: Projects,
    selected: usize,
    remaining: bool,
    sidebar: bool,
    open_project: Option<OpenProject>,
}

impl Workspace {
    pub fn new(
        projects: Projects,
        selected: usize,
        sidebar: bool,
        open_project: Option<OpenProject>,
        cx: &mut Context<Self>,
    ) -> Self {
        // Each window observes the same data, while navigation and filters stay local.
        cx.observe(&projects, |_, _, cx| cx.notify()).detach();
        Self {
            projects,
            selected,
            remaining: false,
            sidebar,
            open_project,
        }
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let wide = window.viewport_size().width >= px(680.);
        let mode = Theme::current(cx);
        let c = mode.palette();
        let projects = self.projects.read(cx);
        if projects.is_empty() {
            return div()
                .size_full()
                .bg(c.background)
                .text_color(c.foreground)
                .p_6()
                .child("No projects yet");
        }
        self.selected = self.selected.min(projects.len() - 1);
        let project = &projects[self.selected];
        let index = self.selected;
        let done = project.tasks.iter().filter(|task| task.done).count();
        let shared = self.projects.clone();
        let checklist = TaskList::new(("tasks", index), &project.tasks)
            .remaining_only(self.remaining)
            .on_change(move |row, done, _, cx| {
                shared.update(cx, |projects, cx| {
                    projects[index].tasks[row].done = done;
                    cx.notify();
                });
            });
        let navigation =
            div()
                .h_full()
                .w(px(210.))
                .flex_none()
                .flex()
                .flex_col()
                .p_4()
                .gap_1()
                .border_r_1()
                .border_color(c.border)
                .bg(rgb(if mode == Theme::Light {
                    0xfafafa
                } else {
                    0x111111
                }))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py_3()
                        .child(
                            div()
                                .size(px(30.))
                                .rounded_lg()
                                .bg(c.foreground)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon(LAYERS).text_color(c.background)),
                        )
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Orbit"),
                        ),
                )
                .child(
                    div()
                        .mt_6()
                        .px_2()
                        .mb_2()
                        .text_xs()
                        .text_color(c.muted)
                        .child("Projects"),
                )
                .children(projects.iter().enumerate().map(|(i, p)| {
                    let active = index == i;
                    div()
                        .id(("project", i))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .cursor_pointer()
                        .hover(|s| s.bg(c.secondary))
                        .when(active, |s| {
                            s.bg(c.secondary).font_weight(FontWeight::MEDIUM)
                        })
                        .child(div().size(px(9.)).rounded_sm().bg(rgb(p.colors[1])))
                        .child(p.title)
                        .child(
                            div().ml_auto().text_xs().text_color(c.muted).child(
                                p.tasks.iter().filter(|task| !task.done).count().to_string(),
                            ),
                        )
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.selected = i;
                            view.remaining = false;
                            cx.notify();
                        }))
                }))
                .child(
                    div()
                        .mt_auto()
                        .flex()
                        .items_center()
                        .gap_2()
                        .p_2()
                        .child(
                            div()
                                .size(px(30.))
                                .rounded_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .bg(c.secondary)
                                .text_color(c.foreground)
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("AM"),
                        )
                        .child("Alex Morgan"),
                );
        let header = div()
            .flex()
            .items_center()
            .gap_2()
            .h(px(34.))
            .flex_none()
            .text_color(c.muted)
            .child(icon(FOLDER).text_color(c.muted))
            .when(wide, |el| {
                el.child(if self.sidebar { "Workspace" } else { "Project" })
                    .child("/")
            })
            .when(!self.sidebar || wide, |el| {
                el.child(div().text_color(c.foreground).child(project.title))
            })
            .when(self.sidebar && !wide, |el| {
                el.child(
                    Button::new("next-project", project.title)
                        .variant(ButtonVariant::Outline)
                        .trailing(icon(CHEVRON_DOWN).text_color(c.foreground))
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.selected = (view.selected + 1) % view.projects.read(cx).len();
                            view.remaining = false;
                            cx.notify();
                        })),
                )
            })
            .child(div().flex_1())
            .when(self.open_project.is_some(), |header| {
                header.child(
                    Button::new("open", "Open window")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Small)
                        .leading(icon(EXTERNAL_LINK).size(px(14.)).text_color(c.foreground))
                        .on_click(cx.listener(|view, _, _, cx| {
                            if let Some(open) = &mut view.open_project {
                                open(view.selected, view.projects.clone(), cx);
                            }
                        })),
                )
            })
            .child(
                Button::new("theme", "Toggle theme")
                    .variant(ButtonVariant::Ghost)
                    .icon_only(
                        icon(if mode == Theme::Dark { SUN } else { MOON }).text_color(c.foreground),
                    )
                    .on_click(move |_, _, cx| mode.opposite().set(cx)),
            );
        let filters = div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                div()
                    .mr_auto()
                    .text_lg()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Tasks"),
            )
            .children([(false, "All"), (true, "Remaining")].into_iter().map(
                |(remaining, label)| {
                    Button::new(label, label)
                        .size(ButtonSize::Small)
                        .variant(if self.remaining == remaining {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.remaining = remaining;
                            cx.notify();
                        }))
                },
            ));
        let style = cx.try_global::<crate::primitives::theme::Design>().copied();
        let [start, end] = style.map_or(project.colors, |s| [s.accent, s.accent]);
        let rtl = crate::primitives::theme::Controls::current(cx).rtl;
        div()
            .size_full()
            .flex()
            .bg(c.background)
            .text_color(c.foreground)
            .text_sm()
            .when(cfg!(target_family = "wasm"), |el| el.font_family("Geist"))
            .when_some(style, |d, s| d.font_family(s.font))
            .when(rtl, |d| d.flex_row_reverse())
            .when(self.sidebar && wide, |root| root.child(navigation))
            .child(
                div()
                    .id("content")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(940.))
                            .mx_auto()
                            .flex()
                            .flex_col()
                            .p(if wide { px(24.) } else { px(14.) })
                            .gap(px(style.map_or(20., |s| s.spacing)))
                            .child(header)
                            .child(
                                ProjectSummary::new(project.title, done, project.tasks.len())
                                    .colors(start, end),
                            )
                            .child(filters)
                            .child(checklist),
                    ),
            )
    }
}
