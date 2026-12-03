# OpenCADStudio - Unreleased (2026-11-29 to Present)

> **Summary:** Added docked and floating toolbars, a menu bar and workspaces driven by customization (CUI) files, with the `CUI` Customize window and partial files.

---

### 🚀 New Features

#### User Interface

* **Toolbars, Menus and Customization (CUI):** Toolbars dock in rows on any edge or float, with flyouts, controls (layer, colour, linetype, lineweight, styles, views, UCS, workspace and more), drag-to-dock, a right-click menu, `TOOLBUTTONSIZE` and `LOCKUI`; `TOOLBAR` shows, hides and places them from the command line. The menu bar, the Quick Access Toolbar and the idle right-click menu are read from the shipped customization file, and `WSCURRENT` switches between the ribbon and classic workspaces. The `CUI` Customize window edits toolbars, menus, the Quick Access Toolbar, the right-click menu and workspaces, with a searchable command list to drag from; `CUILOAD` and `CUIUNLOAD` add and remove partial customization files, on the desktop and the web. *(Contributed by [@MarcelP102](https://github.com/MarcelP102))*
* **Snapping floating palettes:** A floating palette dragged near another floating palette or a floating toolbar snaps edge to edge, and lines up with its top or side. *(Contributed by [@MarcelP102](https://github.com/MarcelP102))*
