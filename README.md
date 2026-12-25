# Job Application Tracker

A small Windows app that keeps track of your job applications: what you applied for, when,
where it stands, and exactly which files you sent. It will not get you the job. You could do it
in a spreadsheet; this is the more comfortable way.

## What it does

- One record per application, with status, dates, notes and the posting's text.
- **Fill in from a link:** paste a posting's address and check the fields. The posting is also
  saved as a PDF, so you still have it when it is taken down.
- **One folder per job**, holding the files of that application.
- **Templates:** keep your résumés, cover letters and certificates once and tick the ones a job
  needs; they are copied into its folder.
- An **overview** of your week, where applications end up and how long answers take.
- Search, filters, CSV export, backups, light and dark.

Everything stays on your PC. There is no account and no server.

## Install

Windows 11 (or Windows 10 with WebView2). Download the `-setup.exe` from the repository's
[Releases](https://github.com/ifzuhdi/Job-Application-Tracker-App/releases) page and run it.
It installs for your user only and needs no administrator rights. The installer is not signed,
so Windows SmartScreen warns first: choose **More info**, then **Run anyway**.

## Using it

1. On first open, choose the working folder. It gets `Tracker Data` (records and backups),
   `Job` (one folder per job) and `Templates`.
2. In **Settings**, add your templates.
3. Start a new application: paste the posting's link and press **Fill in**, or type the fields.
   The company is required, because the job's folder is named after it.
4. Tick the templates to send, add other files if you like, and **Save**.
5. On the job page, set the status as answers arrive, and add or open files in its folder.

To sort a posting's text into tasks and qualifications, the app can download a model (2.5 GB)
that runs on your PC. It asks first, and everything else works without it.

Uninstalling leaves the working folder and its data alone.

## What is where

| Path | What it holds |
| --- | --- |
| `src/` | The screens: plain HTML, CSS and JavaScript, no build step |
| `src-tauri/` | The desktop app in Rust (Tauri): window, commands and the installer settings |
| `src-tauri/store/` | The records, job folders, templates and their rules, with their tests |
| `src-tauri/reading/` | Reading a posting from a link or pasted text, with its tests |
| `docs/` | Requirements, decisions, plans and specs; `docs/design/` holds the screen designs, `docs/tickets/` the work tickets |
| `scripts/` | `build-release.ps1` builds the installer, `notices.ps1` writes the third-party notices, and `check-private.sh` is run by the git hooks to stop private data being committed |
| `.github/` | The workflow that builds the installer and publishes releases |
| `.githooks/` | The git hooks. Turn them on once with `git config core.hooksPath .githooks` |
| `LICENSE`, `THIRD_PARTY_NOTICES.md` | The app's license (MIT) and those of everything it is built with |
| `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md` | What changed, how to help, and how to report a problem |
| `CLAUDE.md` | Working rules for the coding assistant used on this project |
| `.gitignore`, `.gitattributes` | What git leaves out, and line endings |

Not in git: `src-tauri/target/` (build output), `src-tauri/gen/` (made by every build) and
`src-tauri/runner/` (the model runner, fetched by `build.rs`).

### Files only for you

Put notes, scratch files and test data you want to keep out of git in a `local/` folder at the
top. It is ignored. Ignores that only matter on your own PC go in `.git/info/exclude`, which
is never shared, rather than in `.gitignore`.


## Build from source

Needs Rust and the Visual Studio C++ build tools. Nothing else: the screens are plain
HTML, CSS and JavaScript.

```
cd src-tauri
cargo test --workspace   # the rules, on temporary folders with made-up data
cargo run                # the app
```

### The installer

```
powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
```

It runs the tests and writes the unsigned installer to `src-tauri/target/release/bundle/nsis/`.
The first run downloads the Tauri build tool and NSIS, the program that makes the installer.
Installing is per user and needs no administrator rights. Releasing and code signing are
described in [docs/release/releasing.md](docs/release/releasing.md).

## License

[MIT](LICENSE). What it is built with is listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
