# Packaging StillOnTask (Windows, unsigned)

This folder builds the **unsigned** Windows release bundle and, optionally, the per-user NSIS installer.
Nothing here code-signs anything; every release ships with SHA-256 checksums and manual updates.

| File | Purpose |
|---|---|
| `build-release.ps1` | PowerShell 7 script: builds release binaries + companion, stages `dist/StillOnTask-<version>-windows-x64/`, writes `SHA256SUMS.txt`, optionally compiles the NSIS installer |
| `windows/stillon-task.nsi` | NSIS 3 (Unicode, Modern UI 2) per-user installer/uninstaller script |

## Prerequisites

- Windows with PowerShell 7 (`pwsh`)
- Rust 1.94+ (MSVC toolchain) and Node.js 24 + npm
- NSIS 3 (`makensis` on `PATH`) — only needed for `-Nsis` / the installer

## Build a release bundle

From the repository root:

```powershell
pwsh -File packaging/build-release.ps1
```

| Parameter | Effect |
|---|---|
| `-Version <string>` | Version label used in artifact names and the installer. Defaults to the Cargo workspace version (`0.0.1`), falling back to `yyyy.MM.dd`. Allowed characters: letters, digits, `.`, `+`, `-` |
| `-SkipBuild` | Reuse existing `target\release\stillontask.exe` and `stillontask-nm.exe` instead of running `cargo build --release -p stillontask -p stillontask-nm` |
| `-SkipCompanion` | Skip `npm ci` / `npm run build` in `companion\` and leave the companion zip out of the staging folder |
| `-Nsis` | Compile `windows\stillon-task.nsi` into the installer when `makensis` is available; if it is not on `PATH`, print the manual command and exit successfully |

What it does:

1. Runs `cargo build --release -p stillontask -p stillontask-nm` (unless `-SkipBuild`).
2. Runs `npm ci` and `npm run build` in `companion\` (unless `-SkipCompanion`), which also runs the manifest guard `companion/scripts/check-manifest.mjs`.
3. Recreates only `dist\StillOnTask-<version>-windows-x64\` (the script refuses any staging path outside `dist\`) and copies into it:
   - `stillontask.exe`, `stillontask-nm.exe`
   - `StillOnTask-Companion-<version>-chrome.zip` (contents of `companion/.output/chrome-mv3`, manifest at zip root)
   - `config.example.toml`, `README.md`, `PRIVACY.md`, `SECURITY.md`, `LICENSE`
4. Writes `SHA256SUMS.txt` in the staging folder (`<lowercase sha256>  <filename>` per line) and prints every file's size and SHA-256.
5. With `-Nsis`, runs `makensis` with absolute paths and version defines and writes `dist\StillOnTask-<version>-windows-x64-setup.exe` plus `StillOnTask-<version>-windows-x64-setup.exe.sha256`.

Manual NSIS compile (equivalent to what the script runs):

```powershell
makensis /DVERSION=0.0.1 `
  "/DSOURCE_DIR=$PWD\dist\StillOnTask-0.0.1-windows-x64" `
  "/DOUT_FILE=$PWD\dist\StillOnTask-0.0.1-windows-x64-setup.exe" `
  packaging\windows\stillon-task.nsi
```

`SOURCE_DIR` must contain `stillontask.exe`, `stillontask-nm.exe`, `LICENSE` and `README.md`; `config.example.toml` is included in the installer only when present at compile time.

## Installer behaviour (`windows/stillon-task.nsi`)

- **Per user, no admin:** `RequestExecutionLevel user`; default install directory `%LOCALAPPDATA%\Programs\StillOnTask` (user can change it on the directory page). Reinstalls reuse the remembered location from `HKCU\Software\StillOnTask`.
- **Installs:** `stillontask.exe`, `stillontask-nm.exe`, `LICENSE`, `README.md`, `config.example.toml` (if staged), `uninstall.exe`, and a Start Menu shortcut **StillOnTask** for the current user.
- **Uninstall entry:** `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\StillOnTask` (shown in Windows Settings → Apps). Per-user, so it appears only for the installing account.
- **Native-messaging host:** writes `%LOCALAPPDATA%\Programs\StillOnTask\native-host\com.stillontask.host.chromium.json` pointing at `stillontask-nm.exe`, and sets the default value of these three keys to that manifest path:
  - `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host`
  - `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host`
  - `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host`

  Only the `com.stillontask.host` subkey is created or removed; no other host or application is touched.

  **Pinned extension ID:** `EXTENSION_ID` defaults to `gmhmgdaeinjaaajfejdjidgeclaemmjb`, the ID derived from the companion's public manifest key (`companion/scripts/extension-key.mjs`, checked by `companion/scripts/check-manifest.mjs`) and compiled into `stillontask-nm.exe` (`PINNED_CHROMIUM_ORIGIN` in `crates/stillontask-nm/src/auth.rs`). Chrome, Edge and Brave all derive this same ID, so the shared manifest lists one origin. If the pinned key is ever rotated, update the extension key, `auth.rs` and this script together (or pass `/DEXTENSION_ID=...` to `makensis`). The debug-only `STILLONTASK_DEV_ORIGIN` override is for non-pinned development builds; see `companion/README.md`.

  For local development without installing, `companion/scripts/install-host.ps1` registers a per-user manifest under `%LOCALAPPDATA%\StillOnTask\native-host` (with `-WhatIf` for a dry run), and `uninstall-host.ps1` removes it and only the keys pointing at it.

- **Uninstaller:**
  - asks a running tray app to close (`WM_CLOSE`, never a forced kill) so its files can be removed; uninstall is never blocked;
  - removes the Start Menu shortcut, the installed files, the generated native-host manifest and its `native-host` folder, then `$INSTDIR` if empty;
  - removes `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\StillOnTask`, the three `com.stillontask.host` native-host keys, the Add/Remove Programs entry and `HKCU\Software\StillOnTask`;
  - **data:** prompts whether to delete `%LOCALAPPDATA%\StillOnTask` (config, data, logs) with **Yes** as the default button;
    - `/KEEPDATA` keeps the folder silently (no prompt);
    - silent uninstall (`/S`) without `/KEEPDATA` deletes the folder;
    - interactive uninstall without `/KEEPDATA` asks first.

  It never touches other applications' registry keys or files.

Example silent uninstall that keeps your data:

```powershell
& "$env:LOCALAPPDATA\Programs\StillOnTask\uninstall.exe" /S /KEEPDATA
```

## Verifying checksums

The installer and binaries are unsigned. After downloading, compare the SHA-256 hash with `SHA256SUMS.txt` (staging folder) or the `.sha256` file (installer):

```powershell
Get-FileHash .\StillOnTask-0.0.1-windows-x64-setup.exe -Algorithm SHA256
Get-Content .\StillOnTask-0.0.1-windows-x64-setup.exe.sha256
```

`SHA256SUMS.txt` uses the `sha256sum` format (`<hash>  <filename>`), so from inside the staging folder:

```sh
sha256sum -c SHA256SUMS.txt
```

## Unsigned builds and SmartScreen

- There is no Authenticode certificate and no code signature. Windows SmartScreen will show **"Windows protected your PC"** with an unknown publisher. If — and only if — you downloaded from the official release page and the SHA-256 matches, click **More info → Run anyway**.
- Smart App Control may block unsigned builds outright. Do not disable Smart App Control or other Windows security features to run pre-alpha software.
- **No auto-update and no update check.** Updates are manual: download the new bundle, verify its checksum, run the installer (your config and data under `%LOCALAPPDATA%\StillOnTask` are kept across upgrades). Never auto-update an unsigned binary.
- The installer says "unsigned build" in its branding and writes no "signed" or "verified publisher" claims. Keep it that way until an Authenticode identity actually exists.

## Release workflow

`.github/workflows/release.yml` runs on manual dispatch (`workflow_dispatch`, optional `version` input) or on `v*` tags. It installs Rust and Node 24 on `windows-latest`, runs `packaging/build-release.ps1 -Nsis`, and uploads `dist/**` as the `StillOnTask-unsigned-windows-x64` artifact (14-day retention). It does **not** sign artifacts and does **not** create or publish a GitHub Release — publishing, release notes and checksum posting remain manual steps.
