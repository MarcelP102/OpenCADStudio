//! Checks on the shipped customization file. That its commands exist is
//! checked with the whole registry in `src/ui_tests/cui_main.rs`.

use std::collections::BTreeSet;

use super::*;

fn main() -> CuiFile {
    xml::read(MAIN_CUI).expect("the shipped customization file reads")
}

fn every_tool(file: &CuiFile) -> Vec<(&str, &Tool)> {
    let mut out = Vec::new();
    for toolbar in &file.toolbars {
        for item in &toolbar.items {
            if let ToolbarItem::Tool(tool) = item {
                out.push((toolbar.alias.as_str(), tool));
            }
        }
    }
    if let Some(qat) = &file.qat {
        for item in &qat.items {
            if let ToolbarItem::Tool(tool) = item {
                out.push(("qat", tool));
            }
        }
    }
    out
}

#[test]
fn the_shipped_file_reads_and_writes_back_unchanged() {
    let file = main();
    assert_eq!(file.group, "OCS");
    assert!(file.extra.is_empty(), "unknown elements: {:?}", file.extra);
    assert_eq!(xml::read(&xml::write(&file)).expect("reads back"), file);
    assert_eq!(*main_cui(), file);
}

#[test]
fn aliases_and_ids_are_unique() {
    let file = main();
    let mut aliases = BTreeSet::new();
    for toolbar in &file.toolbars {
        assert!(
            aliases.insert(toolbar.alias.to_ascii_lowercase()),
            "toolbar {} twice",
            toolbar.alias
        );
    }
    let mut ids = BTreeSet::new();
    for (_, tool) in every_tool(&file) {
        assert!(!tool.id.is_empty(), "{} has no id", tool.command);
        assert!(ids.insert(tool.id.clone()), "tool id {} twice", tool.id);
    }
    for toolbar in &file.toolbars {
        for item in &toolbar.items {
            if let ToolbarItem::Flyout(flyout) = item {
                assert!(
                    !flyout.id.is_empty(),
                    "a flyout in {} has no id",
                    toolbar.alias
                );
                assert!(
                    ids.insert(flyout.id.clone()),
                    "flyout id {} twice",
                    flyout.id
                );
            }
        }
    }
}

#[test]
fn every_flyout_targets_a_flyout_only_toolbar() {
    let file = main();
    for toolbar in &file.toolbars {
        for item in &toolbar.items {
            if let ToolbarItem::Flyout(flyout) = item {
                let target = file
                    .toolbar(&flyout.target)
                    .unwrap_or_else(|| panic!("{}: no toolbar {}", toolbar.alias, flyout.target));
                assert!(target.flyout_only, "{} is not flyout-only", target.alias);
                assert!(
                    target
                        .items
                        .iter()
                        .all(|i| matches!(i, ToolbarItem::Tool(_))),
                    "{} holds more than tools",
                    target.alias
                );
            }
        }
    }
    // And every flyout-only toolbar is some flyout's target.
    for toolbar in file.toolbars.iter().filter(|t| t.flyout_only) {
        assert!(
            file.toolbars.iter().any(|t| t
                .items
                .iter()
                .any(|i| matches!(i, ToolbarItem::Flyout(f) if f.target == toolbar.alias))),
            "{} is no flyout's target",
            toolbar.alias
        );
    }
}

/// A tool without art of its own shows the placeholder, not letters; the
/// shipped tools with art keep it.
#[test]
fn a_tool_without_art_shows_the_placeholder() {
    use crate::ui::toolbars::button::{placeholder_icon, tool_picture, PLACEHOLDER};
    assert!(crate::ui::icons::builtin_icon(PLACEHOLDER).is_some());
    let bare = Tool {
        command: "NO_SUCH_COMMAND".into(),
        ..Tool::default()
    };
    assert_eq!(tool_picture(&bare, None), placeholder_icon());
    let file = main();
    let with_art = every_tool(&file)
        .into_iter()
        .filter(|(_, tool)| tool_icon(tool).is_some())
        .count();
    assert!(with_art > 300, "{with_art} tools with art");
    for (_, tool) in every_tool(&file) {
        if let Some(art) = tool_icon(tool) {
            assert_eq!(tool_picture(tool, None), art);
        }
    }
}

#[test]
fn every_builtin_picture_exists() {
    let file = main();
    for (toolbar, tool) in every_tool(&file) {
        for image in [&tool.small, &tool.large].into_iter().flatten() {
            if let Image::Builtin(name) = image {
                assert!(
                    crate::ui::icons::builtin_icon(name).is_some(),
                    "{toolbar}: no icon {name}"
                );
            }
        }
    }
}

#[test]
fn workspaces_name_known_toolbars() {
    let file = main();
    let names: Vec<&str> = file.workspaces.iter().map(|w| w.name.as_str()).collect();
    assert_eq!(
        names,
        ["ribbon", "classic", "3d-modeling-classic", "civil-classic"]
    );
    for workspace in &file.workspaces {
        for shown in &workspace.toolbars {
            let toolbar = file
                .toolbar(&shown.alias)
                .unwrap_or_else(|| panic!("{}: no toolbar {}", workspace.name, shown.alias));
            assert!(
                !toolbar.flyout_only,
                "{} shows a flyout target",
                workspace.name
            );
        }
    }
    let classic = file.workspace("classic").expect("classic");
    let at = |alias: &str| {
        classic
            .toolbars
            .iter()
            .find(|t| t.alias == alias)
            .map(|t| t.pos)
    };
    for top in ["standard", "styles", "layers", "properties"] {
        assert_eq!(at(top), Some(ToolbarPos::Top), "{top}");
    }
    assert_eq!(at("draw"), Some(ToolbarPos::Left));
    assert_eq!(at("modify"), Some(ToolbarPos::Right));
}

#[test]
fn the_default_toolbar_set_is_complete() {
    let file = main();
    let titles: Vec<&str> = file
        .toolbars
        .iter()
        .filter(|t| !t.flyout_only)
        .map(|t| t.title.as_str())
        .collect();
    for title in [
        "Standard",
        "Styles",
        "Layers",
        "Properties",
        "Draw",
        "Modify",
        "Dimension",
        "Object Snap",
        "Inquiry",
        "UCS",
        "View",
        "Zoom",
        "Draw Order",
        "Text",
        "Insert",
        "Layouts",
        "Solid Editing",
        "Modeling",
        "Surface Creation",
        "Surface Editing",
        "Surface Analysis",
        "Control Vertices",
        "Smooth Mesh Primitives",
        "Smooth Mesh",
        "Create Points",
        "Civil Ground Data",
        "Alignments & Profiles",
        "Corridors & Sections",
        "Pipe Networks",
    ] {
        assert!(titles.contains(&title), "no toolbar {title}");
    }
    // A toolbar holding a control keeps one row by default.
    for toolbar in file.toolbars.iter().filter(|t| t.has_control()) {
        assert_eq!(toolbar.rows, 1, "{}", toolbar.alias);
    }
}

#[test]
fn the_qat_matches_the_ribbon_default() {
    use crate::ui::ribbon::{default_qat, QatBuiltin, QatItem};
    let file = main();
    let qat = file.qat.expect("a QAT");
    let mapped: Vec<QatItem> = qat
        .items
        .iter()
        .map(|item| match item {
            ToolbarItem::Tool(tool) => QatItem::Command(tool.command.clone()),
            ToolbarItem::Control(ControlKind::UndoList) => QatItem::Builtin(QatBuiltin::Undo),
            ToolbarItem::Control(ControlKind::RedoList) => QatItem::Builtin(QatBuiltin::Redo),
            ToolbarItem::Separator => QatItem::Separator,
            other => panic!("unexpected QAT item {other:?}"),
        })
        .collect();
    assert_eq!(mapped, default_qat());
}

/// The menus as ported from the menu bar's former table: 352 commands,
/// and the toolbar list generated in two places.
#[test]
fn the_menus_keep_every_command_of_the_menu_bar() {
    fn walk(items: &[MenuItem], commands: &mut usize, generated: &mut usize) {
        for item in items {
            match item {
                MenuItem::Item(tool) => {
                    assert!(!tool.command.is_empty(), "{} has no command", tool.title);
                    *commands += 1;
                }
                MenuItem::Separator => {}
                MenuItem::Sub(sub) if sub.generated == "toolbars" => *generated += 1,
                MenuItem::Sub(sub) => walk(&sub.items, commands, generated),
            }
        }
    }
    let (mut commands, mut generated) = (0, 0);
    for menu in &main().menus {
        walk(&menu.items, &mut commands, &mut generated);
    }
    assert_eq!((commands, generated), (370, 2));
}
