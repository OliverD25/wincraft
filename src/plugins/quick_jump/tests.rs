use super::*;

fn stored(jump: &str, pin: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        (JUMP_ACTION.to_string(), jump.to_string()),
        (PIN_ACTION.to_string(), pin.to_string()),
    ])
}

#[test]
fn the_old_defaults_move_once_and_chosen_keys_stay() {
    let mut hotkeys = stored("Win+Alt+Q", "Win+Alt+Shift+Q");
    let mut settings = serde_json::json!({});
    assert!(move_old_defaults(&mut hotkeys, &mut settings));
    assert_eq!(hotkeys[JUMP_ACTION], "Win+`");
    assert_eq!(hotkeys[PIN_ACTION], "", "the pin shortcut has no keys now");
    assert_eq!(settings[MOVED_NOTE], true);
    // Picked again later, they are choices and stay.
    let mut again = stored("win+alt+q", "Win+Alt+Shift+Q");
    assert!(!move_old_defaults(&mut again, &mut settings));
    assert_eq!(again[JUMP_ACTION], "win+alt+q");
    assert_eq!(again[PIN_ACTION], "Win+Alt+Shift+Q");
}

#[test]
fn keys_the_user_chose_are_never_moved() {
    let mut custom = stored("Win+Alt+F12", "Win+Alt+P, 1");
    assert!(!move_old_defaults(&mut custom, &mut serde_json::json!({})));
    assert_eq!(custom[JUMP_ACTION], "Win+Alt+F12");
    assert_eq!(custom[PIN_ACTION], "Win+Alt+P, 1");
    let mut none = stored("", "");
    assert!(!move_old_defaults(&mut none, &mut serde_json::json!({})));
    assert_eq!(none[JUMP_ACTION], "");
    // Only the jump key was the old default.
    let mut one = stored("Win+Alt+Q", "Win+Alt+F11");
    assert!(move_old_defaults(&mut one, &mut serde_json::json!({})));
    assert_eq!(one[JUMP_ACTION], "Win+`");
    assert_eq!(one[PIN_ACTION], "Win+Alt+F11");
}

#[test]
fn the_jump_starts_on_win_backtick_and_the_pin_on_win_alt_backtick() {
    let actions = QuickJump::new().hotkey_actions();
    assert_eq!(crate::core::hotkeys::format(actions[0].default), JUMP_KEYS);
    assert_eq!(crate::core::hotkeys::format(actions[1].default), PIN_KEYS);
    assert_eq!(actions[1].name, PIN_ACTION);
}

#[test]
fn the_pin_default_fills_only_keys_that_were_never_set() {
    // Before 0.24.0 the host stored the empty default.
    let mut hotkeys = stored("Win+`", "");
    let mut settings = serde_json::json!({});
    assert!(give_pin_default(&mut hotkeys, &mut settings));
    assert_eq!(hotkeys[PIN_ACTION], PIN_KEYS);
    assert_eq!(settings[PIN_NOTE], true);
    // Cleared by the user later, it stays cleared.
    let mut cleared = stored("Win+`", "");
    assert!(!give_pin_default(&mut cleared, &mut settings));
    assert_eq!(cleared[PIN_ACTION], "");
    // Keys the user chose stay.
    let mut chosen = stored("Win+`", "Win+Alt+F11");
    assert!(!give_pin_default(&mut chosen, &mut serde_json::json!({})));
    assert_eq!(chosen[PIN_ACTION], "Win+Alt+F11");
}

#[test]
fn an_install_from_before_0_20_74_ends_with_the_new_pin_default() {
    let plugin = QuickJump::new();
    let mut hotkeys = stored("Win+Alt+Q", "Win+Alt+Shift+Q");
    let mut settings = serde_json::json!({});
    plugin.migrate_hotkeys(&mut hotkeys, &mut settings);
    assert_eq!(hotkeys[JUMP_ACTION], JUMP_KEYS);
    assert_eq!(hotkeys[PIN_ACTION], PIN_KEYS);
    // A new install: the host wrote the default first, and it stays.
    let mut fresh = stored("Win+`", PIN_KEYS);
    plugin.migrate_hotkeys(&mut fresh, &mut serde_json::json!({}));
    assert_eq!(fresh[PIN_ACTION], PIN_KEYS);
}
