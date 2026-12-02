//! Hierarchical item model for WinUI 3 `NavigationView`.

use winui_controls_core::IconSource;

/// One entry in a `NavigationView` menu tree.
#[derive(Clone, Debug, PartialEq)]
pub enum NavItem {
    /// A selectable or expandable navigation item.
    Item {
        /// Stable application identifier passed to selection and expansion callbacks.
        id: String,
        /// Display label.
        label: String,
        /// Optional leading icon.
        icon: Option<IconSource>,
        /// Optional trailing badge text.
        badge: Option<String>,
        /// Nested child items.
        children: Vec<NavItem>,
        /// Whether the child items are expanded.
        expanded: bool,
        /// Whether the item is interactive.
        enabled: bool,
    },
    /// An uppercase semibold section header.
    Header(String),
    /// A 1 px horizontal divider with WinUI's navigation-item margins.
    Separator,
}

impl NavItem {
    /// Convenience constructor for a leaf item.
    pub fn item(id: impl Into<String>, label: impl Into<String>, icon: Option<IconSource>) -> Self {
        Self::Item {
            id: id.into(),
            label: label.into(),
            icon,
            badge: None,
            children: Vec::new(),
            expanded: false,
            enabled: true,
        }
    }

    /// Convenience constructor for an item with children.
    pub fn group(
        id: impl Into<String>,
        label: impl Into<String>,
        icon: Option<IconSource>,
        children: Vec<NavItem>,
        expanded: bool,
    ) -> Self {
        Self::Item {
            id: id.into(),
            label: label.into(),
            icon,
            badge: None,
            children,
            expanded,
            enabled: true,
        }
    }
}
