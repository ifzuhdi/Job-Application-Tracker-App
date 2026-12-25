# Releasing

## Build the installer here

```
powershell -ExecutionPolicy Bypass -File scripts\build-release.ps1
```

It runs the tests, builds the installer and prints its path and SHA-256. Versions of Rust, the
libraries, the Tauri tool and the model runner are fixed, so the same commit gives the same
program. The installer file itself differs from build to build, because it holds build times.

## Publish a release

1. Set the version in `src-tauri/tauri.conf.json` and `src-tauri/Cargo.toml`, and move the
   changelog's "Unreleased" notes under it. Merge that to `main`.
2. Tag the commit `v<version>` and push the tag. The **Release** workflow tests, builds and
   attaches the installer to a new GitHub Release.

To try the build without releasing, run the **Release** workflow by hand from the Actions tab.

## Code signing

The installer is not signed, so Windows SmartScreen warns before running it. Signing needs:

| What | Detail |
| --- | --- |
| A certificate tied to a verified identity | Azure Trusted Signing (about 10 USD a month, where it is offered) or a code-signing certificate from a certificate authority (about 100 to 400 USD a year; the key sits on a token or cloud service) |
| Free for open source | SignPath Foundation signs some open-source projects, after an application |
| Where it plugs in | `bundle.windows.signCommand` in `src-tauri/tauri.conf.json`, with the secrets stored as GitHub Actions secrets used by the Release workflow |

Prices and offers change; check them before choosing. A new certificate may still warn until
it has built up reputation.
