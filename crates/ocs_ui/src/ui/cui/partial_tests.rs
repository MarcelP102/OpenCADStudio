use super::*;
use crate::ui::cui::merge::{prefixed, Cui};
use crate::ui::cui::{edit, edit_workspace, main_cui, xml, Tool, Toolbar, ToolbarItem};

fn tool(cmd: &str) -> ToolbarItem {
    ToolbarItem::Tool(Tool {
        cmd: cmd.into(),
        ..Tool::default()
    })
}

/// A partial file ET: command `box`, toolbar TB_Blocks with it, and
/// workspace Blocks that shows the toolbar.
fn blocks() -> CuiFile {
    CuiFile {
        group: "ET".into(),
        commands: vec![CommandDef {
            id: "box".into(),
            name: "Box".into(),
            macro_: "^C^C_box".into(),
            group: "Tools".into(),
            ..CommandDef::default()
        }],
        toolbars: vec![Toolbar {
            alias: "TB_Blocks".into(),
            title: "Blocks".into(),
            items: vec![tool("box")],
            ..Toolbar::default()
        }],
        workspaces: vec![Workspace {
            name: "Blocks".into(),
            id: "wsBlocks".into(),
            toolbars: vec![crate::ui::cui::WorkspaceToolbar {
                alias: "TB_Blocks".into(),
                ..Default::default()
            }],
            ..Workspace::default()
        }],
        ..CuiFile::default()
    }
}

fn setup(user: CuiFile) -> Cui {
    Cui::new(main_cui().clone(), vec![blocks()], user)
}

/// An edit of the Customize window: on the user's file, then settled.
fn edit(cui: &mut Cui, change: impl FnOnce(&mut CuiFile, &CuiFile)) {
    let mut user = cui.user().clone();
    let mut partials = cui.partials().to_vec();
    change(&mut user, cui.resolved());
    settle(
        cui.main(),
        cui.user(),
        cui.resolved(),
        &mut user,
        &mut partials,
    );
    cui.set_edited(user, partials);
}

#[test]
fn unprefixed_is_the_reverse_of_prefixed() {
    // The shipped file has every kind of element.
    for mut file in [blocks(), main_cui().clone()] {
        file.group = "ET".into();
        let shown = prefixed(&file);
        assert!(unprefixed(&shown, &file) == file);
        assert!(prefixed(&unprefixed(&shown, &file)) == shown);
    }
}

#[test]
fn a_button_put_on_a_partial_toolbar_goes_in_the_file() {
    let own = CommandDef {
        id: "my_wall".into(),
        name: "My wall".into(),
        macro_: "^C^C_pline;w;5".into(),
        ..CommandDef::default()
    };
    let user = CuiFile {
        commands: vec![own.clone()],
        ..CuiFile::default()
    };
    let mut cui = setup(user);
    let before = cui.user().clone();
    for item in [tool("line"), tool("my_wall"), tool("my_wall")] {
        edit(&mut cui, |user, resolved| {
            edit::insert_item(user, resolved, "ET:TB_Blocks", usize::MAX, item).unwrap();
        });
    }
    assert!(cui.user() == &before, "the user's file is as it was");
    let partial = &cui.partials()[0];
    let cmds: Vec<&str> = partial.toolbars[0]
        .items
        .iter()
        .filter_map(|item| match item {
            ToolbarItem::Tool(tool) => Some(tool.cmd.as_str()),
            _ => None,
        })
        .collect();
    // OCS's command stays referred to, the user's own is copied, once.
    assert_eq!(cmds, ["box", "line", "my_wall", "my_wall"]);
    assert_eq!(partial.commands.len(), 2);
    assert_eq!(partial.command("my_wall").unwrap().macro_, own.macro_);
    // In effect the copy is the file's.
    assert!(cui.resolved().command("ET:my_wall").is_some());
    // It is all in the text of the file.
    let read = xml::read(&xml::write(partial)).unwrap();
    assert_eq!(read.toolbars[0].items.len(), 4);
}

#[test]
fn what_the_edit_did_not_touch_stays_the_users() {
    // An earlier version kept a copy of the toolbar in the user's file.
    let mut cui = setup(CuiFile::default());
    let mut old = cui.resolved().toolbar("ET:TB_Blocks").unwrap().clone();
    old.title = "Older".into();
    let mut user = CuiFile {
        toolbars: vec![old],
        ..CuiFile::default()
    };
    cui.set_user(user.clone());
    edit(&mut cui, |user, resolved| {
        edit::append_toolbar(user, resolved, "Mine").unwrap();
    });
    assert_eq!(cui.user().toolbars.len(), 2);
    assert_eq!(cui.partials()[0].toolbars[0].title, "Blocks");
    // Saving the file takes it along.
    let mut partials = cui.partials().to_vec();
    settle_older(cui.main(), cui.resolved(), &mut user, &mut partials, "et");
    assert!(user.toolbars.is_empty());
    assert_eq!(partials[0].toolbars[0].title, "Older");
    assert_eq!(partials[0].toolbars[0].alias, "TB_Blocks");
}

#[test]
fn a_partial_workspace_takes_the_edit_and_keeps_the_layout_apart() {
    let mut cui = setup(CuiFile::default());
    edit(&mut cui, |user, resolved| {
        edit::edit_workspace(user, resolved, "Blocks", |w| w.description = "Mine".into()).unwrap();
    });
    assert!(cui.user().workspaces.is_empty());
    let own = &cui.partials()[0].workspaces[0];
    assert_eq!(own.description, "Mine");
    // Only what changed: it still shows the file's menus, whichever.
    assert!(own.menus.is_none());
    assert_eq!(own.toolbars[0].alias, "TB_Blocks");

    // The layout it was left in is the user's, and stays so.
    let mut user = cui.user().clone();
    let resolved = cui.resolved().clone();
    edit::edit_workspace(&mut user, &resolved, "Blocks", |w| w.toolbars.clear()).unwrap();
    cui.set_user(user);
    edit(&mut cui, |user, resolved| {
        edit::edit_workspace(user, resolved, "Blocks", |w| w.description = "New".into()).unwrap();
    });
    let own = &cui.partials()[0].workspaces[0];
    assert_eq!((own.description.as_str(), own.toolbars.len()), ("New", 1));
    let shown = cui.resolved().workspace("Blocks").unwrap();
    assert_eq!(
        (shown.description.as_str(), shown.toolbars.len()),
        ("New", 0)
    );

    // Where OCS starts is the user's to say.
    let mut cui = setup(CuiFile::default());
    edit(&mut cui, |user, resolved| {
        edit_workspace::set_default(user, resolved, "Blocks", true).unwrap();
    });
    assert!(!cui.partials()[0].workspaces[0].default);
    assert!(cui.resolved().workspace("Blocks").unwrap().default);
}

#[test]
fn deleting_and_renaming_a_partial_toolbar_changes_the_file() {
    let mut cui = setup(CuiFile::default());
    let mut user = cui.user().clone();
    let mut partials = cui.partials().to_vec();
    let files = Files {
        user: &mut user,
        partials: &mut partials,
    };
    let shown = rename_toolbar(files, cui.resolved(), "ET:TB_Blocks", "TB_New").unwrap();
    assert_eq!(shown, "ET:TB_New");
    cui.set_edited(user.clone(), partials.clone());
    assert!(cui.resolved().toolbar("ET:TB_New").is_some());
    assert_eq!(
        cui.resolved().workspace("Blocks").unwrap().toolbars[0].alias,
        "ET:TB_New"
    );
    let files = Files {
        user: &mut user,
        partials: &mut partials,
    };
    delete_toolbar(files, "ET:TB_New").unwrap();
    assert!(partials[0].toolbars.is_empty());
}
