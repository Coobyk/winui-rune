use winui_rune::controls;
use winui_rune::prelude::*;
use winui_rune::rune::{Pixels, TextEdit};

thread_local! {
    static SYSTEM_DARK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

pub fn set_system_dark(dark: bool) {
    SYSTEM_DARK.with(|value| value.set(dark));
}

fn system_dark() -> bool {
    SYSTEM_DARK.with(std::cell::Cell::get)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Page {
    #[default]
    Home,
    BasicInput,
    Text,
    Navigation,
    Dialogs,
    Status,
    Collections,
    DateTime,
    Menus,
    Layout,
    Media,
    DesignIcons,
    Settings,
}

impl Page {
    pub const NAVIGATION: &'static [Page] = &[
        Page::Home,
        Page::BasicInput,
        Page::Text,
        Page::Navigation,
        Page::Dialogs,
        Page::Status,
        Page::Collections,
        Page::DateTime,
        Page::Menus,
        Page::Layout,
        Page::Media,
        Page::DesignIcons,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Page::Home => "home",
            Page::BasicInput => "basic-input",
            Page::Text => "text",
            Page::Navigation => "navigation",
            Page::Dialogs => "dialogs",
            Page::Status => "status",
            Page::Collections => "collections",
            Page::DateTime => "datetime",
            Page::Menus => "menus",
            Page::Layout => "layout",
            Page::Media => "media",
            Page::DesignIcons => "design-icons",
            Page::Settings => "settings",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Page::Home => "Home",
            Page::BasicInput => "Basic input",
            Page::Text => "Text",
            Page::Navigation => "Navigation",
            Page::Dialogs => "Dialogs & flyouts",
            Page::Status => "Status & info",
            Page::Collections => "Collections",
            Page::DateTime => "Date & time",
            Page::Menus => "Menus & toolbars",
            Page::Layout => "Layout & scrolling",
            Page::Media => "Media & icons",
            Page::DesignIcons => "Design & Fluent icons",
            Page::Settings => "Settings",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Page::Home => "A Windows 11 Fluent showcase rendered entirely by Rune",
            Page::BasicInput => "Buttons, selection controls, sliders, pickers, and ComboBox",
            Page::Text => "The complete WinUI type ramp and textual input controls",
            Page::Navigation => "NavigationView, tabs, breadcrumbs, selectors, pivots, and pips",
            Page::Dialogs => "Modal dialogs, flyouts, menus, teaching tips, tooltips, and popups",
            Page::Status => "InfoBars, badges, progress, rings, and identity",
            Page::Collections => "List, grid, tree, flip, repeater, items, and data collections",
            Page::DateTime => "Calendar, date, and time picking surfaces",
            Page::Menus => "Menu bars, command bars, flyout toolbars, and swipe actions",
            Page::Layout => "Expanders, settings surfaces, split views, scrolling, and panels",
            Page::Media => "Vector icons, images, media transport, and web hosting chrome",
            Page::DesignIcons => "Every bundled Fluent vector icon plus live design tokens",
            Page::Settings => "Personalize theme, accent color, backdrop, chrome, and type",
        }
    }

    pub const fn icon(self) -> FluentIcon {
        match self {
            Page::Home => FluentIcon::Home,
            Page::BasicInput => FluentIcon::CheckboxComposite,
            Page::Text => FluentIcon::TextField,
            Page::Navigation => FluentIcon::Navigation,
            Page::Dialogs => FluentIcon::Message,
            Page::Status => FluentIcon::Info,
            Page::Collections => FluentIcon::ViewAll,
            Page::DateTime => FluentIcon::Calendar,
            Page::Menus => FluentIcon::Menu,
            Page::Layout => FluentIcon::ScrollMode,
            Page::Media => FluentIcon::Photo,
            Page::DesignIcons => FluentIcon::Design,
            Page::Settings => FluentIcon::Settings,
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::NAVIGATION
            .iter()
            .copied()
            .chain(std::iter::once(Page::Settings))
            .find(|page| page.id() == id)
    }

    pub fn from_search(text: &str) -> Option<Self> {
        let query = text.trim().to_ascii_lowercase();
        if query.is_empty() {
            return None;
        }
        Self::NAVIGATION
            .iter()
            .copied()
            .chain(std::iter::once(Page::Settings))
            .find(|page| {
                page.title().to_ascii_lowercase().contains(&query)
                    || page.id().replace('-', " ").contains(&query)
            })
    }

    pub fn from_title(title: &str) -> Option<Self> {
        Self::NAVIGATION
            .iter()
            .copied()
            .chain(std::iter::once(Page::Settings))
            .find(|page| page.title() == title)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NorthStarScene {
    BasicInput,
    TextInputs,
    NavigationStatus,
    CollectionsLayout,
}

pub struct NorthStarBasicInputState {
    pub toggle_checked: bool,
    pub language_toggle_checked: bool,
    pub check_unchecked: controls::basic_input::CheckState,
    pub check_checked: controls::basic_input::CheckState,
    pub check_indeterminate: controls::basic_input::CheckState,
    pub radio_selection: String,
    pub switch_off_value: bool,
    pub switch_on_value: bool,
    pub slider_value: f32,
    pub combo_open: bool,
    pub combo_selected: Option<usize>,
    pub rating: Option<f32>,
    pub dropdown_open: bool,
    pub split_dropdown_open: bool,
}

impl Default for NorthStarBasicInputState {
    fn default() -> Self {
        Self {
            toggle_checked: true,
            language_toggle_checked: true,
            check_unchecked: controls::basic_input::CheckState::Unchecked,
            check_checked: controls::basic_input::CheckState::Checked,
            check_indeterminate: controls::basic_input::CheckState::Indeterminate,
            radio_selection: "on".into(),
            switch_off_value: false,
            switch_on_value: true,
            slider_value: 60.0,
            combo_open: false,
            combo_selected: Some(0),
            rating: Some(3.0),
            dropdown_open: false,
            split_dropdown_open: false,
        }
    }
}

pub struct NorthStarTextInputsState {
    pub placeholder: TextEdit,
    pub filled: TextEdit,
    pub multiline: TextEdit,
    pub focus_target: TextEdit,
    pub description: TextEdit,
    pub password: TextEdit,
    pub password_revealed: bool,
    pub number: controls::text::NumberBoxState,
    pub suggest: TextEdit,
    pub suggest_open: bool,
    pub suggest_highlight: Option<usize>,
}

impl Default for NorthStarTextInputsState {
    fn default() -> Self {
        Self {
            placeholder: TextEdit::new(""),
            filled: TextEdit::new("WinUI 3 text input"),
            multiline: TextEdit::new("First line\nSecond line"),
            focus_target: TextEdit::new(""),
            description: TextEdit::new(""),
            password: TextEdit::new("correct horse battery staple"),
            password_revealed: false,
            number: controls::text::NumberBoxState::new(42.0),
            suggest: TextEdit::new("But"),
            suggest_open: false,
            suggest_highlight: None,
        }
    }
}

pub struct NorthStarNavigationStatusState {
    pub search_edit: TextEdit,
    pub embedded_selected: String,
    pub embedded_pane_open: bool,
    pub tab_selected: String,
    pub closed_tabs: Vec<String>,
    pub breadcrumb_items: Vec<String>,
    pub selector_selected: String,
    pub pips_page: usize,
}

impl Default for NorthStarNavigationStatusState {
    fn default() -> Self {
        Self {
            search_edit: TextEdit::new(""),
            embedded_selected: "home".into(),
            embedded_pane_open: true,
            tab_selected: "overview".into(),
            closed_tabs: Vec::new(),
            breadcrumb_items: vec![
                "Home".into(),
                "Library".into(),
                "WinUI".into(),
                "Controls".into(),
            ],
            selector_selected: "recent".into(),
            pips_page: 2,
        }
    }
}

fn select_tree_node(nodes: &mut [controls::collections::TreeNode], id: &str) {
    for node in nodes {
        node.selected = node.id == id;
        select_tree_node(&mut node.children, id);
    }
}

fn toggle_tree_node(nodes: &mut [controls::collections::TreeNode], id: &str) -> bool {
    for node in nodes {
        if node.id == id {
            node.expanded = !node.expanded;
            return true;
        }
        if toggle_tree_node(&mut node.children, id) {
            return true;
        }
    }
    false
}

pub struct NorthStarCollectionsLayoutState {
    pub list_selected: String,
    pub tree_nodes: Vec<controls::collections::TreeNode>,
    pub command_overflow_open: bool,
    pub calendar_year: i32,
    pub calendar_month: u8,
    pub calendar_selected: Option<controls::datetime::WinUiDate>,
    pub color: controls::basic_input::ColorPickerState,
    pub collapsed_expander_open: bool,
    pub expanded_expander_open: bool,
    pub date_open: bool,
    pub date: Option<controls::datetime::WinUiDate>,
    pub pending_date: Option<controls::datetime::WinUiDate>,
    pub time_open: bool,
    pub time: Option<controls::datetime::WinUiTime>,
    pub pending_time: Option<controls::datetime::WinUiTime>,
    pub menu_rating_checked: bool,
    pub menu_match_checked: bool,
    pub menu_distance_checked: bool,
    pub dialog_visible: bool,
    pub tip_visible: bool,
}

impl NorthStarCollectionsLayoutState {
    pub fn select_tree_node(&mut self, id: &str) {
        select_tree_node(&mut self.tree_nodes, id);
    }

    pub fn toggle_tree_node(&mut self, id: &str) {
        toggle_tree_node(&mut self.tree_nodes, id);
    }
}

impl Default for NorthStarCollectionsLayoutState {
    fn default() -> Self {
        let date = controls::datetime::WinUiDate::new(2026, 11, 30);
        Self {
            list_selected: "selected".into(),
            tree_nodes: vec![
                controls::collections::TreeNode::branch(
                    "work",
                    "Work Documents",
                    vec![
                        controls::collections::TreeNode::new("spec", "XYZ Functional Spec"),
                        controls::collections::TreeNode::new("schedule", "Feature Schedule"),
                    ],
                )
                .expanded(true),
                controls::collections::TreeNode::branch(
                    "personal",
                    "Personal Documents",
                    vec![
                        controls::collections::TreeNode::branch(
                            "home",
                            "Home Remodel",
                            vec![
                                controls::collections::TreeNode::new(
                                    "contractor",
                                    "Contractor Contact Info",
                                ),
                                controls::collections::TreeNode::new(
                                    "paint",
                                    "Paint Color Scheme",
                                ),
                            ],
                        )
                        .expanded(true),
                    ],
                )
                .expanded(true),
            ],
            command_overflow_open: false,
            calendar_year: 2026,
            calendar_month: 11,
            calendar_selected: Some(date),
            color: controls::basic_input::ColorPickerState::new(0.0, 0.0, 1.0, 1.0),
            collapsed_expander_open: false,
            expanded_expander_open: true,
            date_open: false,
            date: Some(date),
            pending_date: None,
            time_open: false,
            time: Some(controls::datetime::WinUiTime::new(19, 5)),
            pending_time: None,
            menu_rating_checked: true,
            menu_match_checked: false,
            menu_distance_checked: false,
            dialog_visible: true,
            tip_visible: true,
        }
    }
}

#[derive(Default)]
pub struct NorthStarState {
    pub basic_input: NorthStarBasicInputState,
    pub text_inputs: NorthStarTextInputsState,
    pub navigation_status: NorthStarNavigationStatusState,
    pub collections_layout: NorthStarCollectionsLayoutState,
}

pub struct ShellState {
    pub nav_pane_open: bool,
    pub maximized: bool,
    pub minimize_requested: bool,
    pub maximize_requested: bool,
    pub close_requested: bool,
    pub search_edit: TextEdit,
    pub search_open: bool,
    pub search_highlight: Option<usize>,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            nav_pane_open: true,
            maximized: false,
            minimize_requested: false,
            maximize_requested: false,
            close_requested: false,
            search_edit: TextEdit::new(""),
            search_open: false,
            search_highlight: None,
        }
    }
}

pub struct BasicInputPageState {
    pub clicks: usize,
    pub toggle_checked: bool,
    pub split_checked: bool,
    pub check_checked: bool,
    pub radio_selection: String,
    pub switch_on: bool,
    pub slider_value: f32,
    pub vertical_slider_value: f32,
    pub combo_open: bool,
    pub combo_selected: Option<usize>,
    pub rating: Option<f32>,
    pub color: controls::basic_input::ColorPickerState,
}

impl Default for BasicInputPageState {
    fn default() -> Self {
        Self {
            clicks: 0,
            toggle_checked: true,
            split_checked: true,
            check_checked: true,
            radio_selection: "radio-b".into(),
            switch_on: true,
            slider_value: 64.0,
            vertical_slider_value: 36.0,
            combo_open: false,
            combo_selected: Some(1),
            rating: Some(3.5),
            color: controls::basic_input::ColorPickerState::new(210.0, 0.78, 0.95, 1.0),
        }
    }
}

pub struct TextPageState {
    pub single_line: TextEdit,
    pub filled: TextEdit,
    pub multiline: TextEdit,
    pub password: TextEdit,
    pub password_revealed: bool,
    pub number: controls::text::NumberBoxState,
    pub compact_number: controls::text::NumberBoxState,
    pub compact_popup_open: bool,
    pub suggest: TextEdit,
    pub suggest_open: bool,
    pub suggest_highlight: Option<usize>,
    pub rich_edit: TextEdit,
}

impl Default for TextPageState {
    fn default() -> Self {
        Self {
            single_line: TextEdit::new(""),
            filled: TextEdit::new("WinUI 3 text input"),
            multiline: TextEdit::new("First line\nSecond line"),
            password: TextEdit::new("correct horse battery staple"),
            password_revealed: false,
            number: controls::text::NumberBoxState::new(42.0),
            compact_number: controls::text::NumberBoxState::new(8.0),
            compact_popup_open: false,
            suggest: TextEdit::new("But"),
            suggest_open: true,
            suggest_highlight: Some(0),
            rich_edit: TextEdit::new("Compose rich notes with Fluent chrome."),
        }
    }
}

pub struct NavigationPageState {
    pub embedded_selected: String,
    pub embedded_pane_open: bool,
    pub embedded_mode: controls::navigation::PaneDisplayMode,
    pub tab_selected: String,
    pub extra_tabs: usize,
    pub closed_tabs: Vec<String>,
    pub selector_selected: String,
    pub pivot_selected: String,
    pub pips_page: usize,
}

impl NavigationPageState {
    pub fn new() -> Self {
        Self {
            embedded_selected: "home".into(),
            embedded_pane_open: true,
            embedded_mode: controls::navigation::PaneDisplayMode::Left,
            tab_selected: "overview".into(),
            extra_tabs: 0,
            closed_tabs: Vec::new(),
            selector_selected: "recent".into(),
            pivot_selected: "one".into(),
            pips_page: 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogSurface {
    ContentDialog,
    Flyout,
    MenuFlyout,
    TeachingTip,
    Tooltip,
    Popup,
}

#[derive(Default)]
pub struct DialogsPageState {
    pub dialog_open: bool,
    pub flyout_open: bool,
    pub menu_open: bool,
    pub tip_open: bool,
    pub tooltip_open: bool,
    pub popup_open: bool,
    pub last_action: String,
}

impl DialogsPageState {
    pub fn open_only(&mut self, surface: DialogSurface) {
        self.dialog_open = surface == DialogSurface::ContentDialog;
        self.flyout_open = surface == DialogSurface::Flyout;
        self.menu_open = surface == DialogSurface::MenuFlyout;
        self.tip_open = surface == DialogSurface::TeachingTip;
        self.tooltip_open = surface == DialogSurface::Tooltip;
        self.popup_open = surface == DialogSurface::Popup;
    }

    pub fn any_open(&self) -> bool {
        self.dialog_open
            || self.flyout_open
            || self.menu_open
            || self.tip_open
            || self.tooltip_open
            || self.popup_open
    }

    pub fn dismiss_all(&mut self) -> bool {
        let was_open = self.any_open();
        self.dialog_open = false;
        self.flyout_open = false;
        self.menu_open = false;
        self.tip_open = false;
        self.tooltip_open = false;
        self.popup_open = false;
        was_open
    }
}

pub struct StatusPageState {
    pub info_open: [bool; 4],
    pub progress: f32,
    pub indeterminate_phase: f32,
}

impl Default for StatusPageState {
    fn default() -> Self {
        Self {
            info_open: [true; 4],
            progress: 0.64,
            indeterminate_phase: 0.0,
        }
    }
}

pub struct CollectionsPageState {
    pub list_selected: String,
    pub list_multi: Vec<String>,
    pub grid_selected: String,
    pub tree_expanded: bool,
    pub tree_selected: String,
    pub flip_selected: usize,
    pub items_selected: String,
    pub data_selected: String,
    pub data_sort_column: Option<String>,
    pub data_sort_direction: controls::collections::SortDirection,
}

impl CollectionsPageState {
    pub fn new() -> Self {
        Self {
            list_selected: "selected".into(),
            list_multi: vec!["archive".into()],
            grid_selected: "one".into(),
            tree_expanded: true,
            tree_selected: "work".into(),
            flip_selected: 0,
            items_selected: "alpha".into(),
            data_selected: "beta".into(),
            data_sort_column: Some("name".into()),
            data_sort_direction: controls::collections::SortDirection::Ascending,
        }
    }
}

#[derive(Default)]
pub struct DateTimePageState {
    pub calendar_year: i32,
    pub calendar_month: u8,
    pub calendar_selected: Option<controls::datetime::WinUiDate>,
    pub calendar_picker_open: bool,
    pub date_picker_open: bool,
    pub date: Option<controls::datetime::WinUiDate>,
    pub pending_date: Option<controls::datetime::WinUiDate>,
    pub time_picker_open: bool,
    pub time: Option<controls::datetime::WinUiTime>,
    pub pending_time: Option<controls::datetime::WinUiTime>,
}

impl DateTimePageState {
    pub fn new() -> Self {
        Self {
            calendar_year: 2026,
            calendar_month: 11,
            calendar_selected: Some(controls::datetime::WinUiDate::new(2026, 11, 30)),
            calendar_picker_open: false,
            date_picker_open: false,
            date: Some(controls::datetime::WinUiDate::new(2026, 11, 30)),
            pending_date: None,
            time_picker_open: false,
            time: Some(controls::datetime::WinUiTime::new(19, 5)),
            pending_time: None,
        }
    }
}

#[derive(Default)]
pub struct MenusPageState {
    pub menu_open: Option<usize>,
    pub command_overflow_open: bool,
    pub command_flyout_open: bool,
    pub swipe_revealed: Option<controls::menus::SwipeSide>,
    pub last_action: String,
    pub appbar_checked: bool,
}

pub struct LayoutPageState {
    pub expander_open: bool,
    pub up_expander_open: bool,
    pub settings_expander_open: bool,
    pub split_open: bool,
    pub split_mode: controls::layout::SplitViewDisplayMode,
    pub scroll_value: f32,
}

impl LayoutPageState {
    pub fn new() -> Self {
        Self {
            expander_open: true,
            up_expander_open: true,
            settings_expander_open: true,
            split_open: true,
            split_mode: controls::layout::SplitViewDisplayMode::Inline,
            scroll_value: 0.3,
        }
    }
}

pub struct MediaPageState {
    pub playing: bool,
    pub elapsed: f32,
    pub volume: f32,
    pub muted: bool,
    pub animated_active: bool,
    pub duration: f32,
    pub pixels: Pixels,
}

impl Default for MediaPageState {
    fn default() -> Self {
        let pixels = Pixels::new();
        let mut rgba = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                rgba.extend_from_slice(&[(x * 32) as u8, 96 + (y * 16) as u8, 220, 255]);
            }
        }
        pixels.set(8, 8, rgba);
        Self {
            playing: true,
            elapsed: 65.0,
            volume: 0.6,
            muted: false,
            animated_active: false,
            duration: 180.0,
            pixels,
        }
    }
}

pub struct DesignIconsPageState {
    pub search: TextEdit,
    pub selected_icon: Option<FluentIcon>,
}

impl Default for DesignIconsPageState {
    fn default() -> Self {
        Self {
            search: TextEdit::new(""),
            selected_icon: Some(FluentIcon::Sparkle),
        }
    }
}

pub struct SettingsPageState {
    pub custom_accent: controls::basic_input::ColorPickerState,
}

impl Default for SettingsPageState {
    fn default() -> Self {
        Self {
            custom_accent: controls::basic_input::ColorPickerState::new(210.0, 0.75, 0.9, 1.0),
        }
    }
}

pub struct State {
    pub page: Page,
    pub northstar: Option<NorthStarScene>,
    pub northstar_state: NorthStarState,
    pub theme_mode: ThemeMode,
    pub theme_user_set: bool,
    pub accent: AccentPalette,
    pub backdrop: BackdropMaterial,
    pub chrome_style: ChromeStyle,
    pub font_preference: FontPreference,
    pub shell: ShellState,
    pub basic_input: BasicInputPageState,
    pub text_input: TextPageState,
    pub navigation: NavigationPageState,
    pub dialogs: DialogsPageState,
    pub status: StatusPageState,
    pub collections: CollectionsPageState,
    pub datetime: DateTimePageState,
    pub menus: MenusPageState,
    pub layout: LayoutPageState,
    pub media: MediaPageState,
    pub design_icons: DesignIconsPageState,
    pub settings: SettingsPageState,
}

impl Default for State {
    fn default() -> Self {
        Self {
            page: Page::Home,
            northstar: None,
            northstar_state: NorthStarState::default(),
            theme_mode: ThemeMode::Dark,
            theme_user_set: false,
            accent: AccentPalette::WINDOWS_BLUE,
            backdrop: BackdropMaterial::Mica,
            chrome_style: ChromeStyle::Windows11,
            font_preference: FontPreference::Medeo,
            shell: ShellState::default(),
            basic_input: BasicInputPageState::default(),
            text_input: TextPageState::default(),
            navigation: NavigationPageState::new(),
            dialogs: DialogsPageState::default(),
            status: StatusPageState::default(),
            collections: CollectionsPageState::new(),
            datetime: DateTimePageState::new(),
            menus: MenusPageState::default(),
            layout: LayoutPageState::new(),
            media: MediaPageState::default(),
            design_icons: DesignIconsPageState::default(),
            settings: SettingsPageState::default(),
        }
    }
}

impl State {
    pub fn effective_theme_mode(&self) -> ThemeMode {
        if self.theme_user_set {
            self.theme_mode
        } else if system_dark() {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    }

    pub fn theme(&self) -> WinUiTheme {
        WinUiTheme::new(self.effective_theme_mode(), self.accent).with_fonts(self.font_preference)
    }

    pub fn typeface(&self) -> WinUiType {
        WinUiType::new(self.font_preference)
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        self.theme_user_set = true;
        self.theme_mode = mode;
    }

    pub fn cycle_theme(&mut self) {
        self.theme_user_set = true;
        self.theme_mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::HighContrast(HighContrastScheme::Aquatic),
            ThemeMode::HighContrast(_) => ThemeMode::Light,
        };
    }

    pub fn reset_for_northstar(&mut self, scene: NorthStarScene) {
        self.northstar = Some(scene);
        self.northstar_state = NorthStarState::default();
        self.theme_mode = ThemeMode::Dark;
        self.theme_user_set = false;
        self.accent = AccentPalette::WINDOWS_BLUE;
        self.backdrop = BackdropMaterial::Solid;
        self.font_preference = FontPreference::SegoeUi;
    }
}

pub fn theme_name(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::Light => "Light",
        ThemeMode::Dark => "Dark",
        ThemeMode::HighContrast(HighContrastScheme::Aquatic) => "High Contrast: Aquatic",
        ThemeMode::HighContrast(HighContrastScheme::Desert) => "High Contrast: Desert",
        ThemeMode::HighContrast(HighContrastScheme::Dusk) => "High Contrast: Dusk",
        ThemeMode::HighContrast(HighContrastScheme::NightSky) => "High Contrast: Night Sky",
    }
}

pub fn backdrop_name(material: BackdropMaterial) -> &'static str {
    match material {
        BackdropMaterial::Mica => "Mica",
        BackdropMaterial::MicaAlt => "Mica Alt",
        BackdropMaterial::Acrylic => "Acrylic",
        BackdropMaterial::AcrylicThin => "Acrylic Thin",
        BackdropMaterial::Solid => "Solid",
    }
}

pub fn chrome_name(style: ChromeStyle) -> &'static str {
    match style {
        ChromeStyle::Windows11 => "Windows 11",
        ChromeStyle::HostNative => "Host Native",
    }
}

pub fn font_name(preference: FontPreference) -> &'static str {
    match preference {
        FontPreference::Medeo => "Medeo Sans/Mono",
        FontPreference::SegoeUi => "Segoe UI Variable",
    }
}

pub fn accent_name(accent: AccentPalette) -> &'static str {
    if accent == AccentPalette::WINDOWS_BLUE {
        "Windows Blue"
    } else if accent == AccentPalette::TEAL {
        "Teal"
    } else if accent == AccentPalette::PURPLE {
        "Purple"
    } else if accent == AccentPalette::ROSE {
        "Rose"
    } else if accent == AccentPalette::ORANGE {
        "Orange"
    } else if accent == AccentPalette::GREEN {
        "Green"
    } else {
        "Custom"
    }
}
