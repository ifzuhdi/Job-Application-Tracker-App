# 15: Model download and removal

**Status:** ready-for-agent
**Issue:** #50
**Spec:** `docs/phase-2-spec.md`, user stories 38 to 40, 42 and 43

## What to build

The first time the model is needed the app asks, shows the size and downloads it. An interrupted download resumes, a damaged one is rejected, and the uninstaller offers to remove it.

## Design

Screens: ModelAsk, ModelProgress, ModelFailed and their Dark twins; Settings. The uninstaller question belongs to the installer. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Asks first, with the size shown
- [ ] Resumes after an interruption
- [ ] Checked against a known checksum; a wrong file is not used
- [ ] Kept in the app's local data, outside the working folder and outside the installer
- [ ] The uninstaller asks whether to remove it too
- [ ] Without the model, the page's declared data is still filled

## Blocked by

- 03: Measure the local model on this PC (#38)
- 12: Fill from link with the data the page declares (#47)
