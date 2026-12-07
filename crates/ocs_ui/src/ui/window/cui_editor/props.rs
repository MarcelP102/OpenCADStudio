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

/// A property of a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CmdField {
    Name,
    /// The name typed to run it.
    Cli,
    Macro,
    Help,
    Small,
    Large,
}

/// A command's property field that changes it as it is typed.
pub(super) fn instant_field<'a>(which: CmdField, value: &str) -> Element<'a, Message> {
    let to: fn(String) -> Msg = match which {
        CmdField::Name => Msg::ToolTitle,
        CmdField::Cli => Msg::Cli,
        CmdField::Macro => Msg::Command,
        CmdField::Help => Msg::Help,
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
    let used = crate::ui::cui::command::places_of(ctx.cui, id);
    let used = if used.is_empty() {
        crate::tr!("cui", "used-nowhere")
    } else {
        used.join(", ")
    };
    let mut out = vec![
        kit::form::section(title),
        kit::form::row(
            crate::tr!("cui", "prop-name"),
            field(CmdField::Name, &command.name),
        ),
        read_only(crate::tr!("cui", "prop-command-id"), &command.id),
        kit::form::row(
            crate::tr!("cui", "prop-command"),
            field(CmdField::Macro, &command.macro_),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-cli"),
            field(CmdField::Cli, &command.cli),
        ),
        kit::form::hint(crate::tr!("cui", "cli-hint"), false),
        kit::form::row(
            crate::tr!("cui", "prop-help"),
            field(CmdField::Help, &command.help),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-image-small"),
            with_browse(
                field(CmdField::Small, &image_text(&command.small)),
                id,
                false,
            ),
        ),
        kit::form::row(
            crate::tr!("cui", "prop-image-large"),
            with_browse(
                field(CmdField::Large, &image_text(&command.large)),
                id,
                true,
            ),
        ),
        kit::form::hint(crate::tr!("cui", "image-hint"), false),
        read_only(crate::tr!("cui", "used-in"), &used),
    ];
    let mut buttons: Vec<Element<'a, Message>> = Vec::new();
    if edited {
        buttons.push(kit::form::button(
            crate::tr!("cui", "revert"),
            msg(Msg::RevertCommand(id.to_string())),
        ));
    }
    if !is_shipped(ctx.base, id) {
        buttons.push(kit::form::button(
            crate::tr!("cui", "delete-command"),
            msg(Msg::DeleteCommand(id.to_string())),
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

/// A picture's field with Browse…, which keeps a copy of a picture file
/// for the command `id`'s small or `large` picture.
fn with_browse<'a>(field: Element<'a, Message>, id: &str, large: bool) -> Element<'a, Message> {
    if cfg!(target_arch = "wasm32") {
        return field;
    }
    iced::widget::row![
        iced::widget::container(field).width(iced::Length::Fill),
        kit::form::button(
            crate::tr!("cui", "image-browse"),
            msg(Msg::BrowsePicture(id.to_string(), large)),
        ),
    ]
    .spacing(km::FORM_BUTTON_GAP)
    .align_y(iced::alignment::Vertical::Center)
    .into()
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
        ToolbarItem::Kept(_) => vec![kit::form::hint(crate::tr!("cui", "kept-hint"), false)],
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
    // A command picked in the Command List shows until a row of the tree
    // is picked.
    if let Some(id) = &state.command_pick {
        parts.extend(command_props(ctx, id, &instant_field));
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
        Node::ShortcutMenus => {
            // A whole menu has no properties of its own here: its alias
            // says when it shows.
            if state.menu.as_ref().is_none_or(|(_, path)| path.is_empty()) {
                parts.push(kit::form::hint(
                    crate::tr!("cui", "shortcut-menus-hint"),
                    false,
                ));
            } else {
                parts.extend(menu_props(ctx));
            }
        }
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
        Some(MenuItem::Item(tool)) => {
            let mut out = vec![
                kit::form::section(crate::tr!("cui", "menu-item-props")),
                kit::form::row(
                    crate::tr!("cui", "prop-label"),
                    field(&tool.label, Msg::Label),
                ),
                kit::form::row(
                    crate::tr!("cui", "prop-shortcut"),
                    field(&tool.shortcut, Msg::MenuShortcut),
                ),
                kit::form::hint(crate::tr!("cui", "mnemonic-hint"), false),
            ];
            out.extend(command_props(ctx, &tool.cmd, &instant_field));
            out
        }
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
        Some(MenuItem::Kept(_)) => vec![kit::form::hint(crate::tr!("cui", "kept-hint"), false)],
        None => Vec::new(),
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
