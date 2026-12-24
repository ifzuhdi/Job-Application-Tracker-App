# 09: Template picker in the form and Add from templates on the job page

**Group:** Features
**Status:** ready-for-agent
**Issue:** #86
**Spec:** `docs/phase-3-spec.md`

## What to build

The new-application form has "Files for this job": template ticks by category, Add files and a drop place. Ticked and added files are copied into the job folder on Save. A job's folder section has "Add from templates", a popup with the same ticks. The picker starts with the last ticks; a removed template drops out of them. Nothing else is recorded.

## References

Spec stories 44–51. Screens and rules in `docs/design/` (Phase 3 pages); live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y: P3NewReady, P3JobPicker.

## Acceptance criteria

- [ ] Form section with ticks, Add files and drop; copied on Save
- [ ] Add from templates popup copies the ticked files, button counts them
- [ ] Last ticks remembered in settings by category and file name; removed templates drop out
- [ ] Store tests; screen check of the form and the popup

## Blocked by

#80 (03), #85 (08)
