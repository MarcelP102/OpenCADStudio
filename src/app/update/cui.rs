//! The customization files: a partial file read by CUILOAD.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::Msg;
use crate::ui::message::Message;

impl OpenCADStudio {
    pub(in crate::app) fn update_cui(&mut self, msg: Msg) -> Task<Message> {
        match msg {
            Msg::Loaded(path, file) => {
                // Loaded at once, in the Customize window's working copy too.
                let loaded = file.as_ref().ok().cloned();
                self.finish_partial_load(&path, file);
                if let (Some(file), Some(draft)) = (
                    loaded,
                    self.cui_editor
                        .as_mut()
                        .and_then(|state| state.draft.as_mut()),
                ) {
                    draft.cui.load_partial(file);
                }
            }
            Msg::Editor(msg) => return self.update_cui_editor(msg),
            Msg::PanelsRead(path, panels) => match panels {
                Ok(panels) => {
                    let count = self.edit_cui(|user, resolved| {
                        Ok(crate::ui::cui::legacy_panels::add_to_my_tools(user, resolved, &panels))
                    });
                    self.command_line.push_output(&format!(
                        "CUIIMPORT: {}",
                        crate::tr!("ribbon-customize", "imported", count = count.unwrap_or(0))
                    ));
                }
                Err(error) => self.command_line.push_error(&format!(
                    "CUIIMPORT: \"{path}\": {}",
                    crate::tr!("ribbon-customize", "import-failed", error = error)
                )),
            },
        }
        Task::none()
    }

    /// Read the user's customization file and the partial files, reporting
    /// once any that cannot be read (the shipped file stands in).
    pub(in crate::app) fn load_customization(&mut self) {
        let loaded = crate::ui::cui::store::load();
        self.cui = loaded.cui;
        self.migrate_qat();
        self.migrate_context_menu();
        self.migrate_ribbon_panels();
        self.cui_changed();
        for problem in loaded.problems {
            self.command_line
                .push_error(&crate::tr!("cui", "read-failed", problem = problem));
        }
    }

    /// The customization in effect changed: the menu bar follows it (not
    /// while the Customize window edits its working copy).
    pub(in crate::app) fn cui_changed(&mut self) {
        if self.cui_drafting() {
            return;
        }
        self.ribbon.menu_set = self.ribbon.menu_set.next(self.cui.resolved());
        self.apply_cui_qat();
        self.menus.context_menu_custom = self.cui_context_menu();
        self.show_user_ribbon();
    }

    /// The ribbon shows the user's own tabs and panels the customization
    /// holds, those the current workspace lets through.
    pub(in crate::app) fn show_user_ribbon(&mut self) {
        let resolved = self.cui.resolved();
        let workspace = resolved.workspace(&self.workspace_name()).cloned();
        let tabs = resolved.ribbon_tabs.clone();
        let panels = resolved.ribbon_panels.clone();
        self.ribbon.set_user_ribbon(&tabs, &panels, |alias| {
            workspace.as_ref().is_none_or(|w| w.shows_ribbon_tab(alias))
        });
    }

    /// The ribbon panels an older settings file kept move into the user's
    /// customization file, on the My Tools tab, once.
    fn migrate_ribbon_panels(&mut self) {
        let old = self.ribbon.take_legacy_panels();
        if old.is_empty() {
            return;
        }
        let mut user = self.cui.user().clone();
        let moved = crate::ui::cui::legacy_panels::add_to_my_tools(&mut user, self.cui.resolved(), &old);
        if moved > 0 && crate::ui::cui::store::save_user(&user).is_err() {
            // Kept in the settings for the next start.
            let mut layout = self.ribbon.layout().clone();
            layout.custom_panels = old;
            self.ribbon.set_layout(layout);
            return;
        }
        self.cui.set_user(user);
        self.save_config();
    }

    /// The QAT the customization file holds, as the ribbon draws it.
    fn cui_qat(&self) -> Vec<crate::ui::ribbon::QatItem> {
        let resolved = self.cui.resolved();
        match &resolved.qat {
            Some(def) => crate::ui::cui::qat::to_ribbon(def, resolved),
            None => crate::ui::ribbon::default_qat(),
        }
    }

    /// The ribbon draws the customization file's QAT.
    pub(in crate::app) fn apply_cui_qat(&mut self) {
        let qat = self.cui_qat();
        if self.ribbon.layout().qat != qat {
            let mut layout = self.ribbon.layout().clone();
            layout.qat = qat;
            self.ribbon.set_layout(layout);
        }
    }

    /// The QAT was changed on the ribbon (its ▾ Customize menu, a right-
    /// click): the change goes into the user's customization file.
    pub(in crate::app) fn sync_qat_into_cui(&mut self) {
        let shown = self.ribbon.layout().qat.clone();
        if shown == self.cui_qat() {
            return;
        }
        let mut user = self.cui.user().clone();
        user.qat = Some(crate::ui::cui::qat::from_ribbon(&shown));
        if let Err(error) = crate::ui::cui::store::save_user(&user) {
            self.command_line
                .push_error(&crate::tr!("cui", "save-failed", error = error));
        }
        self.cui.set_user(user);
        self.ribbon.menu_set = self.ribbon.menu_set.next(self.cui.resolved());
    }

    /// Settings from before the QAT moved into the customization file: a
    /// QAT changed there moves into the user's file, once.
    fn migrate_qat(&mut self) {
        let saved = self.ribbon.layout().qat.clone();
        if self.cui.user().qat.is_some() || saved == crate::ui::ribbon::default_qat() {
            return;
        }
        let mut user = self.cui.user().clone();
        user.qat = Some(crate::ui::cui::qat::from_ribbon(&saved));
        if crate::ui::cui::store::save_user(&user).is_ok() {
            self.cui.set_user(user);
        }
    }

    /// The right-click menu's edits the customization file holds.
    fn cui_context_menu(&self) -> crate::ui::popup::context_menu::MenuCustomization {
        self.cui.resolved().context_menu.clone().unwrap_or_default()
    }

    /// An edit of the right-click menu (its in-place Customize) goes into the
    /// user's customization file.
    pub(in crate::app) fn sync_context_menu_into_cui(&mut self) {
        let shown = self.menus.context_menu_custom.clone();
        if shown == self.cui_context_menu() {
            return;
        }
        let mut user = self.cui.user().clone();
        user.context_menu = Some(shown);
        if let Err(error) = crate::ui::cui::store::save_user(&user) {
            self.command_line
                .push_error(&crate::tr!("cui", "save-failed", error = error));
        }
        self.cui.set_user(user);
    }

    /// Settings from before the right-click menu's edits moved into the
    /// customization file: they move into the user's file, once.
    fn migrate_context_menu(&mut self) {
        let saved = self.menus.context_menu_custom.clone();
        if self.cui.user().context_menu.is_some() || saved == Default::default() {
            return;
        }
        let mut user = self.cui.user().clone();
        user.context_menu = Some(saved);
        if crate::ui::cui::store::save_user(&user).is_ok() {
            self.cui.set_user(user);
        }
    }
}

/// Tests that write the user's customization file and read it back take
/// this first: they share one test folder.
#[cfg(test)]
pub(crate) fn customization_file_lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::ribbon::{default_qat, QatBuiltin, QatItem};

    /// A QAT edit on the ribbon lands in the user's customization file and
    /// comes back from it after a restart; an older settings file's QAT
    /// moves there.
    #[test]
    fn a_qat_edit_is_kept_in_the_customization_file() {
        let _file = crate::app::update::customization_file_lock();
        let mut app = OpenCADStudio::new_for_test();
        let mut layout = app.ribbon.layout().clone();
        layout.qat.push(QatItem::Command("HATCH".into()));
        layout.qat.push(QatItem::Builtin(QatBuiltin::Color));
        app.ribbon.set_layout(layout);
        app.save_config();
        let user = crate::ui::cui::store::load();
        let saved = user.cui.user().qat.clone().expect("the user's QAT");
        assert_eq!(saved.items.len(), default_qat().len() + 2);

        // Next start: the shipped QAT on the ribbon, then the file's.
        let mut again = OpenCADStudio::new_for_test();
        again.load_customization();
        assert_eq!(
            again.ribbon.layout().qat.last(),
            Some(&QatItem::Builtin(QatBuiltin::Color))
        );

        // A QAT changed in older settings moves into the file, once. (One
        // test: both use the same test folder.)
        let _ = crate::ui::cui::store::save_user(&Default::default());
        let mut app = OpenCADStudio::new_for_test();
        let mut layout = app.ribbon.layout().clone();
        layout.qat = vec![QatItem::Command("QSAVE".into())];
        app.ribbon.set_layout(layout);
        app.load_customization();
        assert_eq!(app.ribbon.layout().qat, [QatItem::Command("QSAVE".into())]);
        assert!(app.cui.user().qat.is_some());

        // The right-click menu's edits: migrated the same way, and the menu
        // is built the same from them.
        let edits = crate::ui::popup::context_menu::MenuCustomization {
            hidden: vec!["ERASE".into()],
            custom: vec![("Hatch".into(), "HATCH".into())],
            ..Default::default()
        };
        let mut user = app.cui.user().clone();
        user.context_menu = None;
        let _ = crate::ui::cui::store::save_user(&user);
        app.menus.context_menu_custom = edits.clone();
        app.load_customization();
        assert_eq!(app.cui.user().context_menu.as_ref(), Some(&edits));
        assert_eq!(app.menus.context_menu_custom, edits);
        // An edit in the menu's Customize goes into the file.
        app.menus.context_menu_custom.hidden.push("COPY".into());
        app.save_config();
        let stored = crate::ui::cui::store::load();
        assert_eq!(
            stored
                .cui
                .user()
                .context_menu
                .as_ref()
                .map(|c| c.hidden.len()),
            Some(2)
        );
        let _ = crate::ui::cui::store::save_user(&Default::default());
    }
}
