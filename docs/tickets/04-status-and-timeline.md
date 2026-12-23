# 04: Status and timeline

**Status:** ready-for-agent
**Issue:** #5
**Spec:** `docs/phase-1-spec.md`, user stories 21, 22, 23, 24, 25

## What to build

You set a status with a date and an optional note, and the history is kept.

## Design

Screens: Main (status control, Timeline), EditApplication (Tracking). Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Statuses: No answer, Rejected, Interview 1, 2, 3, Accepted
- [ ] Choosing a status asks for a date and an optional note before saving
- [ ] Every status change adds a timeline entry, also when made while editing
- [ ] "No answer" clears the status date and shows the days waited
- [ ] A wrong timeline entry can be removed with "Remove", shown on hover or keyboard focus. The mockups do not have this control yet

## Blocked by

- 03 Full record: edit and delete (#4)
