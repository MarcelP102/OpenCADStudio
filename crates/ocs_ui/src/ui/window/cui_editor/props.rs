//! The window's right side: the buttons that add and remove, and the
//! picked toolbar's or item's properties.

use iced::widget::{column, row, text, text_input, Space};
use iced::{Element, Length};

use super::{msg, Ctx, Msg, Node};
use crate::ui::cui::{ControlKind, Image, Toolbar, ToolbarItem, ToolbarPos};
use crate::ui::dropdown_list::DropdownList;
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::common::muted_style;
use crate::ui::style::form::field_style;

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

/// The buttons that add, remove and move, and revert.
fn actions<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let toolbar = state.toolbar.is_some();
    let shipped = state
        .toolbar
        .as_deref()
        .is_some_and(|alias| ctx.main.toolbar(alias).is_some());
    let edited = state
        .toolbar
        .as_deref()
        .is_some_and(|alias| ctx.user.toolbar(alias).is_some());
    let button = |label: String, message: Msg, enabled: bool| -> Element<'a, Message> {
        if enabled {
            kit::form::button(label, msg(message))
        } else {
            text(label).size(12).style(muted_style).into()
        }
    };
    let new_toolbar = row![
        text_input(
            &crate::tr!("cui", "new-toolbar-title"),
            &state.toolbar_draft
        )
        .on_input(|s| msg(Msg::ToolbarDraft(s)))
        .on_submit(msg(Msg::AppendToolbar))
        .size(12)
        .padding([2, 6])
        .style(field_style)
        .width(Length::Fixed(200.0)),
        button(
            crate::tr!("cui", "append-toolbar"),
            Msg::AppendToolbar,
            !state.toolbar_draft.trim().is_empty()
        ),
    ]
    .spacing(6)
    .align_y(iced::Center);
    let new_tool = row![
        text_input(&crate::tr!("cui", "new-tool-command"), &state.command_draft)
            .on_input(|s| msg(Msg::CommandDraft(s)))
            .on_submit(msg(Msg::AppendTool))
            .size(12)
            .padding([2, 6])
            .style(field_style)
            .width(Length::Fixed(200.0)),
        button(
            crate::tr!("cui", "append-tool"),
            Msg::AppendTool,
            toolbar && !state.command_draft.trim().is_empty()
        ),
    ]
    .spacing(6)
    .align_y(iced::Center);
    let items = row![
        button(
            crate::tr!("cui", "append-flyout"),
            Msg::AppendFlyout,
            toolbar
        ),
        button(
            crate::tr!("cui", "append-control"),
            Msg::AppendControl,
            toolbar
        ),
        button(
            crate::tr!("cui", "append-separator"),
            Msg::AppendSeparator,
            toolbar
        ),
    ]
    .spacing(6);
    let item = state.item.is_some();
    let edits = row![
        button(crate::tr!("cui", "move-up"), Msg::Move(true), item),
        button(crate::tr!("cui", "move-down"), Msg::Move(false), item),
        button(
            crate::tr!("cui", "delete"),
            Msg::Delete,
            item || (toolbar && !shipped)
        ),
        button(crate::tr!("cui", "revert"), Msg::Revert, shipped && edited),
    ]
    .spacing(6);
    column![new_toolbar, new_tool, items, edits]
        .spacing(6)
        .into()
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
        kit::form::check(
            crate::tr!("cui", "prop-flyout-only"),
            toolbar.flyout_only,
            Some(msg(Msg::FlyoutOnly(!toolbar.flyout_only))),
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

pub fn view<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    match state.node {
        Node::Toolbars => {
            parts.push(super::commands::view(ctx));
            parts.push(actions(ctx));
            let toolbar = state
                .toolbar
                .as_deref()
                .and_then(|alias| ctx.cui.toolbar(alias));
            match (toolbar, state.item) {
                (Some(toolbar), Some(index)) => {
                    if let Some(item) = toolbar.items.get(index) {
                        parts.extend(item_props(ctx, item));
                    }
                }
                (Some(toolbar), None) => parts.extend(toolbar_props(ctx, toolbar)),
                _ => parts.push(kit::form::hint(crate::tr!("cui", "pick-toolbar"), false)),
            }
        }
        Node::RibbonPanels => {
            parts.push(kit::form::hint(
                crate::tr!("cui", "ribbon-panels-hint"),
                false,
            ));
            parts.push(kit::form::button(
                crate::tr!("cui", "open-ribbon-panels"),
                msg(Msg::RibbonPanels),
            ));
        }
        Node::Menus => {
            parts.push(super::commands::view(ctx));
            parts.push(menu_actions(ctx));
            parts.extend(menu_props(ctx));
        }
        Node::Qat => {
            parts.push(super::commands::view(ctx));
            parts.push(qat_actions(ctx));
            let items = ctx
                .cui
                .qat
                .as_ref()
                .map(|q| q.items.as_slice())
                .unwrap_or_default();
            if let Some(item) = state.qat_item.and_then(|i| items.get(i)) {
                parts.extend(item_props(ctx, item));
            }
        }
        Node::ContextMenu => parts.extend(context_props(ctx)),
        Node::Workspaces => parts.extend(workspace_props(ctx)),
    }
    parts.push(Space::new().height(8).into());
    kit::form::rows(parts).width(Length::Fill).into()
}

fn plain_button<'a>(label: String, message: Msg, enabled: bool) -> Element<'a, Message> {
    if enabled {
        kit::form::button(label, msg(message))
    } else {
        text(label).size(12).style(muted_style).into()
    }
}

fn draft_field<'a>(
    placeholder: String,
    value: &str,
    on_input: impl Fn(String) -> Msg + 'a,
    on_submit: Msg,
) -> Element<'a, Message> {
    text_input(&placeholder, value)
        .on_input(move |s| msg(on_input(s)))
        .on_submit(msg(on_submit))
        .size(12)
        .padding([2, 6])
        .style(field_style)
        .width(Length::Fixed(200.0))
        .into()
}

fn menu_actions<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let picked = state.menu.is_some();
    let entry = state
        .menu
        .as_ref()
        .is_some_and(|(_, path)| !path.is_empty());
    let edited = state
        .menu
        .as_ref()
        .is_some_and(|(top, _)| ctx.user.menu(top).is_some() && ctx.main.menu(top).is_some());
    column![
        row![
            draft_field(
                crate::tr!("cui", "new-menu-title"),
                &state.menu_draft,
                Msg::MenuDraft,
                Msg::AppendMenu
            ),
            plain_button(
                crate::tr!("cui", "append-menu"),
                Msg::AppendMenu,
                !state.menu_draft.trim().is_empty()
            ),
            plain_button(
                crate::tr!("cui", "append-submenu"),
                Msg::AppendSubmenu,
                picked && !state.menu_draft.trim().is_empty()
            ),
        ]
        .spacing(6)
        .align_y(iced::Center),
        row![
            draft_field(
                crate::tr!("cui", "new-tool-command"),
                &state.command_draft,
                Msg::CommandDraft,
                Msg::AppendTool
            ),
            plain_button(
                crate::tr!("cui", "append-item"),
                Msg::AppendTool,
                picked && !state.command_draft.trim().is_empty()
            ),
            plain_button(
                crate::tr!("cui", "append-separator"),
                Msg::AppendMenuSeparator,
                picked
            ),
        ]
        .spacing(6)
        .align_y(iced::Center),
        row![
            plain_button(crate::tr!("cui", "move-up"), Msg::Move(true), entry),
            plain_button(crate::tr!("cui", "move-down"), Msg::Move(false), entry),
            plain_button(crate::tr!("cui", "delete"), Msg::Delete, picked),
            plain_button(crate::tr!("cui", "revert"), Msg::Revert, edited),
        ]
        .spacing(6),
    ]
    .spacing(6)
    .into()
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

fn qat_actions<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    let state = ctx.state;
    let item = state.qat_item.is_some();
    column![
        row![
            draft_field(
                crate::tr!("cui", "new-tool-command"),
                &state.command_draft,
                Msg::CommandDraft,
                Msg::AppendTool
            ),
            plain_button(
                crate::tr!("cui", "append-tool"),
                Msg::AppendTool,
                !state.command_draft.trim().is_empty()
            ),
            plain_button(
                crate::tr!("cui", "append-control"),
                Msg::AppendControl,
                true
            ),
            plain_button(
                crate::tr!("cui", "append-separator"),
                Msg::AppendSeparator,
                true
            ),
        ]
        .spacing(6)
        .align_y(iced::Center),
        row![
            plain_button(crate::tr!("cui", "move-up"), Msg::Move(true), item),
            plain_button(crate::tr!("cui", "move-down"), Msg::Move(false), item),
            plain_button(crate::tr!("cui", "delete"), Msg::Delete, item),
            plain_button(
                crate::tr!("cui", "revert"),
                Msg::Revert,
                ctx.user.qat.is_some()
            ),
        ]
        .spacing(6),
    ]
    .spacing(6)
    .into()
}

fn context_props<'a>(ctx: &Ctx<'a>) -> Vec<Element<'a, Message>> {
    let edits = ctx.cui.context_menu.clone().unwrap_or_default();
    let mut out = vec![
        kit::form::section(crate::tr!("cui", "context-rows")),
        kit::form::hint(crate::tr!("cui", "context-hint"), false),
    ];
    for (key, label) in &ctx.context_rows {
        let shown = !edits.hidden.iter().any(|h| h == key);
        out.push(kit::form::check(
            label.clone(),
            shown,
            Some(msg(Msg::ContextToggle(key.clone()))),
        ));
    }
    out.push(kit::form::section(crate::tr!("cui", "context-added")));
    for (index, (title, command)) in edits.custom.iter().enumerate() {
        out.push(
            row![
                text(format!("{title}  ({command})"))
                    .size(12)
                    .width(Length::Fill),
                kit::form::button(crate::tr!("cui", "delete"), msg(Msg::ContextDelete(index))),
            ]
            .spacing(6)
            .align_y(iced::Center)
            .into(),
        );
    }
    out.push(super::commands::view(ctx));
    out.push(
        row![
            draft_field(
                crate::tr!("cui", "new-tool-command"),
                &ctx.state.command_draft,
                Msg::CommandDraft,
                Msg::AppendTool
            ),
            plain_button(
                crate::tr!("cui", "append-item"),
                Msg::AppendTool,
                !ctx.state.command_draft.trim().is_empty()
            ),
        ]
        .spacing(6)
        .align_y(iced::Center)
        .into(),
    );
    out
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
    for toolbar in ctx.cui.toolbars.iter().filter(|t| !t.flyout_only) {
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
    out
}
