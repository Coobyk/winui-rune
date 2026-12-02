use rune::{Cx, El, ElementInfo, Env, Runtime, col, el};
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], width: f32, height: f32) {
    assert!(
        (actual[2] - width).abs() < 0.01 && (actual[3] - height).abs() < 0.01,
        "size {actual:?} != {width}x{height}"
    );
}

fn assert_close(actual: f32, expected: f32, what: &str) {
    assert!(
        (actual - expected).abs() < 0.01,
        "{what}: {actual} != {expected}"
    );
}

fn text_inside<S>(rt: &Runtime<S>, key: &str, text: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.path.contains(key) && e.text.as_deref() == Some(text))
        .unwrap_or_else(|| panic!("missing text {text:?} inside {key}"))
}

fn assert_centered_in_highlight<S>(rt: &Runtime<S>, highlight_key: &str, row_key: &str) {
    let highlight = rect(rt, highlight_key);
    let row = rect(rt, row_key);
    assert!(
        (row[1] - highlight[1]).abs() < 0.01 && (row[3] - highlight[3]).abs() < 0.01,
        "{row_key} rect {row:?} is not centered in highlight rect {highlight:?}"
    );
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn settle<S>(rt: &mut Runtime<S>) {
    rt.settle_all();
    rt.frame(1.0 / 60.0);
}

#[test]
fn date_math_leap_years_weekdays_and_month_grid() {
    for year in [2000, 2024, 2028] {
        assert!(WinUiDate::is_leap_year(year), "{year}");
    }
    for year in [1900, 2026, 2100] {
        assert!(!WinUiDate::is_leap_year(year), "{year}");
    }
    assert_eq!(WinUiDate::days_in_month(2024, 2), 29);
    assert_eq!(WinUiDate::days_in_month(2026, 2), 28);
    assert_eq!(WinUiDate::days_in_month(2026, 4), 30);
    assert_eq!(WinUiDate::days_in_month(2026, 1), 31);

    assert_eq!(WinUiDate::new(2026, 11, 1).weekday(), 0);
    assert_eq!(WinUiDate::new(2026, 11, 30).weekday(), 1);
    assert_eq!(WinUiDate::new(1970, 1, 1).weekday(), 4);
    assert_eq!(WinUiDate::new(2000, 2, 29).weekday(), 2);

    let grid = WinUiDate::month_grid(2026, 11);
    assert_eq!(grid.len(), 42);
    assert_eq!(grid[0], WinUiDate::new(2026, 11, 1));
    assert_eq!(grid[29], WinUiDate::new(2026, 11, 30));
    assert_eq!(grid[30], WinUiDate::new(2026, 12, 1));
    assert_eq!(grid[41], WinUiDate::new(2026, 12, 12));

    let december = WinUiDate::month_grid(2026, 12);
    assert_eq!(december.len(), 42);
    assert_eq!(december[0], WinUiDate::new(2026, 11, 29));
    assert_eq!(december[1], WinUiDate::new(2026, 11, 30));
    assert_eq!(december[2], WinUiDate::new(2026, 12, 1));
    assert_eq!(december[32], WinUiDate::new(2026, 12, 31));
    assert_eq!(december[33], WinUiDate::new(2027, 1, 1));
    assert_eq!(WinUiDate::shifted_month(2026, 1, -1), (2025, 12));
    assert_eq!(WinUiDate::shifted_month(2026, 12, 1), (2027, 1));
    assert_eq!(
        WinUiDate::new(2026, 11, 15).format_long(),
        "November 15, 2026"
    );
}

#[test]
fn utc_offset_date_uses_the_shifted_local_civil_day() {
    use super::date::date_from_unix_seconds_with_utc_offset;

    let midnight_utc = 86_400;
    assert_eq!(
        date_from_unix_seconds_with_utc_offset(midnight_utc, 0),
        WinUiDate::new(1970, 1, 2)
    );
    assert_eq!(
        date_from_unix_seconds_with_utc_offset(midnight_utc, -1),
        WinUiDate::new(1970, 1, 1)
    );
    assert_eq!(
        date_from_unix_seconds_with_utc_offset(midnight_utc, 24 * 60),
        WinUiDate::new(1970, 1, 3)
    );
    assert_eq!(
        date_from_unix_seconds_with_utc_offset(0, 330),
        WinUiDate::new(1970, 1, 1)
    );
    assert_eq!(
        date_from_unix_seconds_with_utc_offset(0, -1),
        WinUiDate::new(1969, 12, 31)
    );
}

#[test]
fn time_math_12h_24h_conversion_and_formatting() {
    for (hour, pm, h24) in [
        (12, false, 0),
        (12, true, 12),
        (1, true, 13),
        (11, false, 11),
        (7, true, 19),
    ] {
        assert_eq!(WinUiTime::from_12h(hour, 5, pm), WinUiTime::new(h24, 5));
    }
    let time = WinUiTime::new(19, 5);
    assert_eq!(time.hour_12(), 7);
    assert!(time.is_pm());
    assert_eq!(time.format_12h(), "7:05 PM");
    assert_eq!(time.format_24h(), "19:05");
    assert_eq!(WinUiTime::new(0, 30).format_12h(), "12:30 AM");
    assert_eq!(time.with_pm(false), WinUiTime::new(7, 5));
    assert!(WinUiTime::try_new(24, 0).is_none());
    assert!(WinUiTime::try_from_12h(0, 0, false).is_none());
}

#[derive(Default)]
struct CalState {
    selected: Option<WinUiDate>,
    nav: Vec<(i32, u8)>,
}

fn calendar_view(s: &CalState, _: &mut Cx<CalState>) -> El {
    let theme = WinUiTheme::dark();
    el().padding(10.0).child(
        CalendarView::<CalState>::new("cal", 2026, 11)
            .selected_date(s.selected)
            .today(Some(WinUiDate::new(2026, 11, 15)))
            .blackout_date(WinUiDate::new(2026, 11, 20))
            .on_select_date(|s: &mut CalState, date| s.selected = Some(date))
            .on_navigate_month(|s: &mut CalState, y, m| s.nav.push((y, m)))
            .build(&theme),
    )
}

#[test]
fn calendar_view_layout_selection_and_navigation() {
    let mut rt = Runtime::new(
        CalState {
            selected: Some(WinUiDate::new(2026, 11, 16)),
            nav: Vec::new(),
        },
        calendar_view,
        (340.0, 380.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "cal"), 300.0, 332.0);
    assert_size(rect(&rt, "cal-day-2026-11-16"), 40.0, 40.0);
    assert!(rt.presented("cal-day-2026-10-26").is_none());
    assert!(rt.presented("cal-day-2026-12-12").is_some());

    let theme = WinUiTheme::dark();
    let blackout_text = text_inside(&rt, "cal-day-2026-11-20", "20");
    assert_eq!(
        blackout_text.text_color,
        Some(theme.colors.text_primary),
        "blackout dates keep primary foreground rather than disabled foreground"
    );
    for (key, number) in [("cal-day-2026-11-15", "15"), ("cal-day-2026-11-16", "16")] {
        let text = text_inside(&rt, key, number);
        assert_eq!(
            text.text_style.expect("calendar day text style").weight,
            400.0,
            "today and selected days use normal WinUI Body weight"
        );
    }

    click(&mut rt, "cal-nav-up");
    assert_eq!(rt.state.nav, vec![(2026, 10)]);
    click(&mut rt, "cal-nav-down");
    assert_eq!(rt.state.nav, vec![(2026, 10), (2026, 12)]);
    click(&mut rt, "cal-day-2026-11-18");
    assert_eq!(rt.state.selected, Some(WinUiDate::new(2026, 11, 18)));
}

#[test]
fn calendar_view_width_cannot_compress_below_three_hundred() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        let theme = WinUiTheme::dark();
        el().padding(10.0).child(
            CalendarView::<()>::new("small-cal", 2026, 11)
                .width(220.0)
                .build(&theme),
        )
    }

    let mut rt = Runtime::new((), view, (340.0, 380.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(
        rect(&rt, "small-cal")[2],
        300.0,
        "CalendarView clamps narrow widths to its 300 px day-grid minimum"
    );
}

#[derive(Default)]
struct CalendarPickerState {
    open: bool,
    selected: Option<WinUiDate>,
    closes: usize,
    selections: usize,
}

fn calendar_picker_view(s: &CalendarPickerState, _: &mut Cx<CalendarPickerState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    let picker = CalendarDatePicker::<CalendarPickerState>::new("cdp")
        .date(s.selected)
        .display_month(2026, 11)
        .today(Some(WinUiDate::new(2026, 11, 15)))
        .open(s.open)
        .width(220.0)
        .on_close(|s: &mut CalendarPickerState| {
            s.closes += 1;
            s.open = false;
        })
        .on_select_date(|s: &mut CalendarPickerState, date| {
            s.selections += 1;
            s.selected = Some(date);
        })
        .build(&theme, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(picker),
        overlays,
    )
}

#[test]
fn calendar_date_picker_mounts_overlay_and_selecting_closes_it() {
    let mut rt = Runtime::new(
        CalendarPickerState {
            open: true,
            ..CalendarPickerState::default()
        },
        calendar_picker_view,
        (360.0, 430.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "cdp-trigger"), 220.0, 32.0);
    assert!(rt.presented("cdp-light-dismiss").is_some());
    assert!(rt.presented("cdp-popup").is_some());
    assert!(rt.presented("cdp-calendar").is_some());
    assert!(rt.presented("cdp-calendar-day-2026-11-30").is_some());

    click(&mut rt, "cdp-calendar-day-2026-11-18");
    assert_eq!(rt.state.selected, Some(WinUiDate::new(2026, 11, 18)));
    assert_eq!(rt.state.selections, 1);
    assert_eq!(rt.state.closes, 1);
    assert!(!rt.state.open);
    for frame in 1..32 {
        rt.frame(frame as f64 / 60.0);
    }
    assert!(rt.presented("cdp-popup").is_none());
}

#[derive(Default)]
struct DatePickerState {
    open: bool,
    date: Option<WinUiDate>,
    pending: Option<WinUiDate>,
    accepted: Option<WinUiDate>,
    closes: usize,
}

fn date_picker_view(s: &DatePickerState, _: &mut Cx<DatePickerState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    let picker = DatePicker::<DatePickerState>::new("dp")
        .header("Date")
        .date(s.date)
        .pending_date(s.pending)
        .open(s.open)
        .width(296.0)
        .year_range(2024, 2028)
        .on_close(|s: &mut DatePickerState| {
            s.closes += 1;
            s.open = false;
        })
        .on_pending_change(|s: &mut DatePickerState, date| s.pending = Some(date))
        .on_accept(|s: &mut DatePickerState, date| s.accepted = Some(date))
        .build(&theme, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(picker),
        overlays,
    )
}

#[test]
fn date_picker_overlay_rows_normalize_pending_date_and_accept_closes() {
    let mut rt = Runtime::new(
        DatePickerState {
            open: true,
            date: Some(WinUiDate::new(2026, 1, 31)),
            pending: None,
            accepted: None,
            closes: 0,
        },
        date_picker_view,
        (380.0, 340.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "dp-trigger"), 296.0, 32.0);
    assert!(rt.presented("dp-light-dismiss").is_some());
    assert!(rt.presented("dp-popup").is_some());
    assert!(rt.presented("dp-month-scroll").is_some());
    assert!(rt.presented("dp-accept").is_some());

    let trigger_month = rect(&rt, "dp-month-text");
    let trigger_day = rect(&rt, "dp-day-text");
    let trigger_year = rect(&rt, "dp-year-text");
    assert_close(
        trigger_month[2] / trigger_day[2],
        132.0 / 78.0,
        "DatePicker trigger month/day ratio",
    );
    assert_close(
        trigger_day[2] / trigger_year[2],
        1.0,
        "DatePicker trigger day/year ratio",
    );

    let popup_month = rect(&rt, "dp-month-scroll");
    let popup_day = rect(&rt, "dp-day-scroll");
    let popup_year = rect(&rt, "dp-year-scroll");
    assert_close(
        popup_month[2] / popup_day[2],
        132.0 / 78.0,
        "DatePicker flyout month/day ratio",
    );
    assert_close(
        popup_day[2] / popup_year[2],
        1.0,
        "DatePicker flyout day/year ratio",
    );

    let columns = rect(&rt, "dp-selector-columns");
    let highlight = rect(&rt, "dp-highlight-band");
    assert_close(highlight[0], columns[0] + 4.0, "DatePicker highlight left");
    assert_close(highlight[2], columns[2] - 8.0, "DatePicker highlight width");
    assert_close(
        highlight[1] - columns[1],
        80.0,
        "DatePicker highlight centered vertically",
    );
    assert_close(highlight[3], 40.0, "DatePicker highlight height");
    assert_centered_in_highlight(&rt, "dp-highlight-band", "dp-month-option-1");
    for month in [11, 12, 1, 2, 3] {
        assert!(rt.presented(&format!("dp-month-option-{month}")).is_some());
    }

    click(&mut rt, "dp-month-option-2");
    assert_eq!(rt.state.pending, Some(WinUiDate::new(2026, 2, 28)));
    settle(&mut rt);
    assert_centered_in_highlight(&rt, "dp-highlight-band", "dp-month-option-2");
    click(&mut rt, "dp-accept");
    assert_eq!(rt.state.accepted, Some(WinUiDate::new(2026, 2, 28)));
    assert_eq!(rt.state.closes, 1);
    assert!(!rt.state.open);
}

#[derive(Default)]
struct TimePickerState {
    open: bool,
    time: Option<WinUiTime>,
    pending: Option<WinUiTime>,
    accepted: Option<WinUiTime>,
    closes: usize,
}

fn time_picker_view(s: &TimePickerState, _: &mut Cx<TimePickerState>) -> El {
    let theme = WinUiTheme::dark();
    let mut overlays = winui_controls_core::OverlayLayer::new();
    let picker = TimePicker::<TimePickerState>::new("tp")
        .header("Time")
        .time(s.time)
        .pending_time(s.pending)
        .minute_increment(15)
        .open(s.open)
        .width(242.0)
        .on_close(|s: &mut TimePickerState| {
            s.closes += 1;
            s.open = false;
        })
        .on_pending_change(|s: &mut TimePickerState, time| s.pending = Some(time))
        .on_accept(|s: &mut TimePickerState, time| s.accepted = Some(time))
        .build(&theme, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(picker),
        overlays,
    )
}

#[test]
fn time_picker_overlay_uses_increment_rows_and_accept_closes() {
    let mut rt = Runtime::new(
        TimePickerState {
            open: true,
            time: Some(WinUiTime::new(12, 0)),
            pending: None,
            accepted: None,
            closes: 0,
        },
        time_picker_view,
        (330.0, 340.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "tp-trigger"), 242.0, 32.0);
    assert!(rt.presented("tp-popup").is_some());
    assert!(rt.presented("tp-hour-scroll").is_some());
    assert!(rt.presented("tp-minute-scroll").is_some());
    assert!(rt.presented("tp-period-scroll").is_some());
    assert!(rt.presented("tp-minute-option-15").is_some());
    assert!(rt.presented("tp-minute-option-16").is_none());

    let columns = rect(&rt, "tp-selector-columns");
    let highlight = rect(&rt, "tp-highlight-band");
    assert_close(highlight[0], columns[0] + 4.0, "TimePicker highlight left");
    assert_close(highlight[2], columns[2] - 8.0, "TimePicker highlight width");
    assert_close(
        highlight[1] - columns[1],
        80.0,
        "TimePicker highlight centered vertically",
    );
    assert_close(highlight[3], 40.0, "TimePicker highlight height");
    assert_centered_in_highlight(&rt, "tp-highlight-band", "tp-hour-option-12");
    assert_centered_in_highlight(&rt, "tp-highlight-band", "tp-minute-option-0");
    assert_centered_in_highlight(&rt, "tp-highlight-band", "tp-period-option-PM");

    click(&mut rt, "tp-minute-option-15");
    assert_eq!(rt.state.pending, Some(WinUiTime::new(12, 15)));
    settle(&mut rt);
    assert_centered_in_highlight(&rt, "tp-highlight-band", "tp-minute-option-15");
    click(&mut rt, "tp-period-option-PM");
    assert_eq!(rt.state.pending, Some(WinUiTime::new(12, 15)));
    settle(&mut rt);
    assert_centered_in_highlight(&rt, "tp-highlight-band", "tp-period-option-PM");
    click(&mut rt, "tp-accept");
    assert_eq!(rt.state.accepted, Some(WinUiTime::new(12, 15)));
    assert_eq!(rt.state.closes, 1);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    let mut overlays = winui_controls_core::OverlayLayer::new();
    let calendar = CalendarView::<ThemeCase>::new("m-cal", 2026, 11)
        .selected_date(Some(WinUiDate::new(2026, 11, 15)))
        .today(Some(WinUiDate::new(2026, 11, 15)))
        .width(300.0)
        .build(&theme);
    let calendar_picker = CalendarDatePicker::<ThemeCase>::new("m-cdp")
        .date(Some(WinUiDate::new(2026, 11, 15)))
        .width(220.0)
        .build(&theme, &mut overlays);
    let date_picker = DatePicker::<ThemeCase>::new("m-dp")
        .date(Some(WinUiDate::new(2026, 11, 15)))
        .width(296.0)
        .build(&theme, &mut overlays);
    let time_picker = TimePicker::<ThemeCase>::new("m-tp")
        .time(Some(WinUiTime::new(19, 30)))
        .width(242.0)
        .build(&theme, &mut overlays);
    winui_controls_core::winui_root(
        &theme,
        col()
            .w_full()
            .h_full()
            .padding(20.0)
            .gap(12.0)
            .child(calendar)
            .child(calendar_picker)
            .child(date_picker)
            .child(time_picker),
        overlays,
    )
}

#[test]
fn datetime_controls_build_in_light_dark_dynamic_accent_and_high_contrast() {
    let mut themes = vec![
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(AccentPalette::ROSE),
    ];
    themes.extend(
        [
            HighContrastScheme::Aquatic,
            HighContrastScheme::Desert,
            HighContrastScheme::Dusk,
            HighContrastScheme::NightSky,
        ]
        .into_iter()
        .map(WinUiTheme::high_contrast),
    );

    for (index, theme) in themes.into_iter().enumerate() {
        let mut rt = Runtime::new(
            ThemeCase { theme },
            matrix_view,
            (380.0, 650.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        assert!(rt.presented("m-cal").is_some(), "theme {index}");
        assert!(rt.presented("m-cdp-trigger").is_some(), "theme {index}");
        assert!(rt.presented("m-dp-trigger").is_some(), "theme {index}");
        assert!(rt.presented("m-tp-trigger").is_some(), "theme {index}");
        assert!(
            rt.presented("m-cal-day-2026-11-15").is_some(),
            "theme {index}"
        );
    }
}
