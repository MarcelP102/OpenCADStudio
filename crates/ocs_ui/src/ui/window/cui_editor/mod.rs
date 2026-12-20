//! The Customize window (CUI): a File menu, the
//! main customization file and a search box on top; tabs (Menus,
//! Toolbars, Ribbon, Workspaces); under them the tab's tree on the left
//! and the available tools on the right, grouped by toolbox, to drag from
//! right to left; the picked element's properties below; "Manage your
//! customizations…", OK, Apply and Cancel at the foot. A right-click in the
//! tree offers what can be added or removed there. Changes are made on a
//! working copy shown in the window: Apply (and OK) put them in effect and
//! keep them in the user's customization file; Cancel, ✕ or Esc with
//! changes not applied asks whether to apply them first.

pub mod commands;
pub mod context_menu;
mod dialog;
pub mod picture;
mod props;
pub mod ribbon;
pub mod tools;
pub mod tree;
pub use tree::control_name;
pub use tree::flyout_fold_key;
mod tree_menu;
pub mod workspaces;

use std::collections::BTreeSet;

use iced::widget::{column, container, row, scrollable, text, Space};
use iced::{Element, Length};

use crate::ui::cui::{ControlKind, CuiFile, ToolbarPos};
use crate::ui::kit;
use crate::ui::message::Message;
use crate::ui::style::kit_metrics as km;
use crate::ui::style::text as ui_text;

/// The tree's top nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Node {
    #[default]
    Toolbars,
    Menus,
    Qat,
    ShortcutMenus,
    RibbonTabs,
    RibbonPanels,
    Workspaces,
    /// The keys that run commands.
    Keyboard,
    /// The short names typed for commands.
    Aliases,
}

impl Node {
    pub const ALL: [Node; 9] = [
        Node::Toolbars,
        Node::Menus,
        Node::Qat,
        Node::ShortcutMenus,
        Node::RibbonTabs,
        Node::RibbonPanels,
        Node::Workspaces,
        Node::Keyboard,
        Node::Aliases,
    ];

    /// The page's name in the settings.
    pub fn key(self) -> &'static str {
        match self {
            Node::Toolbars => "toolbars",
            Node::Menus => "menus",
            Node::Qat => "qat",
            Node::ShortcutMenus => "shortcut-menus",
            Node::RibbonTabs => "ribbon-tabs",
            Node::RibbonPanels => "ribbon-panels",
            Node::Workspaces => "workspaces",
            Node::Keyboard => "keyboard",
            Node::Aliases => "aliases",
        }
    }

    /// The page named `key` in the settings.
    pub fn from_key(key: &str) -> Option<Node> {
        Node::ALL.into_iter().find(|node| node.key() == key)
    }

    pub fn label(self) -> String {
        match self {
            Node::Toolbars => crate::tr!("cui", "node-toolbars"),
            Node::Menus => crate::tr!("cui", "node-menus"),
            Node::Qat => crate::tr!("cui", "node-qat"),
            Node::ShortcutMenus => crate::tr!("cui", "node-shortcut-menus"),
            Node::RibbonTabs => crate::tr!("cui", "node-ribbon-tabs"),
            Node::RibbonPanels => crate::tr!("cui", "node-ribbon-panels"),
            Node::Workspaces => crate::tr!("cui", "node-workspaces"),
            Node::Keyboard => crate::tr!("ribbon-customize", "shortcuts"),
            Node::Aliases => crate::tr!("ribbon-customize", "aliases"),
        }
    }
}

impl Node {
    /// The page the node is shown on.
    pub fn tab(self) -> Tab {
        match self {
            Node::Menus => Tab::Menus,
            Node::ShortcutMenus => Tab::ShortcutMenus,
            Node::Toolbars => Tab::Toolbars,
            Node::Qat => Tab::Qat,
            Node::RibbonTabs | Node::RibbonPanels => Tab::Ribbon,
            Node::Workspaces => Tab::Workspaces,
            Node::Keyboard => Tab::Keyboard,
            Node::Aliases => Tab::Aliases,
        }
    }
}

/// The window's pages, in the column on its left. Mouse, Quad and
/// Properties are not customized here yet, so they are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Workspaces,
    Ribbon,
    Toolbars,
    Qat,
    Menus,
    ShortcutMenus,
    Keyboard,
    Aliases,
}

impl Tab {
    pub const ALL: [Tab; 8] = [
        Tab::Workspaces,
        Tab::Ribbon,
        Tab::Toolbars,
        Tab::Qat,
        Tab::Menus,
        Tab::ShortcutMenus,
        Tab::Keyboard,
        Tab::Aliases,
    ];

    pub fn label(self) -> String {
        match self {
            Tab::Menus => crate::tr!("cui", "node-menus"),
            Tab::ShortcutMenus => crate::tr!("cui", "node-shortcut-menus"),
            Tab::Toolbars => crate::tr!("cui", "node-toolbars"),
            Tab::Qat => crate::tr!("cui", "node-qat"),
            Tab::Ribbon => crate::tr!("cui", "tab-ribbon"),
            Tab::Workspaces => crate::tr!("cui", "node-workspaces"),
            Tab::Keyboard => crate::tr!("ribbon-customize", "shortcuts"),
            Tab::Aliases => crate::tr!("ribbon-customize", "aliases"),
        }
    }

    /// The line under the page's title.
    pub fn hint(self) -> String {
        match self {
            Tab::Menus => crate::tr!("cui", "page-menus-hint"),
            Tab::ShortcutMenus => crate::tr!("cui", "page-shortcut-menus-hint"),
            Tab::Toolbars => crate::tr!("cui", "page-toolbars-hint"),
            Tab::Qat => crate::tr!("cui", "page-qat-hint"),
            Tab::Ribbon => crate::tr!("cui", "page-ribbon-hint"),
            Tab::Workspaces => crate::tr!("cui", "page-workspaces-hint"),
            Tab::Keyboard => crate::tr!("ribbon-customize", "keys-hint"),
            Tab::Aliases => crate::tr!("ribbon-customize", "aliases-hint"),
        }
    }

    /// The page's picture in the column on the left.
    pub fn icon(self) -> &'static [u8] {
        use crate::ui::window::cui_look::art;
        match self {
            Tab::Workspaces => art::LAYOUT,
            Tab::Ribbon => art::PANELS,
            Tab::Toolbars => art::TOOLBAR,
            Tab::Qat => art::ZAP,
            Tab::Menus => art::MENU,
            Tab::ShortcutMenus => art::POINTER,
            Tab::Keyboard => art::KEYBOARD,
            Tab::Aliases => art::ALIAS,
        }
    }

    /// The tree's nodes on the page, the first one picked when it opens.
    pub fn nodes(self) -> &'static [Node] {
        match self {
            Tab::Menus => &[Node::Menus],
            Tab::ShortcutMenus => &[Node::ShortcutMenus],
            Tab::Toolbars => &[Node::Toolbars],
            Tab::Qat => &[Node::Qat],
            Tab::Ribbon => &[Node::RibbonTabs, Node::RibbonPanels],
            Tab::Workspaces => &[Node::Workspaces],
            Tab::Keyboard => &[Node::Keyboard],
            Tab::Aliases => &[Node::Aliases],
        }
    }
}

/// The tree row a right-click menu is open on.
#[derive(Clone, Debug, PartialEq)]
pub enum TreeTarget {
    /// The customization group at the tree's root.
    Group,
    /// A loaded partial file's group, by its name.
    Partial(String),
    Toolbar(String),
    ToolbarItem(String, usize),
    Menu(crate::ui::cui::edit::MenuPath),
    QatItem(usize),
    /// A ribbon tab of the user's.
    RibbonTab(String),
    /// The `usize`th panel on a tab.
    RibbonTabPanel(String, usize),
    /// A panel of the customization.
    RibbonPanel(String),
    /// A state some tabs show for (text being edited), by its rule's key.
    TabRule(String),
    /// The `usize`th tab shown for a state.
    TabRuleTab(String, usize),
    /// A part of a panel of the user's.
    PanelPart(String, crate::ui::cui::ribbon::Part),
    /// The Workspaces node.
    WsRoot,
    /// The Ribbon page's Tabs or Panels node, of the main group (`None`)
    /// or a partial file's.
    RibbonNode(Node, Option<String>),
    /// Entry `n` of the switch list: a workspace or a separator.
    WsEntry(usize),
    /// A list of workspace `name`.
    WsNode(String, crate::ui::cui::edit_workspace::WsList),
    /// A side of the Palettes list of workspace `name`.
    WsSide(String, crate::ui::cui::edit_workspace::PaletteSide),
    /// Entry `n` of a list of workspace `name`.
    WsItem(String, crate::ui::cui::edit_workspace::WsList, usize),
    /// A file of the Available tools: the main file (`None`) or a loaded
    /// partial file, by its group.
    FileGroup(Option<String>),
    /// A toolbox of the Available tools, by its resolved name.
    Toolbox(String),
    /// A tool of the Available tools, by its command id.
    Tool(String),
}

/// A tool as the "Add tool" dialog and a drag from the available tools
/// carry it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolDraft {
    pub title: String,
    pub help: String,
    pub command: String,
    /// The small picture, as typed; and the large one, empty when it is
    /// the small one.
    pub small: String,
    pub large: String,
}

impl ToolDraft {
    pub fn of(tool: &crate::ui::cui::Tool) -> ToolDraft {
        ToolDraft::with_pictures(
            tool.title.clone(),
            tool.help.clone(),
            tool.command.clone(),
            tool.small.as_ref(),
            tool.large.as_ref(),
        )
    }

    /// A draft with `small` and `large` pictures (the large one kept only
    /// when it differs).
    pub fn with_pictures(
        title: String,
        help: String,
        command: String,
        small: Option<&crate::ui::cui::Image>,
        large: Option<&crate::ui::cui::Image>,
    ) -> ToolDraft {
        let attr = |image: Option<&crate::ui::cui::Image>| {
            image.map(crate::ui::cui::Image::to_attr).unwrap_or_default()
        };
        let (small, large) = (attr(small), attr(large));
        let large = if large == small { String::new() } else { large };
        ToolDraft {
            title,
            help,
            command,
            small,
            large,
        }
    }

    /// The large picture as typed: the small one unless it has its own.
    pub fn large_or_small(&self) -> &str {
        if self.large.trim().is_empty() {
            &self.small
        } else {
            &self.large
        }
    }

    /// Whether it has two different pictures.
    pub fn two_pictures(&self) -> bool {
        self.large_or_small().trim() != self.small.trim()
    }
}

/// What is being dragged in the window.
#[derive(Clone, Debug, PartialEq)]
pub enum Drag {
    /// An available tool, into the tree.
    Tool(ToolDraft),
    /// A row of the tree, to another place in it.
    Row(TreeTarget),
    /// A control of the Available tools, onto a toolbar, the Quick Access
    /// Toolbar or a ribbon panel.
    Control(crate::ui::cui::ControlKind),
}

/// What a title dialog names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TitleFor {
    /// A new toolbar, in the user's file (`None`) or the partial file of
    /// that group.
    Toolbar(Option<String>),
    /// A new menu, likewise.
    Menu(Option<String>),
    Submenu,
    /// A new workspace, at that place in the switch list (the end when
    /// `None`).
    Workspace(Option<usize>),
    /// A new toolbox of the Available tools, in the main file (`None`)
    /// or the partial file of that group.
    Toolbox(Option<String>),
}

/// "Manage your customizations…": the changes unchecked (put back on OK),
/// the one whose properties show, and whether changes of only a toolbar's
/// place are listed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manage {
    pub unchecked: BTreeSet<crate::ui::cui::changes::Part>,
    pub picked: Option<crate::ui::cui::changes::Part>,
    pub positional: bool,
    /// The headings and elements of the list folded shut.
    pub closed: BTreeSet<String>,
}

/// A small dialog over the window.
#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    /// "Add toolbar", "Add menu", "Add submenu": a title.
    Title(TitleFor, String),
    /// "Add tool" / "Add item": an available tool (`create` off), shown
    /// greyed in the fields with the `toolbox` it comes from, or a new one
    /// typed into them.
    Tool {
        create: bool,
        picked: Option<ToolDraft>,
        toolbox: String,
        draft: ToolDraft,
    },
    /// "Manage your customizations…": the partial files, and the user's
    /// own changes.
    Manage,
    /// The window closed (Cancel, ✕ or Esc) with edits not applied: apply
    /// them, drop them, or go back to the window.
    ConfirmClose,
    /// "Add tool": a tool for toolbox `into` (resolved name), at place
    /// `at` there (the end when `None`): a copy of an available tool
    /// (`create` off, the `picked` one) or a new one typed into `draft`,
    /// in the same window as [`Dialog::Tool`].
    NewTool {
        into: String,
        at: Option<usize>,
        create: bool,
        picked: Option<ToolDraft>,
        draft: ToolDraft,
    },
    /// A message with OK: its heading and text (an edit that was refused).
    Notice(String, String),
    /// Delete the empty toolbox (resolved name)?
    ConfirmToolbox(String),
    /// Delete the unused tool (command id)?
    ConfirmTool(String),
    /// "Append context menu…" or "Edit menu aliases": a right-click
    /// menu's aliases.
    ContextMenu(Box<context_menu::CtxDraft>),
    /// "Tool Image": a command's picture.
    Picture(Box<picture::PicDraft>),
    /// "Select Ribbon Tab": the tab picked, for workspace `.0`'s ribbon
    /// list at `.1` (the end when `None`).
    PickTab(String, Option<usize>, Option<String>),
    /// "Add panel…": the panel picked, for ribbon tab `.0` at `.1` (the
    /// end when `None`).
    PickPanel(String, Option<usize>, Option<String>),
    /// Delete switch-list entry `n` (a workspace)?
    ConfirmWorkspace(usize),
    /// "Import workspace(s)": the ones of another file to copy in.
    ImportWorkspaces(Box<WsImport>),
}

/// The workspaces of another customization file, those ticked to import,
/// and what to do with one whose name is taken.
#[derive(Clone, Debug, PartialEq)]
pub struct WsImport {
    pub path: String,
    pub file: crate::ui::cui::CuiFile,
    /// One per workspace of `file`.
    pub ticked: Vec<bool>,
    /// Replace a workspace of the same name (else keep both).
    pub replace: bool,
}

impl WsImport {
    /// Every workspace of `file` ticked; one of a taken name is kept
    /// beside the one there.
    pub fn new(path: String, file: crate::ui::cui::CuiFile) -> Self {
        let ticked = vec![true; file.workspaces.len()];
        Self {
            path,
            file,
            ticked,
            replace: false,
        }
    }

    /// The names of the ticked workspaces.
    pub fn picked(&self) -> Vec<String> {
        self.file
            .workspaces
            .iter()
            .zip(&self.ticked)
            .filter(|(_, on)| **on)
            .map(|(w, _)| w.name.clone())
            .collect()
    }
}

/// A field of the "Add tool" dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolField {
    Title,
    Help,
    Command,
    /// The small and large picture at once.
    Image,
    SmallImage,
    LargeImage,
}

/// The working copy the window edits: the customization, and the toolbar
/// layouts and button sizes per workspace (an edit can change them too: a
/// renamed toolbar, a workspace showing or sizing its toolbars).
#[derive(Clone, Debug, Default)]
pub struct Draft {
    pub cui: crate::ui::cui::merge::Cui,
    pub layouts: std::collections::BTreeMap<String, crate::ui::toolbars::ToolbarLayout>,
    pub sizes: std::collections::BTreeMap<String, u8>,
}

/// The window's own state.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub node: Node,
    /// "Manage your customizations…": what is unchecked and picked there.
    pub manage: Manage,
    /// What is added next goes before the picked row (see
    /// `Msg::InsertBefore`).
    pub insert_before: bool,
    /// The window's working copy. Its edits show in the window only; Apply
    /// and OK put them in effect; closed without, they are dropped. Taken out while an
    /// edit runs on it (see `drafting`).
    pub draft: Option<Draft>,
    /// An edit is running on the working copy, swapped in for the
    /// customization in effect: nothing is shown or written meanwhile.
    pub drafting: bool,
    /// The right-click menu: its row, and where (inside the window).
    pub tree_menu: Option<TreeTarget>,
    pub menu_at: Option<iced::Point>,
    /// The window's size, for keeping the menu inside it.
    pub area: iced::Size,
    /// The open dialog.
    pub dialog: Option<Dialog>,
    /// How far the dialog was moved from the middle by its head, and while
    /// it is moved, where the pointer last was (none before it moves).
    pub dialog_at: iced::Vector,
    pub dialog_grab: Option<Option<iced::Point>>,
    /// Toolboxes folded open in the available tools.
    pub open_toolboxes: BTreeSet<String>,
    /// The command picked in the Command List; its properties show until
    /// a row of the tree is picked.
    pub command_pick: Option<String>,
    /// The command of the row picked in the tree, lit in the Available
    /// tools while nothing there is picked.
    pub command_shown: Option<String>,
    /// The file or toolbox picked in the Available tools; its properties
    /// show until another row is picked.
    pub tools_pick: Option<TreeTarget>,
    /// The picked toolbox's name as typed, before Enter.
    pub toolbox_draft: Option<String>,
    /// Where the Command List is scrolled to and how high its visible part
    /// is: only the rows there are built.
    pub list_view: (f32, f32),
    /// Said once, at the top of the window: the tools of a file read that
    /// got a command of their own.
    pub note: Option<String>,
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
    /// The search in a dialog's list of tools (Add tool), apart from the
    /// window's.
    pub dialog_search: String,
    /// What is being dragged: an available tool, or a tree row.
    pub drag: Option<Drag>,
    /// Where the pointer first moved in the drag, and where it is now
    /// (inside the window): a dragged tool's preview follows it.
    pub drag_at: Option<(iced::Point, iced::Point)>,
    /// The picked menu entry (Menus).
    pub menu: Option<crate::ui::cui::edit::MenuPath>,
    /// Menus and submenus folded open, by their alias.
    pub open_menus: BTreeSet<String>,
    /// The picked QAT item.
    pub qat_item: Option<usize>,
    /// The picked row on the Workspaces page.
    pub ws_pick: Option<TreeTarget>,
    /// Workspaces and their lists folded open (see `workspaces::fold_key`).
    pub open_ws: BTreeSet<String>,
    /// A Workspaces property as typed, before Enter.
    pub ws_draft: Option<(workspaces::WsField, String)>,
    /// Where the next On Switch tool goes: workspace, place (the end when
    /// `None`).
    pub ws_tool_at: Option<(String, Option<usize>)>,
    /// The title a new menu or submenu gets, as typed.
    pub menu_draft: String,
    /// The picked row on the Ribbon tab.
    pub ribbon_pick: Option<TreeTarget>,
    /// Ribbon tabs and panels folded open (see `ribbon::panel_key`).
    pub open_ribbon: BTreeSet<String>,
    /// What Copy put aside on the Ribbon tab.
    pub ribbon_clip: Option<ribbon::RibbonClip>,
    /// A Ribbon tab property as typed, before Enter.
    pub ribbon_draft: Option<(ribbon::Field, String)>,
    /// What the tool dialog opened from the Ribbon tab adds the tool as.
    pub ribbon_add: Option<ribbon::AddKind>,
    /// The Keyboard Shortcuts rows were taken from the keys in use; they
    /// are kept as they were left until the window closes.
    pub keys_loaded: bool,
    /// The picked row of the Keyboard Shortcuts.
    pub keys_selected: Option<usize>,
    /// The Command Aliases rows were taken from the aliases in use.
    pub aliases_loaded: bool,
    /// The tree's groups (the main file and each partial file) and the
    /// Ribbon's Tabs and Panels folded shut (see `tree::fold_key`).
    pub folded: BTreeSet<String>,
}

/// What happens in the window.
#[derive(Clone, Debug)]
pub enum Msg {
    Node(Node),
    Tab(Tab),
    /// Fold a group of the tree, or the Ribbon's Tabs or Panels, open or
    /// shut (see `tree::fold_key`).
    FoldTree(String),
    /// Open the page of a toolbar, menu or ribbon tab with it picked (a
    /// double-click on it in a workspace).
    Reveal(TreeTarget),
    /// A right-click on a tree row: it is picked and its menu opens.
    TreeMenu(TreeTarget),
    /// Where the last right-click was, and the window's size.
    RightAt(iced::Point, iced::Size),
    MenuClose,
    /// Open a dialog, or close the one open.
    Dialog(Option<Dialog>),
    DialogTitle(String),
    DialogCreate(bool),
    /// An available tool picked in the "Add tool" dialog, and its toolbox.
    DialogPick(ToolDraft, String),
    /// A press on the dialog's head, the pointer moving and let go: the
    /// dialog moves with it.
    DialogGrab,
    DialogMove(iced::Point),
    DialogDrop,
    DialogField(ToolField, String),
    DialogOk,
    /// File ▸ Create new partial customization file…
    NewPartial,
    /// Manage: keep a change (`true`) or put it back on OK.
    ManageCheck(crate::ui::cui::changes::Part, bool),
    /// Manage: show a change's properties.
    ManagePick(crate::ui::cui::changes::Part),
    /// Manage: list changes of only where a toolbar starts out too.
    ManagePositional(bool),
    /// Manage: fold a heading or an element open or shut.
    ManageFold(String),
    /// Manage: Retain customizations (`true`, all checked) or Revert to
    /// defaults (all unchecked).
    ManageAll(bool),
    /// Manage: OK, every unchecked change is put back.
    ManageOk,
    /// Unload a partial file (Manage).
    UnloadPartial(String),
    /// The "…" by the main file: show it in its folder.
    ShowFile,
    FoldToolbox(String),
    /// An available tool was pressed: it may be dragged into the tree.
    DragTool(ToolDraft),
    /// An available control was pressed: it may be dragged into the tree.
    DragControl(crate::ui::cui::ControlKind),
    /// An available tool was double-clicked: it goes after the picked row.
    AddTool(ToolDraft),
    /// OK: apply the changes and close; Apply: apply them and stay.
    Ok,
    Apply,
    /// Cancel, and the window's ✕ or Esc: close it, asking first when
    /// there are edits not applied.
    Cancel,
    Close,
    /// The answer to "Apply the changes?": apply them and close (`Some(true)`),
    /// drop them and close (`Some(false)`), or go back to the window (`None`).
    CloseAnswer(Option<bool>),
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
    // A command's properties (its name, macro, help and pictures: the
    // messages below) and a place's own.
    /// A menu item's own label.
    Label(String),
    /// Pick a command of the Command List (none: the tree's pick again).
    PickCommand(Option<String>),
    /// Pick a file or toolbox of the Available tools.
    PickTools(TreeTarget),
    /// Rename the toolbox (resolved name) to the name typed.
    RenameToolbox(String, String),
    /// The picked toolbox's name as typed.
    ToolboxDraft(String),
    /// The Command List scrolled: its offset and visible height.
    ListScroll(f32, f32),
    /// Put the shipped command back.
    RevertCommand(String),
    /// Ask for a new toolbox's name, for the main file (`None`) or the
    /// partial file of that group.
    AppendToolbox(Option<String>),
    /// Ask for a new tool for the toolbox (resolved name), at that place
    /// (the end when `None`).
    NewToolIn(String, Option<usize>),
    /// Delete the toolbox: asks when it is empty, else says why not.
    DeleteToolbox(String),
    /// Delete the tool (command id): asks when nothing uses it, else says
    /// why not.
    DeleteTool(String),
    /// The answer to a delete question: yes or no.
    DeleteAnswer(bool),
    /// A right-click menu of the user's for objects of a kind (its key).
    /// An edit of "Append context menu…" / "Edit menu aliases".
    Ctx(context_menu::CtxEdit),
    /// An edit of "Tool Image".
    Pic(picture::PicEdit),
    /// "…" by Add tool's Image: Tool Image for the new tool's picture.
    ToolImage,
    // Tool, flyout and control properties.
    ToolTitle(String),
    Help(String),
    Command(String),
    /// A command's small and large picture at once.
    Image(String),
    SmallImage(String),
    LargeImage(String),
    /// Pick row `n` of the Keyboard Shortcuts.
    SelectKey(usize),
    /// Browse… for command `id`'s small or large (`true`) picture.
    BrowsePicture(String, bool),
    /// The picture file picked for command `id` (its bytes), or why it
    /// could not be read; `None` when none was picked.
    PicturePicked(String, bool, Option<Result<Vec<u8>, String>>),
    FlyoutTarget(String),
    OwnIcon(bool),
    Control(ControlKind),
    /// The picked toolbar control's width, as typed.
    ControlWidth(String),
    /// Open one of the lists, or close the one open.
    List(Option<&'static str>),
    /// File ▸ Load partial customization file…
    LoadPartial,
    /// File ▸ Save main customization file as… (export).
    SaveMainAs,
    /// File ▸ Load main customization file…: another file in place of the
    /// one that comes with OCS.
    LoadMain,
    /// File ▸ Use the main file that comes with OCS again.
    RestoreMain,
    /// File ▸ Import workspace(s)… from another customization file.
    ImportWorkspaces,
    /// An edit on the Ribbon tab.
    Ribbon(ribbon::RibbonEdit),
    /// The command search, as typed.
    Search(String),
    /// A dialog's tool search, as typed.
    DialogSearch(String),
    /// F3 (forward) or Shift+F3: the next or previous match.
    FindNext(bool),
    /// Add what the message adds before the picked row, not after it.
    InsertBefore(Box<Msg>),
    /// A command goes after the picked row.
    AddCommand(String),
    /// Let go over a tree row: a dragged tool goes there (after an item, at
    /// the end of a toolbar or into a submenu), a dragged row takes its
    /// place.
    DropOn(TreeTarget),
    /// Let go anywhere else.
    DragEnd,
    /// The pointer moved while something is dragged.
    DragMove(iced::Point),
    // Menus.
    SelectMenu(crate::ui::cui::edit::MenuPath),
    FoldMenu(String),
    MenuDraft(String),
    AppendMenu,
    AppendSubmenu,
    AppendMenuSeparator,
    MenuTitle(String),
    // Quick Access Toolbar.
    SelectQat(usize),
    // Right-click menu.
    /// An edit on the Workspaces page.
    Ws(workspaces::WsEdit),
}

fn msg(m: Msg) -> Message {
    Message::Cui(crate::ui::cui::Msg::Editor(m))
}

/// The window's width.
pub const WIDTH: f32 = 1000.0;
/// How far the pointer moves before a dragged tool's preview shows, and
/// how far from the pointer it is drawn.
const DRAG_SLOP: f32 = 4.0;
const PREVIEW_OFFSET: f32 = 12.0;
/// The trees' and the properties' heights before the window is resized.
const TREES_H: f32 = 300.0;
const PROPS_H: f32 = 190.0;
/// The search box.
const SEARCH_W: f32 = 200.0;
const FILE_MENU_W: f32 = 260.0;

impl Ctx<'_> {
    /// How much shallower the page's rows sit: a page of one kind of
    /// element shows no row for that kind, its elements right under the
    /// group.
    pub fn indent(&self, depth: u16) -> u16 {
        let single = self.state.node.tab().nodes().len() == 1;
        depth.saturating_sub(u16::from(single))
    }
}

/// What the window reads.
pub struct Ctx<'a> {
    pub state: &'a State,
    /// The customization in effect.
    pub cui: &'a CuiFile,
    /// The shipped file, to tell shipped toolbars from the user's.
    pub main: &'a CuiFile,
    /// The user's file: what was changed.
    pub user: &'a CuiFile,
    /// The files the available tools come from (see `tools::sources`).
    pub toolboxes: Vec<&'a CuiFile>,
    /// The loaded partial files' groups.
    pub partials: Vec<String>,
    /// Where the user's file is kept.
    pub main_file: String,
    /// The user's changes, while "Manage your customizations…" is open.
    pub changes: Vec<crate::ui::cui::changes::Change>,
    /// The workspace in use.
    pub current_workspace: String,
    /// The main file is one the user loaded, not the one that comes with
    /// OCS: File offers the shipped one back.
    pub main_replaced: bool,
    /// The working copy differs from what is in effect: Apply is lit.
    pub changed: bool,
    pub sizing: crate::ui::modal::ModalSizing,
    /// Whether the window is the active one (its footer is lit as its head).
    pub active: bool,
    /// The ribbon, which draws the panel preview and lists the panels that
    /// come with OCS.
    pub ribbon: Option<&'a crate::ui::ribbon::Ribbon>,
    /// What the toolbar preview is drawn with, as the toolbars on screen.
    pub toolbar_look: Option<ToolbarLook<'a>>,
    /// The commands of the shipped and partial files: a command among them
    /// is reverted, not deleted.
    pub base: &'a [crate::ui::cui::command::CommandDef],
    /// The shipped and partial files merged, without the user's: what a
    /// toolbar or menu reverts to.
    pub below_user: &'a CuiFile,
    /// The customization in effect, without the window's edits: a value
    /// that differs from it is shown bold.
    pub applied: &'a CuiFile,
    /// The Keyboard Shortcuts rows, on that tab.
    pub keys: Option<super::shortcuts::KeysView<'a>>,
    /// The Command Aliases rows, on that tab.
    pub aliases: Option<super::alias_editor::AliasView<'a>>,
    /// What a command does, for the Keyboard Shortcuts.
    pub does: Option<Box<dyn Fn(&str) -> String + 'a>>,
    /// The dotted lines of the tree being built: [`Ctx::new_tree`] starts
    /// a tree's own.
    pub guides: std::cell::RefCell<kit::Guides>,
}

impl Ctx<'_> {
    /// Start the lines of a new tree; its rows come from [`Ctx::row`].
    pub fn new_tree(&self) {
        self.guides.replace(kit::Guides::default());
    }

    /// A row of the tree being built, with its dotted lines.
    pub fn row<'r>(&self, label: impl Into<String>) -> kit::TreeRow<'r> {
        kit::tree_row(label).guides(&self.guides.borrow())
    }
}

/// The toolbars' button size, flyout faces and controls, for the toolbar
/// preview.
pub struct ToolbarLook<'a> {
    pub size: crate::ui::cui::ButtonSize,
    /// The tool on each flyout's face, by flyout id.
    pub flyout_last: &'a std::collections::BTreeMap<String, String>,
    /// Draws a toolbar's controls.
    pub controls: Box<crate::ui::toolbars::controls::ControlView<'a>>,
}

pub fn view_window<'a>(ctx: Ctx<'a>) -> Element<'a, Message> {
    use crate::ui::window::cui_look as t;
    let fill = ctx.sizing.height == Length::Fill;
    let state = ctx.state;
    let (trees_h, props_h) = if fill {
        (Length::FillPortion(3), Length::FillPortion(2))
    } else {
        (Length::Fixed(TREES_H), Length::Fixed(PROPS_H))
    };
    let tab = state.node.tab();
    // The pages in a column on the left, the picked one lit.
    let sidebar = t::rail(
        &crate::tr!("ribbon-customize", "customize"),
        None,
        Tab::ALL
            .iter()
            .map(|page| {
                t::nav_item(
                    page.icon(),
                    page.label(),
                    *page == tab,
                    msg(Msg::Tab(*page)),
                )
            })
            .collect(),
    );
    let head = page_head(&ctx, tab);
    let error: Element<'a, Message> = match (&state.error, &state.note) {
        (Some(error), _) => kit::form::hint(error.clone(), true),
        (None, Some(note)) => kit::form::hint(note.clone(), false),
        (None, None) => Space::new().height(0).into(),
    };
    let footer = footer(&ctx);
    let fill_h = if fill { Length::Fill } else { Length::Shrink };
    let content = match page(&ctx, trees_h) {
        // The keys and the aliases: a page of rows in place of the trees.
        Some(page) => column![page, error],
        None => {
            let (trees, below) = lists(&ctx, trees_h, props_h);
            column![trees, below, error]
        }
    }
    .spacing(km::FORM_BUTTON_GAP)
    .height(fill_h);
    let pad = kit::form::body_padding();
    let main = column![
        container(column![head, content].spacing(km::FORM_SECTION_GAP))
            .padding(pad)
            .height(fill_h),
        kit::form::hline(),
        footer,
    ]
    .width(Length::Fill)
    .height(fill_h);
    let body = row![sidebar, main]
        .width(if ctx.sizing.width == Length::Fill {
            Length::Fill
        } else {
            Length::Fixed(WIDTH)
        })
        .height(fill_h);
    // Always the same shape (a drag catcher round the body, then the menu
    // and the dialog layers, empty when closed), so the trees keep their
    // scroll and a double-click its first click while these come and go.
    let mut catcher = iced::widget::mouse_area(body);
    if state.drag.is_some() {
        // Let go anywhere: the drag ends (over a tree row, after the drop).
        catcher = catcher
            .on_move(|at| msg(Msg::DragMove(at)))
            .on_release(msg(Msg::DragEnd))
            .interaction(iced::mouse::Interaction::Grabbing);
    }
    // The rows under a drag show the grabbing hand, not their own pointer.
    // Always wrapped: a new layer round the body would lose the trees'
    // scroll places.
    let catcher = kit::pointer_look(
        catcher,
        state
            .drag
            .is_some()
            .then_some(iced::mouse::Interaction::Grabbing),
    );
    let body = kit::right_press_at(catcher, |at, size| msg(Msg::RightAt(at, size)));
    let none = || -> Element<'a, Message> { Space::new().width(0).height(0).into() };
    // A row with nothing to offer (a palette of a workspace) opens no menu.
    let items = match (&state.tree_menu, state.menu_at) {
        (Some(target), Some(at)) => Some((tree_menu::items(&ctx, target), at)),
        _ => None,
    };
    let menu = match items {
        Some((items, at)) if !items.is_empty() => {
            kit::menu::popup_at(items, at, state.area, msg(Msg::MenuClose))
        }
        _ => none(),
    };
    let preview = drag_preview(state).unwrap_or_else(none);
    // Reset all keys or aliases? over the window.
    let ask = ctx
        .keys
        .as_ref()
        .and_then(super::shortcuts::reset_popup)
        .or_else(|| {
            ctx.aliases
                .as_ref()
                .and_then(super::alias_editor::reset_popup)
        })
        .unwrap_or_else(none);
    iced::widget::stack![body, preview, menu, ask].into()
}

/// The trees side by side (the page's and the Available tools), and below
/// them the picked element's properties beside its preview.
fn lists<'a>(
    ctx: &Ctx<'a>,
    trees_h: Length,
    props_h: Length,
) -> (Element<'a, Message>, Element<'a, Message>) {
    let tree = well(
        scrollable(tree::view(ctx))
            .id(iced::widget::Id::new(tree::TREE_ID))
            .height(Length::Fill),
        trees_h,
    );
    // The Command List's head stays put; its rows scroll, and only those in
    // view are built (see `tools::list`).
    let list = scrollable(tools::list(ctx))
        .id(iced::widget::Id::new(tools::LIST_ID))
        .on_scroll(|viewport| {
            msg(Msg::ListScroll(
                viewport.absolute_offset().y,
                viewport.bounds().height,
            ))
        })
        .height(Length::Fill);
    let available = well(
        column![tools::head(ctx), list].spacing(km::FORM_BUTTON_GAP),
        trees_h,
    );
    let props = well(
        scrollable(container(props::view(ctx)).padding(km::FORM_TILE_PAD)).height(Length::Fill),
        props_h,
    );
    // The picked toolbar or panel as it shows, in a box of its own beside
    // the properties.
    let below: Element<'a, Message> = match preview(ctx) {
        Some(preview) => row![
            props,
            well(
                scrollable(container(preview).padding(km::FORM_TILE_PAD))
                    .direction(scrollable::Direction::Both {
                        vertical: scrollable::Scrollbar::default(),
                        horizontal: scrollable::Scrollbar::default(),
                    })
                    .height(Length::Fill),
                props_h,
            ),
        ]
        .spacing(km::FORM_BUTTON_GAP)
        .height(props_h)
        .into(),
        None => props,
    };
    let trees = row![tree, available]
        .spacing(km::FORM_BUTTON_GAP)
        .height(trees_h)
        .into();
    (trees, below)
}

/// The page's title and what it is for; the search and the File menu on
/// its right, for the pages with a tree.
fn page_head<'a>(ctx: &Ctx<'a>, tab: Tab) -> Element<'a, Message> {
    use crate::ui::window::cui_look as t;
    let state = ctx.state;
    let mut head = row![
        t::page_header(tab.label(), tab.hint()),
        Space::new().width(Length::Fill)
    ]
    .spacing(km::FORM_BUTTON_GAP)
    .align_y(iced::Center);
    if !matches!(tab, Tab::Keyboard | Tab::Aliases) {
        head = head.push(
            kit::search_field(&crate::tr!("cui", "search"), &state.search, |s| {
                msg(Msg::Search(s))
            })
            .on_submit(msg(Msg::FindNext(true)))
            .width(Length::Fixed(SEARCH_W)),
        );
    }
    head.push(file_menu(state, ctx.main_replaced)).into()
}

/// Manage your customizations on the left; OK, Apply and Cancel on the
/// right.
fn footer<'a>(ctx: &Ctx<'a>) -> Element<'a, Message> {
    kit::form::footer_split_active(
        vec![kit::form::button(
            crate::tr!("cui", "manage"),
            msg(Msg::Dialog(Some(Dialog::Manage))),
        )],
        vec![
            kit::form::button(crate::tr!("cui", "ok"), msg(Msg::Ok)),
            kit::form::button_enabled(crate::tr!("cui", "apply"), msg(Msg::Apply), ctx.changed),
            kit::form::button(crate::tr!("cui", "cancel"), msg(Msg::Cancel)),
        ],
        ctx.active,
    )
}

/// The Keyboard Shortcuts or Command Aliases page, on those tabs, as high
/// as the trees and the properties together.
fn page<'a>(ctx: &Ctx<'a>, trees_h: Length) -> Option<Element<'a, Message>> {
    let height = match trees_h {
        Length::Fixed(h) => Length::Fixed(h + PROPS_H + km::FORM_BUTTON_GAP),
        other => other,
    };
    let page: Element<'a, Message> = match ctx.state.node {
        Node::Keyboard => {
            let keys = ctx.keys.as_ref()?;
            let none = |_: &str| String::new();
            let does: &dyn Fn(&str) -> String = ctx.does.as_deref().unwrap_or(&none);
            super::shortcuts::page(keys, does, |n| msg(Msg::SelectKey(n)))
        }
        Node::Aliases => super::alias_editor::page(ctx.aliases.as_ref()?),
        _ => return None,
    };
    Some(container(page).height(height).into())
}

/// The preview of the picked toolbar or ribbon panel, if one is picked.
fn preview<'a>(ctx: &Ctx<'a>) -> Option<Element<'a, Message>> {
    if ctx.state.command_pick.is_some() {
        return None;
    }
    match ctx.state.node {
        Node::Toolbars => {
            let toolbar = ctx.cui.toolbar(ctx.state.toolbar.as_deref()?)?;
            props::toolbar_preview(ctx, toolbar)
        }
        Node::RibbonTabs | Node::RibbonPanels => ribbon::preview(ctx),
        _ => None,
    }
}

/// The open dialog (Add tool, a title, Manage) over the whole main window,
/// not only over this one: it can be moved past this window's edges.
pub fn dialog_view<'a>(ctx: Ctx<'a>) -> Option<Element<'a, Message>> {
    let dialog = ctx.state.dialog.as_ref()?;
    Some(dialog::view(&ctx, dialog))
}

/// A dragged tool, its picture and title, floating by the pointer once
/// it has moved.
fn drag_preview<'a>(state: &State) -> Option<Element<'a, Message>> {
    let (Some(drag), Some((from, at))) = (&state.drag, state.drag_at) else {
        return None;
    };
    if from.distance(at) < DRAG_SLOP {
        return None;
    }
    let (picture, title) = match drag {
        Drag::Tool(tool) => (
            crate::ui::icons::tool(tools::draft_picture(tool), km::ROW_ICON),
            crate::ui::toolbars::button::title(&tool.title),
        ),
        Drag::Control(kind) => (
            iced::widget::Space::new()
                .width(km::ROW_ICON)
                .height(km::ROW_ICON)
                .into(),
            tree::control_name(*kind),
        ),
        Drag::Row(_) => return None,
    };
    let chip = container(
        row![picture, text(title).size(ui_text::UI),]
        .spacing(km::FORM_BUTTON_GAP)
        .align_y(iced::Center),
    )
    .padding([km::line() * 2.0, km::CELL_PAD_X])
    .style(preview_style);
    Some(
        container(chip)
            .padding(iced::Padding {
                top: at.y + PREVIEW_OFFSET,
                left: at.x + PREVIEW_OFFSET,
                ..iced::Padding::ZERO
            })
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    )
}

/// The dragged tool's chip: raised, framed.
fn preview_style(theme: &iced::Theme) -> container::Style {
    use crate::ui::style::chrome;
    container::Style {
        background: Some(iced::Background::Color(chrome::surface_raised(theme))),
        text_color: Some(chrome::text(theme)),
        border: iced::Border {
            color: chrome::border(theme),
            width: km::line(),
            radius: km::FORM_BUTTON_RADIUS.into(),
        },
        shadow: iced::Shadow {
            color: iced::Color::BLACK.scale_alpha(km::FORM_SHADOW_ALPHA),
            offset: iced::Vector::new(0.0, km::FORM_SHADOW_Y),
            blur_radius: km::FORM_SHADOW_BLUR,
        },
        ..Default::default()
    }
}

/// A framed, inset area `height` high.
fn well<'a>(content: impl Into<Element<'a, Message>>, height: Length) -> Element<'a, Message> {
    container(content)
        .width(Length::Fill)
        .height(height)
        .padding(km::line())
        .style(well_style)
        .into()
}

/// The File menu: load a partial file, start a new one, save the main one
/// as a copy.
fn file_menu<'a>(state: &State, main_replaced: bool) -> Element<'a, Message> {
    use crate::ui::dropdown_list::DropdownList;
    const ID: &str = "file";
    let open = state.list == Some(ID);
    let option =
        |label: String, key: &'static str, m: Msg| kit::dropdown_option(label, key, msg(m), false);
    let mut rows = vec![
        option(crate::tr!("cui", "load-main"), "main", Msg::LoadMain),
        option(crate::tr!("cui", "save-main-as"), "save", Msg::SaveMainAs),
    ];
    if main_replaced {
        rows.push(option(
            crate::tr!("cui", "restore-main"),
            "shipped",
            Msg::RestoreMain,
        ));
    }
    rows.extend([
        option(crate::tr!("cui", "load-partial"), "load", Msg::LoadPartial),
        option(crate::tr!("cui", "new-partial"), "new", Msg::NewPartial),
        option(
            crate::tr!("cui", "import-workspaces"),
            "workspaces",
            Msg::ImportWorkspaces,
        ),
        option(crate::tr!("cui", "show-file"), "folder", Msg::ShowFile),
    ]);
    let head = kit::form::button(
        crate::tr!("cui", "file"),
        msg(Msg::List((!open).then_some(ID))),
    );
    kit::dropdown(
        head,
        DropdownList::new(rows).on_escape(msg(Msg::List(None))),
        FILE_MENU_W,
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
            width: km::line(),
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}
