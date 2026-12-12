//! What the user changed against the main and partial files: the list
//! "Manage your customizations" shows, each change added (not in those
//! files) or modified (there, but changed), and how one goes back.

use super::merge::Cui;
use super::{CuiFile, Toolbar};

/// How an element differs from the main and partial files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Not in those files: the user's own, or a loaded file.
    Added,
    /// In them, but changed.
    Modified,
}

/// An element a change is about.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    /// A main file loaded in place of the one that comes with OCS.
    MainFile,
    /// A loaded partial file, by its group.
    Partial(String),
    Workspace(String),
    /// The order of the switch list, its separators and what it shows.
    SwitchList,
    Toolbar(String),
    Menu(String),
    ShortcutMenu(String),
    RibbonTab(String),
    RibbonPanel(String),
    Qat,
    Command(String),
    /// A toolbox of the Available tools: added, renamed, reordered or
    /// removed (by the name it has in the user's file).
    Toolbox(String),
}

/// The headings the list is grouped under, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Category {
    Files,
    Workspaces,
    Toolbars,
    Menus,
    ShortcutMenus,
    Ribbon,
    Qat,
    Commands,
}

impl Part {
    pub fn category(&self) -> Category {
        match self {
            Part::MainFile | Part::Partial(_) => Category::Files,
            Part::Workspace(_) | Part::SwitchList => Category::Workspaces,
            Part::Toolbar(_) => Category::Toolbars,
            Part::Menu(_) => Category::Menus,
            Part::ShortcutMenu(_) => Category::ShortcutMenus,
            Part::RibbonTab(_) | Part::RibbonPanel(_) => Category::Ribbon,
            Part::Qat => Category::Qat,
            Part::Command(_) | Part::Toolbox(_) => Category::Commands,
        }
    }
}

/// One change: what, its name, how, and its properties.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub part: Part,
    pub title: String,
    pub kind: Kind,
    /// Only where it starts out moved (a toolbar's place): hidden unless
    /// positional changes are shown.
    pub positional: bool,
    /// Its properties: a name, the value before (`None` when added), and
    /// the value now.
    pub props: Vec<Prop>,
}

/// A property of a changed element.
#[derive(Clone, Debug, PartialEq)]
pub struct Prop {
    pub name: &'static str,
    pub before: Option<String>,
    pub now: String,
}

impl Prop {
    /// Whether the value differs from before (or is new).
    pub fn changed(&self) -> bool {
        self.before.as_ref() != Some(&self.now)
    }
}

/// The changes, grouped by category, by name within each.
pub fn changes(cui: &Cui) -> Vec<Change> {
    let (base, user) = (cui.below_user(), cui.user());
    let mut out = Vec::new();
    file_changes(cui, &mut out);
    workspace_changes(base, user, &mut out);
    toolbar_and_menu_changes(base, user, &mut out);
    ribbon_changes(base, user, &mut out);
    toolbox_changes(cui, &mut out);
    command_changes(cui, &mut out);
    out.sort_by(|a, b| {
        (a.part.category(), a.title.to_lowercase())
            .cmp(&(b.part.category(), b.title.to_lowercase()))
    });
    out
}

/// The main file put in place of the shipped one, and the loaded files.
fn file_changes(cui: &Cui, out: &mut Vec<Change>) {
    if cui.main_replaced() {
        out.push(Change {
            part: Part::MainFile,
            title: group_title(cui.main()),
            kind: Kind::Modified,
            positional: false,
            props: vec![prop("prop-name", None, group_title(cui.main()))],
        });
    }
    for partial in cui.partials() {
        out.push(Change {
            part: Part::Partial(partial.group.clone()),
            title: partial.group.clone(),
            kind: Kind::Added,
            positional: false,
            props: vec![prop("prop-name", None, partial.group.clone())],
        });
    }
}

/// The switch list and the workspaces.
fn workspace_changes(base: &CuiFile, user: &CuiFile, out: &mut Vec<Change>) {
    if let Some(list) = &user.workspace_list {
        let show = |list: &[super::WsListEntry]| {
            list.iter()
                .filter(|e| e.display)
                .map(|e| {
                    if e.is_separator() {
                        "|".to_string()
                    } else {
                        super::workspace_title(&e.name)
                    }
                })
                .collect::<Vec<_>>()
                .join(", ")
        };
        let before = show(&base.switch_list());
        let now = show(list);
        if before != now {
            out.push(Change {
                part: Part::SwitchList,
                title: crate::tr!("cui", "ws-switch-list"),
                kind: Kind::Modified,
                positional: false,
                props: vec![prop("prop-name", Some(before), now)],
            });
        }
    }
    for workspace in &user.workspaces {
        let before = base.workspaces.iter().find(|w| {
            w.uid().eq_ignore_ascii_case(workspace.uid())
                || w.name.eq_ignore_ascii_case(&workspace.name)
        });
        if before == Some(workspace) {
            continue;
        }
        out.push(Change {
            part: Part::Workspace(workspace.name.clone()),
            title: super::workspace_title(&workspace.name),
            kind: kind_of(before.is_some()),
            positional: false,
            props: vec![
                prop(
                    "prop-name",
                    before.map(|w| w.name.clone()),
                    workspace.name.clone(),
                ),
                prop(
                    "ws-toolbars",
                    before.map(|w| w.toolbars.len().to_string()),
                    workspace.toolbars.len().to_string(),
                ),
            ],
        });
    }
}

/// The toolbars, the menus, the right-click menus and the Quick Access
/// Toolbar.
fn toolbar_and_menu_changes(base: &CuiFile, user: &CuiFile, out: &mut Vec<Change>) {
    for toolbar in &user.toolbars {
        let before = base.toolbar(&toolbar.alias);
        if before == Some(toolbar) {
            continue;
        }
        out.push(Change {
            part: Part::Toolbar(toolbar.alias.clone()),
            title: crate::ui::toolbars::button::title(&toolbar.title),
            kind: kind_of(before.is_some()),
            positional: before.is_some_and(|before| only_moved(before, toolbar)),
            props: toolbar_props(before, toolbar),
        });
    }
    for (list, base_list, part) in [
        (&user.menus, &base.menus, Part::Menu as fn(String) -> Part),
        (
            &user.shortcut_menus,
            &base.shortcut_menus,
            Part::ShortcutMenu,
        ),
    ] {
        for menu in list {
            let before = base_list
                .iter()
                .find(|m| m.alias.eq_ignore_ascii_case(&menu.alias));
            if before == Some(menu) {
                continue;
            }
            out.push(Change {
                part: part(menu.alias.clone()),
                title: super::command::plain_name(&menu.title).replace('&', ""),
                kind: kind_of(before.is_some()),
                positional: false,
                props: vec![
                    prop(
                        "prop-title",
                        before.map(|m| m.title.clone()),
                        menu.title.clone(),
                    ),
                    prop(
                        "manage-entries",
                        before.map(|m| m.items.len().to_string()),
                        menu.items.len().to_string(),
                    ),
                ],
            });
        }
    }
    if let Some(qat) = &user.qat {
        let before = base.qat.as_ref();
        if before != Some(qat) {
            out.push(Change {
                part: Part::Qat,
                title: String::new(),
                kind: kind_of(before.is_some()),
                positional: false,
                props: vec![prop(
                    "manage-entries",
                    before.map(|q| q.items.len().to_string()),
                    qat.items.len().to_string(),
                )],
            });
        }
    }
}

/// The ribbon's tabs and panels.
fn ribbon_changes(base: &CuiFile, user: &CuiFile, out: &mut Vec<Change>) {
    for tab in &user.ribbon_tabs {
        let before = base.ribbon_tab(&tab.alias);
        if before == Some(tab) {
            continue;
        }
        out.push(Change {
            part: Part::RibbonTab(tab.alias.clone()),
            title: tab.title.clone(),
            kind: kind_of(before.is_some()),
            positional: false,
            props: vec![
                prop(
                    "prop-title",
                    before.map(|t| t.title.clone()),
                    tab.title.clone(),
                ),
                prop(
                    "manage-entries",
                    before.map(|t| t.panels.len().to_string()),
                    tab.panels.len().to_string(),
                ),
            ],
        });
    }
    for panel in &user.ribbon_panels {
        let before = base.ribbon_panel(&panel.alias);
        if before == Some(panel) {
            continue;
        }
        out.push(Change {
            part: Part::RibbonPanel(panel.alias.clone()),
            title: panel.title.clone(),
            kind: kind_of(before.is_some()),
            positional: false,
            props: vec![
                prop(
                    "prop-title",
                    before.map(|p| p.title.clone()),
                    panel.title.clone(),
                ),
                prop(
                    "prop-rows",
                    before.map(|p| p.rows.len().to_string()),
                    panel.rows.len().to_string(),
                ),
            ],
        });
    }
}

/// The toolboxes of the main file the user added, renamed, reordered or
/// removed.
fn toolbox_changes(cui: &Cui, out: &mut Vec<Change>) {
    let below = cui.below_user();
    for toolbox in &cui.user().toolboxes {
        let was = if toolbox.was.is_empty() {
            &toolbox.name
        } else {
            &toolbox.was
        };
        let before = below.toolbox(was);
        let order = |names: &[String]| names.join(", ");
        out.push(Change {
            part: Part::Toolbox(toolbox.name.clone()),
            title: toolbox.name.clone(),
            kind: kind_of(before.is_some()),
            positional: false,
            props: vec![
                prop(
                    "prop-name",
                    before.map(|t| t.name.clone()),
                    if toolbox.deleted {
                        String::new()
                    } else {
                        toolbox.name.clone()
                    },
                ),
                prop(
                    "prop-order",
                    before.map(|t| order(&t.order)),
                    order(&toolbox.order),
                ),
            ],
        });
    }
}

/// The commands of the Command List.
fn command_changes(cui: &Cui, out: &mut Vec<Change>) {
    let user = cui.user();
    for command in &user.commands {
        let before = cui
            .base_commands()
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(&command.id));
        if before == Some(command) {
            continue;
        }
        out.push(Change {
            part: Part::Command(command.id.clone()),
            title: super::command::plain_name(&command.name),
            kind: kind_of(before.is_some()),
            positional: false,
            props: vec![
                prop(
                    "prop-name",
                    before.map(|c| c.name.clone()),
                    command.name.clone(),
                ),
                prop(
                    "prop-command",
                    before.map(|c| c.macro_.clone()),
                    command.macro_.clone(),
                ),
                prop(
                    "prop-help",
                    before.map(|c| c.help.clone()),
                    command.help.clone(),
                ),
            ],
        });
    }
}

/// Take the user's change to `part` back out of the user's file: the
/// element is as the main and partial files have it again (or gone, when
/// it was the user's own). A loaded file is not in the user's file: its
/// caller unloads it.
pub fn revert(user: &mut CuiFile, part: &Part) {
    let same = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    match part {
        Part::MainFile | Part::Partial(_) => {}
        Part::Workspace(name) => user.workspaces.retain(|w| !same(&w.name, name)),
        Part::SwitchList => user.workspace_list = None,
        Part::Toolbar(alias) => user.toolbars.retain(|t| !same(&t.alias, alias)),
        Part::Menu(alias) => user.menus.retain(|m| !same(&m.alias, alias)),
        Part::ShortcutMenu(alias) => user.shortcut_menus.retain(|m| !same(&m.alias, alias)),
        Part::RibbonTab(alias) => user.ribbon_tabs.retain(|t| !same(&t.alias, alias)),
        Part::RibbonPanel(alias) => user.ribbon_panels.retain(|p| !same(&p.alias, alias)),
        Part::Qat => user.qat = None,
        Part::Command(id) => user.commands.retain(|c| !same(&c.id, id)),
        Part::Toolbox(name) => user.toolboxes.retain(|t| !same(&t.name, name)),
    }
}

/// A property's shown name.
pub fn prop_label(name: &str) -> String {
    match name {
        "prop-name" => crate::tr!("cui", "prop-name"),
        "prop-title" => crate::tr!("cui", "prop-title"),
        "prop-position" => crate::tr!("cui", "prop-position"),
        "prop-display" => crate::tr!("cui", "prop-display"),
        "prop-rows" => crate::tr!("cui", "prop-rows"),
        "prop-x" => crate::tr!("cui", "prop-x"),
        "prop-y" => crate::tr!("cui", "prop-y"),
        "prop-command" => crate::tr!("cui", "prop-command"),
        "prop-help" => crate::tr!("cui", "prop-help"),
        "ws-toolbars" => crate::tr!("cui", "ws-toolbars"),
        _ => crate::tr!("cui", "manage-entries"),
    }
}

fn kind_of(was_there: bool) -> Kind {
    if was_there {
        Kind::Modified
    } else {
        Kind::Added
    }
}

fn prop(name: &'static str, before: Option<String>, now: String) -> Prop {
    Prop { name, before, now }
}

fn group_title(file: &CuiFile) -> String {
    if file.group.trim().is_empty() {
        "OCS".to_string()
    } else {
        file.group.clone()
    }
}

/// The toolbar is as before but for where it starts out.
fn only_moved(before: &Toolbar, now: &Toolbar) -> bool {
    let placed = |t: &Toolbar| Toolbar {
        pos: Default::default(),
        rows: 1,
        x: 0.0,
        y: 0.0,
        ..t.clone()
    };
    placed(before) == placed(now)
}

fn toolbar_props(before: Option<&Toolbar>, now: &Toolbar) -> Vec<Prop> {
    let pos = |t: &Toolbar| t.pos.key().to_string();
    vec![
        prop(
            "prop-title",
            before.map(|t| t.title.clone()),
            now.title.clone(),
        ),
        prop("prop-position", before.map(pos), pos(now)),
        prop(
            "prop-display",
            before.map(|t| t.display.to_string()),
            now.display.to_string(),
        ),
        prop(
            "prop-rows",
            before.map(|t| t.rows.to_string()),
            now.rows.to_string(),
        ),
        prop("prop-x", before.map(|t| t.x.to_string()), now.x.to_string()),
        prop("prop-y", before.map(|t| t.y.to_string()), now.y.to_string()),
        prop(
            "manage-entries",
            before.map(|t| t.items.len().to_string()),
            now.items.len().to_string(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::cui::{main_cui, CuiFile, Toolbar};

    fn shipped_toolbar() -> Toolbar {
        main_cui()
            .toolbars
            .first()
            .cloned()
            .expect("a shipped toolbar")
    }

    /// A toolbar of the user's is added; a shipped one changed is modified,
    /// only moved when just its place changed; reverting takes it out.
    #[test]
    fn the_user_changes_are_listed_and_go_back_one_by_one() {
        let mut moved = shipped_toolbar();
        moved.x += 40.0;
        let mut renamed = main_cui().toolbars[1].clone();
        renamed.title = "Renamed".into();
        let own = Toolbar {
            alias: "MyOwn".into(),
            title: "My own".into(),
            ..Toolbar::default()
        };
        let user = CuiFile {
            toolbars: vec![moved.clone(), renamed.clone(), own],
            ..CuiFile::default()
        };
        let cui = Cui::new(main_cui().clone(), Vec::new(), user.clone());
        let list = changes(&cui);
        let find = |alias: &str| {
            list.iter()
                .find(|c| c.part == Part::Toolbar(alias.into()))
                .unwrap_or_else(|| panic!("{alias} listed"))
        };
        assert_eq!(find("MyOwn").kind, Kind::Added);
        assert_eq!(find(&renamed.alias).kind, Kind::Modified);
        assert!(!find(&renamed.alias).positional);
        assert!(find(&moved.alias).positional);
        assert!(find(&renamed.alias)
            .props
            .iter()
            .any(|p| p.name == "prop-title" && p.changed()));

        let mut back = user;
        revert(&mut back, &Part::Toolbar("MyOwn".into()));
        revert(&mut back, &Part::Toolbar(renamed.alias.clone()));
        let cui = Cui::new(main_cui().clone(), Vec::new(), back);
        let list = changes(&cui);
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].part, Part::Toolbar(moved.alias));
    }

    /// Nothing changed: nothing listed.
    #[test]
    fn the_shipped_file_alone_lists_nothing() {
        assert!(changes(&Cui::shipped()).is_empty());
    }
}
