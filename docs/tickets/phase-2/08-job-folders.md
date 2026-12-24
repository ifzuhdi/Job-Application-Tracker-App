# 08: Job folders: make, list and open

**Status:** ready-for-agent
**Issue:** #43
**Spec:** `docs/phase-2-spec.md`, user stories 49 to 51, 54 to 59 and 65

## What to build

Saving a new application makes its folder, named by company, city and job. The job page lists what is in it and opens it. The app only makes and reads folders; you work in them.

## Design

Screens: JobFolder and JobFolderDark. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Folder is Job / company / "[City] Job name" under the working folder; no brackets without a city
- [ ] An existing company folder is reused, ignoring case
- [ ] Forbidden characters become "_"; long names are cut so files inside still open in Word
- [ ] The app never writes, moves, renames or deletes anything in a job folder; deleting an application leaves it
- [ ] The job page lists the files with "Open folder"; PDF, Word, Excel, PowerPoint, text, Markdown and pictures open, other types are only highlighted in Explorer
- [ ] Documents already attached stay openable; the CSV export keeps its columns
- [ ] A job is saved even if its folder cannot be made
- [ ] The folder path is stored relative to the working folder; the database is backed up before the upgrade
- [ ] Decided here: with no company, no folder is made until there is one

## Blocked by

- 02: New look and theme (#37)
