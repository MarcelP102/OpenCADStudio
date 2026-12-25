---
summary: Unloads a partial customization file loaded with CUILOAD.
related: CUILOAD, CUI
web: Available in the web app.
---

## Usage
- Type `CUIUNLOAD` alone to list the loaded partial files.
- Type `CUIUNLOAD <group>` to unload one, for example `CUIUNLOAD ET`.

## Notes
- The group's toolbars, menus and workspaces go away at once.
- The keyboard shortcuts it added go away too. The keys you had before you loaded it stay.
- Your own changes to the group's toolbars, made in the Customize window, are kept.
- An unknown group name is reported on the command line.
