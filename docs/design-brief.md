# Design brief

Input for a design step: an optimized interface for the Job Application Tracker.

## What the owner asked for

- An optimized design, not a copy of the old screens.
- It matters that **resume, cover letter and certificates** are the user's documents,
  in place of the job PDF among them, because the posting will be handled differently.
- Text areas differ from today:
  - **Company profile** in paragraphs.
  - **Tasks** as bullet points.
  - **Qualifications** as bullet points.
  - Each is click-to-expand.

## What the app does today (keep the features)

- One job seeker, roughly a hundred applications, many still open.
- Summary counters that filter: Total, Waiting, In interviews, Accepted, Rejected.
- Search over title, company, location and notes; status filter chips.
- Sorts: applied newest/oldest, recently updated, company, title, status progress, salary.
- Statuses: No answer, Rejected, Interview 1, 2, 3, Accepted.
- Dated timeline with optional notes, and "waiting N days".
- Fields: job title, company, city, salary and currency, applied date, offer issued
  date, posting link, notes.
- Rows expand to show details and documents; at-a-glance marks for which documents exist.
- CSV export, drag and drop of PDFs, Ctrl+N for a new application, "/" for search.

## Documents

- **Job posting** (text plus link), separate from the user's documents. No posting PDF
  is made or attached; one imported from the old app stays available as a quiet link.
- **Resume** (one file), **Cover letter** (one file), **Certificates** (several files).

## Working folder

- **First open:** choose a folder (a suggested one is filled in), see the structure
  (`Tracker Data` and `Job`, with `Company name\[City] Job name` marked as filled from
  Phase 2), then continue. Show the full path that will be used.
- **Settings:** show the current folder; "Change" leads to Move, Copy or Start fresh,
  each with one line saying what happens to the old folder.
- States: synced-folder warning, progress while copying, result report (copied,
  recycled, left behind), failure that keeps the old folder, folder missing at start.
- Settings opens from the bottom of the sidebar and also holds "Import again" and the date
  of the last backup.

## Popups

- Every popup sits over the heavily blurred app, as New application does.
- First open, changing the folder and start-up problems show the blurred empty app behind.

## Technical limits

- Tauri (WebView2); plain HTML, CSS and JavaScript, no framework or build step.
- Fully offline: no web fonts, CDNs or remote images.
- Window 1280x850, usable down to 800x550. Light and dark, following Windows.
- English interface; posting text stays in its original language, often German, so long
  words and "(m/w/d)" titles must wrap or truncate cleanly.
- Dates DD.MM.YYYY, German time. Money in de-DE format.

## Suggestions (not requested, the designer may change them)

- Remember which sections were open; keep lines readable; no nested scrollbars.
- List editors where one line is one item and pasted "•", "-" or "*" become bullets.
- Group the new/edit dialog into basics, posting content and tracking.
- Leave room for Phase 2's "Fill from link": paste, review, save.
- Cover empty, long-content and narrow-window states, and keyboard focus.
- Use only made-up companies, people and jobs in mock-ups.
