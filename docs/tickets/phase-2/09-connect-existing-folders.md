# 09: Connect your existing folders

**Status:** ready-for-agent
**Issue:** #44
**Spec:** `docs/phase-2-spec.md`, user stories 60 and 66 (folders)

## What to build

The folders already made for existing applications are connected once, from the map file written when they were copied, and the app says how many it connected.

## Design

Screens: Connected and ConnectedDark. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] The map file is read once; the app does not guess folder names
- [ ] The number connected is shown
- [ ] A missing or partly wrong map file connects what it can and breaks nothing
- [ ] No file or folder is changed
- [ ] "Import again" leaves a connected folder as it is
- [ ] Tried on a copy of the data first

## Blocked by

- 08: Job folders: make, list and open (#43)
