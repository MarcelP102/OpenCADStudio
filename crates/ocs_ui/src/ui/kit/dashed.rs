//! A dashed outline: where a dragged ribbon panel or toolbar will land.

use iced::advanced::widget::{self, tree};
use iced::advanced::{layout, mouse, renderer, Layout, Widget};
use iced::{
    Background, Border, Color, Element, Length, Point, Rectangle, Renderer, Shadow, Size, Theme,
};

use crate::ui::style::{chrome, kit_metrics as km};

/// A 1 px dashed outline along the inside of `r`.
pub fn dashed_outline(renderer: &mut Renderer, r: Rectangle, color: Color) {
    use iced::advanced::Renderer as _;
    let mut quad = |bounds: Rectangle| {
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(color),
        );
    };
    let mut x = r.x;
    while x < r.x + r.width {
        let width = km::DASH.min(r.x + r.width - x);
        quad(Rectangle::new(Point::new(x, r.y), Size::new(width, 1.0)));
        quad(Rectangle::new(
            Point::new(x, r.y + r.height - 1.0),
            Size::new(width, 1.0),
        ));
        x += km::DASH + km::DASH_GAP;
    }
    let mut y = r.y;
    while y < r.y + r.height {
        let height = km::DASH.min(r.y + r.height - y);
        quad(Rectangle::new(Point::new(r.x, y), Size::new(1.0, height)));
        quad(Rectangle::new(
            Point::new(r.x + r.width - 1.0, y),
            Size::new(1.0, height),
        ));
        y += km::DASH + km::DASH_GAP;
    }
}

/// A box `size` big drawn as an accent-coloured dashed outline, nothing
/// inside: the drop spot of a dragged element.
pub struct DropOutline {
    size: Size,
}

/// The drop outline, `size` big.
pub fn drop_outline<'a, M: 'a>(size: Size) -> Element<'a, M> {
    Element::new(DropOutline { size })
}

impl<M> Widget<M, Theme, Renderer> for DropOutline {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn size(&self) -> Size<Length> {
        Size::new(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
        )
    }

    fn layout(
        &mut self,
        _tree: &mut widget::Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(
            Length::Fixed(self.size.width),
            Length::Fixed(self.size.height),
            self.size,
        ))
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
        dashed_outline(renderer, layout.bounds(), chrome::accent(theme));
    }
}
