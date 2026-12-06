//! The right-click menus kept in the customization file, by fixed aliases:
//! the menu with nothing selected, with a selection, while a command runs,
//! on a hot grip, the Object Snap menu (Shift+right-click), and one per
//! kind of object, added to the selection's menu when such objects are
//! picked. Their rows are menu items of the command list; what changes
//! from moment to moment (the command's keywords, Recent Input, the last
//! command in Repeat, …) the drawing adds when it shows them.
//!
//! The changes an earlier version kept for the idle menu (rows hidden,
//! arranged and added) are carried over into the user's copies of the
//! first two by [`migrate`].

use super::{Menu, MenuItem, Tool};
use crate::ui::popup::context_menu::{ContextEntry, MenuCustomization, MENU_SEPARATOR};

/// Nothing selected, no command running.
pub const DEFAULT: &str = "CMDEFAULT";
/// Something selected.
pub const EDIT: &str = "CMEDIT";
/// While a command runs.
pub const COMMAND: &str = "CMCOMMAND";
/// On a hot grip.
pub const GRIPS: &str = "GRIPS";
/// The Object Snap menu: Shift+right-click while a point is picked.
pub const SNAP: &str = "POP0";

/// The menus every file has, in the order the Customize window lists them.
pub const FIXED: [&str; 5] = [DEFAULT, EDIT, COMMAND, GRIPS, SNAP];

/// The kinds of object a menu can be made for: the key its alias carries
/// (`OBJECT_<key>`, `OBJECTS_<key>` for several) and its shown name.
pub const OBJECT_KINDS: &[(&str, &str)] = &[
    ("2DPOLYLINE", "2D Polyline"),
    ("3DFACE", "3D Face"),
    ("3DPOLYLINE", "3D Polyline"),
    ("3DSOLID", "3D Solid"),
    ("ACAD_TABLE", "Table"),
    ("ARC", "Arc"),
    ("ATTBLOCKREF", "Block with Attributes"),
    ("ATTDEF", "Attribute Definition"),
    ("BLOCKREF", "Block"),
    ("CIRCLE", "Circle"),
    ("DIMENSION", "Dimension"),
    ("ELLIPSE", "Ellipse"),
    ("HATCH", "Hatch"),
    ("IMAGE", "Raster Image"),
    ("LEADER", "Leader"),
    ("LINE", "Line"),
    ("LWPOLYLINE", "Polyline"),
    ("MLINE", "Multiline"),
    ("MTEXT", "Multiline Text"),
    ("MULTILEADER", "Multileader"),
    ("OLE2FRAME", "OLE Object"),
    ("POINT", "Point"),
    ("RAY", "Ray"),
    ("REGION", "Region"),
    ("SPLINE", "Spline"),
    ("TEXT", "Text"),
    ("TOLERANCE", "Tolerance"),
    ("VIEWPORT", "Viewport"),
    ("WIPEOUT", "Wipeout"),
    ("XLINE", "Construction Line"),
    ("XREF", "External Reference"),
];

/// The alias of the menu for objects of kind `key`: one, or `several`.
pub fn object_alias(key: &str, several: bool) -> String {
    let plural = if several { "S" } else { "" };
    format!("OBJECT{plural}_{key}")
}

/// The kind an object menu's alias names, and whether it is for several.
pub fn object_kind(alias: &str) -> Option<(&str, bool)> {
    if let Some(key) = alias.strip_prefix("OBJECTS_") {
        return Some((key, true));
    }
    alias.strip_prefix("OBJECT_").map(|key| (key, false))
}

/// The shown name of an object kind (its key when it is not listed).
pub fn kind_name(key: &str) -> &str {
    OBJECT_KINDS
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map_or(key, |(_, name)| name)
}

/// The name an earlier version gave a row of the idle menu, whatever the
/// language (its command, else its action): what hidden and arranged rows
/// were stored by.
pub fn legacy_key(tool: &Tool) -> Option<String> {
    let command = tool.command.trim().to_uppercase();
    let key = match command.as_str() {
        // The default row was never stored.
        "^C^C;" => return None,
        "ERASE" => "DeleteSelected",
        "SELECTSIMILAR" => "SelectSimilar",
        "INVERTSELECTION" => "InvertSelection",
        "DESELECT" => "DeselectAll",
        "QSELECT" => "QuickSelect",
        "PROPERTIES" => "Properties",
        "OPTIONS" => "Options",
        "U" | "_U" | "UNDO" => "Undo",
        "REDO" => "Redo",
        "DRAWORDER A" => "DrawOrderPickRef(true)",
        "DRAWORDER U" => "DrawOrderPickRef(false)",
        other => return Some(other.to_string()),
    };
    Some(key.to_string())
}

/// The key a menu entry of an earlier version's idle menu was stored by: a
/// tool's, or a submenu's alias (`Clipboard`, `DrawOrder`, `Isolate`).
fn entry_key(item: &MenuItem) -> Option<String> {
    match item {
        MenuItem::Item(tool) => legacy_key(tool),
        MenuItem::Sub(sub) => Some(sub.alias.clone()),
        MenuItem::Separator => None,
    }
}

/// The user's copies of `default` and `edit` (the shipped Default and Edit
/// menus) with `custom`'s changes: the rows it hid gone (inside submenus
/// too), its own commands added after the first separator, or the whole
/// menu in its order when it had one (rows it did not place, and did not
/// hide, at the end). Its own commands come written out whole, to be taken
/// into the command list.
pub fn migrate(custom: &MenuCustomization, default: &Menu, edit: &Menu) -> (Menu, Menu) {
    (one(custom, default), one(custom, edit))
}

fn one(custom: &MenuCustomization, shipped: &Menu) -> Menu {
    let hidden = |key: &Option<String>| key.as_ref().is_some_and(|k| custom.hidden.contains(k));
    // The shipped entries without the hidden ones, inside submenus too.
    let mut pool: Vec<MenuItem> = Vec::new();
    for item in &shipped.items {
        if hidden(&entry_key(item)) {
            continue;
        }
        let item = match item {
            MenuItem::Sub(sub) => {
                let mut sub = sub.clone();
                sub.items.retain(|i| !hidden(&entry_key(i)));
                MenuItem::Sub(sub)
            }
            other => other.clone(),
        };
        pool.push(item);
    }
    let mut n = 0usize;
    let mut own = |title: &str, command: &str| {
        n += 1;
        if command == MENU_SEPARATOR {
            return MenuItem::Separator;
        }
        MenuItem::Item(Tool {
            id: format!("{}.mine-{n}", shipped.alias.to_lowercase()),
            title: title.to_string(),
            command: command.to_string(),
            ..Tool::default()
        })
    };
    let mut items: Vec<MenuItem> = Vec::new();
    match &custom.order {
        Some(order) => {
            // The default row (Repeat) always led and was never placed.
            if let Some(at) = pool
                .iter()
                .position(|i| matches!(i, MenuItem::Item(_)) && entry_key(i).is_none())
            {
                items.push(pool.remove(at));
            }
            for entry in order {
                match entry {
                    ContextEntry::Row(key) => {
                        if let Some(at) = pool
                            .iter()
                            .position(|i| entry_key(i).as_deref() == Some(key.as_str()))
                        {
                            items.push(pool.remove(at));
                        }
                    }
                    ContextEntry::Command(title, command) => items.push(own(title, command)),
                    ContextEntry::Separator => items.push(MenuItem::Separator),
                }
            }
            items.extend(
                pool.into_iter()
                    .filter(|i| !matches!(i, MenuItem::Separator)),
            );
        }
        None => {
            let mut added = custom.custom.is_empty();
            for item in pool {
                let separator = matches!(item, MenuItem::Separator);
                items.push(item);
                if separator && !added {
                    added = true;
                    items.extend(custom.custom.iter().map(|(t, c)| own(t, c)));
                    items.push(MenuItem::Separator);
                }
            }
            if !added {
                items.extend(custom.custom.iter().map(|(t, c)| own(t, c)));
            }
        }
    }
    Menu {
        items: tidy(items),
        ..shipped.clone()
    }
}

/// No separator leads, ends or doubles up.
pub fn tidy(items: Vec<MenuItem>) -> Vec<MenuItem> {
    let mut out: Vec<MenuItem> = Vec::with_capacity(items.len());
    for item in items {
        let separator = matches!(item, MenuItem::Separator);
        if separator
            && out
                .last()
                .is_none_or(|last| matches!(last, MenuItem::Separator))
        {
            continue;
        }
        out.push(item);
    }
    if matches!(out.last(), Some(MenuItem::Separator)) {
        out.pop();
    }
    out
}
