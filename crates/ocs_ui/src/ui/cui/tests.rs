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
