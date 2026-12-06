//! A view that is only looked at: the Customize window's previews of a
//! ribbon panel and a toolbar, drawn by the same code as the real ones but
//! never running what they show.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Widget};
use iced::advanced::{mouse, overlay, renderer};
use iced::{Element, Length, Rectangle, Size, Theme, Vector};

use crate::ui::message::Message;

/// `content` as it looks, without the pointer: no hover, no press, no tip
/// and no list of its own opens.
pub fn inert<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    Element::new(Inert {
        content: content.into(),
    })
}

/// Shows its content but passes no input on.
struct Inert<'a> {
    content: Element<'a, Message>,
}

impl Widget<Message, Theme, iced::Renderer> for Inert<'_> {
    fn tag(&self) -> widget::tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> widget::tree::State {
        self.content.as_widget().state()
    }

    fn diff(&mut self, tree: &mut widget::Tree) {
        self.content.as_widget_mut().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut widget::Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(
            tree,
            renderer,
            theme,
            style,
            layout,
            mouse::Cursor::Unavailable,
            viewport,
        );
    }

    /// Only the window's redraw goes on, without the pointer: a button or
    /// list takes its look from it, and draws disabled before the first.
    /// Whatever the content asks for in return is dropped.
    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if !matches!(
            event,
            iced::Event::Window(iced::window::Event::RedrawRequested(_))
        ) {
            return;
        }
        let mut dropped = Vec::new();
        let mut local = shell.local(&mut dropped);
        self.content.as_widget_mut().update(
            tree,
            event,
            layout,
            mouse::Cursor::Unavailable,
            renderer,
            &mut local,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        _tree: &'b mut widget::Tree,
        _layout: Layout<'b>,
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        _translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::button;
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn a_button_in_a_preview_looks_enabled_and_runs_nothing() {
        let drawn = Rc::new(Cell::new(None));
        let seen = drawn.clone();
        let tool = button(iced::widget::text("Line"))
            .on_press(Message::Noop)
            .style(move |theme: &Theme, status| {
                seen.set(Some(status));
                button::primary(theme, status)
            });
        let mut ui = iced_test::simulator::Simulator::new(inert(tool));
        let _ = ui.snapshot(&Theme::Dark);
        assert_eq!(drawn.get(), Some(button::Status::Active));
        ui.point_at(iced::Point::new(5.0, 5.0));
        let _ = ui.simulate(iced_test::simulator::click());
        assert_eq!(ui.into_messages().count(), 0);
    }
}
