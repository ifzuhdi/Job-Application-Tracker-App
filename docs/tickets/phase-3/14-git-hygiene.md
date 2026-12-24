# 14: R2 Git hygiene

**Group:** Release readiness
**Status:** ready-for-agent
**Issue:** #91
**Spec:** `docs/phase-3-spec.md`

## What to build

`.gitignore` covers build output, caches and dependencies; anything already committed that should not be is untracked with `git rm --cached` (files stay on disk). Dev-only files go in a git-ignored `local/` folder; personal-only ignores go in `.git/info/exclude`.

## Acceptance criteria

- [ ] `.gitignore` covers target/, gen/, caches, dependencies and editor folders
- [ ] `git ls-files` shows no build output, caches or private files
- [ ] `local/` is ignored and documented; personal ignores in `.git/info/exclude`

## Blocked by

#90 (13)
