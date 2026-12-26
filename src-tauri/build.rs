//! Before Tauri's own build step, makes sure the model runner is in `runner/`. It is llama.cpp's
//! server, built here from one release's source without the web page that comes with it, so the
//! installer holds nothing the app does not use. The source is checked against its checksum and
//! everything is kept out of git: the first build downloads and compiles it once.

use std::path::Path;
use std::process::Command;

const RELEASE: &str = "b13689";
const SOURCE_URL: &str = "https://github.com/ggml-org/llama.cpp/archive/refs/tags/b13689.zip";
const SOURCE_SHA256: &str = "182d698fdf7029f1d25e9d68f4a500152a9ed36534905e09b37c7752fceda860";
/// No web page, neither built here nor fetched; no HTTPS, as the app downloads the model itself;
/// and one build of the calculations for each kind of x64 processor.
const SETTINGS: &str = "'-DLLAMA_BUILD_UI=OFF','-DLLAMA_USE_PREBUILT_UI=OFF','-DLLAMA_OPENSSL=OFF',\
    '-DLLAMA_BUILD_TESTS=OFF','-DLLAMA_BUILD_EXAMPLES=OFF','-DLLAMA_BUILD_NUMBER=13689',\
    '-DGGML_NATIVE=OFF','-DGGML_BACKEND_DL=ON','-DGGML_CPU_ALL_VARIANTS=ON','-DGGML_OPENMP=ON'";
/// The server and the libraries it loads.
const KEEP: &str = "'llama-server.exe','llama-server-impl.dll','llama-common.dll','llama.dll','mtmd.dll','ggml.dll','ggml-base.dll','ggml-cpu-*.dll'";

/// The Visual C++ and OpenMP runtimes the server needs. A PC without them cannot start it, so the
/// files are shipped next to it, from the build tools' folder of files meant to be redistributed.
const RUNTIME: [&str; 4] = ["msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll", "vcomp140.dll"];

/// Where Visual Studio, or its build tools, say what they hold.
const VSWHERE: &str = "& \"${env:ProgramFiles(x86)}\\Microsoft Visual Studio\\Installer\\vswhere.exe\" -latest -products *";

fn main() {
    build_runner();
    copy_runtime();
    tauri_build::build()
}

fn copy_runtime() {
    if RUNTIME.iter().all(|file| Path::new("runner").join(file).is_file()) {
        return;
    }
    let files = RUNTIME.map(|file| format!("'{file}'")).join(",");
    let script = format!(
        "$ErrorActionPreference = 'Stop'
         $vs = {VSWHERE} -property installationPath
         {files} | ForEach-Object {{
             $from = Get-ChildItem \"$vs\\VC\\Redist\\MSVC\\*\\x64\\Microsoft.VC*.*\\$_\" | Sort-Object FullName | Select-Object -Last 1
             Copy-Item $from.FullName 'runner' }}"
    );
    run(&script, "Could not copy the Visual C++ runtime. Install the Visual Studio C++ build tools and build again.");
}

fn run(script: &str, failure: &str) {
    // Started from PowerShell 7, Windows PowerShell inherits 7's module folders and no longer
    // finds its own commands. Without the variable it uses its own.
    let status = Command::new("powershell")
        .env_remove("PSModulePath")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .status();
    assert!(matches!(status, Ok(status) if status.success()), "{failure}");
}

fn build_runner() {
    let runner = Path::new("runner");
    let marker = runner.join(format!("release-{RELEASE}-built"));
    println!("cargo:rerun-if-changed=runner/release-{RELEASE}-built");
    if marker.is_file() && runner.join("llama-server.exe").is_file() {
        return;
    }
    // A short folder of its own: the compiler's paths grow long.
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $ProgressPreference = 'SilentlyContinue'
         $work = Join-Path (Get-Location) 'target\\llama'
         if (Test-Path $work) {{ Remove-Item -Recurse -Force $work }}
         New-Item -ItemType Directory $work | Out-Null
         Invoke-WebRequest -Uri '{SOURCE_URL}' -OutFile \"$work\\source.zip\"
         if ((Get-FileHash -Algorithm SHA256 \"$work\\source.zip\").Hash.ToLower() -ne '{SOURCE_SHA256}') {{ throw 'The source download does not match its checksum.' }}
         Expand-Archive -Path \"$work\\source.zip\" -DestinationPath $work
         $source = \"$work\\llama.cpp-{RELEASE}\"
         $cmake = {VSWHERE} -find '**\\cmake.exe' | Select-Object -First 1
         if (-not $cmake) {{ throw 'CMake is missing. Add it to the Visual Studio C++ build tools.' }}
         & $cmake -S $source -B \"$work\\b\" -A x64 @({SETTINGS})
         if ($LASTEXITCODE) {{ throw 'CMake could not set up the build.' }}
         & $cmake --build \"$work\\b\" --config Release --target llama-server --parallel
         if ($LASTEXITCODE) {{ throw 'The model runner did not compile.' }}
         if (Test-Path 'runner') {{ Remove-Item -Recurse -Force 'runner' }}
         New-Item -ItemType Directory 'runner' | Out-Null
         Get-ChildItem \"$work\\b\\bin\\Release\\*\" -Include {KEEP} | Copy-Item -Destination 'runner'
         Copy-Item \"$source\\LICENSE\" 'runner\\LICENSE-llama.cpp'
         Copy-Item \"$source\\licenses\\LICENSE-jsonhpp\" 'runner'
         Set-Content -Path 'runner/release-{RELEASE}-built' -Value '{SOURCE_URL}'
         Remove-Item -Recurse -Force $work"
    );
    run(&script, &format!("Could not build the model runner (llama.cpp {RELEASE}). It needs the internet, and the Visual Studio C++ build tools with CMake."));
}
