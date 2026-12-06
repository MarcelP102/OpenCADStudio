//! The Command List (see [`view`]), and the available tools the "Add tool"
//! dialog picks from: every tool of the shipped and the loaded partial
//! files, grouped by the toolbox (the toolbar) it comes from (the user's
//! own changes are left out: a tool added to a toolbar stays out of its
//! toolbox), and while searching the commands
//! the search finds. A tool is dragged from here into the tree on the
//! left; a double-click adds it after the picked row. The "Add tool"
//! dialog lists the same tree to pick from.

use iced::widget::column;
use iced::Element;

use super::{msg, CommandFilter, Ctx, Msg, ToolDraft};
use crate::ui::cui::command::CommandDef;
use crate::ui::cui::{CuiFile, Tool, ToolbarItem};
use crate::ui::kit::tree_row;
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
    match crate::ui::cui::Image::from_attr(&tool.image) {
        Some(crate::ui::cui::Image::Builtin(name)) => crate::ui::icons::builtin_icon(&name),
        _ => None,
    }
    .or_else(|| crate::modules::registry::command_icon(&tool.command))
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

/// How a row of the tree answers.
pub enum Mode<'b> {
    /// The window's own list: drag, double-click to add.
    Drag,
    /// The dialog's: a press picks the tool (`picked` is lit); greyed and
    /// still while the dialog makes a new tool (`enabled` off).
    Pick {
        picked: Option<&'b ToolDraft>,
        enabled: bool,
    },
}

/// The tree's rows.
pub fn rows<'a>(ctx: &Ctx<'a>, mode: Mode<'_>) -> Vec<Element<'a, Message>> {
    let state = ctx.state;
    let searching = !state.search.trim().is_empty();
    let mut out: Vec<Element<'a, Message>> = vec![tree_row(crate::tr!("cui", "available-tools"))
        .muted(true)
        .view()];
    let mut k = 0usize;
    let mut tool_row = |draft: ToolDraft,
                        toolbox: &str,
                        bytes: &'static [u8],
                        out: &mut Vec<Element<'a, Message>>| {
        let lit = match &mode {
            Mode::Drag => searching && k == state.hit,
            Mode::Pick { picked, .. } => picked.is_some_and(|p| *p == draft),
        };
        k += 1;
        let row = tree_row(crate::ui::toolbars::button::title(&draft.title))
            .depth(2)
            .caret_room()
            .icon(crate::ui::icons::tool(bytes, km::ROW_ICON))
            .selected(lit)
            .active(matches!(mode, Mode::Pick { .. }) || ctx.active);
        let row = match &mode {
            Mode::Drag => row
                .on_press(msg(Msg::DragTool(draft.clone())))
                .on_double_click(msg(Msg::AddTool(draft.clone()))),
            Mode::Pick { enabled: true, .. } => {
                row.on_press(msg(Msg::DialogPick(draft, toolbox.to_string())))
            }
            Mode::Pick { enabled: false, .. } => row.muted(true),
        };
        out.push(row.view());
    };
    for (title, tools) in toolboxes(&ctx.toolboxes, &state.search) {
        let open = searching || state.open_toolboxes.contains(&title);
        out.push(
            tree_row(title.clone())
                .depth(1)
                .fold(open, msg(Msg::FoldToolbox(title.clone())))
                .on_press(msg(Msg::FoldToolbox(title.clone())))
                .view(),
        );
        if !open {
            continue;
        }
        for tool in tools {
            tool_row(
                ToolDraft::of(tool),
                &title,
                crate::ui::toolbars::button::tool_picture(tool, None),
                &mut out,
            );
        }
    }
    if searching && !ctx.commands.is_empty() {
        let all = crate::tr!("cui", "all-commands");
        out.push(
            tree_row(crate::tr!("cui", "all-commands"))
                .depth(1)
                .fold(true, msg(Msg::FoldToolbox(COMMANDS.to_string())))
                .view(),
        );
        for tool in ctx.commands {
            let bytes = crate::modules::registry::command_icon(&tool.command)
                .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon);
            tool_row(tool.clone(), &all, bytes, &mut out);
        }
    }
    out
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

/// The Command List's head: its title, New command, and the filter.
pub fn head<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let mut filters = vec![CommandFilter::Cui, CommandFilter::All];
    let mut labels = vec![
        crate::tr!("cui", "filter-cui"),
        crate::tr!("cui", "filter-all"),
    ];
    for group in groups(&ctx.cui.commands) {
        labels.push(group_title(&group));
        filters.push(CommandFilter::Group(group));
    }
    let current = filters
        .iter()
        .position(|f| *f == state.command_filter)
        .unwrap_or(0);
    let options: Vec<(usize, String)> = labels.into_iter().enumerate().collect();
    let pick = move |i: usize| Msg::CommandFilter(filters.get(i).cloned().unwrap_or_default());
    // The title and New command, then the filter under them: the pane is
    // too narrow for the three on one line.
    iced::widget::column![
        iced::widget::row![
            iced::widget::text(crate::tr!("cui", "command-list")).size(crate::ui::style::text::UI),
            iced::widget::Space::new().width(iced::Length::Fill),
            crate::ui::kit::form::button(crate::tr!("cui", "new-command"), msg(Msg::NewCommand)),
        ]
        .spacing(km::FORM_BUTTON_GAP)
        .align_y(iced::Center),
        super::props::select(ctx, "command-filter", current, options, pick),
    ]
    .spacing(km::FORM_BUTTON_GAP)
    .into()
}

/// The id the Command List's scrolling area goes by: a new filter or search
/// takes it back to the top.
pub const LIST_ID: &str = "cui-command-list";

/// Rows built beyond either edge of the visible part, so a quick scroll
/// does not show a blank before the next frame.
const OVERSCAN: usize = 4;

/// One entry of the Command List, before it is drawn.
enum Entry<'b> {
    Command(&'b CommandDef),
    Name(&'static str),
}

/// The command groups of `commands`, each once (any case), by name; the
/// commands filed under none come as the empty group.
pub fn groups(commands: &[CommandDef]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for command in commands {
        let group = command.group.trim();
        if !out.iter().any(|g| g.eq_ignore_ascii_case(group)) {
            out.push(group.to_string());
        }
    }
    out.sort_by_cached_key(|g| group_title(g).to_lowercase());
    out
}

/// A group's name as the list shows it.
pub fn group_title(group: &str) -> String {
    if group.trim().is_empty() {
        crate::ui::cui::xml::CUSTOM_GROUP.to_string()
    } else {
        group.trim().to_string()
    }
}

/// The Command List: what its filter lists (the customization's commands,
/// every command OCS knows, or one command group), narrowed by the
/// search. A press picks a command (its properties show) and may drag it
/// into the tree; a double-click adds it after the picked row.
///
/// Only the rows in view are built (the window is rebuilt on every frame
/// of the drawing too): the rest is room of the same height, so the scroll
/// bar is right.
pub fn list<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let needle = state.search.trim().to_lowercase();
    let entries: Vec<Entry<'a>> = match &state.command_filter {
        CommandFilter::Cui => {
            let mut commands: Vec<&CommandDef> = ctx
                .cui
                .commands
                .iter()
                .filter(|c| found(&needle, &c.name) || found(&needle, &c.macro_))
                .collect();
            commands
                .sort_by_cached_key(|c| crate::ui::toolbars::button::title(&c.name).to_lowercase());
            commands.into_iter().map(Entry::Command).collect()
        }
        CommandFilter::All => crate::command::all_registered_command_names()
            .into_iter()
            .filter(|n| found(&needle, n))
            .map(Entry::Name)
            .collect(),
        CommandFilter::Group(wanted) => {
            let mut commands: Vec<&CommandDef> = ctx
                .cui
                .commands
                .iter()
                .filter(|c| c.group.eq_ignore_ascii_case(wanted))
                .filter(|c| found(&needle, &c.name) || found(&needle, &c.macro_))
                .collect();
            commands
                .sort_by_cached_key(|c| crate::ui::toolbars::button::title(&c.name).to_lowercase());
            commands.into_iter().map(Entry::Command).collect()
        }
    };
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
    // The shipped commands the user changed, once rather than per row.
    let edited: std::collections::HashSet<&str> = ctx
        .user
        .commands
        .iter()
        .filter(|c| crate::ui::cui::edit_command::is_shipped(ctx.base, &c.id))
        .map(|c| c.id.as_str())
        .collect();
    let edited_mark = crate::tr!("cui", "edited");
    let mut out: Vec<Element<'a, Message>> = Vec::with_capacity(last - first + 2);
    out.push(
        iced::widget::Space::new()
            .height(first as f32 * km::ROW_H)
            .into(),
    );
    for entry in &entries[first..last] {
        out.push(match entry {
            Entry::Command(command) => {
                let mut title = crate::ui::toolbars::button::title(&command.name);
                if edited.contains(command.id.as_str()) {
                    title = format!("{title}  ({edited_mark})");
                }
                let draft = command_draft(command);
                tree_row(title)
                    .depth(1)
                    .icon(crate::ui::icons::tool(draft_picture(&draft), km::ROW_ICON))
                    .selected(state.command_pick.as_deref() == Some(command.id.as_str()))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickCommand(Some(command.id.clone()))))
                    .on_double_click(msg(Msg::AddTool(draft)))
                    .view()
            }
            Entry::Name(name) => {
                let draft = command_tool(&ctx.cui.menus, name);
                let bytes = crate::modules::registry::command_icon(name)
                    .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon);
                tree_row(name.to_string())
                    .depth(1)
                    .icon(crate::ui::icons::tool(bytes, km::ROW_ICON))
                    .active(ctx.active)
                    .on_press(msg(Msg::DragTool(draft.clone())))
                    .on_double_click(msg(Msg::AddTool(draft)))
                    .view()
            }
        });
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
    fn each_command_group_shows_once_by_name() {
        let command = |group: &str| CommandDef {
            group: group.into(),
            ..CommandDef::default()
        };
        let list = [
            command("Modify"),
            command("draw"),
            command(""),
            command("Draw"),
            command("Modify"),
        ];
        assert_eq!(groups(&list), ["", "draw", "Modify"]);
        assert_eq!(group_title(""), crate::ui::cui::xml::CUSTOM_GROUP);
    }
}
