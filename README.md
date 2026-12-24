# Job-Application-Tracker-App
Every job need refined resume. Just so you don't forget which resume you use for specific job offer, and when you apply it, this app serves as tools to track those. Not magic to land a job. Nothing new too. You can do it in excel, but you can use this for better experience. 


## What is where

| Path | What it holds |
| --- | --- |
| `src/` | The screens: plain HTML, CSS and JavaScript, no build step |
| `src-tauri/` | The desktop app in Rust (Tauri): window, commands and the installer settings |
| `src-tauri/store/` | The records, job folders, templates and their rules, with their tests |
| `src-tauri/reading/` | Reading a posting from a link or pasted text, with its tests |
| `docs/` | Requirements, decisions, plans and specs; `docs/design/` holds the screen designs, `docs/tickets/` the work tickets |
| `scripts/` | `check-private.sh`, run by the git hooks to stop private data being committed |
| `.githooks/` | The git hooks. Turn them on once with `git config core.hooksPath .githooks` |
| `CLAUDE.md` | Working rules for the coding assistant used on this project |
| `.gitignore`, `.gitattributes` | What git leaves out, and line endings |

Not in git: `src-tauri/target/` (build output), `src-tauri/gen/` (made by every build) and
`src-tauri/runner/` (the model runner, fetched by `build.rs`).

### Files only for you

Put notes, scratch files and test data you want to keep out of git in a `local/` folder at the
top. It is ignored. Ignores that only matter on your own PC go in `.git/info/exclude`, which
is never shared, rather than in `.gitignore`.


## Building

Needs Rust and the Visual Studio C++ build tools. Nothing else: the screens are plain
HTML, CSS and JavaScript.

```
cd src-tauri
cargo test --workspace   # the rules, on temporary folders with made-up data
cargo run                # the app
```

### The installer

Once, install the Tauri build tool:

```
cargo install tauri-cli --version "^2" --locked
```

Then, in `src-tauri`:

```
cargo tauri build
```

The unsigned installer is written to `src-tauri/target/release/bundle/nsis/`. The first run
downloads NSIS, the program that makes it. Installing is per user and needs no administrator
rights. Uninstalling leaves the working folder and its data alone.
