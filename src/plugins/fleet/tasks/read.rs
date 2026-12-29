//! Finding the projects and reading their task lists from disk. No
//! network and no git commands: a project is a git repository's main
//! folder, found by walking up from a chat's folder to its `.git`; its
//! worktrees are named in `.git\worktrees\*\gitdir`. Of the main folder's
//! and the worktrees' `docs\my-tasks.md`, the one with the highest
//! `Next number:` is read (it goes up with every task added, while a fresh
//! worktree checkout has a new time but old content). On a tie the main
//! folder's and those of worktrees with an open chat come first, then the
//! newest file: a helper's worktree is made and thrown away while the user
//! ticks steps, and their ticks must not go with it. A file is parsed again
//! only when its modification time changed.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

use crate::core::claude_sessions::Session;

use super::files::{self, Files};
use super::parse::{self, Task};

const FILE: &str = "docs\\my-tasks.md";
/// How far up from a chat's folder the `.git` is looked for.
const UP: usize = 8;
/// How deep a "Task folders" root is looked through.
const DEPTH: usize = 2;
/// The roots are listed again at most this often: new projects are rare.
pub const ROOTS_EVERY: Duration = Duration::from_secs(300);

/// A project with a task list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    /// The repository's main folder.
    pub path: PathBuf,
    /// The copy that was read (`best_copy`) of the main folder's and the
    /// worktrees'.
    pub file: PathBuf,
    /// When that copy was last changed.
    pub modified: SystemTime,
    pub tasks: Arc<Vec<Task>>,
    /// When an agent checked the tasks last, as written: "2026-12-22, 21:23"
    /// or "2026-12-22". The newest "Checked ..." of the states, else the
    /// file's "Updated:" date.
    pub checked: Option<String>,
    /// The newest chat of the project or its worktrees that is not
    /// archived: its id and title.
    pub chat: Option<(String, String)>,
    /// When that chat was last active; 0 with no chat.
    pub chat_at: u64,
    /// The codes of its tasks that name a file or a folder of the project.
    pub files: Arc<Files>,
    /// The names that are surely files and are not there.
    pub gone: Arc<Files>,
}

impl Project {
    pub fn ready(&self) -> usize {
        self.tasks.iter().filter(|t| t.ready).count()
    }

    pub fn waiting(&self) -> usize {
        self.tasks.len() - self.ready()
    }
}

/// What one task file says: its tasks, and when an agent checked them.
#[derive(Clone)]
struct Listed {
    tasks: Arc<Vec<Task>>,
    checked: Option<String>,
    /// The codes that are written like a path.
    named: Arc<Files>,
    surely: Arc<Files>,
}

/// What is kept between two reads.
#[derive(Default)]
pub struct Cache {
    files: HashMap<PathBuf, (SystemTime, Listed)>,
    /// The repositories found under the roots, and when they were listed.
    roots: Option<(Vec<String>, Instant, Vec<PathBuf>)>,
    /// The repository of each chat's folder, by `key`.
    pub homes: Homes,
}

/// The repository's main folder of each chat's folder, by `key`.
pub type Homes = Arc<HashMap<String, PathBuf>>;

/// Every project known from the chats' folders and the extra roots, by
/// name. A project with no task list is left out; one with no open task
/// stays in.
pub fn read(sessions: &[Session], roots: &[String], cache: &mut Cache) -> Vec<Project> {
    let mut repos: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut of_folder: HashMap<String, Option<PathBuf>> = HashMap::new();
    let mut chats: HashMap<String, (u64, String, String)> = HashMap::new();
    let mut looked: HashSet<&str> = HashSet::new();
    let mut in_use: HashSet<String> = HashSet::new();
    for session in sessions {
        let folders = [&session.lineage.cwd, &session.lineage.origin_cwd];
        let mut repo_of_chat = None;
        for folder in folders.into_iter().flatten() {
            let repo = of_folder
                .entry(folder.clone())
                .or_insert_with(|| project_of(Path::new(folder)))
                .clone();
            if let Some(repo) = repo {
                if !session.archived && looked.insert(folder) {
                    in_use.extend(checkout_of(Path::new(folder)).map(|at| key(&at)));
                }
                repos.entry(key(&repo)).or_insert_with(|| repo.clone());
                repo_of_chat.get_or_insert(repo);
            }
        }
        if let (Some(repo), false) = (repo_of_chat, session.archived) {
            let at = session.last_activity.unwrap_or(0);
            let slot = chats.entry(key(&repo)).or_default();
            if slot.1.is_empty() || at > slot.0 {
                *slot = (at, session.id.clone(), session.title.clone());
            }
        }
    }
    let homes = of_folder.into_iter();
    let homes = homes.filter_map(|(folder, repo)| Some((key(Path::new(&folder)), repo?)));
    cache.homes = Arc::new(homes.collect());
    for repo in root_repos(roots, cache) {
        repos.entry(key(&repo)).or_insert(repo);
    }
    let mut projects: Vec<Project> = repos
        .into_iter()
        .filter_map(|(at, repo)| {
            let (file, modified) = best_copy(&repo, &in_use)?;
            let listed = tasks_of(&file, modified, cache)?;
            Some(Project {
                name: name_of(&repo),
                chat_at: chats.get(&at).map_or(0, |(at, _, _)| *at),
                chat: chats.remove(&at).map(|(_, id, title)| (id, title)),
                files: Arc::new(files::there(&listed.named, &file, &repo)),
                gone: Arc::new(files::gone(&listed.surely, &file, &repo)),
                path: repo,
                file,
                modified,
                checked: listed.checked,
                tasks: listed.tasks,
            })
        })
        .collect();
    projects.sort_by_key(|p| (p.name.to_lowercase(), key(&p.path)));
    projects
}

pub fn key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// The repository's folder name.
pub fn name_of(repo: &Path) -> String {
    repo.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| repo.to_string_lossy().into_owned())
}

/// The project of a chat's folder: its repository, else the folder itself
/// when it has a task list of its own.
fn project_of(folder: &Path) -> Option<PathBuf> {
    repo_root(folder).or_else(|| folder.join(FILE).is_file().then(|| folder.to_path_buf()))
}

/// The main folder of the repository `folder` is in, or None when no
/// `.git` is found within a few steps up. A worktree's `.git` file points
/// at `<main>\.git\worktrees\<name>`.
pub fn repo_root(folder: &Path) -> Option<PathBuf> {
    let text = folder.to_string_lossy().trim().replace('/', "\\");
    if text.is_empty() {
        return None;
    }
    let here = checkout_of(Path::new(text.trim_end_matches('\\')))?;
    let git = here.join(".git");
    if git.is_dir() {
        return Some(here);
    }
    Some(main_of_worktree(&here, &git).unwrap_or(here))
}

/// The main folder or the worktree `folder` is in: the nearest folder up
/// with a `.git`.
fn checkout_of(folder: &Path) -> Option<PathBuf> {
    folder
        .ancestors()
        .take(UP)
        .find(|here| here.join(".git").exists())
        .map(Path::to_path_buf)
}

fn main_of_worktree(here: &Path, git: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(git).ok()?;
    let target = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("gitdir:"))?;
    let target = here.join(target.trim().replace('/', "\\"));
    let worktrees = target.parent()?;
    let named = worktrees.file_name()?.to_string_lossy().to_lowercase();
    (named == "worktrees").then(|| worktrees.parent()?.parent().map(Path::to_path_buf))?
}

/// The folders of the repository's worktrees that still exist.
pub fn worktrees(repo: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(repo.join(".git").join("worktrees")) else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("gitdir")).ok())
        .filter_map(|text| {
            let git = PathBuf::from(text.trim().replace('/', "\\"));
            git.parent().map(Path::to_path_buf)
        })
        .filter(|folder| folder.is_dir())
        .collect()
}

/// The `docs\my-tasks.md` of the main folder and its worktrees with the
/// highest `Next number:` (none counts as 0). On a tie, the main folder and
/// the worktrees `in_use` (by `key`) come before the others, then the newest
/// file.
pub fn best_copy(repo: &Path, in_use: &HashSet<String>) -> Option<(PathBuf, SystemTime)> {
    std::iter::once(repo.to_path_buf())
        .chain(worktrees(repo))
        .filter_map(|folder| {
            let file = folder.join(FILE);
            let modified = std::fs::metadata(&file).ok()?.modified().ok()?;
            let used = folder == repo || in_use.contains(&key(&folder));
            Some(((next_number_of(&file), used, modified), file))
        })
        .max_by_key(|(rank, _)| *rank)
        .map(|((_, _, modified), file)| (file, modified))
}

/// The `Next number:` of a file, from its first lines only.
fn next_number_of(file: &Path) -> u32 {
    use std::io::{BufRead, BufReader};
    let Ok(opened) = std::fs::File::open(file) else {
        return 0;
    };
    let head: Vec<String> = BufReader::new(opened)
        .lines()
        .take(parse::HEAD_LINES)
        .map_while(Result::ok)
        .collect();
    parse::next_number(&head.join("\n"))
}

fn tasks_of(file: &Path, modified: SystemTime, cache: &mut Cache) -> Option<Listed> {
    if let Some((seen, listed)) = cache.files.get(file) {
        if *seen == modified {
            return Some(listed.clone());
        }
    }
    let bytes = std::fs::read(file).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let tasks = parse::tasks(&text);
    let listed = Listed {
        checked: parse::checked(&text, &tasks),
        named: Arc::new(files::named(&tasks)),
        surely: Arc::new(files::surely(&tasks)),
        tasks: Arc::new(tasks),
    };
    cache
        .files
        .insert(file.to_path_buf(), (modified, listed.clone()));
    Some(listed)
}

/// The repositories with a task list under the roots, at most `DEPTH`
/// folders down; listed again after `ROOTS_EVERY` or when the roots
/// changed.
fn root_repos(roots: &[String], cache: &mut Cache) -> Vec<PathBuf> {
    if let Some((was, at, found)) = &cache.roots {
        if was == roots && at.elapsed() < ROOTS_EVERY {
            return found.clone();
        }
    }
    let mut found = Vec::new();
    for root in roots {
        look_under(Path::new(root), DEPTH, &mut found);
    }
    let found: Vec<PathBuf> = found
        .into_iter()
        .map(|folder| repo_root(&folder).unwrap_or(folder))
        .collect();
    cache.roots = Some((roots.to_vec(), Instant::now(), found.clone()));
    found
}

fn look_under(folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    if folder.join(FILE).is_file() {
        found.push(folder.to_path_buf());
    }
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_lowercase();
        let skip = name.starts_with('.') || name == "node_modules" || name == "target";
        if !skip && entry.file_type().is_ok_and(|t| t.is_dir()) {
            look_under(&entry.path(), depth - 1, found);
        }
    }
}

/// The "Task folders" setting: roots split at semicolons, trimmed, with
/// no empty ones.
pub fn parse_folders(text: &str) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    for root in text.split(';') {
        let root = root.trim().trim_matches('"').trim();
        if !root.is_empty() && !roots.iter().any(|r| r.eq_ignore_ascii_case(root)) {
            roots.push(root.to_string());
        }
    }
    roots
}
