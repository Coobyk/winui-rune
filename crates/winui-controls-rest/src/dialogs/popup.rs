//! Low-level WinUI 3 `Popup` overlay primitive.

use rune::{Align, El, Side, Transition, el};

use winui_controls_core::OverlayLayer;

use crate::menus::flyout_transition;

use super::{Action, action, escape_dismiss, light_dismiss_layer};

/// Where a low-level popup is positioned in the window.
#[derive(Clone, Debug, PartialEq)]
pub enum PopupPosition {
    /// Anchor to a keyed element using Rune's flipping/clamping anchored overlay placement.
    Anchored {
        anchor_key: String,
        side: Side,
        align: Align,
        gap: f32,
        fit: bool,
    },
    /// Absolute window coordinates in points.
    Absolute { x: f32, y: f32 },
}

/// Low-level popup primitive for arbitrary popup content.
///
/// `Popup` intentionally does not impose a WinUI surface of its own: callers supply the already
/// styled content. It supplies stable overlay ordering, optional transparent light-dismiss,
/// anchored or absolute placement, hit participation, and a scale/fade entrance transition.
pub struct Popup<S: 'static> {
    key: String,
    content: El,
    position: PopupPosition,
    light_dismiss: bool,
    on_dismiss: Option<Action<S>>,
    transition: Option<Transition>,
}

impl<S: 'static> Popup<S> {
    /// Creates a popup at absolute coordinate `(0, 0)`.
    pub fn new(content: El) -> Self {
        Self {
            key: "winui-popup".into(),
            content,
            position: PopupPosition::Absolute { x: 0.0, y: 0.0 },
            light_dismiss: false,
            on_dismiss: None,
            transition: Some(Transition::opacity().combined(Transition::scale(0.96))),
        }
    }

    /// Creates an absolute-position popup, suitable for context-menu style `(x, y)` placement.
    pub fn at(content: El, x: f32, y: f32) -> Self {
        Self::new(content).position(PopupPosition::Absolute { x, y })
    }

    /// Creates an anchored popup. Placement flips and clamps through Rune's anchored-overlay logic.
    ///
    /// Anchored popups use WinUI's `PopupThemeTransition` by default: the directional
    /// flyout reveal toward `side` with an 83 ms fade-out. Override with
    /// [`Self::transition`] or remove with [`Self::no_transition`].
    pub fn anchored(
        content: El,
        anchor_key: impl Into<String>,
        side: Side,
        align: Align,
        gap: f32,
    ) -> Self {
        Self::new(content)
            .position(PopupPosition::Anchored {
                anchor_key: anchor_key.into(),
                side,
                align,
                gap,
                fit: true,
            })
            .transition(flyout_transition(side))
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn position(mut self, position: PopupPosition) -> Self {
        self.position = position;
        self
    }

    /// Requests the room-aware `anchored_fit` behavior for an anchored popup.
    pub fn fit(mut self, fit: bool) -> Self {
        if let PopupPosition::Anchored { fit: current, .. } = &mut self.position {
            *current = fit;
        }
        self
    }

    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(action(on_dismiss));
        self
    }

    pub fn transition(mut self, transition: Transition) -> Self {
        self.transition = Some(transition);
        self
    }

    pub fn no_transition(mut self) -> Self {
        self.transition = None;
        self
    }

    /// Builds the unpositioned popup content with popup hit behavior and entrance transition.
    pub fn build(self) -> El {
        let mut content = el()
            .key(self.key)
            .self_start()
            .hit()
            .on_press(|_: &mut S| {})
            .child(self.content);
        if let Some(transition) = self.transition {
            content = content.transition(transition);
        }
        escape_dismiss(content, self.on_dismiss)
    }

    /// Mounts optional light-dismiss first and the positioned popup above it.
    pub fn mount(self, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let position = self.position.clone();
        let content = self.build();
        let positioned = match position {
            PopupPosition::Anchored {
                anchor_key,
                side,
                align,
                gap,
                fit,
            } => {
                if fit {
                    content.anchored_fit(anchor_key, side, align, gap)
                } else {
                    content.anchored(anchor_key, side, align, gap)
                }
            }
            PopupPosition::Absolute { x, y } => content.absolute(x, y),
        };
        if light_dismiss {
            overlays
                .push(light_dismiss_layer(format!("{key}-scrim"), on_dismiss).child(positioned));
        } else {
            overlays.push(positioned);
        }
    }
}
