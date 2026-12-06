use super::names::{
    cli_command, control_from_name, control_name, macro_line, without_diesel, KeyCombo,
};
use super::{read, write};
use crate::ui::cui::ribbon::PanelItem;
use crate::ui::cui::{ControlKind, MenuItem, ToolbarItem, ToolbarPos};

#[test]
fn control_names_read_back() {
    for kind in ControlKind::ALL {
        assert_eq!(control_from_name(control_name(kind)), Some(kind));
    }
    assert_eq!(control_from_name("layercontrol"), Some(ControlKind::Layer));
    assert_eq!(control_from_name("LayerStateControl"), None);
}

#[test]
fn shortcut_keys_read_back() {
    for text in ["Ctrl+Shift+S", "F1", "Del", "Ctrl++", "Alt+F11"] {
        let combo = KeyCombo::from_text(text).expect(text);
        assert_eq!(combo.text(), text);
    }
    assert!(KeyCombo::from_text("Ctrl+S").unwrap().is_char());
    assert!(!KeyCombo::from_text("F1").unwrap().is_char());
}

#[test]
fn a_macro_runs_as_the_line_it_stands_for() {
    let line = |m: &str| macro_line(m);
    assert_eq!(line("^C^C_polysolid"), Some("POLYSOLID".into()));
    assert_eq!(line("^c^c_polysolid;_E;^S"), Some("POLYSOLID E".into()));
    assert_eq!(line("*^C^C_.LINE"), Some("LINE".into()));
    assert_eq!(line("^C^C_-layer _m walls"), Some("-LAYER M walls".into()));
    assert_eq!(line("'_color"), Some("'COLOR".into()));
    assert_eq!(line("^C^C_MOVE \\"), Some("MOVE".into()));
    // OCS's own lines are left as they are.
    assert_eq!(line("ZOOM E"), Some("ZOOM E".into()));
    assert_eq!(
        line("CUIUNLOAD my_tools"),
        Some("CUIUNLOAD my_tools".into())
    );
    // What cannot run as a line.
    assert_eq!(line("$M=$(if,$(getvar,tilemode),_MSPACE)"), None);
    assert_eq!(line("^C^C"), None);
}

#[test]
fn a_label_shows_without_its_diesel() {
    assert_eq!(
        without_diesel("$(if,$(=,$(and,$(getvar,X),0x2),0),~,)&3D Solids"),
        "&3D Solids"
    );
    assert_eq!(without_diesel("$(if,$(getvar,GRIDMODE),!.,)&Grid"), "&Grid");
    assert_eq!(without_diesel("~&Plot"), "&Plot");
    assert_eq!(without_diesel("Save &As..."), "Save &As...");
    // An expression left open runs to the end.
    assert_eq!(without_diesel("Open $(if,"), "Open ");
}

#[test]
fn a_macro_names_its_command() {
    assert_eq!(cli_command("^C^C_ZOOM _E"), "ZOOM");
    assert_eq!(cli_command("^c^c._-view;_seiso"), "VIEW");
    assert_eq!(cli_command("LINE"), "LINE");
    assert_eq!(cli_command(""), "");
}

/// A partial file as another CAD program writes it, with parts OCS does
/// not use.
const REFERENCE: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<CustSection xml:lang="en-US">
   <FileVersion MajorVersion="0" MinorVersion="6" IncrementalVersion="0" UserVersion="0"/>
   <Header>
      <CommonConfiguration><CommonItems/></CommonConfiguration>
      <WorkspaceRoot>
         <WorkspaceConfigRoot><WorkspaceConfig Display="true"><Name>Mine</Name></WorkspaceConfig></WorkspaceConfigRoot>
         <Workspace UID="wsMine" MenuBar="on" ToolButtonSize="large">
            <Name>Mine</Name>
            <Description>Drawing</Description>
            <WSPopRoot><WSPop Display="1" MenuGroup="ACME" pUID="mnTools"/></WSPopRoot>
            <WSToolbarRoot>
               <WSToolbar Display="1" MenuGroup="ACME" pUID="tbDraw" ToolbarOrient="left" dockrow="0" dockcolumn="0"/>
               <WSToolbar Display="0" MenuGroup="ACME" pUID="tbZoom" ToolbarOrient="top" dockrow="0" dockcolumn="1"/>
            </WSToolbarRoot>
            <WSRibbonRoot><WSRibbonTabSourceReference MenuGroup="ACME" TabId="rtMine"/></WSRibbonRoot>
            <WSESWRoot>
               <WSESW Display="no" ClassName="RIBBON"/>
               <WSESW Display="yes" ClassName="LAYERS" Orientation="left"/>
            </WSESWRoot>
            <WSQuadRoot><WSQuadTab Display="yes" ID="qtMine"/></WSQuadRoot>
         </Workspace>
      </WorkspaceRoot>
   </Header>
   <MenuGroup Name="ACME">
      <MacroGroup Name="Draw">
         <MenuMacro UID="acLine">
            <Macro><Name>Line</Name><Command>^c^c_line</Command><HelpString>Draws lines.</HelpString><Image ID="line_icon"/><CLICommand>LINE</CLICommand></Macro>
         </MenuMacro>
         <MenuMacro UID="acCircle">
            <Macro><Name>Circle</Name><Command>^c^c_circle</Command><Image ID="draw/circle"/></Macro>
         </MenuMacro>
      </MacroGroup>
      <MacroGroup Name="Tools">
         <MenuMacro UID="acLisp">
            <Macro><Name>Lisp</Name><Command>^P(princ)</Command></Macro>
         </MenuMacro>
      </MacroGroup>
      <MenuRoot>
         <AcceleratorRoot>
            <MenuAccelerator><Accelerator><KeyCombo accKeys="Ctrl" AccelChar="L" bUseVirtual="false"/><MenuItem><MacroRef MenuMacroID="acLine"/></MenuItem></Accelerator></MenuAccelerator>
            <MenuAccelerator platform="mac"><Accelerator><KeyCombo accKeys="Alt" AccelChar="L" bUseVirtual="false"/><MenuItem><MacroRef MenuMacroID="acLine"/></MenuItem></Accelerator></MenuAccelerator>
         </AcceleratorRoot>
         <PopMenuRoot>
            <PopMenu UID="mnTools">
               <Alias>POP9</Alias>
               <Name>&amp;Acme</Name>
               <PopMenuItem><NameRef>&amp;Line</NameRef><MenuItem><MacroRef MenuMacroID="acLine"/></MenuItem></PopMenuItem>
               <PopMenuItem IsSeparator="true"/>
               <PopMenuRef pUID="mnMore"><Image ID="more"/></PopMenuRef>
            </PopMenu>
            <PopMenu UID="mnMore">
               <Name>More</Name>
               <PopMenuItem hasDiesel="true"><NameRef>$(if,1,!.)Circle</NameRef><MenuItem><MacroRef MenuMacroID="acCircle"/></MenuItem></PopMenuItem>
            </PopMenu>
            <PopMenu UID="mnUnused"><Alias>POP12</Alias><Name>Unused</Name></PopMenu>
            <PopMenu UID="cmAcmeEdit"><Alias>CMEDIT</Alias><Name>Edit</Name>
               <PopMenuItem><NameRef>Lisp</NameRef><MenuItem><MacroRef MenuMacroID="acLisp"/></MenuItem></PopMenuItem>
            </PopMenu>
         </PopMenuRoot>
         <ToolbarRoot>
            <Toolbar ToolbarOrient="left" ToolbarVisible="show" rows="1" UID="tbDraw" xval="0" yval="0">
               <Alias>TB_Draw</Alias>
               <Name>Acme Draw</Name>
               <ToolbarButton><Name>Line</Name><MenuItem><MacroRef MenuMacroID="acLine"/></MenuItem></ToolbarButton>
               <ToolbarFlyout UseOwnIcon="false" pTargetAlias="TB_Zoom"><FlyoutName>Zoom</FlyoutName><Image ID="zoom"/></ToolbarFlyout>
               <ToolbarButton IsSeparator="true"/>
               <ToolbarControl Control="LayerControl"/>
               <ToolbarControl Control="PerspectiveControl"/>
            </Toolbar>
            <Toolbar ToolbarOrient="top" ToolbarVisible="hide" rows="1" UID="tbZoom" xval="0" yval="0">
               <Alias>TB_Zoom</Alias>
               <Name>Zoom</Name>
               <ToolbarButton><Name>Circle</Name><MenuItem><MacroRef MenuMacroID="acCircle"/></MenuItem></ToolbarButton>
            </Toolbar>
         </ToolbarRoot>
         <DoubleClickRoot><DoubleClickAction UID="dcLine"><Name>Line</Name></DoubleClickAction></DoubleClickRoot>
         <RibbonRoot>
            <RibbonPanelSourceCollection>
               <RibbonPanelSource UID="rpMine" Text="Mine" KeyTip="M">
                  <Name>My Panel</Name>
                  <RibbonRow>
                     <RibbonSplitButton ButtonStyle="LargeWithText" Behavior="SplitFollow">
                        <RibbonCommandButton MenuMacroID="acLine"/>
                        <RibbonSeparator SeparatorStyle="Line"/>
                        <RibbonCommandButton MenuMacroID="acCircle" Text="Round"/>
                     </RibbonSplitButton>
                     <RibbonRowPanel>
                        <RibbonRow><RibbonCommandButton MenuMacroID="acCircle" ButtonStyle="SmallWithText"/></RibbonRow>
                     </RibbonRowPanel>
                     <RibbonToggleButton MenuMacroID="acLisp" Text="Toggle"/>
                     <RibbonControl Id="LayerStateControl" Text="Layer State"/>
                  </RibbonRow>
                  <RibbonPanelBreak/>
                  <RibbonRow><RibbonControl Id="TextStyleControl" Text="Text Style"/></RibbonRow>
               </RibbonPanelSource>
            </RibbonPanelSourceCollection>
            <RibbonTabSourceCollection>
               <RibbonTabSource UID="rtMine" Text="Acme"><Name>Acme Tab</Name><RibbonPanelSourceReference PanelId="rpMine"/></RibbonTabSource>
            </RibbonTabSourceCollection>
            <RibbonTabSelectors><RibbonTabSelector Rule="OnArrayCreate" Tabs="rtMine"/></RibbonTabSelectors>
         </RibbonRoot>
         <QuadRoot><QuadTab UID="qtMine"/></QuadRoot>
      </MenuRoot>
   </MenuGroup>
</CustSection>
"#;

#[test]
fn a_reference_file_reads_into_the_model() {
    let file = read(REFERENCE).expect("reads");
    assert_eq!(file.group, "ACME");
    let groups: Vec<&str> = file.commands.iter().map(|c| c.group.as_str()).collect();
    assert_eq!(groups, ["Draw", "Draw", "Tools"]);
    let line = file.command("acLine").expect("the line command");
    assert_eq!(line.macro_, "^c^c_line");
    assert_eq!(line.help, "Draws lines.");

    // The menu bar holds what the workspace lists; a submenu sits in its
    // menu; a menu nothing shows is kept as it is.
    assert_eq!(file.menus.len(), 1);
    let tools = &file.menus[0];
    assert_eq!(
        (tools.alias.as_str(), tools.title.as_str()),
        ("mnTools", "&Acme")
    );
    let MenuItem::Item(item) = &tools.items[0] else {
        panic!("an item")
    };
    assert_eq!(
        (item.cmd.as_str(), item.label.as_str()),
        ("acLine", "&Line")
    );
    assert_eq!(item.shortcut, "Ctrl+L");
    assert!(matches!(&tools.items[2], MenuItem::Sub(sub) if sub.alias == "mnMore"));
    assert!(file.extra.iter().any(|raw| raw.contains("mnUnused")));
    // The right-click menu goes by its fixed alias.
    assert!(file.shortcut_menu("CMEDIT").is_some());

    // Toolbars go by their alias; the flyout finds its toolbar by it.
    let draw = file.toolbar("TB_Draw").expect("the draw toolbar");
    assert_eq!(draw.title, "Acme Draw");
    assert_eq!(draw.pos, ToolbarPos::Left);
    let ToolbarItem::Tool(button) = &draw.items[0] else {
        panic!("a button")
    };
    assert!(
        button.label.is_empty(),
        "the command's own name is no label"
    );
    assert!(
        matches!(&draw.items[1], ToolbarItem::Flyout(f) if f.target == "TB_Zoom" && f.own_icon.is_none())
    );
    assert_eq!(draw.items[3], ToolbarItem::Control(ControlKind::Layer));
    assert!(matches!(&draw.items[4], ToolbarItem::Kept(raw) if raw.contains("PerspectiveControl")));
    assert!(!file.toolbar("TB_Zoom").expect("zoom").display);

    // The workspace: its toolbar by alias, only those it shows, the ribbon
    // hidden, its other panels kept.
    let workspace = &file.workspaces[0];
    assert_eq!(workspace.name, "Mine");
    assert!(workspace.menubar && !workspace.ribbon);
    assert_eq!(workspace.toolbars.len(), 1);
    assert_eq!(workspace.toolbars[0].alias, "TB_Draw");
    assert_eq!(workspace.ribbon_tabs, Some(vec!["rtMine".to_string()]));
    assert_eq!(workspace.panels.len(), 1);
    assert!(workspace.extra.iter().any(|raw| raw.contains("WSQuadRoot")));

    // The panel: a split button with a line, a sub-panel, and what OCS
    // lacks kept in its place; the slideout after the break.
    let panel = file.ribbon_panel("rpMine").expect("the panel");
    assert_eq!((panel.title.as_str(), panel.keytip.as_str()), ("Mine", "M"));
    assert_eq!(panel.slideout_from, Some(1));
    let row = &panel.rows[0].items;
    assert!(
        matches!(&row[0], PanelItem::Split(s) if s.tools.len() == 2 && s.breaks == [1] && s.tools[1].label == "Round")
    );
    assert!(matches!(&row[1], PanelItem::SubPanel(rows) if rows.len() == 1));
    assert!(matches!(&row[2], PanelItem::Kept(raw) if raw.contains("RibbonToggleButton")));
    assert!(matches!(&row[3], PanelItem::Kept(raw) if raw.contains("LayerStateControl")));
    assert_eq!(
        file.ribbon_tab("rtMine").map(|t| t.title.as_str()),
        Some("Acme")
    );
}

/// Saved unchanged, everything OCS does not use is still in the file, and
/// it reads back the same.
#[test]
fn a_reference_file_keeps_what_ocs_does_not_use() {
    let file = read(REFERENCE).expect("reads");
    let saved = write(&file);
    for part in [
        "<CommonConfiguration>",
        "<DoubleClickRoot>",
        "<QuadRoot>",
        "<RibbonTabSelectors>",
        "<WSQuadRoot>",
        "ClassName=\"LAYERS\"",
        "UID=\"mnUnused\"",
        "PerspectiveControl",
        "RibbonToggleButton",
        "LayerStateControl",
        "platform=\"mac\"",
        "<Description>Drawing</Description>",
    ] {
        assert!(saved.contains(part), "{part} lost:\n{saved}");
    }
    // The kept parts go back to their root, the roots in a fixed order.
    let sorted = |mut f: crate::ui::cui::CuiFile| {
        f.extra.sort();
        f
    };
    let back = read(&saved).expect("reads back");
    assert_eq!(sorted(back.clone()), sorted(file));
    assert_eq!(write(&back), saved);
}

/// A command's picture OCS has no icon for shows the command's own.
#[test]
fn an_unknown_picture_falls_back_to_the_commands() {
    let mut tool = crate::ui::cui::Tool {
        command: "LINE".into(),
        small: Some(crate::ui::cui::Image::Builtin("line_icon".into())),
        ..crate::ui::cui::Tool::default()
    };
    assert_eq!(
        crate::ui::cui::tool_icon(&tool),
        crate::modules::registry::command_icon("LINE")
    );
    tool.small = Some(crate::ui::cui::Image::Builtin("draw/line".into()));
    assert!(crate::ui::cui::tool_icon(&tool).is_some());
}

/// The reference program's own default file, when one is at hand: it
/// reads, and saving it loses nothing OCS reads. Run by hand with
/// `OCS_REFERENCE_CUI` set to its path.
#[test]
#[ignore]
fn the_reference_programs_default_file_loads() {
    let Ok(path) = std::env::var("OCS_REFERENCE_CUI") else {
        return;
    };
    let text = std::fs::read_to_string(path).expect("the file");
    let start = std::time::Instant::now();
    let file = read(&text).expect("reads");
    let took = start.elapsed();
    eprintln!(
        "read in {took:?}: {} commands, {} menus, {} right-click menus, {} toolbars, {} panels, {} tabs, {} workspaces, {} kept",
        file.commands.len(),
        file.menus.len(),
        file.shortcut_menus.len(),
        file.toolbars.len(),
        file.ribbon_panels.len(),
        file.ribbon_tabs.len(),
        file.workspaces.len(),
        file.extra.len()
    );
    let mut back = read(&write(&file)).expect("reads back");
    let mut file = file;
    back.extra.sort();
    file.extra.sort();
    assert_eq!(back, file);
}
