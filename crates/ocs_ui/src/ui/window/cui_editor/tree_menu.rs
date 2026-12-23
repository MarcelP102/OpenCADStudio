//! The tree's right-click menus: on the group, load or
//! start a partial file and add a toolbar or menu; on a toolbar or a menu,
//! add what goes in it; on an item, add after it, move it, delete it.

use super::{msg, Ctx, Dialog, Msg, Node, TitleFor, TreeTarget};
use crate::ui::kit::menu::Item;
use crate::ui::message::Message;

fn add_tool() -> Msg {
    Msg::Dialog(Some(super::workspaces::tool_dialog()))
}

/// "Append context menu…" into the user's file or partial file `file`.
fn append_context_menu(file: Option<String>) -> Msg {
    Msg::Dialog(Some(Dialog::ContextMenu(Box::new(
        super::context_menu::CtxDraft::new(file),
    ))))
}

fn title_dialog(kind: TitleFor) -> Msg {
    Msg::Dialog(Some(Dialog::Title(kind, String::new())))
}

/// A row labelled by a `cui` key; `dialog` adds the "…" of a row that
/// opens a dialog.
macro_rules! item {
    ($key:literal, $m:expr) => {
        Item::new(crate::tr!("cui", $key), msg($m))
    };
    (dialog $key:literal, $m:expr) => {
        Item::new(format!("{}…", crate::tr!("cui", $key)), msg($m))
    };
}

/// The rows that add `m` before the picked item.
fn before(m: Msg) -> Msg {
    Msg::InsertBefore(Box::new(m))
}

/// The rows that move and delete an item.
fn edits(out: &mut Vec<Item>, can_move: bool) {
    out.push(Item::Separator);
    if can_move {
        out.push(item!("move-up", Msg::Move(true)));
        out.push(item!("move-down", Msg::Move(false)));
    }
    out.push(item!("delete", Msg::Delete));
}

/// Load partial… and New partial…, the main-file row's first items.
fn partial_items() -> Vec<Item> {
    vec![
        item!("load-partial", Msg::LoadPartial),
        item!("new-partial", Msg::NewPartial),
    ]
}

/// The right-click menu of a row of the Command List: a file, a toolbox
/// or a tool.
fn tools_items(ctx: &Ctx<'_>, target: &TreeTarget) -> Vec<Item> {
    match target {
        TreeTarget::FileGroup(group) => {
            let mut out = partial_items();
            if let Some(group) = group {
                out.push(Item::new(
                    crate::tr!("cui", "unload-group", group = group.clone()),
                    msg(Msg::UnloadPartial(group.clone())),
                ));
            }
            out.push(Item::Separator);
            out.push(item!(dialog "append-toolbox", Msg::AppendToolbox(group.clone())));
            out
        }
        TreeTarget::Toolbox(name) => vec![
            item!(dialog "append-tool", Msg::NewToolIn(name.clone(), None)),
            Item::Separator,
            item!("delete", Msg::DeleteToolbox(name.clone())),
        ],
        TreeTarget::Tool(id) => {
            let mut out = Vec::new();
            if let Some(command) = ctx.cui.command(id) {
                let at = ctx
                    .cui
                    .toolbox_tools(&command.group)
                    .iter()
                    .position(|c| c.id.eq_ignore_ascii_case(id));
                out.push(item!(dialog "insert-tool", Msg::NewToolIn(command.group.clone(), at)));
                out.push(Item::Separator);
            }
            out.push(item!("delete", Msg::DeleteTool(id.clone())));
            out
        }
        _ => Vec::new(),
    }
}

/// What a file's row appends on the page shown: a toolbar, a menu, a
/// right-click menu, or (the main file's) a Quick Access Toolbar entry;
/// `into` names a partial file.
fn append_items(ctx: &Ctx<'_>, into: Option<String>, out: &mut Vec<Item>) {
    match ctx.state.node {
        Node::Toolbars => {
            out.push(Item::Separator);
            out.push(item!(dialog "append-toolbar", title_dialog(TitleFor::Toolbar(into))));
        }
        Node::Menus => {
            out.push(Item::Separator);
            out.push(item!(dialog "append-menu", title_dialog(TitleFor::Menu(into))));
        }
        Node::Qat if into.is_none() => {
            out.push(Item::Separator);
            out.push(item!(dialog "append-tool", add_tool()));
            out.push(item!("append-control", Msg::AppendControl));
            out.push(item!("append-separator", Msg::AppendSeparator));
        }
        Node::ShortcutMenus => {
            out.push(Item::Separator);
            out.push(item!(dialog "append-context-menu", append_context_menu(into)));
        }
        _ => {}
    }
}

/// Whether row `target` has a right-click menu. Asked for every row, so
/// the menu itself is made only where it can be empty.
pub fn has_items(ctx: &Ctx<'_>, target: &TreeTarget) -> bool {
    match target {
        TreeTarget::WsSide(..) | TreeTarget::WsNode(..) | TreeTarget::WsItem(..) => {
            !items(ctx, target).is_empty()
        }
        _ => true,
    }
}

pub fn items(ctx: &Ctx<'_>, target: &TreeTarget) -> Vec<Item> {
    let page = super::ribbon::menu_items(ctx, target)
        .or_else(|| super::workspaces::menu_items(ctx, target));
    if let Some(items) = page {
        // Every page's main-file row loads or starts a partial file first.
        if !matches!(target, TreeTarget::Group | TreeTarget::WsRoot) {
            return items;
        }
        let mut out = partial_items();
        if !items.is_empty() {
            out.push(Item::Separator);
            out.extend(items);
        }
        return out;
    }
    match target {
        // The Command List's rows (see `tools`).
        TreeTarget::FileGroup(_) | TreeTarget::Toolbox(_) | TreeTarget::Tool(_) => {
            tools_items(ctx, target)
        }
        TreeTarget::Group => {
            let mut out = partial_items();
            append_items(ctx, None, &mut out);
            out
        }
        // A partial file: unload it, or load or start another.
        TreeTarget::Partial(group) => {
            let mut out = vec![
                Item::new(
                    crate::tr!("cui", "unload-group", group = group.clone()),
                    msg(Msg::UnloadPartial(group.clone())),
                ),
                Item::Separator,
            ];
            out.extend(partial_items());
            append_items(ctx, Some(group.clone()), &mut out);
            out
        }
        TreeTarget::Toolbar(alias) => {
            let shipped = ctx.below_user.toolbar(alias).is_some();
            let edited = ctx.user.toolbar(alias).is_some();
            let mut out = vec![
                item!(dialog "append-tool", add_tool()),
                item!("append-flyout", Msg::AppendFlyout),
                item!("append-control", Msg::AppendControl),
                item!("append-separator", Msg::AppendSeparator),
                Item::Separator,
            ];
            if shipped {
                out.push(item!("revert", Msg::Revert).enabled(edited));
            }
            out.push(item!("delete", Msg::Delete).enabled(!shipped));
            out
        }
        TreeTarget::ToolbarItem(..) | TreeTarget::QatItem(_) => {
            let mut out = vec![
                item!(dialog "append-tool", add_tool()),
                item!("append-control", Msg::AppendControl),
                item!("append-separator", Msg::AppendSeparator),
                Item::Separator,
                item!(dialog "insert-tool", before(add_tool())),
                item!("insert-control", before(Msg::AppendControl)),
                item!("insert-separator", before(Msg::AppendSeparator)),
            ];
            if matches!(target, TreeTarget::ToolbarItem(..)) {
                out.insert(5, item!("insert-flyout", before(Msg::AppendFlyout)));
                out.insert(1, item!("append-flyout", Msg::AppendFlyout));
            }
            edits(&mut out, true);
            out
        }
        TreeTarget::Menu((top, path)) => {
            // A right-click menu draws one level of submenus.
            let shortcut = ctx.cui.menu(top).is_none() && ctx.cui.shortcut_menu(top).is_some();
            let mut out = vec![item!(dialog "append-item", add_tool())];
            if !shortcut || path.is_empty() {
                out.push(item!(dialog "append-submenu", title_dialog(TitleFor::Submenu)));
            }
            out.push(item!("append-separator", Msg::AppendMenuSeparator));
            if path.is_empty() {
                let shipped = ctx.main.menu(top).is_some() || ctx.main.shortcut_menu(top).is_some();
                let edited = (ctx.user.menu(top).is_some()
                    || ctx.user.shortcut_menu(top).is_some())
                    && shipped;
                out.push(Item::Separator);
                out.push(item!("revert", Msg::Revert).enabled(edited));
                out.push(item!("delete", Msg::Delete));
            } else {
                out.push(Item::Separator);
                out.push(item!(dialog "insert-item", before(add_tool())));
                if !shortcut {
                    out.push(
                        item!(dialog "insert-submenu", before(title_dialog(TitleFor::Submenu))),
                    );
                }
                out.push(item!("insert-separator", before(Msg::AppendMenuSeparator)));
                edits(&mut out, true);
            }
            out
        }
        TreeTarget::RibbonTab(_)
        | TreeTarget::RibbonTabPanel(..)
        | TreeTarget::RibbonPanel(_)
        | TreeTarget::TabRule(_)
        | TreeTarget::TabRuleTab(..)
        | TreeTarget::PanelPart(..)
        | TreeTarget::WsRoot
        | TreeTarget::RibbonNode(..)
        | TreeTarget::WsEntry(_)
        | TreeTarget::WsNode(..)
        | TreeTarget::WsSide(..)
        | TreeTarget::WsItem(..) => Vec::new(),
    }
}

/// What the buttons above the tree do for the picked row: up, down and
/// delete, the right-click menu's own rows for that row, enabled as there,
/// so the bar and the menu always agree.
pub struct Actions {
    pub up: Option<Message>,
    pub down: Option<Message>,
    pub delete: Option<Message>,
}

/// The row picked in the page's tree, as its right-click menu knows it;
/// the main file's row while nothing is picked.
pub fn picked(ctx: &Ctx<'_>) -> TreeTarget {
    let state = ctx.state;
    let picked = match state.node {
        Node::Toolbars => match (&state.toolbar, state.item) {
            (Some(alias), Some(index)) => Some(TreeTarget::ToolbarItem(alias.clone(), index)),
            (Some(alias), None) => Some(TreeTarget::Toolbar(alias.clone())),
            _ => None,
        },
        Node::Menus | Node::ShortcutMenus => state.menu.clone().map(TreeTarget::Menu),
        Node::Qat => state.qat_item.map(TreeTarget::QatItem),
        Node::RibbonTabs | Node::RibbonPanels => state.ribbon_pick.clone(),
        Node::Workspaces => return state.ws_pick.clone().unwrap_or(TreeTarget::WsRoot),
        Node::Keyboard | Node::Aliases => None,
    };
    picked.unwrap_or(TreeTarget::Group)
}

/// The tree bar's actions for the picked row (see [`Actions`]).
pub fn actions(ctx: &Ctx<'_>) -> Actions {
    let target = picked(ctx);
    let menu = items(ctx, &target);
    // The menu row labelled by one of `keys`: its message, none when it is
    // greyed or missing.
    let find = |labels: Vec<String>| -> Option<Message> {
        menu.iter().find_map(|item| match item {
            Item::Action {
                label, on_press, ..
            } if labels.contains(label) => Some(on_press.as_deref().cloned()),
            _ => None,
        })?
    };
    Actions {
        up: find(vec![crate::tr!("cui", "move-up")]),
        down: find(vec![crate::tr!("cui", "move-down")]),
        delete: find(vec![
            crate::tr!("cui", "delete"),
            crate::tr!("cui", "remove"),
            crate::tr!("cui", "ws-delete"),
            crate::tr!("cui", "ws-remove"),
            crate::tr!("cui", "ws-delete-tool"),
            crate::tr!("cui", "remove-from-state"),
        ]),
    }
}

/// The menu + opens: what the picked row's right-click menu adds (new,
/// append and insert rows, a separator among them), or what the page adds
/// when that menu adds nothing.
pub fn add_items(ctx: &Ctx<'_>) -> Vec<Item> {
    // `new-partial` makes a file, not a part of one.
    let is_add = |key: &&&str| {
        let key = key.strip_prefix("ws-").unwrap_or(key);
        key != "new-partial"
            && ["add-", "append-", "insert-", "new-"]
                .iter()
                .any(|start| key.starts_with(start))
    };
    let adds: Vec<String> = ROW_KEYS
        .iter()
        .filter(is_add)
        .map(|key| crate::i18n::loader().get_attr("cui", key))
        .collect();
    // A label without the "…" of a row that opens a dialog.
    let bare = |label: &str| label.trim_end_matches('…').to_string();
    let target = picked(ctx);
    let mut out: Vec<Item> = items(ctx, &target)
        .into_iter()
        .filter(|item| match item {
            Item::Action { label, .. } => adds.contains(&bare(label)),
            _ => false,
        })
        .collect();
    if out.is_empty() {
        if let Some((tip, m)) = add_action(ctx, &target) {
            out.push(Item::new(tip, m));
        }
    }
    out
}

/// What + adds on the page shown: a workspace, a ribbon tab or panel (by
/// the folder the picked row is in), a toolbar, a Quick Access Toolbar
/// tool, a menu or a right-click menu.
fn add_action(ctx: &Ctx<'_>, target: &TreeTarget) -> Option<(String, Message)> {
    use super::ribbon::RibbonEdit;
    Some(match ctx.state.node {
        Node::Workspaces => (
            crate::tr!("cui", "ws-append-workspace"),
            msg(Msg::Dialog(Some(Dialog::Title(
                TitleFor::Workspace(None),
                String::new(),
            )))),
        ),
        Node::RibbonTabs | Node::RibbonPanels => {
            let panels = match target {
                TreeTarget::RibbonNode(node, _) => *node == Node::RibbonPanels,
                TreeTarget::RibbonPanel(_) | TreeTarget::PanelPart(..) => true,
                TreeTarget::TabRule(_) | TreeTarget::TabRuleTab(..) => true,
                _ => false,
            };
            let edit = match target {
                TreeTarget::RibbonNode(node, Some(group)) => {
                    RibbonEdit::NewIn(group.clone(), *node == Node::RibbonTabs)
                }
                _ if panels => RibbonEdit::NewPanel,
                _ => RibbonEdit::NewTab,
            };
            let tip = if panels {
                crate::tr!("cui", "new-panel")
            } else {
                crate::tr!("cui", "new-tab")
            };
            (tip, msg(Msg::Ribbon(edit)))
        }
        Node::Toolbars => (
            crate::tr!("cui", "append-toolbar"),
            msg(title_dialog(TitleFor::Toolbar(None))),
        ),
        Node::Qat => (crate::tr!("cui", "append-tool"), msg(add_tool())),
        Node::Menus => (
            crate::tr!("cui", "append-menu"),
            msg(title_dialog(TitleFor::Menu(None))),
        ),
        Node::ShortcutMenus => (
            crate::tr!("cui", "append-context-menu"),
            msg(append_context_menu(None)),
        ),
        Node::Keyboard | Node::Aliases => return None,
    })
}

/// The icon of a menu row labelled by `cui` key `key`: a plus on what adds,
/// arrows on the moves, a bin or a minus on what deletes or removes; none
/// where no icon says it plainly.
pub(super) fn icon_of(key: &str) -> Option<&'static [u8]> {
    use crate::ui::style::panel_look::art;
    Some(match key {
        "move-up" => art::UP,
        "move-down" => art::DOWN,
        "copy" | "duplicate" | "ws-insert-copy" => art::COPY,
        "revert" | "restore-main" => art::ROTATE,
        "load-main" | "load-partial" => art::FOLDER,
        "new-partial" => art::FILE,
        "save-main-as" => art::SAVE,
        "import-workspaces" => art::DOWNLOAD,
        "show-file" => art::EXTERNAL,
        "edit-panel" => art::EDIT,
        "add-panel" | "insert-panel" => art::PANELS,
        "delete" | "ws-delete" | "ws-delete-tool" => art::TRASH,
        "remove" | "ws-remove" | "remove-from-state" => art::MINUS,
        _ if ["new-", "append-", "insert-", "ws-append-", "ws-insert-"]
            .iter()
            .any(|head| key.starts_with(head)) =>
        {
            art::PLUS
        }
        _ => return None,
    })
}

/// Whether the row of `cui` key `key` destroys something.
fn is_danger(key: &str) -> bool {
    matches!(
        key,
        "delete" | "ws-delete" | "ws-delete-tool" | "remove" | "ws-remove" | "remove-from-state"
    )
}

/// Every `cui` key a tree menu row is labelled by, for [`decorate`].
const ROW_KEYS: &[&str] = &[
    "add-panel",
    "append-command",
    "append-context-menu",
    "append-control",
    "append-flyout",
    "append-item",
    "append-menu",
    "append-separator",
    "append-split",
    "append-submenu",
    "append-toggle",
    "append-tool",
    "append-toolbar",
    "append-toolbox",
    "copy",
    "delete",
    "duplicate",
    "edit-panel",
    "insert-control",
    "insert-flyout",
    "insert-item",
    "insert-panel",
    "insert-row",
    "insert-separator",
    "insert-submenu",
    "insert-tool",
    "load-partial",
    "move-down",
    "move-up",
    "new-panel",
    "new-partial",
    "new-row",
    "new-sub-panel",
    "new-tab",
    "remove",
    "remove-from-state",
    "revert",
    "ws-append-menu",
    "ws-append-separator",
    "ws-append-tab",
    "ws-append-tool",
    "ws-append-toolbar",
    "ws-append-workspace",
    "ws-delete",
    "ws-delete-tool",
    "ws-insert-copy",
    "ws-insert-menu",
    "ws-insert-separator",
    "ws-insert-tab",
    "ws-insert-tool",
    "ws-insert-toolbar",
    "ws-insert-workspace",
    "ws-remove",
];

/// A tree menu as it opens: each row with its icon, and the rows that
/// destroy something red and last, after a separator. Made only for the
/// open menu (it looks every label up).
pub fn decorate(items: Vec<Item>) -> Vec<Item> {
    let keys: Vec<(&str, String)> = ROW_KEYS
        .iter()
        .map(|key| (*key, crate::i18n::loader().get_attr("cui", key)))
        .collect();
    let key_of = |item: &Item| match item {
        Item::Action { label, .. } => {
            let bare = label.trim_end_matches('…');
            keys.iter()
                .find(|(_, text)| text == bare)
                .map(|(key, _)| *key)
        }
        _ => None,
    };
    let (mut out, mut last) = (Vec::new(), Vec::new());
    for item in items {
        let Some(key) = key_of(&item) else {
            out.push(item);
            continue;
        };
        let item = match icon_of(key) {
            Some(art) => item.icon(art),
            None => item,
        };
        if is_danger(key) {
            last.push(item.danger(true));
        } else {
            out.push(item);
        }
    }
    // No separator left at the end, or two in a row, by the move.
    out.dedup_by(|b, a| matches!((a, b), (Item::Separator, Item::Separator)));
    while matches!(out.last(), Some(Item::Separator)) {
        out.pop();
    }
    if !out.is_empty() && !last.is_empty() {
        out.push(Item::Separator);
    }
    out.extend(last);
    out
}
