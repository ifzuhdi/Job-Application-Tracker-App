# 13: Script-only and blocked pages

**Status:** ready-for-agent
**Issue:** #48
**Spec:** `docs/phase-2-spec.md`, user stories 25 to 27

## What to build

Pages that show nothing without scripts are read in a hidden window. When a site blocks the app, needs a login, or is too slow or large, you get a message and a box to paste the posting text.

## Design

Screens: NewLinkFailed and NewLinkFailedDark. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] An empty page is loaded in a hidden window and read there
- [ ] That window has no access to the app's commands or files, opens no new windows, downloads nothing and closes when done or after a time limit
- [ ] Blocked, login, broken, too large and too slow each end with a message and the paste box
- [ ] Pasted text goes through the same reading entrance
- [ ] Tests use stand-ins for fetch and window

## Blocked by

- 12: Fill from link with the data the page declares (#47)
