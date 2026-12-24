# 07: Overview: box plot of applications per business day

**Status:** ready-for-agent
**Issue:** #42
**Spec:** `docs/phase-2-spec.md`, user stories 87 to 92

## What to build

One horizontal box at the bottom of the overview shows how many applications you send on a business day and how much that varies.

## Design

Screens: Main, OverviewBox, BoxPlotCases and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] One value per business day (Monday to Friday, German time), zero included, from the first applied date or the period start to today
- [ ] Box for the middle half, median line, whiskers to 1.5 times the box width, days beyond as dots
- [ ] Hovering shows the figures in words
- [ ] Weekend applications are counted in a line under it; applications with no applied date are left out
- [ ] Follows the period switch; one scale for every period
- [ ] Makes sense with no applications, one business day and mostly zeros
- [ ] Store tests for none, one day, mostly zeros, weekends, 30 days and a clock change

## Blocked by

- 06: Overview: Sankey diagram and "Waiting longest" (#41)
