//! A toolbar's controls: the lists of the ribbon (layer, colour, linetype,
//! lineweight, styles), on a toolbar. Docked at the left or right, a list
//! is a button that opens it.

use iced::Element;

use crate::ui::cui::{ButtonSize, ControlKind};
use crate::ui::message::Message;
use crate::ui::ribbon::QatBuiltin;
use crate::ui::style::toolbar_metrics as tm;

/// Draws control `kind` of toolbar `alias`, across (`false`) or as a
/// button (`true`, docked at a side). The app supplies it: the lists read
/// the drawing's state.
pub type ControlView<'a> = dyn Fn(ControlKind, &str, bool) -> Element<'a, Message> + 'a;

/// The ribbon list a control shows, if it is one.
pub fn ribbon_list(kind: ControlKind) -> Option<QatBuiltin> {
    Some(match kind {
        ControlKind::Layer => QatBuiltin::LayerCombo,
        ControlKind::Color => QatBuiltin::Color,
        ControlKind::Linetype => QatBuiltin::Linetype,
        ControlKind::Lineweight => QatBuiltin::Lineweight,
        ControlKind::TextStyle => QatBuiltin::TextStyle,
        ControlKind::DimStyle => QatBuiltin::DimStyle,
        ControlKind::MleaderStyle => QatBuiltin::MleaderStyle,
        ControlKind::TableStyle => QatBuiltin::TableStyle,
        ControlKind::DimLayer => QatBuiltin::DimLayer,
        ControlKind::MleaderLayer => QatBuiltin::MleaderLayer,
        ControlKind::CenterLayer => QatBuiltin::CenterLayer,
        _ => return None,
    })
}

/// How long a control is along its toolbar: a list across, a button down.
pub fn control_len(kind: ControlKind, size: ButtonSize, vertical: bool) -> f32 {
    if vertical {
        return tm::button(size);
    }
    match kind {
        ControlKind::Layer => tm::LAYER_CONTROL_W,
        // The history lists are split buttons.
        ControlKind::UndoList | ControlKind::RedoList => tm::HISTORY_CONTROL_W,
        // The toolbar's own controls belong to the Quick Access Toolbar.
        ControlKind::SwitchWindows | ControlKind::UserInterface => 0.0,
        _ => tm::CONTROL_W,
    }
}

/// A list control the toolbar draws itself (named views, UCSs,
/// workspaces, viewport scales, visual styles, the plot style).
#[derive(Clone, Debug, Default)]
pub struct ListControl {
    /// Its id on its toolbar, `<kind>#<toolbar>`.
    pub id: String,
    /// What it shows when closed.
    pub shown: String,
    /// Its options: label, and the command line that picks it. Left empty
    /// while the list is closed: nothing but an open list reads them.
    pub items: Vec<(String, String)>,
    pub current: Option<usize>,
    /// Its picture as a button down a side.
    pub icon: Option<&'static [u8]>,
    /// Its name, the tip.
    pub tip: String,
    /// Greyed out (the plot style with colour-dependent plot styles).
    pub enabled: bool,
}

/// The id of control `kind` on toolbar `toolbar`.
pub fn control_id(kind: ControlKind, toolbar: &str) -> String {
    format!("{}#{toolbar}", kind.key())
}

/// A list control, `width` px across, or a button opening its list when
/// `vertical`; `open` while its list shows.
pub fn list_control<'a>(
    list: ListControl,
    open: bool,
    width: f32,
    vertical: bool,
    size: ButtonSize,
) -> Element<'a, Message> {
    use iced::widget::{button, container};
    use iced::Length;

    use super::Msg;
    use crate::ui::dropdown_list::DropdownList;
    let toggle = Message::Toolbars(Msg::ListToggle(list.id.clone()));
    let close = Message::Toolbars(Msg::ListClose);
    let head: Element<'a, Message> = if vertical {
        let side = tm::button(size);
        let bytes = list.icon.unwrap_or_else(super::button::placeholder_icon);
        let face: Element<'a, Message> = crate::ui::icons::tool(bytes, tm::icon(size));
        let btn = button(
            container(face)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .padding(0)
        .width(Length::Fixed(side))
        .height(Length::Fixed(side))
        .style(crate::ui::kit::flat_button_style(open));
        let btn = if list.enabled {
            btn.on_press(toggle)
        } else {
            btn
        };
        crate::ui::kit::tooltip(btn, list.tip.clone(), crate::ui::kit::TipPosition::Right)
    } else if list.enabled {
        let head = crate::ui::kit::dropdown_head(list.shown.clone(), false, open, toggle);
        let head = container(head).width(Length::Fixed(width));
        crate::ui::kit::tooltip(head, list.tip.clone(), crate::ui::kit::TipPosition::Bottom)
    } else {
        // Greyed: the value, no list.
        let head = crate::ui::kit::dropdown_head_greyed(list.shown.clone());
        let head = container(head).width(Length::Fixed(width));
        crate::ui::kit::tooltip(head, list.tip.clone(), crate::ui::kit::TipPosition::Bottom)
    };
    if !list.enabled {
        return head;
    }
    // The items are only built while the list is open (see `ListControl`).
    let open = open && !list.items.is_empty();
    let list_w =
        crate::ui::kit::dropdown_width(list.items.iter().map(|(label, _)| label.as_str()), width);
    let current = list.current;
    let rows = list
        .items
        .into_iter()
        .enumerate()
        .map(|(k, (label, command))| {
            crate::ui::kit::dropdown_option(
                label.clone(),
                label,
                Message::Toolbars(Msg::ListPick(command)),
                Some(k) == current,
            )
        })
        .collect();
    let rows = DropdownList::new(rows)
        .selected(current)
        .select_first_by_default(current.is_some())
        .on_escape(close.clone());
    crate::ui::kit::dropdown(head, rows, list_w, close, open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::ribbon::{qat_list_source, toolbar_list_id};

    #[test]
    fn every_list_control_is_a_button_down_a_side() {
        for kind in ControlKind::ALL {
            if matches!(
                kind,
                ControlKind::SwitchWindows | ControlKind::UserInterface
            ) || control_len(kind, ButtonSize::Large, false) < tm::CONTROL_W
            {
                continue;
            }
            assert_eq!(
                control_len(kind, ButtonSize::Large, true),
                tm::button(ButtonSize::Large),
                "{kind:?}"
            );
            assert!(control_len(kind, ButtonSize::Large, false) >= tm::CONTROL_W);
        }
    }

    #[test]
    fn a_toolbar_list_opens_the_ribbon_list() {
        assert_eq!(
            qat_list_source(&toolbar_list_id("QAT_COLOR", "properties")),
            qat_list_source("QAT_COLOR")
        );
        assert!(qat_list_source("QAT_COLOR").is_some());
        assert!(qat_list_source(&toolbar_list_id("QAT_LAYER_COMBO", "layers")).is_some());
    }
}
