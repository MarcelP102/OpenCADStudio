//! The available tools: every tool of the shipped and the loaded partial
//! files, grouped by the toolbox (the toolbar) it comes from (the user's
//! own changes are left out: a tool added to a toolbar stays out of its
//! toolbox), and while searching the commands
//! the search finds. A tool is dragged from here into the tree on the
//! left; a double-click adds it after the picked row. The "Add tool"
//! dialog lists the same tree to pick from.

use iced::widget::column;
use iced::Element;

use super::{msg, Ctx, Msg, ToolDraft};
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

pub fn view<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    column(rows(ctx, Mode::Drag)).into()
}
