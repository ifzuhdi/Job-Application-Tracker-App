# 03: Full record: edit and delete

**Status:** ready-for-agent
**Issue:** #4
**Spec:** `docs/phase-1-spec.md`, user stories 14, 17, 18, 20

## What to build

An application holds everything the old app held, can be edited, and can be deleted after a confirmation.

## Design

Screens: EditApplication, TooLong, DeleteConfirm. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Company, city, salary, currency, applied date, offer issued date, posting link and notes can be entered and edited
- [ ] Dates show as DD.MM.YYYY and money in de-DE format
- [ ] A value over today's length limit shows a message, keeps Save disabled and is never cut
- [ ] Delete asks first, in a popup over the blurred app; Cancel changes nothing

## Blocked by

- 01 Add an application and see it in the list (#2)
