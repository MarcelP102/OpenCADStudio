use super::xml::{read, write};
use super::*;

fn tool(id: &str, title: &str, command: &str) -> Tool {
    Tool {
        id: id.into(),
        title: title.into(),
        command: command.into(),
        small: Some(Image::Builtin(format!("draw/{}", title.to_lowercase()))),
        ..Tool::default()
    }
}

/// A file with every item kind.
fn sample() -> CuiFile {
    CuiFile {
        group: "OCS".into(),
        commands: Vec::new(),
        shortcut_menus: Vec::new(),
        toolbars: vec![
            Toolbar {
                alias: "draw".into(),
                title: "Draw".into(),
                pos: ToolbarPos::Left,
                display: true,
                rows: 2,
                x: 12.5,
                y: 40.0,
                items: vec![
                    ToolbarItem::Tool(tool("draw.line", "Line", "LINE")),
                    ToolbarItem::Flyout(Flyout {
                        id: "draw.circle".into(),
                        title: "Circle".into(),
                        target: "draw-circle".into(),
                        own_icon: None,
                    }),
                    ToolbarItem::Separator,
                    ToolbarItem::Control(ControlKind::Layer),
                    ToolbarItem::Tool(Tool {
                        id: "draw.custom".into(),
                        title: "Mine".into(),
                        help: "Does \"things\" <fast> & well".into(),
                        command: "^C^C_LINE 0,0\n1,1\t".into(),
                        shortcut: String::new(),
                        small: Some(Image::File("/home/me/my icon.svg".into())),
                        large: Some(Image::File("C:\\icons\\big.png".into())),
                        ..Tool::default()
                    }),
                ],
                extra: Vec::new(),
            },
            Toolbar {
                alias: "draw-circle".into(),
                title: "Circle".into(),
                items: vec![
                    ToolbarItem::Tool(tool("circle.cr", "Center", "CIRCLE")),
                    ToolbarItem::Flyout(Flyout {
                        id: "circle.more".into(),
                        title: "More".into(),
                        target: "draw".into(),
                        own_icon: Some(Image::Builtin("draw/circle".into())),
                    }),
                ],
                ..Toolbar::default()
            },
        ],
        menus: vec![Menu {
            alias: "file".into(),
            title: "&File".into(),
            generated: String::new(),
            items: vec![
                MenuItem::Item(Tool {
                    shortcut: "Ctrl+N".into(),
                    ..tool("file.new", "&New", "NEW")
                }),
                MenuItem::Separator,
                MenuItem::Sub(Menu {
                    alias: "file-export".into(),
                    title: "E&xport".into(),
                    items: vec![MenuItem::Item(tool("file.pdf", "PDF", "EXPORTPDF"))],
                    ..Menu::default()
                }),
                MenuItem::Sub(Menu {
                    alias: "file-toolbars".into(),
                    title: "Toolbars".into(),
                    generated: "toolbars".into(),
                    ..Menu::default()
                }),
            ],
            extra: Vec::new(),
        }],
        qat: Some(QatDef {
            items: vec![
                ToolbarItem::Tool(tool("qat.save", "Save", "QSAVE")),
                ToolbarItem::Control(ControlKind::UndoList),
                ToolbarItem::Separator,
            ],
        }),
        context_menu: Some(MenuCustomization {
            hidden: vec!["ERASE".into()],
            custom: vec![("Hatch".into(), "HATCH".into())],
            order: Some(vec![
                crate::ui::popup::context_menu::ContextEntry::Row("Redo".into()),
                crate::ui::popup::context_menu::ContextEntry::Command(
                    "Hatch".into(),
                    "HATCH".into(),
                ),
                crate::ui::popup::context_menu::ContextEntry::Separator,
            ]),
        }),
        workspaces: vec![Workspace {
            name: "classic".into(),
            menubar: true,
            ribbon: false,
            toolbars: vec![
                WorkspaceToolbar {
                    alias: "draw".into(),
                    pos: ToolbarPos::Left,
                    row: 1,
                    offset: 120.0,
                    ..WorkspaceToolbar::default()
                },
                WorkspaceToolbar {
                    alias: "zoom".into(),
                    pos: ToolbarPos::Floating,
                    x: 300.0,
                    y: 200.5,
                    ..WorkspaceToolbar::default()
                },
            ],
            qat_position: QatPosition::BelowRibbon,
            button_size: ButtonSize::Large,
            ribbon_tabs: Some(vec!["MyTools".into(), "mine".into()]),
            extra: Vec::new(),
        }],
        ribbon_panels: vec![ribbon_sample()],
        ribbon_tabs: vec![ribbon::RibbonTabDef {
            alias: "mine".into(),
            title: "Mine".into(),
            keytip: "M".into(),
            panels: vec!["my-draw".into()],
            extra: Vec::new(),
        }],
        extra: Vec::new(),
    }
}

/// A panel with every part: buttons of each style, a sub-panel, a flyout,
/// a control, a launcher and a slideout.
fn ribbon_sample() -> ribbon::RibbonPanelDef {
    use ribbon::{ButtonStyle, PanelItem, PanelRow, RibbonPanelDef, SplitDef};
    let button = |style| PanelItem::Button {
        tool: tool("p.circle", "Circle", "CIRCLE"),
        style,
    };
    RibbonPanelDef {
        alias: "my-draw".into(),
        title: "My \"Draw\"".into(),
        launcher: Some("DSETTINGS".into()),
        keytip: "D".into(),
        rows: vec![
            PanelRow {
                items: vec![
                    button(ButtonStyle::LargeVertical),
                    PanelItem::SubPanel(vec![
                        PanelRow {
                            items: ButtonStyle::ALL.into_iter().map(button).collect(),
                        },
                        PanelRow::default(),
                    ]),
                    PanelItem::Split(SplitDef {
                        id: "f.line".into(),
                        title: "Line".into(),
                        tools: vec![tool("f.l", "Line", "LINE"), tool("f.p", "Pline", "PLINE")],
                        breaks: vec![1],
                        style: ButtonStyle::SmallWithText,
                        behavior: ribbon::SplitBehavior::NoFollow,
                    }),
                    PanelItem::Separator,
                    PanelItem::Control(ControlKind::Layer),
                ],
            },
            PanelRow {
                items: vec![button(ButtonStyle::SmallWithoutText)],
            },
        ],
        slideout_from: Some(1),
        extra: Vec::new(),
    }
}

#[test]
fn a_slideout_after_the_last_row_survives_a_round_trip() {
    let mut file = CuiFile::default();
    let mut panel = ribbon_sample();
    panel.slideout_from = Some(panel.rows.len());
    file.ribbon_panels.push(panel);
    let back = read(&write(&file)).expect("reads back");
    assert_eq!(back, file);
    assert!(back.ribbon_panels[0].slideout_rows().is_empty());
}

#[test]
fn a_workspace_without_a_tab_list_shows_every_tab_and_an_empty_one_none() {
    let all = read(r#"<CustomizationGroup name="x"><Workspace name="w"/></CustomizationGroup>"#)
        .expect("reads");
    assert_eq!(all.workspaces[0].ribbon_tabs, None);
    assert!(all.workspaces[0].shows_ribbon_tab("anything"));
    let mut none = all.clone();
    none.workspaces[0].ribbon_tabs = Some(Vec::new());
    let back = read(&write(&none)).expect("reads back");
    assert_eq!(back.workspaces[0].ribbon_tabs, Some(Vec::new()));
    assert!(!back.workspaces[0].shows_ribbon_tab("MyTools"));
}

#[test]
fn a_partials_panels_and_tabs_get_its_group_and_the_user_replaces_by_alias() {
    let mut partial = CuiFile {
        group: "ET".into(),
        ..CuiFile::default()
    };
    partial.ribbon_panels.push(ribbon_sample());
    partial.ribbon_tabs.push(ribbon::RibbonTabDef {
        alias: "et-tab".into(),
        panels: vec!["my-draw".into(), "elsewhere".into()],
        ..ribbon::RibbonTabDef::default()
    });
    let mut user = CuiFile::default();
    let mut mine = ribbon_sample();
    mine.title = "Replaced".into();
    mine.alias = "ET:my-draw".into();
    user.ribbon_panels.push(mine);
    let cui = merge::Cui::new(main_cui().clone(), vec![partial], user);
    let resolved = cui.resolved();
    let tab = resolved.ribbon_tab("ET:et-tab").expect("prefixed tab");
    assert_eq!(
        tab.panels,
        vec!["ET:my-draw".to_string(), "elsewhere".to_string()]
    );
    assert_eq!(
        resolved
            .ribbon_panel("ET:my-draw")
            .map(|p| p.title.as_str()),
        Some("Replaced")
    );
    assert!(
        resolved.ribbon_tab(ribbon::MY_TOOLS).is_some(),
        "shipped My Tools tab"
    );
}

#[test]
fn every_item_kind_survives_a_round_trip() {
    let file = sample();
    let text = write(&file);
    let back = read(&text).expect("reads back");
    assert_eq!(back, file);
    // Writing again gives the same text.
    assert_eq!(write(&back), text);
}

#[test]
fn macros_with_markup_and_whitespace_are_escaped() {
    let text = write(&sample());
    assert!(text.contains("command=\"^C^C_LINE 0,0&#10;1,1&#9;\""));
    assert!(text.contains("help=\"Does &quot;things&quot; &lt;fast&gt; &amp; well\""));
    assert!(text.contains("title=\"&amp;File\""));
}

#[test]
fn an_unknown_element_survives_a_save() {
    let text = r#"<?xml version="1.0"?>
<CustomizationGroup name="Later">
  <Toolbar alias="t" title="T">
    <Tool id="a" title="A" command="LINE"/>
    <Gauge kind="speed"><Needle/></Gauge>
  </Toolbar>
  <Ribbon tab="home"><Panel alias="p"/></Ribbon>
</CustomizationGroup>
"#;
    let file = read(text).expect("reads");
    assert_eq!(
        file.extra,
        vec![r#"<Ribbon tab="home"><Panel alias="p"/></Ribbon>"#]
    );
    assert_eq!(
        file.toolbars[0].extra,
        vec![r#"<Gauge kind="speed"><Needle/></Gauge>"#]
    );
    let again = read(&write(&file)).expect("reads the saved file");
    assert_eq!(again, file);
}

#[test]
fn a_broken_file_reports_its_line() {
    let text = "<CustomizationGroup name=\"x\">\n  <Toolbar alias=\"a\">\n    <Tool title=\"t\"/>\n  </Toolbar>\n</CustomizationGroup>";
    let err = read(text).expect_err("a tool needs a command");
    assert_eq!(err.line, 3);
    assert!(err.message.contains("command"), "{}", err.message);

    let err = read("<CustomizationGroup>\n<Toolbar alias=\"a\">\n</CustomizationGroup>")
        .expect_err("unbalanced");
    assert!(err.line >= 2, "{err}");

    let err = read("<CustomizationGroup>\n\n<Toolbar alias=\"a\"><Control kind=\"gauge\"/></Toolbar></CustomizationGroup>")
        .expect_err("unknown control");
    assert_eq!(err.line, 3);

    assert!(read("<colorBook/>").is_err());
}

#[test]
fn deep_nesting_is_refused_before_parsing() {
    let mut text = String::from("<CustomizationGroup>");
    for _ in 0..100 {
        text.push_str("<Menu alias=\"m\">");
    }
    for _ in 0..100 {
        text.push_str("</Menu>");
    }
    text.push_str("</CustomizationGroup>");
    let err = read(&text).expect_err("too deep");
    assert_eq!(err.line, 0);
}

#[test]
fn keys_round_trip() {
    for kind in ControlKind::ALL {
        assert_eq!(ControlKind::from_key(kind.key()), Some(kind));
    }
    for pos in ToolbarPos::ALL {
        assert_eq!(ToolbarPos::from_key(pos.key()), Some(pos));
    }
    for size in ButtonSize::ALL {
        assert_eq!(ButtonSize::from_key(size.key()), Some(size));
        assert_eq!(ButtonSize::from_index(size.index().into()), Some(size));
    }
    assert_eq!(
        Image::from_attr("file:/a.svg"),
        Some(Image::File("/a.svg".into()))
    );
    assert_eq!(Image::from_attr(" "), None);
}

mod merging {
    use super::super::merge::{group_alias, Cui};
    use super::super::store;
    use super::*;

    fn toolbar(alias: &str, items: Vec<ToolbarItem>) -> Toolbar {
        Toolbar {
            alias: alias.into(),
            title: alias.into(),
            items,
            ..Toolbar::default()
        }
    }

    fn line() -> ToolbarItem {
        ToolbarItem::Tool(tool("t.line", "Line", "LINE"))
    }

    fn base() -> CuiFile {
        CuiFile {
            group: "OCS".into(),
            toolbars: vec![toolbar("draw", vec![line()]), toolbar("zoom", vec![])],
            ..CuiFile::default()
        }
    }

    fn partial() -> CuiFile {
        CuiFile {
            group: "ET".into(),
            toolbars: vec![
                toolbar(
                    "Blocks",
                    vec![ToolbarItem::Flyout(Flyout {
                        id: "f".into(),
                        title: "More".into(),
                        target: "more".into(),
                        own_icon: None,
                    })],
                ),
                toolbar("more", vec![line()]),
            ],
            workspaces: vec![Workspace {
                name: "et".into(),
                toolbars: vec![
                    WorkspaceToolbar {
                        alias: "Blocks".into(),
                        ..WorkspaceToolbar::default()
                    },
                    WorkspaceToolbar {
                        alias: "draw".into(),
                        ..WorkspaceToolbar::default()
                    },
                ],
                ..Workspace::default()
            }],
            ..CuiFile::default()
        }
    }

    fn aliases(cui: &Cui) -> Vec<String> {
        cui.resolved()
            .toolbars
            .iter()
            .map(|t| t.alias.clone())
            .collect()
    }

    #[test]
    fn a_partial_is_prefixed_and_its_own_references_follow() {
        let cui = Cui::new(base(), vec![partial()], CuiFile::default());
        assert_eq!(aliases(&cui), ["draw", "zoom", "ET:Blocks", "ET:more"]);
        let blocks = cui.resolved().toolbar("et:blocks").expect("prefixed");
        let ToolbarItem::Flyout(flyout) = &blocks.items[0] else {
            panic!("a flyout")
        };
        assert_eq!(flyout.target, "ET:more");
        assert_eq!(flyout.id, "ET:f");
        let workspace = cui.resolved().workspace("et").expect("workspace");
        let shown: Vec<&str> = workspace
            .toolbars
            .iter()
            .map(|t| t.alias.as_str())
            .collect();
        // A main toolbar it shows keeps its alias.
        assert_eq!(shown, ["ET:Blocks", "draw"]);
        assert_eq!(group_alias("ET", "et:x"), "et:x");
    }

    #[test]
    fn the_user_file_wins_and_unloading_removes_a_group() {
        let user = CuiFile {
            toolbars: vec![
                toolbar("draw", vec![ToolbarItem::Separator]),
                toolbar("ET:Blocks", vec![]),
                toolbar("mine", vec![line()]),
            ],
            qat: Some(QatDef {
                items: vec![line()],
            }),
            ..CuiFile::default()
        };
        let mut cui = Cui::new(base(), vec![partial()], user);
        let resolved = cui.resolved();
        assert_eq!(
            resolved.toolbar("draw").unwrap().items,
            [ToolbarItem::Separator]
        );
        assert!(resolved.toolbar("ET:Blocks").unwrap().items.is_empty());
        assert_eq!(
            aliases(&cui),
            ["draw", "zoom", "ET:Blocks", "ET:more", "mine"]
        );
        assert_eq!(cui.resolved().qat.as_ref().unwrap().items.len(), 1);

        assert!(cui.unload_partial("et"));
        // The user's override of a partial toolbar stays, the rest goes.
        assert_eq!(aliases(&cui), ["draw", "zoom", "ET:Blocks", "mine"]);
        assert!(!cui.unload_partial("et"));

        // Loading a group again replaces it.
        assert!(!cui.load_partial(partial()));
        assert!(cui.load_partial(partial()));
        assert_eq!(cui.partials().len(), 1);
    }

    #[test]
    fn the_store_round_trips_and_a_broken_user_file_falls_back() {
        let user = CuiFile {
            toolbars: vec![toolbar("mine", vec![line()])],
            ..CuiFile::default()
        };
        store::save_user(&user).expect("saves");
        store::save_partials(&[partial()]).expect("saves partials");
        let loaded = store::load();
        assert!(loaded.problems.is_empty(), "{:?}", loaded.problems);
        // Its tool now refers to the command it was written out as.
        let mine = loaded.cui.resolved().toolbar("mine").expect("mine");
        match (&mine.items[..], &user.toolbars[0].items[..]) {
            ([ToolbarItem::Tool(read)], [ToolbarItem::Tool(saved)]) => {
                assert!(!read.cmd.is_empty());
                assert_eq!(
                    (&read.title, &read.command, &read.small),
                    (&saved.title, &saved.command, &saved.small)
                );
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(loaded.cui.partials().len(), 1);
        assert!(loaded.cui.resolved().toolbar("ET:Blocks").is_some());

        let folder = crate::config::config_dir().unwrap().join("cui");
        std::fs::write(folder.join("user.cui"), "<CustomizationGroup>").unwrap();
        let loaded = store::load();
        assert_eq!(loaded.problems.len(), 1, "{:?}", loaded.problems);
        assert!(loaded.cui.user().toolbars.is_empty());
        assert_eq!(
            loaded.cui.resolved().toolbars.len(),
            main_cui().toolbars.len() + 2
        );

        store::save_user(&CuiFile::default()).expect("removes");
        assert!(!folder.join("user.cui").exists());

        // A file holding only a changed command, or only a right-click
        // menu of the user's, is a file: kept, and read back.
        let only = CuiFile {
            commands: vec![command::CommandDef {
                id: "line".into(),
                name: "Line".into(),
                macro_: "LINE".into(),
                small: Some(Image::Builtin("mine".into())),
                ..command::CommandDef::default()
            }],
            shortcut_menus: vec![Menu {
                alias: "OBJECT_CIRCLE".into(),
                title: "Circle Object".into(),
                ..Menu::default()
            }],
            ..CuiFile::default()
        };
        store::save_user(&only).expect("saves");
        assert!(folder.join("user.cui").exists());
        let loaded = store::load();
        assert_eq!(loaded.cui.user().commands, only.commands);
        assert!(loaded.cui.user().shortcut_menu("OBJECT_CIRCLE").is_some());

        // A file that cannot be read is kept aside before it is written over.
        std::fs::write(folder.join("user.cui"), "<CustomizationGroup>").unwrap();
        let _ = store::load();
        assert!(folder.join("user.cui.bak").exists());
        let _ = std::fs::remove_file(folder.join("user.cui.bak"));

        // Two groups whose names make the same file name get a file each.
        let group = |name: &str| CuiFile {
            group: name.into(),
            toolbars: vec![toolbar("t", vec![line()])],
            ..CuiFile::default()
        };
        store::save_partials(&[group("ET Tools"), group("ET_Tools")]).expect("saves");
        let groups: Vec<String> = store::load()
            .cui
            .partials()
            .iter()
            .map(|p| p.group.clone())
            .collect();
        assert_eq!(groups, ["ET Tools", "ET_Tools"]);

        store::save_user(&CuiFile::default()).expect("removes");
        store::save_partials(&[]).expect("clears");
        assert!(store::load().cui.partials().is_empty());
    }
}

/// A split button written by an earlier version of this branch reads as
/// one with the matching behaviour.
#[test]
fn an_older_flyout_reads_as_a_split_button() {
    let text = r#"<CustomizationGroup name="x"><RibbonPanel alias="p" title="P"><Row>
        <Flyout id="f" title="Circle" style="large-text" showLabel="true" followLast="true"><Tool id="a" command="CIRCLE"/></Flyout>
        <Button><Tool id="b" command="LINE"/></Button>
    </Row></RibbonPanel></CustomizationGroup>"#;
    let file = read(text).expect("reads");
    let items = &file.ribbon_panels[0].rows[0].items;
    assert!(matches!(
        &items[0],
        ribbon::PanelItem::Split(split)
            if split.behavior == ribbon::SplitBehavior::FollowStaticText
                && split.style == ribbon::ButtonStyle::LargeVertical
    ));
    assert!(matches!(
        &items[1],
        ribbon::PanelItem::Button {
            style: ribbon::ButtonStyle::SmallWithoutText,
            ..
        }
    ));
}

/// A flyout's toolbar is a toolbar like any other, as in the files other
/// CAD programs write: the mark an earlier version wrote is read past and
/// not written again, and the toolbar list offers the toolbar.
#[test]
fn a_flyouts_toolbar_is_an_ordinary_toolbar() {
    let file = read(
        r#"<CustomizationGroup name="OCS" version="1">
  <Toolbar alias="fly-x" title="X" position="floating" display="false" flyoutOnly="true">
    <Tool id="fly-x.line" title="Line" command="LINE"/>
  </Toolbar>
</CustomizationGroup>"#,
    )
    .expect("reads");
    let toolbar = file.toolbar("fly-x").expect("the toolbar");
    assert!(!toolbar.display);
    assert!(!write(&file).contains("flyoutOnly"));
    let groups = crate::ui::toolbars::menu::groups(&file, &[]);
    assert!(groups[0].1.iter().any(|(alias, _)| alias == "fly-x"));
}

mod commands {
    use super::super::command::{adopt, id_for, places_of, plain_name, CommandDef};
    use super::super::merge::Cui;
    use super::super::xml::{read, write};
    use super::super::*;

    fn whole(id: &str, title: &str, command: &str) -> Tool {
        Tool {
            id: id.into(),
            title: title.into(),
            command: command.into(),
            ..Tool::default()
        }
    }

    fn bar(alias: &str, tools: Vec<Tool>) -> Toolbar {
        Toolbar {
            alias: alias.into(),
            title: alias.into(),
            items: tools.into_iter().map(ToolbarItem::Tool).collect(),
            ..Toolbar::default()
        }
    }

    #[test]
    fn ids_come_from_the_macro_and_stay_unique() {
        assert_eq!(id_for("^C^C_ZOOM _E", |_| false), "zoom-e");
        assert_eq!(id_for("LINE", |id| id == "line"), "line-2");
        assert_eq!(id_for("  ", |_| false), "command");
        assert_eq!(plain_name("&File && Edit"), "File & Edit");
    }

    /// Identical copies become one command; a differing title stays the
    /// place's label; a picture one copy lacks is no difference.
    #[test]
    fn copies_of_a_command_become_one() {
        let mut file = CuiFile {
            toolbars: vec![bar(
                "draw",
                vec![
                    whole("a", "Open", "OPEN"),
                    Tool {
                        small: Some(Image::Builtin("plot".into())),
                        ..whole("b", "Plot", "PLOT")
                    },
                ],
            )],
            menus: vec![Menu {
                alias: "file".into(),
                items: vec![
                    MenuItem::Item(whole("c", "&Open...", "OPEN")),
                    MenuItem::Item(whole("d", "Plot", "plot")),
                ],
                ..Menu::default()
            }],
            ..CuiFile::default()
        };
        let kept = adopt(&mut file, &[]);
        assert!(kept.is_empty());
        assert_eq!(file.commands.len(), 2);
        let MenuItem::Item(open) = &file.menus[0].items[0] else {
            panic!("an item")
        };
        assert_eq!(
            (open.cmd.as_str(), open.label.as_str()),
            ("open", "&Open...")
        );
        let MenuItem::Item(plot) = &file.menus[0].items[1] else {
            panic!("an item")
        };
        assert_eq!(plot.cmd, "plot");
        assert!(plot.label.is_empty());
        // The menu item shows the picture its command has.
        assert_eq!(plot.small, Some(Image::Builtin("plot".into())));
    }

    /// A copy whose picture differs gets a command of its own, and is
    /// reported.
    #[test]
    fn a_copy_with_another_picture_is_kept_apart() {
        let mut file = CuiFile {
            toolbars: vec![bar(
                "draw",
                vec![
                    Tool {
                        small: Some(Image::Builtin("a".into())),
                        ..whole("a", "Line", "LINE")
                    },
                    Tool {
                        small: Some(Image::Builtin("b".into())),
                        ..whole("b", "Line", "LINE")
                    },
                ],
            )],
            ..CuiFile::default()
        };
        let kept = adopt(&mut file, &[]);
        assert_eq!(file.commands.len(), 2);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, "line-2");
    }

    /// An older user file reads, refers to the shipped commands where they
    /// agree, and is written as references.
    #[test]
    fn an_older_user_file_refers_to_the_shipped_commands() {
        let user = read(
            r#"<CustomizationGroup name="OCS" version="1">
  <Toolbar alias="mine" title="Mine" position="floating" display="true">
    <Tool id="mine.line" title="Line" command="LINE"/>
    <Tool id="mine.z" title="Zoom E" command="ZOOM E" help="Zooms."/>
  </Toolbar>
</CustomizationGroup>"#,
        )
        .expect("reads");
        let cui = Cui::new(main_cui().clone(), Vec::new(), user);
        let mine = cui.resolved().toolbar("mine").expect("mine");
        let ToolbarItem::Tool(line) = &mine.items[0] else {
            panic!("a tool")
        };
        assert_eq!(line.cmd, "line");
        let shipped = main_cui().command("line").expect("LINE is shipped");
        assert_eq!(line.small, shipped.small);
        assert_eq!(line.title, shipped.name);
        assert!(cui.user().commands.iter().all(|c| c.id != "line"));
        let text = write(cui.user());
        assert!(
            text.contains(r#"<Tool id="mine.line" cmd="line"/>"#),
            "{text}"
        );
        assert!(!text.contains("command=\""), "{text}");
        // ZOOM E's help differs from the shipped command's: it got its own,
        // and that is reported once.
        let kept: Vec<&str> = cui
            .kept_apart()
            .iter()
            .map(|(_, k)| k.macro_.as_str())
            .collect();
        assert_eq!(kept, ["ZOOM E"]);
    }

    /// A tool of the user's whose macro only a partial file's command has
    /// gets a command of its own: it keeps working when the partial is
    /// unloaded.
    #[test]
    fn a_users_tool_never_depends_on_a_partial() {
        let partial = CuiFile {
            group: "ET".into(),
            toolbars: vec![bar("blocks", vec![whole("b.x", "Group Tool", "ETGROUPTOOL")])],
            ..CuiFile::default()
        };
        let user = CuiFile {
            toolbars: vec![bar("mine", vec![whole("m.x", "Group Tool", "ETGROUPTOOL")])],
            ..CuiFile::default()
        };
        let cui = Cui::new(main_cui().clone(), vec![partial], user);
        let ToolbarItem::Tool(tool) = &cui.resolved().toolbar("mine").unwrap().items[0] else {
            panic!("a tool")
        };
        assert!(!tool.cmd.starts_with("ET:"), "{}", tool.cmd);
        assert!(cui.user().command(&tool.cmd).is_some());
        assert!(cui.base_commands().iter().any(|c| c.id.starts_with("ET:")));
    }

    /// An override of a shipped command in the user's file changes every
    /// place that uses it.
    #[test]
    fn an_overridden_command_shows_everywhere() {
        let user = CuiFile {
            commands: vec![CommandDef {
                id: "open".into(),
                name: "Open drawing".into(),
                macro_: "OPEN".into(),
                small: Some(Image::Builtin("mine".into())),
                ..CommandDef::default()
            }],
            ..CuiFile::default()
        };
        let cui = Cui::new(main_cui().clone(), Vec::new(), user);
        let resolved = cui.resolved();
        let ToolbarItem::Tool(button) = resolved
            .toolbar("standard")
            .and_then(|t| {
                t.items
                    .iter()
                    .find(|i| matches!(i, ToolbarItem::Tool(t) if t.cmd == "open"))
            })
            .expect("Standard has Open")
        else {
            panic!("a tool")
        };
        assert_eq!(button.title, "Open drawing");
        assert_eq!(button.small, Some(Image::Builtin("mine".into())));
        assert!(places_of(resolved, "open").len() >= 3);
    }
}

mod shortcut_menus {
    use super::super::shortcut::{self, migrate, object_kind};
    use super::super::xml::{read, write};
    use super::super::*;
    use crate::ui::popup::context_menu::{ContextEntry, MenuCustomization};

    fn shipped(alias: &str) -> Menu {
        main_cui().shortcut_menu(alias).cloned().expect(alias)
    }

    fn commands(menu: &Menu) -> Vec<String> {
        menu.items
            .iter()
            .map(|item| match item {
                MenuItem::Item(tool) => tool.command.clone(),
                MenuItem::Sub(sub) => format!("{} >", sub.alias),
                MenuItem::Separator => "---".into(),
            })
            .collect()
    }

    /// Every fixed menu is shipped, and each object menu names a listed
    /// kind of object.
    #[test]
    fn the_shipped_file_has_every_right_click_menu() {
        let file = main_cui();
        for alias in shortcut::FIXED {
            assert!(file.shortcut_menu(alias).is_some(), "{alias}");
        }
        let objects: Vec<&Menu> = file
            .shortcut_menus
            .iter()
            .filter(|m| object_kind(&m.alias).is_some())
            .collect();
        assert!(objects.len() >= 19, "{}", objects.len());
        for menu in objects {
            let (kind, _) = object_kind(&menu.alias).unwrap();
            assert!(
                shortcut::OBJECT_KINDS.iter().any(|(k, _)| *k == kind),
                "{}",
                menu.alias
            );
        }
        assert_eq!(commands(&shipped(shortcut::COMMAND))[..2], [";", "^C"]);
    }

    #[test]
    fn a_shortcut_menu_round_trips_apart_from_the_menu_bar() {
        let text = write(main_cui());
        let back = read(&text).expect("reads");
        assert_eq!(back.shortcut_menus.len(), main_cui().shortcut_menus.len());
        assert!(back.menus.iter().all(|m| m.alias != shortcut::DEFAULT));
        assert!(text.contains("<ShortcutMenu alias=\"CMEDIT\""));
    }

    /// The old idle menu's changes: hidden rows (inside a submenu too) go,
    /// own commands come after the first separator, in both menus.
    #[test]
    fn hidden_and_added_rows_carry_over() {
        let custom = MenuCustomization {
            hidden: vec!["Properties".into(), "PASTEBLOCK".into()],
            custom: vec![("Zoom E".into(), "ZOOM E".into())],
            order: None,
        };
        let (default, edit) = migrate(
            &custom,
            &shipped(shortcut::DEFAULT),
            &shipped(shortcut::EDIT),
        );
        for menu in [&default, &edit] {
            let rows = commands(menu);
            assert!(!rows.contains(&"PROPERTIES".to_string()), "{rows:?}");
            assert_eq!(rows[0], "^C^C;");
            assert_eq!(rows[1..4], ["---", "ZOOM E", "---"]);
            let Some(MenuItem::Sub(clip)) = menu
                .items
                .iter()
                .find(|i| matches!(i, MenuItem::Sub(s) if s.alias == "Clipboard"))
            else {
                panic!("Clipboard");
            };
            assert!(clip
                .items
                .iter()
                .all(|i| !matches!(i, MenuItem::Item(t) if t.command == "PASTEBLOCK")));
        }
    }

    /// An arranged menu keeps its order; Repeat still leads, rows it did
    /// not place come last.
    #[test]
    fn an_arranged_menu_keeps_its_order() {
        let custom = MenuCustomization {
            hidden: Vec::new(),
            custom: Vec::new(),
            order: Some(vec![
                ContextEntry::Row("Options".into()),
                ContextEntry::Separator,
                ContextEntry::Command("Mine".into(), "LINE".into()),
                ContextEntry::Row("Undo".into()),
            ]),
        };
        let (default, _) = migrate(
            &custom,
            &shipped(shortcut::DEFAULT),
            &shipped(shortcut::EDIT),
        );
        let rows = commands(&default);
        assert_eq!(rows[..5], ["^C^C;", "OPTIONS", "---", "LINE", "U"]);
        assert!(rows.contains(&"PROPERTIES".to_string()));
    }
}
