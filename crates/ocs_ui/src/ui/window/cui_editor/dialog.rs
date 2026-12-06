//! The window's small dialogs: "Add toolbar" (and menu, submenu) asks a
//! title; "Add tool" picks an available tool or makes a new one; "Manage
//! your customizations" lists the partial files and drops the user's own
//! changes; closing with edits not applied asks whether to apply them.

use iced::widget::{column, container, mouse_area, scrollable, text_input, Space};
use iced::{Element, Length};

use super::{msg, Ctx, Dialog, Msg, TitleFor, ToolField};
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::form::field_style;
use crate::ui::style::kit_metrics as km;
use crate::ui::style::text as ui_text;

/// The pick list's height in the "Add tool" dialog.
const PICK_H: f32 = 220.0;
/// The "Add tool" dialog's width: room for a tool's help and command.
const TOOL_W: f32 = 520.0;

/// A field of the "Add tool" dialog: typed into for `field`, else the
/// picked tool's value, greyed.
fn tool_input<'a>(value: &str, field: Option<ToolField>) -> Element<'a, Message> {
    let input = text_input("", value)
        .size(ui_text::UI)
        .padding([2, 6])
        .style(tool_field_style);
    match field {
        Some(field) => input
            .on_input(move |s| msg(Msg::DialogField(field, s)))
            .on_submit(msg(Msg::DialogOk))
            .into(),
        None => input.into(),
    }
}

/// The form's field, its text greyed while it only shows a value.
fn tool_field_style(
    theme: &iced::Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    let mut style = field_style(theme, status);
    if matches!(status, iced::widget::text_input::Status::Disabled) {
        style.value = crate::ui::style::chrome::muted(theme);
    }
    style
}

fn field<'a>(value: &str, on_input: impl Fn(String) -> Msg + 'a) -> Element<'a, Message> {
    text_input("", value)
        .on_input(move |s| msg(on_input(s)))
        .on_submit(msg(Msg::DialogOk))
        .size(ui_text::UI)
        .padding([2, 6])
        .style(field_style)
        .into()
}

fn ok_cancel<'a>(ok: bool) -> Element<'a, Message> {
    let ok_button = if ok {
        kit::form::button(crate::tr!("cui", "ok"), msg(Msg::DialogOk))
    } else {
        kit::form::button(crate::tr!("cui", "ok"), Message::Noop)
    };
    kit::form::footer(vec![
        ok_button,
        kit::form::button(crate::tr!("cui", "cancel"), msg(Msg::Dialog(None))),
    ])
}

pub fn view<'a>(ctx: &Ctx<'a>, dialog: &Dialog) -> Element<'a, Message> {
    let close = msg(Msg::Dialog(None));
    let popover = match dialog {
        Dialog::Title(kind, title) => {
            let heading = match kind {
                TitleFor::Toolbar => crate::tr!("cui", "append-toolbar"),
                TitleFor::Menu => crate::tr!("cui", "append-menu"),
                TitleFor::Submenu => crate::tr!("cui", "append-submenu"),
            };
            popover(
                heading,
                close.clone(),
                kit::form::rows(vec![kit::form::row(
                    crate::tr!("cui", "prop-title"),
                    field(title, Msg::DialogTitle),
                )]),
                Some(ok_cancel(!title.trim().is_empty())),
            )
        }
        Dialog::Tool {
            create,
            picked,
            toolbox,
            draft,
        } => {
            // Which: an available tool, or a new one, in a framed group.
            let choice = container(column![
                kit::form::radio(
                    crate::tr!("cui", "select-tool"),
                    !create,
                    msg(Msg::DialogCreate(false)),
                ),
                kit::form::radio(
                    crate::tr!("cui", "create-tool"),
                    *create,
                    msg(Msg::DialogCreate(true)),
                ),
            ])
            .width(Length::Fill)
            .padding(km::line())
            .style(super::well_style);
            // The fields show the picked tool, greyed; for a new tool they
            // are typed into.
            let empty = super::ToolDraft::default();
            let shown = if *create {
                draft
            } else {
                picked.as_ref().unwrap_or(&empty)
            };
            let tool_field = |name: String, value: &str, field: ToolField| {
                kit::form::row(name, tool_input(value, create.then_some(field)))
            };
            let mut parts = vec![
                choice.into(),
                kit::form::row(
                    crate::tr!("cui", "prop-toolbox"),
                    tool_input(if *create { "" } else { toolbox }, None),
                ),
                tool_field(
                    crate::tr!("cui", "prop-title"),
                    &shown.title,
                    ToolField::Title,
                ),
                tool_field(crate::tr!("cui", "prop-help"), &shown.help, ToolField::Help),
                tool_field(
                    crate::tr!("cui", "prop-command"),
                    &shown.command,
                    ToolField::Command,
                ),
                tool_field(
                    crate::tr!("cui", "prop-image"),
                    &shown.image,
                    ToolField::Image,
                ),
            ];
            if *create {
                parts.push(kit::form::hint(crate::tr!("cui", "image-hint"), false));
            }
            // The tools to pick from, still while a new one is made.
            parts.push(
                kit::search_field(&crate::tr!("cui", "search"), &ctx.state.search, |s| {
                    msg(Msg::Search(s))
                })
                .into(),
            );
            let rows = super::tools::rows(
                ctx,
                super::tools::Mode::Pick {
                    picked: picked.as_ref(),
                    enabled: !create,
                },
            );
            parts.push(
                container(scrollable(column(rows)).height(Length::Fill))
                    .height(Length::Fixed(PICK_H))
                    .width(Length::Fill)
                    .padding(km::line())
                    .style(super::well_style)
                    .into(),
            );
            let ok = if *create {
                !draft.command.trim().is_empty()
            } else {
                picked.is_some()
            };
            kit::form::popover_w(
                crate::tr!("cui", "append-tool"),
                close.clone(),
                kit::form::rows(parts),
                Some(ok_cancel(ok)),
                TOOL_W,
                Some(msg(Msg::DialogGrab)),
            )
        }
        Dialog::Manage => {
            let mut parts = vec![kit::form::section(crate::tr!("cui", "partials"))];
            if ctx.partials.is_empty() {
                parts.push(kit::form::hint(crate::tr!("cui", "no-groups"), false));
            }
            for group in &ctx.partials {
                parts.push(kit::form::row(
                    group.clone(),
                    kit::form::button(
                        crate::tr!("cui", "unload"),
                        msg(Msg::UnloadPartial(group.clone())),
                    ),
                ));
            }
            parts.push(kit::form::button(
                crate::tr!("cui", "load-partial"),
                msg(Msg::LoadPartial),
            ));
            parts.push(kit::form::section(crate::tr!("cui", "own-changes")));
            parts.push(kit::form::hint(crate::tr!("cui", "reset-all-hint"), false));
            parts.push(kit::form::button(
                crate::tr!("cui", "reset-all"),
                msg(Msg::ResetAll),
            ));
            popover(
                crate::tr!("cui", "manage"),
                close.clone(),
                kit::form::rows(parts),
                Some(kit::form::footer(vec![kit::form::button(
                    crate::tr!("cui", "close"),
                    close.clone(),
                )])),
            )
        }
        Dialog::ObjectMenu { several } => {
            use crate::ui::cui::shortcut::{object_alias, OBJECT_KINDS};
            let several = *several;
            let back = msg(Msg::Dialog(None));
            let mut rows: Vec<Element<'a, Message>> = vec![
                kit::form::hint(crate::tr!("cui", "object-menu-hint"), false),
                kit::form::check(
                    crate::tr!("cui", "object-menu-several"),
                    several,
                    Some(msg(Msg::Dialog(Some(Dialog::ObjectMenu { several: !several })))),
                ),
            ];
            let mut kinds: Vec<(String, &str)> = OBJECT_KINDS
                .iter()
                .filter(|(key, _)| ctx.cui.shortcut_menu(&object_alias(key, several)).is_none())
                .map(|(key, name)| (crate::t!(*name).into_owned(), *key))
                .collect();
            kinds.sort();
            let list: Vec<Element<'a, Message>> = kinds
                .into_iter()
                .map(|(name, key)| {
                    kit::tree_row(name)
                        .active(true)
                        .on_press(msg(Msg::NewObjectMenu(key.to_string())))
                        .view()
                })
                .collect();
            rows.push(
                iced::widget::scrollable(iced::widget::column(list))
                    .height(Length::Fixed(km::FORM_PICK_LIST_H))
                    .into(),
            );
            popover(
                crate::tr!("cui", "new-object-menu"),
                back.clone(),
                kit::form::rows(rows),
                Some(kit::form::footer(vec![kit::form::button(
                    crate::tr!("cui", "cancel"),
                    back,
                )])),
            )
        }
        Dialog::ConfirmDelete(id) => {
            let back = msg(Msg::DeleteCommandAnswer(false));
            let name = ctx
                .cui
                .command(id)
                .map_or_else(|| id.clone(), |c| c.name.clone());
            let places = crate::ui::cui::command::places_of(ctx.cui, id);
            let text = if places.is_empty() {
                crate::tr!("cui", "confirm-delete-unused", name = name)
            } else {
                crate::tr!("cui", "confirm-delete-text", name = name, places = places.join(", "))
            };
            popover(
                crate::tr!("cui", "delete-command"),
                back.clone(),
                kit::form::rows(vec![kit::form::hint(text, false)]),
                Some(kit::form::footer(vec![
                    kit::form::button(
                        crate::tr!("cui", "delete"),
                        msg(Msg::DeleteCommandAnswer(true)),
                    ),
                    kit::form::button(crate::tr!("cui", "cancel"), back),
                ])),
            )
        }
        Dialog::ConfirmClose => {
            let back = msg(Msg::CloseAnswer(None));
            popover(
                crate::tr!("cui", "confirm-close"),
                back.clone(),
                kit::form::rows(vec![kit::form::hint(
                    crate::tr!("cui", "confirm-close-text"),
                    false,
                )]),
                Some(kit::form::footer(vec![
                    kit::form::button(
                        crate::tr!("cui", "apply"),
                        msg(Msg::CloseAnswer(Some(true))),
                    ),
                    kit::form::button(
                        crate::tr!("cui", "discard"),
                        msg(Msg::CloseAnswer(Some(false))),
                    ),
                    kit::form::button(crate::tr!("cui", "cancel"), back),
                ])),
            )
        }
    };
    // Over the window, which a press outside the dialog does not reach.
    let catcher =
        mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::Noop);
    // In the middle, moved as far as its head was dragged.
    let at = ctx.state.dialog_at;
    let placed = container(popover)
        .center(Length::Fill)
        .padding(iced::Padding {
            top: (2.0 * at.y).max(0.0),
            bottom: (-2.0 * at.y).max(0.0),
            left: (2.0 * at.x).max(0.0),
            right: (-2.0 * at.x).max(0.0),
        });
    // Always the same shape: while the head is held, the pointer's moves
    // and its release anywhere over the window move and drop the dialog.
    let mut layer = mouse_area(iced::widget::stack![catcher, placed]);
    if ctx.state.dialog_grab.is_some() {
        layer = layer
            .on_move(|at| msg(Msg::DialogMove(at)))
            .on_release(msg(Msg::DialogDrop))
            .interaction(iced::mouse::Interaction::Grabbing);
    }
    layer.into()
}

/// A popover of the window, moved by its head.
fn popover<'a>(
    title: String,
    on_close: Message,
    body: impl Into<Element<'a, Message>>,
    footer: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    kit::form::popover_w(
        title,
        on_close,
        body,
        footer,
        km::FORM_W,
        Some(msg(Msg::DialogGrab)),
    )
}
