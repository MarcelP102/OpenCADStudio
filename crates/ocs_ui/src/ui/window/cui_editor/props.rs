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
        _ => parts.push(kit::form::hint(crate::tr!("cui", "node-later"), false)),
    }
    parts.push(Space::new().height(8).into());
    kit::form::rows(parts).width(Length::Fill).into()
}
