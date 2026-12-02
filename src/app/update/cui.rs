//! The customization files: a partial file read by CUILOAD.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::Msg;
use crate::ui::message::Message;

impl OpenCADStudio {
    pub(in crate::app) fn update_cui(&mut self, msg: Msg) -> Task<Message> {
        match msg {
            Msg::Loaded(path, file) => self.finish_partial_load(&path, file),
        }
        Task::none()
    }

    /// Read the user's customization file and the partial files, reporting
    /// once any that cannot be read (the shipped file stands in).
    pub(in crate::app) fn load_customization(&mut self) {
        let loaded = crate::ui::cui::store::load();
        self.cui = loaded.cui;
        self.cui_changed();
        for problem in loaded.problems {
            self.command_line
                .push_error(&crate::tr!("cui", "read-failed", problem = problem));
        }
    }

    /// The customization in effect changed: the menu bar follows it.
    pub(in crate::app) fn cui_changed(&mut self) {
        crate::ui::menu_bar::set_menus(self.cui.resolved());
    }
}
