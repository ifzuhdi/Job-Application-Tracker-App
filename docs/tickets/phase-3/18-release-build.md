# 18: R6 Reproducible release build and CI release

**Group:** Release readiness
**Status:** ready-for-agent
**Issue:** #95
**Spec:** `docs/phase-3-spec.md`

## What to build

One script builds the installer reproducibly. A GitHub Actions workflow builds it on a version tag and attaches it to a GitHub Release. What code signing would need is written down.

## Acceptance criteria

- [ ] `scripts/build-release` builds the installer from a clean checkout
- [ ] Workflow on `v*` tags runs tests, builds and attaches the installer to a Release
- [ ] Code-signing notes (certificate, cost, where it plugs in)

## Blocked by

#91 (14)
