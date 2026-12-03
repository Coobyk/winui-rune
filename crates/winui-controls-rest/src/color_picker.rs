use std::rc::Rc;
use std::sync::OnceLock;

use rune::color::{srgb_decode, srgb_encode};
use rune::{Color, Cursor, Drag, El, Pixels, TextEdit, col, el, row, text, text_input};
use winui_tokens::{WinUiRadii, WinUiTheme, circle_elevation_border};

use winui_controls_core::ControlState;
use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, ELEVATION_RING_WIDTH, apply_elevation_border, apply_elevation_ring,
    apply_focus_visual, elevation_inset_fill,
};

use winui_controls_core::shared::{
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

fn spectrum_pixels() -> &'static Pixels {
    static SPECTRUM: OnceLock<Pixels> = OnceLock::new();
    SPECTRUM.get_or_init(|| {
        const SIDE: u32 = 256;
        let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let hue = (x as f32 + 0.5) / SIDE as f32 * 360.0;
                let sat = 1.0 - (y as f32 + 0.5) / SIDE as f32;
                let [r, g, b] = ColorPickerState::new(hue, sat, 1.0, 1.0).to_rgb8();
                rgba.extend([r, g, b, 255]);
            }
        }
        let pixels = Pixels::new();
        pixels.set(SIDE, SIDE, rgba);
        pixels
    })
}

fn checker_pixels() -> &'static Pixels {
    static CHECKER: OnceLock<Pixels> = OnceLock::new();
    CHECKER.get_or_init(|| {
        const SIDE: u32 = 8;
        let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let v = if (x + y) % 2 == 0 { 255 } else { 218 };
                rgba.extend([v, v, v, 255]);
            }
        }
        let pixels = Pixels::new();
        pixels.set(SIDE, SIDE, rgba);
        pixels
    })
}

fn spectrum_reticle(key: String, state: ColorPickerState, spectrum_size: f32) -> El {
    let cx = clamp01(state.hue / 360.0) * spectrum_size;
    let cy = (1.0 - state.sat) * spectrum_size;
    el().key(key)
        .size(16.0, 16.0)
        .absolute(cx - 8.0, cy - 8.0)
        .a11y_hidden()
        .child(
            el().size(16.0, 16.0)
                .radius(8.0)
                .border(3.0, Color::BLACK.alpha(0.58)),
        )
        .child(
            el().size(14.0, 14.0)
                .absolute(1.0, 1.0)
                .radius(7.0)
                .border(2.0, Color::WHITE)
                .shadow(0.0, 1.0, Color::BLACK.alpha(0.35)),
        )
}

/// WinUI `ColorPickerSlider` thumb: an 18x18 `ControlSolidFillColorDefault` disc with the
/// `SliderThumbCornerRadius` (10) corner radius and `ControlElevationBorderBrush` contour,
/// holding a 10x10 `ColorPickerSliderInnerThumbWidth/Height` ellipse in the channel color.
fn slider_thumb(
    key: String,
    cx: f32,
    h: f32,
    fill: Color,
    theme: &WinUiTheme,
    disabled: bool,
) -> El {
    let cy = h * 0.5;
    let solid = theme.colors.control_solid_fill_default;
    let outer_fill =
        elevation_inset_fill(el().fill(solid).a11y_hidden(), ELEVATION_FILL_INSET, 10.0);
    let mut outer = el()
        .size(18.0, 18.0)
        .radius(10.0)
        .a11y_hidden()
        .child(outer_fill);
    outer = if theme.mode.is_high_contrast() {
        apply_elevation_border(
            outer,
            circle_elevation_border(theme.mode, &theme.colors),
            1.0,
        )
    } else {
        apply_elevation_ring(
            outer,
            theme.colors.control_stroke_secondary,
            theme.colors.control_stroke_default,
            ELEVATION_RING_WIDTH,
            10.0,
            !theme.mode.is_dark(),
            None,
        )
    };
    el().key(key)
        .size(18.0, 18.0)
        .absolute(cx - 9.0, cy - 9.0)
        .a11y_hidden()
        .child(outer)
        .child(
            el().size(10.0, 10.0)
                .absolute(4.0, 4.0)
                .radius(5.0)
                .fill(if disabled {
                    theme.colors.control_strong_fill_disabled
                } else {
                    fill
                }),
        )
}

/// Maps a pointer drag on the slider strip to a 0..=1 value the way WinUI's slider does:
/// the thumb center travels between half a thumb width and `width - half`, so the value is
/// the pointer position relative to that inset travel range.
fn slider_drag_fraction(d: &Drag) -> f32 {
    clamp01((d.x - 9.0) / (d.w - 18.0).max(1.0))
}

fn gradient_slider(
    key: String,
    width: f32,
    radius: f32,
    colors: (Color, Color),
    fraction: f32,
    thumb_fill: Color,
    checker: bool,
    theme: &WinUiTheme,
    disabled: bool,
) -> El {
    // ColorPickerSlider's template host is SliderHorizontalHeight (32) tall; the painted
    // gradient track is a 12 px-tall ColorPickerSliderCornerRadius (6) rectangle centered
    // inside it.
    let h = 32.0;
    let track_top = (h - 12.0) * 0.5;
    let mut track = el()
        .pin(Some(0.0), Some(track_top), Some(0.0), None)
        .h(12.0)
        .radius(radius)
        .clip_rounded(radius)
        .a11y_hidden();
    if checker {
        track = track.child(
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .pixels_tile(checker_pixels(), [8.0, 8.0])
                .a11y_hidden(),
        );
    }
    track = track.child(
        el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .linear_gradient(
                std::f32::consts::FRAC_PI_2,
                &[(0.0, colors.0), (1.0, colors.1)],
            )
            .a11y_hidden(),
    );

    let thumb_cx = 9.0 + clamp01(fraction) * (width - 18.0).max(0.0);
    el().key(key.clone())
        .w(width)
        .h(h)
        .hit()
        .cursor(Cursor::Pointer)
        .a11y_hidden()
        .child(track)
        .child(slider_thumb(
            format!("{key}-thumb"),
            thumb_cx,
            h,
            thumb_fill,
            theme,
            disabled,
        ))
}

fn drag_x_fraction(d: &Drag) -> f32 {
    clamp01(d.x / d.w.max(1.0))
}

/// WinUI `ColorPicker` with a hue/saturation spectrum, value slider, optional alpha slider,
/// color preview strip, and uppercase hex pill.
pub struct ColorPicker<S> {
    key: String,
    hex_edit: Option<TextEdit>,
    hex_access: Option<Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut TextEdit>>,
    on_hex_submit: Option<Rc<dyn Fn(&mut S, ColorPickerState)>>,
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
            hex_edit: None,
            hex_access: None,
            on_hex_submit: None,
            state_value: state,
            header: None,
            spectrum_size: 256.0,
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

    /// WinUI clamps `ColorSpectrum` to 256..=336 effective pixels on both axes
    /// (`MinWidth/MinHeight` 256, `MaxWidth/MaxHeight` 336).
    pub fn spectrum_size(mut self, size: f32) -> Self {
        self.spectrum_size = if size.is_finite() {
            size.clamp(256.0, 336.0)
        } else {
            256.0
        };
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

    pub fn hex_input(
        mut self,
        edit: &TextEdit,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
        on_submit: impl Fn(&mut S, ColorPickerState) + 'static,
    ) -> Self {
        self.hex_edit = Some(edit.clone());
        self.hex_access = Some(Rc::new(access));
        self.on_hex_submit = Some(Rc::new(on_submit));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let radii = WinUiRadii::default();
        let visual_state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(visual_state);
        let state = self.state_value;
        let spectrum_size = self.spectrum_size;

        let mut spectrum = el()
            .key(key_suffix(&self.key, "spectrum"))
            .size(spectrum_size, spectrum_size)
            .pixels(spectrum_pixels())
            .radius(radii.control)
            .clip_rounded(radii.control)
            // ColorPickerBorderStyle: ColorPickerBorderBrush (ControlStrokeColorDefault)
            // at StrokeThickness 2.
            .border(2.0, theme.colors.control_stroke_default)
            .hit()
            .cursor(Cursor::Pointer)
            .a11y_hidden()
            .child(spectrum_reticle(
                key_suffix(&self.key, "spectrum-reticle"),
                state,
                spectrum_size,
            ));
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

        let preview_color = state.to_color();
        let preview = el()
            .key(key_suffix(&self.key, "preview"))
            .w(44.0)
            .h(spectrum_size)
            .pixels_tile(checker_pixels(), [8.0, 8.0])
            .radius(radii.control)
            .clip_rounded(radii.control)
            .border(2.0, theme.colors.control_stroke_default)
            .a11y_hidden()
            .child(
                el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                    .fill(preview_color)
                    .a11y_hidden(),
            );
        let spectrum_row = row()
            .key(key_suffix(&self.key, "spectrum-row"))
            .gap(12.0)
            // ColorSpectrumGrid Margin="0,0,0,16".
            .mb(16.0)
            .child(spectrum)
            .child(preview);

        let full = hsv_color(state.hue, state.sat, 1.0);
        let value_fraction = state.val;
        let mut value_slider = gradient_slider(
            key_suffix(&self.key, "value-slider"),
            spectrum_size + 56.0,
            radii.color_picker_slider,
            (Color::BLACK, full),
            value_fraction,
            full,
            false,
            theme,
            disabled,
        );
        // ThirdDimensionSliderGrid Margin="0,0,0,6"; when the alpha slider is collapsed the
        // entries panel's own spacing leaves a slightly larger gap before the hex field.
        value_slider = value_slider.mb(if self.alpha_slider { 6.0 } else { 18.0 });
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
                            slider_drag_fraction(d),
                            state.alpha,
                        ),
                    );
                });
            }
        }

        let mut root_col = col()
            .key(key_suffix(&self.key, "surface"))
            .child(spectrum_row)
            .child(value_slider);

        if self.alpha_slider {
            let alpha_color = state.to_color().alpha(1.0);
            let alpha_fraction = state.alpha;
            let mut alpha = gradient_slider(
                key_suffix(&self.key, "alpha-slider"),
                spectrum_size + 56.0,
                radii.color_picker_slider,
                (Color::TRANSPARENT, alpha_color),
                alpha_fraction,
                alpha_color,
                true,
                theme,
                disabled,
            );
            // AlphaSliderGrid Margin="0,0,0,16".
            alpha = alpha.mb(16.0);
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
                                slider_drag_fraction(d),
                            ),
                        );
                    });
                }
            }
            root_col = root_col.child(alpha);
        }

        // HexTextBox: Width 132 (MaxLength 7, or 9 when the alpha channel is enabled so the
        // field reads "#RRGGBBAA"), HorizontalAlignment Right inside the entries grid, and a
        // plain TextBox face — ContentControlThemeFontFamily at 14 px, TextControlThemePadding
        // 10,5,6,6.
        let hex_display = if self.alpha_slider {
            state.hex_alpha()
        } else {
            state.hex()
        };
        let hex_shell = el()
            .key(key_suffix(&self.key, "hex"))
            .w(132.0)
            .h(32.0)
            .center()
            .radius(radii.control)
            .fill(theme.colors.control_fill_input_active)
            .border(1.0, theme.colors.control_stroke_default);
        let hex = if let Some(edit) = self.hex_edit {
            let ink = normal_text_color(theme, visual_state);
            let mut input = text_input(&edit, theme.typeface().body)
                .key(key_suffix(&self.key, "hex-input"))
                .single_line()
                .color(ink)
                .caret(ink, theme.colors.accent_fill_default.alpha(0.45))
                .read_only(disabled)
                .w_full()
                .h_full()
                .pl(10.0)
                .pr(6.0)
                .pt(5.0)
                .pb(6.0)
                .label("Hex color");
            if let Some(access) = self.hex_access.clone() {
                input = input.on_edit(move |s: &mut S| access(s));
            }
            if let (Some(access), Some(submit)) = (self.hex_access, self.on_hex_submit) {
                input = input.on_submit(move |s: &mut S, _tx| {
                    let text = access(s).text.clone();
                    if let Some(color) = ColorPickerState::from_hex(&text) {
                        submit(s, color);
                    }
                });
            }
            hex_shell.child(input)
        } else {
            hex_shell.child(
                text(hex_display)
                    .font(theme.typeface().body)
                    .color(normal_text_color(theme, visual_state))
                    .a11y_hidden(),
            )
        };
        root_col = root_col.child(
            row()
                .key(key_suffix(&self.key, "hex-row"))
                .w_full()
                .justify_end()
                // MoreEntriesPanel Margin="0,0,0,12".
                .mb(12.0)
                .child(hex),
        );

        let accessible = self.header.clone().unwrap_or_else(|| "Color picker".into());
        let mut root = col()
            .key(self.key)
            .role("group")
            .label(accessible)
            .min_w(312.0)
            .min_h(312.0)
            // RootGrid: MinWidth/MinHeight 312, MaxWidth/MaxHeight 392, Padding "0,4".
            .max_w(392.0)
            .max_h(392.0)
            .py(4.0)
            .gap(8.0);
        if let Some(header) = self.header {
            root = root.child(
                body_text(theme, header, normal_text_color(theme, visual_state)).a11y_hidden(),
            );
        }
        root = root.child(root_col);
        root = apply_focus_visual(root, theme, radii.control);
        root.disabled(disabled)
    }
}
