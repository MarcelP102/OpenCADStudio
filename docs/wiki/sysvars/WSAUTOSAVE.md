---
summary: Keeps the palettes, menu bar and ribbon of a workspace when you switch to another one.
type: Switch (0 or 1)
saved: Program settings
default: 1 (on)
related: WSCURRENT, WSSAVE, WSSETTINGS, WORKSPACE
---

## Values
| Value | Meaning |
|---|---|
| 0 | A workspace stays as it was saved; changes made while it was current are lost when you switch. |
| 1 | Before switching, the workspace you leave keeps how its palettes, menu bar and ribbon are now. |

## Notes
- Only the palettes the workspace lists are kept; a menu bar or ribbon set to "Don't change" stays so.
- Toolbars are always kept per workspace, whatever WSAUTOSAVE says.
- The changes go into your own customization file. Save a workspace under a new name with WSSAVE.
