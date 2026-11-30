use std::rc::Rc;

use rune::{Color, Cursor, El, Transition, el, row, text};
use winui_icons::{FluentIcon, badge_icon};
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme, WinUiType};

use crate::Severity;
use crate::primitives::apply_focus_visual;

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

fn severity_icon(severity: Severity) -> FluentIcon {
    match severity {
        Severity::Informational => FluentIcon::InfoSolid,
        Severity::Success => FluentIcon::CompletedSolid,
        Severity::Warning => FluentIcon::WarningSolid,
        Severity::Error => FluentIcon::ErrorBadgeSolid,
    }
}

fn severity_accent(theme: &WinUiTheme, severity: Severity) -> Color {
    match severity {
        Severity::Informational => theme.colors.system_attention,
        Severity::Success => theme.colors.system_success,
        Severity::Warning => theme.colors.system_caution,
        Severity::Error => theme.colors.system_critical,
    }
}

fn severity_surface(theme: &WinUiTheme, severity: Severity) -> Color {
    match severity {
        Severity::Informational => theme.colors.system_attention_bg,
        Severity::Success => theme.colors.system_success_bg,
        Severity::Warning => theme.colors.system_caution_bg,
        Severity::Error => theme.colors.system_critical_bg,
    }
}

fn badge_inner_ink(theme: &WinUiTheme) -> Color {
    if theme.mode.is_high_contrast() {
        theme.colors.solid_bg_base
    } else if theme.mode.is_dark() {
        theme.colors.solid_bg_base
    } else {
        Color::WHITE
    }
}

fn severity_name(severity: Severity) -> &'static str {
    match severity {
        Severity::Informational => "Informational",
        Severity::Success => "Success",
        Severity::Warning => "Warning",
        Severity::Error => "Error",
    }
}

/// WinUI 3 `InfoBar` builder.
///
/// The bar uses the severity-tinted system surface, a 16 px two-tone severity badge,
/// WinUI body/body-strong typography, a 4 px control radius, and the 1 px card stroke.
/// `is_open(false)` collapses the same keyed element so size and opacity changes can animate
/// instead of producing a layout jump; conditional callers also get the element's enter/exit
/// transition.
pub struct InfoBar<S> {
    key: String,
    severity: Severity,
    title: Option<String>,
    message: Option<String>,
    action: Option<El>,
    closable: bool,
    is_open: bool,
    width: Option<f32>,
    on_close: Option<Rc<dyn Fn(&mut S) + 'static>>,
}

impl<S: 'static> InfoBar<S> {
    pub fn new(key: impl Into<String>, severity: Severity) -> Self {
        Self {
            key: key.into(),
            severity,
            title: None,
            message: None,
            action: None,
            closable: true,
            is_open: true,
            width: None,
            on_close: None,
        }
    }

    pub fn informational(key: impl Into<String>) -> Self {
        Self::new(key, Severity::Informational)
    }

    pub fn success(key: impl Into<String>) -> Self {
        Self::new(key, Severity::Success)
    }

    pub fn warning(key: impl Into<String>) -> Self {
        Self::new(key, Severity::Warning)
    }

    pub fn error(key: impl Into<String>) -> Self {
        Self::new(key, Severity::Error)
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Inline action content, normally a compact button or hyperlink already built by the app.
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    pub fn is_open(mut self, open: bool) -> Self {
        self.is_open = open;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn on_close(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let typography = WinUiType::medeo();
        let surface = severity_surface(theme, self.severity);
        let accent = severity_accent(theme, self.severity);
        let inner = badge_inner_ink(theme);
        let role = if matches!(self.severity, Severity::Warning | Severity::Error) {
            "alert"
        } else {
            "status"
        };
        let mut a11y_label = String::from(severity_name(self.severity));
        if let Some(title) = &self.title {
            a11y_label.push_str(": ");
            a11y_label.push_str(title);
        }
        if let Some(message) = &self.message {
            if self.title.is_some() {
                a11y_label.push_str(". ");
            } else {
                a11y_label.push_str(": ");
            }
            a11y_label.push_str(message);
        }

        let mut content = row()
            .key(key_suffix(&self.key, "content"))
            .grow(1.0)
            .shrink()
            .center_y()
            .gap(14.0)
            .a11y_hidden();
        content = content.child(badge_icon(
            severity_icon(self.severity),
            metrics.infobar_icon_font_size,
            accent,
            inner,
        ));

        let mut text_row = row().grow(1.0).shrink().center_y().gap(12.0).flex_wrap();
        if let Some(title) = self.title {
            text_row = text_row.child(
                text(title)
                    .font(typography.body_strong)
                    .color(theme.colors.text_primary)
                    .wrap(),
            );
        }
        if let Some(message) = self.message {
            text_row = text_row.child(
                text(message)
                    .font(typography.body)
                    .color(theme.colors.text_primary)
                    .wrap(),
            );
        }
        content = content.child(text_row);
        if let Some(action) = self.action {
            content = content.child(action);
        }

        let mut root = row()
            .key(self.key.clone())
            .role(role)
            .label(a11y_label)
            .min_h(if self.is_open {
                metrics.infobar_min_height
            } else {
                0.0
            })
            .center_y()
            .radius(radii.control)
            .fill(surface)
            .border(1.0, theme.colors.card_stroke_default)
            .clip_rounded(radii.control)
            .pl(14.0)
            .pr(14.0)
            .py(if self.is_open { 10.0 } else { 0.0 })
            .transition(Transition::opacity().combined(Transition::scale(0.98)))
            .animated_changes()
            .animate_layout();
        root = if let Some(width) = self.width {
            root.w(width)
        } else {
            root.w_full()
        };
        if !self.is_open {
            root = root.h(0.0).opacity(0.0).a11y_hidden();
        }
        root = root.child(content);

        if self.closable {
            let mut close = el()
                .key(key_suffix(&self.key, "close"))
                .role("button")
                .label("Close")
                .focusable(true)
                .press_on_return()
                .hit()
                .cursor(Cursor::Pointer)
                .size(32.0, 32.0)
                .center()
                .radius(radii.control)
                .fill(theme.colors.subtle_fill_transparent)
                .hover_fill(theme.colors.subtle_fill_secondary)
                .press_fill(theme.colors.subtle_fill_tertiary)
                .child(FluentIcon::Dismiss.el(10.0, theme.colors.text_secondary));
            close = apply_focus_visual(close, theme, radii.control);
            if let Some(on_close) = self.on_close {
                close = close.on_press(move |s: &mut S| on_close(s));
            }
            root = root.child(close);
        }
        root
    }
}
