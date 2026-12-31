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
  wxt.config.ts              manifest: name, permissions, action, minimum_chrome_version 105
  scripts/check-manifest.mjs post-build manifest guard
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
npm run build          # -> .output/chrome-mv3, then verifies manifest.json
npm run typecheck      # wxt prepare + tsc --noEmit
npm test               # vitest run
npm run zip            # -> .output/stillon-task-companion-0.1.0-chrome.zip
```

Load unpacked: open `chrome://extensions` (or `edge://extensions`), enable
Developer mode, "Load unpacked", select `companion/.output/chrome-mv3`.

Build output (v0.1.0): `manifest.json` (427 B), `background.js` (7.7 kB),
`popup.html` (1.35 kB), `chunks/browser-*.js` (282 kB — the `tldts` Public
Suffix List shared by background and popup), `chunks/popup-*.js` (2.1 kB),
`assets/popup-*.css` (1.6 kB). Total ≈ 295.5 kB unpacked, ≈ 124 kB zipped
(`npm run zip`); the background worker bundle alone is 7.7 kB.

## Native host and dev extension ID

The host name is `com.stillontask.host`. The native host binary is
`crates/stillontask-nm`:

```powershell
cargo build -p stillontask-nm            # target\debug\stillontask-nm.exe
cargo build --release -p stillontask-nm  # target\release\stillontask-nm.exe (≈240 kB, GUI subsystem)
```

### Extension ID placeholder

The extension currently has no pinned store ID. Chromium derives an unpacked
extension's ID from its absolute path, so your dev ID will differ from the
placeholder compiled into the host:

- `crates/stillontask-nm/src/auth.rs` has `ALLOWED_ORIGINS = &[DEV_CHROMIUM_ORIGIN]`
  with placeholder `chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/`
  (32 × `a`). **Replace it with the real Chrome Web Store ID (also used by
  Brave) and Edge Add-ons ID when they are frozen, and pin the same IDs in the
  host manifest(s) and `ALLOWED_FIREFOX_EXTENSIONS` for Firefox.** Never add a
  wildcard.
- For manual testing with an unpacked extension, either:
  1. list your unpacked ID (`chrome://extensions` → the 32-character ID) in the
     host manifest's `allowed_origins`, and launch Chrome from a shell with
     `STILLONTASK_DEV_ORIGIN=chrome-extension://<unpacked-id>/` set — the host
     honours this variable **only in debug builds** (`cfg!(debug_assertions)`)
     and ignores it in release; or
  2. give the extension a stable ID by adding a manifest `key` (the public key
     of the future store item) and allowlist that ID in the host.

### Host manifest (Chromium: Chrome, Edge, Brave, Chromium)

`com.stillontask.host.chromium.json` — for production the installer writes this
under `%LOCALAPPDATA%\Programs\StillOnTask\native-host\` and points the registry
at it. For local development use absolute paths to your build output:

```json
{
  "name": "com.stillontask.host",
  "description": "StillOnTask companion bridge",
  "path": "C:\\Users\\<user>\\AppData\\Local\\Programs\\StillOnTask\\stillontask-nm.exe",
  "type": "stdio",
  "allowed_origins": [
    "chrome-extension://<CHROME_WEB_STORE_ID>/",
    "chrome-extension://<EDGE_ADDONS_ID>/"
  ]
}
```

Dev variant: set `"path"` to `E:\\Repos\\StillOnTask\\target\\debug\\stillontask-nm.exe`
and put your actual unpacked ID in `allowed_origins` (Chrome validates this list
before it even launches the host, so the manifest entry is always required).

Per-user registry value (default `REG_SZ` value = full path to the manifest JSON;
no admin needed):

| Browser  | Key |
| -------- | --- |
| Chrome   | `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host` |
| Edge     | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host` |
| Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\com.stillontask.host` |
| Brave    | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host` (also the Chrome key) |

Example for a dev manifest at `C:\dev\com.stillontask.host.chromium.json`:

```powershell
$key = 'HKCU:\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host'
New-Item -Path $key -Force | Out-Null
Set-Item -LiteralPath $key -Value 'C:\dev\com.stillontask.host.chromium.json'
```

Firefox (not wired yet) uses `argv[1] = <manifest path>`, `argv[2] = <add-on id>`
and a manifest with `allowed_extensions`; the compiled allowlist for it
(`ALLOWED_FIREFOX_EXTENSIONS`) is empty in this spike.

### Host behaviour and debug-only switches

`stillontask-nm.exe` authorises argv against the compiled allowlist (exit 3,
nothing on stdout when refused), connects to `\\.\pipe\StillOnTask.<user SID>`
within 500 ms, writes one `status: app_not_running` frame and exits 0 if the app
is not running, otherwise relays validated frames between stdio and the pipe.
Invalid input produces one `status: host_error` frame and exit 2.

`stillontask-nm.exe` is built as a Windows GUI-subsystem executable so it
never flashes a console window. Its stdio framing works with browser-created
pipes, `cmd.exe` pipelines (`type hello.bin | stillontask-nm.exe ... > out.bin`)
and `Start-Process -RedirectStandardInput/-RedirectStandardOutput`; PowerShell's
own pipeline operator, however, does not wait for GUI-subsystem executables, so
use one of those forms when testing by hand.

Debug builds (`cargo build -p stillontask-nm`) additionally read two variables
that are ignored in release builds (in release the names are not even present
in the binary):

- `STILLONTASK_DEV_ORIGIN` — extra allowed origin / add-on ID for the caller check.
- `STILLONTASK_PIPE_NAME` — alternate pipe name (used by the host integration tests).

## Testing status

- `npm test`: Vitest unit tests for domain filtering, observation building,
  protocol parsing/validation and the connection state machine (fake port, fake
  timers).
- `npm run typecheck`, `npm run build` (including the manifest guard).
- Rust side: `cargo test -p sot-bridge -p stillontask-nm` covers framing,
  protocol validation, real named pipes and the host binary reading real framed
  stdin and writing stdout.
- **Not yet run:** a real browser session driving the extension end to end
  (Chrome/Edge loading the unpacked build, launching the registered native host
  and displaying the popup). That remains the week-0 spike's manual
  verification step.
