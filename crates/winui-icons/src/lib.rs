#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FluentIcon {
    Add,
    Checkmark,
    ChevronRight,
    Dismiss,
    Info,
    Settings,
}

impl FluentIcon {
    pub const fn glyph(self) -> char {
        match self {
            Self::Add => '+',
            Self::Checkmark => '✓',
            Self::ChevronRight => '›',
            Self::Dismiss => '×',
            Self::Info => 'ℹ',
            Self::Settings => '⚙',
        }
    }
}

pub const ADD: FluentIcon = FluentIcon::Add;
pub const CHECKMARK: FluentIcon = FluentIcon::Checkmark;
pub const CHEVRON_RIGHT: FluentIcon = FluentIcon::ChevronRight;
pub const DISMISS: FluentIcon = FluentIcon::Dismiss;
pub const INFO: FluentIcon = FluentIcon::Info;
pub const SETTINGS: FluentIcon = FluentIcon::Settings;
