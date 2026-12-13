//! The toolbars' state: which workspace is current and its toolbar layout.

use crate::app::OpenCADStudio;
use crate::ui::cui::{ButtonSize, Tristate};
use crate::ui::toolbars::{Placement, Side, ToolbarLayout};

impl OpenCADStudio {
    /// The current workspace's name in the customization file.
    pub(crate) fn workspace_name(&self) -> String {
        if !self.prefs.workspace.is_empty()
            && self
                .cui
                .resolved()
                .workspace(&self.prefs.workspace)
                .is_some()
        {
            return self.prefs.workspace.clone();
        }
        // None yet, or gone: the default one.
        let resolved = self.cui.resolved();
        if let Some(marked) = resolved.workspaces.iter().find(|w| w.default) {
            return marked.name.clone();
        }
        let legacy = if self.prefs.ribbon_closed {
            crate::ui::cui::CLASSIC_WORKSPACE
        } else {
            crate::ui::cui::RIBBON_WORKSPACE
        };
        resolved
            .workspace_by_id(legacy)
            .or_else(|| resolved.default_workspace())
            .map_or_else(
                // A file without workspaces: the layout's own name.
                || {
                    if self.prefs.ribbon_closed {
                        "Classic"
                    } else {
                        "Ribbon"
                    }
                    .to_string()
                },
                |w| w.name.clone(),
            )
    }

    /// The workspace `name` (its name or its shown title, any case) of the
    /// customization file, if there is one.
    pub(crate) fn find_workspace(&self, name: &str) -> Option<String> {
        let wanted = workspace_key(name);
        self.cui
            .resolved()
            .workspaces
            .iter()
            .find(|w| {
                workspace_key(&w.name) == wanted
                    || workspace_key(&crate::ui::cui::workspace_title(&w.name)) == wanted
            })
            .map(|w| w.name.clone())
    }

    /// Make workspace `name` current: its menu bar, menus, ribbon, tabs and
    /// panels show or hide as it says, and its toolbars come back where
    /// they were in it (the file's defaults the first time). Its On Switch
    /// commands run only on a real switch (see `switch_workspace`).
    pub(crate) fn set_workspace(&mut self, name: &str) -> iced::Task<crate::ui::message::Message> {
        let Some(workspace) = self.cui.resolved().workspace(name).cloned() else {
            return iced::Task::none();
        };
        self.prefs.workspace = workspace.name.clone();
        let task = self.apply_workspace(&workspace);
        self.toolbars_ui.menu = None;
        self.toolbars_ui.open_list = None;
        self.show_user_ribbon();
        self.save_config();
        task
    }

    /// WSSAVE: what is on screen now (the menu bar, the ribbon, the
    /// toolbars and where they are) kept as workspace `title`, a new one or
    /// the one of that name, and made current. Its name, or `None` for an
    /// empty title.
    pub(crate) fn save_workspace_as(&mut self, title: &str) -> Option<String> {
        let title = title.trim().trim_matches('"').trim();
        if title.is_empty() {
            return None;
        }
        let name = self
            .find_workspace(title)
            .unwrap_or_else(|| title.to_string());
        let layout = self.toolbar_layout().into_owned();
        let mut workspace = self
            .cui
            .resolved()
            .workspace(&self.workspace_name())
            .cloned()
            .unwrap_or_default();
        // A new workspace gets an ID of its own; one saved over keeps its.
        if !workspace.name.eq_ignore_ascii_case(&name) {
            workspace.id = crate::ui::cui::workspace::new_workspace_id(&name, |id| {
                self.cui
                    .resolved()
                    .workspaces
                    .iter()
                    .any(|w| w.uid().eq_ignore_ascii_case(id))
            });
            workspace.default = false;
        }
        workspace.name = name.clone();
        workspace.menubar = Tristate::of(self.prefs.show_menu_bar);
        workspace.ribbon = Tristate::of(!self.ribbon.closed);
        workspace.toolbars = layout.to_workspace();
        workspace.panels = self.workspace_panels_now();
        workspace.qat_position = self.ribbon.layout().qat_position;
        self.edit_cui(|user, resolved| {
            let mut workspace = workspace;
            crate::ui::cui::edit::stamp_known(&mut workspace, resolved);
            user.workspaces
                .retain(|w| !w.name.eq_ignore_ascii_case(&name));
            user.workspaces.push(workspace);
            Ok(())
        })?;
        self.prefs.toolbar_layouts.insert(name.clone(), layout);
        let _ = self.set_workspace(&name);
        Some(name)
    }

    /// Reset toolbars: the current workspace's toolbars go back to the
    /// customization file's defaults.
    pub(crate) fn reseed_toolbars(&mut self) {
        let name = self.workspace_name();
        self.prefs.toolbar_layouts.remove(&name);
    }

    /// The current workspace's toolbar layout; the customization file's
    /// defaults when it has none yet.
    pub(crate) fn toolbar_layout(&self) -> std::borrow::Cow<'_, ToolbarLayout> {
        let name = self.workspace_name();
        match self.prefs.toolbar_layouts.get(&name) {
            Some(layout) => std::borrow::Cow::Borrowed(layout),
            None => std::borrow::Cow::Owned(self.seeded_layout(&name)),
        }
    }

    fn seeded_layout(&self, name: &str) -> ToolbarLayout {
        self.cui
            .resolved()
            .workspace(name)
            .map(ToolbarLayout::seed)
            .unwrap_or_default()
    }

    /// The current workspace's toolbar layout to change (seeded first).
    pub(crate) fn toolbar_layout_mut(&mut self) -> &mut ToolbarLayout {
        let name = self.workspace_name();
        if !self.prefs.toolbar_layouts.contains_key(&name) {
            let seeded = self.seeded_layout(&name);
            self.prefs.toolbar_layouts.insert(name.clone(), seeded);
        }
        self.prefs.toolbar_layouts.entry(name).or_default()
    }

    /// The tool button size of the current workspace.
    pub(crate) fn toolbar_button_size(&self) -> ButtonSize {
        let name = self.workspace_name();
        if let Some(size) = self
            .prefs
            .toolbar_button_sizes
            .get(&name)
            .and_then(|&index| ButtonSize::from_index(i64::from(index)))
        {
            return size;
        }
        self.cui
            .resolved()
            .workspace(&name)
            .map(|workspace| workspace.button_size)
            .unwrap_or_default()
    }

    /// TOOLBUTTONSIZE: the current workspace's tool button size.
    pub(crate) fn set_toolbar_button_size(&mut self, size: ButtonSize) {
        let name = self.workspace_name();
        self.prefs.toolbar_button_sizes.insert(name, size.index());
    }

    /// Whether LOCKUI keeps toolbar `alias` where it is (Ctrl overrides).
    fn toolbar_locked(&self, alias: &str) -> bool {
        let docked = matches!(
            self.toolbar_layout().placement(alias),
            Some(Placement::Docked { .. })
        );
        crate::ui::toolbars::locked(self.prefs.lockui, docked, self.keys.ctrl_down)
    }

    /// Whether the toolbar bands show: not on a clean screen or the Start
    /// tab.
    pub(crate) fn toolbars_visible(&self) -> bool {
        !self.clean_screen_saved.clean_screen && !self.tabs[self.active_tab].is_start
    }

    /// Show toolbar `alias` where `placement` says, or at its default place
    /// (kept where it is when already shown).
    pub(crate) fn show_toolbar(&mut self, alias: &str, placement: Option<Placement>) {
        let placement = match placement {
            Some(placement) => placement,
            None => {
                if self.toolbar_layout().is_shown(alias) {
                    return;
                }
                let layout = self.toolbar_layout();
                let default =
                    self.cui.resolved().toolbar(alias).map(|toolbar| {
                        match Side::from_pos(toolbar.pos) {
                            Some(side) => self.dock_at_end(side),
                            None => layout.floating_at(toolbar.x, toolbar.y),
                        }
                    });
                default.unwrap_or_else(|| layout.floating_at(0.0, 0.0))
            }
        };
        self.toolbar_layout_mut().show(alias, placement);
    }

    pub(crate) fn hide_toolbar(&mut self, alias: &str) -> bool {
        self.toolbar_layout_mut().hide(alias)
    }

    /// Docked at the end of the innermost row of `side` (it wraps into a
    /// row of its own when there is no room).
    pub(crate) fn dock_at_end(&self, side: Side) -> Placement {
        let row = self
            .toolbar_layout()
            .shown
            .iter()
            .filter_map(|(_, placement)| match placement {
                Placement::Docked { side: s, row, .. } if *s == side => Some(*row),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        Placement::Docked {
            side,
            row,
            offset: 1.0e6,
        }
    }

    /// A dragged toolbar follows the pointer: docked where a drop would dock
    /// it (its band tinted), floating elsewhere, edge to edge with the other
    /// floating toolbars. Ctrl keeps it floating.
    fn toolbar_drag_move(
        &mut self,
        alias: String,
        grab: Option<iced::Vector>,
        from: Option<Placement>,
        base: Option<ToolbarLayout>,
        held_rows: [usize; 4],
        at: iced::Point,
    ) {
        use crate::ui::style::toolbar_metrics as tm;
        use crate::ui::toolbars::band::{bounds_id, lengths};
        use crate::ui::toolbars::layout::{drop_target, snap_floating, DropContext};
        use crate::ui::toolbars::{floating, DropTarget, Gesture};
        let size = self.toolbar_button_size();
        let base = base.unwrap_or_else(|| self.toolbar_drag_base(&alias, held_rows));
        let Some(toolbar) = self.cui.resolved().toolbar(&alias) else {
            self.toolbars_ui.gesture = Some(Gesture::Drag {
                alias,
                grab,
                from,
                base: Some(base),
                target: None,
                at: None,
                held_rows,
            });
            return;
        };
        let grab = grab.unwrap_or_else(|| {
            crate::ui::wrap_bar::recent_bounds(&bounds_id(&alias))
                .map_or(iced::Vector::new(4.0, 4.0), |bounds| at - bounds.position())
        });
        let cols = match from {
            Some(Placement::Floating { cols, .. }) => cols,
            _ => 0,
        };
        let area = self.toolbar_area();
        let target = {
            let lengths = lengths(self.cui.resolved(), size);
            let ctx = DropContext {
                area,
                thickness: tm::row_thickness(size),
                grab: tm::GRIP / 2.0,
                lengths: &lengths,
                held: held_rows,
            };
            // Ctrl keeps it floating; so does a lock on docked toolbars.
            let float_only =
                self.keys.ctrl_down || crate::ui::toolbars::locked(self.prefs.lockui, true, false);
            drop_target(&base, &alias, &ctx, at, float_only)
        };
        let target = match target {
            DropTarget::Float(_) => {
                let others: Vec<iced::Rectangle> = base
                    .z
                    .iter()
                    .filter_map(|other| crate::ui::wrap_bar::recent_bounds(&bounds_id(other)))
                    // And edge to edge with the floating pallets.
                    .chain(
                        self.dock_ui
                            .dock
                            .floating
                            .iter()
                            .filter(|f| self.dock_panel_visible(f.id))
                            .filter_map(|f| {
                                crate::ui::wrap_bar::recent_bounds(
                                    &crate::ui::dock::float_bounds_id(f.id),
                                )
                            }),
                    )
                    .collect();
                let own = floating::frame_size(toolbar, size, cols);
                DropTarget::Float(snap_floating(at - grab, own, &others))
            }
            docked => docked,
        };
        let mut layout = base.clone();
        match target {
            DropTarget::Float(corner) => layout.place(
                &alias,
                Placement::Floating {
                    x: corner.x,
                    y: corner.y,
                    cols,
                },
            ),
            docked => {
                layout.apply_drop_held(&alias, docked);
                // Along a row its neighbours make way, either way it goes.
                if let DropTarget::Row { side, .. } = docked {
                    let lengths = lengths(self.cui.resolved(), size);
                    let spans =
                        layout.band_spans(area, tm::row_thickness(size), held_rows, &lengths);
                    layout.make_way(&alias, spans[side.index()].1, &lengths);
                }
            }
        }
        *self.toolbar_layout_mut() = layout;
        self.toolbars_ui.gesture = Some(Gesture::Drag {
            alias,
            grab: Some(grab),
            from,
            base: Some(base),
            target: Some(target),
            at: Some(at),
            held_rows,
        });
    }

    /// The area the toolbar bands sit in (the window before it is laid
    /// out).
    fn toolbar_area(&self) -> iced::Rectangle {
        let (width, height) = self.win_size;
        let window = iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(width, height));
        crate::ui::wrap_bar::recent_bounds(crate::ui::toolbars::AREA_ID).unwrap_or(window)
    }

    /// The layout a drag of `alias` starts from: the others as drawn, in
    /// the rows they are shown in, so taking it out moves none of them,
    /// and each band at least its `held` rows deep (by `Side::index`). A
    /// drop is judged on it, so it lands in the row it is shown on.
    fn toolbar_drag_base(
        &self,
        alias: &str,
        held: [usize; 4],
    ) -> crate::ui::toolbars::ToolbarLayout {
        let size = self.toolbar_button_size();
        let lengths = crate::ui::toolbars::band::lengths(self.cui.resolved(), size);
        let mut layout = self.toolbar_layout().into_owned();
        layout.settle(
            self.toolbar_area(),
            crate::ui::style::toolbar_metrics::row_thickness(size),
            [0; 4],
            &lengths,
        );
        layout.lift(alias);
        layout.settle(
            self.toolbar_area(),
            crate::ui::style::toolbar_metrics::row_thickness(size),
            held,
            &lengths,
        );
        layout
    }

    /// The rows on each side of the current layout, as the bands show them.
    fn toolbar_rows_per_side(&self) -> [usize; 4] {
        let size = self.toolbar_button_size();
        let lengths = crate::ui::toolbars::band::lengths(self.cui.resolved(), size);
        crate::ui::toolbars::layout::rows_per_side(
            &self.toolbar_layout(),
            self.toolbar_area(),
            crate::ui::style::toolbar_metrics::row_thickness(size),
            &lengths,
        )
    }

    /// Customize…: the customization window, on toolbar `toolbar`.
    pub(crate) fn open_customize(
        &mut self,
        toolbar: Option<String>,
    ) -> iced::Task<crate::ui::message::Message> {
        let mut state = crate::ui::window::cui_editor::State {
            draft: Some(crate::ui::window::cui_editor::Draft {
                cui: self.cui.clone(),
                layouts: self.prefs.toolbar_layouts.clone(),
                sizes: self.prefs.toolbar_button_sizes.clone(),
            }),
            ..Default::default()
        };
        // On the toolbar asked for, else on the page shown last.
        match toolbar {
            Some(alias) => {
                state.open.insert(alias.clone());
                state.toolbar = Some(alias);
            }
            None => {
                state.node = crate::ui::window::cui_editor::Node::from_key(&self.prefs.cui_page)
                    .unwrap_or_default();
            }
        }
        // Said once: the tools of the files read that got a command of
        // their own.
        let kept: Vec<String> = self
            .cui
            .kept_apart()
            .iter()
            .map(|(group, kept)| {
                let place = format!("{} ({})", kept.title, kept.macro_);
                if group.is_empty() {
                    place
                } else {
                    format!("{group}: {place}")
                }
            })
            .collect();
        if !kept.is_empty() {
            state.note = Some(crate::tr!("cui", "kept-apart", list = kept.join(", ")));
            self.cui.clear_kept_apart();
            if let Some(draft) = state.draft.as_mut() {
                draft.cui.clear_kept_apart();
            }
        }
        self.cui_editor = Some(state);
        self.active_modal = Some(crate::app::ModalKind::Cui);
        iced::Task::none()
    }

    /// Customize…, on the tree's `node` (its tab picked).
    pub(crate) fn open_customize_at(
        &mut self,
        node: crate::ui::window::cui_editor::Node,
    ) -> iced::Task<crate::ui::message::Message> {
        let task = self.open_customize(None);
        if let Some(state) = self.cui_editor.as_mut() {
            state.node = node;
        }
        task
    }
}

/// A workspace name compared: lower case, letters and digits only, so
/// `3D Modeling Classic` finds `3d-modeling-classic`.
fn workspace_key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}
/// Floating with its corner at (`x`, `y`); a toolbar with no place of its
/// own floats near the top left of the drawing.
pub(crate) fn float_at(x: f32, y: f32) -> Placement {
    let (x, y) = if x == 0.0 && y == 0.0 {
        crate::ui::toolbars::layout::UNPLACED
    } else {
        (x, y)
    };
    Placement::Floating { x, y, cols: 0 }
}

impl OpenCADStudio {
    pub(in crate::app) fn update_toolbars(
        &mut self,
        msg: crate::ui::toolbars::Msg,
    ) -> iced::Task<crate::ui::message::Message> {
        use crate::ui::toolbars::{Gesture, Msg};
        match msg {
            Msg::Raise(alias) => self.toolbar_layout_mut().raise(&alias),
            Msg::Close(alias) => {
                self.hide_toolbar(&alias);
                self.save_config();
            }
            Msg::ResizeStart(alias, edge) => {
                self.toolbar_layout_mut().raise(&alias);
                if self.toolbar_locked(&alias) {
                    return iced::Task::none();
                }
                self.toolbars_ui.gesture = Some(Gesture::Resize { alias, edge });
            }
            Msg::DragStart(alias) => {
                if self.toolbar_locked(&alias) {
                    return iced::Task::none();
                }
                let layout = self.toolbar_layout();
                let from = layout.placement(&alias);
                let held_rows = self.toolbar_rows_per_side();
                let base = self.toolbar_drag_base(&alias, held_rows);
                self.toolbars_ui.gesture = Some(Gesture::Drag {
                    alias,
                    grab: None,
                    from,
                    base: Some(base),
                    target: None,
                    at: None,
                    held_rows,
                });
            }
            Msg::PointerMove(at) => self.toolbar_pointer_move(at),
            Msg::FlyoutPress(key, face) => {
                self.toolbars_ui
                    .flyout_press(key, face, iced::time::Instant::now());
            }
            Msg::FlyoutTick => self.toolbars_ui.flyout_tick(iced::time::Instant::now()),
            Msg::FlyoutLeave => self.toolbars_ui.flyout_leave(),
            Msg::FlyoutRelease => {
                if let Some(face) = self.toolbars_ui.flyout_release() {
                    return self.update(crate::ui::toolbars::button::run_message(
                        &face.id,
                        &face.command,
                    ));
                }
            }
            Msg::FlyoutOpen(key) => {
                self.toolbars_ui.hold = None;
                self.toolbars_ui.open_flyout = Some(key);
            }
            Msg::FlyoutPick(key, face) => {
                self.toolbars_ui.open_flyout = None;
                self.prefs.flyout_last.insert(key.flyout, face.id.clone());
                self.save_config();
                return self.update(crate::ui::toolbars::button::run_message(
                    &face.id,
                    &face.command,
                ));
            }
            Msg::ListToggle(id) => {
                self.toolbars_ui.open_list =
                    if self.toolbars_ui.open_list.as_deref() == Some(id.as_str()) {
                        None
                    } else {
                        Some(id)
                    };
            }
            Msg::ListClose => self.toolbars_ui.open_list = None,
            Msg::ListPick(command) => {
                self.toolbars_ui.open_list = None;
                return self.update(crate::ui::toolbars::button::run_message(&command, &command));
            }
            Msg::MenuOpen(toolbar, at) => {
                self.toolbars_ui.menu = Some(crate::ui::toolbars::ToolbarMenu {
                    at,
                    toolbar,
                    sub: None,
                    group: None,
                });
            }
            Msg::MenuSub(sub) => {
                if let Some(menu) = self.toolbars_ui.menu.as_mut() {
                    if menu.sub != sub {
                        menu.group = None;
                    }
                    menu.sub = sub;
                }
            }
            Msg::MenuGroup(group) => {
                if let Some(menu) = self.toolbars_ui.menu.as_mut() {
                    menu.group = group;
                }
            }
            Msg::MenuClose => self.toolbars_ui.menu = None,
            msg @ (Msg::ToggleShown(_)
            | Msg::SetButtonSize(_)
            | Msg::ToggleLock(_)
            | Msg::Reset
            | Msg::Unlock
            | Msg::Customize(_)
            | Msg::TogglePanel(_)
            | Msg::ToggleMenuBar
            | Msg::ToggleStatusBar
            | Msg::Workspace(_)
            | Msg::Run(_)) => return self.update_toolbar_menu(msg),
            Msg::FlyoutClose => {
                self.toolbars_ui.open_flyout = None;
                self.toolbars_ui.hold = None;
            }
            Msg::PointerUp => {
                if let Some(gesture) = self.toolbars_ui.gesture.take() {
                    // The rows a drag left empty close up.
                    if matches!(gesture, crate::ui::toolbars::Gesture::Drag { .. }) {
                        self.toolbar_layout_mut().tidy();
                    }
                    self.save_config();
                }
            }
            Msg::Cancel => {
                if let Some(Gesture::Drag {
                    alias,
                    from: Some(from),
                    base,
                    ..
                }) = self.toolbars_ui.gesture.take()
                {
                    if let Some(base) = base {
                        *self.toolbar_layout_mut() = base;
                    }
                    self.toolbar_layout_mut().show(&alias, from);
                }
            }
        }
        iced::Task::none()
    }

    /// The right-click menu's rows: each closes the menu and does its
    /// part.
    fn update_toolbar_menu(
        &mut self,
        msg: crate::ui::toolbars::Msg,
    ) -> iced::Task<crate::ui::message::Message> {
        use crate::ui::toolbars::Msg;
        match msg {
            Msg::ToggleShown(alias) => {
                self.toolbars_ui.menu = None;
                if !self.hide_toolbar(&alias) {
                    self.show_toolbar(&alias, None);
                }
                self.save_config();
            }
            Msg::SetButtonSize(size) => {
                self.toolbars_ui.menu = None;
                self.set_toolbar_button_size(size);
                self.save_config();
            }
            Msg::ToggleLock(bit) => {
                self.toolbars_ui.menu = None;
                self.prefs.lockui = self.prefs.lockui.abs() ^ bit;
                self.save_config();
            }
            Msg::Reset => {
                self.toolbars_ui.menu = None;
                self.ribbon.dock_all_floating();
                self.reseed_toolbars();
                self.save_config();
            }
            Msg::Unlock => {
                self.prefs.lockui = 0;
                self.save_config();
            }
            Msg::Customize(toolbar) => {
                self.toolbars_ui.menu = None;
                return self.open_customize(toolbar);
            }
            Msg::TogglePanel(id) => {
                self.toolbars_ui.menu = None;
                let open = !self.dock_panel_visible(id);
                return self.dock_set_open(id, open);
            }
            Msg::ToggleMenuBar => {
                self.toolbars_ui.menu = None;
                self.prefs.show_menu_bar = !self.prefs.show_menu_bar;
                self.persist_settings_if_changed();
            }
            Msg::ToggleStatusBar => {
                self.toolbars_ui.menu = None;
                self.prefs.status_bar_hidden = !self.prefs.status_bar_hidden;
                self.persist_settings_if_changed();
            }
            Msg::Workspace(name) => {
                self.toolbars_ui.menu = None;
                return self.switch_workspace(&name);
            }
            Msg::Run(line) => {
                self.toolbars_ui.menu = None;
                return self.run_command_line(&line);
            }
            _ => {}
        }
        iced::Task::none()
    }

    fn toolbar_pointer_move(&mut self, at: iced::Point) {
        use crate::ui::toolbars::band::bounds_id;
        use crate::ui::toolbars::{floating, Gesture};
        let size = self.toolbar_button_size();
        match &self.toolbars_ui.gesture {
            Some(Gesture::Resize { alias, edge }) => {
                let (alias, edge) = (alias.clone(), *edge);
                let Some(bounds) = crate::ui::wrap_bar::recent_bounds(&bounds_id(&alias)) else {
                    return;
                };
                let Some(toolbar) = self.cui.resolved().toolbar(&alias) else {
                    return;
                };
                let cols = floating::resized_cols(toolbar, size, edge, bounds, at);
                if let Some(Placement::Floating { x, y, .. }) =
                    self.toolbar_layout().placement(&alias)
                {
                    self.toolbar_layout_mut()
                        .show(&alias, Placement::Floating { x, y, cols });
                }
            }
            // Taken out, not cloned: the move puts it back.
            Some(Gesture::Drag { .. }) => {
                if let Some(Gesture::Drag {
                    alias,
                    grab,
                    from,
                    base,
                    held_rows,
                    ..
                }) = self.toolbars_ui.gesture.take()
                {
                    self.toolbar_drag_move(alias, grab, from, base, held_rows, at);
                }
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::cui::Tristate;
    use crate::ui::toolbars::{Msg, Placement};

    fn floating_zoom(app: &mut OpenCADStudio) -> Placement {
        let at = Placement::Floating {
            x: 300.0,
            y: 200.0,
            cols: 0,
        };
        app.show_toolbar("TB_Zoom", Some(at));
        at
    }

    #[test]
    fn the_close_strip_hides_a_floating_toolbar() {
        let mut app = OpenCADStudio::new_for_test();
        floating_zoom(&mut app);
        assert!(app.toolbar_layout().is_shown("TB_Zoom"));
        let _ = app.update_toolbars(Msg::Close("TB_Zoom".into()));
        assert!(!app.toolbar_layout().is_shown("TB_Zoom"));
        assert!(!app.toolbar_layout().z.iter().any(|a| a == "TB_Zoom"));
    }

    #[test]
    fn a_drag_moves_it_and_esc_puts_it_back() {
        let mut app = OpenCADStudio::new_for_test();
        let from = floating_zoom(&mut app);
        let _ = app.update_toolbars(Msg::DragStart("TB_Zoom".into()));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(500.0, 400.0)));
        let moved = app.toolbar_layout().placement("TB_Zoom");
        assert_ne!(moved, Some(from));
        let _ = app.update_toolbars(Msg::Cancel);
        assert_eq!(app.toolbar_layout().placement("TB_Zoom"), Some(from));
        assert!(app.toolbars_ui.gesture.is_none());

        // Let go: it stays.
        let _ = app.update_toolbars(Msg::DragStart("TB_Zoom".into()));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(500.0, 400.0)));
        let _ = app.update_toolbars(Msg::PointerUp);
        assert_eq!(app.toolbar_layout().placement("TB_Zoom"), moved);
    }

    #[test]
    fn a_press_brings_a_floating_toolbar_to_the_top() {
        let mut app = OpenCADStudio::new_for_test();
        floating_zoom(&mut app);
        app.show_toolbar(
            "inquiry",
            Some(Placement::Floating {
                x: 10.0,
                y: 10.0,
                cols: 0,
            }),
        );
        let _ = app.update_toolbars(Msg::Raise("TB_Zoom".into()));
        assert_eq!(
            app.toolbar_layout().z.last().map(String::as_str),
            Some("TB_Zoom")
        );
    }

    /// Drag sequences: floating → docked left → between two top toolbars →
    /// with Ctrl it stays floating.
    #[test]
    fn a_dragged_toolbar_docks_where_it_is_let_go() {
        use crate::ui::toolbars::Side;
        let mut app = OpenCADStudio::new_for_test();
        app.win_size = (1200.0, 800.0);
        app.prefs.ribbon_closed = true; // the Classic workspace
        floating_zoom(&mut app);
        let drag = |app: &mut OpenCADStudio, to: iced::Point| {
            let _ = app.update_toolbars(Msg::DragStart("TB_Zoom".into()));
            let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
            let _ = app.update_toolbars(Msg::PointerMove(to));
            let tinted = app.toolbars_ui.gesture.as_ref().and_then(|g| g.dock_side());
            let _ = app.update_toolbars(Msg::PointerUp);
            tinted
        };
        // Near the left edge, past Draw's row: a new row there.
        let tinted = drag(&mut app, iced::Point::new(40.0, 400.0));
        assert_eq!(tinted, Some(Side::Left));
        assert!(matches!(
            app.toolbar_layout().placement("TB_Zoom"),
            Some(Placement::Docked {
                side: Side::Left,
                ..
            })
        ));
        // Into the top row 0, right after Standard.
        let standard = app.toolbar_layout().placement("TB_Standard");
        let _ = drag(&mut app, iced::Point::new(700.0, 5.0));
        match app.toolbar_layout().placement("TB_Zoom") {
            Some(Placement::Docked {
                side: Side::Top,
                row: 0,
                ..
            }) => {}
            other => panic!("{other:?}"),
        }
        assert_eq!(app.toolbar_layout().placement("TB_Standard"), standard);
        // With Ctrl it floats wherever it is let go.
        app.keys.ctrl_down = true;
        let tinted = drag(&mut app, iced::Point::new(10.0, 5.0));
        assert_eq!(tinted, None);
        assert!(matches!(
            app.toolbar_layout().placement("TB_Zoom"),
            Some(Placement::Floating { .. })
        ));
    }

    /// Picking from a flyout makes that tool its face, also after a restart.
    #[test]
    fn a_picked_flyout_tool_becomes_the_face_and_is_kept() {
        use crate::ui::toolbars::{FlyoutFace, FlyoutKey};
        let mut app = OpenCADStudio::new_for_test();
        let key = FlyoutKey {
            toolbar: "TB_Draw".into(),
            flyout: "TB_Draw.TB_FlyArc".into(),
        };
        let _ = app.update_toolbars(Msg::FlyoutOpen(key.clone()));
        assert_eq!(app.toolbars_ui.open_flyout, Some(key.clone()));
        let _ = app.update_toolbars(Msg::FlyoutPick(
            key,
            FlyoutFace {
                id: "TB_FlyArc.arc_sce".into(),
                command: "ARC_SCE".into(),
            },
        ));
        assert!(app.toolbars_ui.open_flyout.is_none());
        assert_eq!(
            app.prefs
                .flyout_last
                .get("TB_Draw.TB_FlyArc")
                .map(String::as_str),
            Some("TB_FlyArc.arc_sce")
        );
        let json = serde_json::to_string(&app.prefs).unwrap();
        let back: crate::app::settings::UserSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.flyout_last, app.prefs.flyout_last);
    }

    /// A list on a toolbar opens the ribbon's list under itself.
    #[test]
    fn a_toolbar_list_opens_its_dropdown() {
        use crate::ui::message::Message;
        use crate::ui::messages::PanelsMsg;
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let id = crate::ui::ribbon::toolbar_list_id("QAT_COLOR", "TB_Properties");
        let _ = app.update(Message::Panels(PanelsMsg::ToggleRibbonDropdown(id.clone())));
        assert_eq!(app.ribbon.open_dropdown.as_deref(), Some(id.as_str()));
        let _ = app.update(Message::Panels(PanelsMsg::ToggleRibbonDropdown(id)));
        assert!(app.ribbon.open_dropdown.is_none());
    }

    /// The toolbar's own lists: the workspace list picks with WSCURRENT, a
    /// pick closes the list, and the history lists open the QAT's.
    #[test]
    fn the_toolbar_lists_offer_their_commands() {
        use crate::ui::cui::ControlKind;
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let list = |kind, alias: &str, open| {
            let id = crate::ui::toolbars::controls::control_id(kind, alias);
            app.toolbar_list_control(kind, id, open)
        };
        // A closed list builds no items.
        assert!(list(ControlKind::Workspace, "workspaces", false)
            .items
            .is_empty());
        let list = list(ControlKind::Workspace, "workspaces", true);
        assert!(list
            .items
            .iter()
            .any(|(_, command)| command == "WSCURRENT Classic"));
        let _ = app.update_toolbars(Msg::ListToggle(list.id.clone()));
        assert_eq!(app.toolbars_ui.open_list.as_deref(), Some(list.id.as_str()));
        let _ = app.update_toolbars(Msg::ListPick("REGEN".into()));
        assert!(app.toolbars_ui.open_list.is_none());

        let control = |kind, alias: &str| {
            let id = crate::ui::toolbars::controls::control_id(kind, alias);
            app.toolbar_list_control(kind, id, true)
        };
        let ucs = control(ControlKind::Ucs, "TB_Ucs");
        assert_eq!(ucs.items[0].1, "UCS WORLD");
        // Out of a layout the viewport scale is greyed.
        assert!(!control(ControlKind::ViewportScale, "TB_Layouts").enabled);
        assert!(!control(ControlKind::PlotStyle, "TB_Properties").enabled);
        assert_eq!(
            crate::ui::ribbon::history_base("UNDO_HISTORY#standard"),
            crate::ui::ribbon::UNDO_HISTORY_ID
        );
    }

    /// LOCKUI keeps a docked toolbar where it is, Ctrl overrides it, and a
    /// locked dock lets a floating toolbar move but not dock.
    #[test]
    fn lockui_blocks_dragging_unless_ctrl_is_held() {
        use crate::ui::toolbars::Side;
        let mut app = OpenCADStudio::new_for_test();
        app.win_size = (1200.0, 800.0);
        app.prefs.ribbon_closed = true;
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.dispatch_command("LOCKUI 1");
        assert_eq!(app.prefs.lockui, 1);
        let _ = app.update_toolbars(Msg::DragStart("TB_Draw".into()));
        assert!(app.toolbars_ui.gesture.is_none());
        app.keys.ctrl_down = true;
        let _ = app.update_toolbars(Msg::DragStart("TB_Draw".into()));
        assert!(app.toolbars_ui.gesture.is_some());
        let _ = app.update_toolbars(Msg::Cancel);
        app.keys.ctrl_down = false;
        // A floating toolbar moves, but does not dock while docking is locked.
        floating_zoom(&mut app);
        let _ = app.update_toolbars(Msg::DragStart("TB_Zoom".into()));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(10.0, 400.0)));
        let _ = app.update_toolbars(Msg::PointerUp);
        assert!(!matches!(
            app.toolbar_layout().placement("TB_Zoom"),
            Some(Placement::Docked {
                side: Side::Left,
                ..
            })
        ));
        // The menu's lock entry and the status bar's lock.
        let _ = app.update_toolbars(Msg::ToggleLock(4));
        assert_eq!(app.prefs.lockui, 5);
        let _ = app.update_toolbars(Msg::Unlock);
        assert_eq!(app.prefs.lockui, 0);
    }

    /// TOOLBUTTONSIZE sets the current workspace's button size only.
    #[test]
    fn toolbuttonsize_is_kept_per_workspace() {
        use crate::ui::cui::ButtonSize;
        let mut app = OpenCADStudio::new_for_test();
        app.prefs.ribbon_closed = true;
        app.automation_op(r#"{"op":"new"}"#);
        assert_eq!(app.toolbar_button_size(), ButtonSize::Small);
        let _ = app.dispatch_command("TOOLBUTTONSIZE 2");
        assert_eq!(app.toolbar_button_size(), ButtonSize::ExtraLarge);
        app.prefs.ribbon_closed = false;
        assert_eq!(app.toolbar_button_size(), ButtonSize::Small);
        let _ = app.update_toolbars(Msg::SetButtonSize(ButtonSize::Large));
        assert_eq!(app.toolbar_button_size(), ButtonSize::Large);
        app.prefs.ribbon_closed = true;
        assert_eq!(app.toolbar_button_size(), ButtonSize::ExtraLarge);
    }

    /// The menu's list shows and hides a toolbar.
    #[test]
    fn the_menu_list_toggles_a_toolbar() {
        let mut app = OpenCADStudio::new_for_test();
        app.prefs.ribbon_closed = true;
        let _ = app.update_toolbars(Msg::MenuOpen(Some("TB_Draw".into()), iced::Point::ORIGIN));
        assert!(app.toolbars_ui.menu.is_some());
        let _ = app.update_toolbars(Msg::ToggleShown("TB_Dimension".into()));
        assert!(app.toolbars_ui.menu.is_none());
        assert!(app.toolbar_layout().is_shown("TB_Dimension"));
        let _ = app.update_toolbars(Msg::ToggleShown("TB_Dimension".into()));
        assert!(!app.toolbar_layout().is_shown("TB_Dimension"));
    }

    /// WSCURRENT switches workspaces, each keeping its own toolbars, seeded
    /// from the customization file the first time.
    #[test]
    fn each_workspace_keeps_its_own_toolbars() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.dispatch_command("WSCURRENT 3D Modeling Classic");
        assert_eq!(app.workspace_name(), "3D Modeling Classic");
        assert!(app.prefs.ribbon_closed && app.prefs.show_menu_bar);
        assert!(app.toolbar_layout().is_shown("TB_SmoothMesh"));
        app.hide_toolbar("TB_SmoothMesh");

        let _ = app.dispatch_command("WSCURRENT civil-classic");
        assert!(app.toolbar_layout().is_shown("TB_CreatePoints"));
        assert!(!app.toolbar_layout().is_shown("TB_SmoothMesh"));

        let _ = app.dispatch_command("WSCURRENT 3d-modeling-classic");
        assert!(
            !app.toolbar_layout().is_shown("TB_SmoothMesh"),
            "the hide is kept"
        );

        let _ = app.dispatch_command("WSCURRENT R");
        assert_eq!(app.workspace_name(), "Ribbon");
        assert!(!app.prefs.ribbon_closed);

        let _ = app.dispatch_command("WSCURRENT nowhere");
        assert!(app.command_line.history_plain_text().contains("nowhere"));

        // Reset toolbars (the right-click menu) reseeds the current workspace.
        let _ = app.dispatch_command("WSCURRENT 3d-modeling-classic");
        let _ = app.update_toolbars(Msg::Reset);
        assert!(app.toolbar_layout().is_shown("TB_SmoothMesh"));
    }

    /// WSSAVE keeps what is on screen as a workspace of the user's and
    /// makes it current; every workspace list offers it then.
    #[test]
    fn wssave_keeps_the_screen_as_a_workspace() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let _ = app.dispatch_command("WSCURRENT 3D Modeling Classic");
        app.hide_toolbar("TB_SmoothMesh");
        let _ = app.dispatch_command("WSSAVE My Space");
        assert_eq!(app.workspace_name(), "My Space");
        let saved = app
            .cui
            .user()
            .workspace("My Space")
            .cloned()
            .expect("saved");
        assert_eq!(saved.menubar, Tristate::On);
        assert_eq!(saved.ribbon, Tristate::Off);
        assert!(saved.toolbars.iter().any(|t| t.alias == "TB_Modeling"));
        assert!(!saved.toolbars.iter().any(|t| t.alias == "TB_SmoothMesh"));
        assert!(app.ribbon.workspaces.iter().any(|ws| ws.name == "My Space"));
        assert_eq!(app.ribbon.current_workspace, "My Space");

        // Another workspace and back: its toolbars are as saved.
        let _ = app.dispatch_command("WSCURRENT R");
        let _ = app.dispatch_command("WSCURRENT my space");
        assert!(!app.toolbar_layout().is_shown("TB_SmoothMesh"));
        assert!(app.toolbar_layout().is_shown("TB_Modeling"));
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }

    /// The right-click menu shows and hides the bars and switches workspace.
    #[test]
    fn the_toolbar_menu_toggles_the_bars_and_picks_a_workspace() {
        let mut app = OpenCADStudio::new_for_test();
        app.prefs.show_menu_bar = true;
        app.prefs.status_bar_hidden = false;
        let _ = app.update_toolbars(Msg::ToggleMenuBar);
        let _ = app.update_toolbars(Msg::ToggleStatusBar);
        assert!(!app.prefs.show_menu_bar);
        assert!(app.prefs.status_bar_hidden);
        let state = app.toolbar_menu_state();
        assert!(!state.menu_bar && !state.status_bar);
        assert!(state
            .panels
            .iter()
            .any(|(_, id, _)| *id == crate::ui::dock::PanelId::Properties));
        let _ = app.update_toolbars(Msg::Workspace("Classic".into()));
        assert_eq!(app.workspace_name(), "Classic");
        assert_eq!(app.toolbar_menu_state().workspace, "Classic");
    }

    /// A docked toolbar dragged along its own band stays in it: down the
    /// left band, and along the top band. The drop area is measured with
    /// the bands in it, as drawn.
    #[test]
    fn a_docked_toolbar_moves_along_its_band() {
        use crate::ui::toolbars::band::bounds_id;
        use crate::ui::toolbars::Side;
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        app.win_size = (1400.0, 900.0);
        let _ = app.set_workspace("Classic");
        let draw = |app: &OpenCADStudio| {
            let mut ui = iced_test::Simulator::with_size(
                iced::Settings::default(),
                iced::Size::new(1400.0, 900.0),
                app.view_main(),
            );
            let _ = ui.snapshot(&iced::Theme::Dark);
        };
        // Twice: the bands are as long as the area the first pass measured.
        draw(&app);
        draw(&app);
        let area = crate::ui::wrap_bar::recent_bounds(crate::ui::toolbars::AREA_ID).unwrap();
        let left = crate::ui::wrap_bar::recent_bounds(&bounds_id("TB_Draw")).unwrap();
        assert!(
            area.x <= left.x && area.y <= left.y,
            "{area:?} holds {left:?}"
        );

        // Down the left band.
        let grip = iced::Point::new(left.x + 4.0, left.y + 4.0);
        let _ = app.update_toolbars(Msg::DragStart("TB_Draw".into()));
        let _ = app.update_toolbars(Msg::PointerMove(grip));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(grip.x, grip.y + 120.0)));
        let _ = app.update_toolbars(Msg::PointerUp);
        match app.toolbar_layout().placement("TB_Draw") {
            Some(Placement::Docked { side, offset, .. }) => {
                assert_eq!(side, Side::Left);
                assert!(offset > 60.0, "moved down: {offset}");
            }
            other => panic!("still docked left, not {other:?}"),
        }

        // Along the top band, on the row it is drawn in.
        draw(&app);
        draw(&app);
        let styles = crate::ui::wrap_bar::recent_bounds(&bounds_id("TB_Styles")).unwrap();
        let grip = iced::Point::new(styles.x + 4.0, styles.y + styles.height / 2.0);
        let _ = app.update_toolbars(Msg::DragStart("TB_Styles".into()));
        let _ = app.update_toolbars(Msg::PointerMove(grip));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(grip.x + 60.0, grip.y)));
        let _ = app.update_toolbars(Msg::PointerUp);
        assert!(matches!(
            app.toolbar_layout().placement("TB_Styles"),
            Some(Placement::Docked {
                side: Side::Top,
                ..
            })
        ));
        draw(&app);
        draw(&app);
        let moved = crate::ui::wrap_bar::recent_bounds(&bounds_id("TB_Styles")).unwrap();
        assert_eq!(moved.y, styles.y, "on its row");
        assert!(
            moved.x > styles.x + 40.0,
            "moved right: {styles:?} -> {moved:?}"
        );
    }

    /// A docked toolbar dragged along its band keeps its grip under the
    /// pointer: down the left band and along the top band.
    #[test]
    fn a_docked_toolbar_follows_the_pointer() {
        use crate::ui::toolbars::band::bounds_id;
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        app.win_size = (1400.0, 900.0);
        let _ = app.set_workspace("Classic");
        let draw = |app: &OpenCADStudio| {
            for _ in 0..2 {
                let mut ui = iced_test::Simulator::with_size(
                    iced::Settings::default(),
                    iced::Size::new(1400.0, 900.0),
                    app.view_main(),
                );
                let _ = ui.snapshot(&iced::Theme::Dark);
            }
        };
        let bounds = |alias: &str| crate::ui::wrap_bar::recent_bounds(&bounds_id(alias)).unwrap();
        draw(&app);
        for (alias, step) in [
            ("TB_Draw", iced::Vector::new(0.0, 150.0)),
            ("TB_Styles", iced::Vector::new(70.0, 0.0)),
        ] {
            let was = bounds(alias);
            let grip = iced::Point::new(was.x + 4.0, was.y + 4.0);
            let _ = app.update_toolbars(Msg::DragStart(alias.into()));
            let _ = app.update_toolbars(Msg::PointerMove(grip));
            let _ = app.update_toolbars(Msg::PointerMove(grip + step));
            draw(&app);
            let now = bounds(alias);
            let _ = app.update_toolbars(Msg::PointerUp);
            draw(&app);
            let kept = bounds(alias);
            for at in [now, kept] {
                let moved = iced::Vector::new(at.x - was.x, at.y - was.y);
                assert!(
                    (moved.x - step.x).abs() <= 2.0 && (moved.y - step.y).abs() <= 2.0,
                    "{alias}: moved {moved:?}, the pointer {step:?} ({was:?} -> {at:?})"
                );
            }
        }
    }

    /// A floating toolbar is drawn the size `frame_size` reckons with, so
    /// it is kept on screen and snapped by its real edges.
    #[test]
    fn a_floating_toolbar_is_drawn_its_reckoned_size() {
        use crate::ui::toolbars::{band::bounds_id, floating::frame_size, Placement};
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        app.win_size = (1400.0, 900.0);
        let _ = app.set_workspace("Classic");
        let aliases = ["TB_Zoom", "TB_Inquiry", "TB_Draw"];
        for (i, alias) in aliases.iter().enumerate() {
            let y = 200.0 + 120.0 * i as f32;
            app.show_toolbar(
                alias,
                Some(Placement::Floating {
                    x: 600.0,
                    y,
                    cols: 0,
                }),
            );
        }
        for _ in 0..2 {
            let mut ui = iced_test::Simulator::with_size(
                iced::Settings::default(),
                iced::Size::new(1400.0, 900.0),
                app.view_main(),
            );
            let _ = ui.snapshot(&iced::Theme::Dark);
        }
        let cui = app.cui.resolved();
        for alias in aliases {
            let toolbar = cui.toolbar(alias).unwrap();
            let want = frame_size(toolbar, app.toolbar_button_size(), 0);
            let drawn = crate::ui::wrap_bar::recent_bounds(&bounds_id(alias)).unwrap();
            assert!(
                (drawn.width - want.width).abs() < 0.5 && (drawn.height - want.height).abs() < 0.5,
                "{alias}: drawn {:?}, reckoned {want:?}",
                drawn.size()
            );
        }
    }

    /// A layout saved with an empty row (mid-drag) loads closed up.
    #[test]
    fn a_saved_layout_loads_without_empty_rows() {
        use crate::ui::toolbars::{Placement, Side};
        let mut app = OpenCADStudio::new_for_test();
        let mut settings = (*app.prefs).clone();
        let mut layout = crate::ui::toolbars::ToolbarLayout::default();
        layout.shown.push((
            "TB_Draw".into(),
            Placement::Docked {
                side: Side::Left,
                row: 2,
                offset: 0.0,
            },
        ));
        settings.toolbar_layouts.insert("Classic".into(), layout);
        app.apply_settings(&settings);
        assert_eq!(
            app.prefs.toolbar_layouts["Classic"].placement("TB_Draw"),
            Some(Placement::Docked {
                side: Side::Left,
                row: 0,
                offset: 0.0
            })
        );
    }

    /// Older settings with the ribbon closed open in Classic.
    #[test]
    fn a_closed_ribbon_in_old_settings_opens_classic() {
        let mut app = OpenCADStudio::new_for_test();
        app.prefs.workspace.clear();
        app.prefs.ribbon_closed = true;
        assert_eq!(app.workspace_name(), "Classic");
        assert!(app.toolbar_layout().is_shown("TB_Draw"));
    }

    /// Esc closes an open flyout, from the command line or as a shortcut.
    #[test]
    fn esc_closes_an_open_flyout() {
        use crate::app::Message;
        use crate::ui::toolbars::FlyoutKey;
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let key = FlyoutKey {
            toolbar: "TB_Draw".into(),
            flyout: "TB_Draw.TB_FlyArc".into(),
        };
        let escapes = [
            Message::CommandLine(crate::ui::command_line::CommandLineMsg::Escape),
            Message::Shortcut(crate::ui::window::shortcuts::ShortcutMsg::Pressed(
                "ESCAPE".into(),
            )),
        ];
        for escape in escapes {
            let _ = app.update_toolbars(Msg::FlyoutOpen(key.clone()));
            assert!(app.toolbars_ui.open_flyout.is_some());
            let _ = app.update(escape);
            assert!(app.toolbars_ui.open_flyout.is_none());
        }
    }
}
