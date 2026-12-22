# Phase 1 plan

1. **Back up** `data\` with the old app closed; verify the copy by file count and
   checksums. All testing runs on a copy.
2. **Design** the interface from [design-brief.md](design-brief.md). Done as a separate
   step; the screens are not built until it exists.
3. **Back end** (does not wait for the design): Tauri project, SQLite storage, record
   and file operations, CSV export, Recycle Bin deletes, German-time dates.
4. **Import** `db.json` and the PDFs, then check every record and file against the
   source. Running it twice must be safe.
5. **Screens** from the finished design, including the three posting sections.
6. **Test** every feature with made-up data, then the import on a copy of the real data.
7. **Installer**, handed over for testing. It is unsigned, so Windows warns on first run.
   Expected to be under 10 MB (not yet measured).

Phase 2 starts only after Phase 1 is accepted.

## Folder layout

| Path | Holds |
| --- | --- |
| `src/` | Interface (HTML, CSS, JavaScript) |
| `src-tauri/` | Rust app |
| `tests/fixtures/` | Made-up test data only |
| `docs/` | Requirements, decisions, plan, design brief |
| `scripts/`, `.githooks/` | Private-data check run before commit and push |
