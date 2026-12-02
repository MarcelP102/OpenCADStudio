//! The toolbar bands around the drawing area: top, bottom, left and right,
//! outside the docked palettes.

use iced::widget::{column, row};
use iced::{Element, Length};

use crate::app::OpenCADStudio;
use crate::ui::message::Message;
use crate::ui::toolbars::band::{band, Ctx};
use crate::ui::toolbars::Side;

impl OpenCADStudio {
    /// `center` (the palettes and the drawing) with the docked toolbar
    /// bands around it: the top and bottom bands run the full width, the
    /// side bands between them.
    pub(in crate::app) fn with_toolbar_bands<'a>(
        &'a self,
        center: Element<'a, Message>,
    ) -> Element<'a, Message> {
        let layout = self.toolbar_layout();
        if !self.toolbars_visible() || layout.shown.is_empty() {
            return center;
        }
        let ctx = Ctx {
            cui: self.cui.resolved(),
            layout: &layout,
            size: self.toolbar_button_size(),
            flyout_last: &self.prefs.flyout_last,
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
}
