# Phase 2 plan

Status: **for review**. Nothing here is built yet.

Phase 2 gives the app a calmer look, fills an application from a posting link, keeps one
folder per job and opens on an overview. It replaces "Phase 2: automation" in
[requirements.md](requirements.md) where the two differ (see "Changes to earlier
decisions").

## Order of work

| Step | What | You can test |
| --- | --- | --- |
| 0 | Design every Phase 2 screen as mockups | Approve the mockups |
| 1 | New look, window, theme, sidebar | The app looks and behaves as designed |
| 2a | Measure the local model on this PC | A report: time and accuracy per posting |
| 2b | Fill from link | Paste a link, check, save |
| 2c | Job folders | Folders are made and listed on the job page |
| 3 | Overview | The home screen with its charts |

Each step is one or more pull requests, built test-first. Step 2b waits for your answer
on the 2a report.

## Step 0: design

Screens: overview (with data, with no data), job page (with a folder, without one, folder
missing), sidebar (normal, narrow, hidden), link box, review before saving (filling,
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

**The model never writes text.** The page is split into numbered lines and the model
answers only with line numbers for company profile, tasks and qualifications. The app
copies those lines. So the wording and language are the posting's own, and a page that
tries to give the model instructions can only cause wrong line choices, which you see
before saving.

**Fields:** job title, link, company, city, salary, posted date, application deadline,
company profile, tasks, qualifications. A short value from the model (title, company,
city, salary) is used only if it appears word for word on the page. Anything not found
stays empty.

**Review:** the normal form, filled. Fields appear as they are found and you can keep
using the app. A field you have typed in is never overwritten. Nothing is saved until
you press Save.

**Already applied:** warn if the link matches an existing one (ignoring tracking
parameters), or if the same company has a very similar title in the same city. Case,
"GmbH"-style endings and "(m/w/d)" are ignored in the comparison. Rejected applications
count. The warning shows the earlier date and result; you can continue.

**Model download:** asked the first time it is needed, with the size shown. The file is
checked against a known checksum, and an interrupted download can resume. Without the
model, only the page's own data is filled.

**Existing applications:** a "Fill from link" button on the job page fills empty fields.
Replacing text that is already there asks first.

## Step 2c: job folders

**Layout:** `<working folder>\Job\<Company>\[City] Job name\`.

- Made when a new application is saved. No city means no brackets.
- Characters Windows forbids become `_`. Long names are cut so that the full path of a
  file inside stays usable in Word.
- An existing company folder is reused, ignoring case. Nothing is renamed or overwritten.
- If the folder already exists, the already-applied warning is shown.
- **The app never writes, moves or deletes files in a job folder.** You work there.
  Deleting an application leaves its folder alone.

**Job page:** lists the folder's files, with "Open folder" and click to open. For a job
with a folder this replaces the resume, cover letter and certificate slots and drag and
drop. Files already attached in the app are kept and stay openable.

**Existing applications:** their folders were made by hand-run copying before Phase 2
(88 of 89). The app reads `Tracker Data\folder-map.json` once to connect them. It does
not guess folder names. "Choose folder" on the job page connects or repairs one.

## Step 3: overview

The home screen. Clicking a job shows that job; "Overview" or Esc returns. From top to
bottom:

1. Applications this week, against last week. Weeks start on Monday, German time.
2. A calendar of days, darker where more were sent.
3. A Sankey diagram.
4. Typical reply time (median), and the longest waits.

The five counters from the old sidebar sit here too, as quiet figures.

**Sankey stages:** Applied → Waiting, No reply, Rejected without interview, Interview 1.
Then Interview 1 → 2 → 3, each ending in Accepted, Rejected or still open. Taken from the
dated timeline, so an interview followed by a rejection is counted as both.

- **No reply:** no answer after 60 days. It changes only the chart, not the status.
- **Reply time:** days from applied date to the first timeline entry. Applications with
  no reply are not in the median.
- **Period:** All time (default), 90 days, 30 days, by applied date.
- Clicking a band or a day lists those applications.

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
