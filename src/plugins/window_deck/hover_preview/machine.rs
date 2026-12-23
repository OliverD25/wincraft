//! What the hover strip does with each look at the mouse and keys, as plain
//! data: when to ask which button the mouse is on, when to open the strip,
//! when to close it, and when Windows' own popup may be hidden. Nothing
//! here calls Windows, so all of it is tested on made-up looks.

use super::carry::{Carry, Spot};
use crate::core::taskbar_popup::keys::{decide, Decision, KeyState, KeyWatch};

/// Left, top, right, bottom in physical screen pixels.
pub type Rect = [i32; 4];
pub type Point = (i32, i32);

/// The mouse must be still this long before UI Automation is asked which
/// button it is on, so moving along the taskbar asks nothing.
pub const LOOKUP_MS: u64 = 60;
/// Windows' popup stays hidden or see-through no longer than this over a
/// button that is not known yet. The answer comes within a few ms of the
/// lookup, but it can take seconds on a PC short of memory, and then a click
/// seemed to open nothing (2026-12-23).
pub const HIDE_UNKNOWN_MS: u64 = 400;
/// Moving less than this still counts as resting.
pub const MOVE_PX: i32 = 4;
/// The strip closes this long after the mouse left both the button and
/// the strip.
pub const LEAVE_GRACE_MS: u64 = 500;
/// A strip that has not shown by then is given up on.
pub const OPEN_TIMEOUT_MS: u64 = 3000;
pub const DEFAULT_DELAY_MS: u64 = 150;
/// Until 0.20.9 the default was 0.4 s, so a saved 0.4 is not a choice.
pub const OLD_DEFAULT_DELAY_SECONDS: f64 = 0.4;
pub const MIN_DELAY_MS: u64 = 50;
pub const MAX_DELAY_MS: u64 = 1500;
/// A strip that closes by itself this soon after a left click on its
/// button opens again: it had the keyboard and lost it to the taskbar.
pub const CLICK_REOPEN_MS: u64 = 1000;
/// Apps with fewer windows keep Windows' own preview.
pub const MIN_WINDOWS: usize = 2;

pub fn contains(rect: Rect, (x, y): Point) -> bool {
    x >= rect[0] && x < rect[2] && y >= rect[1] && y < rect[3]
}

/// The delay setting in seconds, as milliseconds within the allowed range.
pub fn delay_ms(seconds: Option<f64>) -> u64 {
    match seconds {
        Some(seconds) if seconds.is_finite() => {
            ((seconds * 1000.0).round().max(0.0) as u64).clamp(MIN_DELAY_MS, MAX_DELAY_MS)
        }
        _ => DEFAULT_DELAY_MS,
    }
}

/// A taskbar app button, as UI Automation described it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub app: String,
    pub rect: Rect,
    /// The app's windows on every desktop that this taskbar shows.
    pub windows: usize,
}

impl Button {
    pub fn eligible(&self) -> bool {
        self.windows >= MIN_WINDOWS
    }
}

/// The answer to a lookup asked for at `at`: the button there, or `None`
/// when the point is not on an app button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    pub at: Point,
    pub button: Option<Button>,
}

/// One look at the world.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub now: u64,
    pub cursor: Point,
    pub on_taskbar: bool,
    /// The taskbar the mouse is on.
    pub taskbar: Option<Rect>,
    /// Goes up each time the taskbar's buttons may have changed.
    pub button_changes: u64,
    pub keys: KeyState,
    /// The strip's window, while it is on screen.
    pub strip: Option<Rect>,
    /// The strip's window has the keyboard: the user clicked into it.
    pub strip_focused: bool,
    pub answer: Option<Answer>,
    /// WindowDeck keeps an Esc for something open in it (an open group,
    /// the Claude board, a title edit): Esc does not close the strip.
    pub strip_keeps_escape: bool,
    /// "Open WindowDeck with Win+1…9" is on and its hook runs.
    pub win_number: bool,
    /// Win and a digit were taken during the Windows key's last press.
    pub win_digit_taken: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Ask which button is at this point.
    Lookup(Point),
    Open {
        app: String,
        button: Rect,
    },
    Close,
}

/// When Windows' popup may be hidden: only while the mouse is on this
/// button or in the strip, on a button known to have two or more windows,
/// or anywhere on `area` while the next button is not known yet, and only
/// when the key rules allow it.
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub button: Option<Rect>,
    pub strip: Option<Rect>,
    pub keys: KeyWatch,
    pub area: Option<Rect>,
    pub eligible: Vec<Rect>,
    /// Buttons known to have one window: never hidden, even on `area`.
    pub single: Vec<Rect>,
}

impl Gate {
    pub fn allows(&self, cursor: Point, keys: KeyState, now: u64) -> bool {
        if self.keys.win_was_down() {
            return false;
        }
        let inside = |rect: &Rect| contains(*rect, cursor);
        let held = self.button.as_ref().is_some_and(inside) || self.eligible.iter().any(inside);
        let on = held
            || self.strip.as_ref().is_some_and(inside)
            || (self.area.as_ref().is_some_and(inside) && !self.single.iter().any(inside));
        let keys = if held { click_is_ours(keys) } else { keys };
        decide(&self.keys.inputs(keys, now, on)) == Decision::Hide
    }
}

#[derive(Clone, Debug, PartialEq)]
enum State {
    /// The mouse is not on a taskbar.
    Idle,
    /// On a taskbar, not yet known to be on an app button. `clicked`: a
    /// left click came here, so the strip opens without the delay.
    Resting {
        at: Point,
        since: u64,
        asked: bool,
        clicked: bool,
    },
    /// Resting on a known button; the strip opens once the delay is over,
    /// or at once after a left click.
    OnButton {
        button: Button,
        since: u64,
        clicked: bool,
    },
    Open {
        button: Button,
        opened_at: u64,
        /// The strip's window has been seen, so its going away later
        /// means the strip closed itself.
        seen: bool,
        left_since: Option<u64>,
        /// A mouse button went down inside the strip and is still down,
        /// as in a drag that may leave it for a moment.
        held_inside: bool,
        /// The mouse resting on another taskbar button, for a move from
        /// one app to the next.
        other: Option<(Point, u64, bool)>,
        /// When a left click on the strip's own button came last.
        clicked_at: Option<u64>,
        /// Where a left click on the taskbar outside that button came,
        /// while its button is not known yet.
        click_other: Option<Point>,
    },
    /// Done with this hover: nothing happens again until the mouse leaves
    /// this rectangle.
    Done { rect: Option<Rect> },
}

#[derive(Clone, Debug)]
pub struct Machine {
    pub on: bool,
    pub delay_ms: u64,
    state: State,
    keys: KeyWatch,
    mouse_was_down: bool,
    escape_was_down: bool,
    /// A Windows key went down while the strip was open with Win+1…9 on.
    win_held: bool,
    carry: Carry,
    /// What the last left click on a taskbar button made WindowDeck do,
    /// for the log.
    click_note: Option<String>,
}

impl Default for Machine {
    fn default() -> Self {
        Self {
            on: false,
            delay_ms: DEFAULT_DELAY_MS,
            state: State::Idle,
            keys: KeyWatch::default(),
            mouse_was_down: false,
            escape_was_down: false,
            win_held: false,
            carry: Carry::default(),
            click_note: None,
        }
    }
}

impl Machine {
    /// Whether the mouse needs a close watch: it is on a taskbar or the
    /// strip is open.
    pub fn engaged(&self) -> bool {
        self.on && self.state != State::Idle
    }

    pub fn is_open(&self) -> bool {
        matches!(self.state, State::Open { .. })
    }

    /// The taskbar button the open strip belongs to.
    pub fn open_button(&self) -> Option<Rect> {
        match &self.state {
            State::Open { button, .. } => Some(button.rect),
            _ => None,
        }
    }

    /// The app the hover is about, for the log.
    pub fn app(&self) -> Option<&str> {
        match &self.state {
            State::OnButton { button, .. } | State::Open { button, .. } => Some(&button.app),
            _ => None,
        }
    }

    /// When Windows' popup may be hidden now, or `None` when it must be
    /// left alone.
    pub fn gate(&self, strip: Option<Rect>) -> Option<Gate> {
        if !self.on {
            return None;
        }
        let (button, strip) = match &self.state {
            State::OnButton { button, .. } if button.eligible() => (Some(button.rect), None),
            State::Open { button, .. } => (Some(button.rect), strip),
            // The keyboard or a click had a part in this hover.
            State::Done { .. } => return None,
            _ => (None, None),
        };
        let area = self.carry.area();
        let eligible = self.carry.known(true);
        if button.is_none() && area.is_none() && eligible.is_empty() {
            return None;
        }
        Some(Gate {
            button,
            strip,
            keys: self.keys,
            area,
            eligible,
            single: self.carry.known(false),
        })
    }

    /// Whether Windows' popup is kept see-through now: wherever it may be
    /// hidden, and also where the button is not known yet, so a popup
    /// Windows shows before the answer is never seen. A spot known to be
    /// Windows' own (a one-window app, no app button, a hover the keyboard
    /// or a click had a part in) keeps its popup visible.
    pub fn see_through(
        &self,
        strip: Option<Rect>,
        cursor: Point,
        keys: KeyState,
        now: u64,
    ) -> bool {
        if !self.engaged() {
            return false;
        }
        if self
            .gate(strip)
            .is_some_and(|gate| gate.allows(cursor, keys, now))
        {
            return true;
        }
        let waiting = match &self.state {
            State::Resting { at, since, .. }
            | State::Open {
                other: Some((at, since, _)),
                ..
            } => !self.carry.refused(*at) && !late(*since, now),
            _ => false,
        };
        let single = self
            .carry
            .known(false)
            .iter()
            .any(|rect| contains(*rect, cursor));
        waiting
            && !single
            && !self.keys.win_was_down()
            && decide(&self.keys.inputs(keys, now, true)) == Decision::Hide
    }

    /// Whether the popup may be hidden anywhere on the taskbar now.
    pub fn carrying(&self) -> bool {
        self.carry.active()
    }

    /// What the last left click on a taskbar button made WindowDeck do,
    /// once.
    pub fn take_click_note(&mut self) -> Option<String> {
        self.click_note.take()
    }

    /// See `Carry::take_undo`.
    pub fn take_undo(&mut self) -> Option<bool> {
        self.carry.take_undo()
    }

    /// Whether the hover holds a button now: the popup there is WinCraft's.
    fn holds(&self) -> bool {
        match &self.state {
            State::OnButton { button, .. } => button.eligible(),
            State::Open { .. } => true,
            _ => false,
        }
    }

    fn spot(&self, look: &Look) -> Spot {
        let waiting = |at: Point, since: u64, clicked: bool| match clicked {
            _ if late(since, look.now) => Spot::Late,
            true => Spot::Clicked(at),
            false => Spot::Waiting(at),
        };
        match &self.state {
            State::OnButton { button, .. } if button.eligible() => Spot::Holds,
            State::Open {
                button,
                other,
                click_other,
                ..
            } => {
                let on_button = look.on_taskbar && contains(button.rect, look.cursor);
                let in_strip = look.strip.is_some_and(|strip| contains(strip, look.cursor));
                match other {
                    _ if on_button || in_strip => Spot::Holds,
                    Some((at, since, _)) => {
                        let clicked = click_other.is_some_and(|point| !moved(point, *at));
                        waiting(*at, *since, clicked)
                    }
                    None => Spot::Other,
                }
            }
            State::Resting {
                at, since, clicked, ..
            } => waiting(*at, *since, *clicked),
            _ => Spot::Other,
        }
    }

    /// Switching off closes an open strip at once.
    pub fn switch(&mut self, on: bool) -> Vec<Command> {
        self.on = on;
        if on {
            return Vec::new();
        }
        let was_open = self.is_open();
        self.state = State::Idle;
        self.carry.clear();
        if was_open {
            vec![Command::Close]
        } else {
            Vec::new()
        }
    }

    pub fn step(&mut self, look: &Look) -> Vec<Command> {
        self.keys.see(look.keys, look.now);
        let pressed = look.keys.mouse_button_down && !self.mouse_was_down;
        let click = pressed && look.keys.left_click();
        let escape = look.keys.escape && !self.escape_was_down;
        self.mouse_was_down = look.keys.mouse_button_down;
        self.escape_was_down = look.keys.escape;
        if !self.on {
            self.state = State::Idle;
            self.carry.clear();
            return Vec::new();
        }
        let held = self.holds() || self.carry.active();
        let mut out = Vec::new();
        if !self.is_open() {
            self.win_held = false;
        }
        let state = std::mem::replace(&mut self.state, State::Idle);
        self.state = match state {
            State::Idle => Self::rest_or_idle(look, click, &mut out),
            State::Done { rect } => match rect {
                // A left click starts over: it may be on a button the strip
                // opens for.
                Some(rect) if look.on_taskbar && contains(rect, look.cursor) && !click => {
                    State::Done { rect: Some(rect) }
                }
                _ => Self::rest_or_idle(look, click, &mut out),
            },
            State::Resting {
                at,
                since,
                asked,
                clicked,
            } => Self::resting(
                look,
                Rest {
                    at,
                    since,
                    asked,
                    clicked,
                },
                click,
                &mut out,
            ),
            State::OnButton {
                button,
                since,
                clicked,
            } => self.on_button(look, button, since, clicked, click, &mut out),
            State::Open {
                button,
                opened_at,
                seen,
                left_since,
                held_inside,
                other,
                clicked_at,
                click_other,
            } => self.open(
                look,
                OpenState {
                    button,
                    opened_at,
                    seen,
                    left_since,
                    held_inside,
                    other,
                    clicked_at,
                    click_other,
                },
                Press { pressed, click },
                escape,
                &mut out,
            ),
        };
        let spot = self.spot(look);
        self.carry.step(held, spot, look);
        out
    }

    /// A new rest where the mouse is now; a left click asks for its
    /// button at once.
    fn rest_or_idle(look: &Look, click: bool, out: &mut Vec<Command>) -> State {
        if !look.on_taskbar {
            return State::Idle;
        }
        if click {
            out.push(Command::Lookup(look.cursor));
        }
        State::Resting {
            at: look.cursor,
            since: look.now,
            asked: click,
            clicked: click,
        }
    }

    fn resting(look: &Look, rest: Rest, click: bool, out: &mut Vec<Command>) -> State {
        let Rest {
            at,
            since,
            asked,
            clicked,
        } = rest;
        if !look.on_taskbar {
            return State::Idle;
        }
        if moved(at, look.cursor) {
            return Self::rest_or_idle(look, click, out);
        }
        let clicked = clicked || click;
        let resting = |asked| State::Resting {
            at,
            since,
            asked,
            clicked,
        };
        if asked {
            if let Some(answer) = &look.answer {
                if answer.at == at {
                    return match &answer.button {
                        Some(button) if contains(button.rect, look.cursor) => State::OnButton {
                            button: button.clone(),
                            since,
                            clicked,
                        },
                        _ => resting(asked),
                    };
                }
            }
            return resting(asked);
        }
        // A click asks at once: the mouse is still while it clicks.
        if clicked || look.now.saturating_sub(since) >= LOOKUP_MS {
            out.push(Command::Lookup(at));
            return resting(true);
        }
        resting(asked)
    }

    fn on_button(
        &mut self,
        look: &Look,
        button: Button,
        since: u64,
        clicked: bool,
        click: bool,
        out: &mut Vec<Command>,
    ) -> State {
        if !look.on_taskbar || !contains(button.rect, look.cursor) {
            return Self::rest_or_idle(look, click, out);
        }
        let clicked = clicked || click;
        if !button.eligible() {
            if clicked {
                self.click_note = Some(format!(
                    "a click on {} is left to Windows: {} of its windows counted",
                    button.app, button.windows
                ));
            }
            return State::OnButton {
                button,
                since,
                clicked: false,
            };
        }
        // The keyboard, or a mouse button other than a plain left click,
        // had a part in this: Windows' popup is theirs, and nothing happens
        // until the mouse leaves the button.
        let inputs = self.keys.inputs(click_is_ours(look.keys), look.now, true);
        if decide(&inputs) != Decision::Hide {
            return State::Done {
                rect: Some(button.rect),
            };
        }
        if !clicked && look.now.saturating_sub(since) < self.delay_ms {
            return State::OnButton {
                button,
                since,
                clicked,
            };
        }
        if look.strip.is_some() {
            // Win+Alt+A's strip is already open; this hover leaves it be.
            return State::Done {
                rect: Some(button.rect),
            };
        }
        if clicked {
            self.click_note = Some(format!("a click on {} opens WindowDeck", button.app));
        }
        out.push(Command::Open {
            app: button.app.clone(),
            button: button.rect,
        });
        State::Open {
            button,
            opened_at: look.now,
            seen: false,
            left_since: None,
            held_inside: false,
            other: None,
            clicked_at: None,
            click_other: None,
        }
    }

    fn open(
        &mut self,
        look: &Look,
        mut open: OpenState,
        press: Press,
        escape: bool,
        out: &mut Vec<Command>,
    ) -> State {
        let Press { pressed, click } = press;
        let done = State::Done {
            rect: Some(open.button.rect),
        };
        let in_strip = look.strip.is_some_and(|strip| contains(strip, look.cursor));
        let on_button = look.on_taskbar && contains(open.button.rect, look.cursor);
        let just_clicked = open
            .clicked_at
            .is_some_and(|at| look.now.saturating_sub(at) <= CLICK_REOPEN_MS);
        match look.strip {
            Some(_) => open.seen = true,
            // Closed by itself right after a left click on its button: a
            // strip that had the keyboard loses it to the taskbar on that
            // click. The click asked for WindowDeck, so it opens again.
            None if open.seen && on_button && just_clicked => {
                out.push(Command::Open {
                    app: open.button.app.clone(),
                    button: open.button.rect,
                });
                return State::Open {
                    button: open.button,
                    opened_at: look.now,
                    seen: false,
                    left_since: None,
                    held_inside: false,
                    other: None,
                    clicked_at: None,
                    click_other: None,
                };
            }
            // Closed by itself: a card was clicked, or Esc or a click
            // elsewhere once it had the keyboard.
            None if open.seen => return done,
            None if look.now.saturating_sub(open.opened_at) >= OPEN_TIMEOUT_MS => {
                out.push(Command::Close);
                return done;
            }
            None => {}
        }
        // Alt closes a strip that does not have the keyboard, to leave
        // Alt+Tab alone. In a strip the user clicked into, Alt+arrows
        // change a window's number, and Alt+Tab still works: it moves the
        // focus away and the strip closes itself.
        //
        // A Windows key closes it at once, to leave Win+number to Windows;
        // with Win+1…9 on nothing closes while Win is down. Once it is let
        // go, a strip that Win and a digit took over stays (the keyboard
        // has it now, and it closes the way such a strip does); after Win
        // alone or Win with another key it closes.
        let mut win = look.keys.win_down && !look.win_number;
        if look.win_number && look.keys.win_down {
            self.win_held = true;
        } else if std::mem::take(&mut self.win_held) {
            if look.win_digit_taken {
                return done;
            }
            win = true;
        }
        let keyboard = win || (look.keys.alt_down && !look.strip_focused);
        // A middle-click on the strip's own button: Windows opens a new
        // window of the app, and the strip stays to show it arrive.
        let new_window = pressed && look.keys.middle_down && on_button;
        // A left click on the taskbar: on the strip's own button it keeps
        // the strip, on another button the strip follows it once that
        // button is known.
        let taskbar_click = click && look.on_taskbar && !in_strip;
        let escape = escape && !look.strip_keeps_escape;
        if escape || keyboard || (pressed && !in_strip && !new_window && !taskbar_click) {
            out.push(Command::Close);
            return done;
        }
        if taskbar_click && on_button {
            open.clicked_at = Some(look.now);
            self.click_note = Some(format!(
                "a click on {} keeps WindowDeck open",
                open.button.app
            ));
        } else if taskbar_click {
            open.click_other = Some(look.cursor);
        }
        if pressed && in_strip {
            open.held_inside = true;
        }
        if !look.keys.mouse_button_down {
            open.held_inside = false;
        }
        if on_button || in_strip || open.held_inside {
            open.left_since = None;
            open.other = None;
            open.click_other = None;
            return open.into_state();
        }
        let left = *open.left_since.get_or_insert(look.now);
        if let Some(next) = self.next_button(look, &mut open, out) {
            return next;
        }
        if look.now.saturating_sub(left) >= LEAVE_GRACE_MS {
            out.push(Command::Close);
            return State::Done { rect: None };
        }
        open.into_state()
    }

    /// The mouse went from the open strip's button to another one: the
    /// strip follows it, the way Windows' popup does. A left click there
    /// moves it as well, even while the button is still held.
    fn next_button(
        &mut self,
        look: &Look,
        open: &mut OpenState,
        out: &mut Vec<Command>,
    ) -> Option<State> {
        if !look.on_taskbar {
            open.other = None;
            return None;
        }
        let (at, since, asked) = match open.other {
            Some((at, since, asked)) if !moved(at, look.cursor) => (at, since, asked),
            _ => (look.cursor, look.now, false),
        };
        let clicked = open.click_other.is_some_and(|point| !moved(point, at));
        if !asked {
            let ask = clicked || look.now.saturating_sub(since) >= LOOKUP_MS;
            if ask {
                out.push(Command::Lookup(at));
            }
            open.other = Some((at, since, ask));
            return None;
        }
        open.other = Some((at, since, asked));
        let answer = look.answer.as_ref().filter(|answer| answer.at == at)?;
        let Some(button) = answer
            .button
            .as_ref()
            .filter(|button| contains(button.rect, look.cursor))
        else {
            if clicked {
                // A click on the taskbar outside any app button (Start,
                // the tray): it is not for WindowDeck.
                out.push(Command::Close);
                return Some(State::Resting {
                    at,
                    since,
                    asked: true,
                    clicked: false,
                });
            }
            return None;
        };
        if button.rect == open.button.rect {
            return None;
        }
        let keys = if clicked {
            click_is_ours(look.keys)
        } else {
            look.keys
        };
        let inputs = self.keys.inputs(keys, look.now, true);
        if !button.eligible() || decide(&inputs) != Decision::Hide {
            // Windows' own preview takes over for this one.
            out.push(Command::Close);
            return Some(State::OnButton {
                button: button.clone(),
                since,
                // Only for the log: such a button never opens the strip.
                clicked: clicked && !button.eligible(),
            });
        }
        if clicked {
            self.click_note = Some(format!("a click on {} opens WindowDeck", button.app));
        }
        out.push(Command::Open {
            app: button.app.clone(),
            button: button.rect,
        });
        Some(State::Open {
            button: button.clone(),
            opened_at: look.now,
            // The strip is on screen already; it only moves.
            seen: open.seen,
            left_since: None,
            held_inside: false,
            other: None,
            clicked_at: None,
            click_other: None,
        })
    }
}

/// A Resting state, taken apart.
struct Rest {
    at: Point,
    since: u64,
    asked: bool,
    clicked: bool,
}

/// A mouse button went down in this step; `click`: it was a plain left
/// click.
#[derive(Clone, Copy)]
struct Press {
    pressed: bool,
    click: bool,
}

struct OpenState {
    button: Button,
    opened_at: u64,
    seen: bool,
    left_since: Option<u64>,
    held_inside: bool,
    other: Option<(Point, u64, bool)>,
    clicked_at: Option<u64>,
    click_other: Option<Point>,
}

impl OpenState {
    fn into_state(self) -> State {
        State::Open {
            button: self.button,
            opened_at: self.opened_at,
            seen: self.seen,
            left_since: self.left_since,
            held_inside: self.held_inside,
            other: self.other,
            clicked_at: self.clicked_at,
            click_other: self.click_other,
        }
    }
}

/// A left click alone on a button known to have two or more windows asks
/// for WindowDeck, so it does not leave the popup to Windows the way the
/// other mouse buttons do (the right one opens the jump list).
fn click_is_ours(keys: KeyState) -> KeyState {
    if keys.left_click() {
        KeyState {
            mouse_button_down: false,
            ..keys
        }
    } else {
        keys
    }
}

/// Whether the button at a point the mouse came to at `since` should have
/// been known by now.
fn late(since: u64, now: u64) -> bool {
    now.saturating_sub(since) > HIDE_UNKNOWN_MS
}

fn moved(from: Point, to: Point) -> bool {
    (from.0 - to.0).abs() > MOVE_PX || (from.1 - to.1).abs() > MOVE_PX
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUTTON: Rect = [1000, 2040, 1048, 2088];
    const NEXT: Rect = [1048, 2040, 1096, 2088];
    const STRIP: Rect = [700, 1700, 1350, 2016];
    const ON_BUTTON: Point = (1020, 2060);
    const IN_STRIP: Point = (1020, 1800);
    const DESKTOP: Point = (500, 500);
    const TASKBAR: Rect = [0, 2040, 3840, 2088];

    fn button(windows: usize) -> Button {
        Button {
            app: "Chrome.UserData.Profile3".to_string(),
            rect: BUTTON,
            windows,
        }
    }

    fn on() -> Machine {
        Machine {
            on: true,
            ..Machine::default()
        }
    }

    fn look(now: u64, cursor: Point) -> Look {
        Look {
            now,
            cursor,
            on_taskbar: cursor.1 >= 2040,
            taskbar: (cursor.1 >= 2040).then_some(TASKBAR),
            ..Look::default()
        }
    }

    fn answered(now: u64, at: Point, button: Option<Button>) -> Look {
        Look {
            answer: Some(Answer { at, button }),
            ..look(now, at)
        }
    }

    /// Rests on the button until the lookup is answered; returns the time.
    fn rest_on(machine: &mut Machine, windows: usize) -> u64 {
        assert!(machine.step(&look(0, ON_BUTTON)).is_empty());
        assert_eq!(
            machine.step(&look(LOOKUP_MS, ON_BUTTON)),
            [Command::Lookup(ON_BUTTON)]
        );
        assert!(machine
            .step(&answered(100, ON_BUTTON, Some(button(windows))))
            .is_empty());
        100
    }

    fn open_strip(machine: &mut Machine) -> u64 {
        rest_on(machine, 3);
        assert_eq!(
            machine.step(&look(DEFAULT_DELAY_MS, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );
        let shown = Look {
            strip: Some(STRIP),
            ..look(DEFAULT_DELAY_MS + 100, ON_BUTTON)
        };
        assert!(machine.step(&shown).is_empty());
        assert!(machine.is_open());
        DEFAULT_DELAY_MS + 100
    }

    fn with_strip(now: u64, cursor: Point) -> Look {
        Look {
            strip: Some(STRIP),
            ..look(now, cursor)
        }
    }

    #[test]
    fn the_delay_comes_from_the_setting_within_its_range() {
        assert_eq!(delay_ms(None), 150);
        assert_eq!(delay_ms(Some(0.4)), 400);
        assert_eq!(delay_ms(Some(1.0)), 1000);
        assert_eq!(delay_ms(Some(0.01)), 50);
        assert_eq!(delay_ms(Some(9.0)), 1500);
        assert_eq!(delay_ms(Some(f64::NAN)), 150);
        assert_eq!(delay_ms(Some(-1.0)), 50);
    }

    #[test]
    fn nothing_happens_away_from_the_taskbar() {
        let mut machine = on();
        for now in (0..2000).step_by(16) {
            assert!(machine.step(&look(now, DESKTOP)).is_empty());
        }
        assert!(!machine.engaged());
    }

    #[test]
    fn moving_along_the_taskbar_asks_nothing() {
        let mut machine = on();
        for (step, now) in (0..1000).step_by(16).enumerate() {
            let x = 100 + step as i32 * 10;
            assert!(machine.step(&look(now, (x, 2060))).is_empty());
        }
        assert!(machine.engaged());
    }

    #[test]
    fn the_strip_opens_after_the_rest_delay() {
        let mut machine = on();
        machine.delay_ms = 400;
        rest_on(&mut machine, 2);
        assert!(machine.step(&look(300, ON_BUTTON)).is_empty());
        assert_eq!(machine.app(), Some("Chrome.UserData.Profile3"));
        assert_eq!(
            machine.step(&look(400, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );

        let mut slow = on();
        slow.delay_ms = 1000;
        rest_on(&mut slow, 2);
        assert!(slow.step(&look(900, ON_BUTTON)).is_empty());
        assert_eq!(slow.step(&look(1000, ON_BUTTON)).len(), 1);
    }

    #[test]
    fn small_moves_on_the_button_do_not_restart_the_delay() {
        let mut machine = on();
        machine.delay_ms = 400;
        rest_on(&mut machine, 2);
        assert!(machine.step(&look(200, (1030, 2050))).is_empty());
        assert_eq!(machine.step(&look(400, (1040, 2070))).len(), 1);
    }

    #[test]
    fn an_app_with_one_window_keeps_windows_preview() {
        let mut machine = on();
        rest_on(&mut machine, 1);
        for now in (100..3000).step_by(16) {
            assert!(machine.step(&look(now, ON_BUTTON)).is_empty());
        }
        assert_eq!(machine.gate(None), None, "Windows' popup is never hidden");
    }

    #[test]
    fn a_point_that_is_not_an_app_button_opens_nothing() {
        let mut machine = on();
        machine.step(&look(0, ON_BUTTON));
        machine.step(&look(LOOKUP_MS, ON_BUTTON));
        assert!(machine.step(&answered(100, ON_BUTTON, None)).is_empty());
        for now in (100..2000).step_by(16) {
            assert!(machine.step(&look(now, ON_BUTTON)).is_empty());
        }
        assert_eq!(machine.gate(None), None);
    }

    #[test]
    fn leaving_before_the_delay_opens_nothing() {
        let mut machine = on();
        rest_on(&mut machine, 2);
        assert!(machine.step(&look(200, DESKTOP)).is_empty());
        assert!(machine.step(&look(800, DESKTOP)).is_empty());
        assert!(!machine.engaged());
    }

    #[test]
    fn the_popup_may_be_hidden_only_on_an_eligible_button() {
        let mut machine = on();
        rest_on(&mut machine, 2);
        let gate = machine.gate(None).expect("eligible button");
        assert!(gate.allows(ON_BUTTON, KeyState::default(), 150));
        assert!(!gate.allows(DESKTOP, KeyState::default(), 150));
        let win = KeyState {
            win_down: true,
            ..KeyState::default()
        };
        assert!(
            !gate.allows(ON_BUTTON, win, 150),
            "never with a Windows key"
        );
        let alt = KeyState {
            alt_down: true,
            ..KeyState::default()
        };
        assert!(!gate.allows(ON_BUTTON, alt, 150), "never during Alt+Tab");
        let click = KeyState {
            mouse_button_down: true,
            ..KeyState::default()
        };
        assert!(!gate.allows(ON_BUTTON, click, 150));
        let mut held = gate;
        held.keys.see(win, 140);
        assert!(
            !held.allows(ON_BUTTON, KeyState::default(), 150),
            "a Windows key let go since the last look still counts"
        );
    }

    #[test]
    fn the_gate_covers_the_strip_while_it_is_open() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let gate = machine.gate(Some(STRIP)).expect("open");
        assert!(gate.allows(IN_STRIP, KeyState::default(), now));
        assert!(gate.allows(ON_BUTTON, KeyState::default(), now));
        assert!(!gate.allows(DESKTOP, KeyState::default(), now));
    }

    #[test]
    fn win_number_while_resting_leaves_everything_to_windows() {
        let mut machine = on();
        rest_on(&mut machine, 3);
        let combo = Look {
            keys: KeyState {
                win_down: true,
                digit_down: true,
                ..KeyState::default()
            },
            ..look(200, ON_BUTTON)
        };
        assert!(machine.step(&combo).is_empty());
        assert_eq!(machine.gate(None), None);
        // Still on the button long after: no strip until the mouse leaves.
        for now in (300..4000).step_by(16) {
            assert!(machine.step(&look(now, ON_BUTTON)).is_empty());
        }
        machine.step(&look(4000, DESKTOP));
        assert!(!machine.engaged());
    }

    #[test]
    fn a_recent_key_or_alt_also_leaves_it_to_windows() {
        for keys in [
            KeyState {
                alt_down: true,
                ..KeyState::default()
            },
            KeyState {
                nav_down: true,
                ..KeyState::default()
            },
            KeyState {
                mouse_button_down: true,
                ..KeyState::default()
            },
        ] {
            let mut machine = on();
            rest_on(&mut machine, 3);
            let pressed = Look {
                keys,
                ..look(200, ON_BUTTON)
            };
            machine.step(&pressed);
            for now in (300..2000).step_by(16) {
                assert!(machine.step(&look(now, ON_BUTTON)).is_empty(), "{keys:?}");
            }
        }
    }

    #[test]
    fn the_strip_stays_while_the_mouse_moves_up_into_it() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        // Across the gap above the taskbar, then into the strip.
        assert!(machine.step(&with_strip(now + 50, (1020, 2030))).is_empty());
        assert!(machine
            .step(&with_strip(now + 200, (1020, 2020)))
            .is_empty());
        for t in (now + 300..now + 3000).step_by(16) {
            assert!(machine.step(&with_strip(t, IN_STRIP)).is_empty());
        }
        assert!(machine.is_open());
    }

    #[test]
    fn the_strip_closes_half_a_second_after_the_mouse_leaves_both() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        assert!(machine.step(&with_strip(now + 16, DESKTOP)).is_empty());
        assert!(machine
            .step(&with_strip(now + 16 + LEAVE_GRACE_MS - 1, DESKTOP))
            .is_empty());
        assert_eq!(
            machine.step(&with_strip(now + 16 + LEAVE_GRACE_MS, DESKTOP)),
            [Command::Close]
        );
        assert!(!machine.is_open());
        assert_eq!(machine.gate(Some(STRIP)), None);
    }

    #[test]
    fn coming_back_within_the_grace_keeps_it_open() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        machine.step(&with_strip(now + 16, DESKTOP));
        assert!(machine.step(&with_strip(now + 300, IN_STRIP)).is_empty());
        assert!(machine.step(&with_strip(now + 700, DESKTOP)).is_empty());
        assert!(machine.step(&with_strip(now + 1100, DESKTOP)).is_empty());
        assert_eq!(
            machine.step(&with_strip(now + 1200, DESKTOP)),
            [Command::Close]
        );
    }

    // The user saw Esc in an open group close the hover strip too (0.20.91).
    #[test]
    fn escape_that_windowdeck_keeps_leaves_the_strip_open() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let escape = Look {
            keys: KeyState {
                escape: true,
                ..KeyState::default()
            },
            strip_keeps_escape: true,
            ..with_strip(now + 16, ON_BUTTON)
        };
        assert!(machine.step(&escape).is_empty());
        assert!(machine.is_open());
        assert!(machine.step(&with_strip(now + 32, ON_BUTTON)).is_empty());
        let second = Look {
            keys: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..with_strip(now + 48, ON_BUTTON)
        };
        assert_eq!(machine.step(&second), [Command::Close]);
    }

    #[test]
    fn escape_closes_and_the_strip_waits_for_the_mouse_to_leave() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let escape = Look {
            keys: KeyState {
                escape: true,
                ..KeyState::default()
            },
            ..with_strip(now + 16, ON_BUTTON)
        };
        assert_eq!(machine.step(&escape), [Command::Close]);
        for t in (now + 32..now + 3000).step_by(16) {
            assert!(machine.step(&look(t, ON_BUTTON)).is_empty());
        }
        // Off the button and back: a new hover.
        machine.step(&look(now + 3000, (1200, 2060)));
        machine.step(&look(now + 3016, ON_BUTTON));
        assert_eq!(
            machine.step(&look(now + 3016 + LOOKUP_MS, ON_BUTTON)),
            [Command::Lookup(ON_BUTTON)]
        );
    }

    #[test]
    fn a_click_elsewhere_closes_but_a_click_in_the_strip_does_not() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = |t, at| Look {
            keys: KeyState {
                mouse_button_down: true,
                ..KeyState::default()
            },
            ..with_strip(t, at)
        };
        // A drag that starts in the strip and goes outside for a while.
        assert!(machine.step(&press(now + 16, IN_STRIP)).is_empty());
        assert!(machine.step(&press(now + 400, DESKTOP)).is_empty());
        assert!(machine.step(&press(now + 1200, DESKTOP)).is_empty());
        assert!(machine.step(&with_strip(now + 1300, IN_STRIP)).is_empty());
        assert!(machine.is_open());

        assert!(machine.step(&with_strip(now + 1400, DESKTOP)).is_empty());
        assert_eq!(machine.step(&press(now + 1416, DESKTOP)), [Command::Close]);
    }

    #[test]
    fn a_right_click_on_the_button_closes_and_leaves_it_to_windows() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = Look {
            keys: KeyState {
                mouse_button_down: true,
                right_down: true,
                ..KeyState::default()
            },
            ..with_strip(now + 16, ON_BUTTON)
        };
        assert_eq!(machine.step(&press), [Command::Close]);
        assert_eq!(machine.gate(None), None);
        for t in (now + 32..now + 2000).step_by(16) {
            assert!(machine.step(&look(t, ON_BUTTON)).is_empty());
        }
    }

    const ON_NEXT: Point = (1070, 2060);

    fn left_down(now: u64, cursor: Point) -> Look {
        Look {
            keys: KeyState {
                mouse_button_down: true,
                left_down: true,
                ..KeyState::default()
            },
            ..look(now, cursor)
        }
    }

    fn next_button(windows: usize) -> Button {
        Button {
            app: "Code".to_string(),
            rect: NEXT,
            windows,
        }
    }

    #[test]
    fn a_left_click_on_a_held_button_opens_the_strip_at_once() {
        let mut machine = on();
        rest_on(&mut machine, 3);
        // Well before the hover delay is over.
        assert_eq!(
            machine.step(&left_down(110, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );
        assert_eq!(
            machine.take_click_note().as_deref(),
            Some("a click on Chrome.UserData.Profile3 opens WindowDeck")
        );
        assert_eq!(machine.take_click_note(), None, "logged once");
        let gate = machine.gate(None).expect("open");
        assert!(
            gate.allows(ON_BUTTON, left_down(120, ON_BUTTON).keys, 120),
            "the list the click brings is hidden while the button is down"
        );
        assert!(gate.allows(ON_BUTTON, KeyState::default(), 130));
    }

    #[test]
    fn a_click_before_the_button_is_known_asks_at_once_and_opens() {
        let mut machine = on();
        assert!(machine.step(&look(0, ON_BUTTON)).is_empty());
        assert_eq!(
            machine.step(&left_down(16, ON_BUTTON)),
            [Command::Lookup(ON_BUTTON)],
            "no wait for the mouse to rest"
        );
        let answer = Look {
            keys: left_down(0, ON_BUTTON).keys,
            ..answered(40, ON_BUTTON, Some(button(2)))
        };
        assert!(machine.step(&answer).is_empty());
        assert_eq!(
            machine.step(&look(56, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );
    }

    #[test]
    fn a_left_click_keeps_the_open_strip_and_hides_the_list_it_brings() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = Look {
            strip: Some(STRIP),
            ..left_down(now + 16, ON_BUTTON)
        };
        assert!(machine.step(&press).is_empty());
        assert!(machine.is_open());
        assert_eq!(
            machine.take_click_note().as_deref(),
            Some("a click on Chrome.UserData.Profile3 keeps WindowDeck open")
        );
        let gate = machine.gate(Some(STRIP)).expect("open");
        assert!(gate.allows(ON_BUTTON, press.keys, now + 20));
        let right = KeyState {
            mouse_button_down: true,
            right_down: true,
            ..KeyState::default()
        };
        assert!(
            !gate.allows(ON_BUTTON, right, now + 20),
            "the jump list stays"
        );
        assert!(
            !gate.allows(DESKTOP, press.keys, now + 20),
            "only on the button"
        );
        for t in (now + 32..now + 2000).step_by(16) {
            assert!(machine.step(&with_strip(t, ON_BUTTON)).is_empty());
        }
        assert!(machine.is_open());
    }

    #[test]
    fn a_left_click_on_another_apps_button_moves_the_strip() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = Look {
            strip: Some(STRIP),
            ..left_down(now + 16, ON_NEXT)
        };
        assert_eq!(machine.step(&press), [Command::Lookup(ON_NEXT)]);
        assert!(machine.is_open());
        let answer = Look {
            strip: Some(STRIP),
            keys: press.keys,
            ..answered(now + 40, ON_NEXT, Some(next_button(2)))
        };
        assert_eq!(
            machine.step(&answer),
            [Command::Open {
                app: "Code".to_string(),
                button: NEXT
            }]
        );
        assert_eq!(machine.open_button(), Some(NEXT));
        assert_eq!(
            machine.take_click_note().as_deref(),
            Some("a click on Code opens WindowDeck")
        );
    }

    #[test]
    fn a_left_click_on_a_one_window_app_or_no_app_closes_the_strip() {
        for answer in [Some(next_button(1)), None] {
            let mut machine = on();
            let now = open_strip(&mut machine);
            let press = Look {
                strip: Some(STRIP),
                ..left_down(now + 16, ON_NEXT)
            };
            assert_eq!(machine.step(&press), [Command::Lookup(ON_NEXT)]);
            let answered = Look {
                strip: Some(STRIP),
                ..answered(now + 40, ON_NEXT, answer.clone())
            };
            assert_eq!(machine.step(&answered), [Command::Close], "{answer:?}");
            machine.step(&look(now + 56, ON_NEXT));
            let note =
                answer.map(|_| "a click on Code is left to Windows: 1 of its windows counted");
            assert_eq!(machine.take_click_note().as_deref(), note);
        }
    }

    #[test]
    fn a_drag_from_the_strip_button_does_not_take_the_next_button() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let held = |t, at| Look {
            strip: Some(STRIP),
            ..left_down(t, at)
        };
        assert!(machine.step(&held(now + 16, ON_BUTTON)).is_empty());
        assert!(machine.step(&held(now + 32, ON_NEXT)).is_empty());
        assert_eq!(
            machine.step(&held(now + 32 + LOOKUP_MS, ON_NEXT)),
            [Command::Lookup(ON_NEXT)]
        );
        let answer = Look {
            strip: Some(STRIP),
            keys: held(0, ON_NEXT).keys,
            ..answered(now + 120, ON_NEXT, Some(next_button(2)))
        };
        assert_eq!(machine.step(&answer), [Command::Close]);
    }

    #[test]
    fn a_left_click_on_a_one_window_app_does_nothing_special() {
        let mut machine = on();
        rest_on(&mut machine, 1);
        assert!(machine.step(&left_down(110, ON_BUTTON)).is_empty());
        assert_eq!(machine.gate(None), None);
        assert_eq!(
            machine.take_click_note().as_deref(),
            Some(
                "a click on Chrome.UserData.Profile3 is left to Windows: 1 of its windows counted"
            )
        );
        for t in (126..2000).step_by(16) {
            assert!(machine.step(&look(t, ON_BUTTON)).is_empty());
        }
        assert_eq!(machine.take_click_note(), None, "said once");
    }

    #[test]
    fn a_strip_that_closes_right_after_a_click_on_its_button_opens_again() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = Look {
            strip: Some(STRIP),
            strip_focused: true,
            ..left_down(now + 16, ON_BUTTON)
        };
        assert!(machine.step(&press).is_empty());
        assert!(machine.step(&with_strip(now + 100, ON_BUTTON)).is_empty());
        // It had the keyboard and lost it to the taskbar.
        assert_eq!(
            machine.step(&look(now + 400, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );
        assert!(machine.is_open());
        // Closing by itself again, with no new click, stays closed.
        assert!(machine.step(&with_strip(now + 500, ON_BUTTON)).is_empty());
        assert!(machine.step(&look(now + 600, ON_BUTTON)).is_empty());
        assert!(!machine.is_open());
    }

    #[test]
    fn after_win_number_a_later_left_click_opens_the_strip() {
        let mut machine = on();
        rest_on(&mut machine, 3);
        let combo = Look {
            keys: KeyState {
                win_down: true,
                digit_down: true,
                ..KeyState::default()
            },
            ..look(200, ON_BUTTON)
        };
        machine.step(&combo);
        assert_eq!(machine.gate(None), None, "Windows' list");
        assert!(machine.step(&look(300, ON_BUTTON)).is_empty(), "Win let go");
        assert_eq!(
            machine.step(&left_down(3016, ON_BUTTON)),
            [Command::Lookup(ON_BUTTON)]
        );
        assert!(machine
            .step(&answered(3040, ON_BUTTON, Some(button(3))))
            .is_empty());
        assert_eq!(
            machine.step(&look(3056, ON_BUTTON)),
            [Command::Open {
                app: "Chrome.UserData.Profile3".to_string(),
                button: BUTTON
            }]
        );
    }

    #[test]
    fn a_middle_click_on_the_strip_button_keeps_the_strip_open() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let middle = |t, at| Look {
            keys: KeyState {
                mouse_button_down: true,
                middle_down: true,
                ..KeyState::default()
            },
            ..with_strip(t, at)
        };
        assert!(machine.step(&middle(now + 16, ON_BUTTON)).is_empty());
        assert!(machine.step(&middle(now + 100, ON_BUTTON)).is_empty());
        assert!(machine.step(&with_strip(now + 200, ON_BUTTON)).is_empty());
        assert!(machine.is_open());
        // The new window takes the front; the strip is still there.
        assert!(machine.step(&with_strip(now + 2000, ON_BUTTON)).is_empty());
        assert!(machine.is_open());

        // A middle-click anywhere else still closes it.
        assert_eq!(machine.step(&middle(now + 2100, DESKTOP)), [Command::Close]);
    }

    #[test]
    fn a_middle_click_on_another_apps_button_closes_the_strip() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let press = Look {
            keys: KeyState {
                mouse_button_down: true,
                middle_down: true,
                ..KeyState::default()
            },
            ..with_strip(now + 16, (1070, 2060))
        };
        assert_eq!(machine.step(&press), [Command::Close]);
    }

    #[test]
    fn a_right_click_outside_still_closes_the_strip() {
        for at in [ON_BUTTON, DESKTOP] {
            let mut machine = on();
            let now = open_strip(&mut machine);
            let press = Look {
                keys: KeyState {
                    mouse_button_down: true,
                    ..KeyState::default()
                },
                ..with_strip(now + 16, at)
            };
            assert_eq!(machine.step(&press), [Command::Close], "{at:?}");
        }
    }

    #[test]
    fn a_windows_key_closes_the_strip_at_once() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let win = Look {
            keys: KeyState {
                win_down: true,
                ..KeyState::default()
            },
            ..with_strip(now + 16, IN_STRIP)
        };
        assert_eq!(machine.step(&win), [Command::Close]);
        assert_eq!(machine.gate(Some(STRIP)), None);
    }

    #[test]
    fn with_win_number_on_a_windows_key_closes_nothing_while_down() {
        let win = KeyState {
            win_down: true,
            ..KeyState::default()
        };
        let held = |t, taken| Look {
            keys: win,
            win_number: true,
            win_digit_taken: taken,
            ..with_strip(t, IN_STRIP)
        };
        let let_go = |t, taken| Look {
            win_number: true,
            win_digit_taken: taken,
            ..with_strip(t, IN_STRIP)
        };
        // Win alone: nothing while it is down, the strip closes once it is
        // let go (and Start opens).
        let mut machine = on();
        let now = open_strip(&mut machine);
        for t in (now + 16..now + 400).step_by(16) {
            assert!(machine.step(&held(t, false)).is_empty(), "{t}");
        }
        assert!(machine.is_open());
        assert_eq!(machine.step(&let_go(now + 416, false)), [Command::Close]);
        assert!(!machine.is_open());

        // Win and a digit: the keyboard took the strip over, so it stays
        // and the hover lets go of it.
        let mut machine = on();
        let now = open_strip(&mut machine);
        assert!(machine.step(&held(now + 16, false)).is_empty());
        assert!(machine.step(&held(now + 32, true)).is_empty());
        assert!(machine.step(&let_go(now + 48, true)).is_empty());
        assert!(!machine.is_open());
        assert!(
            machine.step(&let_go(now + 2000, true)).is_empty(),
            "nothing later either"
        );
    }

    #[test]
    fn alt_closes_a_strip_that_has_no_keyboard_but_not_one_that_has() {
        let alt = KeyState {
            alt_down: true,
            ..KeyState::default()
        };
        let mut unfocused = on();
        let now = open_strip(&mut unfocused);
        let alt_tab = Look {
            keys: alt,
            ..with_strip(now + 16, IN_STRIP)
        };
        assert_eq!(
            unfocused.step(&alt_tab),
            [Command::Close],
            "Alt+Tab stays safe"
        );

        let mut focused = on();
        let now = open_strip(&mut focused);
        for t in (now + 16..now + 1000).step_by(16) {
            let held = Look {
                keys: alt,
                strip_focused: true,
                ..with_strip(t, IN_STRIP)
            };
            assert!(
                focused.step(&held).is_empty(),
                "Alt+arrow in a clicked-in strip"
            );
        }
        assert!(focused.is_open());
        assert_eq!(
            focused
                .gate(Some(STRIP))
                .map(|gate| gate.allows(IN_STRIP, alt, now + 1000)),
            Some(false),
            "Windows' own popup is still left alone while Alt is down"
        );
    }

    #[test]
    fn a_windows_key_closes_even_a_strip_that_has_the_keyboard() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let win = Look {
            keys: KeyState {
                win_down: true,
                alt_down: true,
                ..KeyState::default()
            },
            strip_focused: true,
            ..with_strip(now + 16, IN_STRIP)
        };
        assert_eq!(machine.step(&win), [Command::Close]);
    }

    #[test]
    fn a_strip_that_closed_itself_is_not_opened_again_on_the_same_button() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        // A card was clicked: the strip went away by itself.
        assert!(machine.step(&look(now + 16, ON_BUTTON)).is_empty());
        assert!(!machine.is_open());
        for t in (now + 32..now + 2000).step_by(16) {
            assert!(machine.step(&look(t, ON_BUTTON)).is_empty());
        }
    }

    #[test]
    fn a_strip_that_never_shows_is_given_up() {
        let mut machine = on();
        rest_on(&mut machine, 2);
        machine.step(&look(400, ON_BUTTON));
        assert!(machine
            .step(&look(400 + OPEN_TIMEOUT_MS - 1, ON_BUTTON))
            .is_empty());
        assert_eq!(
            machine.step(&look(400 + OPEN_TIMEOUT_MS, ON_BUTTON)),
            [Command::Close]
        );
    }

    #[test]
    fn win_alt_a_strip_already_open_is_left_alone() {
        let mut machine = on();
        rest_on(&mut machine, 2);
        assert!(machine.step(&with_strip(400, ON_BUTTON)).is_empty());
        assert!(!machine.is_open());
    }

    #[test]
    fn the_strip_follows_the_mouse_to_the_next_app() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let next_point = (1070, 2060);
        assert!(machine.step(&with_strip(now + 16, next_point)).is_empty());
        assert_eq!(
            machine.step(&with_strip(now + 16 + LOOKUP_MS, next_point)),
            [Command::Lookup(next_point)]
        );
        let other = Button {
            app: "Telegram.TelegramDesktop".to_string(),
            rect: NEXT,
            windows: 2,
        };
        let answer = Look {
            answer: Some(Answer {
                at: next_point,
                button: Some(other),
            }),
            ..with_strip(now + 120, next_point)
        };
        assert_eq!(
            machine.step(&answer),
            [Command::Open {
                app: "Telegram.TelegramDesktop".to_string(),
                button: NEXT
            }]
        );
        assert_eq!(machine.app(), Some("Telegram.TelegramDesktop"));
        assert!(machine.step(&with_strip(now + 2000, next_point)).is_empty());
    }

    #[test]
    fn moving_to_a_one_window_app_closes_the_strip() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let next_point = (1070, 2060);
        machine.step(&with_strip(now + 16, next_point));
        machine.step(&with_strip(now + 16 + LOOKUP_MS, next_point));
        let single = Look {
            answer: Some(Answer {
                at: next_point,
                button: Some(Button {
                    app: "Notepad".to_string(),
                    rect: NEXT,
                    windows: 1,
                }),
            }),
            ..with_strip(now + 120, next_point)
        };
        assert_eq!(machine.step(&single), [Command::Close]);
        let gate = machine.gate(None);
        assert!(
            !gate.is_some_and(|gate| gate.allows(next_point, KeyState::default(), now + 130)),
            "Windows' popup for the one-window app is left alone"
        );
    }

    const NEXT_POINT: Point = (1070, 2060);
    const FAR_POINT: Point = (2000, 2060);

    fn hides(machine: &Machine, cursor: Point, now: u64) -> bool {
        machine
            .gate(Some(STRIP))
            .is_some_and(|gate| gate.allows(cursor, KeyState::default(), now))
    }

    fn next(windows: usize) -> Button {
        Button {
            app: "Telegram.TelegramDesktop".to_string(),
            rect: NEXT,
            windows,
        }
    }

    /// From the open strip to the next button, until its lookup is asked.
    fn move_to_next(machine: &mut Machine, now: u64) -> u64 {
        machine.step(&with_strip(now + 16, NEXT_POINT));
        assert!(hides(machine, NEXT_POINT, now + 16), "before the lookup");
        assert_eq!(
            machine.step(&with_strip(now + 16 + LOOKUP_MS, NEXT_POINT)),
            [Command::Lookup(NEXT_POINT)]
        );
        assert!(hides(machine, NEXT_POINT, now + 16 + LOOKUP_MS), "asked");
        now + 16 + LOOKUP_MS
    }

    #[test]
    fn from_the_open_strip_the_next_button_stays_hidden_until_it_is_known() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        machine.step(&with_strip(now + 8, FAR_POINT));
        assert!(hides(&machine, FAR_POINT, now + 8), "moving along");
        let now = move_to_next(&mut machine, now + 8);
        let answer = Look {
            answer: Some(Answer {
                at: NEXT_POINT,
                button: Some(next(2)),
            }),
            ..with_strip(now + 40, NEXT_POINT)
        };
        assert_eq!(machine.step(&answer).len(), 1, "opens for the next app");
        assert_eq!(machine.open_button(), Some(NEXT));
        assert!(hides(&machine, NEXT_POINT, now + 40), "no gap");
        assert!(!hides(&machine, DESKTOP, now + 40));
    }

    #[test]
    fn a_next_button_with_one_window_is_left_to_windows() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let now = move_to_next(&mut machine, now);
        let answer = Look {
            answer: Some(Answer {
                at: NEXT_POINT,
                button: Some(next(1)),
            }),
            ..with_strip(now + 40, NEXT_POINT)
        };
        assert_eq!(machine.step(&answer), [Command::Close]);
        assert!(!hides(&machine, NEXT_POINT, now + 40));
        assert!(!hides(&machine, FAR_POINT, now + 40), "not carried on");
    }

    #[test]
    fn a_point_that_is_no_app_button_stops_the_carry_there() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let now = move_to_next(&mut machine, now);
        machine.step(&Look {
            answer: Some(Answer {
                at: NEXT_POINT,
                button: None,
            }),
            ..with_strip(now + 40, NEXT_POINT)
        });
        assert!(machine.is_open(), "the strip waits out its grace");
        assert!(!hides(&machine, NEXT_POINT, now + 40));
        assert!(
            hides(&machine, IN_STRIP, now + 40),
            "the strip is still covered"
        );
    }

    #[test]
    fn from_an_eligible_button_the_next_one_stays_hidden_until_known() {
        let mut machine = on();
        machine.delay_ms = 1000;
        rest_on(&mut machine, 2);
        machine.step(&look(120, NEXT_POINT));
        assert!(hides(&machine, NEXT_POINT, 120));
        machine.step(&look(120 + LOOKUP_MS, NEXT_POINT));
        assert!(hides(&machine, NEXT_POINT, 120 + LOOKUP_MS));
        machine.step(&answered(200, NEXT_POINT, Some(next(3))));
        assert_eq!(machine.app(), Some("Telegram.TelegramDesktop"));
        assert!(hides(&machine, NEXT_POINT, 200), "on the known button now");
    }

    /// Windows' popup is hidden or cannot be seen here.
    fn concealed(machine: &Machine, now: u64) -> bool {
        hides(machine, NEXT_POINT, now)
            || machine.see_through(Some(STRIP), NEXT_POINT, KeyState::default(), now)
    }

    /// Seen on 2026-12-23: a click on File Explorer's button showed nothing.
    /// The mouse came from another app's button, and the lookup hung.
    #[test]
    fn a_click_on_a_button_that_is_never_known_shows_windows_popup() {
        let mut machine = on();
        machine.delay_ms = 1000;
        rest_on(&mut machine, 2);
        assert_eq!(
            machine.step(&left_down(120, NEXT_POINT)),
            [Command::Lookup(NEXT_POINT)]
        );
        machine.step(&look(136, NEXT_POINT));
        assert!(concealed(&machine, 136), "for a moment");
        assert_eq!(machine.take_undo(), None);
        let after = 120 + HIDE_UNKNOWN_MS + 1;
        machine.step(&look(after, NEXT_POINT));
        assert!(!concealed(&machine, after));
        assert_eq!(machine.take_undo(), Some(true), "it is shown again");
        for now in (after + 16..after + 3000).step_by(16) {
            machine.step(&look(now, NEXT_POINT));
            assert!(!concealed(&machine, now), "{now}");
            assert_eq!(machine.take_undo(), None);
        }
        // The answer comes at last.
        machine.step(&answered(after + 3000, NEXT_POINT, Some(next(1))));
        assert!(!concealed(&machine, after + 3000));
    }

    #[test]
    fn from_the_open_strip_a_lookup_that_hangs_gives_the_popup_back() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let asked = move_to_next(&mut machine, now);
        let after = now + 16 + HIDE_UNKNOWN_MS + 1;
        assert!(after > asked);
        machine.step(&with_strip(after, NEXT_POINT));
        assert!(!concealed(&machine, after));
        assert_eq!(machine.take_undo(), Some(false));
    }

    #[test]
    fn leaving_for_the_popup_right_after_a_click_shows_it_again() {
        let mut machine = on();
        machine.delay_ms = 1000;
        rest_on(&mut machine, 2);
        machine.step(&left_down(120, NEXT_POINT));
        machine.step(&look(136, NEXT_POINT));
        machine.step(&look(200, DESKTOP));
        assert_eq!(machine.take_undo(), Some(true));
        assert_eq!(machine.gate(None), None);
    }

    #[test]
    fn leaving_the_taskbar_ends_the_carry() {
        let mut machine = on();
        machine.delay_ms = 1000;
        rest_on(&mut machine, 2);
        machine.step(&look(120, NEXT_POINT));
        assert!(hides(&machine, NEXT_POINT, 120));
        machine.step(&look(140, DESKTOP));
        assert_eq!(machine.gate(None), None);
        machine.step(&look(160, NEXT_POINT));
        assert!(!hides(&machine, NEXT_POINT, 160), "a fresh hover");

        let mut open = on();
        let now = open_strip(&mut open);
        open.step(&with_strip(now + 16, NEXT_POINT));
        open.step(&with_strip(now + 32, DESKTOP));
        assert!(!hides(&open, NEXT_POINT, now + 32));
    }

    #[test]
    fn a_windows_key_stops_the_carry_from_hiding() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        machine.step(&with_strip(now + 16, NEXT_POINT));
        let gate = machine.gate(Some(STRIP)).expect("carried");
        let win = KeyState {
            win_down: true,
            ..KeyState::default()
        };
        assert!(!gate.allows(NEXT_POINT, win, now + 16));
        let mut held = gate;
        held.keys.see(win, now + 10);
        assert!(!held.allows(NEXT_POINT, KeyState::default(), now + 16));
    }

    #[test]
    fn a_first_hover_hides_nothing_before_the_answer() {
        let mut machine = on();
        machine.step(&look(0, NEXT_POINT));
        assert_eq!(machine.gate(None), None);
        machine.step(&look(LOOKUP_MS, NEXT_POINT));
        assert_eq!(machine.gate(None), None);
        machine.step(&answered(100, NEXT_POINT, Some(next(1))));
        assert!(!hides(&machine, NEXT_POINT, 100));
    }

    #[test]
    fn known_buttons_are_covered_or_left_alone_at_once() {
        let mut machine = on();
        let now = open_strip(&mut machine);
        let now = move_to_next(&mut machine, now);
        machine.step(&Look {
            answer: Some(Answer {
                at: NEXT_POINT,
                button: Some(next(1)),
            }),
            ..with_strip(now + 40, NEXT_POINT)
        });
        // Back to the first app: known to have 3 windows, so covered at
        // once, before any lookup.
        machine.step(&look(now + 60, ON_BUTTON));
        assert!(hides(&machine, ON_BUTTON, now + 60));
        assert!(!hides(&machine, NEXT_POINT, now + 60));

        // Its strip opens again; moving on to the one-window app, known
        // now, never hides that app's popup.
        machine.step(&look(now + 60 + LOOKUP_MS, ON_BUTTON));
        machine.step(&answered(now + 140, ON_BUTTON, Some(button(3))));
        assert_eq!(machine.step(&look(now + 300, ON_BUTTON)).len(), 1);
        machine.step(&with_strip(now + 320, NEXT_POINT));
        assert!(!hides(&machine, NEXT_POINT, now + 320));
        assert!(
            hides(&machine, FAR_POINT, now + 320),
            "other buttons still are"
        );
    }

    #[test]
    fn switching_off_closes_at_once_and_stops_everything() {
        let mut machine = on();
        open_strip(&mut machine);
        assert_eq!(machine.switch(false), [Command::Close]);
        assert!(!machine.engaged());
        assert_eq!(machine.gate(Some(STRIP)), None);
        assert!(machine.step(&look(5000, ON_BUTTON)).is_empty());
        assert!(machine.step(&look(6000, ON_BUTTON)).is_empty());
        assert!(!machine.engaged());

        let mut idle = on();
        assert!(idle.switch(false).is_empty());
        assert!(idle.switch(true).is_empty());
        assert!(idle.on);
    }
}
