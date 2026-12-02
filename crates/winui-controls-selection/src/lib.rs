#![forbid(unsafe_code)]

//! WinUI 3 selection controls.

mod selection;
mod toggle_switch;

pub use selection::{CheckBox, CheckState, RadioButton, RadioButtons};
pub use toggle_switch::ToggleSwitch;

#[cfg(test)]
mod tests;
