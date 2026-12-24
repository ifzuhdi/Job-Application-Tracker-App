# Job-Application-Tracker-App
Every job need refined resume. Just so you don't forget which resume you use for specific job offer, and when you apply it, this app serves as tools to track those. Not magic to land a job. Nothing new too. You can do it in excel, but you can use this for better experience. 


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
