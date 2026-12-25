# Contributing

## Set up

Follow "Build from source" in the README, then turn the git hooks on once:

```
git config core.hooksPath .githooks
```

The hooks stop documents, databases and real company or job names from being committed or
pushed. They read the real names from your own working folder, so a commit fails until you have
at least one job folder. Tell them where it is with
`git config tracker.jobsDir "C:/path/to/your working folder/Job"`. Never skip them.

## Changes

- Branch from `main` as `type/short-description`, for example `fix/calendar-year`.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org):
  `feat:`, `fix:`, `docs:`, `chore:`, `test:`, `refactor:`.
- Add a test for a change in behaviour, and run `cargo test --workspace` in `src-tauri`.
- Test data is made up. Never use real company names, job titles or documents.
- Open a pull request to `main`. Nothing is pushed to `main` directly.
- After changing dependencies, run `powershell -File scripts\notices.ps1` to update
  `THIRD_PARTY_NOTICES.md`.

## Rules the app keeps

It never overwrites, renames or deletes a file in a job folder, and nothing needs to be
installed apart from the app itself.
