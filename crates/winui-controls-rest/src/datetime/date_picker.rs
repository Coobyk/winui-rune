//! WinUI 3 segmented `DatePicker` and its looping-selector flyout.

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

use super::date::WinUiDate;

type Act<S> = Rc<dyn Fn(&mut S) + 'static>;
type DateCb<S> = Rc<dyn Fn(&mut S, WinUiDate) + 'static>;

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

fn row_text(content: String, color: Color, theme: &WinUiTheme) -> El {
    text(content)
        .font(theme.typeface().body)
        .color(color)
        .align(Align::Center)
        .a11y_hidden()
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
    // state fill lives on the inner Root grid (inset another 4,2). Selected items keep
    // SubtleFillColorSecondary as their base fill — the accent highlight band and the
    // on-accent text tint are a separate overlay, not the item state. All native state
    // changes here are discrete ObjectAnimationUsingKeyFrames, so they are instant.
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
        .child(row_text(label, ink, theme));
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
    // slots make the 220 px selector area. The 4,2,4,2 item margin lives on each row so
    // the column keeps its exact star width (132*:78*:78* in the flyout presenter).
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

/// WinUI 3 `DatePicker` with month/day/year segments and a three-column selector flyout.
///
/// `date` is the committed value shown in the trigger. While open, row presses report a
/// normalized tentative value through `on_pending_change`; the check button reports that value
/// through `on_accept` (also aliased as `on_change`) and the application closes the flyout.
pub struct DatePicker<S> {
    key: String,
    header: Option<String>,
    date: Option<WinUiDate>,
    pending_date: Option<WinUiDate>,
    open: bool,
    disabled: bool,
    state: ControlState,
    width: Option<f32>,
    year_range: Option<(i32, i32)>,
    on_toggle: Option<Act<S>>,
    on_close: Option<Act<S>>,
    on_pending_change: Option<DateCb<S>>,
    on_accept: Option<DateCb<S>>,
}

impl<S: 'static> DatePicker<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            header: None,
            date: None,
            pending_date: None,
            open: false,
            disabled: false,
            state: ControlState::Rest,
            width: None,
            year_range: None,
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
    pub fn date(mut self, date: Option<WinUiDate>) -> Self {
        self.date = date;
        self
    }
    pub fn pending_date(mut self, date: Option<WinUiDate>) -> Self {
        self.pending_date = date;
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
    pub fn year_range(mut self, start: i32, end: i32) -> Self {
        self.year_range = Some((start, end));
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
    pub fn on_pending_change(mut self, f: impl Fn(&mut S, WinUiDate) + 'static) -> Self {
        self.on_pending_change = Some(Rc::new(f));
        self
    }
    pub fn on_accept(mut self, f: impl Fn(&mut S, WinUiDate) + 'static) -> Self {
        self.on_accept = Some(Rc::new(f));
        self
    }
    pub fn on_change(self, f: impl Fn(&mut S, WinUiDate) + 'static) -> Self {
        self.on_accept(f)
    }
    pub fn trigger_key(&self) -> String {
        key_suffix(&self.key, "trigger")
    }

    fn option_press(&self, next: WinUiDate) -> Act<S> {
        match self.on_pending_change.clone() {
            Some(f) => Rc::new(move |s: &mut S| f(s, next)),
            None => Rc::new(|_| {}),
        }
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
        if !left {
            segment = segment.center();
        }
        let mut content = text(if has_value {
            text_value
        } else {
            placeholder.into()
        })
        .font(theme.typeface().body)
        .color(color)
        .align(if left { Align::Start } else { Align::Center })
        .a11y_hidden();
        if left {
            content = content.pl(10.0);
        }
        segment.child(content)
    }

    /// Trigger spacer rectangles use `ControlStrokeColorDefault`; the flyout's use
    /// `DividerStrokeColorDefault` (DatePickerSpacerFill vs DatePickerFlyoutPresenterSpacerFill).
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

    fn popup_columns(&self, theme: &WinUiTheme, pending: WinUiDate) -> El {
        let month = looping_selector_column::<S>(
            key_suffix(&self.key, "month-scroll"),
            132.0,
            12,
            usize::from(pending.month - 1),
            theme,
            |index| {
                let month = index as u8 + 1;
                let day = pending
                    .day
                    .min(WinUiDate::days_in_month(pending.year, month));
                SelectorOption {
                    key: format!("{}-month-option-{month}", self.key),
                    label: WinUiDate::month_name_for(month).into(),
                    press: self.option_press(WinUiDate::new(pending.year, month, day)),
                }
            },
        );

        let day_count = usize::from(WinUiDate::days_in_month(pending.year, pending.month));
        let day = looping_selector_column::<S>(
            key_suffix(&self.key, "day-scroll"),
            78.0,
            day_count,
            usize::from(pending.day - 1),
            theme,
            |index| {
                let day = index as u8 + 1;
                SelectorOption {
                    key: format!("{}-day-option-{day}", self.key),
                    label: day.to_string(),
                    press: self.option_press(WinUiDate::new(pending.year, pending.month, day)),
                }
            },
        );

        let (start, end) = self
            .year_range
            .unwrap_or((pending.year - 100, pending.year + 100));
        let (start, end) = if start <= end {
            (start, end)
        } else {
            (end, start)
        };
        let year_count = (i64::from(end) - i64::from(start) + 1) as usize;
        let selected_year = pending.year.clamp(start, end);
        let year = looping_selector_column::<S>(
            key_suffix(&self.key, "year-scroll"),
            78.0,
            year_count,
            (i64::from(selected_year) - i64::from(start)) as usize,
            theme,
            |index| {
                let year = (i64::from(start) + index as i64) as i32;
                let day = pending
                    .day
                    .min(WinUiDate::days_in_month(year, pending.month));
                SelectorOption {
                    key: format!("{}-year-option-{year}", self.key),
                    label: year.to_string(),
                    press: self.option_press(WinUiDate::new(year, pending.month, day)),
                }
            },
        );

        row()
            .key(key_suffix(&self.key, "selector-columns"))
            .w_full()
            .h(220.0)
            .children([
                highlight_band(key_suffix(&self.key, "highlight-band"), theme),
                month,
                Self::popup_divider(theme),
                day,
                Self::popup_divider(theme),
                year,
            ])
    }

    fn action_bar(&self, theme: &WinUiTheme, pending: WinUiDate) -> El {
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
                            "Accept date",
                            FluentIcon::Checkmark,
                            theme,
                            accept_press,
                        ),
                        action_button(
                            key_suffix(&self.key, "dismiss"),
                            "Dismiss date picker",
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
        let date = self.date;
        let content = row().w_full().h(32.0).children([
            Self::segment(
                date.map(|d| d.month_name().into()).unwrap_or_default(),
                "month",
                date.is_some(),
                132.0,
                true,
                theme,
                disabled,
                key_suffix(&self.key, "month-text"),
            ),
            Self::divider(theme),
            Self::segment(
                date.map(|d| d.day.to_string()).unwrap_or_default(),
                "day",
                date.is_some(),
                78.0,
                false,
                theme,
                disabled,
                key_suffix(&self.key, "day-text"),
            ),
            Self::divider(theme),
            Self::segment(
                date.map(|d| d.year.to_string()).unwrap_or_default(),
                "year",
                date.is_some(),
                78.0,
                false,
                theme,
                disabled,
                key_suffix(&self.key, "year-text"),
            ),
        ]);
        let mut trigger = el()
            .key(trigger_key.clone())
            .role("combobox")
            .label(self.header.clone().unwrap_or_else(|| "Date picker".into()))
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
            trigger.min_w(metrics.datepicker_min_width)
        }
        .max_w(metrics.datepicker_max_width);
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
        // DatePickerButtonForegroundPressed is TextFillColorSecondary: pressed trigger text
        // dims even though the resting text is already primary.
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
            let pending = self
                .pending_date
                .or(self.date)
                .unwrap_or_else(WinUiDate::today);
            let popup_width = metrics.datepicker_min_width;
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
