//! Reading and writing a `.cui` file.
//!
//! ```xml
//! <CustomizationGroup name="OCS" version="1">
//!   <Command id="line" name="Line" macro="LINE" help="…" small="draw/line"/>
//!   <Toolbar alias="draw" title="Draw" position="left" display="true">
//!     <Tool id="draw.line" cmd="line"/>
//!     <Flyout id="draw.circle" title="Circle" target="draw-circle"/>
//!     <Separator/>
//!     <Control kind="layer"/>
//!   </Toolbar>
//!   <Menu alias="file" title="&amp;File">
//!     <Item id="file.new" cmd="new" label="&amp;New" shortcut="Ctrl+N"/>
//!     <Menu alias="file-recent" title="Recent">…</Menu>
//!     <Separator/>
//!   </Menu>
//!   <ShortcutMenu alias="CMEDIT" title="Edit">…items, as a menu…</ShortcutMenu>
//!   <Qat>…toolbar items…</Qat>
//!   <ContextMenu><Hide key="ERASE"/><Add title="Hatch" command="HATCH"/></ContextMenu>
//!   <RibbonPanel alias="mine" title="Mine">…see `ribbon.rs`…</RibbonPanel>
//!   <RibbonTab alias="MyTools" title="My Tools"><Panel alias="mine"/></RibbonTab>
//!   <Workspace name="classic" menubar="true" ribbon="false">
//!     <Toolbar alias="draw" position="left" row="0" offset="0"/>
//!     <RibbonTab alias="MyTools"/>
//!   </Workspace>
//! </CustomizationGroup>
//! ```
//!
//! Elements this version does not know are kept as their source text.

use std::fmt;
use std::fmt::Write as _;

use super::command::CommandDef;
use super::ribbon::{
    ButtonStyle, PanelItem, PanelRow, RibbonPanelDef, RibbonTabDef, SplitBehavior, SplitDef,
};
use super::{
    qat_position_from_key, qat_position_key, ButtonSize, ControlKind, CuiFile, Flyout, Image, Menu,
    MenuItem, QatDef, Tool, Toolbar, ToolbarItem, ToolbarPos, Workspace, WorkspaceToolbar,
};
use crate::ui::popup::context_menu::MenuCustomization;

/// The format version this code writes.
pub const VERSION: u32 = 1;

/// How deeply a customization file may nest; real files nest five levels
/// (group, menu, submenus, item).
const MAX_XML_DEPTH: usize = 64;

/// A file that could not be read, with the line where it went wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CuiError {
    /// 1-based; 0 when the error is not tied to a line.
    pub line: u32,
    pub message: String,
}

impl fmt::Display for CuiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "line {}: {}", self.line, self.message)
        } else {
            f.write_str(&self.message)
        }
    }
}

impl std::error::Error for CuiError {}

type Node<'a, 'input> = roxmltree::Node<'a, 'input>;

/// Read a customization file's text.
pub fn read(text: &str) -> Result<CuiFile, CuiError> {
    let text = text.trim_start_matches('\u{feff}');
    if !crate::xml_depth::within(text, MAX_XML_DEPTH) {
        return Err(CuiError {
            line: 0,
            message: format!("the file nests deeper than {MAX_XML_DEPTH} levels"),
        });
    }
    let doc = roxmltree::Document::parse(text).map_err(|e| CuiError {
        line: e.pos().row,
        message: e.to_string(),
    })?;
    let reader = Reader { doc: &doc, text };
    reader.group(doc.root_element())
}

struct Reader<'a, 'input> {
    doc: &'a roxmltree::Document<'input>,
    text: &'input str,
}

impl<'a, 'input> Reader<'a, 'input> {
    fn error(&self, node: Node<'a, 'input>, message: impl Into<String>) -> CuiError {
        CuiError {
            line: self.doc.text_pos_at(node.range().start).row,
            message: message.into(),
        }
    }

    fn raw(&self, node: Node<'a, 'input>) -> String {
        self.text[node.range()].to_string()
    }

    fn required(&self, node: Node<'a, 'input>, name: &str) -> Result<String, CuiError> {
        match node.attribute(name) {
            Some(value) if !value.trim().is_empty() => Ok(value.to_string()),
            _ => Err(self.error(
                node,
                format!("<{}> needs a \"{name}\" attribute", node.tag_name().name()),
            )),
        }
    }

    fn bool_attr(
        &self,
        node: Node<'a, 'input>,
        name: &str,
        default: bool,
    ) -> Result<bool, CuiError> {
        match node.attribute(name).map(str::trim) {
            None => Ok(default),
            Some("true" | "1" | "yes") => Ok(true),
            Some("false" | "0" | "no") => Ok(false),
            Some(other) => {
                Err(self.error(node, format!("\"{name}\" is not true or false: {other}")))
            }
        }
    }

    fn num_attr<T: std::str::FromStr>(
        &self,
        node: Node<'a, 'input>,
        name: &str,
        default: T,
    ) -> Result<T, CuiError> {
        match node.attribute(name) {
            None => Ok(default),
            Some(text) => text
                .trim()
                .parse()
                .map_err(|_| self.error(node, format!("\"{name}\" is not a number: {text}"))),
        }
    }

    fn pos_attr(&self, node: Node<'a, 'input>) -> Result<ToolbarPos, CuiError> {
        match node.attribute("position") {
            None => Ok(ToolbarPos::Floating),
            Some(text) => ToolbarPos::from_key(text)
                .ok_or_else(|| self.error(node, format!("unknown position: {text}"))),
        }
    }

    fn group(&self, root: Node<'a, 'input>) -> Result<CuiFile, CuiError> {
        if !root.has_tag_name("CustomizationGroup") {
            return Err(self.error(root, "not a customization file"));
        }
        let mut file = CuiFile {
            group: root.attribute("name").unwrap_or_default().to_string(),
            ..CuiFile::default()
        };
        for node in root.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "Command" => file.commands.push(self.command(node)?),
                "Toolbar" => file.toolbars.push(self.toolbar(node)?),
                "Menu" => file.menus.push(self.menu(node)?),
                "ShortcutMenu" => file.shortcut_menus.push(self.menu(node)?),
                "Qat" => {
                    file.qat = Some(QatDef {
                        items: self.toolbar_items(node, &mut Vec::new())?,
                    })
                }
                "ContextMenu" => file.context_menu = Some(self.context_menu(node)?),
                "Workspace" => file.workspaces.push(self.workspace(node)?),
                "RibbonPanel" => file.ribbon_panels.push(self.ribbon_panel(node)?),
                "RibbonTab" => file.ribbon_tabs.push(self.ribbon_tab(node)?),
                _ => file.extra.push(self.raw(node)),
            }
        }
        Ok(file)
    }

    fn toolbar(&self, node: Node<'a, 'input>) -> Result<Toolbar, CuiError> {
        let mut toolbar = Toolbar {
            alias: self.required(node, "alias")?,
            title: node.attribute("title").unwrap_or_default().to_string(),
            pos: self.pos_attr(node)?,
            display: self.bool_attr(node, "display", false)?,
            rows: self.num_attr(node, "rows", 1u8)?.max(1),
            x: self.num_attr(node, "x", 0.0f32)?,
            y: self.num_attr(node, "y", 0.0f32)?,
            ..Toolbar::default()
        };
        toolbar.items = self.toolbar_items(node, &mut toolbar.extra)?;
        Ok(toolbar)
    }

    fn toolbar_items(
        &self,
        parent: Node<'a, 'input>,
        extra: &mut Vec<String>,
    ) -> Result<Vec<ToolbarItem>, CuiError> {
        let mut items = Vec::new();
        for node in parent.children().filter(Node::is_element) {
            match node.tag_name().name() {
                "Tool" => items.push(ToolbarItem::Tool(self.tool(node)?)),
                "Flyout" => items.push(ToolbarItem::Flyout(Flyout {
                    id: node.attribute("id").unwrap_or_default().to_string(),
                    title: node.attribute("title").unwrap_or_default().to_string(),
                    target: self.required(node, "target")?,
                    own_icon: node.attribute("ownIcon").and_then(Image::from_attr),
                })),
                "Separator" => items.push(ToolbarItem::Separator),
                "Control" => {
                    let kind = self.required(node, "kind")?;
                    let kind = ControlKind::from_key(&kind)
                        .ok_or_else(|| self.error(node, format!("unknown control: {kind}")))?;
                    items.push(ToolbarItem::Control(kind));
                }
                _ => extra.push(self.raw(node)),
            }
        }
        Ok(items)
    }

    fn command(&self, node: Node<'a, 'input>) -> Result<CommandDef, CuiError> {
        Ok(CommandDef {
            id: self.required(node, "id")?,
            name: node.attribute("name").unwrap_or_default().to_string(),
            macro_: node.attribute("macro").unwrap_or_default().to_string(),
            help: node.attribute("help").unwrap_or_default().to_string(),
            small: node.attribute("small").and_then(Image::from_attr),
            large: node.attribute("large").and_then(Image::from_attr),
        })
    }

    /// A place: a reference to a command (`cmd`), or a tool written out
    /// whole (`command`, as older files have it).
    fn tool(&self, node: Node<'a, 'input>) -> Result<Tool, CuiError> {
        let cmd = node.attribute("cmd").unwrap_or_default().trim().to_string();
        let label = node.attribute("label").unwrap_or_default().to_string();
        if !cmd.is_empty() {
            return Ok(Tool {
                id: node.attribute("id").unwrap_or_default().to_string(),
                title: label.clone(),
                cmd,
                label,
                shortcut: node.attribute("shortcut").unwrap_or_default().to_string(),
                ..Tool::default()
            });
        }
        Ok(Tool {
            id: node.attribute("id").unwrap_or_default().to_string(),
            title: node.attribute("title").unwrap_or_default().to_string(),
            help: node.attribute("help").unwrap_or_default().to_string(),
            command: self.required(node, "command")?,
            shortcut: node.attribute("shortcut").unwrap_or_default().to_string(),
            small: node.attribute("small").and_then(Image::from_attr),
            large: node.attribute("large").and_then(Image::from_attr),
            ..Tool::default()
        })
    }

    fn menu(&self, node: Node<'a, 'input>) -> Result<Menu, CuiError> {
        let mut menu = Menu {
            alias: self.required(node, "alias")?,
            title: node.attribute("title").unwrap_or_default().to_string(),
            generated: node.attribute("generated").unwrap_or_default().to_string(),
            ..Menu::default()
        };
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "Item" => menu.items.push(MenuItem::Item(self.tool(child)?)),
                "Menu" => menu.items.push(MenuItem::Sub(self.menu(child)?)),
                "Separator" => menu.items.push(MenuItem::Separator),
                _ => menu.extra.push(self.raw(child)),
            }
        }
        Ok(menu)
    }

    fn context_menu(&self, node: Node<'a, 'input>) -> Result<MenuCustomization, CuiError> {
        let mut edits = MenuCustomization::default();
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "Hide" => edits.hidden.push(self.required(child, "key")?),
                "Add" => edits.custom.push((
                    child.attribute("title").unwrap_or_default().to_string(),
                    self.required(child, "command")?,
                )),
                "Order" => {
                    use crate::ui::popup::context_menu::ContextEntry;
                    let mut order = Vec::new();
                    for entry in child.children().filter(Node::is_element) {
                        order.push(match entry.tag_name().name() {
                            "Row" => ContextEntry::Row(self.required(entry, "key")?),
                            "Item" => ContextEntry::Command(
                                entry.attribute("title").unwrap_or_default().to_string(),
                                self.required(entry, "command")?,
                            ),
                            "Separator" => ContextEntry::Separator,
                            _ => continue,
                        });
                    }
                    edits.order = Some(order);
                }
                // A shortcut-menu edit this version cannot apply is dropped:
                // the shortcut menu itself is built in code.
                _ => {}
            }
        }
        Ok(edits)
    }

    fn workspace(&self, node: Node<'a, 'input>) -> Result<Workspace, CuiError> {
        let mut workspace = Workspace {
            name: self.required(node, "name")?,
            menubar: self.bool_attr(node, "menubar", false)?,
            ribbon: self.bool_attr(node, "ribbon", false)?,
            ..Workspace::default()
        };
        if let Some(text) = node.attribute("qatPosition") {
            workspace.qat_position = qat_position_from_key(text)
                .ok_or_else(|| self.error(node, format!("unknown QAT position: {text}")))?;
        }
        if let Some(text) = node.attribute("buttonSize") {
            workspace.button_size = ButtonSize::from_key(text)
                .ok_or_else(|| self.error(node, format!("unknown button size: {text}")))?;
        }
        for child in node.children().filter(Node::is_element) {
            if child.has_tag_name("Toolbar") {
                workspace.toolbars.push(WorkspaceToolbar {
                    alias: self.required(child, "alias")?,
                    pos: self.pos_attr(child)?,
                    row: self.num_attr(child, "row", 0u16)?,
                    offset: self.num_attr(child, "offset", 0.0f32)?,
                    x: self.num_attr(child, "x", 0.0f32)?,
                    y: self.num_attr(child, "y", 0.0f32)?,
                });
            } else if child.has_tag_name("RibbonTab") {
                workspace
                    .ribbon_tabs
                    .get_or_insert_with(Vec::new)
                    .push(self.required(child, "alias")?);
            } else if child.has_tag_name("RibbonTabs") {
                // An empty list: the workspace shows none of the user's tabs.
                workspace.ribbon_tabs.get_or_insert_with(Vec::new);
            } else {
                workspace.extra.push(self.raw(child));
            }
        }
        Ok(workspace)
    }

    fn ribbon_panel(&self, node: Node<'a, 'input>) -> Result<RibbonPanelDef, CuiError> {
        let mut panel = RibbonPanelDef {
            alias: self.required(node, "alias")?,
            title: node.attribute("title").unwrap_or_default().to_string(),
            launcher: node
                .attribute("launcher")
                .map(str::trim)
                .filter(|command| !command.is_empty())
                .map(str::to_string),
            keytip: node.attribute("keytip").unwrap_or_default().to_string(),
            ..RibbonPanelDef::default()
        };
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "Row" => panel.rows.push(self.panel_row(child)?),
                "Slideout" => {
                    if panel.slideout_from.is_none() {
                        panel.slideout_from = Some(panel.rows.len());
                    }
                }
                _ => panel.extra.push(self.raw(child)),
            }
        }
        Ok(panel)
    }

    fn panel_row(&self, node: Node<'a, 'input>) -> Result<PanelRow, CuiError> {
        let mut row = PanelRow::default();
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "Button" => {
                    let style = self.style_attr(child)?;
                    let Some(tool) = child.children().find(|c| c.has_tag_name("Tool")) else {
                        return Err(self.error(child, "<Button> needs a <Tool>"));
                    };
                    row.items.push(PanelItem::Button {
                        tool: self.tool(tool)?,
                        style,
                    });
                }
                // `Flyout` is what an earlier version of this branch wrote.
                "SplitButton" | "Flyout" => {
                    let behavior = match child.attribute("behavior") {
                        Some(text) => SplitBehavior::from_key(text).ok_or_else(|| {
                            self.error(child, format!("unknown split behavior: {text}"))
                        })?,
                        None if !self.bool_attr(child, "followLast", true)? => {
                            SplitBehavior::NoFollow
                        }
                        None if self.bool_attr(child, "showLabel", true)? => {
                            SplitBehavior::FollowStaticText
                        }
                        None => SplitBehavior::Follow,
                    };
                    let mut split = SplitDef {
                        id: child.attribute("id").unwrap_or_default().to_string(),
                        title: child.attribute("title").unwrap_or_default().to_string(),
                        style: self.style_attr(child)?,
                        behavior,
                        ..SplitDef::default()
                    };
                    for entry in child.children().filter(Node::is_element) {
                        match entry.tag_name().name() {
                            "Tool" => split.tools.push(self.tool(entry)?),
                            "Separator" => split.breaks.push(split.tools.len()),
                            _ => {}
                        }
                    }
                    row.items.push(PanelItem::Split(split));
                }
                "Separator" => row.items.push(PanelItem::Separator),
                "Control" => {
                    let kind = self.required(child, "kind")?;
                    let kind = ControlKind::from_key(&kind)
                        .ok_or_else(|| self.error(child, format!("unknown control: {kind}")))?;
                    row.items.push(PanelItem::Control(kind));
                }
                "SubPanel" => {
                    let mut rows = Vec::new();
                    for sub in child.children().filter(|c| c.has_tag_name("Row")) {
                        rows.push(self.panel_row(sub)?);
                    }
                    row.items.push(PanelItem::SubPanel(rows));
                }
                // Unknown parts of a row are dropped: a row has no place
                // to keep them.
                _ => {}
            }
        }
        Ok(row)
    }

    fn style_attr(&self, node: Node<'a, 'input>) -> Result<ButtonStyle, CuiError> {
        match node.attribute("style") {
            // Without a style a button is small, without text.
            None => Ok(ButtonStyle::SmallWithoutText),
            Some(text) => ButtonStyle::from_key(text)
                .ok_or_else(|| self.error(node, format!("unknown button style: {text}"))),
        }
    }

    fn ribbon_tab(&self, node: Node<'a, 'input>) -> Result<RibbonTabDef, CuiError> {
        let mut tab = RibbonTabDef {
            alias: self.required(node, "alias")?,
            title: node.attribute("title").unwrap_or_default().to_string(),
            keytip: node.attribute("keytip").unwrap_or_default().to_string(),
            ..RibbonTabDef::default()
        };
        for child in node.children().filter(Node::is_element) {
            if child.has_tag_name("Panel") {
                tab.panels.push(self.required(child, "alias")?);
            } else {
                tab.extra.push(self.raw(child));
            }
        }
        Ok(tab)
    }
}

/// Write a customization file as text.
pub fn write(file: &CuiFile) -> String {
    let mut out = String::new();
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        out,
        "<CustomizationGroup name=\"{}\" version=\"{VERSION}\">",
        escape(&file.group)
    );
    for command in &file.commands {
        write_command(&mut out, command, 1);
    }
    for toolbar in &file.toolbars {
        write_toolbar(&mut out, toolbar, 1);
    }
    for menu in &file.menus {
        write_menu(&mut out, menu, 1);
    }
    for menu in &file.shortcut_menus {
        write_menu_as(&mut out, "ShortcutMenu", menu, 1);
    }
    if let Some(qat) = &file.qat {
        open(&mut out, 1, "Qat", &[], qat.items.is_empty());
        if !qat.items.is_empty() {
            write_items(&mut out, &qat.items, 2);
            close(&mut out, 1, "Qat");
        }
    }
    if let Some(edits) = &file.context_menu {
        let empty = edits.hidden.is_empty() && edits.custom.is_empty() && edits.order.is_none();
        open(&mut out, 1, "ContextMenu", &[], empty);
        if !empty {
            for key in &edits.hidden {
                open(&mut out, 2, "Hide", &[("key", key.clone())], true);
            }
            for (title, command) in &edits.custom {
                let attrs = [("title", title.clone()), ("command", command.clone())];
                open(&mut out, 2, "Add", &attrs, true);
            }
            if let Some(order) = &edits.order {
                use crate::ui::popup::context_menu::ContextEntry;
                open(&mut out, 2, "Order", &[], order.is_empty());
                if !order.is_empty() {
                    for entry in order {
                        match entry {
                            ContextEntry::Row(key) => {
                                open(&mut out, 3, "Row", &[("key", key.clone())], true)
                            }
                            ContextEntry::Command(title, command) => {
                                let attrs =
                                    [("title", title.clone()), ("command", command.clone())];
                                open(&mut out, 3, "Item", &attrs, true);
                            }
                            ContextEntry::Separator => open(&mut out, 3, "Separator", &[], true),
                        }
                    }
                    close(&mut out, 2, "Order");
                }
            }
            close(&mut out, 1, "ContextMenu");
        }
    }
    for panel in &file.ribbon_panels {
        write_ribbon_panel(&mut out, panel, 1);
    }
    for tab in &file.ribbon_tabs {
        write_ribbon_tab(&mut out, tab, 1);
    }
    for workspace in &file.workspaces {
        write_workspace(&mut out, workspace, 1);
    }
    write_extra(&mut out, &file.extra, 1);
    out.push_str("</CustomizationGroup>\n");
    out
}

fn write_toolbar(out: &mut String, toolbar: &Toolbar, depth: usize) {
    let mut attrs = vec![
        ("alias", toolbar.alias.clone()),
        ("title", toolbar.title.clone()),
        ("position", toolbar.pos.key().to_string()),
        ("display", toolbar.display.to_string()),
    ];
    if toolbar.rows != 1 {
        attrs.push(("rows", toolbar.rows.to_string()));
    }
    if toolbar.x != 0.0 || toolbar.y != 0.0 {
        attrs.push(("x", toolbar.x.to_string()));
        attrs.push(("y", toolbar.y.to_string()));
    }
    let empty = toolbar.items.is_empty() && toolbar.extra.is_empty();
    open(out, depth, "Toolbar", &attrs, empty);
    if !empty {
        write_items(out, &toolbar.items, depth + 1);
        write_extra(out, &toolbar.extra, depth + 1);
        close(out, depth, "Toolbar");
    }
}

fn write_items(out: &mut String, items: &[ToolbarItem], depth: usize) {
    for item in items {
        match item {
            ToolbarItem::Tool(tool) => write_tool(out, "Tool", tool, depth),
            ToolbarItem::Flyout(flyout) => {
                let mut attrs = vec![
                    ("id", flyout.id.clone()),
                    ("title", flyout.title.clone()),
                    ("target", flyout.target.clone()),
                ];
                if let Some(image) = &flyout.own_icon {
                    attrs.push(("ownIcon", image.to_attr()));
                }
                open(out, depth, "Flyout", &attrs, true);
            }
            ToolbarItem::Separator => open(out, depth, "Separator", &[], true),
            ToolbarItem::Control(kind) => open(
                out,
                depth,
                "Control",
                &[("kind", kind.key().to_string())],
                true,
            ),
        }
    }
}

fn write_command(out: &mut String, command: &CommandDef, depth: usize) {
    let mut attrs = vec![
        ("id", command.id.clone()),
        ("name", command.name.clone()),
        ("macro", command.macro_.clone()),
    ];
    if !command.help.is_empty() {
        attrs.push(("help", command.help.clone()));
    }
    if let Some(image) = &command.small {
        attrs.push(("small", image.to_attr()));
    }
    if let Some(image) = &command.large {
        attrs.push(("large", image.to_attr()));
    }
    open(out, depth, "Command", &attrs, true);
}

fn write_tool(out: &mut String, tag: &str, tool: &Tool, depth: usize) {
    if !tool.cmd.is_empty() {
        let mut attrs = vec![("id", tool.id.clone()), ("cmd", tool.cmd.clone())];
        if !tool.label.is_empty() {
            attrs.push(("label", tool.label.clone()));
        }
        if !tool.shortcut.is_empty() {
            attrs.push(("shortcut", tool.shortcut.clone()));
        }
        open(out, depth, tag, &attrs, true);
        return;
    }
    let mut attrs = vec![
        ("id", tool.id.clone()),
        ("title", tool.title.clone()),
        ("command", tool.command.clone()),
    ];
    if !tool.help.is_empty() {
        attrs.push(("help", tool.help.clone()));
    }
    if !tool.shortcut.is_empty() {
        attrs.push(("shortcut", tool.shortcut.clone()));
    }
    if let Some(image) = &tool.small {
        attrs.push(("small", image.to_attr()));
    }
    if let Some(image) = &tool.large {
        attrs.push(("large", image.to_attr()));
    }
    open(out, depth, tag, &attrs, true);
}

fn write_menu(out: &mut String, menu: &Menu, depth: usize) {
    write_menu_as(out, "Menu", menu, depth);
}

/// `menu` as element `tag` (`Menu`, or `ShortcutMenu` for a right-click
/// menu); its submenus are `Menu`s.
fn write_menu_as(out: &mut String, tag: &str, menu: &Menu, depth: usize) {
    let mut attrs = vec![("alias", menu.alias.clone()), ("title", menu.title.clone())];
    if !menu.generated.is_empty() {
        attrs.push(("generated", menu.generated.clone()));
    }
    let empty = menu.items.is_empty() && menu.extra.is_empty();
    open(out, depth, tag, &attrs, empty);
    if empty {
        return;
    }
    for item in &menu.items {
        match item {
            MenuItem::Item(tool) => write_tool(out, "Item", tool, depth + 1),
            MenuItem::Sub(sub) => write_menu(out, sub, depth + 1),
            MenuItem::Separator => open(out, depth + 1, "Separator", &[], true),
        }
    }
    write_extra(out, &menu.extra, depth + 1);
    close(out, depth, tag);
}

fn write_workspace(out: &mut String, workspace: &Workspace, depth: usize) {
    let attrs = [
        ("name", workspace.name.clone()),
        ("menubar", workspace.menubar.to_string()),
        ("ribbon", workspace.ribbon.to_string()),
        (
            "qatPosition",
            qat_position_key(workspace.qat_position).to_string(),
        ),
        ("buttonSize", workspace.button_size.key().to_string()),
    ];
    let empty = workspace.toolbars.is_empty()
        && workspace.extra.is_empty()
        && workspace.ribbon_tabs.is_none();
    open(out, depth, "Workspace", &attrs, empty);
    if empty {
        return;
    }
    for toolbar in &workspace.toolbars {
        let mut attrs = vec![
            ("alias", toolbar.alias.clone()),
            ("position", toolbar.pos.key().to_string()),
        ];
        if toolbar.pos == ToolbarPos::Floating {
            attrs.push(("x", toolbar.x.to_string()));
            attrs.push(("y", toolbar.y.to_string()));
        } else {
            attrs.push(("row", toolbar.row.to_string()));
            attrs.push(("offset", toolbar.offset.to_string()));
        }
        open(out, depth + 1, "Toolbar", &attrs, true);
    }
    match &workspace.ribbon_tabs {
        Some(tabs) if tabs.is_empty() => open(out, depth + 1, "RibbonTabs", &[], true),
        Some(tabs) => {
            for alias in tabs {
                open(
                    out,
                    depth + 1,
                    "RibbonTab",
                    &[("alias", alias.clone())],
                    true,
                );
            }
        }
        None => {}
    }
    write_extra(out, &workspace.extra, depth + 1);
    close(out, depth, "Workspace");
}

fn write_ribbon_panel(out: &mut String, panel: &RibbonPanelDef, depth: usize) {
    let mut attrs = vec![
        ("alias", panel.alias.clone()),
        ("title", panel.title.clone()),
    ];
    if let Some(command) = &panel.launcher {
        attrs.push(("launcher", command.clone()));
    }
    if !panel.keytip.is_empty() {
        attrs.push(("keytip", panel.keytip.clone()));
    }
    let empty = panel.rows.is_empty() && panel.slideout_from.is_none() && panel.extra.is_empty();
    open(out, depth, "RibbonPanel", &attrs, empty);
    if empty {
        return;
    }
    for (index, row) in panel.rows.iter().enumerate() {
        if panel.slideout_from == Some(index) {
            open(out, depth + 1, "Slideout", &[], true);
        }
        write_panel_row(out, row, depth + 1);
    }
    if panel
        .slideout_from
        .is_some_and(|from| from >= panel.rows.len())
    {
        open(out, depth + 1, "Slideout", &[], true);
    }
    write_extra(out, &panel.extra, depth + 1);
    close(out, depth, "RibbonPanel");
}

fn write_panel_row(out: &mut String, row: &PanelRow, depth: usize) {
    open(out, depth, "Row", &[], row.items.is_empty());
    if row.items.is_empty() {
        return;
    }
    for item in &row.items {
        match item {
            PanelItem::Button { tool, style } => {
                open(
                    out,
                    depth + 1,
                    "Button",
                    &[("style", style.key().to_string())],
                    false,
                );
                write_tool(out, "Tool", tool, depth + 2);
                close(out, depth + 1, "Button");
            }
            PanelItem::Split(split) => {
                let attrs = [
                    ("id", split.id.clone()),
                    ("title", split.title.clone()),
                    ("style", split.style.key().to_string()),
                    ("behavior", split.behavior.key().to_string()),
                ];
                open(
                    out,
                    depth + 1,
                    "SplitButton",
                    &attrs,
                    split.tools.is_empty(),
                );
                if !split.tools.is_empty() {
                    for (index, tool) in split.tools.iter().enumerate() {
                        if split.breaks.contains(&index) {
                            open(out, depth + 2, "Separator", &[], true);
                        }
                        write_tool(out, "Tool", tool, depth + 2);
                    }
                    close(out, depth + 1, "SplitButton");
                }
            }
            PanelItem::Separator => open(out, depth + 1, "Separator", &[], true),
            PanelItem::Control(kind) => open(
                out,
                depth + 1,
                "Control",
                &[("kind", kind.key().to_string())],
                true,
            ),
            PanelItem::SubPanel(rows) => {
                open(out, depth + 1, "SubPanel", &[], rows.is_empty());
                if !rows.is_empty() {
                    for sub in rows {
                        write_panel_row(out, sub, depth + 2);
                    }
                    close(out, depth + 1, "SubPanel");
                }
            }
        }
    }
    close(out, depth, "Row");
}

fn write_ribbon_tab(out: &mut String, tab: &RibbonTabDef, depth: usize) {
    let mut attrs = vec![("alias", tab.alias.clone()), ("title", tab.title.clone())];
    if !tab.keytip.is_empty() {
        attrs.push(("keytip", tab.keytip.clone()));
    }
    let empty = tab.panels.is_empty() && tab.extra.is_empty();
    open(out, depth, "RibbonTab", &attrs, empty);
    if empty {
        return;
    }
    for alias in &tab.panels {
        open(out, depth + 1, "Panel", &[("alias", alias.clone())], true);
    }
    write_extra(out, &tab.extra, depth + 1);
    close(out, depth, "RibbonTab");
}

fn write_extra(out: &mut String, extra: &[String], depth: usize) {
    for raw in extra {
        indent(out, depth);
        out.push_str(raw);
        out.push('\n');
    }
}

fn indent(out: &mut String, depth: usize) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}

fn open(out: &mut String, depth: usize, tag: &str, attrs: &[(&str, String)], empty: bool) {
    indent(out, depth);
    out.push('<');
    out.push_str(tag);
    for (name, value) in attrs {
        let _ = write!(out, " {name}=\"{}\"", escape(value));
    }
    out.push_str(if empty { "/>\n" } else { ">\n" });
}

fn close(out: &mut String, depth: usize, tag: &str) {
    indent(out, depth);
    let _ = writeln!(out, "</{tag}>");
}

/// Attribute text, escaped so it reads back exactly: markup characters and
/// the whitespace an attribute would otherwise lose become references, and
/// characters XML 1.0 cannot hold are dropped.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            c if (c as u32) < 0x20 || c == '\u{FFFE}' || c == '\u{FFFF}' => {}
            c => out.push(c),
        }
    }
    out
}
