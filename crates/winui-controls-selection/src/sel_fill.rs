//! Live interaction fills for the selection controls, tuned frame-by-frame against
//! native WinUI 3.
//!
//! Rune's declarative `hover_fill`/`press_fill` only track the element they sit on, but the
//! visible fill of a CheckBox, RadioButton or ToggleSwitch is an inset child while the press
//! lands on the row. This binding is driven by the capturing host's hover and drag phase
//! events instead, like `winui_controls_core::primitives::InteractionFill`, with two
//! measured differences:
//!
//! * Press boundaries snap instantly. Frame captures of the native CheckBox show the
//!   neutral pressed fill appear in a single frame while hover eases over the 83 ms
//!   control micro-transition.
//! * The instance is keyed by control key only, so it survives the rebuild a toggle
//!   causes. `inside`/`pressing` therefore stay correct while the pointer never moves,
//!   which is what makes a just-checked accent box show its hover tint immediately.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Color, Drag, Live, Phase, Spring};
use winui_tokens::WinUiMotion;

/// How a selection surface repaints on interaction changes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SelFillMode {
    /// Neutral surfaces (unchecked box/ring, off track): hover eases, press snaps.
    Neutral,
    /// Accent surfaces (checked box/ring): every change snaps — WinUI re-tints one
    /// shared accent brush's opacity with no brush transition.
    Accent,
    /// On-state toggle track: hover/press snap like [`SelFillMode::Accent`], but the
    /// off↔on rest-colour flip still eases like a neutral brush change (~80 ms native).
    ToggleOn,
}

pub(crate) struct SelFill {
    value: Live<Color>,
    rest: RefCell<Color>,
    hover: RefCell<Color>,
    pressed: RefCell<Color>,
    mode: Cell<SelFillMode>,
    /// Optional rectangle driven by the same interaction state. ToggleSwitch uses this
    /// for its knob because the native pressed shape is a positioned 17 x 14 capsule,
    /// which a uniform scale transform cannot reproduce.
    rect: RefCell<Option<Live<[f32; 4]>>>,
    rect_rest: RefCell<[f32; 4]>,
    rect_hover: RefCell<[f32; 4]>,
    rect_pressed: RefCell<[f32; 4]>,
    inside: Cell<bool>,
    pressing: Cell<bool>,
}

impl SelFill {
    fn new(rest: Color, hover: Color, pressed: Color, mode: SelFillMode) -> Self {
        Self {
            value: Live::new(rest),
            rest: RefCell::new(rest),
            hover: RefCell::new(hover),
            pressed: RefCell::new(pressed),
            mode: Cell::new(mode),
            rect: RefCell::new(None),
            rect_rest: RefCell::new([0.0; 4]),
            rect_hover: RefCell::new([0.0; 4]),
            rect_pressed: RefCell::new([0.0; 4]),
            inside: Cell::new(false),
            pressing: Cell::new(false),
        }
    }

    fn target(&self) -> Color {
        if self.pressing.get() {
            if self.inside.get() {
                *self.pressed.borrow()
            } else {
                *self.rest.borrow()
            }
        } else if self.inside.get() {
            *self.hover.borrow()
        } else {
            *self.rest.borrow()
        }
    }

    fn rect_target(&self) -> [f32; 4] {
        if self.pressing.get() {
            if self.inside.get() {
                *self.rect_pressed.borrow()
            } else {
                *self.rect_rest.borrow()
            }
        } else if self.inside.get() {
            *self.rect_hover.borrow()
        } else {
            *self.rect_rest.borrow()
        }
    }

    fn publish(&self, animate: bool) {
        let target = self.target();
        match self.mode.get() {
            SelFillMode::Accent => {
                self.value.snap(target);
            }
            SelFillMode::Neutral => {
                if self.pressing.get() {
                    self.value.snap(target);
                } else {
                    self.value.set(target);
                }
            }
            SelFillMode::ToggleOn => {
                if animate {
                    self.value.set(target);
                } else {
                    self.value.snap(target);
                }
            }
        }
        if let Some(rect) = self.rect.borrow().as_ref() {
            rect.set(self.rect_target());
        }
    }

    /// Attaches or updates the optional interaction rectangle and returns its stable handle.
    pub(crate) fn configure_rect(
        &self,
        rest: [f32; 4],
        hover: [f32; 4],
        pressed: [f32; 4],
    ) -> Live<[f32; 4]> {
        *self.rect_rest.borrow_mut() = rest;
        *self.rect_hover.borrow_mut() = hover;
        *self.rect_pressed.borrow_mut() = pressed;
        let rect = self
            .rect
            .borrow_mut()
            .get_or_insert_with(|| Live::new(rest))
            .clone();
        rect.set(self.rect_target());
        rect
    }

    /// Updates the palette after a rebuild (state flip, theme change). Publishes once so
    /// a toggle's rest-colour flip eases while accent flips still snap.
    pub(crate) fn recolor(&self, rest: Color, hover: Color, pressed: Color, mode: SelFillMode) {
        *self.rest.borrow_mut() = rest;
        *self.hover.borrow_mut() = hover;
        *self.pressed.borrow_mut() = pressed;
        self.mode.set(mode);
        self.publish(mode == SelFillMode::ToggleOn);
    }

    pub(crate) fn hover(&self, inside: bool) {
        self.inside.set(inside);
        self.publish(false);
    }

    pub(crate) fn drag(&self, d: &Drag) {
        match d.phase {
            Phase::Down => {
                self.pressing.set(true);
                self.inside.set(true);
            }
            Phase::Move => {
                self.inside
                    .set(d.x >= 0.0 && d.y >= 0.0 && d.x <= d.w && d.y <= d.h);
            }
            Phase::Up => {
                self.pressing.set(false);
                self.inside
                    .set(d.x >= 0.0 && d.y >= 0.0 && d.x <= d.w && d.y <= d.h);
            }
        }
        self.publish(false);
    }
}

thread_local! {
    static SEL_FILLS: RefCell<HashMap<(u64, String), Rc<SelFill>>> = RefCell::new(HashMap::new());
}

/// Returns the stable live fill for one control surface, creating or recoloring it.
pub(crate) fn selection_fill(
    key: &str,
    rest: Color,
    hover: Color,
    pressed: Color,
    mode: SelFillMode,
) -> Rc<SelFill> {
    let id = (rune::current_runtime_id(), key.to_string());
    SEL_FILLS.with(|fills| {
        let mut fills = fills.borrow_mut();
        if fills.len() >= 512 && !fills.contains_key(&id) {
            fills.retain(|_, fill| Rc::strong_count(fill) > 1);
            if fills.len() >= 512 {
                fills.clear();
            }
        }
        match fills.entry(id) {
            std::collections::hash_map::Entry::Occupied(entry) => {
                let fill = entry.get().clone();
                fill.recolor(rest, hover, pressed, mode);
                fill
            }
            std::collections::hash_map::Entry::Vacant(entry) => entry
                .insert(Rc::new(SelFill::new(rest, hover, pressed, mode)))
                .clone(),
        }
    })
}

/// Binds the live fill. `Live::snap` publishes land immediately even through the smoothed
/// binding, so one binding serves both the eased hover changes and the instant press snaps.
pub(crate) fn bind_sel_fill(el: rune::El, fill: &Rc<SelFill>) -> rune::El {
    let fast = Spring::new(WinUiMotion::ULTRA_FAST_SECS, 0.0);
    el.live_fill(fill.value.smooth_with(fast).rest_with(fast))
}

/// Wires the capturing host's hover and drag phases into the fill.
pub(crate) fn wire_sel_fill<S: 'static>(host: rune::El, fill: Rc<SelFill>) -> rune::El {
    let hover_fill = fill.clone();
    host.on_hover_change(move |_: &mut S, inside, tx: &mut rune::Tx| {
        tx.live_only();
        hover_fill.hover(inside);
    })
    .on_drag(move |_: &mut S, d: &mut Drag, tx: &mut rune::Tx| {
        tx.live_only();
        fill.drag(d);
    })
}
