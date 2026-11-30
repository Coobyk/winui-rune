//! Cross-platform simulations of WinUI backdrop materials.

use rune::Color;

use crate::color::rgb8;
use crate::theme::{ThemeMode, WinUiColors};

/// WinUI system backdrop families.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BackdropMaterial {
    Mica,
    MicaAlt,
    Acrylic,
    AcrylicThin,
    Solid,
}

/// Everything needed to approximate a system material consistently across platforms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropSpec {
    pub material: BackdropMaterial,
    pub tint_color: Color,
    pub tint_opacity: f32,
    pub luminosity_opacity: f32,
    pub fallback_color: Color,
    /// Gaussian sigma for Rune's `.backdrop_blur(sigma)` simulation. Mica and
    /// Solid are opaque materials and use zero in-window blur.
    pub blur_sigma: f32,
    /// The semantic layer color normally painted on this material.
    pub layer_fill: Color,
}

impl BackdropMaterial {
    pub fn spec(self, mode: ThemeMode, colors: &WinUiColors) -> BackdropSpec {
        if mode.is_high_contrast() {
            return BackdropSpec {
                material: self,
                tint_color: colors.solid_bg_base,
                tint_opacity: 1.0,
                luminosity_opacity: 1.0,
                fallback_color: colors.solid_bg_base,
                blur_sigma: 0.0,
                layer_fill: colors.solid_bg_base,
            };
        }

        let dark = mode.is_dark();
        match self {
            BackdropMaterial::Mica => BackdropSpec {
                material: self,
                tint_color: if dark {
                    rgb8(0x20, 0x20, 0x20)
                } else {
                    rgb8(0xF3, 0xF3, 0xF3)
                },
                tint_opacity: if dark { 0.8 } else { 0.5 },
                luminosity_opacity: 1.0,
                fallback_color: if dark {
                    rgb8(0x20, 0x20, 0x20)
                } else {
                    rgb8(0xF3, 0xF3, 0xF3)
                },
                blur_sigma: 0.0,
                layer_fill: colors.layer_fill_default,
            },
            BackdropMaterial::MicaAlt => BackdropSpec {
                material: self,
                tint_color: if dark {
                    rgb8(0x0A, 0x0A, 0x0A)
                } else {
                    rgb8(0xDA, 0xDA, 0xDA)
                },
                // Windows' BaseAlt dark recipe leaves tint opacity at zero so more
                // wallpaper luminosity contributes; light keeps the 0.5 Mica tint.
                tint_opacity: if dark { 0.0 } else { 0.5 },
                luminosity_opacity: 1.0,
                fallback_color: if dark {
                    rgb8(0x20, 0x20, 0x20)
                } else {
                    rgb8(0xE8, 0xE8, 0xE8)
                },
                blur_sigma: 0.0,
                layer_fill: colors.layer_on_mica_base_alt_default,
            },
            BackdropMaterial::Acrylic => BackdropSpec {
                material: self,
                tint_color: if dark {
                    rgb8(0x20, 0x20, 0x20)
                } else {
                    rgb8(0xF3, 0xF3, 0xF3)
                },
                tint_opacity: if dark { 0.5 } else { 0.0 },
                luminosity_opacity: 1.0,
                fallback_color: if dark {
                    rgb8(0x1C, 0x1C, 0x1C)
                } else {
                    rgb8(0xEE, 0xEE, 0xEE)
                },
                blur_sigma: 30.0,
                layer_fill: colors.layer_on_acrylic_default,
            },
            BackdropMaterial::AcrylicThin => BackdropSpec {
                material: self,
                tint_color: if dark {
                    rgb8(0x2C, 0x2C, 0x2C)
                } else {
                    rgb8(0xFC, 0xFC, 0xFC)
                },
                tint_opacity: if dark { 0.15 } else { 0.0 },
                luminosity_opacity: 1.0,
                fallback_color: if dark {
                    rgb8(0x2C, 0x2C, 0x2C)
                } else {
                    rgb8(0xF9, 0xF9, 0xF9)
                },
                blur_sigma: 18.0,
                layer_fill: colors.layer_on_acrylic_default,
            },
            BackdropMaterial::Solid => BackdropSpec {
                material: self,
                tint_color: colors.solid_bg_base,
                tint_opacity: 1.0,
                luminosity_opacity: 1.0,
                fallback_color: colors.solid_bg_base,
                blur_sigma: 0.0,
                layer_fill: colors.layer_fill_default,
            },
        }
    }

    /// The tint color with `tint_opacity` baked into alpha, suitable for a
    /// translucent fallback fill when real system materials are unavailable.
    pub fn simulated_fill(self, mode: ThemeMode, colors: &WinUiColors) -> Color {
        let spec = self.spec(mode, colors);
        spec.tint_color.alpha(spec.tint_opacity)
    }
}
