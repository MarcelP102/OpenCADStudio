//! The tree's right-click menus: on the group, load or
//! start a partial file and add a toolbar or menu; on a toolbar or a menu,
//! add what goes in it; on an item, add after it, move it, delete it.

use super::{msg, Ctx, Dialog, Msg, Node, TitleFor, ToolDraft, TreeTarget};
use crate::ui::kit::menu::Item;

fn add_tool() -> Msg {
    Msg::Dialog(Some(Dialog::Tool {
        create: false,
        picked: None,
        toolbox: String::new(),
        draft: ToolDraft::default(),
    }))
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
        // The Available tools' rows (see `tools`).
        TreeTarget::FileGroup(group) => {
            let mut out = vec![
                item!("load-partial", Msg::LoadPartial),
                item!("new-partial", Msg::NewPartial),
            ];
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
        TreeTarget::Group => {
            let mut out = partial_items();
            match ctx.state.node {
                Node::Toolbars => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-toolbar", title_dialog(TitleFor::Toolbar(None))));
                }
                Node::Menus => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-menu", title_dialog(TitleFor::Menu(None))));
                }
                Node::Qat => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-tool", add_tool()));
                    out.push(item!("append-control", Msg::AppendControl));
                    out.push(item!("append-separator", Msg::AppendSeparator));
                }
                Node::ShortcutMenus => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-context-menu", append_context_menu(None)));
                }
                _ => {}
            }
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
                item!("load-partial", Msg::LoadPartial),
                item!("new-partial", Msg::NewPartial),
            ];
            let into = Some(group.clone());
            match ctx.state.node {
                Node::Toolbars => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-toolbar", title_dialog(TitleFor::Toolbar(into))));
                }
                Node::Menus => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-menu", title_dialog(TitleFor::Menu(into))));
                }
                Node::ShortcutMenus => {
                    out.push(Item::Separator);
                    out.push(item!(dialog "append-context-menu", append_context_menu(into)));
                }
                _ => {}
            }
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
        | TreeTarget::WsItem(..) => Vec::new(),
    }
}
