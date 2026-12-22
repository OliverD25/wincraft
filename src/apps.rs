//! The apps built from this code, one value each. The facts Windows reads
//! from the exe file itself (icon, version, publisher) are in build.rs.

use crate::core::app::App;

pub static WINCRAFT: App = App {
    name: "WinCraft",
    id: "wincraft",
    version: env!("CARGO_PKG_VERSION"),
    build_date: env!("WINCRAFT_BUILD_DATE"),
    exe: "wincraft.exe",
    class_prefix: "WinCraft",
    data_folder: "WinCraft",
    install_folder: "WinCraft",
    env_prefix: "WINCRAFT",
    update_repo: "OliverD25/wincraft",
    about: "WinCraft is a small Windows 11 tray app built from plugins: hotkeys, a command palette and window tools. \
These commands read and change the running WinCraft; they answer in JSON with exit code 0 done, 1 failed, 2 refused.",
    site: "https://github.com/OliverD25/wincraft",
    help: "https://github.com/OliverD25/wincraft/issues",
    window_icon: include_bytes!("../assets/wincraft-64.rgba"),
    has_palette: true,
    has_store: true,
    plugins: None,
};
