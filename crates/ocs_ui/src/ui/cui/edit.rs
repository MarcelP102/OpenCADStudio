//! Edits of the customization in the Customize window. Each works on the
//! user's file: a shipped (or partial) toolbar edited is copied there
//! whole and changed there, as an override; "Revert to default" drops the
//! override again.

use super::{ControlKind, CuiFile, Flyout, Tool, Toolbar, ToolbarItem, ToolbarPos};

/// Why an edit was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The title is empty or holds a character other than a letter, a
    /// digit, `-`, `_` or a space.
    BadTitle,
    /// Another toolbar already has that alias.
    AliasTaken,
    /// No such toolbar or item.
    Missing,
    /// Only a toolbar of the user's own can be deleted; a shipped one is
    /// reverted or hidden.
    Shipped,
}

/// Whether `title` may name a toolbar: letters, digits, `-`, `_`, spaces.
pub fn valid_title(title: &str) -> bool {
    let title = title.trim();
    !title.is_empty()
        && title
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
}

/// An alias made from a title: lower case, words joined by `-`.
pub fn alias_for(title: &str) -> String {
    let mut alias = String::new();
    for c in title.trim().chars() {
        if c.is_alphanumeric() {
            alias.extend(c.to_lowercase());
        } else if !alias.ends_with('-') && !alias.is_empty() {
            alias.push('-');
        }
    }
    alias.trim_end_matches('-').to_string()
}

/// `base`, or `base-2`, `base-3`… whichever `taken` does not hold.
pub fn unique(base: &str, taken: impl Fn(&str) -> bool) -> String {
    if !taken(base) {
        return base.to_string();
    }
    (2..)
        .map(|n| format!("{base}-{n}"))
        .find(|candidate| !taken(candidate))
        .unwrap_or_else(|| base.to_string())
}

/// Every tool and flyout id of `file`.
fn ids(file: &CuiFile) -> Vec<String> {
    let mut out = Vec::new();
    for toolbar in &file.toolbars {
        for item in &toolbar.items {
            match item {
                ToolbarItem::Tool(tool) => out.push(tool.id.clone()),
                ToolbarItem::Flyout(flyout) => out.push(flyout.id.clone()),
                _ => {}
            }
        }
    }
    out
}

/// A fresh id for an item of toolbar `alias`.
pub fn fresh_id(resolved: &CuiFile, alias: &str, what: &str) -> String {
    let taken = ids(resolved);
    unique(&format!("{alias}.{}", alias_for(what)), |id| {
        taken.iter().any(|known| known == id)
    })
}

/// The user's copy of toolbar `alias`, made from the one in effect the
/// first time it is edited.
fn own<'u>(
    user: &'u mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
) -> Result<&'u mut Toolbar, EditError> {
    if let Some(index) = user
        .toolbars
        .iter()
        .position(|t| t.alias.eq_ignore_ascii_case(alias))
    {
        return Ok(&mut user.toolbars[index]);
    }
    let copy = resolved.toolbar(alias).cloned().ok_or(EditError::Missing)?;
    user.toolbars.push(copy);
    user.toolbars.last_mut().ok_or(EditError::Missing)
}

/// A new, empty toolbar named `title`, floating and shown: its alias.
pub fn append_toolbar(
    user: &mut CuiFile,
    resolved: &CuiFile,
    title: &str,
) -> Result<String, EditError> {
    if !valid_title(title) {
        return Err(EditError::BadTitle);
    }
    let alias = unique(&alias_for(title), |a| resolved.toolbar(a).is_some());
    user.toolbars.push(Toolbar {
        alias: alias.clone(),
        title: title.trim().to_string(),
        pos: ToolbarPos::Floating,
        display: true,
        ..Toolbar::default()
    });
    Ok(alias)
}

/// Put `item` into toolbar `alias` at `index` (the end when past it).
pub fn insert_item(
    user: &mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
    index: usize,
    item: ToolbarItem,
) -> Result<usize, EditError> {
    let toolbar = own(user, resolved, alias)?;
    let index = index.min(toolbar.items.len());
    toolbar.items.insert(index, item);
    if toolbar.has_control() {
        toolbar.rows = 1;
    }
    Ok(index)
}

/// A tool running `command`, titled `title`, with a fresh id.
pub fn new_tool(resolved: &CuiFile, alias: &str, title: &str, command: &str) -> ToolbarItem {
    ToolbarItem::Tool(Tool {
        id: fresh_id(resolved, alias, title),
        title: title.to_string(),
        command: command.to_string(),
        ..Tool::default()
    })
}

/// A flyout opening toolbar `target`, with a fresh id.
pub fn new_flyout(resolved: &CuiFile, alias: &str, target: &str) -> ToolbarItem {
    let title = resolved
        .toolbar(target)
        .map_or_else(|| target.to_string(), |t| t.title.clone());
    ToolbarItem::Flyout(Flyout {
        id: fresh_id(resolved, alias, &format!("fly-{target}")),
        title,
        target: target.to_string(),
        own_icon: None,
    })
}

/// A control item.
pub fn new_control(kind: ControlKind) -> ToolbarItem {
    ToolbarItem::Control(kind)
}

/// Take item `index` out of toolbar `alias`.
pub fn delete_item(
    user: &mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
    index: usize,
) -> Result<ToolbarItem, EditError> {
    let toolbar = own(user, resolved, alias)?;
    if index >= toolbar.items.len() {
        return Err(EditError::Missing);
    }
    Ok(toolbar.items.remove(index))
}

/// Move item `index` of toolbar `alias` one place up (`up`) or down; its
/// new index.
pub fn move_item(
    user: &mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
    index: usize,
    up: bool,
) -> Result<usize, EditError> {
    let toolbar = own(user, resolved, alias)?;
    let len = toolbar.items.len();
    if index >= len {
        return Err(EditError::Missing);
    }
    let to = if up {
        index.checked_sub(1).ok_or(EditError::Missing)?
    } else if index + 1 < len {
        index + 1
    } else {
        return Err(EditError::Missing);
    };
    toolbar.items.swap(index, to);
    Ok(to)
}

/// Replace item `index` of toolbar `alias` (a property edit).
pub fn set_item(
    user: &mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
    index: usize,
    item: ToolbarItem,
) -> Result<(), EditError> {
    let toolbar = own(user, resolved, alias)?;
    let slot = toolbar.items.get_mut(index).ok_or(EditError::Missing)?;
    *slot = item;
    Ok(())
}

/// Change toolbar `alias`'s own properties (title, position, rows…) to
/// those of `props`; its items stay. A new alias must be free.
pub fn set_toolbar(
    user: &mut CuiFile,
    resolved: &CuiFile,
    alias: &str,
    props: &Toolbar,
) -> Result<(), EditError> {
    if !valid_title(&props.title) {
        return Err(EditError::BadTitle);
    }
    let renamed = !props.alias.eq_ignore_ascii_case(alias);
    if renamed && (props.alias.trim().is_empty() || resolved.toolbar(&props.alias).is_some()) {
        return Err(EditError::AliasTaken);
    }
    let toolbar = own(user, resolved, alias)?;
    toolbar.alias = props.alias.trim().to_string();
    toolbar.title = props.title.trim().to_string();
    toolbar.pos = props.pos;
    toolbar.display = props.display;
    toolbar.rows = if toolbar.has_control() {
        1
    } else {
        props.rows.max(1)
    };
    toolbar.x = props.x;
    toolbar.y = props.y;
    toolbar.flyout_only = props.flyout_only;
    Ok(())
}

/// Drop the user's override of toolbar `alias`: the shipped one shows
/// again. Answers whether there was one.
pub fn revert_toolbar(user: &mut CuiFile, main: &CuiFile, alias: &str) -> bool {
    if main.toolbar(alias).is_none() {
        return false;
    }
    let before = user.toolbars.len();
    user.toolbars
        .retain(|t| !t.alias.eq_ignore_ascii_case(alias));
    before != user.toolbars.len()
}

/// Delete a toolbar of the user's own.
pub fn delete_toolbar(user: &mut CuiFile, main: &CuiFile, alias: &str) -> Result<(), EditError> {
    if main.toolbar(alias).is_some() {
        return Err(EditError::Shipped);
    }
    let before = user.toolbars.len();
    user.toolbars
        .retain(|t| !t.alias.eq_ignore_ascii_case(alias));
    if before == user.toolbars.len() {
        return Err(EditError::Missing);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::main_cui;
    use super::super::merge::Cui;
    use super::*;

    fn resolved(user: &CuiFile) -> CuiFile {
        Cui::new(main_cui().clone(), Vec::new(), user.clone())
            .resolved()
            .clone()
    }

    #[test]
    fn titles_and_aliases() {
        assert!(valid_title("My Toolbar_2-x"));
        assert!(!valid_title("  "));
        assert!(!valid_title("Bad/name"));
        assert_eq!(alias_for(" My  Toolbar "), "my-toolbar");
        assert_eq!(unique("draw", |a| a == "draw" || a == "draw-2"), "draw-3");
    }

    #[test]
    fn a_new_toolbar_gets_items_in_order() {
        let mut user = CuiFile::default();
        let r = resolved(&user);
        let alias = append_toolbar(&mut user, &r, "My Toolbar").unwrap();
        assert_eq!(alias, "my-toolbar");
        assert_eq!(
            append_toolbar(&mut user, &r, "Bad/Name"),
            Err(EditError::BadTitle)
        );
        let r = resolved(&user);
        let line = new_tool(&r, &alias, "Line", "LINE");
        insert_item(&mut user, &r, &alias, 0, line).unwrap();
        let r = resolved(&user);
        insert_item(&mut user, &r, &alias, 9, ToolbarItem::Separator).unwrap();
        let r = resolved(&user);
        let zoom = new_flyout(&r, &alias, "fly-zoom");
        insert_item(&mut user, &r, &alias, 1, zoom).unwrap();
        let r = resolved(&user);
        insert_item(&mut user, &r, &alias, 3, new_control(ControlKind::Layer)).unwrap();
        let toolbar = resolved(&user).toolbar("my-toolbar").cloned().unwrap();
        assert!(matches!(toolbar.items[0], ToolbarItem::Tool(_)));
        assert!(matches!(toolbar.items[1], ToolbarItem::Flyout(_)));
        assert!(matches!(toolbar.items[2], ToolbarItem::Separator));
        assert!(matches!(
            toolbar.items[3],
            ToolbarItem::Control(ControlKind::Layer)
        ));

        // Move up and down, delete.
        let r = resolved(&user);
        assert_eq!(move_item(&mut user, &r, &alias, 1, true), Ok(0));
        let r = resolved(&user);
        assert_eq!(
            move_item(&mut user, &r, &alias, 0, true),
            Err(EditError::Missing)
        );
        let r = resolved(&user);
        assert!(matches!(
            delete_item(&mut user, &r, &alias, 0),
            Ok(ToolbarItem::Flyout(_))
        ));
        assert_eq!(resolved(&user).toolbar(&alias).unwrap().items.len(), 3);

        // A toolbar of the user's own can be deleted.
        assert_eq!(delete_toolbar(&mut user, main_cui(), &alias), Ok(()));
        assert!(resolved(&user).toolbar(&alias).is_none());
    }

    #[test]
    fn a_shipped_toolbar_is_overridden_and_reverted() {
        let mut user = CuiFile::default();
        let r = resolved(&user);
        let before = r.toolbar("draw").unwrap().items.len();
        insert_item(&mut user, &r, "draw", 0, ToolbarItem::Separator).unwrap();
        assert_eq!(user.toolbars.len(), 1, "the whole toolbar is copied");
        assert_eq!(
            resolved(&user).toolbar("draw").unwrap().items.len(),
            before + 1
        );
        assert_eq!(
            delete_toolbar(&mut user, main_cui(), "draw"),
            Err(EditError::Shipped)
        );
        assert!(revert_toolbar(&mut user, main_cui(), "draw"));
        assert_eq!(resolved(&user).toolbar("draw").unwrap().items.len(), before);
    }

    #[test]
    fn toolbar_properties_and_a_unique_alias() {
        let mut user = CuiFile::default();
        let r = resolved(&user);
        let alias = append_toolbar(&mut user, &r, "Mine").unwrap();
        let r = resolved(&user);
        let mut props = r.toolbar(&alias).unwrap().clone();
        props.alias = "draw".into();
        assert_eq!(
            set_toolbar(&mut user, &r, &alias, &props),
            Err(EditError::AliasTaken)
        );
        props.alias = "mine-2".into();
        props.title = "Mine Two".into();
        props.rows = 3;
        props.pos = ToolbarPos::Left;
        set_toolbar(&mut user, &r, &alias, &props).unwrap();
        let t = resolved(&user).toolbar("mine-2").cloned().unwrap();
        assert_eq!(
            (t.title.as_str(), t.rows, t.pos),
            ("Mine Two", 3, ToolbarPos::Left)
        );
        // A control keeps it to one row.
        let r = resolved(&user);
        insert_item(&mut user, &r, "mine-2", 0, new_control(ControlKind::Color)).unwrap();
        assert_eq!(resolved(&user).toolbar("mine-2").unwrap().rows, 1);
    }

    #[test]
    fn a_new_item_gets_an_id_no_other_has() {
        let r = resolved(&CuiFile::default());
        let ToolbarItem::Tool(tool) = new_tool(&r, "fly-circle", "Circle", "CIRCLE") else {
            panic!()
        };
        // fly-circle.circle is taken by the shipped flyout's tool.
        assert_eq!(tool.id, "fly-circle.circle-2");
    }
}
