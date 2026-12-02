//! WinUI 3 `CalendarView` month surface.

use std::rc::Rc;

use rune::{
    Align, Anim, Color, Cursor, El, LineCap, Shape, TextStyle, canvas, col, el, row, spacer, text,
};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiRadii, WinUiTheme};

use winui_controls_core::primitives::{apply_focus_visual, control_micro_motion, surface_flyout};
use winui_controls_core::{ControlState, control_state_fill};

use super::date::WinUiDate;

type SelectDate<S> = Rc<dyn Fn(&mut S, WinUiDate) + 'static>;
type NavigateMonth<S> = Rc<dyn Fn(&mut S, i32, u8) + 'static>;
type Press<S> = Rc<dyn Fn(&mut S) + 'static>;

fn key_suffix(key: &str, suffix: &str) -> String {
    format!("{key}-{suffix}")
}

fn caption_strong(theme: &WinUiTheme) -> TextStyle {
    let mut style = theme.typeface().caption;
    style.weight = 600.0;
    style
}

fn month_label_style(theme: &WinUiTheme) -> TextStyle {
    let mut style = theme.typeface().caption;
    style.size = 8.0;
    style.line_height = 10.0;
    style
}

fn day_style(theme: &WinUiTheme) -> TextStyle {
    let mut style = theme.typeface().body;
    style.line_height = 18.0;
    style
}

/// CalendarView surface chrome: `ControlFillColorInputActive` fill with a
/// `ControlStrokeColorDefault` 1 px border and `ControlCornerRadius` (4 px) — the native
/// style does not use the card/elevation surface for the inline calendar.
fn inline_surface_colors(theme: &WinUiTheme) -> (Color, Color) {
    (
        theme.colors.control_fill_input_active,
        theme.colors.control_stroke_default,
    )
}

/// WinUI 3 `CalendarView` in month display mode.
///
/// The control is controlled by application state: `display_year`/`display_month` select the
/// visible month, selection and blackout dates are supplied by the caller, and interactions are
/// reported through callbacks. It uses a Sunday-first 6 x 7 Gregorian grid.
pub struct CalendarView<S> {
    key: String,
    display_year: i32,
    display_month: u8,
    selected_date: Option<WinUiDate>,
    today: Option<WinUiDate>,
    blackout_dates: Vec<WinUiDate>,
    width: Option<f32>,
    disabled: bool,
    state: ControlState,
    popup: bool,
    show_out_of_scope: bool,
    show_month_labels: bool,
    on_select_date: Option<SelectDate<S>>,
    on_navigate_month: Option<NavigateMonth<S>>,
    on_header_press: Option<Press<S>>,
}

impl<S: 'static> CalendarView<S> {
    /// Creates a month-view calendar for the supplied visible month.
    pub fn new(key: impl Into<String>, display_year: i32, display_month: u8) -> Self {
        assert!((1..=12).contains(&display_month), "invalid display month");
        Self {
            key: key.into(),
            display_year,
            display_month,
            selected_date: None,
            today: Some(WinUiDate::today()),
            blackout_dates: Vec::new(),
            width: None,
            disabled: false,
            state: ControlState::Rest,
            popup: false,
            show_out_of_scope: true,
            show_month_labels: true,
            on_select_date: None,
            on_navigate_month: None,
            on_header_press: None,
        }
    }

    /// Creates a calendar whose visible month is taken from a date.
    pub fn around_date(key: impl Into<String>, date: WinUiDate) -> Self {
        Self::new(key, date.year, date.month).selected_date(Some(date))
    }

    pub fn selected_date(mut self, date: Option<WinUiDate>) -> Self {
        self.selected_date = date;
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

    pub fn blackout_date(mut self, date: WinUiDate) -> Self {
        self.blackout_dates.push(date);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(300.0));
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

    /// Uses acrylic flyout chrome and elevation instead of the inline card surface.
    pub fn popup(mut self, popup: bool) -> Self {
        self.popup = popup;
        self
    }

    /// Whether dates outside the visible month are interactive and visible.
    pub fn out_of_scope_enabled(mut self, enabled: bool) -> Self {
        self.show_out_of_scope = enabled;
        self
    }

    /// Whether tiny three-letter month labels appear above day `1` where WinUI shows them.
    pub fn month_labels(mut self, visible: bool) -> Self {
        self.show_month_labels = visible;
        self
    }

    pub fn on_select_date(mut self, f: impl Fn(&mut S, WinUiDate) + 'static) -> Self {
        self.on_select_date = Some(Rc::new(f));
        self
    }

    /// Called after a navigation chevron press with the requested `(year, month)`.
    pub fn on_navigate_month(mut self, f: impl Fn(&mut S, i32, u8) + 'static) -> Self {
        self.on_navigate_month = Some(Rc::new(f));
        self
    }

    /// Optional header press hook. WinUI uses this button to change calendar scope.
    pub fn on_header_press(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_header_press = Some(Rc::new(f));
        self
    }

    fn is_disabled(&self) -> bool {
        self.disabled || self.state == ControlState::Disabled
    }

    fn header(&self, theme: &WinUiTheme) -> El {
        let colors = &theme.colors;
        let title = WinUiDate::format_month_year(self.display_year, self.display_month);
        let mut header_button = el()
            .key(key_suffix(&self.key, "header"))
            .role("button")
            .label(format!("Change calendar scope from {title}"))
            .min_h(32.0)
            .center_y()
            .px(8.0)
            .radius(4.0)
            .fill(colors.subtle_fill_transparent)
            .hover_fill(colors.subtle_fill_secondary)
            .press_fill(colors.subtle_fill_tertiary)
            .child(
                text(title)
                    .font(theme.typeface().body_strong)
                    .color(if self.is_disabled() {
                        colors.text_disabled
                    } else {
                        colors.text_primary
                    })
                    .a11y_hidden(),
            );
        if !self.is_disabled() {
            header_button = header_button
                .hit()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer);
            header_button = apply_focus_visual(header_button, theme, 4.0);
            if let Some(on_header) = self.on_header_press.clone() {
                header_button = header_button.on_press(move |s: &mut S| on_header(s));
            }
        } else {
            header_button = header_button.disabled(true);
        }
        header_button = control_micro_motion(header_button);

        let nav_color = if self.is_disabled() {
            colors.text_disabled
        } else {
            colors.control_strong_fill_default
        };
        let up = self.navigation_button(
            theme,
            "nav-up",
            "Previous month",
            FluentIcon::CaretUp,
            nav_color,
            WinUiDate::shifted_month(self.display_year, self.display_month, -1),
        );
        let down = self.navigation_button(
            theme,
            "nav-down",
            "Next month",
            FluentIcon::CaretDown,
            nav_color,
            WinUiDate::shifted_month(self.display_year, self.display_month, 1),
        );

        row()
            .key(key_suffix(&self.key, "header-row"))
            .w_full()
            .h(44.0)
            .center_y()
            .pl(4.0)
            .pr(6.0)
            .border_sides([0.0, 0.0, 1.0, 0.0], theme.colors.control_stroke_default)
            .child(header_button)
            .child(spacer())
            .child(up)
            .child(down)
    }

    fn navigation_button(
        &self,
        theme: &WinUiTheme,
        suffix: &str,
        label: &'static str,
        icon: FluentIcon,
        color: Color,
        target: (i32, u8),
    ) -> El {
        let colors = &theme.colors;
        let mut button = el()
            .key(key_suffix(&self.key, suffix))
            .role("button")
            .label(label)
            .size(32.0, 32.0)
            .center()
            .radius(4.0)
            .fill(colors.subtle_fill_transparent)
            .hover_fill(colors.subtle_fill_secondary)
            .press_fill(colors.subtle_fill_tertiary)
            .child(icon.el(10.0, color));
        if self.is_disabled() {
            button = button.disabled(true).focusable(false);
        } else {
            button = button
                .hit()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .press_scale(0.875);
            button = apply_focus_visual(button, theme, 4.0);
            if let Some(navigate) = self.on_navigate_month.clone() {
                button = button.on_press(move |s: &mut S| navigate(s, target.0, target.1));
            }
        }
        control_micro_motion(button)
    }

    fn weekday_strip(&self, theme: &WinUiTheme) -> El {
        let color = if self.is_disabled() {
            theme.colors.text_disabled
        } else {
            theme.colors.text_primary
        };
        let cells = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
            .into_iter()
            .enumerate()
            .map(|(index, day)| {
                el().key(format!("{}-weekday-{index}", self.key))
                    .size(40.0, 40.0)
                    .center()
                    .child(
                        text(day)
                            .font(caption_strong(theme))
                            .color(color)
                            .align(Align::Center)
                            .a11y_hidden(),
                    )
            });
        row()
            .key(key_suffix(&self.key, "weekdays"))
            .w_full()
            .h(40.0)
            .px(10.0)
            .children(cells)
    }

    fn day_cell(&self, theme: &WinUiTheme, date: WinUiDate, index: usize) -> El {
        let colors = &theme.colors;
        let in_month = date.month == self.display_month && date.year == self.display_year;
        let blackout = self.blackout_dates.contains(&date);
        let control_disabled = self.is_disabled();
        let out_of_scope_disabled = !in_month && !self.show_out_of_scope;
        let disabled = control_disabled || blackout || out_of_scope_disabled;
        let today = self.today == Some(date);
        let selected = self.selected_date == Some(date);
        let accent_selected = today;
        let text_color = if control_disabled || out_of_scope_disabled {
            colors.text_disabled
        } else if blackout {
            colors.text_primary
        } else if accent_selected {
            colors.text_on_accent_primary
        } else if selected {
            colors.accent_text_primary
        } else if in_month {
            colors.text_primary
        } else {
            colors.text_secondary
        };
        let key = format!("{}-day-{}", self.key, date.format_iso());
        let rest = if accent_selected {
            colors.accent_fill_default
        } else {
            colors.subtle_fill_transparent
        };
        let hover = if accent_selected {
            colors.accent_fill_secondary
        } else {
            colors.subtle_fill_secondary
        };
        let pressed = if accent_selected {
            colors.accent_fill_tertiary
        } else {
            colors.subtle_fill_tertiary
        };
        let fill = control_state_fill(
            if disabled {
                ControlState::Disabled
            } else {
                self.state
            },
            rest,
            hover,
            pressed,
            colors.subtle_fill_disabled,
        );

        let label = if self.show_month_labels && date.day == 1 {
            Some(
                text(date.month_short_name())
                    .font(month_label_style(theme))
                    .color(text_color)
                    .align(Align::Center)
                    .a11y_hidden(),
            )
        } else {
            None
        };
        let number = text(date.day.to_string())
            .font(day_style(theme))
            .color(text_color)
            .align(Align::Center)
            .a11y_hidden();
        let mut content = col().center().pb(4.0).a11y_hidden();
        if let Some(label) = label {
            content = content.child(label);
        }
        content = content.child(number);

        let mut children: Vec<El> = Vec::new();
        if today && selected {
            // CalendarViewTodaySelectedInnerBorderBrush: a thin on-accent ring inside the
            // filled today circle when the selected date is also today.
            children.push(
                el().size(28.0, 28.0)
                    .radius(14.0)
                    .border(1.0, colors.text_on_accent_primary)
                    .absolute(5.0, 5.0)
                    .a11y_hidden(),
            );
        } else if selected {
            // CalendarViewSelectedBorderBrush is a 1.5 px-ish accent ring (CalendarItem
            // border thickness is 1; the day ring reads slightly heavier) around the day
            // number, not a filled disc.
            children.push(
                el().size(34.0, 34.0)
                    .radius(17.0)
                    .border(1.5, colors.accent_fill_default)
                    .absolute(2.0, 2.0)
                    .a11y_hidden(),
            );
        }
        children.push(content);
        if blackout {
            children.push(
                canvas(Shape::new().line(
                    [10.0, 30.0],
                    [30.0, 10.0],
                    1.0,
                    LineCap::Round,
                    colors.control_strong_stroke_default,
                ))
                .size(40.0, 40.0)
                .absolute(0.0, 0.0)
                .a11y_hidden(),
            );
        }

        // CalendarViewDayItem: MinWidth/MinHeight 40 with Margin 1, so the interactive
        // day disc is a 38 px circle centered in the 40 px slot.
        let mut cell = el()
            .key(key)
            .role("button")
            .label(date.format_long())
            .checked(selected)
            .position_in_set(index + 1, 42)
            .size(38.0, 38.0)
            .center()
            .radius(19.0)
            .fill(fill)
            .children(children);
        if disabled {
            cell = cell.disabled(true).focusable(false);
        } else {
            cell = cell
                .hit()
                .focusable(true)
                .press_on_return()
                .cursor(Cursor::Pointer)
                .hover_fill(hover)
                .press_fill(pressed);
            cell = control_micro_motion(cell);
            if accent_selected {
                cell = cell
                    .hover_motion(Anim::INSTANT, Anim::INSTANT)
                    .press_motion(Anim::INSTANT, Anim::INSTANT);
            }
            cell = apply_focus_visual(cell, theme, 19.0);
            if let Some(select) = self.on_select_date.clone() {
                cell = cell.on_press(move |s: &mut S| select(s, date));
            }
        }
        cell
    }

    fn month_grid(&self, theme: &WinUiTheme) -> El {
        let grid = WinUiDate::month_grid(self.display_year, self.display_month);
        let rows = (0..6).map(|week| {
            row().h(40.0).items_center().children((0..7).map(|day| {
                let index = week * 7 + day;
                self.day_cell(theme, grid[index], index)
            }))
        });
        col()
            .key(key_suffix(&self.key, "days"))
            .w_full()
            .px(10.0)
            .pb(8.0)
            .children(rows)
    }

    fn content(&self, theme: &WinUiTheme) -> El {
        col()
            .key(key_suffix(&self.key, "content"))
            .w_full()
            .children([
                self.header(theme),
                self.weekday_strip(theme),
                self.month_grid(theme),
            ])
    }

    /// Builds the complete calendar surface.
    pub fn build(self, theme: &WinUiTheme) -> El {
        let width = self.width.unwrap_or(300.0);
        let radii = WinUiRadii::default();
        let content = self.content(theme);
        let surface = if self.popup {
            // Inside a CalendarDatePicker flyout the CalendarView keeps its own
            // ControlFillColorInputActive panel and ControlStrokeColorDefault border over
            // the flyout's acrylic presenter (CornerRadius overridden to OverlayCornerRadius).
            surface_flyout(theme).child(
                el().w_full()
                    .h_fit()
                    .radius(radii.overlay)
                    .fill(theme.colors.control_fill_input_active)
                    .border(1.0, theme.colors.control_stroke_default)
                    .clip_rounded(radii.overlay)
                    .child(content),
            )
        } else {
            let (fill, stroke) = inline_surface_colors(theme);
            el().w_full()
                .h_fit()
                .radius(radii.control)
                .fill(fill)
                .border(1.0, stroke)
                .clip_rounded(radii.control)
                .child(content)
        };
        surface.h_fit().key(self.key).w(width)
    }
}
