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
            Msg::ListScroll(offset, height) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    state.list_view = (offset, height);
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
            Msg::Label(text) => self.edit_picked_place(|tool| tool.label = text),
            Msg::Ctx(change) => self.context_menu_edit(change),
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
            Msg::Pic(change) => return Ok(self.picture_edit(change)),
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
        // Picked in Tool Image: it shows there, until OK.
        if let (Ok(file), Some(Dialog::Picture(draft))) = (
            &stored,
            self.cui_editor.as_mut().and_then(|s| s.dialog.as_mut()),
        ) {
            draft.take_file(large, file.clone());
            return;
        }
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

impl OpenCADStudio {
    /// An edit of "Append context menu…" / "Edit menu aliases"; its OK
    /// makes the menu (in the user's or the partial file) or sets the
    /// menu's aliases.
    fn context_menu_edit(&mut self, change: crate::ui::window::cui_editor::context_menu::CtxEdit) {
        use crate::ui::window::cui_editor::context_menu::CtxEdit;
        let Some(Dialog::ContextMenu(draft)) =
            self.cui_editor.as_mut().and_then(|s| s.dialog.as_mut())
        else {
            return;
        };
        if change != CtxEdit::Ok {
            draft.apply(change);
            return;
        }
        if !draft.ready() {
            return;
        }
        let draft = (**draft).clone();
        let key = match &draft.editing {
            Some(key) => self
                .edit_cui(|user, resolved| {
                    edit::set_menu_aliases(user, resolved, key, draft.shown())
                })
                .map(|()| key.clone()),
            None => self.edit_toolboxes(|files, resolved| {
                let file = match &draft.file {
                    Some(group) => files
                        .partials
                        .iter_mut()
                        .find(|p| p.group.eq_ignore_ascii_case(group))
                        .ok_or(EditError::Missing)?,
                    None => files.user,
                };
                edit::append_context_menu(file, resolved, &draft.title, draft.shown())
            }),
        };
        if let Some(key) = key {
            if let Some(state) = self.cui_editor.as_mut() {
                state.dialog = None;
                state.menu = Some((key, Vec::new()));
            }
        }
    }
}

impl OpenCADStudio {
    /// An edit of "Tool Image": "…" by a file picks one, OK gives the
    /// command its pictures.
    fn picture_edit(
        &mut self,
        change: crate::ui::window::cui_editor::picture::PicEdit,
    ) -> Task<Message> {
        use crate::ui::window::cui_editor::picture::PicEdit;
        let Some(Dialog::Picture(draft)) = self.cui_editor.as_mut().and_then(|s| s.dialog.as_mut())
        else {
            return Task::none();
        };
        match change {
            PicEdit::Browse(large) => browse_picture(draft.id.clone(), large),
            PicEdit::Cancel => {
                let back = draft.back.take().map(|back| *back);
                if let Some(state) = self.cui_editor.as_mut() {
                    state.dialog = back;
                }
                Task::none()
            }
            PicEdit::Ok if draft.back.is_some() => {
                let Some((small, _)) = draft.images() else {
                    return Task::none();
                };
                let mut back = draft.back.take().map(|back| *back);
                if let Some(
                    Dialog::Tool { draft: tool, .. } | Dialog::NewTool { draft: tool, .. },
                ) = back.as_mut()
                {
                    tool.image = small.map(|image| image.to_attr()).unwrap_or_default();
                }
                if let Some(state) = self.cui_editor.as_mut() {
                    state.dialog = back;
                }
                Task::none()
            }
            PicEdit::Ok if draft.split.is_some() => {
                let Some((small, _)) = draft.images() else {
                    return Task::none();
                };
                let Some((alias, path, index)) = draft.split.clone() else {
                    return Task::none();
                };
                let done = self.edit_cui(|user, resolved| {
                    crate::ui::cui::edit_ribbon::set_item(
                        user,
                        resolved,
                        &alias,
                        &path,
                        index,
                        |item| {
                            if let crate::ui::cui::ribbon::PanelItem::Split(split) = item {
                                split.image = small;
                            }
                        },
                    )
                });
                if done.is_some() {
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.dialog = None;
                    }
                }
                Task::none()
            }
            PicEdit::Ok => {
                let Some((small, large)) = draft.images() else {
                    return Task::none();
                };
                let id = draft.id.clone();
                let done = self.edit_cui(|user, resolved| {
                    edit_command::set_command(user, resolved, &id, |command| {
                        command.small = small;
                        command.large = large;
                    })
                });
                if done.is_some() {
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.dialog = None;
                    }
                }
                Task::none()
            }
            change => {
                draft.apply(change);
                Task::none()
            }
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

    /// A file's row of the tree is picked on any page, the Ribbon's too:
    /// nothing else stays picked.
    #[test]
    fn a_files_row_is_picked_on_every_page() {
        let mut app = open();
        editor(&mut app, Msg::Node(Node::RibbonTabs));
        editor(&mut app, Msg::SelectToolbar("TB_Draw".into()));
        editor(&mut app, Msg::PickTools(TreeTarget::Group));
        let state = app.cui_editor.as_ref().unwrap();
        assert_eq!(state.tools_pick, Some(TreeTarget::Group));
        assert!(state.toolbar.is_none());
    }

    /// The window open on Draw. Apply writes the user's file: a test that
    /// applies holds [`crate::app::update::customization_file_lock`].
    fn open() -> OpenCADStudio {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.open_customize(Some("TB_Draw".into()));
        app
    }

    /// Tool Image: letters chosen for a command become its small and
    /// large pictures, kept as `(ABC)` in the file; None takes them off.
    #[test]
    fn tool_image_sets_both_pictures() {
        use crate::ui::window::cui_editor::picture::{PicDraft, PicEdit, PicKind};
        use crate::ui::window::cui_editor::Dialog;
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        let id = app.cui.resolved().commands[0].id.clone();
        let pic = |app: &mut OpenCADStudio, edits: Vec<PicEdit>| {
            editor(
                app,
                Msg::Dialog(Some(Dialog::Picture(Box::new(PicDraft::of(
                    &id, None, None,
                ))))),
            );
            for edit in edits {
                editor(app, Msg::Pic(edit));
            }
        };
        pic(
            &mut app,
            vec![
                PicEdit::Kind(PicKind::Text),
                PicEdit::Text("ab".into()),
                PicEdit::Ok,
            ],
        );
        let command = app.cui.resolved().command(&id).unwrap().clone();
        assert_eq!(command.small, Some(Image::Text("AB".into())));
        assert_eq!(command.large, command.small);
        assert!(app.cui_editor.as_ref().unwrap().dialog.is_none());
        let back = crate::ui::cui::xml::read(&crate::ui::cui::xml::write(app.cui.user())).unwrap();
        assert_eq!(
            back.command(&id).and_then(|c| c.small.clone()),
            Some(Image::Text("AB".into()))
        );
        pic(&mut app, vec![PicEdit::Kind(PicKind::None), PicEdit::Ok]);
        assert_eq!(app.cui.resolved().command(&id).unwrap().small, None);
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }

    /// "…" by Add tool's Image opens Tool Image over it: OK puts the
    /// picture in the Image field and goes back, Cancel just goes back.
    #[test]
    fn tool_image_fills_a_new_tools_image() {
        use crate::ui::window::cui_editor::picture::{PicEdit, PicKind};
        use crate::ui::window::cui_editor::Dialog;
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::NewToolIn("Draw".into(), None));
        editor(&mut app, Msg::DialogCreate(true));
        let image = |app: &OpenCADStudio| match app.cui_editor.as_ref().unwrap().dialog.as_ref() {
            Some(Dialog::NewTool { draft, .. }) => Some(draft.image.clone()),
            _ => None,
        };
        editor(&mut app, Msg::ToolImage);
        assert!(image(&app).is_none());
        editor(&mut app, Msg::Pic(PicEdit::Kind(PicKind::Text)));
        editor(&mut app, Msg::Pic(PicEdit::Text("xy".into())));
        editor(&mut app, Msg::Pic(PicEdit::Ok));
        assert_eq!(image(&app).as_deref(), Some("(XY)"));
        editor(&mut app, Msg::ToolImage);
        editor(&mut app, Msg::Pic(PicEdit::Kind(PicKind::None)));
        editor(&mut app, Msg::Pic(PicEdit::Cancel));
        assert_eq!(image(&app).as_deref(), Some("(XY)"));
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

    /// A tool is added to a toolbox through "Add tool"; one placed on a
    /// toolbar, or shipped, is not deleted (a message says why), an unused
    /// one is after the question.
    #[test]
    fn a_tool_is_added_and_only_an_unused_one_deleted() {
        use crate::ui::window::cui_editor::ToolField;
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        let add = |app: &mut OpenCADStudio, title: &str| -> String {
            editor(app, Msg::NewToolIn("Draw".into(), None));
            editor(app, Msg::DialogCreate(true));
            editor(app, Msg::DialogField(ToolField::Title, title.into()));
            editor(app, Msg::DialogField(ToolField::Command, "ZOOM E".into()));
            editor(app, Msg::DialogOk);
            let state = app.cui_editor.as_ref().unwrap();
            assert!(state.dialog.is_none());
            state.command_pick.clone().unwrap()
        };
        let id = add(&mut app, "My zoom");
        let tools = app.cui.resolved().toolbox_tools("Draw");
        assert_eq!(tools.last().map(|c| c.id.as_str()), Some(id.as_str()));
        assert_eq!(app.cui.resolved().command(&id).unwrap().macro_, "ZOOM E");
        // Placed on a toolbar: a message, and it stays.
        let draft = ToolDraft {
            title: "My zoom".into(),
            command: "ZOOM E".into(),
            ..ToolDraft::default()
        };
        editor(&mut app, Msg::PickCommand(Some(id.clone())));
        editor(&mut app, Msg::SelectItem("TB_Draw".into(), 0));
        editor(&mut app, Msg::DragTool(draft));
        editor(
            &mut app,
            Msg::DropOn(TreeTarget::ToolbarItem("TB_Draw".into(), 0)),
        );
        let placed = app
            .cui
            .resolved()
            .toolbar("TB_Draw")
            .unwrap()
            .items
            .iter()
            .find_map(|i| match i {
                ToolbarItem::Tool(t) if t.title == "My zoom" => Some(t.cmd.clone()),
                _ => None,
            })
            .expect("placed");
        editor(&mut app, Msg::DeleteTool(placed.clone()));
        assert!(matches!(
            app.cui_editor.as_ref().unwrap().dialog,
            Some(Dialog::Notice(..))
        ));
        assert!(app.cui.resolved().command(&placed).is_some());
        // Shipped: a message too.
        editor(&mut app, Msg::DeleteTool("line".into()));
        assert!(matches!(
            app.cui_editor.as_ref().unwrap().dialog,
            Some(Dialog::Notice(..))
        ));
        // Unused: asked, and gone.
        let unused = add(&mut app, "Spare");
        editor(&mut app, Msg::DeleteTool(unused.clone()));
        assert!(matches!(
            app.cui_editor.as_ref().unwrap().dialog,
            Some(Dialog::ConfirmTool(_))
        ));
        editor(&mut app, Msg::DeleteAnswer(true));
        assert!(app.cui.resolved().command(&unused).is_none());
        assert!(app.cui.resolved().command("line").is_some());
    }

    /// A toolbox is appended and picked; one with tools is not deleted, an
    /// empty one is after the question.
    #[test]
    fn a_toolbox_is_appended_and_only_an_empty_one_deleted() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        editor(&mut app, Msg::AppendToolbox(None));
        editor(&mut app, Msg::DialogTitle("Mine".into()));
        editor(&mut app, Msg::DialogOk);
        assert_eq!(
            app.cui_editor.as_ref().unwrap().tools_pick,
            Some(TreeTarget::Toolbox("Mine".into()))
        );
        assert!(app
            .cui
            .resolved()
            .toolbox_names()
            .iter()
            .any(|n| n == "Mine"));
        editor(&mut app, Msg::DeleteToolbox("Draw".into()));
        assert!(matches!(
            app.cui_editor.as_ref().unwrap().dialog,
            Some(Dialog::Notice(..))
        ));
        editor(&mut app, Msg::Dialog(None));
        editor(&mut app, Msg::DeleteToolbox("Mine".into()));
        editor(&mut app, Msg::DeleteAnswer(true));
        assert!(!app
            .cui
            .resolved()
            .toolbox_names()
            .iter()
            .any(|n| n == "Mine"));
        assert!(app
            .cui
            .resolved()
            .toolbox_names()
            .iter()
            .any(|n| n == "Draw"));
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

    /// A tool dragged onto another toolbox goes to its end and the
    /// toolbox unfolds; onto a tool of its own toolbox it takes that
    /// tool's place, from above and from below.
    #[test]
    fn a_tool_is_dragged_to_another_toolbox_and_reordered() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = open();
        let ids = |app: &OpenCADStudio, name: &str| -> Vec<String> {
            app.cui
                .resolved()
                .toolbox_tools(name)
                .iter()
                .map(|c| c.id.clone())
                .collect()
        };
        let draw = ids(&app, "Draw");
        assert!(draw.len() > 3);
        // Down: the first onto the third lands third.
        editor(&mut app, Msg::PickCommand(Some(draw[0].clone())));
        editor(&mut app, Msg::DropOn(TreeTarget::Tool(draw[2].clone())));
        assert_eq!(
            ids(&app, "Draw")[..3],
            [draw[1].clone(), draw[2].clone(), draw[0].clone()]
        );
        // Up: back onto the first lands first.
        let now = ids(&app, "Draw");
        editor(&mut app, Msg::PickCommand(Some(draw[0].clone())));
        editor(&mut app, Msg::DropOn(TreeTarget::Tool(now[0].clone())));
        assert_eq!(ids(&app, "Draw")[..3], draw[..3]);
        // Into another toolbox: at its end, unfolded and still picked.
        editor(&mut app, Msg::PickCommand(Some(draw[1].clone())));
        editor(&mut app, Msg::DropOn(TreeTarget::Toolbox("Modify".into())));
        assert_eq!(ids(&app, "Modify").last(), Some(&draw[1]));
        assert!(!ids(&app, "Draw").contains(&draw[1]));
        let state = app.cui_editor.as_ref().unwrap();
        assert!(state
            .open_toolboxes
            .contains(&crate::ui::window::cui_editor::tools::box_key("Modify")));
        assert_eq!(state.command_pick.as_deref(), Some(draw[1].as_str()));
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
