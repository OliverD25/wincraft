pub mod bitwarden;
pub mod claude_deck;
pub mod language_indicator;
pub mod layout_keeper;
pub mod quick_actions;
pub mod quick_jump;
pub mod screen_dimmer;
pub mod shortcut_detector;
pub mod window_deck;
pub mod window_namer;

use crate::core::app::app;
use crate::core::traits::WinCraftPlugin;

/// Every plugin in the program is listed here. Adding one is a single line.
/// The app takes the ones it has (`App::plugins`).
pub fn load_active_plugins() -> Vec<Box<dyn WinCraftPlugin>> {
    let mut plugins: Vec<Box<dyn WinCraftPlugin>> = vec![
        Box::new(screen_dimmer::ScreenDimmer::new()),
        Box::new(shortcut_detector::ShortcutManager::new()),
        Box::new(layout_keeper::LayoutKeeper::new()),
        Box::new(window_deck::WindowDeck::new()),
        Box::new(language_indicator::LanguageIndicator::new()),
        Box::new(window_namer::WindowNamer::new()),
        Box::new(quick_jump::QuickJump::new()),
        Box::new(quick_actions::QuickActions::new()),
        Box::new(claude_deck::ClaudeDeck::new()),
        Box::new(bitwarden::Bitwarden::new()),
    ];
    plugins.retain(|plugin| app().has_plugin(plugin.metadata().id));
    plugins
}

#[cfg(test)]
mod tests;
