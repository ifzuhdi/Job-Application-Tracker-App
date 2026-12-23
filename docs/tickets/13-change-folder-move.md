# 13: Settings: move the folder

**Status:** ready-for-agent
**Issue:** #14
**Spec:** `docs/phase-1-spec.md`, user stories 59, 61

## What to build

Move does what Copy does, then puts the old files in the Recycle Bin.

## Design

Screens: FolderChange, FolderMoved. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Move is offered beside Copy and Start fresh
- [ ] Old files are recycled only after every file is copied, checked and the new location saved
- [ ] A file the Recycle Bin cannot take stays and is reported; nothing is ever deleted for good
- [ ] The report shows copied, recycled and left behind
- [ ] Checked by hand with a document open in Word

## Blocked by

- 12 Settings: change folder by copy or start fresh (#12)
