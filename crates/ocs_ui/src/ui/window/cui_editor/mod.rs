//! The Customize window (CUI): a tree of what can be customized on the
//! left (toolbars, menus, the Quick Access Toolbar, the right-click menu,
//! the ribbon's own panels, workspaces), the picked element's properties on
//! the right. Every change shows at once and is kept in the user's
//! customization file.

pub mod commands;
mod props;
mod tree;

use std::collections::BTreeSet;

use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Element, Length};

use crate::ui::cui::{ControlKind, CuiFile, ToolbarPos};
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::common::muted_style;
use crate::ui::style::kit_metrics as km;

/// The tree's top nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Node {
    #[default]
    Toolbars,
    Menus,
    Qat,
    ContextMenu,
    RibbonPanels,
    Workspaces,
}

impl Node {
    pub const ALL: [Node; 6] = [
        Node::Toolbars,
        Node::Menus,
        Node::Qat,
        Node::ContextMenu,
        Node::RibbonPanels,
        Node::Workspaces,
    ];

    pub fn label(self) -> String {
        match self {
            Node::Toolbars => crate::tr!("cui", "node-toolbars"),
            Node::Menus => crate::tr!("cui", "node-menus"),
            Node::Qat => crate::tr!("cui", "node-qat"),
            Node::ContextMenu => crate::tr!("cui", "node-context-menu"),
            Node::RibbonPanels => crate::tr!("cui", "node-ribbon-panels"),
            Node::Workspaces => crate::tr!("cui", "node-workspaces"),
        }
    }
}

/// The window's own state.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub node: Node,
    /// The picked toolbar (alias).
    pub toolbar: Option<String>,
    /// The picked item of that toolbar.
    pub item: Option<usize>,
    /// Toolbars folded open in the tree.
    pub open: BTreeSet<String>,
    /// The alias as typed, applied on Enter.
    pub alias_draft: Option<String>,
    /// The command a new tool runs, as typed.
    pub command_draft: String,
    /// The title of a new toolbar, as typed.
    pub toolbar_draft: String,
    /// What the last edit could not do.
    pub error: Option<String>,
    /// The open list (position, control kind, flyout target, File menu).
    pub list: Option<&'static str>,
    /// The command search, and the match F3 is on.
    pub search: String,
    pub hit: usize,
    /// A command being dragged from the list into the tree.
    pub dragging: Option<String>,
    /// The picked menu entry (Menus).
    pub menu: Option<crate::ui::cui::edit::MenuPath>,
    /// Menus and submenus folded open, by their alias.
    pub open_menus: BTreeSet<String>,
    /// The picked QAT item.
    pub qat_item: Option<usize>,
    /// The picked workspace.
    pub workspace: Option<String>,
    /// The title a new menu or submenu gets, as typed.
    pub menu_draft: String,
}

/// What happens in the window.
#[derive(Clone, Debug)]
pub enum Msg {
    Node(Node),
    SelectToolbar(String),
    SelectItem(String, usize),
    Fold(String),
    /// The title a new toolbar gets, as typed.
    ToolbarDraft(String),
    AppendToolbar,
    /// The command a new tool runs, as typed.
    CommandDraft(String),
    AppendTool,
    AppendFlyout,
    AppendControl,
    AppendSeparator,
    Delete,
    /// Move the picked item up (`true`) or down.
    Move(bool),
    /// Drop the user's changes to the picked toolbar.
    Revert,
    // Toolbar properties.
    Title(String),
    AliasDraft(String),
    AliasCommit,
    Position(ToolbarPos),
    Display(bool),
    Rows(String),
    X(String),
    Y(String),
    FlyoutOnly(bool),
    // Tool, flyout and control properties.
    ToolTitle(String),
    Help(String),
    Command(String),
    SmallImage(String),
    LargeImage(String),
    FlyoutTarget(String),
    OwnIcon(bool),
    Control(ControlKind),
    /// Open one of the lists, or close the one open.
    List(Option<&'static str>),
    /// File ▸ Load partial customization file…
    LoadPartial,
    /// File ▸ Save main customization file as… (export).
    SaveMainAs,
    /// The ribbon's own panels (My Tools).
    RibbonPanels,
    /// The command search, as typed.
    Search(String),
    /// F3 (forward) or Shift+F3: the next or previous match.
    FindNext(bool),
    /// A command row was pressed: it may be dragged into the tree.
    DragCommand(String),
    /// Let go over the command row it was taken from: a click, which adds
    /// it after the picked item.
    AddCommand(String),
    /// Let go over a toolbar (`None`: at its end) or an item of one.
    DropOn(String, Option<usize>),
    /// Let go anywhere else.
    DragEnd,
    // Menus.
    SelectMenu(crate::ui::cui::edit::MenuPath),
    FoldMenu(String),
    MenuDraft(String),
    AppendMenu,
    AppendSubmenu,
    AppendMenuSeparator,
    MenuTitle(String),
    MenuShortcut(String),
    // Quick Access Toolbar.
    SelectQat(usize),
    // Right-click menu.
    ContextToggle(String),
    ContextDelete(usize),
    // Workspaces.
    SelectWorkspace(String),
    WorkspaceMenubar(bool),
    WorkspaceRibbon(bool),
    WorkspaceSize(crate::ui::cui::ButtonSize),
    WorkspaceToolbar(String, bool),
}

fn msg(m: Msg) -> Message {
    Message::Cui(crate::ui::cui::Msg::Editor(m))
}

/// The window's width, and the tree's.
pub const WIDTH: f32 = 900.0;
const TREE_W: f32 = 300.0;
/// The lists' heights before the window is resized.
const BODY_H: f32 = 460.0;

/// What the window reads.
pub struct Ctx<'a> {
    pub state: &'a State,
    /// The customization in effect.
    pub cui: &'a CuiFile,
    /// The shipped file, to tell shipped toolbars from the user's.
    pub main: &'a CuiFile,
    /// The user's file: what was changed.
    pub user: &'a CuiFile,
    /// The commands the search finds.
    pub commands: Vec<String>,
    /// The right-click menu's rows as shipped: key and label.
    pub context_rows: Vec<(String, String)>,
    /// The workspace in use.
    pub current_workspace: String,
    pub sizing: crate::ui::modal::ModalSizing,
}

pub fn view_window<'a>(ctx: Ctx<'a>) -> Element<'a, Message> {
    let fill = ctx.sizing.height == Length::Fill;
    let height = if fill {
        Length::Fill
    } else {
        Length::Fixed(BODY_H)
    };
    let tree = container(scrollable(tree::view(&ctx)).height(Length::Fill))
        .width(Length::Fixed(TREE_W))
        .height(height)
        .padding(1)
        .style(well_style);
    let side: Element<'a, Message> = container(scrollable(props::view(&ctx)).height(Length::Fill))
        .width(Length::Fill)
        .height(height)
        .into();
    let file = file_menu(ctx.state);
    let error: Element<'a, Message> = match &ctx.state.error {
        Some(error) => kit::form::hint(error.clone(), true),
        None => Space::new().height(0).into(),
    };
    let footer = kit::form::footer(vec![kit::form::button(
        crate::tr!("cui", "close"),
        Message::CloseModal,
    )]);
    let body = column![
        container(
            row![
                file,
                text(crate::tr!("cui", "hint")).size(12).style(muted_style)
            ]
            .spacing(12)
            .align_y(iced::Center)
        )
        .padding([8.0, km::FORM_LABEL_X]),
        row![tree, side]
            .spacing(12)
            .height(if fill { Length::Fill } else { Length::Shrink }),
        error,
        footer,
    ]
    .spacing(8)
    .width(if ctx.sizing.width == Length::Fill {
        Length::Fill
    } else {
        Length::Fixed(WIDTH)
    });
    if ctx.state.dragging.is_some() {
        // Let go anywhere: the drag ends (over a tree row, after the drop).
        iced::widget::mouse_area(body)
            .on_release(msg(Msg::DragEnd))
            .interaction(iced::mouse::Interaction::Grabbing)
            .into()
    } else {
        body.into()
    }
}

/// The File ▾ menu: load a partial file, save the main one as a copy.
fn file_menu<'a>(state: &State) -> Element<'a, Message> {
    use crate::ui::dropdown_list::DropdownList;
    const ID: &str = "file";
    let open = state.list == Some(ID);
    let rows = vec![
        kit::dropdown_option(
            crate::tr!("cui", "load-partial"),
            "load",
            msg(Msg::LoadPartial),
            false,
        ),
        kit::dropdown_option(
            crate::tr!("cui", "save-main-as"),
            "save",
            msg(Msg::SaveMainAs),
            false,
        ),
    ];
    let head = kit::dropdown_head(
        crate::tr!("cui", "file"),
        false,
        open,
        msg(Msg::List((!open).then_some(ID))),
    );
    let head = container(head).width(Length::Fixed(120.0));
    kit::dropdown(
        head.into(),
        DropdownList::new(rows).on_escape(msg(Msg::List(None))),
        240.0,
        msg(Msg::List(None)),
        open,
    )
}

/// A framed, inset area: the tree.
fn well_style(theme: &iced::Theme) -> container::Style {
    use crate::ui::style::chrome;
    container::Style {
        background: Some(iced::Background::Color(chrome::surface(theme))),
        border: iced::Border {
            color: chrome::border(theme),
            width: 1.0,
            radius: 3.0.into(),
        },
        ..Default::default()
    }
}
