# Writes THIRD_PARTY_NOTICES.md from the Rust libraries built into the Windows app.
# Run from the repository root after a build:  powershell -File scripts\notices.ps1
$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
$manifest = 'src-tauri/Cargo.toml'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$utf8 = New-Object Text.UTF8Encoding($false)

$shipped = cargo tree --manifest-path $manifest --workspace -e normal --target $target --prefix none --format '{p}' |
    Where-Object { $_ } | ForEach-Object { $p = $_ -split ' '; "$($p[0]) $($p[1].TrimStart('v'))" } | Sort-Object -Unique
$json = (cargo metadata --manifest-path $manifest --format-version 1 --filter-platform $target) -join "`n"
Add-Type -AssemblyName System.Web.Extensions
$reader = New-Object Web.Script.Serialization.JavaScriptSerializer
$reader.MaxJsonLength = [int]::MaxValue
$meta = $reader.DeserializeObject($json)

$rows = New-Object Collections.Generic.List[string]
$texts = [ordered]@{}
foreach ($package in ($meta.packages | Sort-Object { $_.name }, { $_.version })) {
    $key = "$($package.name) $($package.version)"
    if (-not $package.source -or $shipped -notcontains $key) { continue }
    $rows.Add("| $($package.name) | $($package.version) | $($package.license) | $($package.repository) |")
    $folder = Split-Path $package.manifest_path
    Get-ChildItem $folder -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)' } | Sort-Object Name | ForEach-Object {
        $text = ([IO.File]::ReadAllText($_.FullName) -replace "`r", '').Trim()
        if (-not $texts.Contains($text)) { $texts[$text] = New-Object Collections.Generic.List[string] }
        $texts[$text].Add($key)
    }
}

$llama = @'
MIT License

Copyright (c) 2023-2026 The ggml authors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
'@ -replace "`r", ''

$out = New-Object Collections.Generic.List[string]
$out.Add(@'
# Third-party notices

The app is built with the work of others. This file is written by `scripts/notices.ps1`;
change that script, not this file.

## What the installer holds

| Part | What it is | License |
| --- | --- | --- |
| The app | The program built from this repository, with the Rust libraries listed below | MIT (see `LICENSE`) |
| `runner/` | llama.cpp's `llama-server` and its libraries, release b13689, unchanged | MIT |
| `runner/libomp.dll` | LLVM OpenMP runtime, from the same download | Apache-2.0 with LLVM exceptions; its text is in `runner/LICENSE-LLVM-OpenMP` |

Not in the installer:

- **The reading model**, Qwen3-4B (GGUF, Q4_K_M) by the Qwen team, Apache-2.0. The app
  downloads it from Hugging Face only when you ask it to.
- **WebView2**, Microsoft's page renderer. It is part of Windows 11; on an older Windows the
  installer fetches it from Microsoft.
- **Fonts.** The app uses the Windows system font and ships none.

The app icon was made for this project. The line icons in the screens are drawn in the style
of Lucide (ISC License, Copyright (c) Lucide Contributors).

## llama.cpp

llama.cpp also builds in smaller libraries under their own permissive licenses; see
https://github.com/ggml-org/llama.cpp/tree/b13689/licenses

```text
'@)
$out.Add($llama)
$out.Add(@'
```

## Rust libraries

Libraries under MPL-2.0 are used unchanged; their source is at the address shown.

| Library | Version | License | Source |
| --- | --- | --- | --- |
'@)
$out.AddRange($rows)
$out.Add("`n## License texts")
foreach ($text in $texts.Keys) {
    $out.Add("`n### " + (($texts[$text] | Sort-Object -Unique) -join ', ') + "`n`n``````text`n$text`n``````")
}
[IO.File]::WriteAllText("$PWD/THIRD_PARTY_NOTICES.md", (($out -join "`n") -replace "`r", '') + "`n", $utf8)
"$($rows.Count) libraries, $($texts.Count) license texts"
