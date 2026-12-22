//! The card a question or an approval waits on: what the user picked so
//! far, what a click or a key does, when it goes to the agent's own app and
//! how it ended. The app draws it and hears the mouse and the keyboard.

pub mod approval;
pub mod form;
pub mod held;
mod risky;
