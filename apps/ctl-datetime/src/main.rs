#![forbid(unsafe_code)]

use rune::{AppSpec, Cx, El, col, el, row, text};
use winui_controls_core::{OverlayLayer, winui_root};
use winui_controls_rest::datetime::{
    CalendarDatePicker, CalendarView, DatePicker, TimePicker, WinUiDate, WinUiTime,
};
use winui_controls_rest::media::MediaTransportControls;
use winui_tokens::{AccentPalette, FontPreference, ThemeMode, WinUiTheme, WinUiType};

mod fonts {
    pub const MEDEO_SANS: &[u8] = include_bytes!("../../../assets/fonts/MedeoSans[opsz,wght].ttf");
    pub const MEDEO_MONO: &[u8] = include_bytes!("../../../assets/fonts/MedeoMono[wght].ttf");
    pub const MEDEO_FONTS: &[&[u8]] = &[MEDEO_SANS, MEDEO_MONO];
    pub const MEDEO_SANS_FAMILY: &str = "Medeo Sans";
    pub const MEDEO_MONO_FAMILY: &str = "Medeo Mono";
}

struct State {
    dark: bool,
    dp_open: bool,
    dp_date: Option<WinUiDate>,
    dp_pending: Option<WinUiDate>,
    tp_open: bool,
    tp_time: Option<WinUiTime>,
    tp_pending: Option<WinUiTime>,
    cdp_open: bool,
    cdp_date: Option<WinUiDate>,
    cal_year: i32,
    cal_month: u8,
    cal_selected: Option<WinUiDate>,
    mtc_playing: bool,
    mtc_elapsed: f32,
    mtc_muted: bool,
    mtc_volume: f32,
    mtc_volume_open: bool,
}

fn initial_state() -> State {
    let args: Vec<String> = std::env::args().collect();
    let light = args
        .windows(2)
        .any(|pair| pair[0] == "--theme" && pair[1] == "light");
    State {
        dark: !light,
        dp_open: false,
        dp_date: Some(WinUiDate::new(2026, 11, 15)),
        dp_pending: None,
        tp_open: false,
        tp_time: Some(WinUiTime::new(14, 30)),
        tp_pending: None,
        cdp_open: false,
        cdp_date: Some(WinUiDate::new(2026, 11, 20)),
        cal_year: 2026,
        cal_month: 11,
        cal_selected: Some(WinUiDate::new(2026, 11, 15)),
        mtc_playing: false,
        mtc_elapsed: 65.0,
        mtc_muted: false,
        mtc_volume: 0.6,
        mtc_volume_open: false,
    }
}

fn theme(state: &State) -> WinUiTheme {
    WinUiTheme::new(
        if state.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        },
        AccentPalette::WINDOWS_BLUE,
    )
    .with_fonts(FontPreference::Medeo)
}

fn section_header(theme: &WinUiTheme, typeface: WinUiType, value: &'static str) -> El {
    text(value)
        .font(typeface.body_strong)
        .color(theme.colors.text_primary)
        .mb(10.0)
}

fn card(theme: &WinUiTheme, key: &'static str, content: El) -> El {
    col()
        .key(key)
        .w_full()
        .padding(16.0)
        .gap(12.0)
        .radius(8.0)
        .fill(theme.colors.card_bg_default)
        .border(1.0, theme.colors.card_stroke_default)
        .child(content)
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let theme = theme(state);
    let typeface = theme.typeface();
    let mut overlays = OverlayLayer::new();

    let date_picker = DatePicker::<State>::new("app-dp")
        .header("Date")
        .date(state.dp_date)
        .pending_date(state.dp_pending)
        .open(state.dp_open)
        .width(296.0)
        .year_range(2024, 2028)
        .on_toggle(|s: &mut State| {
            s.dp_open = !s.dp_open;
            if s.dp_open {
                s.dp_pending = s.dp_date;
            }
        })
        .on_close(|s: &mut State| {
            s.dp_open = false;
            s.dp_pending = None;
        })
        .on_pending_change(|s: &mut State, date| s.dp_pending = Some(date))
        .on_accept(|s: &mut State, date| {
            s.dp_date = Some(date);
            s.dp_pending = None;
            s.dp_open = false;
        })
        .build(&theme, &mut overlays);

    let time_picker = TimePicker::<State>::new("app-tp")
        .header("Time")
        .time(state.tp_time)
        .pending_time(state.tp_pending)
        .minute_increment(15)
        .open(state.tp_open)
        .width(242.0)
        .on_toggle(|s: &mut State| {
            s.tp_open = !s.tp_open;
            if s.tp_open {
                s.tp_pending = s.tp_time;
            }
        })
        .on_close(|s: &mut State| {
            s.tp_open = false;
            s.tp_pending = None;
        })
        .on_pending_change(|s: &mut State, time| s.tp_pending = Some(time))
        .on_accept(|s: &mut State, time| {
            s.tp_time = Some(time);
            s.tp_pending = None;
            s.tp_open = false;
        })
        .build(&theme, &mut overlays);

    let calendar_date_picker = CalendarDatePicker::<State>::new("app-cdp")
        .header("Appointment")
        .placeholder("Pick a date")
        .date(state.cdp_date)
        .display_month(state.cal_year, state.cal_month)
        .open(state.cdp_open)
        .width(240.0)
        .on_toggle(|s: &mut State| s.cdp_open = !s.cdp_open)
        .on_close(|s: &mut State| s.cdp_open = false)
        .on_select_date(|s: &mut State, date| {
            s.cdp_date = Some(date);
            s.cdp_open = false;
        })
        .build(&theme, &mut overlays);

    let calendar = CalendarView::<State>::new("app-cal", state.cal_year, state.cal_month)
        .selected_date(state.cal_selected)
        .today(Some(WinUiDate::today()))
        .blackout_date(WinUiDate::new(state.cal_year, state.cal_month, 20))
        .on_select_date(|s: &mut State, date| s.cal_selected = Some(date))
        .on_navigate_month(|s: &mut State, year, month| {
            s.cal_year = year;
            s.cal_month = month;
        })
        .build(&theme);

    let transport = MediaTransportControls::<State>::new("app-mtc")
        .width(560.0)
        .elapsed(state.mtc_elapsed)
        .duration(200.0)
        .buffered(140.0)
        .playing(state.mtc_playing)
        .muted(state.mtc_muted)
        .volume(state.mtc_volume)
        .volume_open(state.mtc_volume_open)
        .on_play_pause(|s: &mut State| s.mtc_playing = !s.mtc_playing)
        .on_seek(|s: &mut State, seconds| s.mtc_elapsed = seconds)
        .on_toggle_mute(|s: &mut State| s.mtc_muted = !s.mtc_muted)
        .on_volume_change(|s: &mut State, volume| s.mtc_volume = volume)
        .on_toggle_volume_flyout(|s: &mut State| {
            s.mtc_volume_open = !s.mtc_volume_open;
        })
        .build_with_overlays(&theme, &mut overlays);

    let pickers = card(
        &theme,
        "app-pickers-card",
        col()
            .w_full()
            .child(section_header(&theme, typeface, "Pickers"))
            .child(
                col().gap(12.0).children([
                    row().gap(16.0).center_y().children([
                        col()
                            .gap(4.0)
                            .child(
                                text("DatePicker")
                                    .font(typeface.caption)
                                    .color(theme.colors.text_secondary)
                                    .a11y_hidden(),
                            )
                            .child(date_picker),
                        col()
                            .gap(4.0)
                            .child(
                                text("TimePicker")
                                    .font(typeface.caption)
                                    .color(theme.colors.text_secondary)
                                    .a11y_hidden(),
                            )
                            .child(time_picker),
                    ]),
                    col()
                        .gap(4.0)
                        .w_fit()
                        .child(
                            text("CalendarDatePicker")
                                .font(typeface.caption)
                                .color(theme.colors.text_secondary)
                                .a11y_hidden(),
                        )
                        .child(calendar_date_picker),
                ]),
            )
            .child(section_header(&theme, typeface, "CalendarView"))
            .child(calendar),
    );

    let media = card(
        &theme,
        "app-media-card",
        col()
            .w_full()
            .child(section_header(&theme, typeface, "MediaTransportControls"))
            .child(transport),
    );

    winui_root(
        &theme,
        el().w_full().h_full().padding(20.0).child(
            col()
                .w_full()
                .h_full()
                .gap(16.0)
                .child(pickers)
                .child(media),
        ),
        overlays,
    )
}

fn main() {
    let spec = AppSpec::<State> {
        min_size: Some((640.0, 720.0)),
        fonts: fonts::MEDEO_FONTS,
        families: (fonts::MEDEO_SANS_FAMILY, fonts::MEDEO_MONO_FAMILY),
        ..AppSpec::new("ctl-datetime", (760.0, 900.0), initial_state, view)
    };
    rune::run(spec);
}
