# 12: Fill from link with the data the page declares

**Status:** ready-for-agent
**Issue:** #47
**Spec:** `docs/phase-2-spec.md`, user stories 16 to 22, 29, 30, 41 and 66 (dates)

## What to build

Paste a link anywhere, or in the box at the top of New. The app downloads the page, fills the form from the job data the page itself declares, and you check it before saving. Starts only after the owner's answer on the model measurement.

## Design

Screens: NewApplication, Filling, NewFilled, NewPartly, NewByHand and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Ctrl+V with a link starts a new application; pasting into a text field behaves normally
- [ ] Fields from schema.org JobPosting are filled; anything not stated stays empty
- [ ] Posted date and deadline are new fields; "Import again" leaves them alone
- [ ] A field you typed in is never overwritten
- [ ] Nothing is saved until you press Save; adding by hand works as before
- [ ] Only http and https, with size and time limits
- [ ] Reading has one entrance that takes a link or text and returns a draft; fetching is handed to it, and tests use made-up saved pages
- [ ] The database is backed up before the upgrade

## Blocked by

- 02: New look and theme (#37)
- 03: Measure the local model on this PC (#38)
