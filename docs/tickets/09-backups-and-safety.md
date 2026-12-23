# 09: Backups and safety

**Status:** ready-for-agent
**Issue:** #10
**Spec:** `docs/phase-1-spec.md`, user stories 49, 50, 51, 52

## What to build

Damage or a second copy of the app cannot cost you the list.

## Design

Screens: Problems (backup bar), Damaged. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] A dated database backup at each start, last 14 kept
- [ ] The database carries a schema version and is backed up before any migration
- [ ] A damaged database stops the app with a message and is not replaced
- [ ] A backup that cannot be written shows a warning bar
- [ ] A second launch brings up the running window
- [ ] The time of the last backup is available for Settings

## Blocked by

- 02 Choose the working folder (#3)
