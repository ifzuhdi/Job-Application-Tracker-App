# 03: Company required; Save makes the folder or saves nothing

**Group:** Features
**Status:** ready-for-agent
**Issue:** #80
**Spec:** `docs/phase-3-spec.md`

## What to build

Saving a job always gives it a folder. The company is required like the job title. With no working folder, Save asks to choose one first and saves nothing. If Windows refuses to make the folder, Save stops with the reason and the form keeps everything. Save removes soft hyphens from the job title and company. A saved job without a folder gets one on its next Save.

## References

Spec stories 1–8, 12–14, 18. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3NewNeedsCompany, P3SaveRefused, P3NoWorking.

## Acceptance criteria

- [ ] Company is required in the form, marked like the missing city, with the reason
- [ ] No working folder: the "Choose your working folder first" question; nothing saved
- [ ] Folder refused: the note at the top of the form with Windows' reason; nothing saved
- [ ] Soft hyphens are removed from title and company on Save
- [ ] An existing job without a folder gets one when saved
- [ ] `Templates` and `Tracker Data` are refused as job folders
- [ ] Store tests for each rule with made-up data; screen check of the three states

## Blocked by

#79 (02)
