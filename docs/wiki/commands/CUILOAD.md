---
summary: Loads a partial customization file, adding its toolbars, menus and workspaces.
related: CUIUNLOAD, CUI, TOOLBAR, WSCURRENT
ribbon: Manage tab › Customization panel
web: Use the Customize window to load a file.
---

## Usage
1. Start the command. The loaded partial files are listed on the command line.
2. Pick a `.cui` file.

You can also give the path directly: `CUILOAD C:\path\tools.cui`.

## Notes
- A partial file adds its toolbars, menus, right-click menus, ribbon panels and tabs, and workspaces to the ones OCS ships. Its toolbar names get the file's group name in front, for example `ET:Blocks`, so they never clash with other toolbars.
- A copy of the file is kept with your settings, so it stays loaded after a restart, even if the original moves.
- Loading a file whose group is already loaded replaces it.
- Files larger than 8 MB (1 MB in the web app) are not loaded.
- A file that cannot be read is reported with the line where it went wrong.
- Partial files written by other DWG programs load as they are: customization files share one layout. Buttons and menu items whose command OCS does not have yet are greyed. What OCS does not use (the Quad, double-click actions, docked panels, a list it does not have) is kept in the file and saved back unchanged. A picture OCS has no icon for shows the icon of its command.
- In the Customize window, a file you load or unload takes effect when you click Apply; Cancel leaves the loaded files as they were.
- [`CUIUNLOAD`](CUIUNLOAD-Command) removes a loaded file again. Keyboard shortcuts from a text file are loaded with [`CUIIMPORT`](CUIIMPORT-Command).
