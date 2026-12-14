use super::*;
use crate::modules::panel_extras::{for_panel, panel_key};

fn intern(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn icon(icon: &IconKind) -> String {
    match icon {
        IconKind::Glyph(text) => format!("glyph {text:?}"),
        IconKind::Svg(bytes) => format!(
            "svg {}",
            crate::ui::icons::builtin_icon_name(bytes).unwrap_or("UNNAMED")
        ),
    }
}

fn def(def: &ToolDef) -> String {
    format!(
        "{}|{}|{}|{:?}",
        def.id,
        def.label,
        icon(&def.icon),
        def.event
    )
}

fn list(items: &[(&str, &str, IconKind)]) -> String {
    items
        .iter()
        .map(|(c, l, i)| format!("{c}|{l}|{}", icon(i)))
        .collect::<Vec<_>>()
        .join("; ")
}

fn defs(defs: &[ToolDef]) -> String {
    defs.iter().map(def).collect::<Vec<_>>().join("; ")
}

/// What a ribbon item is, written out: equal text, equal item.
fn item(item: &RibbonItem) -> String {
    match item {
        RibbonItem::Tool(d) => format!("Tool {}", def(d)),
        RibbonItem::LabeledTool(d) => format!("LabeledTool {}", def(d)),
        RibbonItem::LargeTool(d) => format!("LargeTool {}", def(d)),
        RibbonItem::Dropdown {
            id,
            icon: i,
            items,
            default,
        } => format!("Dropdown {id} {} [{}] {default}", icon(i), list(items)),
        RibbonItem::LabeledDropdown {
            id,
            label,
            icon: i,
            items,
            default,
        } => format!(
            "LabeledDropdown {id} {label:?} {} [{}] {default}",
            icon(i),
            list(items)
        ),
        RibbonItem::LargeDropdown {
            id,
            label,
            icon: i,
            items,
            default,
        } => format!(
            "LargeDropdown {id} {label:?} {} [{}] {default}",
            icon(i),
            list(items)
        ),
        RibbonItem::ToolGrid { columns } => format!(
            "ToolGrid {}",
            columns
                .iter()
                .map(|c| format!("[{}]", defs(c)))
                .collect::<String>()
        ),
        RibbonItem::LayerComboGroup { row2, row3 } => {
            format!("Layers [{}] [{}]", defs(row2), defs(row3))
        }
        RibbonItem::PropertiesGroup { match_prop } => format!("Properties {}", def(match_prop)),
        RibbonItem::StyleComboGroup {
            style_key,
            combo_id,
            manager_cmd,
            rows,
        } => format!(
            "Style {style_key:?} {combo_id} {manager_cmd:?} {}",
            rows.iter()
                .map(|r| format!("[{}]", defs(r)))
                .collect::<String>()
        ),
    }
}

fn group(group: &RibbonGroup) -> Vec<String> {
    let mut out = vec![format!("title {}", group.title)];
    out.extend(group.tools.iter().map(item));
    out
}

fn extras(extras: Option<&PanelExtras>) -> String {
    let Some(e) = extras else {
        return "none".into();
    };
    let more: Vec<String> = e
        .more
        .iter()
        .map(|g| {
            let tools: Vec<String> = g
                .tools
                .iter()
                .map(|t| format!("{} {:?}", def(&t.tool), t.options))
                .collect();
            format!("{:?}: {}", g.title, tools.join("; "))
        })
        .collect();
    format!(
        "dialog {:?} label {:?} launcher {:?} key {} id {} layout {:?} more {more:?}",
        e.dialog, e.dialog_label, e.launcher, e.key, e.id, e.layout
    )
}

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
            let native = to_native(&panel, id, &intern)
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
                let text = item(it);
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
    assert!(to_native(&panel, "draw", &intern).is_some());
    panel.rows[0].items.push(PanelItem::Separator);
    assert!(to_native(&panel, "draw", &intern).is_none());
}
