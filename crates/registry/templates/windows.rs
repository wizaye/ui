use super::options;
use crate::components::block_workspace::OpenProject;
use crate::view::View;
use gpui::{AppContext, WindowHandle};
use std::{cell::RefCell, collections::HashMap, rc::Rc};

/// An entry is pending until the operating system finishes opening the window.
pub fn project_windows() -> OpenProject {
    let windows = Rc::new(RefCell::new(
        HashMap::<usize, Option<WindowHandle<View>>>::new(),
    ));
    Box::new(move |index, projects, cx| {
        match windows.borrow().get(&index) {
            Some(None) => return,
            Some(Some(handle))
                if handle
                    .update(cx, |_, window, _| window.activate_window())
                    .is_ok() =>
            {
                return;
            }
            _ => {}
        }
        let title = projects.read(cx)[index].title;
        let windows = windows.clone();
        windows.borrow_mut().insert(index, None);
        let opening = cx.open_window(options(title, false, cx), move |_, cx| {
            cx.new(|cx| View::new(projects, index, false, None, cx))
        });
        cx.spawn(async move |_| match opening.await {
            Ok(handle) => {
                windows.borrow_mut().insert(index, Some(handle));
            }
            Err(error) => {
                windows.borrow_mut().remove(&index);
                eprintln!("Could not open {title}: {error}");
            }
        })
        .detach();
    })
}
