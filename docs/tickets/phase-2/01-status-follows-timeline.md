# 01: Status follows the timeline

**Status:** ready-for-agent
**Issue:** #36
**Spec:** `docs/phase-2-spec.md`, user stories 79 to 86

## What to build

A job's status and its timeline dates always agree. Today removing a "Rejected" date leaves the job rejected and pressing Rejected again does nothing. Fix that, and let a date be corrected. This is a bug fix: its own branch and pull request.

## Design

Screens: JobTimeline, JobFixDate. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Removing the current status's date falls back to the newest remaining one (latest date; if equal, the one added last), else "No answer" with no date
- [ ] Removing any other status's date leaves the status
- [ ] Clearing the status date in the edit form does the same as removing it
- [ ] Pressing the current status opens its date and note, filled; saving corrects that entry or adds it, never a second one
- [ ] A date changed in the edit form changes in the timeline too
- [ ] A job already stuck as rejected with no date gets one by pressing Rejected; nothing is changed on upgrade
- [ ] "Import again" does not bring back a removed date
- [ ] Store tests for each rule, with made-up data

## Blocked by

None (can start immediately).
