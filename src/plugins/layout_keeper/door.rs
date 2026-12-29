//! The agent door's changes of the saved layout. They are the Layout page's
//! own (`on_layout_action`), and each keeps what its Undo needs. None of
//! them moves a window.

use serde::{Deserialize, Serialize};
use serde_json::json;

use super::*;
use crate::core::saved_layout::{LayoutEdit, LayoutKept};

/// What a change took away.
#[derive(Serialize, Deserialize)]
enum Kept {
    Layout {
        programs: Programs,
        released: BTreeSet<Handle>,
    },
    Window {
        exe: String,
        index: usize,
        window: SavedWindow,
        /// Windows with its title that stayed.
        twins: usize,
    },
    Desktop {
        exe: String,
        index: usize,
        title: String,
        id: Option<String>,
        name: Option<String>,
    },
}

impl Kept {
    fn pack(&self) -> LayoutKept {
        LayoutKept(json!(self))
    }
}

fn twins(program: Option<&ProgramState>, window: &SavedWindow) -> usize {
    let windows = program.into_iter().flat_map(|program| &program.windows);
    windows
        .filter(|other| other.title == window.title && other.group == window.group)
        .count()
}

impl LayoutKeeper {
    pub(super) fn door_edit(&mut self, edit: &LayoutEdit) -> Result<LayoutKept, String> {
        match edit {
            LayoutEdit::Save { only_ask: true } => match self.layout_is_held() {
                Some(why) => Err(why.to_string()),
                None => Ok(LayoutKept::default()),
            },
            LayoutEdit::Save { only_ask: false } => self.door_save(),
            LayoutEdit::Forget(entry) => {
                let window = self.closed_window(entry)?;
                self.on_layout_action(&LayoutAction::Forget(entry.clone()));
                let program = self.writer.last().and_then(|all| all.get(&entry.exe));
                let twins = twins(program, &window);
                let kept = Kept::Window {
                    exe: entry.exe.clone(),
                    index: entry.index,
                    window,
                    twins,
                };
                Ok(kept.pack())
            }
            LayoutEdit::SetDesktop { entry, desktop } => {
                let window = self.closed_window(entry)?;
                self.on_layout_action(&LayoutAction::SetDesktop {
                    entry: entry.clone(),
                    desktop: desktop.clone(),
                    hwnd: None,
                });
                let kept = Kept::Desktop {
                    exe: entry.exe.clone(),
                    index: entry.index,
                    title: entry.title.clone(),
                    id: window.desktop,
                    name: window.desktop_name,
                };
                Ok(kept.pack())
            }
            LayoutEdit::PutBack(kept) => {
                let kept = serde_json::from_value(kept.0.clone()).map_err(|err| err.to_string())?;
                self.door_put_back(kept)?;
                Ok(LayoutKept::default())
            }
        }
    }

    /// Why a save asked for now would write over a layout that the timer
    /// save leaves alone. Without this, the save writes no more than the
    /// next timer save would, and Undo loses nothing.
    fn layout_is_held(&self) -> Option<&'static str> {
        if self.restore_finishing() || self.restore.is_running() || !self.checks.is_empty() {
            return Some("a restore is under way");
        }
        let held = self.late_offer
            || !self.offers.offered().is_empty()
            || !self.restart_layout.is_empty()
            || !self.guard.held().is_empty()
            || self.guard.backup_needed(false);
        held.then_some("LayoutKeeper keeps the layout from before an app closed its windows or restarted, and a save now would write over it")
    }

    /// Save now, without LayoutKeeper's own notice: the door shows one.
    fn door_save(&mut self) -> Result<LayoutKept, String> {
        let seen = self.seen_now();
        // An app may have closed its windows since the last look.
        self.watch_bursts(&seen.live);
        if let Some(why) = self.layout_is_held() {
            return Err(why.to_string());
        }
        let kept = Kept::Layout {
            programs: self.writer.last().cloned().unwrap_or_default(),
            released: self.released.clone(),
        };
        let (_, count) = self.write_from(&seen, "manual", true)?;
        log::info!("saved {count} windows (manual, for an agent)");
        self.last_saved = Some(clock::now_hours_minutes());
        host::plugin_changed();
        Ok(kept.pack())
    }

    /// The saved window that `entry` names, when no open window is it.
    fn closed_window(&self, entry: &LayoutRef) -> Result<SavedWindow, String> {
        let program = self.writer.last().and_then(|all| all.get(&entry.exe));
        let window = program
            .and_then(|program| program.windows.get(entry.index))
            .filter(|window| window.title == entry.title);
        let (Some(program), Some(window)) = (program, window) else {
            return Err("the saved layout changed meanwhile".to_string());
        };
        let open = Self::open_matches(&entry.exe, program, &self.live_windows());
        if open.get(entry.index).copied().flatten().is_some() {
            return Err(format!("\"{}\" is open now", window.label()));
        }
        Ok(window.clone())
    }

    fn door_put_back(&mut self, kept: Kept) -> Result<(), String> {
        let mut programs = self.writer.last().cloned().unwrap_or_default();
        match kept {
            Kept::Layout {
                programs: earlier,
                released,
            } => {
                programs = earlier;
                self.released = released;
            }
            Kept::Window {
                exe,
                index,
                window,
                twins: stayed,
            } => {
                if twins(programs.get(&exe), &window) > stayed {
                    return Err(format!("\"{}\" was saved again since", window.label()));
                }
                let windows = &mut programs.entry(exe).or_default().windows;
                windows.insert(index.min(windows.len()), window);
            }
            Kept::Desktop {
                exe,
                index,
                title,
                id,
                name,
            } => {
                let window = programs
                    .get_mut(&exe)
                    .and_then(|program| program.windows.get_mut(index))
                    .filter(|window| window.title == title)
                    .ok_or("the saved layout changed meanwhile")?;
                window.desktop = id;
                window.desktop_name = name;
            }
        }
        let now = clock::local_iso(SystemTime::now());
        self.writer.write(programs, "undo", now, true)?;
        host::plugin_changed();
        Ok(())
    }
}
