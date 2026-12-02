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

impl OpenCADStudio {
    pub(in crate::app) fn update_toolbars(
        &mut self,
        msg: crate::ui::toolbars::Msg,
    ) -> iced::Task<crate::ui::message::Message> {
        use crate::ui::toolbars::{Gesture, Msg};
        match msg {
            Msg::Raise(alias) => self.toolbar_layout_mut().raise(&alias),
            Msg::Close(alias) => {
                self.hide_toolbar(&alias);
                self.save_config();
            }
            Msg::ResizeStart(alias, edge) => {
                self.toolbar_layout_mut().raise(&alias);
                self.toolbars_ui.gesture = Some(Gesture::Resize { alias, edge });
            }
            Msg::DragStart(alias) => {
                let from = self.toolbar_layout().placement(&alias);
                self.toolbars_ui.gesture = Some(Gesture::Drag {
                    alias,
                    grab: None,
                    from,
                    at: None,
                });
            }
            Msg::PointerMove(at) => self.toolbar_pointer_move(at),
            Msg::PointerUp => {
                if self.toolbars_ui.gesture.take().is_some() {
                    self.save_config();
                }
            }
            Msg::Cancel => {
                if let Some(Gesture::Drag {
                    alias,
                    from: Some(from),
                    ..
                }) = self.toolbars_ui.gesture.take()
                {
                    self.toolbar_layout_mut().show(&alias, from);
                }
            }
        }
        iced::Task::none()
    }

    fn toolbar_pointer_move(&mut self, at: iced::Point) {
        use crate::ui::toolbars::band::bounds_id;
        use crate::ui::toolbars::{floating, Gesture};
        let size = self.toolbar_button_size();
        match self.toolbars_ui.gesture.clone() {
            Some(Gesture::Resize { alias, edge }) => {
                let Some(bounds) = crate::ui::wrap_bar::recent_bounds(&bounds_id(&alias)) else {
                    return;
                };
                let Some(toolbar) = self.cui.resolved().toolbar(&alias) else {
                    return;
                };
                let cols = floating::resized_cols(toolbar, size, edge, bounds, at);
                if let Some(Placement::Floating { x, y, .. }) =
                    self.toolbar_layout().placement(&alias)
                {
                    self.toolbar_layout_mut()
                        .show(&alias, Placement::Floating { x, y, cols });
                }
            }
            Some(Gesture::Drag {
                alias, grab, from, ..
            }) => {
                let grab = grab.unwrap_or_else(|| {
                    crate::ui::wrap_bar::recent_bounds(&bounds_id(&alias))
                        .map_or(iced::Vector::new(4.0, 4.0), |bounds| at - bounds.position())
                });
                self.toolbars_ui.gesture = Some(Gesture::Drag {
                    alias: alias.clone(),
                    grab: Some(grab),
                    from,
                    at: Some(at),
                });
                let layout = self.toolbar_layout();
                let cols = match layout.placement(&alias) {
                    Some(Placement::Floating { cols, .. }) => cols,
                    _ => 0,
                };
                // Edge to edge with the other floating toolbars.
                let others: Vec<iced::Rectangle> = layout
                    .z
                    .iter()
                    .filter(|other| !other.eq_ignore_ascii_case(&alias))
                    .filter_map(|other| crate::ui::wrap_bar::recent_bounds(&bounds_id(other)))
                    .collect();
                let own = self
                    .cui
                    .resolved()
                    .toolbar(&alias)
                    .map(|toolbar| floating::frame_size(toolbar, size, cols))
                    .unwrap_or_default();
                let corner = crate::ui::toolbars::layout::snap_floating(at - grab, own, &others);
                self.toolbar_layout_mut().show(
                    &alias,
                    Placement::Floating {
                        x: corner.x,
                        y: corner.y,
                        cols,
                    },
                );
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::OpenCADStudio;
    use crate::ui::toolbars::{Msg, Placement};

    fn floating_zoom(app: &mut OpenCADStudio) -> Placement {
        let at = Placement::Floating {
            x: 300.0,
            y: 200.0,
            cols: 0,
        };
        app.show_toolbar("zoom", Some(at));
        at
    }

    #[test]
    fn the_close_strip_hides_a_floating_toolbar() {
        let mut app = OpenCADStudio::new_for_test();
        floating_zoom(&mut app);
        assert!(app.toolbar_layout().is_shown("zoom"));
        let _ = app.update_toolbars(Msg::Close("zoom".into()));
        assert!(!app.toolbar_layout().is_shown("zoom"));
        assert!(!app.toolbar_layout().z.iter().any(|a| a == "zoom"));
    }

    #[test]
    fn a_drag_moves_it_and_esc_puts_it_back() {
        let mut app = OpenCADStudio::new_for_test();
        let from = floating_zoom(&mut app);
        let _ = app.update_toolbars(Msg::DragStart("zoom".into()));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(500.0, 400.0)));
        let moved = app.toolbar_layout().placement("zoom");
        assert_ne!(moved, Some(from));
        let _ = app.update_toolbars(Msg::Cancel);
        assert_eq!(app.toolbar_layout().placement("zoom"), Some(from));
        assert!(app.toolbars_ui.gesture.is_none());

        // Let go: it stays.
        let _ = app.update_toolbars(Msg::DragStart("zoom".into()));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(310.0, 210.0)));
        let _ = app.update_toolbars(Msg::PointerMove(iced::Point::new(500.0, 400.0)));
        let _ = app.update_toolbars(Msg::PointerUp);
        assert_eq!(app.toolbar_layout().placement("zoom"), moved);
    }

    #[test]
    fn a_press_brings_a_floating_toolbar_to_the_top() {
        let mut app = OpenCADStudio::new_for_test();
        floating_zoom(&mut app);
        app.show_toolbar(
            "inquiry",
            Some(Placement::Floating {
                x: 10.0,
                y: 10.0,
                cols: 0,
            }),
        );
        let _ = app.update_toolbars(Msg::Raise("zoom".into()));
        assert_eq!(
            app.toolbar_layout().z.last().map(String::as_str),
            Some("zoom")
        );
    }
}
