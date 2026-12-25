//! What a click or a key on the Tasks page does.

use std::path::{Component, Path, PathBuf};

use crate::core::claude_app;
use crate::core::claude_app::prompt::{self, Place};
use crate::core::clipboard;
use crate::core::ui_bridge::HostChannel;

use super::super::super::keep;
use super::super::super::open_app::{self, OpenWay};
use super::super::super::tasks::progress::{self, Stand};
use super::super::super::tasks::read::Project;
use super::super::super::tasks::steps::Body;
use super::super::super::tasks::walks::Say;
use super::super::super::tasks::{hide_task, open};
use super::super::super::window::DeckUi;
use super::super::shown_chat;
use super::{remark, Note, Shown, Stop};

pub(super) enum Act {
    /// Opens a task of the list.
    Open(u32),
    /// Back to the list.
    All,
    /// The next task, or the one before.
    Next(bool),
    Read,
    Check,
    File,
    Chat,
    Hide,
    Why,
    /// Puts the keys on a stop; a step is framed then.
    On(Stop),
    Done(String),
    /// Takes the tick or the note back.
    Undo(String),
    /// Opens the note about a step that looks wrong.
    Wrong(String),
    /// Saves the note; with `true` it also sends the report.
    Save(bool),
    Cancel,
    /// Copies the text with this place in the step.
    Copy(usize, String),
    /// Copies a text that belongs to no step.
    CopyText(String),
    /// Copies a line that names a task or a step, and opens the chat.
    Remark(remark::Of),
    /// Picks this option, or clears it when it is the picked one.
    Choose(String),
    /// "Mark as done" of a task with no steps.
    Mark,
    /// Copies the report and opens the chat.
    Report,
    Link(String),
}

pub(super) fn perform(
    act: Act,
    shown: &Shown,
    (now, at): (u64, f64),
    state: &mut DeckUi,
    to_host: &HostChannel,
) {
    let project = &shown.project;
    let path = &project.path;
    let walk = &mut state.page.walk;
    match act {
        Act::Open(number) => return super::open(state, path, number),
        Act::All => {
            walk.over = false;
            walk.open.remove(path);
            return;
        }
        Act::Read => return state.tasks.read_now(),
        Act::Check => {
            if copy(state, super::words::COMMAND) {
                chat(state, Some(project), to_host);
            }
            return;
        }
        Act::Link(url) => {
            if is_web(&url) {
                #[cfg(test)]
                walk.links.push(url.clone());
                claude_app::open_link(&url);
            } else if let Some((file, line)) = linked_file(&project.file, &url) {
                #[cfg(test)]
                state.page.opened.push((file.clone(), line));
                open::linked(&file, line);
            } else {
                log::warn!("Fleet: {url:?} is no web address and no file of the project");
            }
            return;
        }
        Act::On(Stop::Step(step)) => {
            walk.next_copy = 0;
            walk.copied = None;
            walk.at = Some(Stop::Step(step.clone()));
            if let Some(number) = shown.number {
                state.tasks.stand_on(path, number, &step);
            }
            return;
        }
        Act::On(stop) => {
            walk.at = Some(stop);
            return;
        }
        Act::Why => {
            walk.why = !walk.why;
            return;
        }
        Act::Cancel => {
            walk.note = None;
            return;
        }
        Act::Copy(place, words) => {
            if copy(state, &words) {
                state.page.walk.copied = Some((place, at));
                state.page.walk.next_copy = place + 1;
            }
            return;
        }
        Act::Remark(of) => {
            let words = remark::words_of(state, shown, &of);
            let copied =
                words.is_some_and(|words| copy_for_chat(state, Some(project), &words, to_host));
            if copied {
                state.page.walk.remarked = Some((of, at));
            }
            return;
        }
        Act::CopyText(words) => {
            if copy(state, &words) {
                state.page.walk.copied_text = Some((words, at));
            }
            return;
        }
        _ => {}
    }
    let Some(number) = shown.number else {
        return;
    };
    match act {
        Act::Next(forward) => {
            let place = shown.rows.iter().position(|row| row.number == number);
            let next = place.and_then(|at| {
                if forward {
                    Some(at + 1)
                } else {
                    at.checked_sub(1)
                }
            });
            if let Some(row) = next.and_then(|at| shown.rows.get(at)) {
                super::open(state, path, row.number);
            }
        }
        Act::File => {
            let line = project.tasks.iter().find(|task| task.number == number);
            let line = line.map_or(1, |task| task.line);
            #[cfg(test)]
            state.page.opened.push((project.file.clone(), line));
            open::file(&project.file, line);
        }
        Act::Chat => {
            chat(state, Some(project), to_host);
        }
        Act::Hide => hide_task(state, project, number, to_host),
        Act::Done(step) => say(state, shown, number, step, Say::Done, now),
        Act::Undo(step) => {
            say(state, shown, number, step, Say::Open, now);
        }
        Act::Wrong(step) => {
            let body = state.tasks.body(project, number);
            let text = body.and_then(|body| written(state, shown, number, &body, &step));
            state.tasks.stand_on(path, number, &step);
            let walk = &mut state.page.walk;
            walk.at = Some(Stop::Step(step.clone()));
            walk.note = Some(Note {
                step,
                text: text.unwrap_or_default(),
            });
        }
        Act::Save(send) => {
            let Some(note) = walk.note.take() else {
                return;
            };
            let text = note.text.trim().to_string();
            say(state, shown, number, note.step, Say::Wrong(text), now);
            if send {
                report(state, shown, number, now, to_host);
            }
        }
        Act::Choose(name) => {
            state.tasks.choose(path, number, &name, now);
            let walk = state.tasks.walk(path, number);
            let picked = walk.is_some_and(|walk| walk.choice.is_some());
            state.page.walk.at = Some(if picked {
                Stop::End
            } else {
                Stop::Choice(name)
            });
        }
        Act::Mark => {
            walk.marked = true;
            walk.at = Some(Stop::End);
        }
        Act::Report => report(state, shown, number, now, to_host),
        _ => {}
    }
}

fn say(state: &mut DeckUi, shown: &Shown, number: u32, step: String, say: Say, now: u64) {
    state.tasks.say(&shown.project, number, &step, say, now);
    let walk = &mut state.page.walk;
    walk.ticked = Some(step);
    walk.at = None;
    walk.note = None;
    walk.next_copy = 0;
    walk.copied = None;
}

/// What the user wrote about the step before.
fn written(state: &DeckUi, shown: &Shown, number: u32, body: &Body, key: &str) -> Option<String> {
    let walk = state.tasks.walk(&shown.project.path, number);
    let step = body.steps().find(|step| step.key == key)?;
    match progress::stand(step, walk) {
        Stand::Wrong(_, text) => Some(text),
        _ => None,
    }
}

fn report(state: &mut DeckUi, shown: &Shown, number: u32, now: u64, to_host: &HostChannel) {
    let Some(body) = state.tasks.body(&shown.project, number) else {
        return;
    };
    let path = &shown.project.path;
    let words = progress::report(number, &body, state.tasks.walk(path, number));
    if copy(state, &words) {
        state.tasks.reported(path, number, now);
        chat(state, Some(&shown.project), to_host);
    }
}

/// Copies `words` and opens the chat of the page with the cursor in its text
/// box: the user pastes them there. False when nothing was copied.
pub fn copy_for_chat(
    state: &mut DeckUi,
    project: Option<&Project>,
    words: &str,
    to_host: &HostChannel,
) -> bool {
    let copied = copy(state, words);
    if copied {
        if let Some(place) = chat(state, project, to_host) {
            prompt::focus(place);
        }
    }
    copied
}

/// Opens the picked chat when the page is about it, else the project's
/// newest chat.
fn chat(state: &DeckUi, project: Option<&Project>, to_host: &HostChannel) -> Option<Place> {
    if !state.page.walk.is_from_tab() {
        if let Some(chat) = shown_chat(state) {
            keep::open(&chat, to_host);
            return place_of(chat.window.map(isize::from), &chat.id);
        }
    }
    let chat = project?.chat.as_ref()?;
    open::chat(state, chat, to_host);
    let listed = state.chats.iter().find(|listed| listed.id == chat.0);
    place_of(
        listed.and_then(|listed| listed.window).map(isize::from),
        &chat.0,
    )
}

/// Where the opened chat has its text box. A terminal takes the keys as
/// soon as it is in front.
fn place_of(window: Option<isize>, id: &str) -> Option<Place> {
    match open_app::open_way(window, id) {
        OpenWay::Window(window) => Some(Place::Window(window)),
        OpenWay::Link => Some(Place::Main(id.to_string())),
        OpenWay::Terminal | OpenWay::NoLink => None,
    }
}

/// Puts `words` on the clipboard.
pub fn copy(state: &mut DeckUi, words: &str) -> bool {
    #[cfg(test)]
    state.page.walk.clip.push(words.to_string());
    // A test never changes the clipboard of the PC it runs on.
    let copied = cfg!(test) || clipboard::put_text(state.window as _, words);
    if !copied {
        log::warn!("Fleet: could not open the clipboard");
    }
    copied
}

/// A task file can name anything, so only a web page or a file of the
/// project opens.
fn is_web(url: &str) -> bool {
    let address = url.to_ascii_lowercase();
    address.starts_with("https://") || address.starts_with("http://")
}

/// The file a link names, from the folder of the task list, and its line:
/// "../src/main.rs:12". None when there is no such file, and for a path
/// that starts at a drive or a server, which is not the project's.
fn linked_file(list: &Path, url: &str) -> Option<(PathBuf, usize)> {
    let path = url.split('#').next().unwrap_or_default();
    let (path, line) = match path.rsplit_once(':') {
        Some((path, line)) => (path, line.parse().ok()?),
        None => (path, 1),
    };
    let inside = |part: Component| !matches!(part, Component::Prefix(_) | Component::RootDir);
    if path.is_empty() || !Path::new(path).components().all(inside) {
        return None;
    }
    let file = list.parent()?.join(path);
    file.is_file().then_some((file, line))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_pages_open() {
        assert!(is_web("https://example.com/a?b=c") && is_web("HTTP://localhost:8080"));
        for other in [
            "file:///C:/x.exe",
            "C:\\x.exe",
            "claude://chat",
            "",
            "https",
        ] {
            assert!(!is_web(other), "{other}");
        }
    }
    #[test]
    fn a_file_opens_from_the_folder_of_the_task_list() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let list = root.join("docs").join("my-tasks.md");
        let file = |url: &str| linked_file(&list, url);
        assert_eq!(file("ui-map.md"), Some((root.join("docs/ui-map.md"), 1)));
        let (main, line) = file("../src/main.rs:12").expect("the file");
        assert!(main.is_file() && line == 12);
        assert!(file("../README.md#install").is_some());
        for other in [
            "",
            "#t7",
            "nothing-here.md",
            "../src",
            "C:/Windows/notepad.exe",
            "C:Cargo.toml",
            "//server/share/a.md",
            "\\\\server\\share\\a.md",
            "/Windows/notepad.exe",
            "file:///C:/Windows/notepad.exe",
            "claude://chat",
        ] {
            assert_eq!(file(other), None, "{other}");
        }
    }
}
