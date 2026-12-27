pub use crate::components::block_workspace::Workspace as View;
use crate::components::block_workspace::{self, Project};

/// Replace these in-memory projects with data from your application.
pub fn sample_projects() -> Vec<Project> {
    block_workspace::sample_projects()
}
