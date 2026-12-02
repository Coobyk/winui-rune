//! WinUI 3 navigation controls: NavigationView, TabView, BreadcrumbBar, SelectorBar,
//! Pivot, and PipsPager.

use std::rc::Rc;

use rune::{Color, Cursor, El, TextStyle, el};
use winui_tokens::WinUiTheme;

use winui_controls_core::{ControlState, apply_control_state, apply_focus_visual};

mod breadcrumb_bar;
mod nav_item;
mod navigation_view;
mod navigation_view_items;
mod pips_pager;
mod pivot;
mod selector_bar;
mod tab_view;

pub use breadcrumb_bar::{BreadcrumbBar, breadcrumb_bar};
pub use nav_item::NavItem;
pub use navigation_view::{NavigationView, PaneDisplayMode, navigation_view};
pub use pips_pager::{PipsPager, pips_pager, visible_pip_range};
pub use pivot::{Pivot, PivotItem, pivot};
pub use selector_bar::{SelectorBar, SelectorBarItem, selector_bar};
pub use tab_view::{TabItem, TabView, tab_view};

#[cfg(test)]
mod tests;

pub(crate) type IdCallback<S> = Rc<dyn Fn(&mut S, String)>;
pub(crate) type IndexCallback<S> = Rc<dyn Fn(&mut S, usize)>;
pub(crate) type PressCallback<S> = Rc<dyn Fn(&mut S)>;

pub(crate) fn caption_strong(theme: &WinUiTheme) -> TextStyle {
    let mut style = theme.typeface().caption;
    style.weight = 600.0;
    style
}

pub(crate) fn interactive_fill(element: El, theme: &WinUiTheme, enabled: bool, rest: Color) -> El {
    let state = if enabled {
        ControlState::Rest
    } else {
        ControlState::Disabled
    };
    apply_control_state(
        element,
        state,
        rest,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        Color::TRANSPARENT,
    )
}

pub(crate) fn small_subtle_button(
    key: String,
    label: impl Into<String>,
    width: f32,
    height: f32,
    theme: &WinUiTheme,
    enabled: bool,
) -> El {
    let button = el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(enabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .size(width, height)
        .center()
        .radius(4.0)
        .hover_group();
    let button = interactive_fill(button, theme, enabled, Color::TRANSPARENT);
    let button = apply_focus_visual(button, theme, 4.0);
    if enabled {
        button
    } else {
        button.disabled(true)
    }
}
