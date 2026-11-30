#![forbid(unsafe_code)]

pub use rune;
pub use winui_controls as controls;
pub use winui_icons as icons;
pub use winui_tokens as tokens;

pub mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

/// Ergonomic one-import surface for WinUI-flavored Rune applications.
///
/// The prelude intentionally re-exports the small set of names application authors reach for
/// most often: theme and typography tokens, the vector icon catalog, window chrome primitives,
/// shared control enums, and the ten control-category namespaces. Rune itself remains available
/// through `winui_rune::rune` so apps can choose explicitness where names such as `text` would
/// otherwise collide with Rune's text element constructor.
pub mod prelude {
    pub use winui_controls::{
        ChromeStyle, ControlState, IconSource, Orientation, OverlayLayer, Severity, TitleBar,
        WindowShell, basic_input, collections, datetime, dialogs, layout, media, menus, navigation,
        status, text, title_bar, window_backdrop, window_shell, winui_root,
    };
    pub use winui_icons::{FluentIcon, badge_icon, path_icon};
    pub use winui_tokens::{
        AccentPalette, BackdropMaterial, ElevationLevel, FontPreference, HighContrastScheme,
        ThemeMode, WinUiMetrics, WinUiMotion, WinUiRadii, WinUiTheme, WinUiType,
    };
}
