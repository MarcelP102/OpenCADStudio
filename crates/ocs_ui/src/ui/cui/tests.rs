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
        toolbars: vec![
            Toolbar {
                alias: "draw".into(),
                title: "Draw".into(),
                pos: ToolbarPos::Left,
                display: true,
                rows: 2,
                x: 12.5,
                y: 40.0,
                flyout_only: false,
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
                    }),
                ],
                extra: Vec::new(),
            },
            Toolbar {
                alias: "draw-circle".into(),
                title: "Circle".into(),
                flyout_only: true,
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
            extra: Vec::new(),
        }],
        extra: Vec::new(),
    }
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
                Toolbar {
                    flyout_only: true,
                    ..toolbar("more", vec![line()])
                },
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
        assert_eq!(loaded.cui.user().toolbars, user.toolbars);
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
        store::save_partials(&[]).expect("clears");
        assert!(store::load().cui.partials().is_empty());
    }
}
