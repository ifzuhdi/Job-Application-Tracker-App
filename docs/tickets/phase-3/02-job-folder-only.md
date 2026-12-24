# 02: Job folders only: the slots and the import go

**Group:** Features
**Status:** ready-for-agent
**Issue:** #79
**Spec:** `docs/phase-3-spec.md`

## What to build

A job page shows only its job folder. The four document slots, the "Attached in the app before" list, "Import from the old app" in Settings and "Bring over" in the first-run setup are gone, with their code and tests. Old attached files stay on disk and in the database, unread. Nothing on screen, in the code or in shipped docs refers to the first app.

## References

Spec stories 1–7, 15–17, 19–21. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3Job, P3Setup.

## Acceptance criteria

- [ ] The job page has no slots and no "Attached in the app before" list
- [ ] Settings has no import; first run is one step (working folder) and its tree lists Tracker Data and Job (Templates joins it in ticket 08)
- [ ] The import command, its store code and its tests are removed
- [ ] Deleting a job still sends its attached files to the Recycle Bin and leaves the job folder alone (store test kept or added)
- [ ] A search of `src`, `src-tauri` and `README.md` finds no reference to the first app
- [ ] `cargo test --workspace` passes; headless screen check of job page and setup, light and dark

## Blocked by

#78 (01)
