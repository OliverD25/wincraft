//! The palette's source behind the scope word `bw`: "bw github" searches the
//! vault, and nothing else. It never answers a search typed without `bw `,
//! and its queries and rows stay out of the detailed log.

use crate::search::{Context, Query, Reply, ResultItem, SearchProvider};

use super::jobs::{self, Job};
use super::rows::{self, Command, GROUP};
use super::vault::{Clip, Handle, PasswordBox, Phase};
use super::work::{self, lock, Fetch};
use super::ID;

/// The word that, with a space after it, sends a search here.
pub const SCOPE: &str = "bw";

pub struct VaultSearch {
    pub handle: Handle,
    /// Starts a run of `bw`; tests put a fake here that only records it.
    pub start: fn(Handle, Job),
}

impl VaultSearch {
    pub fn new(handle: Handle) -> Self {
        Self {
            handle,
            start: jobs::start,
        }
    }

    fn run(&self, job: Job) {
        (self.start)(self.handle.clone(), job);
    }
}

/// The rows for a vault in `phase` with these items and this text typed.
pub fn rows_for(
    phase: &Phase,
    items: &[super::parse::Item],
    text: &str,
    limit: usize,
) -> Vec<ResultItem> {
    match rows::state_row(phase) {
        Some(row) => vec![row],
        None => rows::item_rows(items, text, limit),
    }
}

impl SearchProvider for VaultSearch {
    fn id(&self) -> &'static str {
        ID
    }

    fn name(&self) -> &'static str {
        GROUP
    }

    fn description(&self) -> &'static str {
        "Search your Bitwarden vault (needs the Bitwarden CLI)"
    }

    fn scope(&self) -> Option<&'static str> {
        Some(SCOPE)
    }

    fn private(&self) -> bool {
        true
    }

    fn placeholder(&self) -> &'static str {
        "Search your Bitwarden vault\u{2026}"
    }

    fn opened(&mut self) {
        jobs::lock_if_due(&self.handle, super::keep::now());
        lock(&self.handle).palette_opened();
    }

    fn waiting(&self) -> bool {
        lock(&self.handle).phase.busy()
    }

    fn has_news(&mut self) -> bool {
        std::mem::take(&mut lock(&self.handle).news)
    }

    fn query(&mut self, query: &Query, _context: &Context) -> Vec<ResultItem> {
        let mut vault = lock(&self.handle);
        if vault.phase == Phase::Unknown && vault.password_box.is_none() {
            vault.phase = Phase::Checking;
            drop(vault);
            self.run(Job::Check);
            vault = lock(&self.handle);
        }
        rows_for(&vault.phase, &vault.items, &query.text, query.limit)
    }

    fn act(&mut self, command: &str, _context: &Context) -> Reply {
        let Some(command) = Command::parse(command) else {
            return Reply::Stay;
        };
        match command {
            Command::Unlock => {
                lock(&self.handle).password_box = Some(PasswordBox::default());
                jobs::wake(&self.handle);
                Reply::Hide
            }
            Command::Retry => {
                lock(&self.handle).phase = Phase::Checking;
                self.run(Job::Check);
                Reply::Stay
            }
            Command::Password(id) => {
                self.run(Job::Copy(Fetch::Password, id));
                Reply::Hide
            }
            Command::Totp(id) => {
                self.run(Job::Copy(Fetch::Totp, id));
                Reply::Hide
            }
            Command::Show(id) => {
                self.run(Job::Show(id));
                Reply::Hide
            }
            Command::Card(what, id) => {
                self.run(Job::Copy(what, id));
                Reply::Hide
            }
            Command::NotesCard(what, id) => {
                let found = work::notes_card_field(&self.handle, what, &id);
                let mut vault = lock(&self.handle);
                match found {
                    Ok(text) => vault.copies.push(Clip::Secret(what, text)),
                    Err(error) => vault.notices.push(format!(
                        "WinCraft could not copy the {}: {error}",
                        what.arg()
                    )),
                }
                drop(vault);
                jobs::wake(&self.handle);
                Reply::Hide
            }
            Command::Notes(id) => {
                let mut vault = lock(&self.handle);
                let notes = vault
                    .items
                    .iter()
                    .find(|item| item.id == id)
                    .map(|item| item.notes.clone())
                    .filter(|notes| !notes.is_empty());
                if let Some(notes) = notes {
                    vault.copies.push(Clip::Secret(Fetch::Notes, notes));
                    drop(vault);
                    jobs::wake(&self.handle);
                }
                Reply::Hide
            }
            Command::Username(id) => {
                let mut vault = lock(&self.handle);
                let username = vault
                    .items
                    .iter()
                    .find(|item| item.id == id)
                    .map(|item| item.username.clone())
                    .filter(|username| !username.is_empty());
                if let Some(username) = username {
                    vault.copies.push(Clip::Plain(username));
                    drop(vault);
                    jobs::wake(&self.handle);
                }
                Reply::Hide
            }
        }
    }
}
