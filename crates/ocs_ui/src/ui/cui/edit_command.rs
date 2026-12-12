//! Edits of the command list: a command changed (for every place that uses
//! it), reverted, made new or deleted (an unused one only). The user's file
//! keeps a command of its own, or its override of a shipped or partial
//! one under the same id.

use super::command::CommandDef;
use super::edit::EditError;
use super::CuiFile;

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

/// Delete the user's command `id`: refused while a place uses it
/// ([`EditError::InUse`], naming them) and for a shipped or partial one
/// ([`EditError::Shipped`]).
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
    let places = super::command::places_of(resolved, id);
    if !places.is_empty() {
        return Err(EditError::InUse(places));
    }
    user.commands.retain(|c| !c.id.eq_ignore_ascii_case(id));
    for toolbox in &mut user.toolboxes {
        toolbox.order.retain(|o| !o.eq_ignore_ascii_case(id));
    }
    Ok(())
}
