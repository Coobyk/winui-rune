//! WinUI 3 layout, card, settings, expander, split-view, and scrolling controls.

mod expander;
mod panels;
mod scroll;
mod settings_card;
mod split_view;

pub use expander::{ExpandDirection, Expander};
pub use panels::{
    Border, Card, RelativePanel, RelativePanelSlot, StackPanel, UniformGrid, VariableSizedWrapGrid,
    Viewbox,
};
pub use scroll::{ScrollBar, ScrollMode, ScrollViewer};
pub use settings_card::{SettingsCard, SettingsCardActionIcon, SettingsExpander};
pub use split_view::{
    SplitView, SplitViewDisplayMode, SplitViewPanePlacement, split_view_pane_width,
};

#[cfg(test)]
mod tests;
