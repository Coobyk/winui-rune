//! WinUI 3 media transport controls: acrylic command surface, seek timeline, transport buttons,
//! volume control, fullscreen, and overflow affordances.

use std::rc::Rc;

use rune::{
    Align, Color, Cursor, Drag, El, Key, KeyEvent, Phase, Shape, Tx, canvas_with, col, el, row,
    text,
};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme, accent_control_elevation_border};

use crate::ControlState;
use crate::primitives::{
    apply_control_state, apply_control_state_instant, apply_focus_visual,
    apply_interactive_elevation_border, surface_flyout,
};

type Press<S> = Rc<dyn Fn(&mut S) + 'static>;
type ValueChanged<S> = Rc<dyn Fn(&mut S, f32) + 'static>;

#[derive(Clone, Copy)]
enum BufferedInput {
    Seconds,
    Fraction,
}

fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn finite_nonnegative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

fn key_suffix(key: &str, suffix: &str) -> String {
    let mut out = String::with_capacity(key.len() + suffix.len() + 1);
    out.push_str(key);
    out.push('-');
    out.push_str(suffix);
    out
}

/// Formats a media timestamp as WinUI's compact `m:ss` or `h:mm:ss` clock text.
///
/// Negative, NaN, and infinite inputs clamp to zero. Sub-second values floor toward the current
/// displayed second, matching transport-label behavior rather than rounding early.
pub fn format_media_time(seconds: f32) -> String {
    let total = finite_nonnegative(seconds).floor() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn progress(elapsed: f32, duration: f32) -> f32 {
    let duration = finite_nonnegative(duration);
    if duration <= f32::EPSILON {
        0.0
    } else {
        clamp01(finite_nonnegative(elapsed) / duration)
    }
}

fn timeline_accent(theme: &WinUiTheme) -> Color {
    if theme.mode.is_high_contrast() {
        theme.colors.system_hotlight
    } else {
        theme.colors.accent_fill_default
    }
}

fn seek_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    played: f32,
    buffered: f32,
    enabled: bool,
) -> Shape {
    let width = size[0].max(0.0);
    let height = size[1].max(0.0);
    let thumb = 12.0;
    let track_height = 3.0;
    let track_y = (height - track_height) * 0.5;
    let travel = (width - thumb).max(0.0);
    let played_x = thumb * 0.5 + clamp01(played) * travel;
    let buffered_x = thumb * 0.5 + clamp01(buffered) * travel;
    let accent = if enabled {
        timeline_accent(theme)
    } else {
        theme.colors.accent_fill_disabled
    };
    let base = if theme.mode.is_high_contrast() {
        theme.colors.control_strong_fill_default.alpha(0.45)
    } else {
        theme.colors.control_alt_fill_quarternary
    };
    let buffered_color = if enabled {
        theme.colors.control_strong_fill_default.alpha(0.55)
    } else {
        theme.colors.control_strong_fill_disabled
    };
    let center_y = height * 0.5;

    let mut shape = Shape::new()
        .rounded_rect([0.0, track_y, width, track_height], 1.5, base)
        .rounded_rect(
            [0.0, track_y, buffered_x, track_height],
            1.5,
            buffered_color,
        )
        .rounded_rect([0.0, track_y, played_x, track_height], 1.5, accent);

    let thumb_fill = if enabled {
        theme.colors.control_solid_fill_default
    } else {
        theme.colors.control_fill_disabled
    };
    shape = shape
        .rounded_rect(
            [played_x - thumb * 0.5, center_y - thumb * 0.5, thumb, thumb],
            thumb * 0.5,
            theme.colors.control_stroke_default,
        )
        .rounded_rect(
            [played_x - 5.0, center_y - 5.0, 10.0, 10.0],
            5.0,
            thumb_fill,
        )
        .rounded_rect([played_x - 3.0, center_y - 3.0, 6.0, 6.0], 3.0, accent);
    shape
}

fn volume_shape(size: [f32; 2], theme: &WinUiTheme, volume: f32, enabled: bool) -> Shape {
    let width = size[0].max(0.0);
    let height = size[1].max(0.0);
    let thumb = 10.0;
    let track_height = 2.0;
    let y = (height - track_height) * 0.5;
    let travel = (width - thumb).max(0.0);
    let center_x = thumb * 0.5 + clamp01(volume) * travel;
    let center_y = height * 0.5;
    let accent = if enabled {
        timeline_accent(theme)
    } else {
        theme.colors.accent_fill_disabled
    };
    let track = if enabled {
        theme.colors.control_strong_fill_default.alpha(0.45)
    } else {
        theme.colors.control_strong_fill_disabled
    };
    Shape::new()
        .rounded_rect([0.0, y, width, track_height], 1.0, track)
        .rounded_rect([0.0, y, center_x, track_height], 1.0, accent)
        .rounded_rect(
            [center_x - thumb * 0.5, center_y - thumb * 0.5, thumb, thumb],
            thumb * 0.5,
            if enabled {
                theme.colors.control_solid_fill_default
            } else {
                theme.colors.control_fill_disabled
            },
        )
        .rounded_rect([center_x - 3.0, center_y - 3.0, 6.0, 6.0], 3.0, accent)
}

fn transport_button<S: 'static>(
    key: String,
    label: &'static str,
    icon: FluentIcon,
    theme: &WinUiTheme,
    size: f32,
    prominent: bool,
    enabled: bool,
    on_press: Option<Press<S>>,
) -> El {
    let radii = WinUiRadii::default();
    let state = if enabled {
        ControlState::Rest
    } else {
        ControlState::Disabled
    };
    let (rest, hover, pressed, disabled_fill) = if prominent {
        (
            theme.colors.accent_fill_default,
            theme.colors.accent_fill_secondary,
            theme.colors.accent_fill_tertiary,
            theme.colors.accent_fill_disabled,
        )
    } else {
        (
            theme.colors.subtle_fill_transparent,
            theme.colors.subtle_fill_secondary,
            theme.colors.subtle_fill_tertiary,
            theme.colors.subtle_fill_disabled,
        )
    };
    let foreground = if !enabled {
        if prominent {
            theme.colors.text_on_accent_disabled
        } else {
            theme.colors.text_disabled
        }
    } else if prominent {
        theme.colors.text_on_accent_primary
    } else {
        theme.colors.text_primary
    };
    let radius = if prominent { size * 0.5 } else { radii.control };

    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .size(size, size)
        .center()
        .radius(radius)
        .clip_rounded(radius)
        .hit()
        .focusable(enabled)
        .press_on_return()
        .cursor(Cursor::Pointer);
    button = if prominent {
        apply_control_state_instant(button, state, rest, hover, pressed, disabled_fill)
    } else {
        apply_control_state(button, state, rest, hover, pressed, disabled_fill)
    };
    if prominent {
        button = apply_interactive_elevation_border(
            button,
            accent_control_elevation_border(theme.mode, &theme.colors),
            1.0,
            Color::TRANSPARENT,
        );
    } else if theme.mode.is_high_contrast() {
        let stroke = if enabled {
            theme.colors.control_stroke_default
        } else {
            theme.colors.control_strong_stroke_disabled
        };
        button = button.border(1.0, stroke);
    }
    button = apply_focus_visual(button, theme, radius);
    if enabled {
        button = button.press_scale(0.96);
    }
    button = button.child(icon.el(if prominent { 16.0 } else { 14.0 }, foreground));
    if enabled && let Some(callback) = on_press {
        button = button.on_press(move |s: &mut S| callback(s));
    }
    button
}

fn drag_fraction(d: &Drag, thumb: f32) -> f32 {
    let travel = (d.w - thumb).max(1.0);
    clamp01((d.x - thumb * 0.5) / travel)
}

fn seek_control<S: 'static>(
    key: String,
    theme: &WinUiTheme,
    elapsed: f32,
    duration: f32,
    buffered: f32,
    enabled: bool,
    on_seek: Option<ValueChanged<S>>,
) -> El {
    let played = progress(elapsed, duration);
    let theme_copy = *theme;
    let visual =
        canvas_with(move |size, _scale| seek_shape(size, &theme_copy, played, buffered, enabled))
            .key(key_suffix(&key, "visual"))
            .w_full()
            .h_full()
            .a11y_hidden();

    let mut control = el()
        .key(key)
        .role("slider")
        .label("Seek")
        .range_value(f64::from(elapsed), 0.0, f64::from(duration))
        .range_step(1.0)
        .grow(1.0)
        .min_w(80.0)
        .h(24.0)
        .hit()
        .focusable(enabled)
        .cursor(Cursor::Pointer)
        .child(visual);
    control = apply_focus_visual(control, theme, WinUiRadii::default().slider_track);

    if enabled {
        if let Some(seek) = on_seek.clone() {
            control = control.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                if d.phase == Phase::Up && d.cancelled() {
                    return;
                }
                tx.instant();
                seek(s, drag_fraction(d, 12.0) * duration);
            });
        }
        if let Some(seek) = on_seek.clone() {
            control = control.on_key(move |s: &mut S, ev: &KeyEvent, _tx: &mut Tx| {
                let small = 5.0_f32.min(duration.max(1.0));
                let large = 30.0_f32.min(duration.max(1.0));
                let next = match ev.key {
                    Key::Left | Key::Down => Some((elapsed - small).max(0.0)),
                    Key::Right | Key::Up => Some((elapsed + small).min(duration)),
                    Key::PageDown => Some((elapsed - large).max(0.0)),
                    Key::PageUp => Some((elapsed + large).min(duration)),
                    Key::Home => Some(0.0),
                    Key::End => Some(duration),
                    _ => None,
                };
                if let Some(next) = next {
                    seek(s, next);
                    true
                } else {
                    false
                }
            });
        }
        if let Some(seek) = on_seek.clone() {
            control = control.on_step(move |s: &mut S, delta: i32, _tx: &mut Tx| {
                seek(s, (elapsed + delta as f32 * 5.0).clamp(0.0, duration));
            });
        }
        if let Some(seek) = on_seek.clone() {
            control = control.on_step_limit(move |s: &mut S, end: bool, _tx: &mut Tx| {
                seek(s, if end { duration } else { 0.0 });
            });
        }
        if let Some(seek) = on_seek {
            control = control.on_set_value(move |s: &mut S, next: f64, _tx: &mut Tx| {
                if next.is_finite() {
                    seek(s, (next as f32).clamp(0.0, duration));
                }
            });
        }
    }
    control.disabled(!enabled)
}

fn volume_control<S: 'static>(
    key: String,
    theme: &WinUiTheme,
    volume: f32,
    enabled: bool,
    on_change: Option<ValueChanged<S>>,
) -> El {
    let volume = clamp01(volume);
    let theme_copy = *theme;
    let visual = canvas_with(move |size, _scale| volume_shape(size, &theme_copy, volume, enabled))
        .key(key_suffix(&key, "visual"))
        .w_full()
        .h_full()
        .a11y_hidden();

    let mut control = el()
        .key(key)
        .role("slider")
        .label("Volume")
        .range_value(f64::from(volume), 0.0, 1.0)
        .range_step(0.05)
        .size(100.0, 18.0)
        .hit()
        .focusable(enabled)
        .cursor(Cursor::Pointer)
        .child(visual);
    control = apply_focus_visual(control, theme, WinUiRadii::default().slider_track);

    if enabled {
        if let Some(change) = on_change.clone() {
            control = control.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                if d.phase == Phase::Up && d.cancelled() {
                    return;
                }
                tx.instant();
                change(s, drag_fraction(d, 10.0));
            });
        }
        if let Some(change) = on_change.clone() {
            control = control.on_key(move |s: &mut S, ev: &KeyEvent, _tx: &mut Tx| {
                let next = match ev.key {
                    Key::Left | Key::Down => Some(clamp01(volume - 0.05)),
                    Key::Right | Key::Up => Some(clamp01(volume + 0.05)),
                    Key::Home => Some(0.0),
                    Key::End => Some(1.0),
                    _ => None,
                };
                if let Some(next) = next {
                    change(s, next);
                    true
                } else {
                    false
                }
            });
        }
        if let Some(change) = on_change.clone() {
            control = control.on_step(move |s: &mut S, delta: i32, _tx: &mut Tx| {
                change(s, clamp01(volume + delta as f32 * 0.05));
            });
        }
        if let Some(change) = on_change.clone() {
            control = control.on_step_limit(move |s: &mut S, end: bool, _tx: &mut Tx| {
                change(s, if end { 1.0 } else { 0.0 });
            });
        }
        if let Some(change) = on_change {
            control = control.on_set_value(move |s: &mut S, next: f64, _tx: &mut Tx| {
                if next.is_finite() {
                    change(s, clamp01(next as f32));
                }
            });
        }
    }
    control.disabled(!enabled)
}

/// Windows 11 WinUI 3 media transport bar.
///
/// Values are controlled by application state: the gallery/player owns playback position,
/// duration, buffering, volume, mute, and playback status, while this control reports user intent
/// through callbacks. `on_seek` and `on_volume_change` values are seconds and a 0..1 fraction
/// respectively.
pub struct MediaTransportControls<S> {
    key: String,
    elapsed: f32,
    duration: f32,
    buffered_seconds: Option<f32>,
    buffered_fraction: Option<f32>,
    buffered_input: Option<BufferedInput>,
    playing: bool,
    muted: bool,
    volume: f32,
    width: Option<f32>,
    disabled: bool,
    show_volume: bool,
    show_stop: bool,
    on_play_pause: Option<Press<S>>,
    on_previous: Option<Press<S>>,
    on_next: Option<Press<S>>,
    on_stop: Option<Press<S>>,
    on_toggle_mute: Option<Press<S>>,
    on_volume_change: Option<ValueChanged<S>>,
    on_seek: Option<ValueChanged<S>>,
    on_fullscreen: Option<Press<S>>,
    on_more: Option<Press<S>>,
}

impl<S: 'static> MediaTransportControls<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            elapsed: 0.0,
            duration: 0.0,
            buffered_seconds: None,
            buffered_fraction: None,
            buffered_input: None,
            playing: false,
            muted: false,
            volume: 1.0,
            width: None,
            disabled: false,
            show_volume: true,
            show_stop: true,
            on_play_pause: None,
            on_previous: None,
            on_next: None,
            on_stop: None,
            on_toggle_mute: None,
            on_volume_change: None,
            on_seek: None,
            on_fullscreen: None,
            on_more: None,
        }
    }

    pub fn elapsed(mut self, seconds: f32) -> Self {
        self.elapsed = finite_nonnegative(seconds);
        self
    }

    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = finite_nonnegative(seconds);
        self
    }

    /// Sets the buffered position in seconds, clamped against the final duration during build.
    pub fn buffered(mut self, seconds: f32) -> Self {
        self.buffered_seconds = Some(finite_nonnegative(seconds));
        self.buffered_input = Some(BufferedInput::Seconds);
        self
    }

    /// Sets the buffered position directly as a 0..1 fraction of the seek track.
    pub fn buffered_fraction(mut self, fraction: f32) -> Self {
        self.buffered_fraction = Some(clamp01(fraction));
        self.buffered_input = Some(BufferedInput::Fraction);
        self
    }

    pub(crate) fn effective_buffered_fraction(&self) -> f32 {
        match self.buffered_input {
            Some(BufferedInput::Seconds) => {
                let duration = finite_nonnegative(self.duration);
                let seconds = self.buffered_seconds.unwrap_or(0.0);
                if duration > f32::EPSILON {
                    clamp01(seconds / duration)
                } else {
                    0.0
                }
            }
            Some(BufferedInput::Fraction) => self.buffered_fraction.unwrap_or(0.0),
            None => 0.0,
        }
    }

    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    pub fn muted(mut self, muted: bool) -> Self {
        self.muted = muted;
        self
    }

    pub fn volume(mut self, volume: f32) -> Self {
        self.volume = clamp01(volume);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn full_width(mut self) -> Self {
        self.width = None;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn show_volume(mut self, show: bool) -> Self {
        self.show_volume = show;
        self
    }

    pub fn show_stop(mut self, show: bool) -> Self {
        self.show_stop = show;
        self
    }

    pub fn on_play_pause(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_play_pause = Some(Rc::new(f));
        self
    }

    pub fn on_previous(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_previous = Some(Rc::new(f));
        self
    }

    pub fn on_next(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_next = Some(Rc::new(f));
        self
    }

    pub fn on_stop(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_stop = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_mute(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_mute = Some(Rc::new(f));
        self
    }

    pub fn on_volume_change(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_volume_change = Some(Rc::new(f));
        self
    }

    pub fn on_seek(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_seek = Some(Rc::new(f));
        self
    }

    pub fn on_fullscreen(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_fullscreen = Some(Rc::new(f));
        self
    }

    pub fn on_more(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_more = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let duration = finite_nonnegative(self.duration);
        let elapsed = finite_nonnegative(self.elapsed);
        let elapsed = if duration > f32::EPSILON {
            elapsed.min(duration)
        } else {
            elapsed
        };
        let enabled = !self.disabled;
        let typeface = theme.typeface();
        let timestamp_color = if enabled {
            theme.colors.text_secondary
        } else {
            theme.colors.text_disabled
        };

        let elapsed_text = text(format_media_time(elapsed))
            .font(typeface.mono_caption)
            .color(timestamp_color)
            .align(Align::End)
            .w(44.0)
            .key(key_suffix(&self.key, "elapsed"))
            .a11y_hidden();
        let duration_text = text(format_media_time(duration))
            .font(typeface.mono_caption)
            .color(timestamp_color)
            .w(44.0)
            .key(key_suffix(&self.key, "duration"))
            .a11y_hidden();
        let seek = seek_control(
            key_suffix(&self.key, "seek"),
            theme,
            elapsed,
            duration,
            self.effective_buffered_fraction(),
            enabled,
            self.on_seek.clone(),
        );
        let timeline = row()
            .key(key_suffix(&self.key, "timeline"))
            .h(24.0)
            .center_y()
            .gap(8.0)
            .children([elapsed_text, seek, duration_text]);

        let mute_icon = if self.muted || self.volume <= f32::EPSILON {
            FluentIcon::Mute
        } else {
            FluentIcon::Volume
        };
        let mute = transport_button(
            key_suffix(&self.key, "mute"),
            if self.muted { "Unmute" } else { "Mute" },
            mute_icon,
            theme,
            40.0,
            false,
            enabled,
            self.on_toggle_mute.clone(),
        );
        let mut left_children = vec![mute];
        if self.show_volume {
            left_children.push(volume_control(
                key_suffix(&self.key, "volume"),
                theme,
                self.volume,
                enabled,
                self.on_volume_change.clone(),
            ));
        }
        let left = row()
            .key(key_suffix(&self.key, "left-controls"))
            .grow(1.0)
            .min_w(0.0)
            .center_y()
            .gap(4.0)
            .children(left_children);

        let previous = transport_button(
            key_suffix(&self.key, "previous"),
            "Previous",
            FluentIcon::Previous,
            theme,
            40.0,
            false,
            enabled,
            self.on_previous.clone(),
        );
        let play_pause = transport_button(
            key_suffix(&self.key, "play-pause"),
            if self.playing { "Pause" } else { "Play" },
            if self.playing {
                FluentIcon::Pause
            } else {
                FluentIcon::Play
            },
            theme,
            40.0,
            true,
            enabled,
            self.on_play_pause.clone(),
        );
        let next = transport_button(
            key_suffix(&self.key, "next"),
            "Next",
            FluentIcon::Next,
            theme,
            40.0,
            false,
            enabled,
            self.on_next.clone(),
        );
        let mut center_children = vec![previous, play_pause, next];
        if self.show_stop {
            center_children.push(transport_button(
                key_suffix(&self.key, "stop"),
                "Stop",
                FluentIcon::Stop,
                theme,
                40.0,
                false,
                enabled,
                self.on_stop.clone(),
            ));
        }
        let center = row()
            .key(key_suffix(&self.key, "transport-buttons"))
            .center_y()
            .gap(6.0)
            .children(center_children);

        let fullscreen = transport_button(
            key_suffix(&self.key, "fullscreen"),
            "Full screen",
            FluentIcon::FullScreen,
            theme,
            40.0,
            false,
            enabled,
            self.on_fullscreen.clone(),
        );
        let more = transport_button(
            key_suffix(&self.key, "more"),
            "More options",
            FluentIcon::More,
            theme,
            40.0,
            false,
            enabled,
            self.on_more.clone(),
        );
        let right = row()
            .key(key_suffix(&self.key, "right-controls"))
            .grow(1.0)
            .min_w(0.0)
            .center_y()
            .gap(4.0)
            .justify_end()
            .children([fullscreen, more]);

        let controls = row()
            .key(key_suffix(&self.key, "controls"))
            .h(40.0)
            .center_y()
            .children([left, center, right]);

        let content = col().w_full().gap(8.0).children([timeline, controls]);
        let mut root = surface_flyout(theme)
            .key(self.key)
            .role("group")
            .label("Media transport controls")
            .px(12.0)
            .py(8.0)
            .child(content);
        if let Some(width) = self.width.and_then(finite_positive) {
            root = root.w(width);
        } else {
            root = root.w_full().min_w(296.0).max_w(720.0);
        }
        root.disabled(self.disabled)
    }
}

fn finite_positive(value: f32) -> Option<f32> {
    (value.is_finite() && value > 0.0).then_some(value)
}
