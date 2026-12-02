use rune::{Color, Cx, El, ElementInfo, Env, Pixels, Runtime, col, row};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, HighContrastScheme, WinUiTheme};

use super::*;
use winui_controls_core::IconSource;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_size(actual: [f32; 4], w: f32, h: f32) {
    assert!(
        (actual[2] - w).abs() < 0.01 && (actual[3] - h).abs() < 0.01,
        "size {actual:?} != {w}x{h}"
    );
}

fn element<S>(rt: &Runtime<S>, key: &str) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|entry| entry.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing element {key}"))
}

fn assert_color_close(actual: Color, expected: Color) {
    for (actual, expected, channel) in [
        (actual.r, expected.r, "r"),
        (actual.g, expected.g, "g"),
        (actual.b, expected.b, "b"),
        (actual.a, expected.a, "a"),
    ] {
        assert!(
            (actual - expected).abs() < 0.003,
            "{channel}: {actual} != {expected}"
        );
    }
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    let (x, y) = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

#[derive(Clone, Copy)]
struct ThemeCase {
    theme: WinUiTheme,
}

fn matrix_view(s: &ThemeCase, _: &mut Cx<ThemeCase>) -> El {
    let theme = s.theme;
    col().padding(10.0).gap(8.0).children([
        row().gap(8.0).center_y().children([
            SymbolIcon::new(FluentIcon::Search)
                .size(20.0)
                .key("symbol")
                .build(&theme),
            FontIcon::new("\u{e700}")
                .size(20.0)
                .weight(600.0)
                .key("font")
                .build(&theme),
            PathIcon::new("M2 2 L14 14 M14 2 L2 14", 16.0)
                .size(20.0)
                .stroked()
                .key("path")
                .build(&theme),
            BitmapIcon::empty()
                .size(24.0)
                .badge(theme.colors.accent_fill_default)
                .key("bitmap")
                .build(&theme),
            AnimatedIcon::new(
                IconSource::Fluent(FluentIcon::ChevronDown),
                IconSource::Fluent(FluentIcon::ChevronUp),
            )
            .active(true)
            .size(20.0)
            .rotation_degrees(180.0)
            .key("animated")
            .build(&theme),
        ]),
        Image::new("image")
            .size(160.0, 90.0)
            .corner_radius(8.0)
            .show_placeholder(true)
            .caption("Caption")
            .build(&theme),
        MediaTransportControls::<ThemeCase>::new("transport")
            .width(420.0)
            .elapsed(65.0)
            .duration(200.0)
            .buffered_fraction(0.8)
            .playing(true)
            .volume(0.6)
            .build(&theme),
        WebViewHost::<ThemeCase>::new("webview", "https://example.com")
            .size(420.0, 180.0)
            .can_go_back(true)
            .can_go_forward(true)
            .build(&theme),
    ])
}

#[test]
fn media_controls_construct_with_winui_geometry_across_all_theme_modes() {
    let custom =
        AccentPalette::from_base(rune::color::hex("#D13438").unwrap_or(Color::TRANSPARENT));
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(custom),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];

    for theme in themes {
        let mut rt = Runtime::new(
            ThemeCase { theme },
            matrix_view,
            (460.0, 460.0),
            Env::new(theme.mode.is_dark(), 1.0),
        );
        rt.frame(0.0);
        assert_size(rect(&rt, "symbol"), 20.0, 20.0);
        assert_size(rect(&rt, "path"), 20.0, 20.0);
        assert_size(rect(&rt, "bitmap"), 24.0, 24.0);
        assert_size(rect(&rt, "animated"), 20.0, 20.0);
        assert_size(rect(&rt, "image"), 160.0, 90.0);
        assert_size(rect(&rt, "transport"), 420.0, 99.0);
        assert_size(rect(&rt, "transport-seek"), 406.0, 32.0);
        assert_size(rect(&rt, "transport-play-pause"), 40.0, 40.0);
        assert_size(rect(&rt, "transport-volume"), 100.0, 18.0);
        assert_size(rect(&rt, "webview"), 420.0, 180.0);
        assert_size(rect(&rt, "webview-navigation-bar"), 420.0, 40.0);
        assert_size(rect(&rt, "webview-back"), 28.0, 28.0);
    }
}

#[test]
fn media_time_formatting_matches_transport_clock_conventions() {
    assert_eq!(format_media_time(0.0), "0:00");
    assert_eq!(format_media_time(9.9), "0:09");
    assert_eq!(format_media_time(65.0), "1:05");
    assert_eq!(format_media_time(599.0), "9:59");
    assert_eq!(format_media_time(600.0), "10:00");
    assert_eq!(format_media_time(3661.0), "1:01:01");
    assert_eq!(format_media_time(f32::NAN), "0:00");
    assert_eq!(format_media_time(-4.0), "0:00");
}

#[test]
fn buffered_seconds_uses_the_final_duration_independent_of_builder_order() {
    let buffered_first = MediaTransportControls::<()>::new("buffered-first")
        .buffered(30.0)
        .duration(60.0);
    let duration_first = MediaTransportControls::<()>::new("duration-first")
        .duration(60.0)
        .buffered(30.0);

    assert_eq!(buffered_first.effective_buffered_fraction(), 0.5);
    assert_eq!(duration_first.effective_buffered_fraction(), 0.5);
    assert_eq!(
        MediaTransportControls::<()>::new("duration-changed")
            .buffered(30.0)
            .duration(60.0)
            .duration(120.0)
            .effective_buffered_fraction(),
        0.25
    );
}

#[derive(Default)]
struct TransportState {
    play_pause: usize,
    previous: usize,
    next: usize,
    stop: usize,
    mute: usize,
    fullscreen: usize,
    more: usize,
    seeks: Vec<f32>,
    volumes: Vec<f32>,
}

fn transport_view(_: &TransportState, _: &mut Cx<TransportState>) -> El {
    let theme = WinUiTheme::dark();
    col().padding(10.0).child(
        MediaTransportControls::<TransportState>::new("transport")
            .width(420.0)
            .duration(200.0)
            .elapsed(50.0)
            .buffered_fraction(0.75)
            .show_stop(true)
            .on_play_pause(|s: &mut TransportState| s.play_pause += 1)
            .on_previous(|s: &mut TransportState| s.previous += 1)
            .on_next(|s: &mut TransportState| s.next += 1)
            .on_stop(|s: &mut TransportState| s.stop += 1)
            .on_toggle_mute(|s: &mut TransportState| s.mute += 1)
            .on_fullscreen(|s: &mut TransportState| s.fullscreen += 1)
            .on_more(|s: &mut TransportState| s.more += 1)
            .on_seek(|s: &mut TransportState, v| s.seeks.push(v))
            .on_volume_change(|s: &mut TransportState, v| s.volumes.push(v))
            .build(&theme),
    )
}

#[test]
fn transport_buttons_and_seek_volume_callbacks_fire() {
    let mut rt = Runtime::new(
        TransportState::default(),
        transport_view,
        (460.0, 140.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    click(&mut rt, "transport-play-pause");
    click(&mut rt, "transport-previous");
    click(&mut rt, "transport-next");
    click(&mut rt, "transport-stop");
    click(&mut rt, "transport-mute");
    click(&mut rt, "transport-fullscreen");
    click(&mut rt, "transport-more");
    assert_eq!(rt.state.play_pause, 1);
    assert_eq!(rt.state.previous, 1);
    assert_eq!(rt.state.next, 1);
    assert_eq!(rt.state.stop, 1);
    assert_eq!(rt.state.mute, 1);
    assert_eq!(rt.state.fullscreen, 1);
    assert_eq!(rt.state.more, 1);

    let seek = rect(&rt, "transport-seek");
    rt.pointer_down(seek[0] + 8.0, seek[1] + 12.0);
    rt.pointer_move(seek[0] + seek[2] * 0.5, seek[1] + 12.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(seek[0] + seek[2] * 0.5, seek[1] + 12.0);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.seeks.is_empty());
    let seek_seconds = *rt.state.seeks.last().unwrap();
    assert!((seek_seconds - 100.0).abs() < 15.0, "seek={seek_seconds}");

    let volume = rect(&rt, "transport-volume");
    rt.pointer_down(volume[0] + 2.0, volume[1] + 9.0);
    rt.pointer_move(volume[0] + volume[2] * 0.5, volume[1] + 9.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(volume[0] + volume[2] * 0.5, volume[1] + 9.0);
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.volumes.is_empty());
    let volume_value = *rt.state.volumes.last().unwrap();
    assert!((volume_value - 0.5).abs() < 0.12, "volume={volume_value}");
}

#[test]
fn transport_layout_matches_native_slider_time_and_command_rows() {
    struct S;
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).child(
            MediaTransportControls::<S>::new("native-transport")
                .width(480.0)
                .show_stop(false)
                .build(&theme),
        )
    }

    let mut rt = Runtime::new(S, view, (520.0, 160.0), Env::new(true, 1.0));
    rt.frame(0.0);

    let root = rect(&rt, "native-transport");
    assert_size(root, 480.0, 99.0);
    let seek_row = rect(&rt, "native-transport-seek-row");
    let time_row = rect(&rt, "native-transport-time-text");
    let command_bar = rect(&rt, "native-transport-command-bar");
    assert_size(command_bar, 480.0, 40.0);
    assert!(
        seek_row[1] + seek_row[3] <= time_row[1] + 0.01,
        "slider row must sit above the time row: {seek_row:?} vs {time_row:?}"
    );
    assert!(
        time_row[1] + time_row[3] <= command_bar[1] + 0.01,
        "time row must sit above the command bar: {time_row:?} vs {command_bar:?}"
    );
    assert!(
        (command_bar[1] + command_bar[3] + 3.0 - (root[1] + root[3])).abs() < 0.01,
        "command bar plus its 3 px bottom margin must reach the panel bottom: {command_bar:?} vs {root:?}"
    );

    let x = |key: &str| rect(&rt, key)[0];
    assert!(x("native-transport-mute") < x("native-transport-volume"));
    assert!(x("native-transport-volume") < x("native-transport-previous"));
    assert!(x("native-transport-previous") < x("native-transport-play-pause"));
    assert!(x("native-transport-play-pause") < x("native-transport-next"));
    assert!(x("native-transport-next") < x("native-transport-fullscreen"));
    assert!(x("native-transport-fullscreen") < x("native-transport-more"));

    assert!(rt.presented("native-transport-elapsed").is_some());
    assert!(rt.presented("native-transport-remaining").is_some());
    assert!(rt.presented("native-transport-left-controls").is_none());
    assert!(rt.presented("native-transport-transport-buttons").is_none());
}

#[test]
fn transport_default_width_uses_winui_min_max_bounds() {
    struct S;
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).gap(8.0).children([
            MediaTransportControls::<S>::new("bounded-transport")
                .show_stop(false)
                .build(&theme),
            MediaTransportControls::<S>::new("bounded-transport-full")
                .show_stop(false)
                .full_width()
                .build(&theme),
        ])
    }

    let mut wide = Runtime::new(S, view, (1000.0, 230.0), Env::new(true, 1.0));
    wide.frame(0.0);
    assert_eq!(rect(&wide, "bounded-transport")[2], 720.0);
    assert_eq!(rect(&wide, "bounded-transport-full")[2], 720.0);

    let mut narrow = Runtime::new(S, view, (280.0, 230.0), Env::new(true, 1.0));
    narrow.frame(0.0);
    assert_eq!(rect(&narrow, "bounded-transport")[2], 296.0);
    assert_eq!(rect(&narrow, "bounded-transport-full")[2], 296.0);
}

#[test]
fn image_without_source_is_chromeless_until_placeholder_is_explicitly_enabled() {
    struct S;
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::dark();
        col().padding(10.0).gap(4.0).children([
            Image::new("empty-default").size(80.0, 40.0).build(&theme),
            Image::new("empty-none")
                .source(ImageSource::None)
                .size(80.0, 40.0)
                .build(&theme),
            Image::new("empty-placeholder")
                .source(ImageSource::None)
                .show_placeholder(true)
                .size(80.0, 40.0)
                .build(&theme),
        ])
    }

    let theme = WinUiTheme::dark();
    let mut rt = Runtime::new(S, view, (120.0, 170.0), Env::new(true, 1.0));
    rt.frame(0.0);

    assert_color_close(element(&rt, "empty-default").fill, Color::TRANSPARENT);
    assert_color_close(element(&rt, "empty-none").fill, Color::TRANSPARENT);
    assert_color_close(
        element(&rt, "empty-placeholder").fill,
        theme.colors.card_bg_secondary,
    );
}

struct BitmapState {
    pixels: Pixels,
}

fn bitmap_view(s: &BitmapState, _: &mut Cx<BitmapState>) -> El {
    let theme = WinUiTheme::dark();
    col().padding(10.0).gap(8.0).children([
        BitmapIcon::new(s.pixels.clone())
            .size(20.0)
            .key("ready-bitmap")
            .build(&theme),
        Image::new("ready-image")
            .size(80.0, 40.0)
            .source(s.pixels.clone())
            .stretch(ImageStretch::Fill)
            .placeholder(false)
            .build(&theme),
        Image::new("stretch-none")
            .size(80.0, 40.0)
            .source(s.pixels.clone())
            .stretch(ImageStretch::None)
            .placeholder(false)
            .build(&theme),
        Image::new("stretch-uniform-to-fill")
            .size(80.0, 40.0)
            .source(s.pixels.clone())
            .stretch(ImageStretch::UniformToFill)
            .placeholder(false)
            .build(&theme),
    ])
}

#[test]
fn pixels_sources_render_in_bitmap_icon_and_all_image_stretch_modes() {
    let pixels = Pixels::new();
    pixels.set(2, 2, vec![255, 32, 32, 255].repeat(4));
    let mut rt = Runtime::new(
        BitmapState { pixels },
        bitmap_view,
        (120.0, 170.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "ready-bitmap"), 20.0, 20.0);
    assert_size(rect(&rt, "ready-image"), 80.0, 40.0);
    assert_size(rect(&rt, "stretch-none"), 80.0, 40.0);
    assert_size(rect(&rt, "stretch-uniform-to-fill"), 80.0, 40.0);
}

#[test]
fn webview_https_detection_requires_the_strict_https_scheme() {
    assert!(super::web_view::is_strict_https_url("https://example.com"));
    assert!(super::web_view::is_strict_https_url(
        "  HTTPS://example.com/docs  "
    ));
    assert!(!super::web_view::is_strict_https_url(
        "httpsx://example.com"
    ));
    assert!(!super::web_view::is_strict_https_url("https:/example.com"));
    assert!(!super::web_view::is_strict_https_url("http://example.com"));
}

#[test]
fn webview_placeholder_card_clamps_to_narrow_hosts() {
    struct S;
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::light();
        col().padding(10.0).child(
            WebViewHost::<S>::new("narrow-webview", "https://example.com")
                .navigation_bar(false)
                .size(240.0, 160.0)
                .build(&theme),
        )
    }

    let mut rt = Runtime::new(S, view, (280.0, 200.0), Env::new(false, 1.0));
    rt.frame(0.0);

    let content = rect(&rt, "narrow-webview-content");
    let card = rect(&rt, "narrow-webview-placeholder-card");
    assert!(
        card[2] <= content[2] + 0.01,
        "placeholder width {} overflowed content width {}",
        card[2],
        content[2]
    );
    assert!(
        (card[2] - 240.0).abs() < 0.01,
        "placeholder width {} != 240",
        card[2]
    );
}

#[derive(Default)]
struct WebViewState {
    back: usize,
    forward: usize,
    refresh: usize,
}

fn webview_view(_: &WebViewState, _: &mut Cx<WebViewState>) -> El {
    let theme = WinUiTheme::light();
    col().padding(10.0).child(
        WebViewHost::<WebViewState>::new("webview", "https://contoso.example/docs")
            .size(420.0, 220.0)
            .can_go_back(true)
            .can_go_forward(true)
            .content(rune::el().fill(Color::BLACK.alpha(0.2)))
            .on_back(|s: &mut WebViewState| s.back += 1)
            .on_forward(|s: &mut WebViewState| s.forward += 1)
            .on_refresh(|s: &mut WebViewState| s.refresh += 1)
            .build(&theme),
    )
}

#[test]
fn webview_navigation_callbacks_fire_and_custom_content_slot_is_presented() {
    let mut rt = Runtime::new(
        WebViewState::default(),
        webview_view,
        (460.0, 260.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "webview"), 420.0, 220.0);
    assert!(rt.presented("webview-content").is_some());
    click(&mut rt, "webview-back");
    click(&mut rt, "webview-forward");
    click(&mut rt, "webview-refresh");
    assert_eq!(rt.state.back, 1);
    assert_eq!(rt.state.forward, 1);
    assert_eq!(rt.state.refresh, 1);
}

#[test]
fn webview_can_hide_navigation_chrome() {
    struct S;
    fn view(_: &S, _: &mut Cx<S>) -> El {
        let theme = WinUiTheme::high_contrast(HighContrastScheme::Aquatic);
        col().padding(10.0).child(
            WebViewHost::<S>::new("bare-webview", "http://insecure.example")
                .navigation_bar(false)
                .size(240.0, 160.0)
                .build(&theme),
        )
    }
    let mut rt = Runtime::new(S, view, (280.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_size(rect(&rt, "bare-webview"), 240.0, 160.0);
    assert!(rt.presented("bare-webview-navigation-bar").is_none());
    assert!(rt.presented("bare-webview-content").is_some());
}
