//! WinUI 3 scrolling primitives: a reliable `ScrollViewer` wrapper and the thin-to-expanded
//! Windows 11 scrollbar visual.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Cursor, Drag, El, Live, Phase, ScrollPos, ScrollSpec, Tx, col, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMotion, WinUiRadii, WinUiTheme};

use winui_controls_core::Orientation;

const OVERLAY_SCROLLBAR_HIT: f32 = 12.0;
const OVERLAY_SCROLLBAR_THIN: f32 = 2.0;
const OVERLAY_SCROLLBAR_WIDE: f32 = 6.0;
const OVERLAY_SCROLLBAR_EDGE_INSET: f32 = 2.0;
const SCROLLBAR_STRIP: f32 = 16.0;
const SCROLLBAR_THIN: f32 = 6.0;
const SCROLLBAR_WIDE: f32 = 8.0;
const SCROLLBAR_EDGE_INSET: f32 = 2.0;
const SCROLLBAR_MIN_THUMB: f32 = 30.0;
const SCROLLBAR_ARROW: f32 = 16.0;
const SCROLLBAR_ARROW_GLYPH: f32 = 8.0;

/// Scroll axes enabled on a [`ScrollViewer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ScrollMode {
    /// Vertical scrolling; horizontal content is clipped.
    #[default]
    Vertical,
    /// Horizontal scrolling; vertical content is clipped.
    Horizontal,
    /// Independent horizontal and vertical scrolling.
    Both,
}

impl ScrollMode {
    pub const fn vertical(self) -> bool {
        matches!(self, Self::Vertical | Self::Both)
    }

    pub const fn horizontal(self) -> bool {
        matches!(self, Self::Horizontal | Self::Both)
    }
}

/// Live state kept across rebuilds for one overlay scrollbar. Keyed by resolved area path, not
/// merely by control key, so repeated controls in one window cannot share thumb positions.
struct WinUiScrollBarLive {
    horizontal: bool,
    pos: Cell<ScrollPos>,
    hover: Cell<bool>,
    pressed: Cell<bool>,
    initialized: Cell<bool>,
    track: Live<[f32; 4]>,
    thumb: Live<[f32; 4]>,
}

impl WinUiScrollBarLive {
    fn new(horizontal: bool) -> Self {
        Self {
            horizontal,
            pos: Cell::new(ScrollPos::default()),
            hover: Cell::new(false),
            pressed: Cell::new(false),
            initialized: Cell::new(false),
            track: Live::new([0.0; 4]),
            thumb: Live::new([0.0; 4]),
        }
    }

    fn axis(self: &Rc<Self>) -> usize {
        // Rune scroll vectors are `[x, y]`.
        if self.horizontal { 0 } else { 1 }
    }

    fn thumb_metrics(self: &Rc<Self>) -> Option<(f32, f32, f32)> {
        let at = self.pos.get();
        let axis = self.axis();
        let viewport = at.viewport[axis];
        let max = at.max[axis];
        if max <= 0.5 || viewport <= 1.0 {
            return None;
        }
        let len = (viewport * viewport / (viewport + max))
            .max(SCROLLBAR_MIN_THUMB)
            .min(viewport);
        let travel = (viewport - len).max(0.0);
        let start = if max > 0.0 && travel > 0.0 {
            travel * (at.offset[axis] / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Some((start, len, viewport))
    }

    fn visual_width(self: &Rc<Self>) -> f32 {
        if self.hover.get() || self.pressed.get() {
            OVERLAY_SCROLLBAR_WIDE
        } else {
            OVERLAY_SCROLLBAR_THIN
        }
    }

    fn thumb_rect(self: &Rc<Self>) -> [f32; 4] {
        let Some((start, len, _)) = self.thumb_metrics() else {
            return [0.0; 4];
        };
        let w = self.visual_width();
        let cross = OVERLAY_SCROLLBAR_HIT - OVERLAY_SCROLLBAR_EDGE_INSET - w;
        if self.horizontal {
            [start, cross, len, w]
        } else {
            [cross, start, w, len]
        }
    }

    fn track_rect(self: &Rc<Self>) -> [f32; 4] {
        let at = self.pos.get();
        let axis = self.axis();
        if self.thumb_metrics().is_none() {
            return [0.0; 4];
        }
        if self.horizontal {
            [
                0.0,
                at.viewport[1] - OVERLAY_SCROLLBAR_HIT,
                at.viewport[0],
                OVERLAY_SCROLLBAR_HIT,
            ]
        } else {
            [
                at.viewport[0] - OVERLAY_SCROLLBAR_HIT,
                0.0,
                OVERLAY_SCROLLBAR_HIT,
                at.viewport[axis],
            ]
        }
    }

    fn follow(self: &Rc<Self>, at: ScrollPos) {
        self.pos.set(at);
        let track = self.track_rect();
        let thumb = self.thumb_rect();
        if self.initialized.replace(true) {
            self.track.set(track);
            self.thumb.set(thumb);
        } else {
            // The first layout pass establishes geometry; don't grow the pill in from a zero
            // rect as though the user had resized the viewport.
            self.track.snap(track);
            self.thumb.snap(thumb);
        }
    }

    fn refresh(self: &Rc<Self>) {
        self.thumb.set(self.thumb_rect());
    }

    fn scroll_drag(self: &Rc<Self>, target: &str, d: &mut Drag, tx: &mut Tx) {
        tx.live_only();
        let at = self.pos.get();
        let axis = self.axis();
        let max = at.max[axis];
        if max <= 0.0 {
            return;
        }
        // The hit strip's layout box is intentionally zero-sized; its interactive rect is a
        // live visual rect. Use the viewport length rather than `Drag::w/h` for thumb travel.
        let track_len = at.viewport[axis];
        let viewport = at.viewport[axis];
        let len = (viewport * viewport / (viewport + max))
            .max(SCROLLBAR_MIN_THUMB)
            .min(track_len.max(1.0));
        let travel = (track_len - len).max(0.0);
        if travel <= 0.0 {
            return;
        }
        let pointer = if self.horizontal { d.x } else { d.y };
        if d.phase == Phase::Down {
            let thumb_len = len;
            let current_start = travel * (at.offset[axis] / max).clamp(0.0, 1.0);
            d.data = if (current_start..=current_start + thumb_len).contains(&pointer) {
                pointer - current_start
            } else {
                thumb_len / 2.0
            };
        }
        if d.cancelled() {
            self.pressed.set(false);
            self.refresh();
            return;
        }
        let start = (pointer - d.data).clamp(0.0, travel);
        let offset = start / travel * max;
        self.pressed.set(d.phase != Phase::Up);
        self.refresh();
        if self.horizontal {
            tx.scroll_bar_to(target.to_owned(), offset, at.offset[1]);
        } else {
            tx.scroll_bar_to(target.to_owned(), at.offset[0], offset);
        }
    }
}

thread_local! {
    static SCROLL_BAR_LIVE: RefCell<HashMap<(u64, String), Rc<WinUiScrollBarLive>>> =
        RefCell::new(HashMap::new());
}

fn kept_scroll_bar(path: &str, horizontal: bool) -> Rc<WinUiScrollBarLive> {
    let id = (rune::current_runtime_id(), path.to_owned());
    SCROLL_BAR_LIVE.with(|bars| {
        let mut bars = bars.borrow_mut();
        if bars.len() >= 512 && !bars.contains_key(&id) {
            bars.retain(|_, bar| Rc::strong_count(bar) > 1);
            if bars.len() >= 512 {
                bars.clear();
            }
        }
        bars.entry(id)
            .or_insert_with(|| Rc::new(WinUiScrollBarLive::new(horizontal)))
            .clone()
    })
}

fn overlay_bar(
    bar: Rc<WinUiScrollBarLive>,
    target: String,
    key: &'static str,
    thumb_color: rune::Color,
) -> El {
    let thumb = el()
        .key("thumb")
        .absolute(0.0, 0.0)
        .live_rect(bar.thumb.smooth(WinUiMotion::fast_invoke()))
        .radius(WinUiRadii::default().scroll_bar)
        .fill(thumb_color)
        .a11y_hidden();
    let hover_bar = bar.clone();
    let drag_bar = bar.clone();
    let drag_target = target.clone();
    el().key(key)
        .absolute(0.0, 0.0)
        .live_rect(&bar.track)
        .hit()
        .cursor(Cursor::Pointer)
        .wheel_scrolls(target)
        .on_hover_change_any(move |inside, tx| {
            tx.live_only();
            hover_bar.hover.set(inside);
            hover_bar.refresh();
        })
        .on_drag_any(move |d, tx| drag_bar.scroll_drag(&drag_target, d, tx))
        .a11y_hidden()
        .child(thumb)
}

fn attach_scrollbars(viewport: El, mode: ScrollMode, theme: &WinUiTheme) -> El {
    let (_area, key, outer, viewport) = viewport.wrap_scroll_area((file!(), line!(), column!()));
    let vertical = mode.vertical();
    let horizontal = mode.horizontal();
    let viewport_key = key.clone();
    let viewport = viewport.bind_path(move |viewport_path, patch| {
        let area_path = viewport_path
            .rsplit_once('/')
            .map_or("", |(parent, _)| parent);
        let v = vertical.then(|| kept_scroll_bar(&format!("{area_path}#winui-v"), false));
        let h = horizontal.then(|| kept_scroll_bar(&format!("{area_path}#winui-h"), true));
        patch.on_scroll_offset(move |at| {
            if let Some(v) = &v {
                v.follow(at);
            }
            if let Some(h) = &h {
                h.follow(at);
            }
        });
    });

    let thumb_color = theme.colors.control_strong_fill_default;
    outer
        .bind_path(move |area_path, patch| {
            let target = rune::child_path(area_path, &viewport_key);
            if vertical {
                let bar = kept_scroll_bar(&format!("{area_path}#winui-v"), false);
                patch.child(overlay_bar(
                    bar,
                    target.clone(),
                    "winui-scroll-bar-v",
                    thumb_color,
                ));
            }
            if horizontal {
                let bar = kept_scroll_bar(&format!("{area_path}#winui-h"), true);
                patch.child(overlay_bar(bar, target, "winui-scroll-bar-h", thumb_color));
            }
        })
        .child(viewport)
}

/// Ergonomic WinUI 3 scrollable viewport.
///
/// It applies the flexbox constraints Rune needs for reliable bounded scrolling (`.min_h(0)` for
/// vertical scrolling, `.min_w(0)` for horizontal scrolling, both for two-axis scrolling) and
/// grows into its parent. `styled_scrollbars(true)` overlays interactive WinUI thin-to-expanded
/// scroll indicators; scrolling itself remains Rune's compositor-native wheel/touch scrolling.
pub struct ScrollViewer {
    key: Option<String>,
    mode: ScrollMode,
    content: Option<El>,
    styled_scrollbars: bool,
    stick_bottom: bool,
}

impl ScrollViewer {
    pub fn new() -> Self {
        Self {
            key: None,
            mode: ScrollMode::Vertical,
            content: None,
            styled_scrollbars: false,
            stick_bottom: false,
        }
    }

    pub fn vertical() -> Self {
        Self::new()
    }

    pub fn horizontal() -> Self {
        Self::new().mode(ScrollMode::Horizontal)
    }

    pub fn both() -> Self {
        Self::new().mode(ScrollMode::Both)
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn mode(mut self, mode: ScrollMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    /// Enables the WinUI thin-to-expanded overlay scrollbars.
    pub fn styled_scrollbars(mut self, styled: bool) -> Self {
        self.styled_scrollbars = styled;
        self
    }

    pub fn stick_bottom(mut self, stick_bottom: bool) -> Self {
        self.stick_bottom = stick_bottom;
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let mut viewport = col()
            .w_full()
            .h_full()
            .grow(1.0)
            .child(self.content.unwrap_or_else(el));
        if let Some(key) = self.key {
            viewport = viewport.key(key);
        }
        if self.mode.vertical() {
            viewport = viewport.min_h(0.0);
        }
        if self.mode.horizontal() {
            viewport = viewport.min_w(0.0);
        }
        viewport = match self.mode {
            ScrollMode::Vertical => viewport.scroll(ScrollSpec {
                stick_bottom: self.stick_bottom,
            }),
            ScrollMode::Horizontal => viewport.scroll_x(),
            ScrollMode::Both => viewport.scroll_xy(),
        };
        if self.styled_scrollbars {
            attach_scrollbars(viewport, self.mode, theme)
        } else {
            viewport
        }
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}

impl Default for ScrollViewer {
    fn default() -> Self {
        Self::new()
    }
}

fn normalized_thumb(value: f32, viewport_ratio: f32, track_len: f32) -> (f32, f32) {
    let ratio = viewport_ratio.clamp(0.05, 1.0);
    let len = (track_len * ratio).max(SCROLLBAR_MIN_THUMB).min(track_len);
    let travel = (track_len - len).max(0.0);
    (travel * value.clamp(0.0, 1.0), len)
}

fn standalone_thumb_rect(
    orientation: Orientation,
    value: f32,
    viewport_ratio: f32,
    track_len: f32,
    wide: bool,
) -> [f32; 4] {
    let (start, len) = normalized_thumb(value, viewport_ratio, track_len);
    let w = if wide { SCROLLBAR_WIDE } else { SCROLLBAR_THIN };
    let cross = SCROLLBAR_STRIP - SCROLLBAR_EDGE_INSET - w;
    match orientation {
        Orientation::Vertical => [cross, start, w, len],
        Orientation::Horizontal => [start, cross, len, w],
    }
}

/// A standalone visual WinUI 3 scrollbar control.
///
/// `value` is normalized to `0.0..=1.0`; `viewport_ratio` is the visible fraction of content.
/// In rest the thumb is a 6 px pill, widening live to 8 px under the pointer in the 16 px
/// mouse-mode strip. `expanded(true)` adds the Windows-style 16 px arrow buttons at both ends.
pub struct ScrollBar<S: 'static> {
    key: Option<String>,
    orientation: Orientation,
    value: f32,
    viewport_ratio: f32,
    length: f32,
    expanded: bool,
    line_step: f32,
    on_change: Option<Rc<dyn Fn(&mut S, f32) + 'static>>,
}

impl<S: 'static> ScrollBar<S> {
    pub fn new(orientation: Orientation) -> Self {
        Self {
            key: None,
            orientation,
            value: 0.0,
            viewport_ratio: 0.25,
            length: 120.0,
            expanded: false,
            line_step: 0.1,
            on_change: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0.0, 1.0);
        self
    }

    pub fn viewport_ratio(mut self, viewport_ratio: f32) -> Self {
        self.viewport_ratio = viewport_ratio.clamp(0.0, 1.0);
        self
    }

    /// Layout length along the scrolling axis used by the standalone visual control.
    pub fn length(mut self, length: f32) -> Self {
        self.length = length.max(48.0);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    /// Normalized step used by the expanded arrow buttons.
    pub fn line_step(mut self, line_step: f32) -> Self {
        self.line_step = line_step.clamp(0.01, 1.0);
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    fn arrow(
        icon: FluentIcon,
        color: rune::Color,
        key: &'static str,
        on_change: Option<Rc<dyn Fn(&mut S, f32) + 'static>>,
        next: f32,
    ) -> El {
        let mut button = el()
            .key(key)
            .size(SCROLLBAR_ARROW, SCROLLBAR_ARROW)
            .center()
            .radius(2.0)
            .a11y_hidden()
            .child(icon.el(SCROLLBAR_ARROW_GLYPH, color));
        if let Some(on_change) = on_change {
            button = button
                .hit()
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut S| {
                    on_change(s, next.clamp(0.0, 1.0));
                });
        }
        button
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let orientation = self.orientation;
        let vertical = orientation == Orientation::Vertical;
        let arrow_extent = if self.expanded {
            2.0 * SCROLLBAR_ARROW
        } else {
            0.0
        };
        let track_len = (self.length - arrow_extent).max(24.0);
        let hover_rect = Live::new(standalone_thumb_rect(
            orientation,
            self.value,
            self.viewport_ratio,
            track_len,
            false,
        ));
        let rest_rect = standalone_thumb_rect(
            orientation,
            self.value,
            self.viewport_ratio,
            track_len,
            false,
        );
        let wide_rect = standalone_thumb_rect(
            orientation,
            self.value,
            self.viewport_ratio,
            track_len,
            true,
        );
        let hover_live = hover_rect.clone();
        let thumb = el()
            .key("thumb")
            .absolute(0.0, 0.0)
            .live_rect(hover_rect.smooth(WinUiMotion::fast_invoke()))
            .radius(WinUiRadii::default().scroll_bar)
            .fill(theme.colors.control_strong_fill_default)
            .a11y_hidden();

        let change = self.on_change.clone();
        let value = self.value;
        let viewport_ratio = self.viewport_ratio;
        let mut track = el()
            .key("track")
            .hit()
            .cursor(Cursor::Pointer)
            .on_hover_change_any(move |inside, tx| {
                tx.live_only();
                hover_live.set(if inside { wide_rect } else { rest_rect });
            })
            .child(thumb);
        if let Some(on_change) = change {
            track = track.on_drag(move |s: &mut S, d: &mut Drag, _tx: &mut Tx| {
                if d.cancelled() {
                    return;
                }
                let track_len = if vertical { d.h } else { d.w }.max(1.0);
                let (thumb_start, thumb_len) = normalized_thumb(value, viewport_ratio, track_len);
                let travel = (track_len - thumb_len).max(0.0);
                if travel <= 0.0 {
                    return;
                }
                let pointer = if vertical { d.y } else { d.x };
                if d.phase == Phase::Down {
                    d.data = if (thumb_start..=thumb_start + thumb_len).contains(&pointer) {
                        pointer - thumb_start
                    } else {
                        thumb_len / 2.0
                    };
                }
                let start = (pointer - d.data).clamp(0.0, travel);
                on_change(s, (start / travel).clamp(0.0, 1.0));
            });
        }
        track = match orientation {
            Orientation::Vertical => track.w(SCROLLBAR_STRIP).h(track_len),
            Orientation::Horizontal => track.w(track_len).h(SCROLLBAR_STRIP),
        };

        let mut root = if vertical { col() } else { row() }.center();
        if let Some(key) = self.key {
            root = root.key(key);
        }
        root = root
            .role("scrollbar")
            .range_value(f64::from(self.value), 0.0, 1.0)
            .focusable(true);
        if self.expanded {
            let color = theme.colors.text_secondary;
            let (first_icon, last_icon) = if vertical {
                (FluentIcon::ScrollUp, FluentIcon::ScrollDown)
            } else {
                (FluentIcon::ChevronLeft, FluentIcon::ChevronRight)
            };
            root.push_child(Self::arrow(
                first_icon,
                color,
                "decrease",
                self.on_change.clone(),
                self.value - self.line_step,
            ));
            root.push_child(track);
            root.push_child(Self::arrow(
                last_icon,
                color,
                "increase",
                self.on_change,
                self.value + self.line_step,
            ));
        } else {
            root.push_child(track);
        }
        root
    }

    pub fn el(self, theme: &WinUiTheme) -> El {
        self.build(theme)
    }
}
