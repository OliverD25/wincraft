//! The files and folders of the project that a task names, as a link
//! (`[the plan](plan.md)`) or as code (`clips/first.mp4`). Agents write a
//! link from the folder of the task list and a code from the project's
//! folder, and mix the two, so both are tried, in the copy that was read
//! and in the main folder: a worktree has no files that git ignores.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use super::parse::Task;
use super::steps::{self, Piece};

/// The codes of a list that name a file or a folder that is there.
pub type Files = BTreeSet<String>;

const LONGEST: usize = 260;
/// The folder beside the repository where the user and agents exchange
/// files: `_io/plan.pdf`.
const BESIDE: &str = "_io";

/// The codes of the tasks that are written like a path.
pub fn named(tasks: &[Task]) -> Files {
    let mut found = Files::new();
    for task in tasks {
        steps::read(&task.raw, task.line).each_text(|pieces| {
            for piece in pieces {
                if let Piece::Code(words) = piece {
                    if is_like_a_path(words) {
                        found.insert(words.clone());
                    }
                }
            }
        });
    }
    found
}

/// Those of `named` that are on the disk now. `repo`: the main folder.
pub fn there(named: &Files, list: &Path, repo: &Path) -> Files {
    let is_there = |words: &&String| by_code(list, repo, words).is_some();
    named.iter().filter(is_there).cloned().collect()
}

/// A lone word such as `review` is a command more often than a folder.
fn is_like_a_path(words: &str) -> bool {
    words.len() <= LONGEST
        && words.contains(['/', '\\', '.'])
        && !words.contains(['*', '?', '"', '<', '>', '|', '\n'])
        && !words.contains("://")
}

/// The file or folder a code names, and its line.
pub fn by_code(list: &Path, repo: &Path, words: &str) -> Option<(PathBuf, usize)> {
    let docs = list.parent()?;
    let (path, line) = path_and_line(words)?;
    let mut bases = vec![docs.parent()?, repo];
    if path.components().next() == Some(Component::Normal(BESIDE.as_ref())) {
        bases.extend(
            [docs.parent()?.parent(), repo.parent()]
                .into_iter()
                .flatten(),
        );
    }
    let main = repo.join("docs");
    bases.extend([docs, &main]);
    first(&bases, &path, line)
}

/// The file or folder a link names, and its line: "../src/main.rs:12" or
/// "plan.md#L12".
pub fn by_link(list: &Path, repo: &Path, url: &str) -> Option<(PathBuf, usize)> {
    let docs = list.parent()?;
    let (path, line) = path_and_line(&url.replace("%20", " "))?;
    let main = repo.join("docs");
    first(&[docs, &main, docs.parent()?, repo], &path, line)
}

fn first(bases: &[&Path], path: &Path, line: usize) -> Option<(PathBuf, usize)> {
    let mut places = bases.iter().map(|base| base.join(path));
    Some((places.find(|place| place.exists())?, line))
}

/// None for a path that starts at a drive or a server: it is not the
/// project's, and asking a server could take long.
fn path_and_line(words: &str) -> Option<(PathBuf, usize)> {
    let (path, anchor) = words.split_once('#').unwrap_or((words, ""));
    let (path, line) = match path.rsplit_once(':') {
        Some((path, line)) => (path, line.parse().ok()?),
        None => {
            let line = anchor.strip_prefix('L').and_then(|line| line.parse().ok());
            (path, line.unwrap_or(1))
        }
    };
    let path = PathBuf::from(path);
    let outside = |part: Component| matches!(part, Component::Prefix(_) | Component::RootDir);
    let names = |part: Component| matches!(part, Component::Normal(_));
    (path.components().any(names) && !path.components().any(outside)).then_some((path, line))
}

#[cfg(test)]
mod tests;
