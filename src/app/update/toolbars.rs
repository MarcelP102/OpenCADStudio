//! The toolbars' state: which workspace is current and its toolbar layout.

use crate::app::OpenCADStudio;
use crate::ui::cui::ButtonSize;
use crate::ui::toolbars::{Placement, Side, ToolbarLayout};

impl OpenCADStudio {
    /// The current workspace's name in the customization file.
    pub(crate) fn workspace_name(&self) -> String {
        if self.prefs.ribbon_closed {
            "classic".to_string()
        } else {
            "ribbon".to_string()
        }
    }

    /// The current workspace's toolbar layout; the customization file's
    /// defaults when it has none yet.
    pub(crate) fn toolbar_layout(&self) -> ToolbarLayout {
        let name = self.workspace_name();
        match self.prefs.toolbar_layouts.get(&name) {
            Some(layout) => layout.clone(),
            None => self.seeded_layout(&name),
        }
    }

    fn seeded_layout(&self, name: &str) -> ToolbarLayout {
        self.cui
            .resolved()
            .workspace(name)
            .map(ToolbarLayout::seed)
            .unwrap_or_default()
    }

    /// The current workspace's toolbar layout to change (seeded first).
    pub(crate) fn toolbar_layout_mut(&mut self) -> &mut ToolbarLayout {
        let name = self.workspace_name();
        if !self.prefs.toolbar_layouts.contains_key(&name) {
            let seeded = self.seeded_layout(&name);
            self.prefs.toolbar_layouts.insert(name.clone(), seeded);
        }
        self.prefs.toolbar_layouts.entry(name).or_default()
    }

    /// The tool button size of the current workspace.
    pub(crate) fn toolbar_button_size(&self) -> ButtonSize {
        self.cui
            .resolved()
            .workspace(&self.workspace_name())
            .map(|workspace| workspace.button_size)
            .unwrap_or_default()
    }

    /// Whether the toolbar bands show: not on a clean screen or the Start
    /// tab.
    pub(crate) fn toolbars_visible(&self) -> bool {
        !self.clean_screen_saved.clean_screen && !self.tabs[self.active_tab].is_start
    }

    /// Show toolbar `alias` where `placement` says, or at its default place
    /// (kept where it is when already shown).
    pub(crate) fn show_toolbar(&mut self, alias: &str, placement: Option<Placement>) {
        let placement = match placement {
            Some(placement) => placement,
            None => {
                if self.toolbar_layout().is_shown(alias) {
                    return;
                }
                let default =
                    self.cui.resolved().toolbar(alias).map(|toolbar| {
                        match Side::from_pos(toolbar.pos) {
                            Some(side) => self.dock_at_end(side),
                            None => float_at(toolbar.x, toolbar.y),
                        }
                    });
                default.unwrap_or_else(|| float_at(0.0, 0.0))
            }
        };
        self.toolbar_layout_mut().show(alias, placement);
    }

    pub(crate) fn hide_toolbar(&mut self, alias: &str) -> bool {
        self.toolbar_layout_mut().hide(alias)
    }

    /// Docked at the end of the innermost row of `side` (it wraps into a
    /// row of its own when there is no room).
    pub(crate) fn dock_at_end(&self, side: Side) -> Placement {
        let row = self
            .toolbar_layout()
            .shown
            .iter()
            .filter_map(|(_, placement)| match placement {
                Placement::Docked { side: s, row, .. } if *s == side => Some(*row),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        Placement::Docked {
            side,
            row,
            offset: 1.0e6,
        }
    }
}

/// Floating with its corner at (`x`, `y`); a toolbar with no place of its
/// own floats near the top left of the drawing.
pub(crate) fn float_at(x: f32, y: f32) -> Placement {
    let (x, y) = if x == 0.0 && y == 0.0 {
        (80.0, 160.0)
    } else {
        (x, y)
    };
    Placement::Floating { x, y, cols: 0 }
}
