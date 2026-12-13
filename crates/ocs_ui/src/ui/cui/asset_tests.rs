//! Checks on the shipped customization file. That its commands exist is
//! checked with the whole registry in `src/ui_tests/cui_main.rs`.

use std::collections::BTreeSet;

use super::*;

/// The shipped file with its places filled from their commands.
fn main() -> CuiFile {
    let mut file = xml::read(MAIN_CUI).expect("the shipped customization file reads");
    command::resolve(&mut file);
    file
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
    let raw = xml::read(MAIN_CUI).expect("reads");
    assert_eq!(raw.group, "OCS");
    assert!(raw.extra.is_empty(), "unknown elements: {:?}", raw.extra);
    assert_eq!(xml::read(&xml::write(&raw)).expect("reads back"), raw);
    assert_eq!(*main_cui(), main());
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
fn every_flyout_targets_a_hidden_toolbar_of_tools() {
    let file = main();
    for toolbar in &file.toolbars {
        for item in &toolbar.items {
            if let ToolbarItem::Flyout(flyout) = item {
                let target = file
                    .toolbar(&flyout.target)
                    .unwrap_or_else(|| panic!("{}: no toolbar {}", toolbar.alias, flyout.target));
                assert!(!target.display, "{} shows by default", target.alias);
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
    // And every `fly-` toolbar is some flyout's target.
    for toolbar in file.toolbars.iter().filter(|t| t.alias.starts_with("fly-")) {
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
        ["Ribbon", "Classic", "3D Modeling Classic", "Civil Classic"]
    );
    for workspace in &file.workspaces {
        for shown in &workspace.toolbars {
            let toolbar = file
                .toolbar(&shown.alias)
                .unwrap_or_else(|| panic!("{}: no toolbar {}", workspace.name, shown.alias));
            assert!(
                !toolbar.alias.starts_with("TB_Fly"),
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
    for top in ["TB_Standard", "TB_Styles", "TB_Layers", "TB_Properties"] {
        assert_eq!(at(top), Some(ToolbarPos::Top), "{top}");
    }
    assert_eq!(at("TB_Draw"), Some(ToolbarPos::Left));
    assert_eq!(at("TB_Modify"), Some(ToolbarPos::Right));
}

#[test]
fn the_default_toolbar_set_is_complete() {
    let file = main();
    let titles: Vec<&str> = file.toolbars.iter().map(|t| t.title.as_str()).collect();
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
            ToolbarItem::Tool(tool) => QatItem::Command(
                crate::ui::cui::xml::macro_as_line(&tool.command).unwrap_or_default(),
            ),
            ToolbarItem::Control(ControlKind::UndoList) => QatItem::Builtin(QatBuiltin::Undo),
            ToolbarItem::Control(ControlKind::RedoList) => QatItem::Builtin(QatBuiltin::Redo),
            ToolbarItem::Control(ControlKind::Workspace) => QatItem::Builtin(QatBuiltin::Workspace),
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
                MenuItem::Separator | MenuItem::Kept(_) => {}
                MenuItem::Sub(sub) if sub.generated == "toolbars" => *generated += 1,
                MenuItem::Sub(sub) => walk(&sub.items, commands, generated),
            }
        }
    }
    let (mut commands, mut generated) = (0, 0);
    for menu in &main().menus {
        walk(&menu.items, &mut commands, &mut generated);
    }
    assert_eq!((commands, generated), (377, 2));
}

/// The shipped file holds its command list: every place refers to a
/// command that is there, and no tool is written out whole.
#[test]
fn every_shipped_place_refers_to_a_listed_command() {
    let file = crate::ui::cui::xml::read(crate::ui::cui::MAIN_CUI).expect("reads");
    let mut file = file;
    let mut bad = Vec::new();
    let commands = file.commands.clone();
    crate::ui::cui::command::for_each_tool(&mut file, &mut |tool| {
        if tool.cmd.is_empty() || !commands.iter().any(|c| c.id == tool.cmd) {
            bad.push(tool.id.clone());
        }
    });
    assert!(bad.is_empty(), "{bad:?}");
    let mut ids: Vec<&str> = commands.iter().map(|c| c.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), commands.len(), "command ids are unique");
}

/// Every shipped command is filed in a command group, none named after
/// another product.
#[test]
fn every_shipped_command_has_a_group() {
    let file = main();
    let missing: Vec<&str> = file
        .commands
        .iter()
        .filter(|c| c.group.trim().is_empty())
        .map(|c| c.id.as_str())
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
    let groups = file.toolbox_names();
    for wanted in ["Draw", "Modify", "Dimensions", "View", "Civil", "Surfaces"] {
        assert!(groups.iter().any(|g| g == wanted), "{wanted}");
    }
    assert!(groups
        .iter()
        .all(|g| !g.to_lowercase().contains("bricscad")));
}

/// Every ID the shipped file gives says what it names: `ws`, `tb`, `mn`,
/// `cm`, `rt` or `rp` and then a capital, and commands are lower_snake_case.
#[test]
fn every_shipped_id_starts_with_its_kind() {
    use super::ids::{kind_of, IdKind};
    let mut wrong = Vec::new();
    // The UIDs as the file has them (menus are read by them, shortcut menus
    // by their alias).
    for (tag, kinds) in [
        ("<Workspace UID=\"", &[IdKind::Workspace][..]),
        ("<Toolbar ", &[IdKind::Toolbar]),
        ("<PopMenu UID=\"", &[IdKind::Menu, IdKind::ShortcutMenu]),
        ("<RibbonTabSource UID=\"", &[IdKind::RibbonTab]),
        ("<RibbonPanelSource UID=\"", &[IdKind::RibbonPanel]),
    ] {
        for (at, _) in MAIN_CUI.match_indices(tag) {
            let rest = &MAIN_CUI[at..];
            let tag_end = rest.find('>').unwrap_or(rest.len());
            let uid = rest[..tag_end].split(" UID=\"").nth(1).unwrap_or("");
            let uid = &uid[..uid.find('"').unwrap_or(uid.len())];
            if !kind_of(uid).is_some_and(|kind| kinds.contains(&kind)) {
                wrong.push(rest[..tag_end].to_string());
            }
        }
    }
    for command in &main().commands {
        let id = command.id.as_str();
        if id.is_empty()
            || !id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            wrong.push(id.to_string());
        }
    }
    assert!(wrong.is_empty(), "IDs without their prefix: {wrong:?}");
}

/// Each toolbox of the shipped file comes once, and every command is in
/// one the file lists.
#[test]
fn every_shipped_command_is_in_a_listed_toolbox() {
    let file = main();
    let mut seen = BTreeSet::new();
    for toolbox in &file.toolboxes {
        assert!(
            seen.insert(toolbox.name.to_lowercase()),
            "toolbox {:?} twice",
            toolbox.name
        );
    }
    for command in &file.commands {
        assert!(
            file.toolbox(&command.group).is_some(),
            "{} is in no toolbox",
            command.id
        );
    }
}

/// The object menus' submenus (Dimension Edit, Annotative Object Scale)
/// read as submenus of their right-click menu, not as menus of the bar.
#[test]
fn object_menus_hold_their_submenus() {
    let file = main();
    let subs = |alias: &str| -> Vec<String> {
        file.shortcut_menu(alias)
            .unwrap_or_else(|| panic!("{alias} is shipped"))
            .items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Sub(sub) => Some(sub.title.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        subs("OBJECT_DIMENSION"),
        ["Dimension Edit", "Annotative Object Scale"]
    );
    for alias in [
        "OBJECT_HATCH",
        "OBJECT_MTEXT",
        "OBJECT_LEADER",
        "OBJECTS_DIMENSION",
    ] {
        assert_eq!(subs(alias), ["Annotative Object Scale"], "{alias}");
    }
    assert!(file.menu("cmObjectDimensionEdit").is_none());
    assert!(!file
        .menus
        .iter()
        .any(|m| m.title == "Annotative Object Scale"));
}
