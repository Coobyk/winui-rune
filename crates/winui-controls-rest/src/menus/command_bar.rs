//! WinUI 3 CommandBar and CommandBarFlyout.

use std::rc::Rc;

use rune::{Align, Color, El, Key, KeyEvent, Mods, Side, Tx, col, row, spacer};
use winui_icons::FluentIcon;
use winui_tokens::{WinUiMetrics, WinUiTheme};

use winui_controls_core::{ControlState, IconSource, OverlayLayer, surface_flyout};

use crate::dialogs::escape_dismiss;

use super::app_bar::{AppBarButton, AppBarSeparator, AppBarToggleButton, LabelPosition};
use super::{
    MenuAction, MenuLeading, MenuToggleAction, checkmark_leading, compose_menu_invoke,
    flyout_transition, light_dismiss_layer, menu_entry_lane_count, menu_row, menu_separator,
    opacity_transition_83ms,
};

/// One command hosted by a [`CommandBar`] or [`CommandBarFlyout`].
///
/// Button and toggle commands carry their icon, label, optional accelerator hint, disabled flag,
/// and type-erased callback. `Custom` is available for command-bar content that is not a standard
/// app-bar command, but standard commands are required for correct overflow menu projection.
pub enum CommandBarItem<S: 'static> {
    Button {
        key: String,
        icon: Option<IconSource>,
        label: String,
        shortcut: Option<String>,
        disabled: bool,
        on_press: MenuAction<S>,
    },
    Toggle {
        key: String,
        icon: Option<IconSource>,
        label: String,
        shortcut: Option<String>,
        checked: bool,
        disabled: bool,
        on_toggle: MenuToggleAction<S>,
    },
    Separator,
    Custom {
        key: String,
        content: El,
    },
}

impl<S: 'static> CommandBarItem<S> {
    pub fn button(
        key: impl Into<String>,
        icon: IconSource,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Button {
            key: key.into(),
            icon: Some(icon),
            label: label.into(),
            shortcut: None,
            disabled: false,
            on_press: Rc::new(on_press),
        }
    }

    pub fn text_button(
        key: impl Into<String>,
        label: impl Into<String>,
        on_press: impl Fn(&mut S) + 'static,
    ) -> Self {
        Self::Button {
            key: key.into(),
            icon: None,
            label: label.into(),
            shortcut: None,
            disabled: false,
            on_press: Rc::new(on_press),
        }
    }

    pub fn toggle(
        key: impl Into<String>,
        icon: IconSource,
        label: impl Into<String>,
        checked: bool,
        on_toggle: impl Fn(&mut S, bool) + 'static,
    ) -> Self {
        Self::Toggle {
            key: key.into(),
            icon: Some(icon),
            label: label.into(),
            shortcut: None,
            checked,
            disabled: false,
            on_toggle: Rc::new(on_toggle),
        }
    }

    pub fn separator() -> Self {
        Self::Separator
    }

    pub fn custom(key: impl Into<String>, content: El) -> Self {
        Self::Custom {
            key: key.into(),
            content,
        }
    }

    pub fn with_shortcut(mut self, shortcut: impl Into<String>) -> Self {
        let shortcut = Some(shortcut.into());
        match &mut self {
            Self::Button { shortcut: slot, .. } | Self::Toggle { shortcut: slot, .. } => {
                *slot = shortcut;
            }
            _ => {}
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        match &mut self {
            Self::Button { disabled: slot, .. } | Self::Toggle { disabled: slot, .. } => {
                *slot = disabled;
            }
            _ => {}
        }
        self
    }
}

fn app_bar_button_for<S: 'static>(
    key: String,
    icon: Option<IconSource>,
    label: String,
) -> AppBarButton<S> {
    if let Some(icon) = icon {
        AppBarButton::new(key, icon, label)
    } else {
        AppBarButton::without_icon(key, label)
    }
}

fn app_bar_toggle_for<S: 'static>(
    key: String,
    icon: Option<IconSource>,
    label: String,
) -> AppBarToggleButton<S> {
    if let Some(icon) = icon {
        AppBarToggleButton::new(key, icon, label)
    } else {
        AppBarToggleButton::without_icon(key, label)
    }
}

fn build_primary_item<S: 'static>(
    item: CommandBarItem<S>,
    theme: &WinUiTheme,
    position: LabelPosition,
    separator_key: String,
    close_action: Option<MenuAction<S>>,
    close_on_invoke: bool,
) -> El {
    match item {
        CommandBarItem::Button {
            key,
            icon,
            label,
            shortcut,
            disabled,
            on_press,
        } => {
            let invoke = compose_menu_invoke(on_press, close_action, close_on_invoke);
            let mut button = app_bar_button_for(key, icon, label)
                .label_position(position)
                .disabled(disabled);
            if let Some(shortcut) = shortcut {
                button = button.shortcut(shortcut);
            }
            button.on_press(move |s: &mut S| invoke(s)).build(theme)
        }
        CommandBarItem::Toggle {
            key,
            icon,
            label,
            shortcut,
            checked,
            disabled,
            on_toggle,
        } => {
            let mut button = app_bar_toggle_for(key, icon, label)
                .label_position(position)
                .checked(checked)
                .disabled(disabled);
            if let Some(shortcut) = shortcut {
                button = button.shortcut(shortcut);
            }
            button
                .on_toggle(move |s: &mut S, value| {
                    on_toggle(s, value);
                    if close_on_invoke {
                        if let Some(dismiss) = &close_action {
                            dismiss(s);
                        }
                    }
                })
                .build(theme)
        }
        CommandBarItem::Separator => AppBarSeparator::new().key(separator_key).build(theme),
        CommandBarItem::Custom { key, content } => content.key(key),
    }
}

fn command_leading_lanes<S: 'static>(item: &CommandBarItem<S>) -> usize {
    match item {
        CommandBarItem::Button { icon, .. } => menu_entry_lane_count(false, icon.is_some()),
        CommandBarItem::Toggle { icon, .. } => menu_entry_lane_count(true, icon.is_some()),
        _ => 0,
    }
}

/// `(command key, disabled)` for overflow entries that render a focusable menu row.
/// `Custom` content is excluded: its focusability is app-defined.
fn command_focusable<S: 'static>(item: &CommandBarItem<S>) -> Option<(&str, bool)> {
    match item {
        CommandBarItem::Button { key, disabled, .. }
        | CommandBarItem::Toggle { key, disabled, .. } => Some((key.as_str(), *disabled)),
        _ => None,
    }
}

fn overflow_entry<S: 'static>(
    item: CommandBarItem<S>,
    menu_key: &str,
    index: usize,
    theme: &WinUiTheme,
    dismiss: Option<MenuAction<S>>,
    close_on_invoke: bool,
    leading_lanes: usize,
) -> El {
    match item {
        CommandBarItem::Button {
            key,
            icon,
            label,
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
                &label,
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
        CommandBarItem::Toggle {
            key,
            icon,
            label,
            shortcut,
            checked,
            disabled,
            on_toggle,
        } => {
            let ink = if disabled {
                theme.colors.text_disabled
            } else {
                theme.colors.text_primary
            };
            let icon_el = icon.map(|icon| icon.el(16.0, ink).a11y_hidden());
            let leading = MenuLeading::check(checked.then(|| checkmark_leading(ink)), icon_el);
            let requested = !checked;
            let action: MenuAction<S> = Rc::new(move |s: &mut S| on_toggle(s, requested));
            let invoke = compose_menu_invoke(action, dismiss, close_on_invoke);
            menu_row(
                menu_key,
                &key,
                &label,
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
        CommandBarItem::Separator => menu_separator(menu_key, index, theme),
        CommandBarItem::Custom { key, content } => {
            content.key(format!("{menu_key}-{key}")).mx(4.0).my(2.0)
        }
    }
}

fn overflow_menu_surface<S: 'static>(
    key: &str,
    commands: Vec<CommandBarItem<S>>,
    theme: &WinUiTheme,
    dismiss: Option<MenuAction<S>>,
    close_on_invoke: bool,
) -> El {
    let metrics = WinUiMetrics::default();
    let menu_key = format!("{key}-overflow-menu");
    let leading_lanes = commands
        .iter()
        .map(command_leading_lanes)
        .max()
        .unwrap_or(0);
    let mut entries = col().key(format!("{menu_key}-items")).w_full();
    for (index, item) in commands.into_iter().enumerate() {
        entries.push_child(overflow_entry(
            item,
            &menu_key,
            index,
            theme,
            dismiss.clone(),
            close_on_invoke,
            leading_lanes,
        ));
    }

    // CommandBarOverflowPresenterBorderBrush is SystemControlTransientBorderBrush
    // (#000000 at 36% opacity), not SurfaceStrokeColorFlyout like MenuFlyoutPresenter.
    // `role("menu")` + `focus_group` give WinUI's wrapping Up/Down/Home/End/typeahead
    // item navigation; `escape_dismiss` adds Escape-to-close and lets surface chrome
    // take focus so the keys still have a receiver.
    let surface = surface_flyout(theme)
        .key(menu_key)
        .role("menu")
        .transition(flyout_transition(Side::Bottom))
        .hit()
        .border(1.0, Color::BLACK.alpha(0.36))
        .min_w(160.0)
        .max_w(metrics.flyout_max_width)
        .max_h(metrics.flyout_max_height)
        .py(2.0)
        .child(entries);
    escape_dismiss(surface, dismiss).focus_group()
}

/// Horizontal WinUI 3 `CommandBar`.
///
/// The bar uses compact 48 px height (`AppBarThemeCompactHeight`; the WinUI 1.8
/// generic.xaml root dictionary overrides the 40 px theme-dictionary value, and
/// only `MediaTransportControls` re-overrides it back to 40 locally). Optional
/// custom content is left-aligned, primary commands
/// are right-aligned after it, and a 40 x 36 px ellipsis button appears whenever secondary
/// commands exist or `.max_visible_primary(...)` spills primary commands into overflow. Overflow
/// projection is controlled by application state through `.overflow_open(...)`; when true the
/// menu is mounted into the supplied [`OverlayLayer`] with transparent light-dismiss and
/// room-aware anchored placement.
pub struct CommandBar<S: 'static> {
    theme: WinUiTheme,
    key: String,
    primary_commands: Vec<CommandBarItem<S>>,
    secondary_commands: Vec<CommandBarItem<S>>,
    content: Option<El>,
    default_label_position: LabelPosition,
    max_visible_primary: usize,
    overflow_open: bool,
    close_on_invoke: bool,
    on_overflow_toggle: Option<MenuAction<S>>,
    on_overflow_dismiss: Option<MenuAction<S>>,
}

impl<S: 'static> CommandBar<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-command-bar".into(),
            primary_commands: Vec::new(),
            secondary_commands: Vec::new(),
            content: None,
            default_label_position: LabelPosition::Right,
            max_visible_primary: usize::MAX,
            overflow_open: false,
            close_on_invoke: true,
            on_overflow_toggle: None,
            on_overflow_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn content(mut self, content: El) -> Self {
        self.content = Some(content);
        self
    }

    pub fn primary_commands(mut self, commands: Vec<CommandBarItem<S>>) -> Self {
        self.primary_commands = commands;
        self
    }

    pub fn primary_command(mut self, command: CommandBarItem<S>) -> Self {
        self.primary_commands.push(command);
        self
    }

    pub fn secondary_commands(mut self, commands: Vec<CommandBarItem<S>>) -> Self {
        self.secondary_commands = commands;
        self
    }

    pub fn secondary_command(mut self, command: CommandBarItem<S>) -> Self {
        self.secondary_commands.push(command);
        self
    }

    pub fn default_label_position(mut self, position: LabelPosition) -> Self {
        self.default_label_position = position;
        self
    }

    /// Maximum number of primary command slots shown directly in the bar. Any remaining primary
    /// commands spill, in order, into the overflow menu above the secondary commands. The
    /// default is effectively unlimited, preserving the classic application-controlled layout.
    pub fn max_visible_primary(mut self, max: usize) -> Self {
        self.max_visible_primary = max;
        self
    }

    pub fn overflow_open(mut self, open: bool) -> Self {
        self.overflow_open = open;
        self
    }

    pub fn close_on_invoke(mut self, close: bool) -> Self {
        self.close_on_invoke = close;
        self
    }

    pub fn on_overflow_toggle(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_overflow_toggle = Some(Rc::new(callback));
        self
    }

    pub fn on_overflow_dismiss(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_overflow_dismiss = Some(Rc::new(callback));
        self
    }

    pub fn build(self, overlays: &mut OverlayLayer) -> El {
        let Self {
            theme,
            key,
            primary_commands,
            secondary_commands,
            content,
            default_label_position,
            max_visible_primary,
            overflow_open,
            close_on_invoke,
            on_overflow_toggle,
            on_overflow_dismiss,
        } = self;

        let mut primary_commands = primary_commands;
        let visible_primary = max_visible_primary.min(primary_commands.len());
        let overflowed_primary = primary_commands.split_off(visible_primary);
        let has_overflow = !overflowed_primary.is_empty() || !secondary_commands.is_empty();

        // The overflow projection is assembled whether or not the menu is open so the
        // ellipsis button's arrow keys can name its first/last enabled entries.
        let mut overflow_commands = overflowed_primary;
        if !overflow_commands.is_empty()
            && !secondary_commands.is_empty()
            && !matches!(overflow_commands.last(), Some(CommandBarItem::Separator))
            && !matches!(secondary_commands.first(), Some(CommandBarItem::Separator))
        {
            overflow_commands.push(CommandBarItem::Separator);
        }
        overflow_commands.extend(secondary_commands);
        let overflow_menu_key = format!("{key}-overflow-menu");
        let overflow_edge = |last: bool| -> Option<String> {
            let entry = if last {
                overflow_commands
                    .iter()
                    .rev()
                    .find(|c| command_focusable(c).is_some_and(|(_, disabled)| !disabled))
            } else {
                overflow_commands
                    .iter()
                    .find(|c| command_focusable(c).is_some_and(|(_, disabled)| !disabled))
            }?;
            let (entry_key, _) = command_focusable(entry)?;
            Some(format!("{overflow_menu_key}-{entry_key}"))
        };
        let overflow_first = overflow_edge(false);
        let overflow_last = overflow_edge(true);

        let mut bar = row()
            .key(key.clone())
            .role("toolbar")
            .w_full()
            .min_h(48.0)
            .center_y();

        if let Some(content) = content {
            bar.push_child(content);
        }
        bar.push_child(spacer());

        for (index, command) in primary_commands.into_iter().enumerate() {
            bar.push_child(build_primary_item(
                command,
                &theme,
                default_label_position,
                format!("{key}-separator-{index}"),
                None,
                false,
            ));
        }

        let overflow_key = format!("{key}-overflow-button");
        if has_overflow {
            let mut button = AppBarButton::<S>::new(
                overflow_key.clone(),
                IconSource::Fluent(FluentIcon::More),
                "More commands",
            )
            .label_position(LabelPosition::Collapsed);
            if overflow_open {
                button = button.state(ControlState::Hover);
            }
            // `on_press_tx` (not `on_press`) so a keyboard press can move focus into the
            // freshly opened overflow menu; pointer presses keep focus on the button.
            let was_open = overflow_open;
            let first_press = overflow_first.clone();
            let first_item = overflow_first;
            let last_item = overflow_last;
            let toggle_press = on_overflow_toggle.clone();
            let toggle_key = on_overflow_toggle.clone();
            let dismiss_key = on_overflow_dismiss
                .clone()
                .or_else(|| on_overflow_toggle.clone());
            let button_el = button
                .build(&theme)
                .h(48.0)
                .expanded(overflow_open)
                .controls(format!("{key}-overflow-menu"))
                .on_press_tx(move |s: &mut S, tx: &mut Tx| {
                    if let Some(callback) = &toggle_press {
                        callback(s);
                    }
                    if !was_open && tx.by_keys() {
                        if let Some(item) = &first_press {
                            tx.focus_when_shown(item.clone(), true);
                        }
                    }
                })
                .on_key(move |s: &mut S, ev: &KeyEvent, tx: &mut Tx| {
                    match ev.key {
                        // Down/Up open the overflow (or re-highlight its first/last item).
                        Key::Down | Key::Up => {
                            if ev.mods != Mods::default() {
                                return false;
                            }
                            let item = if ev.key == Key::Down {
                                &first_item
                            } else {
                                &last_item
                            };
                            if was_open {
                                if let Some(key) = item {
                                    tx.focus_when_shown(key.clone(), true);
                                }
                                return true;
                            }
                            if let Some(callback) = &toggle_key {
                                callback(s);
                                if let Some(key) = item {
                                    tx.focus_when_shown(key.clone(), true);
                                }
                            }
                            true
                        }
                        Key::Escape => {
                            if was_open
                                && super::escape_pressed(ev, tx)
                                && let Some(dismiss) = &dismiss_key
                            {
                                dismiss(s);
                                return true;
                            }
                            false
                        }
                        _ => false,
                    }
                });
            bar.push_child(button_el);
        }

        if overflow_open && has_overflow {
            let dismiss = on_overflow_dismiss
                .clone()
                .or_else(|| on_overflow_toggle.clone());
            overlays.push(light_dismiss_layer(
                format!("{key}-overflow-light-dismiss"),
                dismiss.clone(),
            ));
            let surface =
                overflow_menu_surface(&key, overflow_commands, &theme, dismiss, close_on_invoke);
            // `focus_return` hands focus back to the ellipsis button whenever the
            // overflow menu unmounts while focus is inside it.
            overlays.push(
                surface
                    .anchored_fit(overflow_key.clone(), Side::Bottom, Align::End, 4.0)
                    .focus_return(overflow_key),
            );
        }

        bar
    }

    pub fn el(self, overlays: &mut OverlayLayer) -> El {
        self.build(overlays)
    }
}

/// Floating WinUI 3 `CommandBarFlyout` contextual mini-toolbar.
///
/// Primary commands are projected as compact icon-only app-bar buttons. When secondary commands
/// exist an ellipsis expansion button is appended; `.expanded(true)` adds the secondary commands
/// as a vertical menu beneath a 1 px divider in the same acrylic flyout surface.
pub struct CommandBarFlyout<S: 'static> {
    theme: WinUiTheme,
    key: String,
    primary_commands: Vec<CommandBarItem<S>>,
    secondary_commands: Vec<CommandBarItem<S>>,
    expanded: bool,
    side: Side,
    align: Align,
    gap: f32,
    light_dismiss: bool,
    close_on_invoke: bool,
    on_expand_toggle: Option<MenuAction<S>>,
    on_dismiss: Option<MenuAction<S>>,
}

impl<S: 'static> CommandBarFlyout<S> {
    pub fn new(theme: WinUiTheme) -> Self {
        Self {
            theme,
            key: "winui-command-bar-flyout".into(),
            primary_commands: Vec::new(),
            secondary_commands: Vec::new(),
            expanded: false,
            side: Side::Top,
            align: Align::Center,
            gap: 4.0,
            light_dismiss: true,
            close_on_invoke: true,
            on_expand_toggle: None,
            on_dismiss: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = key.into();
        self
    }

    pub fn primary_commands(mut self, commands: Vec<CommandBarItem<S>>) -> Self {
        self.primary_commands = commands;
        self
    }

    pub fn primary_command(mut self, command: CommandBarItem<S>) -> Self {
        self.primary_commands.push(command);
        self
    }

    pub fn secondary_commands(mut self, commands: Vec<CommandBarItem<S>>) -> Self {
        self.secondary_commands = commands;
        self
    }

    pub fn secondary_command(mut self, command: CommandBarItem<S>) -> Self {
        self.secondary_commands.push(command);
        self
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    pub fn placement(mut self, side: Side, align: Align) -> Self {
        self.side = side;
        self.align = align;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn light_dismiss(mut self, enabled: bool) -> Self {
        self.light_dismiss = enabled;
        self
    }

    pub fn close_on_invoke(mut self, close: bool) -> Self {
        self.close_on_invoke = close;
        self
    }

    pub fn on_expand_toggle(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_expand_toggle = Some(Rc::new(callback));
        self
    }

    pub fn on_dismiss(mut self, callback: impl Fn(&mut S) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(callback));
        self
    }

    /// Builds the unpositioned contextual-toolbar surface for inline gallery previews.
    pub fn build_surface(self) -> El {
        let Self {
            theme,
            key,
            primary_commands,
            secondary_commands,
            expanded,
            side,
            close_on_invoke,
            on_expand_toggle,
            on_dismiss,
            ..
        } = self;

        let has_secondary = !secondary_commands.is_empty();
        let dismiss = on_dismiss;
        let mut primary = row()
            .key(format!("{key}-primary"))
            .center_y()
            .mx(4.0)
            .role("toolbar");
        for (index, command) in primary_commands.into_iter().enumerate() {
            primary.push_child(build_primary_item(
                command,
                &theme,
                LabelPosition::Collapsed,
                format!("{key}-separator-{index}"),
                dismiss.clone(),
                close_on_invoke,
            ));
        }

        if has_secondary {
            primary.push_child(spacer());
            let expand_key = format!("{key}-expand-button");
            let mut expand = AppBarButton::<S>::new(
                expand_key,
                IconSource::Fluent(FluentIcon::More),
                "More commands",
            )
            .label_position(LabelPosition::Collapsed);
            if expanded {
                expand = expand.state(ControlState::Hover);
            }
            if let Some(callback) = on_expand_toggle {
                expand = expand.on_press(move |s: &mut S| callback(s));
            }
            primary.push_child(
                expand
                    .build(&theme)
                    .expanded(expanded)
                    .controls(format!("{key}-secondary")),
            );
        }

        let mut content = col().key(format!("{key}-content")).w_fit();
        content.push_child(primary);
        if expanded && has_secondary {
            content.push_child(
                rune::el()
                    .key(format!("{key}-secondary-divider"))
                    .role("separator")
                    .h(1.0)
                    .w_full()
                    .my(4.0)
                    .fill(theme.colors.divider_stroke_default),
            );
            let menu_key = format!("{key}-secondary");
            let leading_lanes = secondary_commands
                .iter()
                .map(command_leading_lanes)
                .max()
                .unwrap_or(0);
            let mut secondary_list = col()
                .key(format!("{menu_key}-items"))
                .w_full()
                .role("menu")
                .focus_group()
                .transition(opacity_transition_83ms());
            for (index, command) in secondary_commands.into_iter().enumerate() {
                secondary_list.push_child(overflow_entry(
                    command,
                    &menu_key,
                    index,
                    &theme,
                    dismiss.clone(),
                    close_on_invoke,
                    leading_lanes,
                ));
            }
            content.push_child(secondary_list);
        }

        let surface = surface_flyout(&theme)
            .key(key)
            .role("toolbar")
            .transition(flyout_transition(side))
            .hit()
            .py(2.0)
            .child(content);
        escape_dismiss(surface, dismiss)
    }

    /// Mounts transparent light-dismiss and the flyout anchored to `anchor_key`.
    pub fn mount(self, anchor_key: impl Into<String>, overlays: &mut OverlayLayer) {
        let key = self.key.clone();
        let side = self.side;
        let align = self.align;
        let gap = self.gap;
        let light_dismiss = self.light_dismiss;
        let on_dismiss = self.on_dismiss.clone();
        let surface = self.build_surface();

        if light_dismiss {
            overlays.push(light_dismiss_layer(
                format!("{key}-light-dismiss"),
                on_dismiss,
            ));
        }
        overlays.push(surface.anchored_fit(anchor_key.into(), side, align, gap));
    }
}
