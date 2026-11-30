//! WinUI 3 Basic Input controls (Button family, CheckBox, RadioButton, ToggleSwitch, Slider, ComboBox, RatingControl, ColorPicker).
//!
//! Every control is a small owned builder. Construct it with a stable key, configure it with
//! chainable methods, then call `build(&theme)` (or `build(&theme, &mut overlays)` for
//! [`ComboBox`]). Values are controlled by the application state and changes are reported through
//! callbacks, matching Rune's immediate-mode architecture.

mod button;
mod color_picker;
mod combo_box;
mod rating;
mod selection;
mod shared;
mod slider;
mod toggle_switch;

pub use button::{
    Button, ButtonVariant, DropDownButton, HyperlinkButton, RepeatButton, SplitButton,
    ToggleButton, ToggleSplitButton,
};
pub use color_picker::ColorPicker;
pub use color_picker::ColorPickerState;
pub use combo_box::{ComboBox, ComboBoxItem};
pub use rating::RatingControl;
pub use selection::{CheckBox, CheckState, RadioButton, RadioButtons};
pub use slider::{Slider, TickPlacement};
pub use toggle_switch::ToggleSwitch;

#[cfg(test)]
mod tests;
