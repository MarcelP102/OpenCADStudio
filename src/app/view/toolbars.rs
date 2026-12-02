//! The toolbar bands around the drawing area: top, bottom, left and right,
//! outside the docked palettes.

use iced::widget::{column, row};
use iced::{Element, Length};

use crate::app::OpenCADStudio;
use crate::ui::message::Message;
use crate::ui::toolbars::band::{band, Ctx};
use crate::ui::toolbars::{floating, Gesture, Side};

impl OpenCADStudio {
    /// `center` (the palettes and the drawing) with the docked toolbar
    /// bands around it: the top and bottom bands run the full width, the
    /// side bands between them.
    pub(in crate::app) fn with_toolbar_bands<'a>(
        &'a self,
        center: Element<'a, Message>,
    ) -> Element<'a, Message> {
        let layout = self.toolbar_layout();
        // The area the bands sit in, for drops: reported even with no band.
        let center: Element<'a, Message> =
            crate::ui::wrap_bar::PosReport::owned(crate::ui::toolbars::AREA_ID.to_string(), center)
                .into();
        if !self.toolbars_visible() || layout.shown.is_empty() {
            return center;
        }
        let ctx = Ctx {
            cui: self.cui.resolved(),
            layout: &layout,
            size: self.toolbar_button_size(),
            flyout_last: &self.prefs.flyout_last,
            tint: self
                .toolbars_ui
                .gesture
                .as_ref()
                .and_then(|g| g.dock_side()),
        };
        let (width, height) = self.win_size;
        let side_len = crate::ui::wrap_bar::recent_bounds(super::VIEWPORT_CAPTURE_BOUNDS_ID)
            .map_or(height, |bounds| bounds.height);
        let mut middle: Vec<Element<'a, Message>> = Vec::new();
        if let Some(left) = band(&ctx, Side::Left, side_len) {
            middle.push(left);
        }
        middle.push(center);
        if let Some(right) = band(&ctx, Side::Right, side_len) {
            middle.push(right);
        }
        let mut stack: Vec<Element<'a, Message>> = Vec::new();
        if let Some(top) = band(&ctx, Side::Top, width) {
            stack.push(top);
        }
        stack.push(row(middle).width(Length::Fill).height(Length::Fill).into());
        if let Some(bottom) = band(&ctx, Side::Bottom, width) {
            stack.push(bottom);
        }
        column(stack)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// The floating toolbars over the drawing and the palettes; while one is
    /// moved or reshaped, a layer over all of them that follows the pointer.
    pub(in crate::app) fn toolbar_float_layer(&self) -> Element<'_, Message> {
        let empty = || iced::widget::Space::new().width(0).height(0).into();
        let gesture = self.toolbars_ui.gesture.as_ref().map(|gesture| {
            floating::gesture_layer(match gesture {
                Gesture::Drag { .. } => iced::mouse::Interaction::Grabbing,
                Gesture::Resize {
                    edge: crate::ui::toolbars::Edge::Right,
                    ..
                } => iced::mouse::Interaction::ResizingHorizontally,
                Gesture::Resize { .. } => iced::mouse::Interaction::ResizingVertically,
            })
        });
        if !self.toolbars_visible() {
            return empty();
        }
        let layout = self.toolbar_layout();
        let ctx = Ctx {
            cui: self.cui.resolved(),
            layout: &layout,
            size: self.toolbar_button_size(),
            flyout_last: &self.prefs.flyout_last,
            tint: self
                .toolbars_ui
                .gesture
                .as_ref()
                .and_then(|g| g.dock_side()),
        };
        let window = iced::Rectangle::new(
            iced::Point::ORIGIN,
            iced::Size::new(self.win_size.0, self.win_size.1),
        );
        let frames = floating::layer(&ctx, window);
        match (frames, gesture) {
            (None, None) => empty(),
            (Some(frames), None) => frames,
            (None, Some(gesture)) => gesture,
            (Some(frames), Some(gesture)) => iced::widget::stack![frames, gesture]
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        }
    }
}
