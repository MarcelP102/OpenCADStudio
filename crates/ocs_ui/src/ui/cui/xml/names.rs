//! The words the file uses: control names, shortcut keys, right-click menu
//! aliases.

use crate::ui::cui::ControlKind;

/// The name the file gives control `kind`.
pub fn control_name(kind: ControlKind) -> &'static str {
    match kind {
        ControlKind::Layer => "LayerControl",
        ControlKind::Color => "OPTColorControl",
        ControlKind::Linetype => "LineTypeControl",
        ControlKind::Lineweight => "LineWeightControl",
        ControlKind::PlotStyle => "PlotStyleControl",
        ControlKind::TextStyle => "TextStyleControl",
        ControlKind::DimStyle => "DimensionStyleControl",
        ControlKind::TableStyle => "TableStyleControl",
        ControlKind::MleaderStyle => "MLeaderStyleControl",
        ControlKind::VisualStyle => "VisualStyleControl",
        ControlKind::NamedView => "ViewControl",
        ControlKind::Ucs => "UCSControl",
        ControlKind::Workspace => "WorkspaceControl",
        ControlKind::ViewportScale => "ViewportScaleControl",
        ControlKind::UndoList => "UndoListControl",
        ControlKind::RedoList => "RedoListControl",
        ControlKind::SwitchWindows => "SwitchWindowsControl",
        ControlKind::UserInterface => "UserInterfaceControl",
        ControlKind::DimLayer => "DimLayerControl",
        ControlKind::MleaderLayer => "MLeaderLayerControl",
        ControlKind::CenterLayer => "CenterLayerControl",
    }
}

/// The control the file names `name`; `None` for one OCS lacks.
pub fn control_from_name(name: &str) -> Option<ControlKind> {
    let name = name.trim();
    ControlKind::ALL
        .into_iter()
        .find(|kind| control_name(*kind).eq_ignore_ascii_case(name))
}

/// Whether `alias` names a right-click menu rather than a pull-down one.
pub fn is_shortcut_menu_alias(alias: &str) -> bool {
    use crate::ui::cui::shortcut;
    let alias = alias.trim();
    shortcut::FIXED
        .iter()
        .any(|a| a.eq_ignore_ascii_case(alias))
        || shortcut::object_kind(&alias.to_ascii_uppercase()).is_some()
}

/// The command a macro starts: `^C^C_ZOOM _E` → `ZOOM`.
pub fn cli_command(macro_: &str) -> String {
    let mut text = macro_.trim();
    while let Some(rest) = text.strip_prefix("^C").or_else(|| text.strip_prefix("^c")) {
        text = rest;
    }
    text.trim_start_matches(['_', '.', '\'', '-', '+', ' '])
        .split([' ', ';'])
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase()
}

/// A label without its DIESEL: `$(if,$(getvar,GRIDMODE),!.,)&Grid` →
/// `&Grid`. The expressions tick or grey out an item from system variables
/// OCS does not keep, so they are left out, with the marks they would have
/// made (`!.` a tick, `~` greyed out). A label without any comes back as it is.
pub fn without_diesel(label: &str) -> std::borrow::Cow<'_, str> {
    if !label.contains("$(") && !label.starts_with(['~', '!']) {
        return std::borrow::Cow::Borrowed(label);
    }
    let mut out = String::with_capacity(label.len());
    let mut rest = label;
    while let Some(start) = rest.find("$(") {
        out.push_str(&rest[..start]);
        let mut depth = 0usize;
        let mut end = rest.len();
        for (i, c) in rest[start + 1..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = start + 1 + i + 1;
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    let mut text = out.as_str();
    loop {
        if let Some(after) = text.strip_prefix("!.") {
            text = after;
        } else if let Some(after) = text.strip_prefix('~') {
            text = after;
        } else {
            break;
        }
    }
    std::borrow::Cow::Owned(text.to_string())
}

/// The command line OCS runs for a macro: `^C^C_polysolid;_E;^S` →
/// `POLYSOLID E`. The cancels, control codes and the `_` and `.` that mark
/// an untranslated or built-in word go (a `'` stays: the command runs
/// transparently); `;` and spaces separate answers; the line stops at
/// the first pause (`\`), where OCS leaves the command at its prompt. A line
/// without macro marks comes back as it is. `None` for a macro OCS cannot
/// run as a line: a menu swap or DIESEL (`$M=…`), or only cancels.
pub fn macro_line(macro_: &str) -> Option<String> {
    let mut text = macro_.trim().trim_start_matches('*');
    loop {
        let rest = text.trim_start();
        match rest.get(..2) {
            Some(head) if head.eq_ignore_ascii_case("^C") => text = &rest[2..],
            _ => break,
        }
    }
    let text = text.trim_start();
    if text.starts_with('$') {
        return None;
    }
    if text.starts_with('(') {
        return Some(text.to_string());
    }
    let text = text.split('\\').next().unwrap_or_default();
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            // A control code: `^S` (select), `^P` (echo), `^M` (Enter).
            '^' => match chars.next() {
                Some('M' | 'm') => plain.push(' '),
                _ => {}
            },
            ';' => plain.push(' '),
            c => plain.push(c),
        }
    }
    let mut words = plain.split_whitespace();
    let first = words.next()?;
    let quote = if first.starts_with('\'') { "'" } else { "" };
    let first = first.trim_start_matches(['_', '.', '\'']);
    if first.is_empty() {
        return None;
    }
    // Commands and the keywords marked `_` are looked up in capitals; other
    // words (a layer's name) stay as written.
    let first = format!("{quote}{}", first.to_ascii_uppercase());
    let line = std::iter::once(first)
        .chain(words.map(|word| match word.strip_prefix('_') {
            Some(keyword) => keyword.to_ascii_uppercase(),
            None => word.to_string(),
        }))
        .collect::<Vec<_>>()
        .join(" ");
    Some(line)
}

/// A shortcut as the file writes it: the modifiers (`Ctrl+Shift`), and
/// the key, a character or a named key (`F1`, `Del`).
pub struct KeyCombo {
    pub modifiers: String,
    pub key: String,
}

impl KeyCombo {
    /// From the text a menu shows, e.g. `Ctrl+Shift+S`.
    pub fn from_text(text: &str) -> Option<KeyCombo> {
        let text = text.trim();
        // A `+` key itself: `Ctrl++`.
        let (modifiers, key) = match text.strip_suffix("++") {
            Some(mods) => (mods, "+"),
            None => match text.rsplit_once('+') {
                Some((mods, key)) => (mods, key),
                None => ("", text),
            },
        };
        (!key.is_empty()).then(|| KeyCombo {
            modifiers: modifiers.to_string(),
            key: key.to_string(),
        })
    }

    /// The text a menu shows.
    pub fn text(&self) -> String {
        if self.modifiers.is_empty() {
            self.key.clone()
        } else {
            format!("{}+{}", self.modifiers, self.key)
        }
    }

    /// A single character is written as one, a named key as a virtual key.
    pub fn is_char(&self) -> bool {
        self.key.chars().count() == 1
    }
}
