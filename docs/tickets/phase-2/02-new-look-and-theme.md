# 02: New look and theme

**Status:** ready-for-agent
**Issue:** #37
**Spec:** `docs/phase-2-spec.md`, user stories 1 to 7 and 15

## What to build

Every Phase 1 screen gets the approved calm look: one thing standing out, black, white and grey with one accent, colour only on interview and accepted. You choose Light, Dark or Follow Windows in Settings.

## Design

Screens: Main, Small, SidebarFilter, Settings, the job page, popups and start screens, each with its Dark twin. Rules in the design README. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Screens match the mockups, including popups over the blurred app
- [ ] A sidebar row shows job title, company and status only; rejected rows are dimmed
- [ ] Status filter and sort sit behind one button; search stays visible
- [ ] Theme is Light, Dark or Follow Windows (default) and survives a restart
- [ ] The five counters stay where they are until the overview ticket moves them
- [ ] Every Phase 1 feature still works (hand check list)
- [ ] Usable at 800x550

## Blocked by

None (can start immediately).
