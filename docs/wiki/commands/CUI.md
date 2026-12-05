---
summary: Opens the Customize window, where you change toolbars, menus, the Quick Access Toolbar and the right-click menu.
related: CUILOAD, CUIUNLOAD, TOOLBAR, WSCURRENT, ALIASEDIT
ribbon: Manage tab › Customization panel
web: Available in the web app.
---

## Usage
Start the command, or right-click a toolbar and choose **Customize…** to open the window on that toolbar. **Customize…** at the bottom of the right-click menu in the drawing opens it on the right-click menu, and **Customize…** in Interface Settings opens it on the ribbon or the toolbars, as the layout shows.

The tree on the left lists what you can customize: **Toolbars**, **Menus**, the **Quick Access Toolbar**, the **Right-click menu**, your own **Ribbon panels** (My Tools) and the **Workspaces**. The right side shows the buttons to add and remove, and the properties of what is picked.

Changes show in the window first. **Apply** puts them in effect and keeps them in your own customization file; **OK** does the same and closes the window. If you close the window with **Cancel**, ✕ or Esc while changes are not applied, it asks whether to apply them, close without them, or go back.

The available tools on the right are the tools of the toolbars that come with OCS and of the loaded partial files. Drag one into the tree, or double-click it to add it after the picked row. A tool you add to a toolbar is not added to its toolbox.

## Toolbars
- **Add toolbar**: type a name and press Enter. The new toolbar floats and shows.
- **Add tool**: pick a toolbar, type a command or macro (`LINE`, `ZOOM E`, `^C^C_LINE`) and press Enter. The tool goes after the picked item.
- **Add flyout**, **Add control**, **Add separator**: put one after the picked item. Then pick the toolbar the flyout opens, or the kind of control, in its properties.
- **Move up**, **Move down**, **Delete**: change the picked item.
- **Revert to default**: puts back a toolbar that comes with OCS as it was.

### Properties
| Element | Properties |
|---|---|
| Toolbar | Title, Alias (the name `TOOLBAR` finds it by; Enter applies it), Position, Shown by default, Rows, X and Y when floating, Only a flyout's list |
| Tool | Title (its tooltip), Command, Help, Small and Large image |
| Flyout | The toolbar it opens, Own icon (off: it shows the last tool picked) |
| Control | Kind: Layer, Color, Linetype, Lineweight, the styles, Named view, UCS, Workspace, Viewport scale, Undo, Redo and more |

An image is the name of a built-in icon (`draw/line`), or `file:` and the path of an SVG or PNG file. Leave it empty to use the command's own icon.

## Menus
- **Add menu**: type a name and press Enter. The menu shows at the end of the menu bar.
- Pick a menu or one of its items, then **Add item** (a command or macro), **Add submenu** or **Add separator**. The new entry goes after the picked one.
- **Move up**, **Move down**, **Delete**, and **Revert to default** for a menu that comes with OCS.
- A menu item has a Title, Command, Help, the Shortcut shown next to it and a Small image. An `&` before a letter of a title makes it the letter <kbd>Alt</kbd> opens it with.

## Quick Access Toolbar
Add a tool, a control or a separator after the picked item, move or delete it, or **Revert to default**. Tools and controls have the same properties as on a toolbar. The same changes made from the ribbon are kept here too.

## Right-click menu
The menu shown with no command running, edited as a menu: add a command or a separator after the picked row, move a row up or down or drag it to another place, or delete it. Your own commands have a title and a command; the rows that come with OCS keep their title and show only when they apply (the editing rows only with a selection, for example). **Revert to default** puts the menu back as it comes with OCS. The menus for a running command or a grip cannot be changed.

## Workspaces
Pick a workspace to choose whether it shows the menu bar and the ribbon, the size of its toolbar buttons, and which toolbars it shows. Changes to the workspace in use show once applied. Switch workspaces with [`WSCURRENT`](WSCURRENT-Command).

## File menu
- **Load partial customization file…** does what [`CUILOAD`](CUILOAD-Command) does.
- **Save main customization file as…** saves a copy of the file OCS ships, to start a partial file from.

## Notes
- A toolbar that comes with OCS cannot be deleted; hide it from the toolbars' right-click menu or revert your changes.
- Changing a toolbar that comes with OCS keeps your version of the whole toolbar: tools added to it by a later version of OCS show only after **Revert to default**.
- The keyboard shortcuts are edited with [`SHORTCUTS`](SHORTCUTS-Command) and the command aliases with [`ALIASEDIT`](ALIASEDIT-Command).
