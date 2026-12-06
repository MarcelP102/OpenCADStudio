# OpenCADStudio - Unreleased (2026-11-29 to Present)

> **Summary:** Added docked and floating toolbars, a menu bar and workspaces driven by customization (CUI) files, with the `CUI` Customize window and partial files.

---

### 🚀 New Features

#### User Interface

* **Toolbars, Menus and Customization (CUI):** Toolbars dock in rows on any edge or float, with flyouts, controls (layer, colour, linetype, lineweight, styles, views, UCS, workspace and more), drag-to-dock, a right-click menu, `TOOLBUTTONSIZE` and `LOCKUI`; `TOOLBAR` shows, hides and places them from the command line. The menu bar, the Quick Access Toolbar and the idle right-click menu are read from the shipped customization file, and `WSCURRENT` switches between the ribbon and classic workspaces. The `CUI` Customize window edits toolbars (with a Toolbar Preview, and each flyout unfolding on the tools of the toolbar it opens), menus, the Quick Access Toolbar, the right-click menu and workspaces, with a searchable command list to drag from; `CUILOAD` and `CUIUNLOAD` add and remove partial customization files, on the desktop and the web. *(Contributed by [@MarcelP102](https://github.com/MarcelP102))*
* **Your own ribbon panels in CUI:** The `CUI` Customize window's Ribbon tab builds ribbon panels and tabs of your own: rows, sub-panels, buttons in five styles, split buttons that follow, keep their text or keep their first tool (as in AutoCAD and BricsCAD customization files), separators, the ribbon's lists, a slideout and a dialog launcher, drawn by the ribbon's own widgets, made from the command list by drag and right-click, with a live Panel Preview. Panels that come with OCS can be duplicated, workspaces choose which of your tabs show, and your tabs and panels have key tips. Your earlier My Tools panels move over; the separate panels window is gone. *(Contributed by [@MarcelP102](https://github.com/MarcelP102))*
* **Snapping floating palettes:** A floating palette dragged near another floating palette or a floating toolbar snaps edge to edge, and lines up with its top or side. *(Contributed by [@MarcelP102](https://github.com/MarcelP102))*
