# 14: "Hide while reading" bar

**Status:** ready-for-agent
**Issue:** #49
**Spec:** `docs/phase-2-spec.md`, user stories 28, 31, 32 and 35

## What to build

Fields appear as they are found, and you can tuck the form into a small bar and browse your jobs while a link is read.

## Design

Screens: Filling, ReadingBar, ReadingReady and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Fields appear one by one
- [ ] "Hide while reading" shrinks the popup to a progress bar; clicking it brings the form back
- [ ] Reading runs off the interface thread and holds no lock on the data
- [ ] One link is read at a time
- [ ] Decided here: Save while still reading stops the reading and saves what is in the form

## Blocked by

- 12: Fill from link with the data the page declares (#47)
