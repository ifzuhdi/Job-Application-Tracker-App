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
step comes back to the owner before it is planned further. Step 6 runs after steps 1 to 5
are merged.

## Step 1: job folders only

- Every job has a folder. The four document slots (posting, resume, cover letter,
  certificates) and the "Attached in the app before" list are removed from the job page.
- "Import from the old app" is removed from Settings, with its code and tests. Nothing on
  screen, in the code or in the docs shipped with the app refers to the first app.
- Files already attached stay where they are in `Tracker Data\files`, and their rows stay
  in the database. The app no longer reads or shows them. Nothing is deleted.
- Backups and the CSV export are unchanged apart from leaving the attached files out of
  anything they show.

## Step 2: PDFs and other files, and adding files

- The job folder list has two groups: **PDFs** and **Other files**. Subfolders are listed
  under Other files. A click opens a file as today.
- "Add files" opens the Windows file picker; files dropped from Explorer on the job
  folder section do the same. Any file type is allowed.
- Files are copied, never moved. A name already in the folder gets a number added, as
  `name (2).pdf`; nothing is overwritten.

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
- The template rules make no assumption about how anyone keeps files on their PC.

## Step 4: calendar

- Every date field opens a month calendar when clicked: posted date, apply by, status
  date, applied date, offer date, and the dates in the timeline.
- The calendar looks like an ordinary wall calendar: Monday first, today marked, arrows
  for the month before and after, and the month and year at the top to jump to another
  month or year. A click on a day fills the field and closes the calendar. "Clear"
  empties the field.
- The fields cannot be typed in. Dates still show as DD.MM.YYYY.

## Step 5: the posting as a PDF

- "Fill from link" keeps the page it read. When the application is saved, the page is
  printed to `[City] Job title.pdf` in the job folder. A form that is cancelled leaves
  nothing behind.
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
3. The one job without a folder gets one, its attached PDFs are copied in, and the soft
   hyphens in its title are removed.
4. After the owner's yes, the same run on the real folders. It only adds files. A file
   with the same name and contents is skipped; the same name with other contents is added
   as `name (2).pdf`. The backup folder and `Tracker Data\files` are only read, never
   changed, moved or deleted.

## Data changes

- The settings hold the last template ticks.
- No database migration is needed for steps 1 to 5: the attached-file rows stay as they
  are and are no longer read.

## Testing

- Store tests for: adding files to a job folder (copy, numbering, any type), the
  Templates folder and its categories, copying ticked templates, the posting PDF rule
  (written on save, kept if there).
- Reading tests for soft hyphens.
- The headless harness for the job page groups, the template picker, Settings templates
  and the calendar, light and dark.
- Step 6 is checked on a copy before it touches the real folders.

## Changes to earlier decisions

- Attached documents in the app are replaced by job folders.
- The import from the first app is removed.
- Dates are picked, not typed.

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
