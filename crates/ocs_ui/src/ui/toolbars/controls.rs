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
    if ribbon_list(kind).is_none() {
        // Not drawn yet.
        return 0.0;
    }
    if vertical {
        tm::button(size)
    } else if kind == ControlKind::Layer {
        tm::LAYER_CONTROL_W
    } else {
        tm::CONTROL_W
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::ribbon::{qat_list_source, toolbar_list_id};

    #[test]
    fn every_list_control_is_a_button_down_a_side() {
        for kind in ControlKind::ALL {
            if ribbon_list(kind).is_none() {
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
