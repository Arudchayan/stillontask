# 06 — Overstay → StillOnTask Companion: Integration Audit & Design

**Date:** 31 December 2026 · **Status:** Implementation-ready design (wave 2) · **Inputs:** [00-synthesis](../research/00-synthesis.md), [02-detection](../research/02-windows-detection-footprint.md), [03-security](../research/03-security-privacy-antitamper.md), and `E:\Repos\FocusTime` (Overstay v0.2.1, commit `3228445`). Browser facts re-verified against vendor docs on 31 Dec 2026.

---

## 0. Recommendations at a glance

1. **One dual-purpose extension, one new permission.** Keep Overstay's standalone tracking and limits; rebrand as "Overstay Companion for StillOnTask" (free, MIT) and add only `nativeMessaging` in v0.1. Its existing `idle`, `alarms`, `notifications`, `declarativeNetRequestWithHostAccess` and `<all_urls>` stay for standalone blocking; the "only `storage` + `tabs` + `nativeMessaging`" rule (03 §3.1) describes a monitoring-only companion, not this package (§2.1).
2. **Ship a dedicated signed `stillontask-nm.exe` host, not `StillOnTask.exe --native-host`.** A host manifest's `path` is launched without arguments ([Chrome](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)), so `--native-host` cannot be passed; a tiny binary (no UI/DB/network, same signature) matches 03 §7.2.
3. **Extension computes/filters the domain; app owns rules and DB.** v0.1 is one-way (extension → host → tray) except `hello_ack`/`status`; the host only validates and relays.
4. **Long-lived `connectNative` port + observation snapshots:** full snapshot on change (75 ms coalescing, deduped), 15 s heartbeat, `hello` first, capped backoff reconnect.
5. **Freeze names now:** host `com.stillontask.host`, protocol `v1`, Firefox ID `overstay@arudchayan.github.io` (existing), pinned Chromium store IDs. No wildcards.

---

## 1. Overstay as built

### 1.1 Stack, build and size

| Area | What exists (v0.2.1) |
|---|---|
| Toolchain | WXT 0.21.5 (`srcDir: 'src'`, `imports: false`), TypeScript ~5.9 (`strict`, `noUncheckedIndexedAccess`), Preact 10.29, Chart.js 4.6, `tldts` 7.5.5, bundled OFL fonts, Vitest 5 + fake browser via `WxtVitest()`, Playwright 1.65, `web-ext` 10.8, ESLint 10 + Prettier. |
| Scripts | `build`, `build:firefox`, `build:e2e` (`--mode e2e`), `zip`, `zip:firefox`, `lint`, `lint:firefox` (`web-ext lint`), `typecheck`, `test`, `test:coverage`, `test:e2e`, `dev`, `screenshots`, `store-assets`. |
| Output | `.output/chrome-mv3` ≈ **771.8 KB**, `.output/firefox-mv3` ≈ **771.5 KB**; largest: `chunks/storage-*.js` 280.7 KB (tldts + core), `chunks/options-*.js` 174.7 KB (dashboard chunk: Preact + Chart.js), fonts ≈ 270 KB, `background.js` **7.0 KB**; earlier zip 226 KB. *On-disk `.output` is stale (manifests 0.2.0 Chrome / 0.1.1 Firefox vs `package.json` 0.2.1); rebuild before quoting.* |
| CI | `ci.yml`: lint, typecheck, unit+coverage, Playwright e2e (Chromium/xvfb), Chrome+Firefox zips, `web-ext lint`; `release.yml` publishes zips on `v*` tags. |

### 1.2 Entrypoints, engine and core

| Entrypoint | Role |
|---|---|
| `src/entrypoints/background.ts` | `defineBackground({type:'module'})`; listeners registered synchronously (tabs `onActivated`/`onUpdated`/`onRemoved`, `windows.onFocusChanged`, `idle.onStateChanged`, `alarms.onAlarm`, `storage.onChanged`, `runtime.onMessage`, `notifications.onClicked`, `onInstalled`, `onStartup`), then `ensureSchema → scheduleAlarms → tick('startup')`; E2E mode adds a 1 s interval. |
| `src/entrypoints/popup/` | Current site and today, quick-limit chips, top 5 sites. |
| `src/entrypoints/options/` | Hash-routed dashboard: `today`, `history`, `limits`, `settings`, `welcome` (legacy aliases `overview`, `sites`, `data`). |
| `src/entrypoints/blocked/` | Block screen; typed-sentence challenge with `beforeinput`/paste/drop anti-paste checks; `unlock` message. |

- **`background/engine.ts`** — all work runs through an `exclusive()` promise queue. `tick(reason, now)` snapshots (`windows.getLastFocused` + `tabs.query({active, windowId})`), computes `activeDomain`, advances the persisted `segment` into storage, then `enforce()`: evaluate limits → sync DNR rules → redirect open tabs → due warnings → badge → precise timer (<60 s). Also `onIdleChange`, `scheduleAlarms` (heartbeat 0.5 min, reset, grace), `getChallenge`, `unlock`, `dailyMaintenance`. All state is in `storage.local`/`storage.session`, so MV3 suspension is already safe.
- **`background/blocker.ts`** — one DNR redirect rule per blocked domain (`requestDomains`, `main_frame`, `regexSubstitution` with `\0`), diffed before update; `redirectOpenTabs` for already-open tabs. **`notify.ts`** — 80% / 5-min / reached notifications; per-tab badge.
- **`core/domain.ts`** — `tldts.parse(host, {allowPrivateDomains:false})`; only `http:`/`https:`; IPs, `localhost` and single-label intranet hosts are **returned as-is**; `normalizeDomainInput`, `parseDomainList`.
- **`core/tracker.ts`** — `activeDomain()` gates on `windowFocused`, not `locked`, audible-when-idle, `ignoredDomains`; `advance()` caps gaps at 2 min, backdates on idle, splits hourly chunks. **`limits.ts`** — `ok | warning | grace | blocked`, 80% warn, 5-min warning, `mostRestrictive`, `dueWarning`, `msUntilChange`. **`sentences.ts`** — 12 sentences, `MAX_LEVEL = 5`, deterministic selection by `day:limitId:level`, whitespace-tolerant `checkTyping`. **`schema.ts`** — `SCHEMA_VERSION = 1`, `sanitize*`, `parseImport` (accepts `overstay`/legacy `dwell`), `buildExport`, `toCsv`, `expiredDays`, no-op `migrate()`. **`stats.ts`/`time.ts`** — totals, heatmaps, streaks, local-time day keys honouring `resetHour`.

### 1.3 Storage, manifest, tests

| Area | Contents |
|---|---|
| `storage.local` | `settings`, `limits`, `schemaVersion`, `grace`, `firstDay`, `usage:YYYY-MM-DD` (domain → 24 hourly ms), `unlocks:YYYY-MM-DD`, `notified:YYYY-MM-DD`; no `sync` area. `exportAll()` reads `usage:*`/`unlocks:*` + settings/limits; `importAll()` clears and rewrites; `clearAll()` wipes local and nulls the session segment. |
| `storage.session` | `segment` (`{domain, since} \| null`), `idleState` (`active \| idle \| locked`). |
| Permissions (both) | `storage`, `tabs`, `idle`, `alarms`, `notifications`, `declarativeNetRequestWithHostAccess`; host `<all_urls>`; `web_accessible_resources: blocked.html` for `<all_urls>`. |
| Chromium vs Firefox | Chromium: `service_worker`, `type: module`. Firefox: `scripts` (event page), `type: module`; `gecko.id: overstay@arudchayan.github.io`, `strict_min_version: 140.0`, `data_collection_permissions.required: ['none']`; `gecko_android.strict_min_version: 142.0`. |
| Tests | **Unit:** 8 Vitest files (`core/*` + `background/engine`), fake browser, TZ=UTC, core coverage thresholds 90/90/85/90. **E2E:** Playwright Chromium on `.output/chrome-mv3-e2e`, `*.test` hosts mapped to a local server: tracking, blocking, paste-proof unlock + escalation, strict mode, day reset, popup, dashboard/limits/export/import/delete, screenshots/store assets. **Firefox:** `web-ext lint` + manual checklist. |

### 1.4 What helps and hurts reuse

| Helps | Hurts |
|---|---|
| `core/` is pure, well-tested TypeScript (domain, limits, sentences, schema). | `tick()` is a monolith with no observer hook; embedding reporting would couple standalone tracking to native failures and break engine tests. |
| Event-driven, storage-backed `tick()` already survives worker suspension; domain reduction is in-extension. | `takeSnapshot()` lacks `incognito`, `windowId`, `windowKind`; `domainFromHostname` deliberately keeps IPs/`localhost`/single-label hosts, so reporting needs its own snapshot and a stricter filter. |
| One `wxt.config.ts` with browser branching; clean test seams (fakeBrowser, Playwright `sw()`); `tabs.onUpdated` already ignores titles; blocked.html and unlock UI are complete. | `<all_urls>` + DNR + idle/alarms/notifications are broader than monitoring-only; no native-messaging code, host binary, registry tooling or native-host e2e harness; "nothing leaves the browser" text must change. |

---

## 2. Gap analysis

### 2.1 Native messaging in the extension

Missing: `nativeMessaging` permission, connection manager, observation pipeline, companion settings/status storage, UI indicators, host binary, registry/manifest installation, tests.

- `nativeMessaging` adds Chrome's warning **"Communicate with cooperating native applications"** ([permissions list](https://developer.chrome.com/docs/extensions/reference/permissions-list)); a new warning-bearing permission disables the extension on update until accepted ([docs](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)). Overstay has no store listing yet, so add it **before** first upload.
- Keep the full Overstay set plus `nativeMessaging`; standalone blocking still needs it. A slim monitoring-only package would be a separate build/listing and lose standalone blocking (Q1).
- Inject `connectNative`, timers and the status sink for unit tests; keep the companion inert in `IS_E2E` builds unless a test flag is set, so existing Playwright specs are unchanged.

### 2.2 Event reporting

Rule: **any relevant event triggers a coalesced recompute of the full observation; send only if it differs from the last sent one.** Self-healing, and background-tab noise cancels out.

| Event | Purpose | Notes |
|---|---|---|
| `tabs.onActivated` | active tab changed | recompute from the focused window's active tab |
| `tabs.onUpdated` (filter `url`, `status==='complete'`, `audible!==undefined`) | navigation/redirect/SPA commit, media | ignore `title`/favicons; background-tab events recompute unchanged → no frame |
| `windows.onFocusChanged` (`WINDOW_ID_NONE` = blur) | focus/blur | blur → `{domain:null, reason:"not_focused"}` |
| `idle.onStateChanged` | advisory `idle` field | Overstay already has `idle`; the app's OS idle stays authoritative |
| `tabs.onRemoved`, `windows.onRemoved` | active tab/window gone | recompute |
| `runtime.onStartup`, `onInstalled`, SW wake | reconnect | send `hello` + first observation; no in-memory state assumed |
| 15 s timer; reconnect timers | heartbeat; recovery | §3.2 |

- **Debounce 75 ms** (coalesces the `onActivated`/`onFocusChanged`/`onUpdated` burst), dedupe on canonical JSON, cap 10 frames/s.
- **Domain stays computed in the extension:** reuse `domainFromUrl` (`tldts`, `allowPrivateDomains:false`) plus `isReportableDomain(domain)`: contains a dot; not an IPv4/IPv6 literal, `localhost`, or ending `.local`, `.internal`, `.lan`, `.home`, `.corp`, `.home.arpa`; not in `settings.ignoredDomains`.
- Otherwise send `domain:null` with `reason ∈ {not_focused, incognito, restricted, intranet, ignored, no_tab}`. Never send URL, path, query, title, favicon, tabId or windowId.
- **Incognito/private** is skipped even if "Allow in Incognito"/"Run in Private Windows" is enabled: `tab.incognito || win.incognito` → `{domain:null, reason:"incognito"}`. Restricted pages (`chrome://`, `edge://`, `about:`, `moz-extension:`, `file:`, PDF viewers, discarded tabs, scrubbed URL) → `"restricted"`. Explicit null observations make the tray drop the page target immediately.

### 2.3 The v0.2 overlay / block-page tension

In-page cards need content scripts; app-driven block pages need DNR (navigation time only) or a downstream command. 03 forbids content scripts/host permissions in v1 and keeps the host receive-only. Stage it:

- **v0.1 — monitor only.** Extension → app frames plus `hello_ack`/`status`; Overstay's own DNR rules for its own limits are untouched.
- **v0.2a — no new permissions, narrow downstream channel.** The app may send `block_decision {ruleId, domain, label, mode:"block"|"warn", unlock:"none"|"typed", expiresAt, nonce}` where `domain` **must equal the domain of the extension's latest observation** and `nonce` echoes a value the extension sent. The extension applies Overstay's existing DNR redirect to `blocked.html` (parameterized for the app's label/unlock mode) and clears it on disconnect, expiry or domain change. No rule lists, totals or history cross the boundary. Requires a short amendment to 03's receive-only rule.
- **v0.2b — optional in-page card.** A content script on `<all_urls>` is technically available (Overstay already holds that permission) but adds page-context code and review/privacy surface; separate opt-in, only if full-page `blocked.html` + the non-activating desktop card prove insufficient.
- **v1.0 — shared limits/stats** (§8).

### 2.4 Native-host expectations (Rust)

- **Separate host binary** `stillontask-nm.exe` (recommended) or a hardlink/argv[0] trick (`StillOnTaskNM.exe` hardlinked to `StillOnTask.exe`; saves ~1 MB but breaks when an update replaces the main exe). `StillOnTask.exe --native-host` stays a developer-only path.
- **Startup:** parse argv → validate origin/ID against a compiled allowlist → panic hook (never print to stdout) → connect pipe (≤500 ms) → on failure write one `{type:"status",code:"app_not_running"}` frame, flush, exit 0 → else pump stdin ↔ pipe until EOF/error. No mutex, tray, hooks, DB, config, updater, network, admin or child processes.
- **Argv:** Chromium: `argv[1] = "chrome-extension://<id>/"` plus `--parent-window=<decimal>` (0 from a service worker). Firefox: `argv[1]` = host manifest path, `argv[2]` = add-on ID ([MDN](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging)). Origin checks are defense in depth, not authentication.
- **Framing/validation:** 4-byte little-endian length + UTF-8 JSON; reject length 0 or > 16 KiB before allocating; `read_exact`; strict `serde` (`deny_unknown_fields`); first frame `hello` with `v == 1`; domain ≤ 253 chars of LDH/punycode labels; enums checked; `seq` strictly increasing; per-connection rate limit; diagnostics to `stderr` only, off in production.
- **Tray side:** pipe `\\.\pipe\StillOnTask.<SID>` with `FILE_FLAG_FIRST_PIPE_INSTANCE` (first instance), user-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`, byte mode, 16 KiB buffers; loop creating the next instance (one host process per browser profile); verify client PID → image path equals installed `stillontask-nm.exe` and same user/session; idle timeout ≥ 2× heartbeat; observation store keyed by connection; reply `hello_ack`. Resolver: browser foreground + fresh focused observation of that family → page target, else browser-app target (02 §3.3). No data or commands to the extension in v0.1.

---

## 3. Protocol sketch (v1)

Compact JSON, ≤ 16 KiB per frame (typical < 512 B). The host validates and relays frames verbatim between stdio and pipe; it only originates `status` when the pipe is unavailable.

### 3.1 Frames

```jsonc
// extension -> host -> tray ; first frame on every port connection
{ "v": 1, "type": "hello", "protocol": 1, "browser": "chrome", "browserVersion": "131.0.6778.86",
  "extVersion": "0.3.0", "profileId": "5b1d0c1e-6a7f-4f4e-9d0e-2f6c8a7b9c10", "platform": "win", "sentAt": 1798710000123 }

// extension -> host -> tray ; full snapshot, sent only when changed (seq +1 per observation or heartbeat)
{ "v": 1, "type": "observation", "seq": 17, "sentAt": 1798710012500, "browser": "chrome",
  "profileId": "5b1d0c1e-6a7f-4f4e-9d0e-2f6c8a7b9c10", "domain": "youtube.com", "reason": null,
  "active": true, "windowFocused": true, "windowKind": "normal", "audible": true, "idle": "active" }

// incognito / restricted / intranet / ignored / blur
{ "v": 1, "type": "observation", "seq": 18, "sentAt": 1798710019000, "browser": "chrome",
  "profileId": "5b1d0c1e-6a7f-4f4e-9d0e-2f6c8a7b9c10", "domain": null, "reason": "incognito",
  "active": false, "windowFocused": true, "windowKind": "normal", "audible": false, "idle": "active" }

// every 15 s while connected
{ "v": 1, "type": "heartbeat", "seq": 17, "sentAt": 1798710027500, "browser": "chrome",
  "profileId": "5b1d0c1e-6a7f-4f4e-9d0e-2f6c8a7b9c10" }

// tray -> host -> extension
{ "v": 1, "type": "hello_ack", "protocol": 1, "appVersion": "0.1.0", "status": "ok" }
{ "v": 1, "type": "status", "code": "app_not_running" }       // host-generated if the pipe is absent
{ "v": 1, "type": "status", "code": "unsupported_version" }   // or app_busy / error
```

- `browser ∈ {chrome, edge, brave, chromium, firefox, unknown}` (from `runtime.getURL('')`/UA at runtime); `profileId` is a random UUID in `storage.local`, never exported/imported.
- `domain` is non-null **only** when a browser window has OS focus, the active tab is http(s), and `isReportableDomain` passes; `reason` is then `null`, else the enum. `windowFocused:false` always yields `domain:null, reason:"not_focused"`. `active` = extension verdict (focused, not idle/locked per Overstay rules, reportable domain); `windowKind ∈ {normal, popup, other}`; `idle ∈ {active, idle, locked}`; `audible = tab.audible`; heartbeat `seq` = last observation's `seq`.
- `v`/`protocol` must be `1`, else `unsupported_version` + close; unknown fields are rejected; `seq` starts at 1 per port connection and a new `hello` starts a new stream. `sentAt` is wall-clock ms, diagnostic only; the tray stamps arrival with a monotonic clock.

### 3.2 Extension state model and reconnect matrix

Statuses (in `storage.session` for the popup): `connected` (open port + `hello_ack`), `app_offline`, `host_missing`, `host_forbidden`, `version_mismatch`, `disabled`, transient `connecting`.

| Cause of disconnect | Status | Retry |
|---|---|---|
| Host manifest/registry absent | `host_missing` | stop for the session; one retry after 10 min, on `runtime.onStartup`, or manual "Reconnect" |
| Origin not allowed | `host_forbidden` | as above; signals an ID-pinning bug |
| `status: app_not_running` | `app_offline` | 5 s → 10 s → 30 s → 60 s cap; also retry on next focus event if ≥ 10 s since the last attempt |
| Unexpected exit / crash / app quit (pipe EOF → host exits) | `app_offline` | 2 s → 5 s → 15 s → 60 s cap |
| `unsupported_version` | `version_mismatch` | no automatic retry; prompt update |
| Browser before app / app before browser | `app_offline` first / — | backoff finds the app when it starts / host connects when the browser opens |
| Multiple profiles/browsers | — | separate SW, host process, pipe, `profileId`, `seq`; stored per connection |

Read `runtime.lastError` in `onDisconnect` (`port.error` in Firefox); never rely on error text alone — fall back to `app_offline`/`host_missing` heuristics and expose "Reconnect". An open native port keeps Chrome's worker alive since Chrome 105 ([SW lifecycle](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle)); when the host exits because the app is offline, the worker suspends normally and recovers from storage + a fresh snapshot on the next wake.

### 3.3 Freshness and resolution in the tray

- Per connection: `lastFrameAt` (monotonic), `lastObservation`, `browser`, `profileId`, keyed by pipe handle.
- Fresh = frame within **20 s** (15 s heartbeat + margin); pipe close or host exit = stale **immediately**.
- Foreground exe → family (`chrome.exe`, `msedge.exe`, `brave.exe`, `firefox.exe`); take the freshest fresh observation of that family with `windowFocused == true`. Fresh + `domain != null` → page target; fresh + `domain == null` → browser-app target ("Browser (site unknown)"), never the last known domain; none fresh → browser-app target + "Site tracking inactive" hint. Multiple instances of one family are disambiguated by `windowFocused` (ties → latest frame).

---

## 4. Native-messaging manifests and registry registration

### 4.1 Registry keys (per-user HKCU, no admin; default value = full path to the manifest JSON)

| Browser | Key | Notes |
|---|---|---|
| Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host` | 32-bit view queried before 64-bit ([docs](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging)) |
| Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host` | Order: HKCU Edge → HKCU Chromium → HKCU Chrome → HKLM WOW6432Node → HKLM 64-bit; first hit wins; one manifest lists **both** Edge Add-ons and CWS IDs ([docs](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging)) |
| Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host` **and** the Chrome key | Brave's key is historical; recent reports show Brave reading Chrome's key and there is no documented fallback ([Brave community](https://community.brave.app/t/supporting-fallbacks-for-nativemessaginghosts-entries/405292)). Write both; verify on current Brave stable |
| Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\com.stillontask.host` | Optional; Edge's first fallback |
| Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\com.stillontask.host` | Per-user (HKLM also exists); Firefox 64+ checks the 32-bit view first, then native ([MDN](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests)) |

Host name `com.stillontask.host` satisfies Chromium and Firefox name rules; write keys in the 64-bit view.

**IDs to pin:** CWS ID (also used by Brave) — create the CWS item early without publishing, copy the public key from **Package → View public key** into the Chromium manifest `key` field so alpha/unpacked builds share the store ID ([Manifest `key`](https://developer.chrome.com/docs/extensions/reference/manifest/key)); Edge Add-ons ID (normally different; second `allowed_origins`); Firefox `overstay@arudchayan.github.io`. Never ship dev IDs in release manifests.

### 4.2 Host manifests (written by the installer)

`%LOCALAPPDATA%\Programs\StillOnTask\native-host\com.stillontask.host.chromium.json`:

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

`%LOCALAPPDATA%\Programs\StillOnTask\native-host\com.stillontask.host.firefox.json` (pointed to by the Mozilla key):

```json
{
  "name": "com.stillontask.host",
  "description": "StillOnTask companion bridge",
  "path": "C:\\Users\\<user>\\AppData\\Local\\Programs\\StillOnTask\\stillontask-nm.exe",
  "type": "stdio",
  "allowed_extensions": ["overstay@arudchayan.github.io"]
}
```

### 4.3 PowerShell installer / uninstaller

```powershell
# Install (per-user, no elevation), after writing both manifest JSON files.
$name = 'com.stillontask.host'
$dir  = Join-Path $env:LOCALAPPDATA 'Programs\StillOnTask\native-host'
$chromium = Join-Path $dir 'com.stillontask.host.chromium.json'
$firefox  = Join-Path $dir 'com.stillontask.host.firefox.json'
foreach ($base in @(
  'HKCU:\Software\Google\Chrome\NativeMessagingHosts',
  'HKCU:\Software\Microsoft\Edge\NativeMessagingHosts',
  'HKCU:\Software\Chromium\NativeMessagingHosts',
  'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts')) {
  $key = Join-Path $base $name
  New-Item -Path $key -Force | Out-Null
  Set-Item -LiteralPath $key -Value $chromium      # default (REG_SZ) value
}
$ff = "HKCU:\Software\Mozilla\NativeMessagingHosts\$name"
New-Item -Path $ff -Force | Out-Null
Set-Item -LiteralPath $ff -Value $firefox
```

```powershell
# Uninstall: remove only keys that point at our manifest, then our files.
$name = 'com.stillontask.host'
$dir  = Join-Path $env:LOCALAPPDATA 'Programs\StillOnTask\native-host'
foreach ($base in @(
  'HKCU:\Software\Google\Chrome\NativeMessagingHosts',
  'HKCU:\Software\Microsoft\Edge\NativeMessagingHosts',
  'HKCU:\Software\Chromium\NativeMessagingHosts',
  'HKCU:\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts',
  'HKCU:\Software\Mozilla\NativeMessagingHosts')) {
  $key = Join-Path $base $name
  if (Test-Path -LiteralPath $key) {
    $v = (Get-Item -LiteralPath $key).GetValue('')
    if ($v -and $v.StartsWith($dir, [StringComparison]::OrdinalIgnoreCase)) {
      Remove-Item -LiteralPath $key -Recurse -Force
    }
  }
}
Remove-Item -LiteralPath $dir -Recurse -Force -ErrorAction SilentlyContinue
```

`reg.exe add "HKCU\…\com.stillontask.host" /ve /t REG_SZ /d "<manifest>" /f` is equivalent. Uninstall also removes binaries, DB, HKCU Run, WER exclusion and shortcuts (03 §7.1).

---

## 5. File-by-file change map

### 5.1 Extension (`E:\Repos\FocusTime`)

| File | Change |
|---|---|
| `wxt.config.ts` | Add `nativeMessaging`; optional `key` for Chromium alpha; name "Overstay Companion for StillOnTask", short_name "Overstay", new description; keep Firefox settings and DNR/host entries |
| `src/companion/protocol.ts` *(new)* | `HOST_NAME`, `PROTOCOL_VERSION = 1`, `MAX_FRAME_BYTES = 16384`, `HEARTBEAT_MS = 15000`, frame types, strict validators for tray→extension frames, `isReportableDomain` |
| `src/companion/observer.ts` *(new)* | `observe()`: focused-window/active-tab snapshot incl. `incognito`, `windowKind`, `audible`, `idle`; reporting filter + `ignoredDomains`; canonical JSON for dedupe |
| `src/companion/connection.ts` *(new)* | Port lifecycle with injected `connectNative`/timers/status sink; hello, heartbeat, 75 ms coalescing, backoff matrix, `runtime.lastError`/`port.error` handling |
| `src/companion/index.ts` *(new)* | `initCompanion({browser, isE2E})`: registers tab/window/idle/startup listeners; starts/stops on setting change; inert in E2E unless test flag set |
| `src/entrypoints/background.ts` | Call `initCompanion(...)` after existing listeners; nothing else changes |
| `src/storage/index.ts` | Add `companion:settings` (default `{enabled:true}`), `companion:profileId` (`crypto.randomUUID`), session `companion:status`; existing keys/export/import/`ensureSchema` untouched; `clearAll()` regenerates the profile ID |
| `src/shared/messages.ts` | Optional `{type:'overstay:companion-reconnect'}` for the "Reconnect" button |
| `src/ui/components.tsx`, `src/entrypoints/popup/main.tsx`, `popup.css` | `CompanionStatusPill`: "StillOnTask: connected" / "StillOnTask not running" / "StillOnTask not installed" + Reconnect |
| `src/entrypoints/options/views/SettingsView.tsx`, `options/main.tsx` | "StillOnTask companion" group: toggle "Share my active site with StillOnTask", status, exact list of what is and is not sent; footer note |
| `README.md`, `PRIVACY.md`, `SECURITY.md`, `docs/store/listing.md`, `docs/store/chrome-web-store.md`, `CHANGELOG.md`, `package.json` | Rebrand, permission justification, native-messaging disclosure, version 0.3.0; keep MIT and package/repo name |
| `tests/unit/companion/*.test.ts`, `tests/e2e/companion.spec.ts`, `tests/e2e/companion-host.mjs` *(new)*; optionally `ci.yml` | §6 |

### 5.2 Desktop app (StillOnTask, Rust)

| Component | Change |
|---|---|
| `src/bin/stillontask-nm.rs` (or `native_host.rs`) | Arg allowlist check, framing, strict `serde` schema, pipe client, panic hook, exit rules; no DB/tray/network/admin |
| `src/pipe_server.rs` | First-instance pipe, user-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`, accept loop with multiple instances, client PID → image path/session check, idle timeout, 16 KiB caps |
| `src/companion/mod.rs` | Connection registry, observation store, 20 s freshness, family matching, resolver hand-off, rate limits, health states |
| `src/main.rs` + installer | Keep the developer `--native-host` dispatch ahead of any GUI/DB init; start the pipe thread after the single-instance mutex; installer writes both manifests + five HKCU keys and uninstall removes them; install/sign `stillontask-nm.exe`; pinned IDs compiled in |
| Resolver / UI | Browser foreground + fresh page observation → site target; null/stale → browser-app target with "site unknown" + "site tracking inactive"; tray shows "Companion: connected (Chrome, profile …)" / "waiting" / "not installed" |
| Tests | Frame parser unit + fuzz, pipe integration (squatting, bad peer, oversize, truncated, abrupt close), resolver/freshness tests, multi-connection matrix |

### 5.3 Storage migration, pairing, health

- **No Overstay schema migration.** New keys are additive and namespaced (`companion:*`), ignored by `listDataDays()` and `exportAll()`. `ExportBundle`/`SCHEMA_VERSION` stay at 1; `profileId` is device-local and never exported/imported. If companion preferences ever enter backups, bump to schema 2 and add a `migrate()` step.
- **Pairing = pinned IDs only** (no codes, ports or tokens): the app installer registers the host; the extension connects while its toggle is on. Before the app is installed the extension quietly shows "StillOnTask not installed". App states per connection: `not_installed`, `waiting`, `connected` (fresh within 20 s), `stale`.

### 5.4 Privacy and store text

- **PRIVACY.md:** Overstay makes no network requests, but when StillOnTask is installed on the same PC it shares the active tab's base domain (e.g. `youtube.com`), focus, audible and idle state over a local native-messaging connection; URLs, titles, content, private-window activity and intranet/IP hosts are never shared; nothing goes to the developer. New permission row: `nativeMessaging` — "Connect to the StillOnTask desktop app on this device to tell it which site is active."
- **Chrome Web Store:** keep "no remote code"; re-examine data-type checkboxes — the domain now goes to another local program, so disclose it under the appropriate web-history/user-activity category and keep Limited Use certifications (03 §6.4). Reviewer note: host is installed by a separate desktop app, receive-only, no collection, no network.
- **Firefox & listing:** add `nativeMessaging`; re-check `data_collection_permissions` with AMO (`required: ['none']` may hold since data only reaches a co-installed app on the same device; if AMO counts that as collection, declare `browsingActivity`/`websiteActivity` — Q5). Name "Overstay Companion for StillOnTask" (33 chars); SECURITY.md gains native-host/pipe scope, pinned IDs and frame caps.

---

## 6. Tests

**Unit (Vitest, fake browser, injected port/timers):**
- `protocol`: accept/reject (unknown field, wrong version, oversize, bad domain/enum); `isReportableDomain` (IPv4/IPv6, `localhost`, single label, `.local`, `.internal`, `.home.arpa`, IDN/punycode); canonical dedupe.
- `observer`: tab switch, focus/blur, window switch, `onUpdated` active vs background tab, `audible` flip, title-only update ignored, `chrome://` → restricted, incognito → `{domain:null, reason:'incognito'}`, ignoredDomains, no URL, `windowKind`.
- `connection`: `hello` first; monotonic `seq`; 15 s heartbeat; `app_not_running` backoff sequence; `host_missing` stops retrying; `unsupported_version` no retry; 75 ms coalescing; nothing runs when disabled; teardown; `clearAll()` regenerates `profileId` without touching Overstay keys.
- **Existing tests stay green:** `engine.test.ts` imports `engine.ts` directly (untouched) and `background.ts` is not unit-imported; the companion starts only via `initCompanion` with a feature check on `runtime.connectNative`.

**Playwright e2e (Chromium, test-only Node host):**
- `tests/e2e/companion-host.mjs` (~60 lines, shebang): records stdin frames to a JSONL temp file, replies `hello_ack`, can send scripted frames. Fixture registers a host manifest for the loaded extension ID (Linux: `~/.config/chromium/NativeMessagingHosts/com.stillontask.host.json`; Windows: temporary HKCU key removed after) with `allowed_origins: ["chrome-extension://<extensionId>/"]`.
- `companion.spec.ts`: enable via `sw()`; open `distract.test` → observation `domain:"distract.test"`; switch to `work.test` → new observation; blur → null observation; incognito → `reason:"incognito"`; kill host → `app_offline` then reconnect; assert no frame contains a path, query or title.
- **Existing e2e:** companion off by default in the e2e build → the 7 Overstay specs are unchanged. **Firefox:** `web-ext lint` passes with `nativeMessaging`; manual checklist — host key under `HKCU\Software\Mozilla\NativeMessagingHosts`, temporary add-on ID matches `allowed_extensions`, observations arrive, event-page reconnect after idle, private-window skip, blocking/unlock unchanged.
- **Rust:** frame codec/validator unit tests, parser fuzz target, pipe integration (squatting via `FIRST_PIPE_INSTANCE`, wrong peer, oversize length, truncated frame, abrupt close, two concurrent hosts), resolver/freshness/multi-profile tests.

---

## 7. Risk register and open questions

| # | Risk | L / I | Mitigation |
|---|---|---|---|
| R1 | Store review: new `nativeMessaging` warning disables extension on update; reviewers question `<all_urls>` + native host | Med / Med | Add permission before the first listing; precise justifications, reviewer notes, privacy policy; no content scripts in v0.1; slim build only if required |
| R2 | MV3 suspension / Firefox event-page quirks | Med / Med | Stateless; `hello` + full snapshot on every connect/wake; 15 s heartbeat; test both browsers idle |
| R3 | Local IPC attacks: host-manifest shadowing, spoofed IDs ("Native Menace", 03 §3.2), pipe squatting, forged host | Low–Med / High | HKCU per-user install; host allowlist check; `FIRST_PIPE_INSTANCE`, user-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`; peer image-path/session checks on both ends; same-user malware documented out of scope |
| R4 | Multiple profiles/instances of one browser | Med / Med | Per-connection store, `profileId`, `windowFocused` authority, freshness window, latest-frame tie-break |
| R5 | Edge/Brave/Chrome registry differences | Med / Med | Write all four Chromium keys + Chrome fallback; Edge lists both store IDs; real-install test matrix; no support claim before testing |
| R6 | Update ordering and ID changes | Med / Med | IDs pinned at build time; early CWS item + `key`; graceful `host_missing`/`app_offline`; no wildcard fallback |
| R7 | Stale domain mis-attribution after crash, disable or incognito switch | Med–High / High | Explicit null observations; ≤ 20 s staleness; pipe close = immediate stale; resolver never reuses an old domain |
| R8 | Privacy-claim drift ("nothing leaves the browser/device") | Med / High | Rewrite PRIVACY/README/store text; one documented flow; no URL/title in protocol; tests assert no path/query in frames |
| R9 | Protocol bugs (CPU spin, log spam) and conflicting totals between Overstay and StillOnTask | Low–Med / Med | Rate limits, idle timeouts, code-only logging, panic hook; separate stores in v0.1, explain the two counting rules, single-writer merge only in v1.0 |
| R10 | AV/SmartScreen reaction to HKCU registry writes and a new host exe | Med / Med | Signed installer and host, no admin, standard reputation plan (02 §7) |

**Open questions:** (Q1) one dual-purpose extension or also a slim monitoring-only build/listing? (Q2) store IDs and alpha ID policy — `key`-pinned unpacked build with the future CWS ID, or dev IDs allowlisted only in alpha installers? (Q3) include `browser.idle` in observations or omit for minimalism? (Q4) is the fixed intranet suffix blocklist enough, or should users opt in to IP/intranet reporting? (Q5) does AMO treat local native-app sharing as data collection? (Q6) is the domain-echo `block_decision` acceptable under an amended threat model, and who owns unlock state for desktop rules? (Q7) in v1.0, does the extension dashboard show the app's numbers or its own, and who is the single writer?

---

## 8. Phased plan, effort, non-goals

| Phase | Scope | Effort (focused dev-days) |
|---|---|---|
| **0. Freeze** | Protocol v1, host name, store-ID plan, CWS item + `key`, design review | 0.5–1 |
| **v0.1a — Extension** | `companion/` module, storage keys, toggle, status pill, unit tests, e2e harness with test host | 2.5–3.5 |
| **v0.1b — Host + tray** | `stillontask-nm.exe`, framing/validation, pipe server + peer checks, observation store/resolver, health UI, Rust tests/fuzz | 4.5–6.5 |
| **v0.1c — Package + docs** | Installer/uninstaller manifests + registry keys, signing, docs/privacy/store text, Firefox manual pass, alpha | 2.5–3.5 |
| **v0.1 total — domain reporting** | Chrome/Edge/Brave + Firefox 140+ | **≈ 10–14.5 (~2.5–3 weeks solo)**; ≈ 6–9 incremental if the tray/pipe skeleton already exists |
| **v0.2a** | Shared rules + `block_decision` over existing DNR/`blocked.html`, rule-sync UI, tests, store update | 6–9 |
| **v0.2b** *(optional)* | Opt-in in-page card content script, review/privacy delta | 3–5 |
| **v1.0** | Canonical limits/stats sync, single-writer merge policy, schedule/group sharing, optional opt-in path-level rules (new data disclosure) | 12–18 |

**Explicitly do NOT:**
- Send URLs, paths, queries, titles, favicons or tab IDs; compute domains in the tray; keep sending a domain when blurred, in incognito, or on restricted/intranet pages.
- Add `history`, `webNavigation`, `cookies`, `scripting`, `debugger`, `webRequest`, `management`, or new host permissions/content scripts for v0.1; poll tabs every second or call `sendNativeMessage()` per event (spawns a process per message).
- Return history, usage totals, rule lists or unlock commands to the extension in v0.1; use wildcard `allowed_origins`; ship dev IDs in release installers.
- Run host or tray elevated; use a localhost HTTP/WebSocket bridge, CDP or UIA; log domains/titles/payloads; write anything but protocol frames to stdout; retry `connectNative` in a tight loop or treat `onDisconnect` as fatal.
- Touch Overstay's existing keys, bump `SCHEMA_VERSION`, or merge Overstay totals into the app without a single-writer rule; hardcode site groups (Twitter→X) in the protocol; rename the Firefox add-on ID or host name after release.

---

## Sources

- Overstay files inspected at `E:\Repos\FocusTime` (v0.2.1): `README.md`, `PRIVACY.md`, `SECURITY.md`, `package.json`, `wxt.config.ts`, `CHANGELOG.md`, `docs/store/*.md`, `src/**`, `tests/**`, `.github/workflows/*.yml`.
- StillOnTask research: [00-synthesis](../research/00-synthesis.md) §6; [02](../research/02-windows-detection-footprint.md) §2–3, §7–8; [03](../research/03-security-privacy-antitamper.md) §3, §6.4, §7.
- Chrome native messaging (manifest, registry, framing limits, argv, `--parent-window`): <https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging>
- Chrome SW lifecycle (`connectNative` keeps the worker alive since Chrome 105): <https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle>
- Chrome permission warnings and `nativeMessaging` warning text: <https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings>, <https://developer.chrome.com/docs/extensions/reference/permissions-list>
- Chrome manifest `key`: <https://developer.chrome.com/docs/extensions/reference/manifest/key>
- Edge native messaging (search order, fallback, two store IDs, argv): <https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging>
- MDN native messaging (Firefox argv, `allowed_extensions`, framing limits) and native manifests (registry paths, Firefox 64+ view, name regex): <https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging>, <https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests>
- MDN `browser_specific_settings` (`data_collection_permissions`): <https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/browser_specific_settings>
- Brave community on `NativeMessagingHosts` handling: <https://community.brave.app/t/supporting-fallbacks-for-nativemessaginghosts-entries/405292>
- Chrome tabs/windows/extension APIs: <https://developer.chrome.com/docs/extensions/reference/api/tabs>, <https://developer.chrome.com/docs/extensions/reference/api/windows>, <https://developer.chrome.com/docs/extensions/reference/api/extension>
