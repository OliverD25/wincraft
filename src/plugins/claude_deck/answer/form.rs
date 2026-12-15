//! A question card's answers as the user builds them: the questions read
//! from the AskUserQuestion input, the option picked or the boxes ticked
//! for each, the words typed as "Other", the step for several questions,
//! and the keyboard. The card and the Waits for you tab both draw it.
//!
//! - One question, one choice: a click on an option sends at once.
//! - Ticks (multiSelect) or your own words: Send.
//! - Several questions: a pick moves to the next one; the last one has
//!   Send all, which sends every answer at once.

use serde_json::Value;

use crate::core::claude_hold::Reply;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Opt {
    pub label: String,
    pub description: String,
    /// What the option would look like, when Claude gave one.
    pub preview: Option<String>,
}

impl Opt {
    /// The words shown while the mouse rests on the option.
    pub fn more(&self) -> Option<&str> {
        self.preview
            .as_deref()
            .filter(|text| !text.trim().is_empty())
            .or(Some(self.description.as_str()).filter(|text| !text.trim().is_empty()))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// The exact text: the answer is keyed by it.
    pub text: String,
    pub header: String,
    pub options: Vec<Opt>,
    pub multi: bool,
}

/// The questions of an AskUserQuestion input; those without text are
/// left out.
pub fn questions(input: &Value) -> Vec<Question> {
    let text = |value: &Value, key: &str| {
        value
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let Some(list) = input.get("questions").and_then(Value::as_array) else {
        return Vec::new();
    };
    list.iter()
        .map(|question| Question {
            text: text(question, "question"),
            header: text(question, "header"),
            multi: question
                .get("multiSelect")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            options: question
                .get("options")
                .and_then(Value::as_array)
                .map(|options| {
                    options
                        .iter()
                        .map(|option| Opt {
                            label: text(option, "label"),
                            description: text(option, "description"),
                            preview: option
                                .get("preview")
                                .and_then(Value::as_str)
                                .map(str::to_string),
                        })
                        .filter(|option| !option.label.trim().is_empty())
                        .collect()
                })
                .unwrap_or_default(),
        })
        .filter(|question| !question.text.trim().is_empty())
        .collect()
}

/// What the user picked for one question.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pick {
    /// The options picked, in their order on the card.
    pub chosen: Vec<usize>,
    /// "Other" is on, with these words.
    pub other_on: bool,
    pub other: String,
}

impl Pick {
    /// The answer: the labels, ", " between them, then the user's own
    /// words. None when nothing is picked yet.
    pub fn answer(&self, question: &Question) -> Option<String> {
        let mut parts: Vec<String> = self
            .chosen
            .iter()
            .filter_map(|at| question.options.get(*at))
            .map(|option| option.label.clone())
            .collect();
        let own = self.other.trim();
        if self.other_on && !own.is_empty() {
            parts.push(own.to_string());
        }
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

/// Where the keyboard is on the card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    #[default]
    None,
    Option(usize),
    Other,
    Back,
    /// Next, Send or Send all.
    Next,
    InApp,
    Allow,
    Deny,
}

/// A key the card hears.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Digit(u8),
    Space,
    Tab,
    BackTab,
    Up,
    Down,
    Enter,
    Backspace,
    Char(char),
}

/// A key from its virtual-key code. None for Esc, letters (they come as
/// characters, `from_char`) and keys the card does not use.
pub fn from_vk(vk: u32, shift: bool) -> Option<Key> {
    match vk {
        0x30..=0x39 if !shift => Some(Key::Digit((vk - 0x30) as u8)),
        0x60..=0x69 => Some(Key::Digit((vk - 0x60) as u8)),
        0x20 => Some(Key::Space),
        0x09 if shift => Some(Key::BackTab),
        0x09 => Some(Key::Tab),
        0x26 => Some(Key::Up),
        0x28 => Some(Key::Down),
        0x0D => Some(Key::Enter),
        0x08 => Some(Key::Backspace),
        _ => None,
    }
}

/// A typed character, unless `from_vk` gave its key already.
pub fn from_char(c: char) -> Option<Key> {
    (!c.is_control() && c != ' ' && !c.is_ascii_digit()).then_some(Key::Char(c))
}

/// Esc gives the keyboard back.
pub const VK_ESCAPE: u32 = 0x1B;

/// What a click or key did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Done {
    Nothing,
    Reply(Reply),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Form {
    pub questions: Vec<Question>,
    pub picks: Vec<Pick>,
    pub step: usize,
    pub focus: Focus,
    /// Whether the card shows "Answer in the app".
    pub in_app: bool,
}

/// The most words "Other" takes.
const MOST_OTHER_CHARS: usize = 500;

impl Form {
    pub fn new(questions: Vec<Question>, in_app: bool) -> Self {
        let picks = vec![Pick::default(); questions.len()];
        Self {
            questions,
            picks,
            step: 0,
            focus: Focus::None,
            in_app,
        }
    }

    pub fn question(&self) -> Option<&Question> {
        self.questions.get(self.step)
    }

    pub fn pick(&self) -> Option<&Pick> {
        self.picks.get(self.step)
    }

    fn several(&self) -> bool {
        self.questions.len() > 1
    }

    fn last(&self) -> bool {
        self.step + 1 >= self.questions.len()
    }

    /// "2 of 3" for several questions.
    pub fn step_label(&self) -> Option<String> {
        self.several()
            .then(|| format!("{} of {}", self.step + 1, self.questions.len()))
    }

    /// Every question's text and answer, once every one has an answer.
    pub fn answers(&self) -> Option<Vec<(String, String)>> {
        self.questions
            .iter()
            .zip(&self.picks)
            .map(|(question, pick)| Some((question.text.clone(), pick.answer(question)?)))
            .collect()
    }

    fn answered_now(&self) -> bool {
        match (self.question(), self.pick()) {
            (Some(question), Some(pick)) => pick.answer(question).is_some(),
            _ => false,
        }
    }

    /// The main button's words; None when the card needs none (one
    /// question with one choice: a click sends).
    pub fn next_label(&self) -> Option<&'static str> {
        let question = self.question()?;
        let own_words = self.pick().is_some_and(|pick| pick.other_on);
        if !self.last() {
            Some("Next")
        } else if self.several() {
            Some("Send all")
        } else if question.multi || own_words {
            Some("Send")
        } else {
            None
        }
    }

    /// Whether the main button does something now.
    pub fn can_next(&self) -> bool {
        if self.last() {
            self.answers().is_some()
        } else {
            self.answered_now()
        }
    }

    fn send(&self) -> Done {
        match self.answers() {
            Some(answers) => Done::Reply(Reply::Answers { answers }),
            None => Done::Nothing,
        }
    }

    /// A click on option `at`.
    pub fn click_option(&mut self, at: usize) -> Done {
        let Some(question) = self.questions.get(self.step) else {
            return Done::Nothing;
        };
        if at >= question.options.len() {
            return Done::Nothing;
        }
        let multi = question.multi;
        let pick = &mut self.picks[self.step];
        self.focus = Focus::Option(at);
        if multi {
            match pick.chosen.iter().position(|chosen| *chosen == at) {
                Some(found) => {
                    pick.chosen.remove(found);
                }
                None => {
                    pick.chosen.push(at);
                    pick.chosen.sort_unstable();
                }
            }
            return Done::Nothing;
        }
        pick.chosen = vec![at];
        pick.other_on = false;
        if !self.several() {
            return self.send();
        }
        if !self.last() {
            self.step += 1;
            self.focus = Focus::None;
        }
        Done::Nothing
    }

    /// A click on "Other": the typed words count from now on. With one
    /// choice, they replace the picked option.
    pub fn click_other(&mut self) {
        let Some(question) = self.questions.get(self.step) else {
            return;
        };
        let multi = question.multi;
        let pick = &mut self.picks[self.step];
        pick.other_on = true;
        if !multi {
            pick.chosen.clear();
        }
        self.focus = Focus::Other;
    }

    pub fn type_char(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        if let Some(pick) = self.picks.get_mut(self.step) {
            if pick.other.chars().count() < MOST_OTHER_CHARS {
                pick.other.push(c);
            }
        }
    }

    /// Sets the typed words at once (the Waits for you tab's text field).
    pub fn set_other(&mut self, text: &str) {
        if let Some(pick) = self.picks.get_mut(self.step) {
            pick.other = text.chars().take(MOST_OTHER_CHARS).collect();
        }
    }

    pub fn backspace(&mut self) {
        if let Some(pick) = self.picks.get_mut(self.step) {
            pick.other.pop();
        }
    }

    /// Next, Send or Send all.
    pub fn next(&mut self) -> Done {
        if !self.can_next() {
            return Done::Nothing;
        }
        if self.last() {
            return self.send();
        }
        self.step += 1;
        self.focus = Focus::None;
        Done::Nothing
    }

    pub fn back(&mut self) {
        if self.step > 0 {
            self.step -= 1;
            self.focus = Focus::None;
        }
    }

    /// The places Tab goes through, top to bottom.
    pub fn stops(&self) -> Vec<Focus> {
        let mut stops: Vec<Focus> = (0..self.question().map_or(0, |q| q.options.len()))
            .map(Focus::Option)
            .collect();
        stops.push(Focus::Other);
        if self.step > 0 {
            stops.push(Focus::Back);
        }
        if self.next_label().is_some() {
            stops.push(Focus::Next);
        }
        if self.in_app {
            stops.push(Focus::InApp);
        }
        stops
    }

    fn move_focus(&mut self, by: isize) {
        let stops = self.stops();
        let at = stops.iter().position(|stop| *stop == self.focus);
        let next = match at {
            Some(at) => (at as isize + by).rem_euclid(stops.len() as isize) as usize,
            None if by > 0 => 0,
            None => stops.len() - 1,
        };
        self.focus = stops[next];
    }

    /// A key while the card has the keyboard.
    pub fn key(&mut self, key: Key) -> Done {
        if self.focus == Focus::Other {
            match key {
                Key::Char(c) => {
                    self.type_char(c);
                    return Done::Nothing;
                }
                Key::Digit(d) => {
                    self.type_char(char::from(b'0' + d.min(9)));
                    return Done::Nothing;
                }
                Key::Space => {
                    self.type_char(' ');
                    return Done::Nothing;
                }
                Key::Backspace => {
                    self.backspace();
                    return Done::Nothing;
                }
                Key::Enter => return self.next(),
                _ => {}
            }
        }
        match key {
            Key::Digit(d) => {
                let count = self.question().map_or(0, |q| q.options.len());
                let at = usize::from(d);
                if (1..=count).contains(&at) {
                    return self.click_option(at - 1);
                }
                if at == count + 1 {
                    self.click_other();
                }
                Done::Nothing
            }
            Key::Tab | Key::Down => {
                self.move_focus(1);
                Done::Nothing
            }
            Key::BackTab | Key::Up => {
                self.move_focus(-1);
                Done::Nothing
            }
            Key::Space => {
                if let Focus::Option(at) = self.focus {
                    let multi = self.question().is_some_and(|q| q.multi);
                    if multi {
                        return self.click_option(at);
                    }
                    if let Some(pick) = self.picks.get_mut(self.step) {
                        pick.chosen = vec![at];
                        pick.other_on = false;
                    }
                }
                Done::Nothing
            }
            Key::Enter => match self.focus {
                Focus::Option(at) if !self.question().is_some_and(|q| q.multi) => {
                    self.click_option(at)
                }
                Focus::Back => {
                    self.back();
                    Done::Nothing
                }
                Focus::InApp => Done::Reply(Reply::Pass),
                _ => self.next(),
            },
            // A letter starts the user's own words.
            Key::Char(c) if !c.is_control() => {
                self.click_other();
                self.type_char(c);
                Done::Nothing
            }
            _ => Done::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
