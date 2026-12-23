# Spec: Job Application Tracker, Phase 1 (rebuild in Rust)

Status: test seam confirmed by the owner. Not published to an issue tracker (none is set up).

## Problem Statement

I track my job applications in a portable app that works but takes hundreds of
megabytes, has no installer, and was not built to hold what a job posting says. Before
interviews I want the company profile, tasks and qualifications next to my application
and the documents I sent. I cannot afford to lose any existing record or PDF, and
applications are still running in the old app. I also want to decide which folder holds
my records and documents, and to change that later without losing anything.

## Solution

A small installed Windows app that does what the old one does, imports its records and
PDFs without loss, keeps the old app untouched, separates the job posting from my own
documents, and holds the posting's content in expandable sections that I fill in by
hand for now. On first open it asks which folder to work in and shows the structure;
later I can move, copy or start fresh in another folder.

## User Stories

### Installing and moving over

1. As a job seeker, I want an installer, so that I can use the app like any other program.
2. As a job seeker, I want the installer to need nothing else installed, so that setup is one step.
3. As a job seeker, I want the app to be far smaller than the old one, so that it does not waste disk space.
4. As a job seeker, I want my data kept apart from the program, so that reinstalling or uninstalling leaves it alone.
5. As a job seeker, I want to import my old records and PDFs, so that I do not retype anything.
6. As a job seeker, I want the old app, its data and its cache left unchanged, so that I can keep using it for running applications.
7. As a job seeker, I want an import report, so that I know every record and PDF arrived and what did not.
8. As a job seeker, I want to import again later, so that entries made in the old app since the last import arrive.
9. As a job seeker, I want records I edited in the new app kept on a repeat import and listed, so that typed text is never overwritten.
10. As a job seeker, I want the old "job offer" PDFs to appear as the job posting, so that they are where I expect them.
11. As a job seeker, I want the old "other" PDFs to appear under certificates, so that transcripts and certificates stay together.
12. As a job seeker, I want to be told when an "other" PDF looks like a resume or cover letter, so that I can move it.

### Recording applications

13. As a job seeker, I want to add an application with only a job title required, so that entry is quick.
14. As a job seeker, I want company, city, salary and currency, applied date, offer issued date, posting link and notes, so that I keep what I keep today.
15. As a job seeker, I want the applied date to default to today in German time, so that I rarely type it.
16. As a job seeker, I want the currency to default to EUR, so that I rarely choose it.
17. As a job seeker, I want to edit any field, so that I can correct mistakes.
18. As a job seeker, I want to delete an application after confirming, so that I can remove wrong entries without accidents.
19. As a job seeker, I want the documents of a deleted application in the Recycle Bin, so that I can get them back.
20. As a job seeker, I want to be told when a value is too long, so that nothing is cut without my knowledge.

### Status and timeline

21. As a job seeker, I want the statuses No answer, Rejected, Interview 1, 2, 3 and Accepted, so that I can follow progress.
22. As a job seeker, I want to set a status with a date and an optional note, so that I remember what happened.
23. As a job seeker, I want each status change to add a timeline entry, including one made while editing, so that history is kept.
24. As a job seeker, I want to remove a wrong timeline entry, so that history stays accurate.
25. As a job seeker, I want to see how many days I have been waiting, so that I know when to follow up.

### The job posting's content

26. As a job seeker, I want a company profile in paragraphs, so that I can reread it before an interview.
27. As a job seeker, I want tasks as bullet points, so that I can scan them.
28. As a job seeker, I want qualifications as bullet points, so that I can check myself against them.
29. As a job seeker, I want each section to expand and collapse on click, so that the view stays short.
30. As a job seeker, I want to paste posting text into these sections in its original language, so that German postings stay German.
31. As a job seeker, I want long sections stored whole, so that nothing goes missing.
32. As a job seeker, I want the posting text and link, and any posting PDF imported from the old app, kept apart from my own documents, so that I do not confuse them.

### Documents

33. As a job seeker, I want one resume and one cover letter per application, so that I know which version I sent.
34. As a job seeker, I want several certificates per application, so that I can attach everything I sent.
35. As a job seeker, I want to attach a PDF by click or drag and drop, so that attaching is quick.
36. As a job seeker, I want non-PDF, empty or oversized files refused with a reason, so that my records stay clean.
37. As a job seeker, I want a replaced or removed PDF to go to the Recycle Bin, so that a mistake can be undone.
38. As a job seeker, I want a PDF to open in my usual PDF program, so that I can print and search it.
39. As a job seeker, I want to save a copy of a PDF where I choose, so that I can send it again.
40. As a job seeker, I want marks in the list showing which documents exist, so that I spot gaps.

### Finding and exporting

41. As a job seeker, I want counters for Total, Waiting, In interviews, Accepted and Rejected that filter on click, so that I see where I stand.
42. As a job seeker, I want to search title, company, city and notes, so that I find an application fast.
43. As a job seeker, I want to filter by status, so that I can focus on one group.
44. As a job seeker, I want the same sort orders as today, so that my habits still work.
45. As a job seeker, I want Ctrl+N for a new application and "/" for search, so that I can use the keyboard.
46. As a job seeker, I want posting links to open in my browser, so that I can revisit the page.
47. As a job seeker, I want the CSV export in the same columns and format as today, so that my spreadsheet use does not change.
48. As a job seeker, I want exported values that look like formulas shown as text, so that a spreadsheet never runs them.

### Safety and comfort

49. As a job seeker, I want an automatic backup at each start with the last 14 kept, so that damage does not cost me my list.
50. As a job seeker, I want the app to stop with a message when its database is damaged, so that it never replaces my records with an empty list.
51. As a job seeker, I want to be warned when a backup cannot be written, so that I do not rely on one that does not exist.
52. As a job seeker, I want a second launch to bring up the running window, so that two copies never write at once.
53. As a job seeker, I want a failed recycle to keep the file and say so, so that nothing is erased by accident.
54. As a job seeker, I want light and dark mode and a usable small window, so that it is comfortable on my laptop.

### Working folder

55. As a job seeker, I want to choose the working folder on first open, so that my data is where I expect it.
56. As a job seeker, I want to see the folder structure before I confirm, so that I know what will be created.
57. As a job seeker, I want existing data in the chosen folder reused, so that reinstalling loses nothing.
58. As a job seeker, I want a subfolder made when I pick a folder full of other things, so that a later move takes only job application files.
59. As a job seeker, I want to move, copy or start fresh when I change the folder, so that I decide what happens to my data.
60. As a job seeker, I want a move or copy that fails to leave the old folder in use, so that nothing is lost halfway.
61. As a job seeker, I want a report of what was copied, recycled and left behind, so that I can check it.
62. As a job seeker, I want to be warned about a synced folder, so that sync does not damage the database.
63. As a job seeker, I want the app to stop and ask when the working folder is missing, so that it never opens an empty list instead.
64. As a job seeker, I want the full path that will be used shown before I confirm, so that a subfolder does not surprise me.
65. As a job seeker, I want to see the current working folder in Settings, so that I know where my data is.
66. As a job seeker, I want to see progress while files are copied, so that I do not close the app halfway.
67. As a job seeker, I want a destination that would overwrite or merge items refused with a reason, so that two sets of data are never mixed.
68. As a job seeker, I want to be told when "start fresh" finds existing data and opens it, so that I know why the list is not empty.
69. As a job seeker, I want the app to ask for the folder again when its setting is lost, and reuse the data there, so that a lost setting loses nothing.

## Implementation Decisions

- **Platform:** Tauri on Windows 11, everything in one app. The interface is plain HTML,
  CSS and JavaScript and works fully offline.
- **Modules:** three. The app module sets up the window and exposes commands. The store
  module owns every rule about records, documents, CSV, dates and backups. The import
  module reads the old data.
- **Commands:** list, create, update, set status, remove timeline entry, remove
  application, add document, remove document, open document, save a copy, export CSV,
  import, current folder, choose folder, change folder. Errors come back as messages a person can act on.
- **Storage:** SQLite built into the app, with tables for applications, timeline entries
  and documents. Company profile, tasks and qualifications are text columns (one bullet
  per line). PDFs are ordinary files. The database carries a schema version and is
  backed up before any migration.
- **Document kinds:** posting, resume, cover letter (one each) and certificate (many).
  Posting PDFs come only from the import; adding one is refused.
  Status and kind lists are defined in one place.
- **Write order:** a file is written before its database row; a file is recycled only
  after the database change is saved.
- **Import:** reads the old records and PDFs and never writes to them. Old record
  identifiers are kept. A repeat import adds new records, refreshes records not edited
  in the new app, and keeps edited records, including their documents, listing them in
  the report. Deletions in the old app are not copied over. Values are copied as they are.
- **Kept rules:** title required; status changes add timeline entries; "No answer"
  clears the status date; the field length limits of today for short fields and notes,
  with a message instead of a cut; uploads must be PDFs of at most about 30 MB.
- **CSV:** same columns, separator line, semicolons and byte order mark as today. Values
  beginning with =, +, -, @, tab or carriage return are escaped.
- **Dates:** "today" is the date in Europe/Berlin; shown as DD.MM.YYYY.
- **Data location:** `Tracker Data` inside the chosen working folder, separate from the
  program. The installer and uninstaller never touch it. The chosen location is saved in
  the app's settings under AppData, outside the working folder. Document paths are stored
  relative to `Tracker Data`.
- **Changing the folder:** one operation of the store. It closes the database, copies,
  compares every file, and only then saves the new location. Any failure leaves the old
  folder in use and recycles nothing. A destination with items of the same name, or one
  inside the old folder or around it, is refused. If the Recycle Bin cannot take a file,
  the file stays and is reported; it is never deleted for good. Start fresh in a folder
  that already holds `Tracker Data` opens that data and says so.
- **Handed to the store from outside:** the clock, the recycler, the place where the
  chosen folder is saved and the list of known sync folders, so that nothing in a test
  reaches the real settings or folders.
- **Screens:** produced by a separate design step from the design brief. The command list
  and record shape are written down before that step.
- **Installer:** unsigned. Published on GitHub Releases after the owner has tested it.

## Testing Decisions

- A good test drives the app's behaviour from outside and checks what a user would see
  afterwards: records returned, files present, CSV text, report contents. It does not
  look at tables or private functions, so the storage layout can change freely.
- **One seam, confirmed by the owner: the store's public interface**, which the commands
  call one to one, opened on temporary folders. The import and the folder change are two
  of its operations. It is given the outside things listed above, so that a failed
  recycle, a missing folder and a synced folder can all be tested.
- **No automated screen tests.**
- **Covered there:** create, edit and status rules; timeline; document slots, refusal and
  replacement; delete and recycle failure; value limits; CSV format and escaping; dates
  around midnight; backups; damaged database; first and repeat import, missing PDFs, and
  the old data staying unchanged; choosing a folder (empty, not empty, existing data,
  missing, synced); move, copy and start fresh, including a failure midway and a refused
  destination.
- **By hand:** a checklist for the screens, drag and drop, opening PDFs, Save dialogs,
  links, the folder picker, the first-open screen, a move with a document open in Word,
  the second launch, window sizes, light and dark, and the installer.
- **Prior art:** the old app has only a smoke check; there are no tests to copy.
- Test data is made up, and test PDFs are generated by the tests.

## Out of Scope

- Everything in Phase 2: filling from a link, any language model, and creating job folders.
- Backups on another disk or computer.
- Choosing the records folder and the job folder separately.
- Creating anything inside the job folder (Phase 2).
- Code signing, automatic updates and CI builds.
- Platforms other than Windows.

## Further Notes

- A record edited in both apps keeps the new app's version; the other change has to be
  copied by hand.
- Move and copy take everything in the working folder, including files the app did not
  make. The owner chose this.
- The mockups cover first open, Settings, changing the folder, start-up problems, delete
  confirmation and the warning messages.
- The installer size of under 10 MB is an estimate until measured.
- No private data goes into git: documents, PDFs, databases or real company and job names.
