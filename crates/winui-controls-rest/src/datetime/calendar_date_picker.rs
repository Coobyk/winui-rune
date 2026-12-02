//! WinUI 3 `CalendarDatePicker` trigger and anchored calendar flyout.

use std::rc::Rc;

use rune::{Align, Color, Cursor, El, Side, col, el, row, text};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiRadii, WinUiTheme, control_elevation_border};

use winui_controls_core::primitives::{
    apply_control_state, apply_focus_visual, apply_interactive_elevation_border,
};
use winui_controls_core::{ControlState, OverlayLayer};

use super::calendar_view::CalendarView;
use super::date::WinUiDate;

type Act<S> = Rc<dyn Fn(&mut S) + 'static>;
type Select<S> = Rc<dyn Fn(&mut S, WinUiDate) + 'static>;
type Navigate<S> = Rc<dyn Fn(&mut S, i32, u8) + 'static>;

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

/// WinUI 3 `CalendarDatePicker`: a 32 px date trigger plus an anchored `CalendarView` flyout.
pub struct CalendarDatePicker<S> {
    key: String,
    header: Option<String>,
    placeholder: String,
    date: Option<WinUiDate>,
    display_month: Option<(i32, u8)>,
    today: Option<WinUiDate>,
    blackout_dates: Vec<WinUiDate>,
    open: bool,
    disabled: bool,
    state: ControlState,
    width: Option<f32>,
    min_width: f32,
    on_toggle: Option<Act<S>>,
    on_close: Option<Act<S>>,
    on_select_date: Option<Select<S>>,
    on_navigate_month: Option<Navigate<S>>,
}

impl<S: 'static> CalendarDatePicker<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            placeholder: "Pick a date".into(),
            date: None,
            display_month: None,
            today: Some(WinUiDate::today()),
            blackout_dates: Vec::new(),
            open: false,
            disabled: false,
            state: ControlState::Rest,
            width: None,
            min_width: 160.0,
            on_toggle: None,
            on_close: None,
            on_select_date: None,
            on_navigate_month: None,
        }
    }

    pub fn header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
    pub fn date(mut self, date: Option<WinUiDate>) -> Self {
        self.date = date;
        self
    }
    pub fn display_month(mut self, year: i32, month: u8) -> Self {
        assert!((1..=12).contains(&month));
        self.display_month = Some((year, month));
        self
    }
    pub fn today(mut self, date: Option<WinUiDate>) -> Self {
        self.today = date;
        self
    }
    pub fn blackout_dates(mut self, dates: impl IntoIterator<Item = WinUiDate>) -> Self {
        self.blackout_dates = dates.into_iter().collect();
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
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
    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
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
    pub fn on_select_date(mut self, f: impl Fn(&mut S, WinUiDate) + 'static) -> Self {
        self.on_select_date = Some(Rc::new(f));
        self
    }
    pub fn on_navigate_month(mut self, f: impl Fn(&mut S, i32, u8) + 'static) -> Self {
        self.on_navigate_month = Some(Rc::new(f));
        self
    }

    pub fn trigger_key(&self) -> String {
        key_suffix(&self.key, "trigger")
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
        let shown = self
            .date
            .map(WinUiDate::format_long)
            .unwrap_or_else(|| self.placeholder.clone());
        // CalendarDatePicker's DateText always uses TextFillColorPrimary — there is no
        // placeholder-secondary state in the native style (unlike DatePicker's HasNoDate).
        // The calendar glyph is the one element that dims: Selected state flips it to
        // TextFillColorPrimary, otherwise it stays TextFillColorSecondary.
        let ink = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };
        let icon_ink = if disabled {
            theme.colors.text_disabled
        } else if self.date.is_some() {
            theme.colors.text_primary
        } else {
            theme.colors.text_secondary
        };

        let content = row()
            .w_full()
            .h(32.0)
            .center_y()
            .child(
                el().grow(1.0).h_full().center_y().pl(12.0).child(
                    text(shown)
                        .font(theme.typeface().body)
                        .color(ink)
                        // DateText Padding="12,0,0,2": the 2 px bottom inset lifts the
                        // text 1 px above vertical center.
                        .pb(2.0)
                        .a11y_hidden(),
                ),
            )
            .child(
                el().w(32.0)
                    .h_full()
                    .center()
                    .child(FluentIcon::Calendar.el(12.0, icon_ink)),
            );
        let mut trigger = el()
            .key(trigger_key.clone())
            .role("combobox")
            .label(
                self.header
                    .clone()
                    .unwrap_or_else(|| "Calendar date picker".into()),
            )
            .expanded(self.open)
            .min_h(metrics.button_min_height)
            .min_w(self.min_width)
            .radius(radii.control)
            .clip_rounded(radii.control)
            .hit()
            .focusable(!disabled)
            .press_on_return()
            .cursor(Cursor::Pointer)
            .child(content);
        if let Some(width) = self.width {
            trigger = trigger.w(width);
        }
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
        // CalendarDatePickerButtonForegroundPressed is TextFillColorSecondary.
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
            let base_date = self.date.unwrap_or_else(WinUiDate::today);
            let (year, month) = self
                .display_month
                .unwrap_or((base_date.year, base_date.month));
            let mut calendar =
                CalendarView::<S>::new(key_suffix(&self.key, "calendar"), year, month)
                    .selected_date(self.date)
                    .today(self.today)
                    .blackout_dates(self.blackout_dates.clone())
                    .popup(true)
                    .width(300.0);
            let select = self.on_select_date.clone();
            let close = self.on_close.clone();
            calendar = calendar.on_select_date(move |s: &mut S, date| {
                if let Some(select) = &select {
                    select(s, date);
                }
                if let Some(close) = &close {
                    close(s);
                }
            });
            if let Some(navigate) = self.on_navigate_month.clone() {
                calendar = calendar.on_navigate_month(move |s: &mut S, y, m| navigate(s, y, m));
            }
            overlays.push(
                el().key(key_suffix(&self.key, "popup"))
                    .w_fit()
                    .h_fit()
                    .child(calendar.build(theme))
                    .anchored_fit(trigger_key, Side::Bottom, Align::Start, 4.0)
                    .anchored_round(),
            );
        }

        let mut root = col().key(self.key).gap(8.0);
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
