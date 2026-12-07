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

/// A loaded partial file shows as a group of its own on the pages it adds
/// to, with its toolbar under it; not on the others.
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
    send(&mut app, Msg::Tab(Tab::Menus));
    let mut ui = window(&app);
    assert!(ui.find("MYTOOLS").is_err(), "no menus: no group on Menus");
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
