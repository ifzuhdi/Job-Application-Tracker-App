# 05: Overview: week, counters and calendar

**Status:** ready-for-agent
**Issue:** #40
**Spec:** `docs/phase-2-spec.md`, user stories 67 to 70, 75, 77 and 78

## What to build

With no job open the app shows the overview: this week against last week, the five counters as quiet figures, and a calendar of days that is darker where more applications were sent.

## Design

Screens: Main (top of the overview), OverviewEmpty and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] The overview is the home screen; "Overview" or Esc returns to it
- [ ] Weeks start on Monday in German time, including around midnight
- [ ] The five counters move from the sidebar to the overview
- [ ] Clicking a day lists its applications
- [ ] Makes sense with no applications and with one
- [ ] Store tests for week and calendar figures; the app draws them with no chart library and no network

## Blocked by

- 02: New look and theme (#37)
