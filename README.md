<div align="center">
  <img src="assets/logo/stillon-task-banner.png" alt="StillOnTask — Still on task? We'll ask." width="720">
  <br><br>

  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-7AA2FF"></a>
  <img alt="Windows 11 x64" src="https://img.shields.io/badge/platform-Windows%2011%20x64-0B0B0E">
  <img alt="Rust 1.94" src="https://img.shields.io/badge/Rust-1.94-0B0B0E">
  <a href="https://github.com/Arudchayan/stillontask/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/Arudchayan/stillontask/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Free and local" src="https://img.shields.io/badge/free%20%C2%B7%20local%20%C2%B7%20no%20account-0B0B0E">

  <h3>Still on task? We'll ask — or roast you.</h3>
</div>

**StillOnTask** is a featherweight, free (MIT), local-first attention monitor for Windows. It sees which app you are using — and, with the StillOnTask Companion extension, the base domain of the active tab in Chrome or Edge — tracks time against rules you write in TOML, and nudges you back with a personality you choose: from a gentle *"still on task?"* to (later) an opt-in, bleeped roast.

**Status: pre-alpha.** The week-0 spikes and slim-alpha runtime are merged: the tray app loads TOML rules, keeps encrypted state, serves the companion pipe with verified multi-client connections, opens the Today window and shows no-activate nudge cards from the built-in copy pack. The end-to-end bridge path has been smoke-tested with the real native host; nothing here is a finished product. Expect rough edges, missing pieces and changes. Windows first; macOS and Linux ports are planned after Windows v1.0.

- **Free and open source (MIT)** — app, native host, companion extension, crates and docs.
- **Local-only by design** — no account, no telemetry, no network client in the app; usage data stays on your PC.
- **No admin, no service, no drivers** — per-user install; no global input hooks, no UI Automation, no screenshots or audio capture.
- **Unsigned builds for now** — no code signing, SHA-256 checksums, manual updates only. See [Security & unsigned builds](#security--unsigned-builds).
- **Rules as TOML** — versioned, strict schema (`schema = 1`).

## Features and status

| Area | Status (pre-alpha) |
|---|---|
| Foreground app tracking — out-of-context Win32 foreground hook + 1 Hz reconcile, UWP child resolution, idle (`GetLastInputInfo`), lock/suspend/session handling | Merged (`sot-platform-windows`, wired into the tray) |
| Tray app + alpha runtime — tray menu (**Open Today**, **Settings…**, **Pause 1h / Resume**, **Nudge me now**, **Stop for today**, **Reload config**, **Open config folder**, **Enable / Disable auto-start**, **Export data…**, **Delete all data…**, **Exit**), left-click opens Today, first-run hint, config reload, DPAPI-sealed engine snapshots, companion pipe ingest, compact translucent notification bars for pre-limit warnings, no-activate nudge cards with a deferral queue | Merged in `crates/stillontask`; unit/integration tests, real-host and real-browser smoke runs pass; clean-VM installer verification still pending |
| TOML config (`schema = 1`) + deterministic rule engine — groups, sites, apps, daily limits, weekdays, quiet hours, escalation/ceiling, nudge triggers, caps, cooldowns, snapshots; editable in the **Settings window** or in `config.toml` | Merged and tested (`sot-core`); Settings window writes canonical TOML (comments not preserved) and reloads live; invalid config falls back to built-in defaults |
| Encrypted store — XChaCha20-Poly1305 AEAD records, random 256-bit key wrapped by Windows DPAPI, atomic writes with backup, key-loss detection and reset | Merged and tested (`sot-store`, DPAPI adapter); the tray saves snapshots under `%LOCALAPPDATA%\StillOnTask\data\` |
| No-activate Win32/GDI nudge card (never steals focus) | Merged (`sot-surface-windows`) and wired into the tray for nudges and "Nudge me now" previews |
| Companion extension — WXT/MV3, Chrome/Edge, permissions `storage`, `tabs`, `nativeMessaging` only; stable pinned extension ID via manifest `key`; reduces the active tab to a base domain locally | Merged, unit-tested, and verified end-to-end in Edge 159 and Chrome for Testing 151 (branded Chrome 159 requires manual unloaded-extension loading; see [`docs/design/11-browser-e2e.md`](docs/design/11-browser-e2e.md)) |
| Native host + bridge — `stillontask-nm.exe`, protocol v1 framing/validation, pinned-origin caller allowlist, per-user named-pipe helpers (`PipeHub` with current-user DACL, peer image/session checks, multi-client ingest, 8-client cap + frame pacing); tray-side pipe server ingesting site observations | Merged and tested (`sot-bridge`, `stillontask-nm`, `crates/stillontask/src/bridge.rs`); two concurrent host connections verified against the real tray; real browser → host → tray verified |
| Opt-in auto-start — `HKCU\...\Run` value `StillOnTask` with `--autostart`, never enabled on its own | Platform library merged; tray menu toggle merged |
| Nudge copy packs - built-in English L0-L2 copy (Quiet, Gentle, Coach) with rendering, rotation and linting | Merged (`sot-copy`); tray nudge cards render from it |
| Today window | Merged (`sot-surface-windows`); wired to tray left-click and **Open Today**, updates each tick while open |
| **Settings window** — dark Win32/GDI config screen: sidebar (Rules · Schedule · General), rule cards with inline target editing, daily-limit steppers, weekday chips, Quiet/Gentle/Coach tone selector, escalation toggle, enable/delete, quiet-hours time steppers, day-reset hour, idle threshold, default tone, Start-with-Windows toggle; Save rewrites `config.toml` and reloads live; unsaved-changes guard | Merged (`sot-surface-windows::settings` + tray wiring); 94 surface tests, live tray smoke verified; ~2.36 MiB private WS with the window open |
| **Notification bars & cards** — smaller translucent card (356 DIP wide, 232/255 alpha, `WS_EX_LAYERED`, still no-activate) and compact 316×64 DIP no-button notice bar; 80% / 5-minute warnings use the notice bar with target-free copy | Merged; no-focus check 29/29 passed at 100% and 125% DPI |
| Plain-JSON export (**Export data…**), **Delete all data…** (store reset, rules kept), meeting-app suppression (Zoom/Teams/Webex/WeCom), config idle threshold, per-monitor DPI | Merged in `crates/stillontask`; covered by unit tests |
| Onboarding wizard, TOML hot reload, CLI, Firefox companion, encrypted export, toast/COM activator, L3/L4 packs | Planned for later alpha/beta milestones |
| Per-user NSIS installer, SHA-256 checksums, CI and release workflows | Scripts and workflows added (`packaging/`, `.github/workflows/`); latest installer-upgrade/uninstall-ownership edits are syntax-reviewed but not NSIS-compiled here, and clean-VM install/upgrade/uninstall verification is still pending |

**Tone ladder:** 0 Quiet · 1 Gentle (default) · 2 Coach · 3 Snarky (18+, opt-in) · 4 Savage (18+, opt-in, bleeped profanity only, animated card, capped). The alpha ships **L0–L2 only**; nothing above Coach exists yet.

## Screenshots

| Rules | Schedule | General |
|---|---|---|
| ![Settings — Rules](assets/screenshots/settings-rules.png) | ![Settings — Schedule](assets/screenshots/settings-schedule.png) | ![Settings — General](assets/screenshots/settings-general.png) |

*The StillOnTask Settings window (`Settings…` in the tray menu). The app mark and banner are rendered in code with [Blood](https://github.com/anomalyco/blood) — scene sources and build steps live in [`assets/logo/`](assets/logo/README.md).*

## Repository layout

| Path | What it is |
|---|---|
| `crates/sot-core` | Pure, OS-agnostic engine: TOML config, targets, rule scheduling, 1 Hz accounting, nudge policy, snapshots. No I/O, no OS calls, no clock, no `unsafe` |
| `crates/sot-store` | Encrypted local state store: AEAD record format, atomic writes, backup/fallback, `KeyWrap` trait |
| `crates/sot-copy` | Built-in English nudge copy for Quiet/Gentle/Coach: render, rotate and lint pure library |
| `crates/sot-bridge` | Native-messaging protocol v1 (framing, validation), per-user pipe name, Windows named-pipe transport |
| `crates/sot-platform-windows` | Win32 adapters: foreground resolution, hook, idle, QUNS/fullscreen state, session/power, single instance, DPAPI, auto-start, own-process metrics |
| `crates/sot-surface-windows` | Win32/GDI surfaces: compact translucent no-activate nudge card / notice bar, Today window and Settings window |
| `crates/stillontask` | The tray app (`stillontask.exe`): tray icon, config/runtime, encrypted snapshots, nudge cards, companion pipe server |
| `crates/stillontask-nm` | Native-messaging host (`stillontask-nm.exe`) launched by the browser |
| `companion/` | StillOnTask Companion — WXT/TypeScript MV3 extension (Chrome/Edge) and host-registration/dev scripts |
| `packaging/` | Release staging script and NSIS installer script — see [`packaging/README.md`](packaging/README.md) |
| `assets/` | Blood-rendered logo assets (`assets/logo/` — PNG sizes, multi-resolution `.ico`, banner, scene sources) and UI screenshots |
| `.github/workflows/` | CI (`ci.yml`) and unsigned release artifacts (`release.yml`) |
| `docs/` | Research, architecture decisions, design docs — start at [`docs/README.md`](docs/README.md) |

## Quick start

### Requirements

- **Windows 11 x64** (Windows 10 22H2 best-effort) to run the tray app.
- **Rust 1.94+** with the MSVC toolchain (`rustup` defaults on Windows).
- **Node.js 24** and npm for the companion (`companion/package.json` requires Node ≥ 20; CI uses 24).
- **NSIS 3** (optional) to compile the installer; `makensis` must be on `PATH`.

### Build and test

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release -p stillontask -p stillontask-nm
```

### Run the tray app

```powershell
.\target\release\stillontask.exe
```

Release builds use the Windows GUI subsystem, so no console window appears. On first run the tray creates a default `%LOCALAPPDATA%\StillOnTask\config.toml` (30 min/day social, 45 min/day YouTube), loads it, opens the per-user companion pipe and starts tracking. **Left-click** the tray icon (or choose **Open Today**) for the Today window: current app/site and each rule's usage, progress and give-ins. Right-click the tray icon for:

- **Open Today** - current activity and today's rule progress (closes with the window; reopens fresh).
- **Settings…** — the config screen: **Rules** (add/edit/delete rules, targets, limits, weekdays, tone, escalation, enable), **Schedule** (quiet hours, day reset, idle threshold), **General** (Start with Windows, default tone, config path, groups). **Save** validates, rewrites `config.toml` canonically (comments are not preserved; hand edits remain until the next GUI save) and reloads the engine live.
- **Pause 1h / Resume** — pauses monitoring and hides any visible card.
- **Nudge me now** — shows a sample Gentle preview card on the real card surface without touching rule state.
- **Stop for today** — ends nudges for the rest of the logical day.
- **Reload config** — re-reads `config.toml` without restarting (an invalid file keeps the previous rules and shows a tray balloon).
- **Open config folder** — opens `%LOCALAPPDATA%\StillOnTask` in Explorer.
- **Enable / Disable auto-start** — opt-in per-user logon entry (`HKCU\...\Run`, off by default).
- **Export data…** — after a plaintext warning, writes the current day's engine snapshot as pretty JSON to `%LOCALAPPDATA%\StillOnTask\export.json` (plaintext; no config, key, URLs or titles).
- **Delete all data…** — after confirmation, resets the encrypted store and today's engine state (new key; `config.toml` rules are kept; `export.json` is not touched).
- **Exit** — saves state and quits.

The tooltip shows the current app and, when a fresh companion observation exists, the active base domain. **80% and 5-minute warnings** appear as a compact translucent notice bar without target names ("A limit is almost up." / "Five minutes left on a limit."). Boundary and check-in nudges appear as compact translucent no-activate Win32/GDI cards (356 DIP wide, ~91% opaque) with **Back to it**, **5 more minutes** (hidden after the two-snooze daily cap) and **Done for today**; nudges deferred by fullscreen, presentation, DND, lock or a running meeting app (Zoom, Teams, Webex, WeCom) are queued for up to five minutes. Higher tone levels (Snarky/Savage) are not implemented yet.

Useful flags (accepted by both debug and release builds):

| Flag | Effect |
|---|---|
| `--log <path>` | Append code-only diagnostic lines to `<path>`: foreground executable, PID, window class, fullscreen and has-title flags, tick/pause/lock state, rule ids and trigger codes for nudges, short error codes. Never domains, URLs, window titles or bridge payloads. Off by default |
| `--benchmark [seconds] --out <json>` | Footprint benchmark (default 15 s, max 86400; default output `stillontask-benchmark.json`): private working set, CPU, handles, startup latency, tick/resolve timings. Runs under its own single-instance tag, so it can run beside the tray; skips config, store, bridge and cards |
| `--autostart` | Accepted and ignored (reserved for the opt-in logon entry) |

**Config and data locations:**

| What | Where |
|---|---|
| Config (plaintext, editable) | `%LOCALAPPDATA%\StillOnTask\config.toml` — created from built-in defaults on first run if missing; never overwritten |
| Encrypted state | `%LOCALAPPDATA%\StillOnTask\data\` — `state.bin` (current engine snapshot), `state.bak` (previous valid generation), `key.blob` (DPAPI-wrapped store key) |
| Manual export (plaintext) | `%LOCALAPPDATA%\StillOnTask\export.json` — only when you choose **Export data…**; delete it manually when done |
| Diagnostic log | Only where you point `--log` |

Snapshots are saved at most every 30 seconds while dirty and on suspend/exit. If the key is missing, unwrapping fails, or the store is corrupt/invalid, the runtime resets the store and starts fresh (logged as `history reset`); data cannot be recovered without the DPAPI key. A transient I/O error reading the store does **not** delete anything: the app runs in memory for that session and tries again on the next start (logged as `store io error`). Idle time, quiet hours and the rule limits come from `config.toml`; the default idle threshold is 60 s. See [PRIVACY.md](PRIVACY.md) for the full data description.

### Companion extension

```powershell
cd companion
npm ci
npm test
npm run typecheck
npm run build
```

`npm run build` outputs the unpacked extension to `companion/.output/chrome-mv3/` and runs the manifest guard (`scripts/check-manifest.mjs`), which fails the build if permissions ever grow beyond `storage`, `tabs` and `nativeMessaging`, if forbidden manifest keys appear, or if the pinned extension key/ID drifts. Load it via `chrome://extensions` or `edge://extensions` → Developer mode → **Load unpacked**.

The companion pins a stable extension ID (`gmhmgdaeinjaaajfejdjidgeclaemmjb`) through a public manifest `key`, so Chrome, Edge and Brave derive the same ID; the native host's compiled allowlist and the installer's native-host manifest use that ID. The private key is not in this repository.

The extension talks to `com.stillontask.host` (`stillontask-nm.exe`). The release installer writes the per-user native-host manifest and the Chrome/Edge/Brave registry keys; for local development, register your build with:

```powershell
.\companion\scripts\install-host.ps1 -HostExe .\target\release\stillontask-nm.exe   # add -WhatIf for a dry run
.\companion\scripts\uninstall-host.ps1                                              # removes it again
```

See [`companion/README.md`](companion/README.md) and [`companion/scripts/install-host.ps1`](companion/scripts/install-host.ps1) for details. A real browser session driving the extension end to end (unpacked build → registered host → tray → Today window) was verified in Edge 159 and Chrome for Testing 151; branded Chrome 159 blocks `--load-extension`, so load it manually via `chrome://extensions` → Load unpacked. See [`docs/design/11-browser-e2e.md`](docs/design/11-browser-e2e.md) for the procedure and evidence.

### Package a release

```powershell
pwsh -File packaging/build-release.ps1                 # stage dist/StillOnTask-<version>-windows-x64/
pwsh -File packaging/build-release.ps1 -Nsis           # also compile the NSIS installer (needs makensis)
pwsh -File packaging/build-release.ps1 -SkipBuild      # reuse existing target/release binaries
pwsh -File packaging/build-release.ps1 -SkipCompanion  # skip npm build and companion zip
```

The script stages the binaries, companion zip, docs and `SHA256SUMS.txt` under `dist/` and prints sizes and SHA-256 hashes. See [`packaging/README.md`](packaging/README.md).

## Configuration example

Copy [`config.example.toml`](config.example.toml) to `%LOCALAPPDATA%\StillOnTask\config.toml` (or use the default file the tray creates on first run) and choose **Reload config**. Parsing is strict: unknown keys and wrong types are rejected, and `schema = 1` is the only supported schema.

```toml
schema = 1

[app]
reset_hour = 4              # logical day rolls over at 04:00 local
idle_threshold_sec = 60     # idle after 60 s without input
level = 1                   # default tone: 0 Quiet, 1 Gentle, 2 Coach

[app.quiet_hours]
start = "22:30"             # may cross midnight; start inclusive, end exclusive
end = "07:00"
max_level = 1               # clamp nudge levels inside the window

[groups.social]
domains = ["x.com", "twitter.com"]

[[rules]]
id = "social-30"
target = { kind = "group", name = "social" }
daily_limit_sec = 1800      # 30 min/day
level = 1                   # Gentle
ceiling = 2                 # may escalate to Coach
escalate_on_reopen = true

[[rules]]
id = "youtube-45-weekdays"
target = { kind = "site", domain = "youtube.com" }
daily_limit_sec = 2700      # 45 min/day
weekdays = ["mon", "tue", "wed", "thu", "fri"]
level = 2                   # Coach
```

Rules target a `group`, a `site` (base domain) or an `app` (executable name), and can be disabled with `enabled = false`. The full commented example is in [`config.example.toml`](config.example.toml).

## Privacy

StillOnTask is built so that your usage data never leaves your PC. In short:

- **Stored:** foreground app names, base domains reported by the companion, aggregate time in seconds, and local rule/nudge state. **Never stored or sent:** full URLs, paths, queries, page titles or content, keystrokes, clipboard, screenshots, audio, camera or raw event logs. Incognito tabs, intranet hosts and IP literals are skipped by the companion.
- **At rest:** usage state is saved as an encrypted engine snapshot in `%LOCALAPPDATA%\StillOnTask\data\` with XChaCha20-Poly1305 under a random 256-bit key wrapped by Windows DPAPI (current user, bound to the app). This protects offline copies and other users; it does not stop same-user malware or an administrator. If the key is lost or the store unreadable, the app resets it and starts fresh.
- **Plaintext by design:** `config.toml` (your rules list tracked sites/apps), the extension's local `ignoredDomains` list, and any `--log` file you request.
- **Companion permissions:** only `storage`, `tabs` and `nativeMessaging`; no host permissions, no content scripts, no network requests. URLs are reduced to a base domain inside the browser before anything is sent.
- **No telemetry.** No analytics, no crash uploads, no remote assets, no advertising; the desktop app has no network client.

Full detail, retention defaults and deletion steps: [`PRIVACY.md`](PRIVACY.md).

## Security & unsigned builds

- **Unsigned for now.** Releases are not code-signed (no Authenticode certificate), so Windows SmartScreen will show *"Windows protected your PC"* with an unknown publisher. Only run a download if it came from the official release page **and** its SHA-256 matches the published checksum. Then click **More info → Run anyway**.
- **Smart App Control may block unsigned builds.** We do not recommend disabling Smart App Control or other Windows security features to run pre-alpha software.
- **No auto-update.** While unsigned, StillOnTask never updates itself or checks for updates. To update, download the new build manually, verify its checksum against `SHA256SUMS.txt` (or the installer's `.sha256` file), and run it. Signed auto-updates are a later milestone, only once code signing exists.
- **Verify checksums:**

  ```powershell
  Get-FileHash .\StillOnTask-0.0.1-windows-x64-setup.exe -Algorithm SHA256
  ```

- **Per-user, no admin.** The installer runs with `RequestExecutionLevel user`, installs under `%LOCALAPPDATA%\Programs\StillOnTask`, and writes only per-user `HKCU` keys and its own files.
- **Threat model honesty.** DPAPI + AEAD raise the cost for other local users, offline copies and casual tampering. They do not protect against same-user malware, administrators, or someone using your unlocked session.

Reporting vulnerabilities and full scope: [`SECURITY.md`](SECURITY.md).

## Development workflow and quality gates

CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml), GitHub Actions pinned by commit SHA) runs on every push to `main` and every pull request:

- **Windows job:** `cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets -- -D warnings`; `cargo test --workspace`; `cargo build --release -p stillontask -p stillontask-nm`; companion `npm ci`, `npm test`, `npm run typecheck`, `npm run build` and `node scripts/check-manifest.mjs`.
- **Portable (Linux) job:** `cargo test -p sot-core -p sot-store -p sot-copy` and `cargo check -p sot-bridge --lib`, keeping the engine, store and protocol layers free of Windows-only code.

A separate workflow ([`.github/workflows/release.yml`](.github/workflows/release.yml), manual dispatch or `v*` tag) runs `packaging/build-release.ps1 -Nsis` and uploads the unsigned artifacts. It does not sign or publish anything.

Quality bar for contributions:

- Tests come with the feature; bug fixes add a regression test.
- Property tests for state machines and fuzz targets for every untrusted parser (TOML config, native-message frames, later packs/imports).
- `sot-core` stays pure — no I/O, no OS calls, no `SystemTime::now()`, injected clocks only, `#![forbid(unsafe_code)]`.
- `unsafe` lives only in platform adapters, and every block carries a `// SAFETY:` comment.
- No dead code, no shipped TODO/FIXME, no speculative abstraction. New dependencies need a reason (small, maintained, licence-compatible).
- Small, reviewable pull requests; commits signed off under the DCO (`git commit -s`), no CLA.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for setup, commit style and the PR checklist.

## Roadmap

| Milestone | Scope |
|---|---|
| **Pre-alpha (now)** | Week-0 spikes and slim-alpha runtime merged (config, encrypted store, rule engine, Settings window, compact translucent nudge cards + notice bars, verified multi-client companion pipe, auto-start toggle, Today window, export/delete data, audit fixes, unsigned installer scripts, CI). Real-browser E2E verified; clean-VM installer verification and parser fuzz targets pending |
| **v0.1 slim alpha** | Tray app + TOML rules + encrypted store + L0–L2 nudges (no-activate card, generic warnings) + monitoring companion for Chrome/Edge + opt-in auto-start + unsigned per-user NSIS installer with SHA-256 checksums |
| **v0.2 public beta** | Snarky (18+, opt-in), L4 Savage (18+, opt-in, bleeped profanity, animated card, capped 1/day and 3/week), richer dashboard, TOML hot reload, CLI, weekly report, Firefox companion, game/preset support, companion store listings |
| **v1.0** | Free strict enforcement (Normal / Stubborn), profiles, themes and custom packs, accessibility and localization groundwork, launch |
| **After Windows v1.0** | macOS port, then Linux port (X11 full; Wayland best-effort via extension + idle) |

Not planned: paid tiers, accounts, cloud sync, mobile apps, kernel/service locks, AI-generated roasts, parental or employee monitoring.

## Documentation

Deep docs live in [`docs/`](docs/README.md):

- [Locked product decisions (ADR 0001)](docs/decisions/0001-product-decisions.md)
- [Plan of record — research synthesis Rev 3](docs/research/00-synthesis.md)
- [Design docs: config & rule engine, nudge delivery, tone guide, browser E2E, security audit](docs/README.md)

## License

[MIT](LICENSE). Free forever — no paid tier, no licence keys, no accounts, no telemetry.
