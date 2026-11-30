use crate::{IconPrimitive, IconSpec};
use rune::{FillRule, LineCap};

/// A WinUI-inspired vector icon in the catalog.
///
/// The variants follow WinUI/Segoe Fluent icon naming where a corresponding system icon exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FluentIcon {
    ChromeMinimize,
    ChromeMaximize,
    ChromeRestore,
    ChromeClose,
    GlobalNavButton,
    Back,
    Forward,
    Checkmark,
    IndeterminateDash,
    ChevronUp,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUpSmall,
    ChevronDownSmall,
    ChevronLeftSmall,
    ChevronRightSmall,
    ChevronUpMed,
    ChevronDownMed,
    ChevronLeftMed,
    ChevronRightMed,
    Dismiss,
    Cancel,
    Add,
    Remove,
    More,
    MoreVertical,
    Search,
    Eye,
    EyeOff,
    CaretUp,
    CaretDown,
    CaretLeft,
    CaretRight,
    Up,
    Down,
    Left,
    Right,
    GripperBarHorizontal,
    GripperBarVertical,
    DragHandle,
    Info,
    InfoSolid,
    Completed,
    CheckCircle,
    CompletedSolid,
    Warning,
    WarningSolid,
    /// Filled triangular warning sign; unlike WarningSolid, this is not an InfoBar badge.
    WarningTriangle,
    ErrorBadge,
    ErrorBadgeSolid,
    /// Circular two-tone warning badge for severity surfaces such as InfoBar.
    StatusCircleWarningSolid,
    StatusCircleCheckmark,
    StatusCircleExclamation,
    StatusCircleInfo,
    StatusCircleErrorX,
    Alert,
    Ringer,
    Pin,
    Pinned,
    PinOff,
    Home,
    Settings,
    AllApps,
    Design,
    CheckboxComposite,
    List,
    /// Bookshelf/library glyph used by WinUI navigation surfaces.
    Library,
    Calendar,
    CalendarWeek,
    Clock,
    Message,
    ViewAll,
    Play,
    Pause,
    Stop,
    Volume,
    Mute,
    Next,
    Previous,
    FullScreen,
    /// Hamburger menu glyph. This is intentionally distinct from Navigation.
    Menu,
    Motion,
    Sparkle,
    /// Forward/navigation arrow glyph, intentionally distinct from the Menu hamburger.
    Navigation,
    ScrollUp,
    ScrollDown,
    ScrollMode,
    TextField,
    Font,
    Accessibility,
    Save,
    Copy,
    Cut,
    Paste,
    Undo,
    Redo,
    Delete,
    Edit,
    Rename,
    Refresh,
    Sync,
    Share,
    Download,
    Upload,
    OpenFile,
    Folder,
    FolderOpen,
    Document,
    Page,
    Tag,
    Filter,
    Sort,
    ZoomIn,
    ZoomOut,
    Heart,
    HeartFill,
    Star,
    Favorite,
    StarFill,
    StarHalf,
    Like,
    Dislike,
    Lock,
    Unlock,
    Link,
    OpenInNewWindow,
    Print,
    Send,
    Mail,
    Person,
    People,
    Contact,
    Color,
    Eyedropper,
    Brightness,
    QuietHours,
    Sunny,
    Contrast,
    Code,
    Help,
    Flag,
    Bookmark,
    Attach,
    Camera,
    Photo,
    Music,
    Video,
    Globe,
    Wifi,
    Bluetooth,
    Battery,
    CalendarDay,
}

impl FluentIcon {
    /// Every icon in the catalog, in stable display order.
    pub const ALL: &'static [FluentIcon] = &[
        Self::ChromeMinimize,
        Self::ChromeMaximize,
        Self::ChromeRestore,
        Self::ChromeClose,
        Self::GlobalNavButton,
        Self::Back,
        Self::Forward,
        Self::Checkmark,
        Self::IndeterminateDash,
        Self::ChevronUp,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronUpSmall,
        Self::ChevronDownSmall,
        Self::ChevronLeftSmall,
        Self::ChevronRightSmall,
        Self::ChevronUpMed,
        Self::ChevronDownMed,
        Self::ChevronLeftMed,
        Self::ChevronRightMed,
        Self::Dismiss,
        Self::Cancel,
        Self::Add,
        Self::Remove,
        Self::More,
        Self::MoreVertical,
        Self::Search,
        Self::Eye,
        Self::EyeOff,
        Self::CaretUp,
        Self::CaretDown,
        Self::CaretLeft,
        Self::CaretRight,
        Self::Up,
        Self::Down,
        Self::Left,
        Self::Right,
        Self::GripperBarHorizontal,
        Self::GripperBarVertical,
        Self::DragHandle,
        Self::Info,
        Self::InfoSolid,
        Self::Completed,
        Self::CheckCircle,
        Self::CompletedSolid,
        Self::Warning,
        Self::WarningSolid,
        Self::WarningTriangle,
        Self::ErrorBadge,
        Self::ErrorBadgeSolid,
        Self::StatusCircleWarningSolid,
        Self::StatusCircleCheckmark,
        Self::StatusCircleExclamation,
        Self::StatusCircleInfo,
        Self::StatusCircleErrorX,
        Self::Alert,
        Self::Ringer,
        Self::Pin,
        Self::Pinned,
        Self::PinOff,
        Self::Home,
        Self::Settings,
        Self::AllApps,
        Self::Design,
        Self::CheckboxComposite,
        Self::List,
        Self::Library,
        Self::Calendar,
        Self::CalendarWeek,
        Self::Clock,
        Self::Message,
        Self::ViewAll,
        Self::Play,
        Self::Pause,
        Self::Stop,
        Self::Volume,
        Self::Mute,
        Self::Next,
        Self::Previous,
        Self::FullScreen,
        Self::Menu,
        Self::Motion,
        Self::Sparkle,
        Self::Navigation,
        Self::ScrollUp,
        Self::ScrollDown,
        Self::ScrollMode,
        Self::TextField,
        Self::Font,
        Self::Accessibility,
        Self::Save,
        Self::Copy,
        Self::Cut,
        Self::Paste,
        Self::Undo,
        Self::Redo,
        Self::Delete,
        Self::Edit,
        Self::Rename,
        Self::Refresh,
        Self::Sync,
        Self::Share,
        Self::Download,
        Self::Upload,
        Self::OpenFile,
        Self::Folder,
        Self::FolderOpen,
        Self::Document,
        Self::Page,
        Self::Tag,
        Self::Filter,
        Self::Sort,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Heart,
        Self::HeartFill,
        Self::Star,
        Self::Favorite,
        Self::StarFill,
        Self::StarHalf,
        Self::Like,
        Self::Dislike,
        Self::Lock,
        Self::Unlock,
        Self::Link,
        Self::OpenInNewWindow,
        Self::Print,
        Self::Send,
        Self::Mail,
        Self::Person,
        Self::People,
        Self::Contact,
        Self::Color,
        Self::Eyedropper,
        Self::Brightness,
        Self::QuietHours,
        Self::Sunny,
        Self::Contrast,
        Self::Code,
        Self::Help,
        Self::Flag,
        Self::Bookmark,
        Self::Attach,
        Self::Camera,
        Self::Photo,
        Self::Music,
        Self::Video,
        Self::Globe,
        Self::Wifi,
        Self::Bluetooth,
        Self::Battery,
        Self::CalendarDay,
    ];

    /// The stable WinUI-style catalog name for this icon.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ChromeMinimize => "ChromeMinimize",
            Self::ChromeMaximize => "ChromeMaximize",
            Self::ChromeRestore => "ChromeRestore",
            Self::ChromeClose => "ChromeClose",
            Self::GlobalNavButton => "GlobalNavButton",
            Self::Back => "Back",
            Self::Forward => "Forward",
            Self::Checkmark => "Checkmark",
            Self::IndeterminateDash => "IndeterminateDash",
            Self::ChevronUp => "ChevronUp",
            Self::ChevronDown => "ChevronDown",
            Self::ChevronLeft => "ChevronLeft",
            Self::ChevronRight => "ChevronRight",
            Self::ChevronUpSmall => "ChevronUpSmall",
            Self::ChevronDownSmall => "ChevronDownSmall",
            Self::ChevronLeftSmall => "ChevronLeftSmall",
            Self::ChevronRightSmall => "ChevronRightSmall",
            Self::ChevronUpMed => "ChevronUpMed",
            Self::ChevronDownMed => "ChevronDownMed",
            Self::ChevronLeftMed => "ChevronLeftMed",
            Self::ChevronRightMed => "ChevronRightMed",
            Self::Dismiss => "Dismiss",
            Self::Cancel => "Cancel",
            Self::Add => "Add",
            Self::Remove => "Remove",
            Self::More => "More",
            Self::MoreVertical => "MoreVertical",
            Self::Search => "Search",
            Self::Eye => "Eye",
            Self::EyeOff => "EyeOff",
            Self::CaretUp => "CaretUp",
            Self::CaretDown => "CaretDown",
            Self::CaretLeft => "CaretLeft",
            Self::CaretRight => "CaretRight",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Left => "Left",
            Self::Right => "Right",
            Self::GripperBarHorizontal => "GripperBarHorizontal",
            Self::GripperBarVertical => "GripperBarVertical",
            Self::DragHandle => "DragHandle",
            Self::Info => "Info",
            Self::InfoSolid => "InfoSolid",
            Self::Completed => "Completed",
            Self::CheckCircle => "CheckCircle",
            Self::CompletedSolid => "CompletedSolid",
            Self::Warning => "Warning",
            Self::WarningSolid => "WarningSolid",
            Self::WarningTriangle => "WarningTriangle",
            Self::ErrorBadge => "ErrorBadge",
            Self::ErrorBadgeSolid => "ErrorBadgeSolid",
            Self::StatusCircleWarningSolid => "StatusCircleWarningSolid",
            Self::StatusCircleCheckmark => "StatusCircleCheckmark",
            Self::StatusCircleExclamation => "StatusCircleExclamation",
            Self::StatusCircleInfo => "StatusCircleInfo",
            Self::StatusCircleErrorX => "StatusCircleErrorX",
            Self::Alert => "Alert",
            Self::Ringer => "Ringer",
            Self::Pin => "Pin",
            Self::Pinned => "Pinned",
            Self::PinOff => "PinOff",
            Self::Home => "Home",
            Self::Settings => "Settings",
            Self::AllApps => "AllApps",
            Self::Design => "Design",
            Self::CheckboxComposite => "CheckboxComposite",
            Self::List => "List",
            Self::Library => "Library",
            Self::Calendar => "Calendar",
            Self::CalendarWeek => "CalendarWeek",
            Self::Clock => "Clock",
            Self::Message => "Message",
            Self::ViewAll => "ViewAll",
            Self::Play => "Play",
            Self::Pause => "Pause",
            Self::Stop => "Stop",
            Self::Volume => "Volume",
            Self::Mute => "Mute",
            Self::Next => "Next",
            Self::Previous => "Previous",
            Self::FullScreen => "FullScreen",
            Self::Menu => "Menu",
            Self::Motion => "Motion",
            Self::Sparkle => "Sparkle",
            Self::Navigation => "Navigation",
            Self::ScrollUp => "ScrollUp",
            Self::ScrollDown => "ScrollDown",
            Self::ScrollMode => "ScrollMode",
            Self::TextField => "TextField",
            Self::Font => "Font",
            Self::Accessibility => "Accessibility",
            Self::Save => "Save",
            Self::Copy => "Copy",
            Self::Cut => "Cut",
            Self::Paste => "Paste",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Delete => "Delete",
            Self::Edit => "Edit",
            Self::Rename => "Rename",
            Self::Refresh => "Refresh",
            Self::Sync => "Sync",
            Self::Share => "Share",
            Self::Download => "Download",
            Self::Upload => "Upload",
            Self::OpenFile => "OpenFile",
            Self::Folder => "Folder",
            Self::FolderOpen => "FolderOpen",
            Self::Document => "Document",
            Self::Page => "Page",
            Self::Tag => "Tag",
            Self::Filter => "Filter",
            Self::Sort => "Sort",
            Self::ZoomIn => "ZoomIn",
            Self::ZoomOut => "ZoomOut",
            Self::Heart => "Heart",
            Self::HeartFill => "HeartFill",
            Self::Star => "Star",
            Self::Favorite => "Favorite",
            Self::StarFill => "StarFill",
            Self::StarHalf => "StarHalf",
            Self::Like => "Like",
            Self::Dislike => "Dislike",
            Self::Lock => "Lock",
            Self::Unlock => "Unlock",
            Self::Link => "Link",
            Self::OpenInNewWindow => "OpenInNewWindow",
            Self::Print => "Print",
            Self::Send => "Send",
            Self::Mail => "Mail",
            Self::Person => "Person",
            Self::People => "People",
            Self::Contact => "Contact",
            Self::Color => "Color",
            Self::Eyedropper => "Eyedropper",
            Self::Brightness => "Brightness",
            Self::QuietHours => "QuietHours",
            Self::Sunny => "Sunny",
            Self::Contrast => "Contrast",
            Self::Code => "Code",
            Self::Help => "Help",
            Self::Flag => "Flag",
            Self::Bookmark => "Bookmark",
            Self::Attach => "Attach",
            Self::Camera => "Camera",
            Self::Photo => "Photo",
            Self::Music => "Music",
            Self::Video => "Video",
            Self::Globe => "Globe",
            Self::Wifi => "Wifi",
            Self::Bluetooth => "Bluetooth",
            Self::Battery => "Battery",
            Self::CalendarDay => "CalendarDay",
        }
    }

    /// A Unicode fallback glyph for legacy text-based call sites.
    ///
    /// New code should prefer the vector geometry exposed by `spec` and the shape builders.
    pub const fn glyph(self) -> char {
        match self {
            Self::ChromeMinimize => '\u{2212}',
            Self::ChromeMaximize => '\u{25A1}',
            Self::ChromeRestore => '\u{274F}',
            Self::ChromeClose => '\u{D7}',
            Self::GlobalNavButton => '\u{2630}',
            Self::Back => '\u{2190}',
            Self::Forward => '\u{2192}',
            Self::Checkmark => '\u{2713}',
            Self::IndeterminateDash => '\u{2212}',
            Self::ChevronUp => '\u{2303}',
            Self::ChevronDown => '\u{2304}',
            Self::ChevronLeft => '\u{2039}',
            Self::ChevronRight => '\u{203A}',
            Self::ChevronUpSmall => '\u{2303}',
            Self::ChevronDownSmall => '\u{2304}',
            Self::ChevronLeftSmall => '\u{2039}',
            Self::ChevronRightSmall => '\u{203A}',
            Self::ChevronUpMed => '\u{2303}',
            Self::ChevronDownMed => '\u{2304}',
            Self::ChevronLeftMed => '\u{2039}',
            Self::ChevronRightMed => '\u{203A}',
            Self::Dismiss => '\u{D7}',
            Self::Cancel => '\u{D7}',
            Self::Add => '\u{2B}',
            Self::Remove => '\u{2212}',
            Self::More => '\u{2026}',
            Self::MoreVertical => '\u{22EE}',
            Self::Search => '\u{2315}',
            Self::Eye => '\u{25C9}',
            Self::EyeOff => '\u{25CE}',
            Self::CaretUp => '\u{25B4}',
            Self::CaretDown => '\u{25BE}',
            Self::CaretLeft => '\u{25C2}',
            Self::CaretRight => '\u{25B8}',
            Self::Up => '\u{2191}',
            Self::Down => '\u{2193}',
            Self::Left => '\u{2190}',
            Self::Right => '\u{2192}',
            Self::GripperBarHorizontal => '\u{22EF}',
            Self::GripperBarVertical => '\u{22EE}',
            Self::DragHandle => '\u{2261}',
            Self::Info => '\u{2139}',
            Self::InfoSolid => '\u{2139}',
            Self::Completed => '\u{2713}',
            Self::CheckCircle => '\u{2713}',
            Self::CompletedSolid => '\u{2713}',
            Self::Warning => '\u{26A0}',
            Self::WarningSolid => '\u{21}',
            Self::WarningTriangle => '\u{26A0}',
            Self::ErrorBadge => '\u{2297}',
            Self::ErrorBadgeSolid => '\u{2297}',
            Self::StatusCircleWarningSolid => '\u{21}',
            Self::StatusCircleCheckmark => '\u{2713}',
            Self::StatusCircleExclamation => '\u{21}',
            Self::StatusCircleInfo => '\u{2139}',
            Self::StatusCircleErrorX => '\u{D7}',
            Self::Alert => '\u{1F514}',
            Self::Ringer => '\u{1F514}',
            Self::Pin => '\u{1F4CC}',
            Self::Pinned => '\u{1F4CC}',
            Self::PinOff => '\u{1F4CC}',
            Self::Home => '\u{2302}',
            Self::Settings => '\u{2699}',
            Self::AllApps => '\u{25A6}',
            Self::Design => '\u{270E}',
            Self::CheckboxComposite => '\u{2611}',
            Self::List => '\u{2637}',
            Self::Library => '\u{1F4DA}',
            Self::Calendar => '\u{1F4C5}',
            Self::CalendarWeek => '\u{1F4C5}',
            Self::Clock => '\u{1F551}',
            Self::Message => '\u{1F4AC}',
            Self::ViewAll => '\u{25A6}',
            Self::Play => '\u{25B6}',
            Self::Pause => '\u{23F8}',
            Self::Stop => '\u{25A0}',
            Self::Volume => '\u{1F50A}',
            Self::Mute => '\u{1F507}',
            Self::Next => '\u{23ED}',
            Self::Previous => '\u{23EE}',
            Self::FullScreen => '\u{26F6}',
            Self::Menu => '\u{2630}',
            Self::Motion => '\u{2728}',
            Self::Sparkle => '\u{2728}',
            Self::Navigation => '\u{27A4}',
            Self::ScrollUp => '\u{25B4}',
            Self::ScrollDown => '\u{25BE}',
            Self::ScrollMode => '\u{2195}',
            Self::TextField => '\u{54}',
            Self::Font => '\u{41}',
            Self::Accessibility => '\u{267F}',
            Self::Save => '\u{1F4BE}',
            Self::Copy => '\u{29C9}',
            Self::Cut => '\u{2702}',
            Self::Paste => '\u{1F4CB}',
            Self::Undo => '\u{21B6}',
            Self::Redo => '\u{21B7}',
            Self::Delete => '\u{1F5D1}',
            Self::Edit => '\u{270E}',
            Self::Rename => '\u{270E}',
            Self::Refresh => '\u{27F3}',
            Self::Sync => '\u{27F2}',
            Self::Share => '\u{2197}',
            Self::Download => '\u{2193}',
            Self::Upload => '\u{2191}',
            Self::OpenFile => '\u{1F4C2}',
            Self::Folder => '\u{1F4C1}',
            Self::FolderOpen => '\u{1F4C2}',
            Self::Document => '\u{1F4C4}',
            Self::Page => '\u{25A4}',
            Self::Tag => '\u{1F3F7}',
            Self::Filter => '\u{23F7}',
            Self::Sort => '\u{2195}',
            Self::ZoomIn => '\u{2B}',
            Self::ZoomOut => '\u{2212}',
            Self::Heart => '\u{2661}',
            Self::HeartFill => '\u{2665}',
            Self::Star => '\u{2606}',
            Self::Favorite => '\u{2606}',
            Self::StarFill => '\u{2605}',
            Self::StarHalf => '\u{2605}',
            Self::Like => '\u{1F44D}',
            Self::Dislike => '\u{1F44E}',
            Self::Lock => '\u{1F512}',
            Self::Unlock => '\u{1F513}',
            Self::Link => '\u{1F517}',
            Self::OpenInNewWindow => '\u{2197}',
            Self::Print => '\u{1F5A8}',
            Self::Send => '\u{27A4}',
            Self::Mail => '\u{2709}',
            Self::Person => '\u{1F464}',
            Self::People => '\u{1F465}',
            Self::Contact => '\u{260E}',
            Self::Color => '\u{1F3A8}',
            Self::Eyedropper => '\u{1F4A7}',
            Self::Brightness => '\u{2600}',
            Self::QuietHours => '\u{263E}',
            Self::Sunny => '\u{2600}',
            Self::Contrast => '\u{25D0}',
            Self::Code => '\u{3C}',
            Self::Help => '\u{3F}',
            Self::Flag => '\u{2691}',
            Self::Bookmark => '\u{1F516}',
            Self::Attach => '\u{1F4CE}',
            Self::Camera => '\u{1F4F7}',
            Self::Photo => '\u{1F5BC}',
            Self::Music => '\u{266A}',
            Self::Video => '\u{1F3AC}',
            Self::Globe => '\u{1F310}',
            Self::Wifi => '\u{1F4F6}',
            Self::Bluetooth => '\u{3B2}',
            Self::Battery => '\u{1F50B}',
            Self::CalendarDay => '\u{1F4C5}',
        }
    }

    /// The static vector geometry used to draw this icon.
    pub fn spec(self) -> &'static IconSpec {
        match self {
            Self::ChromeMinimize => &IconSpec {
                view_box: 10.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M0.5 5 H9.5",
                    width: 1.00,
                    cap: LineCap::Butt,
                }],
            },
            Self::ChromeMaximize => &IconSpec {
                view_box: 10.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M0.5 0.5 H9.5 V9.5 H0.5 Z",
                    width: 1.00,
                    cap: LineCap::Butt,
                }],
            },
            Self::ChromeRestore => &IconSpec {
                view_box: 10.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M0.5 2.5 H7.5 V9.5 H0.5 Z M2.5 2.5 V0.5 H9.5 V7.5 H7.5",
                    width: 1.00,
                    cap: LineCap::Butt,
                }],
            },
            Self::ChromeClose => &IconSpec {
                view_box: 10.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M0.75 0.75 L9.25 9.25 M9.25 0.75 L0.75 9.25",
                    width: 1.00,
                    cap: LineCap::Butt,
                }],
            },
            Self::GlobalNavButton => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3 4 H13 V5 H3 Z M3 7.5 H13 V8.5 H3 Z M3 11 H13 V12 H3 Z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Back => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M13.5 8.5a.5.5 0 0 0 0-1H3.8l4.03-3.63a.5.5 0 1 0-.66-.74l-5 4.5a.5.5 0 0 0 0 .74l5 4.5a.5.5 0 1 0 .66-.74L3.8 8.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Forward => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2.5 7.5a.5.5 0 1 0 0 1h9.7l-4.03 3.63a.5.5 0 1 0 .66.74l5-4.5a.5.5 0 0 0 0-.74l-5-4.5a.5.5 0 0 0-.66.74L12.2 7.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Checkmark => &IconSpec {
                view_box: 12.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M1.25 6.4 L4.5 10.2 L10.75 2.3",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::IndeterminateDash => &IconSpec {
                view_box: 12.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M2.25 6 H9.75",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronUp => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M2.25 10.75 L8 4.9 L13.75 10.75",
                    width: 1.20,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronDown => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M2.25 5.25 L8 11.1 L13.75 5.25",
                    width: 1.20,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronLeft => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M10.75 2.25 L4.9 8 L10.75 13.75",
                    width: 1.20,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronRight => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M5.25 2.25 L11.1 8 L5.25 13.75",
                    width: 1.20,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronUpSmall => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M2.5 10.75 L8 5.25 L13.5 10.75",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronDownSmall => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M2.5 5.25 L8 10.75 L13.5 5.25",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronLeftSmall => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M10.75 2.5 L5.25 8 L10.75 13.5",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronRightSmall => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M5.25 2.5 L10.75 8 L5.25 13.5",
                    width: 1.50,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronUpMed => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M3.1 10.35 L8 5.45 L12.9 10.35",
                    width: 1.00,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronDownMed => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M3.1 5.45 L8 10.35 L12.9 5.45",
                    width: 1.00,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronLeftMed => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M10.35 3.1 L5.45 8 L10.35 12.9",
                    width: 1.00,
                    cap: LineCap::Round,
                }],
            },
            Self::ChevronRightMed => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M5.45 3.1 L10.35 8 L5.45 12.9",
                    width: 1.00,
                    cap: LineCap::Round,
                }],
            },
            Self::Dismiss => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "m2.59 2.72.06-.07a.5.5 0 0 1 .63-.06l.07.06L8 7.29l4.65-4.64a.5.5 0 0 1 .7.7L8.71 8l4.64 4.65c.18.17.2.44.06.63l-.06.07a.5.5 0 0 1-.63.06l-.07-.06L8 8.71l-4.65 4.64a.5.5 0 0 1-.7-.7L7.29 8 2.65 3.35a.5.5 0 0 1-.06-.63l.06-.07z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Cancel => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "m2.59 2.72.06-.07a.5.5 0 0 1 .63-.06l.07.06L8 7.29l4.65-4.64a.5.5 0 0 1 .7.7L8.71 8l4.64 4.65c.18.17.2.44.06.63l-.06.07a.5.5 0 0 1-.63.06l-.07-.06L8 8.71l-4.65 4.64a.5.5 0 0 1-.7-.7L7.29 8 2.65 3.35a.5.5 0 0 1-.06-.63l.06-.07z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Add => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 2c.28 0 .5.22.5.5v5h5a.5.5 0 0 1 0 1h-5v5a.5.5 0 0 1-1 0v-5h-5a.5.5 0 0 1 0-1h5v-5c0-.28.22-.5.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Remove => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3 8c0-.28.22-.5.5-.5h9a.5.5 0 0 1 0 1h-9A.5.5 0 0 1 3 8",
                    rule: FillRule::NonZero,
                }],
            },
            Self::More => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5 8a1 1 0 1 1-2 0 1 1 0 0 1 2 0m4 0a1 1 0 1 1-2 0 1 1 0 0 1 2 0m3 1a1 1 0 1 0 0-2 1 1 0 0 0 0 2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::MoreVertical => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 5a1 1 0 1 1 0-2 1 1 0 0 1 0 2m0 4a1 1 0 1 1 0-2 1 1 0 0 1 0 2m-1 3a1 1 0 1 0 2 0 1 1 0 0 0-2 0",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Search => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11.02 11.73a5.5 5.5 0 1 1 .7-.7l3.13 3.12a.5.5 0 0 1-.7.7zM12 7.5a4.5 4.5 0 1 0-9 0 4.5 4.5 0 0 0 9 0",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Eye => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2.98 8.62a.5.5 0 0 1-.6.36c-.44-.11-.36-.6-.36-.6l.01-.07.05-.14q.06-.2.2-.5c.18-.4.47-.95.92-1.49C4.1 5.08 5.6 4 8 4s3.9 1.09 4.8 2.18a7 7 0 0 1 1.18 2.17v.02a.5.5 0 0 1-.96.26L13 8.6a3 3 0 0 0-.2-.52 6 6 0 0 0-.78-1.26A5 5 0 0 0 8 5c-2.04 0-3.29.91-4.03 1.82A6 6 0 0 0 3 8.6zM8 7a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5M6.5 9.5a1.5 1.5 0 1 1 3 0 1.5 1.5 0 0 1-3 0",
                    rule: FillRule::NonZero,
                }],
            },
            Self::EyeOff => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "m10.12 10.83 4.03 4.02a.5.5 0 0 0 .7-.7l-13-13a.5.5 0 1 0-.7.7l3.23 3.23q-.72.52-1.18 1.1a7 7 0 0 0-1.12 1.99l-.05.14-.01.06s-.08.5.35.61a.5.5 0 0 0 .61-.35L3 8.6a3 3 0 0 1 .2-.52c.16-.34.4-.8.78-1.26q.44-.55 1.13-1.02l1.57 1.58a2.5 2.5 0 1 0 3.45 3.45m-.74-.74a1.5 1.5 0 1 1-1.97-1.97zm-3.06-5.9.85.86Q7.57 5 8 5c2.04 0 3.29.91 4.03 1.82A6 6 0 0 1 13 8.6v.02a.5.5 0 0 0 .97-.25v-.02l-.06-.18-.2-.5a7 7 0 0 0-.92-1.49A6 6 0 0 0 8 4a7 7 0 0 0-1.68.2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CaretUp => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.14 9.43A1 1 0 0 0 4.96 11h6.08a1 1 0 0 0 .82-1.57L9.23 5.64a1.5 1.5 0 0 0-2.46 0zm.82.57L7.59 6.2a.5.5 0 0 1 .82 0L11.04 10z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CaretDown => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.14 6.57A1 1 0 0 1 4.96 5h6.08a1 1 0 0 1 .82 1.57l-2.63 3.79a1.5 1.5 0 0 1-2.46 0zM4.96 6l2.63 3.78c.2.29.62.29.82 0L11.04 6z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CaretLeft => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M9.43 11.86a1 1 0 0 0 1.57-.82V4.96a1 1 0 0 0-1.57-.82L5.64 6.77a1.5 1.5 0 0 0 0 2.46zm.57-.82L6.22 8.41a.5.5 0 0 1 0-.82L10 4.96z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CaretRight => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.57 11.84A1 1 0 0 1 6 11.02V4.98a1 1 0 0 1 1.57-.82l3.79 2.62c.85.59.85 1.85 0 2.44zM7 11.02l3.78-2.61a.5.5 0 0 0 0-.82L7 4.98z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Up => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.5 13.5a.5.5 0 0 0 1 0V3.8l3.63 4.03a.5.5 0 0 0 .74-.66l-4.5-5a.5.5 0 0 0-.74 0l-4.5 5a.5.5 0 0 0 .74.66L7.5 3.8z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Down => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.5 2.5a.5.5 0 1 0-1 0v9.7L3.87 8.17a.5.5 0 1 0-.74.66l4.5 5a.5.5 0 0 0 .74 0l4.5-5a.5.5 0 0 0-.74-.66L8.5 12.2z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Left => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M13.5 8.5a.5.5 0 0 0 0-1H3.8l4.03-3.63a.5.5 0 1 0-.66-.74l-5 4.5a.5.5 0 0 0 0 .74l5 4.5a.5.5 0 1 0 .66-.74L3.8 8.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Right => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2.5 7.5a.5.5 0 1 0 0 1h9.7l-4.03 3.63a.5.5 0 1 0 .66.74l5-4.5a.5.5 0 0 0 0-.74l-5-4.5a.5.5 0 0 0-.66.74L12.2 7.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::GripperBarHorizontal => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11 6a1 1 0 1 0 2 0 1 1 0 0 0-2 0m0 4a1 1 0 1 0 2 0 1 1 0 0 0-2 0m-3 1a1 1 0 1 1 0-2 1 1 0 0 1 0 2M7 6a1 1 0 1 0 2 0 1 1 0 0 0-2 0m-3 5a1 1 0 1 1 0-2 1 1 0 0 1 0 2M3 6a1 1 0 1 0 2 0 1 1 0 0 0-2 0",
                    rule: FillRule::NonZero,
                }],
            },
            Self::GripperBarVertical => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M6 5a1 1 0 1 0 0-2 1 1 0 0 0 0 2m0 4a1 1 0 1 0 0-2 1 1 0 0 0 0 2m1 3a1 1 0 1 1-2 0 1 1 0 0 1 2 0m3-7a1 1 0 1 0 0-2 1 1 0 0 0 0 2m1 3a1 1 0 1 1-2 0 1 1 0 0 1 2 0m-1 5a1 1 0 1 0 0-2 1 1 0 0 0 0 2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::DragHandle => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.2 4.4a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9m0 4.55a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9m0 4.55a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9m5.6-9.1a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9m0 4.55a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9m0 4.55a.95.95 0 1 0 0-1.9.95.95 0 0 0 0 1.9",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Info => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.5 7.5a.5.5 0 1 0-1 0v3a.5.5 0 0 0 1 0zm.25-2a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8",
                    rule: FillRule::NonZero,
                }],
            },
            Self::InfoSolid => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 15.5 A7.5 7.5 0 1 0 8 0.5a7.5 7.5 0 0 0 0 15",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::FillInner {
                        d: "M8 5.65A.85.85 0 1 0 8 3.95a.85.85 0 0 0 0 1.7M7.45 7.2a.55.55 0 0 1 1.1 0v3.7a.55.55 0 0 1-1.1 0z",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::Completed => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1m2.85 5.85a.5.5 0 0 0-.7-.7l-2.9 2.9-1.4-1.4a.5.5 0 1 0-.7.7L6.9 10.1c.2.2.5.2.7 0z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CheckCircle => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1m2.85 5.85a.5.5 0 0 0-.7-.7l-2.9 2.9-1.4-1.4a.5.5 0 1 0-.7.7L6.9 10.1c.2.2.5.2.7 0z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CompletedSolid => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 15.5 A7.5 7.5 0 1 0 8 0.5a7.5 7.5 0 0 0 0 15",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::FillInner {
                        d: "M3.68 8 L6.9 11.22 L12.32 5.8 L11.4 4.88 L6.9 9.38 L4.6 7.08 Z",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::Warning => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.82 2.28a2.5 2.5 0 0 1 4.36 0l4.5 8A2.5 2.5 0 0 1 12.5 14h-9a2.5 2.5 0 0 1-2.18-3.72zm3.49.48a1.5 1.5 0 0 0-2.62 0l-4.5 8a1.5 1.5 0 0 0 1.31 2.24h9a1.5 1.5 0 0 0 1.3-2.23zM8 9.5A.75.75 0 1 1 8 11a.75.75 0 0 1 0-1.5M8 5c.28 0 .5.22.5.5V8a.5.5 0 0 1-1 0V5.5c0-.28.22-.5.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::WarningSolid => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 15.5 A7.5 7.5 0 1 0 8 0.5a7.5 7.5 0 0 0 0 15",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::FillInner {
                        d: "M7.4 5.1 H8.6 V8.7 H7.4 Z M8 11.1A.8.8 0 1 0 8 9.5a.8.8 0 0 0 0 1.6",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::WarningTriangle => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.82 2.28a2.5 2.5 0 0 1 4.36 0l4.5 8A2.5 2.5 0 0 1 12.5 14h-9a2.5 2.5 0 0 1-2.18-3.72zM8 9.5A.75.75 0 1 0 8 11a.75.75 0 0 0 0-1.5M8 5a.5.5 0 0 0-.5.5V8a.5.5 0 0 0 1 0V5.5A.5.5 0 0 0 8 5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ErrorBadge => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1M6.35 5.65a.5.5 0 1 0-.7.7L7.29 8 5.65 9.65a.5.5 0 0 0 .7.7L8 8.71l1.65 1.64a.5.5 0 0 0 .7-.7L8.71 8l1.64-1.65a.5.5 0 0 0-.7-.7L8 7.29z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ErrorBadgeSolid => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 15.5 A7.5 7.5 0 1 0 8 0.5a7.5 7.5 0 0 0 0 15",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::FillInner {
                        d: "M6.35 5.65 8 7.29l1.65-1.64a.5.5 0 0 1 .7.7L8.71 8l1.64 1.65a.5.5 0 0 1-.7.7L8 8.71l-1.65 1.64a.5.5 0 0 1-.7-.7L7.29 8 5.65 6.35a.5.5 0 1 1 .7-.7",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::StatusCircleWarningSolid => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 15.5 A7.5 7.5 0 1 0 8 0.5a7.5 7.5 0 0 0 0 15",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::FillInner {
                        d: "M7.4 5.1 H8.6 V8.7 H7.4 Z M8 11.1A.8.8 0 1 0 8 9.5a.8.8 0 0 0 0 1.6",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::StatusCircleCheckmark => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1m2.85 5.85a.5.5 0 0 0-.7-.7l-2.9 2.9-1.4-1.4a.5.5 0 1 0-.7.7L6.9 10.1c.2.2.5.2.7 0z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::StatusCircleExclamation => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1a7 7 0 1 1 0 14A7 7 0 0 1 8 1m0 1a6 6 0 1 0 0 12A6 6 0 0 0 8 2m0 8a.75.75 0 1 1 0 1.5.75.75 0 0 1 0-1.5m0-5.5a.5.5 0 0 1 .5.41V8.5a.5.5 0 0 1-1 .09V5c0-.28.22-.5.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::StatusCircleInfo => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.5 7.5a.5.5 0 1 0-1 0v3a.5.5 0 0 0 1 0zm.25-2a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8",
                    rule: FillRule::NonZero,
                }],
            },
            Self::StatusCircleErrorX => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1M6.35 5.65a.5.5 0 1 0-.7.7L7.29 8 5.65 9.65a.5.5 0 0 0 .7.7L8 8.71l1.65 1.64a.5.5 0 0 0 .7-.7L8.71 8l1.64-1.65a.5.5 0 0 0-.7-.7L8 7.29z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Alert => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 2a4.5 4.5 0 0 0-4.5 4.5v2.4l-.96 2.41A.5.5 0 0 0 3 12h3a2 2 0 1 0 4 0h3a.5.5 0 0 0 .46-.69l-.96-2.4V6.5A4.5 4.5 0 0 0 8 2m1 10a1 1 0 0 1-1 1 1 1 0 0 1-1-1zM4.5 6.5a3.5 3.5 0 1 1 7 0V9q0 .09.04.18l.72 1.82H3.74l.72-1.82L4.5 9z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Ringer => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 2a4.5 4.5 0 0 0-4.5 4.5v2.4l-.96 2.41A.5.5 0 0 0 3 12h3a2 2 0 1 0 4 0h3a.5.5 0 0 0 .46-.69l-.96-2.4V6.5A4.5 4.5 0 0 0 8 2m1 10a1 1 0 0 1-1 1 1 1 0 0 1-1-1zM4.5 6.5a3.5 3.5 0 1 1 7 0V9q0 .09.04.18l.72 1.82H3.74l.72-1.82L4.5 9z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Pin => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M10.06 2.45a1.5 1.5 0 0 0-2.39.35L5.65 6.59l-2.8.94a.5.5 0 0 0-.2.82l2.14 2.15-2.64 2.65L2 14l.85-.15 2.65-2.64 2.15 2.14a.5.5 0 0 0 .82-.2l.94-2.8 3.78-2.03a1.5 1.5 0 0 0 .35-2.38zm-1.5.82a.5.5 0 0 1 .8-.12l3.48 3.5a.5.5 0 0 1-.12.8l-3.96 2.1a.5.5 0 0 0-.23.3l-.75 2.22-3.85-3.85 2.23-.75a.5.5 0 0 0 .28-.23z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Pinned => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M10.06 2.45a1.5 1.5 0 0 0-2.39.35L5.65 6.59l-2.8.94a.5.5 0 0 0-.2.82l2.14 2.15-2.64 2.65L2 14l.85-.15 2.65-2.64 2.15 2.14a.5.5 0 0 0 .82-.2l.94-2.8 3.78-2.03a1.5 1.5 0 0 0 .35-2.38z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::PinOff => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M10.06 2.45a1.5 1.5 0 0 0-2.39.35L5.65 6.59l-2.8.94a.5.5 0 0 0-.2.82l2.14 2.15-2.64 2.65L2 14l.85-.15 2.65-2.64 2.15 2.14a.5.5 0 0 0 .82-.2l.94-2.8 3.78-2.03a1.5 1.5 0 0 0 .35-2.38zm-1.5.82a.5.5 0 0 1 .8-.12l3.48 3.5a.5.5 0 0 1-.12.8l-3.96 2.1a.5.5 0 0 0-.23.3l-.75 2.22-3.85-3.85 2.23-.75a.5.5 0 0 0 .28-.23z",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::Stroke {
                        d: "M2.5 13.5 L13.5 2.5",
                        width: 1.25,
                        cap: LineCap::Round,
                    },
                ],
            },
            Self::Home => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.31 1.26a1 1 0 0 1 1.38 0l4.84 4.58c.3.28.47.68.47 1.1v5.56c0 .83-.67 1.5-1.5 1.5h-2A1.5 1.5 0 0 1 9 12.5V10a.5.5 0 0 0-.5-.5h-1a.5.5 0 0 0-.5.5v2.5c0 .83-.67 1.5-1.5 1.5h-2A1.5 1.5 0 0 1 2 12.5V6.93q.01-.63.47-1.09zM8 2 3.16 6.57a.5.5 0 0 0-.16.36v5.57c0 .28.22.5.5.5h2a.5.5 0 0 0 .5-.5V10c0-.83.67-1.5 1.5-1.5h1c.83 0 1.5.67 1.5 1.5v2.5c0 .28.22.5.5.5h2a.5.5 0 0 0 .5-.5V6.93a.5.5 0 0 0-.16-.36z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Settings => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4M7 8a1 1 0 1 1 2 0 1 1 0 0 1-2 0m3.62-3.6a.7.7 0 0 1-.83-.57l-.26-1.42a.4.4 0 0 0-.27-.28 6 6 0 0 0-2.52 0 .4.4 0 0 0-.27.29L6.2 3.83l-.03.11a.7.7 0 0 1-.9.43L3.9 3.88a.4.4 0 0 0-.38.1q-.86.96-1.26 2.17-.06.23.1.38l1.1.93a.7.7 0 0 1 0 1.08l-1.1.93q-.16.16-.1.38.4 1.21 1.26 2.17.17.16.38.1l1.36-.49.11-.03a.7.7 0 0 1 .83.57l.26 1.41q.05.23.27.29a6 6 0 0 0 2.52 0 .4.4 0 0 0 .27-.29l.26-1.41.03-.11a.7.7 0 0 1 .9-.43l1.37.49q.21.06.38-.1.86-.96 1.26-2.17a.4.4 0 0 0-.1-.38l-1.1-.93-.09-.08a.7.7 0 0 1 .08-1l1.1-.93q.18-.16.11-.38-.4-1.21-1.26-2.17a.4.4 0 0 0-.38-.1l-1.36.49zM4 4.98l.94.33a1.7 1.7 0 0 0 2.25-1.3l.18-.97a5 5 0 0 1 1.26 0l.18.97a1.7 1.7 0 0 0 2.25 1.3l.94-.33q.39.5.63 1.08l-.75.64a1.7 1.7 0 0 0 0 2.6l.75.64q-.24.59-.63 1.08l-.94-.33a1.7 1.7 0 0 0-2.25 1.3l-.18.97a5 5 0 0 1-1.26 0l-.18-.97a1.7 1.7 0 0 0-2.25-1.3l-.94.33q-.39-.5-.63-1.08l.75-.64a1.7 1.7 0 0 0 0-2.6l-.75-.64q.24-.58.63-1.08",
                    rule: FillRule::NonZero,
                }],
            },
            Self::AllApps => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11.81 2.45a1.5 1.5 0 0 0-2.12 0L7.96 4.18A1.5 1.5 0 0 0 6.5 3h-3C2.67 3 2 3.67 2 4.5v8A1.5 1.5 0 0 0 3.5 14h8c.83 0 1.5-.67 1.5-1.5v-3c0-.7-.48-1.29-1.13-1.45l1.71-1.7a1.5 1.5 0 0 0 0-2.13zM9.58 8H8V6.42zm.82-4.84c.2-.2.5-.2.7 0l1.77 1.77c.2.2.2.5 0 .7L11.1 7.4a.5.5 0 0 1-.7 0L8.63 5.63a.5.5 0 0 1 0-.7zM7 4.5V8H3V4.5c0-.28.22-.5.5-.5h3c.27 0 .5.22.5.5m-4 8V9h4v4H3.5a.5.5 0 0 1-.5-.5M8 9h3.5c.28 0 .5.22.5.5v3a.5.5 0 0 1-.5.5H8z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Design => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.23 6.5c.29.29.46.68.56 1.06.21.76.21 1.68.21 2.4V10c0 2.06-.39 3.28-.82 4q-.34.54-.64.75a2 2 0 0 1-.33.2S3.08 15 3 15a1 1 0 0 1-.3-.09l-.24-.16a3 3 0 0 1-.64-.74C1.4 13.28 1 12.06 1 10v-.04c0-.72 0-1.64.2-2.4.11-.38.28-.77.57-1.07A2.7 2.7 0 0 1 1 4.5a4.73 4.73 0 0 1 .69-2.1A4 4 0 0 1 2.93 1.1l.03-.02h.01a.5.5 0 0 1 .73.63l-.01.1c0 .06.01.18.16.33l.2.18.16.16q.2.18.4.45c.25.38.39.86.39 1.56 0 .83-.3 1.54-.77 2M3 7q-.36.01-.51.19-.2.19-.32.63A9 9 0 0 0 2 10c0 1.94.36 2.97.68 3.5q.18.29.32.4.14-.11.32-.4c.32-.53.68-1.56.68-3.5 0-.76 0-1.56-.17-2.18q-.13-.44-.32-.63A.7.7 0 0 0 3 7M2 4.5C2 5.57 2.62 6 3 6s1-.43 1-1.5c0-.55-.1-.82-.23-1q-.09-.15-.25-.3l-.12-.1-.25-.25a2 2 0 0 1-.28-.36 3 3 0 0 0-.34.44A4 4 0 0 0 2 4.5m5 6.47q-.53-.06-1.02-.23L6 9.96v-.3q.47.22 1 .3V8c0-1.1.9-2 2-2h1.96A3.5 3.5 0 0 0 5.9 3.4a3 3 0 0 0-.39-.94Q6.41 2 7.5 2a4.5 4.5 0 0 1 4.47 4H13a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2H9a2 2 0 0 1-2-2zM11.97 7A4.5 4.5 0 0 1 8 10.97V12a1 1 0 0 0 1 1h4a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1zm-1 0H9a1 1 0 0 0-1 1v1.96A3.5 3.5 0 0 0 10.96 7",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CheckboxComposite => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.5 2A2.5 2.5 0 0 0 2 4.5v7A2.5 2.5 0 0 0 4.5 14h7a2.5 2.5 0 0 0 2.5-2.5v-7A2.5 2.5 0 0 0 11.5 2zM3 4.5C3 3.67 3.67 3 4.5 3h7c.83 0 1.5.67 1.5 1.5v7c0 .83-.67 1.5-1.5 1.5h-7A1.5 1.5 0 0 1 3 11.5zm7.85 2.35a.5.5 0 0 0-.7-.7L7 9.29 5.85 8.15a.5.5 0 1 0-.7.7l1.5 1.5c.2.2.5.2.7 0z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::List => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 3.5c0-.28.22-.5.5-.5h8a.5.5 0 0 1 0 1h-8a.5.5 0 0 1-.5-.5m0 8c0-.28.22-.5.5-.5h7a.5.5 0 0 1 0 1h-7a.5.5 0 0 1-.5-.5M2.5 7a.5.5 0 0 0 0 1h11a.5.5 0 0 0 0-1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Library => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Stroke {
                    d: "M0.45 0.45 H3.55 V15.55 H0.45 Z M4.85 0.45 H7.95 V15.55 H4.85 Z M10.6 3 L13.6 3 L15.55 15.55 L12.55 15.55 Z",
                    width: 1.10,
                    cap: LineCap::Round,
                }],
            },
            Self::Calendar => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.25 9a.75.75 0 1 0 0-1.5.75.75 0 0 0 0 1.5M6 10.75a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0M8 9a.75.75 0 1 0 0-1.5A.75.75 0 0 0 8 9m.75 1.75a.75.75 0 1 1-1.5 0 .75.75 0 0 1 1.5 0m2-1.75a.75.75 0 1 0 0-1.5.75.75 0 0 0 0 1.5M14 4.5A2.5 2.5 0 0 0 11.5 2h-7A2.5 2.5 0 0 0 2 4.5v7A2.5 2.5 0 0 0 4.5 14h7a2.5 2.5 0 0 0 2.5-2.5zM3 6h10v5.5c0 .83-.67 1.5-1.5 1.5h-7A1.5 1.5 0 0 1 3 11.5zm1.5-3h7c.83 0 1.5.67 1.5 1.5V5H3v-.5C3 3.67 3.67 3 4.5 3",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CalendarWeek => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Stroke {
                        d: "M2 1.25 H13.5 Q14.25 1.25 14.25 2 V13.5 Q14.25 14.25 13.5 14.25 H2 Q1.25 14.25 1.25 13.5 V2 Q1.25 1.25 2 1.25 Z",
                        width: 1.00,
                        cap: LineCap::Round,
                    },
                    IconPrimitive::Fill {
                        d: "M3.8 4 H4.8 V11.5 H3.8 Z M7.3 4 H8.3 V11.5 H7.3 Z M10.8 4 H11.8 V11.5 H10.8 Z",
                        rule: FillRule::NonZero,
                    },
                ],
            },
            Self::Clock => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 8a6 6 0 1 1 12 0A6 6 0 0 1 2 8m6-7a7 7 0 1 0 0 14A7 7 0 0 0 8 1m0 3.5a.5.5 0 0 0-1 0v4c0 .28.22.5.5.5h3a.5.5 0 0 0 0-1H8z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Message => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M1 4.5A2.5 2.5 0 0 1 3.5 2h9A2.5 2.5 0 0 1 15 4.5v5a2.5 2.5 0 0 1-2.5 2.5H8.69l-3.06 2.68A.98.98 0 0 1 4 13.94V12h-.5A2.5 2.5 0 0 1 1 9.5zM3.5 3C2.67 3 2 3.67 2 4.5v5c0 .83.67 1.5 1.5 1.5H5v2.9L8.31 11h4.19c.83 0 1.5-.67 1.5-1.5v-5c0-.83-.67-1.5-1.5-1.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ViewAll => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 4.5A2.5 2.5 0 0 1 4.5 2h7A2.5 2.5 0 0 1 14 4.5v7a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 2 11.5zM4.5 3C3.67 3 3 3.67 3 4.5v7c0 .83.67 1.5 1.5 1.5h7c.83 0 1.5-.67 1.5-1.5v-7c0-.83-.67-1.5-1.5-1.5zM4 11.5c0-.28.22-.5.5-.5h3a.5.5 0 0 1 0 1h-3a.5.5 0 0 1-.5-.5M4.5 9a.5.5 0 0 0 0 1h3a.5.5 0 0 0 0-1zM4 5a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zm7 0H5v2h6zm-1 4a1 1 0 0 0-1 1v1a1 1 0 0 0 1 1h1a1 1 0 0 0 1-1v-1a1 1 0 0 0-1-1zm0 1h1v1h-1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Play => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.75 3.06A.5.5 0 0 0 5 3.5v9c0 .38.41.62.75.44l8-4.5a.5.5 0 0 0 0-.88zM4 3.5a1.5 1.5 0 0 1 2.24-1.3l8 4.5a1.5 1.5 0 0 1 0 2.6l-8 4.5A1.5 1.5 0 0 1 4 12.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Pause => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.75 2C2.78 2 2 2.78 2 3.75v8.5c0 .97.78 1.75 1.75 1.75h1.5C6.22 14 7 13.22 7 12.25v-8.5C7 2.78 6.22 2 5.25 2zM3 3.75c0-.41.34-.75.75-.75h1.5c.41 0 .75.34.75.75v8.5c0 .41-.34.75-.75.75h-1.5a.75.75 0 0 1-.75-.75zM10.75 2C9.78 2 9 2.78 9 3.75v8.5c0 .97.78 1.75 1.75 1.75h1.5c.97 0 1.75-.78 1.75-1.75v-8.5C14 2.78 13.22 2 12.25 2zM10 3.75c0-.41.34-.75.75-.75h1.5c.41 0 .75.34.75.75v8.5c0 .41-.34.75-.75.75h-1.5a.75.75 0 0 1-.75-.75z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Stop => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M12.5 3c.28 0 .5.22.5.5v9a.5.5 0 0 1-.5.5h-9a.5.5 0 0 1-.5-.5v-9c0-.28.22-.5.5-.5zm-9-1C2.67 2 2 2.67 2 3.5v9c0 .83.67 1.5 1.5 1.5h9c.83 0 1.5-.67 1.5-1.5v-9c0-.83-.67-1.5-1.5-1.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Volume => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.7 2.04q.29.14.3.46v11a.5.5 0 0 1-.85.36l-2.93-2.88H3.5A1.5 1.5 0 0 1 2 9.48V6.5C2 5.66 2.67 5 3.5 5h1.72l2.93-2.85a.5.5 0 0 1 .54-.1M8 3.69 5.78 5.85a.5.5 0 0 1-.35.14H3.5a.5.5 0 0 0-.5.5v3c0 .27.22.5.5.5h1.93a.5.5 0 0 1 .35.13L8 12.32zm2.11 1.5a.5.5 0 0 1 .7-.08h.01l.02.02.19.18c.1.12.26.3.4.54.3.48.57 1.2.57 2.15a4 4 0 0 1-.97 2.69l-.2.2h-.01s-.45.24-.7-.08a.5.5 0 0 1 .07-.7l.02-.01.08-.09q.12-.12.29-.38c.2-.35.42-.88.42-1.63a3 3 0 0 0-.7-2l-.11-.11a.5.5 0 0 1-.08-.7m1.7-2.08a.5.5 0 1 0-.62.78l.01.01.25.24A5.5 5.5 0 0 1 13 8a5.5 5.5 0 0 1-1.8 4.1h-.01a.5.5 0 0 0 .62.8l.04-.04.32-.3A6.5 6.5 0 0 0 14 8a6.5 6.5 0 0 0-2.15-4.86l-.03-.02zM10.2 5.89Z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Mute => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.7 2.04q.29.14.3.46v11a.5.5 0 0 1-.85.36l-2.93-2.88H3.5A1.5 1.5 0 0 1 2 9.48V6.5C2 5.66 2.67 5 3.5 5h1.72l2.93-2.85a.5.5 0 0 1 .54-.1M8 3.69 5.78 5.85a.5.5 0 0 1-.35.14H3.5a.5.5 0 0 0-.5.5v3c0 .27.22.5.5.5h1.93a.5.5 0 0 1 .35.13L8 12.32zm2.15 2.46c.2-.2.5-.2.7 0L12 7.29l1.15-1.14a.5.5 0 1 1 .7.7L12.71 8l1.14 1.15a.5.5 0 1 1-.7.7L12 8.71l-1.15 1.14a.5.5 0 0 1-.7-.7L11.29 8l-1.14-1.15a.5.5 0 0 1 0-.7",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Next => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M14 2.5a.5.5 0 1 0-1 0v11a.5.5 0 0 0 1 0zM2 3a1 1 0 0 1 1.58-.81l7 4.96a1 1 0 0 1 0 1.63l-7 5.03a1 1 0 0 1-1.58-.8zm8 4.96L3 3v10z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Previous => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 2.5a.5.5 0 0 1 1 0v11a.5.5 0 0 1-1 0zM14 3a1 1 0 0 0-1.58-.81l-7 4.96a1 1 0 0 0 0 1.63l7 5.03a1 1 0 0 0 1.58-.8zM6 7.96 13 3v10z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::FullScreen => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.75 3a.75.75 0 0 0-.75.75V5.5a.5.5 0 0 1-1 0V3.75C2 2.78 2.78 2 3.75 2H5.5a.5.5 0 0 1 0 1zM10 2.5c0-.28.22-.5.5-.5h1.75c.97 0 1.75.78 1.75 1.75V5.5a.5.5 0 0 1-1 0V3.75a.75.75 0 0 0-.75-.75H10.5a.5.5 0 0 1-.5-.5M2.5 10c.28 0 .5.22.5.5v1.75c0 .41.34.75.75.75H5.5a.5.5 0 0 1 0 1H3.75C2.78 14 2 13.22 2 12.25V10.5c0-.28.22-.5.5-.5m11 0c.28 0 .5.22.5.5v1.75c0 .97-.78 1.75-1.75 1.75H10.5a.5.5 0 0 1 0-1h1.75c.41 0 .75-.34.75-.75V10.5c0-.28.22-.5.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Menu => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 3.5c0-.28.22-.5.5-.5h11a.5.5 0 0 1 0 1h-11a.5.5 0 0 1-.5-.5m0 4c0-.28.22-.5.5-.5h11a.5.5 0 0 1 0 1h-11a.5.5 0 0 1-.5-.5m0 4c0-.28.22-.5.5-.5h11a.5.5 0 0 1 0 1h-11a.5.5 0 0 1-.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Motion => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.47 9.83a.92.92 0 0 0 1.4-.46l.35-1.07A1.7 1.7 0 0 1 8.3 7.22l1.09-.35a.92.92 0 0 0-.04-1.75l-1.07-.35A1.7 1.7 0 0 1 7.2 3.7L6.85 2.6a.9.9 0 0 0-.87-.6q-.3 0-.53.16a1 1 0 0 0-.35.46l-.35 1.09A1.7 1.7 0 0 1 3.7 4.77l-1.08.36a.92.92 0 0 0 0 1.74l1.08.35A1.7 1.7 0 0 1 4.78 8.3l.35 1.08q.1.28.34.45M4 6.26 3.15 6l.87-.28A2.7 2.7 0 0 0 5.7 4l.26-.86.28.87a2.7 2.7 0 0 0 1.72 1.71l.88.27-.86.28a2.7 2.7 0 0 0-1.72 1.72l-.26.85-.28-.86A2.7 2.7 0 0 0 4 6.26m6.52 7.6q.21.14.47.14a.81.81 0 0 0 .76-.55l.25-.76a1.1 1.1 0 0 1 .68-.68l.77-.25a.8.8 0 0 0-.02-1.53l-.77-.25a1.1 1.1 0 0 1-.68-.67l-.25-.78A.8.8 0 0 0 11.1 8a.8.8 0 0 0-.88.54l-.25.77a1.1 1.1 0 0 1-.66.67l-.78.26a.8.8 0 0 0-.38 1.22q.15.21.4.3l.76.25a1.1 1.1 0 0 1 .68.68l.25.77q.09.25.3.4m-.91-2.8L9.44 11l.19-.06a2.1 2.1 0 0 0 1.3-1.32l.05-.18.06.18a2 2 0 0 0 1.32 1.32l.2.06-.18.06a2 2 0 0 0-1.32 1.32l-.06.18-.06-.18a2 2 0 0 0-1.32-1.32",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Sparkle => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.47 9.83a.92.92 0 0 0 1.4-.46l.35-1.07A1.7 1.7 0 0 1 8.3 7.22l1.09-.35a.92.92 0 0 0-.04-1.75l-1.07-.35A1.7 1.7 0 0 1 7.2 3.7L6.85 2.6a.9.9 0 0 0-.87-.6q-.3 0-.53.16a1 1 0 0 0-.35.46l-.35 1.09A1.7 1.7 0 0 1 3.7 4.77l-1.08.36a.92.92 0 0 0 0 1.74l1.08.35A1.7 1.7 0 0 1 4.78 8.3l.35 1.08q.1.28.34.45M4 6.26 3.15 6l.87-.28A2.7 2.7 0 0 0 5.7 4l.26-.86.28.87a2.7 2.7 0 0 0 1.72 1.71l.88.27-.86.28a2.7 2.7 0 0 0-1.72 1.72l-.26.85-.28-.86A2.7 2.7 0 0 0 4 6.26m6.52 7.6q.21.14.47.14a.81.81 0 0 0 .76-.55l.25-.76a1.1 1.1 0 0 1 .68-.68l.77-.25a.8.8 0 0 0-.02-1.53l-.77-.25a1.1 1.1 0 0 1-.68-.67l-.25-.78A.8.8 0 0 0 11.1 8a.8.8 0 0 0-.88.54l-.25.77a1.1 1.1 0 0 1-.66.67l-.78.26a.8.8 0 0 0-.38 1.22q.15.21.4.3l.76.25a1.1 1.1 0 0 1 .68.68l.25.77q.09.25.3.4m-.91-2.8L9.44 11l.19-.06a2.1 2.1 0 0 0 1.3-1.32l.05-.18.06.18a2 2 0 0 0 1.32 1.32l.2.06-.18.06a2 2 0 0 0-1.32 1.32l-.06.18-.06-.18a2 2 0 0 0-1.32-1.32",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Navigation => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2.2 2.5 L14 8 L8.7 9.35 L6.6 14 L5.35 9.35 Z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ScrollUp => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 2c.7 0 1.25.3 1.65.95l6.35 8.75c0 1.4-.9 2.5-1.5 2.5H1.5c-1.4 0-1.5-1.1-1.5-2.5l6.35-8.75C6.75 2.3 7.3 2 8 2 Z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ScrollDown => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M1.5 1.8 H14.5 C15.9 1.8 16 2.9 16 4.3 L9.65 13.05 C9.25 13.7 8.7 14 8 14 C7.3 14 6.75 13.7 6.35 13.05 L0 4.3 C0 2.9 0.1 1.8 1.5 1.8 Z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ScrollMode => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.85 5.85a.5.5 0 1 1-.7-.7l3-3c.2-.2.5-.2.7 0l3 3a.5.5 0 0 1-.7.7L8 3.71v8.58l2.15-2.14a.5.5 0 0 1 .7.7l-3 3a.5.5 0 0 1-.7 0l-3-3a.5.5 0 0 1 .7-.7L7 12.29V3.71z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::TextField => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M6.5 11.5c0-.28.22-.5.5-.5h.5V5H5v.5a.5.5 0 0 1-1 0v-1c0-.28.22-.5.5-.5h7c.28 0 .5.22.5.5v1a.5.5 0 0 1-1 0V5H8.5v6H9a.5.5 0 0 1 0 1H7a.5.5 0 0 1-.5-.5M1 4.5A2.5 2.5 0 0 1 3.5 2h9A2.5 2.5 0 0 1 15 4.5v7a2.5 2.5 0 0 1-2.5 2.5h-9A2.5 2.5 0 0 1 1 11.5zM3.5 3C2.67 3 2 3.67 2 4.5v7c0 .83.67 1.5 1.5 1.5h9c.83 0 1.5-.67 1.5-1.5v-7c0-.83-.67-1.5-1.5-1.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Font => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.75 2c.2 0 .4.13.47.32l1.73 4.61-.55 1.4-.3-.83H3.4l-.44 1.18a.5.5 0 0 1-.94-.36l2.25-6A.5.5 0 0 1 4.75 2m-.97 4.5h1.94l-.97-2.58zM6.7 10.3v.03L5.65 13H5.5a.5.5 0 0 0 0 1h2a.5.5 0 0 0 0-1h-.77l.78-2h3.98l.78 2h-.77a.5.5 0 1 0 0 1h2.01a.5.5 0 0 0 0-1h-.17L9.97 4.32a.5.5 0 0 0-.94 0zm4.4-.3H7.9l1.6-4.13z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Accessibility => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M6.75 3.25a1.25 1.25 0 1 1 2.5 0 1.25 1.25 0 0 1-2.5 0M8 1a2.25 2.25 0 0 0-2.19 2.77L4.2 3.12a1.6 1.6 0 0 0-2.08.87c-.33.81.06 1.74.87 2.07l2.01.8v2.4l-1.81 3.4a1.6 1.6 0 1 0 2.8 1.5L8 10.39l2 3.77a1.6 1.6 0 0 0 2.81-1.5L11 9.26v-2.4l2-.8c.82-.33 1.21-1.26.88-2.07a1.6 1.6 0 0 0-2.08-.87l-1.61.65A2.26 2.26 0 0 0 8 1M3.05 4.37a.6.6 0 0 1 .77-.33l3.43 1.39a2 2 0 0 0 1.5 0l3.43-1.39a.6.6 0 0 1 .77.33c.13.3-.02.64-.32.76l-2 .81a1 1 0 0 0-.63.93v2.38a1 1 0 0 0 .12.47l1.81 3.41a.6.6 0 0 1-1.04.56l-2-3.77a1 1 0 0 0-1.77 0l-2 3.77a.6.6 0 1 1-1.05-.56l1.81-3.4A1 1 0 0 0 6 9.24V6.87a1 1 0 0 0-.63-.93l-2-.8a.6.6 0 0 1-.32-.77",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Save => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4 3a1 1 0 0 0-1 1v8a1 1 0 0 0 1 1V9.5C4 8.67 4.67 8 5.5 8h5c.83 0 1.5.67 1.5 1.5V13a1 1 0 0 0 1-1V5.62a1 1 0 0 0-.3-.7L11.1 3.28a1 1 0 0 0-.71-.29H10v1.5C10 5.33 9.33 6 8.5 6h-2A1.5 1.5 0 0 1 5 4.5V3zm2 0v1.5c0 .28.22.5.5.5h2a.5.5 0 0 0 .5-.5V3zm5 10V9.5a.5.5 0 0 0-.5-.5h-5a.5.5 0 0 0-.5.5V13zM2 4c0-1.1.9-2 2-2h6.38a2 2 0 0 1 1.41.59l1.62 1.62A2 2 0 0 1 14 5.62V12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Copy => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5 6H3.5C2.67 6 2 6.67 2 7.5v5c0 .83.67 1.5 1.5 1.5h4c.83 0 1.5-.67 1.5-1.5V12h1v.5A2.5 2.5 0 0 1 7.5 15h-4A2.5 2.5 0 0 1 1 12.5v-5A2.5 2.5 0 0 1 3.5 5H5zm7.5-5A2.5 2.5 0 0 1 15 3.5v5a2.5 2.5 0 0 1-2.5 2.5h-4A2.5 2.5 0 0 1 6 8.5v-5A2.5 2.5 0 0 1 8.5 1zm-4 1C7.67 2 7 2.67 7 3.5v5c0 .83.67 1.5 1.5 1.5h4c.83 0 1.5-.67 1.5-1.5v-5c0-.83-.67-1.5-1.5-1.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Cut => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11.78 1.08c.23.16.29.47.14.7L9.21 5.85l-.61-.91 2.48-3.72a.5.5 0 0 1 .7-.14m-.95 9.01q.32-.09.67-.09a2.5 2.5 0 1 1-1.57.55L8 7.65l-1.93 2.9a2.5 2.5 0 1 1-.9-.46l2.22-3.35-3.3-4.96a.5.5 0 0 1 .83-.56zM3 12.5a1.5 1.5 0 1 0 3 0 1.5 1.5 0 0 0-3 0m7 0a1.5 1.5 0 1 0 3 0 1.5 1.5 0 0 0-3 0",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Paste => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.09 2H3.5A1.5 1.5 0 0 0 2 3.5v10A1.5 1.5 0 0 0 3.5 15h2.61v-1H3.5a.5.5 0 0 1-.5-.5v-10a.5.5 0 0 1 .5-.5h.59c.2.58.76 1 1.41 1h3c.65 0 1.2-.42 1.41-1h.59a.5.5 0 0 1 .5.5V5h1V3.5A1.5 1.5 0 0 0 10.5 2h-.59c-.2-.58-.76-1-1.41-1h-3c-.65 0-1.2.42-1.41 1m.91.5c0-.28.22-.5.5-.5h3a.5.5 0 0 1 0 1h-3a.5.5 0 0 1-.5-.5M8.5 6C7.67 6 7 6.67 7 7.5v6c0 .83.67 1.5 1.5 1.5h4c.83 0 1.5-.67 1.5-1.5v-6c0-.83-.67-1.5-1.5-1.5zM8 7.5c0-.28.22-.5.5-.5h4c.28 0 .5.22.5.5v6a.5.5 0 0 1-.5.5h-4a.5.5 0 0 1-.5-.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Undo => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3 2.5a.5.5 0 0 1 1 0v3.84l3.17-3.17a4 4 0 0 1 5.66 5.66L7.8 13.85a.5.5 0 0 1-.7-.7l5.02-5.03a3 3 0 1 0-4.24-4.24L4.76 7H8.5a.5.5 0 0 1 0 1H3.6a.6.6 0 0 1-.6-.6z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Redo => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M13 2.5a.5.5 0 0 0-1 0v3.84L8.83 3.17a4 4 0 0 0-5.66 5.66l5.03 5.02a.5.5 0 0 0 .7-.7L3.88 8.12a3 3 0 0 1 4.24-4.24L11.24 7H7.5a.5.5 0 0 0 0 1h4.9a.6.6 0 0 0 .6-.6z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Delete => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7 3h2a1 1 0 0 0-2 0M6 3a2 2 0 1 1 4 0h4a.5.5 0 0 1 0 1h-.56l-1.2 8.84A2.5 2.5 0 0 1 9.74 15h-3.5a2.5 2.5 0 0 1-2.48-2.16L2.57 4H2a.5.5 0 0 1 0-1zm1 3.5a.5.5 0 0 0-1 0v5a.5.5 0 0 0 1 0zM9.5 6c.28 0 .5.22.5.5v5a.5.5 0 0 1-1 0v-5c0-.28.22-.5.5-.5m-4.74 6.7c.1.75.74 1.3 1.49 1.3h3.5a1.5 1.5 0 0 0 1.5-1.3L12.42 4H3.57z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Edit => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M14.24 1.76a2.6 2.6 0 0 0-3.71 0L2.66 9.64q-.57.57-.78 1.35l-.86 3.39a.5.5 0 0 0 .6.6l3.39-.86q.78-.21 1.35-.78l7.88-7.87a2.6 2.6 0 0 0 0-3.7m-3 .71a1.62 1.62 0 1 1 2.29 2.3l-.78.77-2.3-2.29zM9.75 3.96l2.3 2.29-6.4 6.39q-.37.37-.89.5l-2.57.67.66-2.57q.14-.52.51-.9z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Rename => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M9.5 1a.5.5 0 0 1 0 1h-1v12h1a.5.5 0 0 1 0 1h-3a.5.5 0 0 1 0-1h1V2h-1a.5.5 0 0 1 0-1zm-3 3h-3C2.67 4 2 4.67 2 5.5v5c0 .83.67 1.5 1.5 1.5h3v1h-3A2.5 2.5 0 0 1 1 10.5v-5A2.5 2.5 0 0 1 3.5 3h3zm6-1A2.5 2.5 0 0 1 15 5.5v5a2.5 2.5 0 0 1-2.5 2.5h-3v-1h3c.83 0 1.5-.67 1.5-1.5v-5c0-.83-.67-1.5-1.5-1.5h-3V3z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Refresh => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3 8a5 5 0 0 1 9-3h-2a.5.5 0 0 0 0 1h3a.5.5 0 0 0 .5-.5v-3a.5.5 0 0 0-1 0v1.53A5.99 5.99 0 0 0 2 8a6 6 0 0 0 11.98.54.5.5 0 0 0-1-.08A5 5 0 0 1 3 8",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Sync => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.15.65c.2-.2.5-.2.7 0l1.5 1.5c.2.2.2.5 0 .7l-1.5 1.5a.5.5 0 1 1-.7-.7L7.79 3a5 5 0 0 0-2.94 8.88.5.5 0 1 1-.63.78A5.99 5.99 0 0 1 7.8 2l-.65-.65a.5.5 0 0 1 0-.7m3.92 2.76a.5.5 0 0 1 .7-.07A5.99 5.99 0 0 1 8.2 14l.65.65a.5.5 0 0 1-.7.7l-1.5-1.5a.5.5 0 0 1 0-.7l1.5-1.5a.5.5 0 0 1 .7.7l-.64.65a5 5 0 0 0 2.94-8.88.5.5 0 0 1-.08-.7",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Share => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.5 2a.5.5 0 0 1 0 1h-3C3.67 3 3 3.67 3 4.5v7c0 .83.67 1.5 1.5 1.5h7c.83 0 1.5-.67 1.5-1.5v-2a.5.5 0 0 1 1 0v2a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 2 11.5v-7A2.5 2.5 0 0 1 4.5 2zm3.28-.95a.5.5 0 0 1 .53.06l4.5 3.5a.5.5 0 0 1 0 .78l-4.5 3.5a.5.5 0 0 1-.81-.39V7.03c-2.23.23-3.62 1.97-4.4 3.4l-.15.3A.5.5 0 0 1 5 10.5a8.8 8.8 0 0 1 1.54-5.3 5.4 5.4 0 0 1 3.96-2.18V1.5q0-.31.28-.45m.72 2.45a.5.5 0 0 1-.5.5 4.4 4.4 0 0 0-3.66 1.8 7 7 0 0 0-1.15 2.68A6 6 0 0 1 11 6c.28 0 .5.22.5.5v.98L14.69 5 11.5 2.52z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Download => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.5 13h9a.5.5 0 0 1 .09 1H3.5a.5.5 0 0 1-.09-1zh9zM7.91 1H8a.5.5 0 0 1 .5.41v8.89l2.68-2.69a.5.5 0 0 1 .64-.06l.07.06c.17.17.2.44.06.64l-.06.07-3.54 3.53a.5.5 0 0 1-.63.06l-.07-.06L4.1 8.32a.5.5 0 0 1 .64-.77l.07.06L7.5 10.3V1.5a.5.5 0 0 1 .41-.5H8z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Upload => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.5 2a.5.5 0 0 0 0 1h9a.5.5 0 0 0 0-1zm4.85 2.15a.5.5 0 0 0-.7 0l-3.5 3.5a.5.5 0 1 0 .7.7L7.5 5.71v7.79a.5.5 0 0 0 1 0V5.7l2.65 2.65a.5.5 0 0 0 .7-.7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::OpenFile => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 4.5v4.6l.92-1.6A3 3 0 0 1 5.52 6h6.4c-.21-.58-.77-1-1.42-1H7a.5.5 0 0 1-.35-.15l-1.71-1.7A.5.5 0 0 0 4.59 3H3.5C2.67 3 2 3.67 2 4.5M7.07 14H3.5A2.5 2.5 0 0 1 1 11.5v-7A2.5 2.5 0 0 1 3.5 2h1.09c.4 0 .78.16 1.06.44L7.2 4h3.29a2.5 2.5 0 0 1 2.46 2.04 2.5 2.5 0 0 1 1.7 3.71l-1.58 2.75a3 3 0 0 1-2.6 1.5zM5.52 7A2 2 0 0 0 3.8 8L2.2 10.75A1.5 1.5 0 0 0 3.5 13h6.98a2 2 0 0 0 1.73-1l1.59-2.75A1.5 1.5 0 0 0 12.5 7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Folder => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 4.5V6h3.59a.5.5 0 0 0 .35-.15L7.29 4.5 5.94 3.15A.5.5 0 0 0 5.59 3H3.5C2.67 3 2 3.67 2 4.5m-1 0A2.5 2.5 0 0 1 3.5 2h2.09c.4 0 .78.16 1.06.44L8.2 4h4.29A2.5 2.5 0 0 1 15 6.5v5a2.5 2.5 0 0 1-2.5 2.5h-9A2.5 2.5 0 0 1 1 11.5zM2 7v4.5c0 .83.67 1.5 1.5 1.5h9c.83 0 1.5-.67 1.5-1.5v-5c0-.83-.67-1.5-1.5-1.5H8.2L6.66 6.56A1.5 1.5 0 0 1 5.59 7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::FolderOpen => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 4.5v4.6l.92-1.6A3 3 0 0 1 5.52 6h6.4c-.21-.58-.77-1-1.42-1H7a.5.5 0 0 1-.35-.15l-1.71-1.7A.5.5 0 0 0 4.59 3H3.5C2.67 3 2 3.67 2 4.5M7.07 14H3.5A2.5 2.5 0 0 1 1 11.5v-7A2.5 2.5 0 0 1 3.5 2h1.09c.4 0 .78.16 1.06.44L7.2 4h3.29a2.5 2.5 0 0 1 2.46 2.04 2.5 2.5 0 0 1 1.7 3.71l-1.58 2.75a3 3 0 0 1-2.6 1.5zM5.52 7A2 2 0 0 0 3.8 8L2.2 10.75A1.5 1.5 0 0 0 3.5 13h6.98a2 2 0 0 0 1.73-1l1.59-2.75A1.5 1.5 0 0 0 12.5 7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Document => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5 1a2 2 0 0 0-2 2v10c0 1.1.9 2 2 2h6a2 2 0 0 0 2-2V5.41c0-.4-.16-.78-.44-1.06L9.65 1.44A1.5 1.5 0 0 0 8.59 1zM4 3a1 1 0 0 1 1-1h3v2.5C8 5.33 8.67 6 9.5 6H12v7a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zm7.8 2H9.5a.5.5 0 0 1-.5-.5V2.2z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Page => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M9.59 5a.5.5 0 0 0-.09-1H6.41a.5.5 0 0 0 .09 1h3.09M10 8a.5.5 0 0 1-.41.5H6.5a.5.5 0 0 1-.09-1H9.5c.28 0 .5.22.5.5m-.41 3.98A.5.5 0 0 0 9.5 11h-3l-.09.01a.5.5 0 0 0 .09 1h3zM3 3c0-1.1.9-2 2-2h6a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zm8-1H5a1 1 0 0 0-1 1v10a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V3a1 1 0 0 0-1-1M9.59 5a.5.5 0 0 0-.09-1H6.41a.5.5 0 0 0 .09 1h3.09M10 8a.5.5 0 0 1-.41.5H6.5a.5.5 0 0 1-.09-1H9.5c.28 0 .5.22.5.5m-.41 3.98A.5.5 0 0 0 9.5 11h-3l-.09.01a.5.5 0 0 0 .09 1h3z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Tag => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11 6a1 1 0 1 0 0-2 1 1 0 0 0 0 2m-8.41 4.14a2 2 0 0 1 0-2.83L7.33 2.6c.37-.37.88-.58 1.4-.59L12 2A2 2 0 0 1 14 4l-.02 3.37c0 .53-.22 1.03-.6 1.4l-4.66 4.65c-.78.77-2.05.77-2.84 0zm.7-2.12a1 1 0 0 0 0 1.41l3.3 3.28a1 1 0 0 0 1.42 0l4.67-4.65a1 1 0 0 0 .3-.7L13 4a1 1 0 0 0-1-1L8.73 3a1 1 0 0 0-.7.3z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Filter => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 3.5c0-.28.22-.5.5-.5h11a.5.5 0 0 1 0 1h-11a.5.5 0 0 1-.5-.5m2 4c0-.28.22-.5.5-.5h7a.5.5 0 0 1 0 1h-7a.5.5 0 0 1-.5-.5m2 4c0-.28.22-.5.5-.5h3a.5.5 0 0 1 0 1h-3a.5.5 0 0 1-.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Sort => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.85 2.15a.5.5 0 0 0-.7 0l-3 3a.5.5 0 1 0 .7.7L4 3.71v9.79a.5.5 0 0 0 1 0V3.7l2.15 2.15a.5.5 0 1 0 .7-.7zm6.3 11.71c.2.19.5.19.7 0l3-2.9a.5.5 0 1 0-.7-.72L12 12.32V2.5a.5.5 0 0 0-1 0v9.82l-2.15-2.08a.5.5 0 1 0-.7.72z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ZoomIn => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M6.5 4c.28 0 .5.22.5.5V6h1.5a.5.5 0 0 1 0 1H7v1.5a.5.5 0 0 1-1 0V7H4.5a.5.5 0 0 1 0-1H6V4.5c0-.28.22-.5.5-.5m0-3a5.5 5.5 0 0 1 4.23 9.02l3.12 3.13a.5.5 0 1 1-.7.7l-3.13-3.12A5.5 5.5 0 1 1 6.5 1m0 1a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9",
                    rule: FillRule::NonZero,
                }],
            },
            Self::ZoomOut => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.5 6a.5.5 0 0 1 0 1h-4a.5.5 0 0 1 0-1zm-2-5a5.5 5.5 0 0 1 4.23 9.02l3.12 3.13a.5.5 0 1 1-.7.7l-3.13-3.12A5.5 5.5 0 1 1 6.5 1m0 1a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Heart => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.54 3.95a3.25 3.25 0 0 0-4.6-.01 3.25 3.25 0 0 0 .02 4.6l4.7 4.7c.2.2.52.2.71 0l4.69-4.68a3.25 3.25 0 0 0-4.61-4.6l-.46.44zm4.8 3.9-4.32 4.33-4.36-4.36a2.25 2.25 0 0 1 0-3.18c.87-.87 2.3-.87 3.17.01l.81.81c.2.2.53.2.72 0l.79-.8c.88-.88 2.3-.87 3.19.01.88.88.88 2.3 0 3.18",
                    rule: FillRule::NonZero,
                }],
            },
            Self::HeartFill => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.54 3.95a3.25 3.25 0 0 0-4.6-.01 3.25 3.25 0 0 0 .02 4.6l4.7 4.7c.2.2.52.2.71 0l4.69-4.68a3.25 3.25 0 0 0-4.61-4.6l-.46.44z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Star => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.2 2.1a.9.9 0 0 1 1.6 0l1.53 3.08 3.4.5a.9.9 0 0 1 .5 1.53l-2.46 2.4.58 3.39a.9.9 0 0 1-1.3.95L8 12.35l-3.04 1.6a.9.9 0 0 1-1.3-.95l.57-3.39-2.46-2.4a.9.9 0 0 1 .5-1.53l3.4-.5zm.8.63L6.55 5.67a.9.9 0 0 1-.68.5l-3.25.47 2.35 2.3c.21.2.3.5.26.79l-.56 3.24 2.91-1.53a.9.9 0 0 1 .84 0l2.9 1.53-.55-3.24a.9.9 0 0 1 .26-.8l2.36-2.3-3.26-.46a.9.9 0 0 1-.67-.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Favorite => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.2 2.1a.9.9 0 0 1 1.6 0l1.53 3.08 3.4.5a.9.9 0 0 1 .5 1.53l-2.46 2.4.58 3.39a.9.9 0 0 1-1.3.95L8 12.35l-3.04 1.6a.9.9 0 0 1-1.3-.95l.57-3.39-2.46-2.4a.9.9 0 0 1 .5-1.53l3.4-.5zm.8.63L6.55 5.67a.9.9 0 0 1-.68.5l-3.25.47 2.35 2.3c.21.2.3.5.26.79l-.56 3.24 2.91-1.53a.9.9 0 0 1 .84 0l2.9 1.53-.55-3.24a.9.9 0 0 1 .26-.8l2.36-2.3-3.26-.46a.9.9 0 0 1-.67-.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::StarFill => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.2 2.1a.9.9 0 0 1 1.6 0l1.53 3.08 3.4.5a.9.9 0 0 1 .5 1.53l-2.46 2.4.58 3.39a.9.9 0 0 1-1.3.95L8 12.35l-3.04 1.6a.9.9 0 0 1-1.3-.95l.57-3.39-2.46-2.4a.9.9 0 0 1 .5-1.53l3.4-.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::StarHalf => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.67 5.18 7.2 2.1c.17-.33.49-.5.81-.5s.64.17.8.5l1.53 3.08 3.4.5a.9.9 0 0 1 .5 1.53l-2.46 2.4.58 3.39a.9.9 0 0 1-1.3.95L8 12.35l-3.04 1.6a.9.9 0 0 1-1.3-.95l.57-3.39-2.46-2.4a.9.9 0 0 1 .5-1.53zM8 11.34a1 1 0 0 1 .42.1l2.9 1.53-.55-3.24a.9.9 0 0 1 .26-.8l2.36-2.3-3.26-.46a.9.9 0 0 1-.67-.5L8 2.73z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Like => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.74 1.98c.17-.7.94-1.18 1.67-.9h.01c.31.1.6.31.82.54.4.4.77 1.05.77 2.03 0 .56-.14 1.32-.27 1.9l-.1.45h.85a2.5 2.5 0 0 1 2.46 2.97l-.61 3.2a3.5 3.5 0 0 1-4.36 2.7l-5.21-1.41a2 2 0 0 1-1.44-1.56l-.3-1.56c-.2-1.02.44-1.95 1.29-2.36 2.96-1.45 4.05-4.47 4.42-6m1.32.03a.2.2 0 0 0-.2.02.3.3 0 0 0-.15.19c-.39 1.61-1.58 5-4.95 6.65-.54.27-.84.8-.75 1.29l.3 1.55a1 1 0 0 0 .72.78l5.21 1.42a2.5 2.5 0 0 0 3.11-1.94l.62-3.19A1.5 1.5 0 0 0 11.49 7H10a.5.5 0 0 1-.47-.63v-.02a12 12 0 0 0 .25-1c.13-.6.24-1.26.24-1.7 0-.7-.25-1.1-.48-1.33a2 2 0 0 0-.42-.29z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Dislike => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8.98 1.12a3.5 3.5 0 0 1 4.36 2.72l.6 3.19A2.5 2.5 0 0 1 11.5 10h-.85l.1.44c.13.59.27 1.35.27 1.9 0 .99-.37 1.64-.77 2.04a3 3 0 0 1-.73.5l-.09.04c-.74.28-1.51-.2-1.68-.9-.37-1.53-1.46-4.55-4.42-6-.85-.41-1.48-1.34-1.29-2.36l.3-1.56a2 2 0 0 1 1.44-1.56zm3.37 2.9A2.5 2.5 0 0 0 9.24 2.1L4.03 3.5a1 1 0 0 0-.72.78l-.3 1.55c-.09.5.2 1.02.75 1.29 3.37 1.64 4.56 5.04 4.95 6.65a.3.3 0 0 0 .15.2q.1.04.2 0l.15-.06q.13-.07.32-.24c.23-.23.48-.63.48-1.33 0-.44-.11-1.1-.24-1.7l-.23-.94c-.05-.18-.06-.36.06-.51A.5.5 0 0 1 10 9h1.5a1.5 1.5 0 0 0 1.47-1.78z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Lock => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1a3 3 0 0 1 3 3v2a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8c0-1.1.9-2 2-2V4a3 3 0 0 1 3-3M5 7a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1zm3 2.5a1 1 0 1 1 0 2 1 1 0 0 1 0-2M8 2a2 2 0 0 0-2 2v2h4V4a2 2 0 0 0-2-2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Unlock => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M12 1a3 3 0 0 1 3 3v.5a.5.5 0 0 1-1 0V4a2 2 0 1 0-4 0v2h1a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8c0-1.1.9-2 2-2h4V4a3 3 0 0 1 3-3M5 7a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1h6a1 1 0 0 0 1-1V8a1 1 0 0 0-1-1zm3 2.5a1 1 0 1 1 0 2 1 1 0 0 1 0-2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Link => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M9.5 4h1a3.5 3.5 0 0 1 .2 7H9.5a.5.5 0 0 1-.1-.99h.1l1-.01a2.5 2.5 0 0 0 .16-5H9.5a.5.5 0 0 1-.09-1zh1zm-4 0h1a.5.5 0 0 1 .09 1H5.5a2.5 2.5 0 0 0-.16 5H6.5a.5.5 0 0 1 .09 1H5.5a3.5 3.5 0 0 1-.2-7zh1zm0 3h5a.5.5 0 0 1 .09 1H5.5a.5.5 0 0 1-.09-1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::OpenInNewWindow => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4.5 3C3.67 3 3 3.67 3 4.5v7c0 .83.67 1.5 1.5 1.5h7c.83 0 1.5-.67 1.5-1.5V9.27a.5.5 0 0 1 1 0v2.23a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 2 11.5v-7A2.5 2.5 0 0 1 4.5 2h2.23a.5.5 0 0 1 0 1zm4.27-.5c0-.28.22-.5.5-.5h4.23c.28 0 .5.22.5.5v4.23a.5.5 0 0 1-1 0V3.71L9.62 7.08a.5.5 0 1 1-.7-.7L12.29 3H9.27a.5.5 0 0 1-.5-.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Print => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4 3.5C4 2.67 4.67 2 5.5 2h5c.83 0 1.5.67 1.5 1.5V4h1a2 2 0 0 1 2 2v4.5c0 .83-.67 1.5-1.5 1.5H12v.5c0 .83-.67 1.5-1.5 1.5h-5A1.5 1.5 0 0 1 4 12.5V12H2.5A1.5 1.5 0 0 1 1 10.5V6c0-1.1.9-2 2-2h1zM4 11v-.5C4 9.67 4.67 9 5.5 9h5c.83 0 1.5.67 1.5 1.5v.5h1.5a.5.5 0 0 0 .5-.5V6a1 1 0 0 0-1-1H3a1 1 0 0 0-1 1v4.5c0 .28.22.5.5.5zm1-7h6v-.5a.5.5 0 0 0-.5-.5h-5a.5.5 0 0 0-.5.5zm0 6.5v2c0 .28.22.5.5.5h5a.5.5 0 0 0 .5-.5v-2a.5.5 0 0 0-.5-.5h-5a.5.5 0 0 0-.5.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Send => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M1.18 1.12a.5.5 0 0 1 .54-.07l13 6.5a.5.5 0 0 1 0 .9l-13 6.5a.5.5 0 0 1-.7-.6L2.98 8 1.02 1.65a.5.5 0 0 1 .16-.53M3.87 8.5l-1.55 5.03L13.38 8 2.32 2.47 3.87 7.5H9.5a.5.5 0 0 1 0 1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Mail => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2 6.04V11c0 1.1.9 2 2 2h8a2 2 0 0 0 2-2V5a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2zM4 4h8a1 1 0 0 1 1 1v.74l-5 2.7-5-2.7V5a1 1 0 0 1 1-1M3 6.88l4.76 2.56a.5.5 0 0 0 .48 0L13 6.88V11a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Person => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11.5 8c.83 0 1.5.67 1.5 1.5v.5c0 1.97-1.86 4-5 4s-5-2.03-5-4v-.5C3 8.67 3.67 8 4.5 8zm0 1h-7a.5.5 0 0 0-.5.5v.5c0 1.44 1.43 3 4 3s4-1.56 4-3v-.5a.5.5 0 0 0-.5-.5M8 1.5A2.75 2.75 0 1 1 8 7a2.75 2.75 0 0 1 0-5.5m0 1A1.75 1.75 0 1 0 8 6a1.75 1.75 0 0 0 0-3.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::People => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.5 9a2 2 0 0 1 2 2c0 .97-.6 1.73-1.41 2.23-.82.5-1.91.77-3.09.77a6 6 0 0 1-3.09-.77C1.1 12.73.5 11.97.5 11c0-1.1.9-2 2-2zm-5 1a1 1 0 0 0-1 1c0 .5.3 1 .93 1.38S3.97 13 5 13s1.94-.24 2.57-.62q.94-.6.93-1.38a1 1 0 0 0-1-1zm11.65-1a1.5 1.5 0 0 1 1.35 1.5c0 .77-.47 1.4-1.1 1.83-.64.42-1.49.67-2.4.67a5 5 0 0 1-1.92-.4q.24-.43.35-.95.66.33 1.57.35c.74 0 1.4-.2 1.84-.5.46-.3.66-.67.66-1a.5.5 0 0 0-.4-.49L14 10h-3.67a3 3 0 0 0-.58-.98L10 9h4.15m-1.92-5.5a2.25 2.25 0 0 1 2.02 2.25v.23A2.25 2.25 0 0 1 12 8L11.77 8a2.25 2.25 0 0 1-2-2.01l-.02-.23c0-1.24 1-2.25 2.25-2.25zM5 2.5A2.75 2.75 0 1 1 5 8a2.75 2.75 0 0 1 0-5.5m7 2A1.25 1.25 0 1 0 12 7a1.25 1.25 0 0 0 0-2.5m-7-1A1.75 1.75 0 1 0 5 7a1.75 1.75 0 0 0 0-3.5",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Contact => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M1 4.75C1 3.78 1.78 3 2.75 3h10.5c.97 0 1.75.78 1.75 1.75v6.5c0 .97-.78 1.75-1.75 1.75H2.75C1.78 13 1 12.22 1 11.25zM2.75 4a.75.75 0 0 0-.75.75v6.5c0 .41.34.75.75.75h10.5c.41 0 .75-.34.75-.75v-6.5a.75.75 0 0 0-.75-.75zM9.5 6a.5.5 0 0 0 0 1h3a.5.5 0 0 0 0-1zm0 3a.5.5 0 0 0 0 1h3a.5.5 0 0 0 0-1zM5.26 7.71a1.36 1.36 0 1 0 0-2.71 1.36 1.36 0 0 0 0 2.71m-1.4.68a.86.86 0 0 0-.86.86c0 .77.52 1.43 1.27 1.62l.05.01q.95.24 1.88 0h.06a1.7 1.7 0 0 0 1.26-1.63.86.86 0 0 0-.86-.86z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Color => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.5 5.5a.5.5 0 1 0 0-1 .5.5 0 0 0 0 1m2.5 0a.5.5 0 1 1-1 0 .5.5 0 0 1 1 0M11.5 7a.5.5 0 1 1-1 0 .5.5 0 0 1 1 0M11 9.5a.5.5 0 1 0 0-1 .5.5 0 0 0 0 1m-.5 1.5a.5.5 0 1 1-1 0 .5.5 0 0 1 1 0M8 2a6 6 0 0 0-6 6c0 1.1.9 2 2 2 .7 0 1.09-.38 1.34-.63l.01-.02C5.6 9.11 5.72 9 6 9a1 1 0 0 1 1 1v1a3 3 0 0 0 3 3c1.33 0 2.35-.75 3.02-1.85.65-1.1.98-2.57.98-4.15a6 6 0 0 0-6-6M3 8a5 5 0 0 1 10 0c0 1.46-.3 2.74-.84 3.63Q11.36 12.98 10 13a2 2 0 0 1-2-2v-1a2 2 0 0 0-2-2c-.7 0-1.09.38-1.34.63l-.01.02C4.4 8.89 4.28 9 4 9a1 1 0 0 1-1-1",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Eyedropper => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M13.43 2.57q.28.28.42.63.15.36.15.74a2 2 0 0 1-.57 1.46l-.7.7.25.26a1.14 1.14 0 0 1 0 1.6l-.59.58a1.14 1.14 0 0 1-1.6 0l-.25-.25-4.94 4.93a.5.5 0 0 1-.35.15h-.53l-1.29.55a1.03 1.03 0 0 1-1.35-1.35l.55-1.29v-.53a.5.5 0 0 1 .15-.35l4.94-4.95-.26-.25a1.14 1.14 0 0 1 0-1.6l.6-.59a1.14 1.14 0 0 1 1.6 0l.25.26.7-.7A2 2 0 0 1 11.98 2a2 2 0 0 1 1.45.57m-5 3.6-4.8 4.78v.43a1 1 0 0 1-.03.2L3 12.96l1.41-.56a1 1 0 0 1 .2-.04h.43l4.79-4.79zm4.3-1.49q.12-.13.2-.3a1 1 0 0 0 .07-.36 1 1 0 0 0-.28-.74 1 1 0 0 0-.67-.28 1 1 0 0 0-.73.28l-1.05 1.05a.5.5 0 0 1-.71 0l-.61-.6-.05-.03-.05-.01h-.06l-.04.04-.58.58a.1.1 0 0 0-.04.1l.04.09 3.33 3.33.04.03.05.01a.1.1 0 0 0 .1-.04l.58-.58.03-.05.01-.05a.1.1 0 0 0-.04-.1l-.6-.6a.5.5 0 0 1 0-.7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Brightness => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1c.28 0 .5.22.5.5v1a.5.5 0 0 1-1 0v-1c0-.28.22-.5.5-.5m0 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6m0-1a2 2 0 1 1 0-4 2 2 0 0 1 0 4m6.5-1.5a.5.5 0 0 0 0-1h-1a.5.5 0 0 0 0 1zM8 13c.28 0 .5.22.5.5v1a.5.5 0 0 1-1 0v-1c0-.28.22-.5.5-.5M2.5 8.5a.5.5 0 0 0 0-1h-1a.5.5 0 0 0 0 1zm.65-5.35c.2-.2.5-.2.7 0l1 1a.5.5 0 1 1-.7.7l-1-1a.5.5 0 0 1 0-.7m.7 9.7a.5.5 0 1 1-.7-.7l1-1a.5.5 0 1 1 .7.7zm9-9.7a.5.5 0 0 0-.7 0l-1 1a.5.5 0 0 0 .7.7l1-1a.5.5 0 0 0 0-.7m-.7 9.7a.5.5 0 0 0 .7-.7l-1-1a.5.5 0 0 0-.7.7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::QuietHours => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1a7 7 0 1 1-6.46 9.7A.5.5 0 0 1 2 10a6 6 0 0 0 5.53-8.3A.5.5 0 0 1 8 1m.72 1.04a7 7 0 0 1-5.94 8.92 6 6 0 1 0 5.94-8.92",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Sunny => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1c.28 0 .5.22.5.5v1a.5.5 0 0 1-1 0v-1c0-.28.22-.5.5-.5m0 10a3 3 0 1 0 0-6 3 3 0 0 0 0 6m0-1a2 2 0 1 1 0-4 2 2 0 0 1 0 4m6.5-1.5a.5.5 0 0 0 0-1h-1a.5.5 0 0 0 0 1zM8 13c.28 0 .5.22.5.5v1a.5.5 0 0 1-1 0v-1c0-.28.22-.5.5-.5M2.5 8.5a.5.5 0 0 0 0-1h-1a.5.5 0 0 0 0 1zm.65-5.35c.2-.2.5-.2.7 0l1 1a.5.5 0 1 1-.7.7l-1-1a.5.5 0 0 1 0-.7m.7 9.7a.5.5 0 1 1-.7-.7l1-1a.5.5 0 0 1 .7.7zm9-9.7a.5.5 0 0 0-.7 0l-1 1a.5.5 0 0 0 .7.7l1-1a.5.5 0 0 0 0-.7m-.7 9.7a.5.5 0 0 0 .7-.7l-1-1a.5.5 0 0 0-.7.7z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Contrast => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1a7 7 0 1 1 0 14A7 7 0 0 1 8 1m0 1a6 6 0 0 0-6 6h12a6 6 0 0 0-6-6",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Code => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M10.03 1.32a.5.5 0 0 1 .94.36l-5 13a.5.5 0 0 1-.94-.36zM3.65 4.65a.5.5 0 0 1 .7.7L1.71 8l2.64 2.65a.5.5 0 0 1-.7.7l-3-3a.5.5 0 0 1 0-.7zm8 0c.2-.2.5-.2.7 0l3 3c.2.2.2.5 0 .7l-3 3a.5.5 0 0 1-.7-.7L14.29 8l-2.64-2.65a.5.5 0 0 1 0-.7",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Help => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 1a7 7 0 1 1 0 14A7 7 0 0 1 8 1m0 1a6 6 0 1 0 0 12A6 6 0 0 0 8 2m0 8.5A.75.75 0 1 1 8 12a.75.75 0 0 1 0-1.5M8 4a2 2 0 0 1 1.67 3.09c-.17.25-.42.46-.57.6q-.26.24-.41.54c-.1.22-.19.53-.19 1.02a.5.5 0 0 1-1 0q0-.89.28-1.45c.18-.37.42-.62.62-.82.23-.22.35-.32.46-.47A1 1 0 0 0 9 6a1 1 0 0 0-2 0 .5.5 0 0 1-1 0c0-1.1.9-2 2-2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Flag => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4 9V3h8.03l-1.94 2.7a.5.5 0 0 0 0 .6L12.03 9zm0 1h9a.5.5 0 0 0 .4-.8L11.12 6l2.3-3.2A.5.5 0 0 0 13 2H3.5a.5.5 0 0 0-.5.5v11a.5.5 0 0 0 1 0z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Bookmark => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.78 13.92A.5.5 0 0 1 3 13.5V4.01c0-1.1.9-2 2-2L11 2a2 2 0 0 1 2 2v9.5a.5.5 0 0 1-.78.42L8 11.1zM12 4v-.12A1 1 0 0 0 11 3l-6 .01a1 1 0 0 0-1 1v8.56l3.72-2.49a.5.5 0 0 1 .56 0L12 12.57z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Attach => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M2.28 7.98a.5.5 0 0 0 .86.35l4.6-4.6A2.5 2.5 0 0 1 12 5.5a2.5 2.5 0 0 1-.73 1.77l-5.3 5.3a1 1 0 0 1-1.71-.7 1 1 0 0 1 .3-.71l5.3-5.3a.5.5 0 0 0-.7-.7l-5.32 5.29a2 2 0 1 0 2.83 2.83l5.3-5.3A3.49 3.49 0 0 0 9.5 2c-.9 0-1.8.34-2.48 1.02l-4.6 4.6a.5.5 0 0 0-.14.35",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Camera => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11 8a3 3 0 1 1-6 0 3 3 0 0 1 6 0m-1 0a2 2 0 1 0-4 0 2 2 0 0 0 4 0M6.62 2a1.5 1.5 0 0 0-1.34.83L4.69 4H4a2 2 0 0 0-2 2v5c0 1.1.9 2 2 2h8a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-.7l-.58-1.17A1.5 1.5 0 0 0 9.38 2zm-.45 1.28A.5.5 0 0 1 6.62 3h2.76q.3 0 .45.28l.72 1.44A.5.5 0 0 0 11 5h1a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1h1a.5.5 0 0 0 .45-.28z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Photo => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M11.5 5.5a1 1 0 1 1-2 0 1 1 0 0 1 2 0M2 4.5A2.5 2.5 0 0 1 4.5 2h7A2.5 2.5 0 0 1 14 4.5v7a2.5 2.5 0 0 1-2.5 2.5h-7A2.5 2.5 0 0 1 2 11.5zM4.5 3C3.67 3 3 3.67 3 4.5v7q0 .35.15.65L6.8 8.49a1.7 1.7 0 0 1 2.4 0l3.65 3.66q.15-.3.15-.65v-7c0-.83-.67-1.5-1.5-1.5zm7.65 9.85L8.5 9.2a.7.7 0 0 0-1 0l-3.65 3.65q.3.15.65.15h7q.35 0 .65-.15",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Music => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M12 5.21v5.06A2 2 0 1 0 13 12V1.93a.8.8 0 0 0-1.07-.76l-6.4 2.29A.8.8 0 0 0 5 4.2v7.06A2 2 0 1 0 6 13V7.35zm0-1.06L6 6.29V4.35l6-2.14zM11 11a1 1 0 1 1 0 2 1 1 0 0 1 0-2m-7 1a1 1 0 1 1 0 2 1 1 0 0 1 0-2",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Video => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M3.5 3A2.5 2.5 0 0 0 1 5.5v5A2.5 2.5 0 0 0 3.5 13h5a2.5 2.5 0 0 0 2.5-2.5v-.13l2.04 1.4c.82.58 1.96-.01 1.96-1.02v-5.5c0-1-1.14-1.6-1.96-1.03L11 5.62V5.5A2.5 2.5 0 0 0 8.5 3zM11 6.84l2.6-1.8c.17-.1.4.01.4.21v5.5c0 .2-.23.32-.4.2L11 9.16zM2 5.5C2 4.67 2.67 4 3.5 4h5c.83 0 1.5.67 1.5 1.5v5c0 .83-.67 1.5-1.5 1.5h-5A1.5 1.5 0 0 1 2 10.5z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Globe => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M8 14A6 6 0 1 0 8 2a6 6 0 0 0 0 12M8 3c.37 0 .88.36 1.31 1.32q.14.3.26.68H6.43q.12-.37.26-.68C7.12 3.36 7.63 3 8 3m-2.22.9q-.23.5-.4 1.1H4a5 5 0 0 1 2.04-1.6q-.14.24-.26.5M5.16 6a12 12 0 0 0 0 4H3.42a5 5 0 0 1 0-4zm.22 5a8 8 0 0 0 .66 1.6A5 5 0 0 1 4 11zm1.05 0h3.14a6 6 0 0 1-.26.68C8.88 12.64 8.37 13 8 13s-.88-.36-1.31-1.32a6 6 0 0 1-.26-.68m3.4-1H6.17a11 11 0 0 1 0-4h3.64a11 11 0 0 1 0 4m.79 1H12a5 5 0 0 1-2.04 1.6q.15-.24.26-.5.23-.5.4-1.1m1.96-1h-1.74a12 12 0 0 0 0-4h1.74a5 5 0 0 1 0 4M9.96 3.4c.81.35 1.52.9 2.04 1.6h-1.38a8 8 0 0 0-.66-1.6",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Wifi => &IconSpec {
                view_box: 16.0,
                primitives: &[
                    IconPrimitive::Fill {
                        d: "M8 12.85A1.35 1.35 0 1 0 8 10.15a1.35 1.35 0 0 0 0 2.7",
                        rule: FillRule::NonZero,
                    },
                    IconPrimitive::Stroke {
                        d: "M4.08 10 A4.2 4.2 0 0 1 11.92 10",
                        width: 1.40,
                        cap: LineCap::Round,
                    },
                    IconPrimitive::Stroke {
                        d: "M2.1 8.1 A6.8 6.8 0 0 1 13.9 8.1",
                        width: 1.40,
                        cap: LineCap::Round,
                    },
                    IconPrimitive::Stroke {
                        d: "M0 5.5 A10 10 0 0 1 16 5.5",
                        width: 1.40,
                        cap: LineCap::Round,
                    },
                ],
            },
            Self::Bluetooth => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M7.29 1.05a.5.5 0 0 1 .53.06l4 3.25a.5.5 0 0 1 0 .78L8.29 8l3.53 2.86a.5.5 0 0 1 0 .78l-4 3.25A.5.5 0 0 1 7 14.5V9.05l-3.18 2.59a.5.5 0 0 1-.64-.78L6.71 8 3.18 5.14a.5.5 0 1 1 .64-.78L7 6.95V1.5q.01-.31.29-.45m.71 8v4.4l2.7-2.2zm0-2.1 2.7-2.2L8 2.55z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::Battery => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M4 6h7.5v4H4zm9.5.5h.5c.28 0 .5.22.5.5v2a.5.5 0 0 1-.5.5h-.5v.5a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6c0-1.1.9-2 2-2h7.5a2 2 0 0 1 2 2zm-2 4.5a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v4a1 1 0 0 0 1 1z",
                    rule: FillRule::NonZero,
                }],
            },
            Self::CalendarDay => &IconSpec {
                view_box: 16.0,
                primitives: &[IconPrimitive::Fill {
                    d: "M5.5 5a.5.5 0 0 0 0 1h5a.5.5 0 0 0 0-1zm0 3a.5.5 0 0 0-.5.5v2c0 .28.22.5.5.5h5a.5.5 0 0 0 .5-.5v-2a.5.5 0 0 0-.5-.5zm.5 2V9h4v1zm8-5.5A2.5 2.5 0 0 0 11.5 2h-7A2.5 2.5 0 0 0 2 4.5v7A2.5 2.5 0 0 0 4.5 14h7a2.5 2.5 0 0 0 2.5-2.5zm-11 7v-7C3 3.67 3.67 3 4.5 3h7c.83 0 1.5.67 1.5 1.5v7c0 .83-.67 1.5-1.5 1.5h-7A1.5 1.5 0 0 1 3 11.5",
                    rule: FillRule::NonZero,
                }],
            },
        }
    }
}
