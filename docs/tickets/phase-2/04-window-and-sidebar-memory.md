# 04: Window and sidebar memory

**Status:** ready-for-agent
**Issue:** #39
**Spec:** `docs/phase-2-spec.md`, user stories 8 to 14

## What to build

The first start uses about 80% of the screen, centred, and later starts come back at the same size and place. The sidebar can be resized and hidden, and the app remembers both.

## Design

Screens: Main, SidebarNarrow, SidebarHidden and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] First start: about 80% of the usable screen area, centred
- [ ] Size and position restored; a position off every screen is ignored
- [ ] Sidebar drags between 240 and 420 px; double-click on the edge resets; the edge shows the resize cursor
- [ ] Ctrl+B hides and shows the sidebar
- [ ] Width and hidden state survive a restart
- [ ] The database is backed up before the schema upgrade, and a Phase 1 database opens unchanged

## Blocked by

- 02: New look and theme (#37)
