//! WinUI 3 segmented `TimePicker` and its looping-selector flyout.

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Side, col, el, row, text};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme, control_elevation_border};

use winui_controls_core::primitives::{
    apply_control_state, apply_focus_visual, apply_interactive_elevation_border,
    bind_interaction_fill, control_micro_motion, interaction_fill, surface_flyout,
    wire_interaction_fill,
};
use winui_controls_core::{ControlState, OverlayLayer};

use super::date::WinUiTime;

type Act<S> = Rc<dyn Fn(&mut S) + 'static>;
type TimeCb<S> = Rc<dyn Fn(&mut S, WinUiTime) + 'static>;

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

fn light_dismiss<S: 'static>(key: String, close: Option<Act<S>>) -> El {
    let mut layer = el()
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::TRANSPARENT)
        .hit()
        .press_focuses_below()
        .hover_passes_below()
        .wheel_dismiss_below(true)
        .a11y_hidden();
    if let Some(close) = close {
        layer = layer.on_press(move |s: &mut S| close(s));
    }
    layer
}

fn selector_row<S: 'static>(
    key: String,
    label: String,
    selected: bool,
    theme: &WinUiTheme,
    press: Act<S>,
) -> El {
    let c = &theme.colors;
    let ink = if selected {
        c.text_on_accent_aa_primary
    } else {
        c.text_primary
    };
    // LoopingSelectorItem: the 40 px item slot is inset by the 4,2,4,2 item margin, and the
    // state fill lives on the inner Root grid. Selected items keep SubtleFillColorSecondary
    // as their base fill — the accent band and on-accent text tint are a separate overlay.
    // Native state changes are discrete keyframes, so they apply instantly.
    let interaction = interaction_fill(
        &format!("{key}-bg"),
        if selected {
            c.subtle_fill_secondary
        } else {
            c.subtle_fill_transparent
        },
        c.subtle_fill_secondary,
        c.subtle_fill_tertiary,
    );
    let mut row = el()
        .key(key)
        .role("option")
        .label(label.clone())
        .checked(selected)
        .h(40.0)
        .mx(4.0)
        .my(2.0)
        .center()
        .hit()
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .press_color(c.text_secondary)
        .child(bind_interaction_fill(
            el().pin(Some(4.0), Some(2.0), Some(4.0), Some(2.0))
                .radius(4.0)
                .a11y_hidden(),
            &interaction,
            true,
        ))
        .child(
            text(label)
                .font(theme.typeface().body)
                .color(ink)
                .align(Align::Center)
                .a11y_hidden(),
        );
    row = wire_interaction_fill::<S>(row, interaction);
    row = apply_focus_visual(row, theme, 4.0);
    row.on_press(move |s: &mut S| press(s))
}

struct SelectorOption<S> {
    key: String,
    label: String,
    press: Act<S>,
}

fn highlight_band(key: String, theme: &WinUiTheme) -> El {
    el().key(key)
        // Selector columns are 220 px tall (5 items at the 44 px LoopingSelectorItem
        // pitch), so the 40 px band centers at y = 90.
        .pin(Some(4.0), Some(90.0), Some(4.0), None)
        .h(40.0)
        .radius(4.0)
        .fill(theme.colors.accent_aa_fill_default)
        .a11y_hidden()
}

fn looping_selector_column<S: 'static>(
    key: String,
    weight: f32,
    item_count: usize,
    selected_index: usize,
    theme: &WinUiTheme,
    build_option: impl Fn(usize) -> SelectorOption<S>,
) -> El {
    assert!(
        item_count > 0,
        "looping selector requires at least one item"
    );
    assert!(selected_index < item_count, "selected index out of range");

    let mut rows = Vec::with_capacity(5);
    let mut used_indices = Vec::with_capacity(5);
    for (position, offset) in (-2isize..=2).enumerate() {
        let index = (selected_index as isize + offset).rem_euclid(item_count as isize) as usize;
        if (index == selected_index && offset != 0) || used_indices.contains(&index) {
            rows.push(
                el().key(format!("{key}-empty-{position}"))
                    .h(40.0)
                    .mx(4.0)
                    .my(2.0)
                    .a11y_hidden(),
            );
        } else {
            used_indices.push(index);
            let option = build_option(index);
            rows.push(selector_row(
                option.key,
                option.label,
                index == selected_index,
                theme,
                option.press,
            ));
        }
    }

    // LoopingSelectorItem pitch is ItemHeight(40) + Margin(4,2,4,2) = 44 px; five visible
    // slots make the 220 px selector area. The item margin lives on each row so the
    // column keeps its exact star width.
    col()
        .key(key)
        .grow(weight)
        .min_w(0.0)
        .h(220.0)
        .items_stretch()
        .children(rows)
}

fn action_button<S: 'static>(
    key: String,
    label: &'static str,
    icon: FluentIcon,
    theme: &WinUiTheme,
    press: Act<S>,
) -> El {
    let c = &theme.colors;
    let mut button = el()
        .key(key)
        .role("button")
        .label(label)
        .grow(1.0)
        .h(33.0)
        .center()
        .radius(4.0)
        .fill(c.subtle_fill_transparent)
        .hover_fill(c.subtle_fill_secondary)
        .press_fill(c.subtle_fill_tertiary)
        .hit()
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .child(icon.el(16.0, c.text_primary));
    if theme.mode.is_high_contrast() {
        button = button.border(1.0, c.control_stroke_default);
    }
    button = control_micro_motion(button);
    button = apply_focus_visual(button, theme, 4.0);
    button.on_press(move |s: &mut S| press(s))
}

/// WinUI 3 `TimePicker` in 12-hour or 24-hour form.
///
/// `time` is the committed trigger value. Popup row presses report tentative values through
/// `on_pending_change`; Accept reports the pending time through `on_accept`/`on_change`.
pub struct TimePicker<S> {
    key: String,
    header: Option<String>,
    time: Option<WinUiTime>,
    pending_time: Option<WinUiTime>,
    open: bool,
    use_24_hour: bool,
    minute_increment: u8,
    disabled: bool,
    state: ControlState,
    width: Option<f32>,
    on_toggle: Option<Act<S>>,
    on_close: Option<Act<S>>,
    on_pending_change: Option<TimeCb<S>>,
    on_accept: Option<TimeCb<S>>,
}

impl<S: 'static> TimePicker<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            time: None,
            pending_time: None,
            open: false,
            use_24_hour: false,
            minute_increment: 1,
            disabled: false,
            state: ControlState::Rest,
            width: None,
            on_toggle: None,
            on_close: None,
            on_pending_change: None,
            on_accept: None,
        }
    }
    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }
    pub fn time(mut self, time: Option<WinUiTime>) -> Self {
        self.time = time;
        self
    }
    pub fn pending_time(mut self, time: Option<WinUiTime>) -> Self {
        self.pending_time = time;
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn use_24_hour(mut self, use_24_hour: bool) -> Self {
        self.use_24_hour = use_24_hour;
        self
    }
    pub fn minute_increment(mut self, increment: u8) -> Self {
        self.minute_increment = increment.clamp(1, 30);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn state(mut self, state: ControlState) -> Self {
        self.state = state;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn on_toggle(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(f));
        self
    }
    pub fn on_close(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_close = Some(Rc::new(f));
        self
    }
    pub fn on_pending_change(mut self, f: impl Fn(&mut S, WinUiTime) + 'static) -> Self {
        self.on_pending_change = Some(Rc::new(f));
        self
    }
    pub fn on_accept(mut self, f: impl Fn(&mut S, WinUiTime) + 'static) -> Self {
        self.on_accept = Some(Rc::new(f));
        self
    }
    pub fn on_change(self, f: impl Fn(&mut S, WinUiTime) + 'static) -> Self {
        self.on_accept(f)
    }
    pub fn trigger_key(&self) -> String {
        key_suffix(&self.key, "trigger")
    }

    fn increment(&self) -> u8 {
        self.minute_increment.clamp(1, 30)
    }

    fn snapped(&self, time: WinUiTime) -> WinUiTime {
        let inc = self.increment();
        WinUiTime::new(time.hour, (time.minute / inc) * inc)
    }

    fn segment(
        text_value: String,
        placeholder: &'static str,
        has_value: bool,
        weight: f32,
        left: bool,
        theme: &WinUiTheme,
        disabled: bool,
        key: String,
    ) -> El {
        let color = if disabled {
            theme.colors.text_disabled
        } else if has_value {
            theme.colors.text_primary
        } else {
            theme.colors.text_secondary
        };
        let mut segment = el().key(key).grow(weight).min_w(0.0).h_full().center_y();
        segment = if left {
            segment.pl(10.0)
        } else {
            segment.center()
        };
        segment.child(
            text(if has_value {
                text_value
            } else {
                placeholder.into()
            })
            .font(theme.typeface().body)
            .color(color)
            .align(if left { Align::Start } else { Align::Center })
            .a11y_hidden(),
        )
    }

    /// Trigger spacer rectangles use `ControlStrokeColorDefault`; the flyout's use
    /// `DividerStrokeColorDefault` (TimePickerSpacerFill vs TimePickerFlyoutPresenterSpacerFill).
    fn divider(theme: &WinUiTheme) -> El {
        el().w(1.0)
            .h_full()
            .fill(theme.colors.control_stroke_default)
            .a11y_hidden()
    }

    fn popup_divider(theme: &WinUiTheme) -> El {
        el().w(1.0)
            .h_full()
            .fill(theme.colors.divider_stroke_default)
            .a11y_hidden()
    }

    fn option_press(&self, next: WinUiTime) -> Act<S> {
        match self.on_pending_change.clone() {
            Some(f) => Rc::new(move |s: &mut S| f(s, next)),
            None => Rc::new(|_| {}),
        }
    }

    fn popup_columns(&self, theme: &WinUiTheme, pending: WinUiTime) -> El {
        let use_24_hour = self.use_24_hour;
        let hour_count = if use_24_hour { 24 } else { 12 };
        let selected_hour_index = if use_24_hour {
            usize::from(pending.hour)
        } else {
            usize::from(pending.hour_12() - 1)
        };
        let hour = looping_selector_column::<S>(
            key_suffix(&self.key, "hour-scroll"),
            1.0,
            hour_count,
            selected_hour_index,
            theme,
            |index| {
                let hour = if use_24_hour {
                    index as u8
                } else {
                    index as u8 + 1
                };
                let next = if use_24_hour {
                    pending.with_hour(hour)
                } else {
                    WinUiTime::from_12h(hour, pending.minute, pending.is_pm())
                };
                SelectorOption {
                    key: format!("{}-hour-option-{hour}", self.key),
                    label: hour.to_string(),
                    press: self.option_press(next),
                }
            },
        );

        let inc = self.increment();
        let minute_count = (60 + usize::from(inc) - 1) / usize::from(inc);
        let minute = looping_selector_column::<S>(
            key_suffix(&self.key, "minute-scroll"),
            1.0,
            minute_count,
            usize::from(pending.minute / inc),
            theme,
            |index| {
                let minute = index as u8 * inc;
                SelectorOption {
                    key: format!("{}-minute-option-{minute}", self.key),
                    label: format!("{minute:02}"),
                    press: self.option_press(pending.with_minute(minute)),
                }
            },
        );

        let mut columns = vec![
            highlight_band(key_suffix(&self.key, "highlight-band"), theme),
            hour,
            Self::popup_divider(theme),
            minute,
        ];

        if !self.use_24_hour {
            columns.push(Self::popup_divider(theme));
            columns.push(looping_selector_column::<S>(
                key_suffix(&self.key, "period-scroll"),
                1.0,
                2,
                if pending.is_pm() { 1 } else { 0 },
                theme,
                |index| {
                    let pm = index == 1;
                    let name = if pm { "PM" } else { "AM" };
                    SelectorOption {
                        key: format!("{}-period-option-{name}", self.key),
                        label: name.into(),
                        press: self.option_press(pending.with_pm(pm)),
                    }
                },
            ));
        }
        row()
            .key(key_suffix(&self.key, "selector-columns"))
            .w_full()
            .h(220.0)
            .children(columns)
    }

    fn action_bar(&self, theme: &WinUiTheme, pending: WinUiTime) -> El {
        let accept = self.on_accept.clone();
        let close = self.on_close.clone();
        let accept_press: Act<S> = Rc::new(move |s: &mut S| {
            if let Some(accept) = &accept {
                accept(s, pending);
            }
            if let Some(close) = &close {
                close(s);
            }
        });
        let dismiss: Act<S> = match self.on_close.clone() {
            Some(close) => Rc::new(move |s: &mut S| close(s)),
            None => Rc::new(|_| {}),
        };
        col()
            .key(key_suffix(&self.key, "actions"))
            .h(41.0)
            .children([
                el().h(1.0)
                    .absolute(0.0, 0.0)
                    .w_full()
                    .fill(theme.colors.divider_stroke_default)
                    .a11y_hidden(),
                row()
                    .h(41.0)
                    .w_full()
                    .px(4.0)
                    .center_y()
                    .gap(4.0)
                    .children([
                        action_button(
                            key_suffix(&self.key, "accept"),
                            "Accept time",
                            FluentIcon::Checkmark,
                            theme,
                            accept_press,
                        ),
                        action_button(
                            key_suffix(&self.key, "dismiss"),
                            "Dismiss time picker",
                            FluentIcon::Dismiss,
                            theme,
                            dismiss,
                        ),
                    ]),
            ])
    }

    pub fn build(self, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
        let metrics = WinUiMetrics::default();
        let radii = WinUiRadii::default();
        let state = if self.disabled {
            ControlState::Disabled
        } else {
            self.state
        };
        let disabled = state == ControlState::Disabled;
        let trigger_key = self.trigger_key();
        let width = self.width;
        let time = self.time;
        let hour = time
            .map(|t| {
                if self.use_24_hour {
                    t.hour.to_string()
                } else {
                    t.hour_12().to_string()
                }
            })
            .unwrap_or_default();
        let minute = time.map(|t| format!("{:02}", t.minute)).unwrap_or_default();
        let period = time
            .map(|t| if t.is_pm() { "PM" } else { "AM" }.into())
            .unwrap_or_default();
        // The trigger's three columns are all Width="*" in the native template, so hour,
        // minute, and AM/PM share the width equally in both 12- and 24-hour modes.
        let weight = 1.0;
        let mut parts = vec![
            Self::segment(
                hour,
                "hour",
                time.is_some(),
                weight,
                false,
                theme,
                disabled,
                key_suffix(&self.key, "hour-text"),
            ),
            Self::divider(theme),
            Self::segment(
                minute,
                "minute",
                time.is_some(),
                weight,
                false,
                theme,
                disabled,
                key_suffix(&self.key, "minute-text"),
            ),
        ];
        if !self.use_24_hour {
            parts.push(Self::divider(theme));
            parts.push(Self::segment(
                period,
                "AM",
                time.is_some(),
                1.0,
                false,
                theme,
                disabled,
                key_suffix(&self.key, "period-text"),
            ));
        }
        let content = row().w_full().h(32.0).children(parts);
        let mut trigger = el()
            .key(trigger_key.clone())
            .role("combobox")
            .label(self.header.clone().unwrap_or_else(|| "Time picker".into()))
            .expanded(self.open)
            .min_h(metrics.button_min_height)
            .radius(radii.control)
            .clip_rounded(radii.control)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .child(content);
        trigger = if let Some(width) = width {
            trigger.w(width)
        } else {
            trigger.min_w(metrics.timepicker_min_width)
        }
        .max_w(metrics.timepicker_max_width);
        trigger = apply_control_state(
            trigger,
            state,
            theme.colors.control_fill_default,
            theme.colors.control_fill_secondary,
            theme.colors.control_fill_tertiary,
            theme.colors.control_fill_disabled,
        );
        trigger = apply_interactive_elevation_border(
            trigger,
            control_elevation_border(theme.mode, &theme.colors),
            1.0,
            theme.colors.control_stroke_default,
        );
        trigger = apply_focus_visual(trigger, theme, radii.control);
        // TimePickerButtonForegroundPressed is TextFillColorSecondary.
        trigger = trigger.press_color(theme.colors.text_secondary);
        if !disabled {
            if let Some(toggle) = self.on_toggle.clone() {
                trigger = trigger.on_press(move |s: &mut S| toggle(s));
            }
        }

        if self.open && !disabled {
            overlays.push(light_dismiss(
                key_suffix(&self.key, "light-dismiss"),
                self.on_close.clone(),
            ));
            let raw = self
                .pending_time
                .or(self.time)
                .unwrap_or_else(|| WinUiTime::new(12, 0));
            let pending = self.snapped(raw);
            let popup_width = metrics.timepicker_min_width;
            let body = col().w_full().children([
                self.popup_columns(theme, pending),
                self.action_bar(theme, pending),
            ]);
            overlays.push(
                surface_flyout(theme)
                    .key(key_suffix(&self.key, "popup"))
                    .radius(radii.control)
                    .w(popup_width)
                    .h_fit()
                    .max_h(398.0)
                    .child(body)
                    .anchored_fit(trigger_key, Side::Bottom, Align::Start, 4.0)
                    .anchored_round(),
            );
        }

        let mut root = col().key(self.key).gap(4.0);
        if let Some(header) = self.header {
            root = root.child(
                text(header)
                    .font(theme.typeface().body)
                    .color(if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_primary
                    })
                    .a11y_hidden(),
            );
        }
        root.child(trigger).disabled(disabled)
    }
}
