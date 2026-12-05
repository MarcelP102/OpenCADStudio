//! The customization in effect: the shipped file, the partial files loaded
//! with CUILOAD, and the user's edits, resolved into one [`CuiFile`].
//!
//! Order: main, then the partials in load order, then the user's file. A
//! partial's aliases get its group name in front (`ET:Blocks`), its flyout
//! targets and workspace entries too, so two groups never clash. The user's
//! file replaces a toolbar, menu or workspace with the same alias or name
//! whole, and adds the ones that are new.

use super::{CuiFile, Menu, MenuItem, ToolbarItem};

/// The customization files in effect, and what they resolve to.
#[derive(Clone, Debug, Default)]
pub struct Cui {
    main: CuiFile,
    /// In load order. Each group appears once.
    partials: Vec<CuiFile>,
    user: CuiFile,
    resolved: CuiFile,
}

impl Cui {
    pub fn new(main: CuiFile, partials: Vec<CuiFile>, user: CuiFile) -> Cui {
        let mut cui = Cui {
            main,
            partials: Vec::new(),
            user,
            resolved: CuiFile::default(),
        };
        for partial in partials {
            cui.add_partial(partial);
        }
        cui.resolve();
        cui
    }

    /// The shipped file alone.
    pub fn shipped() -> Cui {
        Cui::new(super::main_cui().clone(), Vec::new(), CuiFile::default())
    }

    /// What is in effect.
    pub fn resolved(&self) -> &CuiFile {
        &self.resolved
    }

    pub fn main(&self) -> &CuiFile {
        &self.main
    }

    pub fn user(&self) -> &CuiFile {
        &self.user
    }

    pub fn partials(&self) -> &[CuiFile] {
        &self.partials
    }

    /// Load a partial file, replacing a loaded one of the same group.
    /// Answers whether one was replaced.
    pub fn load_partial(&mut self, partial: CuiFile) -> bool {
        let replaced = self.add_partial(partial);
        self.resolve();
        replaced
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

    /// Replace the user's file (an edit, or a fresh read).
    pub fn set_user(&mut self, user: CuiFile) {
        self.user = user;
        self.resolve();
    }

    fn add_partial(&mut self, partial: CuiFile) -> bool {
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
        for partial in &self.partials {
            let partial = prefixed(partial);
            for toolbar in partial.toolbars {
                put(&mut out.toolbars, toolbar, |t| &t.alias);
            }
            for menu in partial.menus {
                put(&mut out.menus, menu, |m| &m.alias);
            }
            for workspace in partial.workspaces {
                put(&mut out.workspaces, workspace, |w| &w.name);
            }
            for panel in partial.ribbon_panels {
                put(&mut out.ribbon_panels, panel, |p| &p.alias);
            }
            for tab in partial.ribbon_tabs {
                put(&mut out.ribbon_tabs, tab, |t| &t.alias);
            }
        }
        let user = self.user.clone();
        for toolbar in user.toolbars {
            put(&mut out.toolbars, toolbar, |t| &t.alias);
        }
        for menu in user.menus {
            put(&mut out.menus, menu, |m| &m.alias);
        }
        for workspace in user.workspaces {
            put(&mut out.workspaces, workspace, |w| &w.name);
        }
        for panel in user.ribbon_panels {
            put(&mut out.ribbon_panels, panel, |p| &p.alias);
        }
        for tab in user.ribbon_tabs {
            put(&mut out.ribbon_tabs, tab, |t| &t.alias);
        }
        if user.qat.is_some() {
            out.qat = user.qat;
        }
        if user.context_menu.is_some() {
            out.context_menu = user.context_menu;
        }
        self.resolved = out;
    }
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

/// The alias `alias` of group `group`: `group:alias`, once.
pub fn group_alias(group: &str, alias: &str) -> String {
    let prefix = format!("{group}:");
    if group.is_empty()
        || alias
            .get(..prefix.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(&prefix))
    {
        alias.to_string()
    } else {
        format!("{prefix}{alias}")
    }
}

/// A partial file with its group name in front of every alias it defines
/// and every alias it refers to among its own toolbars.
fn prefixed(partial: &CuiFile) -> CuiFile {
    let group = partial.group.as_str();
    let own = |alias: &str| {
        partial
            .toolbars
            .iter()
            .any(|toolbar| toolbar.alias.eq_ignore_ascii_case(alias))
    };
    let mut out = partial.clone();
    for toolbar in &mut out.toolbars {
        toolbar.alias = group_alias(group, &toolbar.alias);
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
    for workspace in &mut out.workspaces {
        for shown in &mut workspace.toolbars {
            if own(&shown.alias) {
                shown.alias = group_alias(group, &shown.alias);
            }
        }
        for tab in workspace.ribbon_tabs.iter_mut().flatten() {
            if own_tab(tab) {
                *tab = group_alias(group, tab);
            }
        }
    }
    for panel in &mut out.ribbon_panels {
        panel.alias = group_alias(group, &panel.alias);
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
