use std::rc::Rc;
use std::time::Duration;

use rune::{Color, Cursor, Drag, El, Tx, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{
    WinUiMetrics, WinUiRadii, WinUiTheme, accent_control_elevation_border, control_elevation_border,
};

use winui_controls_core::primitives::{
    ELEVATION_FILL_INSET, ELEVATION_RING_WIDTH, apply_control_state, apply_control_state_instant,
    apply_elevation_border, apply_elevation_ring, apply_focus_visual, bind_interaction_fill,
    elevation_inset_fill, interaction_fill, wire_interaction_fill,
};
use winui_controls_core::{ControlState, IconSource};

use winui_controls_core::shared::{
    accent_text_color, body_text, effective_state, is_disabled, key_suffix, normal_text_color,
    on_accent_text_color,
};

type Press<S> = Rc<dyn Fn(&mut S) + 'static>;
type PressTx<S> = Rc<dyn Fn(&mut S, &mut Tx) + 'static>;

/// WinUI button visual kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// Standard control fill with a control elevation contour.
    #[default]
    Standard,
    /// Accent fill with an accent elevation contour.
    Accent,
    /// Transparent until hover/press. High contrast adds the required 1 px outline.
    Subtle,
}

fn fills(theme: &WinUiTheme, variant: ButtonVariant) -> (Color, Color, Color, Color) {
    let c = &theme.colors;
    match variant {
        ButtonVariant::Standard => (
            c.control_fill_default,
            c.control_fill_secondary,
            c.control_fill_tertiary,
            c.control_fill_disabled,
        ),
        ButtonVariant::Accent => (
            c.accent_fill_default,
            c.accent_fill_secondary,
            c.accent_fill_tertiary,
            c.accent_fill_disabled,
        ),
        ButtonVariant::Subtle => (
            c.subtle_fill_transparent,
            c.subtle_fill_secondary,
            c.subtle_fill_tertiary,
            c.subtle_fill_disabled,
        ),
    }
}

fn content_color(theme: &WinUiTheme, variant: ButtonVariant, state: ControlState) -> Color {
    match variant {
        ButtonVariant::Accent => on_accent_text_color(theme, state),
        ButtonVariant::Standard | ButtonVariant::Subtle => normal_text_color(theme, state),
    }
}

/// The elevation-ring stops of a button variant: `(rim, body, inverted)`. The rim is the
/// brush's offset-0.33 stop (the control stroke secondary), the body the offset-1.0 stop.
/// Light themes invert the control brush vertically; the accent brush is inverted in both
/// themes (`ScaleY=-1` in `generic.xaml`).
fn button_ring_stops(theme: &WinUiTheme, variant: ButtonVariant) -> (Color, Color, bool) {
    let c = &theme.colors;
    match variant {
        ButtonVariant::Accent => (
            c.control_stroke_on_accent_secondary,
            c.control_stroke_on_accent_default,
            true,
        ),
        _ => (
            c.control_stroke_secondary,
            c.control_stroke_default,
            !theme.mode.is_dark(),
        ),
    }
}

fn apply_button_border(
    element: El,
    theme: &WinUiTheme,
    variant: ButtonVariant,
    state: ControlState,
) -> El {
    let high_contrast = theme.mode.is_high_contrast();
    match variant {
        // generic.xaml resolves *BorderBrushDisabled to a solid
        // ControlStrokeColorDefaultBrush for the standard family and to
        // ControlFillColorTransparentBrush for the accent family, replacing the
        // elevation gradient entirely.
        ButtonVariant::Standard if !high_contrast && is_disabled(state) => apply_elevation_ring(
            element,
            theme.colors.control_stroke_default,
            theme.colors.control_stroke_default,
            ELEVATION_RING_WIDTH,
            WinUiRadii::default().control,
            !theme.mode.is_dark(),
            None,
        ),
        ButtonVariant::Accent if !high_contrast && is_disabled(state) => element,
        ButtonVariant::Standard | ButtonVariant::Accent if !high_contrast => {
            let (rim, body, inverted) = button_ring_stops(theme, variant);
            // Pressed contour per generic.xaml: the standard family flattens to
            // ControlStrokeColorDefaultBrush, the accent family to
            // ControlFillColorTransparentBrush.
            let press = (state == ControlState::Rest).then(|| match variant {
                ButtonVariant::Accent => Color::TRANSPARENT,
                _ => body,
            });
            // XAML pixel-rounds the one-dip border: two device px at 150% scale. Rune's
            // CSS-like border width floors to whole device px, so a plain 1.0 loses the
            // second row/column there. Four-thirds dips rasterizes as the same one or two
            // device px as XAML at the common 100-200% scales. The fill inset lands on the
            // same device-pixel inner edge so the translucent stroke never composites over it.
            apply_elevation_ring(
                element,
                rim,
                body,
                ELEVATION_RING_WIDTH,
                WinUiRadii::default().control,
                inverted,
                press,
            )
        }
        ButtonVariant::Standard => apply_elevation_border(
            element,
            control_elevation_border(theme.mode, &theme.colors),
            1.0,
        ),
        ButtonVariant::Accent => apply_elevation_border(
            element,
            accent_control_elevation_border(theme.mode, &theme.colors),
            1.0,
        ),
        ButtonVariant::Subtle if high_contrast => {
            let stroke = if is_disabled(state) {
                theme.colors.control_strong_stroke_disabled
            } else {
                theme.colors.control_stroke_default
            };
            element.border(1.0, stroke)
        }
        ButtonVariant::Subtle => element,
    }
}

fn attach_press<S: 'static>(
    element: El,
    disabled: bool,
    plain: Option<Press<S>>,
    tx: Option<PressTx<S>>,
) -> El {
    if disabled || (plain.is_none() && tx.is_none()) {
        return element;
    }
    element.on_press_tx(move |s: &mut S, txr: &mut Tx| {
        if let Some(f) = &plain {
            f(s);
        }
        if let Some(f) = &tx {
            f(s, txr);
        }
    })
}

fn button_content(
    theme: &WinUiTheme,
    label: &str,
    color: Color,
    press_color: Color,
    leading_icon: Option<IconSource>,
    trailing_icon: Option<IconSource>,
    trailing_icon_size: f32,
    trailing_icon_color: Option<Color>,
    content_grows: bool,
) -> El {
    if content_grows {
        let mut leading = row().center_y().gap(8.0).grow(1.0).min_w(0.0);
        if let Some(icon) = leading_icon {
            leading = leading.child(icon.el(16.0, color));
        }
        leading = leading.child(
            body_text(theme, label, color)
                .press_color(press_color)
                .a11y_hidden(),
        );
        let mut content = row().w_full().center_y().gap(8.0).child(leading);
        if let Some(icon) = trailing_icon {
            content =
                content.child(icon.el(trailing_icon_size, trailing_icon_color.unwrap_or(color)));
        }
        return content;
    }
    let mut content = row().center_y().gap(8.0);
    if let Some(icon) = leading_icon {
        content = content.child(icon.el(16.0, color));
    }
    content = content.child(
        body_text(theme, label, color)
            .press_color(press_color)
            .a11y_hidden(),
    );
    if let Some(icon) = trailing_icon {
        content = content.child(icon.el(trailing_icon_size, trailing_icon_color.unwrap_or(color)));
    }
    content
}

#[allow(clippy::too_many_arguments)]
fn button_visual<S: 'static>(
    key: String,
    label: String,
    theme: &WinUiTheme,
    variant: ButtonVariant,
    state: ControlState,
    width: Option<f32>,
    min_width: Option<f32>,
    leading_icon: Option<IconSource>,
    trailing_icon: Option<IconSource>,
    trailing_icon_size: f32,
    trailing_icon_color: Option<Color>,
    content_grows: bool,
) -> El {
    let metrics = WinUiMetrics::default();
    let radii = WinUiRadii::default();
    let (rest, hover, pressed, disabled) = fills(theme, variant);
    let foreground = content_color(theme, variant, state);

    // The host stays transparent and carries no padding: WinUI does not composite a control's
    // border over its fill, so the fill lives on its own child inset inside the elevation
    // ring, and the ring bands pin to the host's edges. The content padding moves onto the
    // content row itself, keeping layout identical while leaving the host unpadded so the
    // pinned ring and fill align with the host's outer box.
    let mut element = el()
        .key(key.clone())
        .role("button")
        .label(label.clone())
        .min_h(metrics.button_min_height)
        .center()
        .hit()
        .focusable(!is_disabled(state))
        .press_on_return()
        .cursor(Cursor::Pointer);
    if let Some(width) = width {
        element = element.w(width);
    }
    if let Some(min_width) = min_width {
        element = element.min_w(min_width);
    }
    // Frame-verified against native WinUI 3: accent fills re-tint one shared brush's
    // opacity and snap instantly, while neutral fills swap brush resources over 83 ms.
    // The visible fill is inset inside the elevation ring, so it cannot be the press-capturing
    // element. Bind it to the host's live interaction state instead of relying on per-child
    // press tracks, which never activate for a press captured by the parent button.
    let fill_interaction =
        (state == ControlState::Rest).then(|| interaction_fill(&key, rest, hover, pressed));
    let mut fill_child = el().a11y_hidden();
    if let Some(interaction) = &fill_interaction {
        fill_child =
            bind_interaction_fill(fill_child, interaction, variant == ButtonVariant::Accent);
    } else if variant == ButtonVariant::Accent {
        fill_child = apply_control_state_instant(fill_child, state, rest, hover, pressed, disabled);
    } else {
        fill_child = apply_control_state(fill_child, state, rest, hover, pressed, disabled);
    }
    // Frame-measured against native WinUI 3: the accent button's fill reaches under its
    // elevation ring, so the translucent on-accent stroke composites over the accent fill
    // (e.g. `#14FFFFFF` over `#0067C0` -> `#1473C5`). The standard button's control fill
    // stays inset inside the ring and the neutral stroke composites over the page behind
    // the control (e.g. `#29000000` over `#FBFBFB` -> `#D3D3D3`). Subtle has no ring.
    fill_child = match variant {
        ButtonVariant::Accent => fill_child
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .corners([radii.control; 4]),
        ButtonVariant::Standard => {
            elevation_inset_fill(fill_child, ELEVATION_FILL_INSET, radii.control)
        }
        ButtonVariant::Subtle => fill_child
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .corners([radii.control; 4]),
    };
    element = element.child(fill_child);
    if state == ControlState::Rest {
        let pressed_foreground = if variant == ButtonVariant::Accent {
            theme.colors.text_on_accent_secondary
        } else {
            theme.colors.text_secondary
        };
        element = element.press_color(pressed_foreground);
    }
    element = apply_button_border(element, theme, variant, state);
    element = apply_focus_visual(element, theme, radii.control);
    let content = button_content(
        theme,
        &label,
        foreground,
        if variant == ButtonVariant::Accent {
            theme.colors.text_on_accent_secondary
        } else {
            theme.colors.text_secondary
        },
        leading_icon,
        trailing_icon,
        trailing_icon_size,
        trailing_icon_color,
        content_grows,
    );
    element = element.child(winui_controls_core::shared::winui_padding(
        content,
        metrics.button_padding,
    ));
    if let Some(interaction) = fill_interaction {
        element = wire_interaction_fill::<S>(element, interaction);
    }
    element
}

/// Standard WinUI `Button` builder.
///
/// Values use exact Windows 11 metrics: 32 px minimum height, 4 px control radius, 14 px body
/// text, and WinUI's `11,5,11,6` content padding. Interaction states are live in `Rest`; use
/// `.state(...)` only for forced gallery/documentation snapshots.
pub struct Button<S> {
    key: String,
    label: String,
    variant: ButtonVariant,
    width: Option<f32>,
    min_width: Option<f32>,
    state: ControlState,
    disabled: bool,
    leading_icon: Option<IconSource>,
    trailing_icon: Option<IconSource>,
    trailing_icon_size: f32,
    trailing_icon_color: Option<Color>,
    content_grows: bool,
    default_button: bool,
    on_press: Option<Press<S>>,
    on_press_tx: Option<PressTx<S>>,
}

impl<S: 'static> Button<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            variant: ButtonVariant::Standard,
            width: None,
            min_width: None,
            state: ControlState::Rest,
            disabled: false,
            leading_icon: None,
            trailing_icon: None,
            trailing_icon_size: 16.0,
            trailing_icon_color: None,
            content_grows: false,
            default_button: false,
            on_press: None,
            on_press_tx: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = Some(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn leading_icon(mut self, icon: IconSource) -> Self {
        self.leading_icon = Some(icon);
        self
    }

    pub fn trailing_icon(mut self, icon: IconSource) -> Self {
        self.trailing_icon = Some(icon);
        self.trailing_icon_size = 16.0;
        self
    }

    pub fn default_button(mut self) -> Self {
        self.default_button = true;
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }

    pub fn on_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_press_tx = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.state, self.disabled);
        let disabled = is_disabled(state);
        let mut element = button_visual::<S>(
            self.key,
            self.label,
            theme,
            self.variant,
            state,
            self.width,
            self.min_width,
            self.leading_icon,
            self.trailing_icon,
            self.trailing_icon_size,
            self.trailing_icon_color,
            self.content_grows,
        );
        if self.default_button && !disabled {
            element = element.default_button();
        }
        attach_press(element, disabled, self.on_press, self.on_press_tx)
    }
}

/// WinUI `ToggleButton`: unchecked uses the Standard visual, checked uses the Accent visual.
pub struct ToggleButton<S> {
    button: Button<S>,
    checked: bool,
    on_toggle: Option<Rc<dyn Fn(&mut S, bool) + 'static>>,
}

impl<S: 'static> ToggleButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            button: Button::new(key, label),
            checked: false,
            on_toggle: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.button = self.button.width(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.button = self.button.min_width(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.button = self.button.state(state);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn leading_icon(mut self, icon: IconSource) -> Self {
        self.button = self.button.leading_icon(icon);
        self
    }

    pub fn trailing_icon(mut self, icon: IconSource) -> Self {
        self.button = self.button.trailing_icon(icon);
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.button = self.button.on_press(f);
        self
    }

    pub fn on_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.button = self.button.on_press_tx(f);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn build(mut self, theme: &WinUiTheme) -> El {
        self.button.variant = if self.checked {
            ButtonVariant::Accent
        } else {
            ButtonVariant::Standard
        };
        if let Some(toggle) = self.on_toggle {
            let checked = self.checked;
            let previous = self.button.on_press_tx.take();
            self.button.on_press_tx = Some(Rc::new(move |s: &mut S, tx: &mut Tx| {
                toggle(s, !checked);
                if let Some(previous) = &previous {
                    previous(s, tx);
                }
            }));
        }
        let key = self.button.key.clone();
        self.button.build(theme).checked(self.checked).key(key)
    }
}

/// WinUI `RepeatButton`: activates on pointer down and repeats while held.
///
/// Rune implements held repetition through drag-repeat transactions. The initial activation is
/// press-on-down; repeats use a 400 ms delay and 60 ms interval unless customized.
pub struct RepeatButton<S> {
    button: Button<S>,
    delay: Duration,
    interval: Duration,
}

impl<S: 'static> RepeatButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            button: Button::new(key, label),
            delay: Duration::from_millis(400),
            interval: Duration::from_millis(60),
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.button = self.button.width(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.button = self.button.state(state);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn repeat_delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    pub fn repeat_interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.button = self.button.on_press(f);
        self
    }

    pub fn on_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.button = self.button.on_press_tx(f);
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let plain = self.button.on_press.clone();
        let tx_callback = self.button.on_press_tx.clone();
        let delay = self.delay;
        let interval = self.interval;
        let disabled =
            effective_state(self.button.state, self.button.disabled) == ControlState::Disabled;
        let mut element = self.button.build(theme).press_on_down();
        if !disabled {
            element = element.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| match d.phase {
                rune::Phase::Down => tx.drag_repeat_after(delay),
                rune::Phase::Move => {
                    if tx.drag_repeat() {
                        if let Some(f) = &plain {
                            f(s);
                        }
                        if let Some(f) = &tx_callback {
                            f(s, tx);
                        }
                    }
                    tx.drag_repeat_after(interval);
                }
                rune::Phase::Up => {}
            });
        }
        element
    }
}

/// WinUI `HyperlinkButton` with Windows 11's non-underlined accent text treatment.
pub struct HyperlinkButton<S> {
    key: String,
    label: String,
    width: Option<f32>,
    state: ControlState,
    disabled: bool,
    on_press: Option<Press<S>>,
    on_press_tx: Option<PressTx<S>>,
}

impl<S: 'static> HyperlinkButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            width: None,
            state: ControlState::Rest,
            disabled: false,
            on_press: None,
            on_press_tx: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_press = Some(Rc::new(f));
        self
    }

    pub fn on_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_press_tx = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.state, self.disabled);
        let disabled = is_disabled(state);
        let metrics = WinUiMetrics::default();
        let color = accent_text_color(theme, state);
        let mut element = el()
            .key(self.key)
            .role("link")
            .label(self.label.clone())
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .min_h(metrics.button_min_height)
            .center()
            .radius(WinUiRadii::default().control);
        // generic.xaml binds HyperlinkButton.Padding to ButtonPadding (11,5,11,6);
        // the HyperlinkButtonPadding resource is unused by the default style.
        element = winui_controls_core::shared::winui_padding(element, metrics.button_padding);
        element = if let Some(width) = self.width {
            element.w(width)
        } else {
            element.w_fit()
        };
        element = apply_control_state(
            element,
            state,
            theme.colors.subtle_fill_transparent,
            theme.colors.subtle_fill_secondary,
            theme.colors.subtle_fill_tertiary,
            theme.colors.subtle_fill_disabled,
        );
        element = apply_focus_visual(element, theme, WinUiRadii::default().control);
        element = element.child(body_text(theme, self.label, color).a11y_hidden());
        attach_press(element, disabled, self.on_press, self.on_press_tx)
    }
}

/// Standard or accent button with a trailing 12 px dropdown chevron.
pub struct DropDownButton<S> {
    button: Button<S>,
    expanded: bool,
}

impl<S: 'static> DropDownButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            button: Button::new(key, label),
            expanded: false,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.button = self.button.width(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.button = self.button.state(state);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn leading_icon(mut self, icon: IconSource) -> Self {
        self.button = self.button.leading_icon(icon);
        self
    }

    pub fn on_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.button = self.button.on_press(f);
        self
    }

    pub fn on_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.button = self.button.on_press_tx(f);
        self
    }

    pub fn build(mut self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.button.state, self.button.disabled);
        self.button.trailing_icon = Some(IconSource::Fluent(FluentIcon::ChevronDownSmall));
        self.button.trailing_icon_size = 12.0;
        self.button.trailing_icon_color = Some(match self.button.variant {
            ButtonVariant::Accent if is_disabled(state) => theme.colors.text_on_accent_disabled,
            ButtonVariant::Accent => theme.colors.text_on_accent_secondary,
            _ if is_disabled(state) => theme.colors.text_disabled,
            _ => theme.colors.text_secondary,
        });
        self.button.content_grows = true;
        self.button.build(theme).expanded(self.expanded)
    }
}

fn split_segment<S: 'static>(
    key: String,
    label: String,
    content: El,
    theme: &WinUiTheme,
    variant: ButtonVariant,
    state: ControlState,
    left: bool,
    width: Option<f32>,
    on_press: Option<Press<S>>,
    on_press_tx: Option<PressTx<S>>,
    expanded: Option<bool>,
) -> El {
    let metrics = WinUiMetrics::default();
    let radii = WinUiRadii::default();
    let (rest, hover, pressed, disabled_fill) = fills(theme, variant);
    let disabled = is_disabled(state);
    let corners = if left {
        [radii.control, 0.0, 0.0, radii.control]
    } else {
        [0.0, radii.control, radii.control, 0.0]
    };
    let mut segment = el()
        .key(key.clone())
        .role("button")
        .label(label)
        .h_full()
        .center()
        .corners(corners)
        .hit()
        .focusable(!disabled)
        .press_on_return()
        .cursor(Cursor::Pointer);
    if let Some(width) = width {
        segment = segment.w(width);
    } else if left {
        segment = segment.grow(1.0).min_w(0.0);
    }
    if left {
        segment = winui_controls_core::shared::winui_padding(segment, metrics.split_button_padding);
    }
    segment = apply_control_state(segment, state, rest, hover, pressed, disabled_fill);
    if let Some(open) = expanded {
        segment = segment.expanded(open);
    }
    segment = apply_focus_visual(segment, theme, radii.control);
    segment = segment.child(content);
    attach_press(segment, disabled, on_press, on_press_tx)
}

/// WinUI `SplitButton` with independent primary-action and dropdown-chevron targets.
pub struct SplitButton<S> {
    key: String,
    label: String,
    variant: ButtonVariant,
    width: Option<f32>,
    state: ControlState,
    disabled: bool,
    expanded: bool,
    on_primary_press: Option<Press<S>>,
    on_primary_press_tx: Option<PressTx<S>>,
    on_dropdown_press: Option<Press<S>>,
    on_dropdown_press_tx: Option<PressTx<S>>,
}

impl<S: 'static> SplitButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            variant: ButtonVariant::Standard,
            width: None,
            state: ControlState::Rest,
            disabled: false,
            expanded: false,
            on_primary_press: None,
            on_primary_press_tx: None,
            on_dropdown_press: None,
            on_dropdown_press_tx: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn on_primary_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_primary_press = Some(Rc::new(f));
        self
    }

    pub fn on_primary_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_primary_press_tx = Some(Rc::new(f));
        self
    }

    pub fn on_dropdown_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_dropdown_press = Some(Rc::new(f));
        self
    }

    pub fn on_dropdown_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_dropdown_press_tx = Some(Rc::new(f));
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.state, self.disabled);
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let foreground = content_color(theme, self.variant, state);
        let primary_key = key_suffix(&self.key, "primary");
        let dropdown_key = key_suffix(&self.key, "dropdown");
        let primary_content = row()
            .center_y()
            .child(body_text(theme, self.label.clone(), foreground).a11y_hidden());
        let chevron_color = if is_disabled(state) {
            theme.colors.text_disabled
        } else if self.variant == ButtonVariant::Accent {
            foreground
        } else {
            theme.colors.text_secondary
        };
        let chevron = el()
            .w(WinUiMetrics::default().split_button_secondary_size)
            .h_full()
            .center()
            // WinUI right-aligns the 12 px glyph inside the 35 px secondary button
            // with 12 px right padding: its center is 18 px from the outer edge,
            // half a dip left of the centered position.
            .child(
                FluentIcon::ChevronDownSmall
                    .el(12.0, chevron_color)
                    .offset(-0.5, 0.0),
            );

        let dropdown_width = Some(metrics.split_button_secondary_size);
        let primary_width = None;
        let primary = split_segment(
            primary_key,
            self.label.clone(),
            primary_content,
            theme,
            self.variant,
            state,
            true,
            primary_width,
            self.on_primary_press,
            self.on_primary_press_tx,
            None,
        );
        let dropdown = split_segment(
            dropdown_key,
            format!("{} dropdown", self.label),
            chevron,
            theme,
            self.variant,
            state,
            false,
            dropdown_width,
            self.on_dropdown_press,
            self.on_dropdown_press_tx,
            Some(self.expanded),
        );
        let divider_color = match self.variant {
            ButtonVariant::Accent => theme.colors.control_stroke_on_accent_default,
            ButtonVariant::Standard | ButtonVariant::Subtle => theme.colors.control_stroke_default,
        };
        let divider = el()
            .key(key_suffix(&self.key, "divider"))
            .w(1.0)
            .h_full()
            .fill(divider_color)
            .a11y_hidden();

        let border_overlay = apply_button_border(
            el().key(key_suffix(&self.key, "elevation-border"))
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .radius(radii.control)
                .a11y_hidden(),
            theme,
            self.variant,
            state,
        );
        // No `clip_rounded` here: clipping the root would cut off the segments' keyboard
        // focus visuals, which WinUI draws in the FocusVisualMargin band outside each
        // segment's border box. The clip is redundant for the background — each segment
        // rounds its own fill with per-corner radii (outer corners only), the divider sits
        // inside the row, and the elevation overlay pins itself with its own radius. Hit
        // testing is unaffected either way: Rune hit-tests the rectangular clip bounds,
        // corner areas included, matching XAML's rectangular hit testing.
        let mut root = row()
            .key(self.key)
            .role("group")
            .label(self.label)
            .h(metrics.button_min_height)
            .radius(radii.control)
            .child(primary)
            .child(divider)
            .child(dropdown)
            .child(border_overlay);
        if let Some(width) = self.width {
            root = root.w(width);
        }
        root
    }
}

/// WinUI `ToggleSplitButton`: checked uses accent visuals, unchecked uses standard visuals.
pub struct ToggleSplitButton<S> {
    split: SplitButton<S>,
    checked: bool,
    on_toggle: Option<Rc<dyn Fn(&mut S, bool) + 'static>>,
}

impl<S: 'static> ToggleSplitButton<S> {
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            split: SplitButton::new(key, label),
            checked: false,
            on_toggle: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.split = self.split.width(width);
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.split = self.split.state(state);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.split = self.split.disabled(disabled);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.split = self.split.expanded(expanded);
        self
    }

    pub fn on_toggle(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }

    pub fn on_dropdown_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.split = self.split.on_dropdown_press(f);
        self
    }

    pub fn on_dropdown_press_tx(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.split = self.split.on_dropdown_press_tx(f);
        self
    }

    pub fn build(mut self, theme: &WinUiTheme) -> El {
        self.split.variant = if self.checked {
            ButtonVariant::Accent
        } else {
            ButtonVariant::Standard
        };
        if let Some(toggle) = self.on_toggle {
            let checked = self.checked;
            self.split.on_primary_press = Some(Rc::new(move |s: &mut S| toggle(s, !checked)));
        }
        self.split.build(theme).checked(self.checked)
    }
}
