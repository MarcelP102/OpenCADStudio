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
        let controls = |kind, alias: &str, vertical| self.toolbar_control(kind, alias, vertical);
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
            controls: &controls,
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
        let controls = |kind, alias: &str, vertical| self.toolbar_control(kind, alias, vertical);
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
            controls: &controls,
        };
        let window = iced::Rectangle::new(
            iced::Point::ORIGIN,
            iced::Size::new(self.win_size.0, self.win_size.1),
        );
        let mut layers: Vec<Element<'_, Message>> = Vec::new();
        layers.extend(floating::layer(&ctx, window));
        layers.extend(self.open_flyout_layer(&layout));
        layers.extend(gesture);
        match layers.len() {
            0 => empty(),
            1 => layers.remove(0),
            _ => iced::widget::stack(layers)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
        }
    }

    /// The open flyout: its tools as a strip over its button, in the
    /// toolbar's direction, over a layer that closes it on a press
    /// elsewhere.
    fn open_flyout_layer(
        &self,
        layout: &crate::ui::toolbars::ToolbarLayout,
    ) -> Option<Element<'_, Message>> {
        use crate::ui::cui::ToolbarItem;
        use crate::ui::toolbars::{Msg, Placement};
        let key = self.toolbars_ui.open_flyout.as_ref()?;
        let cui = self.cui.resolved();
        let flyout = cui
            .toolbar(&key.toolbar)?
            .items
            .iter()
            .find_map(|item| match item {
                ToolbarItem::Flyout(flyout) if flyout.id == key.flyout => Some(flyout),
                _ => None,
            })?;
        let at = crate::ui::wrap_bar::recent_bounds(&key.bounds_id())?;
        let horizontal = match layout.placement(&key.toolbar) {
            Some(Placement::Docked { side, .. }) => side.horizontal(),
            _ => true,
        };
        let strip = crate::ui::toolbars::button::flyout_strip(
            cui,
            key,
            flyout,
            self.toolbar_button_size(),
            horizontal,
        )?;
        let dismiss = iced::widget::mouse_area(
            iced::widget::Space::new()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::Toolbars(Msg::FlyoutClose));
        let border = crate::ui::style::toolbar_metrics::FLOAT_BORDER;
        Some(
            iced::widget::stack![
                dismiss,
                iced::widget::pin(strip)
                    .x(at.x - border)
                    .y(at.y - border)
                    .width(Length::Fill)
                    .height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        )
    }

    /// Control `kind` of toolbar `alias`: the ribbon's list, or a button
    /// opening it when `vertical`.
    fn toolbar_control(
        &self,
        kind: crate::ui::cui::ControlKind,
        alias: &str,
        vertical: bool,
    ) -> Element<'_, Message> {
        use crate::ui::toolbars::controls::{control_len, ribbon_list};
        let size = self.toolbar_button_size();
        match ribbon_list(kind) {
            Some(list) => {
                let width = control_len(kind, size, vertical);
                iced::widget::container(self.ribbon.toolbar_list(list, alias, width, vertical))
                    .center_y(Length::Fixed(crate::ui::style::toolbar_metrics::button(
                        size,
                    )))
                    .into()
            }
            // The other controls come in a later step.
            None => iced::widget::Space::new().width(0).height(0).into(),
        }
    }
}
