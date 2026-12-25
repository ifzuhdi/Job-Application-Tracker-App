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

# Libraries whose download holds no license file. Their text is kept in scripts/licenses,
# copied from the library's own repository.
$kept = @{
    'alloc-stdlib' = 'alloc-stdlib.txt'
    'selectors' = 'selectors.txt'
    'webview2-com' = 'webview2-com.txt'
    'webview2-com-macros' = 'webview2-com.txt'
    'webview2-com-sys' = 'webview2-com.txt'
}
foreach ($package in ($meta.packages | Sort-Object { $_.name }, { $_.version })) {
    $key = "$($package.name) $($package.version)"
    if (-not $package.source -or $shipped -notcontains $key) { continue }
    $rows.Add("| $($package.name) | $($package.version) | $($package.license) | $($package.repository) |")
    $folder = Split-Path $package.manifest_path
    $files = @(Get-ChildItem $folder -File | Where-Object { $_.Name -match '^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)' } | Sort-Object Name)
    if (-not $files -and $kept.ContainsKey($package.name)) { $files = @(Get-Item (Join-Path $PSScriptRoot "licenses/$($kept[$package.name])")) }
    if (-not $files) { throw "No license text for $key. Add it to scripts/licenses and to the list in this script." }
    $files | ForEach-Object {
        $text = ([IO.File]::ReadAllText($_.FullName) -replace "`r", '').Trim()
        if (-not $texts.Contains($text)) { $texts[$text] = New-Object Collections.Generic.List[string] }
        $texts[$text].Add($key)
    }
}

$llama = @'
MIT License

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
| The app | The program built from this repository, with the Rust libraries listed below | The app's own code under the MIT License, in `LICENSE` |
| Rust standard library | Built into the app | MIT or Apache-2.0, used under Apache-2.0; its text is under "License texts" below |
| Installer | NSIS, with the helper Tauri adds to it | zlib license, the compression under NSIS's exception; helper MIT or Apache-2.0 |
| `runner/` | llama.cpp's `llama-server` and its libraries, built from the source of release b13689 without the web page that comes with it | MIT; what is inside is listed below |
| `runner/msvcp140.dll`, `runner/vcruntime140*.dll`, `runner/vcomp140.dll` | Microsoft Visual C++ and OpenMP runtimes, unchanged | Microsoft's terms for redistributable files of Visual Studio |
| WebView2 Runtime installer | Microsoft's page renderer, set up only on a PC that lacks it; Microsoft's own offline installer, unchanged | Microsoft Edge WebView2 Runtime license terms; Microsoft provides it for apps to ship |
| WebView2 loader | Microsoft's small library inside the app that finds WebView2 | BSD-3-Clause, below |

Not in the installer:

- **The reading model**, Qwen3-4B (GGUF, Q4_K_M) by the Qwen team, Apache-2.0. The app
  downloads it from Hugging Face only when you ask it to.
- **Fonts.** The app uses the Windows system font and ships none.

The app icon was made for this project. The line icons in the screens are drawn in the style
of Lucide, under the ISC License:

```text
ISC License

Copyright (c) Lucide Contributors

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
```

## WebView2 loader

```text
Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

   * Redistributions of source code must retain the above copyright notice,
     this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above copyright notice,
     this list of conditions and the following disclaimer in the documentation
     and/or other materials provided with the distribution.
   * The name of Microsoft Corporation, or the names of its contributors may
     not be used to endorse or promote products derived from this software
     without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR CONTRIBUTORS BE LIABLE
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY,
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

## Inside the model runner

llama.cpp's server is built with these, under the licenses named:

| Library | Copyright | License |
| --- | --- | --- |
| llama.cpp and ggml | Copyright (c) 2023-2026 The ggml authors | MIT |
| cpp-httplib | Copyright (c) 2017 yhirose | MIT |
| JSON for Modern C++ | Copyright (c) 2013-2025 Niels Lohmann | MIT |
| Wuffs | Copyright 2023 The Wuffs Authors | MIT or Apache-2.0, used under MIT |
| miniaudio | David Reid | Public domain or MIT-0 |
| subprocess.h | Sheredom | Public domain |
| sha1.c, sha256.c, rotate-bits.h | Steve Reid, Jeff Garzik and others | Public domain and MIT |
| llamafile's matrix routines (in ggml) | Copyright 2024 Mozilla Foundation | MIT |
| YaRN (in ggml) | Copyright (c) 2023 Jeffrey Quesnelle and Bowen Peng | MIT |
| xxHash | Copyright (C) 2012-2023 Yann Collet | BSD-2-Clause, below |

The MIT License, which applies to each library above marked MIT with its own copyright line:

```text
'@)
$out.Add($llama)
$out.Add(@'
```

xxHash:

```text
xxHash Library
Copyright (C) 2012-2023 Yann Collet

BSD 2-Clause License (https://www.opensource.org/licenses/bsd-license.php)

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
     notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
     copyright notice, this list of conditions and the following disclaimer
     in the documentation and/or other materials provided with the
     distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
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
