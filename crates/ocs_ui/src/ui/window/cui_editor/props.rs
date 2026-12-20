//! The properties pane under the trees: the picked toolbar's, menu's or
//! item's properties (Title, Tool ID, Help, Command,
//! Image). What is added or removed is in the tree's right-click menus.

use iced::widget::{text_input, Space};
use iced::{Element, Length};

use super::{msg, Ctx, Msg, Node, TreeTarget};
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

/// A picture as its field shows it: a built-in icon by its shortest name.
fn image_text(image: &Option<Image>) -> String {
    match image {
        Some(Image::Builtin(name)) => {
            let path = crate::ui::icons::icon_path(name).unwrap_or(name);
            crate::ui::icons::short_icon_name(path).to_string()
        }
        Some(image) => image.to_attr(),
        None => String::new(),
    }
}

/// A property of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CmdField {
    Name,
    Macro,
    Help,
    /// Small and large at once, while they are the same picture.
    Image,
    Small,
    Large,
}

/// A command's property field that changes it as it is typed.
pub(super) fn instant_field<'a>(which: CmdField, value: &str) -> Element<'a, Message> {
    let to: fn(String) -> Msg = match which {
        CmdField::Name => Msg::ToolTitle,
        CmdField::Macro => Msg::Command,
        CmdField::Help => Msg::Help,
        CmdField::Image => Msg::Image,
        CmdField::Small => Msg::SmallImage,
        CmdField::Large => Msg::LargeImage,
    };
    field(value, to)
}

/// The properties of command `id`, shared by every place that uses it:
/// its name, id, macro, help and pictures, where it is used, and Revert
/// (a changed shipped command) or Delete (one of the user's). `field`
/// draws an editable property.
pub(super) fn command_props<'a>(
    ctx: &Ctx<'a>,
    id: &str,
    field: &dyn Fn(CmdField, &str) -> Element<'a, Message>,
) -> Vec<Element<'a, Message>> {
    use crate::ui::cui::edit_command::{is_edited, is_shipped};
    let Some(command) = ctx.cui.command(id) else {
        return vec![kit::form::hint(
            crate::tr!("cui", "command-missing", id = id.to_string()),
            true,
        )];
    };
    let mut title = crate::tr!("cui", "command-props");
    let edited = is_edited(ctx.user, ctx.base, id);
    if edited {
        title = format!("{title}  ({})", crate::tr!("cui", "edited"));
    }
    let then = ctx.applied.command(id);
    let changed = |now: &str, was: fn(&crate::ui::cui::command::CommandDef) -> String| {
        then.is_none_or(|then| was(then) != now)
    };
    let mut out = vec![
        kit::form::section(title),
        kit::form::row_marked(
            crate::tr!("cui", "prop-name"),
            field(CmdField::Name, &command.name),
            changed(&command.name, |c| c.name.clone()),
        ),
        read_only(crate::tr!("cui", "prop-command-id"), &command.id),
        kit::form::row_marked(
            crate::tr!("cui", "prop-command"),
            field(CmdField::Macro, &command.macro_),
            changed(&command.macro_, |c| c.macro_.clone()),
        ),
        kit::form::row_marked(
            crate::tr!("cui", "prop-help"),
            field(CmdField::Help, &command.help),
            changed(&command.help, |c| c.help.clone()),
        ),
    ];
    let (small, large) = (image_text(&command.small), image_text(&command.large));
    if small == large || small.is_empty() || large.is_empty() {
        // One picture for both sizes (or only one set): one field shows
        // it and sets both.
        let one = if small.is_empty() { &large } else { &small };
        out.push(kit::form::row_marked(
            crate::tr!("cui", "prop-image"),
            with_picker(field(CmdField::Image, one), command),
            then.is_none_or(|c| image_text(&c.small) != small || image_text(&c.large) != large),
        ));
    } else {
        out.push(kit::form::row_marked(
            crate::tr!("cui", "prop-image-small"),
            with_picker(field(CmdField::Small, &small), command),
            changed(&small, |c| image_text(&c.small)),
        ));
        out.push(kit::form::row_marked(
            crate::tr!("cui", "prop-image-large"),
            with_picker(field(CmdField::Large, &large), command),
            changed(&large, |c| image_text(&c.large)),
        ));
    }
    out.push(used_in(ctx, id));
    let mut buttons: Vec<Element<'a, Message>> = Vec::new();
    if edited {
        buttons.push(kit::form::button(
            crate::tr!("cui", "revert"),
            msg(Msg::RevertCommand(id.to_string())),
        ));
    }
    // The user's own and a partial file's can be deleted, when unused.
    if !is_shipped(ctx.base, id) || super::tools::owner(&ctx.partials, id).is_some() {
        buttons.push(kit::form::button(
            crate::tr!("cui", "delete-tool"),
            msg(Msg::DeleteTool(id.to_string())),
        ));
    }
    if !buttons.is_empty() {
        out.push(
            iced::widget::row(buttons)
                .spacing(km::FORM_BUTTON_GAP)
                .into(),
        );
    }
    out
}

/// A picture's field with "…", which opens Tool Image for the command's
/// pictures.
fn with_picker<'a>(
    field: Element<'a, Message>,
    command: &crate::ui::cui::command::CommandDef,
) -> Element<'a, Message> {
    // Only a command without a picture of its own needs its fallback.
    let fallback = if command.small.is_none() && command.large.is_none() {
        crate::ui::menu_bar::command_icon_name(&command.macro_)
    } else {
        None
    };
    let open = super::picture::PicDraft::of(
        &command.id,
        command.small.as_ref(),
        command.large.as_ref(),
        fallback,
    );
    iced::widget::row![
        iced::widget::container(field).width(iced::Length::Fill),
        kit::form::button(
            "…",
            msg(Msg::Dialog(Some(super::Dialog::Picture(Box::new(open))))),
        ),
    ]
    .spacing(km::FORM_BUTTON_GAP)
    .align_y(iced::alignment::Vertical::Center)
    .into()
}

pub(super) fn position_name(pos: ToolbarPos) -> String {
    match pos {
        ToolbarPos::Floating => crate::tr!("cui", "pos-floating"),
        ToolbarPos::Top => crate::tr!("cui", "pos-top"),
        ToolbarPos::Left => crate::tr!("cui", "pos-left"),
        ToolbarPos::Bottom => crate::tr!("cui", "pos-bottom"),
        ToolbarPos::Right => crate::tr!("cui", "pos-right"),
    }
}

/// A list of `options` (value, label); picking sends `pick(value)`.
pub(super) fn select<'a, T: Copy + PartialEq + 'a>(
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
    let then = ctx.applied.toolbar(&toolbar.alias);
    let changed = |was: &dyn Fn(&Toolbar) -> bool| then.is_none_or(|then| !was(then));
    let positions = ToolbarPos::ALL
        .into_iter()
        .map(|pos| (pos, position_name(pos)))
        .collect();
    vec![
        kit::form::section(crate::tr!("cui", "toolbar-props")),
        kit::form::row_marked(
            crate::tr!("cui", "prop-title"),
            field(&toolbar.title, Msg::Title),
            changed(&|t| t.title == toolbar.title),
        ),
        element_id(if toolbar.uid.is_empty() {
            &toolbar.alias
        } else {
            &toolbar.uid
        }),
        kit::form::row(crate::tr!("cui", "prop-alias"), alias_field.into()),
        kit::form::row_marked(
            crate::tr!("cui", "prop-position"),
            select(ctx, "position", toolbar.pos, positions, Msg::Position),
            changed(&|t| t.pos == toolbar.pos),
        ),
        kit::form::check(
            crate::tr!("cui", "prop-display"),
            toolbar.display,
            Some(msg(Msg::Display(!toolbar.display))),
        ),
        kit::form::row_marked(
            crate::tr!("cui", "prop-rows"),
            field(&toolbar.rows.to_string(), Msg::Rows),
            changed(&|t| t.rows == toolbar.rows),
        ),
        kit::form::row_marked(
            crate::tr!("cui", "prop-x"),
            field(&toolbar.x.to_string(), Msg::X),
            changed(&|t| t.x == toolbar.x),
        ),
        kit::form::row_marked(
            crate::tr!("cui", "prop-y"),
            field(&toolbar.y.to_string(), Msg::Y),
            changed(&|t| t.y == toolbar.y),
        ),
    ]
}

fn item_props<'a>(ctx: &Ctx<'a>, item: &'a ToolbarItem) -> Vec<Element<'a, Message>> {
    match item {
        ToolbarItem::Tool(tool) => command_props(ctx, &tool.cmd, &instant_field),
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
        ToolbarItem::Control(kind, width) => {
            let kinds = ControlKind::ALL
                .into_iter()
                .filter(|k| {
                    !k.ribbon_only()
                        && !matches!(k, ControlKind::SwitchWindows | ControlKind::UserInterface)
                })
                .map(|k| (k, super::tree::control_name(k)))
                .collect();
            vec![
                kit::form::section(crate::tr!("cui", "control-props")),
                kit::form::row(
                    crate::tr!("cui", "prop-control"),
                    select(ctx, "control", *kind, kinds, Msg::Control),
                ),
                // Empty: its own width.
                kit::form::row(
                    crate::tr!("cui", "width"),
                    field(
                        &width.map(|w| w.to_string()).unwrap_or_default(),
                        Msg::ControlWidth,
                    ),
                ),
            ]
        }
        ToolbarItem::Separator => vec![kit::form::hint(crate::tr!("cui", "separator-hint"), false)],
        ToolbarItem::Kept(_) => vec![kit::form::hint(crate::tr!("cui", "kept-hint"), false)],
    }
}

/// The preview of the picked toolbar (also while one of its items is
/// picked), as it floats: the toolbars' own frame, but inert.
pub(super) fn toolbar_preview<'a>(
    ctx: &Ctx<'a>,
    toolbar: &'a Toolbar,
) -> Option<Element<'a, Message>> {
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
    // A command picked in the Command List shows until a row of the tree
    // is picked.
    if let Some(id) = &state.command_pick {
        parts.extend(command_props(ctx, id, &instant_field));
        parts.push(Space::new().height(km::FORM_SECTION_GAP).into());
        return kit::form::rows(parts).width(Length::Fill).into();
    }
    // So does a file or toolbox picked there.
    if let Some(target) = &state.tools_pick {
        parts.extend(tools_props(ctx, target));
        parts.push(Space::new().height(km::FORM_SECTION_GAP).into());
        return kit::form::rows(parts).width(Length::Fill).into();
    }
    match state.node {
        // Pages of rows of their own, without a tree.
        Node::Keyboard | Node::Aliases => {}
        Node::Toolbars => {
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
        Node::ShortcutMenus => match state.menu.as_ref() {
            Some((key, path)) if path.is_empty() => match ctx.cui.shortcut_menu(key) {
                Some(menu) => parts.extend(shortcut_menu_props(ctx, menu)),
                None => parts.push(kit::form::hint(
                    crate::tr!("cui", "shortcut-menus-hint"),
                    false,
                )),
            },
            Some(_) => parts.extend(menu_props(ctx)),
            None => parts.push(kit::form::hint(
                crate::tr!("cui", "shortcut-menus-hint"),
                false,
            )),
        },
        Node::Workspaces => parts.extend(super::workspaces::props(ctx)),
    }
    parts.push(Space::new().height(km::FORM_SECTION_GAP).into());
    kit::form::rows(parts).width(Length::Fill).into()
}

/// A file's or a toolbox's properties, picked in the Available tools.
fn tools_props<'a>(ctx: &Ctx<'a>, target: &TreeTarget) -> Vec<Element<'a, Message>> {
    match target {
        TreeTarget::FileGroup(None) | TreeTarget::Group => group_props(ctx),
        TreeTarget::FileGroup(Some(group)) | TreeTarget::Partial(group) => vec![
            kit::form::section(crate::tr!("cui", "menu-group")),
            read_only(crate::tr!("cui", "prop-name"), group),
            read_only(
                crate::tr!("cui", "prop-file"),
                &crate::ui::cui::store::partial_file(group)
                    .map(|path| path.display().to_string())
                    .unwrap_or_default(),
            ),
        ],
        TreeTarget::Toolbox(name) => {
            let shown = super::tools::toolbox_title(&ctx.partials, name);
            let typed = ctx
                .state
                .toolbox_draft
                .clone()
                .unwrap_or_else(|| shown.clone());
            let old = name.clone();
            let submit = typed.clone();
            vec![
                kit::form::section(crate::tr!("cui", "toolbox")),
                kit::form::row(
                    crate::tr!("cui", "prop-name"),
                    text_input("", &typed)
                        .on_input(|s| msg(Msg::ToolboxDraft(s)))
                        .on_submit(msg(Msg::RenameToolbox(old, submit)))
                        .size(ui_text::UI)
                        .padding([2, 6])
                        .style(field_style)
                        .into(),
                ),
            ]
        }
        _ => Vec::new(),
    }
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
/// The ID the file keeps an element by (`tbDraw`, `mnFile`), not edited.
/// A whole right-click menu: its title, ID and the aliases it shows for,
/// with "…" to change them.
fn shortcut_menu_props<'a>(
    ctx: &Ctx<'a>,
    menu: &crate::ui::cui::Menu,
) -> Vec<Element<'a, Message>> {
    let changed = ctx
        .applied
        .shortcut_menu(&menu.alias)
        .is_none_or(|m| m.title != menu.title);
    let aliases: Vec<String> = menu.answers().iter().map(|a| a.to_string()).collect();
    let edit = msg(Msg::Dialog(Some(super::Dialog::ContextMenu(Box::new(
        super::context_menu::CtxDraft::editing(&menu.alias, &menu.title, aliases.clone()),
    )))));
    vec![
        kit::form::section(crate::tr!("cui", "menu-props")),
        kit::form::row_marked(
            crate::tr!("cui", "prop-title"),
            field(&menu.title, Msg::MenuTitle),
            changed,
        ),
        element_id(&menu.alias),
        kit::form::row(
            crate::tr!("cui", "prop-aliases"),
            iced::widget::row![
                text_input("", &aliases.join(", "))
                    .size(ui_text::UI)
                    .padding([2, 6])
                    .style(field_style),
                kit::form::button("…", edit),
            ]
            .spacing(4)
            .align_y(iced::Center)
            .into(),
        ),
        kit::form::hint(crate::tr!("cui", "shortcut-menus-hint"), false),
    ]
}

pub(super) fn element_id<'a>(id: &str) -> Element<'a, Message> {
    read_only(crate::tr!("cui", "prop-element-id"), id)
}

/// Where a command is used: each place by its name and kind; a double
/// click on one opens it on its page, its item picked.
fn used_in<'a>(ctx: &Ctx<'a>, id: &str) -> Element<'a, Message> {
    use crate::ui::cui::command::{uses_of, PlaceAt, PlaceKind};
    use crate::ui::cui::ribbon::Part;
    let places = uses_of(ctx.cui, id);
    if places.is_empty() {
        return read_only(
            crate::tr!("cui", "used-in"),
            &crate::tr!("cui", "used-nowhere"),
        );
    }
    let chips: Vec<Element<'a, Message>> = places
        .into_iter()
        .map(|place| {
            let label = match place.kind {
                PlaceKind::Toolbar => crate::tr!("cui", "place-toolbar", name = place.title),
                PlaceKind::Qat => place.title,
                PlaceKind::RibbonPanel => crate::tr!("cui", "place-panel", name = place.title),
                PlaceKind::Menu => crate::tr!("cui", "place-menu", name = place.title),
                PlaceKind::ShortcutMenu => {
                    let alias = match &place.at {
                        PlaceAt::Menu(alias, _) => alias.as_str(),
                        _ => "",
                    };
                    let name = ctx
                        .cui
                        .shortcut_menu(alias)
                        .map_or(place.title, super::tree::shortcut_title);
                    crate::tr!("cui", "place-shortcut-menu", name = name)
                }
            };
            let target = match place.at {
                PlaceAt::Toolbar(alias, index) => TreeTarget::ToolbarItem(alias, index),
                PlaceAt::Qat(index) => TreeTarget::QatItem(index),
                PlaceAt::Panel(alias, path, index, entry) => TreeTarget::PanelPart(
                    alias,
                    match entry {
                        Some(entry) => Part::Entry(path, index, entry),
                        None => Part::Item(path, index),
                    },
                ),
                PlaceAt::Menu(alias, path) => TreeTarget::Menu((alias, path)),
            };
            place_chip(label, target)
        })
        .collect();
    kit::form::row(
        crate::tr!("cui", "used-in"),
        iced::widget::container(
            iced::widget::Row::with_children(chips)
                .spacing(km::FORM_TILE_GAP)
                .wrap()
                .vertical_spacing(km::FORM_TILE_GAP),
        )
        .width(Length::Fill)
        .padding([2, 4])
        .style(super::well_style)
        .into(),
    )
}

/// One place of [`used_in`]: lit under the pointer, opened by a double
/// click.
fn place_chip<'a>(label: String, target: TreeTarget) -> Element<'a, Message> {
    use crate::ui::style::chrome;
    let chip = |lit: bool| {
        iced::widget::container(iced::widget::text(label.clone()).size(ui_text::UI))
            .padding([0, 6])
            .style(move |theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(if lit {
                    chrome::hover(theme)
                } else {
                    chrome::row_selected_inactive(theme)
                })),
                border: iced::Border {
                    radius: 3.0.into(),
                    ..Default::default()
                },
                text_color: Some(chrome::text(theme)),
                ..Default::default()
            })
    };
    iced::widget::mouse_area(iced::widget::hover(chip(false), chip(true)))
        .on_double_click(msg(Msg::Reveal(target)))
        .interaction(iced::mouse::Interaction::Pointer)
        .into()
}

pub(super) fn read_only<'a>(name: String, value: &str) -> Element<'a, Message> {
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
        let changed = ctx
            .applied
            .menu(&path.0)
            .is_none_or(|m| m.title != menu.title);
        return vec![
            kit::form::section(crate::tr!("cui", "menu-props")),
            element_id(&menu.alias),
            kit::form::row_marked(
                crate::tr!("cui", "prop-title"),
                field(&menu.title, Msg::MenuTitle),
                changed,
            ),
            kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
        ];
    }
    let then = crate::ui::cui::edit::menu_entry(ctx.applied, path);
    match crate::ui::cui::edit::menu_entry(ctx.cui, path) {
        Some(MenuItem::Item(tool)) => {
            let was = match then {
                Some(MenuItem::Item(was)) => Some(was),
                _ => None,
            };
            let mut out = vec![
                kit::form::section(crate::tr!("cui", "menu-item-props")),
                kit::form::row_marked(
                    crate::tr!("cui", "prop-label"),
                    field(&tool.label, Msg::Label),
                    was.is_none_or(|was| was.label != tool.label),
                ),
                kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
            ];
            out.extend(command_props(ctx, &tool.cmd, &instant_field));
            out
        }
        Some(MenuItem::Sub(sub)) => vec![
            kit::form::section(crate::tr!("cui", "menu-props")),
            element_id(&sub.alias),
            kit::form::row_marked(
                crate::tr!("cui", "prop-title"),
                field(&sub.title, Msg::MenuTitle),
                !matches!(then, Some(MenuItem::Sub(was)) if was.title == sub.title),
            ),
        ],
        Some(MenuItem::Separator) => {
            vec![kit::form::hint(crate::tr!("cui", "separator-hint"), false)]
        }
        Some(MenuItem::Kept(_)) => vec![kit::form::hint(crate::tr!("cui", "kept-hint"), false)],
        None => Vec::new(),
    }
}
