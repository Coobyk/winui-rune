//! Status, progress, badge, and identity controls.

mod info_badge;
mod info_bar;
mod person_picture;
mod progress;
#[cfg(test)]
mod tests;

pub use info_badge::InfoBadge;
pub use info_badge::InfoBadgeStyle;
pub use info_bar::InfoBar;
pub use person_picture::PersonPicture;
pub use person_picture::initials_from_display_name;
pub use progress::ProgressBar;
pub use progress::ProgressRing;
pub use progress::ProgressState;
