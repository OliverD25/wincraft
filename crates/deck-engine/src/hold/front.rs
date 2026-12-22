//! Whether the app holds a question now, and when a held one goes to the
//! agent's own app instead: decided from the window in front and where the
//! user is. Which window that is, the app finds out.

/// What the window in front is, when the app decides about a hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Front {
    /// The chat's own window.
    Chat,
    /// A window of the agent's app whose chat cannot be told (its main
    /// window). The user may be looking at the asking chat there, and an
    /// agent's app can grey a held question out, so it is let be.
    AgentApp,
    /// A window of the agent's app that shows another chat, known by its
    /// title or size. The user is busy with that chat, so the question can
    /// wait on the card (2026-12-16: a question asked while another chat
    /// was in front showed only "needs you").
    OtherChat,
    /// One of the app's own windows, the answer card among them.
    Own,
    Other,
}

/// What the app sees of the window in front.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// It is the asking chat's own window, and the user is there
    /// (`at_chat`).
    pub is_chat: bool,
    /// It belongs to the app that asks.
    pub own: bool,
    /// It belongs to an agent's app.
    pub agent_app: bool,
    /// It shows a chat the app can name.
    pub shows_chat: bool,
}

pub fn front_kind(seen: Seen) -> Front {
    match seen {
        Seen { is_chat: true, .. } => Front::Chat,
        Seen { own: true, .. } => Front::Own,
        Seen {
            agent_app: true,
            shows_chat: true,
            ..
        } => Front::OtherChat,
        Seen {
            agent_app: true, ..
        } => Front::AgentApp,
        _ => Front::Other,
    }
}

/// Whether the user is at the asking chat: one of its windows has the
/// keyboard and the mouse pointer is over one of its windows too. The
/// keyboard alone stays on a chat after the user answered there, while
/// they read another chat without clicking it (2026-12-16: every "the
/// chat in front" refusal came seconds after an answer in that chat).
pub fn at_chat(has_keyboard: bool, mouse_over_chat: bool) -> bool {
    has_keyboard && mouse_over_chat
}

/// A window of the agent's app whose chat cannot be told counts only while
/// the mouse is on it too (decided 2026-12-17: switching windows with
/// Alt+Tab ended 15 of 19 cards early); without the mouse it is any other
/// window.
pub fn with_mouse(front: Front, mouse_on_it: bool) -> Front {
    if front == Front::AgentApp && !mouse_on_it {
        Front::Other
    } else {
        front
    }
}

/// Why the app does not hold a question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Off,
    /// A held question would never reach the agent's app on their phone.
    Away,
    ChatInFront,
    AgentAppInFront,
    /// The system asks for quiet.
    Quiet,
    /// The agent stops the hook before the hold ends, or runs none.
    HookTooShort,
}

/// Why the app does not hold; None when it holds. It holds only when the
/// user switched it on, neither the chat's own window nor a window of the
/// agent's app that may show it is in front (one that shows another chat is
/// fine), the system does not ask for quiet, the user is not away, and the
/// agent gives the hook time for the hold.
pub fn refusal(
    hold_s: u64,
    front: Front,
    quiet: bool,
    hook_fits: bool,
    away: bool,
) -> Option<Refusal> {
    if hold_s == 0 {
        Some(Refusal::Off)
    } else if away {
        Some(Refusal::Away)
    } else if front == Front::Chat {
        Some(Refusal::ChatInFront)
    } else if front == Front::AgentApp {
        Some(Refusal::AgentAppInFront)
    } else if quiet {
        Some(Refusal::Quiet)
    } else if !hook_fits {
        Some(Refusal::HookTooShort)
    } else {
        None
    }
}

/// How long the app holds, in seconds (0: no hold). See `refusal`.
pub fn agree(hold_s: u64, front: Front, quiet: bool, hook_fits: bool, away: bool) -> u64 {
    if refusal(hold_s, front, quiet, hook_fits, away).is_some() {
        0
    } else {
        hold_s
    }
}

/// Which held questions the window in front lets go to the agent's app at
/// once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Release {
    Nothing,
    /// A window of the agent's app whose chat cannot be told: the user may
    /// be looking at any of them.
    All,
    /// A window of the agent's app that shows this chat (its key): only its
    /// questions go.
    Chat(String),
}

/// While questions are held: which ones the window in front lets go. Only
/// the agent's app does; the app's own card taking the keyboard never does.
/// A window that shows a held chat lets its questions go only with the
/// mouse pointer on it too (`at_chat`), so a chat that kept the keyboard
/// after an answer does not close its next question's card.
pub fn releases(front: Front, shows: Option<String>, mouse_on_it: bool) -> Release {
    match (front, shows) {
        (Front::AgentApp, _) | (Front::OtherChat, None) if mouse_on_it => Release::All,
        (Front::OtherChat, Some(chat)) if mouse_on_it => Release::Chat(chat),
        _ => Release::Nothing,
    }
}

/// Which held questions the user being away lets go at once: all of them,
/// so they show in the agent's app on the phone.
pub fn away_releases(away: bool) -> Release {
    if away {
        Release::All
    } else {
        Release::Nothing
    }
}

#[cfg(test)]
mod tests;
