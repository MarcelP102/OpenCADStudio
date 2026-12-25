---
summary: Opens the Keyboard shortcuts page of the Customize window, where you view, add, change and remove key bindings.
related: ALIASEDIT, CUIEXPORT, CUIIMPORT, OPTIONS
---

## Usage
1. Start the command. [`CUI`](CUI-Command) opens on its **Keyboard shortcuts** page, with every key and the command it runs.
2. Change a binding, add a new one, or reset all shortcuts to the defaults.
3. Apply your changes. Duplicate keys are ignored, and the dialog asks before it closes with unsaved changes.

After a click on a row, the Up and Down arrow keys select the row above or below, among the rows shown. While the dialog waits for a key combination, the arrow keys belong to the shortcut.

## Command-line form
You can also manage shortcuts without the dialog:
- `SHORTCUTS LIST` (or `SHORTCUTS ?`) opens the page.
- `SHORTCUTS SET <key> <command>` binds a key, for example `SHORTCUTS SET CTRL+D DIST`.
- `SHORTCUTS CLEAR <key>` removes a binding (`DELETE` and `REMOVE` work too).

## Notes
- A right-click with a modifier is a key too: `SHIFT+RIGHTCLICK`, `CTRL+RIGHTCLICK` and `CTRL+SHIFT+RIGHTCLICK`. By default Shift+right-click (and Ctrl+right-click outside macOS) opens the object snap menu (`SNAPMENU`); bind them to any command, for example `SHORTCUTS SET CTRL+RIGHTCLICK LINE`.
- A key you give to a command of the customization file is saved in your customization file, other keys with your settings.
- A key in your customization file wins over the key OCS comes with, also for keys such as F3, Ctrl+S and Delete. When you take it out of the file, the key does again what it did. A key you changed in your settings stays.
- The dialog is also reachable from the Options dialog.
