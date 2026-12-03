//! WinUI 3 NumberBox.

use std::rc::Rc;

use rune::{Color, El, InputMode, Key, TextEdit, Tx, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{FontPreference, WinUiMetrics, WinUiTheme};

use winui_controls_core::OverlayLayer;

use super::input_chrome::{TextControl, TxCallback, subtle_icon_button};
use winui_controls_core::primitives::{control_micro_motion, surface_flyout};

/// NumberBox value and editing model owned by application state.
#[derive(Clone, Debug, PartialEq)]
pub struct NumberBoxState {
    pub value: f64,
    pub edit: TextEdit,
    pub min: f64,
    pub max: f64,
    pub small_change: f64,
    pub large_change: f64,
}

impl NumberBoxState {
    pub fn new(value: f64) -> Self {
        let mut state = Self {
            value: 0.0,
            edit: TextEdit::default(),
            min: 0.0,
            max: 100.0,
            small_change: 1.0,
            large_change: 10.0,
        };
        state.set_value(value);
        if state.edit.text.is_empty() {
            state.edit.replace_text(format_number(state.value));
        }
        state
    }

    pub fn with_range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max;
        self.clamp();
        self
    }

    pub fn with_small_change(mut self, change: f64) -> Self {
        self.small_change = change;
        self
    }

    pub fn with_large_change(mut self, change: f64) -> Self {
        self.large_change = change;
        self
    }

    fn bounds(&self) -> (Option<f64>, Option<f64>) {
        finite_bounds(self.min, self.max)
    }

    fn clamped(&self, value: f64) -> Option<f64> {
        if value.is_nan() {
            return None;
        }
        let (min, max) = self.bounds();
        let mut clamped = value;
        if let Some(min) = min {
            clamped = clamped.max(min);
        }
        if let Some(max) = max {
            clamped = clamped.min(max);
        }
        clamped.is_finite().then_some(clamped)
    }

    fn fallback_value(&self) -> f64 {
        let (min, max) = self.bounds();
        min.or(max).unwrap_or(0.0)
    }

    /// Clamps the current value into `[min, max]`, canonicalizes the visible
    /// text, and returns the resulting value.
    pub fn clamp(&mut self) -> f64 {
        let value = self
            .clamped(self.value)
            .unwrap_or_else(|| self.fallback_value());
        self.set_value(value)
    }

    /// Parses `edit.text` into `value` when it is a finite decimal. The edit
    /// text is intentionally left untouched so intermediate user input is not
    /// reformatted while typing.
    pub fn sync_from_edit(&mut self) -> Option<f64> {
        let parsed = self.edit.text.trim().parse::<f64>().ok()?;
        if !parsed.is_finite() {
            return None;
        }
        self.value = self.clamped(parsed)?;
        Some(self.value)
    }

    /// Sets and clamps the value, then writes the canonical compact decimal
    /// representation into the edit model.
    pub fn set_value(&mut self, value: f64) -> f64 {
        let Some(value) = self.clamped(value) else {
            return self.value;
        };
        self.value = value;
        self.edit.replace_text(format_number(self.value));
        self.value
    }

    pub fn increment(&mut self) -> f64 {
        let base = if self.value.is_finite() {
            self.value
        } else {
            self.fallback_value()
        };
        self.set_value(base + self.small_change)
    }

    pub fn decrement(&mut self) -> f64 {
        let base = if self.value.is_finite() {
            self.value
        } else {
            self.fallback_value()
        };
        self.set_value(base - self.small_change)
    }

    pub fn increment_large(&mut self) -> f64 {
        let base = if self.value.is_finite() {
            self.value
        } else {
            self.fallback_value()
        };
        self.set_value(base + self.large_change)
    }

    pub fn decrement_large(&mut self) -> f64 {
        let base = if self.value.is_finite() {
            self.value
        } else {
            self.fallback_value()
        };
        self.set_value(base - self.large_change)
    }
}

impl Default for NumberBoxState {
    fn default() -> Self {
        Self::new(0.0)
    }
}

fn finite_bounds(min: f64, max: f64) -> (Option<f64>, Option<f64>) {
    let min = min.is_finite().then_some(min);
    let max = max.is_finite().then_some(max);
    match (min, max) {
        (Some(min), Some(max)) if min > max => (Some(max), Some(min)),
        bounds => bounds,
    }
}

fn can_spin(value: f64, min: f64, max: f64, increment: bool) -> bool {
    if !value.is_finite() {
        return false;
    }
    let (min, max) = finite_bounds(min, max);
    if increment {
        max.is_none_or(|max| value < max)
    } else {
        min.is_none_or(|min| value > min)
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    let mut text = format!("{value:.10}");
    while text.contains('.') && text.ends_with('0') {
        text.pop();
    }
    if text.ends_with('.') {
        text.pop();
    }
    text
}

/// Placement of NumberBox spin buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SpinButtonPlacementMode {
    /// Two adjacent buttons inside the right edge of the input.
    #[default]
    Inline,
    /// A compact affordance whose spinner is hosted in a popup.
    Compact,
    /// No spin buttons.
    Hidden,
}

type NumberAccess<S> = Rc<dyn for<'a> Fn(&'a mut S) -> &'a mut NumberBoxState>;

/// WinUI 3 numeric input with TextBox chrome, decimal input mode, keyboard
/// stepping, and inline or popup spin buttons.
pub struct NumberBox<S: 'static> {
    control: TextControl<S>,
    state_access: Option<NumberAccess<S>>,
    placement: SpinButtonPlacementMode,
    spin_popup_open: bool,
    value: f64,
    min: f64,
    max: f64,
    on_increment: Option<TxCallback<S>>,
    on_decrement: Option<TxCallback<S>>,
    on_toggle_spin_popup: Option<TxCallback<S>>,
}

impl<S: 'static> NumberBox<S> {
    pub fn new(key: impl Into<String>, state: &NumberBoxState) -> Self {
        let mut control = TextControl::new(key, &state.edit);
        control.input_mode = InputMode::Decimal;
        control.min_width = WinUiMetrics::default().numberbox_min_width;
        Self {
            control,
            state_access: None,
            placement: SpinButtonPlacementMode::default(),
            spin_popup_open: false,
            value: state.value,
            min: state.min,
            max: state.max,
            on_increment: None,
            on_decrement: None,
            on_toggle_spin_popup: None,
        }
    }

    /// Connects the control to the `NumberBoxState` inside application state.
    /// This enables editing synchronization, default arrow-key stepping, and
    /// default spin-button mutation before notification callbacks run.
    pub fn state_access(
        mut self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut NumberBoxState + 'static,
    ) -> Self {
        self.state_access = Some(Rc::new(access));
        self
    }

    /// Short alias for [`state_access`](Self::state_access).
    pub fn access(
        self,
        access: impl for<'a> Fn(&'a mut S) -> &'a mut NumberBoxState + 'static,
    ) -> Self {
        self.state_access(access)
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.control.header = Some(header.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.control.description = Some(description.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.control.placeholder = Some(placeholder.into());
        self
    }

    pub fn fonts(mut self, fonts: FontPreference) -> Self {
        self.control.fonts = Some(fonts);
        self
    }

    pub fn spin_button_placement(mut self, mode: SpinButtonPlacementMode) -> Self {
        self.placement = mode;
        self
    }

    /// Alias for [`spin_button_placement`](Self::spin_button_placement).
    pub fn placement(self, mode: SpinButtonPlacementMode) -> Self {
        self.spin_button_placement(mode)
    }

    /// Forces the compact spinner popup open for previews. Interactive apps
    /// own this boolean and update it from [`on_toggle_spin_popup`](Self::on_toggle_spin_popup).
    pub fn spin_popup_open(mut self, open: bool) -> Self {
        self.spin_popup_open = open;
        self
    }

    pub fn focused(mut self, focused: bool) -> Self {
        self.control.focused = focused;
        self
    }

    /// Hides Rune's caret so the application can draw its own — pair with
    /// [`crate::blinking_caret`] for WinUI's ~530 ms blink. The caret position is
    /// read from [`rune::Cx::caret`] keyed by this control's key.
    pub fn external_caret(mut self, external: bool) -> Self {
        self.control.external_caret = external;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.control.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.control.read_only = read_only;
        self
    }

    pub fn required(mut self, required: bool) -> Self {
        self.control.required = required;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.control.width = Some(width);
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.control.min_width = width;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.control.a11y_label = Some(label.into());
        self
    }

    /// Notification after the built-in increment path mutates the bound state.
    pub fn on_increment(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_increment = Some(Rc::new(f));
        self
    }

    /// Notification after the built-in decrement path mutates the bound state.
    pub fn on_decrement(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_decrement = Some(Rc::new(f));
        self
    }

    pub fn on_toggle_spin_popup(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.on_toggle_spin_popup = Some(Rc::new(f));
        self
    }

    pub fn on_submit(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.submit_handlers.push(Rc::new(f));
        self
    }

    pub fn on_input_change(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.control.input_change_handlers.push(Rc::new(f));
        self
    }

    pub fn on_focus_within_change(mut self, f: impl Fn(&mut S, bool, &mut Tx) + 'static) -> Self {
        self.control.on_focus_within = Some(Rc::new(f));
        self
    }

    fn prepare_control(mut self, theme: &WinUiTheme) -> Self {
        if let Some(access) = self.state_access.clone() {
            let edit_access = access.clone();
            self.control.on_edit = Some(Rc::new(move |s: &mut S| &mut edit_access(s).edit));

            let sync_access = access.clone();
            self.control.input_change_handlers.insert(
                0,
                Rc::new(move |s: &mut S, _tx: &mut Tx| {
                    sync_access(s).sync_from_edit();
                }),
            );

            let key_access = access.clone();
            let key_up = self.on_increment.clone();
            let key_down = self.on_decrement.clone();
            self.control.input_key_handlers.insert(
                0,
                Rc::new(
                    move |s: &mut S, ev: &rune::KeyEvent, tx: &mut Tx| match ev.key {
                        Key::Up => {
                            run_number_action(s, tx, &key_access, &key_up, NumberAction::Increment);
                            true
                        }
                        Key::Down => {
                            run_number_action(
                                s,
                                tx,
                                &key_access,
                                &key_down,
                                NumberAction::Decrement,
                            );
                            true
                        }
                        Key::PageUp => {
                            key_access(s).increment_large();
                            true
                        }
                        Key::PageDown => {
                            key_access(s).decrement_large();
                            true
                        }
                        _ => false,
                    },
                ),
            );
        }

        let enabled = !self.control.disabled && !self.control.read_only;
        match self.placement {
            SpinButtonPlacementMode::Inline => {
                self.control
                    .trailing
                    .push(self.inline_spinner(theme, enabled));
            }
            SpinButtonPlacementMode::Compact => {
                let key = format!("{}-compact-spin", self.control.key);
                self.control.trailing.push(subtle_icon_button(
                    key,
                    FluentIcon::ChevronDownSmall,
                    10.0,
                    30.0,
                    30.0,
                    theme,
                    enabled,
                    "Open number spinner",
                    self.on_toggle_spin_popup.clone(),
                ));
            }
            SpinButtonPlacementMode::Hidden => {}
        }
        self
    }

    fn inline_spinner(&self, theme: &WinUiTheme, enabled: bool) -> El {
        let base = self.control.key.clone();
        let up_enabled = enabled && can_spin(self.value, self.min, self.max, true);
        let down_enabled = enabled && can_spin(self.value, self.min, self.max, false);
        let up = self.action_callback(NumberAction::Increment);
        let down = self.action_callback(NumberAction::Decrement);
        row()
            .key(format!("{base}-inline-spin"))
            .self_stretch()
            .items_center()
            .child(
                inline_spin_button(
                    format!("{base}-increment"),
                    FluentIcon::ChevronUpMed,
                    theme,
                    up_enabled,
                    "Increase number",
                    up,
                )
                .ml(4.0),
            )
            .child(
                inline_spin_button(
                    format!("{base}-decrement"),
                    FluentIcon::ChevronDownMed,
                    theme,
                    down_enabled,
                    "Decrease number",
                    down,
                )
                .mr(4.0),
            )
    }

    fn action_callback(&self, action: NumberAction) -> Option<TxCallback<S>> {
        let access = self.state_access.clone()?;
        let user = match action {
            NumberAction::Increment => self.on_increment.clone(),
            NumberAction::Decrement => self.on_decrement.clone(),
        };
        Some(Rc::new(move |s: &mut S, tx: &mut Tx| {
            run_number_action(s, tx, &access, &user, action);
        }))
    }

    fn mount_compact_popup(&self, theme: &WinUiTheme, overlay: &mut OverlayLayer) {
        if self.placement != SpinButtonPlacementMode::Compact
            || !self.spin_popup_open
            || self.control.disabled
        {
            return;
        }
        let base = self.control.key.clone();
        // Non-modal transient light-dismiss layer: a modal sibling would make
        // the spinner popup itself inert.
        let close = self.on_toggle_spin_popup.clone();
        overlay.push(
            el().key(format!("{base}-spin-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(Color::TRANSPARENT)
                .hit()
                .press_focuses_below()
                .hover_passes_below()
                .wheel_dismiss_below(true)
                .a11y_hidden()
                .on_press_tx(move |s: &mut S, tx: &mut Tx| {
                    if let Some(close) = &close {
                        close(s, tx);
                    }
                }),
        );

        let up_enabled = can_spin(self.value, self.min, self.max, true);
        let down_enabled = can_spin(self.value, self.min, self.max, false);
        let mut items = col().padding(6.0).gap(4.0);
        items.push_child(subtle_icon_button(
            format!("{base}-popup-increment"),
            FluentIcon::ChevronUpMed,
            16.0,
            36.0,
            36.0,
            theme,
            up_enabled,
            "Increase number",
            self.action_callback(NumberAction::Increment),
        ));
        items.push_child(subtle_icon_button(
            format!("{base}-popup-decrement"),
            FluentIcon::ChevronDownMed,
            16.0,
            36.0,
            36.0,
            theme,
            down_enabled,
            "Decrease number",
            self.action_callback(NumberAction::Decrement),
        ));
        // Native template geometry (`UpDownPopup`): the popup sits at the
        // compact spin indicator with `NumberBoxPopupHorizonalOffset=-21` and
        // `NumberBoxPopupVerticalOffset=-27`. The horizontal token is measured
        // in XAML from the indicator cell's left edge; Rune measures the gap
        // of a `Side::Right` overlay from the anchor's right edge, so the
        // equivalent gap is `-21` minus the 30 px indicator width — `-51`.
        // The vertical token is the numeric centering of the native 86 px
        // popup on the 32 px input (`-(86 - 32) / 2`); because Rune's
        // `Align::Center` centers on the cross axis and the compact indicator
        // is itself vertically centered in the input, center alignment
        // reproduces that relationship exactly and stays correct if the
        // popup height changes. The result overlaps the input interior: the
        // popup's right edge lands a few pixels inside the indicator's right
        // edge, as in the native control.
        let spin_key = format!("{base}-compact-spin");
        let popup_gap = -21.0 - 30.0;
        let mut popup = surface_flyout(theme)
            .key(format!("{base}-spin-popup"))
            .anchored_fit(spin_key, rune::Side::Right, rune::Align::Center, popup_gap)
            .anchored_round()
            .role("menu")
            .label("Number spinner");
        popup.push_child(items);
        overlay.push(popup);
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        self.prepare_control(theme).control.build(theme)
    }

    /// Builds the input and mounts the compact spinner popup into `overlay`
    /// when [`spin_popup_open`](Self::spin_popup_open) is true.
    pub fn build_with_overlay(mut self, theme: &WinUiTheme, overlay: &mut OverlayLayer) -> El {
        self = self.prepare_control(theme);
        self.mount_compact_popup(theme, overlay);
        self.control.build(theme)
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

fn inline_spin_button<S: 'static>(
    key: impl Into<String>,
    icon: FluentIcon,
    theme: &WinUiTheme,
    enabled: bool,
    label: impl Into<String>,
    on_press: Option<TxCallback<S>>,
) -> El {
    let ink = if enabled {
        theme.colors.text_secondary
    } else {
        theme.colors.text_disabled
    };
    // `NumberBoxSpinButtonStyle`: `MinWidth` 32, vertically stretched, with
    // `NumberBoxSpinButtonBorderThickness` `0,1,1,1` (XAML left,top,right,bottom)
    // in the text-control border brush. The missing left edge keeps the seam
    // between the two flush buttons a single pixel: it is the increase
    // button's right border. In Rune's `[top, right, bottom, left]` order that
    // is `[1, 1, 1, 0]`.
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .w(32.0)
        .self_stretch()
        .center()
        .radius(3.0)
        .fill(Color::TRANSPARENT)
        .border_sides([1.0, 1.0, 1.0, 0.0], theme.colors.control_stroke_default)
        .focus_ring(2.0, 1.0, theme.colors.focus_stroke_outer)
        .focus_ring_radius(5.0)
        .child(icon.el(14.0, ink));
    if enabled {
        button = button
            .hit()
            .focusable(true)
            .cursor(rune::Cursor::Pointer)
            .preserve_focus_on_press(true)
            .hover_alone()
            .hover_fill(theme.colors.subtle_fill_secondary)
            .press_fill(theme.colors.subtle_fill_tertiary);
        if let Some(on_press) = on_press {
            button = button.on_press_tx(move |s: &mut S, tx: &mut Tx| on_press(s, tx));
        }
    } else {
        button = button.disabled(true).focusable(false);
    }
    control_micro_motion(button)
}

#[derive(Clone, Copy)]
enum NumberAction {
    Increment,
    Decrement,
}

fn run_number_action<S: 'static>(
    s: &mut S,
    tx: &mut Tx,
    access: &NumberAccess<S>,
    user: &Option<TxCallback<S>>,
    action: NumberAction,
) {
    let increment = matches!(action, NumberAction::Increment);
    {
        let state = access(s);
        if !can_spin(state.value, state.min, state.max, increment) {
            return;
        }
    }
    match action {
        NumberAction::Increment => {
            access(s).increment();
        }
        NumberAction::Decrement => {
            access(s).decrement();
        }
    }
    if let Some(user) = user {
        user(s, tx);
    }
}

/// Convenience constructor for a WinUI [`NumberBox`].
pub fn number_box<S: 'static>(key: impl Into<String>, state: &NumberBoxState) -> NumberBox<S> {
    NumberBox::new(key, state)
}
