//! WinUI 3 WebView2-style host frame with browser chrome and a cross-platform content slot.

use std::rc::Rc;

use rune::{Align, Cursor, El, col, el, row, text};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::ControlState;
use winui_controls_core::primitives::{apply_control_state, apply_focus_visual, divider_h};

type Press<S> = Rc<dyn Fn(&mut S) + 'static>;

fn key_suffix(key: &str, suffix: &str) -> String {
    let mut out = String::with_capacity(key.len() + suffix.len() + 1);
    out.push_str(key);
    out.push('-');
    out.push_str(suffix);
    out
}

pub(crate) fn is_strict_https_url(url: &str) -> bool {
    url.trim().to_ascii_lowercase().starts_with("https://")
}

fn nav_button<S: 'static>(
    key: String,
    label: &'static str,
    icon: FluentIcon,
    theme: &WinUiTheme,
    enabled: bool,
    on_press: Option<Press<S>>,
) -> El {
    let state = if enabled {
        ControlState::Rest
    } else {
        ControlState::Disabled
    };
    let foreground = if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    };
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .size(28.0, 28.0)
        .center()
        .radius(WinUiRadii::default().control)
        .hit()
        .focusable(enabled)
        .press_on_return()
        .cursor(Cursor::Pointer);
    button = apply_control_state(
        button,
        state,
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_disabled,
    );
    if theme.mode.is_high_contrast() {
        button = button.border(
            1.0,
            if enabled {
                theme.colors.control_stroke_default
            } else {
                theme.colors.control_strong_stroke_disabled
            },
        );
    }
    button = apply_focus_visual(button, theme, WinUiRadii::default().control);
    if enabled {
        button = button.press_scale(0.96);
    }
    button = button.child(icon.el(12.0, foreground));
    if enabled && let Some(callback) = on_press {
        button = button.on_press(move |s: &mut S| callback(s));
    }
    button
}

fn placeholder_card(key: String, theme: &WinUiTheme) -> El {
    let typeface = theme.typeface();
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .child(
            col().key(key)
                .w_full()
                .max_w(336.0)
                .padding(24.0)
                .gap(10.0)
                .center()
                .radius(WinUiRadii::default().overlay)
                .fill(theme.colors.card_bg_default)
                .border(1.0, theme.colors.card_stroke_default)
                .children([
                    el().center().child(FluentIcon::Globe.el(32.0, theme.colors.accent_text_primary)),
                    text("Native WebView host")
                        .font(typeface.body_strong)
                        .color(theme.colors.text_primary)
                        .align(Align::Center),
                    text(
                        "This cross-platform slot reserves the WebView2 content area. Embed a native webview here on Windows, or display application-provided fallback content.",
                    )
                    .font(typeface.caption)
                    .color(theme.colors.text_secondary)
                    .align(Align::Center)
                    .wrap(),
                ]),
        )
        .a11y_hidden()
}

/// WinUI 3 `WebView2`-styled container frame.
///
/// The host supplies authentic browser chrome—Back, Forward, Refresh, a security glyph, and a
/// compact address bar—while the content region is an explicit embedding slot. Rune is a
/// cross-platform UI layer and does not itself instantiate Microsoft's WebView2 COM object, so
/// applications can pin native content over the keyed content rect or pass fallback content to
/// [`WebViewHost::content`].
pub struct WebViewHost<S> {
    key: String,
    url: String,
    navigation_bar: bool,
    can_go_back: bool,
    can_go_forward: bool,
    secure: Option<bool>,
    width: Option<f32>,
    height: Option<f32>,
    content: Option<El>,
    on_back: Option<Press<S>>,
    on_forward: Option<Press<S>>,
    on_refresh: Option<Press<S>>,
}

impl<S: 'static> WebViewHost<S> {
    pub fn new(key: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            url: url.into(),
            navigation_bar: true,
            can_go_back: false,
            can_go_forward: false,
            secure: None,
            width: Some(640.0),
            height: Some(360.0),
            content: None,
            on_back: None,
            on_forward: None,
            on_refresh: None,
        }
    }

    pub fn navigation_bar(mut self, show: bool) -> Self {
        self.navigation_bar = show;
        self
    }

    pub fn can_go_back(mut self, can_go: bool) -> Self {
        self.can_go_back = can_go;
        self
    }

    pub fn can_go_forward(mut self, can_go: bool) -> Self {
        self.can_go_forward = can_go;
        self
    }

    /// Overrides the security glyph. By default strict `https://` URLs show Lock and other input shows Unlock.
    pub fn secure(mut self, secure: bool) -> Self {
        self.secure = Some(secure);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn full_width(mut self) -> Self {
        self.width = None;
        self
    }

    /// Supplies cross-platform fallback or custom content for the webview region.
    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn on_back(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_back = Some(Rc::new(f));
        self
    }

    pub fn on_forward(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_forward = Some(Rc::new(f));
        self
    }

    pub fn on_refresh(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_refresh = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let typeface = theme.typeface();
        let url = if self.url.trim().is_empty() {
            "about:blank".to_string()
        } else {
            self.url
        };
        let secure = self.secure.unwrap_or_else(|| is_strict_https_url(&url));
        let mut sections = Vec::new();

        if self.navigation_bar {
            let back = nav_button(
                key_suffix(&self.key, "back"),
                "Back",
                FluentIcon::Back,
                theme,
                self.can_go_back,
                self.on_back.clone(),
            );
            let forward = nav_button(
                key_suffix(&self.key, "forward"),
                "Forward",
                FluentIcon::Forward,
                theme,
                self.can_go_forward,
                self.on_forward.clone(),
            );
            let refresh = nav_button(
                key_suffix(&self.key, "refresh"),
                "Refresh",
                FluentIcon::Refresh,
                theme,
                true,
                self.on_refresh.clone(),
            );
            let lock_icon = if secure {
                FluentIcon::Lock
            } else {
                FluentIcon::Unlock
            };
            let lock_color = if secure {
                theme.colors.text_secondary
            } else {
                theme.colors.system_caution
            };
            let address = row()
                .key(key_suffix(&self.key, "address-bar"))
                .grow(1.0)
                .min_w(0.0)
                .h(28.0)
                .px(8.0)
                .gap(6.0)
                .center_y()
                .radius(WinUiRadii::default().control)
                .clip_rounded(WinUiRadii::default().control)
                .fill(theme.colors.control_fill_input_active)
                .border(1.0, theme.colors.control_stroke_default)
                .children([
                    lock_icon.el(12.0, lock_color),
                    text(url.clone())
                        .font(typeface.caption)
                        .color(theme.colors.text_secondary)
                        .a11y_hidden(),
                ]);
            let nav = row()
                .key(key_suffix(&self.key, "navigation-bar"))
                .h(40.0)
                .px(8.0)
                .gap(4.0)
                .center_y()
                .children([back, forward, refresh, address]);
            sections.push(nav);
            sections.push(divider_h(theme));
        }

        let content_key = key_suffix(&self.key, "content");
        let content_child = match self.content {
            Some(content) => content.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
            None => placeholder_card(key_suffix(&self.key, "placeholder-card"), theme),
        };
        let content_area = el()
            .key(content_key)
            .role("group")
            .label("Web view content")
            .grow(1.0)
            .w_full()
            .min_h(0.0)
            .fill(theme.colors.solid_bg_base)
            .child(content_child);
        sections.push(content_area);

        let radius = WinUiRadii::default().overlay;
        let inner = col()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .children(sections);
        let mut root = el()
            .key(self.key)
            .role("group")
            .label("Web view")
            .radius(radius)
            .clip_rounded(radius)
            .fill(theme.colors.solid_bg_secondary)
            .border(1.0, theme.colors.card_stroke_default)
            .child(inner);
        if let Some(width) = self.width.filter(|v| v.is_finite() && *v > 0.0) {
            root = root.w(width);
        } else {
            root = root.w_full();
        }
        if let Some(height) = self.height.filter(|v| v.is_finite() && *v > 0.0) {
            root = root.h(height);
        } else {
            root = root.h_full();
        }
        root
    }
}
