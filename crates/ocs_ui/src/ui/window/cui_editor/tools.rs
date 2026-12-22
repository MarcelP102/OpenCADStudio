//! The Command List (see [`list`]): the commands of each file, grouped by
//! their toolbox, and every registered command. A tool is dragged from
//! here into the tree on the left; a double-click adds it after the
//! picked row. The "Add tool" dialog lists the same toolboxes to pick
//! from ([`pick_rows`]).

use iced::widget::column;
use iced::Element;

use super::{msg, Ctx, Msg, State, ToolDraft, TreeTarget};
use crate::ui::cui::command::CommandDef;
use crate::ui::cui::{CuiFile, Tool, ToolbarItem};
use crate::ui::message::Message;
use crate::ui::style::kit_metrics as km;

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
    crate::ui::cui::Image::from_attr(&tool.small)
        .and_then(|image| image.picture())
        .or_else(|| crate::ui::cui::command_icon(&tool.command))
        .unwrap_or_else(crate::ui::toolbars::button::placeholder_icon)
}

/// How many tools the search shows (for F3).
pub fn match_count(files: &[&CuiFile], search: &str) -> usize {
    if search.trim().is_empty() {
        return 0;
    }
    toolboxes(files, search)
        .iter()
        .map(|(_, tools)| tools.len())
        .sum::<usize>()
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
    let mut out: Vec<Element<'a, Message>> = Vec::new();
    let tool_row =
        |draft: ToolDraft, toolbox: &str, depth: u16, out: &mut Vec<Element<'a, Message>>| {
            let lit = picked.is_some_and(|p| *p == draft);
            // Its command, right-aligned in the code font.
            let id = crate::ui::cui::xml::macro_command(&draft.command).unwrap_or_default();
            let row = ctx
                .row(crate::ui::toolbars::button::title(&draft.title))
                .depth(depth)
                .caret_room()
                .icon(crate::ui::icons::tool(draft_picture(&draft), km::ROW_ICON))
                .trailing(
                    iced::widget::text(id)
                        .size(11)
                        .font(iced::Font::MONOSPACE)
                        .color(crate::ui::style::panel_look::FAINT()),
                )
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
        out.push(ctx.row(name).fold(open, msg(Msg::FoldToolbox(key))).view());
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
                    .depth(1)
                    .fold(open, msg(Msg::FoldToolbox(key)))
                    .view(),
            );
            if open {
                let title = toolbox_title(&ctx.partials, name);
                for command in tools {
                    tool_row(command_draft(command), &title, 2, &mut out);
                }
            }
        }
    }
    out
}

/// The image a picked tool shows in the dialog: its own, else the name of
/// its command's built-in icon.
pub fn shown_image(tool: &ToolDraft) -> String {
    if !tool.small.trim().is_empty() {
        return tool.small.clone();
    }
    crate::ui::cui::command_icon(&tool.command)
        .and_then(crate::ui::icons::builtin_icon_name)
        .map(|name| crate::ui::icons::short_icon_name(name).to_string())
        .unwrap_or_default()
}

/// A command of the list as a tool to drag: placed, it refers to that
/// command again (nothing differs).
pub fn command_draft(command: &CommandDef) -> ToolDraft {
    ToolDraft::with_pictures(
        command.name.clone(),
        command.help.clone(),
        command.macro_.clone(),
        command.small.as_ref(),
        command.large.as_ref(),
    )
}

/// Whether `text` holds the search's `needle` (lower case), any case.
fn found(needle: &str, text: &str) -> bool {
    needle.is_empty() || text.to_lowercase().contains(needle)
}

/// The Command List's head: its title, and + (Create new tool) for the
/// picked toolbox, or the picked command's, or the first one.
pub fn head<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    use crate::ui::style::panel_look as pl;
    let new_tool = new_tool_box(ctx).map(|name| msg(Msg::NewToolIn(name, None)));
    iced::widget::row![
        iced::widget::text(crate::tr!("cui", "command-list"))
            .size(13)
            .color(pl::MUTED()),
        iced::widget::Space::new().width(iced::Length::Fill),
        pl::icon_button(pl::art::PLUS, crate::tr!("cui", "new-tool-tip"), new_tool),
    ]
    .padding(iced::Padding::ZERO.left(4))
    .align_y(iced::Center)
    .height(iced::Length::Fixed(pl::HEAD_H))
    .into()
}

/// The toolbox Create new tool puts a tool in: the one picked, else the
/// picked command's, else the first toolbox.
fn new_tool_box(ctx: &Ctx<'_>) -> Option<String> {
    if let Some(TreeTarget::Toolbox(name)) = &ctx.state.tools_pick {
        return Some(name.clone());
    }
    let picked = ctx
        .state
        .command_pick
        .as_deref()
        .and_then(|id| ctx.cui.command(id))
        .map(|command| command.group.clone())
        .filter(|group| ctx.cui.toolbox(group).is_some());
    picked.or_else(|| {
        ctx.cui
            .toolboxes_with_tools()
            .into_iter()
            .next()
            .map(|(name, _)| name)
    })
}

/// The search at the top of the Command List: it filters the list; Enter
/// goes to the next match.
pub fn search<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    crate::ui::style::panel_look::search_submit(
        &crate::tr!("cui", "search"),
        &ctx.state.search,
        |s| msg(Msg::Search(s)),
        msg(Msg::FindNext(true)),
    )
}

pub const LIST_ID: &str = "cui-command-list";

const OVERSCAN: usize = 4;

/// The key a toolbox's fold is kept under in `State::open_toolboxes`.
pub fn box_key(name: &str) -> String {
    format!("box:{}", name.to_lowercase())
}

/// The key a file group's fold is kept under in `State::folded` (open
/// unless there).
pub fn group_key(group: Option<&str>) -> String {
    format!("tools:file:{}", group.unwrap_or_default().to_lowercase())
}

/// A row of the tree.
enum Entry<'b> {
    Group(Option<&'b str>, bool),
    Toolbox(String, bool),
    Command(&'b CommandDef),
    ControlsHead(bool),
    Control(crate::ui::cui::ControlKind),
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
    entries_of(ctx.cui, &ctx.partials, ctx.state)
}

/// [`entries`] of the resolved file `cui` with partial files `partials`.
fn entries_of<'c>(cui: &'c CuiFile, partials: &'c [String], state: &State) -> Vec<Entry<'c>> {
    let needle = state.search.trim().to_lowercase();
    let searching = !needle.is_empty();
    let toolboxes = cui.toolboxes_with_tools();
    let mut out = Vec::new();
    let groups = std::iter::once(None).chain(partials.iter().map(|g| Some(g.as_str())));
    for group in groups {
        let open = searching || !state.folded.contains(&group_key(group));
        out.push(Entry::Group(group, open));
        if !open {
            continue;
        }
        for (name, tools) in toolboxes
            .iter()
            .filter(|(n, _)| owner(partials, n) == group)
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
    // The controls, on the pages whose items can be one.
    let kinds = controls(state.node);
    if !kinds.is_empty() {
        let open = searching || state.open_toolboxes.contains(CONTROLS_KEY);
        let kinds: Vec<_> = kinds
            .into_iter()
            .filter(|kind| found(&needle, &super::tree::control_name(*kind)))
            .collect();
        if !(searching && kinds.is_empty()) {
            out.push(Entry::ControlsHead(open));
            if open {
                out.extend(kinds.into_iter().map(Entry::Control));
            }
        }
    }
    out
}

/// Shows command `id` in the Command List, lit: the toolbox it is in
/// (the first, in several) and its file fold open, and a search that
/// hides it cleared. Gives the offset to scroll the list to when the row
/// is out of view; `None` when it is in view or not in any toolbox.
pub fn reveal(state: &mut State, cui: &CuiFile, partials: &[String], id: &str) -> Option<f32> {
    state.command_shown = Some(id.to_string());
    let toolboxes = cui.toolboxes_with_tools();
    let (name, command) = toolboxes.iter().find_map(|(name, tools)| {
        tools
            .iter()
            .find(|c| c.id.eq_ignore_ascii_case(id))
            .map(|c| (name.clone(), *c))
    })?;
    let needle = state.search.trim().to_lowercase();
    if !(found(&needle, &command.name) || found(&needle, &command.macro_)) {
        state.search.clear();
    }
    state.folded.remove(&group_key(owner(partials, &name)));
    state.open_toolboxes.insert(box_key(&name));
    let row = entries_of(cui, partials, state)
        .iter()
        .position(|e| matches!(e, Entry::Command(c) if std::ptr::eq(*c, command)))?;
    let top = row as f32 * km::TREE_ROW_H;
    let (offset, view_h) = state.list_view;
    let view_h = if view_h > 0.0 {
        view_h
    } else {
        km::LIST_FIRST_VIEW_H
    };
    let shown = top >= offset && top + km::TREE_ROW_H <= offset + view_h;
    // Out of view: scrolled to the middle.
    (!shown).then(|| (top - (view_h - km::TREE_ROW_H) / 2.0).max(0.0))
}

/// The key the Controls node's fold is kept under.
const CONTROLS_KEY: &str = "\u{1}controls";

/// The controls page `node` can take: the Quick Access Toolbar its own,
/// a toolbar or ribbon panel the others.
fn controls(node: super::Node) -> Vec<crate::ui::cui::ControlKind> {
    use super::Node;
    use crate::ui::cui::ControlKind;
    let all = ControlKind::ALL.into_iter();
    match node {
        Node::Qat => all
            .filter(|kind| crate::ui::cui::qat::shows(*kind))
            .collect(),
        // The text and block editor controls work on their own tab only.
        Node::Toolbars => all
            .filter(|kind| {
                !kind.ribbon_only()
                    && !matches!(
                        kind,
                        ControlKind::SwitchWindows | ControlKind::UserInterface
                    )
            })
            .collect(),
        Node::RibbonPanels | Node::RibbonTabs => all
            .filter(|kind| {
                !matches!(
                    kind,
                    ControlKind::SwitchWindows | ControlKind::UserInterface
                )
            })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn group_title(group: &str) -> String {
    if group.trim().is_empty() {
        crate::ui::cui::xml::CUSTOM_GROUP.to_string()
    } else {
        group.trim().to_string()
    }
}

/// What a press on the Command List's row `entry` sends, as the row sends
/// it: the toolboxes and commands pick, the rest has nothing to pick.
fn entry_press(entry: &Entry) -> Option<Message> {
    match entry {
        Entry::Group(group, _) => Some(msg(Msg::PickTools(TreeTarget::FileGroup(
            group.map(str::to_string),
        )))),
        Entry::Toolbox(name, _) => Some(msg(Msg::PickTools(TreeTarget::Toolbox(name.clone())))),
        Entry::Command(command) => Some(msg(Msg::PickCommand(Some(command.id.clone())))),
        Entry::ControlsHead(_) | Entry::Control(_) => None,
    }
}

/// The Command List's rows: only the rows in view are built.
pub fn list<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    ctx.new_keyed_tree(super::KeyList::Commands);
    let state = ctx.state;
    let entries = entries(ctx);
    let (offset, view_h) = state.list_view;
    let view_h = if view_h > 0.0 {
        view_h
    } else {
        km::LIST_FIRST_VIEW_H
    };
    let first = ((offset.max(0.0) / km::TREE_ROW_H) as usize).saturating_sub(OVERSCAN);
    let shown = (view_h / km::TREE_ROW_H).ceil() as usize + 2 * OVERSCAN;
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
            .height(first as f32 * km::TREE_ROW_H)
            .into(),
    );
    let depth = |entry: &Entry| match entry {
        Entry::Group(..) | Entry::ControlsHead(_) => 0,
        Entry::Toolbox(..) | Entry::Control(_) => 1,
        Entry::Command(_) => 2,
    };
    let lit = |entry: &Entry| match entry {
        Entry::Group(group, _) => picked(TreeTarget::FileGroup(group.map(str::to_string))),
        Entry::Toolbox(name, _) => picked(TreeTarget::Toolbox(name.clone())),
        Entry::ControlsHead(_) | Entry::Control(_) => false,
        Entry::Command(command) => match &state.command_pick {
            Some(picked) => *picked == command.id,
            None => state.command_shown.as_deref() == Some(command.id.as_str()),
        },
    };
    // The rows off screen count for the lines of those on it.
    // Only while the list has the arrow keys is what they press worked out.
    let keyed = state.list_keys == Some(super::KeyList::Commands);
    let skip = |entry: &Entry| {
        let press = || keyed.then(|| entry_press(entry)).flatten();
        ctx.guides.borrow().skip(depth(entry), lit(entry), press)
    };
    entries[..first].iter().for_each(skip);
    for entry in &entries[first..last] {
        out.push(match entry {
            Entry::Group(group, open) => {
                let name = match group {
                    Some(group) => group.to_string(),
                    None => super::tree::group_name(ctx.main),
                };
                let target = TreeTarget::FileGroup(group.map(str::to_string));
                ctx.row(name)
                    .depth(depth(entry))
                    .fold(*open, msg(Msg::FoldTree(group_key(*group))))
                    .selected(lit(entry))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickTools(target.clone())))
                    .menu(ctx.row_menu(target))
                    .view()
            }
            Entry::Toolbox(name, open) => {
                let target = TreeTarget::Toolbox(name.clone());
                let row = ctx
                    .row(toolbox_title(&ctx.partials, name))
                    .depth(depth(entry))
                    .fold(*open, msg(Msg::FoldToolbox(box_key(name))))
                    .selected(lit(entry))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickTools(target.clone())))
                    .menu(ctx.row_menu(target.clone()))
                    .view();
                // A tool let go here goes to its end.
                super::tree::drop_target(ctx, row, target)
            }
            Entry::ControlsHead(open) => ctx
                .row(crate::tr!("cui", "controls"))
                .depth(depth(entry))
                .fold(*open, msg(Msg::FoldToolbox(CONTROLS_KEY.to_string())))
                .view(),
            Entry::Control(kind) => ctx
                .row(super::tree::control_name(*kind))
                .depth(depth(entry))
                .caret_room()
                .icon(super::tree::control_icon())
                .active(ctx.active)
                .on_press(msg(Msg::DragControl(*kind)))
                .no_step()
                .view(),
            Entry::Command(command) => {
                let mut title = crate::ui::toolbars::button::title(&command.name);
                if edited.contains(command.id.as_str()) {
                    title = format!("{title}  ({edited_mark})");
                }
                let draft = command_draft(command);
                let target = TreeTarget::Tool(command.id.clone());
                let row = ctx
                    .row(title)
                    .depth(depth(entry))
                    .caret_room()
                    .icon(crate::ui::icons::tool(draft_picture(&draft), km::ROW_ICON))
                    .selected(lit(entry))
                    .active(ctx.active)
                    .on_press(msg(Msg::PickCommand(Some(command.id.clone()))))
                    .on_double_click(msg(Msg::AddTool(draft)))
                    .menu(ctx.row_menu(target.clone()))
                    .view();
                // A tool let go here takes its place.
                super::tree::drop_target(ctx, row, target)
            }
        });
    }
    entries[last..].iter().for_each(skip);
    out.push(
        iced::widget::Space::new()
            .height((entries.len() - last) as f32 * km::TREE_ROW_H)
            .into(),
    );
    column(out).into()
}
