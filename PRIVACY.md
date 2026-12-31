# StillOnTask Privacy Policy

**Effective:** 31 December 2026
**Applies to:** the StillOnTask desktop app (`stillontask.exe`), the `stillontask-nm.exe` native-messaging host, and the StillOnTask Companion browser extension.

> **Pre-alpha notice.** StillOnTask is under active development. This policy describes the behaviour the current pre-alpha tree implements and the defaults the alpha is being built to guarantee. Multi-day history rollups, retention enforcement and export are not implemented yet. Anything that would collect, store or transmit more will be documented here and in the release notes before it ships. If the code and this document disagree, the code wins — please report the discrepancy via [SECURITY.md](SECURITY.md).

## The short version

- **Local-only.** No account, no cloud, no telemetry, no analytics, no crash uploads, no advertising.
- **No network client** in the desktop app or companion during the alpha. Updates are manual downloads from the release page in your browser.
- **Only base domains, app names and aggregate time.** Never full URLs, page titles, page content, keystrokes or screenshots.
- **Encrypted at rest** with a per-user key protected by Windows DPAPI. Your config file is plaintext by design (see below).

## What StillOnTask processes and stores

### Desktop app

- **Foreground app:** the executable name (for example `chrome.exe`), plus the process ID, window class and a transient window title held in memory while resolving the foreground window. Titles are never persisted or transmitted. With the companion, the active tab's base domain (for example `x.com`) is matched to rules and shown in the tray tooltip while it is fresh.
- **Usage and rule state:** whole seconds of active use per app, site and rule, attributed to a logical day (default rollover 04:00 local time), together with the local rule state needed to enforce your rules: daily totals and caps, escalation level, snoozes, cooldowns, third-open and reopen tracking, "stop for today", and pending nudge outcomes. This is saved as an encrypted engine snapshot (current logical day) to `data\state.bin`, with the previous valid generation kept as `data\state.bak`. Saves happen at most every 30 seconds while dirty and on suspend/exit.
- **Configuration:** `%LOCALAPPDATA%\StillOnTask\config.toml` — the groups, domains, apps, limits and quiet hours you write. On first run, if the file is missing, the app creates it from built-in default rules (a 30 min/day social rule for x.com/twitter.com and a 45 min/day YouTube rule) and never overwrites an existing file. The tray's Settings window edits the same file; saving from it rewrites `config.toml` in canonical form (rule ids, timestamps and counts are stored; comments are not preserved). See the plaintext caveat below.
- **Encrypted store key:** `%LOCALAPPDATA%\StillOnTask\data\key.blob` holds the random data-encryption key wrapped by Windows DPAPI.
- **Recovery behaviour:** if the key is missing, unwrapping fails, or the stored data is corrupt or invalid, the runtime resets the store files and starts fresh (logged as `history reset`). If an existing store file cannot be read because of a transient I/O error (for example a lock or permission problem), nothing is deleted: the app runs in memory for that session and tries again next start (logged as `store io error`). Unreadable history can be deleted, never recovered, without the DPAPI key.
- **Optional diagnostic log:** only when you pass `--log <path>`. Lines are code-only and contain the foreground executable, process ID, window class, fullscreen and has-title flags, tick/pause/lock/suspend state, rule ids and trigger codes for shown nudges, dismissal latency, and short error codes (config errors log only the label and line/column, never the file text). They never contain domains, URLs, window titles or bridge payloads. The log is plaintext; keep it private.
- **Optional benchmark report:** only when you pass `--benchmark [seconds] --out <json>`. It contains process footprint numbers, timings, the executable path and size, and no app or site usage history; benchmark mode skips config, store, bridge and cards.

### Companion extension

- **What it reads:** the active tab's URL (only inside the browser's service worker, long enough to reduce it to the registrable base domain) and the tab/window flags needed for filtering (incognito, discarded, audible, focused window, http/https).
- **What it sends:** over the browser's native-messaging channel to `stillontask-nm.exe` on the same computer only: a `hello` frame (extension version, protocol version) and observation frames containing the base domain **or** an explicit null reason (`not_focused`, `incognito`, `restricted`, `intranet`, `ignored`, `no_tab`), plus `audible` and `focused` flags. The tray keeps the effective site only while it is fresh (focused browser with a recent observation).
- **What it stores in `storage.local`:** `companionStatus` (connection state, last reported domain/reason, timestamp, optional host version) and, if you use it, `ignoredDomains` (domains or URLs you add, normalised to base domains). Local extension storage only; not synced.

### Native-messaging host and local transport

`stillontask-nm.exe` has no database, no UI and no network code. It checks the browser-supplied caller arguments against its compiled allowlist, validates frames (≤ 16 KiB JSON, strict schema, `hello` first, increasing sequence numbers), and relays them between browser stdio and the per-user named pipe `\\.\pipe\StillOnTask.<user SID>` on the same computer. It does not write payloads to disk or logs. The tray's bridge log lines record connection events and short error codes only.

## What is never collected

- Full URLs, paths, queries or fragments; page content; page titles; favicons; tab or window IDs; cookies; browsing history; form data.
- Keystrokes, clipboard contents, screenshots or screen recordings, microphone or camera input, audio capture.
- Incognito tab domains, intranet hosts, IP literals, `localhost`, single-label hostnames and non-http(s) pages — the companion reports only a reason code for these.
- Accounts, email addresses, contacts, location or device fingerprints. There is no sign-up or login.
- Telemetry, analytics, crash reports or remote assets. The desktop app and companion contain no network client and make no network requests.

## Encryption and storage security

- **Record encryption:** the store uses XChaCha20-Poly1305 (AEAD) with a fresh random 24-byte nonce for every save. The header (`SOTSTATE` + version) is authenticated as associated data; any change to header, nonce, ciphertext or tag fails authentication. There is no plaintext fallback.
- **Key protection:** a random 256-bit data key is generated from the OS CSPRNG on first use and wrapped with Windows DPAPI in current-user scope (`CRYPTPROTECT_UI_FORBIDDEN`, never machine scope), with fixed application entropy (`StillOnTask.Store.v1`) binding it to this app. The wrapped key is stored in `key.blob`; the unwrapped key exists only in process memory and is zeroized on drop.
- **Durability:** saves write a uniquely named temp file, `fsync` it, keep the previous valid primary as `state.bak`, then atomically rename. A corrupt or missing primary falls back to the backup.
- **Location:** `%LOCALAPPDATA%\StillOnTask\data\` (Local, never Roaming).
- **Plaintext config caveat:** `config.toml` is editable plaintext and lists the sites, apps, groups and rules you track (including the built-in default domains if you keep them). It is not encrypted. Anything that can read your user profile can read it. Do not put passwords or secrets in it. The extension's `ignoredDomains` list is also plaintext in the browser's local extension storage. A manual export (`export.json`) is plaintext too — see below.
- **What encryption does not protect against:** same-user malware or any process running as you, administrators/SYSTEM, someone using your unlocked account, keyloggers or screen capture, or data read from process memory while the store is open. A Windows password reset by an administrator, profile corruption, or loss of `key.blob` makes the wrapped key unrecoverable; history then cannot be decrypted and is reset.

## Retention (design defaults)

Retention enforcement is part of the alpha work and is not implemented in the current pre-alpha tree, which keeps only the current logical-day engine snapshot. The design defaults are:

| Data | Default retention |
|---|---|
| Minute-resolution usage buckets | 2 days |
| Hourly rollups | 30 days |
| Daily rollups | 90 days |
| Hard cap for any stored usage data | 365 days |
| Nudge audit records | 30 days |

These are policy defaults, not yet configurable in `schema = 1`.

## Export and deletion

- **Export (tray → Export data…):** after a plaintext warning you can write a pretty-printed JSON document to `%LOCALAPPDATA%\StillOnTask\export.json` with the shape `{ "schema": 1, "exported_at_unix": <unix seconds>, "state": { "version": 1, "engine": <engine snapshot> } }`. It contains the current logical day's decrypted engine snapshot: rule ids, per-rule usage seconds, threshold/cap counters, snooze/cooldown timestamps, open counts and give-in counts. It does not include your config file, the wrapped key, URLs or titles — and **it is plaintext and unencrypted**. Anyone who can read the file can read it; keep it private, never share it, and delete it when done. The app does not delete it automatically unless you uninstall and choose to delete `%LOCALAPPDATA%\StillOnTask`. Encrypted export is a later milestone.
- **Delete history or everything:**
  1. **Tray → Delete all data…** (confirmation required): calls the store reset, replaces the in-memory engine with a fresh one and saves a fresh snapshot, removing `state.bin`, `state.bak` and `key.blob` and creating a new key. `config.toml` rules are kept; `export.json`, if present, is not touched.
  2. Or exit StillOnTask and delete `%LOCALAPPDATA%\StillOnTask\data\` manually (removes `state.bin`, `state.bak` and `key.blob`); `export.json` is a separate file under `%LOCALAPPDATA%\StillOnTask`. Deleting `key.blob` alone makes existing data unreadable; the app detects this on next start and resets the store. Delete `%LOCALAPPDATA%\StillOnTask\config.toml` to remove your rules (a fresh default config is created on the next run unless you remove the app).
  3. Uninstalling through Windows Settings → Apps runs the uninstaller, which asks whether to delete `%LOCALAPPDATA%\StillOnTask` (config, data, export, logs); choose **Yes** to remove it. Running the uninstaller with `/KEEPDATA` keeps the folder without asking; a silent uninstall (`/S`) without `/KEEPDATA` deletes it. The uninstaller also removes the Start Menu shortcut, the `StillOnTask` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, the generated `com.stillontask.host` native-host manifest, and the `com.stillontask.host` registry entries for Chrome, Edge and Brave (only when they point at this installation's manifest). It does not touch any other registry value or application.
- **Companion:** remove or disable the extension in your browser; the browser deletes its `storage.local` data. You can also clear `ignoredDomains` by removing entries or removing the extension.
- **Development host registration:** if you registered the host with `companion/scripts/install-host.ps1`, `uninstall-host.ps1` removes the manifest and only those HKCU keys that point at it.
- **Logs/benchmark files:** delete the paths you passed to `--log` or `--out`; they are not managed by the app.

## Companion permissions

| Permission | Why it is needed |
|---|---|
| `storage` | Keeps the connection status shown in the popup and your local `ignoredDomains` list. |
| `tabs` | Reads the active tab's URL/flags to compute the base domain locally and detect restricted pages. |
| `nativeMessaging` | Talks to `com.stillontask.host` (`stillontask-nm.exe`) on this computer. |

Nothing else is requested: no host permissions, no content scripts, no `history`, `webNavigation`, `cookies`, `idle`, `alarms`, `notifications`, `declarativeNetRequest` or `scripting`. `npm run build` runs `scripts/check-manifest.mjs`, which fails the build if the generated manifest contains anything beyond these three permissions, gains forbidden keys, or loses the pinned extension key/ID. The extension makes no network requests and uses no remote code.

## Telemetry, network and updates

- **No telemetry or tracking.** Nothing is sent to the maintainers or any third party; there is no server to send it to.
- **No update pings.** While builds are unsigned, updates are manual: you download a new build from the GitHub release page in your browser, verify its SHA-256 checksum, and run the installer. The app does not check for updates, and no silent auto-update exists. If a signed updater is added later, this policy will be updated before it ships.
- **No third-party services** are used for hosting, analytics, crash reporting or content. Nudge copy is local and bundled.

## Changes and contact

We hold no data about you, so there is no data-access request to make. Questions about this policy or the code behind it: open an issue at <https://github.com/Arudchayan/stillontask/issues> (do not include personal usage data or secrets). For security or privacy-leak reports, follow [SECURITY.md](SECURITY.md) instead of opening a public issue.

Material changes to this policy will be noted in release notes and reflected in the effective date above. Because the project is MIT-licensed, you can also audit, modify or self-build every component.
