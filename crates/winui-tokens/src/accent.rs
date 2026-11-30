//! Dynamic WinUI accent ramps.
//!
//! Windows does not publish the algorithm behind `SystemAccentColorLight*` and
//! `SystemAccentColorDark*`: applications receive seven OS-computed colors. The
//! measured Windows 11 blue ramp is therefore kept verbatim, and custom accents
//! use an OKLab transform calibrated from that measured ramp.

use rune::Color;

use crate::color::{accessible_black_or_white, argb8, contrast_ratio, rgb8};

/// The seven-color Windows accent ramp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccentPalette {
    pub base: Color,
    pub light1: Color,
    pub light2: Color,
    pub light3: Color,
    pub dark1: Color,
    pub dark2: Color,
    pub dark3: Color,
}

/// Accessible foregrounds computed for an accent-filled control.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AccentTextColors {
    pub primary: Color,
    pub secondary: Color,
    pub disabled: Color,
    pub selected_text: Color,
}

impl AccentPalette {
    /// Measured on Windows 11 24H2 through `UISettings.GetColorValue` with
    /// `SystemAccentColor = #0078D4`. These are not approximations.
    pub const WINDOWS_BLUE: AccentPalette = AccentPalette {
        base: rgb8(0x00, 0x78, 0xD4),
        light1: rgb8(0x00, 0x91, 0xF8),
        light2: rgb8(0x4C, 0xC2, 0xFF),
        light3: rgb8(0x99, 0xEB, 0xFF),
        dark1: rgb8(0x00, 0x67, 0xC0),
        dark2: rgb8(0x00, 0x3E, 0x92),
        dark3: rgb8(0x00, 0x1A, 0x68),
    };

    pub const TEAL: AccentPalette = AccentPalette {
        base: rgb8(0x00, 0x82, 0x72),
        light1: rgb8(0x00, 0xA2, 0x94),
        light2: rgb8(0x33, 0xC7, 0xB7),
        light3: rgb8(0x99, 0xE6, 0xDD),
        dark1: rgb8(0x00, 0x6E, 0x62),
        dark2: rgb8(0x00, 0x4C, 0x44),
        dark3: rgb8(0x00, 0x2B, 0x27),
    };

    pub const PURPLE: AccentPalette = AccentPalette {
        base: rgb8(0x74, 0x4D, 0xA9),
        light1: rgb8(0x8A, 0x5F, 0xC8),
        light2: rgb8(0xA9, 0x88, 0xDB),
        light3: rgb8(0xCD, 0xB8, 0xEC),
        dark1: rgb8(0x5F, 0x3D, 0x8E),
        dark2: rgb8(0x45, 0x2A, 0x68),
        dark3: rgb8(0x2C, 0x18, 0x44),
    };

    pub const ROSE: AccentPalette = AccentPalette {
        base: rgb8(0xE3, 0x00, 0x8C),
        light1: rgb8(0xF6, 0x28, 0xA5),
        light2: rgb8(0xF8, 0x61, 0xBC),
        light3: rgb8(0xFA, 0xA7, 0xD7),
        dark1: rgb8(0xC0, 0x00, 0x78),
        dark2: rgb8(0x8E, 0x00, 0x57),
        dark3: rgb8(0x5C, 0x00, 0x39),
    };

    pub const ORANGE: AccentPalette = AccentPalette {
        base: rgb8(0xCA, 0x50, 0x10),
        light1: rgb8(0xE8, 0x66, 0x1E),
        light2: rgb8(0xF4, 0x8A, 0x4A),
        light3: rgb8(0xF9, 0xBC, 0x93),
        dark1: rgb8(0xAA, 0x41, 0x0B),
        dark2: rgb8(0x7C, 0x2F, 0x07),
        dark3: rgb8(0x4E, 0x1D, 0x04),
    };

    pub const GREEN: AccentPalette = AccentPalette {
        base: rgb8(0x10, 0x7C, 0x10),
        light1: rgb8(0x19, 0x9B, 0x19),
        light2: rgb8(0x43, 0xB6, 0x43),
        light3: rgb8(0x8C, 0xDA, 0x8C),
        dark1: rgb8(0x0B, 0x6A, 0x0B),
        dark2: rgb8(0x05, 0x4B, 0x05),
        dark3: rgb8(0x03, 0x2F, 0x03),
    };

    /// Generate a seven-shade ramp for any custom base accent.
    ///
    /// The transform works in OKLab. Its lightness deltas, chroma scaling, and
    /// hue rotation are calibrated from the measured Windows blue ramp:
    /// lighter steps lose chroma and rotate toward cyan, while darker steps
    /// retain more saturation and rotate slightly toward violet. Out-of-gamut
    /// results are compressed along chroma rather than clipped channel-wise.
    pub fn from_base(base: Color) -> AccentPalette {
        if base == Self::WINDOWS_BLUE.base {
            return Self::WINDOWS_BLUE;
        }

        let [l, a, b, _] = base.to_oklab();
        let step = |delta_l: f32, chroma_scale: f32, hue_delta_degrees: f32| {
            oklab_step(l, a, b, delta_l, chroma_scale, hue_delta_degrees)
        };

        AccentPalette {
            base: base.alpha(1.0),
            light1: step(0.079_293, 1.102_38, -1.217),
            light2: step(0.205_356, 0.814_729, -16.168),
            light3: step(0.326_608, 0.505_889, -36.454),
            dark1: step(-0.052_299, 0.963_777, 2.006),
            dark2: step(-0.180_815, 0.900_410, 7.687),
            dark3: step(-0.298_428, 0.831_602, 11.882),
        }
    }

    /// Text colors for content directly on `accent_fill`. The opaque primary
    /// foreground is whichever of black/white has stronger WCAG contrast.
    /// Secondary and disabled use the same accessible hue decision with the
    /// conventional 50% alpha steps used by disabled Fluent control content.
    pub fn text_on_fill(accent_fill: Color, _disabled: Color) -> AccentTextColors {
        let primary = accessible_black_or_white(accent_fill);
        let secondary = if primary == Color::BLACK {
            argb8(0x80, 0x00, 0x00, 0x00)
        } else {
            argb8(0xB3, 0xFF, 0xFF, 0xFF)
        };
        let disabled = primary.alpha(0.53);
        let selected_text = if contrast_ratio(Color::WHITE, accent_fill) >= 4.5 {
            Color::WHITE
        } else {
            primary
        };
        AccentTextColors {
            primary,
            secondary,
            disabled,
            selected_text,
        }
    }
}

impl Default for AccentPalette {
    fn default() -> Self {
        Self::WINDOWS_BLUE
    }
}

fn rotate_hue(a: f32, b: f32, degrees: f32) -> (f32, f32) {
    if degrees == 0.0 || (a == 0.0 && b == 0.0) {
        return (a, b);
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    (a * cos - b * sin, a * sin + b * cos)
}

fn oklab_in_gamut(l: f32, a: f32, b: f32) -> bool {
    let c = Color::from_oklab_unclamped([l, a, b, 1.0]);
    [c.r, c.g, c.b]
        .into_iter()
        .all(|channel| (-0.000_001..=1.000_001).contains(&channel))
}

fn oklab_step(
    base_l: f32,
    base_a: f32,
    base_b: f32,
    delta_l: f32,
    chroma_scale: f32,
    hue_delta_degrees: f32,
) -> Color {
    let l = (base_l + delta_l).clamp(0.0, 1.0);
    let (mut a, mut b) = rotate_hue(
        base_a * chroma_scale,
        base_b * chroma_scale,
        hue_delta_degrees,
    );

    // Preserve the requested perceptual lightness and hue where possible. If
    // the transformed color leaves the sRGB gamut, compress chroma smoothly.
    if !oklab_in_gamut(l, a, b) {
        let mut low = 0.0_f32;
        let mut high = 1.0_f32;
        for _ in 0..32 {
            let mid = (low + high) * 0.5;
            if oklab_in_gamut(l, a * mid, b * mid) {
                low = mid;
            } else {
                high = mid;
            }
        }
        a *= low;
        b *= low;
    }

    Color::from_oklab([l, a, b, 1.0])
}
