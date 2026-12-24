# 08: Templates folder and the Templates section in Settings

**Group:** Features
**Status:** ready-for-agent
**Issue:** #85
**Spec:** `docs/phase-3-spec.md`

## What to build

The app makes an empty `Templates` folder in the working folder with Resume, Cover letter, Certificates and Other. Settings lists the files by category, with Add files per category (picker or drop), Remove per file (to the Recycle Bin) and Open folder. Adding copies; a name already in its category is numbered.

## References

Spec stories 33–43, 51. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3Settings, P3SettingsEmpty, P3SettingsDrop.

## Acceptance criteria

- [ ] Templates and its four category folders are made empty
- [ ] The first-run tree and the Settings working-folder line name Templates
- [ ] Settings lists files by category; empty categories say so
- [ ] Add files and drop copy into the category, numbered on a clash; originals stay
- [ ] Remove sends that copy to the Recycle Bin
- [ ] Store tests; screen check of filled, empty and drop states

## Blocked by

#84 (07)
