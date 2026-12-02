#![forbid(unsafe_code)]

//! WinUI 3 slider and rating controls.

mod rating;
mod slider;

pub use rating::RatingControl;
pub use slider::{Slider, TickPlacement};

#[cfg(test)]
mod tests;
