//! The user's ribbon panels as they were kept before the customization
//! file held them: a title and a list of commands each, on the My Tools
//! tab. They move into the user's customization file once, and an exported
//! panels file (`.json`) can still be read by CUIIMPORT.

use super::edit_ribbon as er;
use super::ribbon::{ButtonStyle, PanelItem, PanelRow, MY_TOOLS};
use super::CuiFile;
use crate::ui::ribbon::CustomPanel;

/// Marker of an exported panels file.
const FILE_MARK: &str = "opencad-ribbon-panels";
const FILE_VERSION: u32 = 1;

#[derive(serde::Deserialize)]
struct PanelsFile {
    format: String,
    version: u32,
    panels: Vec<CustomPanel>,
}

/// The panels in an exported panels file's text; anything else is an
/// error.
pub fn panels_from_str(text: &str) -> Result<Vec<CustomPanel>, String> {
    let file: PanelsFile = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if file.format != FILE_MARK {
        return Err(format!("not a panels file: format \"{}\"", file.format));
    }
    if file.version == 0 || file.version > FILE_VERSION {
        return Err(format!("unsupported panels file version {}", file.version));
    }
    Ok(file.panels)
}

/// Put `panels` into the user's file as panels on the My Tools tab, each
/// one row of large buttons with their names, as the ribbon drew them:
/// how many came over.
pub fn add_to_my_tools(user: &mut CuiFile, resolved: &CuiFile, panels: &[CustomPanel]) -> usize {
    let mut resolved = resolved.clone();
    let mut count = 0;
    for (index, panel) in panels.iter().enumerate() {
        let commands: Vec<&str> = panel
            .commands
            .iter()
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
            .collect();
        if commands.is_empty() {
            continue;
        }
        let title = if panel.title.trim().is_empty() {
            let n = index + 1;
            crate::tr!("ribbon-customize", "default-title", n = n)
        } else {
            panel.title.clone()
        };
        let alias = er::new_panel(user, &resolved, &title);
        if let Some(made) = user.ribbon_panel(&alias).cloned() {
            resolved.ribbon_panels.push(made);
        }
        let items = commands
            .iter()
            .map(|command| {
                let mut item = er::new_button(&resolved, &alias, "", command);
                if let PanelItem::Button { style, .. } = &mut item {
                    *style = ButtonStyle::LargeVertical;
                }
                item
            })
            .collect();
        let _ = er::set_panel(user, &resolved, &alias, |def| {
            def.rows = vec![PanelRow {
                items,
                title: String::new(),
            }];
            def.slideout_from = Some(1);
        });
        if er::tab_add_panel(user, &resolved, MY_TOOLS, &alias, None).is_ok() {
            count += 1;
        }
        if let Some(tab) = user.ribbon_tab(MY_TOOLS).cloned() {
            match resolved
                .ribbon_tabs
                .iter_mut()
                .find(|t| t.alias == tab.alias)
            {
                Some(known) => *known = tab,
                None => resolved.ribbon_tabs.push(tab),
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::cui::merge::Cui;

    fn panel(title: &str, commands: &[&str]) -> CustomPanel {
        CustomPanel {
            title: title.into(),
            commands: commands.iter().map(|c| c.to_string()).collect(),
        }
    }

    /// Two old panels become two My Tools panels of one row of large
    /// buttons each; an empty one is left out.
    #[test]
    fn old_panels_come_over_to_my_tools_looking_the_same() {
        let cui = Cui::new(
            crate::ui::cui::main_cui().clone(),
            Vec::new(),
            CuiFile::default(),
        );
        let mut user = cui.user().clone();
        let old = [
            panel("Draw", &["LINE", " CIRCLE "]),
            panel("Empty", &[]),
            panel("", &["ZOOM E"]),
        ];
        assert_eq!(add_to_my_tools(&mut user, cui.resolved(), &old), 2);
        let mut cui = cui;
        cui.set_user(user);
        let tab = cui.resolved().ribbon_tab(MY_TOOLS).expect("tab").clone();
        assert_eq!(tab.panels.len(), 2);
        let first = cui.resolved().ribbon_panel(&tab.panels[0]).expect("panel");
        assert_eq!(first.title, "Draw");
        assert_eq!(first.rows.len(), 1);
        let commands: Vec<String> = first
            .tools()
            .iter()
            .filter_map(|t| crate::ui::cui::xml::macro_as_line(&t.command))
            .collect();
        assert_eq!(commands, ["LINE", "CIRCLE"]);
        assert!(first.rows[0].items.iter().all(|item| matches!(
            item,
            PanelItem::Button {
                style: ButtonStyle::LargeVertical,
                ..
            }
        )));
        let ids: Vec<&str> = first.tools().iter().map(|t| t.id.as_str()).collect();
        assert_ne!(ids[0], ids[1]);
        // Was `only_a_panels_file_is_read`.
        {
            let text = r#"{"format":"opencad-ribbon-panels","version":1,"panels":[{"title":"A","commands":["LINE"]}]}"#;
            assert_eq!(panels_from_str(text).map(|p| p.len()), Ok(1));
            assert!(panels_from_str(r#"{"format":"other","version":1,"panels":[]}"#).is_err());
            assert!(panels_from_str("not json").is_err());
        }
    }
}
