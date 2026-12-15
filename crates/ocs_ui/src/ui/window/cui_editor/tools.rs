//! The Command List (see [`list`]): the commands of each file, grouped by
//! their toolbox, and every registered command. A tool is dragged from
//! here into the tree on the left; a double-click adds it after the
//! picked row. The "Add tool" dialog lists the same toolboxes to pick
//! from ([`pick_rows`]).

use iced::widget::column;
use iced::Element;

use super::{msg, Ctx, Msg, ToolDraft, TreeTarget};
use crate::ui::cui::command::CommandDef;
use crate::ui::cui::{CuiFile, Tool, ToolbarItem};
use crate::ui::message::Message;
use crate::ui::style::kit_metrics as km;

/// The toolbox of the commands the search finds outside every toolbox.
pub const COMMANDS: &str = "\u{0}commands";

/// The files the toolboxes come from: the shipped file and the loaded
/// partial files, without the user's own changes.
pub fn sources(cui: &crate::ui::cui::merge::Cui) -> Vec<&CuiFile> {
    std::iter::once(cui.main()).chain(cui.partials()).collect()
}

/// The toolboxes: each toolbar's title and its tools, those that match
/// `search` (title or command, any case) when there is one.
pub fn toolboxes<'a>(files: &[&'a CuiFile], search: &str) -> Vec<(String, Vec<&'a Tool>)> {
    let needle = search.trim().to_lowercase();
    files
        .iter()
        .flat_map(|file| file.toolbars.iter())
        .filter_map(|toolbar| {
            let tools: Vec<&Tool> = toolbar
                .items
                .iter()
                .filter_map(|item| match item {
                    ToolbarItem::Tool(tool) => Some(tool),
                    _ => None,
                })
                .filter(|tool| {
                    needle.is_empty()
                        || crate::ui::toolbars::button::title(&tool.title)
                            .to_lowercase()
                            .contains(&needle)
                        || tool.command.to_lowercase().contains(&needle)
                })
                .collect();
            (!tools.is_empty()).then(|| (crate::ui::toolbars::button::title(&toolbar.title), tools))
        })
        .collect()
}

/// A dragged tool's picture: its image, else its command's icon, else the
/// placeholder.
pub fn draft_picture(tool: &ToolDraft) -> &'static [u8] {
    crate::ui::cui::Image::from_attr(&tool.image)
        .and_then(|image| image.picture())
        .or_else(|| crate::ui::cui::command_icon(&tool.command))
        .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon)
}

/// A command found by the search, as a tool.
pub fn command_tool(menus: &[crate::ui::cui::Menu], command: &str) -> ToolDraft {
    let title = crate::ui::menu_bar::entry_for_line(menus, command)
        .map(|(label, _)| crate::ui::menu_bar::shown_title(&label))
        .unwrap_or_else(|| command.to_string());
    ToolDraft {
        title,
        command: command.to_string(),
        ..ToolDraft::default()
    }
}

/// How many tools the search shows (for F3).
pub fn match_count(files: &[&CuiFile], commands: usize, search: &str) -> usize {
    if search.trim().is_empty() {
        return 0;
    }
    toolboxes(files, search)
        .iter()
        .map(|(_, tools)| tools.len())
        .sum::<usize>()
        + commands
}

/// The key that folds a file group of the Add tool dialog's list (kept
/// apart from the window's own folds).
fn pick_group_key(group: Option<&str>) -> String {
    format!("\u{1}pick-group\u{0}{}", group.unwrap_or(""))
}

/// The key that unfolds a toolbox of the Add tool dialog's list.
fn pick_box_key(name: &str) -> String {
    format!("\u{1}pick-box\u{0}{}", name.to_lowercase())
}

/// The Add tool dialog's list to pick from: the same files and toolboxes
/// as the Command List, then the commands its search finds. A press picks
/// a tool (`picked` is lit); greyed and still while the dialog makes a
/// new tool (`enabled` off).
pub fn pick_rows<'a>(
    ctx: &Ctx<'a>,
    picked: Option<&ToolDraft>,
    enabled: bool,
) -> Vec<Element<'a, Message>> {
    ctx.new_tree();
    let state = ctx.state;
    let needle = state.dialog_search.trim().to_lowercase();
    let searching = !needle.is_empty();
    let mut out: Vec<Element<'a, Message>> = vec![ctx
        .row(crate::tr!("cui", "available-tools"))
        .muted(true)
        .view()];
    let tool_row =
        |draft: ToolDraft, toolbox: &str, depth: u16, out: &mut Vec<Element<'a, Message>>| {
            let lit = picked.is_some_and(|p| *p == draft);
            let row = ctx
                .row(crate::ui::toolbars::button::title(&draft.title))
                .depth(depth)
                .caret_room()
                .icon(crate::ui::icons::tool(draft_picture(&draft), km::ROW_ICON))
                .selected(lit)
                .active(true);
            let row = if enabled {
                row.on_press(msg(Msg::DialogPick(draft, toolbox.to_string())))
            } else {
                row.muted(true)
            };
            out.push(row.view());
        };
    let toolboxes = ctx.cui.toolboxes_with_tools();
    let groups = std::iter::once(None).chain(ctx.partials.iter().map(|g| Some(g.as_str())));
    for group in groups {
        let key = pick_group_key(group);
        let open = searching || !state.open_toolboxes.contains(&key);
        let name = match group {
            Some(group) => group.to_string(),
            None => super::tree::group_name(ctx.main),
        };
        out.push(
            ctx.row(name)
                .depth(1)
                .fold(open, msg(Msg::FoldToolbox(key.clone())))
                .on_press(msg(Msg::FoldToolbox(key)))
                .view(),
        );
        if !open {
            continue;
        }
        for (name, tools) in toolboxes
            .iter()
            .filter(|(n, _)| owner(&ctx.partials, n) == group)
        {
            let tools: Vec<&CommandDef> = tools
                .iter()
                .copied()
                .filter(|c| found(&needle, &c.name) || found(&needle, &c.macro_))
                .collect();
            if tools.is_empty() {
                continue;
            }
            let key = pick_box_key(name);
            let open = searching || state.open_toolboxes.contains(&key);
            out.push(
                ctx.row(toolbox_title(&ctx.partials, name))
                    .depth(2)
                    .fold(open, msg(Msg::FoldToolbox(key.clone())))
                    .on_press(msg(Msg::FoldToolbox(key)))
                    .view(),
            );
            if open {
                let title = toolbox_title(&ctx.partials, name);
                for command in tools {
                    tool_row(command_draft(command), &title, 3, &mut out);
                }
            }
        }
    }
    if searching && !state.dialog_matches.is_empty() {
        let all = crate::tr!("cui", "all-commands");
        out.push(
            ctx.row(crate::tr!("cui", "all-commands"))
                .depth(1)
                .fold(true, Message::Noop)
                .view(),
        );
        for tool in &state.dialog_matches {
            tool_row(tool.clone(), &all, 2, &mut out);
        }
    }
    out
}

/// The image a picked tool shows in the dialog: its own, else the name of
/// its command's built-in icon.
pub fn shown_image(tool: &ToolDraft) -> String {
    if !tool.image.trim().is_empty() {
        return tool.image.clone();
    }
    crate::ui::cui::command_icon(&tool.command)
        .and_then(crate::ui::icons::builtin_icon_name)
        .map(str::to_string)
        .unwrap_or_default()
}

/// A command of the list as a tool to drag: placed, it refers to that
/// command again (nothing differs).
pub fn command_draft(command: &CommandDef) -> ToolDraft {
    ToolDraft {
        title: command.name.clone(),
        help: command.help.clone(),
        command: command.macro_.clone(),
        image: command
            .small
            .as_ref()
            .map(crate::ui::cui::Image::to_attr)
            .unwrap_or_default(),
    }
}

/// Whether `text` holds the search's `needle` (lower case), any case.
fn found(needle: &str, text: &str) -> bool {
    needle.is_empty() || text.to_lowercase().contains(needle)
}

/// The Command List's head: its title.
pub fn head<'a>(_ctx: &Ctx<'a>) -> Element<'a, Message> {
    iced::widget::text(crate::tr!("cui", "command-list"))
        .size(crate::ui::style::text::UI)
        .into()
}

pub const LIST_ID: &str = "cui-command-list";

const OVERSCAN: usize = 4;

/// The key a toolbox's fold is kept under in `State::open_toolboxes`.
pub fn box_key(name: &str) -> String {
    format!("box:{}", name.to_lowercase())
}

/// The key the All commands node's fold is kept under.
pub const ALL_KEY: &str = "all";

/// The key a file group's fold is kept under in `State::folded` (open
/// unless there).
pub fn group_key(group: Option<&str>) -> String {
    format!("tools:file:{}", group.unwrap_or_default().to_lowercase())
}

/// A row of the tree.
enum Entry<'b> {
    Root,
    Group(Option<&'b str>, bool),
    Toolbox(String, bool),
    Command(&'b CommandDef),
    AllHead(bool),
    Name(&'static str),
}

/// The partial file toolbox `name` (as resolved) belongs to.
pub fn owner<'p>(partials: &'p [String], name: &str) -> Option<&'p str> {
    partials
        .iter()
        .find(|group| {
            let prefix = format!("{group}:");
            name.get(..prefix.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(&prefix))
        })
        .map(String::as_str)
}

/// Toolbox `name` as shown: without its file's group, Custom for none.
pub fn toolbox_title(partials: &[String], name: &str) -> String {
    let plain = match owner(partials, name) {
        Some(group) => &name[group.len() + 1..],
        None => name,
    };
    group_title(plain)
}

/// The tree's rows from the top: the files, their toolboxes (those with
/// matches while searching, unfolded) and tools, then All commands.
fn entries<'a: 'c, 'c>(ctx: &'c Ctx<'a>) -> Vec<Entry<'c>> {
    let state = ctx.state;
    let needle = state.search.trim().to_lowercase();
    let searching = !needle.is_empty();
    let toolboxes = ctx.cui.toolboxes_with_tools();
    let mut out = vec![Entry::Root];
    let groups = std::iter::once(None).chain(ctx.partials.iter().map(|g| Some(g.as_str())));
    for group in groups {
        let open = searching || !state.folded.contains(&group_key(group));
        out.push(Entry::Group(group, open));
        if !open {
            continue;
        }
        for (name, tools) in toolboxes
            .iter()
            .filter(|(n, _)| owner(&ctx.partials, n) == group)
        {
            let tools: Vec<&CommandDef> = tools
                .iter()
                .copied()
                .filter(|c| found(&needle, &c.name) || found(&needle, &c.macro_))
                .collect();
            if searching && tools.is_empty() {
                continue;
            }
            let open = searching || state.open_toolboxes.contains(&box_key(name));
            out.push(Entry::Toolbox(name.clone(), open));
            if open {
                out.extend(tools.into_iter().map(Entry::Command));
            }
        }
    }
    let open = searching || state.open_toolboxes.contains(ALL_KEY);
    out.push(Entry::AllHead(open));
    if open {
        out.extend(
            crate::command::all_registered_command_names()
                .into_iter()
                .filter(|n| found(&needle, n))
                .map(Entry::Name),
        );
    }
    out
}

pub fn group_title(group: &str) -> String {
    if group.trim().is_empty() {
        crate::ui::cui::xml::CUSTOM_GROUP.to_string()
    } else {
        group.trim().to_string()
    }
}

/// The Available tools tree: only the rows in view are built.
pub fn list<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    ctx.new_tree();
    let state = ctx.state;
    let entries = entries(ctx);
    let (offset, view_h) = state.list_view;
    let view_h = if view_h > 0.0 {
        view_h
    } else {
        km::LIST_FIRST_VIEW_H
    };
    let first = ((offset.max(0.0) / km::ROW_H) as usize).saturating_sub(OVERSCAN);
    let shown = (view_h / km::ROW_H).ceil() as usize + 2 * OVERSCAN;
    let first = first.min(entries.len());
    let last = (first + shown).min(entries.len());
    let edited: std::collections::HashSet<&str> = ctx
        .user
        .commands
        .iter()
        .filter(|c| crate::ui::cui::edit_command::is_shipped(ctx.base, &c.id))
        .map(|c| c.id.as_str())
        .collect();
    let edited_mark = crate::tr!("cui", "edited");
    let picked = |target: TreeTarget| state.tools_pick.as_ref() == Some(&target);
    let mut out: Vec<Element<'a, Message>> = Vec::with_capacity(last - first + 2);
    out.push(
        iced::widget::Space::new()
            .height(first as f32 * km::ROW_H)
            .into(),
    );
    // The rows off screen count for the lines of those on it.
    let depth = |entry: &Entry| match entry {
        Entry::Root => 0,
        Entry::Group(..) | Entry::AllHead(_) => 1,
        Entry::Toolbox(..) | Entry::Name(_) => 2,
        Entry::Command(_) => 3,
    };
    for entry in &entries[..first] {
        ctx.guides.borrow().skip(depth(entry));
    }
    for entry in &entries[first..last] {
        out.push(match entry {
            Entry::Root => ctx
                .row(crate::tr!("cui", "available-tools"))
                .muted(true)
                .view(),
            Entry::Group(group, open) => {
                let name = match group {
                    Some(group) => group.to_string(),
                    None => super::tree::group_name(ctx.main),
                };
                let target = TreeTarget::FileGroup(group.map(str::to_string));
                ctx.row(name)
                    .depth(1)
                    .fold(*open, msg(Msg::FoldTree(group_key(*group))))
                    .selected(picked(target.clone()))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickTools(target.clone())))
                    .on_right_press(msg(Msg::TreeMenu(target)))
                    .view()
            }
            Entry::Toolbox(name, open) => {
                let target = TreeTarget::Toolbox(name.clone());
                let row = ctx
                    .row(toolbox_title(&ctx.partials, name))
                    .depth(2)
                    .fold(*open, msg(Msg::FoldToolbox(box_key(name))))
                    .selected(picked(target.clone()))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickTools(target.clone())))
                    .on_right_press(msg(Msg::TreeMenu(target.clone())))
                    .view();
                // A tool let go here goes to its end.
                super::tree::drop_target(ctx, row, target)
            }
            Entry::Command(command) => {
                let mut title = crate::ui::toolbars::button::title(&command.name);
                if edited.contains(command.id.as_str()) {
                    title = format!("{title}  ({edited_mark})");
                }
                let draft = command_draft(command);
                let target = TreeTarget::Tool(command.id.clone());
                let row = ctx
                    .row(title)
                    .depth(3)
                    .caret_room()
                    .icon(crate::ui::icons::tool(draft_picture(&draft), km::ROW_ICON))
                    .selected(state.command_pick.as_deref() == Some(command.id.as_str()))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickCommand(Some(command.id.clone()))))
                    .on_double_click(msg(Msg::AddTool(draft)))
                    .on_right_press(msg(Msg::TreeMenu(target.clone())))
                    .view();
                // A tool let go here takes its place.
                super::tree::drop_target(ctx, row, target)
            }
            Entry::AllHead(open) => ctx
                .row(crate::tr!("cui", "all-commands"))
                .depth(1)
                .fold(*open, msg(Msg::FoldToolbox(ALL_KEY.to_string())))
                .on_press(msg(Msg::FoldToolbox(ALL_KEY.to_string())))
                .view(),
            Entry::Name(name) => {
                let draft = command_tool(&ctx.cui.menus, name);
                let bytes = crate::ui::command_table::command_icon(name)
                    .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon);
                ctx.row(name.to_string())
                    .depth(2)
                    .caret_room()
                    .icon(crate::ui::icons::tool(bytes, km::ROW_ICON))
                    .active(ctx.active)
                    .on_press(msg(Msg::DragTool(draft.clone())))
                    .on_double_click(msg(Msg::AddTool(draft)))
                    .view()
            }
        });
    }
    for entry in &entries[last..] {
        ctx.guides.borrow().skip(depth(entry));
    }
    out.push(
        iced::widget::Space::new()
            .height((entries.len() - last) as f32 * km::ROW_H)
            .into(),
    );
    column(out).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_files_toolbox_shows_without_its_group() {
        let partials = vec!["ET".to_string()];
        assert_eq!(toolbox_title(&partials, "et:Draw"), "Draw");
        assert_eq!(
            toolbox_title(&partials, "ET:"),
            crate::ui::cui::xml::CUSTOM_GROUP
        );
        assert_eq!(toolbox_title(&partials, "Draw"), "Draw");
        assert_eq!(owner(&partials, "Draw"), None);
        assert_eq!(group_title(""), crate::ui::cui::xml::CUSTOM_GROUP);
    }
}

#[cfg(test)]
mod pick_tests {
    use super::*;

    /// A picked tool with no picture of its own shows its command's
    /// built-in icon by name; its own picture wins.
    #[test]
    fn a_picked_tool_shows_its_icons_name() {
        let mut tool = ToolDraft {
            command: "^C^C_LINE".into(),
            ..ToolDraft::default()
        };
        let name = shown_image(&tool);
        assert!(crate::ui::icons::builtin_icon(&name).is_some(), "{name}");
        tool.image = "(AB)".into();
        assert_eq!(shown_image(&tool), "(AB)");
    }
}
