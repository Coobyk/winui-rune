//! Classic Windows 11 WinUI 3 MenuBar.

use std::rc::Rc;

use rune::{Align, Cursor, Direction, El, Key, KeyEvent, Mods, Side, Tx, col, row};
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::{
    ControlState, IconSource, OverlayLayer, apply_control_state, apply_focus_visual, surface_flyout,
};

use super::{
    MenuAction, MenuLeading, checkmark_leading, compose_menu_invoke, escape_pressed,
    flyout_transition, light_dismiss_layer, menu_entry_lane_count, menu_row, menu_separator,
    radio_dot,
};

type IndexCallback<S> = Rc<dyn Fn(&mut S, usize) + 'static>;

/// Keyboard-navigation facts for one top-level MenuBar entry, shared by its trigger
/// element and (while open) its dropdown surface.
#[derive(Clone)]
struct MenuNav {
    /// Key of the trigger element.
    trigger: String,
    /// Whether the trigger is disabled.
    disabled: bool,
    /// Key of the first enabled dropdown entry's element, if the menu has one.
    first_item: Option<String>,
    /// Key of the last enabled dropdown entry's element, if the menu has one.
    last_item: Option<String>,
}

/// Everything a MenuBar trigger's key handlers need: the bar's menu navigation facts,
/// the currently open index, and the toggle/dismiss callbacks.
struct TriggerNav<S: 'static> {
    menus: Rc<Vec<MenuNav>>,
    open: Option<usize>,
    toggle: Option<IndexCallback<S>>,
    dismiss: Option<MenuAction<S>>,
}

// Manual `Clone`: the callbacks are `Rc`s, so `S` itself need not be `Clone`.
impl<S: 'static> Clone for TriggerNav<S> {
    fn clone(&self) -> Self {
        Self {
            menus: self.menus.clone(),
            open: self.open,
            toggle: self.toggle.clone(),
            dismiss: self.dismiss.clone(),
        }
    }
}

/// `(entry key, disabled)` for entries that render a focusable menu row.
fn entry_focusable<S: 'static>(entry: &MenuBarEntry<S>) -> Option<(&str, bool)> {
    match entry {
        MenuBarEntry::Item { key, disabled, .. }
        | MenuBarEntry::Toggle { key, disabled, .. }
        | MenuBarEntry::Radio { key, disabled, .. } => Some((key.as_str(), *disabled)),
        MenuBarEntry::Separator => None,
    }
}

/// Element key of the first (`last == false`) or last enabled dropdown entry.
fn edge_entry_key<S: 'static>(
    entries: &[MenuBarEntry<S>],
    menu_key: &str,
    last: bool,
) -> Option<String> {
    let entry = if last {
        entries
            .iter()
            .rev()
            .find(|e| entry_focusable(e).is_some_and(|(_, disabled)| !disabled))
    } else {
        entries
            .iter()
            .find(|e| entry_focusable(e).is_some_and(|(_, disabled)| !disabled))
    }?;
    let (key, _) = entry_focusable(entry)?;
    Some(format!("{menu_key}-{key}"))
}

/// The nearest top-level index `step` positions from `from`, wrapping; disabled triggers
/// are skipped, and with `need_items` menus without an enabled entry are skipped too.
fn neighbor(menus: &[MenuNav], from: usize, step: isize, need_items: bool) -> Option<usize> {
    let n = menus.len();
    if n < 2 {
        return None;
    }
    for i in 1..n {
        let index = (from as isize + step * i as isize).rem_euclid(n as isize) as usize;
        let menu = &menus[index];
        if menu.disabled || (need_items && menu.first_item.is_none()) {
            continue;
        }
        return Some(index);
    }
    None
}

/// The menu step (+1 next, -1 previous) a Left/Right key asks for under the focused
/// element's layout direction; `None` for other or modified keys.
fn horizontal_step(ev: &KeyEvent, tx: &Tx) -> Option<isize> {
    if ev.mods != Mods::default() {
        return None;
    }
    // `Direction::Auto` cannot come out of `Tx::key_direction`, but the enum allows it;
    // treat it as LTR like Rune's own navigation does.
    match (&ev.key, tx.key_direction()) {
        (Key::Right, Direction::Ltr | Direction::Auto) | (Key::Left, Direction::Rtl) => Some(1),
        (Key::Left, Direction::Ltr | Direction::Auto) | (Key::Right, Direction::Rtl) => Some(-1),
        _ => None,
    }
}

/// `El::on_key` body for a MenuBar trigger: Down/Up open the menu (or re-highlight its
/// first/last item while open), Left/Right move between top-level menus — switching the
/// open dropdown, or just moving focus when no menu is open — and Escape dismisses the
/// open dropdown.
fn trigger_key_event<S: 'static>(
    nav: &TriggerNav<S>,
    index: usize,
    s: &mut S,
    ev: &KeyEvent,
    tx: &mut Tx,
) -> bool {
    match ev.key {
        Key::Down | Key::Up => {
            if ev.mods != Mods::default() {
                return false;
            }
            let item = if ev.key == Key::Down {
                &nav.menus[index].first_item
            } else {
                &nav.menus[index].last_item
            };
            if nav.open == Some(index) {
                if let Some(key) = item {
                    tx.focus_when_shown(key.clone(), true);
                }
                return true;
            }
            let Some(toggle) = &nav.toggle else {
                return false;
            };
            toggle(s, index);
            if let Some(key) = item {
                tx.focus_when_shown(key.clone(), true);
            }
            true
        }
        Key::Left | Key::Right => {
            let Some(step) = horizontal_step(ev, tx) else {
                return false;
            };
            if let Some(open_index) = nav.open {
                // A dropdown is open: arrows switch it to the neighboring top-level menu.
                let Some(toggle) = &nav.toggle else {
                    return true;
                };
                if let Some(next) = neighbor(&nav.menus, open_index, step, true) {
                    toggle(s, next);
                    if let Some(key) = &nav.menus[next].first_item {
                        tx.focus_when_shown(key.clone(), true);
                    }
                }
                return true;
            }
            match neighbor(&nav.menus, index, step, false) {
                Some(next) => {
                    tx.focus(nav.menus[next].trigger.clone(), true);
                    true
                }
                None => false,
            }
        }
        Key::Escape => {
            if nav.open == Some(index)
                && escape_pressed(ev, tx)
                && let Some(dismiss) = &nav.dismiss
            {
                dismiss(s);
                return true;
            }
            false
        }
        _ => false,
    }
}

/// One entry in a dropped-down [`MenuBarItem`] menu.
pub enum MenuBarEntry<S: 'static> {
    Item {
        key: String,
        text: String,
        icon: Option<IconSource>,
        shortcut: Option<String>,
        disabled: bool,
        on_press: MenuAction<S>,
    },
    Toggle {
        key: String,
        text: String,
        checked: bool,
        shortcut: Option<String>,
        disabled: bool,
        on_toggle: Rc<dyn Fn(&mut S, bool) + 'static>,
    },
    Radio {
        key: String,
        text: String,
        selected: bool,
        disabled: bool,
        on_select: MenuAction<S>,
    },
    Separator,
}

impl<S: 'static> MenuBarEntry<S> {
    pub fn item(
        key: impl Into<String>,
        text: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Item {
            key: key.into(),
            text: text.into(),
            icon: None,
            shortcut: None,
            disabled: false,
            on_press: Rc::new(on_press),
        }
    }

    pub fn toggle(
        key: impl Into<String>,
        text: impl Into<String>,
        checked: bool,
        on_toggle: impl Fn(&mut S, bool) + 'static,
    ) -> Self {
        Self::Toggle {
            key: key.into(),
            text: text.into(),
            checked,
            shortcut: None,
            disabled: false,
            on_toggle: Rc::new(on_toggle),
        }
    }

    pub fn radio(
        key: impl Into<String>,
        text: impl Into<String>,
        selected: bool,
        on_select: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Radio {
            key: key.into(),
            text: text.into(),
            selected,
            disabled: false,
            on_select: Rc::new(on_select),
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    /// Adds a leading icon to a normal item. Toggle and radio entries reserve their leading
    /// lane for the checkmark or selection dot, so they intentionally ignore this modifier.
    pub fn with_icon(mut self, icon: IconSource) -> Self {
        if let Self::Item { icon: slot, .. } = &mut self {
            *slot = Some(icon);
        }
        self
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        let shortcut = Some(shortcut.into());
        match &mut self {
            Self::Item { shortcut: slot, .. } | Self::Toggle { shortcut: slot, .. } => {
                *slot = shortcut;
            }
            _ => {}
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self {
            Self::Item { disabled: slot, .. }
            | Self::Toggle { disabled: slot, .. }
            | Self::Radio { disabled: slot, .. } => *slot = disabled,
            Self::Separator => {}
        }
        self
    }
}

/// One top-level MenuBar trigger and its dropdown entries.
pub struct MenuBarItem<S: 'static> {
    key: Option<String>,
    label: String,
    entries: Vec<MenuBarEntry<S>>,
    disabled: bool,
}

impl<S: 'static> MenuBarItem<S> {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            entries: Vec::new(),
            disabled: false,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn entries(mut self, entries: Vec<MenuBarEntry<S>>) -> Self {
        self.entries = entries;
        self
    }

    pub fn entry(mut self, entry: MenuBarEntry<S>) -> Self {
        self.entries.push(entry);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn entry_leading_lanes<S: 'static>(entry: &MenuBarEntry<S>) -> usize {
    match entry {
        MenuBarEntry::Item { icon, .. } => menu_entry_lane_count(false, icon.is_some()),
        MenuBarEntry::Toggle { .. } | MenuBarEntry::Radio { .. } => {
            menu_entry_lane_count(true, false)
        }
        MenuBarEntry::Separator => 0,
    }
}

fn menu_entry_element<S: 'static>(
    entry: MenuBarEntry<S>,
    menu_key: &str,
    index: usize,
    theme: &WinUiTheme,
    dismiss: Option<MenuAction<S>>,
    close_on_invoke: bool,
    leading_lanes: usize,
) -> El {
    match entry {
        MenuBarEntry::Item {
            key,
            text,
            icon,
            shortcut,
            disabled,
            on_press,
        } => {
            let ink = if disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            let leading = icon.map(|icon| icon.el(16.0, ink).a11y_hidden());
            let leading = leading.map_or_else(MenuLeading::default, MenuLeading::icon);
            let invoke = compose_menu_invoke(on_press, dismiss, close_on_invoke);
            menu_row(
                menu_key,
                &key,
                &text,
                "menuitem",
                leading,
                leading_lanes,
                shortcut.as_deref(),
                None,
                disabled,
                invoke,
                theme,
                false,
            )
        }
        MenuBarEntry::Toggle {
            key,
            text,
            checked,
            shortcut,
            disabled,
            on_toggle,
        } => {
            let ink = if disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            let leading = MenuLeading::check(checked.then(|| checkmark_leading(ink)), None);
            let requested = !checked;
            let action: MenuAction<S> = Rc::new(move |s: &mut S| on_toggle(s, requested));
            let invoke = compose_menu_invoke(action, dismiss, close_on_invoke);
            menu_row(
                menu_key,
                &key,
                &text,
                "menuitemcheckbox",
                leading,
                leading_lanes,
                shortcut.as_deref(),
                Some(checked),
                disabled,
                invoke,
                theme,
                false,
            )
        }
        MenuBarEntry::Radio {
            key,
            text,
            selected,
            disabled,
            on_select,
        } => {
            let leading = MenuLeading::check(selected.then(|| radio_dot(theme)), None);
            let invoke = compose_menu_invoke(on_select, dismiss, close_on_invoke);
            menu_row(
                menu_key,
                &key,
                &text,
                "menuitemradio",
                leading,
                leading_lanes,
                None,
                Some(selected),
                disabled,
                invoke,
                theme,
                false,
            )
        }
        MenuBarEntry::Separator => menu_separator(menu_key, index, theme),
    }
}

#[allow(clippy::too_many_arguments)]
fn dropdown_surface<S: 'static>(
    menu_key: String,
    entries: Vec<MenuBarEntry<S>>,
    theme: &WinUiTheme,
    dismiss: Option<MenuAction<S>>,
    close_on_invoke: bool,
    nav: Rc<Vec<MenuNav>>,
    index: usize,
    toggle: Option<IndexCallback<S>>,
) -> El {
    let metrics = WinUiMetrics::default();
    let leading_lanes = entries.iter().map(entry_leading_lanes).max().unwrap_or(0);
    let mut list = col().key(format!("{menu_key}-items")).w_full();
    for (index, entry) in entries.into_iter().enumerate() {
        list.push_child(menu_entry_element(
            entry,
            &menu_key,
            index,
            theme,
            dismiss.clone(),
            close_on_invoke,
            leading_lanes,
        ));
    }

    // `role("menu")` + `focus_group` give WinUI's wrapping Up/Down/Home/End/typeahead
    // item navigation for free; the surface's own `on_key` adds Escape dismissal and
    // Left/Right switching between top-level menus. `focusable`/`tab_index(-1)` let a
    // click on the menu chrome take focus so those keys still have a receiver.
    let surface = surface_flyout(theme)
        .key(menu_key)
        .role("menu")
        .transition(flyout_transition(Side::Bottom))
        .hit()
        .focusable(true)
        .tab_index(-1)
        .focus_group()
        .min_w(metrics.flyout_min_width)
        .max_w(metrics.flyout_max_width)
        .max_h(metrics.flyout_max_height)
        .py(2.0)
        .child(list);
    let dismiss_key = dismiss;
    let key_nav = nav;
    surface.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
        if escape_pressed(ev, tx) {
            if let Some(dismiss) = &dismiss_key {
                dismiss(s);
                return true;
            }
            return false;
        }
        let Some(step) = horizontal_step(ev, tx) else {
            return false;
        };
        let Some(toggle) = &toggle else {
            return true;
        };
        if let Some(next) = neighbor(&key_nav, index, step, true) {
            toggle(s, next);
            if let Some(key) = &key_nav[next].first_item {
                tx.focus_when_shown(key.clone(), true);
            }
        }
        true
    })
}

fn trigger_element<S: 'static>(
    bar_key: &str,
    item_key: String,
    label: String,
    index: usize,
    open: bool,
    disabled: bool,
    theme: &WinUiTheme,
    nav: TriggerNav<S>,
) -> El {
    let state = if disabled {
        ControlState::Disabled
    } else if open {
        ControlState::Hover
    } else {
        ControlState::Rest
    };
    let ink = if disabled {
        theme.colors.text_disabled
    } else {
        theme.colors.text_primary
    };
    let menu_key = format!("{bar_key}-menu-{index}");

    let mut trigger = row()
        .key(item_key)
        .role("menuitem")
        .label(label.clone())
        .focusable(!disabled)
        .press_on_return()
        .hit()
        .cursor(Cursor::Pointer)
        .h(32.0)
        .px(10.0)
        .center()
        .radius(4.0)
        .expanded(open)
        .controls(menu_key);
    trigger = apply_control_state(
        trigger,
        state,
        theme.colors.subtle_fill_transparent,
        theme.colors.subtle_fill_secondary,
        theme.colors.subtle_fill_tertiary,
        theme.colors.subtle_fill_transparent,
    );
    if theme.mode.is_high_contrast() {
        let stroke = if disabled {
            theme.colors.control_strong_stroke_disabled
        } else {
            theme.colors.control_stroke_default
        };
        trigger = trigger.border(1.0, stroke).clip_rounded(4.0);
    }
    trigger = apply_focus_visual(trigger, theme, 4.0);
    if !disabled {
        if let Some(callback) = nav.toggle.clone() {
            // Enter/Space/Return press the trigger like a pointer click; a keyboard
            // press additionally moves focus into the freshly opened menu's first item.
            let first_item = nav.menus[index].first_item.clone();
            let was_open = nav.open == Some(index);
            trigger = trigger.on_press_tx(move |s: &mut S, tx: &mut Tx| {
                callback(s, index);
                if !was_open && tx.by_keys() {
                    if let Some(key) = &first_item {
                        tx.focus_when_shown(key.clone(), true);
                    }
                }
            });
        }
        let key_nav = nav.clone();
        trigger = trigger.on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
            trigger_key_event(&key_nav, index, s, ev, tx)
        });
    }
    trigger.child(winui_controls_core::winui_text(label, theme.typeface().body, ink).a11y_hidden())
}

/// Classic Windows 11 top MenuBar.
///
/// The bar is 40 px high and hosts vertically centered 32 px `File`/`Edit`/`View`-style
/// triggers with 10 px horizontal padding, 14 px body text, 4 px rounded corners, subtle hover
/// fills, and a persistent subtle fill while open. Dropdown visibility is application-controlled
/// through `.open_menu(...)`; the open menu is mounted into [`OverlayLayer`] with flyout
/// elevation, acrylic material, anchored-fit placement, and transparent light-dismiss.
pub struct MenuBar<S: 'static> {
    theme: WinUiTheme,
    key: String,
    items: Vec<MenuBarItem<S>>,
    open_menu: Option<usize>,
    close_on_invoke: bool,
    on_menu_toggle: Option<IndexCallback<S>>,
    on_dismiss: Option<MenuAction<S>>,
}

impl<S: 'static> MenuBar<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-menu-bar".into(),
            items: Vec::new(),
            open_menu: None,
            close_on_invoke: true,
            on_menu_toggle: None,
            on_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn items(mut self, items: Vec<MenuBarItem<S>>) -> Self {
        self.items = items;
        self
    }

    pub fn item(mut self, item: MenuBarItem<S>) -> Self {
        self.items.push(item);
        self
    }

    pub fn open_menu(mut self, open: Option<usize>) -> Self {
        self.open_menu = open;
        self
    }

    pub fn close_on_invoke(mut self, close: bool) -> Self {
        self.close_on_invoke = close;
        self
    }

    /// Called with the trigger index when a top-level menu trigger is pressed. Applications
    /// normally toggle `open_menu` between `Some(index)` and `None` here.
    pub fn on_menu_toggle(mut self, callback: impl Fn(&mut S, usize) + 'static) -> Self {
        self.on_menu_toggle = Some(Rc::new(callback));
        self
    }

    /// Explicit close callback for light-dismiss and menu-item invocation. If omitted and a
    /// menu-toggle callback exists, invoking that callback with the open index is used as the
    /// close request, matching the usual toggle implementation.
    pub fn on_dismiss(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(callback));
        self
    }

    pub fn build(self, overlays: &mut OverlayLayer) -> El {
        let Self {
            theme,
            key,
            items,
            open_menu,
            close_on_invoke,
            on_menu_toggle,
            on_dismiss,
        } = self;

        // Keyboard-navigation facts for every top-level menu, computed before `items`
        // is consumed: trigger keys, disabled state, and first/last enabled entry keys.
        let nav: Rc<Vec<MenuNav>> = Rc::new(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let menu_key = format!("{key}-menu-{index}");
                    MenuNav {
                        trigger: item
                            .key
                            .clone()
                            .unwrap_or_else(|| format!("{key}-item-{index}")),
                        disabled: item.disabled,
                        first_item: edge_entry_key(&item.entries, &menu_key, false),
                        last_item: edge_entry_key(&item.entries, &menu_key, true),
                    }
                })
                .collect(),
        );

        let mut bar = row()
            .key(key.clone())
            .role("menubar")
            .w_full()
            .min_h(40.0)
            .center_y();

        let mut open_entries = None;
        let mut open_anchor = None;
        for (index, item) in items.into_iter().enumerate() {
            let item_key = item.key.unwrap_or_else(|| format!("{key}-item-{index}"));
            let is_open = open_menu == Some(index);
            if is_open {
                open_anchor = Some(item_key.clone());
                open_entries = Some(item.entries);
            }
            // Escape on the open trigger dismisses its dropdown, matching the surface's
            // own Escape handling for focus inside the menu.
            let dismiss = if is_open {
                on_dismiss.clone().or_else(|| {
                    on_menu_toggle.clone().map(|callback| {
                        Rc::new(move |s: &mut S| callback(s, index)) as MenuAction<S>
                    })
                })
            } else {
                None
            };
            bar.push_child(trigger_element(
                &key,
                item_key,
                item.label,
                index,
                is_open,
                item.disabled,
                &theme,
                TriggerNav {
                    menus: nav.clone(),
                    open: open_menu,
                    toggle: on_menu_toggle.clone(),
                    dismiss,
                },
            ));
        }

        if let (Some(index), Some(anchor), Some(entries)) = (open_menu, open_anchor, open_entries) {
            if !entries.is_empty() {
                let dismiss = on_dismiss.clone().or_else(|| {
                    on_menu_toggle.clone().map(|callback| {
                        Rc::new(move |s: &mut S| callback(s, index)) as MenuAction<S>
                    })
                });
                let menu_key = format!("{key}-menu-{index}");
                overlays.push(light_dismiss_layer(
                    format!("{menu_key}-light-dismiss"),
                    dismiss.clone(),
                ));
                let surface = dropdown_surface(
                    menu_key,
                    entries,
                    &theme,
                    dismiss,
                    close_on_invoke,
                    nav.clone(),
                    index,
                    on_menu_toggle.clone(),
                );
                // `focus_return` hands focus back to the trigger whenever the dropdown
                // unmounts while focus is inside it (invoke, Escape, light dismiss).
                overlays.push(
                    surface
                        .anchored_fit(anchor.clone(), Side::Bottom, Align::Start, 2.0)
                        .focus_return(anchor),
                );
            }
        }

        bar
    }

    pub fn el(self, overlays: &mut OverlayLayer) -> El {
        self.build(overlays)
    }
}
