//! WinUI 3 menus and toolbars.
//!
//! This module implements the Windows 11 commanding surface family: app-bar buttons and
//! separators, `CommandBar`, contextual `CommandBarFlyout`, classic `MenuBar`, and
//! `SwipeControl`. Geometry follows the source-verified Windows App SDK 1.8 contract: compact
//! command bars are 40 px high, right-labeled app-bar buttons are 36 px high, collapsed app-bar
//! buttons are 40 x 36 px, menu items use WinUI's `4,2` margin and `11,8,11,9` padding, and all
//! dropdown/overflow surfaces use the shared flyout acrylic, stroke, radius, elevation, and
//! light-dismiss behavior.

use std::rc::Rc;

use rune::{Color, Cursor, El, Shape, canvas, el, row};
use winui_icons::FluentIcon;
use winui_tokens::{EdgeInsets, WinUiMetrics, WinUiTheme, WinUiType};

use crate::{ControlState, IconSource, apply_control_state, apply_focus_visual};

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

/// Shared WinUI MenuFlyoutItem row used by MenuBar, CommandBar overflow, and
/// CommandBarFlyout secondary menus.
///
/// Keys are namespaced as `{menu_key}-{entry_key}` so identically named commands in different
/// menus remain stable and unique. The row uses exact WinUI item margins/padding, an optional
/// reserved 24 x 20 leading icon lane, body text, a right-aligned caption accelerator hint,
/// subtle hover and press fills, keyboard focus visuals, and menuitem/checkbox/radio
/// accessibility metadata. `reserve_leading_lane` is computed once per menu so mixed menus align
/// while text-only menus keep WinUI's crisp 11 px text padding.
#[allow(clippy::too_many_arguments)]
pub(crate) fn menu_row<S: 'static>(
    menu_key: &str,
    entry_key: &str,
    label: &str,
    role: &'static str,
    leading: Option<El>,
    reserve_leading_lane: bool,
    shortcut: Option<&str>,
    checked: Option<bool>,
    disabled: bool,
    invoke: MenuAction<S>,
    theme: &WinUiTheme,
    compact: bool,
) -> El {
    let metrics = WinUiMetrics::default();
    let typeface = WinUiType::medeo();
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

    if reserve_leading_lane {
        item.push_child(
            el().key(format!("{menu_key}-{entry_key}-leading"))
                .size(24.0, 20.0)
                .center()
                .child(leading.unwrap_or_else(el))
                .a11y_hidden(),
        );
    }
    item.push_child(
        crate::winui_text(label, typeface.body, ink)
            .grow(1.0)
            .center_y(),
    );
    if let Some(shortcut) = shortcut {
        item.push_child(
            crate::winui_text(shortcut, typeface.caption, theme.colors.text_secondary)
                .ml(24.0)
                .a11y_hidden(),
        );
    }
    item
}

/// Shared one-pixel menu separator with WinUI's overflow separator spacing.
pub(crate) fn menu_separator(menu_key: &str, index: usize, theme: &WinUiTheme) -> El {
    el().key(format!("{menu_key}-separator-{index}"))
        .role("separator")
        .h(1.0)
        .mx(4.0)
        .my(4.0)
        .fill(theme.colors.divider_stroke_default)
}
