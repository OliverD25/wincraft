//! The shortcuts PowerToys uses right now. PowerToys reads many of its keys
//! through a keyboard hook, so Windows hands the same combination to WinCraft
//! and the probe says "free" while the key never reaches WinCraft. Only
//! PowerToys' own settings files tell. They are read, never written
//! (Principle 1).
//!
//! `%LOCALAPPDATA%\Microsoft\PowerToys\settings.json` says which modules are
//! on. Each module keeps its keys in `<Module>\settings.json`: an object with
//! the flags `win`, `ctrl`, `alt`, `shift` and a virtual-key `code` (0 means
//! no key). A key counts only while its module is on and PowerToys runs.

use std::path::Path;

use serde_json::{Map, Value};

use crate::core::traits::Hotkey;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
};

const MAIN_EXE: &str = "powertoys.exe";

/// One active PowerToys shortcut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerToysKey {
    pub hotkey: Hotkey,
    /// "PowerToys Advanced Paste".
    pub holder: String,
    /// What the setting is called, in words: "Advanced paste ui hotkey".
    pub meaning: String,
    /// Where the user changes it: "PowerToys Settings \u{2192} Advanced Paste".
    pub change: String,
}

/// Every active PowerToys shortcut under `base` (the `PowerToys` folder in
/// the user's local app data). Missing folders, files or bad JSON give
/// nothing. `running` holds lowercase program file names.
pub fn collect(base: &Path, running: &[String]) -> Vec<PowerToysKey> {
    if !running.iter().any(|name| name == MAIN_EXE) {
        return Vec::new();
    }
    let Some(Value::Object(root)) = read_json(&base.join("settings.json")) else {
        return Vec::new();
    };
    let enabled = root.get("enabled").and_then(Value::as_object);
    let Ok(folders) = std::fs::read_dir(base) else {
        return Vec::new();
    };
    let mut folders: Vec<_> = folders.flatten().collect();
    folders.sort_by_key(|entry| entry.file_name());
    let mut keys = Vec::new();
    for folder in folders {
        let module = folder.file_name().to_string_lossy().to_string();
        let Some(settings) = read_json(&folder.path().join("settings.json")) else {
            continue;
        };
        if module_enabled(enabled, &module, running) {
            keys.extend(module_keys(&module, &settings));
        }
    }
    keys
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// The folder name is tried as the `enabled` key, with and without spaces.
/// When no key matches (some modules are named differently there), the
/// module counts as on only while one of its own programs,
/// `PowerToys.<Module>*.exe`, runs.
fn module_enabled(enabled: Option<&Map<String, Value>>, module: &str, running: &[String]) -> bool {
    let squeezed = module.replace(' ', "");
    let flag = enabled.and_then(|map| {
        map.iter()
            .find(|(name, _)| {
                name.eq_ignore_ascii_case(module) || name.eq_ignore_ascii_case(&squeezed)
            })
            .map(|(_, value)| value.as_bool() == Some(true))
    });
    flag.unwrap_or_else(|| {
        let prefix = format!("powertoys.{}", squeezed.to_lowercase());
        running
            .iter()
            .any(|name| name.starts_with(&prefix) && name.ends_with(".exe"))
    })
}

fn module_keys(module: &str, settings: &Value) -> Vec<PowerToysKey> {
    let area = match module.strip_prefix("PowerToys") {
        Some(rest) if !rest.trim().is_empty() => words(rest.trim()),
        _ => words(module),
    };
    let holder = format!("PowerToys {area}");
    let mut found = Vec::new();
    if let Some(properties) = settings.get("properties") {
        walk(properties, "", &mut found);
    }
    found
        .into_iter()
        .map(|(setting, hotkey)| PowerToysKey {
            hotkey,
            holder: holder.clone(),
            meaning: sentence(&setting),
            change: format!("PowerToys Settings \u{2192} {area}"),
        })
        .collect()
}

/// Looks through nested objects and arrays for shortcut objects. A key
/// called "Default..." is the factory value, not the active binding. A
/// `value` wrapper takes the name of the setting around it.
fn walk(value: &Value, name: &str, out: &mut Vec<(String, Hotkey)>) {
    match value {
        Value::Object(map) => {
            if let Some(hotkey) = shortcut(map) {
                if !name.to_lowercase().starts_with("default") {
                    out.push((name.to_string(), hotkey));
                }
                return;
            }
            for (key, inner) in map {
                let inner_name = if key == "value" { name } else { key };
                if !inner_name.to_lowercase().starts_with("default") {
                    walk(inner, inner_name, out);
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, name, out)),
        _ => {}
    }
}

fn shortcut(map: &Map<String, Value>) -> Option<Hotkey> {
    let code = map.get("code")?.as_u64().filter(|code| *code != 0)?;
    let flags = [
        ("win", MOD_WIN),
        ("ctrl", MOD_CONTROL),
        ("alt", MOD_ALT),
        ("shift", MOD_SHIFT),
    ];
    if !flags
        .iter()
        .any(|(key, _)| map.get(*key).is_some_and(Value::is_boolean))
    {
        return None;
    }
    let modifiers = flags
        .iter()
        .filter(|(key, _)| map.get(*key).and_then(Value::as_bool) == Some(true))
        .fold(MOD_NOREPEAT, |all, (_, bit)| all | bit);
    Some(Hotkey {
        modifiers,
        vk: u32::try_from(code).ok()?,
    })
}

/// "AdvancedPaste" becomes "Advanced Paste".
fn words(folder: &str) -> String {
    let mut out = String::new();
    let mut last: Option<char> = None;
    for ch in folder.chars() {
        if ch.is_uppercase() && last.is_some_and(char::is_lowercase) {
            out.push(' ');
        }
        out.push(ch);
        last = Some(ch);
    }
    out
}

/// "advanced-paste-ui-hotkey" becomes "Advanced paste ui hotkey".
fn sentence(setting: &str) -> String {
    let text = setting.replace(['-', '_'], " ");
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::hotkeys;

    fn key(text: &str) -> Hotkey {
        hotkeys::parse(text).expect(text)
    }

    fn json(text: &str) -> Value {
        serde_json::from_str(text).expect(text)
    }

    fn running(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| name.to_lowercase()).collect()
    }

    fn keys_of(module: &str, text: &str) -> Vec<PowerToysKey> {
        module_keys(module, &json(text))
    }

    #[test]
    fn a_shortcut_object_becomes_a_hotkey_with_a_name() {
        let found = keys_of(
            "AdvancedPaste",
            r#"{"properties":{"advanced-paste-ui-hotkey":
                {"win":true,"ctrl":false,"alt":true,"shift":false,"code":86}}}"#,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].hotkey, key("Win+Alt+V"));
        assert_eq!(found[0].holder, "PowerToys Advanced Paste");
        assert_eq!(found[0].meaning, "Advanced paste ui hotkey");
        assert_eq!(
            found[0].change,
            "PowerToys Settings \u{2192} Advanced Paste"
        );
    }

    #[test]
    fn code_zero_means_no_key() {
        let found = keys_of(
            "AdvancedPaste",
            r#"{"properties":{"paste-as-plain-text-hotkey":
                {"win":true,"ctrl":false,"alt":true,"shift":false,"code":0}}}"#,
        );
        assert!(found.is_empty());
    }

    #[test]
    fn default_keys_are_not_the_active_binding() {
        let found = keys_of(
            "CursorWrap",
            r#"{"properties":{
                "DefaultActivationShortcut":{"win":true,"alt":true,"code":85},
                "activation_shortcut":{"win":true,"alt":true,"code":85}}}"#,
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].meaning, "Activation shortcut");
    }

    #[test]
    fn nested_objects_arrays_and_value_wrappers_are_searched() {
        let found = keys_of(
            "PowerToys Run",
            r#"{"properties":{
                "open_powerlauncher":{"value":{"win":false,"ctrl":false,"alt":true,"shift":false,"code":32}},
                "plugins":[{"hotkeys":[{"ctrl":true,"shift":true,"code":81}]}],
                "other":{"deeper":{"toggle":{"win":true,"code":65}}},
                "not_a_key":{"code":5},
                "text":"win"}}"#,
        );
        assert_eq!(found.len(), 3);
        for text in ["Alt+Space", "Ctrl+Shift+Q", "Win+A"] {
            assert!(
                found.iter().any(|found| found.hotkey == key(text)),
                "{text}"
            );
        }
        let launcher = found.iter().find(|found| found.hotkey == key("Alt+Space"));
        let launcher = launcher.expect("Alt+Space");
        assert_eq!(launcher.meaning, "Open powerlauncher");
        assert_eq!(launcher.holder, "PowerToys Run");
        assert_eq!(launcher.change, "PowerToys Settings \u{2192} Run");
    }

    #[test]
    fn extra_modifiers_make_a_different_key() {
        let found = keys_of(
            "AdvancedPaste",
            r#"{"properties":{"hk":{"win":true,"ctrl":true,"alt":true,"code":86}}}"#,
        );
        assert_eq!(found[0].hotkey, key("Ctrl+Win+Alt+V"));
        assert_ne!(found[0].hotkey, key("Win+Alt+V"));
    }

    #[test]
    fn a_module_counts_only_while_it_is_on() {
        let on = json(r#"{"AdvancedPaste":true,"CursorWrap":false,"PowerToys Run":true}"#);
        let map = on.as_object();
        let none = running(&["PowerToys.exe"]);
        assert!(module_enabled(map, "AdvancedPaste", &none));
        assert!(!module_enabled(map, "CursorWrap", &none));
        assert!(module_enabled(map, "PowerToys Run", &none));
        assert!(module_enabled(map, "advancedpaste", &none));
    }

    #[test]
    fn a_module_with_no_enabled_key_counts_only_while_its_program_runs() {
        let map = json(r#"{"Other":true}"#);
        let map = map.as_object();
        assert!(!module_enabled(map, "Peek", &running(&["PowerToys.exe"])));
        assert!(module_enabled(
            map,
            "Peek",
            &running(&["PowerToys.exe", "PowerToys.Peek.UI.exe"])
        ));
        assert!(!module_enabled(None, "Peek", &running(&["PowerToys.exe"])));
    }

    #[test]
    fn words_split_camel_case_and_keep_spaces() {
        assert_eq!(words("AdvancedPaste"), "Advanced Paste");
        assert_eq!(words("MouseWithoutBorders"), "Mouse Without Borders");
        assert_eq!(words("Keyboard Manager"), "Keyboard Manager");
        assert_eq!(sentence("a_b-c"), "A b c");
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("wincraft-powertoys-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, relative: &str, text: &str) {
        let path = dir.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn collect_reads_the_files_and_needs_powertoys_to_run() {
        let dir = scratch("collect");
        write(
            &dir,
            "settings.json",
            r#"{"enabled":{"AdvancedPaste":true,"CursorWrap":false}}"#,
        );
        write(
            &dir,
            "AdvancedPaste/settings.json",
            r#"{"properties":{"hk":{"win":true,"alt":true,"code":86}}}"#,
        );
        write(
            &dir,
            "CursorWrap/settings.json",
            r#"{"properties":{"hk":{"win":true,"alt":true,"code":85}}}"#,
        );
        write(&dir, "Broken/settings.json", "{ not json");

        let found = collect(&dir, &running(&["PowerToys.exe"]));
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].hotkey, key("Win+Alt+V"));
        assert!(collect(&dir, &running(&["explorer.exe"])).is_empty());
        assert!(collect(&dir.join("missing"), &running(&["PowerToys.exe"])).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
