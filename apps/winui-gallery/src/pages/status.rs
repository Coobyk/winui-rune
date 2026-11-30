use winui_rune::controls::{basic_input, status as st};
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, row};

use crate::state::{Page, State};

use super::{caption, section_card, wrap_row};

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let s = &state.status;
    let mut bars = col().gap(12.0);
    let entries = [
        (
            Severity::Informational,
            "Informational",
            "A reusable information bar.",
            s.info_open[0],
            0usize,
        ),
        (
            Severity::Success,
            "Success",
            "The operation completed successfully.",
            s.info_open[1],
            1usize,
        ),
        (
            Severity::Warning,
            "Warning",
            "Review this warning before continuing.",
            s.info_open[2],
            2usize,
        ),
        (
            Severity::Error,
            "Error",
            "Something went wrong and needs attention.",
            s.info_open[3],
            3usize,
        ),
    ];
    for (severity, title, message, open, index) in entries {
        if open {
            bars.push_child(
                st::InfoBar::<State>::new(format!("info-{index}"), severity)
                    .title(title)
                    .message(message)
                    .closable(true)
                    .is_open(true)
                    .on_close(move |state: &mut State| state.status.info_open[index] = false)
                    .build(theme),
            );
        }
    }
    bars.push_child(
        basic_input::Button::<State>::new("info-reopen", "Reopen all InfoBars")
            .on_press(|state: &mut State| state.status.info_open = [true; 4])
            .build(theme),
    );

    let badges = wrap_row(vec![
        row()
            .gap(8.0)
            .center_y()
            .child(caption(theme, "Dot"))
            .child(st::InfoBadge::new("badge-dot").build(theme)),
        row()
            .gap(8.0)
            .center_y()
            .child(caption(theme, "Numeric"))
            .child(st::InfoBadge::value("badge-10", 10).build(theme)),
        row()
            .gap(8.0)
            .center_y()
            .child(caption(theme, "99+"))
            .child(st::InfoBadge::value("badge-128", 128).build(theme)),
        row()
            .gap(8.0)
            .center_y()
            .child(caption(theme, "Icon"))
            .child(st::InfoBadge::icon("badge-info", FluentIcon::Info).build(theme)),
    ]);

    let progress = col()
        .gap(14.0)
        .child(
            basic_input::Slider::<State>::new("status-progress-slider", s.progress)
                .header("Determinate value")
                .range(0.0, 1.0)
                .step(0.01)
                .width(380.0)
                .on_change(|state: &mut State, value| state.status.progress = value)
                .build(theme),
        )
        .child(
            st::ProgressBar::determinate("progress-determinate", s.progress)
                .width(380.0)
                .label("Downloading updates")
                .build(theme),
        )
        .child(
            st::ProgressBar::indeterminate("progress-indeterminate")
                .width(380.0)
                .phase(s.indeterminate_phase)
                .build(theme),
        )
        .child(
            st::ProgressBar::paused("progress-paused", s.progress)
                .width(380.0)
                .label("Paused")
                .build(theme),
        )
        .child(
            st::ProgressBar::error("progress-error", s.progress)
                .width(380.0)
                .label("Error")
                .build(theme),
        )
        .child(row().gap(24.0).center_y().children(vec![
                st::ProgressRing::determinate("ring-determinate", s.progress)
                    .label("64%")
                    .build(theme),
                st::ProgressRing::indeterminate("ring-indeterminate")
                    .phase(s.indeterminate_phase)
                    .size(48.0)
                    .build(theme),
            ]));

    let people = wrap_row(vec![
        st::PersonPicture::new("person-jane")
            .display_name("Jane Doe")
            .badge_number(3)
            .size(56.0)
            .build(theme),
        st::PersonPicture::new("person-alex")
            .initials("AK")
            .badge_glyph(FluentIcon::Completed)
            .size(56.0)
            .build(theme),
        st::PersonPicture::new("person-group")
            .display_name("Design Team")
            .is_group(true)
            .badge_text("G")
            .size(56.0)
            .build(theme),
    ]);

    super::page_shell(
        state,
        Page::Status,
        vec![
            section_card(theme, "status-info-card", "InfoBar", bars),
            section_card(theme, "status-badges-card", "InfoBadge", badges),
            section_card(
                theme,
                "status-progress-card",
                "ProgressBar and ProgressRing",
                progress,
            ),
            section_card(theme, "status-people-card", "PersonPicture", people),
        ],
    )
}
