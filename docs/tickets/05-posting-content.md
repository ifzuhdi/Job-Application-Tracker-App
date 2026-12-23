# 05: Posting content

**Status:** ready-for-agent
**Issue:** #6
**Spec:** `docs/phase-1-spec.md`, user stories 26, 27, 28, 29, 30, 31, 32, 46

## What to build

The company profile, tasks and qualifications sit next to the application, typed or pasted in by hand, and open on click.

## Design

Screens: Main (The posting), EditApplication. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Company profile shows as paragraphs, tasks and qualifications as one bullet per line
- [ ] Each section expands and collapses; an empty one offers to add the text
- [ ] Pasted German text keeps its language and is stored whole
- [ ] The posting link opens in the browser
- [ ] The posting is shown apart from the user's own documents
- [ ] Only "By hand" is offered in New application. "From a link" in the mockups belongs to Phase 2

## Blocked by

- 03 Full record: edit and delete (#4)
