//! The user's own ribbon tabs: each is a module of the ribbon without
//! panels of its own, whose tool area shows the user's panels instead.
//!
//! The module trait wants `'static` names; a tab's id and title are handed
//! out once per distinct text (`Ribbon::user_names`), so renaming a tab and
//! applying it costs a few bytes, and nothing is leaked per edit or frame.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use iced::Element;

use super::collapse::{CollapseMode, CollapsePanels, Panel};
use super::user_panel::tab_module_id;
use super::{Ribbon, TOOL_AREA_ID};
use crate::modules::{CadModule, RibbonGroup};
use crate::ui::cui::ribbon::{RibbonPanelDef, RibbonTabDef};
use crate::ui::message::Message;
use crate::ui::wrap_bar::PosReport;

/// The module of one of the user's tabs.
struct UserTabModule {
    id: &'static str,
    title: &'static str,
}

impl CadModule for UserTabModule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn title(&self) -> &'static str {
        self.title
    }

    fn ribbon_groups(&self) -> &[RibbonGroup] {
        &[]
    }
}

/// Whether module `id` is one of the user's tabs.
pub(super) fn is_user_tab(id: &str) -> bool {
    id.starts_with("user:")
}

impl Ribbon {
    /// `text` as `'static`, handed out once per distinct text.
    fn user_name(&mut self, text: &str) -> &'static str {
        if let Some(name) = self.user_names.get(text) {
            return name;
        }
        let name: &'static str = Box::leak(text.to_string().into_boxed_str());
        self.user_names.insert(text.to_string(), name);
        name
    }

    /// Put the user's tabs and panels on the ribbon: the tabs `shown` lets
    /// through that hold at least one of `panels`, after the shipped tabs.
    /// The tab on show stays when it still exists.
    pub fn set_user_ribbon(
        &mut self,
        tabs: &[RibbonTabDef],
        panels: &[RibbonPanelDef],
        shown: impl Fn(&str) -> bool,
    ) {
        let active_id = self.modules.get(self.active).map(|module| module.id());
        self.modules.retain(|module| !is_user_tab(module.id()));
        self.user_panels = panels.to_vec();
        self.user_tabs = tabs
            .iter()
            .filter(|tab| shown(&tab.alias))
            .filter(|tab| {
                tab.panels
                    .iter()
                    .any(|alias| panels.iter().any(|p| p.alias.eq_ignore_ascii_case(alias)))
            })
            .cloned()
            .collect();
        for index in 0..self.user_tabs.len() {
            let alias = self.user_tabs[index].alias.clone();
            let title = self.user_tabs[index].title.clone();
            let id = self.user_name(&tab_module_id(&alias));
            let title = self.user_name(if title.trim().is_empty() { &alias } else { &title });
            self.modules.push(Box::new(UserTabModule { id, title }));
        }
        self.user_generation = self.user_generation.wrapping_add(1);
        match active_id.and_then(|id| self.modules.iter().position(|m| m.id() == id)) {
            Some(index) => self.active = index,
            None if self.active >= self.modules.len() => {
                self.active = self.modules.len().saturating_sub(1)
            }
            None => {}
        }
    }

    /// The panels that come with OCS, as (tab's module id, tab title,
    /// panel title), tab by tab.
    pub fn shipped_panels(&self) -> Vec<(&'static str, &'static str, &'static str)> {
        self.modules
            .iter()
            .filter(|module| !is_user_tab(module.id()) && module.id() != "layout")
            .flat_map(|module| {
                module
                    .ribbon_groups()
                    .iter()
                    .map(move |group| (module.id(), module.title(), group.title))
            })
            .collect()
    }

    /// Shipped panel `title` of tab `module` as a panel of the user's,
    /// aliased `alias`.
    pub fn shipped_panel_copy(&self, module: &str, title: &str, alias: &str) -> Option<RibbonPanelDef> {
        let module = self.modules.iter().find(|m| m.id() == module)?;
        let group = module.ribbon_groups().iter().find(|g| g.title == title)?;
        Some(super::user_panel::from_group(group, alias))
    }

    /// The user's panels the ribbon has, in their order.
    pub fn user_panels(&self) -> &[RibbonPanelDef] {
        &self.user_panels
    }

    /// The panels of module `index` when it is one of the user's tabs.
    pub(super) fn user_tab_panels(&self, index: usize) -> Vec<&RibbonPanelDef> {
        let Some(id) = self.modules.get(index).map(|module| module.id()) else {
            return Vec::new();
        };
        if !is_user_tab(id) {
            return Vec::new();
        }
        let Some(tab) = self
            .user_tabs
            .iter()
            .find(|tab| tab_module_id(&tab.alias) == id)
        else {
            return Vec::new();
        };
        tab.panels
            .iter()
            .filter_map(|alias| {
                self.user_panels
                    .iter()
                    .find(|panel| panel.alias.eq_ignore_ascii_case(alias))
            })
            .collect()
    }

    /// The tool area of module `index` when it is one of the user's tabs.
    pub(super) fn user_tool_area(
        &self,
        index: usize,
        mode: CollapseMode,
    ) -> Option<Element<'_, Message>> {
        let user = self.user_tab_panels(index);
        if user.is_empty() {
            return None;
        }
        let mut hasher = DefaultHasher::new();
        self.user_generation.hash(&mut hasher);
        self.layout.show_panel_titles.hash(&mut hasher);
        let mut last: Vec<_> = self.user_last.iter().collect();
        last.sort();
        last.hash(&mut hasher);
        let panels: Vec<Panel<'_>> = user.into_iter().map(|def| self.user_panel(def)).collect();
        let collapse = CollapsePanels::new(panels, self.panel_h())
            .measure_key(if mode == CollapseMode::Auto {
                hasher.finish()
            } else {
                0
            })
            .report_height(self.tool_bar_h.clone())
            .report_tight(self.collapse_tight.clone())
            .mode(mode)
            .centered(self.layout.centered);
        Some(PosReport::new(TOOL_AREA_ID, collapse).into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::cui::ribbon::{ButtonStyle, PanelItem, PanelRow};
    use crate::ui::cui::Tool;

    fn panel(alias: &str) -> RibbonPanelDef {
        RibbonPanelDef {
            alias: alias.into(),
            title: alias.into(),
            rows: vec![PanelRow {
                items: vec![PanelItem::Button {
                    tool: Tool {
                        command: "CIRCLE".into(),
                        ..Tool::default()
                    },
                    style: ButtonStyle::LargeVertical,
                }],
            }],
            slideout_from: Some(1),
            launcher: Some("DSETTINGS".into()),
            ..RibbonPanelDef::default()
        }
    }

    fn tab(alias: &str, panels: &[&str]) -> RibbonTabDef {
        RibbonTabDef {
            alias: alias.into(),
            title: alias.into(),
            panels: panels.iter().map(|p| p.to_string()).collect(),
            ..RibbonTabDef::default()
        }
    }

    /// A tab shows when the workspace lets it and it holds a panel that
    /// exists; applying again neither doubles the tabs nor leaks per call.
    #[test]
    fn the_users_tabs_follow_their_panels_and_the_workspace() {
        let mut ribbon = Ribbon::new();
        let shipped = ribbon.modules.len();
        let tabs = [
            tab("MyTools", &["a"]),
            tab("empty", &["missing"]),
            tab("hidden", &["a"]),
        ];
        let panels = [panel("a")];
        for _ in 0..3 {
            ribbon.set_user_ribbon(&tabs, &panels, |alias| alias != "hidden");
        }
        assert_eq!(ribbon.modules.len(), shipped + 1);
        let index = shipped;
        assert_eq!(ribbon.modules[index].id(), "user:MyTools");
        assert_eq!(ribbon.user_tab_panels(index).len(), 1);
        assert_eq!(ribbon.user_names.len(), 2, "one id and one title");
        // The panel draws at every width and in the preview.
        ribbon.active = index;
        let _ = ribbon.user_tool_area(index, CollapseMode::Full);
        let _ = ribbon.user_panel_preview(&panels[0]);
        ribbon.set_user_ribbon(&[], &[], |_| true);
        assert_eq!(ribbon.modules.len(), shipped);
        assert!(ribbon.active < ribbon.modules.len());
    }
}
