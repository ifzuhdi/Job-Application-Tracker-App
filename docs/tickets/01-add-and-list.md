# 01: Add an application and see it in the list

**Status:** ready-for-agent
**Issue:** #2
**Spec:** `docs/phase-1-spec.md`, user stories 13, 15, 16

## What to build

The app opens to the main window. You add an application by hand with just a job title and it appears in the list, still there after a restart. This is the first slice through everything: window, commands, store, database and its tests. Until the working folder ticket is done, data lives in a development folder under the app's own AppData, never in a real folder.

## Design

Screens: Main, EmptyList, NewByHand, Dark, Small. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] The Tauri app starts on Windows 11 and works offline
- [ ] An empty list shows the "No applications yet" screen
- [ ] New application (button or popup) saves with only a job title; applied date defaults to today in German time, currency to EUR
- [ ] Saving without a title shows a message and saves nothing
- [ ] The application shows in the list and its detail pane after a restart
- [ ] The popup sits over the blurred app, as in the mockups
- [ ] Store tests run on temporary folders with made-up data
- [ ] Light and dark follow Windows, and the window is usable at 800x550

## Blocked by

None (can start immediately).
