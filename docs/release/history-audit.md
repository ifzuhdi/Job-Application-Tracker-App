# History and secrets audit

Checked on 25 December 2026, before the repository is made public.

**Recommendation: publish a fresh public repository with one starting commit, and keep this
one private.** No secrets or documents are in the history, but the history does carry personal
details that a fresh repository leaves behind.

## What was scanned

- Every file version reachable from `main`, every branch and every pull request: 803 files in
  166 commits.
- Every commit message and author line.
- The titles, texts and comments of the 108 issues and pull requests on GitHub.

`gitleaks` was not installed, so the scan used `git` and a list of patterns: private keys, AWS,
GitHub, Google, Slack and `sk-` style keys, signed tokens, and values assigned to names such as
`password` or `api_key`. A pattern scan can miss a secret in an unusual form. The names check
used 285 real company and job names read from the owner's PC, which are not written here.

## Results

| Check | Result |
| --- | --- |
| Secrets and keys | None found |
| Documents, databases, data folders | None. The only binary picture is the app's own icon |
| Real company or job names | None. One match in `.gitignore` history is a common file ending that is also a folder name |
| Folders under `C:\Users` | None |
| Email addresses | Two personal addresses of the owner in commit author lines, one of them a university address that also appears in commit messages |
| Paths from the owner's PC | One: `scripts/check-private.sh` names the folder of an earlier database it reads names from |

## Largest files

The repository is small: under 3 MB in all. The largest file versions are all of
`src-tauri/Cargo.lock`, about 120 KB each. Nothing needs Git LFS or removal.

## Why a fresh repository

- The author lines of the existing commits hold both addresses. Removing them means rewriting
  every commit and force-pushing.
- GitHub keeps the commits of pull requests even after a rewrite, so the old lines would stay
  readable in a public repository.
- Issues and pull requests were written as working notes, not for readers.

## How, when the time comes

These steps are the owner's to decide and do; see the go-public checklist.

1. In GitHub's email settings, turn on the private `noreply` address and use it for the new
   commit.
2. Replace the folder named in `scripts/check-private.sh` with a setting that stays on the PC,
   keeping the check as strict as before.
3. Copy the files of `main` into a new folder, make one commit there, and push it to a new
   public repository.
4. Keep this repository private as the full history.
