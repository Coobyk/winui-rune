//! WinUI 3 menus and toolbars.
//!
//! This module implements the Windows 11 commanding surface family: app-bar buttons and
//! separators, `CommandBar`, contextual `CommandBarFlyout`, classic `MenuBar`, and
//! `SwipeControl`. Geometry follows the source-verified Windows App SDK 1.8 contract: compact
//! command bars are 48 px high, right-labeled app-bar buttons are 36 px high, collapsed app-bar
//! buttons are 40 x 36 px, menu items use WinUI's `4,2` margin and `11,8,11,9` padding, and all
//! dropdown/overflow surfaces use the shared flyout acrylic, stroke, radius, elevation, and
//! light-dismiss behavior.

use std::rc::Rc;

use rune::{
    Color, Cursor, Edge, Effect, El, Key, KeyEvent, Mods, Reveal, Shape, Side, Spring, SpringPair,
    Transition, Tx, Vec2, canvas, el, row,
};
use winui_icons::FluentIcon;
use winui_tokens::{EdgeInsets, WinUiMetrics, WinUiTheme};

use winui_controls_core::{ControlState, IconSource, apply_control_state, apply_focus_visual};

pub mod app_bar;
pub mod command_bar;
pub mod menu_bar;
pub mod swipe_control;

#[cfg(test)]
mod tests;

pub use app_bar::{
    AppBarButton, AppBarSeparator, AppBarToggleButton, LabelPosition, app_bar_separator,
};
pub use command_bar::{CommandBar, CommandBarFlyout, CommandBarItem};
pub use menu_bar::{MenuBar, MenuBarEntry, MenuBarItem};
pub use swipe_control::{SwipeControl, SwipeItem, SwipeSide};

/// Shared type-erased menu action callback.
pub type MenuAction<S> = Rc<dyn Fn(&mut S) + 'static>;
/// Shared type-erased checked-state callback used by toggle commands.
pub type MenuToggleAction<S> = Rc<dyn Fn(&mut S, bool) + 'static>;

/// Compose an item invocation with an optional menu close request.
pub(crate) fn compose_menu_invoke<S: 'static>(
    invoke: MenuAction<S>,
    dismiss: Option<MenuAction<S>>,
    close_on_invoke: bool,
) -> MenuAction<S> {
    if !close_on_invoke {
        return invoke;
    }
    Rc::new(move |s: &mut S| {
        invoke(s);
        if let Some(dismiss) = &dismiss {
            dismiss(s);
        }
    })
}

/// Transparent full-window light-dismiss layer used underneath menu and command overflow
/// flyouts. It intentionally has no smoke tint, matching WinUI light-dismiss visuals.
pub(crate) fn light_dismiss_layer<S: 'static>(
    key: impl Into<String>,
    on_dismiss: Option<MenuAction<S>>,
) -> El {
    let mut layer = el()
        .key(key)
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(Color::TRANSPARENT)
        .hit()
        .press_focuses_below()
        .hover_passes_below()
        .wheel_dismiss_below(true)
        .a11y_hidden();
    if let Some(on_dismiss) = on_dismiss {
        layer = layer.on_press(move |s: &mut S| on_dismiss(s));
    }
    layer
}

/// WinUI 1.8 flyout-family entrance (`MenuPopupThemeTransition` / `PopupThemeTransition`).
///
/// On open the surface wipes out from the anchor edge: the content translates `ClosedRatio`
/// of its own size toward the anchor while a soft clip window reveals it, producing a 250 ms
/// `cubic-bezier(0,0,0,1)` grow — `ClosedRatio` is 0.5 for vertical placements and 0.67 for
/// horizontal submenu flights. The light-dismiss overlay fades over the first ~83 ms. On close
/// there is no travel — the whole surface fades out over 83 ms. `side` is the edge the surface
/// is placed on; the reveal hides behind the anchor edge and grows toward `side`.
pub(crate) fn flyout_transition(side: Side) -> Transition {
    let (edge, toward_anchor) = match side {
        Side::Top => (Edge::Bottom, Vec2::new(0.0, 0.5)),
        Side::Bottom => (Edge::Top, Vec2::new(0.0, -0.5)),
        Side::Left => (Edge::Trailing, Vec2::new(0.67, 0.0)),
        Side::Right => (Edge::Leading, Vec2::new(-0.67, 0.0)),
    };
    let wipe = Effect {
        reveal: Some(Reveal { edge, feather: 1.5 }),
        offset_fraction: toward_anchor,
        ..Effect::IDENTITY
    };
    Transition {
        insertion: Effect {
            opacity: 0.0,
            opacity_window: (0.0, 0.33),
            ..wipe
        },
        removal: Effect {
            opacity: 0.0,
            ..Effect::IDENTITY
        },
        pop_layout: true,
        springs: SpringPair::new(Spring::new(0.25, 0.0), Spring::new(0.083, 0.0)),
    }
}

/// Fast opacity-only transition for surfaces whose WinUI template animates just the
/// `OpeningOpacityStoryboard`/`ClosingOpacityStoryboard` (e.g. `CommandBarFlyout`'s expanded
/// secondary section): 83 ms both ways, no travel.
pub(crate) fn opacity_transition_83ms() -> Transition {
    Transition::opacity().springs(SpringPair::new(
        Spring::new(0.083, 0.0),
        Spring::new(0.083, 0.0),
    ))
}

fn pad_insets(element: El, insets: EdgeInsets) -> El {
    element
        .pl(insets.left)
        .pt(insets.top)
        .pr(insets.right)
        .pb(insets.bottom)
}

/// Checkmark used in the reserved leading lane of checked menu items.
pub(crate) fn checkmark_leading(color: Color) -> El {
    IconSource::Fluent(FluentIcon::Checkmark)
        .el(12.0, color)
        .a11y_hidden()
}

/// Small circular selection mark used by radio menu items.
pub(crate) fn radio_dot(theme: &WinUiTheme) -> El {
    canvas(Shape::new().rounded_rect([0.0, 0.0, 6.0, 6.0], 3.0, theme.colors.text_primary))
        .size(6.0, 6.0)
        .a11y_hidden()
}

/// Width of one reserved leading lane in a menu row.
///
/// Reconstructed from the WinUI 1.8 `generic.xaml` `DefaultMenuFlyoutItemStyle` and
/// `DefaultToggleMenuFlyoutItemStyle` templates: the check glyph is a 12 px `FontIcon`
/// (`&#xE73E;`) with a 16 px right margin (12 + 16 = 28), and the icon is a separate
/// 16 x 16 `Viewbox` whose text placeholder margin is `MenuFlyoutItemPlaceholderThemeThickness`
/// = `28,0,0,0`; a check plus icon uses `MenuFlyoutItemDoublePlaceholderThemeThickness` =
/// `56,0,0,0`, i.e. two 28 px lanes.
pub(crate) const MENU_LEADING_LANE: f32 = 28.0;

/// Leading glyph content for a menu row, slot by slot.
///
/// `lanes[0]` is the check/radio gutter and `lanes[1]` the icon lane. A `None` slot still
/// occupies its lane when the menu reserves it, matching the native template where the
/// `CheckGlyph` column is always present on toggle items (its opacity toggles) and the icon
/// `Viewbox` collapses independently.
#[derive(Default)]
pub(crate) struct MenuLeading {
    pub lanes: [Option<El>; 2],
}

impl MenuLeading {
    /// A single icon lane (plain `MenuFlyoutItem`/`SubItem` with `Icon` set).
    pub(crate) fn icon(icon: El) -> Self {
        Self {
            lanes: [Some(icon), None],
        }
    }

    /// A check gutter plus an optional icon lane (toggle/radio items). `check` should be
    /// `Some` only when the item is checked/selected; the gutter lane is reserved either way.
    pub(crate) fn check(check: Option<El>, icon: Option<El>) -> Self {
        Self {
            lanes: [check, icon],
        }
    }
}

/// Number of 28 px leading lanes a single entry needs on its own.
pub(crate) fn menu_entry_lane_count(has_check_lane: bool, has_icon: bool) -> usize {
    has_check_lane as usize + has_icon as usize
}

/// Shared WinUI MenuFlyoutItem row used by MenuBar, CommandBar overflow, and
/// CommandBarFlyout secondary menus.
///
/// Keys are namespaced as `{menu_key}-{entry_key}` so identically named commands in different
/// menus remain stable and unique. The row uses exact WinUI item margins/padding, optional
/// reserved 28 px leading lanes reconstructed from the native check-glyph/icon-viewbox
/// metrics, body text, a right-aligned caption accelerator hint, subtle hover and press fills,
/// keyboard focus visuals, and menuitem/checkbox/radio accessibility metadata.
/// `leading_lanes` is computed once per menu as the maximum lane count any entry needs so
/// mixed menus align while text-only menus keep WinUI's crisp 11 px text padding.
#[allow(clippy::too_many_arguments)]
pub(crate) fn menu_row<S: 'static>(
    menu_key: &str,
    entry_key: &str,
    label: &str,
    role: &'static str,
    leading: MenuLeading,
    leading_lanes: usize,
    shortcut: Option<&str>,
    checked: Option<bool>,
    disabled: bool,
    invoke: MenuAction<S>,
    theme: &WinUiTheme,
    compact: bool,
) -> El {
    let metrics = WinUiMetrics::default();
    let typeface = theme.typeface();
    let ink = if disabled {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    };
    let state = if disabled {
        ControlState::Disabled
    } else {
        ControlState::Rest
    };
    let padding = if compact {
        metrics.menu_flyout_item_narrow_padding
    } else {
        metrics.menu_flyout_item_padding
    };

    let mut item = row()
        .key(format!("{menu_key}-{entry_key}"))
        .role(role)
        .label(label)
        .focusable(!disabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .center_y()
        .mx(metrics.menu_flyout_item_margin.left)
        .my(metrics.menu_flyout_item_margin.top)
        .radius(4.0);
    item = pad_insets(item, padding);
    item = apply_control_state(
        item,
        state,
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_transparent,
    );
    item = apply_focus_visual(item, theme, 4.0);
    if let Some(checked) = checked {
        item = item.checked(checked);
    }
    if let Some(shortcut) = shortcut {
        item = item.shortcut_hint(shortcut);
    }
    if !disabled {
        item = item.on_press(move |s: &mut S| invoke(s));
    }

    let mut leading = leading;
    for index in 0..leading_lanes.min(2) {
        let content = leading
            .lanes
            .get_mut(index)
            .and_then(Option::take)
            .unwrap_or_else(el);
        let lane_key = if index == 0 {
            format!("{menu_key}-{entry_key}-leading")
        } else {
            format!("{menu_key}-{entry_key}-leading-{index}")
        };
        item.push_child(
            row()
                .key(lane_key)
                .w(MENU_LEADING_LANE)
                .center_y()
                .child(content)
                .a11y_hidden(),
        );
    }
    item.push_child(
        winui_controls_core::winui_text(label, typeface.body, ink)
            .grow(1.0)
            .center_y(),
    );
    if let Some(shortcut) = shortcut {
        item.push_child(
            winui_controls_core::winui_text(
                shortcut,
                typeface.caption,
                theme.colors.text_secondary,
            )
            .ml(24.0)
            .a11y_hidden(),
        );
    }
    item
}

/// Whether `ev` is a plain, non-repeating Escape — the key every transient menu surface
/// treats as its light-dismiss request.
pub(crate) fn escape_pressed(ev: &KeyEvent, tx: &Tx) -> bool {
    ev.key == Key::Escape && ev.mods == Mods::default() && !tx.key_repeat()
}

/// Shared one-pixel menu separator with WinUI's overflow separator spacing.
pub(crate) fn menu_separator(menu_key: &str, index: usize, theme: &WinUiTheme) -> El {
    el().key(format!("{menu_key}-separator-{index}"))
        .role("separator")
        .h(1.0)
        .mx(-4.0)
        .my(1.0)
        .fill(theme.colors.divider_stroke_default)
}
