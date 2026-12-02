//! Toolbars: rows of tool buttons from the customization file, docked at
//! the window's sides or floating over the drawing.

pub mod band;
pub mod button;
pub mod floating;
pub mod layout;

#[cfg(test)]
mod tests;

use iced::{Point, Vector};

pub use layout::{DropTarget, Placement, Side, ToolbarLayout};

/// The edge of a floating toolbar that reshapes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Right,
    Bottom,
}

/// What happens to the toolbars.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A press on a floating toolbar: it comes to the top.
    Raise(String),
    /// Its × was pressed: it hides.
    Close(String),
    /// Its right or bottom edge is taken to reshape it.
    ResizeStart(String, Edge),
    /// Its grip is taken to move it.
    DragStart(String),
    /// The pointer moved while a toolbar is moved or reshaped (window
    /// coordinates).
    PointerMove(Point),
    /// The pointer was let go: the move or reshape ends there.
    PointerUp,
    /// Esc: the move ends where it started.
    Cancel,
}

/// A toolbar being moved or reshaped.
#[derive(Clone, Debug, PartialEq)]
pub enum Gesture {
    Resize {
        alias: String,
        edge: Edge,
    },
    Drag {
        alias: String,
        /// Where the pointer holds the toolbar, from its corner; known at
        /// the first move.
        grab: Option<Vector>,
        /// Where it was before the drag, to go back on Esc.
        from: Option<Placement>,
        /// The other toolbars as they were, without this one: each move
        /// places it among them afresh.
        base: Option<ToolbarLayout>,
        /// Where it would land if let go now.
        target: Option<DropTarget>,
        /// The pointer, last seen.
        at: Option<Point>,
    },
}

/// The id the area holding the toolbar bands reports its bounds under.
pub const AREA_ID: &str = "toolbar-area";

impl Gesture {
    /// The side a dragged toolbar would dock at, if any.
    pub fn dock_side(&self) -> Option<Side> {
        match self {
            Gesture::Drag {
                target: Some(DropTarget::Row { side, .. } | DropTarget::NewRow { side, .. }),
                ..
            } => Some(*side),
            _ => None,
        }
    }
}

/// The toolbars' own state, outside the settings.
#[derive(Clone, Debug, Default)]
pub struct ToolbarsUi {
    pub gesture: Option<Gesture>,
}
