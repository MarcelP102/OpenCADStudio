---
summary: Opens the Customize window, where you change toolbars, menus, the Quick Access Toolbar and the right-click menu.
related: CUILOAD, CUIUNLOAD, TOOLBAR, WSCURRENT, ALIASEDIT
ribbon: Manage tab › Customization panel
web: Available in the web app.
---

## Usage
Start the command, or right-click a toolbar and choose **Customize…** to open the window on that toolbar.

The tree on the left lists what you can customize: **Toolbars**, **Menus**, the **Quick Access Toolbar**, the **Right-click menu**, your own **Ribbon panels** (My Tools) and the **Workspaces**. The right side shows the buttons to add and remove, and the properties of what is picked.

Every change shows at once and is kept in your own customization file.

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

## File menu
- **Load partial customization file…** does what [`CUILOAD`](CUILOAD-Command) does.
- **Save main customization file as…** saves a copy of the file OCS ships, to start a partial file from.

## Notes
- A toolbar that comes with OCS cannot be deleted; hide it from the toolbars' right-click menu or revert your changes.
- Changing a toolbar that comes with OCS keeps your version of the whole toolbar: tools added to it by a later version of OCS show only after **Revert to default**.
- The keyboard shortcuts are edited with [`SHORTCUTS`](SHORTCUTS-Command) and the command aliases with [`ALIASEDIT`](ALIASEDIT-Command).
