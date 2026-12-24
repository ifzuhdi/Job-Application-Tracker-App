# Decisions

| Topic | Decision |
| --- | --- |
| Working folder | One folder chosen on first open, holding `Tracker Data` and `Job`, separate from the program. Suggested: `%USERPROFILE%\Documents\.Job Application`. The choice is built in Phase 1. |
| Folder with other content | A non-empty folder that is not already a working folder gets its own `Job Application` subfolder. The suggested folder is used as it is. |
| Changing the folder | Move, copy or start fresh. Move and copy take everything in the working folder, including files the app did not make. |
| Move | Copy, check every file, switch, then send the originals to the Recycle Bin. Never a permanent delete. |
| Synced folder | Warn, then allow. |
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
| Job postings | Saved as text only (company profile, tasks, qualifications) plus the link. The app makes no posting PDF and offers no way to attach one. If the page goes offline, the saved text is what remains. |
| Existing "job offer" PDFs | Imported and kept with the job posting, and can still be opened. |
| Existing "other" PDFs | Go under **Certificates**. Flag any that looks like a resume or cover letter at import. |
| Git | Commit at each major milestone. No private data, ever. |
| Reading model | Qwen3 4B, Q4_K_M (2,5 GB), chosen by the owner ("4B, trim long pages") after the [measurement](model-measurement.md). Pages longer than 100 lines are trimmed to 100 lines from the first line with the job title. |
| Model answers | Line numbers only, as lists; when a line is in two sections, the later one wins (qualifications, then tasks, then company profile). Title, company and city from the model are used only if they appear word for word on the page. |
| Model runner | llama.cpp server b13689, shipped beside the app inside the installer and started only while reading, on 127.0.0.1 with a random port and key. Nothing is installed by hand. |
| Model file | Downloaded on first use after asking, into the app's local data. Resumable and checked against its published SHA-256. The uninstaller asks whether to remove it. |

