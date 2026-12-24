# 10: "Already applied" warning

**Status:** ready-for-agent
**Issue:** #45
**Spec:** `docs/phase-2-spec.md`, user stories 45 to 48

## What to build

Saving an application that matches an earlier one warns you, shows the earlier date and result, and lets you continue.

## Design

Screens: AlreadyApplied and AlreadyAppliedDark. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Matches the same link, ignoring tracking parameters
- [ ] Matches the same company with a very similar title in the same city, ignoring case, company endings and "(m/w/d)"
- [ ] Rejected applications are included
- [ ] Shows the earlier date and result; you can continue or cancel
- [ ] Store tests for matches and near misses

## Blocked by

- 02: New look and theme (#37)
