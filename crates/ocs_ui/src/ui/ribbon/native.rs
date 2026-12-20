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

/// Hands out a slide-out tool's submenu as `'static`, each list once.
pub type InternList<'a> =
    &'a dyn Fn(Vec<(&'static str, &'static str)>) -> &'static [(&'static str, &'static str)];

/// An [`Intern`] for tables made once for the whole run (the command
/// table, the shipped slide-outs): the text is kept until the app ends.
pub(crate) fn keep(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

/// The [`InternList`] beside [`keep`].
pub(crate) fn keep_list(
    list: Vec<(&'static str, &'static str)>,
) -> &'static [(&'static str, &'static str)] {
    Box::leak(list.into_boxed_slice())
}

/// A CUI panel as the ribbon's own panel.
pub struct Native {
    pub group: RibbonGroup,
    /// Its slide-out and launcher, when it has either.
    pub extras: Option<PanelExtras>,
    /// The controls at the end of its first row the host draws after the
    /// buttons (the text editor's lists, the visibility states).
    pub trail: Vec<ControlKind>,
}

/// The CUI's ID of the tab of module `module`: `block_editor` →
/// `rtBlockEditor`.
pub fn tab_alias(module: &str) -> String {
    format!("rt{}", pascal(module))
}

/// The module of shipped tab `alias`: `rtBlockEditor` → `block_editor`.
pub fn tab_module(alias: &str) -> Option<String> {
    let name = alias.strip_prefix("rt")?;
    let mut out = String::new();
    for (n, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if n > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else if c.is_ascii_alphanumeric() {
            out.push(c);
        } else {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The CUI's ID of panel `title` on the tab of `module`: `rpDrawModify`.
pub fn panel_alias(module: &str, title: &str) -> String {
    format!("rp{}{}", pascal(module), pascal(title))
}

/// `block_editor`, `Object Snap` → `BlockEditor`, `ObjectSnap`.
fn pascal(text: &str) -> String {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map_or(String::new(), |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        })
        .collect()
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
    let mut items = columns_of(&group.tools);
    if let Some(kind) = trail_for(key) {
        items.push(PanelItem::control(kind));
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
                items: vec![PanelItem::control(kind)],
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
        keytip: String::new(),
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

/// Whether the ribbon stacks `item` with the small items beside it, three
/// to a column.
fn is_small(item: &RibbonItem) -> bool {
    matches!(
        item,
        RibbonItem::Tool(_)
            | RibbonItem::LabeledTool(_)
            | RibbonItem::Dropdown { .. }
            | RibbonItem::LabeledDropdown { .. }
    )
}

/// `tools` as a CUI row as the ribbon lays them out: each run of small
/// items in columns of up to three, a column a sub-panel with one item per
/// row; the other items as they are.
fn columns_of(tools: &[RibbonItem]) -> Vec<PanelItem> {
    let mut out = Vec::new();
    let mut column: Vec<PanelRow> = Vec::new();
    let flush = |column: &mut Vec<PanelRow>, out: &mut Vec<PanelItem>| {
        if !column.is_empty() {
            out.push(PanelItem::sub(std::mem::take(column)));
        }
    };
    for item in tools {
        if is_small(item) {
            column.push(PanelRow {
                items: vec![item_to_cui(item)],
                title: String::new(),
            });
            if column.len() == 3 {
                flush(&mut column, &mut out);
            }
        } else if let RibbonItem::PropertiesGroup { match_prop } = item {
            // As the reference has it: the match button, then a row per
            // list, each led by its property's command.
            flush(&mut column, &mut out);
            out.push(button(match_prop, ButtonStyle::LargeVertical));
            out.push(PanelItem::sub(
                PROPERTY_ROWS
                    .iter()
                    .map(|&(command, label, kind, icon)| {
                        row(vec![
                            PanelItem::Button {
                                tool: listed_tool(command, label, IconKind::Svg(icon)),
                                style: ButtonStyle::SmallWithoutText,
                            },
                            PanelItem::control(kind),
                        ])
                    })
                    .collect(),
            ));
        } else {
            flush(&mut column, &mut out);
            out.push(item_to_cui(item));
        }
    }
    flush(&mut column, &mut out);
    out
}

/// The rows of the Properties panel's lists: each list's command, its
/// name, the list and the picture its button shows.
const PROPERTY_ROWS: [(&str, &str, ControlKind, &[u8]); 3] = [
    (
        "COLOR",
        "Color...",
        ControlKind::Color,
        super::widgets::PROP_COLOR_ICON,
    ),
    (
        "LINETYPE",
        "Linetype...",
        ControlKind::Linetype,
        super::widgets::PROP_LINETYPE_ICON,
    ),
    (
        "LWEIGHT",
        "Lineweight...",
        ControlKind::Lineweight,
        super::widgets::PROP_LW_ICON,
    ),
];

/// Whether `rows` are the Properties panel's lists, each led by its
/// property's command (see [`PROPERTY_ROWS`]).
fn property_rows(rows: &[PanelRow]) -> bool {
    rows.len() == PROPERTY_ROWS.len()
        && rows.iter().zip(PROPERTY_ROWS).all(|(row, (command, _, kind, _))| {
            matches!(
                row.items.as_slice(),
                [PanelItem::Button { tool, .. }, PanelItem::Control { kind: k, .. }]
                    if *k == kind && run_line(tool).eq_ignore_ascii_case(command)
            )
        })
}

/// A column of small items (see [`columns_of`]) as the ribbon's items.
fn column_items(rows: &[PanelRow], intern: Intern<'_>) -> Option<Vec<RibbonItem>> {
    if rows.is_empty() || rows.len() > 3 {
        return None;
    }
    rows.iter()
        .map(|row| match row.items.as_slice() {
            [item] => item_to_ribbon(item, intern).filter(is_small),
            _ => None,
        })
        .collect()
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
            PanelItem::sub(rows)
        }
        RibbonItem::LayerComboGroup { row2, row3 } => PanelItem::sub(vec![
            row(vec![PanelItem::control(ControlKind::Layer)]),
            small_row(row2),
            small_row(row3),
        ]),
        RibbonItem::PropertiesGroup { match_prop } => PanelItem::sub(vec![
            row(vec![button(match_prop, ButtonStyle::LargeVertical)]),
            row(vec![PanelItem::control(ControlKind::Color)]),
            row(vec![PanelItem::control(ControlKind::Linetype)]),
            row(vec![PanelItem::control(ControlKind::Lineweight)]),
        ]),
        RibbonItem::StyleComboGroup {
            style_key, rows, ..
        } => {
            let mut sub = vec![row(vec![PanelItem::control(style_control(*style_key))])];
            sub.extend(rows.iter().map(|r| small_row(r)));
            PanelItem::sub(sub)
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
    let style = if more.labelled {
        ButtonStyle::SmallWithText
    } else {
        ButtonStyle::SmallWithoutText
    };
    if more.options.is_empty() {
        return button(&more.tool, style);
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
        keytip: String::new(),
        id: String::new(),
        title: String::new(),
        tools,
        breaks: Vec::new(),
        style,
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

/// A tool's icon: its picture, else (a name OCS has no picture for) its
/// command's.
fn tool_icon(tool: &Tool, intern: Intern<'_>) -> Option<IconKind> {
    match &tool.small {
        Some(Image::Builtin(_)) => crate::ui::cui::tool_icon(tool).map(IconKind::Svg),
        image => image_icon(image.as_ref(), intern),
    }
}

/// The command line `tool` runs, without the cancels in front.
pub(super) fn run_line(tool: &Tool) -> &str {
    let line = crate::ui::cui::xml::plain_line(&tool.command);
    // The Text Editor's `_MTED` has its `_` in its name: kept. The line
    // is the end of the macro, so the `_` is just before it.
    if line.split_whitespace().next() == Some("MTED") {
        let command = tool.command.trim_end();
        let at = command.len() - line.len();
        if command[..at].ends_with('_') {
            return &command[at - 1..];
        }
    }
    line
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
    // A toggle is drawn as the user's (the ribbon's own buttons have
    // none); key tips are read beside (`keytips::cui_codes`).
    if tool.toggle.is_some() {
        return None;
    }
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
        icon: tool_icon(tool, intern)?,
        event,
    })
}

fn listed(tool: &Tool, intern: Intern<'_>) -> (&'static str, &'static str, IconKind) {
    (
        intern(run_line(tool)),
        intern(tool_text(tool)),
        tool_icon(tool, intern).unwrap_or(IconKind::Glyph("")),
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
        [PanelItem::Control { kind, .. }] => Some(*kind),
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
    if split.tools.iter().any(|t| t.toggle.is_some()) {
        return None;
    }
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
        // A centred sub-panel is drawn as the user's panels draw it.
        PanelItem::SubPanel(rows) if !rows.top_justify => None,
        PanelItem::SubPanel(rows) => sub_to_item(rows, intern),
        PanelItem::Control { .. } | PanelItem::Separator | PanelItem::Kept(_) => None,
    }
}

fn more_tool(item: &PanelItem, intern: Intern<'_>, lists: InternList<'_>) -> Option<MoreTool> {
    match item {
        PanelItem::Button {
            tool,
            style: style @ (ButtonStyle::SmallWithText | ButtonStyle::SmallWithoutText),
        } => Some(MoreTool {
            tool: tool_def(tool, intern)?,
            options: &[],
            labelled: *style == ButtonStyle::SmallWithText,
        }),
        PanelItem::Split(split) => {
            let (first, rest) = split.tools.split_first()?;
            let options: Vec<(&'static str, &'static str)> = rest
                .iter()
                .map(|t| (intern(run_line(t)), intern(tool_text(t))))
                .collect();
            Some(MoreTool {
                tool: tool_def(first, intern)?,
                options: lists(options),
                labelled: split.style != ButtonStyle::SmallWithoutText,
            })
        }
        _ => None,
    }
}

/// A panel of a ribbon tab of `main.cui` in the ribbon's own shape, made
/// once (see [`shipped`]).
pub struct Shipped {
    /// The panel's alias in `main.cui`.
    pub alias: &'static str,
    /// The module id of its tab (`draw`).
    pub module: String,
    /// Whether its tab is one of the tabs that come with OCS (not My Tools
    /// or Layout).
    pub on_shipped_tab: bool,
    pub native: Native,
}

/// Every panel of `main.cui`'s ribbon tabs in the ribbon's own shape, in
/// tab order, converted once for the whole run: the ribbon, the command
/// table and the slide-outs all read it.
pub fn shipped() -> &'static [Shipped] {
    static SHIPPED: std::sync::OnceLock<Vec<Shipped>> = std::sync::OnceLock::new();
    SHIPPED.get_or_init(|| {
        let main = crate::ui::cui::main_cui();
        let mut out = Vec::new();
        for tab in &main.ribbon_tabs {
            let Some(module) = tab_module(&tab.alias) else {
                continue;
            };
            let on_shipped_tab = super::user_tabs::shipped_module(&tab.alias).is_some();
            for alias in &tab.panels {
                let Some(panel) = main.ribbon_panel(alias) else {
                    continue;
                };
                if let Some(native) = to_native(panel, &module, &keep, &keep_list) {
                    out.push(Shipped {
                        alias: panel.alias.as_str(),
                        module: module.clone(),
                        on_shipped_tab,
                        native,
                    });
                }
            }
        }
        out
    })
}

/// CUI panel `panel` on tab `module` as the ribbon's own panel, when it is
/// in a shape the ribbon draws itself.
pub fn to_native(
    panel: &RibbonPanelDef,
    module: &str,
    intern: Intern<'_>,
    lists: InternList<'_>,
) -> Option<Native> {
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
    let mut items = first.items.iter().peekable();
    while let Some(item) = items.next() {
        // The match button and the lists beside it: the Properties panel.
        if let PanelItem::Button {
            tool,
            style: ButtonStyle::LargeVertical,
        } = item
        {
            if let Some(PanelItem::SubPanel(rows)) = items.peek() {
                if rows.top_justify && property_rows(rows) {
                    tools.push(RibbonItem::PropertiesGroup {
                        match_prop: tool_def(tool, intern)?,
                    });
                    items.next();
                    continue;
                }
            }
        }
        match item {
            PanelItem::Control { kind, .. } if Some(*kind) == trail_for(&key) => trail.push(*kind),
            PanelItem::SubPanel(rows)
                if rows.top_justify && column_items(rows, intern).is_some() =>
            {
                tools.extend(column_items(rows, intern)?)
            }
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
                    .map(|item| more_tool(item, intern, lists))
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

fn print_icon(icon: &IconKind) -> String {
    match icon {
        IconKind::Glyph(text) => format!("glyph {text:?}"),
        IconKind::Svg(bytes) => format!(
            "svg {}",
            crate::ui::icons::builtin_icon_name(bytes).unwrap_or("UNNAMED")
        ),
    }
}

fn print_def(def: &ToolDef) -> String {
    format!(
        "{}|{}|{}|{:?}",
        def.id,
        def.label,
        print_icon(&def.icon),
        def.event
    )
}

fn print_list(items: &[(&str, &str, IconKind)]) -> String {
    items
        .iter()
        .map(|(c, l, i)| format!("{c}|{l}|{}", print_icon(i)))
        .collect::<Vec<_>>()
        .join("; ")
}

fn print_defs(defs: &[ToolDef]) -> String {
    defs.iter().map(print_def).collect::<Vec<_>>().join("; ")
}

/// What a ribbon item is, written out: equal text, equal item.
pub(super) fn print_item(item: &RibbonItem) -> String {
    match item {
        RibbonItem::Tool(d) => format!("Tool {}", print_def(d)),
        RibbonItem::LabeledTool(d) => format!("LabeledTool {}", print_def(d)),
        RibbonItem::LargeTool(d) => format!("LargeTool {}", print_def(d)),
        RibbonItem::Dropdown {
            id,
            icon: i,
            items,
            default,
        } => format!(
            "Dropdown {id} {} [{}] {default}",
            print_icon(i),
            print_list(items)
        ),
        RibbonItem::LabeledDropdown {
            id,
            label,
            icon: i,
            items,
            default,
        } => format!(
            "LabeledDropdown {id} {label:?} {} [{}] {default}",
            print_icon(i),
            print_list(items)
        ),
        RibbonItem::LargeDropdown {
            id,
            label,
            icon: i,
            items,
            default,
        } => format!(
            "LargeDropdown {id} {label:?} {} [{}] {default}",
            print_icon(i),
            print_list(items)
        ),
        RibbonItem::ToolGrid { columns } => format!(
            "ToolGrid {}",
            columns
                .iter()
                .map(|c| format!("[{}]", print_defs(c)))
                .collect::<String>()
        ),
        RibbonItem::LayerComboGroup { row2, row3 } => {
            format!("Layers [{}] [{}]", print_defs(row2), print_defs(row3))
        }
        RibbonItem::PropertiesGroup { match_prop } => {
            format!("Properties {}", print_def(match_prop))
        }
        RibbonItem::StyleComboGroup {
            style_key,
            combo_id,
            manager_cmd,
            rows,
        } => format!(
            "Style {style_key:?} {combo_id} {manager_cmd:?} {}",
            rows.iter()
                .map(|r| format!("[{}]", print_defs(r)))
                .collect::<String>()
        ),
    }
}

/// What a panel is, written out: equal text, equal panel.
pub fn print_group(group: &RibbonGroup) -> Vec<String> {
    let mut out = vec![format!("title {}", group.title)];
    out.extend(group.tools.iter().map(print_item));
    out
}

/// What a slide-out and launcher are, written out.
pub fn print_extras(extras: Option<&PanelExtras>) -> String {
    let Some(e) = extras else {
        return "none".into();
    };
    let more: Vec<String> = e
        .more
        .iter()
        .map(|g| {
            let tools: Vec<String> = g
                .tools
                .iter()
                .map(|t| format!("{} {:?}", print_def(&t.tool), t.options))
                .collect();
            format!("{:?}: {}", g.title, tools.join("; "))
        })
        .collect();
    format!(
        "dialog {:?} label {:?} launcher {:?} key {} id {} layout {:?} more {more:?}",
        e.dialog, e.dialog_label, e.launcher, e.key, e.id, e.layout
    )
}

#[cfg(test)]
#[path = "native_tests.rs"]
mod tests;
