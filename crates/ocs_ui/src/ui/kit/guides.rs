//! The indent guides of a tree: a thin vertical line per level, under
//! each parent's caret and down past its children. The line the picked
//! row and its siblings share, its parent's, is drawn brighter.
//!
//! A row can't tell on its own how far its siblings run, so the rows of
//! one tree share a [`Guides`]: each row adds its depth as it is built,
//! and reads the others' when it is drawn.

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::renderer;
use iced::{Background, Border, Point, Rectangle, Renderer, Shadow, Size, Theme};

use crate::ui::style::{chrome, kit_metrics as km};

/// The rows of one tree, for their guide lines. Make one per tree.
#[derive(Clone, Default)]
pub struct Guides(Rc<RefCell<Lines>>);

#[derive(Default)]
struct Lines {
    depths: Vec<u16>,
    /// The picked row, if it was built.
    picked: Option<usize>,
    /// The rows whose line at the picked row's level is the picked row's
    /// branch, and that level (worked out once, when first drawn).
    bright: Option<Option<(usize, usize, u16)>>,
}

impl Guides {
    /// Add a row at `depth`, `picked` or not; its place in the tree.
    pub(super) fn add(&self, depth: u16, picked: bool) -> usize {
        let mut lines = self.0.borrow_mut();
        lines.bright = None;
        lines.depths.push(depth);
        let index = lines.depths.len() - 1;
        if picked {
            lines.picked = Some(index);
        }
        index
    }

    /// Count a row at `depth` that is not built (off screen in a list that
    /// builds only the rows in view), `picked` or not, so the lines run
    /// past it.
    pub fn skip(&self, depth: u16, picked: bool) {
        self.add(depth, picked);
    }

    /// The level of row `index`'s line drawn bright, if any: the picked
    /// row's parent's, on the rows from its first child to its last.
    fn bright(&self, index: usize) -> Option<u16> {
        let mut lines = self.0.borrow_mut();
        if lines.bright.is_none() {
            let run = lines.picked.and_then(|picked| {
                let depth = *lines.depths.get(picked)?;
                if depth == 0 {
                    return None;
                }
                let inside = |i: &usize| lines.depths[*i] >= depth;
                let first = (0..picked)
                    .rev()
                    .take_while(inside)
                    .last()
                    .unwrap_or(picked);
                let last = (picked + 1..lines.depths.len())
                    .take_while(inside)
                    .last()
                    .unwrap_or(picked);
                Some((first, last, depth - 1))
            });
            lines.bright = Some(run);
        }
        match lines.bright {
            Some(Some((first, last, level))) if (first..=last).contains(&index) => Some(level),
            _ => None,
        }
    }
    /// Draw the lines of row `index`, `depth` deep, over its whole height
    /// in `bounds`, so the rows' lines meet: one per level the row sits in.
    pub(super) fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        bounds: Rectangle,
        index: usize,
        depth: u16,
    ) {
        use iced::advanced::Renderer as _;
        let bright = self.bright(index);
        for level in 0..depth {
            let caret = f32::from(level) * km::TREE_INDENT + km::TREE_CARET_W / 2.0;
            let x = (bounds.x + km::CELL_PAD_X + caret).floor();
            let color = if bright == Some(level) {
                chrome::hover_border(theme)
            } else {
                chrome::border(theme)
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        Point::new(x, bounds.y),
                        Size::new(km::line(), bounds.height),
                    ),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(color),
            );
        }
    }
}

