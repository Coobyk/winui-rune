//! Bundled Lucide icon geometry (https://lucide.dev), ISC licensed.
//!
//! Path data is derived from `lucide-static` SVG sources. Lucide icons are drawn on a
//! 24x24 view box with a nominal 2-unit stroke, round caps, and round joins. Rune's
//! `LineCap::Round` rounds polyline joints as well as caps, matching Lucide's
//! `stroke-linejoin="round"`.

use crate::{IconPrimitive, IconSpec};
use rune::{Color, El, Shape};

/// A bundled Lucide icon.
///
/// Lucide icons are stroke-based: every variant renders its geometry as round-capped
/// strokes of nominal width 2 on a 24x24 view box. [`LucideIcon::shape`] and
/// [`LucideIcon::el`] scale that stroke proportionally to the requested size, with the
/// same small-size hairline floor used by [`crate::FluentIcon`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LucideIcon {
    Minus,
    Square,
    Copy,
    X,
    Menu,
    ArrowLeft,
    ArrowRight,
    Check,
    ChevronUp,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    CircleX,
    Plus,
    Ellipsis,
    EllipsisVertical,
    Search,
    Eye,
    EyeOff,
    ArrowUp,
    ArrowDown,
    GripHorizontal,
    GripVertical,
    Info,
    CircleCheck,
    TriangleAlert,
    Bell,
    BellRing,
    Pin,
    PinOff,
    House,
    Settings,
    LayoutGrid,
    Pencil,
    SquareMinus,
    List,
    Library,
    Calendar,
    CalendarDays,
    Clock,
    MessageSquare,
    Grid2x2,
    Play,
    Pause,
    Volume2,
    VolumeX,
    SkipForward,
    SkipBack,
    Maximize2,
    Sparkles,
    Sparkle,
    Navigation,
    ChevronsUp,
    ChevronsDown,
    ChevronsUpDown,
    TextCursorInput,
    Type,
    Accessibility,
    Save,
    Scissors,
    ClipboardPaste,
    Undo2,
    Redo2,
    Trash2,
    PenLine,
    RefreshCw,
    ArrowLeftRight,
    Share2,
    Download,
    Upload,
    File,
    Folder,
    FolderOpen,
    FileText,
    Tag,
    Funnel,
    ArrowUpDown,
    ZoomIn,
    ZoomOut,
    Heart,
    Star,
    ThumbsUp,
    ThumbsDown,
    Lock,
    Unlock,
    Link,
    ExternalLink,
    Printer,
    Send,
    Mail,
    User,
    Users,
    Contact,
    Palette,
    Pipette,
    SunMedium,
    Moon,
    Sun,
    Contrast,
    Code,
    CircleQuestionMark,
    Flag,
    Bookmark,
    Paperclip,
    Camera,
    Image,
    Music,
    Video,
    Globe,
    Wifi,
    Bluetooth,
    Battery,
}

impl LucideIcon {
    /// Every bundled icon, in stable catalog order.
    pub const ALL: &'static [LucideIcon] = &[
        Self::Minus,
        Self::Square,
        Self::Copy,
        Self::X,
        Self::Menu,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::Check,
        Self::ChevronUp,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::CircleX,
        Self::Plus,
        Self::Ellipsis,
        Self::EllipsisVertical,
        Self::Search,
        Self::Eye,
        Self::EyeOff,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::GripHorizontal,
        Self::GripVertical,
        Self::Info,
        Self::CircleCheck,
        Self::TriangleAlert,
        Self::Bell,
        Self::BellRing,
        Self::Pin,
        Self::PinOff,
        Self::House,
        Self::Settings,
        Self::LayoutGrid,
        Self::Pencil,
        Self::SquareMinus,
        Self::List,
        Self::Library,
        Self::Calendar,
        Self::CalendarDays,
        Self::Clock,
        Self::MessageSquare,
        Self::Grid2x2,
        Self::Play,
        Self::Pause,
        Self::Volume2,
        Self::VolumeX,
        Self::SkipForward,
        Self::SkipBack,
        Self::Maximize2,
        Self::Sparkles,
        Self::Sparkle,
        Self::Navigation,
        Self::ChevronsUp,
        Self::ChevronsDown,
        Self::ChevronsUpDown,
        Self::TextCursorInput,
        Self::Type,
        Self::Accessibility,
        Self::Save,
        Self::Scissors,
        Self::ClipboardPaste,
        Self::Undo2,
        Self::Redo2,
        Self::Trash2,
        Self::PenLine,
        Self::RefreshCw,
        Self::ArrowLeftRight,
        Self::Share2,
        Self::Download,
        Self::Upload,
        Self::File,
        Self::Folder,
        Self::FolderOpen,
        Self::FileText,
        Self::Tag,
        Self::Funnel,
        Self::ArrowUpDown,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Heart,
        Self::Star,
        Self::ThumbsUp,
        Self::ThumbsDown,
        Self::Lock,
        Self::Unlock,
        Self::Link,
        Self::ExternalLink,
        Self::Printer,
        Self::Send,
        Self::Mail,
        Self::User,
        Self::Users,
        Self::Contact,
        Self::Palette,
        Self::Pipette,
        Self::SunMedium,
        Self::Moon,
        Self::Sun,
        Self::Contrast,
        Self::Code,
        Self::CircleQuestionMark,
        Self::Flag,
        Self::Bookmark,
        Self::Paperclip,
        Self::Camera,
        Self::Image,
        Self::Music,
        Self::Video,
        Self::Globe,
        Self::Wifi,
        Self::Bluetooth,
        Self::Battery,
    ];

    /// The Lucide icon name (kebab-case) this variant was generated from.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Minus => "minus",
            Self::Square => "square",
            Self::Copy => "copy",
            Self::X => "x",
            Self::Menu => "menu",
            Self::ArrowLeft => "arrow-left",
            Self::ArrowRight => "arrow-right",
            Self::Check => "check",
            Self::ChevronUp => "chevron-up",
            Self::ChevronDown => "chevron-down",
            Self::ChevronLeft => "chevron-left",
            Self::ChevronRight => "chevron-right",
            Self::CircleX => "circle-x",
            Self::Plus => "plus",
            Self::Ellipsis => "ellipsis",
            Self::EllipsisVertical => "ellipsis-vertical",
            Self::Search => "search",
            Self::Eye => "eye",
            Self::EyeOff => "eye-off",
            Self::ArrowUp => "arrow-up",
            Self::ArrowDown => "arrow-down",
            Self::GripHorizontal => "grip-horizontal",
            Self::GripVertical => "grip-vertical",
            Self::Info => "info",
            Self::CircleCheck => "circle-check",
            Self::TriangleAlert => "triangle-alert",
            Self::Bell => "bell",
            Self::BellRing => "bell-ring",
            Self::Pin => "pin",
            Self::PinOff => "pin-off",
            Self::House => "house",
            Self::Settings => "settings",
            Self::LayoutGrid => "layout-grid",
            Self::Pencil => "pencil",
            Self::SquareMinus => "square-minus",
            Self::List => "list",
            Self::Library => "library",
            Self::Calendar => "calendar",
            Self::CalendarDays => "calendar-days",
            Self::Clock => "clock",
            Self::MessageSquare => "message-square",
            Self::Grid2x2 => "grid-2x2",
            Self::Play => "play",
            Self::Pause => "pause",
            Self::Volume2 => "volume-2",
            Self::VolumeX => "volume-x",
            Self::SkipForward => "skip-forward",
            Self::SkipBack => "skip-back",
            Self::Maximize2 => "maximize-2",
            Self::Sparkles => "sparkles",
            Self::Sparkle => "sparkle",
            Self::Navigation => "navigation",
            Self::ChevronsUp => "chevrons-up",
            Self::ChevronsDown => "chevrons-down",
            Self::ChevronsUpDown => "chevrons-up-down",
            Self::TextCursorInput => "text-cursor-input",
            Self::Type => "type",
            Self::Accessibility => "accessibility",
            Self::Save => "save",
            Self::Scissors => "scissors",
            Self::ClipboardPaste => "clipboard-paste",
            Self::Undo2 => "undo-2",
            Self::Redo2 => "redo-2",
            Self::Trash2 => "trash-2",
            Self::PenLine => "pen-line",
            Self::RefreshCw => "refresh-cw",
            Self::ArrowLeftRight => "arrow-left-right",
            Self::Share2 => "share-2",
            Self::Download => "download",
            Self::Upload => "upload",
            Self::File => "file",
            Self::Folder => "folder",
            Self::FolderOpen => "folder-open",
            Self::FileText => "file-text",
            Self::Tag => "tag",
            Self::Funnel => "funnel",
            Self::ArrowUpDown => "arrow-up-down",
            Self::ZoomIn => "zoom-in",
            Self::ZoomOut => "zoom-out",
            Self::Heart => "heart",
            Self::Star => "star",
            Self::ThumbsUp => "thumbs-up",
            Self::ThumbsDown => "thumbs-down",
            Self::Lock => "lock",
            Self::Unlock => "unlock",
            Self::Link => "link",
            Self::ExternalLink => "external-link",
            Self::Printer => "printer",
            Self::Send => "send",
            Self::Mail => "mail",
            Self::User => "user",
            Self::Users => "users",
            Self::Contact => "contact",
            Self::Palette => "palette",
            Self::Pipette => "pipette",
            Self::SunMedium => "sun-medium",
            Self::Moon => "moon",
            Self::Sun => "sun",
            Self::Contrast => "contrast",
            Self::Code => "code",
            Self::CircleQuestionMark => "circle-question-mark",
            Self::Flag => "flag",
            Self::Bookmark => "bookmark",
            Self::Paperclip => "paperclip",
            Self::Camera => "camera",
            Self::Image => "image",
            Self::Music => "music",
            Self::Video => "video",
            Self::Globe => "globe",
            Self::Wifi => "wifi",
            Self::Bluetooth => "bluetooth",
            Self::Battery => "battery",
        }
    }

    /// The static vector geometry used to draw this icon.
    pub fn spec(self) -> &'static IconSpec {
        &SPECS[self as usize]
    }

    /// The stroked SVG path data for this icon (Lucide's 24x24 coordinate space).
    ///
    /// Icons that also contain filled details return only the stroked contours; use
    /// [`LucideIcon::spec`] for the full primitive list.
    pub const fn path_data(self) -> &'static str {
        match self {
            Self::Minus => "M5 12h14",
            Self::Square => {
                "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z"
            }
            Self::Copy => {
                "M10 8H20A2 2 0 0 1 22 10V20A2 2 0 0 1 20 22H10A2 2 0 0 1 8 20V10A2 2 0 0 1 10 8Z M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"
            }
            Self::X => "M18 6 6 18 m6 6 12 12",
            Self::Menu => "M4 5h16 M4 12h16 M4 19h16",
            Self::ArrowLeft => "m12 19-7-7 7-7 M19 12H5",
            Self::ArrowRight => "M5 12h14 m12 5 7 7-7 7",
            Self::Check => "M20 6 9 17l-5-5",
            Self::ChevronUp => "m18 15-6-6-6 6",
            Self::ChevronDown => "m6 9 6 6 6-6",
            Self::ChevronLeft => "m15 18-6-6 6-6",
            Self::ChevronRight => "m9 18 6-6-6-6",
            Self::CircleX => "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z m15 9-6 6 m9 9 6 6",
            Self::Plus => "M5 12h14 M12 5v14",
            Self::Ellipsis => {
                "M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z M18 12A1 1 0 1 0 20 12A1 1 0 1 0 18 12Z M4 12A1 1 0 1 0 6 12A1 1 0 1 0 4 12Z"
            }
            Self::EllipsisVertical => {
                "M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z M11 5A1 1 0 1 0 13 5A1 1 0 1 0 11 5Z M11 19A1 1 0 1 0 13 19A1 1 0 1 0 11 19Z"
            }
            Self::Search => "m21 21-4.34-4.34 M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z",
            Self::Eye => {
                "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0 M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z"
            }
            Self::EyeOff => {
                "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49 M14.084 14.158a3 3 0 0 1-4.242-4.242 M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143 m2 2 20 20"
            }
            Self::ArrowUp => "m5 12 7-7 7 7 M12 19V5",
            Self::ArrowDown => "M12 5v14 m19 12-7 7-7-7",
            Self::GripHorizontal => {
                "M11 9A1 1 0 1 0 13 9A1 1 0 1 0 11 9Z M18 9A1 1 0 1 0 20 9A1 1 0 1 0 18 9Z M4 9A1 1 0 1 0 6 9A1 1 0 1 0 4 9Z M11 15A1 1 0 1 0 13 15A1 1 0 1 0 11 15Z M18 15A1 1 0 1 0 20 15A1 1 0 1 0 18 15Z M4 15A1 1 0 1 0 6 15A1 1 0 1 0 4 15Z"
            }
            Self::GripVertical => {
                "M8 12A1 1 0 1 0 10 12A1 1 0 1 0 8 12Z M8 5A1 1 0 1 0 10 5A1 1 0 1 0 8 5Z M8 19A1 1 0 1 0 10 19A1 1 0 1 0 8 19Z M14 12A1 1 0 1 0 16 12A1 1 0 1 0 14 12Z M14 5A1 1 0 1 0 16 5A1 1 0 1 0 14 5Z M14 19A1 1 0 1 0 16 19A1 1 0 1 0 14 19Z"
            }
            Self::Info => "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M12 16v-4 M12 8h.01",
            Self::CircleCheck => "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z m16 9-5.5 5.5L8 12",
            Self::TriangleAlert => {
                "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3 M12 9v4 M12 17h.01"
            }
            Self::Bell => {
                "M10.268 21a2 2 0 0 0 3.464 0 M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"
            }
            Self::BellRing => {
                "M10.268 21a2 2 0 0 0 3.464 0 M22 8c0-2.3-.8-4.3-2-6 M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326 M4 2C2.8 3.7 2 5.7 2 8"
            }
            Self::Pin => {
                "M12 17v5 M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"
            }
            Self::PinOff => {
                "M12 17v5 M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89 m2 2 20 20 M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11"
            }
            Self::House => {
                "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8 M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"
            }
            Self::Settings => {
                "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915 M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z"
            }
            Self::LayoutGrid => {
                "M4 3H9A1 1 0 0 1 10 4V9A1 1 0 0 1 9 10H4A1 1 0 0 1 3 9V4A1 1 0 0 1 4 3Z M15 3H20A1 1 0 0 1 21 4V9A1 1 0 0 1 20 10H15A1 1 0 0 1 14 9V4A1 1 0 0 1 15 3Z M15 14H20A1 1 0 0 1 21 15V20A1 1 0 0 1 20 21H15A1 1 0 0 1 14 20V15A1 1 0 0 1 15 14Z M4 14H9A1 1 0 0 1 10 15V20A1 1 0 0 1 9 21H4A1 1 0 0 1 3 20V15A1 1 0 0 1 4 14Z"
            }
            Self::Pencil => {
                "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z m15 5 4 4"
            }
            Self::SquareMinus => {
                "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z M8 12h8"
            }
            Self::List => "M3 5h.01 M3 12h.01 M3 19h.01 M8 5h13 M8 12h13 M8 19h13",
            Self::Library => "m16 6 4 14 M12 6v14 M8 8v12 M4 4v16",
            Self::Calendar => {
                "M8 2v3 M16 2v3 M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z M3 9h18"
            }
            Self::CalendarDays => {
                "M8 2v3 M16 2v3 M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z M3 9h18 M8 13h.01 M12 13h.01 M16 13h.01 M8 17h.01 M12 17h.01 M16 17h.01"
            }
            Self::Clock => "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M12 6v6l4 2",
            Self::MessageSquare => {
                "M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z"
            }
            Self::Grid2x2 => {
                "M12 3v18 M3 12h18 M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z"
            }
            Self::Play => {
                "M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z"
            }
            Self::Pause => {
                "M15 3H18A1 1 0 0 1 19 4V20A1 1 0 0 1 18 21H15A1 1 0 0 1 14 20V4A1 1 0 0 1 15 3Z M6 3H9A1 1 0 0 1 10 4V20A1 1 0 0 1 9 21H6A1 1 0 0 1 5 20V4A1 1 0 0 1 6 3Z"
            }
            Self::Volume2 => {
                "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z M16 9a5 5 0 0 1 0 6 M19.364 18.364a9 9 0 0 0 0-12.728"
            }
            Self::VolumeX => {
                "M11 4.702a.7.7 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.7.7 0 0 0 11 19.298z m16.5 14.5 5-5 m16.5 9.5 5 5"
            }
            Self::SkipForward => {
                "M21 4v16 M6.029 4.285A2 2 0 0 0 3 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z"
            }
            Self::SkipBack => {
                "M17.971 4.285A2 2 0 0 1 21 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z M3 20V4"
            }
            Self::Maximize2 => "M15 3h6v6 m21 3-7 7 m3 21 7-7 M9 21H3v-6",
            Self::Sparkles => {
                "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z M20 2v4 M22 4h-4 M2 20A2 2 0 1 0 6 20A2 2 0 1 0 2 20Z"
            }
            Self::Sparkle => {
                "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z"
            }
            Self::Navigation => "M3 11L22 2L13 21L11 13L3 11Z",
            Self::ChevronsUp => "m17 11-5-5-5 5 m17 18-5-5-5 5",
            Self::ChevronsDown => "m7 6 5 5 5-5 m7 13 5 5 5-5",
            Self::ChevronsUpDown => "m7 15 5 5 5-5 m7 9 5-5 5 5",
            Self::TextCursorInput => {
                "M12 20h-1a2 2 0 0 1-2-2 2 2 0 0 1-2 2H6 M13 8h7a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-7 M5 16H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h1 M6 4h1a2 2 0 0 1 2 2 2 2 0 0 1 2-2h1 M9 6v12"
            }
            Self::Type => "M12 4v16 M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2 M9 20h6",
            Self::Accessibility => {
                "M15 4A1 1 0 1 0 17 4A1 1 0 1 0 15 4Z m18 19 1-7-6 1 m5 8 3-3 5.5 3-2.36 3.5 M4.24 14.5a5 5 0 0 0 6.88 6 M13.76 17.5a5 5 0 0 0-6.88-6"
            }
            Self::Save => {
                "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7 M7 3v4a1 1 0 0 0 1 1h7"
            }
            Self::Scissors => {
                "M3 6A3 3 0 1 0 9 6A3 3 0 1 0 3 6Z M8.12 8.12 12 12 M20 4 8.12 15.88 M3 18A3 3 0 1 0 9 18A3 3 0 1 0 3 18Z M14.8 14.8 20 20"
            }
            Self::ClipboardPaste => {
                "M11 14h10 M16 4h2a2 2 0 0 1 2 2v1.344 m17 18 4-4-4-4 M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 1.793-1.113 M9 2H15A1 1 0 0 1 16 3V5A1 1 0 0 1 15 6H9A1 1 0 0 1 8 5V3A1 1 0 0 1 9 2Z"
            }
            Self::Undo2 => "M9 14 4 9l5-5 M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11",
            Self::Redo2 => "m15 14 5-5-5-5 M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13",
            Self::Trash2 => {
                "M10 11v6 M14 11v6 M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6 M3 6h18 M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"
            }
            Self::PenLine => {
                "M13 21h8 M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z"
            }
            Self::RefreshCw => {
                "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8 M21 3v5h-5 M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16 M8 16H3v5"
            }
            Self::ArrowLeftRight => "M8 3 4 7l4 4 M4 7h16 m16 21 4-4-4-4 M20 17H4",
            Self::Share2 => {
                "M15 5A3 3 0 1 0 21 5A3 3 0 1 0 15 5Z M3 12A3 3 0 1 0 9 12A3 3 0 1 0 3 12Z M15 19A3 3 0 1 0 21 19A3 3 0 1 0 15 19Z M8.59 13.51L15.42 17.49 M15.41 6.51L8.59 10.49"
            }
            Self::Download => "M12 15V3 M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4 m7 10 5 5 5-5",
            Self::Upload => "M12 3v12 m17 8-5-5-5 5 M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
            Self::File => {
                "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z M14 2v5a1 1 0 0 0 1 1h5"
            }
            Self::Folder => {
                "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"
            }
            Self::FolderOpen => {
                "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"
            }
            Self::FileText => {
                "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z M14 2v5a1 1 0 0 0 1 1h5 M10 9H8 M16 13H8 M16 17H8"
            }
            Self::Tag => {
                "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z"
            }
            Self::Funnel => {
                "M10 20a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341L21.74 4.67A1 1 0 0 0 21 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14z"
            }
            Self::ArrowUpDown => "m21 16-4 4-4-4 M17 20V4 m3 8 4-4 4 4 M7 4v16",
            Self::ZoomIn => {
                "M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z M21 21L16.65 16.65 M11 8L11 14 M8 11L14 11"
            }
            Self::ZoomOut => "M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z M21 21L16.65 16.65 M8 11L14 11",
            Self::Heart => {
                "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5"
            }
            Self::Star => {
                "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"
            }
            Self::ThumbsUp => {
                "M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z M7 10v12"
            }
            Self::ThumbsDown => {
                "M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z M17 14V2"
            }
            Self::Lock => {
                "M5 11H19A2 2 0 0 1 21 13V20A2 2 0 0 1 19 22H5A2 2 0 0 1 3 20V13A2 2 0 0 1 5 11Z M7 11V7a5 5 0 0 1 10 0v4"
            }
            Self::Unlock => {
                "M5 11H19A2 2 0 0 1 21 13V20A2 2 0 0 1 19 22H5A2 2 0 0 1 3 20V13A2 2 0 0 1 5 11Z M7 11V7a5 5 0 0 1 9.9-1"
            }
            Self::Link => {
                "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71 M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"
            }
            Self::ExternalLink => {
                "M15 3h6v6 M10 14 21 3 M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"
            }
            Self::Printer => {
                "M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2 M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6 M7 14H17A1 1 0 0 1 18 15V21A1 1 0 0 1 17 22H7A1 1 0 0 1 6 21V15A1 1 0 0 1 7 14Z"
            }
            Self::Send => {
                "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z m21.854 2.147-10.94 10.939"
            }
            Self::Mail => {
                "m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7 M4 4H20A2 2 0 0 1 22 6V18A2 2 0 0 1 20 20H4A2 2 0 0 1 2 18V6A2 2 0 0 1 4 4Z"
            }
            Self::User => {
                "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2 M8 7A4 4 0 1 0 16 7A4 4 0 1 0 8 7Z"
            }
            Self::Users => {
                "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2 M16 3.128a4 4 0 0 1 0 7.744 M22 21v-2a4 4 0 0 0-3-3.87 M5 7A4 4 0 1 0 13 7A4 4 0 1 0 5 7Z"
            }
            Self::Contact => {
                "M16 2v2 M7 21v-2a2 2 0 012-2h6a2 2 0 012 2v2 M8 2v2 M9 10A3 3 0 1 0 15 10A3 3 0 1 0 9 10Z M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z"
            }
            Self::Palette => {
                "M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z"
            }
            Self::Pipette => {
                "m12 9-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12 m18 9 .4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4 3.4-3.4a1 1 0 1 1 3 3z m2 22 .414-.414"
            }
            Self::SunMedium => {
                "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z M12 3v1 M12 20v1 M3 12h1 M20 12h1 m18.364 5.636-.707.707 m6.343 17.657-.707.707 m5.636 5.636.707.707 m17.657 17.657.707.707"
            }
            Self::Moon => {
                "M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401"
            }
            Self::Sun => {
                "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z M12 2v2 M12 20v2 m4.93 4.93 1.41 1.41 m17.66 17.66 1.41 1.41 M2 12h2 M20 12h2 m6.34 17.66-1.41 1.41 m19.07 4.93-1.41 1.41"
            }
            Self::Contrast => "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M12 18a6 6 0 0 0 0-12v12z",
            Self::Code => "m16 18 6-6-6-6 m8 6-6 6 6 6",
            Self::CircleQuestionMark => {
                "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M9 9.5a3 2.5 0 016 0c0 2-2 2-3 3.5 M12 17h.01"
            }
            Self::Flag => {
                "M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.528"
            }
            Self::Bookmark => {
                "M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z"
            }
            Self::Paperclip => {
                "m16 6-8.414 8.586a2 2 0 0 0 2.829 2.829l8.414-8.586a4 4 0 1 0-5.657-5.657l-8.379 8.551a6 6 0 1 0 8.485 8.485l8.379-8.551"
            }
            Self::Camera => {
                "M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z M9 13A3 3 0 1 0 15 13A3 3 0 1 0 9 13Z"
            }
            Self::Image => {
                "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z M7 9A2 2 0 1 0 11 9A2 2 0 1 0 7 9Z m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"
            }
            Self::Music => {
                "M21 16V3a1 1 0 0 0-1.28-.96l-10 2.917a1 1 0 0 0-.72.96V19 M15 16A3 3 0 1 0 21 16A3 3 0 1 0 15 16Z M3 19A3 3 0 1 0 9 19A3 3 0 1 0 3 19Z"
            }
            Self::Video => {
                "m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5 M4 6H14A2 2 0 0 1 16 8V16A2 2 0 0 1 14 18H4A2 2 0 0 1 2 16V8A2 2 0 0 1 4 6Z"
            }
            Self::Globe => {
                "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20 M2 12h20"
            }
            Self::Wifi => {
                "M12 20h.01 M2 8.82a15 15 0 0 1 20 0 M5 12.859a10 10 0 0 1 14 0 M8.5 16.429a5 5 0 0 1 7 0"
            }
            Self::Bluetooth => "m7 7 10 10-5 5V2l5 5L7 17",
            Self::Battery => {
                "M 22 14 L 22 10 M4 6H16A2 2 0 0 1 18 8V16A2 2 0 0 1 16 18H4A2 2 0 0 1 2 16V8A2 2 0 0 1 4 6Z"
            }
        }
    }

    /// Builds the icon as a monochrome vector shape at `size` points square.
    pub fn shape(self, size: f32, color: Color) -> Shape {
        self.spec().shape(size, color)
    }

    /// Builds the icon as an accessibility-hidden canvas element at `size` points square.
    pub fn el(self, size: f32, color: Color) -> El {
        self.spec().el(size, color)
    }
}

static PRIMS_0: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M5 12h14",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_1: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_2: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10 8H20A2 2 0 0 1 22 10V20A2 2 0 0 1 20 22H10A2 2 0 0 1 8 20V10A2 2 0 0 1 10 8Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_3: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M18 6 6 18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m6 6 12 12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_4: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M4 5h16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 12h16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 19h16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_5: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m12 19-7-7 7-7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M19 12H5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_6: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 12h14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m12 5 7 7-7 7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_7: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M20 6 9 17l-5-5",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_8: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m18 15-6-6-6 6",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_9: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m6 9 6 6 6-6",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_10: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m15 18-6-6 6-6",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_11: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m9 18 6-6-6-6",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_12: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m15 9-6 6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m9 9 6 6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_13: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 12h14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 5v14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_14: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M18 12A1 1 0 1 0 20 12A1 1 0 1 0 18 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 12A1 1 0 1 0 6 12A1 1 0 1 0 4 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_15: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 12A1 1 0 1 0 13 12A1 1 0 1 0 11 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M11 5A1 1 0 1 0 13 5A1 1 0 1 0 11 5Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M11 19A1 1 0 1 0 13 19A1 1 0 1 0 11 19Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_16: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m21 21-4.34-4.34",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_17: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_18: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14.084 14.158a3 3 0 0 1-4.242-4.242",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m2 2 20 20",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_19: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m5 12 7-7 7 7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 19V5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_20: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 5v14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m19 12-7 7-7-7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_21: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 9A1 1 0 1 0 13 9A1 1 0 1 0 11 9Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M18 9A1 1 0 1 0 20 9A1 1 0 1 0 18 9Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 9A1 1 0 1 0 6 9A1 1 0 1 0 4 9Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M11 15A1 1 0 1 0 13 15A1 1 0 1 0 11 15Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M18 15A1 1 0 1 0 20 15A1 1 0 1 0 18 15Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 15A1 1 0 1 0 6 15A1 1 0 1 0 4 15Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_22: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 12A1 1 0 1 0 10 12A1 1 0 1 0 8 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 5A1 1 0 1 0 10 5A1 1 0 1 0 8 5Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 19A1 1 0 1 0 10 19A1 1 0 1 0 8 19Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 12A1 1 0 1 0 16 12A1 1 0 1 0 14 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 5A1 1 0 1 0 16 5A1 1 0 1 0 14 5Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 19A1 1 0 1 0 16 19A1 1 0 1 0 14 19Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_23: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 16v-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 8h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_24: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m16 9-5.5 5.5L8 12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_25: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 9v4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 17h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_26: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10.268 21a2 2 0 0 0 3.464 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_27: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10.268 21a2 2 0 0 0 3.464 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M22 8c0-2.3-.8-4.3-2-6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 2C2.8 3.7 2 5.7 2 8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_28: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 17v5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_29: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 17v5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15 9.34V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H7.89",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m2 2 20 20",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 9v1.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h11",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_30: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 10a2 2 0 0 1 .709-1.528l7-6a2 2 0 0 1 2.582 0l7 6A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_31: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M9.671 4.136a2.34 2.34 0 0 1 4.659 0 2.34 2.34 0 0 0 3.319 1.915 2.34 2.34 0 0 1 2.33 4.033 2.34 2.34 0 0 0 0 3.831 2.34 2.34 0 0 1-2.33 4.033 2.34 2.34 0 0 0-3.319 1.915 2.34 2.34 0 0 1-4.659 0 2.34 2.34 0 0 0-3.32-1.915 2.34 2.34 0 0 1-2.33-4.033 2.34 2.34 0 0 0 0-3.831A2.34 2.34 0 0 1 6.35 6.051a2.34 2.34 0 0 0 3.319-1.915",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_32: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M4 3H9A1 1 0 0 1 10 4V9A1 1 0 0 1 9 10H4A1 1 0 0 1 3 9V4A1 1 0 0 1 4 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15 3H20A1 1 0 0 1 21 4V9A1 1 0 0 1 20 10H15A1 1 0 0 1 14 9V4A1 1 0 0 1 15 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15 14H20A1 1 0 0 1 21 15V20A1 1 0 0 1 20 21H15A1 1 0 0 1 14 20V15A1 1 0 0 1 15 14Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 14H9A1 1 0 0 1 10 15V20A1 1 0 0 1 9 21H4A1 1 0 0 1 3 20V15A1 1 0 0 1 4 14Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_33: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m15 5 4 4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_34: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 12h8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_35: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M3 5h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 12h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 19h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 5h13",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 12h13",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 19h13",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_36: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m16 6 4 14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 6v14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 8v12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 4v16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_37: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 2v3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 2v3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 9h18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_38: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 2v3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 2v3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 9h18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 13h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 13h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 13h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 17h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 17h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 17h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_39: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 6v6l4 2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_40: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M22 17a2 2 0 0 1-2 2H6.828a2 2 0 0 0-1.414.586l-2.202 2.202A.71.71 0 0 1 2 21.286V5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_41: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 3v18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 12h18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_42: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_43: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 3H18A1 1 0 0 1 19 4V20A1 1 0 0 1 18 21H15A1 1 0 0 1 14 20V4A1 1 0 0 1 15 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M6 3H9A1 1 0 0 1 10 4V20A1 1 0 0 1 9 21H6A1 1 0 0 1 5 20V4A1 1 0 0 1 6 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_44: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 9a5 5 0 0 1 0 6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M19.364 18.364a9 9 0 0 0 0-12.728",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_45: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 4.702a.7.7 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.7.7 0 0 0 11 19.298z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m16.5 14.5 5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m16.5 9.5 5 5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_46: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M21 4v16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M6.029 4.285A2 2 0 0 0 3 6v12a2 2 0 0 0 3.029 1.715l9.997-5.998a2 2 0 0 0 .003-3.432z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_47: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M17.971 4.285A2 2 0 0 1 21 6v12a2 2 0 0 1-3.029 1.715l-9.997-5.998a2 2 0 0 1-.003-3.432z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 20V4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_48: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 3h6v6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m21 3-7 7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m3 21 7-7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 21H3v-6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_49: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 2v4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M22 4h-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M2 20A2 2 0 1 0 6 20A2 2 0 1 0 2 20Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_50: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M11.017 2.814a1 1 0 0 1 1.966 0l1.051 5.558a2 2 0 0 0 1.594 1.594l5.558 1.051a1 1 0 0 1 0 1.966l-5.558 1.051a2 2 0 0 0-1.594 1.594l-1.051 5.558a1 1 0 0 1-1.966 0l-1.051-5.558a2 2 0 0 0-1.594-1.594l-5.558-1.051a1 1 0 0 1 0-1.966l5.558-1.051a2 2 0 0 0 1.594-1.594z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_51: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M3 11L22 2L13 21L11 13L3 11Z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_52: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m17 11-5-5-5 5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m17 18-5-5-5 5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_53: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m7 6 5 5 5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m7 13 5 5 5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_54: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m7 15 5 5 5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m7 9 5-5 5 5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_55: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 20h-1a2 2 0 0 1-2-2 2 2 0 0 1-2 2H6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M13 8h7a2 2 0 0 1 2 2v4a2 2 0 0 1-2 2h-7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 16H4a2 2 0 0 1-2-2v-4a2 2 0 0 1 2-2h1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M6 4h1a2 2 0 0 1 2 2 2 2 0 0 1 2-2h1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 6v12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_56: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 4v16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 7V5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 20h6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_57: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 4A1 1 0 1 0 17 4A1 1 0 1 0 15 4Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m18 19 1-7-6 1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m5 8 3-3 5.5 3-2.36 3.5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4.24 14.5a5 5 0 0 0 6.88 6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M13.76 17.5a5 5 0 0 0-6.88-6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_58: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 3v4a1 1 0 0 0 1 1h7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_59: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M3 6A3 3 0 1 0 9 6A3 3 0 1 0 3 6Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8.12 8.12 12 12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 4 8.12 15.88",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 18A3 3 0 1 0 9 18A3 3 0 1 0 3 18Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14.8 14.8 20 20",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_60: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M11 14h10",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 4h2a2 2 0 0 1 2 2v1.344",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m17 18 4-4-4-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 4H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 1.793-1.113",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 2H15A1 1 0 0 1 16 3V5A1 1 0 0 1 15 6H9A1 1 0 0 1 8 5V3A1 1 0 0 1 9 2Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_61: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M9 14 4 9l5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_62: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m15 14 5-5-5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_63: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10 11v6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 11v6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 6h18",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_64: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M13 21h8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_65: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 3v5h-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 16H3v5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_66: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 3 4 7l4 4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 7h16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m16 21 4-4-4-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 17H4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_67: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 5A3 3 0 1 0 21 5A3 3 0 1 0 15 5Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 12A3 3 0 1 0 9 12A3 3 0 1 0 3 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15 19A3 3 0 1 0 21 19A3 3 0 1 0 15 19Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8.59 13.51L15.42 17.49",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15.41 6.51L8.59 10.49",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_68: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 15V3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m7 10 5 5 5-5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_69: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 3v12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m17 8-5-5-5 5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_70: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 2v5a1 1 0 0 0 1 1h5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_71: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_72: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_73: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 2v5a1 1 0 0 0 1 1h5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M10 9H8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 13H8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 17H8",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_74: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12.586 2.586A2 2 0 0 0 11.172 2H4a2 2 0 0 0-2 2v7.172a2 2 0 0 0 .586 1.414l8.704 8.704a2.426 2.426 0 0 0 3.42 0l6.58-6.58a2.426 2.426 0 0 0 0-3.42z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Fill {
        d: "M7 7.5A0.5 0.5 0 1 0 8 7.5A0.5 0.5 0 1 0 7 7.5Z",
        rule: rune::FillRule::NonZero,
    },
];
static PRIMS_75: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M10 20a1 1 0 0 0 .553.895l2 1A1 1 0 0 0 14 21v-7a2 2 0 0 1 .517-1.341L21.74 4.67A1 1 0 0 0 21 3H3a1 1 0 0 0-.742 1.67l7.225 7.989A2 2 0 0 1 10 14z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_76: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m21 16-4 4-4-4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M17 20V4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m3 8 4-4 4 4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 4v16",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_77: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 21L16.65 16.65",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M11 8L11 14",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 11L14 11",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_78: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M3 11A8 8 0 1 0 19 11A8 8 0 1 0 3 11Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M21 21L16.65 16.65",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 11L14 11",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_79: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M2 9.5a5.5 5.5 0 0 1 9.591-3.676.56.56 0 0 0 .818 0A5.49 5.49 0 0 1 22 9.5c0 2.29-1.5 4-3 5.5l-5.492 5.313a2 2 0 0 1-3 .019L5 15c-1.5-1.5-3-3.2-3-5.5",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_80: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_81: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 5.88 14 10h5.83a2 2 0 0 1 1.92 2.56l-2.33 8A2 2 0 0 1 17.5 22H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2h2.76a2 2 0 0 0 1.79-1.11L12 2a3.13 3.13 0 0 1 3 3.88Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 10v12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_82: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M9 18.12 10 14H4.17a2 2 0 0 1-1.92-2.56l2.33-8A2 2 0 0 1 6.5 2H20a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2.76a2 2 0 0 0-1.79 1.11L12 22a3.13 3.13 0 0 1-3-3.88Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M17 14V2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_83: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 11H19A2 2 0 0 1 21 13V20A2 2 0 0 1 19 22H5A2 2 0 0 1 3 20V13A2 2 0 0 1 5 11Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 11V7a5 5 0 0 1 10 0v4",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_84: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 11H19A2 2 0 0 1 21 13V20A2 2 0 0 1 19 22H5A2 2 0 0 1 3 20V13A2 2 0 0 1 5 11Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 11V7a5 5 0 0 1 9.9-1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_85: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_86: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M15 3h6v6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M10 14 21 3",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_87: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M6 9V3a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 14H17A1 1 0 0 1 18 15V21A1 1 0 0 1 17 22H7A1 1 0 0 1 6 21V15A1 1 0 0 1 7 14Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_88: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m21.854 2.147-10.94 10.939",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_89: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m22 7-8.991 5.727a2 2 0 0 1-2.009 0L2 7",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 4H20A2 2 0 0 1 22 6V18A2 2 0 0 1 20 20H4A2 2 0 0 1 2 18V6A2 2 0 0 1 4 4Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_90: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 7A4 4 0 1 0 16 7A4 4 0 1 0 8 7Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_91: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M16 3.128a4 4 0 0 1 0 7.744",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M22 21v-2a4 4 0 0 0-3-3.87",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 7A4 4 0 1 0 13 7A4 4 0 1 0 5 7Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_92: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M16 2v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 21v-2a2 2 0 012-2h6a2 2 0 012 2v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8 2v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 10A3 3 0 1 0 15 10A3 3 0 1 0 9 10Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_93: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 22a1 1 0 0 1 0-20 10 9 0 0 1 10 9 5 5 0 0 1-5 5h-2.25a1.75 1.75 0 0 0-1.4 2.8l.3.4a1.75 1.75 0 0 1-1.4 2.8z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Fill {
        d: "M13 6.5A0.5 0.5 0 1 0 14 6.5A0.5 0.5 0 1 0 13 6.5Z",
        rule: rune::FillRule::NonZero,
    },
    IconPrimitive::Fill {
        d: "M17 10.5A0.5 0.5 0 1 0 18 10.5A0.5 0.5 0 1 0 17 10.5Z",
        rule: rune::FillRule::NonZero,
    },
    IconPrimitive::Fill {
        d: "M6 12.5A0.5 0.5 0 1 0 7 12.5A0.5 0.5 0 1 0 6 12.5Z",
        rule: rune::FillRule::NonZero,
    },
    IconPrimitive::Fill {
        d: "M8 7.5A0.5 0.5 0 1 0 9 7.5A0.5 0.5 0 1 0 8 7.5Z",
        rule: rune::FillRule::NonZero,
    },
];
static PRIMS_94: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m12 9-8.414 8.414A2 2 0 0 0 3 18.828v1.344a2 2 0 0 1-.586 1.414A2 2 0 0 1 3.828 21h1.344a2 2 0 0 0 1.414-.586L15 12",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m18 9 .4.4a1 1 0 1 1-3 3l-3.8-3.8a1 1 0 1 1 3-3l.4.4 3.4-3.4a1 1 0 1 1 3 3z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m2 22 .414-.414",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_95: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 3v1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 20v1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 12h1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 12h1",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m18.364 5.636-.707.707",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m6.343 17.657-.707.707",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m5.636 5.636.707.707",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m17.657 17.657.707.707",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_96: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M20.985 12.486a9 9 0 1 1-9.473-9.472c.405-.022.617.46.402.803a6 6 0 0 0 8.268 8.268c.344-.215.825-.004.803.401",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_97: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M8 12A4 4 0 1 0 16 12A4 4 0 1 0 8 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 2v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 20v2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m4.93 4.93 1.41 1.41",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m17.66 17.66 1.41 1.41",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M2 12h2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M20 12h2",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m6.34 17.66-1.41 1.41",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m19.07 4.93-1.41 1.41",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_98: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 18a6 6 0 0 0 0-12v12z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_99: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m16 18 6-6-6-6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m8 6-6 6 6 6",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_100: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 9.5a3 2.5 0 016 0c0 2-2 2-3 3.5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 17h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_101: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M4 22V4a1 1 0 0 1 .4-.8A6 6 0 0 1 8 2c3 0 5 2 7.333 2q2 0 3.067-.8A1 1 0 0 1 20 4v10a1 1 0 0 1-.4.8A6 6 0 0 1 16 16c-3 0-5-2-8-2a6 6 0 0 0-4 1.528",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_102: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "M17 3a2 2 0 0 1 2 2v15a1 1 0 0 1-1.496.868l-4.512-2.578a2 2 0 0 0-1.984 0l-4.512 2.578A1 1 0 0 1 5 20V5a2 2 0 0 1 2-2z",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_103: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m16 6-8.414 8.586a2 2 0 0 0 2.829 2.829l8.414-8.586a4 4 0 1 0-5.657-5.657l-8.379 8.551a6 6 0 1 0 8.485 8.485l8.379-8.551",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_104: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M13.997 4a2 2 0 0 1 1.76 1.05l.486.9A2 2 0 0 0 18.003 7H20a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h1.997a2 2 0 0 0 1.759-1.048l.489-.904A2 2 0 0 1 10.004 4z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M9 13A3 3 0 1 0 15 13A3 3 0 1 0 9 13Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_105: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M5 3H19A2 2 0 0 1 21 5V19A2 2 0 0 1 19 21H5A2 2 0 0 1 3 19V5A2 2 0 0 1 5 3Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M7 9A2 2 0 1 0 11 9A2 2 0 1 0 7 9Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_106: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M21 16V3a1 1 0 0 0-1.28-.96l-10 2.917a1 1 0 0 0-.72.96V19",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M15 16A3 3 0 1 0 21 16A3 3 0 1 0 15 16Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M3 19A3 3 0 1 0 9 19A3 3 0 1 0 3 19Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_107: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 6H14A2 2 0 0 1 16 8V16A2 2 0 0 1 14 18H4A2 2 0 0 1 2 16V8A2 2 0 0 1 4 6Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_108: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M2 12A10 10 0 1 0 22 12A10 10 0 1 0 2 12Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M2 12h20",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_109: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M12 20h.01",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M2 8.82a15 15 0 0 1 20 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M5 12.859a10 10 0 0 1 14 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M8.5 16.429a5 5 0 0 1 7 0",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];
static PRIMS_110: &[IconPrimitive] = &[IconPrimitive::Stroke {
    d: "m7 7 10 10-5 5V2l5 5L7 17",
    width: 2.0,
    cap: rune::LineCap::Round,
}];
static PRIMS_111: &[IconPrimitive] = &[
    IconPrimitive::Stroke {
        d: "M 22 14 L 22 10",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
    IconPrimitive::Stroke {
        d: "M4 6H16A2 2 0 0 1 18 8V16A2 2 0 0 1 16 18H4A2 2 0 0 1 2 16V8A2 2 0 0 1 4 6Z",
        width: 2.0,
        cap: rune::LineCap::Round,
    },
];

static SPECS: &[IconSpec] = &[
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_0,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_1,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_2,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_3,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_4,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_5,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_6,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_7,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_8,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_9,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_10,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_11,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_12,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_13,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_14,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_15,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_16,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_17,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_18,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_19,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_20,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_21,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_22,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_23,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_24,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_25,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_26,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_27,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_28,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_29,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_30,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_31,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_32,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_33,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_34,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_35,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_36,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_37,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_38,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_39,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_40,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_41,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_42,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_43,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_44,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_45,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_46,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_47,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_48,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_49,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_50,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_51,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_52,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_53,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_54,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_55,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_56,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_57,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_58,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_59,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_60,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_61,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_62,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_63,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_64,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_65,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_66,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_67,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_68,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_69,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_70,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_71,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_72,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_73,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_74,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_75,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_76,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_77,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_78,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_79,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_80,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_81,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_82,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_83,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_84,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_85,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_86,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_87,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_88,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_89,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_90,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_91,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_92,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_93,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_94,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_95,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_96,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_97,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_98,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_99,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_100,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_101,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_102,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_103,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_104,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_105,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_106,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_107,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_108,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_109,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_110,
    },
    IconSpec {
        view_box: 24.0,
        primitives: PRIMS_111,
    },
];
