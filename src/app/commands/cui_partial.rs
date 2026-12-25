//! A loaded partial customization file saved to the file it came from, or
//! to another; and the question before its unsaved changes are lost.

use iced::Task;

use super::toolbar::{origin_path, parse_cui, read_bytes};
use crate::app::OpenCADStudio;
use crate::ui::cui::partial_move::What;
use crate::ui::cui::{self, share};
use crate::ui::message::Message;
use crate::ui::window::cui_editor::{Dialog, LoadedFile, Msg, Then};

/// A message to the Customize window.
fn window(msg: Msg) -> Message {
    Message::Cui(cui::Msg::Editor(msg))
}

/// The file name Save as… starts with: the one it came from, as a `.cui`.
fn save_name(path: Option<&str>, group: &str) -> String {
    let stem = path
        .and_then(|path| std::path::Path::new(path).file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| {
            group
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || " -_".contains(c) {
                        c
                    } else {
                        '_'
                    }
                })
                .collect()
        });
    format!("{stem}.cui")
}

/// Whether OCS can write the file at `path` back: a `.cui`, not one packed
/// as a `.cuix`.
fn writable_kind(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("cui"))
}

impl OpenCADStudio {
    /// Save partial file: to the file it came from, asking first when that
    /// changed meanwhile, or to a place that is asked for when it is not
    /// known or cannot be written. `then` follows once it is saved.
    pub(in crate::app) fn save_partial_file(&mut self, group: &str, then: Then) -> Task<Message> {
        self.ready_partial(group);
        let origin = self.cui.origins().get(&group.to_ascii_lowercase());
        let known = origin.and_then(|origin| {
            let path = origin.path.clone().filter(|path| writable_kind(path))?;
            Some((path, origin.file.clone()))
        });
        let Some((path, print)) = known else {
            return self.save_partial_as(group, then);
        };
        // Gone from its place, it is written there again.
        let changed = std::fs::read(&path).is_ok_and(|bytes| cui::merge::print_of(&bytes) != print);
        if changed {
            self.ask_in_customize(Dialog::PartialChanged(group.to_string(), path, then));
            return Task::none();
        }
        self.write_partial_file(group, &path, then)
    }

    /// Save partial file as…: to a file they pick (the browser downloads
    /// it).
    pub(in crate::app) fn save_partial_as(&mut self, group: &str, then: Then) -> Task<Message> {
        self.ready_partial(group);
        let origin = self.cui.origins().get(&group.to_ascii_lowercase());
        let path = origin.and_then(|origin| origin.path.clone());
        let name = save_name(path.as_deref(), group);
        #[cfg(target_arch = "wasm32")]
        {
            self.write_partial_file(group, &name, then)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let filter = cui::save_filter();
            let group = group.to_string();
            Task::perform(
                async move {
                    let mut dialog = crate::sys::file_dialog()
                        .set_file_name(name)
                        .add_filter(filter.as_str(), &["cui"]);
                    let folder = path
                        .as_deref()
                        .and_then(|p| std::path::Path::new(p).parent());
                    if let Some(folder) = folder {
                        dialog = dialog.set_directory(folder);
                    }
                    let handle = dialog.save_file().await?;
                    let mut path = crate::sys::handle_path(&handle);
                    if path.extension().is_none() {
                        path.set_extension("cui");
                    }
                    Some(path.display().to_string())
                },
                move |path| match path {
                    Some(path) => window(Msg::SavePartialTo(group.clone(), path, then.clone())),
                    None => Message::Noop,
                },
            )
        }
    }

    /// Write the partial file of `group` to `path`; it is where Save goes
    /// from now on. Not written, a place is asked for when it was the file's
    /// own.
    pub(in crate::app) fn write_partial_file(
        &mut self,
        group: &str,
        path: &str,
        then: Then,
    ) -> Task<Message> {
        // Edits made while the place was asked for go along too.
        self.ready_partial(group);
        let Some(text) = self.partial_text(group) else {
            return Task::none();
        };
        #[cfg(target_arch = "wasm32")]
        let written: Result<(), String> = {
            crate::sys::download_bytes(path, text.as_bytes());
            Ok(())
        };
        #[cfg(not(target_arch = "wasm32"))]
        let written = crate::io::write_file_atomic(std::path::Path::new(path), text.as_bytes())
            .map_err(|e| e.to_string());
        if let Err(error) = written {
            let line = crate::tr!(
                "cui",
                "partial-save-failed",
                group = group.to_string(),
                path = path.to_string(),
                error = error
            );
            self.command_line.push_error(&line);
            if let Some(state) = self.cui_editor.as_mut() {
                state.error = Some(line);
            }
            let origin = self.cui.origins().get(&group.to_ascii_lowercase());
            let own = origin.is_some_and(|origin| origin.path.as_deref() == Some(path));
            return if own {
                self.save_partial_as(group, then)
            } else {
                Task::none()
            };
        }
        let print = cui::merge::print_of(text.as_bytes());
        self.cui.set_origin(group, origin_path(path), print);
        self.save_cui_partials();
        self.show_applied_cui();
        self.command_line.push_output(&crate::tr!(
            "cui",
            "partial-saved",
            group = group.to_string(),
            path = path.to_string()
        ));
        self.after_partial(group, then)
    }

    /// The open changes of the Customize window in effect, and what an
    /// earlier version kept of `group` in the user's file in the partial
    /// file: as it is to be saved.
    fn ready_partial(&mut self, group: &str) {
        self.apply_open_customize();
        let mut user = self.cui.user().clone();
        let mut partials = self.cui.partials().to_vec();
        cui::partial::settle_older(
            self.cui.main(),
            self.cui.resolved(),
            &mut user,
            &mut partials,
            group,
        );
        if &user != self.cui.user() {
            self.cui.set_edited(user, partials);
            self.cui_changed();
            self.save_cui_user();
            self.save_cui_partials();
            self.show_applied_cui();
        }
    }

    /// The text of the partial file of `group`: with the pictures its
    /// buttons show, and what the file it came from held of OCS's beside the
    /// customization. `None` (said on the command line) when it is too much.
    fn partial_text(&mut self, group: &str) -> Option<String> {
        let partial = self.cui.partial(group)?;
        let (pictures, gone) = share::read_pictures(partial);
        let origin = self.cui.origins().get(&group.to_ascii_lowercase());
        let before = origin
            .and_then(|origin| origin.path.as_deref())
            .filter(|path| writable_kind(path))
            .and_then(|path| parse_cui(read_bytes(path).ok()?).ok())
            .and_then(|mut file| share::unpack(&mut file));
        let shared = share::Shared {
            pictures,
            ..before.unwrap_or_default()
        };
        let text = if shared == share::Shared::default() {
            cui::xml::write(partial)
        } else {
            share::pack(partial, &shared, &partial.group)
        };
        for name in gone {
            self.command_line
                .push_error(&crate::tr!("cui", "export-missing-picture", name = name));
        }
        if text.len() > cui::store::MAX_PARTIAL_BYTES {
            self.command_line.push_error(&cui::store::too_large());
            return None;
        }
        Some(text)
    }

    /// The answer to the question about a partial file in the Customize
    /// window (see [`Msg::PartialAnswer`]).
    pub(in crate::app) fn answer_partial(&mut self, answer: Option<bool>) -> Task<Message> {
        let state = self.cui_editor.as_mut();
        let dialog = state.and_then(|state| state.dialog.take());
        match (dialog, answer) {
            (Some(Dialog::PartialChanged(group, path, then)), Some(true)) => {
                self.write_partial_file(&group, &path, then)
            }
            (Some(Dialog::PartialChanged(group, _, then)), Some(false)) => {
                self.save_partial_as(&group, then)
            }
            (Some(Dialog::UnsavedPartial(group, then)), Some(true)) => {
                self.save_partial_file(&group, then)
            }
            (Some(Dialog::UnsavedPartial(group, then)), Some(false)) => {
                self.after_partial(&group, then)
            }
            _ => Task::none(),
        }
    }

    /// What was to follow a partial file's save, or its changes given up.
    fn after_partial(&mut self, group: &str, then: Then) -> Task<Message> {
        match then {
            Then::Stay => {}
            Then::Unload(rest) => {
                self.unload_from_window(group);
                self.unload_partials(rest);
            }
            Then::Load(file) => self.load_in_window(*file),
        }
        Task::none()
    }

    /// Unload the partial files of `groups` in the Customize window's
    /// working copy, one by one: at one with unsaved changes it asks, and
    /// the rest follow the answer.
    pub(in crate::app) fn unload_partials(&mut self, groups: Vec<String>) {
        let mut groups = groups.into_iter();
        while let Some(group) = groups.next() {
            if self.unsaved_in_window(&group) {
                let rest = Then::Unload(groups.collect());
                self.ask_in_customize(Dialog::UnsavedPartial(group, rest));
                return;
            }
            self.unload_from_window(&group);
        }
    }

    /// Whether the Customize window's working copy has changes of `group`
    /// that are not in its file.
    fn unsaved_in_window(&self, group: &str) -> bool {
        self.cui_editor
            .as_ref()
            .and_then(|state| state.draft.as_ref())
            .is_some_and(|draft| draft.cui.unsaved(group))
    }

    fn unload_from_window(&mut self, group: &str) {
        let draft = self
            .cui_editor
            .as_mut()
            .and_then(|state| state.draft.as_mut());
        if draft.is_some_and(|draft| draft.cui.unload_partial(group)) {
            self.command_line.push_output(&crate::tr!(
                "cui",
                "unloaded",
                group = group.to_string()
            ));
        }
    }

    /// A partial file read while the Customize window is open: in its
    /// working copy (Apply puts it in effect), asking first when it takes
    /// the place of one with unsaved changes. Whether it is in.
    pub(in crate::app) fn take_in_partial(&mut self, file: LoadedFile) -> bool {
        if self.unsaved_in_window(&file.file.group) {
            let group = file.file.group.clone();
            let then = Then::Load(Box::new(file));
            self.ask_in_customize(Dialog::UnsavedPartial(group, then));
            return false;
        }
        self.load_in_window(file);
        true
    }

    /// Put `what` in the partial file of `group` (an edit of the Customize
    /// window): shown and picked there. A toolbar that moved stays where it
    /// is on the screen.
    pub(in crate::app) fn put_in_partial(&mut self, what: &What, group: &str) {
        let main = cui::main_cui();
        let taken = self.edit_toolboxes(|files, resolved| {
            cui::partial_move::take(files, main, resolved, what, group)
        });
        let Some(taken) = taken else {
            return;
        };
        for layout in self.prefs.toolbar_layouts.values_mut() {
            let shown = layout.shown.iter_mut().map(|(alias, _)| alias);
            for alias in shown.chain(&mut layout.z) {
                let new = taken
                    .toolbars
                    .iter()
                    .find(|(old, _)| old.eq_ignore_ascii_case(alias));
                if let Some((_, new)) = new {
                    alias.clone_from(new);
                }
            }
        }
        let Some(state) = self.cui_editor.as_mut() else {
            return;
        };
        if let What::Toolbar(_) = what {
            state.open.insert(taken.alias.clone());
            state.toolbar = Some(taken.alias);
            state.item = None;
        }
    }

    fn load_in_window(&mut self, read: LoadedFile) {
        let draft = self
            .cui_editor
            .as_mut()
            .and_then(|state| state.draft.as_mut());
        let Some(draft) = draft else {
            return;
        };
        let LoadedFile { path, file, print } = read;
        let group = file.group.clone();
        draft.cui.load_partial(file);
        draft.cui.set_origin(&group, origin_path(&path), print);
        self.command_line
            .push_output(&crate::tr!("cui", "loaded", group = group, path = path));
    }

    /// Before a command unloads the partial file of `group` or puts another
    /// in its place: with changes that are not in its file, OCS's copy is
    /// kept, and where is said. A command does not ask.
    pub(in crate::app) fn keep_unsaved_partial(&mut self, group: &str) {
        if !self.cui.unsaved(group) {
            return;
        }
        let Some(partial) = self.cui.partial(group) else {
            return;
        };
        let group = partial.group.clone();
        if let Some(path) = cui::store::keep_partial(partial) {
            self.command_line.push_info(&crate::tr!(
                "cui",
                "copy-kept",
                group = group,
                path = path
            ));
        }
    }
}
