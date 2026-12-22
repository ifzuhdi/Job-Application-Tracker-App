# Job Application Tracker

Read [docs/requirements.md](docs/requirements.md) and [docs/decisions.md](docs/decisions.md) first.

- Never write to, move or delete the owner's existing data or documents. Work on copies.
- Never commit private data: documents, `data\`, `db.json`, PDFs, caches, keys, or real
  company or job names. Test data is made up.
- Keep the hooks on (`git config core.hooksPath .githooks`) and never skip them.

## Git naming

- Commit messages follow Conventional Commits: `feat:`, `fix:`, `docs:`, `chore:`, `test:`, `refactor:`.
- Branches are `type/short-description`, for example `feat/storage-layer`. Never commit straight to `main`.
