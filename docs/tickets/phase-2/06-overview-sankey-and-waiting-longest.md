# 06: Overview: Sankey diagram and "Waiting longest"

**Status:** ready-for-agent
**Issue:** #41
**Spec:** `docs/phase-2-spec.md`, user stories 71 to 74, 76 and 77

## What to build

The overview shows how far applications get, ending in one column on the right, and which ones have waited longest. A period switch covers all time, 90 days and 30 days.

## Design

Screens: Main ("Where they end up" and "Waiting longest"), MainDark. There is no typical reply time. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Stages: Applied to Waiting, No reply, Rejected without interview or Interview 1; Interview 1 to 2 to 3, each able to end in Accepted, Rejected or Still open
- [ ] Accepted, Still open, No reply and Rejected appear once each, in one column on the right
- [ ] An interview followed by a rejection counts as both
- [ ] No answer after 60 days shows as "No reply" without changing the status
- [ ] Period: All time (default), 90 days, 30 days, by applied date
- [ ] Clicking a band lists those applications
- [ ] "Waiting longest": up to five applications with no answer and under 60 days, longest first, full width, each with a bar where full means 60 days, opening the job on click
- [ ] A line under it gives the number past 60 days and lists them
- [ ] Shares its edges with the calendar; makes sense with no data
- [ ] Store tests for the figures, including all periods

## Blocked by

- 05: Overview: week, counters and calendar (#40)
