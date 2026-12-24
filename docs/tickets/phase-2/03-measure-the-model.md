# 03: Measure the local model on this PC

**Status:** ready-for-human
**Issue:** #38
**Spec:** `docs/phase-2-spec.md`, user stories 37

## What to build

A report showing whether a model on this PC can sort real postings well and fast enough. The owner supplies about 20 real postings and decides from the report whether filling from a link goes ahead. Postings and per-posting results stay outside the repository.

## Design

No screens. Sources and rules in `docs/design/`; live canvas: https://claude.ai/artifact/J3X4eQtNYpTWXqjzGqkX5Y

## Acceptance criteria

- [ ] Qwen3 4B quantised and one smaller model measured on about 20 real postings
- [ ] Report gives seconds per posting, memory used, share of lines in the right section and share of fields right
- [ ] Target of about one minute per link checked; if far off, stop and discuss
- [ ] Settled: model runner compiled into the app or shipped beside it, with nothing installed by hand
- [ ] Only the summary figures go into the repository, with no posting text or real names
- [ ] The owner's answer is recorded in the decisions

## Blocked by

None (can start immediately).
