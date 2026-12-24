# 11: Same-named and missing folders

**Status:** ready-for-agent
**Issue:** #46
**Spec:** `docs/phase-2-spec.md`, user stories 52, 53 and 61 to 64

## What to build

A second application to the same job gets its own folder, a folder you made by hand can be connected, and a job with no folder or a missing one can be repaired from its page.

## Design

Screens: JobSameFolder, JobNoFolder, JobMissing and their Dark twins. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] A name taken by another application gets "(YYYY-MM)", then " 2", after the already-applied warning
- [ ] A same-named folder that belongs to no application is offered: connect it or make a new one
- [ ] "Make folder" on a job without one
- [ ] "Choose folder" connects or repairs one
- [ ] A missing folder is reported plainly
- [ ] Folders stay linked after the working folder is moved or copied

## Blocked by

- 08: Job folders: make, list and open (#43)
- 10: "Already applied" warning (#45)
