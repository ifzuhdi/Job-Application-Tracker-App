# 16: The model fills profile, tasks and qualifications

**Status:** ready-for-agent
**Issue:** #51
**Spec:** `docs/phase-2-spec.md`, user stories 23, 24, 26, 36 and 44

## What to build

The model on this PC finds which lines of a posting are the company profile, tasks and qualifications, and the app copies them in the posting's own words and language. It works on pasted text too.

## Design

Screens: Filling, NewFilled and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] The page is split into numbered lines and the model answers only with line numbers
- [ ] A title, company, city or salary from the model is used only if it appears word for word on the page
- [ ] Works for links and pasted text, fully on this PC
- [ ] A hostile page can only cause a wrong line choice that is visible before saving
- [ ] Tests use a stand-in for the model

## Blocked by

- 15: Model download and removal (#50)
