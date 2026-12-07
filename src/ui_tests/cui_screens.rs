//! Pictures of the Customize window's pages, for a look at its layout. Not
//! a check: run it by hand, and the pictures land in `target/cui-screens`.
//!
//! `cargo test --lib cui_screens -- --ignored`

use crate::app::{Message, OpenCADStudio};
use crate::ui::window::cui_editor::{Msg, Tab};

fn send(app: &mut OpenCADStudio, msg: Msg) {
    let _ = app.update(Message::Cui(crate::ui::cui::Msg::Editor(msg)));
}

/// The window as it shows at `size`, written to `target/cui-screens/<name>.png`.
fn picture(app: &OpenCADStudio, name: &str, theme: &iced::Theme) {
    let size = iced::Size::new(1100.0, 720.0);
    let view = iced::widget::container(
        app.cui_ctx(crate::ui::modal::ModalSizing::FILL)
            .map(crate::ui::window::cui_editor::view_window)
            .expect("the Customize window is open"),
    )
    .width(size.width)
    .height(size.height);
    let mut ui = iced_test::Simulator::with_size(iced::Settings::default(), size, view);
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
}
