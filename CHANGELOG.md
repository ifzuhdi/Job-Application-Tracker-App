# Changelog

## Unreleased

- On first use a short tutorial walks through adding a job. It can be skipped, and Settings has a
  "Show tutorial" button. It does not appear after an update.
- Reading a link only fills in the fields. The page is no longer saved as a PDF; PDFs already in
  your job folders stay.
- The "Per day" chart is gone from the overview. The other sections are as before.
- A posting link that leads to your own PC or network is no longer opened, and the hidden window
  that reads a page can no longer reach any of the app's commands. What the page fetches by
  itself is not filtered.
- Dates and times follow your PC's time zone instead of German time. Saved dates stay as
  they are.
- The model download has a "Stop download" button. What came so far is kept.
- Closing the app while it sorts a posting no longer leaves the model running.
- Ctrl and +, - or the mouse wheel zoom the window.
- In a small window the job folder's buttons keep their names on one line.
- The overview's calendar is one Tab stop, and the arrow keys move through its days.
- The example text in the job title and city fields is neutral.
- The model's size reads "2.5 GB", as English writes it.
- A salary typed the English way, such as "62,000", is accepted.
- "Fill in" adds https:// to a link typed without it.
- The job folder's path no longer mixes / and \.
- The model runner is built without the web page it came with, which the app never opened.
- The app's own code is under the MIT License.
- SQLite is updated to close a known weakness (RUSTSEC-2026-0459).

## 1.0.0

The first public release: one folder per job.

- Every saved job has its folder; the company is required.
- A folder with the same name is offered, with the choice to make a dated one.
- The job page lists the folder as PDFs and other files, and files can be added by picker or drop.
- Templates: keep résumés, cover letters and certificates once, and tick them into a job.
- Every date is picked on a calendar.
- A posting read from a link is saved as a PDF in the job folder.
- The CSV export has one `Folder` column instead of the attached-file columns.
- The import from the old app is gone.

## 0.2.0

Phase 2: less typing.

- Fill in a new application from a posting link or pasted text, optionally sorted by a model on
  this PC.
- A folder for each job, and a warning when you applied for it before.
- An overview: this week, a calendar, where applications end up, how long answers take and
  applications per day.
- Light and dark themes, a resizable sidebar, and the window opens where you left it.

## 0.1.0

Phase 1: the app in Rust.

- Applications with every field, a status timeline, search, filters and sorting.
- A working folder you choose, with move, copy and start fresh.
- Backups, a CSV export and an installer.
