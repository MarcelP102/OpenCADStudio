//! The user's own ribbon panels ([`crate::ui::cui::ribbon`]) on the ribbon.
//!
//! A panel is turned into the ribbon's own items ([`RibbonItem`]), drawn by
//! the same widgets as the panels that come with OCS: buttons, split
//! buttons with their lists, lists, the title strip, the slide-out and its
//! footer. What the shipped panels have no form for is laid out here: rows
//! above one another, sub-panels, separators, and the slide-out's rows.
//!
//! The ribbon's items want `'static` text. Each distinct text is kept once
//! for the whole run (`Ribbon::name`): drawing a panel again, or applying
//! it again, keeps nothing new.

use iced::widget::{column, container, row, Space};
use iced::{Element, Length, Padding, Theme};

use super::collapse::{Level, Panel};
use super::draw_panel::{self, FooterParts, SlideLook};
use super::widgets::{self, RenderCtx, LARGE_H, ROW_GAP, ROW_H, SMALL_W};
use super::{dropdown_backdrop, position_ribbon_dropdown, Ribbon, Strip};
use crate::modules::{IconKind, ModuleEvent, RibbonGroup, RibbonItem, ToolDef};
use crate::ui::cui::ribbon::{
    ButtonStyle, PanelItem, PanelRow, RibbonPanelDef, RowPath, SplitBehavior, SplitDef,
};
use crate::ui::cui::{ControlKind, Tool};
use crate::ui::message::Message;
use crate::ui::style::{chrome, ribbon_metrics as metrics};
use crate::ui::wrap_bar::{recent_bounds, PosReport};
use ocs_plugin_api::ribbon::FOLLOW_CHOSEN;

/// The slide-out of a panel: `uslide:<scope>/<panel>`.
pub(super) const SLIDE: &str = "uslide:";

/// Width of a list in a panel row.
const CONTROL_W: f32 = 160.0;
/// Width of the layer list in a panel row.
const LAYER_CONTROL_W: f32 = metrics::LAYER_LIST_W;

/// The id of the module of the user's tab `alias`.
pub fn tab_module_id(alias: &str) -> String {
    format!("user:{alias}")
}

/// The command a macro starts: `^C^C_LINE 0,0` gives `LINE`.
pub fn command_verb(command: &str) -> &str {
    run_line(command)
        .trim_start_matches(['_', '.', '\''])
        .split([' ', '\t', '\n', ';', '\\'])
        .find(|word| !word.is_empty())
        .unwrap_or("")
}

/// The command line a tool runs: its macro without the leading `^C^C`
/// (starting a command cancels the running one anyway).
pub(super) fn run_line(command: &str) -> &str {
    crate::ui::cui::xml::plain_line(command)
}

/// A tool's shown name, untranslated: its title, else its command's ribbon
/// label, else its command. The ribbon translates it when it draws it.
fn raw_label(tool: &Tool) -> String {
    if !tool.title.trim().is_empty() {
        return tool.title.clone();
    }
    let verb = command_verb(&tool.command).to_ascii_uppercase();
    match crate::ui::command_table::ribbon_commands().get(&verb) {
        Some((label, _)) => label.to_string(),
        None => tool.command.trim().to_string(),
    }
}

/// A tool's shown name, translated.
pub fn tool_label(tool: &Tool) -> String {
    crate::t!(&raw_label(tool)).replace('\n', " ")
}

/// A tool's picture: its own, else its command's ribbon icon, else a plain
/// one.
/// A tool's own picture, if it names one: the large one (else the small)
/// for a `large` button.
fn own_icon(tool: &Tool, large: bool) -> Option<&'static [u8]> {
    let image = if large {
        tool.large.as_ref().or(tool.small.as_ref())
    } else {
        tool.small.as_ref()
    };
    image.and_then(crate::ui::cui::Image::picture)
}

/// One thing of a panel row, as the ribbon draws it.
#[derive(Clone)]
pub(super) enum Part {
    /// A ribbon item; `large` while it takes the panel's height.
    Item {
        item: RibbonItem,
        large: bool,
    },
    /// A button in the large style with its name beside the picture: a
    /// large picture, the name to its right.
    Wide(ToolDef),
    Control(ControlKind, crate::ui::cui::ribbon::ControlWidth),
    /// Its rows, and whether they sit at the top (off: centred).
    SubPanel(Vec<Vec<Part>>, bool),
    Separator,
}

/// One of the user's panels, ready for the ribbon.
#[derive(Clone)]
pub(super) struct Built {
    pub alias: String,
    /// Its panel key on its tab, which pins and the slide-out state use.
    pub key: &'static str,
    /// Its items, for what looks a panel's items up (dropdown lists, key
    /// tips, search, the tab a running tool is on).
    pub group: RibbonGroup,
    /// The rows always shown, and those of the slide-out.
    pub main: Vec<Vec<Part>>,
    pub slide: Vec<Vec<Part>>,
    /// The slide-out's dropdown id, when it has one.
    pub slide_id: Option<&'static str>,
    /// The launcher: its command and its key tip anchor.
    pub launcher: Option<(&'static str, &'static str)>,
}

impl Ribbon {
    /// `text` as `'static`, kept once for the whole run.
    pub(super) fn name(&self, text: &str) -> &'static str {
        if let Some(name) = self.user_names.borrow().get(text) {
            return name;
        }
        let name: &'static str = Box::leak(text.to_string().into_boxed_str());
        self.user_names.borrow_mut().insert(text.to_string(), name);
        name
    }

    /// The picture a tool of the user's shows: its own, else its command's
    /// icon in the shipped modules, else that of a loaded module (an
    /// add-on's tool, whose picture comes only with the add-on), else the
    /// placeholder.
    fn icon_of(&self, tool: &Tool, large: bool) -> IconKind {
        let verb = command_verb(&tool.command);
        let bytes = own_icon(tool, large)
            .or_else(|| crate::ui::command_table::command_icon(verb))
            .or_else(|| self.module_icon(verb));
        IconKind::Svg(bytes.unwrap_or_else(crate::ui::toolbars::button::placeholder_icon))
    }

    /// The icon a loaded module's tool for command `verb` shows.
    fn module_icon(&self, verb: &str) -> Option<&'static [u8]> {
        let matches = |def: &ToolDef| {
            let command = match &def.event {
                ModuleEvent::Command(command) => command.as_str(),
                _ => def.id,
            };
            command_verb(command).eq_ignore_ascii_case(verb) || def.id.eq_ignore_ascii_case(verb)
        };
        let svg = |icon: IconKind| match icon {
            IconKind::Svg(bytes) => Some(bytes),
            IconKind::Glyph(_) => None,
        };
        for module in &self.modules {
            for group in module.ribbon_groups() {
                for item in &group.tools {
                    let found = match item {
                        RibbonItem::Tool(def)
                        | RibbonItem::LabeledTool(def)
                        | RibbonItem::LargeTool(def) => matches(def).then_some(def.icon),
                        RibbonItem::Dropdown { items, .. }
                        | RibbonItem::LabeledDropdown { items, .. }
                        | RibbonItem::LargeDropdown { items, .. } => items
                            .iter()
                            .find(|(command, _, _)| {
                                command_verb(command).eq_ignore_ascii_case(verb)
                            })
                            .map(|(_, _, icon)| *icon),
                        _ => None,
                    };
                    if let Some(bytes) = found.and_then(svg) {
                        return Some(bytes);
                    }
                }
            }
        }
        None
    }

    fn tool_def(&self, tool: &Tool, large: bool, label: bool) -> ToolDef {
        let line = run_line(&tool.command);
        ToolDef {
            id: match &tool.toggle {
                Some(state) => self.toggle_id(state, line),
                None => self.name(line),
            },
            label: if label {
                self.name(&raw_label(tool))
            } else {
                ""
            },
            icon: self.icon_of(tool, large),
            // The macro as it is: the runner reads its cancels and pauses.
            event: ModuleEvent::Command(tool.command.trim().to_string()),
        }
    }

    fn split_item(&self, scope: &str, alias: &str, split: &SplitDef) -> RibbonItem {
        let id = self.name(&format!("usplit:{scope}/{alias}/{}", split.id));
        let large = matches!(
            split.style,
            ButtonStyle::LargeVertical
                | ButtonStyle::LargeWithoutText
                | ButtonStyle::LargeHorizontal
        );
        let items: Vec<(&'static str, &'static str, IconKind)> = split
            .tools
            .iter()
            .map(|tool| {
                (
                    self.name(run_line(&tool.command)),
                    self.name(&raw_label(tool)),
                    self.icon_of(tool, large),
                )
            })
            .collect();
        let first = items.first().map_or("", |(command, _, _)| *command);
        let icon = items.first().map_or(
            IconKind::Svg(crate::ui::toolbars::button::placeholder_icon()),
            |(_, _, icon)| *icon,
        );
        let text = if split.title.trim().is_empty() {
            items.first().map_or("", |(_, label, _)| *label)
        } else {
            self.name(&split.title)
        };
        if split.behavior == SplitBehavior::NoFollow {
            self.no_follow.borrow_mut().insert(id);
        }
        match split.style {
            ButtonStyle::SmallWithoutText => RibbonItem::Dropdown {
                id,
                icon,
                items,
                default: first,
            },
            ButtonStyle::SmallWithText => RibbonItem::LabeledDropdown {
                id,
                label: text,
                icon,
                items,
                // No default: the face opens the list and keeps its picture.
                default: if split.behavior == SplitBehavior::NoFollow {
                    ""
                } else {
                    first
                },
            },
            _ => RibbonItem::LargeDropdown {
                id,
                label: match (split.style, split.behavior) {
                    (ButtonStyle::LargeWithoutText, _) => "",
                    (_, SplitBehavior::Follow) => FOLLOW_CHOSEN,
                    _ => text,
                },
                icon,
                items,
                default: first,
            },
        }
    }

    fn parts(&self, scope: &str, alias: &str, rows: &[PanelRow]) -> Vec<Vec<Part>> {
        rows.iter()
            .map(|row| {
                row.items
                    .iter()
                    .filter_map(|item| match item {
                        // An item OCS does not know is left out.
                        PanelItem::Kept(_) => None,
                        item => Some(item),
                    })
                    .map(|item| match item {
                        PanelItem::Button { tool, style } => {
                            let (item, large) = match style {
                                ButtonStyle::LargeVertical => {
                                    (RibbonItem::LargeTool(self.tool_def(tool, true, true)), true)
                                }
                                ButtonStyle::LargeWithoutText => (
                                    RibbonItem::LargeTool(self.tool_def(tool, true, false)),
                                    true,
                                ),
                                ButtonStyle::LargeHorizontal => {
                                    return Part::Wide(self.tool_def(tool, true, true));
                                }
                                ButtonStyle::SmallWithText => (
                                    RibbonItem::LabeledTool(self.tool_def(tool, false, true)),
                                    false,
                                ),
                                ButtonStyle::SmallWithoutText => {
                                    (RibbonItem::Tool(self.tool_def(tool, false, true)), false)
                                }
                            };
                            Part::Item { item, large }
                        }
                        PanelItem::Split(split) => {
                            let item = self.split_item(scope, alias, split);
                            let large = matches!(item, RibbonItem::LargeDropdown { .. });
                            Part::Item { item, large }
                        }
                        PanelItem::Control { kind, width, .. } => Part::Control(*kind, *width),
                        PanelItem::SubPanel(rows) => {
                            Part::SubPanel(self.parts(scope, alias, rows), rows.top_justify)
                        }
                        PanelItem::Separator | PanelItem::Kept(_) => Part::Separator,
                    })
                    .collect()
            })
            .collect()
    }

    /// Panel `def` ready for the ribbon; `scope` keeps the ids of the
    /// Customize window's preview apart from the ribbon's.
    pub(super) fn build_user_panel(
        &self,
        def: &RibbonPanelDef,
        scope: &str,
        module: &str,
    ) -> Built {
        let main = self.parts(scope, &def.alias, def.main_rows());
        let slide = self.parts(scope, &def.alias, def.slideout_rows());
        fn collect(rows: &[Vec<Part>], out: &mut Vec<RibbonItem>) {
            for part in rows.iter().flatten() {
                match part {
                    Part::Item { item, .. } => out.push(item.clone()),
                    Part::Wide(tool) => out.push(RibbonItem::LabeledTool(tool.clone())),
                    Part::SubPanel(rows, _) => collect(rows, out),
                    Part::Control(..) | Part::Separator => {}
                }
            }
        }
        let mut tools = Vec::new();
        collect(&main, &mut tools);
        collect(&slide, &mut tools);
        let title = if def.title.trim().is_empty() {
            &def.alias
        } else {
            &def.title
        };
        Built {
            alias: def.alias.clone(),
            key: self.name(&super::extras::panel_key(module, title)),
            group: RibbonGroup {
                title: self.name(title),
                tools,
            },
            // A slide-out of empty rows shows no arrow.
            slide_id: slide
                .iter()
                .any(|row| !row.is_empty())
                .then(|| self.name(&format!("{SLIDE}{scope}/{}", def.alias))),
            launcher: def.launcher.as_deref().map(|command| {
                (
                    self.name(run_line(command)),
                    self.name(&format!("ulaunch:{scope}/{}", def.alias)),
                )
            }),
            main,
            slide,
        }
    }

    /// The user's panel shown as `title` on tab `module`, if it is one.
    pub(super) fn user_layout(&self, module: &str, title: &str) -> Option<&Built> {
        self.user_built
            .iter()
            .find(|(id, built)| *id == module && built.group.title == title)
            .map(|(_, built)| built)
    }

    /// The lists and boxes panel `built` holds, in its rows and its
    /// slide-out.
    pub(super) fn built_controls(built: &Built) -> Vec<ControlKind> {
        fn walk(rows: &[Vec<Part>], out: &mut Vec<ControlKind>) {
            for part in rows.iter().flatten() {
                match part {
                    Part::Control(kind, _) => out.push(*kind),
                    Part::SubPanel(rows, _) => walk(rows, out),
                    _ => {}
                }
            }
        }
        let mut out = Vec::new();
        walk(&built.main, &mut out);
        walk(&built.slide, &mut out);
        out
    }

    /// How the slide-out of `built` shows: open while it, or a list opened
    /// from it, is.
    pub(super) fn user_slide_look(&self, built: &Built) -> SlideLook {
        let Some(slide) = built.slide_id else {
            return SlideLook::Closed;
        };
        if self.layout.pinned_slideouts.contains(built.key) {
            return SlideLook::Pinned;
        }
        match self.open_dropdown.as_deref() {
            Some(open) if open == slide || slide_holds(built, open) => SlideLook::Open,
            _ => SlideLook::Closed,
        }
    }

    /// The panel key of the user's slide-out `open` is, or that a list
    /// opened from it belongs to.
    pub(super) fn user_slide_key(&self, open: &str) -> Option<&'static str> {
        self.user_built
            .iter()
            .find(|(_, built)| built.slide_id == Some(open) || slide_holds(built, open))
            .map(|(_, built)| built.key)
    }

    /// `rows` laid out: rows above one another, each item drawn by the
    /// ribbon's own widgets; `compact` draws large items small. With a
    /// `pick` (a preview), each item is a target to pick, its rows counted
    /// from the panel's row `first`.
    fn user_rows<'a>(
        &'a self,
        rows: &[Vec<Part>],
        ctx: &RenderCtx<'_>,
        compact: bool,
        pick: Option<(&PanelPick<'_>, usize)>,
    ) -> Element<'a, Message> {
        if rows.iter().all(Vec::is_empty) {
            return Space::new().width(SMALL_W).height(ROW_H).into();
        }
        column(rows.iter().enumerate().map(|(index, parts)| {
            let pick = pick.map(|(pick, first)| (pick, vec![first + index]));
            self.user_row(parts, ctx, compact, 0, pick)
        }))
        .spacing(ROW_GAP)
        .into()
    }

    /// One row of `parts`; with a `pick`, the row's path in the panel.
    fn user_row<'a>(
        &'a self,
        parts: &[Part],
        ctx: &RenderCtx<'_>,
        compact: bool,
        depth: usize,
        pick: Option<(&PanelPick<'_>, RowPath)>,
    ) -> Element<'a, Message> {
        // A sub-panel's `row`th row: its path below item `item`.
        let sub = |item: usize, row: usize| {
            pick.as_ref().map(|(pick, path)| {
                let mut path = path.clone();
                path.extend([item, row]);
                (*pick, path)
            })
        };
        let items = parts
            .iter()
            .enumerate()
            .map(|(item, part)| -> Element<'a, Message> {
                let element: Element<'a, Message> = match part {
                    Part::Item { item, large } if *large && !compact && depth == 0 => {
                        widgets::render_large(item, ctx)
                    }
                    Part::Item { item, .. } => small_part(item, ctx),
                    Part::Wide(tool) if !compact && depth == 0 => {
                        widgets::render_large_horizontal(tool, ctx)
                    }
                    // In a sub-panel or a narrow panel: a row with its name.
                    Part::Wide(tool) => small_part(&RibbonItem::LabeledTool(tool.clone()), ctx),
                    Part::Control(kind, width) => self.user_control(*kind, *width, ctx),
                    // Rows of one icon button each stack as the shipped panels
                    // stack them: all as wide as the widest.
                    Part::SubPanel(rows, true)
                        if rows.iter().all(|parts| {
                            matches!(
                                parts.as_slice(),
                                [Part::Item {
                                    item: RibbonItem::Tool(_) | RibbonItem::Dropdown { .. },
                                    ..
                                }]
                            )
                        }) =>
                    {
                        return super::stretch_column::StretchColumn::new(
                            rows.iter()
                                .enumerate()
                                .map(|(row, parts)| {
                                    self.user_row(parts, ctx, compact, depth + 1, sub(item, row))
                                })
                                .collect(),
                            ROW_GAP,
                        )
                        .into();
                    }
                    Part::SubPanel(rows, top) => {
                        let stack = column(rows.iter().enumerate().map(|(row, parts)| {
                            self.user_row(parts, ctx, compact, depth + 1, sub(item, row))
                        }))
                        .spacing(ROW_GAP);
                        return if *top || depth > 0 {
                            stack.into()
                        } else {
                            // Centred in the height of the panel's rows.
                            container(stack)
                                .height(LARGE_H)
                                .align_y(iced::Center)
                                .into()
                        };
                    }
                    Part::Separator => separator(if depth == 0 { LARGE_H } else { ROW_H }),
                };
                // In a preview each item is a target to pick (a sub-panel's
                // items are, not the sub-panel).
                match &pick {
                    Some((pick, path)) => {
                        let part = crate::ui::cui::ribbon::Part::Item(path.clone(), item);
                        let picked = pick.picked == Some(&part);
                        crate::ui::kit::pick_target(element, (pick.on_pick)(part), picked)
                    }
                    None => element,
                }
            });
        row(items).spacing(2).align_y(iced::Top).into()
    }

    /// A control the ribbon's own widgets draw wherever it sits (a ribbon
    /// panel, the Quick Access Toolbar, a toolbar): the text find and
    /// height boxes, the text layer list and the xref fading row, `width`
    /// px across.
    pub fn control_widget(&self, kind: ControlKind, width: f32) -> Option<Element<'_, Message>> {
        Some(match kind {
            ControlKind::XrefFade => super::draw_panel::fade_row(self.xref_fade, "xref"),
            ControlKind::TextFind => container(widgets::text_find_box(&self.text_find))
                .width(width)
                .into(),
            ControlKind::TextHeight => container(widgets::text_height_box(&self.text_height))
                .width(width)
                .into(),
            _ => return None,
        })
    }

    /// Sets the Quick Access Toolbar's lists the app fills from the drawing,
    /// each with whether it is open, before the ribbon is drawn.
    pub fn set_qat_lists(&self, lists: Vec<(crate::ui::toolbars::controls::ListControl, bool)>) {
        *self.qat_lists.borrow_mut() = lists;
    }

    /// A list in a row: the ribbon's own list, or for a list that reads the
    /// drawing on its own (views, UCSs, workspaces, scales, history) a
    /// button running its command.
    fn user_control<'a>(
        &'a self,
        kind: ControlKind,
        width: crate::ui::cui::ribbon::ControlWidth,
        ctx: &RenderCtx<'_>,
    ) -> Element<'a, Message> {
        use crate::ui::toolbars::controls::ribbon_list;
        // The text editor's lists, the xref fading row and the text layer
        // list are drawn by the widgets that draw them on the shipped tabs.
        let special = match kind {
            ControlKind::TextStyleGallery
            | ControlKind::TextFormatLists
            | ControlKind::TextFormat => Some(
                super::text_editor::control(kind)
                    .unwrap_or_else(|| iced::widget::Space::new().into()),
            ),
            kind => self
                .control_widget(kind, width.clamp(CONTROL_W))
                .map(|element| container(element).center_y(Length::Fixed(ROW_H)).into()),
        };
        if let Some(element) = special {
            return element;
        }
        let element = match ribbon_list(kind) {
            Some(list) => {
                let width = width.clamp(if kind == ControlKind::Layer {
                    LAYER_CONTROL_W
                } else {
                    CONTROL_W
                });
                // The annotation layer lists show the layer icon and its
                // colour, as on the shipped tabs.
                let layer = match kind {
                    ControlKind::DimLayer => Some((
                        widgets::DIM_LAYER_COMBO,
                        &self.dim_layer,
                        self.dim_layer_color(),
                        "DIMLAYER",
                    )),
                    ControlKind::MleaderLayer => Some((
                        widgets::MLEADER_LAYER_COMBO,
                        &self.mleader_layer,
                        self.layer_color(&self.mleader_layer),
                        "MLEADERLAYER",
                    )),
                    ControlKind::TextLayer => Some((
                        widgets::TEXT_LAYER_COMBO,
                        &self.text_layer,
                        self.layer_color(&self.text_layer),
                        "TEXTLAYER",
                    )),
                    ControlKind::CenterLayer => Some((
                        widgets::CENTER_LAYER_COMBO,
                        &self.center_layer,
                        self.center_layer_color(),
                        "CENTERLAYER",
                    )),
                    _ => None,
                };
                match layer {
                    Some((id, layer, color, variable)) => container(widgets::layer_combo(
                        id,
                        layer,
                        color,
                        self.dropdown_open(id),
                        widgets::tool_tip_text(
                            &crate::ui::window::cui_editor::control_name(kind),
                            variable,
                        ),
                    ))
                    .width(width)
                    .into(),
                    // Right-clicked, a list offers to go on the toolbar.
                    None => super::ribbon_menu::tool_target(
                        Some(super::QatItem::Builtin(list)),
                        self.toolbar_list(list, "ribbon", width, false),
                    ),
                }
            }
            None => {
                let tool = Tool {
                    title: crate::ui::window::cui_editor::control_name(kind),
                    command: control_command(kind).to_string(),
                    ..Tool::default()
                };
                small_part(
                    &RibbonItem::LabeledTool(self.tool_def(&tool, false, true)),
                    ctx,
                )
            }
        };
        container(element).center_y(Length::Fixed(ROW_H)).into()
    }

    /// The panel `built` (key `key`) with its title strip, as the ribbon
    /// draws a panel; `compact` draws its large buttons small.
    #[allow(clippy::too_many_arguments)]
    fn user_group<'a>(
        &'a self,
        built: &Built,
        key: &str,
        compact: bool,
        strip: Strip,
        look: SlideLook,
        ctx: &RenderCtx<'_>,
        pick: Option<&PanelPick<'_>>,
    ) -> Element<'a, Message> {
        let body = container(self.user_rows(&built.main, ctx, compact, pick.map(|p| (p, 0))))
            .padding(Padding {
                top: metrics::CONTENT_PAD_TOP,
                right: metrics::CONTENT_PAD_SIDE,
                bottom: metrics::CONTENT_PAD_BOTTOM,
                left: metrics::CONTENT_PAD_SIDE,
            })
            .height(metrics::CONTENT_H);
        let strip_h = match strip {
            Strip::Titled => widgets::PANEL_TITLE_H,
            Strip::Thin | Strip::Peek => metrics::THIN_STRIP_H,
            Strip::Bare => 0.0,
        };
        let (title, launcher, press) = if strip_h > 0.0 {
            let title = draw_panel::user_group_title(
                built.group.title,
                built.slide_id,
                built.launcher,
                look,
                strip != Strip::Titled,
            );
            (Some(title.row), title.launcher, title.press)
        } else {
            (None, None, None)
        };
        // In a preview the title strip and its launcher do nothing.
        let (title, launcher, press) = if pick.is_some() {
            (
                title.map(crate::ui::kit::inert),
                launcher.map(crate::ui::kit::inert),
                None,
            )
        } else {
            (title, launcher, press)
        };
        let panel = super::panel_frame::PanelFrame::new(body.into(), strip_h, launcher)
            .title(title)
            .lit(look == SlideLook::Open)
            .on_press(press);
        if matches!(strip, Strip::Peek | Strip::Bare) || built.slide_id.is_none() || pick.is_some()
        {
            return panel.into();
        }
        // While its slide-out is open the panel is lit like it.
        let panel = container(panel).style(move |theme: &Theme| container::Style {
            background: (look == SlideLook::Open)
                .then(|| iced::Background::Color(chrome::open_panel(theme))),
            ..Default::default()
        });
        // Where the pointer is closes an unpinned slide-out, as a shipped
        // panel's.
        let panel = iced::widget::mouse_area(panel)
            .on_enter(Message::RibbonSlideOut(
                draw_panel::SlideOutMsg::EnterPanel(built.key),
            ))
            .on_exit(Message::RibbonSlideOut(
                draw_panel::SlideOutMsg::LeavePanel(built.key),
            ));
        PosReport::owned(draw_panel::panel_box_id(key), panel).into()
    }

    /// The tool area's panel for the user's panel `built` on tab `module`,
    /// in its four widths.
    pub(super) fn user_ribbon_panel<'a>(
        &'a self,
        module: &str,
        built: &'a Built,
        state: widgets::ToggleState<'a>,
        style_ctx: widgets::StyleContext<'a>,
    ) -> Panel<'a> {
        let key = super::extras::panel_key(module, built.group.title);
        let strip = if self.layout.show_panel_titles {
            Strip::Titled
        } else {
            Strip::Thin
        };
        let look = self.user_slide_look(built);
        let group = &built.group;
        let row_id = super::row_panel_id(module, group.title);
        Panel::deferred(group.title, move |level| {
            let ctx = RenderCtx {
                active_tool: self.lit_tool(),
                open_dd: &self.open_dropdown,
                last_cmd: &self.last_cmd,
                state,
                layer_infos: &self.layer_infos,
                active_layer: &self.active_layer,
                active_color: self.active_color,
                active_linetype: &self.active_linetype,
                active_lineweight: self.active_lineweight,
                style_ctx: &style_ctx,
                compact: level != Level::Full,
            };
            let element = match level {
                Level::Full | Level::Compact => self.user_group(
                    built,
                    &key,
                    level == Level::Compact,
                    strip,
                    look,
                    &ctx,
                    None,
                ),
                Level::Collapsed | Level::Tight => super::collapsed_button(
                    group.title,
                    super::first_tool_icon(group),
                    self.layout.show_panel_titles,
                    level == Level::Tight,
                    self.collapsed_open.as_deref() == Some(group.title),
                    self.lit_tool()
                        .as_deref()
                        .is_some_and(|id| super::locate::group_holds(&key, group, id)),
                ),
            };
            PosReport::owned(row_id.clone(), element).into()
        })
        .collapse(self.panel_collapse(module, group.title))
    }

    /// The peek of the user's panel `built`: its panel with the thin strip.
    pub(super) fn user_peek<'a>(
        &'a self,
        module: &str,
        built: &Built,
        state: widgets::ToggleState<'_>,
    ) -> Element<'a, Message> {
        let style_ctx = self.style_context();
        let ctx = self.render_ctx(state, &style_ctx, false);
        let key = super::extras::panel_key(module, built.group.title);
        self.user_group(
            built,
            &key,
            false,
            Strip::Peek,
            SlideLook::Closed,
            &ctx,
            None,
        )
    }

    fn render_ctx<'c>(
        &'c self,
        state: widgets::ToggleState<'c>,
        style_ctx: &'c widgets::StyleContext<'c>,
        compact: bool,
    ) -> RenderCtx<'c> {
        RenderCtx {
            active_tool: self.lit_tool(),
            open_dd: &self.open_dropdown,
            last_cmd: &self.last_cmd,
            state,
            layer_infos: &self.layer_infos,
            active_layer: &self.active_layer,
            active_color: self.active_color,
            active_linetype: &self.active_linetype,
            active_lineweight: self.active_lineweight,
            style_ctx,
            compact,
        }
    }

    /// A user panel's slide-out `built` (key `key`) `width` wide: its rows
    /// and the footer with the title and launcher, in the shipped frame.
    fn user_slide_frame<'a>(
        &'a self,
        built: &Built,
        width: f32,
        pinned: bool,
        pick: Option<&PanelPick<'_>>,
    ) -> Element<'a, Message> {
        let style_ctx = self.style_context();
        let ctx = self.render_ctx(self.toggle_state(false), &style_ctx, false);
        // Its rows follow the panel's.
        let pick = pick.map(|p| (p, built.main.len()));
        let tools = container(self.user_rows(&built.slide, &ctx, false, pick))
            .padding(metrics::CONTENT_PAD_SIDE)
            .width(iced::Fill);
        let footer = draw_panel::footer_row(
            FooterParts {
                key: built.key,
                title: crate::ui::toolbars::button::title(built.group.title),
                toggle: Message::RibbonSlideOut(draw_panel::SlideOutMsg::Collapse(built.key)),
                launcher: built.launcher.map(|(command, anchor)| {
                    draw_panel::launcher_button(
                        command,
                        &command_verb(command).to_ascii_uppercase(),
                        anchor,
                        draw_panel::FOOTER_H,
                    )
                }),
            },
            self.slide.footer == Some(built.key),
            pinned,
        );
        // In a preview the footer and its launcher do nothing.
        let footer = if pick.is_some() {
            crate::ui::kit::inert(footer)
        } else {
            footer
        };
        draw_panel::slide_frame(tools.into(), footer, width, pinned)
    }

    /// Where the slide-out of `built` shows: under its panel's body, over
    /// its title strip, one hairline wider; `None` while the panel is not
    /// on the row at full or compact size.
    fn user_slide_place(&self, built: &Built) -> Option<(f32, f32, f32)> {
        let body = recent_bounds(&draw_panel::panel_box_id(built.key))?;
        let strip = if self.layout.show_panel_titles {
            metrics::SLIDE_OUT_TOP
        } else {
            metrics::SLIDE_OUT_TOP_THIN
        };
        Some((
            body.x,
            body.y + body.height - strip,
            body.width + crate::ui::icons::hairline(),
        ))
    }

    /// The pinned slide-out of `built`, under its panel.
    pub(super) fn user_pinned_slide<'a>(
        &'a self,
        built: &Built,
        win: (f32, f32),
    ) -> Option<Element<'a, Message>> {
        built.slide_id?;
        let (left, top, width) = self.user_slide_place(built)?;
        let frame = self.user_slide_frame(built, width, true, None);
        Some(position_ribbon_dropdown(
            frame,
            false,
            left.min(win.0 - width).max(0.0),
            top,
        ))
    }

    /// The open slide-out `open_id` of one of the user's panels, or a list
    /// opened from one, over the panel's title strip as a shipped panel's.
    pub(super) fn user_slide_overlay<'a>(
        &'a self,
        open_id: &str,
        win: (f32, f32),
    ) -> Option<Element<'a, Message>> {
        let module = self.modules.get(self.active)?.id();
        let (_, built) = self.user_built.iter().find(|(id, built)| {
            *id == module && (built.slide_id == Some(open_id) || slide_holds(built, open_id))
        })?;
        let mut layers = Vec::new();
        // A pinned slide-out shows on its own layer.
        if !self.layout.pinned_slideouts.contains(built.key) {
            let (left, top, width) = self.user_slide_place(built)?;
            let frame = self.user_slide_frame(built, width, false, None);
            layers.push(dropdown_backdrop(position_ribbon_dropdown(
                frame,
                false,
                left.min(win.0 - width).max(0.0),
                top,
            )));
        }
        if built.slide_id != Some(open_id) {
            layers.extend(self.tool_dropdown_list(open_id, win));
        }
        Some(
            iced::widget::stack(layers)
                .width(iced::Fill)
                .height(iced::Fill)
                .into(),
        )
    }

    /// Panel `def` as the Customize window previews it, drawn as the ribbon
    /// draws it, its slide-out open when `slide_open` (and it has one);
    /// standing free, with a shadow of its own when `shadow` (a tab's
    /// panels share the tab's). Nothing in it runs; with a `pick` its
    /// items are targets to pick, the picked one outlined.
    pub fn user_panel_preview<'a>(
        &'a self,
        def: &RibbonPanelDef,
        slide_open: bool,
        shadow: bool,
        pick: Option<PanelPick<'_>>,
    ) -> Element<'a, Message> {
        let pick = pick.as_ref();
        let built = self.build_user_panel(def, "preview", "preview");
        let style_ctx = self.style_context();
        let ctx = self.render_ctx(self.toggle_state(false), &style_ctx, false);
        let key = format!("preview/{}", def.alias);
        let anchor = format!("upreview:{}", def.alias);
        let panel: Element<'a, Message> = if !slide_open || built.slide.is_empty() {
            self.user_group(
                &built,
                &key,
                false,
                Strip::Titled,
                SlideLook::Closed,
                &ctx,
                pick,
            )
        } else {
            // Open: the tools, then the slide-out over the title strip, as
            // wide as the panel was last drawn.
            let width = recent_bounds(&anchor).map_or(200.0, |b| b.width);
            column![
                PosReport::owned(
                    anchor,
                    self.user_group(
                        &built,
                        &key,
                        false,
                        Strip::Bare,
                        SlideLook::Open,
                        &ctx,
                        pick,
                    )
                ),
                self.user_slide_frame(&built, width, false, pick),
            ]
            .into()
        };
        // On the ribbon's tool area: its background, the dividers left and
        // right of a panel, the line under the tab row above it and the one
        // under the area.
        let panel = container(panel)
            .padding(crate::ui::icons::hairline())
            .style(move |theme: &Theme| container::Style {
                background: Some(iced::Background::Color(chrome::panel(theme))),
                border: iced::Border {
                    color: chrome::page(theme),
                    width: crate::ui::icons::hairline(),
                    radius: 0.0.into(),
                },
                shadow: if shadow {
                    chrome::shadow(theme)
                } else {
                    iced::Shadow::default()
                },
                ..Default::default()
            });
        // Picking, its items are inert targets each; else all of it is.
        match pick {
            Some(_) => panel.into(),
            None => crate::ui::kit::inert(panel),
        }
    }
}

/// What a panel preview's items do when picked: the item picked now, and
/// the message a press on an item sends.
pub struct PanelPick<'p> {
    pub picked: Option<&'p crate::ui::cui::ribbon::Part>,
    pub on_pick: &'p dyn Fn(crate::ui::cui::ribbon::Part) -> Message,
}

/// Whether the list `open` is a split button in `built`'s slide-out.
fn slide_holds(built: &Built, open: &str) -> bool {
    fn holds(rows: &[Vec<Part>], open: &str) -> bool {
        rows.iter().flatten().any(|part| match part {
            Part::Item { item, .. } => matches!(
                item,
                RibbonItem::Dropdown { id, .. }
                    | RibbonItem::LabeledDropdown { id, .. }
                    | RibbonItem::LargeDropdown { id, .. } if *id == open
            ),
            Part::SubPanel(rows, _) => holds(rows, open),
            _ => false,
        })
    }
    holds(&built.slide, open)
}

/// A small item drawn by the ribbon's widgets, as wide as it needs: laid
/// out at its natural width, as the shipped panels' columns of small
/// buttons lay theirs.
fn small_part<'a>(item: &RibbonItem, ctx: &RenderCtx<'_>) -> Element<'a, Message> {
    widgets::render_natural_item(item, ctx.active_tool, ctx.open_dd, ctx.last_cmd, ctx.state)
}

/// A line between the items of a row, `height` high.
fn separator<'a>(height: f32) -> Element<'a, Message> {
    // A thin line, as between a toolbar's buttons.
    let line = container(Space::new().width(1.0).height(Length::Fill)).style(|theme: &Theme| {
        container::Style {
            background: Some(iced::Background::Color(chrome::border(theme))),
            ..Default::default()
        }
    });
    container(line).padding([3.0, 2.0]).height(height).into()
}

/// The command a control that is no ribbon list runs.
fn control_command(kind: ControlKind) -> &'static str {
    match kind {
        ControlKind::NamedView => "VIEW",
        ControlKind::Ucs => "UCSMAN",
        ControlKind::Workspace => "WSCURRENT",
        ControlKind::ViewportScale => "-VPORTS",
        ControlKind::UndoList => "UNDO",
        ControlKind::RedoList => "REDO",
        ControlKind::VisualStyle => "VISUALSTYLES",
        ControlKind::PlotStyle => "PLOTSTYLE",
        ControlKind::VisibilityState => "BVSTATE",
        _ => "PROPERTIES",
    }
}

/// A panel of the user's made from a shipped panel: its parts as close as
/// the user's panels allow. Buttons keep their command, title and size;
/// dropdowns become flyouts; the combo groups become controls with their
/// buttons in a sub-panel. The panel's extra tools (`extras`) become its
/// slideout, a row per group, a tool with a submenu a flyout; its dialog
/// launcher comes along.
/// Where the Layers panel's tool columns end a group (visibility,
/// isolate, current, the rest): a line is drawn after each.
pub(super) const LAYER_GROUP_ENDS: [usize; 4] = [3, 4, 5, usize::MAX];

pub fn from_group(
    group: &crate::modules::RibbonGroup,
    alias: &str,
    extras: Option<&super::extras::PanelExtras>,
) -> RibbonPanelDef {
    use crate::modules::RibbonItem;
    let mut items = Vec::new();
    // Small items stack in threes, as the shipped panels draw them.
    let mut stack: Vec<PanelRow> = Vec::new();
    let flush = |stack: &mut Vec<PanelRow>, items: &mut Vec<PanelItem>| {
        if !stack.is_empty() {
            items.push(PanelItem::sub(std::mem::take(stack)));
        }
    };
    for item in &group.tools {
        let small = match item {
            RibbonItem::Tool(def) => Some(group_button(alias, def, ButtonStyle::SmallWithoutText)),
            RibbonItem::LabeledTool(def) => {
                Some(group_button(alias, def, ButtonStyle::SmallWithText))
            }
            RibbonItem::Dropdown {
                id, items, default, ..
            } => Some(group_flyout(
                alias,
                id,
                "",
                items,
                default,
                ButtonStyle::SmallWithoutText,
            )),
            RibbonItem::LabeledDropdown {
                id,
                label,
                items,
                default,
                ..
            } => Some(group_flyout(
                alias,
                id,
                label,
                items,
                default,
                ButtonStyle::SmallWithText,
            )),
            _ => None,
        };
        if let Some(small) = small {
            stack.push(PanelRow {
                items: vec![small],
                title: String::new(),
            });
            if stack.len() == 3 {
                flush(&mut stack, &mut items);
            }
            continue;
        }
        flush(&mut stack, &mut items);
        items.extend(group_large_items(alias, item));
    }
    flush(&mut stack, &mut items);
    let mut rows = vec![PanelRow {
        items,
        title: String::new(),
    }];
    let mut slideout_from = None;
    let launcher = extras.and_then(|extras| extras.dialog.map(str::to_string));
    let slide = extras
        .map(|extras| group_slideout(alias, extras))
        .unwrap_or_default();
    if !slide.is_empty() {
        slideout_from = Some(rows.len());
        rows.extend(slide);
    }
    RibbonPanelDef {
        alias: alias.to_string(),
        title: group.title.to_string(),
        launcher,
        rows,
        slideout_from,
        ..RibbonPanelDef::default()
    }
}

/// A shipped panel's tool as a tool of panel `alias`.
fn group_tool(alias: &str, def: &crate::modules::ToolDef) -> Tool {
    let command = match &def.event {
        ModuleEvent::Command(command) => command.clone(),
        _ => def.id.to_string(),
    };
    Tool {
        id: format!("{alias}.{}", def.id),
        title: def.label.replace('\n', " "),
        command,
        ..Tool::default()
    }
}

/// A tool of a shipped list (command, label) as a tool of panel `alias`.
fn listed_tool(alias: &str, command: &str, label: &str) -> Tool {
    Tool {
        id: format!("{alias}.{command}"),
        title: label.replace('\n', " "),
        command: command.to_string(),
        ..Tool::default()
    }
}

fn group_button(alias: &str, def: &crate::modules::ToolDef, style: ButtonStyle) -> PanelItem {
    PanelItem::Button {
        tool: group_tool(alias, def),
        style,
    }
}

/// The small buttons of `rows`, one panel row each.
fn group_small_rows(alias: &str, rows: &[Vec<crate::modules::ToolDef>]) -> Vec<PanelRow> {
    rows.iter()
        .map(|r| PanelRow {
            items: r
                .iter()
                .map(|def| group_button(alias, def, ButtonStyle::SmallWithoutText))
                .collect(),
            title: String::new(),
        })
        .collect()
}

/// A shipped dropdown as a split button. It keeps its label and how its face
/// follows a pick: a label that follows the choice follows wholly, a face
/// with no default only opens its list, any other keeps its own text.
fn group_flyout(
    alias: &str,
    id: &str,
    label: &str,
    items: &[(&str, &str, IconKind)],
    default: &str,
    style: ButtonStyle,
) -> PanelItem {
    let behavior = if label == FOLLOW_CHOSEN || label.is_empty() {
        SplitBehavior::Follow
    } else if default.is_empty() {
        SplitBehavior::NoFollow
    } else {
        SplitBehavior::FollowStaticText
    };
    let title = if label == FOLLOW_CHOSEN { "" } else { label };
    PanelItem::Split(SplitDef {
        keytip: String::new(),
        id: format!("{alias}.{id}"),
        title: title.replace('\n', " "),
        tools: items
            .iter()
            .map(|(command, label, _)| listed_tool(alias, command, label))
            .collect(),
        breaks: Vec::new(),
        style,
        behavior,
        image: None,
        default: String::new(),
    })
}

/// A shipped panel's item that does not stack: a large button or list, a
/// grid, or a combo group (its control above its small buttons).
fn group_large_items(alias: &str, item: &RibbonItem) -> Vec<PanelItem> {
    use crate::modules::StyleKey;
    match item {
        RibbonItem::LargeTool(def) => vec![group_button(alias, def, ButtonStyle::LargeVertical)],
        RibbonItem::LargeDropdown {
            id,
            label,
            items,
            default,
            ..
        } => vec![group_flyout(
            alias,
            id,
            label,
            items,
            default,
            ButtonStyle::LargeVertical,
        )],
        RibbonItem::ToolGrid { columns } => {
            // Columns of the grid become its rows' items, row by row.
            let height = columns.iter().map(Vec::len).max().unwrap_or(0);
            let rows = (0..height)
                .map(|index| PanelRow {
                    items: columns
                        .iter()
                        .filter_map(|column| column.get(index))
                        .map(|def| group_button(alias, def, ButtonStyle::SmallWithoutText))
                        .collect(),
                    title: String::new(),
                })
                .collect();
            vec![PanelItem::sub(rows)]
        }
        // The tool rows keep the lines the panel draws between its groups
        // of columns, as a row's separators.
        RibbonItem::LayerComboGroup { row2, row3 } => {
            let mut rows = vec![PanelRow {
                items: vec![PanelItem::control(ControlKind::Layer)],
                title: String::new(),
            }];
            rows.extend(
                group_small_rows(alias, &[row2.clone(), row3.clone()])
                    .into_iter()
                    .map(|row| {
                        let mut items = Vec::new();
                        for (index, item) in row.items.into_iter().enumerate() {
                            if index > 0 && LAYER_GROUP_ENDS.contains(&index) {
                                items.push(PanelItem::Separator);
                            }
                            items.push(item);
                        }
                        PanelRow {
                            items,
                            title: String::new(),
                        }
                    }),
            );
            vec![PanelItem::sub(rows)]
        }
        // Each list led by the small button of its property's command, a
        // row each, as the panel is drawn.
        RibbonItem::PropertiesGroup { match_prop } => vec![
            group_button(alias, match_prop, ButtonStyle::LargeVertical),
            PanelItem::sub(
                [
                    ("COLOR", "Color...", ControlKind::Color),
                    ("LINETYPE", "Linetype...", ControlKind::Linetype),
                    ("LWEIGHT", "Lineweight...", ControlKind::Lineweight),
                ]
                .into_iter()
                .map(|(command, title, kind)| PanelRow {
                    items: vec![
                        PanelItem::Button {
                            tool: listed_tool(alias, command, title),
                            style: ButtonStyle::SmallWithoutText,
                        },
                        PanelItem::control(kind),
                    ],
                    title: String::new(),
                })
                .collect(),
            ),
        ],
        RibbonItem::StyleComboGroup {
            style_key, rows, ..
        } => {
            let kind = match style_key {
                StyleKey::TextStyle => ControlKind::TextStyle,
                StyleKey::DimStyle => ControlKind::DimStyle,
                StyleKey::MLeaderStyle => ControlKind::MleaderStyle,
                StyleKey::TableStyle => ControlKind::TableStyle,
            };
            let mut sub = vec![PanelRow {
                items: vec![PanelItem::control(kind)],
                title: String::new(),
            }];
            sub.extend(group_small_rows(alias, rows));
            vec![PanelItem::sub(sub)]
        }
        _ => Vec::new(),
    }
}

/// A shipped panel's extra tools as the slideout's rows: a row per group,
/// a tool with a submenu a split button.
fn group_slideout(alias: &str, extras: &super::extras::PanelExtras) -> Vec<PanelRow> {
    extras
        .more
        .iter()
        .map(|more| PanelRow {
            title: String::new(),
            items: more
                .tools
                .iter()
                .map(|extra| {
                    if extra.options.is_empty() {
                        return group_button(alias, &extra.tool, ButtonStyle::SmallWithoutText);
                    }
                    let mut tools = vec![group_tool(alias, &extra.tool)];
                    tools.extend(
                        extra
                            .options
                            .iter()
                            .map(|(command, label)| listed_tool(alias, command, label)),
                    );
                    PanelItem::Split(SplitDef {
                        keytip: String::new(),
                        id: format!("{alias}.{}.more", extra.tool.id),
                        title: String::new(),
                        tools,
                        breaks: Vec::new(),
                        style: ButtonStyle::SmallWithoutText,
                        behavior: SplitBehavior::Follow,
                        image: None,
                        default: String::new(),
                    })
                })
                .collect(),
        })
        .filter(|row| !row.items.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(rows: &[PanelRow]) -> usize {
        crate::ui::cui::ribbon::items_deep(rows).count()
    }

    /// Every shipped panel can be duplicated: each of its items comes
    /// over as at least one part, and the copy's tools all have a command.
    #[test]
    fn every_shipped_panel_duplicates_into_a_panel_of_the_users() {
        let mut with_slideout = 0;
        for module in Ribbon::new().modules {
            for group in module.ribbon_groups() {
                let extras = super::super::extras::for_panel(&super::super::extras::panel_key(
                    module.id(),
                    group.title,
                ));
                let def = from_group(group, "copy", extras);
                let shipped_more = extras.map_or(0, |e| e.tools().count());
                if shipped_more > 0 {
                    with_slideout += 1;
                    let slid: usize = def.slideout_rows().iter().map(|r| r.items.len()).sum();
                    assert_eq!(
                        slid,
                        shipped_more,
                        "{} › {}: its extra tools",
                        module.id(),
                        group.title
                    );
                }
                assert!(
                    count(&def.rows) >= group.tools.len().min(1),
                    "{} › {}",
                    module.title(),
                    group.title
                );
                for tool in def.tools() {
                    assert!(!tool.command.trim().is_empty(), "{}", group.title);
                }
            }
        }
        assert!(with_slideout > 0, "Draw › Draw has extra tools");
    }
}
