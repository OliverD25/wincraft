//! The words of `wincraft pins put <pin> <place>` and `pins remove
//! <place>`. The door works out what the pin names (`host::agent::pins`);
//! here only the place is checked, so a typo is a usage error at once.

use crate::core::quick_pins;

use super::{usage, Usage};

/// The door's target and, for `put`, its place: (target, place).
pub(super) fn words(verb: &str, rest: &[String]) -> Result<(String, Option<String>), Usage> {
    let mut rest = rest.to_vec();
    let place = rest.pop().unwrap_or_default();
    if quick_pins::slot_of_key(&place).is_none() {
        let example = if verb == "put" {
            "wincraft pins put local_abc C"
        } else {
            "wincraft pins remove C"
        };
        return Err(usage(
            &format!("\"{place}\" is not a place: 1 to 9, 0, or a letter A to Z"),
            &format!("for example: {example}"),
        ));
    }
    if verb != "put" {
        return Ok((place, None));
    }
    let pin = rest.join(" ");
    if pin.trim().is_empty() {
        return Err(usage(
            "the pin is missing: a place, a chat id or a window handle",
            "for example: wincraft pins put 3 C",
        ));
    }
    Ok((pin, Some(place)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn put_takes_the_pin_then_the_place_and_remove_takes_the_place() {
        assert_eq!(
            words("put", &typed("local_abc c")).unwrap(),
            ("local_abc".to_string(), Some("c".to_string()))
        );
        assert_eq!(
            words("remove", &typed("0")).unwrap(),
            ("0".to_string(), None)
        );
        assert!(words("put", &typed("local_abc 11")).is_err());
        assert!(words("put", &typed("C")).is_err(), "the pin is missing");
        assert!(words("remove", &[]).is_err());
    }
}
