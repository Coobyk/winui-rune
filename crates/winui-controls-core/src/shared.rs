use rune::{Color, El, text};
use winui_tokens::{EdgeInsets, WinUiTheme};

use crate::ControlState;

pub fn effective_state(state: ControlState, disabled: bool) -> ControlState {
    if disabled {
        ControlState::Disabled
    } else {
        state
    }
}

pub fn is_disabled(state: ControlState) -> bool {
    state == ControlState::Disabled
}

pub fn winui_padding(el: El, padding: EdgeInsets) -> El {
    el.pl(padding.left)
        .pr(padding.right)
        .pt(padding.top)
        .pb(padding.bottom)
}

pub fn body_text(theme: &WinUiTheme, content: impl Into<String>, color: Color) -> El {
    text(content).font(theme.typeface().body).color(color)
}

pub fn caption_text(theme: &WinUiTheme, content: impl Into<String>, color: Color) -> El {
    text(content).font(theme.typeface().caption).color(color)
}

pub fn normal_text_color(theme: &WinUiTheme, state: ControlState) -> Color {
    if is_disabled(state) {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    }
}

pub fn on_accent_text_color(theme: &WinUiTheme, state: ControlState) -> Color {
    match state {
        ControlState::Rest | ControlState::Hover => theme.colors.text_on_accent_primary,
        ControlState::Pressed => theme.colors.text_on_accent_secondary,
        ControlState::Disabled => theme.colors.text_on_accent_disabled,
    }
}

pub fn accent_text_color(theme: &WinUiTheme, state: ControlState) -> Color {
    match state {
        ControlState::Rest => theme.colors.accent_text_primary,
        ControlState::Hover => theme.colors.accent_text_secondary,
        ControlState::Pressed => theme.colors.accent_text_tertiary,
        ControlState::Disabled => theme.colors.accent_text_disabled,
    }
}

pub fn key_suffix(key: &str, suffix: &str) -> String {
    let mut out = String::with_capacity(key.len() + suffix.len() + 1);
    out.push_str(key);
    out.push('-');
    out.push_str(suffix);
    out
}

pub fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
