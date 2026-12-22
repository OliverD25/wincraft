//! The apps built from this code, one value each. The facts Windows reads
//! from the exe file itself (icon, version, publisher) are in build.rs.

use crate::core::app::App;

pub static WINCRAFT: App = App {
    name: "WinCraft",
    list_name: "WinCraft Chats",
    id: "wincraft",
    version: env!("CARGO_PKG_VERSION"),
    build_date: env!("WINCRAFT_BUILD_DATE"),
    exe: "wincraft.exe",
    class_prefix: "WinCraft",
    data_folder: "WinCraft",
    install_folder: "WinCraft",
    env_prefix: "WINCRAFT",
    update_repo: "OliverD25/wincraft",
    pre_releases: false,
    about: "WinCraft is a small Windows 11 tray app built from plugins: hotkeys, a command palette and window tools. \
These commands read and change the running WinCraft; they answer in JSON with exit code 0 done, 1 failed, 2 refused.",
    shortcut_note: "Tray utilities, command palette and window layouts",
    site: "https://github.com/OliverD25/wincraft",
    help: "https://github.com/OliverD25/wincraft/issues",
    window_icon: include_bytes!("../assets/wincraft-64.rgba"),
    icon_file: include_bytes!("../assets/wincraft.ico"),
    has_palette: true,
    has_store: true,
    plugins: None,
};

pub static FLEET: App = App {
    name: "Fleet",
    list_name: "Fleet",
    id: "fleet",
    version: env!("FLEET_VERSION"),
    build_date: env!("WINCRAFT_BUILD_DATE"),
    exe: "fleet.exe",
    class_prefix: "Fleet",
    data_folder: "Fleet",
    install_folder: "Fleet",
    env_prefix: "FLEET",
    update_repo: "OliverD25/fleet",
    pre_releases: before_1_0(env!("FLEET_VERSION")),
    about: "Fleet is a small Windows 11 app that shows all your coding agents, wherever they run, and which one needs you now. \
These commands read and change the running Fleet; they answer in JSON with exit code 0 done, 1 failed, 2 refused.",
    shortcut_note: "Shows all your coding agents and which one needs you now",
    site: "https://fleet.intellekt.dev/",
    help: "https://github.com/OliverD25/fleet/issues",
    window_icon: include_bytes!("../assets/fleet-64.rgba"),
    icon_file: include_bytes!("../assets/fleet.ico"),
    has_palette: false,
    has_store: false,
    plugins: Some(&["fleet"]),
};

/// Every app, for what has to know the other one (`core::other_app`).
pub static ALL: [&App; 2] = [&WINCRAFT, &FLEET];

/// Fleet's releases are pre-releases until 1.0.0 (tools/release-fleet.ps1
/// marks them), so a build from before it looks for them and a later one
/// does not. WinCraft's are never marked, though it is below 1.0.0 too.
const fn before_1_0(version: &str) -> bool {
    let text = version.as_bytes();
    text.len() > 1 && text[0] == b'0' && text[1] == b'.'
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One name in common, and an update, a second start or a `--quit` of
    /// one app would reach the other.
    #[test]
    fn the_two_apps_share_no_name() {
        let names = |app: &'static App| {
            [
                app.name,
                app.id,
                app.exe,
                app.class_prefix,
                app.data_folder,
                app.install_folder,
                app.env_prefix,
                app.update_repo,
                app.site,
                app.help,
            ]
        };
        for (fleet, wincraft) in names(&FLEET).iter().zip(names(&WINCRAFT)) {
            assert_ne!(*fleet, wincraft);
        }
    }

    #[test]
    fn fleet_looks_for_pre_releases_until_1_0_and_wincraft_never() {
        assert!(before_1_0("0.1.0") && before_1_0("0.99.12"));
        assert!(!before_1_0("1.0.0") && !before_1_0("10.2.0"));
        assert_eq!(FLEET.pre_releases, FLEET.version.starts_with("0."));
        assert!(!WINCRAFT.pre_releases);
    }

    #[test]
    fn the_facts_in_the_exe_file_are_those_of_the_app() {
        let script = include_str!("../build.rs");
        for app in [&WINCRAFT, &FLEET] {
            assert_eq!(app.exe, format!("{}.exe", app.id));
            for fact in [
                format!("    name: \"{}\",", app.name),
                format!("    id: \"{}\",", app.id),
            ] {
                assert!(script.contains(&fact), "{fact} is not in build.rs");
            }
            assert_eq!(app.window_icon.len(), 64 * 64 * 4, "{}", app.name);
            assert!(crate::store::github::is_newer("v999.0.0", app.version));
        }
    }
}
