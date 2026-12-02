#![forbid(unsafe_code)]

//! Compatibility facade over the componentized WinUI control crates.
//!
//! Existing consumers can continue to use the original `winui_controls::basic_input`,
//! `winui_controls::text`, and control-group module paths while the implementations live in
//! focused crates.

pub use winui_controls_core::{
    ChromeStyle, ControlState, IconSource, Orientation, OverlayLayer, Severity, TitleBar,
    WinUiFluentIcon, WindowShell, accent_button, apply_control_state, apply_elevation_border,
    apply_elevation_shadow, apply_focus_visual, chrome, control_state_fill, divider_h, divider_v,
    focus_visual_wrapper, icon_glyph, modal_host, modal_scrim, primary_button, primitives,
    selection_pill_horizontal, selection_pill_vertical, selection_pill_vertical_with_radius,
    subtle_badge, surface_card, surface_flyout, surface_layer, title_bar, window_backdrop,
    window_shell, winui_root, winui_text,
};
pub use winui_controls_rest::{
    collections, datetime, dialogs, layout, media, menus, navigation, status,
};
pub use winui_controls_text as text;

pub mod basic_input {
    //! WinUI 3 Basic Input controls, re-exported from their component crates.

    pub use winui_controls_buttons::{
        Button, ButtonVariant, DropDownButton, HyperlinkButton, RepeatButton, SplitButton,
        ToggleButton, ToggleSplitButton,
    };
    pub use winui_controls_combo::{ComboBox, ComboBoxItem};
    pub use winui_controls_rest::{ColorPicker, ColorPickerState};
    pub use winui_controls_selection::{
        CheckBox, CheckState, RadioButton, RadioButtons, ToggleSwitch,
    };
    pub use winui_controls_sliders::{RatingControl, Slider, TickPlacement};
}
