//! The ribbon `main.cui` holds: every command and picture resolves, and a
//! written-out snapshot of every shipped tab and panel, so a change to the
//! file shows in review.

use super::native::{print_extras, print_group, to_native};
use super::user_tabs::shipped_module;
use crate::ui::cui::ribbon::{PanelItem, PanelRow};
use crate::ui::cui::{main_cui, Image};

fn keep(text: &str) -> &'static str {
    Box::leak(text.to_string().into_boxed_str())
}

fn keep_list(list: Vec<(&'static str, &'static str)>) -> &'static [(&'static str, &'static str)] {
    Box::leak(list.into_boxed_slice())
}

/// The snapshot file, next to this one.
const SNAPSHOT: &str = include_str!("main_cui_ribbon.txt");

fn resolves(image: &Image) -> bool {
    matches!(image, Image::Glyph(_) | Image::Text(_)) || image.picture().is_some()
}

/// Every tab names panels the file has; every button, list and list item
/// refers to a command of the file whose picture OCS has; every panel is
/// in the shape the ribbon's own code draws.
#[test]
fn every_ribbon_command_and_picture_resolves() {
    // A slide-out's split tool lists its options as text only.
    fn rows(list: &[PanelRow], panel: &str, slide: bool, bad: &mut Vec<String>) {
        for item in list.iter().flat_map(|row| &row.items) {
            match item {
                PanelItem::Button { tool, .. } => {
                    tools(std::slice::from_ref(tool), panel, true, bad)
                }
                PanelItem::Split(split) => {
                    if split.image.as_ref().is_some_and(|image| !resolves(image)) {
                        bad.push(format!("{panel}: the picture of list {}", split.id));
                    }
                    let (first, rest) = split.tools.split_at(split.tools.len().min(1));
                    tools(first, panel, true, bad);
                    tools(rest, panel, !slide, bad);
                }
                PanelItem::SubPanel(sub) => rows(sub, panel, slide, bad),
                PanelItem::Control(_) | PanelItem::Separator | PanelItem::Kept(_) => {}
            }
        }
        fn tools(
            list: &[crate::ui::cui::Tool],
            panel: &str,
            pictured: bool,
            bad: &mut Vec<String>,
        ) {
            for tool in list {
                if main_cui().command(&tool.cmd).is_none() {
                    bad.push(format!("{panel}: no command {:?}", tool.cmd));
                }
                if tool.command.trim().is_empty() {
                    bad.push(format!("{panel}: {:?} runs nothing", tool.cmd));
                }
                match &tool.small {
                    Some(image) if resolves(image) => {}
                    None if !pictured => {}
                    other => bad.push(format!("{panel}: {} has picture {other:?}", tool.cmd)),
                }
            }
        }
    }
    let main = main_cui();
    let mut bad = Vec::new();
    let mut shipped = 0;
    for tab in &main.ribbon_tabs {
        let Some(module) = shipped_module(&tab.alias) else {
            continue;
        };
        shipped += 1;
        for alias in &tab.panels {
            let Some(panel) = main.ribbon_panel(alias) else {
                bad.push(format!("{}: no panel {alias}", tab.alias));
                continue;
            };
            rows(panel.main_rows(), alias, false, &mut bad);
            rows(panel.slideout_rows(), alias, true, &mut bad);
            if to_native(panel, &module, &keep, &keep_list).is_none() {
                bad.push(format!("{alias} is not in the ribbon's own shape"));
            }
        }
    }
    assert!(shipped >= 13, "only {shipped} shipped tabs");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Every shipped tab and panel written out: its panels as the ribbon
/// draws them, their slide-outs and launchers, and the key tips.
fn snapshot() -> String {
    let main = main_cui();
    let mut out = String::new();
    for tab in &main.ribbon_tabs {
        let Some(module) = shipped_module(&tab.alias) else {
            continue;
        };
        out.push_str(&format!(
            "== tab {} {} ({module}) keytip {:?}\n",
            tab.alias, tab.title, tab.keytip
        ));
        for alias in &tab.panels {
            let Some(panel) = main.ribbon_panel(alias) else {
                continue;
            };
            out.push_str(&format!("-- panel {alias}\n"));
            if let Some(native) = to_native(panel, &module, &keep, &keep_list) {
                for line in print_group(&native.group) {
                    out.push_str(&format!("   {line}\n"));
                }
                out.push_str(&format!(
                    "   extras {}\n",
                    print_extras(native.extras.as_ref())
                ));
                if !native.trail.is_empty() {
                    out.push_str(&format!("   trail {:?}\n", native.trail));
                }
            }
            let mut codes = super::CodeMap::default();
            super::keytips::cui_codes(&module, panel, &mut codes);
            let mut codes: Vec<_> = codes.into_iter().collect();
            codes.sort();
            for ((scope, target), code) in codes {
                out.push_str(&format!("   keytip {scope} {target} = {code}\n"));
            }
        }
    }
    out
}

/// The shipped ribbon is the one the snapshot shows. After a change to
/// `main.cui`'s ribbon, write it anew with `OCS_WRITE_SNAPSHOT=1` and
/// look at the difference.
#[test]
fn the_shipped_ribbon_matches_its_snapshot() {
    let now = snapshot();
    if std::env::var_os("OCS_WRITE_SNAPSHOT").is_some() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/ui/ribbon/main_cui_ribbon.txt");
        std::fs::write(path, &now).expect("snapshot written");
        return;
    }
    if now != SNAPSHOT {
        let first = now
            .lines()
            .zip(SNAPSHOT.lines())
            .position(|(a, b)| a != b)
            .unwrap_or(now.lines().count().min(SNAPSHOT.lines().count()));
        panic!(
            "the ribbon differs from main_cui_ribbon.txt from line {}:\n  now:  {:?}\n  was:  {:?}\n\
             write it anew with OCS_WRITE_SNAPSHOT=1",
            first + 1,
            now.lines().nth(first),
            SNAPSHOT.lines().nth(first)
        );
    }
}
