//! What a workspace does when it becomes current: the menu bar and its
//! menus, the ribbon and its tabs, the Quick Access Toolbar's place, the
//! panels, and on a real switch the commands it runs (On Switch).

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::{PanelState, Tristate, Workspace, WsPanel};
use crate::ui::dock::{FloatPanel, PanelId};
use crate::ui::message::Message;
use crate::ui::prefs::DockSide;

/// The stack a docked panel of a side is in, as the customization file
/// names it.
fn stack_of(side: DockSide) -> &'static str {
    match side {
        DockSide::Left => "LDOCK",
        DockSide::Right => "RDOCK",
    }
}

/// The toolbars `shown` lists, then those of `before` it keeps hidden.
fn with_hidden(
    mut shown: Vec<crate::ui::cui::WorkspaceToolbar>,
    before: &[crate::ui::cui::WorkspaceToolbar],
) -> Vec<crate::ui::cui::WorkspaceToolbar> {
    for toolbar in before.iter().filter(|t| !t.display) {
        if !shown.iter().any(|t| t.alias.eq_ignore_ascii_case(&toolbar.alias)) {
            shown.push(toolbar.clone());
        }
    }
    shown
}

/// Where a panel floats when its workspace gives no frame.
const FLOAT_AT: (f32, f32) = (300.0, 160.0);
const FLOAT_H: f32 = 420.0;

impl OpenCADStudio {
    /// Switch to workspace `name`, as WSCURRENT and the switch lists do:
    /// it becomes current, and its On Switch commands run, in order.
    pub(crate) fn switch_workspace(&mut self, name: &str) -> Task<Message> {
        let Some(workspace) = self.cui.resolved().workspace(name).cloned() else {
            return Task::none();
        };
        // Switching to the one in use applies it again, as saved.
        if self.prefs.ws_autosave && !workspace.name.eq_ignore_ascii_case(&self.workspace_name()) {
            self.keep_workspace_state();
        }
        self.forget_session_toolbars(&workspace.name);
        let shown = self.set_workspace(&workspace.name);
        // A switch starts on the first tab of the new ribbon.
        self.ribbon.show_first_tab();
        Task::batch([shown, self.run_on_switch(&workspace)])
    }

    /// What workspace `workspace` sets, other than its toolbars (kept per
    /// workspace, see `toolbar_layout`). "Don't change" leaves a setting
    /// as it is.
    pub(crate) fn apply_workspace(&mut self, workspace: &Workspace) -> Task<Message> {
        // First: a save on the way must not take the last workspace's
        // hidden tabs and panels for this one's.
        self.show_workspace_ribbon_hidden(Some(workspace));
        if let Some(on) = workspace.ribbon.value() {
            self.prefs.ribbon_closed = !on;
            self.ribbon.closed = !on;
        }
        if let Some(on) = workspace.menubar.value() {
            self.prefs.show_menu_bar = on;
        }
        self.ribbon.menu_set = self
            .ribbon
            .menu_set
            .next_for(self.cui.resolved(), &workspace.name);
        let mut layout = self.ribbon.layout().clone();
        layout.qat_position = workspace.qat_position;
        // Its ribbon tabs follow in `show_user_ribbon`.
        if layout != *self.ribbon.layout() {
            self.ribbon.set_layout(layout);
        }
        self.apply_workspace_panels(&workspace.panels)
    }

    /// Open, close and place the panels as `panels` say.
    fn apply_workspace_panels(&mut self, panels: &[WsPanel]) -> Task<Message> {
        let mut tasks = Vec::new();
        for panel in panels {
            let Some(id) = PanelId::from_cui_id(&panel.id) else {
                continue;
            };
            let open = self.dock_panel_visible(id);
            match panel.display {
                Tristate::Off => {
                    if open {
                        tasks.push(self.dock_set_open(id, false));
                    }
                }
                Tristate::On => {
                    if !open {
                        tasks.push(self.dock_set_open(id, true));
                    }
                    self.place_panel(id, panel);
                }
                Tristate::Keep => {
                    if open {
                        self.place_panel(id, panel);
                    }
                }
            }
        }
        Task::batch(tasks)
    }

    /// Dock or float panel `id` where `panel` says; a state OCS has no
    /// place for (top, bottom) leaves it.
    fn place_panel(&mut self, id: PanelId, panel: &WsPanel) {
        let dock = &mut self.dock_ui.dock;
        let side = match panel.state {
            Some(PanelState::Floating) => {
                let (x, y) = FLOAT_AT;
                dock.float(FloatPanel::new(
                    id,
                    panel.float_x.unwrap_or(x),
                    panel.float_y.unwrap_or(y),
                    panel.float_width.unwrap_or_else(|| id.default_width()),
                    panel.float_height.unwrap_or(FLOAT_H),
                ));
                return;
            }
            Some(PanelState::Left) => DockSide::Left,
            Some(PanelState::Right) => DockSide::Right,
            _ => return,
        };
        // Each side's first group is its stack.
        let order = panel.order.map_or(usize::MAX, |o| o as usize);
        if dock.groups(side).is_empty() {
            dock.dock(id, side, 0);
        } else {
            let index = order.min(dock.groups(side)[0].panels.len());
            dock.join_group(id, side, 0, index);
        }
        if let Some(width) = panel.dock_width {
            if let Some((side, group)) = dock.location(id) {
                dock.set_group_width(side, group, width);
            }
        }
    }

    /// WSAUTOSAVE: the workspace in use keeps how its panels, menu bar,
    /// ribbon, toolbars and their button size are now, on a switch and
    /// when OCS closes. Settings it leaves alone ("Don't change") stay
    /// so. A user file that cannot be written keeps it for this session,
    /// and says so once.
    pub(crate) fn keep_workspace_state(&mut self) {
        let name = self.workspace_name();
        let Some(before) = self.cui.resolved().workspace(&name).cloned() else {
            return;
        };
        let now = self.workspace_panels_now();
        let mut after = before.clone();
        // Only the panels it names: the others stay out of it.
        for panel in &mut after.panels {
            if let Some(state) = now.iter().find(|p| p.id.eq_ignore_ascii_case(&panel.id)) {
                let title = std::mem::take(&mut panel.title);
                let attrs = std::mem::take(&mut panel.attrs);
                *panel = WsPanel {
                    title,
                    attrs,
                    ..state.clone()
                };
            }
        }
        if after.menubar != Tristate::Keep {
            after.menubar = Tristate::of(self.prefs.show_menu_bar);
        }
        if after.ribbon != Tristate::Keep {
            after.ribbon = Tristate::of(!self.ribbon.closed);
        }
        after.qat_position = self.ribbon.layout().qat_position;
        // Toolbars moved this session; the ones it keeps hidden stay.
        if let Some(layout) = self.prefs.toolbar_layouts.get(&name) {
            after.toolbars = with_hidden(layout.to_workspace(), &before.toolbars);
        }
        after.button_size = self.toolbar_button_size();
        if after == before {
            return;
        }
        let mut user = self.cui.user().clone();
        if crate::ui::cui::edit::edit_workspace(&mut user, self.cui.resolved(), &name, |w| {
            *w = after
        })
        .is_err()
        {
            return;
        }
        self.cui.set_user(user);
        self.cui_changed();
        if crate::ui::cui::store::save_user(self.cui.user()).is_err()
            && !self.lifecycle.layout_not_saved_told
        {
            self.lifecycle.layout_not_saved_told = true;
            self.command_line
                .push_error(&crate::tr!("cui", "layout-not-saved"));
        }
    }

    /// The panels as they are now, as a workspace keeps them (WSSAVE).
    pub(crate) fn workspace_panels_now(&self) -> Vec<WsPanel> {
        let dock = &self.dock_ui.dock;
        PanelId::ALL
            .into_iter()
            .filter_map(|id| {
                let cui_id = id.cui_id()?;
                let mut panel = WsPanel {
                    id: cui_id.to_string(),
                    title: crate::t!(id.title()).into_owned(),
                    display: Tristate::of(self.dock_panel_visible(id)),
                    ..WsPanel::default()
                };
                if let Some(rect) = dock.float_rect(id) {
                    panel.state = Some(PanelState::Floating);
                    panel.float_x = Some(rect.x);
                    panel.float_y = Some(rect.y);
                    panel.float_width = Some(rect.w);
                    panel.float_height = Some(rect.h);
                } else if let Some((side, group)) = dock.location(id) {
                    panel.state = Some(match side {
                        DockSide::Left => PanelState::Left,
                        DockSide::Right => PanelState::Right,
                    });
                    panel.stack = stack_of(side).to_string();
                    panel.order = dock.groups(side)[group]
                        .panels
                        .iter()
                        .position(|p| *p == id)
                        .and_then(|i| u32::try_from(i).ok());
                    panel.dock_width = Some(dock.group_width(side, group));
                }
                Some(panel)
            })
            .collect()
    }

    /// Run `workspace`'s On Switch commands, in order, each once.
    fn run_on_switch(&mut self, workspace: &Workspace) -> Task<Message> {
        let macros: Vec<String> = workspace
            .on_switch
            .iter()
            .filter_map(|id| self.cui.resolved().command(id))
            .map(|c| c.macro_.clone())
            .filter(|m| !m.trim().is_empty())
            .collect();
        Task::batch(
            macros
                .into_iter()
                .map(|m| self.update(Message::MenuCommand(m)))
                .collect::<Vec<_>>(),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::cui::{Tristate, WsPanel, WsRef};
    use crate::ui::dock::PanelId;

    fn app() -> OpenCADStudio {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        app
    }

    /// Put `change` into workspace "Ribbon" (the user's copy).
    fn change(app: &mut OpenCADStudio, change: impl FnOnce(&mut crate::ui::cui::Workspace)) {
        app.edit_cui(|user, resolved| {
            crate::ui::cui::edit::edit_workspace(user, resolved, "Ribbon", change)
        });
    }

    #[test]
    fn a_workspace_listing_one_shipped_tab_hides_the_others() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = app();
        let tabs: Vec<String> = app
            .ribbon
            .shipped_tabs()
            .iter()
            .map(|(id, _)| id.to_string())
            .collect();
        let titles = |app: &OpenCADStudio| app.ribbon.tab_titles().len();
        let all = titles(&app);
        let keep = tabs[0].clone();
        change(&mut app, |w| w.ribbon_tabs = Some(vec![WsRef::new(keep)]));
        let _ = app.switch_workspace("Ribbon");
        assert!(titles(&app) < all);
        // The tabs the user hid are not touched.
        assert!(app.ribbon.layout().hidden_tabs.is_empty());
        // A list of none shows them all again.
        change(&mut app, |w| w.ribbon_tabs = None);
        let _ = app.switch_workspace("Ribbon");
        assert_eq!(titles(&app), all);
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }

    /// At start the workspace in use shows only the tabs it lists, as it
    /// does after a switch.
    #[test]
    fn the_workspace_in_use_at_start_shows_only_its_tabs() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = app();
        let _ = app.set_workspace("Ribbon");
        let titles = |app: &OpenCADStudio| app.ribbon.tab_titles().len();
        let all = titles(&app);
        let keep = app.ribbon.shipped_tabs()[0].0.to_string();
        change(&mut app, |w| w.ribbon_tabs = Some(vec![WsRef::new(keep)]));
        // A fresh start: the ribbon shows every tab until the file is read.
        app.ribbon.set_workspace_tabs(None);
        assert_eq!(titles(&app), all);
        app.load_customization();
        assert!(titles(&app) < all);
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }

    #[test]
    fn the_menu_bar_shows_the_workspace_menus_in_order() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = app();
        change(&mut app, |w| {
            w.menus = Some(vec![WsRef::new("mnEdit"), WsRef::new("mnFile")]);
        });
        let _ = app.switch_workspace("Ribbon");
        let aliases: Vec<String> = app
            .ribbon
            .menu_set
            .menus()
            .iter()
            .map(|m| m.alias.clone())
            .collect();
        assert_eq!(aliases, ["mnEdit", "mnFile"]);
    }

    #[test]
    fn on_switch_runs_its_commands_and_none_when_empty() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = app();
        let running = |app: &OpenCADStudio| app.tabs[app.active_tab].active_cmd.is_some();
        let _ = app.switch_workspace("Ribbon");
        assert!(!running(&app));
        app.edit_cui(|user, _| {
            user.commands.push(crate::ui::cui::command::CommandDef {
                id: "test-line".into(),
                name: "Line".into(),
                macro_: "^C^C_LINE".into(),
                ..Default::default()
            });
            Ok(())
        });
        change(&mut app, |w| w.on_switch = vec!["test-line".into()]);
        // Making it current without switching (Apply, WSSAVE) runs nothing.
        let _ = app.set_workspace("Ribbon");
        assert!(!running(&app));
        let _ = app.switch_workspace("Ribbon");
        assert!(running(&app));
    }

    #[test]
    fn wsautosave_keeps_the_panels_of_the_workspace_left() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = app();
        let layers = |display| WsPanel {
            id: "LAYERS".into(),
            display,
            ..WsPanel::default()
        };
        change(&mut app, |w| w.panels = vec![layers(Tristate::Off)]);
        let _ = app.switch_workspace("Ribbon");
        let _ = app.dock_set_open(PanelId::Layers, true);
        // Off: the workspace stays as saved.
        app.prefs.ws_autosave = false;
        let _ = app.switch_workspace("Classic");
        let kept =
            |app: &OpenCADStudio| app.cui.resolved().workspace("Ribbon").unwrap().panels[0].display;
        assert_eq!(kept(&app), Tristate::Off);
        // On: it keeps the panel open.
        let _ = app.switch_workspace("Ribbon");
        let _ = app.dock_set_open(PanelId::Layers, true);
        app.prefs.ws_autosave = true;
        let _ = app.switch_workspace("Classic");
        assert_eq!(kept(&app), Tristate::On);
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }
}
