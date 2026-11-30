//! Windows 11 elevation depths, Fluent shadow approximations, and elevation borders.

use rune::{Color, Shadow};

use crate::theme::{ThemeMode, WinUiColors};

/// Authoritative Windows 11 elevation ladder values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElevationLevel {
    Layer,
    Control,
    ControlPressed,
    Card,
    Tooltip,
    Flyout,
    Dialog,
}

impl ElevationLevel {
    pub const fn depth(self) -> f32 {
        match self {
            ElevationLevel::Layer => 1.0,
            ElevationLevel::Control => 2.0,
            ElevationLevel::ControlPressed => 1.0,
            ElevationLevel::Card => 8.0,
            ElevationLevel::Tooltip => 16.0,
            ElevationLevel::Flyout => 32.0,
            ElevationLevel::Dialog => 128.0,
        }
    }

    pub const fn stroke_width(self) -> f32 {
        1.0
    }
}

/// The two-part Fluent shadow recipe: a directional shadow plus an ambient shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationShadow {
    pub depth: f32,
    pub directional: Shadow,
    pub ambient: Shadow,
}

/// Theme-aware elevation shadow factory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinUiElevation {
    pub dark: bool,
    pub high_contrast: bool,
}

impl WinUiElevation {
    pub fn new(mode: ThemeMode) -> Self {
        Self {
            dark: mode.is_dark(),
            high_contrast: mode.is_high_contrast(),
        }
    }

    /// Fluent rasterized shadow approximation for the authoritative Windows depth ladder.
    /// High contrast intentionally has no shadow: edges are communicated by solid strokes.
    pub fn shadow(self, level: ElevationLevel) -> ElevationShadow {
        let depth = level.depth();
        if self.high_contrast {
            let none = Shadow {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 0.0,
                color: Color::TRANSPARENT,
                inset: false,
            };
            return ElevationShadow {
                depth,
                directional: none,
                ambient: none,
            };
        }

        let high_elevation = depth >= 16.0;
        let directional_opacity = if self.dark {
            0.28
        } else if high_elevation {
            0.24
        } else {
            0.14
        };
        let directional = Shadow {
            x: 0.0,
            y: depth * 0.5,
            blur: depth,
            spread: 0.0,
            color: Color::BLACK.alpha(directional_opacity),
            inset: false,
        };
        let ambient = if high_elevation {
            let ambient_blur = if self.dark { 2.0 } else { 8.0 };
            Shadow {
                x: 0.0,
                y: 0.0,
                blur: ambient_blur,
                spread: 0.0,
                color: Color::BLACK.alpha(0.20),
                inset: false,
            }
        } else {
            Shadow {
                x: 0.0,
                y: depth * 0.5,
                blur: depth,
                spread: 0.0,
                color: Color::BLACK.alpha(0.14),
                inset: false,
            }
        };
        ElevationShadow {
            depth,
            directional,
            ambient,
        }
    }

    /// The directional term in Rune's `.shadow(y, blur, color)` tuple form.
    pub fn simple_shadow(self, level: ElevationLevel) -> (f32, f32, Color) {
        let shadow = self.shadow(level).directional;
        (shadow.y, shadow.blur, shadow.color)
    }
}

/// Effective top/bottom stops of a WinUI elevation border gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationBorder {
    pub top: Color,
    pub bottom: Color,
}

fn solid_high_contrast_border(mode: ThemeMode, colors: &WinUiColors) -> Option<ElevationBorder> {
    mode.is_high_contrast().then_some(ElevationBorder {
        top: colors.text_primary,
        bottom: colors.text_primary,
    })
}

/// `ControlElevationBorderBrush`: dark runs secondary at the top to default at
/// the bottom; light is inverted by the `ScaleY=-1` transform in `generic.xaml`.
pub fn control_elevation_border(mode: ThemeMode, colors: &WinUiColors) -> ElevationBorder {
    if let Some(border) = solid_high_contrast_border(mode, colors) {
        return border;
    }
    if mode == ThemeMode::Light {
        ElevationBorder {
            top: colors.control_stroke_default,
            bottom: colors.control_stroke_secondary,
        }
    } else {
        ElevationBorder {
            top: colors.control_stroke_secondary,
            bottom: colors.control_stroke_default,
        }
    }
}

/// `AccentControlElevationBorderBrush`, inverted in both light and dark themes.
pub fn accent_control_elevation_border(mode: ThemeMode, colors: &WinUiColors) -> ElevationBorder {
    if let Some(border) = solid_high_contrast_border(mode, colors) {
        return border;
    }
    ElevationBorder {
        top: colors.control_stroke_on_accent_default,
        bottom: colors.control_stroke_on_accent_secondary,
    }
}

/// `CircleElevationBorderBrush` visual orientation. Dark places the default
/// stop before the secondary stop down the gradient; light reverses it.
pub fn circle_elevation_border(mode: ThemeMode, colors: &WinUiColors) -> ElevationBorder {
    if let Some(border) = solid_high_contrast_border(mode, colors) {
        return border;
    }
    if mode == ThemeMode::Light {
        ElevationBorder {
            top: colors.control_stroke_secondary,
            bottom: colors.control_stroke_default,
        }
    } else {
        ElevationBorder {
            top: colors.control_stroke_default,
            bottom: colors.control_stroke_secondary,
        }
    }
}

/// Unfocused text-control elevation border: a subtle top stroke and a stronger
/// bottom stroke, matching the visual result of the inverted 2 px XAML brush.
/// In high contrast it resolves to `ControlAAStrokeColorDefault` (`ButtonText`).
pub fn text_control_elevation_border(mode: ThemeMode, colors: &WinUiColors) -> ElevationBorder {
    if mode.is_high_contrast() {
        return ElevationBorder {
            top: colors.control_aa_stroke_default,
            bottom: colors.control_aa_stroke_default,
        };
    }
    ElevationBorder {
        top: colors.control_stroke_default,
        bottom: colors.control_strong_stroke_default,
    }
}

/// Focused text-control elevation border. The bottom stop is the 2 px accent
/// underline; in high contrast it retains the scheme's highlight accent against
/// the control stroke.
pub fn text_control_elevation_border_focused(
    mode: ThemeMode,
    colors: &WinUiColors,
) -> ElevationBorder {
    if let ThemeMode::HighContrast(scheme) = mode {
        return ElevationBorder {
            top: colors.control_stroke_default,
            bottom: scheme.colors().highlight,
        };
    }
    ElevationBorder {
        top: colors.control_stroke_default,
        bottom: colors.accent_fill_default,
    }
}
