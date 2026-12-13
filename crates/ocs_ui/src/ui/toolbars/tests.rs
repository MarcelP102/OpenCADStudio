use iced::{Point, Rectangle, Size};

use super::layout::*;
use crate::ui::cui::{main_cui, ToolbarPos, Workspace, WorkspaceToolbar};

const THICK: f32 = 26.0;

fn len(alias: &str, _side: Side) -> f32 {
    match alias {
        "long" => 700.0,
        _ => 200.0,
    }
}

fn docked(side: Side, row: u16, offset: f32) -> Placement {
    Placement::Docked { side, row, offset }
}

fn area() -> Rectangle {
    Rectangle::new(Point::new(0.0, 100.0), Size::new(1000.0, 600.0))
}

fn ctx<'a>(lengths: &'a dyn Fn(&str, Side) -> f32) -> DropContext<'a> {
    DropContext {
        area: area(),
        thickness: THICK,
        grab: 5.0,
        lengths,
        held: [0; 4],
    }
}

fn starts(rows: &[Vec<Slot>]) -> Vec<Vec<(String, f32)>> {
    rows.iter()
        .map(|row| row.iter().map(|s| (s.alias.clone(), s.start)).collect())
        .collect()
}

#[test]
fn rows_pack_in_offset_order_without_overlap() {
    let mut layout = ToolbarLayout::default();
    layout.show("b", docked(Side::Top, 0, 1.0));
    layout.show("a", docked(Side::Top, 0, 0.0));
    layout.show("c", docked(Side::Top, 0, 600.0));
    let rows = layout.rows(Side::Top, 1000.0, &len);
    assert_eq!(
        starts(&rows),
        [[("a".into(), 0.0), ("b".into(), 202.0), ("c".into(), 600.0)]]
    );
}

#[test]
fn an_overflowing_row_wraps_and_a_long_toolbar_slides_back() {
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Top, 0, 0.0));
    layout.show("long", docked(Side::Top, 0, 1.0));
    layout.show("c", docked(Side::Top, 1, 0.0));
    // a (0–200) + long (202–902) fit 1000; at 800 long wraps.
    let rows = layout.rows(Side::Top, 800.0, &len);
    assert_eq!(
        starts(&rows),
        [
            vec![("a".to_string(), 0.0)],
            vec![("long".to_string(), 0.0)],
            vec![("c".to_string(), 0.0)]
        ]
    );
    // An offset past the end slides back to fit.
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Left, 0, 950.0));
    let rows = layout.rows(Side::Left, 1000.0, &len);
    assert_eq!(starts(&rows), [[("a".to_string(), 800.0)]]);
    assert_eq!(
        layout.band_thickness(Side::Left, 1000.0, THICK, &len),
        THICK
    );
    assert_eq!(layout.band_thickness(Side::Right, 1000.0, THICK, &len), 0.0);
}

#[test]
fn a_drop_near_each_edge_docks_there() {
    let layout = ToolbarLayout::default();
    let ctx = ctx(&len);
    let cases = [
        (Point::new(300.0, 110.0), Side::Top),
        (Point::new(300.0, 690.0), Side::Bottom),
        (Point::new(10.0, 400.0), Side::Left),
        (Point::new(990.0, 400.0), Side::Right),
    ];
    for (point, side) in cases {
        match drop_target(&layout, "x", &ctx, point, false) {
            DropTarget::NewRow {
                side: s, row: 0, ..
            } => assert_eq!(s, side, "{point:?}"),
            other => panic!("{point:?}: {other:?}"),
        }
    }
    // In the middle it floats, the grab kept.
    assert_eq!(
        drop_target(&layout, "x", &ctx, Point::new(500.0, 400.0), false),
        DropTarget::Float(Point::new(495.0, 399.0))
    );
}

#[test]
fn a_drop_between_two_toolbars_and_beyond_the_last_row() {
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Top, 0, 0.0));
    layout.show("b", docked(Side::Top, 0, 400.0));
    let ctx = ctx(&len);
    let target = drop_target(&layout, "x", &ctx, Point::new(255.0, 110.0), false);
    assert_eq!(
        target,
        DropTarget::Row {
            side: Side::Top,
            row: 0,
            offset: 250.0
        }
    );
    layout.apply_drop("x", target);
    let rows = layout.rows(Side::Top, 1000.0, &len);
    assert_eq!(
        starts(&rows),
        [[("a".into(), 0.0), ("x".into(), 250.0), ("b".into(), 452.0)]]
    );
    // Just under the row: a new row 1.
    let target = drop_target(
        &layout,
        "y",
        &ctx,
        Point::new(50.0, 100.0 + THICK + 3.0),
        false,
    );
    assert!(
        matches!(
            target,
            DropTarget::NewRow {
                side: Side::Top,
                row: 1,
                ..
            }
        ),
        "{target:?}"
    );
}

#[test]
fn a_new_row_between_rows_moves_the_outer_ones_in() {
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Left, 0, 0.0));
    layout.show("b", docked(Side::Left, 1, 0.0));
    layout.apply_drop(
        "c",
        DropTarget::NewRow {
            side: Side::Left,
            row: 1,
            offset: 0.0,
        },
    );
    assert_eq!(layout.placement("b"), Some(docked(Side::Left, 2, 0.0)));
    assert_eq!(layout.placement("c"), Some(docked(Side::Left, 1, 0.0)));
    // Hiding the middle row closes the gap.
    layout.hide("c");
    assert_eq!(layout.placement("b"), Some(docked(Side::Left, 1, 0.0)));
}

/// A docked drop near the row's start or a neighbour's edge snaps tight
/// against it; farther away it stays where it is let go.
#[test]
fn a_docked_drop_snaps_to_the_row_start_and_its_neighbours() {
    let gap = crate::ui::style::toolbar_metrics::DOCK_GAP;
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Top, 0, 0.0));
    layout.show("b", docked(Side::Top, 0, 600.0));
    let ctx = ctx(&len);
    let offset = |x: f32| match drop_target(&layout, "x", &ctx, Point::new(x, 110.0), false) {
        DropTarget::Row { offset, .. } => offset,
        other => panic!("{other:?}"),
    };
    // Grab is 5 px in: the pointer at x drops the toolbar at x - 5.
    assert_eq!(offset(205.0 + gap + 5.0), 200.0 + gap, "after a");
    assert_eq!(offset(400.0 - gap + 4.0), 400.0 - gap, "before b");
    assert_eq!(offset(300.0), 295.0, "free");
    let mut alone = ToolbarLayout::default();
    alone.show("a", docked(Side::Top, 0, 500.0));
    assert!(matches!(
        drop_target(&alone, "x", &ctx, Point::new(11.0, 110.0), false),
        DropTarget::Row { offset, .. } if offset == 0.0
    ));
}

/// A toolbar dragged out of the only left row: the band keeps its depth
/// while the drag lasts, so dropping it back where it was docks it again.
#[test]
fn a_band_keeps_its_rows_while_a_toolbar_is_dragged_away() {
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Left, 0, 0.0));
    layout.show("b", docked(Side::Left, 1, 0.0));
    let held = rows_per_side(&layout, area(), THICK, &len);
    assert_eq!(held[Side::Left.index()], 2);
    let mut ctx = ctx(&len);
    // In b's row, which collapses once b is taken out.
    let point = Point::new(THICK * 1.5 + tm_margin(), 300.0);
    assert!(matches!(
        drop_target(&layout, "b", &ctx, point, false),
        DropTarget::Float(_)
    ));
    ctx.held = held;
    assert!(
        matches!(
            drop_target(&layout, "b", &ctx, point, false),
            DropTarget::NewRow {
                side: Side::Left,
                row: 1,
                ..
            }
        ),
        "the held row takes it back"
    );
}

/// Past the drop margin of a one-row band, inside a held second row.
fn tm_margin() -> f32 {
    crate::ui::style::toolbar_metrics::DROP_MARGIN
}

#[test]
fn ctrl_or_a_lock_keeps_it_floating() {
    let layout = ToolbarLayout::default();
    let target = drop_target(&layout, "x", &ctx(&len), Point::new(300.0, 110.0), true);
    assert!(matches!(target, DropTarget::Float(_)));
}

#[test]
fn floating_toolbars_stack_and_keep_their_shape() {
    let mut layout = ToolbarLayout::default();
    layout.show(
        "a",
        Placement::Floating {
            x: 1.0,
            y: 2.0,
            cols: 3,
        },
    );
    layout.show(
        "b",
        Placement::Floating {
            x: 5.0,
            y: 5.0,
            cols: 0,
        },
    );
    assert_eq!(layout.z, ["a", "b"]);
    layout.raise("a");
    assert_eq!(layout.z, ["b", "a"]);
    layout.apply_drop("a", DropTarget::Float(Point::new(10.0, 20.0)));
    assert_eq!(
        layout.placement("a"),
        Some(Placement::Floating {
            x: 10.0,
            y: 20.0,
            cols: 3
        })
    );
    layout.apply_drop(
        "a",
        DropTarget::Row {
            side: Side::Top,
            row: 0,
            offset: 0.0,
        },
    );
    assert_eq!(layout.z, ["b"]);
    assert!(layout.hide("b"));
    assert!(!layout.hide("b"));
}

fn cells(pattern: &str) -> Vec<Cell> {
    pattern
        .chars()
        .map(|c| Cell {
            len: if c == '|' { 7.0 } else { 22.0 },
            separator: c == '|',
        })
        .collect()
}

#[test]
fn reflow_breaks_lines_and_drops_separators_at_the_breaks() {
    let items = cells("ab|cd|ef");
    assert_eq!(reflow(&items, 0), [vec![0, 1, 2, 3, 4, 5, 6, 7]]);
    assert_eq!(reflow(&items, 2), [vec![0, 1], vec![3, 4], vec![6, 7]]);
    assert_eq!(reflow(&items, 3), [vec![0, 1, 2, 3], vec![4, 5, 6, 7]]);
    assert_eq!(reflow(&items, 1).len(), 6);
    let lines = reflow(&items, 3);
    assert_eq!(lines_size(&items, &lines, 26.0), Size::new(73.0, 52.0));
    assert_eq!(cols_for_width(&items, 75.0), 3);
    assert_eq!(cols_for_width(&items, 10.0), 1);
    assert_eq!(cols_for_rows(&items, 2), 3);
    assert_eq!(cols_for_rows(&items, 0), 6);
}

#[test]
fn a_floating_toolbar_stays_on_screen() {
    let window = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    let size = Size::new(200.0, 30.0);
    assert_eq!(
        clamp_floating(Point::new(900.0, -50.0), size, window),
        Point::new(600.0, 0.0)
    );
    assert_eq!(
        clamp_floating(Point::new(50.0, 60.0), size, window),
        Point::new(50.0, 60.0)
    );
    // Wider than the window: some of it stays.
    let wide = Size::new(1000.0, 30.0);
    let at = clamp_floating(Point::new(700.0, 10.0), wide, window);
    assert!(at.x <= 800.0 - 800.0_f32.min(1000.0), "{at:?}");
}

#[test]
fn a_workspace_seeds_its_layout() {
    let workspace = Workspace {
        toolbars: vec![
            WorkspaceToolbar {
                alias: "TB_Draw".into(),
                pos: ToolbarPos::Left,
                row: 3,
                offset: 0.0,
                ..WorkspaceToolbar::default()
            },
            WorkspaceToolbar {
                alias: "TB_Zoom".into(),
                pos: ToolbarPos::Floating,
                x: 40.0,
                y: 50.0,
                ..WorkspaceToolbar::default()
            },
        ],
        ..Workspace::default()
    };
    let layout = ToolbarLayout::seed(&workspace);
    assert_eq!(
        layout.placement("TB_DRAW"),
        Some(docked(Side::Left, 0, 0.0))
    );
    assert_eq!(
        layout.placement("TB_Zoom"),
        Some(Placement::Floating {
            x: 40.0,
            y: 50.0,
            cols: 0
        })
    );
    let classic = ToolbarLayout::seed(main_cui().workspace("classic").expect("classic"));
    assert_eq!(classic.shown.len(), 6);
}

#[test]
fn a_layout_round_trips_through_json() {
    let mut layout = ToolbarLayout::default();
    layout.show("a", docked(Side::Bottom, 0, 12.0));
    layout.show(
        "b",
        Placement::Floating {
            x: 1.0,
            y: 2.0,
            cols: 4,
        },
    );
    let json = serde_json::to_string(&layout).unwrap();
    assert_eq!(
        serde_json::from_str::<ToolbarLayout>(&json).unwrap(),
        layout
    );
}

#[test]
fn floating_toolbars_snap_edge_to_edge() {
    let other = Rectangle::new(Point::new(100.0, 100.0), Size::new(200.0, 30.0));
    let size = Size::new(150.0, 30.0);
    // Just right of it, a little lower: against its right edge, lined up.
    assert_eq!(
        snap_floating(Point::new(305.0, 104.0), size, &[other]),
        Point::new(300.0, 100.0)
    );
    // Just under it: against its bottom, lined up on the left.
    assert_eq!(
        snap_floating(Point::new(103.0, 133.0), size, &[other]),
        Point::new(100.0, 130.0)
    );
    // Far away: where it was put.
    assert_eq!(
        snap_floating(Point::new(500.0, 400.0), size, &[other]),
        Point::new(500.0, 400.0)
    );
}

#[test]
fn reshaping_a_floating_toolbar_reflows_its_buttons() {
    use super::floating::{frame_extra, frame_size, resized_cols};
    use super::Edge;
    use crate::ui::cui::ButtonSize;
    use crate::ui::style::toolbar_metrics as tm;
    let draw = main_cui().toolbar("TB_Draw").expect("TB_Draw");
    let size = ButtonSize::Small;
    let one_line = frame_size(draw, size, 0);
    let button = tm::button(size);
    assert_eq!(one_line.height, button + frame_extra().height);
    let bounds = Rectangle::new(Point::new(10.0, 10.0), one_line);
    // Dragging the bottom edge down to about three lines.
    let cols = resized_cols(
        draw,
        size,
        Edge::Bottom,
        bounds,
        Point::new(0.0, 10.0 + 3.0 * button),
    );
    let three = frame_size(draw, size, cols);
    assert_eq!(
        three.height,
        3.0 * button + frame_extra().height,
        "cols {cols}"
    );
    // Dragging the right edge to the width of four buttons.
    let width = 10.0 + frame_extra().width + 4.0 * button + 1.0;
    let cols = resized_cols(draw, size, Edge::Right, bounds, Point::new(width, 0.0));
    assert!(frame_size(draw, size, cols).width <= width - 10.0 + 0.5);
    // A toolbar with a control keeps one line.
    let layers = main_cui().toolbar("TB_Layers").expect("TB_Layers");
    assert_eq!(frame_size(layers, size, 1), frame_size(layers, size, 0));
}

mod flyouts {
    use std::collections::BTreeMap;
    use std::time::Duration;

    use super::super::button::flyout_face;
    use super::super::{FlyoutFace, FlyoutKey, ToolbarsUi};
    use crate::ui::cui::{main_cui, Flyout, ToolbarItem};

    fn circle_flyout() -> Flyout {
        main_cui()
            .toolbar("TB_Draw")
            .unwrap()
            .items
            .iter()
            .find_map(|item| match item {
                ToolbarItem::Flyout(f) if f.target == "TB_FlyCircle" => Some(f.clone()),
                _ => None,
            })
            .expect("Draw has a Circle flyout")
    }

    #[test]
    fn the_face_is_the_last_tool_picked_else_the_first() {
        let flyout = circle_flyout();
        let mut last = BTreeMap::new();
        assert_eq!(
            crate::ui::cui::xml::macro_command(
                &flyout_face(main_cui(), &flyout, &last).unwrap().command
            )
            .unwrap(),
            "CIRCLE"
        );
        last.insert(flyout.id.clone(), "TB_FlyCircle.circle_ttr".to_string());
        assert_eq!(
            crate::ui::cui::xml::macro_command(
                &flyout_face(main_cui(), &flyout, &last).unwrap().command
            )
            .unwrap(),
            "CIRCLE_TTR"
        );
        // A tool no longer there: the first again.
        last.insert(flyout.id.clone(), "gone".to_string());
        assert_eq!(
            crate::ui::cui::xml::macro_command(
                &flyout_face(main_cui(), &flyout, &last).unwrap().command
            )
            .unwrap(),
            "CIRCLE"
        );
    }

    #[test]
    fn a_short_press_runs_the_face_and_a_long_one_opens_the_list() {
        let key = FlyoutKey {
            toolbar: "TB_Draw".into(),
            flyout: "TB_Draw.fly-circle".into(),
        };
        let face = FlyoutFace {
            id: "x".into(),
            command: "CIRCLE".into(),
        };
        let start = iced::time::Instant::now();
        let mut ui = ToolbarsUi::default();
        ui.flyout_press(key.clone(), face.clone(), start);
        ui.flyout_tick(start + Duration::from_millis(100));
        assert!(ui.open_flyout.is_none());
        assert_eq!(ui.flyout_release(), Some(face.clone()));

        ui.flyout_press(key.clone(), face.clone(), start);
        ui.flyout_tick(start + Duration::from_millis(400));
        assert_eq!(ui.open_flyout, Some(key.clone()));
        // Let go after it opened: nothing runs.
        assert_eq!(ui.flyout_release(), None);

        // Pressed, then the pointer moves off: no list opens later.
        ui.open_flyout = None;
        ui.flyout_press(key, face, start);
        ui.flyout_leave();
        ui.flyout_tick(start + Duration::from_millis(400));
        assert!(ui.open_flyout.is_none());
        assert!(ui.hold.is_none());
    }
}

mod right_click_menu {
    use super::super::menu::{groups, items, MenuState, SUB_TOOLBARS, SUB_WORKSPACES};
    use super::super::{locked, Placement, Side, ToolbarLayout};
    use crate::ui::cui::{main_cui, ButtonSize, CuiFile, Toolbar};
    use crate::ui::kit::menu::{Item, Mark};

    #[test]
    fn the_list_ticks_the_shown_toolbars_and_groups_partials() {
        let mut cui = main_cui().clone();
        cui.toolbars.push(Toolbar {
            alias: "ET:Blocks".into(),
            title: "Blocks".into(),
            ..Toolbar::default()
        });
        let groups = groups(&cui, &["ET".to_string()]);
        assert_eq!(groups.len(), 2);
        assert_eq!(
            groups[1].1,
            [("ET:Blocks".to_string(), "Blocks".to_string())]
        );
        // A flyout's toolbar is listed like any other.
        assert!(groups[0]
            .1
            .iter()
            .any(|(alias, _)| alias.starts_with("TB_Fly")));

        let mut layout = ToolbarLayout::default();
        layout.show(
            "TB_Draw",
            Placement::Docked {
                side: Side::Left,
                row: 0,
                offset: 0.0,
            },
        );
        let state = MenuState {
            panels: vec![(
                "Properties".into(),
                crate::ui::dock::PanelId::Properties,
                true,
            )],
            workspaces: ["Ribbon", "Classic"]
                .into_iter()
                .map(|name| crate::ui::cui::SwitchItem {
                    name: name.into(),
                    title: crate::ui::cui::workspace_title(name),
                    description: String::new(),
                })
                .collect(),
            workspace: "Classic".into(),
            menu_bar: true,
            status_bar: false,
            size: ButtonSize::Large,
            lockui: 1,
        };
        let menu = items(
            groups,
            &layout,
            &state,
            Some("draw".into()),
            &[SUB_TOOLBARS, 0],
            100,
        );
        let labels: Vec<String> = menu
            .iter()
            .filter_map(|item| match item {
                Item::Action { label, .. } | Item::Submenu { label, .. } => Some(label.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            labels,
            [
                "Panels",
                "Toolbars",
                "Toolbar size",
                "Workspaces",
                "Menu Bar",
                "Status Bar",
                "Clean Screen",
                "Customize…"
            ]
        );
        let Item::Submenu {
            items: rows, open, ..
        } = &menu[SUB_TOOLBARS]
        else {
            panic!("the Toolbars submenu");
        };
        assert!(open);
        // A submenu per group (bundles in it), then the locks: all rows.
        fn flat(items: &[Item]) -> Vec<&Item> {
            items
                .iter()
                .flat_map(|row| match row {
                    Item::Submenu { items, .. } => flat(items),
                    row => vec![row],
                })
                .collect()
        }
        let rows = flat(rows);
        let ticked: Vec<&str> = rows
            .iter()
            .copied()
            .filter_map(|row| match row {
                Item::Action {
                    mark: Mark::Check(true),
                    label,
                    ..
                } => Some(label.as_str()),
                _ => None,
            })
            .collect();
        // Draw, and the docked lock (LOCKUI 1).
        assert_eq!(ticked, ["Draw", "Docked toolbars"]);
        // Every toolbar is listed: the partial group's in its submenu.
        let Item::Submenu { items: menus, .. } = &menu[SUB_TOOLBARS] else {
            panic!("the Toolbars submenu");
        };
        assert!(menus
            .iter()
            .any(|row| matches!(row, Item::Submenu { label, .. } if label == "ET")));
        assert!(rows
            .iter()
            .any(|row| matches!(row, Item::Action { label, .. } if label == "Blocks")));
        let workspace_ticks: Vec<bool> = match &menu[SUB_WORKSPACES] {
            Item::Submenu { items, .. } => items
                .iter()
                .map(|row| {
                    matches!(
                        row,
                        Item::Action {
                            mark: Mark::Radio(true),
                            ..
                        }
                    )
                })
                .collect(),
            _ => panic!("Workspaces"),
        };
        assert_eq!(workspace_ticks, [false, true]);
        assert!(menu.iter().any(|item| matches!(
            item,
            Item::Action { label, mark: Mark::Check(false), .. } if label == "Status Bar"
        )));
        assert!(!menu.iter().any(|item| matches!(
            item,
            Item::Action { label, .. } if label.contains("Dark")
        )));
    }

    #[test]
    fn lockui_bits_lock_docked_and_floating_toolbars() {
        assert!(locked(1, true, false));
        assert!(!locked(1, false, false));
        assert!(locked(4, false, false));
        assert!(locked(5, true, false) && locked(5, false, false));
        // Ctrl overrides, a negative value suspends.
        assert!(!locked(5, true, true));
        assert!(!locked(-5, true, false));
        assert!(!locked(2, true, false));
        let _ = CuiFile::default();
    }
}

/// A floating toolbar the customization file gives no place floats over the
/// drawing area, not on the title bar; a second one steps aside.
#[test]
fn an_unplaced_floating_toolbar_floats_over_the_drawing() {
    let unplaced = |alias: &str| WorkspaceToolbar {
        alias: alias.into(),
        display: true,
        pos: ToolbarPos::Floating,
        row: 0,
        offset: 0.0,
        x: 0.0,
        y: 0.0,
    };
    let workspace = Workspace {
        toolbars: vec![unplaced("TB_Dimension"), unplaced("TB_Zoom")],
        ..Default::default()
    };
    let layout = ToolbarLayout::seed(&workspace);
    let (x0, y0) = UNPLACED;
    assert_eq!(
        layout.placement("TB_Dimension"),
        Some(Placement::Floating {
            x: x0,
            y: y0,
            cols: 0
        })
    );
    assert_eq!(
        layout.placement("TB_Zoom"),
        Some(Placement::Floating {
            x: x0 + UNPLACED_STEP,
            y: y0 + UNPLACED_STEP,
            cols: 0
        })
    );
    // A place of its own is kept.
    assert_eq!(
        layout.floating_at(300.0, 200.0),
        Placement::Floating {
            x: 300.0,
            y: 200.0,
            cols: 0
        }
    );
}

/// Down a side a control is one button long: the side bands measure each
/// toolbar as they draw it, so two toolbars of controls share a row there.
#[test]
fn a_side_band_measures_toolbars_down_the_side() {
    // "wide" is 500 px across but only 60 px down a side.
    let len = |alias: &str, side: Side| match (alias, side.horizontal()) {
        ("wide" | "wide2", true) => 500.0,
        ("wide" | "wide2", false) => 60.0,
        _ => 200.0,
    };
    let mut layout = ToolbarLayout::default();
    layout.show("wide", docked(Side::Left, 0, 0.0));
    layout.show("wide2", docked(Side::Left, 0, 100.0));
    // Measured across, 500 + 500 would wrap the 600 px band into two rows.
    assert_eq!(
        rows_per_side(&layout, area(), THICK, &len)[Side::Left.index()],
        1
    );
}

/// Dragged along its row, a toolbar pushes the one it runs into, to the
/// end and to the start alike, and passes it once its middle is past.
#[test]
fn a_dragged_toolbar_pushes_its_neighbours_either_way() {
    let gap = crate::ui::style::toolbar_metrics::DOCK_GAP;
    let row = |a: f32, b: f32| {
        let mut layout = ToolbarLayout::default();
        layout.show("a", docked(Side::Top, 0, a));
        layout.show("b", docked(Side::Top, 0, b));
        layout
    };
    let drag = |mut layout: ToolbarLayout, alias: &str, to: f32| {
        layout.place(alias, docked(Side::Top, 0, to));
        layout.make_way(alias, 1000.0, &len);
        (layout.placement("a"), layout.placement("b"))
    };
    // a to the right into b: b moves on.
    assert_eq!(
        drag(row(100.0, 400.0), "a", 300.0),
        (
            Some(docked(Side::Top, 0, 300.0)),
            Some(docked(Side::Top, 0, 500.0 + gap))
        )
    );
    // b to the left into a: a moves back.
    assert_eq!(
        drag(row(100.0, 400.0), "b", 250.0),
        (
            Some(docked(Side::Top, 0, 50.0 - gap)),
            Some(docked(Side::Top, 0, 250.0))
        )
    );
    // a pushed to the row's start stops b.
    assert_eq!(
        drag(row(100.0, 400.0), "b", 150.0).1,
        Some(docked(Side::Top, 0, 200.0 + gap))
    );
    // b's middle past a's: a goes after it.
    assert_eq!(
        drag(row(100.0, 400.0), "b", 50.0),
        (
            Some(docked(Side::Top, 0, 250.0 + gap)),
            Some(docked(Side::Top, 0, 50.0))
        )
    );
    // b pushed to the row's end stops a.
    assert_eq!(
        drag(row(100.0, 800.0), "a", 700.0).0,
        Some(docked(Side::Top, 0, 600.0 - gap))
    );
}

/// The top of the left band, within the top band's drop margin, still
/// takes a toolbar into the left band.
#[test]
fn the_top_of_a_side_band_is_not_taken_by_the_top_band() {
    let mut layout = ToolbarLayout::default();
    layout.show("t", docked(Side::Top, 0, 0.0));
    layout.show("v", docked(Side::Left, 0, 0.0));
    let mut ctx = ctx(&len);
    ctx.held = rows_per_side(&layout, area(), THICK, &len);
    // The left band starts under the top row, at y 126.
    let target = drop_target(
        &layout,
        "v",
        &ctx,
        Point::new(10.0, 100.0 + THICK + 4.0),
        false,
    );
    assert!(
        matches!(
            target,
            DropTarget::Row { side: Side::Left, row: 0, offset }
                | DropTarget::NewRow { side: Side::Left, row: 0, offset } if offset == 0.0
        ),
        "{target:?}"
    );
    // Over the top band itself it is the top band's.
    assert!(matches!(
        drop_target(&layout, "v", &ctx, Point::new(10.0, 110.0), false),
        DropTarget::Row {
            side: Side::Top,
            ..
        }
    ));
}
