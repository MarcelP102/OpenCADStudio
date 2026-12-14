//! The ribbon's own panels as CUI panels, and back, without loss.
//!
//! A shipped panel ([`RibbonGroup`], with the extras the host keeps for it:
//! slide-out, launcher) becomes a [`RibbonPanelDef`] that the CUI file holds.
//! A CUI panel in that shape turns back into the very same group and
//! extras, so the ribbon draws it with its own code, exactly as before. A
//! panel the user reshaped beyond that is drawn as one of the user's
//! (`user_panel`).
//!
//! The shapes, item by item, in the panel's first row:
//!
//! | Ribbon item | CUI |
//! |---|---|
//! | `Tool` / `LabeledTool` / `LargeTool` | button, small without / with text, large |
//! | `Dropdown` / `LabeledDropdown` / `LargeDropdown` | split button, small without / with text, large |
//! | `ToolGrid` | sub-panel of rows of small buttons (the columns read across) |
//! | `LayerComboGroup` | sub-panel: the Layer control, then its two rows |
//! | `PropertiesGroup` | sub-panel: a large button, then Color, Linetype, Lineweight |
//! | `StyleComboGroup` | sub-panel: the style control, then its rows |
//!
//! The slide-out is one row per group of extra tools, titled; a tool with a
//! submenu is a split button. A last row holding one of the special
//! controls (xref fading, text layer, text format, center layer) gives the
//! slide-out that look. The text editor's lists and the block editor's
//! visibility states are a control at the end of the first row.

use crate::modules::panel_extras::{Layout, MoreGroup, MoreTool, PanelExtras};
use crate::modules::{IconKind, ModuleEvent, RibbonGroup, RibbonItem, StyleKey, ToolDef};
use crate::ui::cui::ribbon::{
    ButtonStyle, PanelItem, PanelRow, RibbonPanelDef, SplitBehavior, SplitDef,
};
use crate::ui::cui::{ControlKind, Image, Tool};
use ocs_plugin_api::ribbon::FOLLOW_CHOSEN;

/// Makes text `'static`, kept once (`Ribbon::name`).
pub type Intern<'a> = &'a dyn Fn(&str) -> &'static str;

/// A CUI panel as the ribbon's own panel.
pub struct Native {
    pub group: RibbonGroup,
    /// Its slide-out and launcher, when it has either.
    pub extras: Option<PanelExtras>,
    /// The controls at the end of its first row the host draws after the
    /// buttons (the text editor's lists, the visibility states).
    pub trail: Vec<ControlKind>,
}

/// The controls the host draws after a panel's buttons, by panel key.
pub fn trail_for(key: &str) -> Option<ControlKind> {
    match key {
        "text_editor/Style" => Some(ControlKind::TextStyleGallery),
        "text_editor/Formatting" => Some(ControlKind::TextFormatLists),
        "block_editor/Visibility" => Some(ControlKind::VisibilityState),
        _ => None,
    }
}

// ── To the CUI ──────────────────────────────────────────────────────────

/// Shipped panel `group` with its `extras`, aliased `alias`, as a CUI panel.
pub fn to_panel(
    group: &RibbonGroup,
    alias: &str,
    key: &str,
    extras: Option<&PanelExtras>,
) -> RibbonPanelDef {
    let mut items: Vec<PanelItem> = group.tools.iter().map(item_to_cui).collect();
    if let Some(kind) = trail_for(key) {
        items.push(PanelItem::Control(kind));
    }
    let mut panel = RibbonPanelDef {
        alias: alias.to_string(),
        title: group.title.to_string(),
        rows: vec![PanelRow {
            items,
            title: String::new(),
        }],
        ..RibbonPanelDef::default()
    };
    if let Some(extras) = extras {
        panel.launcher = extras.dialog.map(str::to_string);
        panel.launcher_label = extras.dialog_label.to_string();
        panel.launcher_anchor = extras.launcher.to_string();
        panel.slide_id = extras.id.to_string();
        panel.slideout_from = Some(1);
        for more in &extras.more {
            panel.rows.push(PanelRow {
                title: more.title.to_string(),
                items: more.tools.iter().map(more_to_cui).collect(),
            });
        }
        if let Some(kind) = layout_control(extras.layout) {
            panel.rows.push(PanelRow {
                items: vec![PanelItem::Control(kind)],
                title: String::new(),
            });
        }
    }
    panel
}

fn layout_control(layout: Layout) -> Option<ControlKind> {
    match layout {
        Layout::Grid => None,
        Layout::Reference => Some(ControlKind::XrefFade),
        Layout::TextLayer => Some(ControlKind::TextLayer),
        Layout::TextEditorFormat => Some(ControlKind::TextFormat),
        Layout::CenterLayer => Some(ControlKind::CenterLayer),
    }
}

fn control_layout(kind: ControlKind) -> Option<Layout> {
    [
        Layout::Reference,
        Layout::TextLayer,
        Layout::TextEditorFormat,
        Layout::CenterLayer,
    ]
    .into_iter()
    .find(|layout| layout_control(*layout) == Some(kind))
}

/// A picture the CUI can name: a built-in icon, or the characters drawn.
pub fn icon_image(icon: IconKind) -> Option<Image> {
    match icon {
        IconKind::Svg(bytes) => {
            crate::ui::icons::builtin_icon_name(bytes).map(|name| Image::Builtin(name.to_string()))
        }
        IconKind::Glyph(text) => Some(Image::Glyph(text.to_string())),
    }
}

/// The command line a ribbon tool runs.
fn event_command(event: &ModuleEvent) -> String {
    match event {
        ModuleEvent::Command(command) => command.clone(),
        // The one other event a core tab sends.
        ModuleEvent::ClearModels => CLEAR_MODELS.to_string(),
        _ => String::new(),
    }
}

/// What the CUI calls the Clear Models button's event.
const CLEAR_MODELS: &str = "_OCSCLEARMODELS";

fn def_tool(def: &ToolDef) -> Tool {
    let command = event_command(&def.event);
    Tool {
        title: def.label.to_string(),
        label: def.label.to_string(),
        ribbon_id: if def.id == command {
            String::new()
        } else {
            def.id.to_string()
        },
        command,
        small: icon_image(def.icon),
        ..Tool::default()
    }
}

fn listed_tool(command: &str, label: &str, icon: IconKind) -> Tool {
    Tool {
        title: label.to_string(),
        label: label.to_string(),
        command: command.to_string(),
        small: icon_image(icon),
        ..Tool::default()
    }
}

fn button(def: &ToolDef, style: ButtonStyle) -> PanelItem {
    PanelItem::Button {
        tool: def_tool(def),
        style,
    }
}

fn row(items: Vec<PanelItem>) -> PanelRow {
    PanelRow {
        items,
        title: String::new(),
    }
}

fn small_row(defs: &[ToolDef]) -> PanelRow {
    row(defs
        .iter()
        .map(|def| button(def, ButtonStyle::SmallWithoutText))
        .collect())
}

fn style_control(key: StyleKey) -> ControlKind {
    match key {
        StyleKey::TextStyle => ControlKind::TextStyle,
        StyleKey::DimStyle => ControlKind::DimStyle,
        StyleKey::MLeaderStyle => ControlKind::MleaderStyle,
        StyleKey::TableStyle => ControlKind::TableStyle,
    }
}

/// A style list's own id and the command its manager button runs.
fn style_combo(kind: ControlKind) -> Option<(StyleKey, &'static str, &'static str)> {
    Some(match kind {
        ControlKind::TextStyle => (StyleKey::TextStyle, "TEXT_STYLE_COMBO", "STYLE"),
        ControlKind::DimStyle => (StyleKey::DimStyle, "DIM_STYLE_COMBO", "DIMSTYLE"),
        ControlKind::MleaderStyle => (
            StyleKey::MLeaderStyle,
            "MLEADER_STYLE_COMBO",
            "MLEADERSTYLE",
        ),
        ControlKind::TableStyle => (StyleKey::TableStyle, "TABLE_STYLE_COMBO", "TABLESTYLE"),
        _ => return None,
    })
}

fn split(
    id: &str,
    title: &str,
    icon: IconKind,
    items: &[(&str, &str, IconKind)],
    default: &str,
    style: ButtonStyle,
    behavior: SplitBehavior,
) -> PanelItem {
    PanelItem::Split(SplitDef {
        id: id.to_string(),
        title: title.to_string(),
        tools: items
            .iter()
            .map(|(command, label, icon)| listed_tool(command, label, *icon))
            .collect(),
        breaks: Vec::new(),
        style,
        behavior,
        image: icon_image(icon),
        default: default.to_string(),
    })
}

fn item_to_cui(item: &RibbonItem) -> PanelItem {
    match item {
        RibbonItem::Tool(def) => button(def, ButtonStyle::SmallWithoutText),
        RibbonItem::LabeledTool(def) => button(def, ButtonStyle::SmallWithText),
        RibbonItem::LargeTool(def) => button(def, ButtonStyle::LargeVertical),
        RibbonItem::Dropdown {
            id,
            icon,
            items,
            default,
        } => split(
            id,
            "",
            *icon,
            items,
            default,
            ButtonStyle::SmallWithoutText,
            follow(default),
        ),
        RibbonItem::LabeledDropdown {
            id,
            label,
            icon,
            items,
            default,
        } => split(
            id,
            label,
            *icon,
            items,
            default,
            ButtonStyle::SmallWithText,
            follow(default),
        ),
        RibbonItem::LargeDropdown {
            id,
            label,
            icon,
            items,
            default,
        } => {
            let (title, behavior) = if *label == FOLLOW_CHOSEN {
                ("", SplitBehavior::Follow)
            } else {
                (*label, follow(default))
            };
            split(
                id,
                title,
                *icon,
                items,
                default,
                ButtonStyle::LargeVertical,
                behavior,
            )
        }
        RibbonItem::ToolGrid { columns } => {
            let depth = columns.iter().map(Vec::len).max().unwrap_or(0);
            let rows = (0..depth)
                .map(|n| {
                    row(columns
                        .iter()
                        .filter_map(|column| column.get(n))
                        .map(|def| button(def, ButtonStyle::SmallWithoutText))
                        .collect())
                })
                .collect();
            PanelItem::SubPanel(rows)
        }
        RibbonItem::LayerComboGroup { row2, row3 } => PanelItem::SubPanel(vec![
            row(vec![PanelItem::Control(ControlKind::Layer)]),
            small_row(row2),
            small_row(row3),
        ]),
        RibbonItem::PropertiesGroup { match_prop } => PanelItem::SubPanel(vec![
            row(vec![button(match_prop, ButtonStyle::LargeVertical)]),
            row(vec![PanelItem::Control(ControlKind::Color)]),
            row(vec![PanelItem::Control(ControlKind::Linetype)]),
            row(vec![PanelItem::Control(ControlKind::Lineweight)]),
        ]),
        RibbonItem::StyleComboGroup {
            style_key, rows, ..
        } => {
            let mut sub = vec![row(vec![PanelItem::Control(style_control(*style_key))])];
            sub.extend(rows.iter().map(|r| small_row(r)));
            PanelItem::SubPanel(sub)
        }
    }
}

/// A list's face follows the pick unless it starts with none.
fn follow(default: &str) -> SplitBehavior {
    if default.is_empty() {
        SplitBehavior::NoFollow
    } else {
        SplitBehavior::FollowStaticText
    }
}

fn more_to_cui(more: &MoreTool) -> PanelItem {
    if more.options.is_empty() {
        return button(&more.tool, ButtonStyle::SmallWithText);
    }
    let mut tools = vec![def_tool(&more.tool)];
    tools.extend(
        more.options
            .iter()
            .map(|(command, label)| listed_tool(command, label, IconKind::Glyph(""))),
    );
    for tool in tools.iter_mut().skip(1) {
        tool.small = None;
    }
    PanelItem::Split(SplitDef {
        id: String::new(),
        title: String::new(),
        tools,
        breaks: Vec::new(),
        style: ButtonStyle::SmallWithText,
        behavior: SplitBehavior::NoFollow,
        image: None,
        default: String::new(),
    })
}

// ── Back to the ribbon ──────────────────────────────────────────────────

fn image_icon(image: Option<&Image>, intern: Intern<'_>) -> Option<IconKind> {
    match image? {
        Image::Glyph(text) => Some(IconKind::Glyph(intern(text))),
        image => image.picture().map(IconKind::Svg),
    }
}

/// The command line `tool` runs, without the cancels in front.
fn run_line(tool: &Tool) -> &str {
    let mut text = tool.command.trim();
    while let Some(rest) = text.strip_prefix("^C").or_else(|| text.strip_prefix("^c")) {
        text = rest;
    }
    text
}

/// The text a tool shows: its own, else its command's name.
fn tool_text(tool: &Tool) -> &str {
    if tool.label.is_empty() {
        &tool.title
    } else {
        &tool.label
    }
}

fn tool_def(tool: &Tool, intern: Intern<'_>) -> Option<ToolDef> {
    let command = run_line(tool);
    let event = if command == CLEAR_MODELS {
        ModuleEvent::ClearModels
    } else {
        ModuleEvent::Command(command.to_string())
    };
    let id = if tool.ribbon_id.is_empty() {
        command
    } else {
        &tool.ribbon_id
    };
    Some(ToolDef {
        id: intern(id),
        label: intern(tool_text(tool)),
        icon: image_icon(tool.small.as_ref(), intern)?,
        event,
    })
}

fn listed(tool: &Tool, intern: Intern<'_>) -> (&'static str, &'static str, IconKind) {
    (
        intern(run_line(tool)),
        intern(tool_text(tool)),
        image_icon(tool.small.as_ref(), intern).unwrap_or(IconKind::Glyph("")),
    )
}

fn small_defs(row: &PanelRow, intern: Intern<'_>) -> Option<Vec<ToolDef>> {
    row.items
        .iter()
        .map(|item| match item {
            PanelItem::Button {
                tool,
                style: ButtonStyle::SmallWithoutText,
            } => tool_def(tool, intern),
            _ => None,
        })
        .collect()
}

fn single_control(row: &PanelRow) -> Option<ControlKind> {
    match row.items.as_slice() {
        [PanelItem::Control(kind)] => Some(*kind),
        _ => None,
    }
}

fn sub_to_item(rows: &[PanelRow], intern: Intern<'_>) -> Option<RibbonItem> {
    let first = rows.first()?;
    match single_control(first) {
        Some(ControlKind::Layer) if rows.len() == 3 => {
            return Some(RibbonItem::LayerComboGroup {
                row2: small_defs(&rows[1], intern)?,
                row3: small_defs(&rows[2], intern)?,
            })
        }
        Some(kind) => {
            let (style_key, combo_id, manager) = style_combo(kind)?;
            return Some(RibbonItem::StyleComboGroup {
                style_key,
                combo_id,
                manager_cmd: Some(manager),
                rows: rows[1..]
                    .iter()
                    .map(|r| small_defs(r, intern))
                    .collect::<Option<_>>()?,
            });
        }
        None => {}
    }
    if let [PanelItem::Button {
        tool,
        style: ButtonStyle::LargeVertical,
    }] = first.items.as_slice()
    {
        let rest: Vec<_> = rows[1..].iter().map(single_control).collect();
        if rest
            == [
                Some(ControlKind::Color),
                Some(ControlKind::Linetype),
                Some(ControlKind::Lineweight),
            ]
        {
            return Some(RibbonItem::PropertiesGroup {
                match_prop: tool_def(tool, intern)?,
            });
        }
        return None;
    }
    // A grid: its rows read across, its columns down.
    let rows: Vec<Vec<ToolDef>> = rows
        .iter()
        .map(|r| small_defs(r, intern))
        .collect::<Option<_>>()?;
    let width = rows.first().map_or(0, Vec::len);
    let columns = (0..width)
        .map(|n| rows.iter().filter_map(|r| r.get(n).cloned()).collect())
        .collect();
    Some(RibbonItem::ToolGrid { columns })
}

fn split_to_item(split: &SplitDef, intern: Intern<'_>) -> Option<RibbonItem> {
    let items: Vec<_> = split.tools.iter().map(|t| listed(t, intern)).collect();
    let icon = image_icon(split.image.as_ref(), intern)
        .or_else(|| items.first().map(|(_, _, icon)| *icon))?;
    let id = intern(&split.id);
    let default = match split.behavior {
        SplitBehavior::NoFollow => "",
        _ if split.default.is_empty() => items.first().map_or("", |(c, _, _)| *c),
        _ => intern(&split.default),
    };
    Some(match split.style {
        ButtonStyle::SmallWithoutText => RibbonItem::Dropdown {
            id,
            icon,
            items,
            default,
        },
        ButtonStyle::SmallWithText => RibbonItem::LabeledDropdown {
            id,
            label: intern(&split.title),
            icon,
            items,
            default,
        },
        _ => RibbonItem::LargeDropdown {
            id,
            label: if split.behavior == SplitBehavior::Follow {
                FOLLOW_CHOSEN
            } else {
                intern(&split.title)
            },
            icon,
            items,
            default,
        },
    })
}

fn item_to_ribbon(item: &PanelItem, intern: Intern<'_>) -> Option<RibbonItem> {
    match item {
        PanelItem::Button { tool, style } => {
            let def = tool_def(tool, intern)?;
            Some(match style {
                ButtonStyle::SmallWithoutText => RibbonItem::Tool(def),
                ButtonStyle::SmallWithText => RibbonItem::LabeledTool(def),
                ButtonStyle::LargeVertical => RibbonItem::LargeTool(def),
                _ => return None,
            })
        }
        PanelItem::Split(split) => split_to_item(split, intern),
        PanelItem::SubPanel(rows) => sub_to_item(rows, intern),
        PanelItem::Control(_) | PanelItem::Separator | PanelItem::Kept(_) => None,
    }
}

fn more_tool(item: &PanelItem, intern: Intern<'_>) -> Option<MoreTool> {
    match item {
        PanelItem::Button {
            tool,
            style: ButtonStyle::SmallWithText,
        } => Some(MoreTool {
            tool: tool_def(tool, intern)?,
            options: &[],
        }),
        PanelItem::Split(split) => {
            let (first, rest) = split.tools.split_first()?;
            let options: Vec<(&'static str, &'static str)> = rest
                .iter()
                .map(|t| (intern(run_line(t)), intern(tool_text(t))))
                .collect();
            Some(MoreTool {
                tool: tool_def(first, intern)?,
                options: Box::leak(options.into_boxed_slice()),
            })
        }
        _ => None,
    }
}

/// CUI panel `panel` on tab `module` as the ribbon's own panel, when it is
/// in a shape the ribbon draws itself.
pub fn to_native(panel: &RibbonPanelDef, module: &str, intern: Intern<'_>) -> Option<Native> {
    let main = panel.main_rows();
    let [first] = main else {
        return None;
    };
    let title = intern(if panel.title.trim().is_empty() {
        &panel.alias
    } else {
        &panel.title
    });
    let key = crate::modules::panel_extras::panel_key(module, title);
    let mut tools = Vec::new();
    let mut trail = Vec::new();
    for item in &first.items {
        match item {
            PanelItem::Control(kind) if Some(*kind) == trail_for(&key) => trail.push(*kind),
            item => tools.push(item_to_ribbon(item, intern)?),
        }
    }
    let extras = if panel.slide_id.is_empty() {
        if panel.launcher.is_some() || !panel.slideout_rows().is_empty() {
            return None;
        }
        None
    } else {
        let mut more = Vec::new();
        let mut layout = Layout::Grid;
        let rows = panel.slideout_rows();
        for (n, row) in rows.iter().enumerate() {
            if n + 1 == rows.len() && row.title.is_empty() {
                if let Some(found) = single_control(row).and_then(control_layout) {
                    layout = found;
                    continue;
                }
            }
            more.push(MoreGroup {
                title: intern(&row.title),
                tools: row
                    .items
                    .iter()
                    .map(|item| more_tool(item, intern))
                    .collect::<Option<_>>()?,
            });
        }
        Some(PanelExtras {
            more,
            dialog: panel.launcher.as_deref().map(intern),
            dialog_label: intern(&panel.launcher_label),
            launcher: intern(&panel.launcher_anchor),
            key: intern(&key),
            id: intern(&panel.slide_id),
            layout,
        })
    };
    Some(Native {
        group: RibbonGroup { title, tools },
        extras,
        trail,
    })
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
