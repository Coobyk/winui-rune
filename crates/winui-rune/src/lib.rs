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
