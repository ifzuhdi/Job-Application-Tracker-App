# Phase 3 plan

Status: **agreed** on 2026-12-24 in a question round with the owner. Nothing here is built yet.

Phase 3 finishes the app. Every job lives in its own folder, the app keeps templates you
reuse, dates are picked from a calendar, and a link's posting is saved as a PDF. Nothing
in the app refers to the first app any more. The owner's data is brought over once, on
the owner's PC, outside the app.

## Order of work

| Step | What | You can test |
| --- | --- | --- |
| 0 | Design the changed screens as mockups | Approve the mockups |
| 1 | Job folders only: the document slots and the import go | A job page shows only its folder |
| 2 | PDFs and other files apart, adding files to a folder | Drop a Word file and a PDF on a job |
| 3 | Templates: the folder, Settings and the picker | Add a resume template, tick it on a new job |
| 4 | Calendar for every date | Pick each date with clicks only |
| 5 | The posting saved as a PDF | Fill from a link, save, find the PDF |
| 6 | Bring the owner's data over (on the owner's PC only) | Every job folder holds its files |

Each of steps 1 to 5 is one or more pull requests, built test-first. Step 5 starts with a
check that WebView2 can print a page to PDF with nothing to install; if it cannot, the
step comes back to the owner. Step 6 runs as soon as step 1 is merged (R7), so the order is
0, 1, 6, 2, 3, 4, 5.

## Step 1: job folders only

- Every job has a folder. The four document slots (posting, resume, cover letter,
  certificates) and the "Attached in the app before" list are removed from the job page.
- "Import from the old app" is removed from Settings, with its code and tests. Nothing on
  screen, in the code or in the docs shipped with the app refers to the first app.
- Files already attached stay where they are in `Tracker Data\files`, and their rows stay
  in the database. The app no longer reads or shows them. Nothing is deleted.
- Backups are unchanged. In the CSV export, the Resume, Cover letter and Job offer columns
  are replaced by one Folder column holding the job folder's path (R1).
- "Bring over from the old app" is removed from the first-run setup as well (`src/setup.js`).
- The company is required, like the job title (R2).
- Save makes the job's folder or saves nothing: if Windows refuses, Save stops with the
  reason and the form keeps everything; with no working folder, Save asks to choose one.
  This holds for new jobs and for any saved job that has no folder yet (R3, R8).
- When a folder with the job's name is already there and belongs to no job, Save warns
  that the job may have been applied to before, and offers to use that folder or to make
  `[City] Title (DD-MM-YYYY)` with today's date (R8).
- Save removes soft hyphens from the job title and company (R3).
- Deleting a job still sends its attached files to the Recycle Bin and leaves its job
  folder alone (R6).

## Step 2: PDFs and other files, and adding files

- The job folder list has two groups: **PDFs** and **Other files**. Subfolders are listed
  under Other files. A click opens a file as today.
- "Add files" opens the Windows file picker; files dropped from Explorer on the job
  folder section do the same. Any file type is allowed.
- Files are copied, never moved. A name already in the folder gets a number added, as
  `name (2).pdf`; nothing is overwritten. One copy routine does this for job folders and
  for templates (R5).

## Step 3: templates

- The app makes a `Templates` folder in the working folder, with four category folders:
  **Resume**, **Cover letter**, **Certificates** and **Other**. It starts empty. It moves
  with the working folder like everything else in it.
- Settings gets a Templates section: the files by category, "Add files" per category
  (file picker or drop; the files are copied in, the originals stay), "Remove" per file
  (that copy goes to the Recycle Bin) and "Open folder".
- The template picker lists the files by category with a tick box each. It starts with
  the ticks of the last time it was used.
- The picker appears in the new-application form, for the folder the job gets, and as
  "Add from templates" in a job's folder section. The ticked files are copied into the
  job folder under their own names, by the rule of step 2. Nothing else is recorded: the
  files in the folder are the record, and the owner edits them per job.
- The template rules make no assumption about how anyone keeps files on their PC. A
  category is only a grouping and holds any number of files. A file added with a name
  already in its category is added numbered (R5). `Templates` cannot be chosen as a job's
  folder.

## Step 4: calendar

- Every date field opens a month calendar when clicked: posted date, apply by, status
  date, applied date, offer date, and the dates in the timeline.
- The calendar looks like an ordinary wall calendar: Monday first, today marked, arrows
  for the month before and after, and the month and year at the top to jump to another
  month or year. A click on a day fills the field and closes the calendar. "Clear"
  empties the field.
- The fields cannot be typed in. Dates still show as DD.MM.YYYY.

## Step 5: the posting as a PDF

- "Fill from link" prints the page to a temporary PDF. When the application is saved, it
  is moved into the job folder as `[City] Job title.pdf` (cleaned and shortened like
  folder names). A form that is cancelled leaves nothing behind; leftovers are removed at
  the next start (R4, D6).
- Every link read is also opened in a hidden window and printed right away, because old
  postings get taken down. If the page cannot be printed, the job is still saved and the
  app says the PDF could not be made (R4).
- If that file is already in the folder, for example when a saved job is filled from its
  link again, it is kept and no second copy is written.
- Text read from a link has soft hyphens removed, so titles and folder names come out
  clean.

## Step 6: the owner's data (on the owner's PC only)

This is a one-off for the owner's data, run by Claude from the conversation. It is not
part of the app and nothing about it is committed apart from this description.

1. A test run on a copy of the working folder, reporting counts only:
   - the attached PDFs copied from `Tracker Data\files` into their job folders;
   - files copied into job folders from the owner's backup of the first app's folders,
     where the job folder lacks them;
   - files skipped because they are already there.
2. Folders in the backup that match a job for certain (the same name, the same reference
   number, or the same title once city, spaces and signs are ignored) are used directly.
   The rest are listed in the conversation for the owner to pair, choose or skip.
3. The one job without a folder: the owner opens it in the app and presses Save, which
   removes the soft hyphens from its title and makes its folder (R3). The run then copies
   its attached PDFs in. The run never writes the database.
4. After the owner's yes, the same run on the real folders. It only adds files. A file
   whose contents are already anywhere in the job folder is skipped, whatever its name; a
   name that is taken by other contents is added as `name (2).pdf`. Running it twice adds
   nothing. The backup folder and `Tracker Data\files` are only read, never
   changed, moved or deleted.

## Data changes

- The settings hold the last template ticks.
- No database migration is needed for steps 1 to 5: the attached-file rows stay as they
  are and are no longer read.

## Testing

- Store tests for: adding files to a job folder (copy, numbering, any type), the
  Templates folder and its categories, copying ticked templates, the posting PDF rule
  (written on save, kept if there), and each Save rule in step 1. The full list is in the
  engineering review below.
- Reading tests for soft hyphens.
- The headless harness for the job page groups, the template picker, Settings templates
  and the calendar, light and dark.
- Step 6 is checked on a copy before it touches the real folders.

## Changes to earlier decisions

- Attached documents in the app are replaced by job folders.
- The import from the first app is removed.
- Dates are picked, not typed.
- The company is required, and Save always makes the job's folder.
- The CSV export has a Folder column instead of the three document columns.

## Out of scope

- Folders in the owner's backup that belong to no job in the tracker are left alone.
- Editing files inside the app.

## For you to check

- [ ] A job page shows its folder only, with PDFs and other files apart.
- [ ] Adding and dropping files copies them in and never overwrites.
- [ ] Templates can be added per category in Settings and ticked on a new job.
- [ ] Every date is picked from the calendar.
- [ ] A filled link saves the posting PDF on Save.
- [ ] After step 6, every job folder holds its files.

## Engineering review

Run with /plan-eng-review on 2026-12-24 against main at a1f3785.

### Scope record

Feature answers: none proposed; every feature is the owner's request. Structure: A, the
original arrangement (answer D2). Accepted scope: steps 0 to 6 as written, with three new
files: `templates.rs` in the store, `templates.js` and `calendar.js`. Pending remedies:
R1 to R6.

## Decision ledger

### R1: what the CSV export shows instead of attached documents
Finding: S2, medium, confidence 9/10, `store/src/export.rs:10` and `:39-59`, reviewer Claude.
The export has the columns Resume, Cover letter and Job offer, filled with the names of
attached documents. Step 1 stops reading those, so the columns would be empty.
Plan baseline: "Backups and the CSV export are unchanged apart from leaving the attached
files out of anything they show." (original proposal; the columns are not named)
Runtime evidence: `export.rs:10` lists the three columns; `:57-59` fill them from `app.documents`.
Comparison grid:

| Choice | Current | A | B | C |
| --- | --- | --- | --- | --- |
| R1 export columns | Resume, Cover letter, Job offer from attached files | one Folder column with the job folder's path | the three columns kept, empty | the three columns removed |
| R2 to R6 | pending | pending | pending | pending |

Question D3:
D3: What should the CSV export show where the attached documents were? Today it has the columns Resume, Cover letter and Job offer (export.rs:10), filled with attached file names. Step 1 stops using attached files, so those columns would be empty. ELI10: the spreadsheet you export needs to say where each job's files are now. Stakes: empty columns look like lost data; removing them leaves nothing that leads to the files. Recommendation: A, because the job folder is now where the files are, and one column with its path leads straight to them. Completeness: A 10/10, B 6/10, C 7/10. Pros / cons: A ✅ points at the files ❌ older exports have other columns. B ✅ same columns as before ❌ always empty. C ✅ simplest ❌ nothing leads to the files. Net: A.
Header: CSV export
Options:
A) One Folder column (recommended)
The three columns are replaced by one Folder column holding the job folder's path, empty for a job without a folder. Human ~30min / CC ~5min. Low risk; one column to maintain.
B) Keep three empty columns
Resume, Cover letter and Job offer stay as headers and are always empty. Human ~10min / CC ~2min. Low risk, but the columns mislead.
C) Remove the three columns
The export loses the three columns and gains nothing. Human ~10min / CC ~2min. Low risk; nothing in the export leads to a job's files.

State: approved
Actual answer: A) One Folder column (answer to D3)
Accepted scope: in step 1, the export's Resume, Cover letter and Job offer columns are replaced by one Folder column holding the job folder's path, empty for a job without a folder; the export test is updated to match.
History: none

### R2: a job without a company has no folder
Finding: S3, high, confidence 9/10, `store/src/job_folder.rs:81`, reviewer Claude. The
folder is made only when the company is filled in, and the company is not required
(`store/src/checks.rs` has no such rule). Ticked templates and the posting PDF are copied
into the folder when the job is saved, so for a job without a company they have nowhere
to go and are lost without a word.
Plan baseline: "Every job has a folder." (step 1, original proposal; the owner's round 1
answer: "there must be a folder FOR EACH JOB")
Runtime evidence: `make_folder` returns early when `app.company.is_empty()`; the form
shows "Add the company to make one" (`src/documents.js:145`).
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R1 export columns | approved: one Folder column (D3) | unchanged | unchanged |
| R2 job without a company | saved without a folder | Save asks for the company; every saved job gets its folder | saved without a folder; template picker and posting PDF are off with "Add the company to make the folder" |
| R3 to R6 | pending | pending | pending |

Question D4:
D4: Should the company be required when saving a job? The folder is only made when the company is filled in (job_folder.rs:81), and today the company is optional. Phase 3 copies ticked templates and the posting PDF into the folder on Save, so a job saved without a company loses them without a word. ELI10: no company means no folder, and no folder means the files have nowhere to go. Stakes: silently lost templates or posting PDFs; your rule is a folder for each job. Recommendation: A, because it is the only way every job has its folder, and it stops the silent loss. Completeness: A 10/10, B 8/10. Pros / cons: A ✅ every job has a folder ✅ nothing lost ❌ one more required field. B ✅ company stays optional ❌ some jobs have no folder ❌ the picker and PDF are sometimes missing. Net: A.
Header: Company
Options:
A) Company required (recommended)
Save asks for the company, like the job title. Every saved job gets its folder, so templates and the posting PDF always have a place. Human ~1h / CC ~10min. Low risk. Concrete harm avoided: ticked templates and posting PDFs lost without a word.
B) Company stays optional
A job without a company is saved without a folder. The template picker and the posting PDF are turned off with "Add the company to make the folder". Human ~2h / CC ~15min. Low risk; one more state to keep in the form.

State: approved
Actual answer: A) Company required (answer to D4)
Accepted scope: in step 1, Save refuses a job without a company, as it does for the job title (`store.rs:341`), with a store test; the form marks the company as required; every saved job gets its folder.
History: none

### R3: who fixes the one job without a folder in step 6
Finding: S4, high, confidence 9/10, plan step 6 item 3, reviewer Claude. Step 6 is
described as only adding files, but item 3 changes the database: it gives the job a
folder and changes its title. The owner's rule is to back up `data\` before any change
of that kind.
Plan baseline: step 6 item 3, "The one job without a folder gets one, its attached PDFs
are copied in, and the soft hyphens in its title are removed." (original proposal)
Runtime evidence: the app backs up before every update (`store.rs:45`). Saving an
existing job makes its folder only when the company was just added (`store.rs:154-156`),
so today saving this job (it has a company) makes no folder. The title has soft hyphens
(U+00AD), measured on the owner's data earlier today.
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R1 export columns | approved: one Folder column (D3) | unchanged | unchanged |
| R2 company | approved: required (D4) | unchanged | unchanged |
| R3 the job without a folder | step 6 changes its title and folder | the owner opens the job in the app and saves it; Save removes soft hyphens from the title and company and makes the folder for any job that has none; step 6 then only copies files | step 6 backs up `data\`, then changes the title and makes the folder with the store's own code |
| R4 to R6 | pending | pending | pending |

Question D5:
D5: How should the one job without a folder be fixed? Step 6 is meant to only add files, but item 3 also changes that job in the database: it makes its folder and removes the hidden soft hyphens from its title. ELI10: either you open the job in the app and press Save, which cleans the title and makes the folder, or my one-off run changes the database for you. Stakes: a database change made outside the app skips the app's own backup and checks. Recommendation: A, because the app backs up before every save and you see the change happen; step 6 then stays add-only. Completeness: A 10/10, B 8/10. Pros / cons: A ✅ the app's own backup and checks ✅ step 6 never writes the database ✅ also cleans pasted titles ❌ one manual Save for you. B ✅ nothing for you to do ❌ a one-off script writes your database. Net: A.
Header: Step 6 fix
Options:
A) You save it in the app (recommended)
Save removes soft hyphens from the job title and company, and makes the folder for any job that has none (today only when the company was just added). Opening the job and pressing Save cleans the title and makes the folder. Step 6 then only copies its attached PDFs in. Human ~1h / CC ~10min, with store tests. Low risk; no one-off database writes.
B) Step 6 changes the database
The step 6 run backs up data\ first, then changes the title and makes the folder with the store's code on the real database. Human ~1h / CC ~10min. Medium risk: a one-off run writes the real database.

State: approved
Actual answer: A) You save it in the app (answer to D5)
Accepted scope: in step 1, Save removes soft hyphens (U+00AD) from the job title and company, and makes the folder for any job that has none, not only when the company was just added; store tests for both. Step 6 item 3 becomes: the owner opens the job and presses Save; the run then only copies its attached PDFs in. Step 6 never writes the database.
History: none

### R4: when the posting is printed to PDF
Finding: A1, high, confidence 9/10, `src-tauri/src/hidden.rs:79`, reviewer Claude. The
reader opens a hidden browser window, takes the page's HTML and closes the window at once
(`Closing` guard). The plan prints the page when the application is saved, which can be
minutes later, so by then nothing holds the page.
Plan baseline: step 5, "'Fill from link' keeps the page it read. When the application is
saved, the page is printed ... A form that is cancelled leaves nothing behind." (original
proposal)
Runtime evidence: `hidden.rs:79` wraps the window in `Closing`, dropped at the end of
`render`. WebView2 has `PrintToPdf` (`webview2-com-sys` 0.39.1 bindings, in Cargo.lock).
Comparison grid:

| Choice | Current | A | B | C |
| --- | --- | --- | --- | --- |
| R1 export columns | approved (D3) | unchanged | unchanged | unchanged |
| R2 company | approved (D4) | unchanged | unchanged | unchanged |
| R3 step 6 fix | approved (D5) | unchanged | unchanged | unchanged |
| R4 when printed | not specified | at reading, into a temporary file; Save moves it into the folder; Cancel deletes it; leftovers removed at start | the hidden window stays open until Save or Cancel; printed on Save | the link is loaded again on Save and printed |
| Kept-if-there rule | approved in the plan | unchanged | unchanged | unchanged |
| R5, R6 | pending | pending | pending | pending |

Question D6:
D6: When should the posting page be printed to PDF? The reader closes its hidden browser window as soon as it has read the page (hidden.rs:79), but the plan prints on Save, which can be minutes later. ELI10: the page has to be kept somewhere between reading and saving. Stakes: a posting taken down in the meantime gives an empty or error PDF; a window kept open uses memory the whole time. Recommendation: A, because the PDF shows exactly the page that was read, and nothing stays open. Completeness: A 10/10, B 8/10, C 6/10. Pros / cons: A ✅ the same page that filled the form ✅ nothing held open ❌ Fill from link takes a second or two longer. B ✅ no temporary file ❌ a hidden browser stays open while you edit. C ✅ simplest ❌ the page may have changed or be gone. Net: A.
Header: Posting PDF
Options:
A) Print when read (recommended)
The page is printed to a temporary file right after it is read. Save moves it into the job folder (kept if the name is there); Cancel deletes it; leftovers from a crash are removed at the next start. Human ~1 day / CC ~45min. Low risk.
B) Keep the page open
The hidden window stays open until Save or Cancel and is printed on Save. Human ~1 day / CC ~45min. Medium risk: a hidden browser runs as long as the form is open, and closing the app mid-form loses it.
C) Load it again on Save
On Save the link is loaded once more and printed. Human ~6h / CC ~30min. Medium risk: a posting changed or taken down gives a wrong or empty PDF.

State: approved
Actual answer: A) Print when read (answer to D6)
Accepted scope: in step 5, the reader prints the page to a temporary PDF in its hidden window before closing it (WebView2 `PrintToPdf`). Save moves it into the job folder as `[City] Job title.pdf`, unless that name is already there; Cancel deletes it; leftover temporary PDFs are removed when the app starts. Tests for Save, Cancel, kept-if-there and the start cleanup.
History: none

### R5: a template with a name already in its category
Finding: Q1, medium, confidence 8/10, plan step 3, reviewer Claude. Step 2 says a name
already in a job folder gets a number. Step 3 says what happens when templates are copied
into a job, but not when a file added in Settings has the name of a template already in
that category, for example a new version of the resume.
Plan baseline: step 3, "'Add files' per category (file picker or drop; the files are copied
in, the originals stay)" (original proposal; clashes not covered)
Runtime evidence: none; the Templates folder does not exist yet.
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R1 to R4 | approved (D3 to D6) | unchanged | unchanged |
| Step 2 copy rule into a job folder | approved in the plan: `name (2).pdf` | unchanged | unchanged |
| R5 clash in a template category | not specified | the step 2 rule: `name (2).pdf`, nothing replaced; one copy routine for both | the app asks "Replace?"; yes sends the old template to the Recycle Bin |
| R6 | pending | pending | pending |

Question D8:
D8: A category holds as many files as you like; it is only a grouping to make them easy to find. This question is only about two files with exactly the same file name in the same category, for example adding a second file called "Resume.pdf" to Resume when one is already there. Windows cannot keep two files with the same name in one folder. ELI10: the second one needs a new name, or it has to take the old one's place. Stakes: a silent overwrite would lose the old file. Recommendation: A, because it is the same rule as job folders, run by one piece of code, and never replaces anything. Completeness: A 10/10, B 9/10. Pros / cons: A ✅ one rule everywhere ✅ nothing replaced ❌ you remove an old version by hand. B ✅ one step to swap in a newer version ❌ a second rule to build and test. Net: A.
Header: Same name
Options:
A) Add it numbered (recommended)
The second file is added as Resume (2).pdf next to Resume.pdf; both stay until you click Remove. The same copy code serves job folders and templates. Human ~30min / CC ~5min. Low risk; one rule to maintain.
B) Ask to replace
The app asks "Replace Resume.pdf?"; yes sends the old one to the Recycle Bin and copies the new one in, no adds it numbered. Human ~2h / CC ~15min. Low risk; one more dialog and rule to maintain.

State: approved
Actual answer: A) Add it numbered (answer to D8)
Accepted scope: in steps 2 and 3, one copy routine copies files into a folder, adds ` (2)`, ` (3)` and so on before the extension when a name is taken, and never replaces a file. It serves Add files, drops, ticked templates and adding templates in Settings. One store test table covers it for both. Template categories are groupings only, with any number of files.
History: D7 asked the same choice in other words. Answer to D7: "one category can have more than 1 files, IT WILL SERVE ONLY LIKE TAGGING OR SOMETHING TO MAKE SERACHING EASIER". It confirms that categories are only groupings with any number of files (already so in both options) and picks neither option, so the question is asked again as D8, limited to identical file names. Recorded fact: a template category is a grouping only, with any number of files.

### R6: what deleting a job does once attached files are no longer used
Finding: T1, high, confidence 9/10, `store/src/store.rs:217-230`, reviewer Claude. Today,
deleting a job sends its attached files in `Tracker Data\files` to the Recycle Bin and
leaves its job folder alone. Step 1 removes the attached-file code, which this path uses,
and no test fixes what deleting a job must do afterwards. Deleting a job also records
imported jobs so a new import does not bring them back (`store.rs:221-225`); with the
import gone, that has no use.
Plan baseline: step 1, "The app no longer reads or shows them. Nothing is deleted."
(original proposal; deleting a job not covered)
Runtime evidence: `store.rs:219` reads the attached files of the job; `:230` recycles them.
`tests/documents.rs` covers it today and goes with the attached-file code.
Comparison grid:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R1 to R5 | approved (D3 to D6, D8) | unchanged | unchanged |
| R6 attached files of a deleted job | sent to the Recycle Bin | still sent to the Recycle Bin; the only place the app still reads them | left in `Tracker Data\files`; the app never reads them again |
| Job folder of a deleted job | left alone | left alone | left alone |
| Record of deleted imported jobs | kept | removed with the import | removed with the import |

Question D9:
D9: When you delete a job, what should happen to the files that were attached to it in the app before phase 3? Today they go to the Recycle Bin and the job folder is left alone (store.rs:217-230). Step 1 removes the attached-file code, so this has to be fixed by a test. ELI10: an old job's attached files either follow it to the Recycle Bin, as now, or stay put in Tracker Data\files. Stakes: in A nothing changes from today; in B deleted jobs leave files behind that nothing shows and nothing cleans up. Recommendation: A, because it keeps today's behavior and leaves no files nobody can see. Completeness: A 10/10, B 8/10. Pros / cons: A ✅ same as today ✅ nothing left behind ❌ a small piece of attached-file code stays. B ✅ all attached-file code goes ❌ files left that nothing shows or cleans. Net: A. In both, the job folder stays untouched, and these tests are added: deleting a job leaves its job folder as it was; opening the app never changes Tracker Data\files.
Header: Deleting jobs
Options:
A) Recycle them, as today (recommended)
Deleting a job sends its attached files to the Recycle Bin, as now. A store test keeps this, plus tests that the job folder stays untouched and that opening the app changes nothing in Tracker Data\files. Human ~1h / CC ~10min. Low risk.
B) Leave them where they are
Deleting a job leaves its attached files in Tracker Data\files; all attached-file code goes. The same two tests for the job folder and Tracker Data\files. Human ~1h / CC ~10min. Low risk; files are left that nothing shows or cleans up.

State: approved
Actual answer: A) Recycle them, as today (answer to D9)
Accepted scope: in step 1, deleting a job still sends its attached files to the Recycle Bin, the only place the app still reads attached-file rows; the record of deleted imported jobs goes with the import. Regression tests: deleting a job recycles its attached files; deleting a job leaves its job folder as it was; opening the app changes nothing in `Tracker Data\files`.
History: none

### R4 reopened: the posting has no hidden window to print from
Finding: O1 (outside voice F1), critical, confidence 10/10, `reading/src/lib.rs:118-121`,
reviewer Claude subagent, checked by Claude. The reader opens the hidden window only when
the downloaded page has no job title and few words. Most links are read with a plain
download, so the approved R4 ("printed in its hidden window before closing it") prints
nothing for them. Opening a window takes up to 20 s plus 2.5 s (`hidden.rs:16-18`).
Plan baseline: R4 approved, answer D6, A) Print when read.
Runtime evidence: `lib.rs:118` renders only under that condition; the rest is `outside.fetch`.
Comparison grid:

| Choice | Current | A | B | C | D |
| --- | --- | --- | --- | --- | --- |
| R4 how the page is printed | approved D6: in the reader's hidden window | after reading, the link is opened in a hidden window in the background and printed to the temporary PDF; the form can be used meanwhile; Save waits for it; a failed print saves the job and says the PDF could not be made | unchanged: only pages read in the hidden window get a PDF | unchanged for now; the step 5 WebView2 check also times a background print on made-up pages, then back to you | this change is deferred; R4 stays as approved and step 5 is not built until it is settled |
| Temporary PDF, Save moves, Cancel deletes, start cleanup | approved D6 | unchanged | unchanged | unchanged | unchanged |

Question D10:
D10: The posting PDF plan has a gap. The reader only opens a hidden browser window when a page is nearly empty without it (reading/src/lib.rs:118); most links are read with a plain download, so there is no window to print from. ELI10: to make a PDF, a browser has to show the page, and for most links none does today. Stakes: without a change, most jobs filled from a link get no posting PDF. Recommendation: A, because every link then gets its PDF, and running it in the background means you do not wait while you check the form. Pros / cons: A ✅ every link gets a PDF ✅ no waiting while you edit ❌ the site is loaded a second time ❌ Save may wait a few seconds if you are very quick. B ✅ nothing new ❌ most jobs get no PDF. C ✅ real timings first ❌ step 5 waits on another answer. D ✅ nothing decided now ❌ step 5 cannot be built. Net: A. (Options differ in kind, so no completeness scores.)
Header: Posting PDF
Options:
A) Print in the background (recommended)
After the form is filled, the link opens in a hidden window in the background and is printed to the temporary PDF while you check the form. Save waits for it if needed (at most the 20 s load limit); if it fails, the job is saved and the app says the PDF could not be made. Human ~1 day / CC ~1h. Low risk.
B) Keep it as approved
Only pages the reader had to open in the hidden window get a PDF; for most links none is made. Human ~1 day / CC ~45min. Low risk, but the feature mostly does nothing.
C) Measure first
The step 5 WebView2 check also times a background print on made-up pages; the result comes back to you before step 5 is built. Human ~2h / CC ~15min for the check. Nothing else changes.
D) Defer this change
R4 stays as approved and step 5 is not built until this is settled. No work now.

State: approved
Actual answer: C) Measure first (answer to D10)
Accepted scope: in step 5, every link read through Fill from link is also opened in a hidden window and printed to the temporary PDF right away; the form can be used meanwhile, and Save waits for it if needed. If the page cannot be printed, the job is saved and the app says the PDF could not be made. The rest of D6 stands (Save moves, Cancel deletes, start cleanup). No timing check holds step 5 back.
Later answer: "yes because some links are old and already taken down. Like I said, it supposed to be simple app. Dont over complicate" (after the review). Taken as option A of D10, the simple way: print every link when it is read. Supersedes D10's measure first.
History: R4 approved by D6 as A) Print when read, printed "in its hidden window before closing it". Reopened because that window is opened only for nearly empty pages (outside voice F1, checked in `lib.rs:118-121`).

### R7: when step 6 runs
Finding: O2 (outside voice F2), high, confidence 9/10, plan order of work, reviewer Claude
subagent. Step 1 stops showing attached files in the app; step 6 copies them into job
folders but waits for steps 1 to 5, and step 5 can come back to the owner. Step 6 needs
only R3 (Save makes the folder), which is in step 1.
Plan baseline: "Step 6 runs after steps 1 to 5 are merged." (original proposal)
Runtime evidence: none needed; it is the order of work.
Comparison grid:

| Choice | Current | A | B | C | D |
| --- | --- | --- | --- | --- | --- |
| R7 when step 6 runs | after steps 1 to 5 | right after step 1 is merged | unchanged | unchanged until checked whether step 6 needs anything from steps 2 to 5 | deferred |
| Step 6 rules (copy only, test on a copy, your yes) | approved | unchanged | unchanged | unchanged | unchanged |

Question D11:
D11: Should your data be copied into the job folders (step 6) right after step 1, instead of after step 5? From step 1 the app no longer shows the files attached before, and step 6 is what puts them into the job folders. ELI10: otherwise your attached files are out of sight in the app for as long as steps 2 to 5 take. Stakes: weeks without your attached files in the app if step 5 is held up. Recommendation: A, because step 6 only needs Save to make folders, which comes in step 1. Pros / cons: A ✅ files never out of sight for long ❌ step 6 runs before the PDFs/other files split, which only changes how they are listed. B ✅ one run at the end ❌ files out of sight meanwhile. C ✅ a check first ❌ a delay for no expected change. D ❌ nothing decided. Net: A. (Options differ in kind.)
Header: Step 6 order
Options:
A) Right after step 1 (recommended)
Step 6 (test on a copy, then your yes, then the real run) runs as soon as step 1 is merged. Same rules. No extra work.
B) Keep it after step 5
Step 6 runs after steps 1 to 5 are merged. Your attached files are not shown in the app in between.
C) Check first
I check whether step 6 needs anything from steps 2 to 5 and come back to you. ~10 min.
D) Defer this change
The order stays as written for now and is raised again later.

State: approved
Actual answer: A) Right after step 1 (answer to D11)
Accepted scope: step 6 (test on a copy, the owner's yes, then the real run, same rules) runs as soon as step 1 is merged, before steps 2 to 5.
History: none

### R8: a job saved without a folder must say so
Finding: O3 (outside voice F3), high, confidence 9/10, `store/src/job_folder.rs:80-91`,
reviewer Claude subagent, checked by Claude. With the company required (R2), the folder
can still fail to be made without a word: no working folder, a failed create, all names
taken, or a folder of the same name that belongs to no job. Ticked templates and the
posting PDF would then be lost silently.
Plan baseline: R2 approved (D4): "every saved job gets its folder".
Runtime evidence: `make_folder` returns on every failure without telling anyone (`:84-86`).
Comparison grid:

| Choice | Current | A | B | C | D |
| --- | --- | --- | --- | --- | --- |
| R8 folder not made on Save | nothing is said | the job is saved; the app says why the folder could not be made and that the templates and posting PDF were not copied; the temporary PDF and the ticks are kept so a later Save can copy them | unchanged, silent | unchanged until each failure case is listed with its message, then back to you | deferred |
| R2 company required | approved D4 | unchanged | unchanged | unchanged | unchanged |

Superseded question D12 (kept for the record; see History):
D12: What should happen when a job is saved but its folder cannot be made? It is rare (no working folder, Windows refuses, or a folder with that name already belongs to nothing), but today it happens without a word (job_folder.rs:84-86), and then the ticked templates and the posting PDF go nowhere. ELI10: if the folder fails, you should be told, and nothing should be thrown away. Stakes: silent loss of the files you ticked. Recommendation: A. Pros / cons: A ✅ you always know ✅ nothing lost ❌ a message and a retry path to build. B ✅ no work ❌ silent loss. C ✅ messages reviewed first ❌ a delay. D ❌ nothing decided. Net: A. (Options differ in kind.)
Header: No folder
Options:
A) Say so, keep the files (recommended)
The job is saved; the app shows why the folder could not be made and that the templates and posting PDF were not copied. The temporary PDF and ticks are kept, so the next Save copies them once the folder is made. Human ~3h / CC ~20min, with tests. Low risk.
B) Keep it silent
Nothing changes; in those rare cases the ticked templates and the posting PDF are lost without a word.
C) List the cases first
I list each failure case with its message and come back to you. ~15 min.
D) Defer this change
Nothing is decided now; raised again before step 3 is built.

Comparison grid for D13:

| Choice | Current | A | B |
| --- | --- | --- | --- |
| R8 core (owner's answer to D12) | folder skipped without a word | Save makes the folder or saves nothing: if Windows refuses, Save stops with the reason and the form stays open with everything in it; with no working folder, Save asks to choose one first | same as A |
| R8a a folder with the job's name already there and belonging to no job | skipped (`IfThere::Offer`, `job_folder.rs:311-335`) | a new folder is made with a number, `[City] Title (2)` | that folder is connected to the job and used |
| R2 company required | approved D4 | unchanged | unchanged |

Question D13:
D13: You said the folder must be made, so Save will make the folder or not save at all (if Windows refuses, Save stops with the reason and the form keeps everything; with no working folder, Save asks you to choose one). One case is left: a folder with exactly the job's name is already in the company folder but belongs to no job, for example one you made by hand. Today the app skips making a folder then. ELI10: either the app makes a second folder next to it with a number, or it takes that folder for this job. Stakes: taking a folder you made for something else would mix its files into this job; a numbered folder never touches it. Recommendation: A, because it never touches a folder the app did not make for this job, and you can still choose that folder on the job page. Completeness: A 10/10, B 9/10. Pros / cons: A ✅ never touches your own folders ❌ two similar folder names possible. B ✅ reuses a folder you may have meant for this job ❌ can mix in files from something else. Net: A.
Header: Same name
Options:
A) Make a numbered folder (recommended)
A new folder "[City] Title (2)" is made next to it; the existing folder is left alone and can still be chosen on the job page with "Choose folder". Human ~2h / CC ~15min, with tests. Low risk.
B) Use the existing folder
The folder with the same name is connected to the job and used. Human ~2h / CC ~15min, with tests. Medium risk: its files may belong to something else.

State: approved
Actual answer: D12: "The folder must be made". D13, the owner's own option: "If it the same, warn the user to check whether to use that since maybe the user has applied it. Or option to the same name with (date-month-year)".
Accepted scope: in step 1, Save makes the job's folder or saves nothing. If Windows refuses, Save stops with the reason and the form stays open with everything in it. With no working folder, Save asks to choose one first. When a folder with the job's name is already there and belongs to no job, Save warns that the job may have been applied to before and offers two choices: use that folder, or make a new one named `[City] Title (DD-MM-YYYY)` with today's date (a number is added if that name is taken too). Store tests for each case; harness screens for the warning, light and dark.
History: D12 offered A) say so and keep the files, B) silent, C) list the cases, D) defer. The owner answered "The folder must be made", which picks none of them and asks that a folder always exists. Recorded as the R8 core above; the one case where making a folder needs a rule is asked as D13. R9's question is renumbered D14.

### R9: the posting PDF after the title or city is changed
Finding: O7 (outside voice F7), medium, confidence 8/10, plan step 5, reviewer Claude
subagent. "Kept if there" checks the name `[City] Job title.pdf`. If the title or city is
edited and the job is filled from its link again, the name differs and a second posting
PDF is written next to the first. Nothing is overwritten.
Plan baseline: step 5, "If that file is already in the folder ... it is kept and no second
copy is written." (original proposal) and "Nothing else is recorded" (step 3).
Runtime evidence: none; not built.
Comparison grid:

| Choice | Current | A | B | C | D |
| --- | --- | --- | --- | --- | --- |
| R9 second posting PDF after an edit | by name: a second PDF after an edit | the database records the posting PDF's name per job; a refill never writes a second one while it is there | unchanged: by name; a second PDF only after the title or city changed | unchanged until checked how often a filled job is filled again | deferred |
| "Nothing else is recorded" | approved | changed: one name per job recorded | unchanged | unchanged | unchanged |

Question D14:
D14: If you change a job's title or city and fill it from its link again, should a second posting PDF be written under the new name? The plan recognises the posting PDF by its name, [City] Job title.pdf. ELI10: after a rename, the app no longer recognises the old PDF as the posting. Stakes: at worst two posting PDFs in one folder; nothing is ever overwritten or lost. Recommendation: B, because it is rare, loses nothing, and keeps your rule that the folder is the record with nothing else stored. Pros / cons: A ✅ never two posting PDFs ❌ a stored file name that goes stale if you rename the file. B ✅ nothing stored ✅ nothing lost ❌ two PDFs after a rename and refill. C ❌ a delay. D ❌ nothing decided. Net: B. (Options differ in kind.)
Header: Second PDF
Options:
A) Record its name
The database records which file is the job's posting PDF; filling again never writes a second one while that file is there. Human ~3h / CC ~20min. Low risk; one more stored field.
B) Keep it by name (recommended)
As planned: a second PDF only when the title or city changed before filling again. Nothing stored. No extra work.
C) Check first
I check how often a saved job is filled from its link again and come back to you. ~10 min.
D) Defer this change
Kept as planned for now, raised again before step 5.

State: approved
Actual answer: answer to D14: "THERE ARE THINGS YOU MUST USE LOGIC. EVERY THING HERE IS FOR SIMPLE PURPOSE. DONT OVER COMPLICATE. USE HUMAN LOGIC". Taken as the simplest option, B) Keep it by name, which changes nothing in the plan.
Accepted scope: none beyond the plan: the posting PDF is recognised by its name; nothing else is stored.
History: none

### Settled without a question (outside voice F4, F5, F6, F8, F9, F10)

The owner asked for small points to be settled by plain logic (answer to D14). These only
make the approved rules hold, so they are required work, not new choices:

- F4: drops are taken while the Settings window or the new-application form is open, on
  their own drop places (today every drop is ignored while any window is open,
  `src/documents.js:202`). Harness check for both.
- F5: `Templates` cannot be chosen as a job's folder, like `Tracker Data` today
  (`job_folder.rs:121-154`). Store test.
- F6: step 6 skips a file when a file with the same contents is anywhere in the job
  folder, whatever its name, so running it twice adds nothing.
- F8: one temporary posting PDF per open form, replaced by a new read, kept in the app's
  own temporary folder outside the working folder; the start cleanup only touches that
  folder.
- F9: the comment at the top of `job_folder.rs` ("never writes inside a job folder") is
  updated. A file is copied by creating it only if the name is free (`create_new`),
  trying the next number otherwise, so nothing is ever replaced, even with Explorer or
  Word writing at the same time.
- F10: the "Add the company" texts and checks that can no longer happen go. An old job
  without a company asks for one on its next Save, which also makes its folder. A ticked
  template that was removed simply drops out of the ticks.
- The posting PDF name goes through the same cleaner and length cap as folder names
  (`job_folder.rs:340`, `LONGEST_PATH` 160).
- Drops from Explorer reach the window with their paths and position; the app finds the
  drop place under that position, as the job page does today.
- `src/setup.js` loses "Bring over from the old app" (S1).

Approval readiness: PASS. Checked R1 (D3), R2 (D4), R3 (D5), R4 (D6; reopened, settled by the
owner's later answer), R5 (D8), R6 (D9), R7 (D11), R8 (D12 and D13), R9
(D14), and the settled points (D14's instruction to use plain logic).

## Review findings

### Scope Challenge

Result: scope accepted as-is. The layout is the original arrangement (D2).

- S1 (low, 10/10, `src/setup.js:175`): the first-run setup also imports from the old app.
  Covered by the owner's rule that nothing in the app refers to the old app.
- S2 (medium, 9/10, `store/src/export.rs:10`): export columns from attached files. R1.
- S3 (high, 9/10, `store/src/job_folder.rs:81`): no company, no folder. R2.
- S4 (high, 9/10, plan step 6 item 3): step 6 wrote the database. R3.

Reality rows:

| Premise | Claim | Receipt | Verdict |
| --- | --- | --- | --- |
| Import is used by Settings | `import_old` call | `src/settings.js:159` | true |
| Import is used by setup too | `import_old` call | `src/setup.js:175` | true; not in the plan before |
| Company is optional | no check | `store/src/checks.rs` (no rule), `store.rs:341` checks only the title | true |
| Save of an existing job makes its folder | only when the company was just added | `store.rs:154-156` | false as the plan read |
| The reader keeps its window | closed at once | `src-tauri/src/hidden.rs:79` | false |
| The reader always uses a window | only for nearly empty pages | `reading/src/lib.rs:118` | false |
| WebView2 can print to PDF | `PrintToPdf` in the bindings | `webview2-com-sys` 0.39.1 in `Cargo.lock:4404` | true, not yet tried |
| Recycle Bin is available | `trash` crate | `src-tauri/Cargo.toml:24` | true |
| File picker is available | dialog plugin | `src-tauri/Cargo.toml:22`, `commands.rs:125` | true |
| 296 attached files | file count | `Tracker Data\files` on the owner's PC [measured today] | true |

REALITY: premise-table finding 10 premises, 3 false, unverified=0 `src-tauri/src/hidden.rs:79`
REALITY: already-done pass no phase 3 work on origin/main since 2026-12-24, newest is a1f3785
REALITY: surface-check pass Tauri dialog, trash and WebView2 PrintToPdf found `src-tauri/Cargo.toml:22`
REALITY: binding-decisions pass no logged decisions; owner rules from CLAUDE.md kept `CLAUDE.md:5`
REALITY: numbers pass 296 files [measured: owner's Tracker Data\files], effort figures [estimated] `docs/phase-3-plan.md:12`
REALITY: deferred-asks pass every owner ask from the question rounds is in a step `docs/phase-3-plan.md:12`
REALITY: pr-count pass one or more PRs per step, as in phases 1 and 2 `docs/phase-3-plan.md:22`

### 1. Architecture

- A1 (critical, 10/10, `src-tauri/src/hidden.rs:79`, `reading/src/lib.rs:118`): no page to
  print from at Save. R4, D6, reopened by D10, pending a measurement.
- A2 (medium, 9/10, `src/documents.js:195-206`): Explorer drops go to the window, not to
  page parts, and are ignored while a window is open. Settled (F4).
- A3 (medium, 8/10, `store/src/job_folder.rs:21,340`): the posting PDF name needs the
  folder-name cleaner and the 160-character path cap. Settled.

Two shapes for the new templates part (design-twice):
1. Chosen: `templates.rs` owns the Templates folder and its four categories, and lists,
   adds and removes templates; copying uses the one copy routine in `job_folder.rs`; the
   last ticks are a field of the existing settings in `folder.rs`.
2. Alternative: templates as a kind of job folder inside `job_folder.rs`, with a fake
   "job" per category.

The first hides the category rules behind three calls (list, add, remove) and does not
mix templates into job-folder code; the second saves a file but leaks job rules into
templates. Red flags checked: two ways to copy (fixed by R5, one routine); split
ownership of settings (fixed: the ticks live in the existing settings, written only by
`folder.rs`); hand-synced lists (the four category names live only in `templates.rs`;
the picker gets them from the store). No other flags.

Step 1 flow after the review:

```
Save (new or existing job)
  ├─ company missing ─────────────► refuse, "Company is needed"
  ├─ title/company: soft hyphens removed
  ├─ job has a folder ─────────────► save
  └─ no folder yet
       ├─ no working folder ───────► refuse, "Choose the working folder first"
       ├─ name free ───────────────► make folder, save
       ├─ name taken, no job's ────► warn: use it, or make "[City] Title (DD-MM-YYYY)"
       └─ Windows refuses ─────────► refuse with the reason; form keeps everything
```

### 2. Code quality

- Q1 (medium, 8/10, plan step 3): name clashes in Templates. R5, one copy routine.
- Q2 (low, 9/10, `store/src/store.rs:221-225`, `src/documents.js:140-150`): code for the
  import and for jobs without a company becomes dead and goes in step 1.

### 3. Tests

Framework: Rust `cargo test` (store, reading), plus the headless Edge harness for screens.

```
CODE PATHS                                         USER FLOWS
[+] store: Save (step 1)                           [+] New job
  ├── [GAP] company required                         ├── [GAP] fill, tick templates, Save → files in folder
  ├── [GAP] soft hyphens removed                     ├── [GAP] [→E2E] (browser) same-name warning, both choices
  ├── [GAP] folder made for any job without one      └── [GAP] Save refused, form keeps everything
  ├── [GAP] same-name folder: use / dated name     [+] Job page
  ├── [GAP] Windows refuses → nothing saved          ├── [GAP] [→E2E] (browser) PDFs and Other files groups
  └── [★★★ TESTED] title required — store tests      ├── [GAP] [→E2E] (browser) drop a file, Add files
[+] store: delete job                                └── [GAP] Add from templates
  ├── [★★ TESTED] attached files recycled          [+] Settings
  │     — tests/documents.rs (moves to new test)     ├── [GAP] [→E2E] (browser) add, drop, remove templates
  ├── [GAP] job folder left alone                    └── [GAP] setup without the old-app step
  └── [GAP] opening the app leaves files\ alone    [+] Dates
[+] store: copy routine (steps 2, 3)                 └── [GAP] [→E2E] (browser) calendar: pick, jump, Clear
  ├── [GAP] numbering, create_new, any type        [+] Posting PDF (step 5)
  └── [GAP] Templates refused as a job folder        └── [GAP] Save moves, Cancel deletes, start cleanup
[+] store: export
  └── [★★ TESTED] columns — tests/export.rs (to update for Folder)
[+] reading: soft hyphens
  └── [GAP] stripped from read text

COVERAGE: 4/24 paths tested (17%) | Code paths: 4/14 | User flows: 0/10
QUALITY: ★★★:1 ★★:3 | GAPS: 20 (5 browser)
```

Regression contract (D9): deleting a job recycles its attached files; it leaves the job
folder as it was; opening the app changes nothing in `Tracker Data\files`. CRITICAL.

Tests made obsolete: `store/tests/import.rs` (29 tests);
`connect.rs::importing_again_keeps_a_connected_folder`; the re-import test in
`posting_dates.rs`; the slot tests in `store/tests/documents.rs`, except deleting a job,
which moves to a new test.

### 4. Performance

No issues found. The template list is a few files read on opening the picker; folder
listings read one folder; copying is one file at a time on a user action. Printing the
posting is timed by the step 5 check (R4).

### Outside voice

Claude subagent (Plan), native fallback; Codex is not installed. 10 findings: F1 → R4
reopened (D10, pending measurement); F2 → R7 (D11); F3 → R8 (D12, D13); F7 → R9 (D14);
F4, F5, F6, F8, F9 and F10 settled as listed above.

## NOT in scope

- Folders in the owner's backup that belong to no job: left alone (owner's decision).
- Editing files inside the app: Windows opens them in their own programs.
- The one-off `folder-map.json` connect code from phase 2: it already ran and is not about
  the old app; it stays until a later clean-up.
- How the posting is printed for links read without a window: waits for the step 5
  measurement (R4).

## What already exists

- Folder names: `safe()` and `LONGEST_PATH` in `job_folder.rs`, reused for the PDF name.
- Making folders: `make_folder` in `job_folder.rs`, extended (R3, R8) instead of rebuilt.
- File picker: `tauri-plugin-dialog` (`commands.rs:125`), reused for Add files.
- Recycle Bin: the `trash` crate, reused for Remove in Templates.
- Drops: `onDragDropEvent` with a position check (`src/documents.js:195`), reused.
- Settings: `settings.json` through `folder.rs`, gains the last ticks.
- Hidden window: `hidden.rs`, gains printing for every link read (R4).

## Failure modes

| New path | Realistic failure | Handling | User sees |
| --- | --- | --- | --- |
| Save makes the folder | Windows refuses (rights, disk full) | Save stops with the reason (R8) | clear error, nothing lost |
| Same-name folder | a folder made by hand | warning with two choices (R8) | clear choice |
| Copy files in | name taken, or Word writes at the same time | `create_new`, next number (F9) | numbered file |
| Template copy on Save | template removed meanwhile | that file is skipped and named in a message | clear message |
| Posting PDF | page taken down or print fails | job saved, PDF skipped (R4) | clear message |
| Step 6 run | run twice | contents check (F6) | nothing added twice |

Critical gaps: none.

## Worktree parallelization

| Step | Modules touched | Depends on |
| --- | --- | --- |
| 1 Job folders only | store, src-tauri/src, src | — |
| 6 Owner's data | none in the repo (scratchpad only) | 1 |
| 2 PDFs and Other files, adding | store, src | 1 |
| 3 Templates | store, src | 2 (copy routine) |
| 4 Calendar | src | — |
| 5 Posting PDF | src-tauri/src, reading, store | 1 |

Lane A: 1 → 2 → 3 (shared store and src). Lane B: 4 (calendar, src only; touches the form
fields, so merge it after 1). Step 6 runs after 1 on the owner's PC. Step 5 after 1.
Conflict flag: steps 1 and 4 both edit `src/form.js`; build 4 after 1 is merged.

## Implementation Tasks

Synthesized from this review's findings. Each task derives from a specific finding
above. Run with Claude Code or Codex; checkbox as you ship.

- [ ] **T1 (P1, human: ~1 day / CC: ~1h)** — store — Save makes the folder or saves nothing
  - Surfaced by: R2, R3, R8 (D4, D5, D12, D13)
  - Files: `store/src/store.rs`, `store/src/job_folder.rs`, `store/src/checks.rs`, `src/form.js`
  - Verify: `cargo test -p tracker-store`; harness for the same-name warning
- [ ] **T2 (P1, human: ~2h / CC: ~15min)** — store — Keep deleting a job as today
  - Surfaced by: R6 (D9), regression contract
  - Files: `store/src/store.rs`, `store/tests/`
  - Verify: `cargo test -p tracker-store`
- [ ] **T3 (P1, human: ~3h / CC: ~20min)** — app — Remove the import and the slots everywhere
  - Surfaced by: S1, Q2
  - Files: `store/src/import.rs`, `store/src/documents.rs`, `src-tauri/src/commands.rs`, `src/settings.js`, `src/setup.js`, `src/documents.js`
  - Verify: `cargo test`; search finds no reference to the first app
- [ ] **T4 (P2, human: ~30min / CC: ~5min)** — store — Folder column in the export
  - Surfaced by: R1 (D3)
  - Files: `store/src/export.rs`, `store/tests/export.rs`
  - Verify: `cargo test -p tracker-store export`
- [ ] **T5 (P1, human: ~3h / CC: ~20min)** — store — One copy routine with create_new
  - Surfaced by: R5 (D8), F9
  - Files: `store/src/job_folder.rs`
  - Verify: store test table for numbering and any type
- [ ] **T6 (P2, human: ~2h / CC: ~15min)** — app — Drops in Settings and the form; Templates refused as a job folder
  - Surfaced by: F4, F5
  - Files: `src/documents.js`, `store/src/job_folder.rs`
  - Verify: harness; store test
- [ ] **T7 (P1, human: ~1 day / CC: ~1h)** — step 5 — Print every link when it is read
  - Surfaced by: R4 (D6, D10, owner's later answer)
  - Files: `src-tauri/src/hidden.rs`, `src-tauri/src/commands.rs`, `src/form.js`
  - Verify: fill from a made-up page, Save, find the PDF; a page that fails still saves the job
- [ ] **T8 (P1, human: ~2h / CC: ~15min)** — step 6 — Contents check, run right after step 1
  - Surfaced by: R7 (D11), F6
  - Files: scratchpad only
  - Verify: run twice on the copy; the second run adds nothing

## Unresolved decisions that may bite you later

None.

## Completion summary

- Step 0: Scope Challenge — scope accepted as-is
- Reality rows: 7/7 applicable rows emitted, 0 unverified premises
- Architecture Review: 3 issues found
- Code Quality Review: 2 issues found
- Test Review: diagram produced, 20 gaps identified
- Performance Review: 0 issues found
- NOT in scope: written
- What already exists: written
- TODOS.md updates: 0 items proposed to user (the owner asked for small points to be settled, not asked)
- Failure modes: 0 critical gaps flagged
- Unresolved decisions: 0 in this review
- Outside voice: Claude subagent, native fallback (Codex not installed), completed with 10 findings
- Parallelization: 2 lanes, 1 parallel / 4 sequential
- Lake Score: 7/8 answers picked a 10/10 option (D13 was the owner's own option)

## GSTACK REVIEW REPORT

| Review | Trigger | Why | Runs | Status | Findings |
|--------|---------|-----|------|--------|----------|
| CEO Review | `/plan-ceo-review` | Scope & strategy | 0 | — | — |
| Outside Review | Claude subagent, native fallback in `/plan-eng-review` | Independent 2nd opinion | 1 | unavailable (Codex not installed; native review completed) | 10 findings |
| Eng Review | `/plan-eng-review` | Architecture & tests (required) | 1 | ISSUES OPEN | 25 issues (3 architecture, 2 code quality, 20 test gaps), 0 critical gaps |
| Design Review | `/plan-design-review` | UI/UX gaps | 0 | — | — |
| DX Review | `/plan-devex-review` | Developer experience gaps | 0 | — | — |

- **OUTSIDE COVERAGE:** Codex, plan-review phase, unavailable (not installed); a Claude subagent ran as the native fallback and completed with 10 findings, all resolved or recorded in the ledger.
- **VERDICT:** no review CLEAR yet; eng review required. Every finding has an answer.

NO UNRESOLVED DECISIONS
