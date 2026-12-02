//! Toolbars: rows of tool buttons from the customization file, docked at
//! the window's sides or floating over the drawing.

pub mod band;
pub mod button;
pub mod layout;

#[cfg(test)]
mod tests;

pub use layout::{DropTarget, Placement, Side, ToolbarLayout};
