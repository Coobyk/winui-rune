//! WinUI motion timings expressed as Rune springs.

use rune::Spring;

/// Exact WinUI 3 duration tokens and calibrated control-motion springs.
///
/// WinUI uses key-spline easing rather than physical springs. Rune models motion
/// as duration+bounce springs; `bounce = 0.0` is critically damped and best matches
/// WinUI's crisp non-overshooting `ControlFastOutSlowIn` feel.
pub struct WinUiMotion;

impl WinUiMotion {
    pub const ULTRA_FAST_SECS: f32 = 0.083;
    pub const FAST_INVOKE_SECS: f32 = 0.167;
    pub const FAST_DISMISS_SECS: f32 = 0.167;
    pub const FAST_AFTER_SECS: f32 = 0.168;
    pub const POINT_TO_POINT_SECS: f32 = 0.167;
    pub const CONTROL_NORMAL_SECS: f32 = 0.250;
    pub const DIALOG_ENTER_SECS: f32 = 0.500;

    pub const fn fast_invoke() -> Spring {
        Spring::new(Self::FAST_INVOKE_SECS, 0.0)
    }

    pub const fn fast_dismiss() -> Spring {
        Spring::new(Self::FAST_DISMISS_SECS, 0.0)
    }

    /// Leading edge of a NavigationView selection pill.
    pub const fn navigation_indicator_lead() -> Spring {
        Spring::new(Self::POINT_TO_POINT_SECS, 0.0)
    }

    /// Trailing edge of a NavigationView selection pill; slightly longer to
    /// preserve the point-to-point feel without overshoot.
    pub const fn navigation_indicator_trail() -> Spring {
        Spring::new(Self::CONTROL_NORMAL_SECS, 0.0)
    }

    /// ToggleSwitch knob color/growth transitions use the 83 ms faster token.
    pub const fn toggle_switch() -> Spring {
        Spring::new(Self::ULTRA_FAST_SECS, 0.0)
    }

    pub const fn dialog_enter() -> Spring {
        Spring::new(Self::DIALOG_ENTER_SECS, 0.0)
    }

    /// Flyout and ComboBox overlay opening opacity uses the 250 ms normal token.
    pub const fn flyout_enter() -> Spring {
        Spring::new(Self::CONTROL_NORMAL_SECS, 0.0)
    }

    /// Expander chevron/content motion is a normal control transition.
    pub const fn expander() -> Spring {
        Spring::new(Self::CONTROL_NORMAL_SECS, 0.0)
    }
}
