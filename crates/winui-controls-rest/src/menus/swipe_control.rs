//! WinUI 3 SwipeControl.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, Drag, El, Live, Phase, Spring, Tx, col, row};
use winui_tokens::{WinUiTheme, accessible_black_or_white};

use winui_controls_core::{IconSource, apply_focus_visual};

use super::MenuAction;

/// Side from which swipe actions are revealed.
///
/// Swiping right moves the content right and reveals `Left` actions; swiping left moves it left
/// and reveals `Right` actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SwipeSide {
    Left,
    Right,
}

/// One action in a [`SwipeControl`] reveal strip.
///
/// `background` is intentionally caller-controlled so applications can use WinUI accent,
/// success, caution, or critical fills. The foreground defaults to whichever of black or white
/// has stronger contrast against that fill.
pub struct SwipeItem<S: 'static> {
    key: String,
    icon: Option<IconSource>,
    label: String,
    background: Color,
    foreground: Option<Color>,
    on_invoked: MenuAction<S>,
}

impl<S: 'static> SwipeItem<S> {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        background: Color,
        on_invoked: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self {
            key: key.into(),
            icon: None,
            label: label.into(),
            background,
            foreground: None,
            on_invoked: Rc::new(on_invoked),
        }
    }

    pub fn icon(mut self, icon: IconSource) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn foreground(mut self, foreground: Color) -> Self {
        self.foreground = Some(foreground);
        self
    }
}

fn strip_width(count: usize, item_width: f32) -> f32 {
    count as f32 * item_width
}

fn reveal_threshold(width: f32) -> f32 {
    (width * 0.18).clamp(32.0, 72.0)
}

fn requested_reveal(
    dx: f32,
    width: f32,
    current: Option<SwipeSide>,
    has_left: bool,
    has_right: bool,
) -> Option<Option<SwipeSide>> {
    if dx.abs() < reveal_threshold(width) {
        return None;
    }
    let side = if dx > 0.0 {
        SwipeSide::Left
    } else {
        SwipeSide::Right
    };
    if current == Some(side) {
        return None;
    }
    if current.is_some() {
        return Some(None);
    }
    let available = match side {
        SwipeSide::Left => has_left,
        SwipeSide::Right => has_right,
    };
    available.then_some(Some(side))
}

/// Live position shared by the commit-time content host and pointer-drag handler for one
/// SwipeControl. It is keyed by the control's resolved tree path because control builders are
/// recreated every frame while a drag must update the compositor without rebuilding the view.
struct SwipeControlLive {
    offset: Live<[f32; 2]>,
    resting: Cell<f32>,
    dragging: Cell<bool>,
    initialized: Cell<bool>,
}

impl SwipeControlLive {
    fn new() -> Self {
        Self {
            offset: Live::new([0.0, 0.0]),
            resting: Cell::new(0.0),
            dragging: Cell::new(false),
            initialized: Cell::new(false),
        }
    }

    fn sync_resting(&self, resting: f32) {
        self.resting.set(resting);
        if self.dragging.get() {
            return;
        }
        if self.initialized.replace(true) {
            self.offset.set([resting, 0.0]);
        } else {
            self.offset.snap([resting, 0.0]);
        }
    }
}

thread_local! {
    static SWIPE_CONTROL_LIVE: RefCell<HashMap<(u64, String), Rc<SwipeControlLive>>> =
        RefCell::new(HashMap::new());
}

fn kept_swipe_control_live(path: &str) -> Rc<SwipeControlLive> {
    let id = (rune::current_runtime_id(), path.to_owned());
    SWIPE_CONTROL_LIVE.with(|controls| {
        let mut controls = controls.borrow_mut();
        if controls.len() >= 512 && !controls.contains_key(&id) {
            controls.retain(|_, control| Rc::strong_count(control) > 1);
            if controls.len() >= 512 {
                controls.clear();
            }
        }
        controls
            .entry(id)
            .or_insert_with(|| Rc::new(SwipeControlLive::new()))
            .clone()
    })
}

fn drag_bounds(
    current: Option<SwipeSide>,
    has_left: bool,
    has_right: bool,
    left_width: f32,
    right_width: f32,
) -> (f32, f32) {
    match current {
        Some(SwipeSide::Left) if has_left => (0.0, left_width),
        Some(SwipeSide::Right) if has_right => (-right_width, 0.0),
        _ => (
            if has_right { -right_width } else { 0.0 },
            if has_left { left_width } else { 0.0 },
        ),
    }
}

pub(super) fn swipe_item_element<S: 'static>(
    item: SwipeItem<S>,
    control_key: &str,
    side: SwipeSide,
    index: usize,
    width: f32,
    theme: &WinUiTheme,
    close_action: Option<MenuAction<S>>,
    close_on_invoke: bool,
    active: bool,
) -> El {
    let foreground = item
        .foreground
        .unwrap_or_else(|| accessible_black_or_white(item.background));
    let typeface = theme.typeface();
    let side_name = match side {
        SwipeSide::Left => "left",
        SwipeSide::Right => "right",
    };
    let key = format!("{control_key}-{side_name}-item-{}", item.key);

    let mut button = col()
        .key(key)
        .role("button")
        .label(item.label.clone())
        .focusable(active)
        .press_on_return()
        .cursor(Cursor::Pointer)
        .w(width)
        .h_full()
        .center()
        .gap(2.0)
        .fill(item.background)
        .hover(Color::WHITE.alpha(0.08))
        .press(Color::BLACK.alpha(0.10));
    if active {
        button = button.hit();
    }
    if theme.mode.is_high_contrast() {
        button = button.border(1.0, theme.colors.control_stroke_default);
    }
    button = apply_focus_visual(button, theme, 0.0);
    if !active {
        button = button.a11y_hidden();
    }

    if index == 0 {
        button = button.description(match side {
            SwipeSide::Left => "Left swipe action",
            SwipeSide::Right => "Right swipe action",
        });
    }
    if let Some(icon) = item.icon {
        button.push_child(icon.el(16.0, foreground).a11y_hidden());
    }
    button.push_child(
        winui_controls_core::winui_text(item.label, typeface.caption, foreground).a11y_hidden(),
    );

    if active {
        let invoke = item.on_invoked;
        button = button.on_press(move |s: &mut S| {
            invoke(s);
            if close_on_invoke {
                if let Some(close) = &close_action {
                    close(s);
                }
            }
        });
    }
    button
}

fn action_strip<S: 'static>(
    control_key: &str,
    side: SwipeSide,
    items: Vec<SwipeItem<S>>,
    item_width: f32,
    theme: &WinUiTheme,
    close_action: Option<MenuAction<S>>,
    close_on_invoke: bool,
    active: bool,
) -> El {
    let side_name = match side {
        SwipeSide::Left => "left",
        SwipeSide::Right => "right",
    };
    let count = items.len();
    let mut strip = row()
        .key(format!("{control_key}-{side_name}-actions"))
        .w(strip_width(count, item_width))
        .h_full();
    for (index, item) in items.into_iter().enumerate() {
        strip.push_child(swipe_item_element(
            item,
            control_key,
            side,
            index,
            item_width,
            theme,
            close_action.clone(),
            close_on_invoke,
            active,
        ));
    }
    match side {
        SwipeSide::Left => strip.pin(Some(0.0), Some(0.0), None, Some(0.0)),
        SwipeSide::Right => strip.pin(None, Some(0.0), Some(0.0), Some(0.0)),
    }
}

/// WinUI 3 `SwipeControl` wrapper.
///
/// The control is state-driven: pass the current `.revealed_side(...)` each frame and update it
/// from `.on_reveal(...)`. This makes deterministic gallery previews trivial while still
/// supporting pointer swipes. Left and right action strips live underneath the content; the
/// content tracks the pointer live during a horizontal drag and settles with WinUI-style spring
/// motion when the swipe commits or is cancelled.
pub struct SwipeControl<S: 'static> {
    theme: WinUiTheme,
    key: String,
    content: El,
    left_items: Vec<SwipeItem<S>>,
    right_items: Vec<SwipeItem<S>>,
    revealed_side: Option<SwipeSide>,
    width: Option<f32>,
    height: Option<f32>,
    item_width: f32,
    disabled: bool,
    close_on_invoke: bool,
    on_reveal: Option<Rc<dyn Fn(&mut S, Option<SwipeSide>) + 'static>>,
}

impl<S: 'static> SwipeControl<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-swipe-control".into(),
            content: rune::el(),
            left_items: Vec::new(),
            right_items: Vec::new(),
            revealed_side: None,
            width: None,
            height: None,
            item_width: 76.0,
            disabled: false,
            close_on_invoke: true,
            on_reveal: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = content;
        self
    }

    pub fn left_items(mut self, items: Vec<SwipeItem<S>>) -> Self {
        self.left_items = items;
        self
    }

    pub fn left_item(mut self, item: SwipeItem<S>) -> Self {
        self.left_items.push(item);
        self
    }

    pub fn right_items(mut self, items: Vec<SwipeItem<S>>) -> Self {
        self.right_items = items;
        self
    }

    pub fn right_item(mut self, item: SwipeItem<S>) -> Self {
        self.right_items.push(item);
        self
    }

    pub fn revealed_side(mut self, side: Option<SwipeSide>) -> Self {
        self.revealed_side = side;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Width of each swipe action. The default 76 px strip item is comfortable for touch and
    /// close to Windows' standard commanding hit target geometry.
    pub fn item_width(mut self, width: f32) -> Self {
        self.item_width = width.max(48.0);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Controls whether invoking an action also requests `revealed_side = None`.
    pub fn close_on_invoke(mut self, close: bool) -> Self {
        self.close_on_invoke = close;
        self
    }

    /// Called when a pointer swipe requests a reveal or close. Applications should store the
    /// supplied side and pass it back through `.revealed_side(...)` on the next frame.
    pub fn on_reveal(mut self, callback: impl Fn(&mut S, Option<SwipeSide>) + 'static) -> Self {
        self.on_reveal = Some(Rc::new(callback));
        self
    }

    pub fn build(self) -> El {
        let Self {
            theme,
            key,
            content,
            left_items,
            right_items,
            revealed_side,
            width,
            height,
            item_width,
            disabled,
            close_on_invoke,
            on_reveal,
        } = self;

        let has_left = !left_items.is_empty();
        let has_right = !right_items.is_empty();
        let left_width = strip_width(left_items.len(), item_width);
        let right_width = strip_width(right_items.len(), item_width);
        let offset = match revealed_side {
            Some(SwipeSide::Left) if has_left => left_width,
            Some(SwipeSide::Right) if has_right => -right_width,
            _ => 0.0,
        };

        let close_action = on_reveal
            .clone()
            .map(|callback| Rc::new(move |s: &mut S| callback(s, None)) as MenuAction<S>);

        let mut root = rune::el().key(key.clone()).role("group").clip_rounded(0.0);
        root = if let Some(width) = width {
            root.w(width)
        } else {
            root.w_full()
        };
        if let Some(height) = height {
            root = root.h(height);
        }
        if disabled {
            root = root.disabled(true);
        }

        if has_left {
            root.push_child(action_strip(
                &key,
                SwipeSide::Left,
                left_items,
                item_width,
                &theme,
                close_action.clone(),
                close_on_invoke,
                revealed_side == Some(SwipeSide::Left),
            ));
        }
        if has_right {
            root.push_child(action_strip(
                &key,
                SwipeSide::Right,
                right_items,
                item_width,
                &theme,
                close_action,
                close_on_invoke,
                revealed_side == Some(SwipeSide::Right),
            ));
        }

        let live_slot: Rc<RefCell<Option<Rc<SwipeControlLive>>>> = Rc::new(RefCell::new(None));
        let live_slot_for_path = live_slot.clone();
        let content_key = format!("{key}-content");
        root = root.bind_path(move |path, patch| {
            let live = kept_swipe_control_live(path);
            live.sync_resting(offset);
            *live_slot_for_path.borrow_mut() = Some(live.clone());
            patch.child(
                rune::el()
                    .key(content_key.clone())
                    .hit()
                    .w_full()
                    .h_full()
                    .live_offset(live.offset.smooth(Spring::SNAPPY))
                    .child(content.clone()),
            );
        });

        if !disabled {
            if let Some(callback) = on_reveal {
                root = root.on_drag(move |s: &mut S, d: &mut Drag, tx: &mut Tx| {
                    let Some(live) = live_slot.borrow().clone() else {
                        return;
                    };
                    match d.phase {
                        Phase::Down => {
                            live.dragging.set(true);
                            d.data = live.offset.get()[0];
                            tx.live_only();
                        }
                        Phase::Move => {
                            let (min, max) = drag_bounds(
                                revealed_side,
                                has_left,
                                has_right,
                                left_width,
                                right_width,
                            );
                            live.offset.snap([(d.data + d.dx).clamp(min, max), 0.0]);
                            tx.live_only();
                        }
                        Phase::Up => {
                            live.dragging.set(false);
                            let resting = live.resting.get();
                            if d.cancelled() {
                                live.offset.set([resting, 0.0]);
                                tx.live_only();
                                return;
                            }
                            let request =
                                requested_reveal(d.dx, d.w, revealed_side, has_left, has_right);
                            if let Some(request) = request {
                                callback(s, request);
                            } else {
                                live.offset.set([resting, 0.0]);
                                tx.live_only();
                            }
                        }
                    }
                });
            }
        }

        root
    }

    pub fn el(self) -> El {
        self.build()
    }
}
