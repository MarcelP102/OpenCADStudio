//! The Customize window: its edits, kept in the user's customization file.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::edit::{self, EditError};
use crate::ui::cui::{ControlKind, CuiFile, Image, Toolbar, ToolbarItem};
use crate::ui::message::Message;
use crate::ui::window::cui_editor::{Msg, Node};

fn error_text(error: EditError) -> String {
    match error {
        EditError::BadTitle => crate::tr!("cui", "bad-title"),
        EditError::AliasTaken => crate::tr!("cui", "alias-taken"),
        EditError::Shipped => crate::tr!("cui", "shipped"),
        EditError::Missing => String::new(),
    }
}

impl OpenCADStudio {
    /// Run `change` on the user's customization file; on success keep it
    /// (saved at once) and show it, else say why in the window.
    fn edit_cui<T>(
        &mut self,
        change: impl FnOnce(&mut CuiFile, &CuiFile) -> Result<T, EditError>,
    ) -> Option<T> {
        let mut user = self.cui.user().clone();
        let resolved = self.cui.resolved().clone();
        match change(&mut user, &resolved) {
            Ok(value) => {
                if let Err(error) = crate::ui::cui::store::save_user(&user) {
                    self.command_line
                        .push_error(&crate::tr!("cui", "save-failed", error = error));
                }
                self.cui.set_user(user);
                self.cui_changed();
                if let Some(state) = self.cui_editor.as_mut() {
                    state.error = None;
                }
                Some(value)
            }
            Err(error) => {
                if let Some(state) = self.cui_editor.as_mut() {
                    let text = error_text(error);
                    state.error = (!text.is_empty()).then_some(text);
                }
                None
            }
        }
    }

    /// The picked toolbar and item.
    fn cui_pick(&self) -> (Option<String>, Option<usize>) {
        self.cui_editor
            .as_ref()
            .map_or((None, None), |s| (s.toolbar.clone(), s.item))
    }

    /// The picked item, changed by `change`.
    fn edit_picked_item(&mut self, change: impl FnOnce(&mut ToolbarItem)) {
        let (Some(alias), Some(index)) = self.cui_pick() else {
            return;
        };
        let Some(mut item) = self
            .cui
            .resolved()
            .toolbar(&alias)
            .and_then(|t| t.items.get(index).cloned())
        else {
            return;
        };
        change(&mut item);
        self.edit_cui(|user, resolved| edit::set_item(user, resolved, &alias, index, item));
    }

    /// The picked toolbar's properties, changed by `change`.
    fn edit_picked_toolbar(&mut self, change: impl FnOnce(&mut Toolbar)) {
        let (Some(alias), _) = self.cui_pick() else {
            return;
        };
        let Some(mut props) = self.cui.resolved().toolbar(&alias).cloned() else {
            return;
        };
        change(&mut props);
        let new_alias = props.alias.clone();
        if self
            .edit_cui(|user, resolved| edit::set_toolbar(user, resolved, &alias, &props))
            .is_some()
        {
            if let Some(state) = self.cui_editor.as_mut() {
                if !new_alias.eq_ignore_ascii_case(&alias) {
                    state.open.remove(&alias);
                    state.open.insert(new_alias.clone());
                    // Shown under its old alias: shown under the new one.
                    for layout in self.prefs.toolbar_layouts.values_mut() {
                        for (shown, _) in &mut layout.shown {
                            if shown.eq_ignore_ascii_case(&alias) {
                                *shown = new_alias.clone();
                            }
                        }
                    }
                }
                state.toolbar = Some(new_alias);
                state.alias_draft = None;
            }
        }
    }

    /// Put `item` after the picked item (at the end without one), and pick it.
    fn append_item(&mut self, item: ToolbarItem) {
        let (Some(alias), picked) = self.cui_pick() else {
            return;
        };
        let at = picked.map_or(usize::MAX, |index| index + 1);
        if let Some(index) =
            self.edit_cui(|user, resolved| edit::insert_item(user, resolved, &alias, at, item))
        {
            if let Some(state) = self.cui_editor.as_mut() {
                state.open.insert(alias);
                state.item = Some(index);
            }
        }
    }

    pub(in crate::app) fn update_cui_editor(&mut self, msg: Msg) -> Task<Message> {
        let Some(state) = self.cui_editor.as_mut() else {
            return Task::none();
        };
        match msg {
            Msg::Node(node) => {
                state.node = node;
                state.toolbar = None;
                state.item = None;
                state.list = None;
            }
            Msg::SelectToolbar(alias) => {
                state.toolbar = Some(alias);
                state.item = None;
                state.alias_draft = None;
            }
            Msg::SelectItem(alias, index) => {
                state.toolbar = Some(alias);
                state.item = Some(index);
            }
            Msg::Fold(alias) => {
                if !state.open.remove(&alias) {
                    state.open.insert(alias);
                }
            }
            Msg::ToolbarDraft(text) => state.toolbar_draft = text,
            Msg::CommandDraft(text) => state.command_draft = text,
            Msg::List(list) => state.list = list,
            Msg::AppendToolbar => {
                let title = state.toolbar_draft.clone();
                if let Some(alias) =
                    self.edit_cui(|user, resolved| edit::append_toolbar(user, resolved, &title))
                {
                    self.show_toolbar(&alias, None);
                    self.save_config();
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.toolbar_draft.clear();
                        state.open.insert(alias.clone());
                        state.toolbar = Some(alias);
                        state.item = None;
                    }
                }
            }
            Msg::AppendTool => {
                let command = state.command_draft.trim().to_string();
                let (Some(alias), _) = self.cui_pick() else {
                    return Task::none();
                };
                if command.is_empty() {
                    return Task::none();
                }
                // The tool is titled like its menu item, else by its command.
                let title = crate::ui::menu_bar::entry_for_line(&command)
                    .map(|(label, _)| label)
                    .unwrap_or_else(|| command.clone());
                let tool = edit::new_tool(self.cui.resolved(), &alias, &title, &command);
                self.append_item(tool);
                if let Some(state) = self.cui_editor.as_mut() {
                    state.command_draft.clear();
                }
            }
            Msg::AppendFlyout => {
                let (Some(alias), _) = self.cui_pick() else {
                    return Task::none();
                };
                // It opens the Zoom flyout's toolbar until another is picked.
                let target = "fly-zoom";
                let flyout = edit::new_flyout(self.cui.resolved(), &alias, target);
                self.append_item(flyout);
            }
            Msg::AppendControl => self.append_item(edit::new_control(ControlKind::Layer)),
            Msg::AppendSeparator => self.append_item(ToolbarItem::Separator),
            Msg::Delete => {
                let (Some(alias), picked) = self.cui_pick() else {
                    return Task::none();
                };
                match picked {
                    Some(index) => {
                        if self
                            .edit_cui(|user, resolved| {
                                edit::delete_item(user, resolved, &alias, index)
                            })
                            .is_some()
                        {
                            if let Some(state) = self.cui_editor.as_mut() {
                                state.item = None;
                            }
                        }
                    }
                    None => {
                        let main = self.cui.main().clone();
                        if self
                            .edit_cui(|user, _| edit::delete_toolbar(user, &main, &alias))
                            .is_some()
                        {
                            self.hide_toolbar(&alias);
                            self.save_config();
                            if let Some(state) = self.cui_editor.as_mut() {
                                state.toolbar = None;
                            }
                        }
                    }
                }
            }
            Msg::Move(up) => {
                let (Some(alias), Some(index)) = self.cui_pick() else {
                    return Task::none();
                };
                if let Some(to) = self
                    .edit_cui(|user, resolved| edit::move_item(user, resolved, &alias, index, up))
                {
                    if let Some(state) = self.cui_editor.as_mut() {
                        state.item = Some(to);
                    }
                }
            }
            Msg::Revert => {
                let (Some(alias), _) = self.cui_pick() else {
                    return Task::none();
                };
                let main = self.cui.main().clone();
                self.edit_cui(|user, _| {
                    edit::revert_toolbar(user, &main, &alias)
                        .then_some(())
                        .ok_or(EditError::Missing)
                });
                if let Some(state) = self.cui_editor.as_mut() {
                    state.item = None;
                }
            }
            Msg::Title(title) => self.edit_picked_toolbar(|t| t.title = title),
            Msg::AliasDraft(text) => state.alias_draft = Some(text),
            Msg::AliasCommit => {
                if let Some(alias) = state.alias_draft.clone() {
                    self.edit_picked_toolbar(|t| t.alias = alias.trim().to_string());
                }
            }
            Msg::Position(pos) => {
                state.list = None;
                self.edit_picked_toolbar(|t| t.pos = pos);
            }
            Msg::Display(on) => self.edit_picked_toolbar(|t| t.display = on),
            Msg::Rows(text) => {
                if let Ok(rows) = text.trim().parse::<u8>() {
                    self.edit_picked_toolbar(|t| t.rows = rows.max(1));
                }
            }
            Msg::X(text) => {
                if let Ok(x) = text.trim().parse::<f32>() {
                    self.edit_picked_toolbar(|t| t.x = x);
                }
            }
            Msg::Y(text) => {
                if let Ok(y) = text.trim().parse::<f32>() {
                    self.edit_picked_toolbar(|t| t.y = y);
                }
            }
            Msg::FlyoutOnly(on) => self.edit_picked_toolbar(|t| t.flyout_only = on),
            Msg::ToolTitle(text) => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    tool.title = text;
                }
            }),
            Msg::Help(text) => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    tool.help = text;
                }
            }),
            Msg::Command(text) => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    tool.command = text;
                }
            }),
            Msg::SmallImage(text) => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    tool.small = Image::from_attr(&text);
                }
            }),
            Msg::LargeImage(text) => self.edit_picked_item(|item| {
                if let ToolbarItem::Tool(tool) = item {
                    tool.large = Image::from_attr(&text);
                }
            }),
            Msg::FlyoutTarget(target) => {
                state.list = None;
                let title = self
                    .cui
                    .resolved()
                    .toolbar(&target)
                    .map(|t| t.title.clone())
                    .unwrap_or_default();
                self.edit_picked_item(|item| {
                    if let ToolbarItem::Flyout(flyout) = item {
                        flyout.target = target;
                        flyout.title = title;
                    }
                });
            }
            Msg::OwnIcon(on) => self.edit_picked_item(|item| {
                if let ToolbarItem::Flyout(flyout) = item {
                    // Its own picture starts as a generic one; the Small
                    // image of a tool sets another.
                    flyout.own_icon = on.then(|| Image::Builtin("ui/more".to_string()));
                }
            }),
            Msg::Control(kind) => {
                state.list = None;
                self.edit_picked_item(|item| *item = ToolbarItem::Control(kind));
            }
            Msg::LoadPartial => {
                state.list = None;
                return self.update(Message::MenuCommand("CUILOAD".to_string()));
            }
            Msg::SaveMainAs => {
                state.list = None;
                return save_main_as();
            }
            Msg::Search(text) => {
                state.search = text;
                state.hit = 0;
            }
            Msg::FindNext(forward) => {
                let count = crate::ui::command_line::ranked_matches(
                    &state.search,
                    &self.command_line.dynamic_commands,
                    &self.command_aliases,
                )
                .len()
                .min(crate::ui::window::cui_editor::commands::MAX_ROWS);
                if let Some(state) = self.cui_editor.as_mut() {
                    state.hit =
                        crate::ui::window::cui_editor::commands::step(state.hit, count, forward);
                }
            }
            Msg::DragCommand(command) => state.dragging = Some(command),
            Msg::DragEnd => state.dragging = None,
            Msg::AddCommand(command) => {
                state.dragging = None;
                state.command_draft = command;
                return self.update_cui_editor(Msg::AppendTool);
            }
            Msg::DropOn(alias, index) => {
                let Some(command) = state.dragging.take() else {
                    return Task::none();
                };
                // Dropped on a toolbar: at its end; on an item: after it.
                state.toolbar = Some(alias.clone());
                state.item = index;
                state.command_draft = command;
                return self.update_cui_editor(Msg::AppendTool);
            }
            Msg::RibbonPanels => {
                self.cui_editor = None;
                return self.update(Message::Ribbon(crate::ui::ribbon::RibbonMsg::CustomizeOpen));
            }
        }
        if let Some(state) = self.cui_editor.as_mut() {
            if state.node != Node::Toolbars {
                state.toolbar = None;
            }
        }
        Task::none()
    }
}

/// File ▸ Save main customization file as…: a copy of the shipped file to
/// start a partial file from.
fn save_main_as() -> Task<Message> {
    let text = crate::ui::cui::MAIN_CUI.to_string();
    #[cfg(target_arch = "wasm32")]
    {
        crate::sys::download_bytes("main.cui", text.as_bytes());
        Task::none()
    }
    #[cfg(not(target_arch = "wasm32"))]
    Task::perform(
        async move {
            let handle = crate::sys::file_dialog()
                .set_file_name("main.cui")
                .add_filter("Customization (*.cui)", &["cui"])
                .save_file()
                .await?;
            let path = crate::sys::handle_path(&handle);
            std::fs::write(&path, text).ok()
        },
        |_| Message::Noop,
    )
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::cui::ToolbarItem;
    use crate::ui::window::cui_editor::Msg;

    fn editor(app: &mut OpenCADStudio, msg: Msg) {
        let _ = app.update_cui_editor(msg);
    }

    /// Customize… on a toolbar opens the window on it; a new toolbar with a
    /// tool, a flyout, a separator and a control shows at once.
    #[test]
    fn the_window_makes_a_toolbar_that_shows_at_once() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.open_customize(Some("draw".into()));
        assert_eq!(app.active_modal, Some(crate::app::ModalKind::Cui));
        assert_eq!(
            app.cui_editor.as_ref().unwrap().toolbar.as_deref(),
            Some("draw")
        );

        editor(&mut app, Msg::ToolbarDraft("My Toolbar".into()));
        editor(&mut app, Msg::AppendToolbar);
        assert!(app.toolbar_layout().is_shown("my-toolbar"));
        editor(&mut app, Msg::CommandDraft("LINE".into()));
        editor(&mut app, Msg::AppendTool);
        editor(&mut app, Msg::AppendFlyout);
        editor(&mut app, Msg::AppendSeparator);
        editor(&mut app, Msg::AppendControl);
        let toolbar = app.cui.resolved().toolbar("my-toolbar").cloned().unwrap();
        assert!(matches!(&toolbar.items[0], ToolbarItem::Tool(t) if t.command == "LINE"));
        assert!(matches!(&toolbar.items[1], ToolbarItem::Flyout(f) if f.target == "fly-zoom"));
        assert!(matches!(toolbar.items[2], ToolbarItem::Separator));
        assert!(matches!(toolbar.items[3], ToolbarItem::Control(_)));

        // A bad name is refused with a reason.
        editor(&mut app, Msg::ToolbarDraft("Bad/Name".into()));
        editor(&mut app, Msg::AppendToolbar);
        assert!(app.cui_editor.as_ref().unwrap().error.is_some());

        // A shipped toolbar: edited, then reverted.
        editor(&mut app, Msg::SelectItem("draw".into(), 0));
        editor(&mut app, Msg::Delete);
        assert!(app.cui.user().toolbar("draw").is_some());
        editor(&mut app, Msg::SelectToolbar("draw".into()));
        editor(&mut app, Msg::Revert);
        assert!(app.cui.user().toolbar("draw").is_none());

        // The toolbar of one's own goes again.
        editor(&mut app, Msg::SelectToolbar("my-toolbar".into()));
        editor(&mut app, Msg::Delete);
        assert!(app.cui.resolved().toolbar("my-toolbar").is_none());
        assert!(!app.toolbar_layout().is_shown("my-toolbar"));
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }

    /// The window draws without panicking for every node.
    #[test]
    fn every_node_draws() {
        use crate::ui::window::cui_editor::Node;
        let mut app = OpenCADStudio::new_for_test();
        let _ = app.open_customize(Some("draw".into()));
        editor(&mut app, Msg::SelectItem("draw".into(), 0));
        let _ = app.view_main();
        for node in Node::ALL {
            editor(&mut app, Msg::Node(node));
            let _ = app.view_main();
        }
    }

    /// A command from the list goes where it is dropped, or after the
    /// picked item on a click; F3 steps through the matches.
    #[test]
    fn a_command_is_dragged_in_or_clicked_in() {
        let mut app = OpenCADStudio::new_for_test();
        let _ = app.open_customize(None);
        editor(&mut app, Msg::Search("circ".into()));
        let hits = crate::ui::command_line::ranked_matches(
            "circ",
            &app.command_line.dynamic_commands,
            &app.command_aliases,
        );
        assert!(hits.len() > 1);
        editor(&mut app, Msg::FindNext(true));
        assert_eq!(app.cui_editor.as_ref().unwrap().hit, 1);
        editor(&mut app, Msg::FindNext(false));
        editor(&mut app, Msg::FindNext(false));
        assert_eq!(app.cui_editor.as_ref().unwrap().hit, hits.len() - 1);

        editor(&mut app, Msg::DragCommand("CIRCLE".into()));
        editor(&mut app, Msg::DropOn("draw".into(), Some(0)));
        editor(&mut app, Msg::DragEnd);
        let draw = app.cui.resolved().toolbar("draw").cloned().unwrap();
        assert!(matches!(&draw.items[1], ToolbarItem::Tool(t) if t.command == "CIRCLE"));
        assert!(app.cui_editor.as_ref().unwrap().dragging.is_none());

        // A click adds after the picked item: the one just dropped.
        editor(&mut app, Msg::DragCommand("ARC".into()));
        editor(&mut app, Msg::AddCommand("ARC".into()));
        let draw = app.cui.resolved().toolbar("draw").cloned().unwrap();
        assert!(matches!(&draw.items[2], ToolbarItem::Tool(t) if t.command == "ARC"));
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }
}
