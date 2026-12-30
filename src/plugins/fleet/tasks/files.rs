//! The files and folders of the project that a task names, as a link
//! (`[the plan](plan.md)`) or as code (`clips/first.mp4`). Agents write a
//! link from the folder of the task list and a code from the project's
//! folder, and mix the two, so both are tried, in the copy that was read
//! and in the main folder: a worktree has no files that git ignores. The
//! folder of the list may be a link into another folder; then both are tried.

mod surely;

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

/// The names of a list, of codes and of links, that are surely files.
pub fn surely(tasks: &[Task]) -> Files {
    let mut found = Files::new();
    for task in tasks {
        steps::read(&task.raw, task.line).each_text(|pieces| {
            for piece in pieces {
                let (words, separated) = match piece {
                    Piece::Code(words) => (words.clone(), true),
                    Piece::Link { url, .. } => (url.replace("%20", " "), false),
                    _ => continue,
                };
                let named = match piece {
                    Piece::Link { url, .. } => url,
                    _ => &words,
                };
                if words.len() <= LONGEST && surely::is_a_file(&words, separated) {
                    found.insert(named.clone());
                }
            }
        });
    }
    found
}

/// Those of `surely` that are not on the disk now.
pub fn gone(surely: &Files, list: &Path, repo: &Path) -> Files {
    let places = Places::of(list, repo);
    let is_gone = |words: &&String| {
        path_and_line(&words.replace("%20", " ")).is_some()
            && places.by_code(words).is_none()
            && places.by_link(words).is_none()
    };
    surely.iter().filter(is_gone).cloned().collect()
}

/// Those of `named` that are on the disk now. `repo`: the main folder.
pub fn there(named: &Files, list: &Path, repo: &Path) -> Files {
    let places = Places::of(list, repo);
    let is_there = |words: &&String| places.by_code(words).is_some();
    named.iter().filter(is_there).cloned().collect()
}

/// A lone word such as `review` is a command more often than a folder.
fn is_like_a_path(words: &str) -> bool {
    words.len() <= LONGEST
        && words.contains(['/', '\\', '.'])
        && !words.contains(['*', '?', '"', '<', '>', '|', '\n'])
        && !words.contains("://")
}

/// The folders a name is looked for in.
struct Places {
    /// `docs` of the list, where it really is when `docs` or the list is a
    /// link, and of the main folder.
    docs: Vec<PathBuf>,
    /// The project's folder by each of them, and the main folder.
    projects: Vec<PathBuf>,
}

impl Places {
    fn of(list: &Path, repo: &Path) -> Self {
        let mut docs: Vec<PathBuf> = list.parent().map(Path::to_path_buf).into_iter().collect();
        docs.extend(really(list).and_then(|list| Some(list.parent()?.to_path_buf())));
        let by_docs = docs.iter().filter_map(|docs| docs.parent());
        let mut projects: Vec<PathBuf> = by_docs.map(Path::to_path_buf).collect();
        projects.push(repo.to_path_buf());
        docs.push(repo.join("docs"));
        Self { docs, projects }
    }

    fn by_code(&self, words: &str) -> Option<(PathBuf, usize)> {
        let (path, line) = path_and_line(words)?;
        let beside = path.components().next() == Some(Component::Normal(BESIDE.as_ref()));
        let above = self.projects.iter().filter_map(|project| project.parent());
        let above = above.filter(|_| beside).map(Path::to_path_buf);
        let bases = self.projects.iter().cloned().chain(above);
        first(bases.chain(self.docs.iter().cloned()), &path, line)
    }

    fn by_link(&self, url: &str) -> Option<(PathBuf, usize)> {
        let (path, line) = path_and_line(&url.replace("%20", " "))?;
        first(self.docs.iter().chain(&self.projects).cloned(), &path, line)
    }
}

/// Where a file really is, without links on the way. Windows takes a `..`
/// away before it follows a link, so `../clips` is wrong from a linked
/// folder. None for a place on a server.
fn really(file: &Path) -> Option<PathBuf> {
    let real = file.canonicalize().ok()?;
    let real = real.to_str()?.strip_prefix(r"\\?\")?;
    (!real.starts_with(r"UNC\")).then(|| PathBuf::from(real))
}

/// The file or folder a code names, and its line.
pub fn by_code(list: &Path, repo: &Path, words: &str) -> Option<(PathBuf, usize)> {
    Places::of(list, repo).by_code(words)
}

/// The file or folder a link names, and its line: "../src/main.rs:12" or
/// "plan.md#L12".
pub fn by_link(list: &Path, repo: &Path, url: &str) -> Option<(PathBuf, usize)> {
    Places::of(list, repo).by_link(url)
}

fn first(
    bases: impl Iterator<Item = PathBuf>,
    path: &Path,
    line: usize,
) -> Option<(PathBuf, usize)> {
    let mut places = bases.map(|base| base.join(path));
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
