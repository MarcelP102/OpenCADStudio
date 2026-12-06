//! A widget whose overlay never keeps the window's redraw from the rest of
//! the window.
//!
//! iced draws a button or pick list in the look of the status it took at the
//! last `RedrawRequested` event, and in its disabled look before the first
//! one. The pull-down menus capture every event while the pointer is on
//! them, the redraw event included, so a view rebuilt while a menu is open
//! drew the ribbon's buttons and the Properties fields greyed out.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{self, Operation, Widget};
use iced::advanced::{mouse, overlay, renderer, Shell};
use iced::{window, Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector};

use crate::ui::message::Message;

/// `content`, with the redraw passed on past its overlay.
pub fn redraw_through<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    Element::new(RedrawThrough {
        content: content.into(),
    })
}

struct RedrawThrough<'a> {
    content: Element<'a, Message>,
}

impl<'a> Widget<Message, Theme, Renderer> for RedrawThrough<'a> {
    // The content's own tree: this widget adds no state of its own.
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
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn draw(
        &self,
        tree: &widget::Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn operate(
        &mut self,
        tree: &mut widget::Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut widget::Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        self.content
            .as_widget_mut()
            .update(tree, event, layout, cursor, renderer, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &widget::Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut widget::Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let inner =
            self.content
                .as_widget_mut()
                .overlay(tree, layout, renderer, viewport, translation)?;
        Some(overlay::Element::new(Box::new(Through { inner })))
    }
}

/// The content's overlay, unchanged but for the redraw event.
struct Through<'a> {
    inner: overlay::Element<'a, Message, Theme, Renderer>,
}

impl<'a> overlay::Overlay<Message, Theme, Renderer> for Through<'a> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        shell: &mut Shell<'_, Message>,
    ) {
        if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            self.inner
                .as_overlay_mut()
                .update(event, layout, cursor, renderer, shell);
            return;
        }
        // Everything the overlay asks for goes through except the capture,
        // so the widgets under it see the redraw too.
        let mut messages = Vec::new();
        let mut local = shell.local(&mut messages);
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, &mut local);
        if let Some(diff) = local.is_layout_invalid() {
            shell.invalidate_layout_with(diff);
        }
        if local.are_widgets_invalid() {
            shell.invalidate_widgets();
        }
        shell.request_redraw_at(local.redraw_request());
        shell.input_method_mut().merge(local.input_method());
        shell.clipboard_mut().merge(local.clipboard_mut());
        drop(local);
        for message in messages {
            shell.publish(message);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'b>(
        &'b mut self,
        layout: Layout<'b>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let inner = self.inner.as_overlay_mut().overlay(layout, renderer)?;
        Some(overlay::Element::new(Box::new(Through { inner })))
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    /// A 40 px square with an overlay over it that takes every event, as an
    /// open pull-down menu does.
    struct Opened;

    impl Widget<Message, Theme, Renderer> for Opened {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(40.0), Length::Fixed(40.0))
        }

        fn layout(
            &mut self,
            _tree: &mut widget::Tree,
            _renderer: &Renderer,
            _limits: &layout::Limits,
        ) -> layout::Node {
            layout::Node::new(Size::new(40.0, 40.0))
        }

        fn draw(
            &self,
            _tree: &widget::Tree,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
        }

        fn overlay<'b>(
            &'b mut self,
            _tree: &'b mut widget::Tree,
            _layout: Layout<'b>,
            _renderer: &Renderer,
            _viewport: &Rectangle,
            _translation: Vector,
        ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
            Some(overlay::Element::new(Box::new(TakesAll)))
        }
    }

    struct TakesAll;

    impl overlay::Overlay<Message, Theme, Renderer> for TakesAll {
        fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
            layout::Node::new(bounds)
        }

        fn draw(
            &self,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
        ) {
        }

        fn update(
            &mut self,
            _event: &Event,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _renderer: &Renderer,
            shell: &mut Shell<'_, Message>,
        ) {
            shell.capture_event();
        }
    }

    /// Notes each redraw it gets, as a button takes its look from it.
    struct Seen(Rc<Cell<u32>>);

    impl Widget<Message, Theme, Renderer> for Seen {
        fn size(&self) -> Size<Length> {
            Size::new(Length::Fixed(40.0), Length::Fixed(40.0))
        }

        fn layout(
            &mut self,
            _tree: &mut widget::Tree,
            _renderer: &Renderer,
            _limits: &layout::Limits,
        ) -> layout::Node {
            layout::Node::new(Size::new(40.0, 40.0))
        }

        fn draw(
            &self,
            _tree: &widget::Tree,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &Rectangle,
        ) {
        }

        fn update(
            &mut self,
            _tree: &mut widget::Tree,
            event: &Event,
            _layout: Layout<'_>,
            _cursor: mouse::Cursor,
            _renderer: &Renderer,
            _shell: &mut Shell<'_, Message>,
            _viewport: &Rectangle,
        ) {
            if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
                self.0.set(self.0.get() + 1);
            }
        }
    }

    /// How many redraws reach the widget beside an open overlay, with the
    /// overlay passed through [`redraw_through`] or not.
    fn redraws_beside_an_open_menu(through: bool) -> u32 {
        let seen = Rc::new(Cell::new(0));
        let menu: Element<'_, Message> = if through {
            redraw_through(Element::new(Opened))
        } else {
            Element::new(Opened)
        };
        let mut ui = iced_test::simulator::Simulator::new(iced::widget::column![
            Element::new(Seen(seen.clone())),
            menu
        ]);
        seen.set(0);
        let _ = ui.simulate([Event::Window(window::Event::RedrawRequested(
            iced::time::Instant::now(),
        ))]);
        seen.get()
    }

    #[test]
    fn the_widgets_beside_an_open_menu_get_the_redraw() {
        assert_eq!(redraws_beside_an_open_menu(false), 0, "the menu takes it");
        assert_eq!(redraws_beside_an_open_menu(true), 1);
    }
}
