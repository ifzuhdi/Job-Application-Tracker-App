# 15: R3 Secrets and history audit

**Group:** Release readiness
**Status:** ready-for-agent
**Issue:** #92
**Spec:** `docs/phase-3-spec.md`

## What to build

The full git history is scanned for secrets and private data, large files are listed, and a recommendation is written: clean the history or start a fresh public repo.

## Acceptance criteria

- [ ] Secret scan over all commits (gitleaks or equivalent) with results
- [ ] Private-name scan over all commits
- [ ] Largest blobs listed
- [ ] Written recommendation in `docs/release/history-audit.md`

## Blocked by

#91 (14)
