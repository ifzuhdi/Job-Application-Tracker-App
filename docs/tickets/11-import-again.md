# 11: Import again

**Status:** ready-for-agent
**Issue:** #13
**Spec:** `docs/phase-1-spec.md`, user stories 8, 9

## What to build

Entries made in the old app since the last import arrive, without touching what you edited here.

## Design

Screens: Settings ("Import again"), ImportReport. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] New records are added and unedited ones refreshed
- [ ] Records edited in the new app keep their fields and documents, and are listed in the report
- [ ] Deletions in the old app are not copied over

## Blocked by

- 10 Import from the old app (#11)
- 12 Settings: change folder by copy or start fresh (#12)
