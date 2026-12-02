use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Cursor, El, LineCap, Live, Shape, canvas, col, row};
use winui_icons::{FluentIcon, LucideIcon};
use winui_tokens::WinUiTheme;

use winui_controls_core::ControlState;
use winui_controls_core::primitives::apply_focus_visual;

use winui_controls_core::shared::{caption_text, effective_state, is_disabled, key_suffix};

/// Live hover-preview state for one RatingControl, kept across view rebuilds by
/// tree path because `RatingControl::build` runs again on every value change.
///
/// WinUI's RatingControl replaces the committed value with a hover preview
/// while the pointer is over a star: hovering star `i` shows `i + 1` filled
/// stars regardless of `Value`. Each star's fill is therefore a live opacity
/// that both the commit (rebuild) and the hover handlers rewrite.
struct RatingLive {
    /// Per-star displayed-fill opacity, indexed like the star row.
    fill: RefCell<Vec<Live<f32>>>,
    /// Per-star outline opacity — the exact complement of `fill`, so a filled
    /// star never double-paints the hairline outline beneath it.
    outline: RefCell<Vec<Live<f32>>>,
    /// Star index under the pointer (0-based), `None` at rest.
    hovered: Cell<Option<usize>>,
    /// Committed full-star mask from the last build.
    committed: RefCell<Vec<bool>>,
}

impl RatingLive {
    fn publish(&self) {
        let hovered = self.hovered.get();
        let committed = self.committed.borrow();
        let fill = self.fill.borrow();
        let outline = self.outline.borrow();
        for (index, cell) in fill.iter().enumerate() {
            let shown = match hovered {
                Some(h) => index <= h,
                None => committed.get(index).copied().unwrap_or(false),
            };
            let shown = if shown { 1.0 } else { 0.0 };
            cell.set(shown);
            if let Some(outline) = outline.get(index) {
                outline.set(1.0 - shown);
            }
        }
    }
}

thread_local! {
    static RATING_LIVE: RefCell<HashMap<(u64, String), Rc<RatingLive>>> =
        RefCell::new(HashMap::new());
}

fn kept_rating_live(key: &str, max_rating: usize) -> Rc<RatingLive> {
    let id = (rune::current_runtime_id(), key.to_owned());
    RATING_LIVE.with(|controls| {
        let mut controls = controls.borrow_mut();
        if controls.len() >= 512 && !controls.contains_key(&id) {
            controls.retain(|_, control| Rc::strong_count(control) > 1);
            if controls.len() >= 512 {
                controls.clear();
            }
        }
        let live = controls
            .entry(id)
            .or_insert_with(|| {
                Rc::new(RatingLive {
                    fill: RefCell::new((0..max_rating).map(|_| Live::new(0.0)).collect()),
                    outline: RefCell::new((0..max_rating).map(|_| Live::new(1.0)).collect()),
                    hovered: Cell::new(None),
                    committed: RefCell::new(vec![false; max_rating]),
                })
            })
            .clone();
        live.fill
            .borrow_mut()
            .resize_with(max_rating, || Live::new(0.0));
        live.outline
            .borrow_mut()
            .resize_with(max_rating, || Live::new(1.0));
        live.committed.borrow_mut().resize(max_rating, false);
        live.clone()
    })
}

/// WinUI `RatingControl` with full/half stars, optional placeholder value, and caption.
pub struct RatingControl<S> {
    key: String,
    max_rating: usize,
    value: Option<f32>,
    placeholder_value: Option<f32>,
    caption: Option<String>,
    read_only: bool,
    disabled: bool,
    visual_state: ControlState,
    on_change: Option<Rc<dyn Fn(&mut S, Option<f32>) + 'static>>,
    clear_enabled: bool,
}

impl<S: 'static> RatingControl<S> {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            max_rating: 5,
            value: None,
            placeholder_value: None,
            caption: None,
            read_only: false,
            disabled: false,
            visual_state: ControlState::Rest,
            on_change: None,
            clear_enabled: false,
        }
    }

    pub fn max_rating(mut self, max: usize) -> Self {
        self.max_rating = max.clamp(1, 10);
        self
    }

    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value;
        self
    }

    pub fn placeholder_value(mut self, value: Option<f32>) -> Self {
        self.placeholder_value = value;
        self
    }

    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn state(mut self, state: ControlState) -> Self {
        self.visual_state = state;
        self
    }

    pub fn on_change(mut self, f: impl Fn(&mut S, Option<f32>) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    pub fn clear_enabled(mut self, enabled: bool) -> Self {
        self.clear_enabled = enabled;
        self
    }

    pub fn build(self, theme: &WinUiTheme) -> El {
        let state = effective_state(self.visual_state, self.disabled);
        let disabled = is_disabled(state);
        let interactive = !disabled && !self.read_only;
        let shown = self
            .value
            .or(self.placeholder_value)
            .unwrap_or(0.0)
            .clamp(0.0, self.max_rating as f32);
        let filled = if disabled {
            theme.colors.accent_fill_disabled
        } else {
            theme.colors.accent_fill_default
        };
        let empty = if disabled {
            theme.colors.text_disabled
        } else {
            theme.colors.text_secondary
        };
        let interactive = interactive && self.on_change.is_some();
        // WinUI's unfilled rating star is a hairline outline (~1 px at 150%),
        // much thinner than Lucide's nominal 2-unit stroke scaled to 20 dips.
        // Stroke the same contour at a reduced width to match native ink.
        let empty_star = |size: f32, color: Color| {
            canvas(Shape::new().view_box(24.0, 24.0).stroke_svg(
                LucideIcon::Star.path_data(),
                0.75,
                LineCap::Round,
                color,
            ))
            .size(size, size)
            .a11y_hidden()
        };
        let live = kept_rating_live(&self.key, self.max_rating);
        // Native RatingControl measures a 24-dip item pitch on screen (20-dip
        // star + 4-dip gap at 150% scale = 36 physical px). `rating_item_spacing`
        // is 8, which would overshoot; the painted pitch is what matters.
        let mut stars = row()
            .key(key_suffix(&self.key, "stars"))
            .gap(4.0)
            .center_y();
        for index in 0..self.max_rating {
            let star_value = index as f32 + 1.0;
            let full = shown >= star_value;
            let half = !full && shown >= star_value - 0.5;
            live.committed.borrow_mut()[index] = full || half;
            let fill_op = live.fill.borrow()[index].clone();
            let outline_op = live.outline.borrow()[index].clone();
            let glyph = if half {
                row()
                    .size(20.0, 20.0)
                    .center()
                    .child(empty_star(20.0, empty))
                    .child(
                        FluentIcon::StarHalf
                            .el(20.0, filled)
                            .absolute(0.0, 0.0)
                            .a11y_hidden(),
                    )
                    .a11y_hidden()
            } else {
                // Outline and fill are complementary live opacities so a filled
                // star never double-paints the hairline outline beneath it;
                // hover preview and commits swap without a rebuild.
                row()
                    .size(20.0, 20.0)
                    .center()
                    .child(empty_star(20.0, empty).live_opacity(&outline_op))
                    .child(
                        FluentIcon::StarFill
                            .el(20.0, filled)
                            .absolute(0.0, 0.0)
                            .live_opacity(&fill_op)
                            .a11y_hidden(),
                    )
                    .a11y_hidden()
            };
            let mut star = row()
                .key(format!("{}-star-{index}", self.key))
                .size(20.0, 20.0)
                .center()
                .child(glyph);
            if interactive {
                let change = self.on_change.clone();
                let current = self.value;
                let clear_enabled = self.clear_enabled;
                let hover_live = live.clone();
                star = star
                    .hit()
                    .focusable(true)
                    .press_on_return()
                    .cursor(Cursor::Pointer)
                    .role("button")
                    .label(format!("{} stars", index + 1))
                    .on_hover_change_any(move |inside, tx| {
                        tx.live_only();
                        if inside {
                            hover_live.hovered.set(Some(index));
                            hover_live.publish();
                        } else if hover_live.hovered.get() == Some(index) {
                            hover_live.hovered.set(None);
                            hover_live.publish();
                        }
                    })
                    .on_press(move |s: &mut S| {
                        if let Some(change) = &change {
                            let next = if clear_enabled
                                && current.is_some_and(|v| (v - star_value).abs() < 0.01)
                            {
                                None
                            } else {
                                Some(star_value)
                            };
                            change(s, next);
                        }
                    });
            }
            stars = stars.child(star);
        }
        live.publish();

        let mut content = row()
            .key(key_suffix(&self.key, "content"))
            .center_y()
            .gap(8.0)
            .child(stars);
        if let Some(caption) = self.caption {
            content = content.child(
                caption_text(
                    theme,
                    caption,
                    if disabled {
                        theme.colors.text_disabled
                    } else {
                        theme.colors.text_secondary
                    },
                )
                .a11y_hidden(),
            );
        }
        let mut root = col()
            .key(self.key)
            .role("slider")
            .label("Rating")
            .range_value(f64::from(shown), 0.0, self.max_rating as f64)
            .range_step(0.5)
            .child(content);
        root = apply_focus_visual(root, theme, 4.0);
        if self.read_only {
            root = root.aria_disabled(true);
        }
        root.disabled(is_disabled(state))
    }
}
