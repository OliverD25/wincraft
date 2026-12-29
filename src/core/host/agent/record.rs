//! What the host does after a change an agent made: one audit line, and
//! the notice with Undo (`notice.rs`), which it also answers.

use std::time::SystemTime;

use serde_json::{json, Value};
use windows_sys::Win32::Foundation::LPARAM;
use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use super::notice::{self, CLASS_NAME, TICK_MS};
use super::{told, undo, Done};
use crate::core::agent_audit::{self, Entry};
use crate::core::agent_door::{session_id, Change, Request, Verify};
use crate::core::host::{Host, AGENT_NOTICE_TIMER};
use crate::core::notice::{click_point, Clock, Message, Notice};
use crate::core::{clock, instance};

impl Host {
    /// Writes the audit line, names it in the reply, and shows the notice.
    pub(super) fn after_agent_change(&mut self, request: &Request, done: Done, reply: &mut Value) {
        // The text comes from outside: only an id of the right form counts.
        let session = request.session.as_deref().and_then(session_id);
        let actor = if request.actor.is_empty() {
            "agent"
        } else {
            request.actor.as_str()
        };
        let id = self.audit(
            (actor, session.as_deref()),
            "cli",
            &request.action,
            agent_audit::inputs(request),
            &done.changes,
            Some(done.verify),
        );
        reply["audit_id"] = json!(id);
        let now = clock::now_ms();
        if self.agent_notice.waits.is_some() {
            self.agent_notice.batch.keep_open(now);
        }
        let chat = session.and_then(|session| self.session_title(&session));
        let item = told::item(&*self, done, chat);
        self.agent_notice.batch.add(now, item);
        self.agent_notice.waits.get_or_insert(now);
        unsafe { SetTimer(self.hwnd, AGENT_NOTICE_TIMER, TICK_MS, None) };
        self.show_waiting_change(now);
    }

    /// Shows the notice of the changes when the user does not type now.
    fn show_waiting_change(&mut self, now: u64) {
        let Some(since) = self.agent_notice.waits else {
            return;
        };
        if notice::may_show(now, since, clock::input_idle_ms()) {
            self.agent_notice.waits = None;
            let message = self.agent_notice.batch.message();
            self.show_agent_notice(&message, notice::clock_for(now, false));
        }
    }

    /// One line in the audit log; its id, or None when it could not be
    /// written.
    fn audit(
        &self,
        (actor, session): (&str, Option<&str>),
        door: &str,
        action: &str,
        inputs: Value,
        changes: &[Change],
        verify: Option<Verify>,
    ) -> Option<String> {
        let id = agent_audit::id_at(clock::now_ms());
        let line = agent_audit::line(&Entry {
            id: &id,
            time: &clock::local_iso(SystemTime::now()),
            actor,
            door,
            action,
            inputs,
            changes,
            verify,
            session,
        });
        match agent_audit::append(&self.plugins.data, &line) {
            Ok(()) => Some(id),
            Err(reason) => {
                log::warn!("agent door: {reason}");
                None
            }
        }
    }

    fn show_agent_notice(&mut self, message: &Message, clock: Clock) {
        // The old notice goes first: a joined change replaces it.
        self.agent_notice.shown = None;
        if let Some(shown) = Notice::show(message, &instance::name(&CLASS_NAME), self.hwnd) {
            self.agent_notice.shown = Some((shown, clock));
            unsafe { SetTimer(self.hwnd, AGENT_NOTICE_TIMER, TICK_MS, None) };
        }
    }

    fn close_agent_notice(&mut self) {
        self.agent_notice.shown = None;
        if self.agent_notice.waits.is_none() {
            unsafe { KillTimer(self.hwnd, AGENT_NOTICE_TIMER) };
        }
    }

    pub(in crate::core::host) fn agent_notice_tick(&mut self) {
        let now = clock::now_ms();
        self.show_waiting_change(now);
        let shown = self.agent_notice.shown.as_ref();
        if self.agent_notice.waits.is_none() && shown.is_none_or(|(_, clock)| clock.expired(now)) {
            self.close_agent_notice();
        }
    }

    pub(in crate::core::host) fn agent_notice_hover(&mut self, on: bool) {
        if let Some((_, clock)) = self.agent_notice.shown.as_mut() {
            clock.hover(clock::now_ms(), on);
        }
    }

    /// Undo puts back every change the notice names, through the same
    /// calls, and says so; a click anywhere else closes the notice.
    pub(in crate::core::host) fn agent_notice_click(&mut self, lparam: LPARAM) {
        let point = click_point(lparam);
        let on_button = self
            .agent_notice
            .shown
            .as_ref()
            .is_some_and(|(shown, _)| shown.on_button(point.x, point.y));
        self.close_agent_notice();
        if !on_button || !self.agent_notice.batch.can_undo() {
            return;
        }
        self.agent_notice.waits = None;
        let (undos, changes, text) = self.agent_notice.batch.take_undo();
        for step in &undos {
            undo(self, step);
        }
        log::info!("agent door: the user undid \"{text}\"");
        self.audit(
            ("user", None),
            "ui",
            "undo",
            json!({ "notice": text }),
            &changes,
            None,
        );
        self.show_agent_notice(
            &notice::undone(&text),
            notice::clock_for(clock::now_ms(), true),
        );
    }
}
