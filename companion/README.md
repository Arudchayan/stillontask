# StillOnTask Companion

Monitoring-only browser extension (WXT + TypeScript, Chrome/Edge MV3) that tells
the StillOnTask desktop app which base domain is active in the focused browser
window. It is the browser end of this path:

```text
companion (MV3 service worker) ──native messaging──▶ stillontask-nm.exe ──named pipe──▶ StillOnTask tray (later)
```

The extension is deliberately small: three permissions, no host permissions, no
content scripts, no network requests, no telemetry.

## Permissions

| Permission        | Why |
| ----------------- | --- |
| `storage`         | Connection status for the popup and the user's ignored-domain list. |
| `tabs`            | Read the active tab's URL/audible/discarded/incognito flags to compute the domain locally. |
| `nativeMessaging` | Talk to `com.stillontask.host` (the `stillontask-nm.exe` native host). |

Nothing else is requested: no `host_permissions`, no `content_scripts`, no
`idle`, `alarms`, `notifications`, `declarativeNetRequest`, `history`,
`webNavigation`, `cookies` or `scripting`. `npm run build` runs
`scripts/check-manifest.mjs`, which fails the build if the generated
`.output/chrome-mv3/manifest.json` contains anything beyond
`storage`/`tabs`/`nativeMessaging` or gains forbidden keys.

## What is sent

One JSON frame stream over the native port (protocol v1, 16 KiB frame cap):

- `hello` once per connection: `{ v: 1, kind: "hello", extension: "companion", version, protocol: 1 }`
- `observation` snapshots: `{ v: 1, kind: "observation", seq, ts_ms, domain, reason, audible, focused }`
  - `domain`: registrable base domain (eTLD+1 via `tldts`, `allowPrivateDomains: false`), http/https only.
  - `reason`: `not_focused | incognito | restricted | intranet | ignored | no_tab` whenever no domain is reported.
  - `audible` is `true` only on a reported domain; null observations always carry `audible: false`.

Never sent: URLs, paths, queries, fragments, page titles, favicons, tab or
window IDs, cookies, history, form data. The URL exists only inside the service
worker long enough to extract the base domain.

Filtering rules, in order:

1. No focused window / window blurred → `not_focused`.
2. `window.incognito || tab.incognito` → `incognito` (private windows are skipped even if the extension is allowed in incognito; their tabs are not even queried).
3. Focused non-normal window or no active tab → `no_tab`.
4. Discarded tab, non-http(s) URL (`chrome://`, `edge://`, `about:`, `file:`, extension pages, PDF viewers), `.pdf` path → `restricted`.
5. IP literals, `localhost`, single-label hosts, `.local`, `.internal`, `.lan`, `.home`, `.corp`, `.home.arpa` → `intranet`.
6. Domain on the ignored list → `ignored`.
7. Otherwise `domain` + `audible`.

Cadence: events (`tabs.onActivated`, `tabs.onUpdated` for url/`status === "complete"`/audible,
`windows.onFocusChanged`, `tabs.onRemoved`, `windows.onRemoved`, `runtime.onStartup`,
`runtime.onInstalled`, ignored-list storage changes) only signal "recompute".
Recomputes are coalesced over 75 ms, identical snapshots are deduped on canonical
JSON, observation frames are capped at 10 per rolling second, and a 15 s heartbeat
resends the current snapshot. `hello` is always the first frame; `seq` starts at 1
per connection and increases by one per frame.

Connection states stored in `storage.local` under `companionStatus`:
`connected`, `app_not_running`, `disconnected` (shown as "Waiting"). On
`status: app_not_running`, `status: host_error` or disconnect the worker keeps
retrying with capped backoff 1 s → 2 s → 5 s → 15 s and never logs. The toolbar
badge shows `!` only while `app_not_running`.

## Storage keys (`storage.local`)

| Key | Shape | Notes |
| --- | --- | --- |
| `companionStatus` | `{ connection, domain, reason, updatedAt, hostVersion? }` | Written by the background worker, read by the popup. |
| `ignoredDomains` | `string[]` | Optional list of base domains, subdomains or URLs; normalised to base domains (`www.youtube.com`, `https://m.youtube.com/` → `youtube.com`). Changes trigger a recompute. |

## Layout

```text
companion/
  wxt.config.ts              manifest: name, permissions, pinned key, action, minimum_chrome_version 105
  scripts/extension-key.mjs  pinned RSA-2048 public key only (goes into manifest `key`)
  scripts/extension-id.mjs   derives/validates the pinned Chromium extension ID
  scripts/check-manifest.mjs post-build manifest guard (+ key/ID and host allowlist drift checks)
  scripts/install-host.ps1   per-user native-host manifest + HKCU registration (-WhatIf/-DryRun)
  scripts/uninstall-host.ps1 selective removal of that registration + manifest (-WhatIf/-DryRun)
  src/companion/
    domain.ts                tldts reduction + intranet/IP/suffix/shape filters + ignored list
    protocol.ts              constants, frame builders, strict host-reply parser, observation validator
    observer.ts              pure snapshot -> observation rules
    status.ts                status types, parsing, popup labels
    connection.ts            native port state machine (hello, debounce, dedupe, heartbeat, rate cap, backoff)
    browser.ts               WebExtension glue: windows/tabs snapshot, storage, badge
  src/entrypoints/background.ts   service worker wiring
  src/entrypoints/popup/          popup UI (status pill, reported domain)
  tests/                     vitest unit tests (domain, observer, protocol, connection)
```

## Develop and build

Requires Node 20+ (built with Node 24 / npm 11).

```powershell
cd companion
npm install            # also runs `wxt prepare`
npm run dev            # WXT dev server with an unpacked Chrome profile
npm run build          # -> .output/chrome-mv3, then verifies manifest.json + pinned key/ID
npm run typecheck      # wxt prepare + tsc --noEmit
npm test               # vitest run
npm run zip            # -> .output/stillon-task-companion-0.1.0-chrome.zip
node scripts/extension-id.mjs   # prints/validates the pinned extension ID
```

Load unpacked: open `chrome://extensions` (or `edge://extensions`,
`brave://extensions`), enable Developer mode, "Load unpacked", select
`companion/.output/chrome-mv3`. The extension card shows the pinned ID below.

Build output (v0.1.0): `manifest.json` (828 B), `background.js` (7.7 kB),
`popup.html` (1.35 kB), `chunks/browser-*.js` (282 kB — the `tldts` Public
Suffix List shared by background and popup), `chunks/popup-*.js` (2.1 kB),
`assets/popup-*.css` (1.6 kB). Total ≈ 296 kB unpacked, ≈ 124 kB zipped
(`npm run zip`); the background worker bundle alone is 7.7 kB.

## Native host and pinned extension ID

The host name is `com.stillontask.host`. The native host binary is
`crates/stillontask-nm`:

```powershell
cargo build -p stillontask-nm            # target\debug\stillontask-nm.exe
cargo build --release -p stillontask-nm  # target\release\stillontask-nm.exe (GUI subsystem)
```

### Pinned extension ID

The extension ID is pinned to **`gmhmgdaeinjaaajfejdjidgeclaemmjb`**
(origin `chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/`).

- `scripts/extension-key.mjs` holds the RSA-2048 public key (SubjectPublicKeyInfo
  DER, base64). `wxt.config.ts` copies it into the manifest `key`, so Chrome,
  Edge and Brave derive this same stable ID for the unpacked build. **Only the
  public key is in the repository; the matching private key is not stored here.**
- `scripts/extension-id.mjs` derives the ID (first 16 bytes of SHA-256 over the
  DER, each nibble mapped to `a`–`p`): no arguments prints and validates the
  pinned ID, `node scripts/extension-id.mjs <base64-key>` derives another key's
  ID, `--check <id>` validates an expected ID.
- `scripts/check-manifest.mjs` (run by `npm run build`) fails if `manifest.key`
  is missing or differs from the pinned key, if the key does not derive the
  pinned ID, or if `crates/stillontask-nm/src/auth.rs` /
  `scripts/install-host.ps1` do not contain the pinned origin.
- `crates/stillontask-nm/src/auth.rs` compiles `ALLOWED_ORIGINS` with exactly
  that origin (`PINNED_CHROMIUM_ORIGIN`). No wildcard or prefix match.
- `ALLOWED_FIREFOX_EXTENSIONS` stays empty: Firefox is not wired yet.

### Install the native host (per user, no admin)

```powershell
# Production layout: expects %LOCALAPPDATA%\Programs\StillOnTask\stillontask-nm.exe
pwsh -File scripts/install-host.ps1

# From a repo build: point at the built host binary
pwsh -File scripts/install-host.ps1 -HostExe E:\Repos\StillOnTask\target\release\stillontask-nm.exe

# Optional custom manifest directory
pwsh -File scripts/install-host.ps1 -HostExe <path> -ManifestDir <dir>

# Dry run (alias -DryRun): writes the manifest to a temp dir (or -ManifestDir),
# prints the registry operations, and does not touch the registry
pwsh -File scripts/install-host.ps1 -WhatIf
```

`install-host.ps1` writes
`%LOCALAPPDATA%\StillOnTask\native-host\com.stillontask.host.json` (or the same
file name under `-ManifestDir`):

```json
{
  "name": "com.stillontask.host",
  "description": "StillOnTask companion bridge",
  "path": "C:\\Users\\<user>\\AppData\\Local\\Programs\\StillOnTask\\stillontask-nm.exe",
  "type": "stdio",
  "allowed_origins": [
    "chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/"
  ]
}
```

and registers that manifest path as the default value under HKCU (no admin):

| Browser | Key |
| ------- | --- |
| Chrome  | `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host` |
| Edge    | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host` |
| Brave   | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host` |

Uninstall (pass `-ManifestDir` if install used a custom one):

```powershell
pwsh -File scripts/uninstall-host.ps1 [-ManifestDir <dir>] [-DryRun]
```

`uninstall-host.ps1` removes only those keys whose default value equals that
manifest path (keys pointing elsewhere are left untouched) and then deletes the
manifest file. It does not delete `stillontask-nm.exe` or anything else.
Chromium's optional `HKCU\Software\Chromium\NativeMessagingHosts\com.stillontask.host`
key is not written by the script.

Firefox (not wired yet) would use `argv[1] = <manifest path>`,
`argv[2] = <add-on id>` and a manifest with `allowed_extensions`; the scripts do
not write Firefox keys or manifests.

### Host behaviour and debug-only switches

`stillontask-nm.exe` authorises argv against the compiled allowlist (exit 3,
nothing on stdout when refused), connects to `\\.\pipe\StillOnTask.<user SID>`
within 500 ms and verifies the pipe server (image base name `stillontask.exe`,
same Windows session). If the app is not running, it writes one
`status: app_not_running` frame and exits 0; a server that fails verification
(or any other connect failure) yields one `status: host_error` frame and exit 0.
Otherwise it relays validated frames between stdio and the pipe. Invalid input
produces one `status: host_error` frame and exit 2.

`stillontask-nm.exe` is built as a Windows GUI-subsystem executable so it never
flashes a console window. Its stdio framing works with browser-created pipes,
`cmd.exe` pipelines (`type hello.bin | stillontask-nm.exe ... > out.bin`) and
`Start-Process -RedirectStandardInput/-RedirectStandardOutput`; PowerShell's own
pipeline operator, however, does not wait for GUI-subsystem executables, so use
one of those forms when testing by hand.

Debug builds (`cargo build -p stillontask-nm`) additionally read three variables
that are ignored in release builds (in release the names are not even present in
the binary):

- `STILLONTASK_DEV_ORIGIN` — extra allowed origin / add-on ID for the caller check.
- `STILLONTASK_PIPE_NAME` — alternate pipe name (used by the host integration tests).
- `STILLONTASK_ALLOW_TEST_SERVER` — semicolon-separated extra server image base
  names accepted by server verification (the host integration tests list the
  test binary here; release builds accept only `stillontask.exe`).

### Pipe security (`crates/sot-bridge`)

- Pipe name: `\\.\pipe\StillOnTask.<current user SID>` (`pipe_name_for`).
- Every instance is created with an explicit current-user-only DACL from SDDL
  `D:P(A;;GA;;;<current user SID>)` (`ConvertStringSecurityDescriptorToSecurityDescriptorW`
  + `SECURITY_ATTRIBUTES`) and with `PIPE_REJECT_REMOTE_CLIENTS`.
- `FILE_FLAG_FIRST_PIPE_INSTANCE` is set on the first instance only. If the name
  already exists, bind fails closed with `PipeError::AlreadyExists` and is never
  retried without the flag.
- `PipeHub` (multi-client): after each connection is accepted it immediately
  creates the next listening instance without the first-instance flag, so several
  extension hosts (one per browser profile) can stay connected concurrently. `hub.accept()` blocks per connection, verifies
  the client and returns a `VerifiedClient`; mismatches close the connection,
  return `PipeError::PeerRejected`, and the hub keeps serving. `hub.stop()` (also
  called by `Drop`) cancels a blocked accept and releases the pipe name.
- Server-side client verification (`PipeHub::accept`, default `PeerPolicy`):
  `GetNamedPipeClientProcessId` → `ProcessIdToSessionId` (same session) →
  `QueryFullProcessImageNameW` base name equals `stillontask-nm.exe`
  (case-insensitive).
- Host-side server verification (`PipeClient::connect_verified`, used by
  `stillontask-nm`): `GetNamedPipeServerProcessId` → same session → image base
  name equals `stillontask.exe`. `PipeClient::connect` and
  `PipeServer::bind`/`accept` remain for tests and compatibility but do not
  verify the peer.
- Limits: the image-name/session check is defence in depth, not authentication.
  A same-user process can copy or rename an allowed executable (and the pipe
  name is predictable from the SID). The per-user DACL, the first-instance
  fail-closed rule, `PIPE_REJECT_REMOTE_CLIENTS` and (later) Authenticode signing
  are the primary boundaries. Same-user malware and administrators are out of
  scope; there is no publisher/signature check yet.
- In-process DACL readback is tested (`GetSecurityInfo` →
  `ConvertSecurityDescriptorToStringSecurityDescriptorW` shows a single ACE for
  the current user).

## Testing status

- `npm test`: Vitest unit tests for domain filtering, observation building,
  protocol parsing/validation and the connection state machine (fake port, fake
  timers).
- `npm run typecheck`, `npm run build` (including the manifest guard:
  permissions, forbidden keys, pinned `key`/ID and host-allowlist origin).
- `node scripts/extension-id.mjs` prints/validates the pinned ID.
- Installer/uninstaller scripts: exercised with `-DryRun`/`-WhatIf` only (manifest
  JSON plus printed registry operations, no registry writes).
- Rust side: `cargo test -p sot-bridge -p stillontask-nm` covers framing,
  protocol validation, real named pipes, the multi-client hub (two concurrent
  clients, wrong-image client rejected, squatting fails closed, stop unblocks
  accept), client-side server-image verification, the DACL readback, and the host
  binary reading real framed stdin and writing stdout (including rejection of an
  untrusted server image).
- Real browser end-to-end (31 Dec 2026, see
  `docs/design/11-browser-e2e.md`): Microsoft Edge 159 (stable) and Chrome for
  Testing 151 loaded the unpacked build with the pinned ID, launched the
  registered `stillontask-nm.exe`, got `hello_ack` from the tray bridge
  (`bridge: client connected` / `bridge: disconnected`), reported
  `alpha.test` → `beta.test` → `gamma.test` → `beta.test` across navigation
  and tab switches, rendered the popup (`Connected`, `beta.test`), and showed
  `msedge.exe · beta.test` / `chrome.exe · beta.test` in the tray Today
  window. Branded Google Chrome 159 ignores `--load-extension` (blocked since
  Chrome 137/142); there use `chrome://extensions` → **Load unpacked**.
