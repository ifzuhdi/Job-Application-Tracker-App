# Spec: Job Application Tracker, Phase 3 (job folders only, templates, calendar, posting PDF)

Status: test points confirmed by the owner. Written from the reviewed
[phase-3-plan.md](phase-3-plan.md), which holds the decisions (R1 to R9) and their reasons. Published as issue 77.

## Problem Statement

My files for a job are split in two places: some sit in the job's folder, others were
attached in the app and only show in an "Attached in the app before" list. I want one
place per job. Adding files to a job means opening Explorer myself, and PDFs and Word
files are mixed in one list. I send the same resume, cover letter and certificates again
and again, and copy them into each job folder by hand. Dates have to be typed in a set
format. When a posting is taken down, I no longer have what I applied to. The app still
offers to bring data over from my first app, which I no longer need, and a job can be
saved without a company and so without a folder.

## Solution

Every job has exactly one folder, and the job page shows only that folder, with PDFs and
other files apart. I add files by picking them or dropping them from Explorer; they are
copied in and nothing is ever overwritten. A Templates folder in my working folder holds
my resume, cover letter, certificate and other files by category; I tick the ones I want
when I make a job, and they are copied into its folder. Every date is picked from an
ordinary wall calendar. When I fill a job from its link, the posting is saved as a PDF in
the job's folder, so I keep it even after the posting is gone. Nothing in the app refers
to the first app any more. My existing data is copied into the job folders once, on my PC,
outside the app.

## User Stories

### One folder per job

1. As the owner, I want the job page to show only the job's folder, so that each job has one place for its files.
2. As the owner, I want the four document slots and the "Attached in the app before" list gone, so that the job page is simpler.
3. As the owner, I want files I attached in the app before to stay on my PC untouched, so that nothing is lost.
4. As the owner, I want the company to be required when I save a job, so that every job gets its folder.
5. As the owner, I want Save to make the job's folder every time a job has none, so that no job is left without one.
6. As the owner, I want Save to stop with the reason when Windows refuses to make the folder, so that I know what went wrong.
7. As the owner, I want the form to keep everything I typed when Save stops, so that I can fix the cause and save again.
8. As the owner, I want Save to ask me to choose the working folder first when none is set, so that the folder has a place.
9. As the owner, I want a warning when a folder with the job's name already exists and belongs to no job, so that I notice I may have applied there before.
10. As the owner, I want to choose between using that folder and making a new one with today's date in its name, so that I decide which folder the job gets.
11. As the owner, I want a number added if the dated name is taken too, so that a folder is always made.
12. As the owner, I want an old job without a company to ask for one on its next Save, so that it gets its folder then.
13. As the owner, I want Save to remove hidden soft hyphens from the job title and company, so that titles and folder names come out clean.
14. As the owner, I want my one job without a folder fixed by opening it and pressing Save, so that the app's own backup and checks cover the change.
15. As the owner, I want deleting a job to still send its old attached files to the Recycle Bin, so that nothing is left behind that I cannot see.
16. As the owner, I want deleting a job to leave its job folder alone, so that my files there are never deleted by the app.
17. As the owner, I want opening the app to change nothing in my old attached files, so that my data stays as it is.
18. As the owner, I want the Templates folder to be refused as a job's folder, so that templates and job files never mix.

### Nothing about the first app

19. As the owner, I want "Import from the old app" gone from Settings, so that the app only shows what I use.
20. As the owner, I want "Bring over from the old app" gone from the first-run setup, so that a new user never sees it.
21. As the owner, I want nothing on screen, in the code or in the shipped docs to refer to the first app, so that this is a fresh app.

### The CSV export

22. As the owner, I want the export to have one Folder column with each job's folder path, so that the spreadsheet leads me to the files.
23. As the owner, I want the Resume, Cover letter and Job offer columns gone from the export, so that no column is always empty.

### PDFs and other files, and adding files

24. As the owner, I want the job folder listed in two groups, PDFs and Other files, so that I find the PDFs I sent at once.
25. As the owner, I want subfolders listed under Other files, so that nothing in the folder is hidden.
26. As the owner, I want a click on a file to open it as today, so that I keep working the same way.
27. As the owner, I want an "Add files" button that opens the Windows file picker, so that I can add files without Explorer.
28. As the owner, I want to drop files from Explorer on the job's folder section, so that adding is quick.
29. As the owner, I want any file type allowed, so that I can keep whatever a job needs.
30. As the owner, I want added files copied, never moved, so that my originals stay where they are.
31. As the owner, I want a name already in the folder to get a number, as name (2).pdf, so that nothing is overwritten.
32. As the owner, I want the copy to never replace a file even when Word or Explorer writes to the folder at the same time, so that I can trust it.

### Templates

33. As the owner, I want the app to make a Templates folder in my working folder, so that my templates move with the rest of my data.
34. As the owner, I want four categories in it, Resume, Cover letter, Certificates and Other, so that I find templates quickly.
35. As the owner, I want a category to hold any number of files, so that I can keep several versions.
36. As the owner, I want the Templates folder to start empty, so that I choose what goes in.
37. As a new user, I want the template rules to assume nothing about how I keep files, so that the app works for anyone.
38. As the owner, I want a Templates section in Settings listing the files by category, so that I see what I have.
39. As the owner, I want "Add files" per category in Settings, by picker or drop, so that I can add templates the same way as job files.
40. As the owner, I want templates copied into the Templates folder with the originals left in place, so that nothing of mine is moved.
41. As the owner, I want a template with a name already in its category added with a number, so that the old one is never replaced.
42. As the owner, I want "Remove" per template to send that copy to the Recycle Bin, so that I can undo a mistake.
43. As the owner, I want "Open folder" for the Templates folder, so that I can look at it in Explorer.
44. As the owner, I want a template picker in the new-application form, so that the new job's folder starts with the files I send.
45. As the owner, I want "Add from templates" in a job's folder section, so that I can add templates to an existing job.
46. As the owner, I want the picker to list templates by category with a tick box each, so that choosing is quick.
47. As the owner, I want the picker to start with the ticks I used last time, so that I do not tick the same files every time.
48. As the owner, I want a removed template to simply drop out of the remembered ticks, so that nothing breaks.
49. As the owner, I want ticked templates copied into the job folder under their own names, so that I know exactly which version I sent.
50. As the owner, I want nothing else recorded about templates, so that the files in the folder are the record and I edit them per job.
51. As the owner, I want drops to work in Settings and in the new-application form, so that dropping works everywhere it is offered.

### Calendar

52. As the owner, I want every date field to open a month calendar when clicked, so that I never type a date.
53. As the owner, I want this for the posted date, apply by, status date, applied date, offer date and the timeline dates, so that all dates work alike.
54. As the owner, I want the calendar to look like an ordinary wall calendar, Monday first, so that it is familiar.
55. As the owner, I want today marked, so that I see where I am.
56. As the owner, I want arrows for the month before and after, so that I move by month.
57. As the owner, I want to click the month and the year at the top to jump to another month or year, so that old dates are quick to reach.
58. As the owner, I want a click on a day to fill the field and close the calendar, so that picking is one click.
59. As the owner, I want a "Clear" button, so that I can empty a date.
60. As the owner, I want the date fields not typeable, so that a date can never be in the wrong format.
61. As the owner, I want dates still shown as DD.MM.YYYY, so that they read as before.
62. As the owner, I want the calendar to look right in light and dark, so that it fits the rest of the app.

### Posting PDF

63. As the owner, I want every link I fill from to be printed to a PDF right when it is read, so that I keep the posting even after it is taken down.
64. As the owner, I want to keep checking the form while the page is printed, so that I do not wait.
65. As the owner, I want Save to put the PDF in the job folder as "[City] Job title.pdf", so that it sits with the job's files.
66. As the owner, I want the PDF name cleaned and shortened like folder names, so that Windows always accepts it.
67. As the owner, I want a PDF with that name already in the folder kept, with no second copy written, so that filling a saved job again does not double it.
68. As the owner, I want a form I cancel to leave nothing behind, so that no stray PDFs appear.
69. As the owner, I want PDFs left over from a crash removed at the next start, so that nothing piles up.
70. As the owner, I want the job saved even if the page could not be printed, with a message saying so, so that a taken-down page never blocks a job.
71. As the owner, I want soft hyphens removed from text read from a link, so that titles and folder names come out clean.
72. As the owner, I want the printing to need nothing installed, so that the app stays one install.

### My existing data (one-off, on my PC)

73. As the owner, I want my data copied into the job folders right after step 1, so that my attached files are back in sight quickly.
74. As the owner, I want a test run on a copy of my working folder first, reporting counts only, so that I see what would happen.
75. As the owner, I want my attached PDFs copied from the app's files into their job folders, so that each job folder holds them.
76. As the owner, I want files from my backup of the first app's folders copied where a job folder lacks them, so that nothing is missing.
77. As the owner, I want backup folders that match a job for certain used directly, and the rest listed for me to pair, choose or skip, so that nothing is guessed.
78. As the owner, I want a file skipped when its contents are already anywhere in the job folder, so that running it twice adds nothing.
79. As the owner, I want a name taken by other contents added as name (2).pdf, so that nothing is overwritten.
80. As the owner, I want the real run only after my yes, so that I stay in control.
81. As the owner, I want the backup folder and the app's attached files only read, never changed, moved or deleted, so that my originals are safe.
82. As the owner, I want the run never to write the database, so that the app's own checks are the only way my records change.

## Implementation Decisions

- **Order:** mockups of the changed screens; step 1 (job folders only); then the one-off
  data copy on the owner's PC; then PDFs and other files with adding files; templates;
  the calendar; the posting PDF. Each step is one or more pull requests, built test-first.
  The posting PDF step starts with a check that the built-in Windows browser part
  (WebView2) prints a page to PDF with nothing to install; if it cannot, it comes back to
  the owner.
- **Layout:** three new parts: a templates part in the store (the Templates folder, its
  four categories, listing, adding, removing), one template picker on the screen used in
  Settings, the new-application form and the job page, and one calendar used by every
  date field.
- **Save rules in the store:** the company is required, like the job title. Save removes
  soft hyphens (U+00AD) from the title and company. Save makes the job's folder for any
  job that has none, new or existing, or saves nothing: a refusal from Windows stops Save
  with the reason; no working folder asks for one. A folder with the job's name that
  belongs to no job is never taken silently: Save reports it, and the screen offers "use
  that folder" or "make `[City] Title (DD-MM-YYYY)`" with today's date, with a number
  added if that name is taken too. The texts and checks for a job without a company go.
- **Attached files:** their rows stay in the database and the files stay on disk. The app
  reads them in one place only: deleting a job still sends them to the Recycle Bin. The
  job page, the slots, adding, removing and opening attached files go. The record of
  deleted imported jobs goes with the import.
- **Import removed:** the import from the first app, its command, its Settings entry, its
  first-run setup step and its tests go. Nothing refers to the first app.
- **Export:** the Resume, Cover letter and Job offer columns are replaced by one Folder
  column holding the job folder's path, empty for a job without a folder.
- **One copy routine:** copies files into a folder, never moves; a taken name gets
  " (2)", " (3)" before the extension; the file is created only if its name is free
  (case-insensitive on Windows), so nothing is ever replaced, even with another program
  writing. It serves Add files, drops, ticked templates and adding templates in Settings.
  The rule that the app never writes inside a job folder is replaced by this one.
- **Job folder listing:** two groups, PDFs and Other files; subfolders under Other files.
  Opening files works as today.
- **Templates:** a `Templates` folder in the working folder with Resume, Cover letter,
  Certificates and Other, made empty by the app. Categories are groupings only. Remove
  uses the Recycle Bin. `Templates` cannot be chosen as a job's folder, like the records
  folder today. The last ticks are kept in the existing settings, by category and file
  name; the settings stay owned by the part that writes them today.
- **Drops:** Explorer drops reach the window with their paths and position; the screen
  finds the drop place under that position, as the job page does today, and drops are
  taken while Settings or the new-application form is open, on their own drop places.
- **Calendar:** click-only; Monday first; today marked; month arrows; month and year jump;
  a day click fills and closes; Clear empties. Fields cannot be typed in; dates show as
  DD.MM.YYYY and are stored as today.
- **Posting PDF:** after Fill from link reads a link, the app opens it in a hidden window
  in the background, with the same safety limits as the reader's window today, and prints
  it to one temporary PDF per open form, replaced by a new read. The temporary PDFs live
  in the app's own temporary folder, outside the working folder; the start-up cleanup only
  touches that folder. Save moves the PDF into the job folder as `[City] Job title.pdf`,
  through the same name cleaner and length cap as folder names, unless that name is
  already there. Cancel deletes it. A failed print saves the job and says the PDF could
  not be made. The PDF is recognised by its name only; nothing is stored about it.
- **Reading:** soft hyphens are removed from every text read from a link.
- **Data changes:** the settings gain the last template ticks. No database migration.
- **One-off data copy:** not part of the app; nothing about it is committed apart from the
  plan's description. Run by Claude from the conversation, on a copy first, then on the
  real folders after the owner's yes; it only adds files and never writes the database.

## Testing Decisions

- A good test drives behaviour from outside and checks what the owner would see
  afterwards: records returned, folders and files present, fields filled, screens shown.
  It does not look at tables or private functions. Expected values come from made-up
  examples, never recomputed the way the code does.
- **Three test points, confirmed by the owner**, the same as in phase 2:
- **The store's public interface**, opened on temporary folders: the company required;
  soft hyphens removed on Save; the folder made for new and existing jobs without one;
  Save refused with no working folder and when the folder cannot be made, with nothing
  saved; the same-name folder reported, then used or made with the date (and a number);
  `Templates` refused as a job's folder; the copy routine (copy, numbering, any type,
  case-insensitive names, never replacing) as one test table for job folders and
  templates; the two listing groups; the Templates folder and categories, adding,
  removing to the Recycle Bin, copying ticked templates, remembered ticks with a removed
  template; the export's Folder column; the posting PDF placed on Save, kept if there,
  deleted on Cancel, leftovers cleaned at start, a failed print still saving the job.
- **Regression contract at the store (critical):** deleting a job sends its attached files
  to the Recycle Bin; deleting a job leaves its job folder as it was; opening the app
  changes nothing in the attached files.
- **Reading's one entrance**, with made-up saved pages: soft hyphens are removed from
  every field.
- **The headless screen check**, light and dark: the job page groups, Add files and a
  drop, the template picker in the form and on the job page, Settings templates with a
  drop, the same-name warning with both choices, the first-run setup without the old-app
  step, and the calendar (pick, month and year jump, Clear, no typing).
- **By hand:** printing a made-up page to PDF in the installed app, with nothing installed
  beforehand.
- **Prior art:** the store tests on temporary folders from phases 1 and 2 (folder names,
  connecting folders, export, deleting), the reading tests with made-up saved pages, and
  the headless screen harness with its stand-in for the app's commands.
- **Tests that go:** the import tests, the re-import tests in the folder-connecting and
  posting-date tests, and the attached-file slot tests; the delete test moves to the new
  regression tests.
- The one-off data copy is checked on a copy of the working folder before it touches the
  real folders, and run twice on the copy to show the second run adds nothing.

## Out of Scope

- Folders in the owner's backup that belong to no job in the tracker are left alone.
- Editing files inside the app; Windows opens them in their own programs.
- Recording which file in a job folder is the resume, cover letter or posting.
- The one-off folder-map connecting from phase 2, which already ran; it stays until a
  later clean-up.

## Further Notes

- Test data is made up; no real company or job names in the repository.
- The owner's working folder, attached files and backup are only read or copied, never
  changed, moved or deleted, except where the owner presses Save or Remove in the app.
- Each step's "You can test" line in the plan is the owner's check for that step.
