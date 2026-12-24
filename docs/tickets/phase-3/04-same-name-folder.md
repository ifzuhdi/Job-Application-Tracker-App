# 04: Warn about a same-named folder; use it or make a dated one

**Group:** Features
**Status:** ready-for-agent
**Issue:** #81
**Spec:** `docs/phase-3-spec.md`

## What to build

When the job's folder name already exists and belongs to no job, Save warns that the owner may have applied before and offers "Use that folder" or "Make a new dated folder" named `[City] Title (DD-MM-YYYY)`, with a number added if that is taken too. "Look inside" opens the folder.

## References

Spec stories 9–11. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3SameName.

## Acceptance criteria

- [ ] The warning shows the existing folder, its file count and the dated name
- [ ] Use that folder links it; Make a new dated folder makes the dated name, numbered if needed
- [ ] Store tests for both choices and the numbering; screen check light and dark

## Blocked by

#80 (03)
