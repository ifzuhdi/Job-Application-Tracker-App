# 02: Choose the working folder

**Status:** ready-for-agent
**Issue:** #3
**Spec:** `docs/phase-1-spec.md`, user stories 55, 56, 57, 58, 62, 63, 64, 69

## What to build

On first open a popup over the blurred empty app asks which folder to work in, with a suggestion filled in and the structure shown. The chosen place is remembered outside the folder. Missing folders and lost settings are handled without ever showing a false empty list.

## Design

Screens: FirstRun, FirstSubfolder, FirstSynced, FirstExisting, StartProblem. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] The suggested folder is filled in and `Tracker Data` and `Job` are shown before confirming
- [ ] The full path that will be used is shown before confirming
- [ ] A folder holding other things gets its own `Job Application` subfolder
- [ ] Existing tracker data in the chosen folder is opened as it is
- [ ] A synced folder shows a warning and can still be used
- [ ] A missing working folder stops the app and asks; no empty list is created
- [ ] A lost setting asks for the folder again and reuses the data there
- [ ] Nothing is created inside `Job`
- [ ] Tests use temporary folders only, with the settings place and sync folder list handed to the store

## Blocked by

- 01 Add an application and see it in the list (#2)
