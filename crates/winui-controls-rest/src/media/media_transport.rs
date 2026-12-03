//! WinUI 3 media transport controls: acrylic command surface, seek timeline, transport buttons,
//! volume control, fullscreen, and overflow affordances.

use std::rc::Rc;

use rune::{
    Align, Color, Cursor, Drag, El, Key, KeyEvent, Phase, Shape, Side, Tx, canvas_with, col, el,
    row, spacer, text,
};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::{apply_control_state, apply_focus_visual, surface_flyout};
use winui_controls_core::{ControlState, OverlayLayer};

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

/// MediaSlider metrics match the Slider control: a 4 px `ControlStrongFillColorDefault`
/// track (radius 2) with an `AccentFillColorDefault` played segment, and a thumb whose
/// layout box is 18 px wide — a 22 px solid circle carrying a ~10 px accent inner disc
/// (the Slider's 12 px ellipse at its 0.86 rest scale). The thumb's hover/pressed inner
/// scale animation is a documented gap: the canvas cannot observe interaction state.
pub(crate) fn seek_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    played: f32,
    buffered: f32,
    enabled: bool,
) -> Shape {
    let metrics = WinUiMetrics::default();
    let width = size[0].max(0.0);
    let height = size[1].max(0.0);
    let thumb = metrics.slider_thumb_width;
    let track_height = metrics.slider_track_height;
    let track_radius = track_height * 0.5;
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
        theme.colors.control_strong_fill_default
    };
    // Buffered media has no Slider analog; keep it as a stronger tint of the resting
    // track so played/buffered/base stay distinguishable.
    let buffered_color = if enabled {
        theme.colors.control_strong_fill_default.alpha(0.55)
    } else {
        theme.colors.control_strong_fill_disabled
    };
    let center_y = height * 0.5;

    let shape = Shape::new()
        .rounded_rect([0.0, track_y, width, track_height], track_radius, base)
        .rounded_rect(
            [0.0, track_y, buffered_x, track_height],
            track_radius,
            buffered_color,
        )
        .rounded_rect([0.0, track_y, played_x, track_height], track_radius, accent);

    let thumb_fill = if enabled {
        theme.colors.control_solid_fill_default
    } else {
        theme.colors.control_fill_disabled
    };
    thumb_shape(
        shape,
        played_x,
        center_y,
        theme.colors.control_stroke_default,
        thumb_fill,
        accent,
    )
}

/// Paints the shared media-slider thumb onto `shape`: a 22 x 22 solid circle carrying a
/// one-dip control-stroke ring and the ~10 px accent inner disc (the Slider's 12 px ellipse
/// at its 0.86 rest scale).
///
/// The ring is a full circle of radius 11 in the stroke color with the solid fill inset as a
/// true concentric circle of radius 10 — one dip inside the ring's outer edge, exactly where
/// a XAML `BorderThickness="1"` stroke ends. Both are rounded-rect primitives with radius
/// equal to half their size, so each edge rasterizes through Rune's analytic coverage and the
/// shared contour at radius 10 antialiases as one continuous boundary: the ring keeps a
/// uniform one-dip width at every angle and every device scale. The previous composition
/// painted the fill over the ring's own 22 x 22 bounds with a corner radius of 10, which is
/// not a concentric circle: it covered the ring at the cardinal points and left crescents of
/// stroke showing only near the corner diagonals.
fn thumb_shape(
    shape: Shape,
    center_x: f32,
    center_y: f32,
    stroke: Color,
    fill: Color,
    accent: Color,
) -> Shape {
    shape
        .rounded_rect([center_x - 11.0, center_y - 11.0, 22.0, 22.0], 11.0, stroke)
        .rounded_rect([center_x - 10.0, center_y - 10.0, 20.0, 20.0], 10.0, fill)
        .rounded_rect([center_x - 5.15, center_y - 5.15, 10.3, 10.3], 5.15, accent)
}

pub(crate) fn volume_shape(
    size: [f32; 2],
    theme: &WinUiTheme,
    volume: f32,
    enabled: bool,
) -> Shape {
    let metrics = WinUiMetrics::default();
    let width = size[0].max(0.0);
    let height = size[1].max(0.0);
    let thumb = metrics.slider_thumb_width;
    let track_height = metrics.slider_track_height;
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
        theme.colors.control_strong_fill_default
    } else {
        theme.colors.control_strong_fill_disabled
    };
    let thumb_fill = if enabled {
        theme.colors.control_solid_fill_default
    } else {
        theme.colors.control_fill_disabled
    };
    let shape = Shape::new()
        .rounded_rect([0.0, y, width, track_height], track_height * 0.5, track)
        .rounded_rect([0.0, y, center_x, track_height], track_height * 0.5, accent);
    thumb_shape(
        shape,
        center_x,
        center_y,
        theme.colors.control_stroke_default,
        thumb_fill,
        accent,
    )
}

fn transport_button<S: 'static>(
    key: String,
    label: &'static str,
    icon: FluentIcon,
    theme: &WinUiTheme,
    enabled: bool,
    on_press: Option<Press<S>>,
) -> El {
    let radii = WinUiRadii::default();
    let state = if enabled {
        ControlState::Rest
    } else {
        ControlState::Disabled
    };
    // MediaTransportControls buttons are plain 40 x 40 subtle AppBarButtons in the shipped
    // template; the accent-filled treatment belongs to standalone transport UIs, not MTC.
    let (rest, hover, pressed, disabled_fill) = (
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_disabled,
    );
    let foreground = if enabled {
        theme.colors.text_primary
    } else {
        theme.colors.text_disabled
    };
    let radius = radii.control;

    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .size(40.0, 40.0)
        .center()
        .radius(radius)
        .clip_rounded(radius)
        .hit()
        .focusable(enabled)
        .press_on_return()
        .cursor(Cursor::Pointer);
    button = apply_control_state(button, state, rest, hover, pressed, disabled_fill);
    if theme.mode.is_high_contrast() {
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
    button = button.child(icon.el(16.0, foreground));
    if enabled && let Some(callback) = on_press {
        button = button.on_press(move |s: &mut S| callback(s));
    }
    button
}

/// Slider-parity drag math: on press-down the grab offset between the pointer and the
/// thumb center is stored in `d.data`; when the press lands inside the thumb's hit half,
/// the value does not jump — the thumb just follows the pointer delta.
fn fraction_from_drag(d: &Drag, thumb: f32) -> f32 {
    let travel = (d.w - thumb).max(1.0);
    clamp01((d.x - d.data - thumb * 0.5) / travel)
}

fn thumb_center_x(d: &Drag, thumb: f32, fraction: f32) -> f32 {
    thumb * 0.5 + fraction * (d.w - thumb).max(0.0)
}

fn prepare_drag_grab(d: &mut Drag, thumb: f32, fraction: f32) -> bool {
    let center = thumb_center_x(d, thumb, fraction);
    if (d.x - center).abs() <= thumb * 0.5 {
        d.data = d.x - center;
        false
    } else {
        d.data = 0.0;
        true
    }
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
        .h(32.0)
        .hit()
        .focusable(enabled)
        .cursor(Cursor::Pointer)
        .child(visual);
    control = apply_focus_visual(control, theme, WinUiRadii::default().slider_track);

    if enabled {
        if let Some(seek) = on_seek.clone() {
            let played_now = played;
            control = control.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                if d.cancelled() {
                    return;
                }
                if d.phase == Phase::Down {
                    if !prepare_drag_grab(d, 18.0, played_now) {
                        tx.live_only();
                        return;
                    }
                }
                tx.instant();
                seek(s, fraction_from_drag(d, 18.0) * duration);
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
    size: Option<(f32, f32)>,
    on_change: Option<ValueChanged<S>>,
) -> El {
    let volume = clamp01(volume);
    let theme_copy = *theme;
    let visual =
        canvas_with(move |size_px, _scale| volume_shape(size_px, &theme_copy, volume, enabled))
            .key(key_suffix(&key, "visual"))
            .w_full()
            .h_full()
            .a11y_hidden();

    let (w, h) = size.unwrap_or((100.0, 32.0));
    let mut control = el()
        .key(key)
        .role("slider")
        .label("Volume")
        .range_value(f64::from(volume), 0.0, 1.0)
        .range_step(0.05)
        .size(w, h)
        .hit()
        .focusable(enabled)
        .cursor(Cursor::Pointer)
        .child(visual);
    control = apply_focus_visual(control, theme, WinUiRadii::default().slider_track);

    if enabled {
        if let Some(change) = on_change.clone() {
            let volume_now = volume;
            control = control.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                if d.cancelled() {
                    return;
                }
                if d.phase == Phase::Down && !prepare_drag_grab(d, 18.0, volume_now) {
                    tx.live_only();
                    return;
                }
                tx.instant();
                change(s, fraction_from_drag(d, 18.0));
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
    volume_open: bool,
    on_play_pause: Option<Press<S>>,
    on_previous: Option<Press<S>>,
    on_next: Option<Press<S>>,
    on_stop: Option<Press<S>>,
    on_toggle_mute: Option<Press<S>>,
    on_volume_change: Option<ValueChanged<S>>,
    on_seek: Option<ValueChanged<S>>,
    on_fullscreen: Option<Press<S>>,
    on_more: Option<Press<S>>,
    on_toggle_volume_flyout: Option<Press<S>>,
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
            volume_open: false,
            on_play_pause: None,
            on_previous: None,
            on_next: None,
            on_stop: None,
            on_toggle_mute: None,
            on_volume_change: None,
            on_seek: None,
            on_fullscreen: None,
            on_more: None,
            on_toggle_volume_flyout: None,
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

    /// Whether the native volume flyout (anchored above the mute button) is open. Only
    /// takes effect in [`Self::build_with_overlays`]; `build` has no overlay layer.
    pub fn volume_open(mut self, open: bool) -> Self {
        self.volume_open = open;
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

    /// Called when the mute/volume button is pressed in overlay mode — the native
    /// `VolumeMuteButton` opens `VolumeFlyout` rather than toggling mute directly.
    pub fn on_toggle_volume_flyout(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle_volume_flyout = Some(Rc::new(f));
        self
    }

    /// Builds without an overlay layer: the volume slider renders inline as a fallback.
    /// Prefer [`Self::build_with_overlays`] for the native volume-flyout interaction.
    pub fn build(self, theme: &WinUiTheme) -> El {
        self.build_inner(theme, None)
    }

    /// Builds with the native `VolumeFlyout`: the command bar shows only the mute button,
    /// and pressing it opens an acrylic flyout with a mute toggle, a 190x32 slider, and a
    /// percentage readout (MediaTransportControlsSliderWidth/Height, VolumeValue TextBlock).
    pub fn build_with_overlays(self, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
        self.build_inner(theme, Some(overlays))
    }

    fn build_inner(self, theme: &WinUiTheme, overlays: Option<&mut OverlayLayer>) -> El {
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

        // Native timeline block (DefaultMediaTransportControlsStyle): a 32 px ProgressSlider
        // row (Margin 7,2,7,1) above a separate 16 px TimeTextGrid row (Margin 7,0,7,2) that
        // shows elapsed time left and remaining time right in CaptionTextBlockStyle.
        let elapsed_text = text(format_media_time(elapsed))
            .font(typeface.caption)
            .color(timestamp_color)
            .key(key_suffix(&self.key, "elapsed"))
            .a11y_hidden();
        let remaining_seconds = (duration - elapsed).max(0.0);
        let remaining_text = text(format_media_time(remaining_seconds))
            .font(typeface.caption)
            .color(timestamp_color)
            .key(key_suffix(&self.key, "remaining"))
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
        let seek_row = row()
            .key(key_suffix(&self.key, "seek-row"))
            .w_full()
            .h(32.0)
            .px(7.0)
            .mt(2.0)
            .mb(1.0)
            .child(seek);
        let time_row = row()
            .key(key_suffix(&self.key, "time-text"))
            .w_full()
            .h(16.0)
            .px(7.0)
            .mb(2.0)
            .center_y()
            .child(elapsed_text)
            .child(spacer())
            .child(remaining_text);

        let mute_icon = if self.muted || self.volume <= f32::EPSILON {
            FluentIcon::Mute
        } else {
            FluentIcon::Volume
        };
        // In the native template the VolumeMuteButton's press opens VolumeFlyout (mute is
        // toggled by the AudioMuteButton inside the flyout). Without an overlay layer we
        // keep the previous inline-volume fallback where the button toggles mute directly.
        let mut mute_press = self.on_toggle_mute.clone();
        if overlays.is_some() {
            mute_press = self.on_toggle_volume_flyout.clone().or(mute_press);
        }
        let mute = transport_button(
            key_suffix(&self.key, "mute"),
            if self.muted { "Unmute" } else { "Mute" },
            mute_icon,
            theme,
            enabled,
            mute_press,
        );
        // Native order inside MediaControlsCommandBar's PrimaryCommands: the mute/volume
        // button leads, then Stop/Previous/PlayPause/Next in template order.
        let mut command_children = vec![mute];
        if self.show_volume && overlays.is_none() {
            command_children.push(volume_control(
                key_suffix(&self.key, "volume"),
                theme,
                self.volume,
                enabled,
                None,
                self.on_volume_change.clone(),
            ));
        }
        if self.show_stop {
            command_children.push(transport_button(
                key_suffix(&self.key, "stop"),
                "Stop",
                FluentIcon::Stop,
                theme,
                enabled,
                self.on_stop.clone(),
            ));
        }
        command_children.push(transport_button(
            key_suffix(&self.key, "previous"),
            "Previous",
            FluentIcon::Previous,
            theme,
            enabled,
            self.on_previous.clone(),
        ));
        command_children.push(transport_button(
            key_suffix(&self.key, "play-pause"),
            if self.playing { "Pause" } else { "Play" },
            if self.playing {
                FluentIcon::Pause
            } else {
                FluentIcon::Play
            },
            theme,
            enabled,
            self.on_play_pause.clone(),
        ));
        command_children.push(transport_button(
            key_suffix(&self.key, "next"),
            "Next",
            FluentIcon::Next,
            theme,
            enabled,
            self.on_next.clone(),
        ));
        command_children.push(spacer());
        command_children.push(transport_button(
            key_suffix(&self.key, "fullscreen"),
            "Full screen",
            FluentIcon::FullScreen,
            theme,
            enabled,
            self.on_fullscreen.clone(),
        ));
        command_children.push(transport_button(
            key_suffix(&self.key, "more"),
            "More options",
            FluentIcon::More,
            theme,
            enabled,
            self.on_more.clone(),
        ));

        // MediaControlsCommandBar: Margin 0,3 with a local AppBarThemeCompactHeight=40
        // override, so the row is exactly 40 px inside a 48 px-standard CommandBar.
        let command_bar = row()
            .key(key_suffix(&self.key, "command-bar"))
            .w_full()
            .h(40.0)
            .mt(3.0)
            .mb(3.0)
            .px(4.0)
            .center_y()
            .children(command_children);

        let panel = col()
            .w_full()
            .child(seek_row)
            .child(time_row)
            .child(command_bar);
        let mute_key = key_suffix(&self.key, "mute");
        let mut root = surface_flyout(theme)
            .key(self.key.clone())
            .role("group")
            .label("Media transport controls")
            .child(panel);
        if let Some(width) = self.width.and_then(finite_positive) {
            root = root.w(width);
        } else {
            root = root.w_full().min_w(296.0).max_w(720.0);
        }

        // VolumeFlyout: acrylic presenter (OverlayCornerRadius, no padding) holding a
        // horizontal StackPanel with Padding="3,11" — AudioMuteButton, the 190x32
        // VolumeSlider (Margin 12,0,8,0), and the 24 px VolumeValue caption
        // (Margin 8,0,16,0, TextFillColorPrimary, right-aligned).
        if self.volume_open
            && self.show_volume
            && !self.disabled
            && let Some(layer) = overlays
        {
            if let Some(toggle) = self.on_toggle_volume_flyout.clone() {
                layer.push(
                    el().key(key_suffix(&self.key, "volume-dismiss"))
                        .absolute(0.0, 0.0)
                        .w_full()
                        .h_full()
                        .fill(Color::TRANSPARENT)
                        .hit()
                        .press_focuses_below()
                        .hover_passes_below()
                        .wheel_dismiss_below(true)
                        .a11y_hidden()
                        .on_press(move |s: &mut S| toggle(s)),
                );
            }
            let audio_mute = transport_button(
                key_suffix(&self.key, "audio-mute"),
                if self.muted { "Unmute" } else { "Mute" },
                mute_icon,
                theme,
                enabled,
                self.on_toggle_mute.clone(),
            );
            let slider = volume_control(
                key_suffix(&self.key, "volume-flyout-slider"),
                theme,
                self.volume,
                enabled,
                Some((190.0, 32.0)),
                self.on_volume_change.clone(),
            )
            .ml(12.0)
            .mr(8.0);
            let percent = (clamp01(self.volume) * 100.0).round() as u32;
            let value = text(percent.to_string())
                .font(theme.typeface().caption)
                .color(if enabled {
                    theme.colors.text_primary
                } else {
                    theme.colors.text_disabled
                })
                .align(Align::End)
                .w(24.0)
                .ml(8.0)
                .mr(16.0)
                .a11y_hidden();
            layer.push(
                surface_flyout(theme)
                    .key(key_suffix(&self.key, "volume-flyout"))
                    .hit()
                    .on_press(|_: &mut S| {})
                    .child(
                        row()
                            .pt(11.0)
                            .pb(11.0)
                            .pl(3.0)
                            .pr(3.0)
                            .center_y()
                            .child(audio_mute)
                            .child(slider)
                            .child(value),
                    )
                    .anchored_fit(mute_key, Side::Top, Align::Start, 0.0)
                    .anchored_round(),
            );
        }
        root.disabled(self.disabled)
    }
}

fn finite_positive(value: f32) -> Option<f32> {
    (value.is_finite() && value > 0.0).then_some(value)
}
