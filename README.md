# Job Application Tracker

A small Windows app for people who are looking for a job and want to keep track of it: what you
applied for, when, where each application stands, and exactly which files you sent. Everything
stays on your PC. There is no account and no server.

![The overview: applications this week, a calendar of the days you applied and where applications end up](assets/screenshots/overview.png)

![A job: its status, the posting's text and the files in its folder](assets/screenshots/job.png)

![A new application filled in from a job link](assets/screenshots/new-application.png)

*The screenshots show made-up jobs.*

## Features

- **Fill in from a job link.** Paste the address of a posting and check the fields.
- **One folder per job**, holding the files of that application.
- **Templates.** Keep your résumés, cover letters and certificates once and tick the ones a job needs.
- **Overview** of your week, where applications end up and how long answers take.
- **CSV export**, search, filters, backups, light and dark.
- **Works offline.** Only reading a link and downloading the optional model use the internet.

## Requirements

Windows 10 or 11, 64-bit. Tested on Windows 11. Nothing else needs to be installed, and
setup needs no internet: the installer carries everything, including Microsoft's WebView2 for a PC
that lacks it.

## Install

1. Download the `-setup.exe` from [Releases](https://github.com/ifzuhdi/Job-Application-Tracker-App/releases).
2. Run it. It installs for your user only and needs no administrator rights. The installer is
   not signed, so Windows SmartScreen warns first: choose **More info**, then **Run anyway**.
3. Open **Job Application Tracker** from the Start menu.

**Update:** close the app, download the newer `-setup.exe` and run it. Your records and job
folders stay.

**Remove:** in Windows **Settings** > **Apps** > **Installed apps**, uninstall **Job Application
Tracker**. Your working folder and everything in it stay.

## How to use it

On first use a short tutorial walks you through these steps. You can skip it, and show it again
from **Settings**.

1. **Choose a working folder** on first start. The app makes three folders in it:
   `Tracker Data` (records and backups), `Job` (one folder per job) and `Templates`.
2. **Add your templates** in **Settings**: résumés, cover letters, certificates.
3. **Press New.** Paste the posting's link and press **Fill in**, or type the fields yourself.
   The job title and company are required, because the job's folder is named after them.
4. **Check the fields**, tick the templates you are sending and add other files if you like.
5. **Press Save.** The job gets its folder, with copies of your files.
6. **Set the status** on the job's page as answers arrive.

## Your data

Your records and job folders are in the working folder you choose; the app suggests
`Documents\Applications`. Its own settings are in `%APPDATA%`,
and the reading model, if you download it, in `%LOCALAPPDATA%`.

The app has no account and no server. It uses the internet to read a posting link you give it,
which that website sees like a visit from a browser, and to download the model from Hugging Face
when you ask for it. More in [SECURITY.md](SECURITY.md).

## Help

Ask in [Issues](https://github.com/ifzuhdi/Job-Application-Tracker-App/issues). They are public,
so leave out real job data and documents.

## The optional reading model

To sort a posting's text into company profile, tasks and qualifications, the app can download a
model (Qwen3-4B, about 2.5 GB) and run it on your PC with llama.cpp's server, which comes with the
app. It asks first, shows the progress, and everything else works without it. Licenses of the
model, the runner and every library are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## For developers

The screens are plain HTML, CSS and JavaScript in `src/`, with no build step. The app is Rust
(Tauri) in `src-tauri/`: the records and job folders in `store/`, reading a posting in `reading/`.

You need [Rust](https://rustup.rs) (the version in `src-tauri/rust-toolchain.toml` is picked up
by itself) and the Visual Studio C++ build tools with their CMake tools. The first build downloads
llama.cpp's source and compiles the model runner from it, which takes several minutes.

```powershell
cd src-tauri
cargo test --workspace   # the rules, on temporary folders with made-up data
cargo run                # the app
```

Build the installer from the repository's root:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
```

It runs the tests and writes the installer to `src-tauri/target/release/bundle/nsis/`. The first
run downloads the Tauri build tool and NSIS. A version tag (`v1.2.3`) builds the same installer
on GitHub and attaches it to a release.

Before your first commit, turn on the hooks with `git config core.hooksPath .githooks`; see
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

The app's own code is under the [MIT License](LICENSE). What it is built with keeps its own license,
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
