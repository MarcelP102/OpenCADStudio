//! The dotted lines of a tree: from each row to its parent's caret, down
//! past the siblings that follow (├), stopping at the last one (└).
//!
//! A row can't tell on its own whether a sibling still follows, so the
//! rows of one tree share a [`Guides`]: each row adds its depth as it is
//! built, and reads the others' when it is drawn.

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
    /// Per row, bit `l` set when a row at depth `l` follows before one
    /// above it: the line of level `l` goes on below the row.
    below: Option<Vec<u64>>,
}

impl Guides {
    /// Add a row at `depth`; its place in the tree.
    pub(super) fn add(&self, depth: u16) -> usize {
        let mut lines = self.0.borrow_mut();
        lines.below = None;
        lines.depths.push(depth);
        lines.depths.len() - 1
    }

    /// Count a row at `depth` that is not built (off screen in a list that
    /// builds only the rows in view), so the lines run past it.
    pub fn skip(&self, depth: u16) {
        let _ = self.add(depth);
    }

    /// Which lines go on below row `index`.
    pub(crate) fn below(&self, index: usize) -> u64 {
        let mut lines = self.0.borrow_mut();
        if lines.below.is_none() {
            let mut out = vec![0_u64; lines.depths.len()];
            let mut open = 0_u64;
            for (i, &depth) in lines.depths.iter().enumerate().rev() {
                let depth = u32::from(depth.min(63));
                out[i] = open;
                // Rows deeper than this one end at it.
                open &= (1_u64 << (depth + 1)) - 1;
                open |= 1 << depth;
            }
            lines.below = Some(out);
        }
        lines
            .below
            .as_ref()
            .and_then(|b| b.get(index).copied())
            .unwrap_or(0)
    }
}

/// Where a row's line ends: at its caret, or at what stands in the
/// caret's room (a check box), or at its label.
#[derive(Clone, Copy)]
pub(super) enum End {
    Caret,
    CaretRoom,
    Label,
}

/// The lines of one row, drawn under it.
pub(super) struct RowLines {
    pub guides: Guides,
    pub index: usize,
    pub depth: u16,
    pub end: End,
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
        let color = chrome::muted(theme);
        let mut dot = |x: f32, y: f32| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(Point::new(x, y), Size::new(1.0, 1.0)),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(color),
            );
        };
        // Dots on even pixels, so the rows' lines meet in step.
        let top = r.y.round();
        let mid = (r.y + r.height / 2.0).round();
        let bottom = (r.y + r.height).round();
        let even = |v: f32| v + (v.rem_euclid(2.0));
        let x_of =
            |level: u16| (r.x + km::CELL_PAD_X + (f32::from(level) - 0.5) * km::INDENT).floor();
        let mut down = |dot: &mut dyn FnMut(f32, f32), x: f32, from: f32, to: f32| {
            let mut y = even(from);
            while y < to {
                dot(x, y);
                y += 2.0;
            }
        };
        let below = self.guides.below(self.index);
        for level in 1..self.depth {
            if below & (1 << level.min(63)) != 0 {
                down(&mut dot, x_of(level), top, bottom);
            }
        }
        let x = x_of(self.depth);
        let own = if below & (1 << self.depth.min(63)) != 0 {
            bottom
        } else {
            mid + 1.0
        };
        down(&mut dot, x, top, own);
        let end = x
            + km::INDENT / 2.0
            + match self.end {
                End::Caret => 2.0,
                End::CaretRoom => km::INDENT - 2.0,
                End::Label => -2.0,
            };
        let mut along = even(x + 2.0);
        while along < end {
            dot(along, mid);
            along += 2.0;
        }
    }
}
