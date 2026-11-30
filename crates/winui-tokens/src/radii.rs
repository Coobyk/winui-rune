//! WinUI corner-radius tokens.

// Backwards-compatible Wave 1 constants.
pub const CONTROL: f32 = 4.0;
pub const CARD: f32 = 8.0;
pub const WINDOW: f32 = 12.0;

/// Semantic corner radii. `combo_item` is exactly 3 px in Windows App SDK 1.8.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiRadii {
    pub control: f32,
    pub overlay: f32,
    pub combo_item: f32,
    pub card: f32,
    pub pill: f32,
    pub none: f32,
    pub combo_item_pill: f32,
    pub combo_dropdown_button: f32,
    pub combo_highlight_border: f32,
    pub list_item: f32,
    pub list_selection_indicator: f32,
    pub navigation_content_grid_top_left: f32,
    pub navigation_selection_indicator: f32,
    pub slider_track: f32,
    pub slider_thumb: f32,
    pub progress_fill: f32,
    pub progress_track: f32,
    pub scroll_bar: f32,
    pub color_picker_slider: f32,
    pub info_bar_action_button: f32,
}

impl Default for WinUiRadii {
    fn default() -> Self {
        Self {
            control: 4.0,
            overlay: 8.0,
            combo_item: 3.0,
            card: 8.0,
            pill: 999.0,
            none: 0.0,
            combo_item_pill: 1.5,
            combo_dropdown_button: 4.0,
            combo_highlight_border: 7.0,
            list_item: 4.0,
            list_selection_indicator: 1.5,
            navigation_content_grid_top_left: 8.0,
            navigation_selection_indicator: 2.0,
            slider_track: 2.0,
            slider_thumb: 10.0,
            progress_fill: 1.5,
            progress_track: 0.5,
            scroll_bar: 3.0,
            color_picker_slider: 6.0,
            info_bar_action_button: 2.0,
        }
    }
}
