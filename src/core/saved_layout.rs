//! What the agent door asks of a plugin that keeps a window layout. It is
//! more than the Layout page asks (`ui_bridge::LayoutAction`): each change
//! says whether it was made, and gives back what an Undo needs.

use serde_json::Value;

use crate::core::ui_bridge::LayoutRef;

#[derive(Clone, Debug, PartialEq)]
pub enum LayoutEdit {
    /// Save the windows as they are now. `only_ask`: only say whether an
    /// Undo could bring the earlier layout back.
    Save { only_ask: bool },
    /// Drop a closed window from the saved layout.
    Forget(LayoutRef),
    /// Save another desktop for a closed window; nothing moves.
    SetDesktop { entry: LayoutRef, desktop: String },
    /// Undo one of these.
    PutBack(LayoutKept),
}

/// What was there before a change, in the plugin's own words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutKept(pub Value);
