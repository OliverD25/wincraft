//! Looks for the files of one project's tasks again, without reading its
//! list: a file may have come or gone since.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::files::{self, Files};
use super::read::Project;
use super::TasksUi;

/// What a look found: the project, its files that are there and those gone.
pub(super) type Looked = (PathBuf, Arc<Files>, Arc<Files>);

fn look(project: &Project) -> Looked {
    let (list, repo) = (&project.file, &project.path);
    let there = files::there(&files::named(&project.tasks), list, repo);
    let gone = files::gone(&files::surely(&project.tasks), list, repo);
    (project.path.clone(), Arc::new(there), Arc::new(gone))
}

impl TasksUi {
    pub fn look_again(&mut self, path: &Path) {
        let mut all = self.projects.iter().flat_map(|all| all.iter());
        let Some(project) = all.find(|project| project.path == path).cloned() else {
            return;
        };
        // A test has no thread to wait for.
        if cfg!(test) {
            return self.take_looked(look(&project));
        }
        let background = Arc::clone(&self.background);
        let started = deck_engine::workers::run(move || {
            let looked = look(&project);
            if let Ok(mut background) = background.lock() {
                background.looked = Some(looked);
            }
            crate::plugins::fleet::monitors::wake();
        });
        if let Err(err) = started {
            log::warn!("Fleet: could not look for the files of a task: {err}");
        }
    }

    pub(super) fn take_looked(&mut self, (path, there, gone): Looked) {
        let Some(projects) = &mut self.projects else {
            return;
        };
        let at = projects.iter().position(|project| project.path == path);
        let same = |at: usize| projects[at].files == there && projects[at].gone == gone;
        if let Some(at) = at.filter(|at| !same(*at)) {
            let project = &mut Arc::make_mut(projects)[at];
            (project.files, project.gone) = (there, gone);
        }
    }
}
