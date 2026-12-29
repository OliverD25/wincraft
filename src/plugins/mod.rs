pub mod bitwarden;
pub mod fleet;
pub mod language_indicator;
pub mod layout_keeper;
pub mod quick_actions;
pub mod quick_jump;
pub mod screen_dimmer;
pub mod shortcut_detector;
pub mod window_deck;
pub mod window_namer;

use crate::core::traits::WinCraftPlugin;
use crate::parts::parts;

/// Every plugin of WinCraft is listed here. Adding one is a single line.
pub fn wincraft() -> Vec<Box<dyn WinCraftPlugin>> {
    vec![
        Box::new(screen_dimmer::ScreenDimmer::new()),
        Box::new(shortcut_detector::ShortcutManager::new()),
        Box::new(layout_keeper::LayoutKeeper::new()),
        Box::new(window_deck::WindowDeck::new()),
        Box::new(language_indicator::LanguageIndicator::new()),
        Box::new(window_namer::WindowNamer::new()),
        Box::new(quick_jump::QuickJump::new()),
        Box::new(quick_actions::QuickActions::new()),
        Box::new(fleet::Fleet::new()),
        Box::new(bitwarden::Bitwarden::new()),
    ]
}

/// The one plugin of the Fleet app. It has a list of its own, so nothing of
/// the others is in fleet.exe.
pub fn fleet_alone() -> Vec<Box<dyn WinCraftPlugin>> {
    vec![Box::new(fleet::Fleet::new())]
}

/// The plugins of the app this exe is.
pub fn load_active_plugins() -> Vec<Box<dyn WinCraftPlugin>> {
    (parts().plugins)()
}

#[cfg(test)]
mod tests;
