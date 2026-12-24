//! Before Tauri's own build step, makes sure the model runner is in `runner/`. It is llama.cpp's
//! server, pinned to one release and checked against that release's checksum, and kept out of
//! git: the first build downloads it once.

use std::path::Path;
use std::process::Command;

const RELEASE: &str = "b13689";
const ZIP_URL: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b13689/llama-b13689-bin-win-cpu-x64.zip";
const ZIP_SHA256: &str = "31a6fbf02585597785f319d1b2a2a28e23af658fb9e9bd67637d7ce36463ed03";
/// The server and the libraries it loads; the other tools in the release are left out.
const KEEP: &str = "'llama-server.exe','llama-server-impl.dll','llama-common.dll','llama.dll','mtmd.dll','ggml.dll','ggml-base.dll','ggml-cpu-*.dll','libomp.dll','LICENSE*'";

fn main() {
    fetch_runner();
    tauri_build::build()
}

fn fetch_runner() {
    let runner = Path::new("runner");
    let marker = runner.join(format!("release-{RELEASE}"));
    println!("cargo:rerun-if-changed=runner/release-{RELEASE}");
    if marker.is_file() && runner.join("llama-server.exe").is_file() {
        return;
    }
    let zip = Path::new(&std::env::var("OUT_DIR").unwrap()).join(format!("llama-{RELEASE}.zip"));
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
         Invoke-WebRequest -Uri '{ZIP_URL}' -OutFile '{zip}'
         if ((Get-FileHash -Algorithm SHA256 '{zip}').Hash.ToLower() -ne '{ZIP_SHA256}') {{ throw 'The runner download does not match its checksum.' }}
         $unpacked = '{zip}.d'
         if (Test-Path $unpacked) {{ Remove-Item -Recurse -Force $unpacked }}
         Expand-Archive -Path '{zip}' -DestinationPath $unpacked
         if (Test-Path 'runner') {{ Remove-Item -Recurse -Force 'runner' }}
         New-Item -ItemType Directory 'runner' | Out-Null
         Get-ChildItem $unpacked -Recurse -Include {KEEP} | Copy-Item -Destination 'runner'
         Set-Content -Path 'runner/release-{RELEASE}' -Value '{ZIP_URL}'",
        zip = zip.display()
    );
    let status = Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script]).status();
    if !matches!(status, Ok(status) if status.success()) {
        panic!("Could not fetch the model runner (llama.cpp {RELEASE}). Check the internet connection and build again.");
    }
}
