//! The properties pane under the trees: the picked toolbar's, menu's or
//! item's properties (Title, Tool ID, Help, Command,
//! Image). What is added or removed is in the tree's right-click menus.

use iced::widget::{text_input, Space};
use iced::{Element, Length};

use super::{msg, Ctx, Msg, Node};
use crate::ui::cui::{ControlKind, Image, Toolbar, ToolbarItem, ToolbarPos};
use crate::ui::dropdown_list::DropdownList;
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::form::field_style;
use crate::ui::style::kit_metrics as km;
use crate::ui::style::text as ui_text;

fn field<'a>(value: &str, on_input: impl Fn(String) -> Msg + 'a) -> Element<'a, Message> {
    text_input("", value)
        .on_input(move |s| msg(on_input(s)))
        .size(12)
        .padding([2, 6])
        .style(field_style)
        .into()
}

fn image_text(image: &Option<Image>) -> String {
    image.as_ref().map(Image::to_attr).unwrap_or_default()
}

fn position_name(pos: ToolbarPos) -> String {
    match pos {
        ToolbarPos::Floating => crate::tr!("cui", "pos-floating"),
        ToolbarPos::Top => crate::tr!("cui", "pos-top"),
        ToolbarPos::Left => crate::tr!("cui", "pos-left"),
        ToolbarPos::Bottom => crate::tr!("cui", "pos-bottom"),
        ToolbarPos::Right => crate::tr!("cui", "pos-right"),
    }
}

/// A list of `options` (value, label); picking sends `pick(value)`.
fn select<'a, T: Copy + PartialEq + 'a>(
    ctx: &Ctx<'a>,
    id: &'static str,
    current: T,
    options: Vec<(T, String)>,
    pick: impl Fn(T) -> Msg,
) -> Element<'a, Message> {
    let open = ctx.state.list == Some(id);
    let shown = options
        .iter()
        .find(|(value, _)| *value == current)
        .map(|(_, label)| label.clone())
        .unwrap_or_default();
    let width = kit::dropdown_width(options.iter().map(|(_, l)| l.as_str()), 200.0);
    let rows = options
        .into_iter()
        .map(|(value, label)| {
            kit::dropdown_option(label.clone(), label, msg(pick(value)), value == current)
        })
        .collect();
    kit::form::select(
        shown,
        open,
        msg(Msg::List((!open).then_some(id))),
        DropdownList::new(rows).on_escape(msg(Msg::List(None))),
        width,
        false,
    )
}

fn toolbar_props<'a>(ctx: &Ctx<'a>, toolbar: &'a Toolbar) -> Vec<Element<'a, Message>> {
    let alias = ctx
        .state
        .alias_draft
        .clone()
        .unwrap_or_else(|| toolbar.alias.clone());
    let alias_field = text_input("", &alias)
        .on_input(|s| msg(Msg::AliasDraft(s)))
        .on_submit(msg(Msg::AliasCommit))
        .size(12)
        .padding([2, 6])
        .style(field_style);
    let positions = ToolbarPos::ALL
        .into_iter()
        .map(|pos| (pos, position_name(pos)))
        .collect();
    vec![
        kit::form::section(crate::tr!("cui", "toolbar-props")),
        kit::form::row(
            crate::tr!("cui", "prop-title"),
            field(&toolbar.title, Msg::Title),
        ),
        kit::form::row(crate::tr!("cui", "prop-alias"), alias_field.into()),
        kit::form::row(
            crate::tr!("cui", "prop-position"),
            select(ctx, "position", toolbar.pos, positions, Msg::Position),
        ),
        kit::form::check(
            crate::tr!("cui", "prop-display"),
            toolbar.display,
            Some(msg(Msg::Display(!toolbar.display))),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-rows"),
            field(&toolbar.rows.to_string(), Msg::Rows),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-x"),
            field(&toolbar.x.to_string(), Msg::X),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-y"),
            field(&toolbar.y.to_string(), Msg::Y),
        ),
    ]
}

fn item_props<'a>(ctx: &Ctx<'a>, item: &'a ToolbarItem) -> Vec<Element<'a, Message>> {
    match item {
        ToolbarItem::Tool(tool) => vec![
            kit::form::section(crate::tr!("cui", "tool-props")),
            kit::form::row(
                crate::tr!("cui", "prop-title"),
                field(&tool.title, Msg::ToolTitle),
            ),
            read_only(crate::tr!("cui", "prop-tool-id"), &tool.id),
            kit::form::row(
                crate::tr!("cui", "prop-command"),
                field(&tool.command, Msg::Command),
            ),
            kit::form::row(crate::tr!("cui", "prop-help"), field(&tool.help, Msg::Help)),
            kit::form::row(
                crate::tr!("cui", "prop-image-small"),
                field(&image_text(&tool.small), Msg::SmallImage),
            ),
            kit::form::row(
                crate::tr!("cui", "prop-image-large"),
                field(&image_text(&tool.large), Msg::LargeImage),
            ),
            kit::form::hint(crate::tr!("cui", "image-hint"), false),
        ],
        ToolbarItem::Flyout(flyout) => {
            let targets: Vec<(usize, String)> = ctx
                .cui
                .toolbars
                .iter()
                .enumerate()
                .map(|(i, t)| (i, crate::t!(&t.title).into_owned()))
                .collect();
            let current = ctx
                .cui
                .toolbars
                .iter()
                .position(|t| t.alias.eq_ignore_ascii_case(&flyout.target))
                .unwrap_or(usize::MAX);
            let aliases: Vec<String> = ctx.cui.toolbars.iter().map(|t| t.alias.clone()).collect();
            vec![
                kit::form::section(crate::tr!("cui", "flyout-props")),
                kit::form::row(
                    crate::tr!("cui", "prop-target"),
                    select(ctx, "target", current, targets, move |i| {
                        Msg::FlyoutTarget(aliases.get(i).cloned().unwrap_or_default())
                    }),
                ),
                kit::form::check(
                    crate::tr!("cui", "prop-own-icon"),
                    flyout.own_icon.is_some(),
                    Some(msg(Msg::OwnIcon(flyout.own_icon.is_none()))),
                ),
            ]
        }
        ToolbarItem::Control(kind) => {
            let kinds = ControlKind::ALL
                .into_iter()
                .filter(|k| !matches!(k, ControlKind::SwitchWindows | ControlKind::UserInterface))
                .map(|k| (k, super::tree::control_name(k)))
                .collect();
            vec![
                kit::form::section(crate::tr!("cui", "control-props")),
                kit::form::row(
                    crate::tr!("cui", "prop-control"),
                    select(ctx, "control", *kind, kinds, Msg::Control),
                ),
            ]
        }
        ToolbarItem::Separator => vec![kit::form::hint(crate::tr!("cui", "separator-hint"), false)],
    }
}

/// The preview of the picked toolbar (also while one of its items is
/// picked), as it floats: the toolbars' own frame, but inert.
fn toolbar_preview<'a>(ctx: &Ctx<'a>, toolbar: &'a Toolbar) -> Option<Element<'a, Message>> {
    let look = ctx.toolbar_look.as_ref()?;
    let layout = crate::ui::toolbars::layout::ToolbarLayout::default();
    let toolbars = crate::ui::toolbars::band::Ctx {
        cui: ctx.cui,
        layout: &layout,
        size: look.size,
        flyout_last: look.flyout_last,
        tint: None,
        controls: &*look.controls,
        held_rows: [0; 4],
        busy_flyout: None,
    };
    Some(
        iced::widget::column![
            kit::form::section(crate::tr!("cui", "toolbar-preview")),
            iced::widget::container(crate::ui::toolbars::floating::preview(&toolbars, toolbar))
                .padding(km::FORM_TILE_PAD),
        ]
        .spacing(4)
        .into(),
    )
}

pub fn view<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    match state.node {
        Node::Toolbars => {
            let toolbar = state
                .toolbar
                .as_deref()
                .and_then(|alias| ctx.cui.toolbar(alias));
            if let Some(preview) = toolbar.and_then(|toolbar| toolbar_preview(ctx, toolbar)) {
                parts.push(preview);
            }
            match (toolbar, state.item) {
                (Some(toolbar), Some(index)) => {
                    if let Some(item) = toolbar.items.get(index) {
                        parts.extend(item_props(ctx, item));
                    }
                }
                (Some(toolbar), None) => parts.extend(toolbar_props(ctx, toolbar)),
                _ => {
                    parts.extend(group_props(ctx));
                    parts.push(kit::form::hint(crate::tr!("cui", "pick-toolbar"), false));
                }
            }
        }
        Node::RibbonTabs | Node::RibbonPanels => parts.extend(super::ribbon::props(ctx)),
        Node::Menus => {
            if state.menu.is_none() {
                parts.extend(group_props(ctx));
            }
            parts.extend(menu_props(ctx));
        }
        Node::Qat => {
            let items = ctx
                .cui
                .qat
                .as_ref()
                .map(|q| q.items.as_slice())
                .unwrap_or_default();
            match state.qat_item.and_then(|i| items.get(i)) {
                Some(item) => parts.extend(item_props(ctx, item)),
                None => parts.push(kit::form::hint(crate::tr!("cui", "pick-qat"), false)),
            }
        }
        Node::ContextMenu => parts.extend(context_props(ctx)),
        Node::Workspaces => parts.extend(workspace_props(ctx)),
    }
    parts.push(Space::new().height(km::FORM_SECTION_GAP).into());
    kit::form::rows(parts).width(Length::Fill).into()
}

/// The group's properties: its name and file.
fn group_props<'a>(ctx: &Ctx<'a>) -> Vec<Element<'a, Message>> {
    vec![
        kit::form::section(crate::tr!("cui", "menu-group")),
        read_only(
            crate::tr!("cui", "prop-name"),
            &super::tree::group_name(ctx.main),
        ),
        read_only(crate::tr!("cui", "prop-file"), &ctx.main_file),
    ]
}

/// A row whose value is shown, not edited.
fn read_only<'a>(name: String, value: &str) -> Element<'a, Message> {
    kit::form::row(
        name,
        text_input("", value)
            .size(ui_text::UI)
            .padding([2, 6])
            .style(field_style)
            .into(),
    )
}

fn menu_props<'a>(ctx: &Ctx<'a>) -> Vec<Element<'a, Message>> {
    use crate::ui::cui::MenuItem;
    let Some(path) = ctx.state.menu.as_ref() else {
        return vec![kit::form::hint(crate::tr!("cui", "pick-menu"), false)];
    };
    if path.1.is_empty() {
        let Some(menu) = ctx.cui.menu(&path.0) else {
            return Vec::new();
        };
        return vec![
            kit::form::section(crate::tr!("cui", "menu-props")),
            kit::form::row(
                crate::tr!("cui", "prop-title"),
                field(&menu.title, Msg::MenuTitle),
            ),
            kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
        ];
    }
    match crate::ui::cui::edit::menu_entry(ctx.cui, path) {
        Some(MenuItem::Item(tool)) => vec![
            kit::form::section(crate::tr!("cui", "menu-item-props")),
            kit::form::row(
                crate::tr!("cui", "prop-title"),
                field(&tool.title, Msg::ToolTitle),
            ),
            read_only(crate::tr!("cui", "prop-tool-id"), &tool.id),
            kit::form::row(
                crate::tr!("cui", "prop-command"),
                field(&tool.command, Msg::Command),
            ),
            kit::form::row(crate::tr!("cui", "prop-help"), field(&tool.help, Msg::Help)),
            kit::form::row(
                crate::tr!("cui", "prop-shortcut"),
                field(&tool.shortcut, Msg::MenuShortcut),
            ),
            kit::form::row(
                crate::tr!("cui", "prop-image-small"),
                field(&image_text(&tool.small), Msg::SmallImage),
            ),
            kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
        ],
        Some(MenuItem::Sub(sub)) => vec![
            kit::form::section(crate::tr!("cui", "menu-props")),
            kit::form::row(
                crate::tr!("cui", "prop-title"),
                field(&sub.title, Msg::MenuTitle),
            ),
        ],
        Some(MenuItem::Separator) => {
            vec![kit::form::hint(crate::tr!("cui", "separator-hint"), false)]
        }
        None => Vec::new(),
    }
}

fn context_props<'a>(ctx: &Ctx<'a>) -> Vec<Element<'a, Message>> {
    use crate::ui::popup::context_menu::ContextEntry;
    let entries = crate::ui::cui::edit::context_entries(ctx.cui);
    match ctx.state.context_item.and_then(|index| entries.get(index)) {
        Some(ContextEntry::Command(title, command)) => vec![
            kit::form::section(crate::tr!("cui", "menu-item-props")),
            kit::form::row(
                crate::tr!("cui", "prop-title"),
                field(title, Msg::ToolTitle),
            ),
            kit::form::row(
                crate::tr!("cui", "prop-command"),
                field(command, Msg::Command),
            ),
            kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
        ],
        Some(ContextEntry::Row(key)) => vec![
            kit::form::section(crate::tr!("cui", "menu-item-props")),
            read_only(
                crate::tr!("cui", "prop-title"),
                &crate::ui::menu_bar::shown_title(super::tree::context_label(ctx, key)),
            ),
            kit::form::hint(crate::tr!("cui", "context-row-hint"), false),
        ],
        Some(ContextEntry::Separator) => {
            vec![kit::form::hint(crate::tr!("cui", "separator-hint"), false)]
        }
        None => vec![kit::form::hint(crate::tr!("cui", "pick-context"), false)],
    }
}

fn workspace_props<'a>(ctx: &Ctx<'a>) -> Vec<Element<'a, Message>> {
    use crate::ui::cui::ButtonSize;
    let Some(workspace) = ctx
        .state
        .workspace
        .as_deref()
        .and_then(|n| ctx.cui.workspace(n))
    else {
        return vec![kit::form::hint(crate::tr!("cui", "pick-workspace"), false)];
    };
    let sizes = vec![
        (ButtonSize::Small, crate::tr!("toolbar", "size-small")),
        (ButtonSize::Large, crate::tr!("toolbar", "size-large")),
        (
            ButtonSize::ExtraLarge,
            crate::tr!("toolbar", "size-extra-large"),
        ),
    ];
    let mut out = vec![
        kit::form::section(crate::ui::cui::workspace_title(&workspace.name)),
        kit::form::check(
            crate::tr!("cui", "ws-menubar"),
            workspace.menubar,
            Some(msg(Msg::WorkspaceMenubar(!workspace.menubar))),
        ),
        kit::form::check(
            crate::tr!("cui", "ws-ribbon"),
            workspace.ribbon,
            Some(msg(Msg::WorkspaceRibbon(!workspace.ribbon))),
        ),
        kit::form::row(
            crate::tr!("toolbar", "menu-size"),
            select(
                ctx,
                "size",
                workspace.button_size,
                sizes,
                Msg::WorkspaceSize,
            ),
        ),
        kit::form::section(crate::tr!("cui", "ws-toolbars")),
    ];
    for toolbar in ctx.cui.toolbars.iter() {
        let shown = workspace
            .toolbars
            .iter()
            .any(|t| t.alias.eq_ignore_ascii_case(&toolbar.alias));
        out.push(kit::form::check(
            crate::ui::toolbars::button::title(&toolbar.title),
            shown,
            Some(msg(Msg::WorkspaceToolbar(toolbar.alias.clone(), !shown))),
        ));
    }
    if !ctx.cui.ribbon_tabs.is_empty() {
        out.push(kit::form::section(crate::tr!(
            "cui",
            "workspace-ribbon-tabs"
        )));
        for tab in &ctx.cui.ribbon_tabs {
            let shown = workspace.shows_ribbon_tab(&tab.alias);
            let title = if tab.title.trim().is_empty() {
                tab.alias.clone()
            } else {
                crate::ui::toolbars::button::title(&tab.title)
            };
            out.push(kit::form::check(
                title,
                shown,
                Some(msg(Msg::WorkspaceRibbonTab(tab.alias.clone(), !shown))),
            ));
        }
    }
    out
}
