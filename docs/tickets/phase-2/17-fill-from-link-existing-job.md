# 17: "Fill from link" on an existing job

**Status:** ready-for-agent
**Issue:** #52
**Spec:** `docs/phase-2-spec.md`, user stories 33 and 34

## What to build

A job you saved earlier can be completed from its link.

## Design

Screens: the job page (JobFolder), and JobReplace for the confirmation, with their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] "Fill from link" on the job page fills empty fields only
- [ ] Replacing text already there asks first
- [ ] Nothing is saved until you confirm

## Blocked by

- 16: The model fills profile, tasks and qualifications (#51)
