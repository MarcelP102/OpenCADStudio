---
summary: Switches to another workspace (Ribbon, Drafting & Annotation, 3D Basics, 3D Modeling, Classic, 3D Modeling Classic, Civil Classic or one from a customization file), or lists them.
related: WORKSPACE, WSSAVE, WSSETTINGS, WSAUTOSAVE, RIBBON, MENUBAR, TOOLBAR, TOOLBUTTONSIZE, CUILOAD
---

## Usage
- Pick a workspace from the Workspace Switching gear in the status bar, or from the workspace list in the Quick Access Toolbar. **Display Workspace Label** in the gear's menu shows the workspace's name beside it.
- Type `WSCURRENT`: it shows the current workspace and asks `Enter new value [Ribbon/Classic/…]:`, listing the workspaces you can pick. Type one to switch, or press Enter to keep the current one.
- Type `WSCURRENT <name>` as one line to switch at once, for example `WSCURRENT Classic`. Start the line with `>` so that Space does not end the entry (`>WSCURRENT 3D Modeling Classic`), or use it in a script.

## Workspaces
| Workspace | What it shows |
|---|---|
| **Ribbon** (`R`) | The ribbon, without toolbars. |
| **Drafting & Annotation** | The ribbon without the Model, Surface and Mesh tabs. |
| **3D Basics** | The ribbon without the Annotate, Parametric, Surface and Mesh tabs. |
| **3D Modeling** | The ribbon with every tab. |
| **Classic** (`C`) | The menu bar and toolbars: Standard, Styles, Layers and Properties at the top, Draw on the left and Modify on the right. |
| **3D Modeling Classic** | Standard, Layers and Properties at the top; Modeling and Solid Editing on the left; Surface Creation and Smooth Mesh on the right. |
| **Civil Classic** | Standard, Layers and Properties at the top; Create Points floating; Civil Ground Data, Alignments & Profiles and Corridors & Sections on the left. |

A partial customization file loaded with [`CUILOAD`](CUILOAD-Command) can add workspaces of its own.

## Notes
- The name can be typed in any case, with spaces or dashes: `3D Modeling Classic` and `3d-modeling-classic` both work.
- Each workspace keeps its own toolbars: where they are, which ones show, and the button size ([`TOOLBUTTONSIZE`](TOOLBUTTONSIZE-System-Variable)). The first time a workspace is used, its toolbars start where the customization file puts them.
- Reset toolbars in a toolbar's right-click menu puts the current workspace's toolbars back where they started.
- The Ribbon and Toolbar layouts in Interface Settings are the Ribbon and Classic workspaces.
- A workspace can show its own menus, ribbon tabs and palettes, and run commands when you switch to it (its On Switch tools); set them on the Customize window's Workspaces page ([`WSSETTINGS`](WSSETTINGS-Command)).
- The switch lists follow the Workspaces page: its order, its separators, and only the workspaces whose Display is Yes. A workspace's description is its tip.
- The choice is saved with your settings. At the first start, the default workspace is used.
