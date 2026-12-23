//! A session of the Claude app in the engine's own words.

use super::Session;
use crate::chats::{ChatId, ChatRecord, Fork};
use crate::claude::AGENT;

impl Session {
    pub fn record(&self) -> ChatRecord {
        let lineage = &self.lineage;
        ChatRecord {
            id: ChatId::new(AGENT, &self.id),
            title: self.title.clone(),
            folder: lineage.folder().and_then(project_folder),
            branch: lineage.branch.clone(),
            model: lineage.model.clone(),
            parent: lineage.parent().map(|parent| ChatId::new(AGENT, parent)),
            started: lineage.forked_from.is_none() && lineage.spawned_from.is_some(),
            created: lineage.created,
            archived: self.archived,
            last_activity: self.last_activity,
        }
    }

    /// What a fork of the chat in a terminal needs; None when it cannot be
    /// forked.
    pub fn fork(&self) -> Option<Fork> {
        let lineage = &self.lineage;
        Fork::new(
            &self.cli_session_id,
            lineage.cwd.as_deref().or(lineage.folder()),
        )
    }
}

/// The repository a folder belongs to: a worktree under
/// `<repo>\.claude\worktrees\` counts as the repository itself.
pub fn project_folder(folder: &str) -> Option<String> {
    let folder = folder.trim().replace('/', "\\");
    let lower = folder.to_lowercase();
    let cut = lower.find("\\.claude\\worktrees\\").unwrap_or(folder.len());
    let folder = folder[..cut].trim_end_matches('\\');
    (!folder.is_empty()).then(|| folder.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claude::sessions::Lineage;

    #[test]
    fn a_session_gives_its_record_and_its_fork() {
        let session = Session {
            id: "local_1".into(),
            cli_session_id: "0f3a9c1e".into(),
            title: "Fix the build".into(),
            last_activity: Some(5),
            archived: true,
            lineage: Lineage {
                cwd: Some(r"E:\repo\.claude\worktrees\wt".into()),
                origin_cwd: Some("E:/repo/".into()),
                branch: Some("main".into()),
                model: Some("a-model".into()),
                forked_from: Some("local_0".into()),
                spawned_from: Some("local_9".into()),
                created: Some(1),
                ..Lineage::default()
            },
            ..Session::default()
        };
        assert_eq!(
            session.record(),
            ChatRecord {
                id: ChatId::new(AGENT, "local_1"),
                title: "Fix the build".into(),
                folder: Some(r"E:\repo".into()),
                branch: Some("main".into()),
                model: Some("a-model".into()),
                parent: Some("local_0".into()),
                started: false,
                created: Some(1),
                archived: true,
                last_activity: Some(5),
            }
        );
        let fork = session.fork().expect("a clean id");
        assert_eq!(fork.folder, r"E:\repo\.claude\worktrees\wt");
        assert_eq!(Session::default().fork(), None);
    }

    #[test]
    fn a_worktree_counts_as_its_repository() {
        let folder = |text| project_folder(text);
        assert_eq!(
            folder(r"E:\code\WinCraft\.claude\worktrees\cranky"),
            Some(r"E:\code\WinCraft".to_string())
        );
        assert_eq!(folder(r" C:\work\ "), Some(r"C:\work".to_string()));
        assert_eq!(folder("   "), None);
    }
}
