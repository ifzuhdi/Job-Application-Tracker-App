# Phase 2 plan

Status: **approved** on 2026-12-24, after the engineering review below. Updated the same day
with a status bug fix and a box plot (see "Second review"). Nothing here is built yet.

Phase 2 gives the app a calmer look, fills an application from a posting link, keeps one
folder per job and opens on an overview. It replaces "Phase 2: automation" in
[requirements.md](requirements.md) where the two differ (see "Changes to earlier
decisions").

## Order of work

| Step | What | You can test |
| --- | --- | --- |
| 0 | Design every Phase 2 screen as mockups | Approve the mockups |
| Fix | Status and timeline dates agree (its own pull request, first) | Remove a rejected date, then reject again |
| 1 | New look, window, theme, sidebar | The app looks and behaves as designed |
| 2a | Measure the local model on this PC | A report: time and accuracy per posting |
| 2b | Fill from link | Paste a link, check, save |
| 2c | Job folders | Folders are made and listed on the job page |
| 3 | Overview | The home screen with its charts |

Each step is one or more pull requests, built test-first. Step 2b waits for your answer
on the 2a report.

## Fix: status and timeline dates

Today removing a "Rejected" date leaves the job rejected, and pressing Rejected again does
nothing, so the date cannot be put back.

- Removing the date of the current status sets the job back to its newest remaining date
  (latest date; if equal, the one added last), or No answer if none is left. The status
  date follows. Removing a date of another status changes nothing else (R6).
- Clearing the status date in the edit form counts as removing that date (R6).
- Pressing the status a job already has opens the date and note box, filled with what is
  there. Saving corrects that date, or adds it if missing. A date changed in the edit form
  does the same. No answer has no date, so pressing it again does nothing (R7).
- Jobs already stuck are not changed by themselves: press Rejected and save a date.

## Step 0: design

Screens: overview (with data, with no data), job page (with a folder, without one, folder
missing), sidebar (normal, narrow, hidden), link box, reading bar, review before saving (filling,
filled, partly filled, site blocked), already-applied warning, model download (ask,
progress, failed), settings. Each in light and dark.

Rules for the look:

- One thing stands out per screen.
- Black, white and grey, with one accent colour for the main action.
- Colour marks only interview and accepted. Rejected jobs are dimmed grey.
- A sidebar row shows job title, company and status. Nothing else.
- The five counters move from the sidebar to the overview.
- Mockups use made-up companies, people and jobs.

## Step 1: new look

- **Window:** first start takes about 80% of the screen's usable area, centred. Later
  starts restore size and position. A saved position that is off every screen is ignored.
- **Theme:** Light, Dark or Follow Windows (default), in Settings.
- **Sidebar:** drag to resize (240 to 420 px), double-click the edge to reset, Ctrl+B to
  hide. Width and hidden state are remembered.
- **Sidebar controls:** search stays visible; status filter and sort sit behind one button.

Done when every Phase 1 feature still works (run [hand-check.md](hand-check.md)) and the
three settings survive a restart.

## Step 2a: measure the model

Before building on a model, measure it on this PC with about 20 real postings. The
postings and results stay outside the repository.

- Candidate: Qwen3 4B, quantised (about 2.5 GB). A smaller one is measured beside it.
- Measured: seconds per posting, memory used, share of lines put in the right section,
  share of fields right.
- Target: under about one minute per link. If it is far off, stop and discuss.
- Also settled here: whether the model runner is compiled into the app or shipped beside
  it in the installer. Either way you install nothing by hand.

## Step 2b: fill from link

**Start:** paste a link anywhere in the app (Ctrl+V, when not typing in a field), or
press New and use the link box at the top.

**Reading, in this order:**

1. Download the page. Only `http` and `https` links.
2. Read the job data the page itself declares (schema.org `JobPosting`).
3. If the page is empty without scripts, load it in a hidden window and read it there.
   That window gets no access to the app's commands or files.
4. Ask the local model for what is still missing.
5. If the site blocks the app or needs a login, you paste the text into the same screen.

Reading runs in the background and never holds the lock on your data, so the app stays
usable. Downloads have a size and time limit. The hidden window opens no new windows,
downloads nothing and is closed when done or after a time limit.

**The model never writes text.** The page is split into numbered lines and the model
answers only with line numbers for company profile, tasks and qualifications. The app
copies those lines. So the wording and language are the posting's own, and a page that
tries to give the model instructions can only cause wrong line choices, which you see
before saving.

**Fields:** job title, link, company, city, salary, posted date, application deadline,
company profile, tasks, qualifications. A short value from the model (title, company,
city, salary) is used only if it appears word for word on the page. Anything not found
stays empty.

**Review:** the normal form, filled. Fields appear as they are found. A field you have typed in is never overwritten. Nothing is saved until
you press Save. "Hide while reading" shrinks the popup to a small progress bar so you can
browse your jobs; one link is read at a time (review R3).

**Already applied:** warn if the link matches an existing one (ignoring tracking
parameters), or if the same company has a very similar title in the same city. Case,
"GmbH"-style endings and "(m/w/d)" are ignored in the comparison. Rejected applications
count. The warning shows the earlier date and result; you can continue.

**Model download:** asked the first time it is needed, with the size shown. The file is
checked against a known checksum, and an interrupted download can resume. Without the
model, only the page's own data is filled. The file is kept in the app's local data
(`%LOCALAPPDATA%`), outside the working folder. The uninstaller asks whether to remove
it too; answering no keeps it for the next install. (Review R1.)

**Existing applications:** a "Fill from link" button on the job page fills empty fields.
Replacing text that is already there asks first.

## Step 2c: job folders

**Layout:** `<working folder>\Job\<Company>\[City] Job name\`.

- Made when a new application is saved. No city means no brackets.
- Characters Windows forbids become `_`. Long names are cut so that the full path of a
  file inside stays usable in Word.
- An existing company folder is reused, ignoring case. Nothing is renamed or overwritten.
- If the folder already belongs to another application, the already-applied warning is shown;
  on continue the new one gets "[City] Job name (YYYY-MM)", then " 2". A same-named folder that
  belongs to no application is offered: connect it or make a new one (review R4).
- **The app never writes, moves or deletes files in a job folder.** You work there.
  Deleting an application leaves its folder alone.

**Job page:** lists the folder's files, with "Open folder" and click to open.
Documents and pictures open; any other file type is only highlighted in Explorer (review R2). For a job
with a folder this replaces the resume, cover letter and certificate slots and drag and
drop. Files already attached in the app are kept and stay openable.

**Existing applications:** their folders were made by hand-run copying before Phase 2
(88 of 89). The app reads `Tracker Data\folder-map.json` once to connect them. It does
not guess folder names. "Choose folder" on the job page connects or repairs one. A job without a folder also has
"Make folder" (review R5). After the one-time read the app says how many it connected.

## Step 3: overview

The home screen. Clicking a job shows that job; "Overview" or Esc returns. From top to
bottom:

1. Applications this week, against last week. Weeks start on Monday, German time.
2. A calendar of days, darker where more were sent.
3. A Sankey diagram.
4. Typical reply time (median), and the longest waits.
5. A box of applications per business day, as a horizontal box plot.

The five counters from the old sidebar sit here too, as quiet figures.

**Sankey stages:** Applied → Waiting, No reply, Rejected without interview, Interview 1.
Then Interview 1 → 2 → 3, each ending in Accepted, Rejected or still open. Taken from the
dated timeline, so an interview followed by a rejection is counted as both.

The diagram ends in one column on the right: Accepted, Still open, No reply, Rejected, each
once, whichever stage it came from (owner request while reviewing the mockups).

- **No reply:** no answer after 60 days. It changes only the chart, not the status.
- **Reply time:** days from applied date to the first timeline entry. Applications with
  no reply are not in the median.
- **Period:** All time (default), 90 days, 30 days, by applied date.
- Clicking a band or a day lists those applications.

**Box plot:** one horizontal box (R8, R9).

- Each business day is one value: the number of applications with that applied date.
  Business days are Monday to Friday, German time; a day with none counts as 0.
- From the first applied date (or the start of the chosen period) to today. It follows the
  same All time, 90 days, 30 days switch.
- Shows the middle half as the box, the median as a line, whiskers to 1.5 times the box
  width, and days beyond them as dots. Hovering shows the figures in words.
- Applications sent on a weekend are not in the box; their number is written under it.
  Applications without an applied date are left out.

The figures are computed in the store, where they can be tested. The charts are drawn in
the app itself, with no chart library and no network.

## Data changes

| Change | Why |
| --- | --- |
| Posted date, deadline | Filled from the posting |
| Folder, relative to the working folder | Still right after the working folder is moved |
| Settings: theme, sidebar width, sidebar hidden | Step 1 |

The database is backed up before it is changed, as it already is.

## Testing

- Store tests with made-up data: folder names, duplicate matching, overview figures.
- Reading tests with made-up saved pages: declared job data, none, blocked, broken.
- The model is tested by the 2a measurement, not in automated tests.
- A hand check list for the screens, extended for Phase 2.

Added by the review:

- A database from Phase 1 opens with every record and timeline entry unchanged.
- "Import again" leaves a connected folder, posted date and deadline as they are.
- Making a folder never renames or overwrites; moving the working folder keeps the
  links.
- A field you typed stays when the reading result arrives.
- A file type that is not a document is not opened.
- A download over the limit, or too slow, ends with a message and the paste box.

Added by the second review:

- Removing the current status's date falls back to the newest remaining one, then to No
  answer; removing another status's date keeps the status.
- Clearing the date in the edit form behaves the same.
- Saving the status a job already has corrects its date and keeps one timeline entry.
- A job stuck as rejected with no date gets one by pressing Rejected.
- "Import again" does not bring back a removed date.
- Box plot figures: no applications, one business day, mostly zeros, weekends, the 30 day
  period, and a clock change.

## Changes to earlier decisions

| Before | Now |
| --- | --- |
| Folder gets a posting PDF | Posting saved as text in the app; no PDF (already decided) |
| Documents are attached inside the app | Jobs with a folder list the folder; the app writes nothing there |
| Five counters and document marks in the sidebar | Counters on the overview; no marks in rows |
| Window 1280×850 | About 80% of the screen, then remembered |
| Theme follows Windows | Light, Dark or Follow Windows |

## Out of scope

Cloud services, applying for jobs from the app, reminders, weekly targets, editing
documents in the app, and publishing an installer release (still open from Phase 1).

## For you to check

1. **Names that were cut or corrected** in the new folders: see the matching list.
2. **Files in a job folder** replace the document slots. CSV export keeps its columns;
   the document columns then describe only files attached in the app.
3. **Login-only sites** will need pasted text. No sign-in is stored or automated.
4. **The model may be too slow** on a PC without a graphics card. Step 2a answers this
   before anything depends on it.
5. **Public holidays** count as business days; they differ by federal state.
6. **The box may sit at zero** if most business days have no application. That is what the
   data says; the figures are written beside it.
7. **The mockups** do not show the box plot yet.

---

# Engineering review

Target: this plan (`docs/phase-2-plan.md`). The plan above is as submitted; approved
changes are marked here.

## Scope record

feature answers: none asked, no feature cuts proposed; structure: Smaller arrangement (D1);
accepted scope: every feature in the plan, with a `reading` part (link or pasted text in,
draft out), folder rules and overview figures in the store, and two new screen files;
pending remedies: R1 to R4.

## Decision ledger

### R1: how the model arrives and where it is kept
Finding: 1, INFORMATIONAL, 8/10, docs/phase-2-plan.md:98, review
Plan baseline: downloaded on first use after asking; location not stated
Runtime evidence: an NSIS installer cannot exceed about 2 GB (tauri-apps/tauri issue 7372, NSIS documentation, web search); the model is about 2.5 GB
Comparison grid:

| Choice | Current | A | B | C |
| --- | --- | --- | --- | --- |
| R1 arrival | download on first use | setup plus model file side by side | one setup file, smaller model | download on first use |
| R1 model | Qwen3 4B candidate | same | under 2 GB, chosen by step 2a | same |
| R1 location | not stated | app's local data | app's local data | app's local data |
| R2 to R4 | pending | pending | pending | pending |

Question D3:
D3 — The model can't go inside one installer at this size. How should it come with the app?
ELI10: You want the model installed with the app. A Windows installer of this kind stops at about 2 GB, and the planned model is about 2.5 GB.
Stakes: Forcing it in means the installer cannot be built.
Recommendation: Two files side by side, because you get the model at installation without giving up the better model.
Pros / cons:
Setup plus model file
✅ Nothing is downloaded after installing, and the planned model stays
❌ You keep two files together, about 2.5 GB
One file, smaller model
✅ A single setup file, as you asked
❌ A smaller model is likely to sort postings less well; not yet measured
Download on first use
✅ Small installer
❌ Not what you asked for
Net: one file against the stronger model.
Header: Model file
Options:
A) Setup plus model file (recommended)
The setup file and the model file sit in one folder. Installing copies the model into the app's local data. Reinstalling keeps it.
B) One file, smaller model
Use a model small enough that one setup file stays under 2 GB. Step 2a measures it first.
C) Download on first use
As first planned: the app asks and downloads the model later.

State: approved
Actual answer: D3, own words: "Change my mind about inside the installer. Install the model in the app data. But when deinstall, also ask whether it should uninstall the installed model as well"
Accepted scope: the model is not in the installer; the app downloads it into its local data as planned (asks first, shows size, checksum, resume); the uninstaller asks whether to remove the model too.
History: D2 asked "app data on this PC" or "inside the working folder". Owner answered: "I want it to be packed as one during the installation".

### R2: what "click to open" does in a job folder
Finding: 2, INFORMATIONAL, 6/10, docs/phase-2-plan.md:117, review
Plan baseline: "lists the folder's files, with Open folder and click to open"
Runtime evidence: the app opens stored documents with the PC's default program (commands.rs open_document); those are the PDFs it took in itself. A job folder can hold any file.
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R2 click | opens any file | documents and pictures open; other files are shown in Explorer | opens any file |
| R3, R4 | pending | pending | pending |

Question D4:
D4 — What should a click on a file in a job folder do? (Phase 2 plan, line 117)
ELI10: The job page will list whatever is in the folder. Clicking a file opens it with Windows, and for a program that means running it.
Stakes: A downloaded program or script saved there by mistake would run on one click.
Recommendation: Open documents only, because you lose nothing you work with and a stray program cannot run.
Pros / cons:
Documents open, others are shown
✅ PDF, Word, slides, sheets, text and pictures open on a click
❌ Anything else takes one more click in Explorer
Open anything
✅ One rule
❌ A program or script runs on one click
Net: one extra click on rare files against accidental runs.
Header: Open files
Options:
A) Open documents only (recommended)
PDF, Word, Excel, PowerPoint, text, Markdown and pictures open. Any other type is highlighted in Explorer.
B) Open anything
Every file opens with whatever Windows would use.

State: approved
Actual answer: D4, "Open documents only (recommended)"
Accepted scope: PDF, Word, Excel, PowerPoint, text, Markdown and pictures open on a click; any other type is highlighted in Explorer.

### R3: what you can do while a link is being read
Finding: 3, CRITICAL, 8/10, docs/phase-2-plan.md "Review: the normal form, filled", review
Plan baseline: "Fields appear as they are found and you can keep using the app"
Runtime evidence: the new-application form is a popup over the blurred app, so nothing behind it can be used; reading may take about a minute
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R3 while reading | "keep using the app" | popup can be tucked away into a small bar | popup stays; you can type in it |
| R4, R5 | pending | pending | pending |

Question D5:
D5 — While a link is being read, can you leave the form? (Phase 2 plan, step 2b)
ELI10: The form is a popup that blurs the app behind it. Reading may take about a minute, and the plan says you can keep using the app.
Stakes: As written the two cannot both be true.
Recommendation: A small reading bar, because you can check other jobs while it works and nothing typed is lost.
Pros / cons:
Tuck into a small bar
✅ Browse your jobs while it reads; click the bar to return
❌ One more screen state to design and test
Popup stays
✅ Simplest, and matches how New works today
❌ You wait up to a minute, able only to type in the form
Net: freedom while waiting against one more state.
Header: While reading
Options:
A) Tuck into a small bar (recommended)
A "Hide while reading" button shrinks the popup to a bar showing progress. One link is read at a time. Nothing is saved until you press Save.
B) Popup stays
The popup stays until you save or cancel. You can type in it while fields arrive.

State: approved
Actual answer: D5, "Tuck into a small bar (recommended)"
Accepted scope: a "Hide while reading" button shrinks the popup to a progress bar; one link is read at a time; nothing is saved until Save.

### R4: a second application that would get the same folder
Finding: 4, CRITICAL, 7/10, docs/phase-2-plan.md "If the folder already exists, the already-applied warning is shown", review
Plan baseline: warn; what happens after "continue" is not stated
Runtime evidence: two openings with the same company, city and title are possible (a re-posted job)
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R4 after continue | not stated | new folder with the month added | both use the one folder |
| R5 | pending | pending | pending |

Question D6:
D6 — If you apply again to a job that already has a folder, which folder does the new one get? (Phase 2 plan, step 2c)
ELI10: A company may post the same job again. The folder name would be the same as the earlier one.
Stakes: In one shared folder, you could edit or overwrite the resume you sent the first time.
Recommendation: A new folder with the month, because each application keeps exactly what you sent.
Pros / cons:
New folder with the month
✅ The earlier documents stay untouched
❌ Two folders with almost the same name
Share the folder
✅ One place per job
❌ Old and new versions mix
Net: one more folder against mixed documents.
Header: Same folder
Options:
A) New folder with month (recommended)
"[City] Job name (2026-12)", then " 2" if that exists too. Also used when a folder of that name is there but belongs to no application: you are asked to connect it or make a new one.
B) Share the folder
The new application is connected to the existing folder.

State: approved
Actual answer: D6, "New folder with month (recommended)"
Accepted scope: the new application gets "[City] Job name (YYYY-MM)", then " 2"; a same-named folder that belongs to no application is offered for connecting.

### R5: applications that have no folder
Finding: 5, INFORMATIONAL, 8/10, docs/phase-2-plan.md "Made when a new application is saved", review
Plan baseline: folders are made only for new saves; existing 89 are connected once; "Choose folder" connects one
Runtime evidence: import.rs brings in applications from the old app, which have no folder; one of the 89 has none
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R5 no folder | only "Choose folder" | "Make folder" and "Choose folder" | only "Choose folder" |

Question D7:
D7 — For a job that has no folder, should the job page offer to make one? (Phase 2 plan, step 2c)
ELI10: Folders are made when you save a new job. Jobs brought in from the old app, and one of your 89, have none.
Stakes: Without a button you have to create and name the folder yourself.
Recommendation: Add "Make folder", because the app already knows the naming rule.
Pros / cons:
Make folder button
✅ One click, named the same way as the others
❌ One more button on those job pages
Choose folder only
✅ Nothing extra
❌ You name folders by hand
Net: one button against hand-made folders.
Header: No folder
Options:
A) Add Make folder (recommended)
The job page shows "Make folder" and "Choose folder". The folder is made only when you press it.
B) Choose folder only
As planned.

State: approved
Actual answer: D7, "Add Make folder (recommended)"
Accepted scope: a job without a folder shows "Make folder" and "Choose folder"; the folder is made only on press.

Approval readiness: PASS. D1 (structure, "Smaller arrangement"), R1/D3, R2/D4, R3/D5,
R4/D6, R5/D7, each answered by the owner.

## Review body

### Scope Challenge

Result: scope accepted as-is (R5 adds one button). Findings are R1 to R5 above.

Reality rows:

| Premise | Receipt | Verdict |
| --- | --- | --- |
| Documents open with the PC's default program | src-tauri/src/commands.rs:253 | verified |
| The new-application form blocks the app behind it | src/form.js:71 `showModal` | verified |
| Database is at version 7 | src-tauri/store/src/schema.rs:6 | verified |
| Imported applications get no folder | src-tauri/store/src/import.rs:307 | verified |
| 88 of 89 folders were made | folder-map.json, outside the repository | unverified here |
| The model is about 2.5 GB | plan estimate | unverified |
| About one minute per link is reachable | none until step 2a | unverified |

REALITY: premise-table finding unverified=3 docs/phase-2-plan.md:58
REALITY: already-done pass nothing for Phase 2 on origin/main docs/phase-2-plan.md:14
REALITY: surface-check pass no command or route named that does not exist docs/phase-2-plan.md:65
REALITY: binding-decisions pass no logged decisions for this branch docs/phase-2-plan.md:5
REALITY: numbers finding model size and time are estimates until 2a docs/phase-2-plan.md:58
REALITY: deferred-asks pass no linked issue docs/phase-2-plan.md:1
REALITY: pr-count pass one or more pull requests per step, as the plan says docs/phase-2-plan.md:23

### Architecture

Two shapes for the new reading part. Chosen: one entrance,
`read(link or text, on_field) -> Draft`, which hides download, page data, hidden window
and model. Other: the screen calls each stage in turn. The first hides more behind less
and can be tested with saved pages.

```
link/text -> [download] -> [page data] -> complete? --yes--> draft
                 |              | missing
                 | empty        v
                 v         [local model: line numbers] --> draft --> review form --Save--> store
          [hidden window] ------^                                          |
                 | blocked                                                 v
                 +--> paste box                                  Job\<Company>\[City] Job name
```

Findings: R1 to R5, and: [INFORMATIONAL] (confidence: 7/10) the hidden window loads any
page, so it needs limits on new windows, downloads and time (added to step 2b).
Dispositions: all accepted.

### Code quality

No issues found in the plan. To watch while building: jobs with and without a folder show
documents in two ways. Keep that choice in one place.

### Tests

```
CODE                                         WHAT YOU DO
reading                                      fill from link
  [GAP] page declares job data                 [GAP] [E2E] paste, check, save
  [GAP] no data / broken / empty page          [GAP] type while it reads
  [GAP] blocked -> paste text                  [GAP] hide the popup and return
  [GAP] limit on size and time                 [GAP] already applied, continue
  [GAP] [EVAL] model line choices (2a)       job folder
store                                          [GAP] open a file / another file type
  [GAP] folder names, long and reserved        [GAP] make / choose folder
  [GAP] same folder -> month suffix          overview
  [GAP] duplicate matching                     [GAP] no data, one job, many
  [GAP] figures: week, reply time, stages
  [GAP] version 7 database upgrade
  [GAP] import again keeps new fields
```

18 gaps, all expected for unbuilt work. Store and reading gaps get automated tests in the
same pull request. Screen gaps go on the hand-check list. The model gets the 2a report,
which is also the baseline if the model or its instructions change.

### Performance

[CRITICAL] (confidence: 8/10) src-tauri/src/commands.rs holds one lock on the data; a
minute-long model run inside it would freeze the app, against R3. Accepted: reading runs
in the background without the lock (step 2b). Memory use of the model on 16 GB is
measured in 2a; free it after reading if it is large. The overview over about 89 records
needs no caching.

### What already exists

Backups and upgrades (`store`), opening a file (`open_document`), folder choosing
(`pick_folder`), the popup with blurred app, the CSV export and the import. All are
reused.

### NOT in scope

Cloud services, applying from the app, reminders, weekly targets, editing documents,
publishing an installer release: as listed in the plan.

### Failure modes

| Path | What can go wrong | Test | You see |
| --- | --- | --- | --- |
| Download | slow or huge page | yes | message, paste box |
| Hidden window | site never finishes | yes | message, paste box |
| Model | missing, broken download, out of memory | yes for missing and checksum | message; page data only |
| Folder | path too long, name taken, drive missing | yes | message; job still saved |
| One-time connect | map file missing or partly wrong | yes | count of connected jobs |
| Database upgrade | stops halfway | yes, with backup | message; backup kept |

Critical gaps: 0.

### TODOs

None proposed.

### Parallel work

| Step | Modules | Depends on |
| --- | --- | --- |
| 0 design | mockups | none |
| 1 new look | src | 0 |
| 2a measure | outside the app | none |
| 2b fill | reading, src | 1, 2a |
| 2c folders | store, src | 1 |
| 3 overview | store, src | 1 |

2a can run beside 0 and 1. After 1, keep 2b, 2c and 3 in sequence: they share screen
files and the database version.

## Implementation Tasks

- [ ] **T1 (P1, CC: ~10min)** reading: run it in the background without the data lock. From Performance. Verify: the list stays usable during a reading.
- [ ] **T2 (P1, CC: ~20min)** store: upgrade and import-again tests before new fields. From Tests.
- [ ] **T3 (P1, CC: ~15min)** reading: download and hidden-window limits. From Architecture.
- [ ] **T4 (P2, CC: ~10min)** job page: open documents only. From R2.
- [ ] **T5 (P2, CC: ~30min)** screen: hide-while-reading bar. From R3.
- [ ] **T6 (P2, CC: ~15min)** folders: month suffix and connect offer. From R4.
- [ ] **T7 (P2, CC: ~10min)** job page: Make folder. From R5.
- [ ] **T8 (P3, CC: ~10min)** installer: ask about the model on uninstall. From R1.

Times are rough estimates.

### Completion summary

- Scope Challenge: scope accepted as-is
- Reality rows: 7/7, 3 unverified premises
- Architecture: 6 issues; Code quality: 0; Tests: 18 gaps; Performance: 1
- Failure modes: 0 critical gaps
- Unresolved decisions: 0
- Outside voice: unavailable (Codex not installed; no subagent launched without your request)
- Lake Score: N/A

## Second review (2026-12-24): a status bug and a chart

Asked by the owner after the mockups: a rejected job cannot be rejected again once its
rejected date is removed; and the days need a stock-like view of the distribution.

### Decision ledger 2

### R6: the status after a timeline date is removed
Finding: 6, CRITICAL, 9/10, src-tauri/store/src/store.rs:153, review
Plan baseline: not in the plan; Phase 1 keeps the status when an entry is removed
Runtime evidence: `remove_event` deletes the entry and only touches `updated_at`; `status` and `status_date` stay. src/app.js:42 makes a click on the current status do nothing, so the job cannot be rejected again.
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R6 after removing the current status's date | status stays | newest remaining entry, else No answer | status stays |
| R7 click on the current status | pending | pending | pending |
| R8 chart | pending | pending | pending |

Question D8:
D8 — When you remove the "Rejected" date, what should the job's status become? (store.rs:153)
ELI10: The timeline loses the date, but the job still says Rejected. The overview diagram is built from the timeline, so the two would disagree.
Stakes: The job stays marked Rejected with no date.
Recommendation: Follow the timeline, because the list, the job page and the diagram then always agree.
Header: Remove date
Options:
A) Status follows the dates (recommended)
Removing the date of the current status sets the job back to its newest remaining date, or No answer. Removing an older date changes nothing, as now. About 20 minutes with tests.
B) Keep the status
Only the date goes, as now. You change the status yourself.

State: approved
Actual answer: D8, "Follow the dates (Recommended)"
Accepted scope: removing the date of the current status sets the job back to its newest remaining date, or No answer; removing an older date leaves the status as it is.

### R7: a click on the status a job already has
Finding: 7, CRITICAL, 9/10, src/app.js:42, review
Plan baseline: not in the plan
Runtime evidence: the click clears the pending choice. In the edit form a changed status date saves to the job but not to its timeline entry (store.rs:124 adds an entry only when the status changes).
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R7 click on the current status | nothing | date and note box; saving corrects that date | nothing |
| R6 after removal | pending or answered | unchanged | unchanged |
| R8 chart | pending | pending | pending |

Question D9:
D9 — Should you be able to set the date again for the status a job already has? (app.js:42)
ELI10: Today, pressing Rejected on a rejected job does nothing, so a wrong or missing date cannot be fixed there.
Stakes: Jobs already stuck with no date stay stuck.
Recommendation: Yes, because it also repairs the jobs that are stuck today.
Header: Fix date
Options:
A) Yes, fix the date (recommended)
Pressing the current status opens the date and note box. Saving corrects that timeline date, or adds it if it is missing. A date changed in the edit form does the same. About 20 minutes with tests.
B) No
Only a change of status records a date, as now.

State: approved
Actual answer: D9, "Yes, fix the date (Recommended)"
Accepted scope: pressing the status a job already has opens the date and note box; saving corrects that status's newest timeline date, or adds it if missing. A status date changed in the edit form does the same.

### R8: the stock-like view of the days
Finding: 8, INFORMATIONAL, 9/10, docs/phase-2-plan.md "A calendar of days", owner request
Plan baseline: a calendar of days, darker where more were sent (step 3)
Runtime evidence: nothing built
Comparison grid:

| Choice | Current | A | B | C |
| --- | --- | --- | --- | --- |
| R8 form | day calendar | price-style line per week, box on hover | volume-style bars per week, box on hover | calendar plus a box on hover |

Question D10:
D10 — What should the stock-like view of your application days look like?
ELI10: You asked for a box that shows the distribution "like stock". That can mean a line like a share price, bars like trading volume, or a box that pops up over the calendar.
Stakes: Building the wrong one means redrawing the overview.
Recommendation: Weekly bars, because a count per week reads more truly as bars than as a line.
Header: Chart
Options:
A) Price-style line
B) Volume-style bars (recommended)
C) Box over the calendar

State: approved
Actual answer: D10, the owner's own words: "it should be box plot distribution horizontal"
Accepted scope: a horizontal box plot of how applications spread over the days. What each row is stays open (R9). This replaces the bar and line options.

### R9: what each row of the box plot shows
Finding: 9, INFORMATIONAL, 8/10, follows from D10, review
Plan baseline: horizontal box plot (D10)
Runtime evidence: unknown; with a few applications a week, many days have none, so a box over all days would often sit on zero
Comparison grid:

| Choice | Current | A | B | C |
| --- | --- | --- | --- | --- |
| R9 rows | pending | one per weekday | one per month | a single box |

Question D11:
D11 — What should each row of the horizontal box plot be?
ELI10: A box plot shows the usual range: the lowest, the middle half, the typical value and the highest. It needs to know what is being grouped.
Stakes: The wrong grouping draws a chart that does not show your slow days.
Recommendation: One row per weekday, because you asked to know which days you are slow.
Header: Box rows
Options:
A) One per weekday (recommended)
B) One per month
C) One box only

State: approved
Actual answer: D11, the owner's own words: "One box only, but what is count is busines days, not day"
Accepted scope: a single box over business days (Monday to Friday).

Approval readiness: PASS (R6 D8, R7 D9, R8 D10, R9 D11)

### Findings of the second review

- [P1] (confidence: 9/10) store.rs:153, removing a timeline entry leaves the status. Accepted (D8).
- [P1] (confidence: 9/10) app.js:42, the current status cannot be saved again. Accepted (D9).
- [P2] (confidence: 9/10) store.rs:124, a status date changed in the edit form never reaches the timeline. Accepted with D9.
- [P2] (confidence: 8/10) status.rs:57 removes only an entry that is not the current status, so no test covers the bug. Accepted with D8.
- Code quality: the rule "status follows the newest date" belongs in one store function, used by removal and by the edit form.
- Performance: no issues; a few hundred records.
- Tests: 6 cases listed under Testing are not covered today.

```
remove date ──> current status? ──no──> delete only
                     │yes
                     v
          newest entry left? ──yes──> status and date from it
                     │no
                     v
                 No answer, no date

press status ──> same as current? ──no──> new entry (as now)
                     │yes
                     v
          entry for it? ──yes──> correct date and note
                     └──no───> add it
```

What can go wrong: a removal clicked by mistake now also changes the status; it is visible at
once and pressing the status again restores it. No critical gaps.

### Tasks added

- [ ] **T9 (P1, human: ~3h / CC: ~15min)** store: status follows the timeline on removal and on a cleared date
  - Files: src-tauri/store/src/store.rs, src-tauri/store/tests/status.rs
  - Verify: `cargo test`
- [ ] **T10 (P1, human: ~2h / CC: ~15min)** app: save the current status again, box prefilled
  - Files: src/app.js, src-tauri/store/src/store.rs, src-tauri/store/tests/status.rs
  - Verify: `cargo test`, then remove a rejected date and reject again in the app
- [ ] **T11 (P2, human: ~1d / CC: ~30min)** overview: box plot figures in the store, drawn in the app (step 3)
  - Files: the overview figures in the store and the overview screen
  - Verify: `cargo test`, hand check

T9 and T10 share files, so they are built one after the other in one pull request. T11 is
part of step 3.

## GSTACK REVIEW REPORT

| Review | Trigger | Why | Runs | Status | Findings |
|--------|---------|-----|------|--------|----------|
| CEO Review | `/plan-ceo-review` | Scope & strategy | 0 | not run | none |
| Outside Review | codex | Independent 2nd opinion | 0 | unavailable | none |
| Eng Review | `/plan-eng-review` | Architecture & tests (required) | 2 | ISSUES OPEN | second run: status bug fix and box plot, 10 issues, 0 critical gaps; all mapped to the plan and tasks |
| Design Review | `/plan-design-review` | UI/UX gaps | 0 | not run | none |
| DX Review | `/plan-devex-review` | Developer experience gaps | 0 | not run | none |

- **OUTSIDE COVERAGE:** codex, plan review, unavailable (not installed). No second opinion.
- **VERDICT:** every decision is answered. "Issues open" means work is mapped to build tasks, not that a choice is waiting.

NO UNRESOLVED DECISIONS
