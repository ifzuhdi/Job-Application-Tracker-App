# Decisions

| Topic | Decision |
| --- | --- |
| New app data | Kept in `%USERPROFILE%\Documents\.Job Application\Tracker Data`, separate from the program. |
| Old app | Left untouched with its data and cache. It stays usable during testing. |
| Migration | Copy, never move. A repeat import adds new records, refreshes records not edited in the new app, keeps edited ones and lists them; old-app deletions are not copied over. |
| Backups | On each start, a dated copy of the database is saved; the last 14 are kept. |
| Opening PDFs | Default PDF program on the PC. |
| CSV export | Values that Excel would read as formulas are escaped. |
| Tests | Automated tests for storage, file, CSV, date, backup and import rules, plus a manual screen checklist. |
| Storage | SQLite, built into the app; PDFs as normal files. `db.json` is imported and never changed. |
| Delete and replace | Old files go to the Recycle Bin. |
| Damaged database | The app stops with a message. It never starts an empty list over it. |
| Dates | German time (Europe/Berlin). |
| Interface | Optimized, not a copy of the old screens. A separate design step produces it from [design-brief.md](design-brief.md). |
| Existing "job offer" PDFs | Become the job posting. |
| Existing "other" PDFs | Go under **Certificates**. Flag any that looks like a resume or cover letter at import. |
| Git | Commit at each major milestone. No private data, ever. |
