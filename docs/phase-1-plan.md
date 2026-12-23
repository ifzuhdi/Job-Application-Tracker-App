# Phase 1 plan

1. **Back up** `data\` with the old app closed; verify the copy by file count and
   checksums. All testing runs on a copy.
2. **Design** the interface from [design-brief.md](design-brief.md). Done as a separate
   step; the screens are not built until it exists.
3. **Back end** (does not wait for the design): Tauri project, SQLite storage, record
   and file operations, CSV export, Recycle Bin deletes, German-time dates.
4. **Import** `db.json` and the PDFs, then check every record and file against the
   source. Running it twice must be safe.
5. **Screens** from the finished design, including the three posting sections.
6. **Test** every feature with made-up data, then the import on a copy of the real data.
7. **Installer**, handed over for testing. It is unsigned, so Windows warns on first run.
   Expected to be under 10 MB (not yet measured).

The engineering review below is part of this plan: its approved decisions and required items apply to the steps above.

Phase 2 starts only after Phase 1 is accepted.

## Working folder (added after the review below)

Part of steps 3 and 5. The rules are in [requirements.md](requirements.md) and the
implementation decisions in [phase-1-spec.md](phase-1-spec.md). It adds to the store:
choosing a folder, and move, copy and start fresh. It adds two screens: first open and
change folder. The design step still has to draw them.

## Folder layout

| Path | Holds |
| --- | --- |
| `src/` | Interface (HTML, CSS, JavaScript) |
| `src-tauri/` | Rust app |
| `tests/fixtures/` | Made-up test data only |
| `docs/` | Requirements, decisions, plan, design brief |
| `scripts/`, `.githooks/` | Private-data check run before commit and push |

---

# Engineering review of docs/

## Scope record

feature answers: none asked, no cuts proposed; structure: B (smaller arrangement, D3);
accepted scope: all Phase 1 features in three Rust files (`main.rs` setup and commands,
`store.rs` records, PDFs, CSV and dates, `import.rs`); pending remedies: R1, R2, R3, R4.

## Decision ledger

### R1: What a repeat import does to data already in the new app
Finding: A1, CRITICAL, 9/10, docs/decisions.md "Migration", reviewer: eng review
Plan baseline: "A repeat import replaces the new app's copy after backing it up, so changes made only in the new app do not carry over." (approved, grilling round 1 Q2)
Runtime evidence: no code yet. Reopened because the hand-filled posting sections were approved after that answer, so a repeat import would now remove typed text.
Comparison grid:

| Choice | Current | A | B | C |
|---|---|---|---|---|
| R1 repeat import | replaces everything after a backup | adds new, refreshes untouched, keeps edited | one-time, replace only after a warning that lists losses | replaces everything after a backup |
| R2 new-app backups | unspecified, pending | pending | pending | pending |

Question D4:
D4 — What should a second import do to what you typed in the new app?
Project/branch: Job Application Tracker, main.
ELI10: You will keep using the old app while testing, then import again. The plan says that replaces the new app's copy. Since that was agreed, you added company profile, tasks and qualifications, which you type into the new app. A second import would remove them from the list (they would survive only in a backup).
Stakes if we pick wrong: hand-typed posting text disappears from your list without you noticing.
Recommendation: A because it keeps both the old app's new entries and your edits.
Completeness: A=10/10, B=7/10, C=4/10
Pros / cons:
A) Merge (recommended)
  ✅ Nothing you typed in the new app is overwritten.
  ❌ A record edited in both apps keeps the new app's version; you copy the other change by hand. (human ~4h / CC ~20min)
B) Warn first
  ✅ Simple rule: the new app is a copy of the old one.
  ❌ Keeping new entries means losing typed text. (human ~2h / CC ~10min)
C) Keep as planned
  ✅ Least work, already agreed.
  ❌ Loses typed text with only a backup to recover it from. (no extra effort)
Net: a bit more import code against the risk of retyping.
Header: Re-import
Options:
A) Merge (recommended)
Add new records; refresh records you have not edited in the new app; keep edited ones and list them in the import report. Deletions in the old app are not copied over. human ~4h / CC ~20min.
B) Warn first
Replace as planned, after a warning naming every record whose new-app changes will be removed, with a backup. human ~2h / CC ~10min.
C) Keep as planned
Replace after a backup, no warning. No extra effort.

State: approved
Actual answer: A) Merge (D4)
Accepted scope: import adds new records, refreshes records unedited in the new app, keeps edited ones and lists them in the import report; old-app deletions are not copied over.
History: grilling round 1 Q2 approved "replace after backup".

### R2: Backups of the new app's database
Finding: A2, CRITICAL, 8/10, docs/phase-1-plan.md step 1, reviewer: eng review
Plan baseline: step 1 backs up only the old `data\` ("Back up `data\` with the old app closed"); nothing backs up the new database.
Runtime evidence: no code yet; the old app keeps no automatic backup either (`server/store.js` `save()` rewrites db.json only).
Comparison grid:

| Choice | Current | A | B | C |
|---|---|---|---|---|
| R1 repeat import | merge (D4) | merge (D4) | merge (D4) | merge (D4) |
| R2 new-app backups | none | automatic, on start, last 14 kept | manual button | none |

Question D5:
D5 — Should the new app back up its own records?
Project/branch: Job Application Tracker, main.
ELI10: Once you stop using the old app, the new database is the only up-to-date list of your applications. The plan backs up the old data before moving it, but nothing after that.
Stakes if we pick wrong: a damaged file or a bad edit could cost every record; the app would stop with a message and have nothing to restore.
Recommendation: A because it needs nothing from you and the file is small.
Completeness: A=10/10, B=6/10, C=2/10
Pros / cons:
A) Automatic (recommended)
  ✅ A recent copy exists without you doing anything.
  ❌ Keeps up to 14 small extra files, on the same disk, so it does not cover a lost laptop. (human ~2h / CC ~10min)
B) Button
  ✅ You choose when and where to save.
  ❌ Only as recent as the last time you remembered. (human ~2h / CC ~10min)
C) None
  ✅ No extra code.
  ❌ No way back after damage. (no effort)
Net: ten minutes of work against losing the list.
Header: Backups
Options:
A) Automatic (recommended)
On each start, save a dated copy of the database (records, not PDFs) and keep the last 14. human ~2h / CC ~10min.
B) Button
A "Back up now" action that saves a copy where you choose. human ~2h / CC ~10min.
C) None
No backup of the new database.

State: approved
Actual answer: A) Automatic (D5)
Accepted scope: on each start save a dated copy of the database (records, not PDFs) and keep the last 14.
History: none

### R3: Where an attached PDF opens
Finding: A3, CRITICAL, 9/10, docs/requirements.md "Same features as now", reviewer: eng review
Plan baseline: same features as now; the old app's README says "Attached PDFs open in another app window."
Runtime evidence: `web/app.js` opens PDFs with `href="/files/${file.id}" target="_blank"`, served by the local server, which the Rust app does not have.
Comparison grid:

| Choice | Current | A | B |
|---|---|---|---|
| R1 repeat import | merge (D4) | merge (D4) | merge (D4) |
| R2 new-app backups | automatic (D5) | automatic (D5) | automatic (D5) |
| R3 PDF viewer | app window (old) | Windows default PDF app | app window |

Question D6:
D6 — Where should an attached PDF open?
Project/branch: Job Application Tracker, main.
ELI10: Today, clicking a PDF opens it in a second window of the tracker. The new app has to do this differently either way. It can hand the file to whatever you normally use for PDFs, or show it in its own window again.
Stakes if we pick wrong: opening documents feels different from today, or there is extra window code to maintain.
Recommendation: A because it is simpler and your usual PDF program can print, search and annotate.
Pros / cons:
A) Windows PDF app (recommended)
  ✅ Least code; your usual PDF tools work.
  ❌ Different from today: it opens in another program. (human ~1h / CC ~5min)
B) Tracker window
  ✅ Behaves as it does now.
  ❌ More window code, with only the built-in viewer's features. (human ~4h / CC ~15min)
Net: familiar window against less code. These options differ in kind, not coverage — no completeness score.
Header: PDF viewer
Options:
A) Windows PDF app (recommended)
Open the PDF with the default PDF program on this PC. human ~1h / CC ~5min.
B) Tracker window
Open the PDF in a second tracker window, as today. human ~4h / CC ~15min.

State: approved
Actual answer: A) Windows PDF app (D6)
Accepted scope: open PDFs with the default PDF program.
History: none

## Required by already approved contracts (no new choice)

- From "Same features as now": set `dragDropEnabled: false` in `tauri.conf.json` so PDF drag and drop works on Windows; "Download a copy" and "Export CSV" use a native Save dialog; posting links open in the default browser; delete confirmations stay; only one instance runs (`server` lock in today's `main.js`).
- From "never lose data": write the file first, then the database row; recycle only after the database change is saved; if recycling fails, keep the file and say so; store a schema version and back up before any migration.
- From "reads existing records without loss": import copies values as they are. The three posting sections have no 500-character limit (today's `cleanText` default) and nothing is cut silently.
- From the SQLite decision: tables for applications, events and files; posting sections as text columns.
- Status and file-kind lists live in one place (today they are repeated in `server/store.js` and `web/app.js`).
- Write down the command list and record shape before the screens are designed, so design and back end fit.

### R4: Tests that protect today's behaviour during the rewrite
Finding: T1, CRITICAL, 9/10, docs/phase-1-plan.md step 6, reviewer: eng review
Plan baseline: "Test every feature with made-up data, then the import on a copy of the real data."
Runtime evidence: the old app has only `smoke.js`; the repository has no tests.
Comparison grid:

| Choice | Current | A | B | C |
|---|---|---|---|---|
| R1 repeat import | merge (D4) | merge (D4) | merge (D4) | merge (D4) |
| R2 new-app backups | automatic (D5) | automatic (D5) | automatic (D5) | automatic (D5) |
| R3 PDF viewer | Windows PDF app (D6) | same | same | same |
| R4 test depth | unnamed manual testing | automated storage and import tests plus checklist | automated import test plus checklist | manual checklist |

Question D7:
D7 — How should the rewrite be tested?
Project/branch: Job Application Tracker, main.
ELI10: The new app rewrites everything that saves and changes your records. The plan says to test every feature but not how. Behaviour to keep: status changes add timeline entries, one resume and one cover letter are replaced, dates and numbers are cleaned, CSV keeps its format. Intended changes: recycle instead of erase, German time, stop on damage, merge import, backups.
Stakes if we pick wrong: a rewritten rule silently behaves differently and you notice after records are wrong.
Recommendation: A because these rules are small to test and hard to check by hand.
Completeness: A=10/10, B=7/10, C=3/10
Pros / cons:
A) Full (recommended)
  ✅ Every rule above is rechecked automatically on each change.
  ❌ More test code to keep; screens are still checked by hand. (human ~1 day / CC ~20min)
B) Import only
  ✅ Protects the move of your data.
  ❌ Everyday edits and file replacement are only checked by hand. (human ~3h / CC ~10min)
C) By hand
  ✅ No test code.
  ❌ Nothing catches a later change that breaks a rule. (human ~2h per round)
Net: twenty minutes of test writing against silent mistakes in your records.
Header: Tests
Options:
A) Full (recommended)
Automated tests (cargo test) for every storage, file, CSV, date, backup and import rule with made-up data, plus a manual screen checklist. human ~1 day / CC ~20min.
B) Import only
Automated import comparison test plus the manual checklist. human ~3h / CC ~10min.
C) By hand
Manual checklist only.

State: approved
Actual answer: A) Full (D7)
Accepted scope: cargo tests for every storage, file, CSV, date, backup and import rule with made-up data, plus a manual screen checklist.
History: none

### R5: TODO for spreadsheet formulas in the CSV export
Finding: C1, INFORMATIONAL, 7/10, docs/requirements.md "Fill from a link", reviewer: eng review
Plan baseline: CSV export is kept as it is.
Runtime evidence: `server/store.js` `cell()` quotes only `";` and newlines, so a value starting with `=` is read by Excel as a formula.
Comparison grid:

| Choice | Current | A | B | C |
|---|---|---|---|---|
| R1 to R4 | approved (D4 to D7) | same | same | same |
| R5 CSV formula guard | none | TODO for Phase 2 | skipped | built in Phase 1 |

Question D8:
D8 — Note a CSV safety fix for later?
Project/branch: Job Application Tracker, main.
ELI10: In Phase 2, job titles and company names come from web pages. If one starts with "=", Excel would treat it as a formula when you open the exported CSV. Today you type these yourself, so the risk starts with Phase 2.
Stakes if we pick wrong: forgotten, a hostile posting could put a working formula into your spreadsheet.
Recommendation: A because it matters only once web text is imported.
Pros / cons:
A) Add to TODOs (recommended)
  ✅ Recorded and done together with Phase 2.
  ❌ Not protected until then. (human ~15min / CC ~2min)
B) Skip
  ✅ Nothing to track.
  ❌ Easy to forget. (no effort)
C) Build now
  ✅ Protected from the start.
  ❌ Changes today's CSV output in a phase meant to match it. (human ~1h / CC ~5min)
Net: note it now or change the export early. These options differ in kind, not coverage — no completeness score.
Header: CSV note
Options:
A) Add to TODOs (recommended)
Record it in TODOS.md, to do in Phase 2. human ~15min / CC ~2min.
B) Skip
Do not record it.
C) Build now
Escape such values in the Phase 1 export. human ~1h / CC ~5min.

State: approved
Actual answer: C) Build now (D8)
Accepted scope: Phase 1 CSV export escapes values that begin with =, +, -, @, tab or carriage return, so Excel shows them as text; covered by the CSV tests.
History: none

Approval readiness: PASS (R1 D4, R2 D5, R3 D6, R4 D7, R5 D8; structure D3)

## Findings

Scope Challenge: no issues found. Result: scope accepted as-is.

Architecture
1. [CRITICAL] (confidence: 9/10) docs/decisions.md "Migration": a repeat import would remove typed posting sections. Accepted: merge (D4).
2. [CRITICAL] (confidence: 8/10) docs/phase-1-plan.md:3: no backup of the new database. Accepted: automatic (D5).
3. [CRITICAL] (confidence: 9/10) docs/requirements.md:27: PDF opening, downloads and drag and drop depend on the old local server or need Tauri settings. Accepted: D6 and required items.
4. [CRITICAL] (confidence: 8/10) docs/requirements.md:27: the single-instance rule was not in the plan. Accepted: required item.
5. [INFORMATIONAL] (confidence: 7/10) docs/phase-1-plan.md:7: write order between files and database, and a schema version, were unstated. Accepted: required items.

Code quality
1. [CRITICAL] (confidence: 8/10) docs/requirements.md:27: copying today's 500-character limit would cut posting sections. Accepted: required item.
2. [INFORMATIONAL] (confidence: 9/10) docs/phase-1-plan.md:7: status and file-kind lists are repeated today. Accepted: required item.
3. [INFORMATIONAL] (confidence: 7/10) docs/requirements.md:27: CSV values can be read as formulas. Accepted: build now (D8).

Tests: 1. [CRITICAL] (confidence: 9/10) docs/phase-1-plan.md:12: no named tests for rewritten behaviour. Accepted: full (D7).

Performance: no issues found at this size (tens to hundreds of records). Pass files as paths or bytes, not base64.

## Two shapes of the screen-to-Rust boundary

A (picked): one command per action: list, create, update, set_status, remove_event, remove, add_file, remove_file, open_file, save_copy, export_csv, import.
B: two commands, `load()` and `apply(action)`.
B only moves the same choices into one enum, so it hides nothing more. Red flags: the duplicated status and file-kind lists (hand-synced list), fixed above; no others.

## What already exists

- `server/store.js` in the old app is the behaviour reference for `store.rs`; `web/app.js` for screen features.
- Reuse: rusqlite (bundled), a Recycle Bin crate, Tauri's dialog, opener and single-instance plugins.
- Distribution: built and released by hand (`tauri-cli` on the developer PC only, then a GitHub release). No CI in this phase.

## NOT in scope

- Off-disk backup: the automatic backups stay on the same disk.
- Code signing: Windows warns on first run.
- CI builds and auto-update.
- Everything in Phase 2.

## Test coverage

```
CODE PATHS (all planned, cargo test)          USER FLOWS (manual checklist)
store.rs                                      add application, expand row
  |- create / update / set_status   [GAP]     attach, replace, remove PDF (button and drop)
  |- remove_event / remove          [GAP]     open PDF, download copy, export CSV
  |- add_file / replace one-slot    [GAP]     search, filter, sort, keyboard shortcuts
  |- remove_file, recycle fails     [GAP]     second launch focuses first window
  |- date, number, text cleaning    [GAP]     damaged database shows message
  |- CSV format and escaping        [GAP]     800x550 window, light and dark
  |- backup, keep 14                [GAP]
  `- schema version, damaged db     [GAP]
import.rs
  |- first import, field fidelity   [GAP]
  |- repeat: new / untouched / edited [GAP]
  |- missing or unreadable PDF      [GAP]
  `- old data never written         [GAP]
COVERAGE: 0/12 code paths (nothing built yet)
```

PDF test files are generated by the tests, because `.gitignore` blocks committed PDFs.

## Failure modes

| Path | Failure | Handled by | User sees |
| --- | --- | --- | --- |
| Import | a PDF is missing or locked | test, import report | listed in report |
| Add file | disk full mid-copy | file-then-row order, test | error, no record |
| Delete | recycle fails | test | message, file kept |
| Start | database damaged | test | message, backups available |
| Backup | cannot write copy | test | warning |

Critical gaps: 0.

## Implementation Tasks

- [ ] **T1 (P1, human: ~1d / CC: ~30min)**: store.rs. Records, files, cleaning rules, tables, schema version, write order, no section limit. Files: src-tauri/src/store.rs. Verify: cargo test.
- [ ] **T2 (P1, human: ~1d / CC: ~30min)**: import.rs. Merge import with report. Files: src-tauri/src/import.rs. Verify: cargo test with synthetic db.json.
- [ ] **T3 (P1, human: ~2h / CC: ~10min)**: store.rs. Automatic backups, keep 14. Verify: cargo test.
- [ ] **T4 (P1, human: ~1d / CC: ~30min)**: main.rs and tauri.conf.json. Commands, single instance, drag and drop setting, open PDF, Save dialogs, external links. Verify: manual checklist.
- [ ] **T5 (P2, human: ~2h / CC: ~5min)**: docs. Command list and record shape for the design step. Verify: read with design brief.
- [ ] **T6 (P2, human: ~1h / CC: ~5min)**: store.rs. CSV formula escaping. Verify: cargo test.
- [ ] **T7 (P1, human: ~1d / CC: ~20min)**: tests and checklist from the coverage list. Verify: cargo test passes.

## Parallelization

Sequential implementation, no parallelization opportunity (one Rust crate; screens wait for the design).

## Reality rows

| premise | claim | receipt | verdict |
| --- | --- | --- | --- |
| 1 | old app is Electron with a local server | docs/requirements.md:19 | verified against old source |
| 2 | installer under 10 MB | docs/phase-1-plan.md:14 | unverified |

REALITY: premise-table finding 1 of 2 premises unverified (installer size) docs/phase-1-plan.md:14
REALITY: already-done pass remote holds only the initial commit docs/phase-1-plan.md:7
REALITY: surface-check pass the plan names no CLI command or route docs/phase-1-plan.md:7
REALITY: binding-decisions pass no logged decisions; docs/decisions.md is binding docs/decisions.md:3
REALITY: numbers pass installer size marked not measured; record count is approximate docs/design-brief.md:18
REALITY: deferred-asks pass no linked issue docs/requirements.md:27
REALITY: pr-count pass no ship policy; one change set docs/phase-1-plan.md:7

## Completion summary

- Scope Challenge: scope accepted as-is
- Reality rows: 7/7, 1 unverified premise
- Architecture: 5 issues. Code quality: 3. Tests: 1 issue, 12 gaps. Performance: 0
- NOT in scope and What already exists: written
- TODOs: 1 proposed, built now instead
- Failure modes: 0 critical gaps
- Unresolved decisions: 0
- Outside voice: unavailable (codex not installed; no subagent was requested)
- Parallelization: 1 lane
- Lake Score: 3/3 (D4, D5, D7)

## GSTACK REVIEW REPORT

| Review | Trigger | Why | Runs | Status | Findings |
|--------|---------|-----|------|--------|----------|
| CEO Review | `/plan-ceo-review` | Scope & strategy | 0 | — | — |
| Outside Review | codex (plan review) | Independent 2nd opinion | 1 | unavailable | none obtained |
| Eng Review | `/plan-eng-review` | Architecture & tests (required) | 1 | ISSUES OPEN | 20 issues, 0 critical gaps; all answered |
| Design Review | `/plan-design-review` | UI/UX gaps | 0 | — | — |
| DX Review | `/plan-devex-review` | Developer experience gaps | 0 | — | — |

- **OUTSIDE COVERAGE:** codex, plan review, unavailable (not installed; no in-host reviewer dispatched).
- **VERDICT:** No review is marked CLEAR. Every finding has an answer and the accepted items are still to be built.

NO UNRESOLVED DECISIONS
