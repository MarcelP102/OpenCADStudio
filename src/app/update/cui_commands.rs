//! The Customize window's command list: picking a command, changing it
//! for every place that uses it, a place's own label, a new command, and
//! reverting or deleting one.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::command::CommandDef;
use crate::ui::cui::edit::{self, EditError};
use crate::ui::cui::edit_command;
use crate::ui::cui::ribbon::{row_at, PanelItem, Part, SplitEntry};
use crate::ui::cui::{Image, Tool, ToolbarItem};
use crate::ui::message::Message;
use crate::ui::window::cui_editor::{Dialog, Msg, Node, TreeTarget};

impl OpenCADStudio {
    /// The command list's messages, on the working copy. `Err` gives back
    /// a message they do not handle.
    pub(super) fn update_cui_commands(&mut self, msg: Msg) -> Result<Task<Message>, Msg> {
        match msg {
            Msg::PickCommand(id) => {
                // Picked, and held: it may be dragged into the tree.
                let draft = id
                    .as_deref()
                    .and_then(|id| self.cui.resolved().command(id))
                    .map(crate::ui::window::cui_editor::tools::command_draft);
                if let Some(state) = self.cui_editor.as_mut() {
                    state.command_pick = id;
                    state.tools_pick = None;
                    if let Some(draft) = draft {
                        state.drag = Some(crate::ui::window::cui_editor::Drag::Tool(draft));
                        state.drag_at = None;
                    }
                }
            }
            Msg::ToolboxDraft(text) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.toolbox_draft = Some(text);
                }
            }
            Msg::PickTools(target) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.toolbox_draft = None;
                    state.tools_pick = Some(target);
                    state.command_pick = None;
                    state.list = None;
                }
            }
            Msg::RenameToolbox(name, new) => {
                let below = self.cui.below_user().clone();
                if let Some(new) = self.edit_toolboxes(|files, resolved| {
                    crate::ui::cui::edit_toolbox::rename_toolbox(
                        files, &below, resolved, &name, &new,
                    )
                }) {
                    if let Some(state) = self.cui_editor.as_mut() {
                        let key = crate::ui::window::cui_editor::tools::box_key(&name);
                        if state.open_toolboxes.remove(&key) {
                            state
                                .open_toolboxes
                                .insert(crate::ui::window::cui_editor::tools::box_key(&new));
                        }
                        state.tools_pick = Some(TreeTarget::Toolbox(new));
                        state.toolbox_draft = None;
                    }
                }
            }
            Msg::ListScroll(offset, height) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.list_view = (offset, height);
                }
            }
            Msg::NewCommand => {
                if let Some(id) = self
                    .edit_cui(|user, resolved| Ok(edit_command::new_command(user, resolved, "")))
                {
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.command_pick = Some(id);
                    }
                }
            }
            Msg::RevertCommand(id) => {
                let base = self.cui.base_commands().to_vec();
                self.edit_cui(|user, _| {
                    edit_command::revert_command(user, &base, &id)
                        .then_some(())
                        .ok_or(EditError::Missing)
                });
            }
            Msg::DeleteCommand(id) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.tree_menu = None;
                    state.dialog_at = iced::Vector::ZERO;
                    state.dialog = Some(Dialog::ConfirmDelete(id));
                }
            }
            Msg::DeleteCommandAnswer(yes) => {
                let Some(Dialog::ConfirmDelete(id)) =
                    self.cui_editor.as_mut().and_then(|s| s.dialog.take())
                else {
                    return Ok(Task::none());
                };
                if yes {
                    let base = self.cui.base_commands().to_vec();
                    if self
                        .edit_cui(|user, resolved| {
                            edit_command::delete_command(user, resolved, &base, &id)
                        })
                        .is_some()
                    {
                        if let Some(state) = self.cui_editor.as_mut() {
                            // What was picked may be gone with it.
                            state.command_pick = None;
                            state.item = None;
                            state.menu = None;
                            state.qat_item = None;
                        }
                    }
                }
            }
            Msg::Label(text) => self.edit_picked_place(|tool| tool.label = text),
            Msg::NewObjectMenu(kind) => {
                let several = matches!(
                    self.cui_editor.as_ref().and_then(|s| s.dialog.as_ref()),
                    Some(Dialog::ObjectMenu { several: true })
                );
                if let Some(alias) = self.edit_cui(|user, resolved| {
                    edit::new_object_menu(user, resolved, &kind, several)
                }) {
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.dialog = None;
                        state.menu = Some((alias, Vec::new()));
                    }
                }
            }
            // A command's name, macro, help and pictures: changed for every
            // place that uses it. Off the right-click menu, whose added
            // rows are no commands of the list.
            Msg::ToolTitle(_)
            | Msg::Command(_)
            | Msg::Cli(_)
            | Msg::Help(_)
            | Msg::SmallImage(_)
            | Msg::LargeImage(_)
                if self.picked_command_id().is_some() =>
            {
                self.edit_picked_command(move |command| match msg {
                    Msg::ToolTitle(text) => command.name = text,
                    Msg::Command(text) => command.macro_ = text,
                    Msg::Cli(text) => command.cli = text.trim().to_ascii_uppercase(),
                    Msg::Help(text) => command.help = text,
                    Msg::SmallImage(text) => command.small = Image::from_attr(&text),
                    Msg::LargeImage(text) => command.large = Image::from_attr(&text),
                    _ => {}
                });
            }
            Msg::BrowsePicture(id, large) => return Ok(browse_picture(id, large)),
            Msg::PicturePicked(id, large, picked) => self.take_picture(&id, large, picked),
            // A row of the tree picked: its properties show, not the
            // command list's pick.
            Msg::SelectItem(..)
            | Msg::SelectToolbar(_)
            | Msg::SelectMenu(_)
            | Msg::SelectQat(_)
            | Msg::Node(_)
            | Msg::Tab(_)
            | Msg::Ribbon(crate::ui::window::cui_editor::ribbon::RibbonEdit::Select(_)) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.command_pick = None;
                    state.tools_pick = None;
                }
                return Err(msg);
            }
            msg => return Err(msg),
        }
        Ok(Task::none())
    }

    /// The Command List back at its top (a new filter or search lists other
    /// rows).
    pub(super) fn command_list_to_top(&mut self) -> Task<Message> {
        if let Some(state) = self.cui_editor.as_mut() {
            state.list_view.0 = 0.0;
        }
        iced::widget::operation::snap_to(
            iced::widget::Id::new(crate::ui::window::cui_editor::tools::LIST_ID),
            iced::widget::scrollable::RelativeOffset::START,
        )
    }

    /// A picture file picked for command `id`: a copy is kept in the
    /// user's icon folder and the command shows it. One that cannot be
    /// read says why in the window.
    fn take_picture(&mut self, id: &str, large: bool, picked: Option<Result<Vec<u8>, String>>) {
        let stored = match picked {
            None => return,
            Some(Ok(bytes)) => crate::ui::user_icons::store(&bytes)
                .map_err(|refused| crate::i18n::plain(refused.text())),
            Some(Err(error)) => Err(error),
        };
        match stored {
            Ok(file) => {
                let image = Some(Image::File(file));
                self.edit_cui(|user, resolved| {
                    edit_command::set_command(user, resolved, id, |command| {
                        if large {
                            command.large = image;
                        } else {
                            command.small = image;
                        }
                    })
                });
            }
            Err(error) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.error = Some(error);
                }
            }
        }
    }

    /// The command the properties show: the Command List's pick, else the
    /// one the picked button or menu item refers to.
    pub(super) fn picked_command_id(&self) -> Option<String> {
        let state = self.cui_editor.as_ref()?;
        if let Some(id) = &state.command_pick {
            return Some(id.clone());
        }
        self.picked_place_tool()
            .map(|tool| tool.cmd)
            .filter(|cmd| !cmd.is_empty())
    }

    /// Change the command the properties show, for every place.
    pub(super) fn edit_picked_command(&mut self, change: impl FnOnce(&mut CommandDef)) {
        let Some(id) = self.picked_command_id() else {
            return;
        };
        self.edit_cui(|user, resolved| edit_command::set_command(user, resolved, &id, change));
    }

    /// The picked button or menu item of the node on show.
    fn picked_place_tool(&self) -> Option<Tool> {
        let state = self.cui_editor.as_ref()?;
        let resolved = self.cui.resolved();
        let tool = |item: &ToolbarItem| match item {
            ToolbarItem::Tool(tool) => Some(tool.clone()),
            _ => None,
        };
        match state.node {
            Node::Toolbars => {
                let toolbar = resolved.toolbar(state.toolbar.as_deref()?)?;
                tool(toolbar.items.get(state.item?)?)
            }
            Node::Qat => tool(resolved.qat.as_ref()?.items.get(state.qat_item?)?),
            Node::RibbonTabs | Node::RibbonPanels => match self.ribbon_pick()? {
                TreeTarget::PanelPart(alias, Part::Item(path, index)) => {
                    let panel = resolved.ribbon_panel(&alias)?;
                    match row_at(&panel.rows, &path)?.items.get(index)? {
                        PanelItem::Button { tool, .. } => Some(tool.clone()),
                        _ => None,
                    }
                }
                TreeTarget::PanelPart(alias, Part::Entry(path, index, entry)) => {
                    let panel = resolved.ribbon_panel(&alias)?;
                    match row_at(&panel.rows, &path)?.items.get(index)? {
                        PanelItem::Split(split) => match split.entries().get(entry)? {
                            SplitEntry::Tool(tool) => Some(tool.clone()),
                            SplitEntry::Separator => None,
                        },
                        _ => None,
                    }
                }
                _ => None,
            },
            Node::Menus | Node::ShortcutMenus => {
                match edit::menu_entry(resolved, state.menu.as_ref()?)? {
                    crate::ui::cui::MenuItem::Item(tool) => Some(tool.clone()),
                    _ => None,
                }
            }
            // An On Switch tool: its command.
            Node::Workspaces => match self.ws_pick()? {
                TreeTarget::WsItem(name, crate::ui::cui::edit_workspace::WsList::OnSwitch, i) => {
                    let id = resolved.workspace(&name)?.on_switch.get(i)?.clone();
                    Some(Tool {
                        cmd: id,
                        ..Tool::default()
                    })
                }
                _ => None,
            },
            Node::Keyboard | Node::Aliases => None,
        }
    }

    /// Change the picked button or menu item itself (its label, or the
    /// whole tool a new one is written out as).
    pub(super) fn edit_picked_place(&mut self, change: impl FnOnce(&mut Tool)) {
        let Some(state) = self.cui_editor.as_ref() else {
            return;
        };
        match state.node {
            Node::Toolbars => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    change(tool);
                }
            }),
            Node::Menus | Node::ShortcutMenus => {
                let picked = state.menu.clone();
                self.edit_menu_tool(picked, change);
            }
            Node::Qat => {
                let Some(index) = state.qat_item else {
                    return;
                };
                let Some(mut item) = self
                    .cui
                    .resolved()
                    .qat
                    .as_ref()
                    .and_then(|qat| qat.items.get(index).cloned())
                else {
                    return;
                };
                if let ToolbarItem::Tool(tool) = &mut item {
                    change(tool);
                }
                self.edit_cui(|user, resolved| {
                    edit::delete_qat(user, resolved, index)?;
                    edit::insert_qat(user, resolved, index.checked_sub(1), item);
                    Ok(())
                });
            }
            Node::RibbonTabs | Node::RibbonPanels => self.edit_picked_tool(change, None),
            Node::Workspaces | Node::Keyboard | Node::Aliases => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::cui::{Image, MenuItem, Tool, ToolbarItem};
    use crate::ui::window::cui_editor::{Dialog, Msg, Node, ToolDraft, TreeTarget};

    fn editor(app: &mut OpenCADStudio, msg: Msg) {
        let _ = app.update_cui_editor(msg);
        let _ = app.update_cui_editor(Msg::Apply);
    }

    fn draw_line(app: &OpenCADStudio) -> Tool {
        match app.cui.resolved().toolbar("TB_Draw").map(|t| &t.items[0]) {
            Some(ToolbarItem::Tool(tool)) => tool.clone(),
            other => panic!("{other:?}"),
        }
    }

    fn menu_line(app: &OpenCADStudio) -> Tool {
        let draw = app.cui.resolved().menu("mnDraw").expect("the Draw menu");
        draw.items
            .iter()
            .find_map(|item| match item {
                MenuItem::Item(tool) if tool.cmd == "line" => Some(tool.clone()),
                _ => None,
            })
            .expect("Line in the Draw menu")
    }

    /// The window open on Draw. Apply writes the user's file: a test that
    /// applies holds [`crate::app::update::customization_file_lock`].
    fn open() -> OpenCADStudio {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.open_customize(Some("TB_Draw".into()));
        app
    }

    /// LINE's picture changed on the Draw toolbar's button shows on the
    /// Draw menu's item too; Revert puts the shipped one back.
    #[test]
    fn a_command_changed_at_one_place_changes_everywhere() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::SelectItem("TB_Draw".into(), 0));
        assert_eq!(draw_line(&app).cmd, "line");
        editor(&mut app, Msg::SmallImage("draw/arc".into()));
        let arc = Some(Image::Builtin("draw/arc".into()));
        assert_eq!(draw_line(&app).small, arc);
        assert_eq!(menu_line(&app).small, arc);
        assert!(app.cui.user().command("line").is_some());

        editor(&mut app, Msg::RevertCommand("line".into()));
        assert!(app.cui.user().command("line").is_none());
        assert_eq!(
            draw_line(&app).small,
            crate::ui::cui::main_cui().command("line").unwrap().small
        );
    }

    /// A menu item's own label is its own: the toolbar's tip stays the
    /// command's name.
    #[test]
    fn a_label_stays_with_its_place() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::Node(Node::Menus));
        let draw = app.cui.resolved().menu("mnDraw").unwrap();
        let index = draw
            .items
            .iter()
            .position(|i| matches!(i, MenuItem::Item(t) if t.cmd == "line"))
            .unwrap();
        editor(&mut app, Msg::SelectMenu(("mnDraw".into(), vec![index])));
        editor(&mut app, Msg::Label("&Line segment".into()));
        assert_eq!(menu_line(&app).title, "&Line segment");
        assert_eq!(draw_line(&app).title, "Line");
    }

    /// A command of the user's still placed on a toolbar is not deleted.
    #[test]
    fn a_command_in_use_is_not_deleted() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::NewCommand);
        let id = app
            .cui_editor
            .as_ref()
            .unwrap()
            .command_pick
            .clone()
            .unwrap();
        editor(&mut app, Msg::Command("ZOOM E".into()));
        editor(&mut app, Msg::ToolTitle("My zoom".into()));
        assert_eq!(app.cui.resolved().command(&id).unwrap().macro_, "ZOOM E");
        let draft = ToolDraft {
            title: "My zoom".into(),
            command: "ZOOM E".into(),
            ..ToolDraft::default()
        };
        editor(&mut app, Msg::SelectItem("TB_Draw".into(), 0));
        editor(&mut app, Msg::DragTool(draft.clone()));
        editor(
            &mut app,
            Msg::DropOn(TreeTarget::ToolbarItem("TB_Draw".into(), 0)),
        );
        // The place refers to a command with that macro.
        let placed = app
            .cui
            .resolved()
            .toolbar("TB_Draw")
            .unwrap()
            .items
            .iter()
            .find_map(|i| match i {
                ToolbarItem::Tool(t) if t.command == "ZOOM E" && t.title == "My zoom" => {
                    Some(t.cmd.clone())
                }
                _ => None,
            })
            .expect("placed");
        editor(&mut app, Msg::DeleteCommand(placed.clone()));
        assert!(matches!(
            app.cui_editor.as_ref().unwrap().dialog,
            Some(Dialog::ConfirmDelete(_))
        ));
        editor(&mut app, Msg::DeleteCommandAnswer(true));
        // Still used on the toolbar: it stays.
        assert!(app.cui.resolved().command(&placed).is_some());
        // A shipped command is not deleted.
        editor(&mut app, Msg::DeleteCommand("line".into()));
        editor(&mut app, Msg::DeleteCommandAnswer(true));
        assert!(app.cui.resolved().command("line").is_some());
    }
    /// A command picked in the Command List and let go on a toolbar is
    /// placed there referring to that command, not a copy.
    #[test]
    fn a_picked_command_dropped_on_a_toolbar_refers_to_it() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        let commands = app.cui.resolved().commands.len();
        editor(&mut app, Msg::PickCommand(Some("zoom_e".into())));
        assert_eq!(
            app.cui_editor.as_ref().unwrap().command_pick.as_deref(),
            Some("zoom_e")
        );
        editor(
            &mut app,
            Msg::DropOn(TreeTarget::ToolbarItem("TB_Draw".into(), 0)),
        );
        let draw = app.cui.resolved().toolbar("TB_Draw").unwrap();
        assert!(draw
            .items
            .iter()
            .any(|i| matches!(i, ToolbarItem::Tool(t) if t.cmd == "zoom_e" && t.label.is_empty())));
        assert_eq!(app.cui.resolved().commands.len(), commands);
        // A row of the tree picked: its properties again.
        editor(&mut app, Msg::SelectItem("TB_Draw".into(), 0));
        assert!(app.cui_editor.as_ref().unwrap().command_pick.is_none());
    }

    /// What a file read kept apart is said once, when the window opens.
    #[test]
    fn the_kept_apart_note_shows_once() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = OpenCADStudio::new_for_test();
        use crate::ui::cui::{CuiFile, Tool, Toolbar, ToolbarItem};
        // A tool written out whole, as an edit makes it.
        let user = CuiFile {
            toolbars: vec![Toolbar {
                alias: "mine".into(),
                title: "Mine".into(),
                display: true,
                items: vec![ToolbarItem::Tool(Tool {
                    id: "mine.z".into(),
                    title: "Zoom E".into(),
                    command: "ZOOM E".into(),
                    help: "Mine.".into(),
                    ..Tool::default()
                })],
                ..Toolbar::default()
            }],
            ..CuiFile::default()
        };
        app.cui =
            crate::ui::cui::merge::Cui::new(crate::ui::cui::main_cui().clone(), Vec::new(), user);
        let _ = app.open_customize(None);
        let note = app
            .cui_editor
            .as_ref()
            .unwrap()
            .note
            .clone()
            .expect("a note");
        assert!(note.contains("ZOOM E"), "{note}");
        let _ = app.update_cui_editor(Msg::Apply);
        app.cui_editor = None;
        let _ = app.open_customize(None);
        assert!(app.cui_editor.as_ref().unwrap().note.is_none());
    }

    /// The Command List keeps where it is scrolled (only the rows there
    /// are built); a new filter or search takes it back to the top.
    #[test]
    fn the_command_list_follows_its_scroll_and_a_new_filter_resets_it() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::ListScroll(360.0, 240.0));
        assert_eq!(app.cui_editor.as_ref().unwrap().list_view, (360.0, 240.0));
        editor(&mut app, Msg::ListScroll(90.0, 240.0));
        editor(&mut app, Msg::Search("line".into()));
        assert_eq!(app.cui_editor.as_ref().unwrap().list_view.0, 0.0);
    }

    /// A toolbox picked in the Available tools shows its name; a new name
    /// typed and entered renames it, its tools with it, and it stays
    /// picked.
    #[test]
    fn a_toolbox_is_picked_and_renamed() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        let draw: Vec<String> = app
            .cui
            .resolved()
            .toolbox_tools("Draw")
            .iter()
            .map(|c| c.id.clone())
            .collect();
        assert!(!draw.is_empty());
        editor(&mut app, Msg::PickTools(TreeTarget::Toolbox("Draw".into())));
        assert_eq!(
            app.cui_editor.as_ref().unwrap().tools_pick,
            Some(TreeTarget::Toolbox("Draw".into()))
        );
        editor(&mut app, Msg::ToolboxDraft("Shapes".into()));
        editor(&mut app, Msg::RenameToolbox("Draw".into(), "Shapes".into()));
        let state = app.cui_editor.as_ref().unwrap();
        assert_eq!(state.tools_pick, Some(TreeTarget::Toolbox("Shapes".into())));
        assert!(state.toolbox_draft.is_none());
        let shapes: Vec<String> = app
            .cui
            .resolved()
            .toolbox_tools("Shapes")
            .iter()
            .map(|c| c.id.clone())
            .collect();
        assert_eq!(shapes, draw);
        // Picking a command shows it instead.
        editor(&mut app, Msg::PickCommand(Some(draw[0].clone())));
        assert!(app.cui_editor.as_ref().unwrap().tools_pick.is_none());
    }
}

/// Ask for a picture file for command `id`'s small or `large` picture.
#[cfg(not(target_arch = "wasm32"))]
fn browse_picture(id: String, large: bool) -> Task<Message> {
    use crate::ui::user_icons;
    Task::perform(
        async {
            let handle = crate::sys::file_dialog()
                .add_filter(
                    crate::i18n::plain(crate::tr!("user-commands", "pictures")),
                    user_icons::TYPES,
                )
                .pick_file()
                .await?;
            let path = crate::sys::handle_path(&handle);
            // The size first: a file that is far too big is not read.
            let size = std::fs::metadata(&path).map_or(0, |data| data.len());
            if size > user_icons::MAX_BYTES as u64 {
                return Some(Err(crate::i18n::plain(user_icons::Refused::TooBig.text())));
            }
            Some(std::fs::read(path).map_err(|error| error.to_string()))
        },
        move |picked| {
            Message::Cui(crate::ui::cui::Msg::Editor(Msg::PicturePicked(
                id.clone(),
                large,
                picked,
            )))
        },
    )
}

#[cfg(target_arch = "wasm32")]
fn browse_picture(_id: String, _large: bool) -> Task<Message> {
    Task::none()
}
