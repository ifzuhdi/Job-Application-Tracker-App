# 12: Settings: change folder by copy or start fresh

**Status:** ready-for-agent
**Issue:** #12
**Spec:** `docs/phase-1-spec.md`, user stories 59, 60, 61, 65, 66, 67, 68

## What to build

From Settings you copy everything to another folder, or start an empty list there. Nothing is removed by either.

## Design

Screens: Settings, FolderChange, FolderCopying, FolderFailed, FolderRefused, FolderFound. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Settings opens from the sidebar and shows the current folder and the last backup
- [ ] Change folder offers Copy and Start fresh, each with one line on what happens to the old folder
- [ ] Copy takes everything in the folder, shows progress and compares every file before switching
- [ ] Any failure or a stop keeps the old folder in use
- [ ] A destination with items of the same name, or inside or around the old folder, is refused with a reason
- [ ] Start fresh in a folder that already holds data opens it and says so
- [ ] A report shows what was copied and left behind

## Blocked by

- 02 Choose the working folder (#3)
- 06 Documents (#7)
- 09 Backups and safety (#10)
