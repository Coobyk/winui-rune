//! WinUI 3 segmented `TimePicker` and its looping-selector flyout.

use std::rc::Rc;

use rune::{col, el, row, text, Align, Color, Cursor, El, ScrollSpec, Side};
use winui_icons::FluentIcon;
use winui_tokens::{control_elevation_border, WinUiMetrics, WinUiRadii, WinUiTheme, WinUiType};

use crate::primitives::{
    apply_control_state, apply_elevation_border, apply_focus_visual, surface_flyout,
};
use crate::{ControlState, OverlayLayer};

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
    let mut row = el()
        .key(key)
        .role("option")
        .label(label.clone())
        .checked(selected)
        .w_full()
        .h(40.0)
        .center()
        .radius(4.0)
        .fill(if selected {
            c.accent_aa_fill_default
        } else {
            c.subtle_fill_transparent
        })
        .hover_fill(if selected {
            c.accent_aa_fill_secondary
        } else {
            c.subtle_fill_secondary
        })
        .press_fill(if selected {
            c.accent_aa_fill_tertiary
        } else {
            c.subtle_fill_tertiary
        })
        .hit()
        .focusable(true)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .child(
            text(label)
                .font(WinUiType::medeo().body)
                .color(if selected {
                    c.text_on_accent_aa_primary
                } else {
                    c.text_primary
                })
                .align(Align::Center)
                .a11y_hidden(),
        );
    row = apply_focus_visual(row, theme, 4.0);
    row.on_press(move |s: &mut S| press(s))
}

fn scroll_column<S: 'static>(
    key: String,
    rows: Vec<El>,
    selected_key: Option<String>,
    weight: f32,
) -> El {
    let mut column = col()
        .key(key.clone())
        .grow(weight)
        .min_w(0.0)
        .h(200.0)
        .scroll(ScrollSpec::default())
        .children(rows);
    if let Some(selected) = selected_key {
        column = column.on_mount(move |_: &mut S, tx| {
            tx.scroll_center_in_instant(key.clone(), selected.clone())
        });
    }
    column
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
        .h(32.0)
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
            .font(WinUiType::medeo().body)
            .color(color)
            .align(if left { Align::Start } else { Align::Center })
            .a11y_hidden(),
        )
    }

    fn divider(theme: &WinUiTheme) -> El {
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
        let mut columns = Vec::new();
        let mut hour_rows = Vec::new();
        if self.use_24_hour {
            for hour in 0..24u8 {
                let next = pending.with_hour(hour);
                hour_rows.push(selector_row(
                    format!("{}-hour-option-{hour}", self.key),
                    hour.to_string(),
                    pending.hour == hour,
                    theme,
                    self.option_press(next),
                ));
            }
        } else {
            for hour in 1..=12u8 {
                let next = WinUiTime::from_12h(hour, pending.minute, pending.is_pm());
                hour_rows.push(selector_row(
                    format!("{}-hour-option-{hour}", self.key),
                    hour.to_string(),
                    pending.hour_12() == hour,
                    theme,
                    self.option_press(next),
                ));
            }
        }
        let selected_hour = if self.use_24_hour {
            pending.hour
        } else {
            pending.hour_12()
        };
        columns.push(scroll_column::<S>(
            key_suffix(&self.key, "hour-scroll"),
            hour_rows,
            Some(format!("{}-hour-option-{selected_hour}", self.key)),
            1.0,
        ));

        columns.push(Self::divider(theme));
        let inc = self.increment();
        let mut minute_rows = Vec::new();
        let mut minute = 0u8;
        while minute < 60 {
            let next = pending.with_minute(minute);
            minute_rows.push(selector_row(
                format!("{}-minute-option-{minute}", self.key),
                format!("{minute:02}"),
                pending.minute == minute,
                theme,
                self.option_press(next),
            ));
            minute = minute.saturating_add(inc);
            if minute == 0 {
                break;
            }
        }
        columns.push(scroll_column::<S>(
            key_suffix(&self.key, "minute-scroll"),
            minute_rows,
            Some(format!("{}-minute-option-{}", self.key, pending.minute)),
            1.0,
        ));

        if !self.use_24_hour {
            columns.push(Self::divider(theme));
            let rows = [("AM", false), ("PM", true)]
                .into_iter()
                .map(|(name, pm)| {
                    selector_row(
                        format!("{}-period-option-{name}", self.key),
                        name.into(),
                        pending.is_pm() == pm,
                        theme,
                        self.option_press(pending.with_pm(pm)),
                    )
                })
                .collect();
            columns.push(scroll_column::<S>(
                key_suffix(&self.key, "period-scroll"),
                rows,
                Some(format!(
                    "{}-period-option-{}",
                    self.key,
                    if pending.is_pm() { "PM" } else { "AM" }
                )),
                0.8,
            ));
        }
        row()
            .key(key_suffix(&self.key, "selector-columns"))
            .w_full()
            .h(200.0)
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
                    .w_full()
                    .fill(theme.colors.divider_stroke_default)
                    .a11y_hidden(),
                row()
                    .h(40.0)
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
        let weight = if self.use_24_hour { 1.0 } else { 0.85 };
        let mut parts = vec![
            Self::segment(
                hour,
                "hour",
                time.is_some(),
                weight,
                true,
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
                0.8,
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
        };
        trigger = apply_control_state(
            trigger,
            state,
            theme.colors.control_fill_default,
            theme.colors.control_fill_secondary,
            theme.colors.control_fill_tertiary,
            theme.colors.control_fill_disabled,
        );
        trigger = apply_elevation_border(
            trigger,
            control_elevation_border(theme.mode, &theme.colors),
            1.0,
        );
        trigger = apply_focus_visual(trigger, theme, radii.control);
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
            let popup_width = width
                .unwrap_or(metrics.timepicker_min_width)
                .max(metrics.timepicker_min_width);
            let body = col().w_full().children([
                self.popup_columns(theme, pending),
                self.action_bar(theme, pending),
            ]);
            overlays.push(
                surface_flyout(theme)
                    .key(key_suffix(&self.key, "popup"))
                    .w(popup_width)
                    .h_fit()
                    .max_h(398.0)
                    .child(body)
                    .anchored_fit(trigger_key, Side::Bottom, Align::Start, 4.0)
                    .anchored_round(),
            );
        }

        let mut root = col().key(self.key).gap(8.0);
        if let Some(header) = self.header {
            root = root.child(
                text(header)
                    .font(WinUiType::medeo().body)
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
