# 19: R7 Branch policy

**Group:** Release readiness
**Status:** ready-for-agent
**Issue:** #96
**Spec:** `docs/phase-3-spec.md`

## What to build

`main` is the only long-lived branch; merged branches are deleted automatically on GitHub, and stale ones are cleaned up.

## Acceptance criteria

- [ ] Delete-branch-on-merge turned on
- [ ] Stale merged branches deleted (unmerged ones listed for the owner)
- [ ] Policy written in CONTRIBUTING or the docs

## Blocked by

None (can start immediately).
