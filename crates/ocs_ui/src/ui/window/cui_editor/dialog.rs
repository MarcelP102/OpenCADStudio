//! The window's small dialogs: "Add toolbar" (and menu, submenu) asks a
//! title; "Add tool" picks an available tool or makes a new one; "Manage
//! your customizations" lists the partial files and drops the user's own
//! changes.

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
            kit::form::popover(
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
            draft,
        } => {
            let mut parts = vec![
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
            ];
            let ok = if *create {
                parts.extend([
                    kit::form::row(
                        crate::tr!("cui", "prop-title"),
                        field(&draft.title, |s| Msg::DialogField(ToolField::Title, s)),
                    ),
                    kit::form::row(
                        crate::tr!("cui", "prop-help"),
                        field(&draft.help, |s| Msg::DialogField(ToolField::Help, s)),
                    ),
                    kit::form::row(
                        crate::tr!("cui", "prop-command"),
                        field(&draft.command, |s| Msg::DialogField(ToolField::Command, s)),
                    ),
                    kit::form::row(
                        crate::tr!("cui", "prop-image"),
                        field(&draft.image, |s| Msg::DialogField(ToolField::Image, s)),
                    ),
                    kit::form::hint(crate::tr!("cui", "image-hint"), false),
                ]);
                !draft.command.trim().is_empty()
            } else {
                parts.push(
                    kit::search_field(&crate::tr!("cui", "search"), &ctx.state.search, |s| {
                        msg(Msg::Search(s))
                    })
                    .into(),
                );
                let rows = super::tools::rows(ctx, super::tools::Mode::Pick(picked.as_ref()));
                parts.push(
                    container(scrollable(column(rows)).height(Length::Fill))
                        .height(Length::Fixed(PICK_H))
                        .width(Length::Fill)
                        .padding(km::line())
                        .style(super::well_style)
                        .into(),
                );
                picked.is_some()
            };
            kit::form::popover(
                crate::tr!("cui", "append-tool"),
                close.clone(),
                kit::form::rows(parts),
                Some(ok_cancel(ok)),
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
            kit::form::popover(
                crate::tr!("cui", "manage"),
                close.clone(),
                kit::form::rows(parts),
                Some(kit::form::footer(vec![kit::form::button(
                    crate::tr!("cui", "close"),
                    close.clone(),
                )])),
            )
        }
    };
    // Over the window, which a press outside the dialog does not reach.
    let catcher =
        mouse_area(Space::new().width(Length::Fill).height(Length::Fill)).on_press(Message::Noop);
    iced::widget::stack![catcher, container(popover).center(Length::Fill)].into()
}
