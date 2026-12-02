use rune::{Color, Cx, El, Env, Pick, Runtime, col, el, row, text};
use winui_icons::FluentIcon;
use winui_tokens::{AccentPalette, EdgeInsets, HighContrastScheme, WinUiTheme};

use winui_controls_core::IconSource;

use super::*;

fn rect<S>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
    rt.presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

fn assert_rect(actual: [f32; 4], expected: [f32; 4]) {
    for index in 0..4 {
        assert!(
            (actual[index] - expected[index]).abs() < 0.01,
            "rect {actual:?} != {expected:?} at {index}"
        );
    }
}

fn assert_size(actual: [f32; 4], width: f32, height: f32) {
    assert!(
        (actual[2] - width).abs() < 0.01 && (actual[3] - height).abs() < 0.01,
        "size {actual:?} != {width}x{height}"
    );
}

fn assert_color_close(actual: Color, expected: Color) {
    for (actual, expected) in [
        (actual.r, expected.r),
        (actual.g, expected.g),
        (actual.b, expected.b),
        (actual.a, expected.a),
    ] {
        assert!((actual - expected).abs() < 0.01, "{actual} != {expected}");
    }
}

fn element_fill<S>(rt: &Runtime<S>, key: &str) -> Color {
    rt.elements()
        .into_iter()
        .find(|element| element.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("missing {key}"))
        .fill
}

fn click_point<S>(rt: &mut Runtime<S>, x: f32, y: f32) {
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
}

fn click<S>(rt: &mut Runtime<S>, key: &str) {
    let r = rect(rt, key);
    click_point(rt, r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
}

fn tile(key: &'static str, width: f32, height: f32) -> El {
    el().key(key)
        .w(width)
        .h(height)
        .fill(winui_tokens::rgb8(0x40, 0x80, 0xC0))
}

#[derive(Clone, Copy)]
struct LayoutState {
    theme: WinUiTheme,
    expanded: bool,
    toggles: usize,
    split_mode: SplitViewDisplayMode,
    split_placement: SplitViewPanePlacement,
    split_open: bool,
    dismissals: usize,
    scroll_value: f32,
    card_presses: usize,
    inner_presses: usize,
}

impl LayoutState {
    fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            expanded: false,
            toggles: 0,
            split_mode: SplitViewDisplayMode::Inline,
            split_placement: SplitViewPanePlacement::Left,
            split_open: false,
            dismissals: 0,
            scroll_value: 0.25,
            card_presses: 0,
            inner_presses: 0,
        }
    }
}

fn expander_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    Expander::<LayoutState>::new("expander", "Expander header")
        .expanded(s.expanded)
        .content(
            col()
                .key("expander-body-copy")
                .h(64.0)
                .child(text("Expanded content")),
        )
        .on_toggle(|s: &mut LayoutState, expanded| {
            s.expanded = expanded;
            s.toggles += 1;
        })
        .build(&s.theme)
}

#[test]
fn expander_collapsed_geometry_and_toggle_expand_content() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        expander_view,
        (400.0, 240.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);

    assert!((rect(&rt, "expander")[2] - 400.0).abs() < 0.01);
    assert_size(rect(&rt, "expander-header"), 400.0, 48.0);
    assert_size(rect(&rt, "expander-chevron"), 32.0, 32.0);
    assert!(rt.presented("expander-content").is_none());

    click(&mut rt, "expander-header");
    assert_eq!(rt.state.toggles, 1);
    assert!(rt.state.expanded);
    assert!(rt.presented("expander-content").is_some());
    assert!(rect(&rt, "expander-content")[1] >= 48.0);
}

fn expander_up_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    Expander::<LayoutState>::new("up-expander", "Up expander")
        .direction(ExpandDirection::Up)
        .expanded(true)
        .content(el().key("up-body").h(50.0))
        .build(&s.theme)
}

#[test]
fn expander_up_places_body_above_header() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        expander_up_view,
        (320.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rect(&rt, "up-expander-content")[1] < rect(&rt, "up-expander-header")[1]);
}

#[test]
fn expander_border_sides_follow_rune_top_right_bottom_left_order() {
    use super::expander::{expander_body_border_widths, expander_header_border_widths};

    assert_eq!(
        expander_header_border_widths(ExpandDirection::Down, true),
        [1.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(
        expander_body_border_widths(ExpandDirection::Down),
        [0.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(
        expander_header_border_widths(ExpandDirection::Up, true),
        [0.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(
        expander_body_border_widths(ExpandDirection::Up),
        [1.0, 1.0, 1.0, 1.0]
    );
}

fn disabled_expander_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    Expander::<LayoutState>::new("disabled-expander", "Disabled")
        .disabled(true)
        .on_toggle(|s: &mut LayoutState, expanded| {
            s.expanded = expanded;
            s.toggles += 1;
        })
        .build(&s.theme)
}

#[test]
fn disabled_expander_does_not_fire_toggle_callback() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        disabled_expander_view,
        (360.0, 140.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "disabled-expander-header");
    assert_eq!(rt.state.toggles, 0);
    assert!(!rt.state.expanded);
}

fn settings_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    col().w_full().h_full().gap(8.0).padding(8.0).child(
        SettingsCard::<LayoutState>::new("settings-card", "Keyboard")
            .description("Choose keyboard shortcuts and input behavior")
            .leading_icon(IconSource::Fluent(FluentIcon::Settings))
            .clickable(true)
            .build(&s.theme),
    )
}

#[test]
fn settings_card_uses_68px_settings_geometry_and_action_icon() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        settings_view,
        (520.0, 180.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "settings-card"), 504.0, 68.0);
}

fn compact_settings_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    col().padding(8.0).child(
        SettingsCard::<LayoutState>::new("compact-settings-card", "Compact")
            .compact()
            .build(&s.theme),
    )
}

#[test]
fn compact_settings_card_uses_52px_height() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        compact_settings_view,
        (420.0, 140.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!((rect(&rt, "compact-settings-card")[3] - 52.0).abs() < 0.01);
}

fn settings_expander_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    SettingsExpander::<LayoutState>::new("settings-expander", "Sound")
        .description("Output, input, and advanced sound settings")
        .leading_icon(IconSource::Fluent(FluentIcon::Settings))
        .expanded(s.expanded)
        .item(el().key("sound-output").h(20.0))
        .item(el().key("sound-input").h(20.0))
        .on_toggle(|s: &mut LayoutState, expanded| {
            s.expanded = expanded;
            s.toggles += 1;
        })
        .build(&s.theme)
}

#[test]
fn settings_expander_reveals_hairline_separated_items() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        settings_expander_view,
        (520.0, 260.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!(rt.presented("sound-output").is_none());
    click(&mut rt, "settings-expander-header");
    assert_eq!(rt.state.toggles, 1);
    for _ in 0..120 {
        rt.frame(1.0 / 60.0);
    }
    assert!(rt.presented("sound-output").is_some());
    assert!(rt.presented("sound-input").is_some());
    assert!(rect(&rt, "sound-input")[1] > rect(&rt, "sound-output")[1]);
    assert_size(rect(&rt, "settings-expander-content-item-0"), 520.0, 52.0);
    assert!((rect(&rt, "sound-output")[0] - 58.0).abs() < 0.01);
}

fn disabled_settings_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    col()
        .w_full()
        .h_full()
        .gap(8.0)
        .padding(8.0)
        .child(
            SettingsCard::<LayoutState>::new("disabled-settings-card", "Disabled card")
                .disabled(true)
                .on_press(|s: &mut LayoutState| s.card_presses += 1)
                .build(&s.theme),
        )
        .child(
            SettingsExpander::<LayoutState>::new("disabled-settings-expander", "Disabled expander")
                .disabled(true)
                .on_toggle(|s: &mut LayoutState, expanded| {
                    s.expanded = expanded;
                    s.toggles += 1;
                })
                .build(&s.theme),
        )
}

#[test]
fn disabled_settings_card_and_expander_do_not_fire_callbacks() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        disabled_settings_view,
        (520.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "disabled-settings-card");
    click(&mut rt, "disabled-settings-expander-header");
    assert_eq!(rt.state.card_presses, 0);
    assert_eq!(rt.state.toggles, 0);
    assert!(!rt.state.expanded);
}

fn nested_action_settings_card_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    col().w_full().h_full().padding(8.0).child(
        SettingsCard::<LayoutState>::new("nested-settings-card", "Outer card")
            .trailing(
                el().key("nested-action")
                    .size(24.0, 24.0)
                    .hit()
                    .on_press(|s: &mut LayoutState| s.inner_presses += 1),
            )
            .on_press(|s: &mut LayoutState| s.card_presses += 1)
            .build(&s.theme),
    )
}

#[test]
fn nested_settings_card_action_does_not_activate_outer_card() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        nested_action_settings_card_view,
        (520.0, 120.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    click(&mut rt, "nested-action");
    assert_eq!(rt.state.inner_presses, 1);
    assert_eq!(rt.state.card_presses, 0);
}

fn split_view_scene(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    SplitView::<LayoutState>::new("split")
        .display_mode(s.split_mode)
        .pane_placement(s.split_placement)
        .is_pane_open(s.split_open)
        .on_light_dismiss(|s: &mut LayoutState| {
            s.dismissals += 1;
            s.split_open = false;
        })
        .pane(
            el().key("split-pane-content")
                .fill(winui_tokens::rgb8(0x30, 0x30, 0x30)),
        )
        .content(
            el().key("split-main-content")
                .fill(winui_tokens::rgb8(0x60, 0x60, 0x60)),
        )
        .build(&s.theme)
}

fn split_runtime(mode: SplitViewDisplayMode, open: bool) -> Runtime<LayoutState> {
    let mut state = LayoutState::new(WinUiTheme::dark());
    state.split_mode = mode;
    state.split_open = open;
    let mut rt = Runtime::new(state, split_view_scene, (600.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

#[test]
fn split_view_inline_open_reserves_open_width() {
    let rt = split_runtime(SplitViewDisplayMode::Inline, true);
    assert_rect(rect(&rt, "split-pane"), [0.0, 0.0, 320.0, 300.0]);
    assert_rect(rect(&rt, "split-main-content"), [320.0, 0.0, 280.0, 300.0]);
}

#[test]
fn split_view_compact_inline_closed_reserves_compact_width() {
    let rt = split_runtime(SplitViewDisplayMode::CompactInline, false);
    assert_rect(rect(&rt, "split-pane"), [0.0, 0.0, 48.0, 300.0]);
    assert_rect(rect(&rt, "split-main-content"), [48.0, 0.0, 552.0, 300.0]);
}

#[test]
fn split_view_overlay_floats_without_reserving_width() {
    let rt = split_runtime(SplitViewDisplayMode::Overlay, true);
    assert_rect(rect(&rt, "split-main-content"), [0.0, 0.0, 600.0, 300.0]);
    assert_rect(rect(&rt, "split-overlay-pane"), [0.0, 0.0, 320.0, 300.0]);
    assert!(rt.presented("split-light-dismiss").is_some());
    let theme = WinUiTheme::dark();
    assert_color_close(
        element_fill(&rt, "split-overlay-pane"),
        theme.colors.solid_bg_tertiary,
    );
    assert!(element_fill(&rt, "split-light-dismiss").a <= 0.011);
}

#[test]
fn split_view_inner_borders_are_vertical_edges_in_rune_order() {
    use super::split_view::split_view_inner_border_widths;

    assert_eq!(
        split_view_inner_border_widths(SplitViewPanePlacement::Left),
        [0.0, 1.0, 0.0, 0.0]
    );
    assert_eq!(
        split_view_inner_border_widths(SplitViewPanePlacement::Right),
        [0.0, 0.0, 0.0, 1.0]
    );
}

#[test]
fn split_view_omits_zero_width_collapsed_inline_pane() {
    let rt = split_runtime(SplitViewDisplayMode::Inline, false);
    assert!(rt.presented("split-pane").is_none());
    assert_rect(rect(&rt, "split-main-content"), [0.0, 0.0, 600.0, 300.0]);
}

#[test]
fn split_view_overlay_right_placement_and_light_dismiss() {
    let mut state = LayoutState::new(WinUiTheme::dark());
    state.split_mode = SplitViewDisplayMode::Overlay;
    state.split_placement = SplitViewPanePlacement::Right;
    state.split_open = true;
    let mut rt = Runtime::new(state, split_view_scene, (600.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_rect(rect(&rt, "split-main-content"), [0.0, 0.0, 600.0, 300.0]);
    assert_rect(rect(&rt, "split-overlay-pane"), [280.0, 0.0, 320.0, 300.0]);

    click_point(&mut rt, 40.0, 150.0);
    assert_eq!(rt.state.dismissals, 1);
    assert!(!rt.state.split_open);
}

#[test]
fn split_view_compact_overlay_reserves_compact_width_and_floats_expansion() {
    let closed = split_runtime(SplitViewDisplayMode::CompactOverlay, false);
    assert_rect(
        rect(&closed, "split-main-content"),
        [48.0, 0.0, 552.0, 300.0],
    );

    let open = split_runtime(SplitViewDisplayMode::CompactOverlay, true);
    assert_rect(rect(&open, "split-main-content"), [48.0, 0.0, 552.0, 300.0]);
    assert_rect(rect(&open, "split-overlay-pane"), [0.0, 0.0, 320.0, 300.0]);
}

fn split_scrolling_content_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    SplitView::<LayoutState>::new("split-scroll-host")
        .display_mode(SplitViewDisplayMode::Inline)
        .is_pane_open(true)
        .pane(el().key("split-scroll-pane"))
        .content(
            col().key("split-content-column").child(
                ScrollViewer::vertical()
                    .key("split-inner-scroll")
                    .content(el().key("split-inner-tall").w(40.0).h(1000.0))
                    .build(&s.theme),
            ),
        )
        .build(&s.theme)
}

#[test]
fn split_view_content_min_height_zero_allows_vertical_scrolling() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        split_scrolling_content_view,
        (500.0, 300.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "split-inner-scroll"), 180.0, 300.0);
    rt.wheel(400.0, 150.0, -240.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    assert!(
        rect(&rt, "split-inner-tall")[1] < 0.0,
        "tall content did not scroll: {:?}",
        rect(&rt, "split-inner-tall")
    );
}

fn scroll_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    ScrollViewer::vertical()
        .key("scroll")
        .styled_scrollbars(true)
        .content(
            col()
                .key("tall-content")
                .w(300.0)
                .h(1000.0)
                .child(text("Tall content")),
        )
        .build(&s.theme)
}

#[test]
fn scrollviewer_is_bounded_and_mounts_optional_winui_scrollbar() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        scroll_view,
        (360.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "scroll"), 360.0, 220.0);
    assert!(rt.presented("winui-scroll-bar-v").is_some());
    let thumb = rect(&rt, "thumb");
    assert!(
        (thumb[0] - 356.0).abs() < 0.75
            && thumb[1].abs() < 0.75
            && (thumb[2] - 2.0).abs() < 0.75
            && (thumb[3] - 48.4).abs() < 1.5,
        "vertical thumb rect {thumb:?}"
    );
    assert_eq!(rt.scroll_at_bottom("scroll"), Some(false));
    assert_eq!(
        rt.element_at_with(355.0, 110.0, Pick::new().interactive(true))
            .and_then(|hit| hit.key().map(str::to_owned)),
        Some("winui-scroll-bar-v".to_owned())
    );

    rt.pointer_move(355.0, 110.0);
    for _ in 0..20 {
        rt.frame(1.0 / 60.0);
    }
    assert!(
        (rect(&rt, "thumb")[2] - 6.0).abs() < 0.75,
        "hovered thumb rect {:?}",
        rect(&rt, "thumb")
    );

    rt.pointer_down(355.0, 20.0);
    rt.pointer_move(355.0, 100.0);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(355.0, 100.0);
    rt.frame(1.0 / 60.0);
    assert!(
        rect(&rt, "tall-content")[1] < -100.0,
        "content y after scrollbar drag: {}",
        rect(&rt, "tall-content")[1]
    );

    rt.wheel(180.0, 110.0, -2000.0);
    for _ in 0..90 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(rt.scroll_at_bottom("scroll"), Some(true));
}

fn horizontal_scroll_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    ScrollViewer::horizontal()
        .key("scroll-x")
        .styled_scrollbars(true)
        .content(row().w(1000.0).h(180.0).child(text("Wide content")))
        .build(&s.theme)
}

#[test]
fn horizontal_scrollviewer_mounts_bottom_winui_scrollbar() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        horizontal_scroll_view,
        (360.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "scroll-x"), 360.0, 220.0);
    assert!(rt.presented("winui-scroll-bar-h").is_some());
    assert!(rt.presented("winui-scroll-bar-v").is_none());
    let thumb = rect(&rt, "thumb");
    assert!(
        thumb[0].abs() < 0.75
            && (thumb[1] - 216.0).abs() < 0.75
            && (thumb[2] - 129.6).abs() < 1.5
            && (thumb[3] - 2.0).abs() < 0.75,
        "horizontal thumb rect {thumb:?}"
    );
}

fn both_scroll_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    ScrollViewer::both()
        .key("scroll-xy")
        .styled_scrollbars(true)
        .content(col().w(1000.0).h(1000.0).child(text("Large canvas")))
        .build(&s.theme)
}

#[test]
fn two_axis_scrollviewer_mounts_both_winui_scrollbars() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        both_scroll_view,
        (360.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    assert_size(rect(&rt, "scroll-xy"), 360.0, 220.0);
    assert!(rt.presented("winui-scroll-bar-v").is_some());
    assert!(rt.presented("winui-scroll-bar-h").is_some());
}

fn scrollbar_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    ScrollBar::<LayoutState>::new(winui_controls_core::Orientation::Vertical)
        .key("standalone-scroll-bar")
        .value(s.scroll_value)
        .viewport_ratio(0.25)
        .length(160.0)
        .expanded(true)
        .on_change(|s: &mut LayoutState, value| s.scroll_value = value)
        .build(&s.theme)
}

#[test]
fn standalone_scrollbar_has_arrows_thumb_and_hit_geometry() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        scrollbar_view,
        (120.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "decrease"), 16.0, 16.0);
    assert_size(rect(&rt, "increase"), 16.0, 16.0);
    assert_size(rect(&rt, "track"), 16.0, 128.0);
    assert_size(rect(&rt, "thumb"), 6.0, 32.0);

    click(&mut rt, "increase");
    assert!((rt.state.scroll_value - 0.35).abs() < 0.001);
    click(&mut rt, "decrease");
    assert!((rt.state.scroll_value - 0.25).abs() < 0.001);
}

#[test]
fn standalone_scrollbar_enforces_30px_minimum_thumb() {
    fn small_ratio_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
        ScrollBar::<LayoutState>::new(winui_controls_core::Orientation::Vertical)
            .key("small-ratio-scroll-bar")
            .value(0.0)
            .viewport_ratio(0.05)
            .length(160.0)
            .expanded(true)
            .build(&s.theme)
    }

    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        small_ratio_view,
        (120.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert_size(rect(&rt, "thumb"), 6.0, 30.0);
}

#[test]
fn standalone_scrollbar_drag_preserves_off_center_grab_offset() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::light()),
        scrollbar_view,
        (120.0, 220.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    let track = rect(&rt, "track");
    let x = track[0] + track[2] * 0.5;
    let grab_y = track[1] + 24.0 + 8.0;

    rt.pointer_down(x, grab_y);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.scroll_value - 0.25).abs() < 0.01,
        "grab teleported thumb to {}",
        rt.state.scroll_value
    );
    rt.pointer_move(x, grab_y + 12.0);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.scroll_value - 0.375).abs() < 0.02,
        "off-center drag value {}",
        rt.state.scroll_value
    );
    rt.pointer_up(x, grab_y + 12.0);
    rt.frame(1.0 / 60.0);

    let outside_y = track[1] + 100.0;
    rt.pointer_down(x, outside_y);
    rt.frame(1.0 / 60.0);
    rt.pointer_up(x, outside_y);
    rt.frame(1.0 / 60.0);
    assert!(
        (rt.state.scroll_value - 0.875).abs() < 0.03,
        "outside-thumb seek value {}",
        rt.state.scroll_value
    );
}

fn panels_view(_s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    col()
        .w_full()
        .h_full()
        .gap(8.0)
        .padding(8.0)
        .child(
            Border::new()
                .key("test-border")
                .padding(10.0)
                .child(tile("border-child", 40.0, 20.0))
                .build(&WinUiTheme::dark()),
        )
        .child(
            Card::new()
                .key("test-card")
                .child(tile("card-child", 40.0, 20.0))
                .build(&WinUiTheme::dark()),
        )
        .child(
            UniformGrid::new(2)
                .key("uniform")
                .gap(4.0)
                .child(tile("u1", 10.0, 10.0))
                .child(tile("u2", 10.0, 10.0))
                .build(),
        )
        .child(
            VariableSizedWrapGrid::new(80.0)
                .key("wrap")
                .gap(4.0)
                .child(tile("w1", 10.0, 10.0))
                .child(tile("w2", 10.0, 10.0))
                .build(),
        )
        .child(
            RelativePanel::new()
                .key("relative")
                .child(RelativePanelSlot::Fill, tile("fill-child", 5.0, 5.0))
                .build()
                .w(100.0)
                .h(40.0),
        )
        .child(
            Viewbox::new(2.0)
                .key("viewbox")
                .width(80.0)
                .child(tile("viewbox-child", 5.0, 5.0))
                .build(),
        )
}

#[test]
fn layout_panel_wrappers_produce_expected_geometry() {
    let mut rt = Runtime::new(
        LayoutState::new(WinUiTheme::dark()),
        panels_view,
        (360.0, 520.0),
        Env::new(true, 1.0),
    );
    rt.frame(0.0);
    assert!((rect(&rt, "test-border")[3] - 40.0).abs() < 0.01);
    assert!((rect(&rt, "test-card")[3] - 52.0).abs() < 0.01);
    assert!((rect(&rt, "border-child")[0] - 18.0).abs() < 0.01);
    assert_size(rect(&rt, "border-child"), 40.0, 20.0);
    assert!(rect(&rt, "u2")[0] > rect(&rt, "u1")[0]);
    assert!(rect(&rt, "w2")[0] > rect(&rt, "w1")[0]);
    assert_size(rect(&rt, "fill-child"), 100.0, 40.0);
    assert_size(rect(&rt, "viewbox"), 80.0, 40.0);
}

#[test]
fn border_edge_insets_map_to_rune_top_right_bottom_left_order() {
    use super::panels::rune_border_widths;

    assert_eq!(
        rune_border_widths(EdgeInsets::new(1.0, 2.0, 3.0, 4.0)),
        [2.0, 3.0, 4.0, 1.0]
    );
}

fn theme_matrix_view(s: &LayoutState, _: &mut Cx<LayoutState>) -> El {
    let theme = s.theme;
    col()
        .w_full()
        .h_full()
        .gap(6.0)
        .padding(6.0)
        .child(
            Expander::<LayoutState>::new("matrix-expander", "Expander")
                .expanded(true)
                .content(el().h(24.0))
                .build(&theme),
        )
        .child(SettingsCard::<LayoutState>::new("matrix-card", "Card").build(&theme))
        .child(
            SettingsExpander::<LayoutState>::new("matrix-settings-expander", "Settings")
                .expanded(true)
                .item(el().h(24.0))
                .build(&theme),
        )
        .child(
            ScrollBar::<LayoutState>::new(winui_controls_core::Orientation::Horizontal)
                .key("matrix-scrollbar")
                .length(100.0)
                .build(&theme),
        )
}

#[test]
fn controls_construct_across_light_dark_dynamic_accent_and_high_contrast() {
    let themes = [
        WinUiTheme::light(),
        WinUiTheme::dark(),
        WinUiTheme::dark().with_accent(AccentPalette::from_base(winui_tokens::rgb8(
            0xB0, 0x30, 0x60,
        ))),
        WinUiTheme::high_contrast(HighContrastScheme::Aquatic),
        WinUiTheme::high_contrast(HighContrastScheme::Desert),
        WinUiTheme::high_contrast(HighContrastScheme::Dusk),
        WinUiTheme::high_contrast(HighContrastScheme::NightSky),
    ];
    for theme in themes {
        let mut rt = Runtime::new(
            LayoutState::new(theme),
            theme_matrix_view,
            (420.0, 420.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        assert!(rt.presented("matrix-expander").is_some());
        assert!(rt.presented("matrix-card").is_some());
        assert!(rt.presented("matrix-settings-expander").is_some());
        assert!(rt.presented("matrix-scrollbar").is_some());
    }
}

#[test]
fn pure_public_helpers_and_panel_builders_are_constructible() {
    assert_eq!(
        split_view_pane_width(SplitViewDisplayMode::CompactInline, false, 320.0, 48.0),
        48.0
    );
    assert_eq!(
        split_view_pane_width(SplitViewDisplayMode::Overlay, true, 320.0, 48.0),
        0.0
    );
    assert!(ScrollMode::Both.vertical());
    assert!(ScrollMode::Both.horizontal());
    assert_eq!(
        Expander::<LayoutState>::chevron_icon(ExpandDirection::Down, false),
        FluentIcon::ChevronDown
    );
    assert_eq!(
        Expander::<LayoutState>::chevron_icon(ExpandDirection::Up, false),
        FluentIcon::ChevronDown
    );
    assert_eq!(
        Expander::<LayoutState>::chevron_icon(ExpandDirection::Down, true),
        FluentIcon::ChevronUp
    );
    let _stack = StackPanel::horizontal()
        .spacing(8.0)
        .padding(4.0)
        .child(tile("s1", 10.0, 10.0))
        .child(tile("s2", 10.0, 10.0))
        .build();
    let _relative = RelativePanel::new()
        .child(RelativePanelSlot::TopRight, tile("r1", 10.0, 10.0))
        .child(RelativePanelSlot::BottomCenter, tile("r2", 10.0, 10.0))
        .build();
}
