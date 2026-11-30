use winui_rune::controls::datetime as dt;
use winui_rune::controls::datetime::WinUiDate;
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, row};

use crate::state::{DateTimePageState, Page, State};

use super::{caption, section_card};

fn calendar_selected(state: &DateTimePageState) -> WinUiDate {
    state.calendar_selected.unwrap_or_else(WinUiDate::today)
}

pub fn page(state: &State, theme: &WinUiTheme, overlays: &mut OverlayLayer) -> El {
    let d = &state.datetime;
    let selected = calendar_selected(d);
    let calendar =
        dt::CalendarView::<State>::new("date-calendar", d.calendar_year, d.calendar_month)
            .selected_date(d.calendar_selected)
            .today(Some(WinUiDate::today()))
            .blackout_date(WinUiDate::today().add_days(3))
            .width(330.0)
            .on_select_date(|s: &mut State, date| s.datetime.calendar_selected = Some(date))
            .on_navigate_month(|s: &mut State, year, month| {
                s.datetime.calendar_year = year;
                s.datetime.calendar_month = month;
            })
            .build(theme);

    let pickers = col()
        .gap(14.0)
        .child(
            dt::CalendarDatePicker::<State>::new("date-picker-calendar")
                .header("CalendarDatePicker")
                .placeholder("Pick a date")
                .date(d.calendar_selected)
                .display_month(d.calendar_year, d.calendar_month)
                .open(d.calendar_picker_open)
                .width(330.0)
                .on_toggle(|s: &mut State| {
                    s.datetime.calendar_picker_open = !s.datetime.calendar_picker_open
                })
                .on_close(|s: &mut State| s.datetime.calendar_picker_open = false)
                .on_select_date(|s: &mut State, date| {
                    s.datetime.calendar_selected = Some(date);
                    s.datetime.calendar_picker_open = false;
                })
                .on_navigate_month(|s: &mut State, year, month| {
                    s.datetime.calendar_year = year;
                    s.datetime.calendar_month = month;
                })
                .build(theme, overlays),
        )
        .child(
            dt::DatePicker::<State>::new("date-picker")
                .header("DatePicker")
                .date(d.date)
                .pending_date(d.pending_date)
                .open(d.date_picker_open)
                .width(330.0)
                .on_toggle(|s: &mut State| {
                    s.datetime.date_picker_open = !s.datetime.date_picker_open
                })
                .on_close(|s: &mut State| s.datetime.date_picker_open = false)
                .on_pending_change(|s: &mut State, date| s.datetime.pending_date = Some(date))
                .on_accept(|s: &mut State, date| {
                    s.datetime.date = Some(date);
                    s.datetime.date_picker_open = false;
                })
                .build(theme, overlays),
        )
        .child(
            dt::TimePicker::<State>::new("time-picker")
                .header("TimePicker")
                .time(d.time)
                .pending_time(d.pending_time)
                .open(d.time_picker_open)
                .minute_increment(5)
                .width(330.0)
                .on_toggle(|s: &mut State| {
                    s.datetime.time_picker_open = !s.datetime.time_picker_open
                })
                .on_close(|s: &mut State| s.datetime.time_picker_open = false)
                .on_pending_change(|s: &mut State, time| s.datetime.pending_time = Some(time))
                .on_accept(|s: &mut State, time| {
                    s.datetime.time = Some(time);
                    s.datetime.time_picker_open = false;
                })
                .build(theme, overlays),
        )
        .child(caption(
            theme,
            format!(
                "Selection: {} • {}",
                selected.format_long(),
                d.time
                    .map(|time| time.format_12h())
                    .unwrap_or_else(|| "no time selected".into())
            ),
        ));

    super::page_shell(
        state,
        Page::DateTime,
        vec![section_card(
            theme,
            "datetime-calendar-card",
            "CalendarView",
            row()
                .gap(24.0)
                .children(vec![calendar, col().grow(1.0).child(pickers)]),
        )],
    )
}
