//! The shipped customization file against the whole command registry: every
//! toolbar and Quick Access Toolbar button starts a command. (The menus may
//! list commands OCS does not have yet; the menu bar hides those.)

use crate::app::commands::{AppCommandMatch, AppCommandPrefix, AppCommandStart};
use crate::ui::cui::{main_cui, ToolbarItem};

/// Whether a command line starts something: a command registered by name,
/// an application command by name, prefix or test, a point modifier, or a
/// command the ribbon runs (some are dispatched by their module's family).
fn starts_something(line: &str) -> bool {
    let line = line.trim().trim_start_matches('\'');
    let upper = line.to_ascii_uppercase();
    let verb = upper.split([' ', ';']).next().unwrap_or_default();
    if crate::modules::registry::ribbon_commands().contains_key(&upper) {
        return true;
    }
    let known = crate::command::all_registered_command_names();
    known.iter().any(|name| name.eq_ignore_ascii_case(verb))
        || inventory::iter::<AppCommandStart>.into_iter().any(|start| {
            start
                .names
                .iter()
                .any(|name| name.eq_ignore_ascii_case(verb))
        })
        || inventory::iter::<AppCommandPrefix>
            .into_iter()
            .any(|start| upper.starts_with(&start.prefix.to_ascii_uppercase()))
        || inventory::iter::<AppCommandMatch>
            .into_iter()
            .any(|start| (start.matches)(&upper) || (start.matches)(verb))
        || crate::app::commands::is_point_modifier_token(verb)
}

#[test]
fn every_toolbar_button_starts_a_command() {
    let file = main_cui();
    let qat = file.qat.iter().flat_map(|qat| qat.items.iter());
    let items = file
        .toolbars
        .iter()
        .flat_map(|toolbar| toolbar.items.iter())
        .chain(qat);
    let mut unknown: Vec<&str> = items
        .filter_map(|item| match item {
            ToolbarItem::Tool(tool) if !starts_something(&tool.command) => {
                Some(tool.command.as_str())
            }
            _ => None,
        })
        .collect();
    unknown.sort_unstable();
    unknown.dedup();
    assert!(unknown.is_empty(), "no command starts: {unknown:#?}");
}
