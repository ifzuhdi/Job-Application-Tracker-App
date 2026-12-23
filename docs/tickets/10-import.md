# 10: Import from the old app

**Status:** ready-for-agent
**Issue:** #11
**Spec:** `docs/phase-1-spec.md`, user stories 5, 6, 7, 10, 11, 12

## What to build

Your old records and PDFs arrive in the new app with a report, and the old app stays as it was.

## Design

Screens: FirstRun (old app step), ImportReport. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Records, timeline and PDFs are read and copied; old identifiers are kept and values copied as they are
- [ ] Nothing in the old data folder or cache is written, moved or deleted, proven by a test
- [ ] "Job offer" PDFs appear with the posting as "Saved PDF"; "other" PDFs appear under certificates
- [ ] An "other" PDF that looks like a resume or cover letter is flagged
- [ ] The report shows counts and what did not arrive, such as a missing file
- [ ] Built and tested on made-up data; the owner's real data is only tried on a copy

## Blocked by

- 02 Choose the working folder (#3)
- 04 Status and timeline (#5)
- 05 Posting content (#6)
- 06 Documents (#7)
