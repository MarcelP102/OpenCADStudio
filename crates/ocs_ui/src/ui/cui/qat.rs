//! The Quick Access Toolbar in the customization file: its items as the
//! ribbon draws them, and back.
//!
//! A command is a tool, a built-in (Undo, the lists, Switch Windows) a
//! control, a separator a separator. The ribbon draws no flyouts yet, so a
//! flyout shows its first tool.

use super::{ControlKind, QatDef, Tool, ToolbarItem};
use crate::ui::ribbon::{QatBuiltin, QatItem};

fn builtin(kind: ControlKind) -> Option<QatBuiltin> {
    Some(match kind {
        ControlKind::UndoList => QatBuiltin::Undo,
        ControlKind::RedoList => QatBuiltin::Redo,
        ControlKind::Layer => QatBuiltin::LayerCombo,
        ControlKind::SwitchWindows => QatBuiltin::SwitchWindows,
        ControlKind::UserInterface => QatBuiltin::UserInterface,
        ControlKind::Workspace => QatBuiltin::Workspace,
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

fn control(builtin: QatBuiltin) -> ControlKind {
    match builtin {
        QatBuiltin::Undo => ControlKind::UndoList,
        QatBuiltin::Redo => ControlKind::RedoList,
        QatBuiltin::LayerCombo => ControlKind::Layer,
        QatBuiltin::SwitchWindows => ControlKind::SwitchWindows,
        QatBuiltin::UserInterface => ControlKind::UserInterface,
        QatBuiltin::Workspace => ControlKind::Workspace,
        QatBuiltin::Color => ControlKind::Color,
        QatBuiltin::Linetype => ControlKind::Linetype,
        QatBuiltin::Lineweight => ControlKind::Lineweight,
        QatBuiltin::TextStyle => ControlKind::TextStyle,
        QatBuiltin::DimStyle => ControlKind::DimStyle,
        QatBuiltin::MleaderStyle => ControlKind::MleaderStyle,
        QatBuiltin::TableStyle => ControlKind::TableStyle,
        QatBuiltin::DimLayer => ControlKind::DimLayer,
        QatBuiltin::MleaderLayer => ControlKind::MleaderLayer,
        QatBuiltin::CenterLayer => ControlKind::CenterLayer,
    }
}

/// The QAT's items as the ribbon draws them. `file` resolves flyouts.
pub fn to_ribbon(def: &QatDef, file: &super::CuiFile) -> Vec<QatItem> {
    def.items
        .iter()
        .filter_map(|item| match item {
            ToolbarItem::Tool(tool) => Some(QatItem::Command(ribbon_line(&tool.command))),
            ToolbarItem::Separator => Some(QatItem::Separator),
            ToolbarItem::Kept(_) => None,
            ToolbarItem::Control(kind) => builtin(*kind).map(QatItem::Builtin),
            ToolbarItem::Flyout(flyout) => {
                file.toolbar(&flyout.target)?
                    .items
                    .iter()
                    .find_map(|item| match item {
                        ToolbarItem::Tool(tool) => {
                            Some(QatItem::Command(ribbon_line(&tool.command)))
                        }
                        _ => None,
                    })
            }
        })
        .collect()
}

/// The ribbon's QAT items as the customization file keeps them, each tool
/// with an id of its own.
pub fn from_ribbon(items: &[QatItem]) -> QatDef {
    let mut ids: Vec<String> = Vec::new();
    let items = items
        .iter()
        .map(|item| match item {
            QatItem::Command(command) => {
                let base: String = command
                    .to_ascii_lowercase()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                    .collect();
                let base = format!("qat.{}", base.trim_matches('-'));
                let mut id = base.clone();
                let mut n = 1;
                while ids.contains(&id) {
                    n += 1;
                    id = format!("{base}-{n}");
                }
                ids.push(id.clone());
                ToolbarItem::Tool(Tool {
                    id,
                    title: command.clone(),
                    command: command.clone(),
                    ..Tool::default()
                })
            }
            QatItem::Builtin(b) => ToolbarItem::Control(control(*b)),
            QatItem::Separator => ToolbarItem::Separator,
        })
        .collect();
    QatDef { items }
}

/// The command line the ribbon's QAT holds for a macro: `^C^C_QSAVE` →
/// `QSAVE`; one with pauses or Enters stays as it is.
fn ribbon_line(macro_: &str) -> String {
    super::xml::macro_as_line(macro_).unwrap_or_else(|| macro_.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ribbon_item_maps_both_ways() {
        let mut items = vec![
            QatItem::Command("QSAVE".into()),
            QatItem::Separator,
            QatItem::Command("ZOOM E".into()),
        ];
        for kind in ControlKind::ALL {
            if let Some(b) = builtin(kind) {
                assert_eq!(control(b), kind);
                items.push(QatItem::Builtin(b));
            }
        }
        let def = from_ribbon(&items);
        assert_eq!(to_ribbon(&def, &super::super::CuiFile::default()), items);
    }

    #[test]
    fn the_shipped_qat_is_the_ribbon_default() {
        let main = super::super::main_cui();
        let def = main.qat.as_ref().expect("a QAT");
        assert_eq!(to_ribbon(def, main), crate::ui::ribbon::default_qat());
    }

    #[test]
    fn a_flyout_shows_its_first_tool() {
        let main = super::super::main_cui();
        let def = QatDef {
            items: vec![ToolbarItem::Flyout(super::super::Flyout {
                id: "f".into(),
                title: "Zoom".into(),
                target: "TB_FlyZoom".into(),
                own_icon: None,
            })],
        };
        assert_eq!(
            to_ribbon(&def, main),
            [QatItem::Command("ZOOM WINDOW".into())]
        );
    }
}
