#![forbid(unsafe_code)]

use rune::{Color, color};

pub mod hex {
    pub const ACCENT: &str = "#4cc2ff";
    pub const ACCENT_TEXT: &str = "#000000";
    pub const CARD_STROKE: &str = "#ffffff1f";
    pub const CONTROL_STROKE: &str = "#ffffff33";
    pub const SUBTLE_FILL: &str = "#ffffff0f";
}

pub mod spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const XL: f32 = 24.0;
    pub const XXL: f32 = 32.0;
}

pub mod radii {
    pub const CONTROL: f32 = 4.0;
    pub const CARD: f32 = 8.0;
    pub const WINDOW: f32 = 12.0;
}

pub mod typography {
    pub const CAPTION: f32 = 12.0;
    pub const BODY: f32 = 14.0;
    pub const SUBTITLE: f32 = 20.0;
    pub const TITLE: f32 = 28.0;
}

pub fn color(hex: &str) -> Color {
    color::hex(hex).unwrap_or(Color::TRANSPARENT)
}

pub fn accent() -> Color {
    color(hex::ACCENT)
}
