# 06: Documents

**Status:** ready-for-agent
**Issue:** #7
**Spec:** `docs/phase-1-spec.md`, user stories 19, 33, 34, 35, 36, 37, 38, 39, 40, 53

## What to build

You attach the resume, cover letter and certificates you sent, and open or take them back later.

## Design

Screens: Main (What you sent), Problems. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] One resume and one cover letter, several certificates
- [ ] Attach by click or drag and drop
- [ ] Non-PDF, empty and over about 30 MB files are refused with a reason
- [ ] Open uses the default PDF program; Save copy writes where you choose
- [ ] Replaced, removed and deleted-application files go to the Recycle Bin; if that fails the file is kept and you are told
- [ ] A file is written before its database row and recycled only after the change is saved
- [ ] "Open" always shows; Save copy, Replace and Remove show on hover or keyboard focus
- [ ] The list marks which documents exist
- [ ] Adding a posting PDF is refused

## Blocked by

- 03 Full record: edit and delete (#4)
