# 07: Add files and drops copy into the job folder

**Group:** Features
**Status:** ready-for-agent
**Issue:** #84
**Spec:** `docs/phase-3-spec.md`

## What to build

"Add files" opens the Windows picker and files dropped from Explorer on the job folder section are copied in. Any type is allowed, originals stay, and a taken name gets " (2)", " (3)" before the extension. One copy routine creates a file only if its name is free, so nothing is ever replaced. After adding, one line says what was copied and which file got a number.

## References

Spec stories 27–32. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3JobDrop, P3JobAdded.

## Acceptance criteria

- [ ] Add files and drop both copy; any file type
- [ ] Taken names get a number; nothing is ever overwritten (create-new, case-insensitive)
- [ ] The drop look while dragging; the line after adding
- [ ] Store test table for copying and numbering; screen check of drop and added states

## Blocked by

#83 (06)
