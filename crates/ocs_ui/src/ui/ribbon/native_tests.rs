use super::*;
use crate::modules::panel_extras::{for_panel, panel_key};

fn intern(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn lists(list: Vec<(&'static str, &'static str)>) -> &'static [(&'static str, &'static str)] {
    Box::leak(list.into_boxed_slice())
}

use super::{print_extras as extras, print_group as group, print_item};

/// Every panel of every tab that comes with OCS, with its slide-out and
/// launcher, turns into a CUI panel and back into the very same panel:
/// the ribbon draws it with its own code, exactly as before.
#[test]
fn every_shipped_panel_comes_back_from_the_cui_unchanged() {
    let mut checked = 0;
    for module in crate::modules::registry::all_modules() {
        let id = module.id();
        for shipped in module.ribbon_groups() {
            let key = panel_key(id, shipped.title);
            let shipped_extras = for_panel(&key);
            let panel = to_panel(shipped, &key, &key, shipped_extras);
            let native = to_native(&panel, id, &intern, &lists)
                .unwrap_or_else(|| panic!("{key} is not in the ribbon's own shape"));
            assert_eq!(group(&native.group), group(shipped), "{key}");
            assert_eq!(
                extras(native.extras.as_ref()),
                extras(shipped_extras),
                "{key}"
            );
            assert_eq!(
                native.trail,
                trail_for(&key).into_iter().collect::<Vec<_>>()
            );
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} panels");
}

/// Every picture of the shipped ribbon has a name the CUI can keep.
#[test]
fn every_shipped_picture_has_a_name() {
    let mut unnamed = Vec::new();
    let mut note = |what: &str, i: &IconKind| {
        if let IconKind::Svg(bytes) = i {
            if crate::ui::icons::builtin_icon_name(bytes).is_none() {
                unnamed.push(what.to_string());
            }
        }
    };
    for module in crate::modules::registry::all_modules() {
        for g in module.ribbon_groups() {
            for it in &g.tools {
                let text = print_item(it);
                match it {
                    RibbonItem::Dropdown { icon, items, .. }
                    | RibbonItem::LabeledDropdown { icon, items, .. }
                    | RibbonItem::LargeDropdown { icon, items, .. } => {
                        note(&text, icon);
                        for (c, _, i) in items {
                            note(c, i);
                        }
                    }
                    _ => {}
                }
                if text.contains("UNNAMED") {
                    note(
                        &format!("{}/{}: {text}", module.id(), g.title),
                        &IconKind::Svg(b""),
                    );
                }
            }
        }
    }
    for e in crate::modules::panel_extras::all() {
        for t in e.tools() {
            note(t.tool.id, &t.tool.icon);
        }
    }
    assert!(unnamed.is_empty(), "{unnamed:#?}");
}

/// A panel reshaped beyond what the ribbon draws itself (two rows, a
/// separator) is no native panel: it is drawn as one of the user's.
#[test]
fn a_reshaped_panel_is_drawn_as_the_users() {
    let module = crate::modules::registry::all_modules()
        .into_iter()
        .find(|m| m.id() == "draw")
        .expect("Draw");
    let shipped = &module.ribbon_groups()[0];
    let key = panel_key("draw", shipped.title);
    let mut panel = to_panel(shipped, "p", &key, for_panel(&key));
    assert!(to_native(&panel, "draw", &intern, &lists).is_some());
    panel.rows[0].items.push(PanelItem::Separator);
    assert!(to_native(&panel, "draw", &intern, &lists).is_none());
}

/// The tabs that come with OCS, as modules: all but Layout, which has no
/// tab (its tools are the side toolbar).
fn tab_modules() -> Vec<Box<dyn crate::modules::CadModule>> {
    crate::modules::registry::all_modules()
        .into_iter()
        .filter(|module| module.id() != "layout")
        .collect()
}

/// The tabs shown for a state, not on the tab row.
const CONTEXTUAL: [&str; 3] = ["text_editor", "table_cell", "block_editor"];

/// The tree title of tab `id` labelled `label`: the label, with
/// "Contextual" in front for a tab shown for a state; empty when it is
/// the label.
fn tab_tree_name(id: &str, label: &str) -> String {
    if CONTEXTUAL.contains(&id) {
        format!("Contextual {label}")
    } else {
        String::new()
    }
}

/// The tree title of panel `label` on tab `tab`: the tab's label and its
/// own, unless its label already starts with the tab's; empty when it is
/// the label.
fn panel_tree_name(tab: &str, label: &str) -> String {
    if label.starts_with(tab) {
        String::new()
    } else {
        format!("{tab} {label}")
    }
}

/// Writes the ribbon of `assets/cui/main.cui` from the tabs in code: run
/// once with `--ignored`, then `main.cui` is the ribbon's source.
#[test]
#[ignore = "writes assets/cui/main.cui"]
fn write_main_cui_ribbon() {
    use crate::ui::cui::command::{id_for, CommandDef};
    use crate::ui::cui::ribbon::{ContextRule, RibbonTabDef, TabRule};
    use crate::ui::cui::{xml, Toolbox, MAIN_CUI};
    let mut file = xml::read(MAIN_CUI).expect("main.cui reads");
    let generated = |alias: &str| {
        tab_modules()
            .iter()
            .any(|m| tab_alias(m.id()).eq_ignore_ascii_case(alias))
    };
    file.ribbon_tabs.retain(|tab| !generated(&tab.alias));
    file.ribbon_panels.retain(|panel| {
        !panel.alias.starts_with("rp") || {
            !tab_modules()
                .iter()
                .any(|m| panel.alias.starts_with(&format!("rp{}", pascal(m.id()))))
        }
    });
    let mut tabs = Vec::new();
    let mut panels = Vec::new();
    let mut groups = Vec::new();
    for module in tab_modules() {
        let id = module.id();
        let mut tab = RibbonTabDef {
            alias: tab_alias(id),
            title: module.title().to_string(),
            tree_name: tab_tree_name(id, module.title()),
            ..RibbonTabDef::default()
        };
        for group in module.ribbon_groups() {
            let key = panel_key(id, group.title);
            let alias = panel_alias(id, group.title);
            assert!(
                !panels.iter().any(|p: &RibbonPanelDef| p.alias == alias),
                "{alias} twice"
            );
            let mut panel = to_panel(group, &alias, &key, for_panel(&key));
            panel.tree_name = panel_tree_name(module.title(), group.title);
            panels.push(panel);
            groups.push(module.title().to_string());
            tab.panels.push(alias);
        }
        tabs.push(tab);
    }
    // Each tool refers to a command of the list: one with exactly its
    // command line and picture, else a new one filed under its tab.
    let mut commands = std::mem::take(&mut file.commands);
    for (panel, toolbox) in panels.iter_mut().zip(&groups) {
        let mut one = crate::ui::cui::CuiFile {
            ribbon_panels: vec![std::mem::take(panel)],
            ..Default::default()
        };
        crate::ui::cui::command::for_each_tool(&mut one, &mut |tool| {
            let found = commands
                .iter()
                .find(|c| c.macro_ == tool.command && c.small == tool.small);
            let command = match found {
                Some(c) => c.clone(),
                None => {
                    let id = id_for(&tool.command, |id| {
                        commands.iter().any(|c| c.id.eq_ignore_ascii_case(id))
                    });
                    let made = CommandDef {
                        id: id.clone(),
                        name: tool.title.clone(),
                        macro_: tool.command.clone(),
                        small: tool.small.clone(),
                        group: toolbox.clone(),
                        ..CommandDef::default()
                    };
                    commands.push(made.clone());
                    match file.toolboxes.iter_mut().find(|t| t.name == *toolbox) {
                        Some(t) => t.order.push(id),
                        None => file.toolboxes.push(Toolbox {
                            name: toolbox.clone(),
                            order: vec![id],
                            ..Toolbox::default()
                        }),
                    }
                    made
                }
            };
            tool.cmd = command.id.clone();
            if tool.label == command.name {
                tool.label.clear();
            }
            tool.title.clear();
            tool.command.clear();
            tool.small = None;
        });
        *panel = one.ribbon_panels.remove(0);
    }
    file.commands = commands;
    let my_tools = std::mem::take(&mut file.ribbon_tabs);
    tabs.extend(my_tools);
    file.ribbon_tabs = tabs;
    panels.append(&mut file.ribbon_panels);
    file.ribbon_panels = panels;
    file.tab_rules = [
        (ContextRule::TextEdit, "text_editor"),
        (ContextRule::TableCell, "table_cell"),
        (ContextRule::BlockEdit, "block_editor"),
    ]
    .into_iter()
    .map(|(rule, module)| TabRule {
        rule,
        tabs: vec![tab_alias(module)],
    })
    .collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/cui/main.cui");
    std::fs::write(&path, xml::write(&file)).expect("main.cui written");
}

/// Every shipped tab and panel has its own title in the tree, and a
/// panel's title ends with the label the ribbon shows.
#[test]
fn shipped_tabs_and_panels_have_their_own_titles() {
    let main = crate::ui::cui::main_cui();
    let mut seen = std::collections::HashSet::new();
    for panel in &main.ribbon_panels {
        assert!(
            seen.insert(panel.tree_title()),
            "{} twice",
            panel.tree_title()
        );
        assert!(
            panel.tree_title().ends_with(panel.title.as_str()),
            "{}",
            panel.alias
        );
    }
    let mut seen = std::collections::HashSet::new();
    for tab in &main.ribbon_tabs {
        assert!(seen.insert(tab.tree_title()), "{} twice", tab.tree_title());
    }
    let editor = main
        .ribbon_tab(&tab_alias("text_editor"))
        .expect("text editor");
    assert!(editor.tree_title().starts_with("Contextual "));
}

/// The ribbon `main.cui` holds is the ribbon in code, panel for panel:
/// read from the file, each panel turns into the very same one.
#[test]
fn main_cui_holds_the_ribbon_of_the_code() {
    let main = crate::ui::cui::main_cui();
    for module in tab_modules() {
        let id = module.id();
        let tab = main
            .ribbon_tab(&tab_alias(id))
            .unwrap_or_else(|| panic!("no tab for {id}"));
        assert_eq!(tab_module(&tab.alias).as_deref(), Some(id));
        assert_eq!(tab.title, module.title());
        assert_eq!(tab.panels.len(), module.ribbon_groups().len(), "{id}");
        for (shipped, alias) in module.ribbon_groups().iter().zip(&tab.panels) {
            let key = panel_key(id, shipped.title);
            let panel = main
                .ribbon_panel(alias)
                .unwrap_or_else(|| panic!("no panel {alias}"));
            let native = to_native(panel, id, &intern, &lists)
                .unwrap_or_else(|| panic!("{key} is not in the ribbon's own shape"));
            assert_eq!(group(&native.group), group(shipped), "{key}");
            assert_eq!(
                extras(native.extras.as_ref()),
                extras(for_panel(&key)),
                "{key}"
            );
        }
    }
}

/// The ribbon reads its tabs from `main.cui` and draws every one with its
/// own code, as before: no panel falls back to the user's drawing.
#[test]
fn the_ribbon_reads_its_tabs_from_main_cui() {
    let main = crate::ui::cui::main_cui();
    let mut ribbon = crate::ui::ribbon::Ribbon::new();
    ribbon.set_user_ribbon(&main.ribbon_tabs, &main.ribbon_panels, |_| true);
    assert!(ribbon.user_built.is_empty(), "drawn as the user's");
    for code in crate::modules::registry::all_modules() {
        let module = ribbon
            .modules
            .iter()
            .find(|m| m.id() == code.id())
            .expect("tab on the ribbon");
        let read: Vec<_> = module.ribbon_groups().iter().map(group).collect();
        let shipped: Vec<_> = code.ribbon_groups().iter().map(group).collect();
        assert_eq!(read, shipped, "{}", code.id());
    }
    // Read again (the customization changed), nothing doubles.
    let count = ribbon.modules.len();
    ribbon.set_user_ribbon(&main.ribbon_tabs, &main.ribbon_panels, |_| true);
    assert_eq!(ribbon.modules.len(), count);
}

/// A shipped panel the user changed draws as the user's panel, on its own
/// tab and in its own place; the others stay the ribbon's.
#[test]
fn a_changed_shipped_panel_draws_as_the_users_in_its_place() {
    let main = crate::ui::cui::main_cui();
    let mut panels = main.ribbon_panels.clone();
    let alias = panel_alias("draw", "Modify");
    let modify = panels
        .iter_mut()
        .find(|p| p.alias == alias)
        .expect("Modify");
    // Fewer buttons (the first column only): still a panel the ribbon's
    // code draws.
    modify.rows[0].items.truncate(1);
    let mut ribbon = crate::ui::ribbon::Ribbon::new();
    ribbon.set_user_ribbon(&main.ribbon_tabs, &panels, |_| true);
    assert!(ribbon.user_built.is_empty());
    let draw = ribbon
        .modules
        .iter()
        .find(|m| m.id() == "draw")
        .expect("Draw");
    let modify = draw
        .ribbon_groups()
        .iter()
        .find(|g| g.title == "Modify")
        .expect("Modify");
    assert_eq!(modify.tools.len(), 3);
    // A separator the code has no place for: drawn as the user's.
    panels
        .iter_mut()
        .find(|p| p.alias == alias)
        .expect("Modify")
        .rows[0]
        .items
        .push(crate::ui::cui::ribbon::PanelItem::Separator);
    ribbon.set_user_ribbon(&main.ribbon_tabs, &panels, |_| true);
    assert_eq!(ribbon.user_built.len(), 1);
    assert_eq!(ribbon.user_built[0].0, "draw");
    let draw = ribbon
        .modules
        .iter()
        .find(|m| m.id() == "draw")
        .expect("Draw");
    let titles: Vec<_> = draw.ribbon_groups().iter().map(|g| g.title).collect();
    let code: Vec<_> = crate::modules::registry::all_modules()[0]
        .ribbon_groups()
        .iter()
        .map(|g| g.title)
        .collect();
    assert_eq!(titles, code);
    assert!(ribbon.user_layout("draw", "Modify").is_some());
}

/// The states show the tabs their rules name: a tab of the user's put on
/// the block editor's shows only while a block is open, and the Block
/// Editor tab, taken off, shows all the time.
#[test]
fn a_state_shows_the_tabs_its_rule_names() {
    use crate::ui::cui::ribbon::{ContextRule, RibbonTabDef, TabRule};
    let main = crate::ui::cui::main_cui();
    let mut tabs = main.ribbon_tabs.clone();
    tabs.push(RibbonTabDef {
        alias: "rtMine".into(),
        title: "Mine".into(),
        panels: vec![panel_alias("draw", "Draw")],
        ..RibbonTabDef::default()
    });
    let mut ribbon = crate::ui::ribbon::Ribbon::new();
    ribbon.set_user_ribbon(&tabs, &main.ribbon_panels, |_| true);
    ribbon.set_context_rules(&[TabRule {
        rule: ContextRule::BlockEdit,
        tabs: vec!["rtMine".into()],
    }]);
    assert!(!ribbon.tab_state("user:rtMine").1);
    assert!(ribbon.tab_state("block_editor").1);
    ribbon.set_block_editing(true);
    assert_eq!(ribbon.tab_state("user:rtMine"), ("user:rtMine", true));
    ribbon.set_block_editing(false);
    assert!(!ribbon.tab_state("user:rtMine").1);
    // No rules at all: the states show the tabs that come with OCS.
    ribbon.set_context_rules(&[]);
    assert!(!ribbon.tab_state("block_editor").1);
    assert!(ribbon.tab_state("user:rtMine").1);
}

/// Small buttons stack three to a column, as on the ribbon: Surface › Edit
/// is Fillet and Trim, then a column of three and one of two.
#[test]
fn small_buttons_are_written_as_columns_of_three() {
    use crate::ui::cui::ribbon::PanelItem;
    let panel = crate::ui::cui::main_cui()
        .ribbon_panel(&panel_alias("surface", "Edit"))
        .expect("Surface › Edit");
    let shape: Vec<usize> = panel.rows[0]
        .items
        .iter()
        .map(|item| match item {
            PanelItem::SubPanel(rows) => {
                assert!(rows.iter().all(|r| r.items.len() == 1));
                rows.len()
            }
            _ => 0,
        })
        .collect();
    assert_eq!(shape, vec![0, 0, 3, 2]);
}
