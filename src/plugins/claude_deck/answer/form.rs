//! A question card's answers (`deck_engine::card::form`), and the Windows
//! keys the card hears.

pub use deck_engine::card::form::*;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_keys_turn_into_card_keys_once() {
        assert_eq!(from_vk(0x31, false), Some(Key::Digit(1)));
        assert_eq!(from_vk(0x31, true), None, "Shift+1 comes as '!'");
        assert_eq!(from_vk(0x63, false), Some(Key::Digit(3)), "the number pad");
        assert_eq!(from_vk(0x09, true), Some(Key::BackTab));
        assert_eq!(from_vk(0x0D, false), Some(Key::Enter));
        assert_eq!(from_vk(0x41, false), None, "letters come as characters");
        assert_eq!(from_vk(VK_ESCAPE, false), None);
        assert_eq!(from_char('a'), Some(Key::Char('a')));
        assert_eq!(from_char('!'), Some(Key::Char('!')));
        assert_eq!(from_char('1'), None, "the digit came as a key");
        assert_eq!(from_char(' '), None);
        assert_eq!(from_char('\r'), None);
    }
}
