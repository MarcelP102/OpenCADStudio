//! MODEMACRO: a DIESEL string whose value the status bar shows at its left
//! end. Session only: not saved, it starts empty. Typed alone it asks for
//! the string; `SETVAR MODEMACRO $(getvar,clayer)` sets it, `.` clears it.

use crate::app::{Message, OpenCADStudio};
use iced::Task;

// The system variables answered here, for HELP, the `VAR` badge and
// `SETVAR ?` (`modules::registry::VariableNames`).
inventory::submit!(crate::modules::registry::VariableNames(|| vec![
    "MODEMACRO"
]));

const NAME: &str = "MODEMACRO";

impl OpenCADStudio {
    /// The value of DIESEL string `expr` in the drawing on show; `$?` where
    /// it cannot be evaluated (an unknown variable, a bad argument).
    /// `getvar` reads the application's system variables as well as the
    /// drawing's (see [`OpenCADStudio::app_getvar`]).
    pub(in crate::app) fn diesel(&self, expr: &str) -> String {
        let Some(tab) = self.tabs.get(self.active_tab) else {
            return "$?".to_string();
        };
        crate::entities::field::diesel_with(&tab.scene.session.document, expr, &|name| {
            self.app_getvar(name)
        })
        .unwrap_or_else(|| "$?".to_string())
    }

    /// The menu labels with DIESEL and their values now, for the menu bar.
    pub(in crate::app) fn menu_diesel(&self) -> Vec<(String, String)> {
        crate::ui::menu_bar::diesel_labels(self.ribbon.menu_set.menus())
            .into_iter()
            .map(|label| {
                let value = self.diesel(&label);
                (label, value)
            })
            .collect()
    }

    /// The ribbon's toggle buttons light as their states work out now.
    pub(in crate::app) fn refresh_ribbon_toggles(&mut self) {
        let on: Vec<bool> = {
            let states = self.ribbon.toggle_states();
            if states.is_empty() {
                return;
            }
            states
                .iter()
                .map(|state| crate::ui::ribbon::Ribbon::toggle_is_on(&self.diesel(state)))
                .collect()
        };
        self.ribbon.set_toggles_on(on);
    }

    /// A system variable as `getvar` reads it: the ones the application
    /// keeps (the bars, the modes, the command running), then the drawing
    /// header's; `None` for one it does not know.
    pub(in crate::app) fn app_getvar(&self, name: &str) -> Option<String> {
        let tab = self.tabs.get(self.active_tab)?;
        let flag = |on: bool| Some(u8::from(on).to_string());
        let session = &tab.scene.session;
        let name = name.trim().to_ascii_uppercase();
        match name.as_str() {
            "TILEMODE" => return flag(session.current_layout == "Model"),
            "CTAB" => return Some(session.current_layout.clone()),
            "CMDACTIVE" => return flag(tab.active_cmd.is_some()),
            "CMDNAMES" => {
                return Some(tab.active_cmd.as_ref().map_or("", |c| c.name()).to_string())
            }
            "GRIDMODE" => return flag(self.panels_shown.show_grid),
            "SNAPMODE" => return flag(self.snapper.grid_snap()),
            "ORTHOMODE" => return flag(self.effective_ortho_mode()),
            "MENUBAR" => return flag(self.prefs.show_menu_bar),
            "STATUSBAR" => return flag(!self.prefs.status_bar_hidden),
            "RIBBONSTATE" => return flag(!self.ribbon.closed),
            "CLEANSCREENSTATE" => return flag(self.clean_screen_saved.clean_screen),
            "NAVVCUBEDISPLAY" => {
                return Some(if self.prefs.show_viewcube { "3" } else { "0" }.to_string())
            }
            "UCSICON" => return flag(self.prefs.show_ucs_icon),
            "WSCURRENT" => return Some(crate::ui::cui::workspace_title(&self.workspace_name())),
            _ => {}
        }
        if let Some(var) = crate::entities::header_vars::find(&name) {
            return Some(var.read(&session.document.header));
        }
        let read = crate::app::quick_calc::sysvars(tab);
        match (read.0)(&name.to_ascii_lowercase())? {
            crate::calc::SysVar::Number(value) => Some(value.to_string()),
            crate::calc::SysVar::Point(p) => Some(format!("{},{},{}", p.x, p.y, p.z)),
            crate::calc::SysVar::Text => None,
        }
    }

    pub(super) fn dispatch_modemacro_var(&mut self, cmd: &str) -> Option<Task<Message>> {
        let rest = cmd.trim_start();
        let rest = match rest.get(..7) {
            Some(head) if head.eq_ignore_ascii_case("SETVAR ") => rest[7..].trim_start(),
            _ => rest,
        };
        let (name, value) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
        if !name
            .trim_start_matches(['_', '.'])
            .eq_ignore_ascii_case(NAME)
        {
            return None;
        }
        let value = value.trim();
        if value.is_empty() {
            let current = format!("\"{}\"", self.status_ui.modemacro);
            self.command_line.push_output(
                crate::tf!("Enter new value for {name} <{current}>:", name = NAME).as_ref(),
            );
            self.pending.pending_setvar = Some(NAME.to_string());
            return Some(Task::none());
        }
        self.status_ui.modemacro = if value == "." {
            String::new()
        } else {
            value.to_string()
        };
        Some(Task::none())
    }
}

inventory::submit!(crate::app::commands::AppCommandFamily {
    order: 60,
    dispatch: |app, cmd, _i| app.dispatch_modemacro_var(cmd),
});

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;

    /// DIESEL reads the application's variables as well as the drawing's.
    #[test]
    fn diesel_reads_the_apps_variables() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        app.panels_shown.show_grid = true;
        assert_eq!(app.diesel("$(getvar,gridmode)"), "1");
        app.panels_shown.show_grid = false;
        assert_eq!(app.diesel("$(if,$(getvar,GRIDMODE),!.)Grid"), "Grid");
        assert_eq!(app.diesel("$(getvar,tilemode)"), "1");
        assert_eq!(app.diesel("$(getvar,ctab)"), "Model");
        // A header variable, and one only the drawing's fields know.
        assert_eq!(app.app_getvar("ORTHOMODE").as_deref(), Some("0"));
        assert!(!app.diesel("$(getvar,dwgname)").contains("$?"));
    }
}
