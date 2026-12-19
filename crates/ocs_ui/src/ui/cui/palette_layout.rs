//! How a workspace writes the palettes docked on one side, so that other
//! programs read it too: every palette of the side is in the side's stack
//! (`LDOCK`, `RDOCK`), its `StackZOrder` is its place in the side's icon
//! strip and its `dockyval` its place in its group (0 = top). OCS's groups
//! go in an attribute of its own, `OcsGroup`. A file without it (another
//! program's) has a group per palette at the top (`dockyval` 0); the
//! palettes below (`dockyval` 1 and up) join the group in front.

use super::workspace::WsPanel;

/// One group of a side: its palettes top to bottom, each with its share of
/// the height, and the group's width.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaletteGroup {
    pub panels: Vec<(String, f32)>,
    pub width: Option<f32>,
}

/// Where a palette of a side is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelPos {
    /// Its place in the side's icon strip (`StackZOrder`).
    pub order: u32,
    /// Its group (`OcsGroup`).
    pub group: u32,
    /// Its place in the group (`dockyval`).
    pub row: u32,
    /// Its share of the group's height (`dockheight`).
    pub height: f32,
    /// The group's width (`dockwidth`).
    pub width: Option<f32>,
}

fn weight(panel: &WsPanel) -> f32 {
    panel
        .dock_height
        .filter(|h| h.is_finite() && *h > 0.0)
        .unwrap_or(1.0)
}

fn row(panel: &WsPanel) -> u32 {
    panel
        .dock_y
        .filter(|y| y.is_finite() && *y > 0.0)
        .map_or(0, |y| y.round() as u32)
}

fn single(panel: &WsPanel) -> PaletteGroup {
    PaletteGroup {
        panels: vec![(panel.id.clone(), weight(panel))],
        width: panel.dock_width,
    }
}

/// The groups `panels` (one side's) make, and the one in front: the group
/// holding `front` (the side's `ActivePanel`), else the first.
pub fn read_side(panels: &[&WsPanel], front: Option<&str>) -> (Vec<PaletteGroup>, usize) {
    let order = |p: &&WsPanel| p.order.unwrap_or(u32::MAX);
    // OCS's own groups.
    let mut grouped: Vec<&WsPanel> = panels
        .iter()
        .copied()
        .filter(|p| p.group.is_some())
        .collect();
    grouped.sort_by_key(|p| (p.group, row(p), order(p)));
    let mut groups: Vec<PaletteGroup> = Vec::new();
    let mut last = None;
    for panel in grouped {
        if last == Some(panel.group) {
            if let Some(group) = groups.last_mut() {
                group.panels.push((panel.id.clone(), weight(panel)));
                continue;
            }
        }
        last = Some(panel.group);
        groups.push(single(panel));
    }
    // Another program's: a group per palette at the top.
    let mut rest: Vec<&WsPanel> = panels
        .iter()
        .copied()
        .filter(|p| p.group.is_none())
        .collect();
    rest.sort_by_key(|p| (row(p), order(p)));
    let (tops, below): (Vec<&WsPanel>, Vec<&WsPanel>) = rest.into_iter().partition(|p| row(p) == 0);
    let mut tops = tops;
    tops.sort_by_key(order);
    groups.extend(tops.into_iter().map(single));
    let front = front
        .and_then(|id| {
            groups
                .iter()
                .position(|g| g.panels.iter().any(|(p, _)| p.eq_ignore_ascii_case(id)))
        })
        .unwrap_or(0);
    for panel in below {
        match groups.get_mut(front) {
            Some(group) => group.panels.push((panel.id.clone(), weight(panel))),
            None => groups.push(single(panel)),
        }
    }
    (groups, front)
}

/// Where each palette of `groups` (one side's, in icon-strip order) is
/// written.
pub fn write_side(groups: &[PaletteGroup]) -> Vec<(String, PanelPos)> {
    let mut out = Vec::new();
    for (group, palettes) in groups.iter().enumerate() {
        for (row, (id, height)) in palettes.panels.iter().enumerate() {
            let pos = PanelPos {
                order: out.len() as u32,
                group: group as u32,
                row: row as u32,
                height: *height,
                width: palettes.width,
            };
            out.push((id.clone(), pos));
        }
    }
    out
}

/// How a side shows its palettes (the side stack's `Collapse`): open,
/// folded to its icons (`true`), or sliding out while the pointer is over
/// its icons (`auto`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SideFold {
    #[default]
    Open,
    Folded,
    AutoHide,
}

impl SideFold {
    pub fn from_key(key: &str) -> SideFold {
        match key.trim().to_ascii_lowercase().as_str() {
            "auto" => SideFold::AutoHide,
            "true" | "yes" | "1" | "on" => SideFold::Folded,
            _ => SideFold::Open,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            SideFold::Open => "false",
            SideFold::Folded => "true",
            SideFold::AutoHide => "auto",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel(id: &str, order: u32, row: u32, group: Option<u32>) -> WsPanel {
        WsPanel {
            id: id.into(),
            order: Some(order),
            dock_y: Some(row as f32),
            group,
            ..WsPanel::default()
        }
    }

    fn ids(groups: &[PaletteGroup]) -> Vec<Vec<&str>> {
        groups
            .iter()
            .map(|g| g.panels.iter().map(|(id, _)| id.as_str()).collect())
            .collect()
    }

    /// What OCS writes it reads back as the same groups.
    #[test]
    fn written_groups_read_back_the_same() {
        let groups = vec![
            PaletteGroup {
                panels: vec![("PROPERTIES".into(), 2.0), ("LIBRARY".into(), 1.0)],
                width: Some(300.0),
            },
            PaletteGroup {
                panels: vec![("LAYERS".into(), 1.0)],
                width: None,
            },
        ];
        let panels: Vec<WsPanel> = write_side(&groups)
            .into_iter()
            .map(|(id, pos)| WsPanel {
                id,
                order: Some(pos.order),
                group: Some(pos.group),
                dock_y: Some(pos.row as f32),
                dock_height: Some(pos.height),
                dock_width: pos.width,
                ..WsPanel::default()
            })
            .collect();
        let refs: Vec<&WsPanel> = panels.iter().rev().collect();
        let (back, front) = read_side(&refs, Some("LAYERS"));
        assert_eq!(back, groups);
        assert_eq!(front, 1);
    }

    /// Another program's side: a group per palette at the top, the ones
    /// below in the group in front.
    #[test]
    fn another_programs_lower_palettes_join_the_group_in_front() {
        let panels = [
            panel("LAYERS", 1, 0, None),
            panel("REPORT", 5, 1, None),
            panel("PROPERTIES", 0, 0, None),
        ];
        let refs: Vec<&WsPanel> = panels.iter().collect();
        let (groups, front) = read_side(&refs, Some("LAYERS"));
        assert_eq!(
            ids(&groups),
            vec![vec!["PROPERTIES"], vec!["LAYERS", "REPORT"]]
        );
        assert_eq!(front, 1);
    }
}
