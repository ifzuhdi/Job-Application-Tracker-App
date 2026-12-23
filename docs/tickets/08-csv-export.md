# 08: CSV export

**Status:** ready-for-agent
**Issue:** #9
**Spec:** `docs/phase-1-spec.md`, user stories 47, 48

## What to build

The list exports to the same CSV as the old app.

## Design

Screens: Main ("Export CSV"). Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Same columns, separator line, semicolons and byte order mark as the old app
- [ ] Values starting with =, +, -, @, tab or carriage return are escaped
- [ ] You choose where the file is saved

## Blocked by

- 04 Status and timeline (#5)
