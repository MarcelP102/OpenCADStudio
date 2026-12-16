use super::*;
use super::super::extras::panel_key;

fn intern(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn lists(list: Vec<(&'static str, &'static str)>) -> &'static [(&'static str, &'static str)] {
    Box::leak(list.into_boxed_slice())
}

use super::{print_extras as extras, print_group as group};

/// The panels of the tabs that come with OCS, read from `main.cui`: tab
/// module and panel, in the ribbon's order.
fn shipped_panels() -> Vec<(String, &'static RibbonPanelDef)> {
    let main = crate::ui::cui::main_cui();
    let mut out = Vec::new();
    for tab in &main.ribbon_tabs {
        let Some(module) = tab_module(&tab.alias) else {
            continue;
        };
        for alias in &tab.panels {
            if let Some(panel) = main.ribbon_panel(alias) {
                out.push((module.clone(), panel));
            }
        }
    }
    out
}

/// Every panel of every tab that comes with OCS, with its slide-out and
/// launcher, is in the ribbon's own shape, and turns into a CUI panel and
/// back into the very same panel: a duplicate draws as the shipped one.
#[test]
fn every_shipped_panel_comes_back_from_the_cui_unchanged() {
    let mut checked = 0;
    for (module, panel) in shipped_panels() {
        let native = to_native(panel, &module, &intern, &lists)
            .unwrap_or_else(|| panic!("{} is not in the ribbon's own shape", panel.alias));
        let key = panel_key(&module, native.group.title);
        let again = to_panel(&native.group, &key, &key, native.extras.as_ref());
        let back = to_native(&again, &module, &intern, &lists)
            .unwrap_or_else(|| panic!("{key} does not come back"));
        assert_eq!(group(&back.group), group(&native.group), "{key}");
        assert_eq!(
            extras(back.extras.as_ref()),
            extras(native.extras.as_ref()),
            "{key}"
        );
        assert_eq!(back.trail, trail_for(&key).into_iter().collect::<Vec<_>>());
        checked += 1;
    }
    assert!(checked > 50, "only {checked} panels");
}

/// A panel reshaped beyond what the ribbon draws itself (two rows, a
/// separator) is no native panel: it is drawn as one of the user's.
#[test]
fn a_reshaped_panel_is_drawn_as_the_users() {
    let main = crate::ui::cui::main_cui();
    let mut panel = main
        .ribbon_panel(&panel_alias("draw", "Draw"))
        .expect("Draw")
        .clone();
    assert!(to_native(&panel, "draw", &intern, &lists).is_some());
    panel.rows[0].items.push(PanelItem::Separator);
    assert!(to_native(&panel, "draw", &intern, &lists).is_none());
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

/// The ribbon reads its tabs from `main.cui` and draws every one with its
/// own code, as before: no panel falls back to the user's drawing.
#[test]
fn the_ribbon_reads_its_tabs_from_main_cui() {
    let main = crate::ui::cui::main_cui();
    let mut ribbon = crate::ui::ribbon::Ribbon::new();
    ribbon.set_user_ribbon(&main.ribbon_tabs, &main.ribbon_panels, |_| true);
    assert!(ribbon.user_built.is_empty(), "drawn as the user's");
    for tab in &main.ribbon_tabs {
        let Some(id) = super::super::user_tabs::shipped_module(&tab.alias) else {
            continue;
        };
        let module = ribbon
            .modules
            .iter()
            .find(|m| m.id() == id)
            .unwrap_or_else(|| panic!("{id} not on the ribbon"));
        let read: Vec<_> = module.ribbon_groups().iter().map(group).collect();
        let shipped: Vec<_> = tab
            .panels
            .iter()
            .map(|alias| main.ribbon_panel(alias).expect("panel"))
            .map(|panel| to_native(panel, &id, &intern, &lists).expect("native"))
            .map(|native| group(&native.group))
            .collect();
        assert_eq!(read, shipped, "{id}");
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
    let code: Vec<_> = main
        .ribbon_tab(&tab_alias("draw"))
        .expect("Draw tab")
        .panels
        .iter()
        .map(|alias| main.ribbon_panel(alias).expect("panel").title.as_str())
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
