#![forbid(unsafe_code)]

//! Authoritative Windows 11 24H2 / Windows App SDK 1.8 WinUI 3 design tokens for Rune.
//!
//! The crate exposes the complete semantic color palette, dynamic accent ramp,
//! type ramp, geometry, elevation, backdrop materials, and motion timings. Color
//! constants sourced from WinUI are decoded from XAML `#AARRGGBB`; the small
//! legacy `hex` compatibility module remains Rune `#RRGGBBAA` as it was in Wave 1.

pub mod accent;
pub mod color;
pub mod compat;
pub mod elevation;
pub mod material;
pub mod metrics;
pub mod motion;
pub mod radii;
pub mod spacing;
pub mod theme;
pub mod typography;

pub use accent::{AccentPalette, AccentTextColors};
pub use color::{
    accessible_black_or_white, argb, argb8, channels8, contrast_ratio, opacity, relative_luminance,
    rgb8, source_over, srgb8, to_argb_hex, try_argb,
};
pub use compat::{ThemeTokens, accent, color, hex, type_sizes};
pub use elevation::{
    ElevationBorder, ElevationLevel, ElevationShadow, WinUiElevation,
    accent_control_elevation_border, circle_elevation_border, control_elevation_border,
    text_control_elevation_border, text_control_elevation_border_focused,
};
pub use material::{BackdropMaterial, BackdropSpec};
pub use metrics::{EdgeInsets, WinUiMetrics};
pub use motion::WinUiMotion;
pub use radii::WinUiRadii;
pub use spacing::WinUiSpacing;
pub use theme::{HighContrastColors, HighContrastScheme, ThemeMode, WinUiColors, WinUiTheme};
pub use typography::{FontPreference, WinUiType};

#[cfg(test)]
mod tests;
