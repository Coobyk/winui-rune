//! Windows 11 window chrome, backdrop materials, titlebar, caption buttons, and window shell.

use rune::{Color, Cursor, El, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{BackdropMaterial, ThemeMode, WinUiMetrics, WinUiTheme, WinUiType, rgb8};

use crate::{ControlState, IconSource, OverlayLayer, apply_control_state, winui_root};

/// How much window chrome the control layer draws itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChromeStyle {
    /// Windows 11 chrome, including Minimize, Maximize/Restore, and Close caption buttons.
    #[default]
    Windows11,
    /// Keep the title, navigation, search, and trailing layout while omitting the Windows
    /// caption buttons so a host-native frame can provide them.
    HostNative,
}

type Press<S> = Box<dyn Fn(&mut S)>;

fn accent_luminance(theme: &WinUiTheme, material: BackdropMaterial) -> (Color, f32) {
    let dark = theme.mode.is_dark();
    let accent = if dark {
        theme.accent.light2
    } else {
        theme.accent.dark1
    };
    let alpha = match (material, dark) {
        (BackdropMaterial::Mica, true) => 0.075,
        (BackdropMaterial::Mica, false) => 0.105,
        (BackdropMaterial::MicaAlt, true) => 0.11,
        (BackdropMaterial::MicaAlt, false) => 0.14,
        (BackdropMaterial::Acrylic, true) => 0.09,
        (BackdropMaterial::Acrylic, false) => 0.12,
        (BackdropMaterial::AcrylicThin, true) => 0.055,
        (BackdropMaterial::AcrylicThin, false) => 0.075,
        (BackdropMaterial::Solid, _) => 0.0,
    };
    (accent, alpha)
}

fn ambient_alpha(theme: &WinUiTheme, material: BackdropMaterial) -> (f32, f32) {
    let dark = theme.mode.is_dark();
    match (material, dark) {
        (BackdropMaterial::Mica, true) => (0.035, 0.06),
        (BackdropMaterial::Mica, false) => (0.16, 0.035),
        (BackdropMaterial::MicaAlt, true) => (0.05, 0.085),
        (BackdropMaterial::MicaAlt, false) => (0.2, 0.05),
        (BackdropMaterial::Acrylic, true) => (0.045, 0.05),
        (BackdropMaterial::Acrylic, false) => (0.18, 0.03),
        (BackdropMaterial::AcrylicThin, true) => (0.03, 0.035),
        (BackdropMaterial::AcrylicThin, false) => (0.12, 0.02),
        (BackdropMaterial::Solid, _) => (0.0, 0.0),
    }
}

/// Cross-platform Windows 11 window backdrop.
///
/// Mica, Mica Alt, Acrylic, and Acrylic Thin combine the token fallback base, a subtle vertical
/// ambient luminance gradient, a soft accent-tinted top-left luminosity glow, and (for Acrylic)
/// Rune's in-window backdrop blur. This keeps the material warm and dimensional on Windows,
/// macOS, Linux, and deterministic headless renders even when no live OS wallpaper exists behind
/// the window. High contrast always uses the solid high-contrast base color.
pub fn window_backdrop(theme: &WinUiTheme, material: BackdropMaterial, child: El) -> El {
    let spec = material.spec(theme.mode, &theme.colors);
    let high_contrast = theme.mode.is_high_contrast();

    if high_contrast || material == BackdropMaterial::Solid {
        return el()
            .w_full()
            .h_full()
            .fill(theme.colors.solid_bg_base.alpha(1.0))
            .child(child.w_full().h_full());
    }

    let (top_alpha, bottom_alpha) = ambient_alpha(theme, material);
    let (accent, accent_alpha) = accent_luminance(theme, material);
    let tint = spec.tint_color.alpha(spec.tint_opacity);
    let mut ambient = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(tint)
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, Color::WHITE.alpha(top_alpha)),
                (0.52, Color::TRANSPARENT),
                (1.0, Color::BLACK.alpha(bottom_alpha)),
            ],
        )
        .a11y_hidden();
    if spec.blur_sigma > 0.0 {
        ambient = ambient.backdrop_blur(spec.blur_sigma);
    }

    let glow = el()
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .radial_gradient(
            [0.0, 0.0],
            [620.0, 390.0],
            [
                (0.0, accent.alpha(accent_alpha)),
                (0.48, accent.alpha(accent_alpha * 0.32)),
                (1.0, Color::TRANSPARENT),
            ],
        )
        .a11y_hidden();

    el().w_full()
        .h_full()
        .fill(spec.fallback_color)
        .child(ambient)
        .child(glow)
        .child(child.w_full().h_full())
}

fn caption_colors(theme: &WinUiTheme, close: bool) -> (Color, Color, Color) {
    if close {
        if let ThemeMode::HighContrast(scheme) = theme.mode {
            let high_contrast = scheme.colors();
            (
                high_contrast.highlight,
                high_contrast.highlight,
                high_contrast.highlight_text,
            )
        } else {
            (rgb8(0xC4, 0x2B, 0x1C), rgb8(0xB2, 0x27, 0x19), Color::WHITE)
        }
    } else {
        (
            theme.colors.subtle_fill_secondary,
            theme.colors.subtle_fill_tertiary,
            theme.colors.text_primary,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn caption_button<S: 'static>(
    key: String,
    icon: FluentIcon,
    label: &'static str,
    width: f32,
    height: f32,
    theme: WinUiTheme,
    close: bool,
    on_press: Option<Press<S>>,
) -> El {
    let (hover, pressed, active_icon) = caption_colors(&theme, close);
    let rest_icon = theme.colors.text_primary;

    let button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .size(width, height)
        .center()
        .hover_group();
    let button = apply_control_state(
        button,
        ControlState::Rest,
        Color::TRANSPARENT,
        hover,
        pressed,
        Color::TRANSPARENT,
    );
    let button = if let Some(callback) = on_press {
        button.on_press(move |s: &mut S| callback(s))
    } else {
        button
    };

    button.child(
        icon.el(10.0, rest_icon)
            .group_color(active_icon)
            .a11y_hidden(),
    )
}

#[allow(clippy::too_many_arguments)]
fn navigation_button<S: 'static>(
    key: String,
    icon: FluentIcon,
    label: &'static str,
    width: f32,
    height: f32,
    theme: WinUiTheme,
    enabled: bool,
    on_press: Press<S>,
) -> El {
    let state = if enabled {
        ControlState::Rest
    } else {
        ControlState::Disabled
    };
    let ink = if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    };
    let button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(enabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .size(width, height)
        .center();
    let button = apply_control_state(
        button,
        state,
        Color::TRANSPARENT,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        Color::TRANSPARENT,
    );
    let button = if enabled {
        button
    } else {
        button.disabled(true)
    };
    button
        .on_press(move |s: &mut S| {
            if enabled {
                on_press(s);
            }
        })
        .child(icon.el(12.0, ink).a11y_hidden())
}

/// Windows 11 `ExtendsContentIntoTitleBar`-style titlebar builder.
///
/// The standard band is 32 px. It becomes 48 px when `tall` is set or centered content is
/// present, matching the expanded Windows 11 Settings / WinUI Gallery titlebar pattern.
pub struct TitleBar<S: 'static> {
    theme: WinUiTheme,
    chrome_style: ChromeStyle,
    key: String,
    tall: bool,
    active: bool,
    maximized: bool,
    back_button: Option<(bool, Press<S>)>,
    pane_toggle: Option<Press<S>>,
    icon: Option<IconSource>,
    title: Option<String>,
    subtitle: Option<String>,
    center_content: Option<El>,
    trailing_content: Option<El>,
    on_minimize: Option<Press<S>>,
    on_maximize: Option<Press<S>>,
    on_close: Option<Press<S>>,
}

impl<S: 'static> TitleBar<S> {
    pub const STANDARD_HEIGHT: f32 = 32.0;
    pub const TALL_HEIGHT: f32 = 48.0;
    pub const CAPTION_BUTTON_WIDTH: f32 = 46.0;

    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            chrome_style: ChromeStyle::Windows11,
            key: "winui-titlebar".into(),
            tall: false,
            active: true,
            maximized: false,
            back_button: None,
            pane_toggle: None,
            icon: None,
            title: None,
            subtitle: None,
            center_content: None,
            trailing_content: None,
            on_minimize: None,
            on_maximize: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn chrome_style(mut self, chrome_style: ChromeStyle) -> Self {
        self.chrome_style = chrome_style;
        self
    }

    pub fn tall(mut self, tall: bool) -> Self {
        self.tall = tall;
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }

    pub fn back_button(mut self, enabled: bool, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.back_button = Some((enabled, Box::new(on_press)));
        self
    }

    pub fn pane_toggle(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.pane_toggle = Some(Box::new(on_press));
        self
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn center_content(mut self, content: El) -> Self {
        self.center_content = Some(content);
        self
    }

    pub fn trailing_content(mut self, content: El) -> Self {
        self.trailing_content = Some(content);
        self
    }

    pub fn on_minimize(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.on_minimize = Some(Box::new(on_press));
        self
    }

    pub fn on_maximize(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.on_maximize = Some(Box::new(on_press));
        self
    }

    pub fn on_close(mut self, on_press: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(Box::new(on_press));
        self
    }

    /// Effective band height after applying the tall/center-content rules.
    pub fn height(&self) -> f32 {
        if self.tall || self.center_content.is_some() {
            Self::TALL_HEIGHT
        } else {
            Self::STANDARD_HEIGHT
        }
    }

    pub fn build(self) -> El {
        let height = self.height();
        let theme = self.theme;
        let metrics = WinUiMetrics::default();
        let nav_button_height = if height > Self::STANDARD_HEIGHT {
            36.0
        } else {
            Self::STANDARD_HEIGHT
        };

        let mut leading = row().h_full().center_y().gap(2.0);
        let has_navigation = self.back_button.is_some() || self.pane_toggle.is_some();
        if !has_navigation {
            leading.push_child(el().w(12.0).h_full().a11y_hidden());
        }
        if let Some((enabled, callback)) = self.back_button {
            leading.push_child(navigation_button(
                format!("{}-back", self.key),
                FluentIcon::Back,
                "Back",
                metrics.titlebar_back_button_width,
                nav_button_height,
                theme,
                enabled,
                callback,
            ));
        }
        if let Some(callback) = self.pane_toggle {
            leading.push_child(navigation_button(
                format!("{}-pane-toggle", self.key),
                FluentIcon::GlobalNavButton,
                "Toggle navigation",
                metrics.titlebar_pane_toggle_button_width,
                nav_button_height,
                theme,
                true,
                callback,
            ));
        }
        if let Some(icon) = self.icon {
            let ink = if self.active {
                theme.colors.text_primary
            } else {
                theme.colors.text_disabled
            };
            leading.push_child(
                el().size(24.0, nav_button_height)
                    .center()
                    .child(icon.el(16.0, ink))
                    .a11y_hidden(),
            );
        }

        if self.title.is_some() || self.subtitle.is_some() {
            let caption = WinUiType::medeo().caption;
            let title_color = if self.active {
                theme.colors.text_primary
            } else {
                theme.colors.text_disabled
            };
            let subtitle_color = if self.active {
                theme.colors.text_secondary
            } else {
                theme.colors.text_disabled
            };
            let mut text_column = col().center().gap(0.0);
            if let Some(title) = self.title {
                text_column.push_child(crate::winui_text(title, caption, title_color));
            }
            if let Some(subtitle) = self.subtitle {
                text_column.push_child(crate::winui_text(subtitle, caption, subtitle_color));
            }
            leading.push_child(
                el().h(nav_button_height)
                    .px(4.0)
                    .center()
                    .child(text_column),
            );
        }

        let drag_spacer = el().grow(1.0).h_full().window_drag().a11y_hidden();

        let mut trailing = row().h_full().center_y();
        if let Some(content) = self.trailing_content {
            trailing.push_child(content);
        }

        if self.chrome_style == ChromeStyle::Windows11 {
            let caption_height = height;
            let maximize_icon = if self.maximized {
                FluentIcon::ChromeRestore
            } else {
                FluentIcon::ChromeMaximize
            };
            let maximize_label = if self.maximized {
                "Restore"
            } else {
                "Maximize"
            };
            let mut captions = row().h(caption_height);
            captions.push_child(caption_button(
                format!("{}-minimize", self.key),
                FluentIcon::ChromeMinimize,
                "Minimize",
                Self::CAPTION_BUTTON_WIDTH,
                caption_height,
                theme,
                false,
                self.on_minimize,
            ));
            captions.push_child(caption_button(
                format!("{}-maximize", self.key),
                maximize_icon,
                maximize_label,
                Self::CAPTION_BUTTON_WIDTH,
                caption_height,
                theme,
                false,
                self.on_maximize,
            ));
            captions.push_child(caption_button(
                format!("{}-close", self.key),
                FluentIcon::ChromeClose,
                "Close",
                Self::CAPTION_BUTTON_WIDTH,
                caption_height,
                theme,
                true,
                self.on_close,
            ));
            trailing.push_child(captions);
        }

        let bar = row()
            .key(self.key)
            .role("toolbar")
            .w_full()
            .h(height)
            .center_y()
            .window_drag()
            .child(leading)
            .child(drag_spacer)
            .child(trailing);

        if let Some(center) = self.center_content {
            el().w_full().h(height).child(bar).child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .center()
                    .child(center.max_w(380.0)),
            )
        } else {
            bar
        }
    }

    pub fn el(self) -> El {
        self.build()
    }
}

/// Creates a [`TitleBar`] builder without requiring turbofish syntax at the call site when the
/// callback types already identify the application state.
pub fn title_bar<S: 'static>(theme: WinUiTheme) -> TitleBar<S> {
    TitleBar::new(theme)
}

/// One-call Windows 11 window frame combining a backdrop, titlebar, body, and overlay layer.
pub struct WindowShell<S: 'static> {
    theme: WinUiTheme,
    material: BackdropMaterial,
    titlebar: TitleBar<S>,
    body: Option<El>,
    overlays: OverlayLayer,
}

impl<S: 'static> WindowShell<S> {
    pub fn new(theme: WinUiTheme, titlebar: TitleBar<S>) -> Self {
        Self {
            theme,
            material: BackdropMaterial::Mica,
            titlebar,
            body: None,
            overlays: OverlayLayer::new(),
        }
    }

    pub fn material(mut self, material: BackdropMaterial) -> Self {
        self.material = material;
        self
    }

    pub fn body(mut self, body: El) -> Self {
        self.body = Some(body);
        self
    }

    pub fn overlays(mut self, overlays: OverlayLayer) -> Self {
        self.overlays = overlays;
        self
    }

    pub fn build(self) -> El {
        let body = self.body.unwrap_or_else(el).w_full().grow(1.0);
        let frame = col()
            .w_full()
            .h_full()
            .child(self.titlebar.build())
            .child(body);
        winui_root(
            &self.theme,
            window_backdrop(&self.theme, self.material, frame),
            self.overlays,
        )
    }

    pub fn el(self) -> El {
        self.build()
    }
}

pub fn window_shell<S: 'static>(theme: WinUiTheme, titlebar: TitleBar<S>) -> WindowShell<S> {
    WindowShell::new(theme, titlebar)
}
