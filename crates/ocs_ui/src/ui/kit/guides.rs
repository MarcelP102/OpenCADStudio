//! The indent guides of a tree: a thin vertical line per level, under
//! each parent's caret and down past its children. The picked row's own
//! level (the line its siblings share) is drawn brighter.
//!
//! A row can't tell on its own how far its siblings run, so the rows of
//! one tree share a [`Guides`]: each row adds its depth as it is built,
//! and reads the others' when it is drawn.

use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::widget::{self, tree};
use iced::advanced::{layout, mouse, renderer, Layout, Widget};
use iced::{Background, Border, Element, Length, Point, Rectangle, Renderer, Shadow, Size, Theme};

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
    /// builds only the rows in view), so the lines run past it.
    pub fn skip(&self, depth: u16) {
        let _ = self.add(depth, false);
    }

    /// The level of row `index`'s line drawn bright, if any: the picked
    /// row's level, on the rows from its parent's first child to its last.
    pub(crate) fn bright(&self, index: usize) -> Option<u16> {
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
                Some((first, last, depth))
            });
            lines.bright = Some(run);
        }
        match lines.bright {
            Some(Some((first, last, depth))) if (first..=last).contains(&index) => Some(depth),
            _ => None,
        }
    }
}

/// The lines of one row, drawn under it.
pub(super) struct RowLines {
    pub guides: Guides,
    pub index: usize,
    pub depth: u16,
}

pub(super) fn row_lines<'a, M: 'a>(lines: RowLines) -> Element<'a, M> {
    Element::new(lines)
}

impl<M> Widget<M, Theme, Renderer> for RowLines {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(km::ROW_H))
    }

    fn layout(
        &mut self,
        _tree: &mut widget::Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, Length::Fixed(km::ROW_H), Size::ZERO))
    }

    fn draw(
        &self,
        _tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;
        if self.depth == 0 {
            return;
        }
        let r = layout.bounds();
        let bright = self.guides.bright(self.index);
        let line = |level: u16| {
            let x = (r.x + km::CELL_PAD_X + (f32::from(level) - 0.5) * km::INDENT).floor();
            let color = if bright == Some(level) {
                chrome::hover_border(theme)
            } else {
                chrome::border(theme)
            };
            (x, color)
        };
        // One line per level the row sits in, the whole row high, so the
        // rows' lines meet.
        for level in 1..=self.depth {
            let (x, color) = line(level);
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        Point::new(x, r.y.floor()),
                        Size::new(1.0, r.height.ceil()),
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
