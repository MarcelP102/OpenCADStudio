//! Where the user's customization file, a main file the user loaded and the
//! loaded partial files are kept: `cui/user.cui`, `cui/main.cui` and
//! `cui/partials/` in the config folder on the
//! desktop, browser storage on the web. A partial file is kept as a copy,
//! so it stays loaded when the original moves.

use super::merge::Cui;
use super::{main_cui, xml, CuiFile};

/// The largest partial file CUILOAD takes: the files other programs write
/// run to a few MB, and browser storage is small.
#[cfg(not(target_arch = "wasm32"))]
pub const MAX_PARTIAL_BYTES: usize = 8 << 20;
#[cfg(target_arch = "wasm32")]
pub const MAX_PARTIAL_BYTES: usize = 1 << 20;

/// What was read, and what could not be.
pub struct Loaded {
    pub cui: Cui,
    /// One line per file that could not be read; the shipped file stands
    /// in for a broken user file.
    pub problems: Vec<String>,
}

/// Read the user's file and the partial files, on top of the shipped one.
pub fn load() -> Loaded {
    let mut problems = Vec::new();
    let user = match read_user_text() {
        None => CuiFile::default(),
        Some(text) => match xml::read(&text) {
            Ok(file) => file,
            Err(err) => {
                // Kept aside before the next edit writes over it (a file of
                // a later version, say).
                keep_unread("user.cui", &text);
                problems.push(format!("user.cui: {err}"));
                CuiFile::default()
            }
        },
    };
    let mut partials = Vec::new();
    for (name, text) in read_partial_texts() {
        match xml::read(&text) {
            Ok(file) => partials.push(file),
            Err(err) => {
                keep_unread(&name, &text);
                problems.push(format!("{name}: {err}"));
            }
        }
    }
    let mut cui = Cui::new(main_cui().clone(), partials, user);
    // A main file the user loaded in place of the shipped one.
    if let Some(text) = read_main_text() {
        match xml::read(&text) {
            Ok(main) => cui.set_main(Some(main)),
            Err(err) => {
                keep_unread("main.cui", &text);
                problems.push(format!("main.cui: {err}"));
            }
        }
    }
    Loaded { cui, problems }
}

/// Keep the main file the user loaded, or drop it (`None`): the one that
/// comes with OCS is used again.
pub fn save_main(main: Option<&CuiFile>) -> Result<(), String> {
    write_main_text(main.map(xml::write).as_deref())
}

/// Where the user's file is kept, as shown: its path on the desktop.
#[cfg(not(target_arch = "wasm32"))]
pub fn user_file() -> Option<std::path::PathBuf> {
    disk::folder().map(|folder| folder.join("user.cui"))
}

/// Where the user's file is kept: the browser's storage.
#[cfg(target_arch = "wasm32")]
pub fn user_file() -> Option<std::path::PathBuf> {
    None
}

/// Save the user's file. An empty file is removed instead.
pub fn save_user(user: &CuiFile) -> Result<(), String> {
    let empty = user.commands.is_empty()
        && user.toolboxes.is_empty()
        && user.toolbars.is_empty()
        && user.menus.is_empty()
        && user.shortcut_menus.is_empty()
        && user.qat.is_none()
        && user.workspaces.is_empty()
        && user.workspace_list.is_none()
        && user.ribbon_panels.is_empty()
        && user.ribbon_tabs.is_empty()
        && user.accelerators.is_empty()
        && user.extra.is_empty();
    let text = (!empty).then(|| xml::write(user));
    write_user_text(text.as_deref())
}

/// Where the copy of the partial file of group `group` is kept, as shown:
/// its path on the desktop.
#[cfg(not(target_arch = "wasm32"))]
pub fn partial_file(group: &str) -> Option<std::path::PathBuf> {
    disk::folder().map(|folder| {
        folder
            .join("partials")
            .join(format!("{}.cui", file_stem(group)))
    })
}

/// Where the copy of a partial file is kept: the browser's storage.
#[cfg(target_arch = "wasm32")]
pub fn partial_file(_group: &str) -> Option<std::path::PathBuf> {
    None
}

/// Save the loaded partial files, in load order.
pub fn save_partials(partials: &[CuiFile]) -> Result<(), String> {
    let texts: Vec<(String, String)> = partials
        .iter()
        .map(|partial| (partial.group.clone(), xml::write(partial)))
        .collect();
    write_partial_texts(&texts)
}

/// A group name as a file name: letters, digits, `-` and `_` kept.
fn file_stem(group: &str) -> String {
    let stem: String = group
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if stem.is_empty() {
        "partial".to_string()
    } else {
        stem
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod disk {
    use std::path::PathBuf;

    pub fn folder() -> Option<PathBuf> {
        crate::config::config_dir().map(|dir| dir.join("cui"))
    }

    /// The load order of the partial files, one file name per line.
    pub const ORDER: &str = "partials.txt";
}

/// A copy of the file `name` that could not be read, as `<name>.bak` beside
/// the user's file: what the next save writes does not take its place.
#[cfg(not(target_arch = "wasm32"))]
fn keep_unread(name: &str, text: &str) {
    if let Some(folder) = disk::folder() {
        let _ = std::fs::write(folder.join(format!("{name}.bak")), text);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_user_text() -> Option<String> {
    std::fs::read_to_string(disk::folder()?.join("user.cui")).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_user_text(text: Option<&str>) -> Result<(), String> {
    let folder = disk::folder().ok_or("no config folder")?;
    let path = folder.join("user.cui");
    match text {
        Some(text) => {
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            std::fs::write(&path, text).map_err(|e| e.to_string())
        }
        None => match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_main_text() -> Option<String> {
    std::fs::read_to_string(disk::folder()?.join("main.cui")).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_main_text(text: Option<&str>) -> Result<(), String> {
    let folder = disk::folder().ok_or("no config folder")?;
    let path = folder.join("main.cui");
    match text {
        Some(text) => {
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            std::fs::write(&path, text).map_err(|e| e.to_string())
        }
        None => match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        },
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_partial_texts() -> Vec<(String, String)> {
    let Some(folder) = disk::folder() else {
        return Vec::new();
    };
    let partials = folder.join("partials");
    let Ok(order) = std::fs::read_to_string(folder.join(disk::ORDER)) else {
        return Vec::new();
    };
    order
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .filter_map(|name| {
            let text = std::fs::read_to_string(partials.join(name)).ok()?;
            Some((name.to_string(), text))
        })
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
fn write_partial_texts(texts: &[(String, String)]) -> Result<(), String> {
    let folder = disk::folder().ok_or("no config folder")?;
    let partials = folder.join("partials");
    std::fs::create_dir_all(&partials).map_err(|e| e.to_string())?;
    let mut names: Vec<String> = Vec::new();
    for (group, text) in texts {
        // Two groups whose names differ only in the characters a file name
        // cannot hold get files of their own.
        let stem = super::edit::unique(&file_stem(group), |taken| {
            names
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&format!("{taken}.cui")))
        });
        let name = format!("{stem}.cui");
        std::fs::write(partials.join(&name), text).map_err(|e| e.to_string())?;
        names.push(name);
    }
    // Copies of groups no longer loaded go.
    if let Ok(entries) = std::fs::read_dir(&partials) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".cui") && !names.contains(&name) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
    let mut order = names.join("\n");
    order.push('\n');
    std::fs::write(folder.join(disk::ORDER), order).map_err(|e| e.to_string())
}

#[cfg(target_arch = "wasm32")]
mod web {
    pub const USER_KEY: &str = "opencadstudio.cui.user";
    pub const PARTIALS_KEY: &str = "opencadstudio.cui.partials";
    pub const MAIN_KEY: &str = "opencadstudio.cui.main";

    pub fn storage() -> Option<web_sys::Storage> {
        web_sys::window().and_then(|window| window.local_storage().ok().flatten())
    }
}

/// A copy of the file `name` that could not be read, kept in the browser's
/// storage beside it.
#[cfg(target_arch = "wasm32")]
fn keep_unread(name: &str, text: &str) {
    if let Some(storage) = web::storage() {
        let _ = storage.set_item(&format!("opencadstudio.cui.{name}.bak"), text);
    }
}

#[cfg(target_arch = "wasm32")]
fn read_user_text() -> Option<String> {
    web::storage()?.get_item(web::USER_KEY).ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn write_user_text(text: Option<&str>) -> Result<(), String> {
    let storage = web::storage().ok_or("no browser storage")?;
    let done = match text {
        Some(text) => storage.set_item(web::USER_KEY, text),
        None => storage.remove_item(web::USER_KEY),
    };
    done.map_err(|_| "the browser storage is full".to_string())
}

#[cfg(target_arch = "wasm32")]
fn read_main_text() -> Option<String> {
    web::storage()?.get_item(web::MAIN_KEY).ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn write_main_text(text: Option<&str>) -> Result<(), String> {
    let storage = web::storage().ok_or("no browser storage")?;
    let done = match text {
        Some(text) => storage.set_item(web::MAIN_KEY, text),
        None => storage.remove_item(web::MAIN_KEY),
    };
    done.map_err(|_| "the browser storage is full".to_string())
}

#[cfg(target_arch = "wasm32")]
fn read_partial_texts() -> Vec<(String, String)> {
    web::storage()
        .and_then(|storage| storage.get_item(web::PARTIALS_KEY).ok().flatten())
        .and_then(|json| serde_json::from_str::<Vec<(String, String)>>(&json).ok())
        .unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
fn write_partial_texts(texts: &[(String, String)]) -> Result<(), String> {
    let storage = web::storage().ok_or("no browser storage")?;
    let json = serde_json::to_string(texts).map_err(|e| e.to_string())?;
    storage
        .set_item(web::PARTIALS_KEY, &json)
        .map_err(|_| "the browser storage is full".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_names_become_safe_file_names() {
        assert_eq!(file_stem("ET Tools/1"), "ET_Tools_1");
        assert_eq!(file_stem(""), "partial");
    }
}
