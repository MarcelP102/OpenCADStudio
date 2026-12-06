//! The window's tree: the customization group, the tab's nodes under it,
//! and under Toolbars every toolbar with its items, under Menus every menu.
//! A right-click on a row picks it and opens what can be done there.

use iced::widget::column;
use iced::Element;

use super::{msg, Ctx, Drag, Msg, Node, TreeTarget};
use crate::ui::cui::{ControlKind, CuiFile, Toolbar, ToolbarItem};
use crate::ui::kit::tree_row;
use crate::ui::message::Message;

/// An item's line in the tree.
pub fn item_label(cui: &CuiFile, item: &ToolbarItem) -> String {
    match item {
        ToolbarItem::Tool(tool) => crate::ui::toolbars::button::title(&tool.title),
        ToolbarItem::Flyout(flyout) => {
            let target = cui.toolbar(&flyout.target).map_or_else(
                || flyout.target.clone(),
                |t| crate::t!(&t.title).into_owned(),
            );
            crate::tr!("cui", "item-flyout", target = target)
        }
        ToolbarItem::Separator => "———".to_string(),
        ToolbarItem::Control(kind) => crate::tr!("cui", "item-control", kind = control_name(*kind)),
    }
}

/// A control's name.
pub fn control_name(kind: ControlKind) -> String {
    let key = match kind {
        ControlKind::Layer => "Layer",
        ControlKind::Color => "Color",
        ControlKind::Linetype => "Linetype",
        ControlKind::Lineweight => "Lineweight",
        ControlKind::PlotStyle => return crate::tr!("toolbar", "control-plot-style"),
        ControlKind::TextStyle => "Text Style",
        ControlKind::DimStyle => "Dimension Style",
        ControlKind::TableStyle => "Table Style",
        ControlKind::MleaderStyle => "Multileader Style",
        ControlKind::VisualStyle => return crate::tr!("toolbar", "control-visual-style"),
        ControlKind::NamedView => return crate::tr!("toolbar", "control-named-view"),
        ControlKind::Ucs => return crate::tr!("toolbar", "control-ucs"),
        ControlKind::Workspace => return crate::tr!("toolbar", "control-workspace"),
        ControlKind::ViewportScale => return crate::tr!("toolbar", "control-viewport-scale"),
        ControlKind::UndoList => "Undo",
        ControlKind::RedoList => "Redo",
        ControlKind::SwitchWindows => return crate::tr!("ribbon-menu", "switch-windows"),
        ControlKind::UserInterface => return crate::tr!("ribbon-menu", "user-interface"),
        ControlKind::DimLayer => "Dimension Layer",
        ControlKind::MleaderLayer => "Multileader Layer",
        ControlKind::CenterLayer => return crate::tr!("ribbon-menu", "center-layer"),
    };
    crate::t!(key).into_owned()
}

fn toolbar_rows<'a>(ctx: &Ctx<'a>, toolbar: &'a Toolbar, out: &mut Vec<Element<'a, Message>>) {
    let state = ctx.state;
    let alias = toolbar.alias.clone();
    let open = state.open.contains(&alias);
    let picked = state.toolbar.as_deref() == Some(alias.as_str());
    let edited = ctx
        .user
        .toolbar(&alias)
        .is_some()
        .then(|| crate::tr!("cui", "edited"));
    let mut title = crate::ui::toolbars::button::title(&toolbar.title);
    if let Some(edited) = edited {
        title = format!("{title}  ({edited})");
    }
    out.push(drop_target(
        ctx,
        tree_row(title)
            .depth(2)
            .fold(open, msg(Msg::Fold(alias.clone())))
            .selected(picked && state.item.is_none())
            .active(ctx.active)
            .on_press(msg(Msg::SelectToolbar(alias.clone())))
            .on_right_press(msg(Msg::TreeMenu(TreeTarget::Toolbar(alias.clone()))))
            .view(),
        TreeTarget::Toolbar(alias.clone()),
    ));
    if !open {
        return;
    }
    for (index, item) in toolbar.items.iter().enumerate() {
        // A flyout opens on its target toolbar's items: they are that
        // toolbar's own, so an edit there is an edit of the target (and of
        // every flyout that opens it).
        let target = match item {
            ToolbarItem::Flyout(flyout) => ctx.cui.toolbar(&flyout.target),
            _ => None,
        };
        let fold_key = flyout_fold_key(&alias, index);
        let row = tree_row(item_label(ctx.cui, item)).depth(3);
        let row = match target {
            Some(_) => row.fold(
                state.open.contains(&fold_key),
                msg(Msg::Fold(fold_key.clone())),
            ),
            None => row.caret_room(),
        };
        out.push(drop_target(
            ctx,
            row.icon(item_icon(ctx.cui, item))
                .selected(picked && state.item == Some(index))
                .active(ctx.active)
                .on_press(msg(Msg::SelectItem(alias.clone(), index)))
                .on_right_press(msg(Msg::TreeMenu(TreeTarget::ToolbarItem(
                    alias.clone(),
                    index,
                ))))
                .view(),
            TreeTarget::ToolbarItem(alias.clone(), index),
        ));
        if let Some(target) = target.filter(|_| state.open.contains(&fold_key)) {
            flyout_rows(ctx, target, out);
        }
    }
}

/// The key a flyout's fold is kept under in `State::open`, beside the
/// toolbars' aliases.
pub fn flyout_fold_key(alias: &str, index: usize) -> String {
    format!("{alias}\u{1f}{index}")
}

/// The items of `target`, a flyout's toolbar, one level deeper under the
/// flyout. A flyout among them shows as a row of its own (not opened
/// again, so a flyout that points back cannot nest without end).
fn flyout_rows<'a>(ctx: &Ctx<'a>, target: &'a Toolbar, out: &mut Vec<Element<'a, Message>>) {
    let state = ctx.state;
    let alias = &target.alias;
    let picked = state.toolbar.as_deref() == Some(alias.as_str());
    for (index, item) in target.items.iter().enumerate() {
        out.push(drop_target(
            ctx,
            tree_row(item_label(ctx.cui, item))
                .depth(4)
                .caret_room()
                .icon(item_icon(ctx.cui, item))
                .selected(picked && state.item == Some(index))
                .active(ctx.active)
                .on_press(msg(Msg::SelectItem(alias.clone(), index)))
                .on_right_press(msg(Msg::TreeMenu(TreeTarget::ToolbarItem(
                    alias.clone(),
                    index,
                ))))
                .view(),
            TreeTarget::ToolbarItem(alias.clone(), index),
        ));
    }
}

/// While a tool or a row is dragged, a row takes it when it is let go
/// there. Always wrapped, so the row keeps its state as a drag starts.
pub(super) fn drop_target<'a>(
    ctx: &Ctx<'a>,
    row: Element<'a, Message>,
    target: TreeTarget,
) -> Element<'a, Message> {
    let area = iced::widget::mouse_area(row);
    let Some(drag) = &ctx.state.drag else {
        return area.into();
    };
    // The row a drag was taken from shows the plain pointer.
    let own = matches!(drag, Drag::Row(from) if *from == target);
    let area = area.on_release(msg(Msg::DropOn(target)));
    if own {
        area.into()
    } else {
        area.interaction(iced::mouse::Interaction::Grabbing).into()
    }
}

/// An item's picture in the tree: a tool's icon, a flyout's face (its own
/// picture, else its toolbar's first tool), else a blank.
fn item_icon<'a>(cui: &CuiFile, item: &ToolbarItem) -> Element<'a, Message> {
    use crate::ui::toolbars::button::{flyout_face, tool_picture};
    let km = crate::ui::style::kit_metrics::ROW_ICON;
    let picture = match item {
        ToolbarItem::Tool(tool) => Some(tool_picture(tool, None)),
        ToolbarItem::Flyout(flyout) => flyout_face(cui, flyout, &Default::default())
            .map(|tool| tool_picture(tool, flyout.own_icon.as_ref())),
        _ => None,
    };
    match picture {
        Some(bytes) => crate::ui::icons::tool(bytes, km),
        None => iced::widget::Space::new().width(km).height(km).into(),
    }
}

/// The group at the tree's root: the main file's group name.
pub fn group_name(cui: &CuiFile) -> String {
    if cui.group.trim().is_empty() {
        "OCS".to_string()
    } else {
        cui.group.clone()
    }
}

pub fn view<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let mut rows: Vec<Element<'a, Message>> = vec![tree_row(group_name(ctx.main))
        .on_right_press(msg(Msg::TreeMenu(TreeTarget::Group)))
        .view()];
    for &node in ctx.state.node.tab().nodes() {
        rows.push(
            tree_row(node.label())
                .depth(1)
                .selected(
                    ctx.state.node == node
                        && ctx.state.toolbar.is_none()
                        && ctx.state.menu.is_none()
                        && ctx.state.ribbon_pick.is_none(),
                )
                .active(ctx.active)
                .on_press(msg(Msg::Node(node)))
                .on_right_press(msg(Msg::TreeMenu(TreeTarget::Group)))
                .view(),
        );
        // The Ribbon tab shows its tabs and its panels at once: a panel is
        // dragged onto a tab.
        if ctx.state.node != node && node.tab() != super::Tab::Ribbon {
            continue;
        }
        match node {
            Node::Toolbars => {
                for toolbar in &ctx.cui.toolbars {
                    toolbar_rows(ctx, toolbar, &mut rows);
                }
            }
            Node::Menus => {
                for menu in &ctx.cui.menus {
                    menu_rows(ctx, &menu.alias, menu, Vec::new(), 2, &mut rows);
                }
            }
            Node::Qat => {
                let items = ctx
                    .cui
                    .qat
                    .as_ref()
                    .map(|q| q.items.as_slice())
                    .unwrap_or_default();
                for (index, item) in items.iter().enumerate() {
                    rows.push(drop_target(
                        ctx,
                        tree_row(item_label(ctx.cui, item))
                            .depth(2)
                            .caret_room()
                            .icon(item_icon(ctx.cui, item))
                            .selected(ctx.state.qat_item == Some(index))
                            .active(ctx.active)
                            .on_press(msg(Msg::SelectQat(index)))
                            .on_right_press(msg(Msg::TreeMenu(TreeTarget::QatItem(index))))
                            .view(),
                        TreeTarget::QatItem(index),
                    ));
                }
            }
            Node::Workspaces => {
                for workspace in &ctx.cui.workspaces {
                    let mut label = crate::ui::cui::workspace_title(&workspace.name);
                    if workspace.name.eq_ignore_ascii_case(&ctx.current_workspace) {
                        label = format!("{label}  ({})", crate::tr!("cui", "current"));
                    }
                    rows.push(
                        tree_row(label)
                            .depth(2)
                            .selected(
                                ctx.state.workspace.as_deref() == Some(workspace.name.as_str()),
                            )
                            .active(ctx.active)
                            .on_press(msg(Msg::SelectWorkspace(workspace.name.clone())))
                            .view(),
                    );
                }
            }
            Node::ContextMenu => {
                let entries = crate::ui::cui::edit::context_entries(ctx.cui);
                for (index, entry) in entries.iter().enumerate() {
                    rows.push(drop_target(
                        ctx,
                        context_row(ctx, entry)
                            .depth(2)
                            .caret_room()
                            .selected(ctx.state.context_item == Some(index))
                            .on_press(msg(Msg::SelectContext(index)))
                            .on_right_press(msg(Msg::TreeMenu(TreeTarget::ContextItem(index))))
                            .view(),
                        TreeTarget::ContextItem(index),
                    ));
                }
            }
            Node::RibbonTabs | Node::RibbonPanels => {
                super::ribbon::tree_rows(ctx, node, &mut rows);
            }
        }
    }
    column(rows).into()
}

/// The label of a right-click menu row that comes with OCS.
pub fn context_label<'b>(ctx: &'b Ctx<'_>, key: &'b str) -> &'b str {
    ctx.context_rows
        .iter()
        .find(|(known, _)| known == key)
        .map_or(key, |(_, label)| label.as_str())
}

/// A right-click menu entry's row: its title and picture.
fn context_row<'a>(
    ctx: &Ctx<'a>,
    entry: &crate::ui::popup::context_menu::ContextEntry,
) -> crate::ui::kit::TreeRow<'a> {
    use crate::ui::popup::context_menu::ContextEntry;
    let picture = |command: &str| {
        crate::modules::registry::command_icon(command.split_whitespace().next().unwrap_or(""))
    };
    match entry {
        ContextEntry::Separator => tree_row("———"),
        ContextEntry::Row(key) => {
            let row = tree_row(crate::ui::menu_bar::shown_title(context_label(ctx, key)));
            match picture(key) {
                Some(bytes) => row.icon(crate::ui::icons::tool(
                    bytes,
                    crate::ui::style::kit_metrics::ROW_ICON,
                )),
                None => row,
            }
        }
        ContextEntry::Command(title, command) => tree_row(crate::ui::menu_bar::shown_title(title))
            .icon(crate::ui::icons::tool(
                picture(command).unwrap_or_else(crate::ui::toolbars::button::placeholder_icon),
                crate::ui::style::kit_metrics::ROW_ICON,
            )),
    }
}

/// A menu's (or submenu's) row and, folded open, its entries.
fn menu_rows<'a>(
    ctx: &Ctx<'a>,
    top: &str,
    menu: &'a crate::ui::cui::Menu,
    path: Vec<usize>,
    depth: u16,
    out: &mut Vec<Element<'a, Message>>,
) {
    use crate::ui::cui::MenuItem;
    let key = format!(
        "{top}/{}",
        path.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join("/")
    );
    let open = ctx.state.open_menus.contains(&key);
    let picked = ctx
        .state
        .menu
        .as_ref()
        .is_some_and(|(t, p)| t == top && *p == path);
    let mut title = crate::ui::menu_bar::shown_title(&menu.title);
    if path.is_empty() && ctx.user.menu(top).is_some() {
        title = format!("{title}  ({})", crate::tr!("cui", "edited"));
    }
    out.push(drop_target(
        ctx,
        tree_row(title)
            .depth(depth)
            .fold(open, msg(Msg::FoldMenu(key)))
            .muted(!menu.generated.is_empty())
            .selected(picked)
            .active(ctx.active)
            .on_press(msg(Msg::SelectMenu((top.to_string(), path.clone()))))
            .on_right_press(msg(Msg::TreeMenu(TreeTarget::Menu((
                top.to_string(),
                path.clone(),
            )))))
            .view(),
        TreeTarget::Menu((top.to_string(), path.clone())),
    ));
    if !open {
        return;
    }
    for (index, entry) in menu.items.iter().enumerate() {
        let mut child = path.clone();
        child.push(index);
        match entry {
            MenuItem::Sub(sub) => menu_rows(ctx, top, sub, child, depth + 1, out),
            MenuItem::Item(tool) => out.push(drop_target(
                ctx,
                tree_row(crate::ui::menu_bar::shown_title(&tool.title))
                    .depth(depth + 1)
                    .caret_room()
                    .icon(crate::ui::icons::tool(
                        crate::ui::toolbars::button::tool_picture(tool, None),
                        crate::ui::style::kit_metrics::ROW_ICON,
                    ))
                    .on_right_press(msg(Msg::TreeMenu(TreeTarget::Menu((
                        top.to_string(),
                        child.clone(),
                    )))))
                    .selected(
                        ctx.state
                            .menu
                            .as_ref()
                            .is_some_and(|(t, p)| t == top && *p == child),
                    )
                    .active(ctx.active)
                    .on_press(msg(Msg::SelectMenu((top.to_string(), child.clone()))))
                    .view(),
                TreeTarget::Menu((top.to_string(), child)),
            )),
            MenuItem::Separator => out.push(drop_target(
                ctx,
                tree_row("———")
                    .depth(depth + 1)
                    .caret_room()
                    .on_right_press(msg(Msg::TreeMenu(TreeTarget::Menu((
                        top.to_string(),
                        child.clone(),
                    )))))
                    .selected(
                        ctx.state
                            .menu
                            .as_ref()
                            .is_some_and(|(t, p)| t == top && *p == child),
                    )
                    .active(ctx.active)
                    .on_press(msg(Msg::SelectMenu((top.to_string(), child.clone()))))
                    .view(),
                TreeTarget::Menu((top.to_string(), child)),
            )),
        }
    }
}
