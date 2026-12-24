//! CUIEXPORT and CUIIMPORT: the user's own customizations to a file, and
//! from one. A file of keyboard shortcuts as text (`.txt`) goes both ways
//! too.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui::{self, share};
use crate::ui::message::Message;

/// The path after the command `name` in `text`, without quotes.
fn path_after(text: &str, name: &str) -> String {
    text.get(name.len()..)
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string()
}

/// Whether `path` ends in `.kind`.
fn is_kind(path: &str, kind: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(kind))
}

/// The group of an exported file: its name.
fn group_of(path: &std::path::Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().trim().to_string())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "custom".to_string())
}

/// The file name the save dialog starts with.
const EXPORT_NAME: &str = "my-customizations.cui";

impl OpenCADStudio {
    /// The user's own customizations as the text of a file of group
    /// `group`: with the Customize window open, as it shows them. `None`
    /// (said on the command line) when there are none or they are too much.
    fn exported_customizations(&mut self, group: &str) -> Option<String> {
        self.with_cui_draft(|app| {
            let user = app.cui.user();
            let (pictures, gone) = share::read_pictures(user);
            let shared = share::Shared {
                partials: app.cui.partials().iter().map(|p| p.group.clone()).collect(),
                aliases: app.own_aliases(),
                keys: app.own_setting_keys(),
                pictures,
            };
            if !cui::store::holds_changes(user)
                && shared.aliases.is_empty()
                && shared.keys.is_empty()
            {
                app.command_line
                    .push_info(&crate::tr!("cui", "export-nothing"));
                return None;
            }
            for name in gone {
                app.command_line.push_error(&crate::tr!(
                    "cui",
                    "export-missing-picture",
                    name = name
                ));
            }
            let text = share::pack(user, &shared, group);
            if text.len() > cui::store::MAX_PARTIAL_BYTES {
                app.command_line.push_error(&cui::store::too_large());
                return None;
            }
            Some(text)
        })
    }

    /// Export…: the user's own customizations to a file they pick (the
    /// browser downloads it).
    pub(in crate::app) fn export_customizations(&mut self) -> Task<Message> {
        #[cfg(target_arch = "wasm32")]
        {
            let group = group_of(std::path::Path::new(EXPORT_NAME));
            if let Some(text) = self.exported_customizations(&group) {
                crate::sys::download_bytes(EXPORT_NAME, text.as_bytes());
            }
            Task::none()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let filter = cui::save_filter();
            Task::perform(
                async move {
                    let handle = crate::sys::file_dialog()
                        .set_file_name(EXPORT_NAME)
                        .add_filter(filter.as_str(), &["cui"])
                        .save_file()
                        .await?;
                    Some(crate::sys::handle_path(&handle).display().to_string())
                },
                |path| match path {
                    Some(path) => Message::Cui(cui::Msg::ExportTo(path)),
                    None => Message::Noop,
                },
            )
        }
    }

    /// Write the user's own customizations to `path` (`.cui` when it has no
    /// ending).
    pub(in crate::app) fn export_customizations_to(&mut self, path: &str) {
        let mut path = std::path::PathBuf::from(path);
        if path.extension().is_none() {
            path.set_extension("cui");
        }
        let Some(text) = self.exported_customizations(&group_of(&path)) else {
            return;
        };
        let shown = path.display().to_string();
        match std::fs::write(&path, text) {
            Ok(()) => self
                .command_line
                .push_output(&crate::tr!("cui", "exported", path = shown)),
            Err(e) => self.push_export_error(&shown, &e.to_string()),
        }
    }

    fn push_export_error(&mut self, path: &str, e: &str) {
        self.command_line
            .push_error(crate::tf!("CUIEXPORT: cannot write \"{path}\": {e}").as_ref());
    }

    /// Write the keyboard shortcuts to `path` as "KEY COMMAND" lines.
    fn export_shortcut_text(&mut self, path: &str) {
        let bindings = &self.shortcut_editor.shortcut_bindings;
        let mut keys: Vec<(&String, &String)> = bindings.iter().collect();
        keys.sort();
        let text: String = keys.iter().map(|(k, v)| format!("{k} {v}\n")).collect();
        let count = keys.len();
        match std::fs::write(path, text) {
            Ok(()) => self.command_line.push_output(
                crate::tf!("CUIEXPORT: wrote {count} shortcut(s) to \"{path}\".").as_ref(),
            ),
            Err(e) => self.push_export_error(path, &e.to_string()),
        }
    }
}

/// CUIEXPORT [path]: the user's own customizations to a file. Without a
/// path it asks for one; a `.txt` gets the keyboard shortcuts as text.
fn start_cuiexport(
    app: &mut OpenCADStudio,
    command_text: &str,
    _i: usize,
) -> Option<Task<Message>> {
    let path = path_after(command_text, "CUIEXPORT");
    if path.is_empty() {
        return Some(app.export_customizations());
    }
    if is_kind(&path, "txt") {
        app.export_shortcut_text(&path);
    } else {
        app.export_customizations_to(&path);
    }
    Some(app.finish_dispatch(command_text))
}

inventory::submit!(crate::app::commands::AppCommandStart {
    names: &["CUIEXPORT"],
    start: start_cuiexport,
    internal: false,
});

inventory::submit!(crate::app::commands::AppCommandPrefix {
    prefix: "CUIEXPORT ",
    start: start_cuiexport,
});

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh OCS has nothing of the user's own to export; an alias added
    /// and a key taken out are, and they are all the file lists.
    #[test]
    fn only_the_users_own_customizations_are_exported() {
        let mut app = OpenCADStudio::new_for_test();
        app.cui.set_user(cui::CuiFile::default());
        assert_eq!(app.exported_customizations("mine"), None);

        app.command_aliases.insert("QQ".into(), "LINE".into());
        let key = app.shortcut_editor.shortcut_bindings.keys().min().cloned();
        let key = key.expect("OCS has shortcuts");
        app.shortcut_editor.shortcut_bindings.remove(&key);
        let text = app.exported_customizations("mine").expect("an export");
        let mut file = cui::xml::read(&text).expect("it reads");
        assert_eq!(file.group, "mine");
        let shared = share::unpack(&mut file).expect("an exported file");
        let only = |name: &str, command: &str| {
            std::collections::BTreeMap::from([(name.to_string(), command.to_string())])
        };
        assert_eq!(shared.aliases, only("QQ", "LINE"));
        assert_eq!(shared.keys, only(&key, ""));
    }
}
