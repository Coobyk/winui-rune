use std::rc::Rc;

use rune::color::{srgb_decode, srgb_encode};
use rune::{Color, Cursor, Drag, El, LineCap, Shape, canvas_with, col, el, row, text};
use winui_tokens::{WinUiRadii, WinUiTheme, WinUiType};

use crate::ControlState;
use crate::primitives::apply_focus_visual;

use super::shared::{
    body_text, clamp01, effective_state, is_disabled, key_suffix, normal_text_color,
};

/// HSV + alpha state owned by a WinUI color picker.
///
/// `hue` is degrees in `0..360`; `sat`, `val`, and `alpha` are normalized `0..=1`.
/// RGB conversion uses sRGB channel semantics, while Rune [`Color`] values are linear sRGB.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ColorPickerState {
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
    pub alpha: f32,
}

impl ColorPickerState {
    pub fn new(hue: f32, sat: f32, val: f32, alpha: f32) -> Self {
        Self {
            hue: if hue.is_finite() {
                hue.rem_euclid(360.0)
            } else {
                0.0
            },
            sat: clamp01(sat),
            val: clamp01(val),
            alpha: clamp01(alpha),
        }
    }

    pub fn from_srgb(rgb: [f32; 3], alpha: f32) -> Self {
        let [r, g, b] = rgb.map(clamp01);
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let hue = if delta <= f32::EPSILON {
            0.0
        } else if max == r {
            60.0 * ((g - b) / delta).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        let sat = if max <= f32::EPSILON {
            0.0
        } else {
            delta / max
        };
        Self::new(hue, sat, max, alpha)
    }

    pub fn to_srgb(self) -> [f32; 3] {
        let h = self.hue.rem_euclid(360.0) / 60.0;
        let c = self.val * self.sat;
        let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
        let m = self.val - c;
        let (r, g, b) = match h.floor() as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        [r + m, g + m, b + m].map(clamp01)
    }

    pub fn from_rgb8(rgb: [u8; 3], alpha: f32) -> Self {
        Self::from_srgb(rgb.map(|c| f32::from(c) / 255.0), alpha)
    }

    pub fn to_rgb8(self) -> [u8; 3] {
        self.to_srgb().map(|c| (c * 255.0).round() as u8)
    }

    pub fn from_color(color: Color) -> Self {
        Self::from_srgb(
            [color.r, color.g, color.b].map(|c| srgb_encode(clamp01(c))),
            color.a,
        )
    }

    pub fn to_color(self) -> Color {
        let [r, g, b] = self.to_srgb().map(srgb_decode);
        Color {
            r,
            g,
            b,
            a: self.alpha,
        }
    }

    /// Parses `#RGB`, `#RRGGBB`, or `#RRGGBBAA`; the hash is optional and case-insensitive.
    pub fn from_hex(hex: &str) -> Option<Self> {
        let raw = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
        if !raw.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let pair = |i: usize| u8::from_str_radix(raw.get(i..i + 2)?, 16).ok();
        let digit = |i: usize| u8::from_str_radix(raw.get(i..i + 1)?, 16).ok();
        let (rgb, alpha) = match raw.len() {
            3 => ([digit(0)? * 17, digit(1)? * 17, digit(2)? * 17], 1.0),
            6 => ([pair(0)?, pair(2)?, pair(4)?], 1.0),
            8 => ([pair(0)?, pair(2)?, pair(4)?], f32::from(pair(6)?) / 255.0),
            _ => return None,
        };
        Some(Self::from_rgb8(rgb, alpha))
    }

    /// Uppercase `#RRGGBB`, matching WinUI's hex readout.
    pub fn hex(self) -> String {
        let [r, g, b] = self.to_rgb8();
        format!("#{r:02X}{g:02X}{b:02X}")
    }

    pub fn hex_alpha(self) -> String {
        let [r, g, b] = self.to_rgb8();
        format!(
            "#{r:02X}{g:02X}{b:02X}{:02X}",
            (self.alpha * 255.0).round() as u8
        )
    }
}

fn hsv_color(hue: f32, sat: f32, val: f32) -> Color {
    ColorPickerState::new(hue, sat, val, 1.0).to_color()
}

fn circle_points(cx: f32, cy: f32, radius: f32, count: usize) -> Vec<[f32; 2]> {
    (0..count)
        .map(|i| {
            let a = i as f32 / count as f32 * std::f32::consts::TAU;
            [cx + radius * a.cos(), cy + radius * a.sin()]
        })
        .collect()
}

fn spectrum_shape(size: [f32; 2], state: ColorPickerState) -> Shape {
    let (w, h) = (size[0].max(1.0), size[1].max(1.0));
    let cells = 24usize;
    let mut points = Vec::with_capacity(cells * cells * 6);
    let mut colors = Vec::with_capacity(cells * cells * 2);
    for y in 0..cells {
        for x in 0..cells {
            let x0 = x as f32 / cells as f32 * w;
            let x1 = (x + 1) as f32 / cells as f32 * w;
            let y0 = y as f32 / cells as f32 * h;
            let y1 = (y + 1) as f32 / cells as f32 * h;
            let hue = (x as f32 + 0.5) / cells as f32 * 360.0;
            let sat = 1.0 - (y as f32 + 0.5) / cells as f32;
            let color = hsv_color(hue, sat, 1.0);
            points.extend([[x0, y0], [x1, y0], [x1, y1], [x0, y0], [x1, y1], [x0, y1]]);
            colors.extend([color, color]);
        }
    }
    let mut shape = Shape::new().triangles(points, colors);
    let cx = clamp01(state.hue / 360.0) * w;
    let cy = (1.0 - state.sat) * h;
    shape = shape.stroke_with(
        circle_points(cx, cy, 7.0, 32),
        true,
        4.0,
        LineCap::Round,
        Color::BLACK.alpha(0.72),
    );
    shape.stroke_with(
        circle_points(cx, cy, 7.0, 32),
        true,
        2.0,
        LineCap::Round,
        Color::WHITE,
    )
}

fn gradient_slider_shape(size: [f32; 2], colors: (Color, Color), fraction: f32) -> Shape {
    let (w, h) = (size[0].max(1.0), size[1].max(1.0));
    let segments = 64usize;
    let mut points = Vec::with_capacity(segments * 6);
    let mut tri_colors = Vec::with_capacity(segments * 2);
    for i in 0..segments {
        let x0 = i as f32 / segments as f32 * w;
        let x1 = (i + 1) as f32 / segments as f32 * w;
        let color = colors.0.mix(colors.1, (i as f32 + 0.5) / segments as f32);
        points.extend([[x0, 0.0], [x1, 0.0], [x1, h], [x0, 0.0], [x1, h], [x0, h]]);
        tri_colors.extend([color, color]);
    }
    let mut shape = Shape::new().triangles(points, tri_colors);
    let cx = clamp01(fraction) * w;
    shape = shape.stroke_with(
        circle_points(cx, h * 0.5, h * 0.42, 28),
        true,
        3.0,
        LineCap::Round,
        Color::BLACK.alpha(0.7),
    );
    shape.stroke_with(
        circle_points(cx, h * 0.5, h * 0.42, 28),
        true,
        1.5,
        LineCap::Round,
        Color::WHITE,
    )
}

fn drag_x_fraction(d: &Drag) -> f32 {
    clamp01(d.x / d.w.max(1.0))
}

/// WinUI `ColorPicker` with a hue/saturation spectrum, value slider, optional alpha slider,
/// color preview strip, and uppercase hex pill.
pub struct ColorPicker<S> {
    key: String,
    state_value: ColorPickerState,
    header: Option<String>,
    spectrum_size: f32,
    alpha_slider: bool,
    disabled: bool,
    visual_state: ControlState,
    on_change: Option<Rc<dyn Fn(&mut S, ColorPickerState) + 'static>>,
}

impl<S: 'static> ColorPicker<S> {
    pub fn new(key: impl Into<String>, state: ColorPickerState) -> Self {
        Self {
            key: key.into(),
            state_value: state,
            header: None,
            spectrum_size: 252.0,
            alpha_slider: false,
            disabled: false,
            visual_state: ControlState::Rest,
            on_change: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    pub fn spectrum_size(mut self, size: f32) -> Self {
        self.spectrum_size = size.max(96.0);
        self
    }

    pub fn alpha_slider(mut self, show: bool) -> Self {
        self.alpha_slider = show;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, ColorPickerState) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let radii = WinUiRadii::default();
        let visual_state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(visual_state);
        let state = self.state_value;
        let spectrum_size = self.spectrum_size;

        let mut spectrum = canvas_with(move |size, _| spectrum_shape(size, state))
            .key(key_suffix(&self.key, "spectrum"))
            .size(spectrum_size, spectrum_size)
            .radius(radii.control)
            .clip_rounded(radii.control)
            .hit()
            .cursor(Cursor::Pointer)
            .a11y_hidden();
        if !disabled {
            if let Some(change) = self.on_change.clone() {
                spectrum = spectrum.on_drag(move |s: &mut S, d: &mut Drag, _| {
                    if d.cancelled() {
                        return;
                    }
                    change(
                        s,
                        ColorPickerState::new(
                            drag_x_fraction(d) * 360.0,
                            1.0 - clamp01(d.y / d.h.max(1.0)),
                            state.val,
                            state.alpha,
                        ),
                    );
                });
            }
        }

        let preview = el()
            .key(key_suffix(&self.key, "preview"))
            .w(40.0)
            .h(spectrum_size)
            .radius(radii.control)
            .fill(state.to_color())
            .border(1.0, theme.colors.control_stroke_default)
            .a11y_hidden();
        let spectrum_row = row()
            .key(key_suffix(&self.key, "spectrum-row"))
            .gap(8.0)
            .child(spectrum)
            .child(preview);

        let full = hsv_color(state.hue, state.sat, 1.0);
        let value_fraction = state.val;
        let mut value_slider = canvas_with(move |size, _| {
            gradient_slider_shape(size, (Color::BLACK, full), value_fraction)
        })
        .key(key_suffix(&self.key, "value-slider"))
        .w(spectrum_size)
        .h(18.0)
        .radius(radii.color_picker_slider)
        .clip_rounded(radii.color_picker_slider)
        .border(1.0, theme.colors.control_stroke_default)
        .hit()
        .cursor(Cursor::Pointer)
        .a11y_hidden();
        if !disabled {
            if let Some(change) = self.on_change.clone() {
                value_slider = value_slider.on_drag(move |s: &mut S, d: &mut Drag, _| {
                    if d.cancelled() {
                        return;
                    }
                    change(
                        s,
                        ColorPickerState::new(
                            state.hue,
                            state.sat,
                            drag_x_fraction(d),
                            state.alpha,
                        ),
                    );
                });
            }
        }

        let mut root_col = col()
            .key(key_suffix(&self.key, "surface"))
            .gap(8.0)
            .child(spectrum_row)
            .child(value_slider);

        if self.alpha_slider {
            let alpha_color = state.to_color().alpha(1.0);
            let alpha_fraction = state.alpha;
            let mut alpha = canvas_with(move |size, _| {
                gradient_slider_shape(size, (Color::TRANSPARENT, alpha_color), alpha_fraction)
            })
            .key(key_suffix(&self.key, "alpha-slider"))
            .w(spectrum_size)
            .h(18.0)
            .radius(radii.color_picker_slider)
            .clip_rounded(radii.color_picker_slider)
            .border(1.0, theme.colors.control_stroke_default)
            .hit()
            .cursor(Cursor::Pointer)
            .a11y_hidden();
            if !disabled {
                if let Some(change) = self.on_change.clone() {
                    alpha = alpha.on_drag(move |s: &mut S, d: &mut Drag, _| {
                        if d.cancelled() {
                            return;
                        }
                        change(
                            s,
                            ColorPickerState::new(
                                state.hue,
                                state.sat,
                                state.val,
                                drag_x_fraction(d),
                            ),
                        );
                    });
                }
            }
            root_col = root_col.child(alpha);
        }

        let hex = el()
            .key(key_suffix(&self.key, "hex"))
            .w(128.0)
            .h(32.0)
            .center()
            .radius(radii.control)
            .fill(theme.colors.control_fill_input_active)
            .border(1.0, theme.colors.control_stroke_default)
            .child(
                text(state.hex())
                    .font(WinUiType::medeo().mono)
                    .color(normal_text_color(theme, visual_state))
                    .a11y_hidden(),
            );
        root_col = root_col.child(hex);

        let accessible = self.header.clone().unwrap_or_else(|| "Color picker".into());
        let mut root = col()
            .key(self.key)
            .role("group")
            .label(accessible)
            .min_w(312.0)
            .min_h(312.0)
            .gap(8.0);
        if let Some(header) = self.header {
            root =
                root.child(body_text(header, normal_text_color(theme, visual_state)).a11y_hidden());
        }
        root = root.child(root_col);
        root = apply_focus_visual(root, theme, radii.control);
        root.disabled(disabled)
    }
}
