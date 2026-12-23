//! The customization in effect: the shipped file, the partial files loaded
//! with CUILOAD, and the user's edits, resolved into one [`CuiFile`].
//!
//! Order: main, then the partials in load order, then the user's file. A
//! partial's aliases get its group name in front (`ET:Blocks`), its flyout
//! targets and workspace entries too, so two groups never clash. The user's
//! file replaces a toolbar, menu or workspace with the same alias or name
//! whole, and adds the ones that are new. Commands merge the same way, by
//! id; then every button and menu item is filled from its command.
//!
//! A tool a partial or the user's file still holds written out whole is
//! taken into the command list (see [`super::command::adopt`]) as the file
//! is added: what it kept apart is in [`Cui::kept_apart`].

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use super::command::{self, CommandDef, Kept};
use super::{CuiFile, Menu, MenuItem, ToolbarItem, ToolboxIndex};
use crate::ui::popup::context_menu::MenuCustomization;

/// The customization files in effect, and what they resolve to.
#[derive(Clone, Debug, Default)]
pub struct Cui {
    main: CuiFile,
    /// In load order. Each group appears once.
    partials: Vec<CuiFile>,
    user: CuiFile,
    resolved: CuiFile,
    /// The toolboxes of `resolved` with their tools, for the Command List:
    /// worked out once per change, not each time the list is drawn.
    toolboxes: ToolboxIndex,
    /// What taking the partial and user files' whole tools into the
    /// command list kept apart, by file (its group, or empty for the
    /// user's): shown once in the Customize window.
    kept_apart: Vec<(String, Kept)>,
    /// The shipped and partial files merged, without the user's: what a
    /// revert goes back to.
    below_user: CuiFile,
    /// The main file is one the user loaded, not the one that comes with
    /// OCS.
    replaced: bool,
    /// The ribbon tabs that come with OCS (see `CuiFile::shipped_tabs`).
    shipped_tabs: Vec<String>,
}

impl Cui {
    pub fn new(main: CuiFile, partials: Vec<CuiFile>, user: CuiFile) -> Cui {
        let mut cui = Cui {
            main,
            partials: Vec::new(),
            user: CuiFile::default(),
            resolved: CuiFile::default(),
            toolboxes: ToolboxIndex::new(),
            kept_apart: Vec::new(),
            below_user: CuiFile::default(),
            replaced: false,
            shipped_tabs: Vec::new(),
        };
        for partial in partials {
            cui.add_partial(partial);
        }
        cui.read_user(user);
        cui
    }

    /// What taking the files' whole tools into the command list kept
    /// apart: a command of its own made for a place whose help or picture
    /// differs from the command with its macro. By file: a partial's group,
    /// or empty for the user's.
    pub fn kept_apart(&self) -> &[(String, Kept)] {
        &self.kept_apart
    }

    /// The commands under the user's file: the shipped and partial ones.
    /// A command among them is reverted, never deleted.
    pub fn base_commands(&self) -> &[CommandDef] {
        &self.below_user.commands
    }

    /// The shipped and partial files merged, without the user's.
    pub fn below_user(&self) -> &CuiFile {
        &self.below_user
    }

    /// The shipped file alone.
    pub fn shipped() -> Cui {
        Cui::new(super::main_cui().clone(), Vec::new(), CuiFile::default())
    }

    /// What is in effect.
    pub fn resolved(&self) -> &CuiFile {
        &self.resolved
    }

    /// The toolboxes in effect in order, each with the places of its tools
    /// in the commands of [`Cui::resolved`].
    pub fn toolboxes(&self) -> &[(String, Vec<usize>)] {
        &self.toolboxes
    }

    pub fn main(&self) -> &CuiFile {
        &self.main
    }

    /// Whether the main file is one the user loaded in place of the one
    /// that comes with OCS.
    pub fn main_replaced(&self) -> bool {
        self.replaced
    }

    /// Put `main` in place of the main file (File ▸ Load main customization
    /// file…), or the one that comes with OCS back (`None`). The partial
    /// files and the user's own changes stay on top of it.
    pub fn set_main(&mut self, main: Option<CuiFile>) {
        self.replaced = main.is_some();
        self.main = match main {
            Some(mut main) => {
                command::adopt(&mut main, &[]);
                main
            }
            None => super::main_cui().clone(),
        };
        let user = std::mem::take(&mut self.user);
        self.set_user(user);
    }

    /// The ribbon tabs that come with OCS, by id: a workspace listing its
    /// tabs gets one added since it was written.
    pub fn set_shipped_tabs(&mut self, tabs: Vec<String>) {
        if self.shipped_tabs != tabs {
            self.shipped_tabs = tabs;
            self.resolve();
        }
    }

    pub fn user(&self) -> &CuiFile {
        &self.user
    }

    pub fn partials(&self) -> &[CuiFile] {
        &self.partials
    }

    /// Whether `alias` (a menu, toolbar or tab) comes from a partial file:
    /// it has that file's group in front (`ET:Blocks`).
    pub fn from_partial(&self, alias: &str) -> bool {
        from_partial(&self.partials, alias)
    }

    /// Load a partial file, replacing a loaded one of the same group.
    /// Answers whether one was replaced.
    pub fn load_partial(&mut self, partial: CuiFile) -> bool {
        let replaced = self.add_partial(partial);
        self.resolve();
        replaced
    }

    /// The partial files edited in place (same groups, same order) and the
    /// user's file, in one go.
    pub fn set_edited(&mut self, user: CuiFile, partials: Vec<CuiFile>) {
        if partials.len() == self.partials.len() {
            self.partials = partials;
        }
        self.set_user(user);
    }

    /// Unload the partial group `group`. Answers whether it was loaded.
    pub fn unload_partial(&mut self, group: &str) -> bool {
        let before = self.partials.len();
        self.partials
            .retain(|partial| !partial.group.eq_ignore_ascii_case(group));
        let removed = self.partials.len() != before;
        if removed {
            self.resolve();
        }
        removed
    }

    /// Replace the user's file (an edit, or a fresh read). A tool it holds
    /// written out whole is taken into the command list first.
    pub fn set_user(&mut self, mut user: CuiFile) {
        // An edit's new tool that differs from the command with its macro
        // gets one of its own without a note: the user just made it so. A
        // tool is bound to a shipped command, never to a partial's: the
        // user's file keeps working when the partial is unloaded.
        command::adopt(&mut user, &self.main.commands);
        self.user = user;
        self.resolve();
    }

    /// The right-click changes an earlier version kept in its settings, as
    /// the user's Default and Edit menus made from the shipped ones.
    pub fn take_in_context_menu(&mut self, custom: &MenuCustomization) {
        let shipped = |alias| self.main.shortcut_menu(alias).cloned().unwrap_or_default();
        let (default, edit) = super::shortcut::migrate(
            custom,
            &shipped(super::shortcut::DEFAULT),
            &shipped(super::shortcut::EDIT),
        );
        let mut user = self.user.clone();
        put(&mut user.shortcut_menus, default, |m| &m.alias);
        put(&mut user.shortcut_menus, edit, |m| &m.alias);
        self.set_user(user);
    }

    /// The user's file as read: [`Cui::set_user`], noting what was kept
    /// apart.
    fn read_user(&mut self, mut user: CuiFile) {
        let kept = command::adopt(&mut user, &self.main.commands);
        self.kept_apart
            .extend(kept.into_iter().map(|k| (String::new(), k)));
        self.set_user(user);
    }

    /// Forget what was kept apart, once it has been shown.
    pub fn clear_kept_apart(&mut self) {
        self.kept_apart.clear();
    }

    fn add_partial(&mut self, mut partial: CuiFile) -> bool {
        let kept = command::adopt(&mut partial, &self.main.commands);
        let group = partial.group.clone();
        self.kept_apart
            .extend(kept.into_iter().map(|k| (group.clone(), k)));
        match self
            .partials
            .iter_mut()
            .find(|loaded| loaded.group.eq_ignore_ascii_case(&partial.group))
        {
            Some(loaded) => {
                *loaded = partial;
                true
            }
            None => {
                self.partials.push(partial);
                false
            }
        }
    }

    fn resolve(&mut self) {
        let mut out = self.main.clone();
        out.workspaces = std::mem::take(&mut out.workspaces)
            .into_iter()
            .map(keyed)
            .collect();
        for partial in &self.partials {
            let partial = prefixed(partial);
            put_commands(&mut out.commands, partial.commands);
            out.toolboxes.extend(partial.toolboxes);
            for toolbar in partial.toolbars {
                put(&mut out.toolbars, toolbar, |t| &t.alias);
            }
            for menu in partial.menus {
                put(&mut out.menus, menu, |m| &m.alias);
            }
            for menu in partial.shortcut_menus {
                put(&mut out.shortcut_menus, menu, |m| &m.alias);
            }
            for mut workspace in partial.workspaces {
                // The workspace OCS starts in is the user's to say, not a
                // loaded file's.
                workspace.default = false;
                put(&mut out.workspaces, keyed(workspace), |w| &w.id);
            }
            for panel in partial.ribbon_panels {
                put(&mut out.ribbon_panels, panel, |p| &p.alias);
            }
            for tab in partial.ribbon_tabs {
                put(&mut out.ribbon_tabs, tab, |t| &t.alias);
            }
            free_keys(&mut out.accelerators, &partial.accelerators);
            // A partial file's rule adds its tabs to the rule.
            for rule in partial.tab_rules {
                match out.tab_rules.iter_mut().find(|r| r.rule == rule.rule) {
                    Some(have) => {
                        for tab in rule.tabs {
                            if !has(&have.tabs, &tab) {
                                have.tabs.push(tab);
                            }
                        }
                    }
                    None => out.tab_rules.push(rule),
                }
            }
        }
        out.accelerators.retain(|a| !a.key.is_empty());
        self.below_user = out.clone();
        let user = self.user.clone();
        let user_list = self.user.workspace_list.as_ref();
        put_commands(&mut out.commands, user.commands);
        user_toolboxes(&mut out, &user.toolboxes, &self.partials);
        for toolbar in user.toolbars {
            put(&mut out.toolbars, toolbar, |t| &t.alias);
        }
        for menu in user.menus {
            put(&mut out.menus, menu, |m| &m.alias);
        }
        for menu in user.shortcut_menus {
            put(&mut out.shortcut_menus, menu, |m| &m.alias);
        }
        // A menu the user took out goes.
        out.menus.retain(|m| !m.deleted);
        out.shortcut_menus.retain(|m| !m.deleted);
        for workspace in user.workspaces {
            put(&mut out.workspaces, keyed(workspace), |w| &w.id);
        }
        // A main-file workspace the user's list leaves out was removed,
        // unless it came after the list was written.
        if let Some(list) = user_list {
            let main = &self.main;
            let known = &self.user.workspace_known;
            out.workspaces.retain(|w| {
                let listed = list.iter().any(|e| e.name.eq_ignore_ascii_case(&w.name));
                let shipped = main
                    .workspaces
                    .iter()
                    .any(|m| m.uid().eq_ignore_ascii_case(&w.id));
                let newer = !known.is_empty() && !has(known, &w.id);
                listed || !shipped || newer
            });
        }
        for panel in user.ribbon_panels {
            put(&mut out.ribbon_panels, panel, |p| &p.alias);
        }
        for tab in user.ribbon_tabs {
            put(&mut out.ribbon_tabs, tab, |t| &t.alias);
        }
        // The user's rule is the whole rule.
        for rule in user.tab_rules {
            match out.tab_rules.iter_mut().find(|r| r.rule == rule.rule) {
                Some(have) => *have = rule,
                None => out.tab_rules.push(rule),
            }
        }
        if user.qat.is_some() {
            out.qat = user.qat;
        }
        keys_over(&mut out.accelerators, &user.accelerators);
        out.accelerators.retain(|a| !a.key.is_empty());
        workspace_toolbars_by_alias(&mut out);
        out.shipped_tabs = self.shipped_tabs.clone();
        own_menus_for_all(&mut out, &self.partials);
        add_newer_entries(&mut out, &self.partials);
        out.workspace_list = Some(switch_list(&self.main, &self.partials, user_list, &out));
        command::resolve(&mut out);
        self.toolboxes = out.toolbox_index();
        self.resolved = out;
    }
}

/// A workspace's toolbar named by its ID (a file made elsewhere refers to
/// the toolbars of the file below so) goes by that toolbar's alias, as the
/// toolbar places do.
fn workspace_toolbars_by_alias(out: &mut CuiFile) {
    let by_uid: Vec<(String, String)> = out
        .toolbars
        .iter()
        .filter(|t| !t.uid.is_empty() && !t.uid.eq_ignore_ascii_case(&t.alias))
        .map(|t| (t.uid.clone(), t.alias.clone()))
        .collect();
    if by_uid.is_empty() {
        return;
    }
    for workspace in &mut out.workspaces {
        for shown in &mut workspace.toolbars {
            if let Some((_, alias)) = by_uid
                .iter()
                .find(|(uid, _)| uid.eq_ignore_ascii_case(&shown.alias))
            {
                shown.alias = alias.clone();
            }
        }
    }
}

/// A workspace with its ID filled in (its name when the file has none):
/// workspaces are matched by ID, so a renamed one still replaces its
/// original.
fn keyed(mut workspace: super::Workspace) -> super::Workspace {
    if workspace.id.trim().is_empty() {
        workspace.id = workspace.name.clone();
    }
    workspace
}

/// Replace the item with `key`'s alias in place, or add it at the end.
fn put<T>(list: &mut Vec<T>, item: T, key: impl Fn(&T) -> &String) {
    let alias = key(&item).clone();
    match list
        .iter_mut()
        .find(|known| key(known).eq_ignore_ascii_case(&alias))
    {
        Some(known) => *known = item,
        None => list.push(item),
    }
}

/// [`put`] for each of `commands`: the list is long, so what is in it is
/// looked up by id.
fn put_commands(list: &mut Vec<CommandDef>, commands: Vec<CommandDef>) {
    if commands.is_empty() {
        return;
    }
    let mut at: HashMap<String, usize> = HashMap::with_capacity(list.len());
    for (index, command) in list.iter().enumerate() {
        at.entry(command.id.to_ascii_lowercase()).or_insert(index);
    }
    for command in commands {
        match at.entry(command.id.to_ascii_lowercase()) {
            Entry::Occupied(known) => list[*known.get()] = command,
            Entry::Vacant(new) => {
                new.insert(list.len());
                list.push(command);
            }
        }
    }
}

/// `alias` without `group` in front (`ET:Blocks` → `Blocks`); `None` when
/// it is not of that group.
pub fn without_group<'a>(group: &str, alias: &'a str) -> Option<&'a str> {
    let start = alias.get(..group.len())?;
    (!group.is_empty() && start.eq_ignore_ascii_case(group))
        .then(|| alias[group.len()..].strip_prefix(':'))
        .flatten()
}

/// The alias `alias` of group `group`: `group:alias`, once.
pub fn group_alias(group: &str, alias: &str) -> String {
    if group.is_empty() || without_group(group, alias).is_some() {
        alias.to_string()
    } else {
        format!("{group}:{alias}")
    }
}

/// Whether `a` and `b` are one key, however it is written (`SHIFT+CTRL+S`
/// is `Ctrl+Shift+S`).
fn same_key(a: &str, b: &str) -> bool {
    let plain = |k: &str| {
        let k = k.replace(' ', "").to_ascii_lowercase();
        // The key itself is last (`Ctrl++` is Ctrl and the plus).
        let at = k
            .char_indices()
            .rev()
            .skip(1)
            .find(|(_, c)| *c == '+')
            .map_or(0, |(at, _)| at + 1);
        let mut held: Vec<String> = k[..at]
            .split('+')
            .filter(|part| !part.is_empty())
            .map(str::to_string)
            .collect();
        held.sort_unstable();
        (held, k[at..].to_string())
    };
    plain(a) == plain(b)
}

/// A partial file's keyboard shortcuts, those on a key nothing in `out`
/// has: loading a file takes no key away.
fn free_keys(out: &mut Vec<super::Accelerator>, partial: &[super::Accelerator]) {
    for accelerator in partial {
        if !accelerator.key.is_empty() && !out.iter().any(|a| same_key(&a.key, &accelerator.key)) {
            out.push(accelerator.clone());
        }
    }
}

/// `over`'s keyboard shortcuts over those in `out`: a command `over` gives
/// keys (or takes them away, with an empty key) has only those, and a key
/// `over` gives runs only its command.
fn keys_over(out: &mut Vec<super::Accelerator>, over: &[super::Accelerator]) {
    out.retain(|have| {
        !over.iter().any(|a| {
            a.command.eq_ignore_ascii_case(&have.command)
                || (!a.key.is_empty() && same_key(&a.key, &have.key))
        })
    });
    out.extend(over.iter().cloned());
}

/// A partial file with its group name in front of every alias it defines
/// and every alias it refers to among its own toolbars: as it is in effect.
pub fn prefixed(partial: &CuiFile) -> CuiFile {
    let group = partial.group.as_str();
    let own = |alias: &str| {
        partial
            .toolbars
            .iter()
            .any(|toolbar| toolbar.alias.eq_ignore_ascii_case(alias))
    };
    let mut out = partial.clone();
    let commands: HashSet<String> = partial
        .commands
        .iter()
        .map(|c| c.id.to_ascii_lowercase())
        .collect();
    let own_command = |id: &str| commands.contains(&id.to_ascii_lowercase());
    for command in &mut out.commands {
        command.id = group_alias(group, &command.id);
        command.group = group_alias(group, &command.group);
    }
    // Its toolboxes are its own: a main toolbox of the same name is another.
    for toolbox in &mut out.toolboxes {
        toolbox.name = group_alias(group, &toolbox.name);
        for id in &mut toolbox.order {
            *id = group_alias(group, id);
        }
    }
    command::for_each_tool(&mut out, &mut |tool| {
        if own_command(&tool.cmd) {
            tool.cmd = group_alias(group, &tool.cmd);
        }
    });
    for accelerator in &mut out.accelerators {
        if own_command(&accelerator.command) {
            accelerator.command = group_alias(group, &accelerator.command);
        }
    }
    for toolbar in &mut out.toolbars {
        toolbar.alias = group_alias(group, &toolbar.alias);
        if !toolbar.uid.is_empty() {
            toolbar.uid = group_alias(group, &toolbar.uid);
        }
        for item in &mut toolbar.items {
            if let ToolbarItem::Flyout(flyout) = item {
                if own(&flyout.target) {
                    flyout.target = group_alias(group, &flyout.target);
                }
                flyout.id = group_alias(group, &flyout.id);
            }
        }
    }
    fn menu_aliases(menu: &mut Menu, group: &str) {
        menu.alias = group_alias(group, &menu.alias);
        for item in &mut menu.items {
            if let MenuItem::Sub(sub) = item {
                menu_aliases(sub, group);
            }
        }
    }
    for menu in &mut out.menus {
        menu_aliases(menu, group);
    }
    let own_panel = |alias: &str| {
        partial
            .ribbon_panels
            .iter()
            .any(|panel| panel.alias.eq_ignore_ascii_case(alias))
    };
    let own_tab = |alias: &str| {
        partial
            .ribbon_tabs
            .iter()
            .any(|tab| tab.alias.eq_ignore_ascii_case(alias))
    };
    let own_menu = |alias: &str| {
        partial
            .menus
            .iter()
            .any(|menu| menu.alias.eq_ignore_ascii_case(alias))
    };
    for workspace in &mut out.workspaces {
        for shown in &mut workspace.toolbars {
            if own(&shown.alias) {
                shown.alias = group_alias(group, &shown.alias);
            }
        }
        for menu in workspace.menus.iter_mut().flatten() {
            if own_menu(&menu.id) {
                menu.id = group_alias(group, &menu.id);
            }
        }
        for known in &mut workspace.known_menus {
            if own_menu(known) {
                *known = group_alias(group, known);
            }
        }
        for tab in workspace.ribbon_tabs.iter_mut().flatten() {
            if own_tab(&tab.id) {
                tab.id = group_alias(group, &tab.id);
            }
            for panel in &mut tab.panels {
                if own_panel(&panel.id) {
                    panel.id = group_alias(group, &panel.id);
                }
            }
        }
    }
    for panel in &mut out.ribbon_panels {
        panel.alias = group_alias(group, &panel.alias);
    }
    for rule in &mut out.tab_rules {
        for tab in &mut rule.tabs {
            if own_tab(tab) {
                *tab = group_alias(group, tab);
            }
        }
    }
    for tab in &mut out.ribbon_tabs {
        tab.alias = group_alias(group, &tab.alias);
        for panel in &mut tab.panels {
            if own_panel(panel) {
                *panel = group_alias(group, panel);
            }
        }
    }
    out
}

/// The resolved switch list: the user's own when it has one, else the main
/// file's followed by the partial files' workspaces, each file's after a
/// separator. A partial file's workspaces the user's list does not name
/// come at its end, after a separator; any other workspace no list names
/// after the one before it; a name without a workspace is dropped.
fn switch_list(
    main: &CuiFile,
    partials: &[CuiFile],
    user_list: Option<&Vec<crate::ui::cui::WsListEntry>>,
    out: &CuiFile,
) -> Vec<crate::ui::cui::WsListEntry> {
    let mut list = match user_list {
        Some(list) => list.clone(),
        None => {
            let mut list = main.switch_list();
            for partial in partials {
                let own = partial.switch_list();
                if !own.is_empty() {
                    list.push(crate::ui::cui::WsListEntry::separator());
                    list.extend(own);
                }
            }
            list
        }
    };
    list.retain(|e| e.is_separator() || out.workspace(&e.name).is_some());
    let mut seen: Vec<String> = Vec::new();
    list.retain(|e| {
        if e.is_separator() {
            return true;
        }
        let key = e.name.to_lowercase();
        let first = !seen.contains(&key);
        seen.push(key);
        first
    });
    // A partial file's the list does not name: together at the end.
    if user_list.is_some() {
        for partial in partials {
            let named = |list: &[crate::ui::cui::WsListEntry], name: &str| {
                list.iter()
                    .any(|e| !e.is_separator() && e.name.eq_ignore_ascii_case(name))
            };
            let new: Vec<_> = partial
                .switch_list()
                .into_iter()
                .filter(|e| {
                    !e.is_separator() && out.workspace(&e.name).is_some() && !named(&list, &e.name)
                })
                .collect();
            if !new.is_empty() {
                list.push(crate::ui::cui::WsListEntry::separator());
                list.extend(new);
            }
        }
    }
    // One no list names (one that came later): after the workspace before
    // it in file order, else at the end.
    for (i, workspace) in out.workspaces.iter().enumerate() {
        let at = |list: &[crate::ui::cui::WsListEntry], name: &str| {
            list.iter()
                .position(|e| !e.is_separator() && e.name.eq_ignore_ascii_case(name))
        };
        if at(&list, &workspace.name).is_some() {
            continue;
        }
        let place = out.workspaces[..i]
            .iter()
            .rev()
            .find_map(|before| at(&list, &before.name))
            .map_or(list.len(), |p| p + 1);
        list.insert(
            place,
            crate::ui::cui::WsListEntry::workspace(workspace.name.clone()),
        );
    }
    list
}

fn has(ids: &[String], id: &str) -> bool {
    ids.iter().any(|known| known.eq_ignore_ascii_case(id))
}

/// The user's toolboxes over those below: a removed one goes, a renamed
/// one takes its new name (its commands too), an order given replaces the
/// one below, and a toolbox of the user's own comes after the main file's.
fn user_toolboxes(out: &mut CuiFile, user: &[super::Toolbox], partials: &[CuiFile]) {
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    for mine in user {
        let below = if mine.was.trim().is_empty() {
            &mine.name
        } else {
            &mine.was
        };
        let at = out.toolboxes.iter().position(|t| same(&t.name, below));
        if mine.deleted {
            if let Some(at) = at {
                out.toolboxes.remove(at);
            }
            continue;
        }
        match at {
            Some(at) => {
                if !same(below, &mine.name) {
                    for command in &mut out.commands {
                        if same(&command.group, below) {
                            command.group = mine.name.trim().to_string();
                        }
                    }
                }
                let toolbox = &mut out.toolboxes[at];
                toolbox.name = mine.name.trim().to_string();
                if !mine.order.is_empty() {
                    toolbox.order = mine.order.clone();
                }
            }
            None => {
                let place = out
                    .toolboxes
                    .iter()
                    .rposition(|t| !from_partial(partials, &t.name))
                    .map_or(0, |p| p + 1);
                let mut toolbox = mine.clone();
                toolbox.name = toolbox.name.trim().to_string();
                out.toolboxes.insert(place, toolbox);
            }
        }
    }
    for toolbox in &mut out.toolboxes {
        toolbox.was.clear();
        toolbox.deleted = false;
    }
}

/// Whether `alias` has the group of one of `partials` in front.
fn from_partial(partials: &[CuiFile], alias: &str) -> bool {
    partials
        .iter()
        .any(|partial| without_group(&partial.group, alias).is_some())
}

/// A workspace of the main or the user's file that shows every menu shows
/// those of OCS and the user's own: with a partial file loaded it lists
/// them, so the partial's menus stay with the partial's workspaces. One of
/// a partial file shows that file's menus alone, or those of OCS when the
/// file has none.
fn own_menus_for_all(out: &mut CuiFile, partials: &[CuiFile]) {
    if partials.is_empty() {
        return;
    }
    let theirs: Vec<(String, &str)> = partials
        .iter()
        .flat_map(|p| {
            p.workspaces
                .iter()
                .map(|w| (keyed(w.clone()).id, p.group.as_str()))
        })
        .collect();
    let ours: Vec<super::WsRef> = out
        .menus
        .iter()
        .filter(|m| !from_partial(partials, &m.alias))
        .map(|m| super::WsRef::new(m.alias.clone()))
        .collect();
    // The last file loaded with a workspace of that id is the one in effect.
    let own = |id: &str| -> Vec<super::WsRef> {
        let Some((_, group)) = theirs
            .iter()
            .rev()
            .find(|(w, _)| w.eq_ignore_ascii_case(id))
        else {
            return Vec::new();
        };
        out.menus
            .iter()
            .filter(|m| without_group(group, &m.alias).is_some())
            .map(|m| super::WsRef::new(m.alias.clone()))
            .collect()
    };
    let lists: Vec<Vec<super::WsRef>> = out.workspaces.iter().map(|w| own(&w.id)).collect();
    for (workspace, own) in out.workspaces.iter_mut().zip(lists) {
        if workspace.menus.is_none() {
            workspace.menus = Some(if own.is_empty() { ours.clone() } else { own });
        }
    }
}

/// A workspace that lists its menus or ribbon tabs gets those that came
/// after the list was written (not among what it knew of), each after the
/// one before it.
fn add_newer_entries(out: &mut CuiFile, partials: &[CuiFile]) {
    // A partial file's menus and tabs are its own workspaces' business.
    let theirs: Vec<String> = partials
        .iter()
        .flat_map(|p| {
            p.menus
                .iter()
                .map(|m| &m.alias)
                .chain(p.ribbon_tabs.iter().map(|t| &t.alias))
                .map(|alias| group_alias(&p.group, alias))
        })
        .collect();
    let ours = |alias: &String| !has(&theirs, alias);
    let menus: Vec<String> = out
        .menus
        .iter()
        .map(|m| m.alias.clone())
        .filter(ours)
        .collect();
    let tabs: Vec<String> = out
        .shipped_tabs
        .iter()
        .cloned()
        .chain(out.ribbon_tabs.iter().map(|t| t.alias.clone()))
        .filter(ours)
        .collect();
    for workspace in &mut out.workspaces {
        if let Some(list) = workspace.menus.as_mut() {
            add_newer(list, &menus, &workspace.known_menus);
        }
        if let Some(list) = workspace.ribbon_tabs.as_mut() {
            add_newer(list, &tabs, &workspace.known_tabs);
        }
    }
}

/// Add to `list` each of `all` it does not name and `known` does not hold,
/// after the entry before it in `all`. Nothing when `known` is empty.
fn add_newer(list: &mut Vec<crate::ui::cui::WsRef>, all: &[String], known: &[String]) {
    if known.is_empty() {
        return;
    }
    for (i, id) in all.iter().enumerate() {
        let at = |list: &[crate::ui::cui::WsRef], id: &str| {
            list.iter().position(|r| r.id.eq_ignore_ascii_case(id))
        };
        if at(list, id).is_some() || has(known, id) {
            continue;
        }
        let place = all[..i]
            .iter()
            .rev()
            .find_map(|before| at(list, before))
            .map_or(0, |p| p + 1);
        list.insert(place, crate::ui::cui::WsRef::new(id.clone()));
    }
}
