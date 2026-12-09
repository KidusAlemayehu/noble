# GNOME Shell Compatibility Matrix

## API Strategy (GNOME 45–49)

Noble's extension (`integrations/gnome/`) uses modern ECMAScript modules and avoids legacy `imports.*`, Shell monkey-patching, and private actor traversal:

- **Extension lifecycle**: `Extension` from `resource:///org/gnome/shell/extensions/extension.js` (`enable()` / `disable()`).
- **Panel & Popup**: `PanelMenu.Button`, `PopupMenu.PopupMenuSection`, `PopupMenu.PopupSeparatorMenuItem`, `PopupMenu.PopupMenuItem`.
- **GNOME 47 `PopupBaseMenuItem` spacing/styling**: Interactive calendar grid and headers sit inside `PopupMenu.PopupMenuSection` containers with `St.Widget` + `Clutter.GridLayout` rather than nesting custom controls inside `PopupBaseMenuItem`.
- **GNOME 48 `St.BoxLayout` orientation**: `makeBoxLayout()` in `integrations/gnome/calendarView.js` uses `Clutter.Orientation.VERTICAL` / `HORIZONTAL` when `orientation` is present on `St.BoxLayout` (GNOME 48+) and falls back to `vertical: true/false` on GNOME 45–47.

## Compatibility Status

| GNOME Shell | Status | `metadata.json` | Notes |
|---|---|---|---|
| 48 (`48.7` Wayland) | Tested locally (GJS `1.82.3`, D-Bus, subprocess, extension install) | Declared (`"48"`) | Live panel rendering requires session re-login on Wayland after first install |
| 45 | API-compatible by design (ESM + `vertical` fallback); not runtime-tested on host | Not declared until tested | Requires GNOME 45 host test |
| 46 | API-compatible by design; not runtime-tested on host | Not declared until tested | Requires GNOME 46 host test |
| 47 | API-compatible (`PopupMenuSection` grid avoids `PopupBaseMenuItem` changes); not runtime-tested on host | Not declared until tested | Requires GNOME 47 host test |
| 49 | API-compatible (`Clutter.Orientation` + ESM); not runtime-tested on host | Not declared until tested | Requires GNOME 49 host test |
