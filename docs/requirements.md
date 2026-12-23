# Requirements

A small Windows desktop app in Rust (Tauri) that tracks job applications, saves each
job posting and organizes documents into folders, with as little manual work as
possible.

Target PC: ASUS Zenbook, Intel i7, 16 GB RAM, Windows 11.

## Rules for all phases

- Never lose, overwrite or delete existing data or documents. Back up before any
  migration and test on a copy.
- Everything ships inside one Rust app. No Python, no Node, nothing else to install
  by hand.
- No private data in git, ever (see "GitHub").

## Current app (to be replaced)

A portable Electron app with a small local web server, records in `data\db.json` and
attached PDFs in `data\files\`. It stays exactly as it is, including its data and
cache, because applications are still in progress there.

## Phase 1: convert to Rust

Finish and hand over for testing before Phase 2.

- Same features as now, with an optimized interface (see [design-brief.md](design-brief.md)).
- The three posting sections (company profile, tasks, qualifications) exist and are
  filled in by hand until Phase 2.
- Reads the existing `db.json` and attached PDFs without loss.
- Much smaller than the current app.
- Comes with an installer.
- The user chooses the working folder (below).

### Working folder

- On first open, ask which folder to work in and save data in, and show the structure.
  Suggest `%USERPROFILE%\Documents\.Job Application`.
  ```
  <working folder>\
    Tracker Data\   database, documents, backups
    Job\            Company name\[City] Job name\   (filled from Phase 2)
  ```
- Reuse `Tracker Data` and `Job` if they are already there.
- A picked folder that is not empty and not already a working folder gets a new
  `Job Application` subfolder, with the full path shown first. An empty folder, or the
  suggested folder, is used as it is.
- The folder can be changed later, with three choices:
  - **Move:** copy everything in the working folder, check every file, switch, then send
    the originals to the Recycle Bin. Never a permanent delete.
  - **Copy:** the same, but the old folder stays as it is.
  - **Start fresh:** an empty list in the new folder; the old folder stays as it is.
- Warn when the picked folder is synced by OneDrive or a similar service, then allow it.

## Phase 2: automation

### A. Fill from a link

- Paste a job link; the app fills in job title, link, city, company, company profile,
  tasks, and requested profile/qualifications.
- It saves the posting as text in the app, so it no longer has to be printed by hand.
  No PDF of the posting is made.
- Read the page's structured job data first. Where that is not enough, use an LLM or
  another reliable method. A local model on this PC is preferred; report download
  size and speed before choosing one.
- Fields can be reviewed and corrected before saving. If a site blocks access or needs
  a login, the text can be pasted instead.
- Keep the original language of the posting.

### B. Folders

- When a job is filled in, create `Company name\[City] Job name\` under `Job` in the
  working folder.
- Keep the square brackets around the city. Replace characters Windows does not allow
  in names with `_`.
- Matching is not case sensitive.
- If the company folder exists, use it and only create the subfolder. Never overwrite
  or rename existing folders or files.
- If the same company already has the same or a very similar `[City] Job name`, warn
  that this was already applied for and create no new folder. Show the match and allow
  an override if it really is a different job.

## GitHub

- Repository: https://github.com/ifzuhdi/Job-Application-Tracker-App
- Source code only. The installer is published under GitHub Releases.
- Never upload documents, `data\`, `db.json`, PDFs, resumes, caches, API keys or real
  company or job names from the folders. Test data is made up.
- Commit at each major milestone.
