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
        self.push_user_modules();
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
        let extras = super::extras::for_panel(&super::extras::panel_key(module.id(), title));
        Some(super::user_panel::from_group(group, alias, extras))
    }

    /// The user's tabs as modules after the shipped ones, again: after the
    /// module list was set anew (a plugin enabled), or the tabs changed.
    pub(super) fn push_user_modules(&mut self) {
        self.modules.retain(|module| !is_user_tab(module.id()));
        for index in 0..self.user_tabs.len() {
            let alias = self.user_tabs[index].alias.clone();
            let title = self.user_tabs[index].title.clone();
            let id = self.user_name(&tab_module_id(&alias));
            let title = self.user_name(if title.trim().is_empty() { &alias } else { &title });
            self.modules.push(Box::new(UserTabModule { id, title }));
        }
        if self.active >= self.modules.len() {
            self.active = self.modules.len().saturating_sub(1);
        }
    }

    /// Whether a panel of the user's has a button running `command`.
    pub fn my_tools_has(&self, command: &str) -> bool {
        let command = command.trim();
        self.user_panels.iter().any(|panel| {
            panel
                .tools()
                .iter()
                .any(|tool| tool.command.trim().eq_ignore_ascii_case(command))
        })
    }

    /// The panels kept in the settings before the customization file held
    /// them, taken out: they move there once.
    pub fn take_legacy_panels(&mut self) -> Vec<super::CustomPanel> {
        std::mem::take(&mut self.layout.custom_panels)
    }

    /// The first panel of the tab on show, when it is one of the user's.
    pub fn active_user_panel(&self) -> Option<String> {
        self.user_tab_panels(self.active)
            .first()
            .map(|panel| panel.alias.clone())
    }

    /// The index of the user's tab `alias` among the ribbon's tabs.
    pub fn user_tab_index(&self, alias: &str) -> Option<usize> {
        let id = tab_module_id(alias);
        self.modules.iter().position(|module| module.id() == id)
    }

    /// The KeyTip the user gave tab module `id`, if any.
    pub(super) fn user_tab_keytip(&self, id: &str) -> Option<String> {
        self.user_tabs
            .iter()
            .find(|tab| tab_module_id(&tab.alias) == id)
            .map(|tab| tab.keytip.trim().to_uppercase())
            .filter(|code| !code.is_empty())
    }

    /// The key tips of the user's tab `index`: each panel's buttons and
    /// flyouts, its launcher, and its folded button. A panel's KeyTip goes
    /// on its folded button; the rest are made from the titles.
    pub(super) fn user_module_tips(&self, index: usize) -> Vec<super::keytips::Tip> {
        use crate::ui::cui::ribbon::{PanelItem, PanelRow};
        use crate::ui::messages::PanelsMsg;
        let mut tips = Vec::new();
        let mut taken: Vec<String> = Vec::new();
        let code = |preferred: &str, title: &str, taken: &mut Vec<String>| {
            let preferred = preferred.trim().to_uppercase();
            let code = if !preferred.is_empty() && !taken.contains(&preferred) {
                preferred
            } else {
                super::keytips::made_code(title, taken)
            };
            taken.push(code.clone());
            code
        };
        fn walk<'r>(rows: &'r [PanelRow], out: &mut Vec<&'r PanelItem>) {
            for item in rows.iter().flat_map(|r| r.items.iter()) {
                match item {
                    PanelItem::SubPanel(rows) => walk(rows, out),
                    item => out.push(item),
                }
            }
        }
        for panel in self.user_tab_panels(index) {
            let mut items = Vec::new();
            walk(&panel.rows, &mut items);
            for item in items {
                match item {
                    PanelItem::Button { tool, .. } => {
                        let title = super::user_panel::tool_label(tool);
                        tips.push(super::keytips::Tip::run(
                            super::user_panel::tool_anchor(&panel.alias, &tool.id),
                            tool.id.clone(),
                            code("", &title, &mut taken),
                            crate::ui::toolbars::button::run_message(&tool.command, &tool.command),
                        ));
                    }
                    PanelItem::Flyout(flyout) => {
                        let id = format!("{}{}/{}", super::user_panel::FLY, panel.alias, flyout.id);
                        let title = flyout
                            .tools
                            .first()
                            .map(super::user_panel::tool_label)
                            .unwrap_or_else(|| flyout.title.clone());
                        tips.push(super::keytips::Tip::open(
                            id.clone(),
                            flyout.id.clone(),
                            code("", &title, &mut taken),
                            Message::Panels(PanelsMsg::ToggleRibbonDropdown(id)),
                        ));
                    }
                    PanelItem::Control(_) | PanelItem::SubPanel(_) => {}
                }
            }
            let folded = format!("{}{}", super::user_panel::FOLD, panel.alias);
            tips.push(super::keytips::Tip::open(
                super::user_panel::fold_anchor(&panel.alias),
                panel.alias.clone(),
                code(&panel.keytip, &panel.title, &mut taken),
                Message::Panels(PanelsMsg::ToggleRibbonDropdown(folded)),
            ));
        }
        tips
    }

    /// The titles of the tabs on the tab row, in order.
    pub fn tab_titles(&self) -> Vec<String> {
        self.modules
            .iter()
            .enumerate()
            .filter(|(index, module)| self.tab_shows(*index, module.id()))
            .map(|(_, module)| crate::t!(module.title()).into_owned())
            .collect()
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
        // Key tips: the tab gets one from its title, the button and the
        // folded panel one each, all different.
        let tab = super::super::keytips::made_code("MyTools", &[]);
        assert_eq!(tab, "M");
        let tips = ribbon.user_module_tips(index);
        assert_eq!(tips.len(), 2);
        let codes: Vec<_> = tips.iter().filter_map(|t| t.code.clone()).collect();
        assert_eq!(codes.len(), 2);
        assert_ne!(codes[0], codes[1]);
        assert_eq!(
            super::super::keytips::made_code("Circle", &["C".into()]),
            "I",
            "the first letter taken: the next"
        );
        ribbon.set_user_ribbon(&[], &[], |_| true);
        assert_eq!(ribbon.modules.len(), shipped);
        assert!(ribbon.active < ribbon.modules.len());
    }
}
