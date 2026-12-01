//! Customization commands: CUILOAD and CUIUNLOAD load and unload partial
//! customization files.

use iced::Task;

use crate::app::OpenCADStudio;
use crate::ui::cui;
use crate::ui::message::Message;

/// A CUILOAD reader: the file's customization, or why it cannot be read.
pub(in crate::app) fn read_partial(path: &str) -> Result<cui::CuiFile, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > cui::store::MAX_PARTIAL_BYTES as u64 {
        return Err(crate::tr!("cui", "too-large"));
    }
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file = cui::xml::read(&text).map_err(|e| e.to_string())?;
    if file.group.trim().is_empty() {
        return Err(crate::tr!("cui", "no-group"));
    }
    Ok(file)
}

impl OpenCADStudio {
    /// List the loaded partial groups on the command line.
    fn list_partial_groups(&mut self) {
        let groups: Vec<String> = self
            .cui
            .partials()
            .iter()
            .map(|partial| partial.group.clone())
            .collect();
        if groups.is_empty() {
            self.command_line
                .push_output(&crate::tr!("cui", "no-groups"));
        } else {
            self.command_line
                .push_output(&crate::tr!("cui", "groups", groups = groups.join(", ")));
        }
    }

    /// Load a partial file read by CUILOAD, keep a copy, and say so.
    pub(in crate::app) fn finish_partial_load(
        &mut self,
        path: &str,
        file: Result<cui::CuiFile, String>,
    ) {
        match file {
            Ok(file) => {
                let group = file.group.clone();
                self.cui.load_partial(file);
                if let Err(error) = cui::store::save_partials(self.cui.partials()) {
                    self.command_line
                        .push_error(&crate::tr!("cui", "save-failed", error = error));
                }
                self.command_line.push_output(&crate::tr!(
                    "cui",
                    "loaded",
                    group = group,
                    path = path.to_string()
                ));
            }
            Err(error) => self.command_line.push_error(&crate::tr!(
                "cui",
                "load-failed",
                path = path.to_string(),
                error = error
            )),
        }
    }
}

/// CUILOAD [path]: load a partial customization file. Without a path it
/// lists the loaded groups and asks for a file.
fn start_cuiload(app: &mut OpenCADStudio, command_text: &str, _i: usize) -> Option<Task<Message>> {
    let path = command_text
        .get("CUILOAD".len()..)
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    if path.is_empty() {
        app.list_partial_groups();
        #[cfg(target_arch = "wasm32")]
        {
            app.command_line.push_info(&crate::tr!("cui", "web-upload"));
            return Some(Task::none());
        }
        #[cfg(not(target_arch = "wasm32"))]
        return Some(Task::perform(
            async {
                let handle = crate::sys::file_dialog()
                    .add_filter("Customization (*.cui)", &["cui", "xml"])
                    .pick_file()
                    .await?;
                let path = crate::sys::handle_path(&handle).display().to_string();
                let file = read_partial(&path);
                Some((path, file))
            },
            |picked| match picked {
                Some((path, file)) => Message::Cui(cui::Msg::Loaded(path, file)),
                None => Message::Noop,
            },
        ));
    }
    let worker_path = path.clone();
    Some(crate::app::update::background_task(
        "CUILOAD",
        move || read_partial(&worker_path),
        move |file| Message::Cui(cui::Msg::Loaded(path, file)),
    ))
}

inventory::submit!(crate::app::commands::AppCommandStart {
    names: &["CUILOAD"],
    start: start_cuiload,
});

inventory::submit!(crate::app::commands::AppCommandPrefix {
    prefix: "CUILOAD ",
    start: start_cuiload,
});

/// CUIUNLOAD <group>: unload a partial customization file. Without a group
/// it lists the loaded ones.
fn start_cuiunload(
    app: &mut OpenCADStudio,
    command_text: &str,
    _i: usize,
) -> Option<Task<Message>> {
    let group = command_text
        .get("CUIUNLOAD".len()..)
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .to_string();
    if group.is_empty() {
        app.list_partial_groups();
        app.command_line
            .push_info(&crate::tr!("cui", "unload-usage"));
        return Some(Task::none());
    }
    if app.cui.unload_partial(&group) {
        if let Err(error) = cui::store::save_partials(app.cui.partials()) {
            app.command_line
                .push_error(&crate::tr!("cui", "save-failed", error = error));
        }
        app.command_line
            .push_output(&crate::tr!("cui", "unloaded", group = group));
    } else {
        app.command_line
            .push_error(&crate::tr!("cui", "not-loaded", group = group));
    }
    Some(Task::none())
}

inventory::submit!(crate::app::commands::AppCommandStart {
    names: &["CUIUNLOAD"],
    start: start_cuiunload,
});

inventory::submit!(crate::app::commands::AppCommandPrefix {
    prefix: "CUIUNLOAD ",
    start: start_cuiunload,
});

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;

    fn partial_file(group: &str) -> std::path::PathBuf {
        let path =
            std::env::temp_dir().join(format!("ocs-cuiload-{group}-{}.cui", std::process::id()));
        std::fs::write(
            &path,
            format!(
                "<CustomizationGroup name=\"{group}\">\
                 <Toolbar alias=\"Blocks\" title=\"Blocks\"><Tool id=\"a\" title=\"Line\" command=\"LINE\"/></Toolbar>\
                 </CustomizationGroup>"
            ),
        )
        .expect("write the partial file");
        path
    }

    /// CUILOAD reads off the UI thread, adds the group's toolbars and keeps
    /// it; CUIUNLOAD takes it away again.
    #[test]
    fn cuiload_and_cuiunload_add_and_remove_a_group() {
        let mut app = OpenCADStudio::new_for_test();
        app.automation_op(r#"{"op":"new"}"#);
        let path = partial_file("ETEST");
        let shown = path.display().to_string();
        let task = app.dispatch_command(&format!("CUILOAD {shown}"));
        assert!(app.cui.resolved().toolbar("ETEST:Blocks").is_none());
        app.drive_headless_task(task).expect("the read task");
        assert!(
            app.cui.resolved().toolbar("ETEST:Blocks").is_some(),
            "{}",
            app.command_line.history_plain_text()
        );
        assert!(crate::ui::cui::store::load()
            .cui
            .partials()
            .iter()
            .any(|p| p.group == "ETEST"));

        let _ = app.dispatch_command("CUIUNLOAD ETEST");
        assert!(app.cui.resolved().toolbar("ETEST:Blocks").is_none());
        let _ = app.dispatch_command("CUIUNLOAD ETEST");
        assert!(app.command_line.history_plain_text().contains("ETEST"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_broken_partial_file_is_reported() {
        let path = std::env::temp_dir().join(format!("ocs-cuiload-bad-{}.cui", std::process::id()));
        std::fs::write(&path, "<CustomizationGroup name=\"X\">\n<Toolbar>").unwrap();
        let err = super::read_partial(&path.display().to_string()).expect_err("broken");
        assert!(err.contains("line"), "{err}");
        let _ = std::fs::remove_file(path);
    }
}
