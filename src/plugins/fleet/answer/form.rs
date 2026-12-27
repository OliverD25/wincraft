//! A question card's answers (`deck_engine::card::form`), and the Windows
//! keys the card hears.

pub use deck_engine::card::form::*;

use crate::core::notice::listen::KeyState;

/// A key from its virtual-key code. None for Esc, letters (they come as
/// characters, `from_char`) and keys the card does not use.
pub fn from_vk(vk: u32, with: KeyState) -> Option<Key> {
    let shift = with.shift;
    match vk {
        // Enter with Ctrl never sends or picks; held down, it counts once.
        0x0D if with.ctrl => (!with.again).then_some(Key::InApp),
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

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: KeyState = KeyState {
        shift: false,
        ctrl: false,
        again: false,
    };
    const SHIFT: KeyState = KeyState {
        shift: true,
        ..PLAIN
    };
    const CTRL: KeyState = KeyState {
        ctrl: true,
        ..PLAIN
    };

    #[test]
    fn window_keys_turn_into_card_keys_once() {
        assert_eq!(from_vk(0x31, PLAIN), Some(Key::Digit(1)));
        assert_eq!(from_vk(0x31, SHIFT), None, "Shift+1 comes as '!'");
        assert_eq!(from_vk(0x63, PLAIN), Some(Key::Digit(3)), "the number pad");
        assert_eq!(from_vk(0x09, SHIFT), Some(Key::BackTab));
        assert_eq!(from_vk(0x0D, PLAIN), Some(Key::Enter));
        assert_eq!(from_vk(0x41, PLAIN), None, "letters come as characters");
        assert_eq!(from_vk(VK_ESCAPE, PLAIN), None);
        assert_eq!(from_char('a'), Some(Key::Char('a')));
        assert_eq!(from_char('!'), Some(Key::Char('!')));
        assert_eq!(from_char('1'), None, "the digit came as a key");
        assert_eq!(from_char(' '), None);
        assert_eq!(from_char('\r'), None);
    }

    #[test]
    fn enter_with_ctrl_is_only_answer_in_the_app_and_counts_once() {
        assert_eq!(from_vk(0x0D, CTRL), Some(Key::InApp));
        let held = KeyState {
            again: true,
            ..CTRL
        };
        assert_eq!(from_vk(0x0D, held), None, "held down");
        let both = KeyState {
            shift: true,
            ..CTRL
        };
        assert_eq!(from_vk(0x0D, both), Some(Key::InApp));
        assert_eq!(from_char('\n'), None, "what Ctrl+Enter types");
    }

    #[test]
    fn answer_in_the_app_works_from_every_stop() {
        let question = |multi| Question {
            text: "Which?".into(),
            multi,
            options: vec![Opt::default(), Opt::default()],
            ..Question::default()
        };
        for questions in [vec![question(false)], vec![question(true), question(false)]] {
            let mut form = Form::new(questions, true);
            form.click_other();
            form.set_other("words");
            for step in 0..form.questions.len() {
                form.step = step;
                let mut stops = form.stops();
                stops.push(Focus::None);
                for stop in stops {
                    let mut tried = form.clone();
                    tried.focus = stop;
                    let done = tried.key(Key::InApp);
                    assert_eq!(done, Done::Reply(crate::core::claude_hold::Reply::PASS));
                    assert_eq!(tried.picks, form.picks, "nothing is picked: {stop:?}");
                    assert_eq!(tried.step, form.step);
                }
            }
            let mut no_link = Form::new(form.questions.clone(), false);
            assert_eq!(no_link.key(Key::InApp), Done::Nothing);
        }
        let wants = crate::plugins::fleet::answer::approval::Wants::default();
        let approval = crate::plugins::fleet::answer::approval::Approval::new("Bash", wants, true);
        for stop in [Focus::None, Focus::Allow, Focus::Deny, Focus::InApp] {
            let mut tried = approval.clone();
            tried.focus = stop;
            let done = tried.key(Key::InApp);
            assert_eq!(done, Done::Reply(crate::core::claude_hold::Reply::PASS));
            assert!(!tried.confirming);
        }
    }
}
