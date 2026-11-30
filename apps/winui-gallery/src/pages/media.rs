use winui_rune::controls::{basic_input, media as md};
use winui_rune::prelude::*;
use winui_rune::rune::{El, col, row};

use crate::state::{Page, State};

use super::{caption, section_card, wrap_row};

fn icon_source(icon: FluentIcon) -> IconSource {
    IconSource::Fluent(icon)
}

pub fn page(state: &State, theme: &WinUiTheme) -> El {
    let m = &state.media;
    let icons = col()
        .gap(14.0)
        .child(wrap_row(vec![
            md::SymbolIcon::new(FluentIcon::Play)
                .size(28.0)
                .color(theme.colors.accent_fill_default)
                .key("media-symbol")
                .build(theme),
            md::FontIcon::new("\u{E756}")
                .size(28.0)
                .color(theme.colors.accent_fill_default)
                .key("media-font")
                .build(theme),
            md::PathIcon::new("M12 2 L22 22 H2 Z", 24.0)
                .size(28.0)
                .filled(true)
                .color(theme.colors.accent_fill_default)
                .key("media-path")
                .build(theme),
            md::BitmapIcon::new(m.pixels.clone())
                .size(36.0)
                .corner_radius(6.0)
                .badge(theme.colors.accent_fill_default)
                .key("media-bitmap")
                .build(theme),
        ]))
        .child(
            row()
                .gap(12.0)
                .center_y()
                .child(
                    md::AnimatedIcon::new(
                        icon_source(FluentIcon::Play),
                        icon_source(FluentIcon::Pause),
                    )
                    .active(m.animated_active)
                    .size(36.0)
                    .color(theme.colors.text_primary)
                    .active_color(theme.colors.accent_fill_default)
                    .key("media-animated")
                    .build(theme),
                )
                .child(
                    basic_input::Button::<State>::new(
                        "media-animated-toggle",
                        if m.animated_active {
                            "Deactivate AnimatedIcon"
                        } else {
                            "Activate AnimatedIcon"
                        },
                    )
                    .on_press(|s: &mut State| s.media.animated_active = !s.media.animated_active)
                    .build(theme),
                ),
        )
        .child(caption(
            theme,
            "SymbolIcon • FontIcon • PathIcon • BitmapIcon • AnimatedIcon",
        ));

    let image = row().gap(18.0).children(vec![
        md::Image::new("media-image-1")
            .size(240.0, 136.0)
            .corner_radius(8.0)
            .frame(true)
            .caption("Placeholder image with frame")
            .build(theme),
        md::Image::new("media-image-2")
            .size(160.0, 136.0)
            .stretch(md::ImageStretch::UniformToFill)
            .corner_radius(8.0)
            .caption("UniformToFill")
            .build(theme),
    ]);

    let transport = md::MediaTransportControls::<State>::new("media-transport")
        .elapsed(m.elapsed)
        .duration(m.duration)
        .buffered(m.elapsed + 24.0)
        .playing(m.playing)
        .muted(m.muted)
        .volume(m.volume)
        .full_width()
        .show_stop(true)
        .on_play_pause(|s: &mut State| s.media.playing = !s.media.playing)
        .on_previous(|s: &mut State| s.media.elapsed = 0.0)
        .on_next(|s: &mut State| s.media.elapsed = s.media.duration)
        .on_stop(|s: &mut State| {
            s.media.playing = false;
            s.media.elapsed = 0.0;
        })
        .on_toggle_mute(|s: &mut State| s.media.muted = !s.media.muted)
        .on_volume_change(|s: &mut State, volume| s.media.volume = volume)
        .on_seek(|s: &mut State, seconds| s.media.elapsed = seconds)
        .build(theme);

    let webview = md::WebViewHost::<State>::new("media-webview", "https://example.com/")
        .navigation_bar(true)
        .can_go_back(true)
        .can_go_forward(false)
        .secure(true)
        .full_width()
        .height(260.0)
        .content(
            caption(
                theme,
                "Cross-platform WebViewHost frame with navigation chrome and content surface.",
            )
            .padding(20.0),
        )
        .build(theme);

    super::page_shell(
        state,
        Page::Media,
        vec![
            section_card(theme, "media-icons-card", "Icon elements", icons),
            section_card(theme, "media-image-card", "Image", image),
            section_card(
                theme,
                "media-transport-card",
                "MediaTransportControls",
                transport,
            ),
            section_card(theme, "media-webview-card", "WebViewHost", webview),
        ],
    )
}
