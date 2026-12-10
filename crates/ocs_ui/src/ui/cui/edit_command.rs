//! Edits of the command list: a command changed (for every place that uses
//! it), reverted, made new or deleted with its places. The user's file
//! keeps a command of its own, or its override of a shipped or partial
//! one under the same id.

use super::command::{for_each_tool, CommandDef};
use super::edit::EditError;
use super::ribbon::{PanelItem, PanelRow};
use super::{CuiFile, MenuItem, ToolbarItem};

/// Whether `id` names a command of the shipped or a partial file.
pub fn is_shipped(base: &[CommandDef], id: &str) -> bool {
    base.iter().any(|c| c.id.eq_ignore_ascii_case(id))
}

/// Whether the user's file changes the shipped or partial command `id`.
pub fn is_edited(user: &CuiFile, base: &[CommandDef], id: &str) -> bool {
    is_shipped(base, id) && user.command(id).is_some()
}

/// Change command `id` with `change`: the user's own, or the user's
/// override of the one in effect.
pub fn set_command(
    user: &mut CuiFile,
    resolved: &CuiFile,
    id: &str,
    change: impl FnOnce(&mut CommandDef),
) -> Result<(), EditError> {
    let mut command = resolved.command(id).cloned().ok_or(EditError::Missing)?;
    change(&mut command);
    command.id = id.to_string();
    match user
        .commands
        .iter_mut()
        .find(|c| c.id.eq_ignore_ascii_case(id))
    {
        Some(slot) => *slot = command,
        None => user.commands.push(command),
    }
    Ok(())
}

/// Drop the user's override of the shipped or partial command `id`.
/// Answers whether there was one.
pub fn revert_command(user: &mut CuiFile, base: &[CommandDef], id: &str) -> bool {
    if !is_shipped(base, id) {
        return false;
    }
    let before = user.commands.len();
    user.commands.retain(|c| !c.id.eq_ignore_ascii_case(id));
    user.commands.len() != before
}

/// A new command of the user's, "New Command" without a macro yet, filed
/// under command group `group` (empty: under none): its id.
pub fn new_command(user: &mut CuiFile, resolved: &CuiFile, group: &str) -> String {
    let id = super::ids::new_command_id("new command", |id| {
        resolved.command(id).is_some() || user.command(id).is_some()
    });
    user.commands.push(CommandDef {
        id: id.clone(),
        name: crate::tr!("cui", "new-command-name"),
        group: group.trim().to_string(),
        ..CommandDef::default()
    });
    id
}

/// Delete the user's command `id` and every place that uses it: the
/// toolbars, menus, Quick Access Toolbar and ribbon panels holding one are
/// taken into the user's file without it. A shipped or partial command is
/// not deleted ([`EditError::Shipped`]).
pub fn delete_command(
    user: &mut CuiFile,
    resolved: &CuiFile,
    base: &[CommandDef],
    id: &str,
) -> Result<(), EditError> {
    if is_shipped(base, id) {
        return Err(EditError::Shipped);
    }
    if resolved.command(id).is_none() {
        return Err(EditError::Missing);
    }
    let uses =
        |item: &ToolbarItem| matches!(item, ToolbarItem::Tool(t) if t.cmd.eq_ignore_ascii_case(id));
    for toolbar in &resolved.toolbars {
        if toolbar.items.iter().any(uses) {
            let mut copy = toolbar.clone();
            copy.items.retain(|item| !uses(item));
            put(&mut user.toolbars, copy, |t| &t.alias);
        }
    }
    if let Some(qat) = &resolved.qat {
        if qat.items.iter().any(uses) {
            let mut copy = qat.clone();
            copy.items.retain(|item| !uses(item));
            user.qat = Some(copy);
        }
    }
    fn drop_from_menu(items: &mut Vec<MenuItem>, id: &str) -> bool {
        let before = items.len();
        items.retain(|item| !matches!(item, MenuItem::Item(t) if t.cmd.eq_ignore_ascii_case(id)));
        let mut changed = items.len() != before;
        for item in items {
            if let MenuItem::Sub(sub) = item {
                changed |= drop_from_menu(&mut sub.items, id);
            }
        }
        changed
    }
    for menu in &resolved.menus {
        let mut copy = menu.clone();
        if drop_from_menu(&mut copy.items, id) {
            put(&mut user.menus, copy, |m| &m.alias);
        }
    }
    for menu in &resolved.shortcut_menus {
        let mut copy = menu.clone();
        if drop_from_menu(&mut copy.items, id) {
            put(&mut user.shortcut_menus, copy, |m| &m.alias);
        }
    }
    fn drop_from_rows(rows: &mut [PanelRow], id: &str) -> bool {
        let mut changed = false;
        for row in rows {
            let before = row.items.len();
            row.items.retain(|item| {
                !matches!(item, PanelItem::Button { tool, .. } if tool.cmd.eq_ignore_ascii_case(id))
            });
            changed |= row.items.len() != before;
            for item in &mut row.items {
                match item {
                    PanelItem::Split(split) => {
                        let entries = split.entries();
                        let kept: Vec<_> = entries
                            .iter()
                            .filter(|e| {
                                !matches!(e, super::ribbon::SplitEntry::Tool(t) if t.cmd.eq_ignore_ascii_case(id))
                            })
                            .cloned()
                            .collect();
                        if kept.len() != entries.len() {
                            split.set_entries(kept);
                            changed = true;
                        }
                    }
                    PanelItem::SubPanel(sub) => changed |= drop_from_rows(sub, id),
                    _ => {}
                }
            }
        }
        changed
    }
    for panel in &resolved.ribbon_panels {
        let mut copy = panel.clone();
        if drop_from_rows(&mut copy.rows, id) {
            put(&mut user.ribbon_panels, copy, |p| &p.alias);
        }
    }
    user.commands.retain(|c| !c.id.eq_ignore_ascii_case(id));
    // A place of the user's own file that still names it (not in effect,
    // so not seen above) goes too.
    let mut stray = false;
    for_each_tool(user, &mut |tool| stray |= tool.cmd.eq_ignore_ascii_case(id));
    if stray {
        user.toolbars
            .iter_mut()
            .for_each(|t| t.items.retain(|i| !uses(i)));
        for menu in user.menus.iter_mut().chain(user.shortcut_menus.iter_mut()) {
            drop_from_menu(&mut menu.items, id);
        }
    }
    Ok(())
}

/// Replace the entry with `key`'s alias, or add it.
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
