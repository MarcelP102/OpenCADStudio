//! Pictures of the Customize window's pages, for a look at its layout. Not
//! a check: run it by hand, and the pictures land in `target/cui-screens`.
//!
//! `cargo test --lib cui_screens -- --ignored`

use crate::app::{Message, OpenCADStudio};
use crate::ui::window::cui_editor::{Msg, Tab};

fn send(app: &mut OpenCADStudio, msg: Msg) {
    let _ = app.update(Message::Cui(crate::ui::cui::Msg::Editor(msg)));
}

/// The window, laid out at 1100 by 720.
fn window(app: &OpenCADStudio) -> iced_test::Simulator<'_, Message> {
    let size = iced::Size::new(1100.0, 720.0);
    let view = iced::widget::container(
        app.cui_ctx(crate::ui::modal::ModalSizing::FILL)
            .map(crate::ui::window::cui_editor::view_window)
            .expect("the Customize window is open"),
    )
    .width(size.width)
    .height(size.height);
    iced_test::Simulator::with_size(iced::Settings::default(), size, view)
}

/// A partial file with one toolbar, `Mine`, in group `MYTOOLS`.
fn partial() -> crate::ui::cui::CuiFile {
    crate::ui::cui::xml::read(
        "<CustSection><MenuGroup Name=\"MYTOOLS\"><MenuRoot><ToolbarRoot>\
         <Toolbar UID=\"Mine\"><Alias>Mine</Alias><Name>My toolbar</Name>\
         <ToolbarButton><MenuItem><MacroRef MenuMacroID=\"line\"/></MenuItem></ToolbarButton>\
         </Toolbar></ToolbarRoot></MenuRoot></MenuGroup></CustSection>",
    )
    .expect("the partial file reads")
}

/// A loaded partial file shows as a group of its own, with its toolbar
/// under it, on the pages of what a file holds; not on the others.
#[test]
fn a_partial_file_shows_as_a_group_of_its_own() {
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.open_customize_at(crate::ui::window::cui_editor::Node::Toolbars);
    if let Some(draft) = app.cui_editor.as_mut().and_then(|s| s.draft.as_mut()) {
        draft.cui.load_partial(partial());
    }
    {
        let mut ui = window(&app);
        let group = ui
            .find("MYTOOLS")
            .expect("the partial file's group")
            .bounds();
        let toolbar = ui.find("My toolbar").expect("its toolbar").bounds();
        assert!(toolbar.y > group.y, "the toolbar shows under its group");
    }
    // A file holds menus, ribbon tabs and workspaces too: its group shows
    // on Menus, Ribbon and Workspaces, empty, as a file just made does; not on a page of what
    // a file does not hold.
    send(&mut app, Msg::Tab(Tab::Menus));
    assert!(window(&app).find("MYTOOLS").is_ok(), "its group on Menus");
    send(&mut app, Msg::Tab(Tab::Ribbon));
    assert!(window(&app).find("MYTOOLS").is_ok(), "its group on Ribbon");
    send(&mut app, Msg::Tab(Tab::Workspaces));
    assert!(
        window(&app).find("MYTOOLS").is_ok(),
        "its group on Workspaces"
    );
    send(&mut app, Msg::Tab(Tab::Qat));
    assert!(window(&app).find("MYTOOLS").is_err(), "no group on the QAT");
}

/// "Append toolbar…" and "Append menu…" on a partial file's row put the
/// new one in that file, under its group.
#[test]
fn a_partial_file_takes_a_new_toolbar_and_menu() {
    use crate::ui::window::cui_editor::{Dialog, TitleFor};
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.open_customize_at(crate::ui::window::cui_editor::Node::Toolbars);
    if let Some(draft) = app.cui_editor.as_mut().and_then(|s| s.draft.as_mut()) {
        draft.cui.load_partial(partial());
    }
    let group = || Some("MYTOOLS".to_string());
    for (kind, title) in [
        (TitleFor::Toolbar(group()), "Mine A"),
        (TitleFor::Toolbar(group()), "Mine A"),
        (TitleFor::Menu(group()), "Mine B"),
    ] {
        send(
            &mut app,
            Msg::Dialog(Some(Dialog::Title(kind, title.into()))),
        );
        send(&mut app, Msg::DialogOk);
    }
    let state = app.cui_editor.as_ref().expect("open");
    let draft = state.draft.as_ref().expect("a working copy");
    let file = &draft.cui.partials()[0];
    assert_eq!(
        file.toolbars.iter().filter(|t| t.title == "Mine A").count(),
        2
    );
    assert!(file.menus.iter().any(|m| m.title == "Mine B"));
    assert!(draft
        .cui
        .user()
        .toolbars
        .iter()
        .all(|t| t.title != "Mine A"));
    assert!(state
        .menu
        .as_ref()
        .is_some_and(|(alias, _)| alias.starts_with("MYTOOLS:")));
}

/// The window as it shows, written to `target/cui-screens/<name>.png`.
fn picture(app: &OpenCADStudio, name: &str, theme: &iced::Theme) {
    let mut ui = window(app);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cui-screens");
    let _ = std::fs::create_dir_all(&folder);
    let file = folder.join(format!("{name}.png"));
    let _ = ui.snapshot(theme).expect("a picture").matches_image(&file);
}

#[test]
#[ignore = "writes pictures to look at; run by hand"]
fn cui_screens() {
    // A picture already there is compared with, not written over.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cui-screens");
    let _ = std::fs::remove_dir_all(&folder);
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.open_customize_at(crate::ui::window::cui_editor::Node::Toolbars);
    let theme = iced::Theme::Dark;
    let first = app.cui.resolved().toolbars.first().map(|t| t.alias.clone());
    if let Some(alias) = first {
        send(&mut app, Msg::SelectToolbar(alias));
    }
    picture(&app, "toolbars", &theme);
    for (tab, name) in [
        (Tab::Workspaces, "workspaces"),
        (Tab::Ribbon, "ribbon"),
        (Tab::Qat, "qat"),
        (Tab::Menus, "menus"),
        (Tab::ShortcutMenus, "shortcut-menus"),
        (Tab::Keyboard, "keyboard"),
        (Tab::Aliases, "aliases"),
    ] {
        send(&mut app, Msg::Tab(tab));
        picture(&app, name, &theme);
    }
    send(&mut app, Msg::Tab(Tab::Toolbars));
    // A toolbar item's right-click menu: Add and Insert rows.
    if let Some(alias) = app.cui.resolved().toolbars.first().map(|t| t.alias.clone()) {
        send(&mut app, Msg::SelectItem(alias.clone(), 1));
        send(
            &mut app,
            Msg::RightAt(
                iced::Point::new(330.0, 160.0),
                iced::Size::new(1100.0, 720.0),
            ),
        );
        send(
            &mut app,
            Msg::TreeMenu(crate::ui::window::cui_editor::TreeTarget::ToolbarItem(
                alias.clone(),
                1,
            )),
        );
        picture(&app, "insert-menu", &theme);
        send(&mut app, Msg::MenuClose);
        // A changed property: its name shows bold.
        send(&mut app, Msg::SelectToolbar(alias));
        send(&mut app, Msg::Title("Standard mine".into()));
        picture(&app, "bold-property", &theme);
    }
    send(&mut app, Msg::List(Some("file")));
    picture(&app, "file-menu", &theme);
    send(&mut app, Msg::List(None));
    if let Some(draft) = app.cui_editor.as_mut().and_then(|s| s.draft.as_mut()) {
        draft.cui.load_partial(partial());
    }
    send(&mut app, Msg::Fold("MYTOOLS:Mine".into()));
    picture(&app, "partial", &theme);
    // Manage, over the window, with a change of the user's picked.
    send(&mut app, Msg::ToolbarDraft("Mine".into()));
    send(&mut app, Msg::AppendToolbar);
    send(
        &mut app,
        Msg::Dialog(Some(crate::ui::window::cui_editor::Dialog::Manage)),
    );
    send(
        &mut app,
        Msg::ManagePick(crate::ui::cui::changes::Part::Toolbar("mine".into())),
    );
    let view = iced::widget::container(
        app.cui_ctx(crate::ui::modal::ModalSizing::FILL)
            .and_then(crate::ui::window::cui_editor::dialog_view)
            .expect("the Manage dialog is open"),
    )
    .width(1100.0)
    .height(720.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), (1100.0, 720.0), view);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cui-screens");
    let _ = ui
        .snapshot(&theme)
        .expect("a picture")
        .matches_image(folder.join("manage.png"));
}

/// The app window as it shows, written to `target/cui-screens/<name>.png`.
fn app_picture(ui: &mut iced_test::Simulator<'_, Message>, name: &str) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cui-screens");
    let _ = std::fs::create_dir_all(&folder);
    let _ = ui
        .snapshot(&iced::Theme::Dark)
        .expect("a picture")
        .matches_image(folder.join(format!("{name}.png")));
}

/// The workspace lists: the Quick Access Toolbar's, open, and the status
/// bar's gear with its label and menu.
#[test]
#[ignore = "writes pictures to look at; run by hand"]
fn workspace_screens() {
    let size = iced::Size::new(1400.0, 860.0);
    let window = iced::window::Id::unique();
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.automation_op(r#"{"op":"new"}"#);
    let _ = app.automation_op(r#"{"op":"run","cmd":"WSCURRENT R"}"#);
    let _ = app.update(Message::Panels(
        crate::ui::messages::PanelsMsg::ToggleRibbonDropdown(
            crate::ui::ribbon::qat::QAT_WORKSPACE_ID.to_string(),
        ),
    ));
    {
        let mut ui =
            iced_test::Simulator::with_size(iced::Settings::default(), size, app.view(window));
        app_picture(&mut ui, "qat-workspaces");
    }
    let _ = app.update(Message::Panels(
        crate::ui::messages::PanelsMsg::CloseRibbonDropdown,
    ));
    let _ = app.automation_op(r#"{"op":"run","cmd":"WSCURRENT 3D Modeling Classic"}"#);
    let _ = app.update(Message::StatusBar(
        crate::ui::messages::StatusBarMsg::ToggleWorkspaceLabel,
    ));
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, app.view(window));
    app_picture(&mut ui, "statusbar-gear");
    let title = crate::ui::cui::workspace_title("3d-modeling-classic");
    if ui.click(title.as_str()).is_ok() {
        app_picture(&mut ui, "statusbar-gear-menu");
    }
}

/// The Workspaces page: a workspace unfolded on its lists, its properties,
/// the right-click menus, a panel's properties, the import dialog, and the
/// Quick Access Toolbar's list with a separator in it.
#[test]
#[ignore = "writes pictures to look at; run by hand"]
fn workspaces_page_screens() {
    use crate::ui::cui::edit_workspace::WsList;
    use crate::ui::window::cui_editor::workspaces::{fold_key, WsEdit};
    use crate::ui::window::cui_editor::{Dialog, TreeTarget, WsImport};
    let theme = iced::Theme::Dark;
    let mut app = OpenCADStudio::new_for_test();
    let _ = app.automation_op(r#"{"op":"new"}"#);
    let _ = app.open_customize_at(crate::ui::window::cui_editor::Node::Workspaces);
    let ws = |app: &mut OpenCADStudio, e: WsEdit| send(app, Msg::Ws(e));
    // A separator after the first workspace, and a description.
    ws(&mut app, WsEdit::AddSeparator(Some(1)));
    let name = "classic".to_string();
    for key in [
        fold_key(&name, None),
        fold_key(&name, Some(WsList::Menus)),
        fold_key(&name, Some(WsList::Panels)),
        fold_key(&name, Some(WsList::OnSwitch)),
    ] {
        ws(&mut app, WsEdit::Fold(key));
    }
    let entry = |app: &OpenCADStudio, name: &str| {
        app.cui_editor
            .as_ref()
            .and_then(|s| s.draft.as_ref())
            .and_then(|d| {
                d.cui
                    .resolved()
                    .switch_list()
                    .iter()
                    .position(|e| e.name == name)
            })
            .unwrap_or(0)
    };
    let at = entry(&app, &name);
    ws(&mut app, WsEdit::Select(TreeTarget::WsEntry(at)));
    picture(&app, "ws-workspace", &theme);
    // Right-click a workspace row.
    send(
        &mut app,
        Msg::RightAt(
            iced::Point::new(200.0, 140.0),
            iced::Size::new(1100.0, 720.0),
        ),
    );
    send(&mut app, Msg::TreeMenu(TreeTarget::WsEntry(at)));
    picture(&app, "ws-entry-menu", &theme);
    send(&mut app, Msg::MenuClose);
    // Right-click a menu of the workspace.
    send(
        &mut app,
        Msg::RightAt(
            iced::Point::new(240.0, 200.0),
            iced::Size::new(1100.0, 720.0),
        ),
    );
    send(
        &mut app,
        Msg::TreeMenu(TreeTarget::WsItem(name.clone(), WsList::Menus, 0)),
    );
    picture(&app, "ws-menu-menu", &theme);
    send(&mut app, Msg::MenuClose);
    // A panel's properties.
    ws(
        &mut app,
        WsEdit::Select(TreeTarget::WsItem(name.clone(), WsList::Panels, 0)),
    );
    picture(&app, "ws-panel", &theme);
    // The import dialog, over the window.
    let mut other = crate::ui::cui::CuiFile::default();
    for (n, id) in [("classic", "x1"), ("Survey", "x2"), ("Sheets", "x3")] {
        other
            .workspaces
            .push(crate::ui::cui::Workspace::named(n, id));
    }
    if let Some(state) = app.cui_editor.as_mut() {
        state.dialog = Some(Dialog::ImportWorkspaces(Box::new(WsImport::new(
            "other.cui".into(),
            other,
        ))));
    }
    let view = iced::widget::container(
        app.cui_ctx(crate::ui::modal::ModalSizing::FILL)
            .and_then(crate::ui::window::cui_editor::dialog_view)
            .expect("the import dialog is open"),
    )
    .width(1100.0)
    .height(720.0);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), (1100.0, 720.0), view);
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/cui-screens");
    let _ = std::fs::create_dir_all(&folder);
    let _ = ui
        .snapshot(&theme)
        .expect("a picture")
        .matches_image(folder.join("ws-import.png"));
    drop(ui);
    if let Some(state) = app.cui_editor.as_mut() {
        state.dialog = None;
    }
    // Applied: the Quick Access Toolbar's list shows the separator.
    send(&mut app, Msg::Apply);
    send(&mut app, Msg::CloseAnswer(Some(false)));
    let _ = app.update(Message::Panels(
        crate::ui::messages::PanelsMsg::ToggleRibbonDropdown(
            crate::ui::ribbon::qat::QAT_WORKSPACE_ID.to_string(),
        ),
    ));
    let size = iced::Size::new(1400.0, 860.0);
    let mut ui = iced_test::Simulator::with_size(
        iced::Settings::default(),
        size,
        app.view(iced::window::Id::unique()),
    );
    app_picture(&mut ui, "ws-qat-list");
    drop(ui);
    let _ = crate::ui::cui::store::save_user(&Default::default());
}
