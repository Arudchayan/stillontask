# StillOnTask research 02 — Windows detection mechanisms, architecture and resource footprint

- **Date:** 2026-12-31
- **Status:** feasibility research for StillOnTask v1 (no production code yet)
- **Scope:** foreground-app and browser-URL detection, games/media, idle/session handling, technology and memory/CPU footprint, auto-start/lifecycle, safety boundaries, and a recommended reference architecture.
- **Method:** 27 successful web searches plus direct reads of Microsoft Learn, Chrome for Developers, MDN, Mozilla/Firefox source docs, GitHub repositories/issues, engineering benchmarks and SQLite/UI Automation write-ups. All links are in the body or source index. Read-only probes were run on the development machine; no software was installed and no settings were changed.

> **Recommendation in one paragraph.** Build StillOnTask as a **single native Rust user-mode tray process** (`windows-rs` / Win32) with a **lazy-loaded Slint (software renderer) or pure-Win32 settings window**, no WebView2, Electron or Tauri. Use a **WXT Manifest V3 companion extension** (Chrome/Edge/Brave/Firefox first) plus a tiny **native-messaging host mode in the same executable** as the primary source of exact browser URLs, titles and audible state. Fall back to bounded UI Automation only when the extension is absent; do **not** use CDP or browser-history databases. Use `GetLastInputInfo`, WTS session notifications and `WM_POWERBROADCAST` for active-time accounting, with an explicit passive-media rule so fullscreen video is not mistaken for idle. Auto-start through a per-user **HKCU Run** entry, not a service. Do not inject, hook or overlay inside games. Budget: **≤12 MiB private working set tray-only, ≤25 MiB with the dashboard open, ≤0.05% of one CPU core averaged idle, ≤10 MiB compressed installer, zero network traffic**.

## 0. Read-only environment probes (context, not benchmarks)

| Probe | Observation |
|---|---|
| OS / hardware | Windows 11 Home Single Language, 10.0.26200 (x64), 32 GB RAM, Intel i5-11400H (6C/12T). Windows Terminal, Calculator, Notepad and Photos are packaged (`Get-AppxPackage`), showing both UWP-hosted and packaged desktop paths must be handled. |
| Browsers | Chrome 159.0.8154.113 and Edge 159.0.4402.78 installed. Chrome had 22 processes and ~4.3 GB **summed working set** while writing this (shared pages double-counted); a vivid reminder that any added Chromium/WebView surface is costly. |
| Native-messaging registry | Per-user `NativeMessagingHosts` keys already exist for Chrome, Edge, Firefox, Brave and Vivaldi (created by other installed apps); Firefox's keys confirm the Mozilla path is real in day-to-day usage. |
| Auto-start | `HKCU\...\CurrentVersion\Run` had 24 values and `StartupApproved\Run` 24 matching values. Leading bytes were `02`, `03` and `01`; running entries (Chrome, Discord, OneDrive, Steam) used `03` **with another byte and a FILETIME**. The commonly cited "even = enabled, odd = disabled" rule did not hold. Do not parse `StartupApproved` for correctness (see §6). |
| Browser databases | Chrome's `Default\History` was **108.9 MB** with a 0-byte `History-journal`; dormant Firefox profiles had 5 MB `places.sqlite` files plus `-wal`/`-shm` sidecars although no Firefox executable was found. History is big, lock-prone and stale after uninstall. |
| Toolchains | Rust/cargo 1.94.1, Node 24.19.0, PowerShell on .NET 10.0.16, but only .NET SDK 7.0.120. A .NET 10 NativeAOT prototype would require installing a newer SDK. |

## 1. Foreground application detection on Windows

### 1.1 The reliable core pipeline

| Step | API | What to do | Failure modes / gotchas |
|---|---|---|---|
| 1 | [`GetForegroundWindow`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow) | Read the window the user is working with. | Returns `NULL` during activation transitions or when no window has focus; ignore `NULL` and keep the previous stable state. Only one foreground window exists across all monitors. |
| 2 | [`GetWindowThreadProcessId`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid) | Get owning PID (and thread ID). | Returns 0 for invalid windows; tolerate races when windows close. |
| 3 | `OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION)` + [`QueryFullProcessImageNameW`](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew) | Resolve executable path with the **minimum** access right. [`PROCESS_QUERY_LIMITED_INFORMATION`](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights) is sufficient for path and times. | Close handles immediately. May fail for protected processes, another user's process, or anti-cheat-hardened windows; fall back to class/title and mark `path_unavailable`, never crash. Do not request `PROCESS_VM_READ`, debug privilege or admin. |
| 4 | [`GetProcessTimes`](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) | Read creation `FILETIME`; identity is `(pid, creation_time)`, not PID alone. | PIDs are reused. Cache `(pid, creation_time) → exe path/app id/start time`. |
| 5 | [`GetClassNameW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getclassnamew) / [`GetWindowTextW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw) | Class for UWP/special-case logic; title for UI and weak fallbacks. | `GetWindowTextW` of another process's top-level window fetches only its caption without sending `WM_GETTEXT` (so it won't hang on a frozen app), truncates to the buffer, and returns empty for captionless windows/games. It **cannot** read edit controls in other processes. The title is untrusted page/app text. |
| 6 | UWP resolution | If the window class is `ApplicationFrameWindow` and the image is `ApplicationFrameHost.exe`, enumerate child windows. | See §1.3. |
| 7 | Window/monitor state | `IsIconic`, `IsWindowVisible`, `GetWindowRect`, `MonitorFromWindow`/`GetMonitorInfoW`, optional `IVirtualDesktopManager`. | Needed for fullscreen and virtual-desktop checks; don't confuse a maximized window with exclusive fullscreen. |
| 8 | Packaged identity (optional) | `GetApplicationUserModelId` / `GetPackageFullName` on the resolved process handle. | Gives stable IDs/icons for packaged apps; not every process has a package. |

### 1.2 Event-driven detection: `SetWinEventHook` plus a watchdog

The efficient primary trigger is [`SetWinEventHook`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) with `EVENT_SYSTEM_FOREGROUND` (0x0003), installed as:

```cpp
SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND,
                nullptr, WinEventProc, 0, 0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
```

Key semantics and gotchas from Microsoft Learn and practice:

- **Out-of-context only.** `WINEVENT_OUTOFCONTEXT` runs the callback in our process; the OS marshals events asynchronously in order. `WINEVENT_INCONTEXT` would map our DLL into every process that raises events — an automatic AV/anti-cheat red flag and a stability liability. Never use in-context for a monitoring app.
- **A message loop is mandatory.** The thread that calls `SetWinEventHook` must pump messages. In C# keep the delegate referenced for the hook's lifetime (otherwise the GC collects the thunk and a later foreground change crashes the process); in Rust keep the callback in a `'static` closure/function pointer. Callbacks may re-enter; defer heavy work.
- **Callbacks must be tiny.** Out-of-context events are queued by the OS; Microsoft warns that slow consumers degrade USER resources and system responsiveness. In the callback, copy `hwnd`/timestamp and `PostMessage` a worker, or pseudo `self.post(Resolve(hwnd, event_time))`. Never call UIA, COM audio probes, SQLite or UWP child enumeration directly inside the hook.
- **Current desktop only.** Hooks do not follow across sessions/desktops; no events fire while locked or on the UAC secure desktop. A new foreground window after unlock/unlock must be reconciled.
- **Skip own process** to avoid feedback loops (e.g. the tray, settings, or a no-activate overlay becoming foreground). If an overlay must be excluded but it becomes foreground, don't count our own process as user activity.
- **Add a 1–2 s reconciliation poll** of `GetForegroundWindow` (and title refresh) as a watchdog. It is extremely cheap, recovers from missed events around virtual-desktop switches, Explorer restarts, UWP child attach delay and hook failures. Do **not** poll at 50–100 ms: the UIA-based experiments and ActivityWatch issues show that tight polling/poorly-scoped tree reads create CPU and responsiveness problems.

`EVENT_SYSTEM_FOREGROUND` supplies the `hwnd` of the new foreground window. For title changes without a foreground change, either poll the title in the 1 s watchdog or subscribe to `EVENT_OBJECT_NAMECHANGE` (can be chatty; a 1 s caption refresh is simpler and bounded).

### 1.3 UWP / Store apps and the `ApplicationFrameWindow` trap

Windows 10/11 UWP apps are usually hosted in a frame window of class `ApplicationFrameWindow` owned by `ApplicationFrameHost.exe`. `GetWindowThreadProcessId` then returns the **host** PID, so naive monitors record every UWP app as "ApplicationFrameHost". The actual app window is a child (commonly `Windows.UI.Core.CoreWindow`) owned by the real app process.

Resolution algorithm:

1. Only if class == `ApplicationFrameWindow` **and** the process image is `ApplicationFrameHost.exe`, call `EnumChildWindows`.
2. Find a child whose PID differs from the frame's PID; prefer class names starting with `Windows.UI.Core.`. Re-query that child's image/path/package. Keep the **frame's** title (the frame owns the title bar text).
3. If no foreign child exists, fall back to the frame host. ActivityWatch's 2026 fix notes the child may not be attached for ~1 s after activation; PowerToys notes minimized frame windows may have no usable child. A 1 s reconciliation poll fixes both.

Sources: Stack Overflow's accepted solutions for [connecting UWP apps to their real process](https://stackoverflow.com/questions/39702704/connecting-uwp-apps-hosted-by-applicationframehost-to-their-real-processes), Microsoft's [WindowsAppSDK issue #329](https://github.com/microsoft/WindowsAppSDK/issues/329), and the [ActivityWatch UWP fix](https://github.com/ActivityWatch/aw-watcher-window/commit/ad9f193).

Do not assume every packaged app is UWP-hosted. Windows 11's new Notepad, Windows Terminal, WinUI 3 / Windows App SDK apps and many Store-distributed Win32 apps create their own top-level windows in their own process; gating on `ApplicationFrameHost.exe` avoids misclassifying them. For packaged desktop apps, optional `GetApplicationUserModelId`/package identity gives a cleaner display name and helps group helper processes.

### 1.4 Elevation, UIPI, protected processes and exclusive fullscreen

- **UIPI (User Interface Privilege Isolation):** medium-integrity processes cannot send window messages to, install hooks in, or UIA-automate higher-integrity processes. Microsoft states that UI Automation cannot drive elevated apps without `UIAccess`; a `UIAccess` manifest requires an Authenticode signature, installation in a secure location such as Program Files, a documented assistive-technology purpose, and launch by an administrator. That is inappropriate for StillOnTask. See [Security Considerations for Assistive Technologies](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview) and the [UAC UIAccess policy](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/user-account-control-only-elevate-uiaccess-applications-that-are-installed-in-secure-locations).
- **What still works:** `GetForegroundWindow`, `GetWindowThreadProcessId` and often `QueryFullProcessImageName` with limited-information rights usually work for same-user elevated windows, because they are read-only and not message-based. They can still fail for protected processes, games with protected windows, system processes, or processes in another session. Design for failure: show "Administrator app (name unavailable)" or the elevated window's caption instead of dropping time entirely.
- **UWP `ApplicationFrameHost` and elevated apps:** always resolved as described above; don't escalate to admin "just to see everything". Running the monitor elevated creates a split-brain with the browser extension (browser stays medium integrity), triggers UAC, and breaks least privilege. Keep StillOnTask `asInvoker` (medium IL).
- **Fullscreen:** exclusive Direct3D games still produce a foreground window/PID in almost all cases, though titles can be blank or generic. [`SHQueryUserNotificationState`](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate) returns `QUNS_BUSY` (full-screen app or Presentation Settings), `QUNS_RUNNING_D3D_FULL_SCREEN` (exclusive D3D), `QUNS_PRESENTATION_MODE`, or `QUNS_ACCEPTS_NOTIFICATIONS`. With Windows fullscreen optimizations, exclusive games often report `QUNS_BUSY` instead of `QUNS_RUNNING_D3D_FULL_SCREEN`; overlays such as the NVIDIA overlay can also trigger `QUNS_BUSY`. Microsoft notes there are no notifications when a fullscreen app starts or stops, so re-check on a timer. PowerToys' 2026 [full-screen detection change](https://github.com/microsoft/PowerToys/pull/45891) treats both `QUNS_RUNNING_D3D_FULL_SCREEN`/presentation mode and the heuristic `QUNS_BUSY` separately. See [`QUERY_USER_NOTIFICATION_STATE`](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state).
- **Virtual desktops:** `GetForegroundWindow` is global, but switching virtual desktops may leave the same foreground window or fire no event. Use [`IVirtualDesktopManager::IsWindowOnCurrentVirtualDesktop`](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ivirtualdesktopmanager-iswindowoncurrentvirtualdesktop) as a best-effort gate; undocumented desktop-enumeration COM interfaces are version-fragile and unnecessary for v1. Poll one window-manager call per second.

## 2. Website / URL detection for browsers

### 2.1 Option comparison

| Method | Coverage / data | Latency & accuracy | Cost / risks | Verdict |
|---|---|---|---|---|
| **(a) Companion extension + native messaging** | Chrome, Edge, Brave, Firefox first; tab URL, pending URL, title, audible, active/focused window, incognito flag, window type, SPA updates. | Event-driven, near-instant; exact committed URL; handles multiple tabs/windows. | Extension must be installed per browser/profile; adds a short-lived native-host process per connection; store review; incognito/private requires explicit user opt-in; enterprise policy can block extensions. | **Primary.** Best accuracy, lowest native footprint, safest data path. |
| **(b) Chrome DevTools Protocol / remote debugging** | Chromium only; tabs/pages including URLs. | Real-time if launched with a debugging port. | Chrome 136+ ignores `--remote-debugging-port`/`-pipe` on the default data dir, so using it would require a **separate browser profile** (no logins/extensions) or a non-default data directory. Any local process can attach and read cookies/page JS/navigate. Firefox 141 removed CDP. | **Reject.** Not feasible for a user's everyday browser; severe security exposure. |
| **(c) UI Automation (address bar)** | All browser windows; visible omnibox value. | Slow and brittle; must poll; can freeze under load; UIA events arrive seconds late. | Chromium class `OmniboxViewViews` (ValuePattern); Firefox AutomationId `urlbar-input`; DOM/tree structure changes per version; localized names unreliable; omnibox may show while editing, hide scheme/path, or be empty on new tab; blocked on elevated browsers by UIPI. UIA traversal spikes browser CPU (documented Firefox freezes/CPU issues). | **Fallback only**, in a worker with a hard timeout. |
| **(d) Browser history SQLite** | Recently committed URLs from `History` (Chromium) / `places.sqlite` (Firefox). | No live tab switch, no focus/audible/current-tab state; only navigation entries. | DBs are locked while the browser runs; WAL/journal must be copied or opened read-only/immutable with consistency risk; multi-profile discovery; large files (108.9 MB here); reads entire browsing history → privacy and AV/credential-stealer heuristics. | **Reject for v1.** Do not read history. |
| **(e) Window-title parsing** | `GetWindowTextW` caption, e.g. `"Title - Google Chrome"`. | Page titles are arbitrary, localized, SPA-updated and spoofable; title alone rarely contains the URL/domain; YouTube titles change live. | Can misattribute time to a wrong domain and undermines limit enforcement. | **Display only.** Never classify a site/domain from title in v1. |
| **(f) WebExtension alone** | Browser tabs only. | Same as (a) for pages, but none of the system-wide data. | Cannot see native apps/games, system focus, other browsers without separate installs, idle/lock/power; extension storage is separate from native limits. | **Not sufficient alone**; good as the page-sensing half of (a). |

### 2.2 Primary: WXT extension + native messaging

**Extension surface (MV3).** Least-privilege starting manifest for both Chromium and Firefox builds:

```json
{
  "manifest_version": 3,
  "name": "StillOnTask Companion",
  "permissions": ["tabs", "nativeMessaging"],
  "optional_permissions": ["storage", "scripting"],
  "optional_host_permissions": ["https://www.youtube.com/*"],
  "background": { "service_worker": "background.js" },
  "incognito": "spanning",
  "browser_specific_settings": { "gecko": { "id": "stillonTask@arudchayan.dev", "strict_min_version": "140.0" } }
}
```

- **`tabs`** is needed to read `Tab.url`, `Tab.pendingUrl`, `Tab.title` and `favIconUrl`; `Tab.audible`/`muted`, `active`, `status`, `windowId` are on the `Tab` object (Chrome docs; Firefox/MDN equivalent). `tabs.query()` itself works without it, but the sensitive fields are scrubbed. See [Chrome tabs API](https://developer.chrome.com/docs/extensions/reference/api/tabs) and [MDN tabs](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/API/tabs).
- **`nativeMessaging`** is required for `runtime.connectNative()`; content scripts cannot call it directly. The service worker validates `sender.origin` if any content-script messaging is added. See [Chrome native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging). WXT should emit browser-specific manifests from one codebase: Chromium builds use a `service_worker`, while Firefox MV3 builds use an event page/background script and omit Chrome-only keys such as `incognito` when unsupported.
- **`windows` API** gives `focused`, `incognito`, `alwaysOnTop`, `state` and optional populated tabs. `WindowType` values include `normal`, `popup`, and deprecated `app` (extensions only see their own `app` windows), so PWA window classification needs prototype testing rather than assumptions. See [Chrome windows API](https://developer.chrome.com/docs/extensions/reference/api/windows).
- **`incognito: "spanning"`** (default) shares one extension process and passes an incognito flag; split mode isolates storage. Either way, Chrome/Edge will not run the extension in incognito unless the user enables **Allow in Incognito**; `extension.isAllowedIncognitoAccess()` reports it. Firefox private windows similarly require **Run in Private Windows**. Treat incognito/private as **off by default and never persisted**; if the user enables access, count only at domain level or skip entirely per settings. See [Chrome incognito manifest key](https://developer.chrome.com/docs/extensions/reference/api/extension) and the [incognito docs](https://developer.chrome.com/docs/extensions/reference/manifest/incognito).
- **MV3 service-worker lifetime:** the worker terminates after ~30 s idle, but since Chrome 105 an open `runtime.connectNative()` port keeps it alive; if the host exits/crashes the port closes and the worker terminates after timers complete — call `connectNative()` again in `onDisconnect`. Register `tabs.onActivated`, `tabs.onUpdated` (filter `changeInfo.url/title/audible/status`), `windows.onFocusChanged` and `runtime.onStartup` at top level. A 5–15 s heartbeat while focused keeps tab freshness bounded. See [Chrome extension service-worker lifecycle](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle). Firefox MV3 uses an event page/background script; verify port keep-alive separately.
- **What the extension sends:** `{v, browser, profileKey?, windowId, windowFocused, incognito, tab:{id,url,pendingUrl,title,audible,status}, at}`. It should send **only** when a browser window is focused or its tab state changes, plus a slow heartbeat. The native core still gates on the actual OS foreground process, so a stale browser observation can never count while a game or terminal is foreground. Multiple profiles produce multiple native-host connections; keep the freshest observation per browser family and matching window focus.

**Native host.** Prefer a `--native-host` mode of the same signed `StillOnTask.exe` over shipping a second executable: it reduces installer size and keeps the validated protocol in one codebase. The browser launches it per connection and talks over `stdin`/`stdout` with a 32-bit native-endian length prefix plus UTF-8 JSON (Chrome: 1 MB host→browser, 64 MiB browser→host max; keep messages under 64 KB). Never write logs to stdout. The first argument identifies the caller (Chrome: `chrome-extension://<id>/` origin; Firefox: manifest path and add-on ID); log/ignore unexpected types. On start, the host connects as a client to the main app's per-user named pipe (e.g. `\\.\pipe\StillOnTask.<sid>`), forwards validated observations, and exits on EOF/disconnect. If the tray app is not running, reply `{ok:false,error:"app_not_running"}` and exit; the extension reconnects on its next event, or the user can start the app. The pipe server verifies the connecting PID's image path is our signed `StillOnTask.exe` under the install directory and that it is in the same session/user; the tray app needs no network listener. The extension service worker forwards the app's "give me current tab" request to `runtime` tab APIs and returns the reply.

**Host registration on Windows.** Manifests live in a per-user directory (e.g. `%LOCALAPPDATA%\StillOnTask\native-hosts\`); each registry key's default value points to the manifest JSON. Installer/uninstaller writes/removes these under HKCU (no admin):

| Browser | Registry key(s) to write / that the browser reads | Manifest allowlist field |
|---|---|---|
| Chrome / Chromium | `HKCU\Software\Google\Chrome\NativeMessagingHosts\<name>` (Chromium's own key is `HKCU\Software\Chromium\NativeMessagingHosts\<name>`); Chrome queries 32-bit then 64-bit registry view. | `allowed_origins: ["chrome-extension://<id>/"]` |
| Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\<name>`; Edge also falls back to Chromium/Chrome keys. If listed in both Edge Add-ons and Chrome Web Store, include **both** extension IDs in one manifest (Edge reads only the first registry location it finds). | `allowed_origins` |
| Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\<name>` (third-party installers use this; Brave also commonly falls back to Chrome's key — verify on target versions). | `allowed_origins` |
| Vivaldi | `HKCU\Software\Vivaldi\NativeMessagingHosts\<name>` (commonly also falls back to Chrome's key). | `allowed_origins` |
| Opera / Arc | Chromium-based, but no official Windows native-messaging registry documentation was confirmed in this research. Test Chrome-key fallback and any vendor-specific key; otherwise list as unsupported in v1. | `allowed_origins` |
| Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\<name>`; Firefox checks HKCU 64-bit, then HKLM 32-bit, then HKLM 64-bit. | `allowed_extensions: ["stillonTask@arudchayan.dev"]` (must match explicit `browser_specific_settings.gecko.id`) |

Sources: [Chrome native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging), [Edge native messaging](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging), [MDN native messaging](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging), [MDN native manifests](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests), and third-party host installers such as [Bitwarden's browser path map](https://github.com/bitwarden/clients/blob/master/apps/desktop/src/main/native-messaging.main.ts). `allowed_origins` cannot contain wildcards. Host manifests are separate from the extension manifest; a browser validates the host manifest at launch.

**Security review of the bridge.** The manifest pins extension IDs, so other extensions cannot invoke the host. The native host's stdio pipe is private to the browser process. StillOnTask's pipe is current-user/session only, rejects remote clients, verifies the client executable and rate-limits messages. The main app treats URL/title as untrusted strings: parse with a strict URL parser, discard `javascript:`/`data:`/`chrome:`/`file:` from page rules (map non-http(s) to browser-app), cap title length, never render HTML from titles, and never make network requests. Extension permissions should stay at `tabs` + `nativeMessaging`; any content script for YouTube is optional and site-specific, enabled only after onboarding explains why.

### 2.3 Why not CDP, UIA or history in more detail

- **CDP:** Chrome's [March 2025 security change](https://developer.chrome.com/blog/remote-debugging-port) makes `--remote-debugging-port`/`--remote-debugging-pipe` ineffective on the default data directory from Chrome 136, exactly because infostealers used the port to read cookies. Enabling it would force a fresh profile with different encryption keys and none of the user's logins. The port is also an unauthenticated local attack surface (any local process can attach). Firefox's experimental CDP was deprecated in 129 and [removed in Firefox 141](https://fxdx.dev/cdp-retirement-in-firefox/); only WebDriver BiDi with remote-agent flags remains, which is an automation interface, not a passive monitor. This is a dead end for v1.
- **UIA:** Chromium browsers expose the omnibox as `OmniboxViewViews` with `ValuePattern`; Firefox uses AutomationId `urlbar-input` under `nav-bar`. A 2026 write-up found different display forms (Chrome often hides `https://` and the path, Edge shows the full URL/`file:` paths) and that UIA focus events can arrive seconds late; Windows' own UIA docs and reports show slow reads can hang or spike browser CPU. See [reading the address bar with UI Automation](https://reflectandbuild.com/blog/reading-the-address-bar-with-ui-automation/), [FlaUI #391](https://github.com/FlaUI/FlaUI/issues/391), and [Stack Overflow's UIA URL/CPU reports](https://stackoverflow.com/questions/51147338/url-capture-in-browser-using-ui-automation-framework-makes-browser-cpu-to-go-hig). If used at all: one worker thread with COM, cache the address-bar element per HWND, re-resolve after browser restart/version update, hard timeout (e.g. 150 ms) and a circuit breaker that disables UIA for a minute on timeout. On elevated browser windows it will fail — accept the app-level fallback rather than requesting UIAccess.
- **History SQLite:** Chrome's `History` is locked while running; journal modes differ (this machine showed a rollback `History-journal`, Firefox uses WAL). `immutable=1` ignores the WAL and can return stale rows or `SQLITE_CORRUPT` if the file changes; `nolock=1` only helps rollback-journal DBs; the robust method is copying the DB plus `-wal`/`-shm` into a temp folder and opening the copy read-only, which costs I/O and still tells you nothing about the focused tab, audible state or tab switches. See [Bypass SQLite exclusive lock](https://www.codejam.info/2021/10/bypass-sqlite-exclusive-lock.html), [Mozilla bug 1285041](https://bugzilla.mozilla.org/show_bug.cgi?id=1285041), and [WAL-safe browser evidence opening](https://docs.rs/browser-core/latest/src/browser_core/sqlite.rs.html). For a privacy-first app, reading the user's entire browsing history is the wrong default and looks like credential-stealer behavior to security products.
- **Title parsing:** `GetWindowTextW` captions are controlled by the page (a malicious page can call itself `"GitHub - Google Chrome"`), omit the domain, are localized, and lag SPA navigation. Use titles for display only.

### 2.4 Primary + fallback state machine

1. **Foreground app is not a supported browser** (`chrome.exe`, `msedge.exe`, `firefox.exe`, `brave.exe`, etc.): page data is irrelevant; track the app/game.
2. **Browser foreground, fresh extension observation (<3 s, same browser family):** use the page target from the exact URL. This covers tabs, SPA navigation and most PWAs. If the observation is older than 3 s, send a refresh request; mark the hex as stale after ~10 s.
3. **Browser foreground, no extension / stale / incognito disallowed:** try optional UIA fallback for up to 150 ms; if it yields an http(s) URL, use it as a low-confidence page target. Otherwise track at **browser-app level** (`chrome.exe` / `msedge.exe` / `firefox.exe`) and surface a non-nagging "Enable site tracking" link. Do **not** guess from the title.
4. **Extension connects again:** immediately replace the app-level segment with the page target; close the previous segment at the observation timestamp, not at the next poll, to avoid misattributing the gap.

This guarantees site limits never silently mis-attribute a title or block the wrong page. Overstay already proves the WXT/TypeScript codebase for tabs/limits/blocking can be reused for the companion extension and optional page-level enforcement.

### 2.5 Normalizing sites, pages and content

Use a real URL parser plus the Public Suffix List (PSL) snapshot bundled with the app (Overstay uses `tldts`; Rust equivalents include PSL-backed crates). Never regex a URL. Normalization pipeline:

1. Require `http`/`https` for page rules; lower-case scheme/host, strip credentials, default ports, fragments and tracking parameters (`utm_*`, `gclid`, `fbclid`, `si`, etc.).
2. IDN → Unicode display + ASCII/punycode comparison key; strip a leading `www.`; keep other subdomains for host-level rules, derive registrable domain (eTLD+1) for site-level totals (`mobile.twitter.com` → `twitter.com`, `developer.mozilla.org` → `mozilla.org`).
3. Apply user-defined **aliases/grouping** (`x.com` + `twitter.com`, `youtu.be` + `youtube.com` + `m.youtube.com`). Do not hardcode Twitter→X; make groups user-editable, as Overstay does.
4. Extract **content keys** only for pages where it matters, dropping all other query parameters/path detail:
   - **YouTube:** `watch?v=<videoId>` (ignore `t`, `feature`, `pp`, `si`), `list=<playlistId>`, `/shorts/<id>`, `/playlist?list=<id>`, `/live/<id>`, channel forms `/@handle`, `/channel/UC…`, `/c/…`, `/user/…`; `youtu.be/<id>` → video. Keys: `yt:video:<id>`, `yt:playlist:<id>`, `yt:channel:<id-or-handle>`.
   - **Google Docs/Sheets/Slides:** `docs.google.com/{document|spreadsheets|presentation}/d/<docId>/…` → `gdoc:<type>:<id>`.
   - **GitHub:** `/<owner>/<repo>` excluding reserved roots (`settings`, `notifications`, `explore`, `search`, `marketplace`, `orgs`, `pulls`, `issues`); optional route class (`/pull/`, `/issues/`, `/blob/`).
   - **Other docs/learning tools:** URL path prefixes, not title heuristics; e.g. `docs.rs/<crate>`, `developer.mozilla.org/en-US/docs/...`, `learn.microsoft.com/en-us/...`.
5. **Matching precedence:** user exact-page/content-key rule → user channel/playlist rule → user path-prefix rule → user domain/group rule → built-in app/site default → uncategorized. A rule should carry `category` (e.g. Learning, Social, Entertainment, Work, Communication, Game) and optional `counts_toward` limit group; a YouTube channel allowlist can mark a channel as Learning while the rest of YouTube remains Entertainment/uncategorized.

### 2.6 Distinguishing "YouTube study" from "YouTube entertainment"

There is no reliable, general classifier hidden in the URL: `/watch?v=…` can be a lecture, a music video or a livestream; Shorts are almost always short-form; ads can appear inside any video. The defensible signals, cheapest first:

| Signal | Source | Strength | Caveats |
|---|---|---|---|
| Domain/path (`youtube.com/watch`, `/shorts`, `/feed`, Music vs main) | URL | High for coarse mode (Shorts/feed vs watch); low for study vs entertainment. | A lecture and a prank video share `/watch`. |
| Exact video/playlist/channel keys | URL, optional page script | High for user rules ("this playlist is my course", "this channel is allowed"). | User must curate; channel handles appear in URL/channel pages, channel ID is in page metadata. |
| Tab title | `tabs.title` | Low–medium. | Page-controlled, changes per video, truncated, localized, can contain clickbait; not trustworthy for classification. |
| Audible flag | `tabs.audible` | Medium as "playing sound in last couple of seconds". | Muted/quiet video shows false; UI sounds/ads can show true; not proof of watching. |
| Active playback (`!video.paused && !video.ended && currentTime` advancing, `document.visibilityState`) | Optional YouTube content script (DOM `<video>`) | High for watching vs paused/idle. | Requires optional host permission + content script; YouTube DOM changes can break it; not available in other browsers without separate port. |
| Video category / channel metadata (`Education`, `Science & Technology`, `Howto & Style`, `Entertainment`, `Gaming`, `Music`; channel ID) | Optional YouTube content script reading microformat/meta tags (`<meta itemprop="genre">`, `<link itemprop="channelId">`, player metadata); community extensions read `ytInitialPlayerResponse` / microdata. | Medium. | Coarse, creator-selected, localized, ads/trailers can mislabel; reading page JS objects needs MAIN-world injection or DOM metadata, adding fragility and store-review scrutiny. See [YouTube Diet](https://github.com/peterbi/youtube-diet) and [focusfeed](https://github.com/kanmingxu00/focusfeed) for community implementations of category/channel heuristics. |
| User allowlists/overrides | Product UI | Very high (reflects actual intent). | Needs good onboarding and a quick "always allow this channel/playlist" action from the dashboard/popup. |
| Local ML/heuristics on title/description | Extension-local model | Low–medium. | False positives/negatives on nuanced content; adds size/complexity; not needed in v1. |

**Recommended v1 product rule:** default YouTube to a single site/category, and let the user mark saved **channels or playlists as Learning** (with URL/video overrides) from the extension popup or dashboard. Count playback time for page-level rules using the optional content script when enabled; otherwise use focused-tab time (and document that a paused tab still counts while focused unless content-script playback is enabled). If product wants a zero-config heuristic, use category metadata only as a **suggestion** ("This channel is categorized Education — mark as Learning?") and never silently enforce limits on an inferred label. Do not log watch history: content keys used by user rules may be stored locally, but aggregated time buckets should be persisted at domain/category level unless the user opts in to per-channel stats. A block page can be invoked by the extension on navigation when the rule and extension are active; otherwise StillOnTask can only nudge at the native layer.

## 3. Games and other application types

### 3.1 Identifying games, launchers, Electron/CEF apps, PWAs, remote desktop and multi-monitor cases

| App type | Detection approach | Notes |
|---|---|---|
| Classic Win32 games/apps | Foreground PID → path → basename + version info (`FileDescription`/`ProductName` from the exe's version resource, read offline) | Longest-prefix path mapping and known-exe overrides cover helper processes. Games launched from Steam may run as `game.exe` with no Steam in the name. |
| Steam games (AppID) | Discover Steam root (`HKCU\Software\Valve\Steam` `SteamPath`/`InstallPath`), parse `steamapps\libraryfolders.vdf` for library folders, parse each `steamapps\appmanifest_<appid>.acf` for `appid`, `name`, `installdir`; index `<library>\steamapps\common\<installdir>` → AppID. Match resolved exe path by longest directory prefix. | ACF/VDF are Valve's key-value text format widely parsed by third-party tools (e.g. [`steam-acf2json`](https://github.com/zsnmwy/steam-acf2json)); treat format as unofficial and refresh lazily. `steam_appid.txt` is a dev helper, not reliable for installed games. Fallback: exe version info + user override. |
| Game launchers | Treat `steam.exe`, `steamwebhelper.exe`, `EpicGamesLauncher.exe`, `GalaxyClient.exe`, `Battle.net.exe`, `EADesktop.exe`, `RiotClientServices.exe`, `XboxPcApp.exe` as launcher apps, not games. | When the game takes foreground, the game's own exe is observed. Don't carry launcher mapping to child games without a path match. |
| Electron / CEF apps (Discord, Slack, Teams, VS Code, Steam client) | Foreground top-level window belongs to the browser/main process (e.g. `Discord.exe`, `slack.exe`, `Code.exe`, `steamwebhelper.exe`). Map known exes to app identities and categories; resolve UWP-hosted variants for Teams if packaged. | App-level tracking only; reading channel/server names from titles is unnecessary and privacy-sensitive. Electron renderer children rarely own the top-level window, but classify any process in a known app's install path by longest prefix. |
| Installed PWAs / Chrome apps | Foreground exe is `chrome.exe`/`msedge.exe`; extension still sees the PWA tab/window URL. Chrome's windows API marks `type: "app"` as deprecated/limited, and PWA windows may appear as `normal`/`popup`; native side cannot reliably distinguish without the extension. | If a fresh extension observation exists, page/site rules apply (YouTube PWA behaves like YouTube). Without the extension, classify as browser-app; prototype PWA behavior for YouTube Music/Google Docs PWAs before claiming support. |
| Remote Desktop / Windows App | Foreground `mstsc.exe` / `msrdc.exe` → Remote Desktop app. WTS notifications tell you about local session transitions. | The local monitor sees only the client; remote content is invisible. If StillOnTask also runs on the remote host, both sides could count separately — document as out of scope for v1. |
| Virtual desktops | `GetForegroundWindow` + `IVirtualDesktopManager::IsWindowOnCurrentVirtualDesktop`; watchdog poll catches desktop switches that emit no WinEvent. | Don't enumerate desktops with undocumented COM interfaces. Pause counting while the foreground window is not on the current desktop. |
| Multiple monitors | `GetForegroundWindow` is global; use `MonitorFromWindow` for fullscreen checks. | A fullscreen video playing on monitor 2 while the user types on monitor 1 is **background audio**, not active time. Count only foreground app; optionally surface "media playing" separately. |
| Always-on-top / PiP players | Check `GWL_EXSTYLE & WS_EX_TOPMOST`, window bounds, process/path. | If the user focuses another app, the PiP player is no longer foreground even though visible. Track foreground app; audio session + browser `audible` can drive an optional background-media indicator, not active time. Some PiP windows report their parent browser process while extension's active tab differs; accept app-level or browser-level plus media flag. |
| Fullscreen video players / games | `SHQueryUserNotificationState` in `{QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN, QUNS_PRESENTATION_MODE}` plus window-rect coverage of its monitor; foreground path is known player/game/browser. | Required for both passive-media accounting and nudge deferral (§4, §7). GPU fullscreen optimizations mean false positives/negatives exist; never rely on it alone for security decisions. |

### 3.2 Anti-cheat constraints: observe externally, never hook/inject/overlay

Competitive games run kernel/user anti-cheat (Vanguard, Easy Anti-Cheat, BattlEye, Ricochet, FACEIT, etc.) that scan for hooks, injected DLLs, overlays, debug privileges and abnormal process access. Riot's Vanguard, for example, is a required background service for Riot titles ([Riot support](https://support-valorant.riotgames.com/hc/en-us/articles/360044648213-Understanding-Riot-Vanguard)). Even prominent vendor overlays (Discord, NVIDIA) rely on special arrangements and still get blocked in some titles. An unknown unsigned app doing any of the following risks game launch failure, kicked sessions or account bans, and would be indistinguishable from cheat/overlay software:

- **Do not:** install global `SetWindowsHookEx` keyboard/mouse/message hooks; create remote threads, inject DLLs, `ReadProcessMemory`/`WriteProcessMemory`, or attach debuggers; use `SeDebugPrivilege`; hook Direct3D/OpenGL/Vulkan/DXGI present functions; draw into games via overlay injection; use raw input or synthetic input; install kernel drivers; ship a topmost full-screen overlay for games.
- **Do:** use documented external, read-only Win32 APIs — foreground window/PID/path/class/title, window rect/monitor, `SHQueryUserNotificationState`, WTS/power/idle APIs, and Core Audio session enumeration (PID/state/peak only, never audio samples). Access only the minimum rights (`PROCESS_QUERY_LIMITED_INFORMATION`). Sign the binary and avoid obfuscation/packers. If Windows exposes only a protected process, record the window/title-level fallback and move on.
- **Overlay policy:** even an external `WS_EX_TOPMOST | WS_EX_NOACTIVATE` window cannot reliably render over exclusive fullscreen and may cause mode issues or be flagged. **No overlay during games or fullscreen video.** Queue nudges; show a pre-game summary or post-game/alt-tab nudge. Tray icon/badge updates are invisible and safe. For strict limits, warn before launch or between matches, or use page-level blocking in the browser companion (Overstay already does this for sites). If the product later wants a game overlay, it should be a separate opt-in integration with anti-cheat vendors, not part of the base monitor.
- **Test matrix:** at least one Vanguard title, one EAC title, one BattlEye title and a plain Steam game; verify no new anti-cheat warnings and no blocked launches with the monitor running, elevated and non-elevated. Some anti-cheat drivers may block `OpenProcess` path queries even for signed apps; design for that fallback.

### 3.3 Media playback detection via Windows audio sessions

Core Audio exposes per-session state without capturing audio:

1. On a worker thread with COM initialized (MTA), get the default render endpoint via `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eConsole)`, activate [`IAudioSessionManager2`](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessionmanager2) on the `IMMDevice`, call [`GetSessionEnumerator`](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-getsessionenumerator) and walk `IAudioSessionEnumerator::GetSession`.
2. `QueryInterface` each session for [`IAudioSessionControl2`](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessioncontrol2) → [`GetProcessId`](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid) (returns `AUDCLNT_S_NO_SINGLE_PROCESS` for cross-process sessions; use the returned initial PID) and `IAudioSessionControl::GetState`: [`AudioSessionStateActive`](https://learn.microsoft.com/en-us/windows/win32/api/audiosessiontypes/ne-audiosessiontypes-audiosessionstate) means at least one stream is actually running; `Inactive` means streams exist but stopped; `Expired` means none. Ignore the system-sounds session (`IsSystemSoundsSession`) for media logic.
3. For loudness, use [`IAudioMeterInformation`](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudiometerinformation): activate it on the endpoint via `IMMDevice::Activate`, or query the session object where the OS exposes it (verify per-session activation in the prototype). [`GetPeakValue`](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nf-endpointvolume-iaudiometerinformation-getpeakvalue) returns a 0.0–1.0 peak measured over the previous device period. An endpoint meter includes all sessions, so for per-app evidence prefer session metering or correlate with `Active` + extension playback state. `Active` alone does not prove audible sound: browsers can keep streams running while paused/silent. Hardware peak meters may work in exclusive mode; software peak meters report 0.0 in exclusive mode.

Caveats: session enumeration may lag newly created sessions (`GetSessionEnumerator` is not notified of all sessions reported through `IAudioSessionNotification`), so re-enumerate on a low-frequency timer or subscribe to notifications; switch audio devices triggers re-enumeration. Exclusive-mode/ASIO audio (some games) may be invisible or unmetered. Enumerate only every 2–5 s and only while a browser/media app is foreground (or while validating passive media); pause when locked/suspended. This costs a few milliseconds of COM work, not a polling storm. Privacy: only PIDs, session state and peak values are observed; no audio content, no capture, no storage of sound.

## 4. Activity, idle, session lock/unlock, sleep and RDP

### 4.1 Signals

| Signal | API / message | Meaning for accounting |
|---|---|---|
| User input idle time | [`GetLastInputInfo`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo) (`LASTINPUTINFO.dwTime`, 32-bit tick) | Session-specific last input tick; poll once per second. It measures **input recency only**, not whether content is being watched/read. No keystrokes are exposed — benign and AV-safe (unlike a keyboard hook). |
| Session lock/unlock, remote connect/disconnect, logoff | [`WTSRegisterSessionNotification`](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsregistersessionnotification) + [`WM_WTSSESSION_CHANGE`](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change) (`WTS_SESSION_LOCK/UNLOCK`, `WTS_REMOTE_CONNECT/DISCONNECT`, `WTS_CONSOLE_CONNECT/DISCONNECT`) | Immediate stop at lock/disconnect; resume only after unlock/connect and fresh input/foreground. Register with `NOTIFY_FOR_THIS_SESSION`; unregister before window destruction; references are counted. |
| Suspend/resume | [`WM_POWERBROADCAST`](https://learn.microsoft.com/en-us/windows/win32/power/wm-powerbroadcast): `PBT_APMSUSPEND` (flush within ~2 s), `PBT_APMRESUMEAUTOMATIC`, `PBT_APMRESUMESUSPEND` | Flush DB on suspend; reset monotonic baseline on resume; never credit the sleep gap. `PBT_APMRESUMEAUTOMATIC` is delivered on every resume; `PBT_APMRESUMESUSPEND` only when resumed by user input. These broadcasts are not delivered to message-only windows, so use a hidden top-level window. |
| Screensaver / locked / inactive session | `SHQueryUserNotificationState` → `QUNS_NOT_PRESENT` | Covers screensaver, lock screen, non-active Fast User Switching session; useful as a cross-check if WTS events are missed. |
| Media playing | `tab.audible`, optional content script `<video>` state, Core Audio session `Active` + peak | Distinguishes passive watching from idle; see §4.2. |

### 4.2 Active-time accounting and the passive-watching exception

The critical trap: `GetLastInputInfo` marks a user idle after N seconds of no keyboard/mouse input, but a person watching a 90-minute lecture fullscreen may not touch the mouse. If StillOnTask only counted "idle < threshold", it would credit one minute and stop. Overstay already exposes this exact setting (`countAudibleWhenIdle`, default idle 60 s in code) for browser tabs. System-wide, the equivalent needs stronger evidence:

- **User-active:** idle time < `idle_threshold` (default 60–90 s, configurable 30–600 s) **and** session unlocked/connected and not suspended **and** foreground target valid. When idle is first detected, close the active segment at `last_input_at` (now − idle time), mirroring Overstay's `endAt = now − idleSeconds` correction, so the threshold window isn't over-credited. If another event or input arrives before then, normal switching applies.
- **Passive-watching (opt-in, default on with sensible limits):** session unlocked/connected and not suspended; same foreground target continuously; foreground window covers its monitor (fullscreen) **and** QUNS is `QUNS_BUSY`/`QUNS_RUNNING_D3D_FULL_SCREEN`; and media evidence is continuous: for browsers, optional YouTube/DOM playback state advancing or `tab.audible` (weaker) or audio `Active` with peak above a small threshold; for native players/games, audio session `Active` + peak > threshold. Count these seconds as `passive_seconds` separately from `active_seconds`; limit groups can include or exclude passive time (e.g., entertainment video limits include it; learning limits might too). Require revalidation every 2–5 s and cap a continuous passive run (e.g., 3 hours) before forcing an input check, so a left-running video doesn't accumulate overnight. Paused/buffering/ended playback without audio stops passive mode.
- **Background media:** if audio is active but its process is not foreground (or the app is on another virtual desktop / minimized), do **not** add active or passive time. Optionally display a "media playing" status and expose a separate `media_seconds` metric; users may want limits on background music but that is a distinct product decision, not foreground active time.
- **Unknown/idle app:** if the target cannot be identified, use `Unknown` bucket (or browser-app fallback); never drop time silently or assign it to the previous app after a long gap.

Clocks and edge cases:

- Use a monotonic clock (`QueryPerformanceCounter` / `Instant`) for all intervals. Batch elapsed time per 1 s tick; clamp a tick's catch-up to ~2 s (Overstay uses a 2-minute heartbeat cap; a 1 s tick can use a smaller cap) and cut the segment on suspend/lock. Store local-date/hour buckets derived from wall-clock UTC + user time zone at bucket close; handle DST fall-back by keying on local date+hour (the repeated hour merges, which is acceptable for limits; document it).
- `GetLastInputInfo.dwTime` is a 32-bit tick that wraps every ~49.7 days and Microsoft warns it is not guaranteed monotonic (raw input vs desktop thread timing, `SendInput` tick assignment). Compute elapsed with unsigned 32-bit arithmetic (`(nowTick32.wrapping_sub(dwTime))`), sanity-check against a `GetTickCount64`-based idle bound and clamp to `[0, 49 days]`; treat a jump backwards as recent activity rather than a huge idle value. Handle `GetLastInputInfo` failure by keeping the previous state.
- **Locked/asleep/disconnected states:** stop attribution at the instant of `WTS_SESSION_LOCK`, `WTS_REMOTE_DISCONNECT`/`WTS_CONSOLE_DISCONNECT`, `PBT_APMSUSPEND`, or `QUNS_NOT_PRESENT`; flush immediately. On `WTS_SESSION_UNLOCK`, `WTS_REMOTE_CONNECT`/`WTS_CONSOLE_CONNECT`, `PBT_APMRESUME*`, reset `last_tick = now`, re-read foreground after a short settle (Explorer/desktop may need a moment), and require fresh input or media evidence before counting.
- **Fast user switching / RDP:** if the session is inactive, QUNS reports `QUNS_NOT_PRESENT`; WTS notifications handle local lock/disconnect. Our process stays in its session; never count while another user is active. Re-validate every tick via a cheap session flag updated by WTS + QUNS.
- **Session 0 note:** none of this works from a Windows service because services cannot interact with the user's desktop since Vista ([Interactive Services](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services)). Session/power monitoring belongs in the user-session agent.

## 5. Technology stack and footprint benchmark

### 5.1 Reported measurements (Windows unless noted)

| Stack / sample | Memory (Windows, private working set unless noted) | Binary / installer | Other reported numbers | Source |
|---|---|---|---|---|
| Rust native custom UI, UI-only sample | **8.80 MiB** idle; JS variant 9.45 MiB | 1.94 MiB exe | Windows 11; single process (no WebView) | [rwg desktop comparison](https://rwg.rs/desktop-comparison/) |
| **Slint 1.18 (Rust, software renderer)** desktop-integrated sample | **10.07 MiB** median (9.0 MiB in earlier UI-only series) | 12.86 MiB exe (UI-only series) | GPUI bare 14.23 MiB; idle CPU <0.11% of a core in historical series; measured on Windows Server 2022/Windows VMs | [HeyVasily/rust-desktop-comparison](https://github.com/HeyVasily/rust-desktop-comparison), [rwg.rs](https://rwg.rs/desktop-comparison/) |
| egui/eframe 0.37 (GPU default) | 30.92 MiB (26.9 MiB UI-only series) | 13.93 MiB exe | GPU/driver memory can be much larger: a Linux rewrite reported egui ~135 MB RSS vs Slint software renderer ~30 MB; another two-viewport WGPU probe hit ~185–189 MB PWS | [HeyVasily](https://github.com/HeyVasily/rust-desktop-comparison), [Trystan Sarrade](https://trystan-sarrade.com/article/rust-gui-135mb-to-30mb-egui-to-slint/), [rust-ui-benchmark-windows](https://github.com/kkRelation/rust-ui-benchmark-windows) |
| Qt Widgets (C++) | 18.41 MiB (range 18.41–46.65) | 0.08 MiB exe excluding Qt DLLs | Retained native widgets; package must include Qt DLLs | [HeyVasily](https://github.com/HeyVasily/rust-desktop-comparison) |
| **Tauri 2 + WebView2** | **108.0 MB** empty window vs Electron 103.3 MB (5-run medians); 127.37 MiB in desktop-integrated series; 127 MB idle app in another benchmark | 8.1–10 MB download/installed; exe 8.19 MiB plus system WebView2 | Launch to restored view 702 ms vs Electron 614–678 ms; memory includes WebView2 browser/GPU/renderer processes. On macOS, Tauri is 59.5 MiB idle vs Electron 86 MiB, bundle 7.3 MiB vs 268.7 MiB | [lleg.dev](https://lleg.dev/posts/electron-vs-tauri-empty-window-memory/), [HeyVasily](https://github.com/HeyVasily/rust-desktop-comparison), [Genbeya](https://genbeya.fyi/docs/architecture/runtimes/), [Wolinski](https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html) |
| **Electron 45** | **103.3 MB** empty window; 120–139 MB idle for sample apps; 103 MB class of workload in another test | 110–113 MB download, 387 MB installed (Genbeya); 268.7 MiB app bundle (macOS) | 614–678 ms launch to restored view; ~86 MiB idle on macOS for a minimal app | [lleg.dev](https://lleg.dev/posts/electron-vs-tauri-empty-window-memory/), [Genbeya](https://genbeya.fyi/docs/architecture/runtimes/), [Wolinski](https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html) |
| .NET 10/11 NativeAOT | Console hello world **9.3 MB** WS; minimal API 22.1–22.5 MB WS (vs ~48–50 MB JIT) | Console 2.11–2.18 MB single exe; API 11.63–12.04 MB | 51–56 ms start-to-exit console, 189–203 ms to first API response; an older .NET 8 preview WinForms AOT sample exe was ~28 MB (trimming was not officially supported at that time); experimental WPF AOT fork: **56.1 MB** RSS, 63 MB output, 136 ms startup vs 652 ms JIT | [csharp-coder.com](https://www.csharp-coder.com/2026/11/native-aot-dotnet-11.html), [SmallestDotnetHelloWorlds](https://github.com/AustinWise/SmallestDotnetHelloWorlds), [wpfaot](https://github.com/lezzi/wpfaot) |
| C++ Win32 (no UI framework) | ~5–10 MiB estimated (no exact published sample found; bounded by Rust 8.8 / Slint 10.1 measurements) | ~0.5–2 MB exe estimated | Requires manual memory safety; fastest raw footprint; higher UI/build cost | Estimate (label clearly; validate in prototype) |
| Go + native Windows bindings | ~12–25 MiB estimated | ~8–20 MB static exe estimated | Runtime/GC baseline; tray/UI libraries less mature; no published apples-to-apples Windows tray benchmark found | Estimate (low confidence) |
| ActivityWatch | `aw-server` ~**70 MB** RAM on one maintainer's machine; watchers "a few MB each"; multi-process + web UI | N/A (multi-process Python/Rust mix) | Issues report high CPU after days (#262, #296) and RAM growth (#283/#113) — architecture cautionary tale | [ActivityWatch forum](https://forum.activitywatch.net/t/low-level-performance-measurements/343), [issue #262](https://github.com/ActivityWatch/activitywatch/issues/262), [issue #296](https://github.com/ActivityWatch/activitywatch/issues/296), [aw-server-rust #113](https://github.com/ActivityWatch/aw-server-rust/issues/113) |
| RescueTime / Cold Turkey | No authoritative published RAM/CPU figures found in accessible sources during this research. Treat any unsourced number as rumor and measure personally if a competitive baseline is required. | — | — | Not available |

**What the data means.** On Windows, **Tauri is not a lightweight escape from Electron**: WebView2 brings a full Chromium browser process tree (browser, GPU, renderer, network, crashpad) and the empty-window private working set is ~103–127 MiB, roughly the same as Electron, even though the installer is an order of magnitude smaller. Any architecture that renders HTML/CSS in a WebView cannot meet a ~12–20 MiB RAM target. The only measured stacks in the 8–15 MiB range are native-rendered: custom CPU-drawn Rust UI (~8.8 MiB), Slint software renderer (~10 MiB), GPUI bare (~14 MiB). GPU-based native toolkits (egui default) start around 30 MiB and can balloon with driver/swapchain allocations depending on backend and window count. .NET NativeAOT can make a 9 MB console app, but WinForms/WPF add tens of MB and tooling maturity (WinForms trimming unsupported; WPF AOT fork experimental) makes it riskier than Rust for this exact use case.

### 5.2 Stack recommendation and alternatives

**Primary:** **Rust + `windows-rs` (Win32 APIs) + `tray-icon`/`muda` (or direct `Shell_NotifyIcon`) + Slint 1.x compiled Rust with the software renderer**, packaged as one exe. Reasons: native speed/memory, memory safety for a long-running monitoring process, zero runtime dependency, small single binary, a retained-mode UI that only redraws when values change, and the best measured native Windows idle footprint (Slint desktop-integrated 10.07 MiB, ~13 MiB exe before compression). Rust also has mature crates for SQLite (`rusqlite` bundled or system), PSL/domain normalization, COM via `windows` crate, and future WXT-like extension code is independent TypeScript. Keep the tray/settings UI tiny; lazy-create the Slint window only when the dashboard is opened and release it on close, so tray-only steady state should be below the measured 10 MiB (estimate 6–10 MiB). **License check:** Slint is offered under GPLv3, a royalty-free license and commercial terms; confirm the royalty-free terms fit StillOnTask's license/distribution before committing. Fallback UI options: **pure Win32/GDI custom settings window** (lowest footprint; rwg's Rust CPU sample 8.8 MiB / 1.94 MiB exe; more UI work) or **egui** (MIT/Apache, faster UI prototyping, but budget ~25–35 MiB with GPU and risk of driver-dependent growth). Do not use Tauri/Electron/WinUI 3 for v1.

**Alternatives:**

- **C# + .NET 10 NativeAOT + direct Win32 P/Invoke (no WinForms/WPF):** viable if the team is C#-centric; a Win32 tray/message loop with NativeAOT may land around 10–20 MiB and 2–5 MB binary (estimate; no exact Win32 tray benchmark found). WinForms AOT (an older .NET 8 preview sample was ~28 MB, with trimming support not yet official) and WPF AOT (experimental, ~56 MB) break the RAM/installer target. Note the local machine lacks .NET 10 SDK, and Win32 interop/tray/UI code in C# is more manual. C# with JIT self-contained or WinUI 3 is too heavy (≥50–100 MB).
- **C++ Win32:** smallest and fastest, best if a Windows systems expert is writing it; direct Win32 tray and GDI/Direct2D/Slint C++ API. Cost: manual memory/COM lifetimes, slower safe iteration, more UB risk. Good as a footprint reference; not necessary when Rust reaches within a couple of MiB.
- **Go:** simple concurrency and fast builds, but runtime/GC baseline, larger static binary, and no first-class retained native UI story; likely 12–25 MiB and ~8–20 MB exe (estimate). Acceptable only if team velocity dominates; not the best fit for a "tiny tray monitor".
- **Tauri:** small installer but ~100–130+ MiB RAM on Windows; fails the core requirement. **Electron:** multiple times over budget. **WinUI 3:** Windows App SDK runtime/self-contained payload and tens of MB; overkill for a tray utility.

### 5.3 Concrete resource budget and how to hit it

| Dimension | Budget (v1 target) | Hard ceiling / verification |
|---|---|---|
| RAM, tray-only steady state | **≤12 MiB private working set** (stretch 6–10 MiB) | 30 MiB; sample every 5 s for 24 h idle + normal work; compare Task Manager "Memory" (private WS), not summed working set. |
| RAM, settings/dashboard open | ≤25 MiB private WS | 40 MiB; window is lazy-created and destroyed on close. |
| CPU, idle/background | **≤0.05% of one logical core averaged** over 1 h while unlocked (and ≈0 while locked/asleep) | 0.1% average; measure own process CPU time via `GetProcessTimes` deltas, not Task Manager's normalized display (on 12 threads, 0.1% Task Manager = ~1.2% of one core). No single 1 s tick should exceed ~1% of a core. |
| Startup | Tray icon ready **≤250 ms** after process launch (warm OS cache); first-run UI ≤1.5 s | 500 ms; measure from `CreateProcess` to `Shell_NotifyIcon` success and from launch to interactive window. Auto-start may be delayed by Windows; total logon impact should be negligible. |
| Installer | **≤10 MiB compressed** (NSIS/MSI), per-user | 15 MiB; if Slint binary + resources exceed it, enable LTO/size optimization or fall back to pure Win32 UI. Installed footprint ≤20 MiB. |
| Disk I/O / DB | Config <100 KB; SQLite aggregates ~30–150 bytes per target-hour-bucket; retention default 365 days | DB soft cap 10 MiB; batch commits (30 s or state change), WAL mode, auto-vacuum, prune old buckets. Logs capped at 1 MiB, local only. |
| Processes/threads | 1 tray process; +1 short-lived native-host process per browser connection; ≤4 threads in tray process | No service, no localhost HTTP server, no browser engine, no updater daemon; no network sockets in v1. |
| Network | **0 bytes** (no HTTP client linked) | Extension only uses nativeMessaging; any future sync/update check must be explicit opt-in. |
| Wakeups | 1 Hz watchdog/idle timer + event-driven foreground, plus 2–5 s audio poll only while relevant | No ms timers, no `timeBeginPeriod`, no busy waits, no UIA polling when extension is healthy. |

**Design techniques:**

1. **Event-driven core.** WinEvent hook for foreground; blocking message loop (`GetMessage`/`MsgWaitForMultipleObjectsEx`) for tray/UI/WTS/power; waitable timer or `MsgWaitForMultipleObjectsEx` 1 s timeout for idle/accounting; no busy loops. Keep the 1 Hz tick tiny (GetLastInputInfo is a negligible user32 call).
2. **No browser engine.** No WebView2/CEF/Electron/Tauri. Use OS-native controls, tray menu and Slint software rendering; avoid GPU context creation for the settings window unless profiling proves otherwise.
3. **Lazy UI and lean models.** Compile only the settings/dashboard screens needed; don't create the window, fonts/graphics context or chart buffers at logon. Load rows lazily, cap history query to visible window, render simple tables; close hides and drops UI model memory. Don't bundle a JS framework or icon fonts.
4. **Bounded worker architecture.** Two threads (UI/media plus one worker) or a small thread pool. Foreground hook callback only posts an event; UWP enumeration, audio COM, SQLite and rule evaluation run on the worker. Batch DB writes in a transaction; keep per-target deltas in memory; use prepared statements; indexes `(target_id, date)` and `(date)`.
5. **String/interning discipline.** Cache process metadata per `(pid, creation_time)` with bounded LRU; intern domain/app ids; parse/normalize URLs once per navigation, not per second; ignore title changes for classification; avoid cloning complete tab objects every second.
6. **Build for size.** Rust release profile: LTO, `codegen-units = 1`, `opt-level = "s"` or `"z"`, `panic = "abort"`, `strip = "symbols"`, no debug symbols in installer. Slint compiled to Rust (not interpreted at runtime) and only the required widgets/features enabled. Compress installer with LZMA; sign afterward (signing adds a small certificate table).
7. **Fail cheap.** If extension is absent, don't run UIA every second: one read per foreground change or at most every few seconds, 150 ms timeout, circuit breaker; if audio endpoint has no sessions, back off to 5–10 s. On lock/suspend stop timers and drop transient caches, restoring on resume.
8. **Power-aware.** No background network/updater; let the app be throttled when minimized (EcoQoS/`SetProcessInformation(ProcessPowerThrottling)` or Windows automatic throttling for hidden windows); never use `SetThreadExecutionState` to keep the display/CPU awake.
9. **Measure from day one.** Add an opt-in local benchmark harness (`--benchmark`) that samples own private working set, CPU delta, handles, threads, DB size and startup milestones; run 8–24 h soak tests before release.

## 6. Auto-start and lifecycle

### 6.1 Options

| Option | How | Privileges / UAC | User control & visibility | Update/path resilience | Verdict |
|---|---|---|---|---|---|
| **HKCU Run** | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `StillOnTask` = `"…\StillOnTask.exe" --autostart` | User-level, no admin, no UAC | Shown in Task Manager/Settings Startup apps; user can disable without removing value; Windows may delay launch | Use a stable per-user install path (`%LOCALAPPDATA%\Programs\StillOnTask\`), not versioned paths; updates replace exe in place | **Recommended v1.** |
| Startup folder shortcut | `.lnk` in `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup` | User-level, no admin | Visible in Startup apps/Startup folder | Shortcut must be recreated if install path changes | Fine fallback; slightly more setup than Run value. |
| Task Scheduler logon task | `LogonTrigger` with optional `Delay`, `InteractiveToken`, least privilege | Creating a basic per-user task normally needs no elevation; **never** use highest privileges | Appears in Task Scheduler/Task Manager; can be disabled by user/policy | Task XML references exe path; stable path needed; COM/API complexity | Optional "delayed start" or advanced users; not v1 default. See [trigger types](https://learn.microsoft.com/en-us/windows/win32/taskschd/trigger-types) and [logon trigger example](https://learn.microsoft.com/en-us/windows/win32/taskschd/logon-trigger-example--c---). |
| MSIX `windows.startupTask` | `desktop:Extension Category="windows.startupTask"` + `desktop:StartupTask TaskId="…" Enabled="true"`; `StartupTask.GetAsync(id)` gives `State` and `RequestEnableAsync()` | Package install; packaged desktop apps can enable in manifest without prompt; no admin for per-user install if signed/trusted | Visible in Startup apps; if user disables in Task Manager, `RequestEnableAsync` returns `DisabledByUser` and cannot override | MSIX handles updates/paths; Store signing avoids SmartScreen | Best **if/when packaged for Store**; adds packaging complexity for native messaging and a v1 distraction. See [StartupTask](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask?view=winrt-28000) and [desktop:StartupTask](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop-startuptask). |
| HKLM Run | Machine-wide Run key | Admin required (UAC at install) | All users; same Startup tab | Stable path under Program Files | Not needed for a personal focus tool. |
| Windows Service + tray agent | Service in Session 0 + per-session user process via IPC | Admin install; service can't show UI | Invisible/service-managed; antivirus and enterprise friction | More processes, IPC, update/security burden | **Out of scope for v1.** Only useful for tamper resistance/enterprise enforcement; a self-imposed app cannot be made cheat-proof against an admin user anyway. See [Interactive Services / Session 0](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services). |

### 6.2 Recommended auto-start behavior

- **Per-user install** to `%LOCALAPPDATA%\Programs\StillOnTask\` (or an MSI default per-user location); no elevation, no UAC at install or login. Write the Run value only when the user enables "Start with Windows" (offer it during onboarding, default off or explicit opt-in checkbox; never silently persist after the user turns it off).
- **Do not "repair" a user's disable choice.** `StartupApproved\Run` is an undocumented binary blob. Our probe found `0x02`, `0x03` and `0x01` leading bytes, and running apps had `0x03` plus FILETIME, contradicting popular even/odd heuristics. The app should not parse or rewrite it to force startup. Windows keeps the Run value even when the user disables the app in Task Manager/Settings, so an in-app toggle cannot reliably reflect OS-disabled state without undocumented parsing. Make the toggle reflect **our preference** (Run value present), provide an "Open Startup apps settings" button for troubleshooting, and optionally read `StartupApproved` best-effort only for a diagnostic hint. For deterministic state, ship MSIX + `StartupTask` later.
- **Logon behavior:** launch with `--autostart`; do not open any window; create hidden top-level window, tray icon, hooks, DB connection, then start the 1 s loop. Windows may start Run entries late/delayed by design; do not fight it with sleep loops. If tray creation fails because Explorer isn't ready, retry on `TaskbarCreated` / short bounded backoff. No focus stealing, no UAC, no console window (`#![windows_subsystem = "windows"]`).
- **Installer/uninstaller:** installer creates Start Menu shortcut with `System.AppUserModel.ID` (needed for toasts) + COM activator registration (if toast clicks open the dashboard); uninstaller removes Run value, native-messaging manifests + registry keys it created, Start Menu shortcut, COM registration, optionally user data after explicit prompt. Upgrades preserve stable paths and registry keys; never change the native host name or extension IDs across updates without migration. If offering an updater, verify signatures and update on restart; v1 manual signed updates are simpler and reduce attack surface.
- **Single-instance guard:** `CreateMutexW` with `Local\StillOnTask.<userSID>.<sessionId>` (or install-path hash) before creating the tray; if `ERROR_ALREADY_EXISTS`, locate the running window/message target and send "show dashboard", then exit. If auto-start runs while an earlier instance is already running, this prevents duplicate timers/DB writers. Never use `Global\` across sessions.
- **Explorer restart:** register the `TaskbarCreated` broadcast message; when Explorer restarts, re-add the tray icon and re-check the shell. Do not exit when Explorer crashes. Use version-4 tray notifications with a stable GUID so icon settings survive. Keep the foreground hook; don't reinstall unless creation failed.
- **Shutdown/suspend:** handle `WM_QUERYENDSESSION`/`WM_ENDSESSION` (return TRUE, flush DB), `PBT_APMSUSPEND` (flush within 2 s), and tray Exit (flush + remove icon). Never block shutdown.
- **Updating while running:** if the exe is replaced in place on Windows, a running process holds an image lock; updater must stage to a `.new` file and swap on restart (or use a versioned directory plus a stable launcher path). Keep the HKCU Run value pointing at the stable launcher/exe path. Native host gets replaced when no browser connection is active, or restarts on next connection.
- **Extension install flow:** extension cannot be installed silently by the native app. Onboarding deep-links to Chrome Web Store/Edge Add-ons/Firefox Add-ons; native app shows "Site tracking: inactive" until the first native host hello. Uninstall of the native app should make the extension show a quiet "StillOnTask not running" state, not error spam.

## 7. Boundary and safety concerns

### 7.1 Antivirus, SmartScreen and code signing

- **Keep behavior benign in shape.** `GetLastInputInfo` is documented for idle detection and is far less suspicious than a low-level keyboard hook. Do **not** install `WH_KEYBOARD_LL`/`WH_MOUSE_LL` global hooks, poll `GetAsyncKeyState`/`GetKeyState` for every key, use raw input, read clipboard, capture screen, inject/hook processes, request debug privilege, or read browser history. Those are exactly the behaviors security products associate with keyloggers/infostealers. Browser-history reads and unsigned auto-start apps are a particularly bad combination. Even legitimate unsigned keyboard-hook tools are widely flagged; signed/unsigned accounts of this are common (e.g., [CyrFlip's AV/SmartScreen writeup](https://serzhyale.github.io/CyrFlip/trust.html), [Protocol0 security notes](https://github.com/lebrunthibault/protocol0/blob/main/SECURITY.md)).
- **Sign everything.** Use an Authenticode certificate from a trusted CA; sign the app exe, native host (same exe), installer/uninstaller, and any updater; timestamp signatures; keep the same publisher identity across releases. Signing does not guarantee zero AV false positives, but it establishes publisher reputation and allows Microsoft to identify the source. Report suspected Defender false positives as a software developer through Microsoft's submission process ([Microsoft Defender XDR developer FAQ](https://learn.microsoft.com/en-us/defender-xdr/developer-faq?view=o365-worldwide)).
- **SmartScreen/Smart App Control reality.** Per [Microsoft's SmartScreen reputation guide](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation): unsigned files start from zero per-version reputation; signed OV/EV files may still show "unrecognized app" until publisher reputation accumulates; EV certificates no longer bypass SmartScreen; Microsoft Store apps are signed by Microsoft and avoid download warnings; Smart App Control can block unsigned executables outright. Options: publish through Microsoft Store eventually, or budget for a code-signing cert and weeks/hundreds of clean installs to build reputation. Never pack/obfuscate/UPX the binary, and avoid downloading sidecar executables at runtime.
- **Trust boundary honesty.** StillOnTask is a self-imposed focus aid. A user with admin can kill the process, edit SQLite, disable startup, or uninstall it. Strict mode should raise friction (typed sentences/hold-to-dismiss, as Overstay does), not claim tamper-proof enforcement; avoid kernel drivers, protected processes or services that create security/AV risk for a personal productivity feature.

### 7.2 Tray app, notifications, Do Not Disturb and variable-intensity nudges

- **Tray UX:** clear icon states (tracking / paused / limit reached), left-click opens dashboard, right-click menu with Pause 15 min/Pause until tomorrow/Settings/Exit, tooltip with current target and remaining limit. Exit means exit; do not silently re-launch or ignore an explicit pause. No console window. Use per-monitor DPI-scaled icons (16/20/24/32 px etc.).
- **Windows toast notifications:** desktop apps need a Start Menu shortcut carrying `System.AppUserModel.ID`, call `ToastNotificationManager.CreateToastNotifier(appID).Show(toast)`, and handle `Activated`/`Dismissed`/`Failed`; for click-to-open behavior register a COM toast activator CLSID on the shortcut. Desktop apps cannot schedule toasts, so schedule in-app timers and show immediately. See [Quickstart: Sending a toast notification from the desktop](https://learn.microsoft.com/en-us/windows/win32/shell/quickstart-sending-desktop-toast) and [Enable desktop toast notifications through an AppUserModelID](https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid).
- **Respect OS quiet/fullscreen contexts.** Microsoft says to call `SHQueryUserNotificationState` before showing notification-like UI and only show it when the state is `QUNS_ACCEPTS_NOTIFICATIONS`; `QUNS_BUSY`/`RUNNING_D3D_FULL_SCREEN`/`PRESENTATION_MODE`/`NOT_PRESENT` should suppress or defer. There is no documented Focus Assist state API; Windows 11 Do Not Disturb/Focus may route or suppress toasts to Notification Center. The app should treat toast delivery as best-effort, never assume the user saw it, and never loop/re-toast every few seconds when the OS is suppressing. Defer app-initiated notifications while fullscreen/presenting/RDP disconnected; deliver the queued nudge at the next safe break (fullscreen ends, alt-tab, unlock) and mark it as deferred. `SHQueryUserNotificationState` emits no event on fullscreen change, so re-check on foreground events + timer.
- **No focus stealing:** never call `SetForegroundWindow`, `SetWindowPos(HWND_TOPMOST)`+activate, `FlashWindowEx` loops, or `ShowWindow(SW_SHOW)` for a nudge while a game/fullscreen video is active. For a custom "break" window, use `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`, `ShowWindow(SW_SHOWNOACTIVATE)`, no keyboard capture/hooks, and only in safe contexts. Calling `SetForegroundWindow` from a background process is restricted anyway and triggers focus-stealing prevention; avoid it entirely.
- **Nudge ladder (variable intensity):**

| Level | Mechanism | Safe during fullscreen game/video? | Notes |
|---|---|---|---|
| 0 | Silent tracking + tray icon state + optional subtle badge | Yes | Default for early warnings; no interruption. |
| 1 | Tray balloon/replace icon with warning state (no sound) | Tray only | Cheap, but easy to miss; useful at 50%/80%. |
| 2 | Standard toast (no custom sound) | **Defer** if `QUNS` busy/fullscreen or session disconnected | System handles DND; include concise target + remaining time + Snooze/Open actions. |
| 3 | Toast + app-selected sound / higher-attention style | **Defer**; respect OS sound settings | Don't bypass mute/DND; sound only if user enabled it. |
| 4 | In-app/window interruption: page-level block page via companion extension (site limits, Overstay-style) or a centered, no-activate "You've reached your limit" window only at a safe break (fullscreen ends/alt-tab) | Defer native window; extension block page only when navigating/loading within the browser, not over gameplay | Keep no-activate on overlay; optional hold-to-dismiss/typed sentence for strict mode. |
| 5 | Strict-mode lock/overlay requiring deliberate action (long press/typed phrase) until snooze/limit reset | **Never** during fullscreen game or video; offer only at next safe break | Highest friction; opt-in per rule; clearly explain it is self-imposed and cannot stop killing the app. No hooks to detect keys. |

- **Rate limits:** coalesce repeated triggers; one nudge per rule per threshold (e.g., 80%, 5 min left, limit reached) plus at most a few reminders in an "over limit" state; quiet hours; snooze options write to the same rule/state store so the engine doesn't re-fire on the next tick. Tasks/timers should not wake the UI more than needed.

### 7.3 DPI, multi-monitor and overlays

- Declare **PerMonitorV2** DPI awareness in the exe manifest (or call `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` before any window/UI). Handle `WM_DPICHANGED` (suggested rect), use per-monitor DPI for tray icons, fonts, layout and overlay rects. Without this, Windows bitmap-stretches apps and they become blurry/wrongly positioned when moving between 4K and 1080p monitors or across RDP sessions ([High DPI Desktop Application Development on Windows](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows)).
- Use physical pixel geometry for fullscreen checks (`GetWindowRect` vs `GetMonitorInfoW` `rcMonitor`), not DIPs.
- For attention overlays, create on the monitor containing the foreground window; set bounds exactly; test mixed-DPI multi-monitor, taskbar auto-hide, and orientation changes. Do not show a native overlay while a fullscreen app is active; see §7.2.

### 7.4 Privacy and data minimization (design requirements)

- No raw URL history, no tab titles/titles log, no page content, no keystrokes, no audio, no screenshots, no network. Persist only aggregated time buckets, user rules/overrides, settings and optional content IDs the user explicitly created rules on.
- Send only normalized/minimal fields from extension when possible; the core can hold the current raw URL in memory for rule evaluation but must write only normalized domain/path/content key when a user rule needs it. Store no query strings unless allowlisted (`v`, `list` are normalized into `yt:video:`/`yt:playlist:` keys, not raw URLs).
- Incognito/private: excluded by default; if enabled, never persist raw URLs or content keys; treat like normal domains only or skip. Provide one-click export/import/delete-all (Overstay parity) and clear retention controls.
- Local IPC security: pipe ACL current user only, `PIPE_REJECT_REMOTE_CLIENTS`, verify client image path and session; extension inputs validated/capped; manifest `allowed_origins` pinned; no wildcard host permissions except optional YouTube script behind explicit opt-in. YouTube page metadata/content-script features should be optional and isolated from core tracking so a YouTube DOM change cannot break time accounting.
- Legal/ToS: automated reading of YouTube page structure/metadata may conflict with site terms and is inherently brittle; keep such enrichment optional, local, and limited to user-visible allowlisting. The core v1 works with URL + title/audible only.

## 8. Recommended reference architecture for StillOnTask v1

### 8.1 Component and data-flow diagram

```mermaid
flowchart LR
  subgraph BR["Browser process tree (user session)"]
    EXT["Companion WXT extension (MV3)<br/>tabs + nativeMessaging"]
  end
  subgraph NH["Native-host process (per connection)"]
    HOST["StillOnTask.exe --native-host<br/>stdio ↔ framed JSON"]
  end
  subgraph ST["StillOnTask.exe (one user-mode process, asInvoker)"]
    LOOP["Win32 UI thread<br/>message loop, tray, WinEvent hook,<br/>WTS + power messages"]
    RES["Resolvers<br/>foreground app / UWP / page merge"]
    ENG["Activity engine<br/>state machine, rules,<br/>nudge scheduler"]
    UI["Settings / dashboard window (lazy)<br/>Slint software renderer or Win32"]
    DB[("SQLite (local)<br/>aggregates + rules + meta")]
    PROBE["Worker thread<br/>idle tick, audio sessions, UIA fallback,<br/>DB batching"]
  end
  EXT -- "connectNative + port messages" --> HOST
  HOST -- "per-user named pipe" --> PROBE
  LOOP -- "hwnd + event time" --> RES
  RES --> ENG
  PROBE -- "idle / audio / UIA observations" --> ENG
  ENG -- "aggregate deltas, rules" --> DB
  ENG -- "tray state, nudge events" --> LOOP
  LOOP -- "show/hide on demand" --> UI
  UI -- "settings/edits" --> ENG
```

### 8.2 Components and responsibilities

| Component | Responsibility | Notes |
|---|---|---|
| `stillonTask.exe` (single exe) | Tray, hidden Win32 window/message loop, WinEvent hook, WTS/power registration, single-instance mutex, lazy Slint/Win32 UI, worker orchestration, SQLite, rule engine, nudge scheduler. Also runs as `--native-host` child mode. | One installer artifact, two runtime modes. `--autostart` starts hidden. No network code linked. |
| Win32 platform adapter (Rust modules using `windows-rs`) | `GetForegroundWindow`/WinEvent, process path/times, UWP child resolution, window class/title/rect, `SHQueryUserNotificationState`, `IVirtualDesktopManager`, `GetLastInputInfo`, WTS, power, tray icon. | All unsafe code isolated behind safe observation structs; no hooks/injection. |
| Activity resolver + engine | Combines `AppObservation` + `BrowserObservation` + session/idle/media state into current `Target` (app/site/page/content key); applies active/passive gates; splits elapsed time into local-hour buckets; evaluates limits/schedules/nudges. | Pure, unit-testable state machine with a clock trait; fuzz/property-test overlap and wrap cases. |
| Store | SQLite (WAL) with migrations, batched transactions, retention pruning, export/import. | No raw URLs/titles; DB in `%LOCALAPPDATA%\StillOnTask\data.db`; config in `config.json` or DB. |
| Companion extension (`companion/`, WXT + TypeScript) | Reports focused window/tab URL/title/audible/incognito; optional YouTube content script for playback/channel metadata; optional block page for page-level rules. | Reuse Overstay code where sensible (WXT build, domain grouping, block page, unlock friction, export/import, idle setting). |
| Native host (`--native-host` mode) | Bridges browser stdio protocol ↔ main named pipe; validates framing/sizes; no persistence, no network. | One per browser connection, exits with port. |
| Settings/dashboard (lazy) | Today view, limits/rules, schedules, allowlists (channels/playlists/domains/paths), startup toggle, privacy/export/delete, nudge intensity per rule. | UI only reads summaries; creates window on demand, releases memory on hide if measurable. |

### 8.3 Process and thread model

- **Tray process:** single `StillOnTask.exe` at medium integrity, per-user, ~2 threads: UI thread owns the window/message loop/tray, installs hook and registers WTS/power; worker thread owns timer tick, foreground resolution/UWP/audio/UIA fallback, rule evaluation, DB writes. UI opens lazily on the UI thread. Cross-thread via channels + `PostMessage(hwnd, WM_APP_*, …)`; hook callback does minimal atomic store + `PostMessage`.
- **Native host:** separate `--native-host` process per extension connection, spawned by browser with `--native-host`; tiny stdio↔pipe pump, no tray/hook/DB; exits on stdio/pipe EOF. Multiple browsers/profiles = multiple host processes only while connected; memory dominated by shared StillOnTask exe pages. Main app responds to "hello" with protocol version; host relays "request_current"/"current" only when asked.
- **No service, no web server, no second daemon.** Auto-start is the tray process; if the app is not running, native host returns app-not-running and exits; extension retries on next event/startup. If later strict mode needs tamper resistance, revisit a separate session-0 service; it is not v1.

### 8.4 Permission and trust model

| Principal | Can do | Cannot/does not do |
|---|---|---|
| User | Install/uninstall, toggle startup, edit rules, pause/exit, export/delete data, open Startup settings. | Is not prevented from killing/editing the app (self-imposed). |
| StillOnTask tray exe (medium IL) | Read foreground window metadata, own process info, enumerate audio sessions (PID/state/peak), read own DB, listen on per-user pipe, show tray/toast/optional no-activate window. | No admin/debug privilege, no global input hooks, no browser history, no audio capture, no network, no game hooks/injection, no UIA on elevated windows. |
| Native host (medium IL, child of browser) | Read browser stdio messages, connect to tray pipe, forward validated tab observations; no storage. | No network, no DB writes, no tray/UI, no other local sockets. |
| Companion extension (`tabs`, `nativeMessaging`; optional site script) | Read tab URL/title/audible in browser; connect to named native host; optional YouTube playback/channel metadata on explicit opt-in; optional block page. | No `<all_urls>` content scripts; no browsing history API; no incognito unless user enables; no native host access from content scripts; no network requests. |
| OS | Manages Startup, notifications/DND, lock/screen/power, code integrity. | — |

### 8.5 Data model sketch

```sql
-- All data is local. No raw URLs, titles, history, or page content are persisted.
CREATE TABLE meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
); -- schema_version, day_reset_hour, created_at, etc.

CREATE TABLE targets (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL,              -- 'app' | 'site' | 'page' | 'channel' | 'playlist' | 'game' | 'unknown'
  canonical_key TEXT NOT NULL UNIQUE, -- e.g. 'site:youtube.com', 'app:chrome.exe', 'yt:channel:UC...', 'steam:730'
  display_name TEXT NOT NULL,
  parent_id INTEGER REFERENCES targets(id), -- e.g. video/channel under youtube.com
  first_seen_utc INTEGER NOT NULL,
  last_seen_utc INTEGER NOT NULL
);

CREATE TABLE rules (
  id INTEGER PRIMARY KEY,
  match_kind TEXT NOT NULL,        -- 'app' | 'site' | 'domain_group' | 'path_prefix' | 'content_key' | 'channel' | 'playlist'
  pattern TEXT NOT NULL,           -- normalized domain, path prefix, 'yt:channel:UC...', 'steam:730', etc.
  group_name TEXT,                 -- optional label e.g. 'Social', 'Learning'
  category TEXT,                   -- free-form user category / productivity bucket
  daily_limit_sec INTEGER,         -- NULL = track only, no limit
  schedule_json TEXT,              -- local-time windows/days; evaluated as wall clock
  include_passive INTEGER NOT NULL DEFAULT 1,
  priority INTEGER NOT NULL DEFAULT 0, -- higher wins; ties by specificity
  enabled INTEGER NOT NULL DEFAULT 1,
  created_at_utc INTEGER NOT NULL
);

CREATE TABLE time_buckets (
  target_id INTEGER NOT NULL REFERENCES targets(id),
  local_date TEXT NOT NULL,        -- 'YYYY-MM-DD' in local time at close
  local_hour INTEGER NOT NULL,     -- 0..23
  active_sec INTEGER NOT NULL DEFAULT 0,   -- user input within idle threshold
  passive_sec INTEGER NOT NULL DEFAULT 0,  -- verified fullscreen media watching
  PRIMARY KEY (target_id, local_date, local_hour)
);

CREATE TABLE rule_state (
  rule_id INTEGER NOT NULL REFERENCES rules(id),
  local_date TEXT NOT NULL,
  unlock_count INTEGER NOT NULL DEFAULT 0,
  grace_until_utc INTEGER,
  last_nudge_level INTEGER,
  last_nudge_at_utc INTEGER,
  snooze_until_utc INTEGER,
  PRIMARY KEY (rule_id, local_date)
);

CREATE TABLE nudges (               -- optional local audit, bounded retention (e.g. 30 days)
  id INTEGER PRIMARY KEY,
  rule_id INTEGER NOT NULL REFERENCES rules(id),
  target_id INTEGER REFERENCES targets(id),
  level INTEGER NOT NULL,          -- 0..5 ladder
  reason TEXT NOT NULL,            -- 'threshold_80' | 'limit_reached' | ...
  created_at_utc INTEGER NOT NULL,
  outcome TEXT NOT NULL,           -- 'shown' | 'deferred' | 'dismissed' | 'snoozed' | 'blocked'
  defer_reason TEXT                -- 'fullscreen' | 'locked' | 'do_not_disturb_unknown' | ...
);

-- Current open segment is held in memory and flushed on change/tick; no URL/title persisted.
```

Retention: default 365 days for `time_buckets` (configurable), 30 days for `nudges` (or off), prune on startup + daily; `VACUUM`/auto-vacuum optional. Export/import JSON/CSV mirrors Overstay's data control.

### 8.6 Classification and limits flow

1. Resolve foreground `AppObservation`; if browser and fresh extension observation exists, convert URL to normalized `Target` (site/page/channel/playlist); else browser-app target (or UIA fallback).
2. Gate by session state and active/passive rules (§4.2); add whole seconds to current `target` bucket(s), splitting at local hour boundary and optional day reset hour.
3. Evaluate matching rules in precedence order (specific content/channel > path > domain/group > site/app default). Unknown targets are tracked but unlimited unless a catch-all rule exists.
4. Check thresholds on each rule for today (daily limit, schedule window). Fire nudge levels according to rule intensity, with rate limit and safe-context check (`QUNS`, lock, fullscreen, active game) and record outcome. Defer rather than drop when unsafe; deliver on next safe break.
5. Page-level block: extension polls current rules/today usage via native host (or receives block command over port) and redirects to Overstay-style block page upon navigation/limit, using the existing typed-sentence unlock if enabled. Native-level limits rely on nudges, not blocking desktop apps (v1).

## 9. Risk/unknowns to prototype first

| Priority | Unknown / risk | Smallest experiment | Success criterion |
|---|---|---|---|
| **P0** | Native-messaging bridge reliability/latency across Chrome, Edge, Brave, Firefox; multiple profiles; incognito/private; browser restart; MV3 worker suspension. | Build a thin WXT extension + Rust `--native-host` + tray skeleton; log event-to-core latency and reconnect counts over 1k tab switches, 50 browser restarts, 30 min idle, incognito on/off. | ≥99.9% observations within 250 ms of tab switch; no duplicate counting; reconnect works after browser/host crash; incognito off by default. |
| **P0** | Footprint: does Rust + Slint software + tray really stay ≤12 MiB tray-only and ≤25 MiB with UI? Installer ≤10 MiB? | Build the skeleton (tray + Slint window + SQLite + 1 Hz tick + hook) and measure private WS, CPU time, handles, startup on this Windows 11 26200 machine over 24 h. Compare pure-Win32 settings fallback if over budget. | Tray-only PWS ≤12 MiB (median and p95); dashboard ≤25 MiB; CPU ≤0.05% of one core average; tray ready ≤250 ms; compressed installer ≤10 MiB. |
| **P0** | Passive-watching vs idle: fullscreen YouTube (muted, paused, playing, ads), native players, left-running video, background PiP. | Instrument events for 2 h lecture, 10 min Shorts, paused tutorial, audio-only music, fullscreen game. Compare idle threshold + content-script playback vs audio-only heuristics. | No undercount of genuine lecture watching; no overnight runaway; background audio never counted as active; user can explain/override with one click. |
| **P0** | Fullscreen/game detection and nudge safety: false `QUNS_BUSY` from overlays, exclusive fullscreen, anti-cheat launch checks, focus stealing. | Run against at least Vanguard/EAC/BattlEye titles, Chrome/Edge fullscreen video, PowerPoint presentation; force every nudge level; verify no anti-cheat warnings and no focus changes. | Zero anti-cheat flags/blocks, zero foreground changes caused by StillOnTask during fullscreen/game, deferred nudges deliver correctly after exit. |
| **P1** | Foreground/UWP/elevation correctness on Windows 11 25H2/26200: WinUI 3 Notepad, Terminal, packaged apps, elevated admin app, UAC prompt, virtual desktops, explorer restart, sleep/lock/RDP. | Scripted matrix of 20 scenarios logging resolved app/title/class; manual QA; include `explorer.exe` kill/restart, lock/unlock, RDP disconnect, fast user switch. | ≥95% correctly resolved app names; unknown fallback never misattributes; no lost/duplicated time across lock/suspend/RDP. |
| **P1** | YouTube classification UX and content-script fragility/privacy/store review. | Prototype URL-only channel/playlist allowlist flow; optional YouTube content script reading `<video>` + meta tags; test YouTube DOM/SPA changes, ads, Shorts, playlists, multiple tabs, Music. | User can mark channels/playlists Learning in ≤2 clicks; optional playback state works on current YouTube; extension store review feedback acceptable or feature descoped without breaking core. |
| **P1** | Startup/disable/update lifecycle and OS behavior: HKCU Run vs Task Manager disable, updates, uninstall cleanup, single instance, explorer restart. | Install via per-user installer on a clean VM; toggle startup 20×; disable in Task Manager; update; uninstall; kill explorer; reboot. | No duplicate instances; cleanup complete; user disable respected; no errors after explorer restart; app starts hidden at logon. |
| **P1** | AV/SmartScreen/code-signing path. | Sign (or start signing procurement), submit to Microsoft/Defender and VirusTotal, test with Defender + at least one third-party AV; compare unsigned vs signed reputation behavior. | No behavioral detections; only expected SmartScreen reputation warning until installs accumulate; no hook/injection/overlay strings or behavior in scanners. |
| **P2** | Toast activation/COM, DND/Focus suppression, multi-monitor mixed DPI, no-activate overlay acceptance. | Build tray/toast/window spike; test 100%/150%/200% mixed monitors, DND on/off, presentation mode, RDP. | Toasts open dashboard from click; UI crisp at all scales; no focus steal; deferred nudges behave predictably. |
| **P2** | Optional UIA fallback cost/robustness and CDP/history exclusions confirmed. | Implement UIA fallback behind a flag; measure CPU/timeout rate on 4 browsers/versions, elevated browser. | Added CPU negligible (≤0.01% average), circuit breaker works, fallback never causes wrong site attribution; can ship with flag off if unstable. |
| **P2** | Go/C# alternatives or Slint licensing. | Only if Rust footprint/licensing surprises appear; prototype C# NativeAOT Win32 tray or pure Win32 UI; legal review of Slint license. | Decision gate before UI build-out; chosen stack meets budget and license constraints. |

## 10. Pseudocode for the top three detection loops

Language-agnostic/pseudo-Rust. All times on the monotonic clock unless named `_utc`; event timestamps from OS are converted/capped carefully.

### 10.1 Foreground app observation loop

```text
// UI thread: owns hidden top-level window + message loop.
setup():
  mutex = CreateMutex("Local\\StillOnTask.<SID>")
  if ERROR_ALREADY_EXISTS: notify_existing_instance("show"); exit()
  hwnd = create_hidden_top_level_window()          // not HWND_MESSAGE: needs broadcasts
  hook = SetWinEventHook(FOREGROUND, FOREGROUND, NULL, on_foreground_event,
                         0, 0, OUTOFCONTEXT | SKIPOWNPROCESS)
  WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION)
  install_tray_icon(hwnd)                          // re-add on TaskbarCreated
  set_timer(1000 ms)                               // watchdog / idle tick

on_foreground_event(hwnd, event_time):
  // runs on UI thread: do no slow work here
  pending.atomic_store(hwnd, event_time)
  PostMessage(ui_hwnd, WM_APP_FOREGROUND_CHANGED, 0, 0)

on_WM_APP_FOREGROUND_CHANGED:
  h = pending.hwnd; t = pending.time
  if h == 0: return
  obs = resolve_app(h)
  apply_observation(obs, effective_time = min(now_mono(), event_to_mono(t)))

on_timer_1s:
  h = GetForegroundWindow()
  if h != last_app.hwnd: post(resolve_app(h), now_mono())
  else if title_maybe_changed: refresh_title_async(h)  // display only
  engine.tick(now_mono())                               // see 10.3

resolve_app(hwnd):
  pid = GetWindowThreadProcessId(hwnd)
  (path, creation) = cached_process_info(pid)           // OpenProcess(QUERY_LIMITED), QueryFullProcessImageNameW, GetProcessTimes
  cls = GetClassNameW(hwnd)
  if cls == "ApplicationFrameWindow" and basename(path) == "ApplicationFrameHost.exe":
      child = first EnumChildWindows(hwnd, pid != GetWindowThreadProcessId(hwnd)
                                      and class startsWith "Windows.UI.Core.")
      if child: pid = GetWindowThreadProcessId(child); (path, creation) = cached_process_info(pid)
  title = GetWindowTextW(hwnd, 512)
  fullscreen = IsWindowFullscreen(hwnd)                 // rect covers monitor + QUNS check
  on_current_desktop = IVirtualDesktopManager.IsWindowOnCurrentVirtualDesktop(hwnd) // best effort
  return AppObservation { hwnd, pid, creation, path, basename(path), cls, title,
                          is_fullscreen: fullscreen, on_current_desktop, at: now_mono() }

// Worker: merge with page observation from 10.2
apply_observation(app, t):
  if app is our process or hwnd invalid: return
  if is_supported_browser(app.basename):
      target = resolve_browser_target(app, t)           // fresh extension page, else UIA, else browser app
  else:
      target = classify_app_or_game(app)                // known app, Steam AppID, launcher, etc.
  engine.on_target_changed(target, t)
```

### 10.2 Browser bridge loop (extension → native host → tray)

```text
// Extension service worker (WXT/TypeScript), top-level listeners:
port = null
function ensurePort():
  if port: return port
  port = chrome.runtime.connectNative("com.stillontask.bridge")
  port.onMessage.addListener(msg => { if msg.type in {"hello","request_current"}: report("request") })
  port.onDisconnect.addListener(() => { port = null; setTimeout(ensurePort, 500 + jitter()) })
  return port

async function report(reason):
  try:
    win = await chrome.windows.getLastFocused({ populate: true,
              windowTypes: ["normal", "popup", "app"] })   // windowTypes support: verify Firefox
    tab = win?.tabs?.find(t => t.active)
    if not tab: return
    ensurePort().postMessage({ v:1, type:"obs", reason,
      windowId: win.id, focused: !!win.focused, incognito: !!win.incognito,
      windowType: win.type, tab: { id: tab.id, url: tab.url, pendingUrl: tab.pendingUrl,
        title: tab.title, audible: !!tab.audible, status: tab.status }, at: Date.now() })
  catch e: /* ignore; next event retries */

ensurePort()                                           // opens port, keeps SW alive while connected
chrome.tabs.onActivated.addListener(() => report("activated"))
chrome.tabs.onUpdated.addListener((id, ch, tab) => {
  if (ch.url || ch.title || ch.audible !== undefined || ch.status) report("updated")
})
chrome.windows.onFocusChanged.addListener(() => report("focus"))
chrome.runtime.onStartup.addListener(() => ensurePort())
setInterval(() => report("heartbeat"), 10000)          // only while SW alive/focused; optional

// Native host mode (same StillOnTask.exe --native-host), launched by browser:
host_main():
  validate_caller_args()                               // Chrome origin or Firefox manifest path + addon id
  pipe = connect_pipe("\\\\.\\pipe\\StillOnTask.<SID>", timeout = 300 ms)
  if not pipe: write_frame(stdout, {ok:false, error:"app_not_running"}); exit(0)
  loop:
    msg = read_frame(stdin, max = 64 KiB)               // 4-byte native-endian length + UTF-8 JSON
    if EOF: break
    if not valid_observation(msg): write_frame(stdout, {ok:false, error:"bad_message"}); continue
    write_frame(pipe, msg); ack = read_frame(pipe)      // pipe server verifies client exe/session
    write_frame(stdout, ack)
  close(pipe); exit(0)

// Tray worker: combine with foreground app
on_browser_pipe_obs(msg, recv_mono):
  browser_family = supported_family(msg.browser)        // or infer from manifest/registry + host process parent
  if msg.tab.url is http(s):
      page = normalize_target(msg.tab, recv_mono)       // domain + content keys; never persist raw URL
      store latest_browser_obs per browser_family/session { page, raw_title, audible, recv_mono, focused: msg.focused }
  else:
      store page = null                                 // browser internal/file URL => browser-app fallback

resolve_browser_target(app_obs, t):
  obs = latest_browser_obs_for(app_obs.browser_family)
  if obs != null and (t - obs.recv_mono) <= 3000 ms and obs.page != null:
      return PageTarget(obs.page, confidence = HIGH)
  if extension_was_ever_seen and (t - obs?.recv_mono) <= 15000 ms:
      return PageTarget(obs.page, confidence = MEDIUM)  // keep page identity briefly; no stale switch
  if uia_fallback_enabled:
      url = uia_try_read_omnibox(app_obs.hwnd, timeout = 150 ms)  // worker; circuit breaker on failure
      if url is http(s): return PageTarget(normalize(url), confidence = LOW)
  return BrowserAppTarget(app_obs.browser_family)        // never guess from window title
```

`confidence` is internal; limits require `HIGH`/`MEDIUM` page confidence or user-configured browser-app catch-all. Missing extension shows a passive setup prompt, not repeated toasts.

### 10.3 Activity/session/idle accounting tick

```text
// Worker thread, called at 1 Hz while session is active, and immediately on WTS/power/target events.
on_wts_session_change(code):
  if code in {WTS_SESSION_LOCK, WTS_REMOTE_DISCONNECT, WTS_CONSOLE_DISCONNECT, WTS_SESSION_LOGOFF}:
      engine.set_gate(session_active = false); flush_segment(now_mono())
  else if code in {WTS_SESSION_UNLOCK, WTS_REMOTE_CONNECT, WTS_CONSOLE_CONNECT}:
      engine.set_gate(session_active = true)
      settle_then_requery_foreground()                   // e.g. after 300 ms on worker
      // last_tick resets to now; do not credit the gap

on_power_broadcast(wParam):
  if wParam == PBT_APMSUSPEND: flush_segment(now_mono()); db.flush(deadline = 1500 ms); suspended = true
  if wParam in {PBT_APMRESUMEAUTOMATIC, PBT_APMRESUMESUSPEND}:
      suspended = false; last_tick = now_mono(); session_active = (QUNS() != QUNS_NOT_PRESENT)
      requery_foreground_on_worker()

tick(now):
  elapsed_cap = 2000 ms
  if not session_active or suspended or QUNS() == QUNS_NOT_PRESENT:
      flush_segment(now); last_tick = now; cheap_mode = true; return
  elapsed = min(now - last_tick, elapsed_cap); last_tick = now
  idle_ms = unsigned_diff(now_tick32, GetLastInputInfo().dwTime)   // clamp/jump-safe
  last_input_at = now - idle_ms
  user_active = idle_ms < cfg.idle_threshold_ms
  app = current_app_obs()
  media = probe_media_if_relevant(app, every = 2..5 s)     // audio session Active+peak>0.01, or extension video playing
  passive = cfg.allow_passive_media and app != null
            and is_fullscreen_qns(app) and media.is_playing
            and (now - passive_since) < cfg.max_passive_continuous
  mode = user_active ? ACTIVE : (passive ? PASSIVE : NONE)

  if mode == NONE:
      if segment != null:
          // when the idle threshold is crossed, credit only up to last input
          cutoff = (was_user_active_previous_tick and not user_active) ? clamp(last_input_at, segment.since, now) : now
          flush_segment(cutoff)
      last_tick = now; return
  if mode == PASSIVE and segment?.mode != PASSIVE: passive_since = now   // reset on mode switch
  target = resolve_current_target(app, now)                // 10.1 + 10.2 merge
  if target != segment?.target:
      flush_segment(now)                                   // close old target at now
      open_segment(target, mode, now)
      evaluate_rules(target, today_totals(), now)          // may queue nudge
  else:
      add_elapsed_to_open_segment(elapsed)                 // split at local hour boundary
  // defer DB writes: aggregate in memory; batch every 30 s or on segment close
  if now >= next_db_flush: db.write_buckets_in_transaction(); next_db_flush = now + 30 s
  // nudge scheduler runs here; checks thresholds and safe-context:
  // if unsafe context (QUNS busy/fullscreen/game, locked, disconnected) mark outcome=deferred and retry on next tick/safe break

flush_segment(until):
  if segment == null: return
  dt = max(0, min(until, now_mono()) - segment.last_accounted_at)
  add dt to in-memory bucket(target, local_date/hour, active vs passive)
  db.write_buckets_in_transaction() if dt large or on suspend/lock/target-change
  segment = null
```

## 11. Source index

**Microsoft Learn / Win32**
- [GetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow)
- [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid)
- [QueryFullProcessImageNameW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-queryfullprocessimagenamew)
- [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)
- [Process Security and Access Rights](https://learn.microsoft.com/en-us/windows/win32/procthread/process-security-and-access-rights)
- [GetWindowTextW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw) · [GetClassNameW](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getclassnamew)
- [SetWinEventHook](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook) · [Out-of-Context Hook Functions](https://learn.microsoft.com/en-us/windows/win32/winauto/out-of-context-hook-functions) · [Event Constants](https://learn.microsoft.com/en-us/windows/win32/winauto/event-constants)
- [Security Considerations for Assistive Technologies (UIAccess/UIPI)](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview) · [UAC: only elevate UIAccess apps in secure locations](https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/security-policy-settings/user-account-control-only-elevate-uiaccess-applications-that-are-installed-in-secure-locations)
- [SHQueryUserNotificationState](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate) · [QUERY_USER_NOTIFICATION_STATE](https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state)
- [GetLastInputInfo](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo)
- [WTSRegisterSessionNotification](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsregistersessionnotification) · [WM_WTSSESSION_CHANGE](https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change)
- [WM_POWERBROADCAST](https://learn.microsoft.com/en-us/windows/win32/power/wm-powerbroadcast)
- [IAudioSessionManager2](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessionmanager2) · [GetSessionEnumerator](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionmanager2-getsessionenumerator) · [IAudioSessionControl2](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nn-audiopolicy-iaudiosessioncontrol2) · [GetProcessId](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol2-getprocessid) · [GetState](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessioncontrol-getstate) · [AudioSessionState](https://learn.microsoft.com/en-us/windows/win32/api/audiosessiontypes/ne-audiosessiontypes-audiosessionstate) · [IAudioMeterInformation](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nn-endpointvolume-iaudiometerinformation) · [GetPeakValue](https://learn.microsoft.com/en-us/windows/win32/api/endpointvolume/nf-endpointvolume-iaudiometerinformation-getpeakvalue)
- [IVirtualDesktopManager::IsWindowOnCurrentVirtualDesktop](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ivirtualdesktopmanager-iswindowoncurrentvirtualdesktop)
- [Run and RunOnce Registry Keys](https://learn.microsoft.com/en-us/windows/win32/setupapi/run-and-runonce-registry-keys) · [Task Scheduler Trigger Types](https://learn.microsoft.com/en-us/windows/win32/taskschd/trigger-types) · [Logon Trigger Example](https://learn.microsoft.com/en-us/windows/win32/taskschd/logon-trigger-example--c---)
- [StartupTask class](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask?view=winrt-28000) · [desktop:StartupTask](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-desktop-startuptask)
- [Interactive Services / Session 0](https://learn.microsoft.com/en-us/windows/win32/services/interactive-services)
- [SmartScreen reputation for Windows app developers](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/smartscreen-reputation) · [Microsoft Defender XDR developer FAQ](https://learn.microsoft.com/en-us/defender-xdr/developer-faq?view=o365-worldwide)
- [Quickstart: Sending a toast notification from the desktop](https://learn.microsoft.com/en-us/windows/win32/shell/quickstart-sending-desktop-toast) · [Enable desktop toast notifications through an AppUserModelID](https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid)
- [High DPI Desktop Application Development on Windows](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows)

**Browser / extension docs and community sources**
- [Chrome native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging) · [Edge native messaging](https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging) · [MDN Native messaging](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_messaging) · [MDN Native manifests](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests)
- [Chrome tabs API](https://developer.chrome.com/docs/extensions/reference/api/tabs) · [MDN tabs](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/API/tabs) · [Chrome windows API](https://developer.chrome.com/docs/extensions/reference/api/windows) · [Chrome runtime API](https://developer.chrome.com/docs/extensions/reference/api/runtime)
- [Chrome extension service-worker lifecycle](https://developer.chrome.com/docs/extensions/develop/concepts/service-workers/lifecycle) · [Chrome incognito manifest key](https://developer.chrome.com/docs/extensions/reference/manifest/incognito) · [Chrome extension API](https://developer.chrome.com/docs/extensions/reference/api/extension)
- [Bitwarden native-messaging browser paths](https://github.com/bitwarden/clients/blob/master/apps/desktop/src/main/native-messaging.main.ts)
- [Chrome remote debugging security changes](https://developer.chrome.com/blog/remote-debugging-port) · [CDP retirement in Firefox](https://fxdx.dev/cdp-retirement-in-firefox/) · [Firefox Remote protocol preferences](https://source.firefox.dev/docs/remote/Prefs.html)
- [Reading the browser address bar with UI Automation](https://reflectandbuild.com/blog/reading-the-address-bar-with-ui-automation/) · [FlaUI #391 Firefox frozen/slow](https://github.com/FlaUI/FlaUI/issues/391) · [UIA URL/CPU Stack Overflow](https://stackoverflow.com/questions/51147338/url-capture-in-browser-using-ui-automation-framework-makes-browser-cpu-to-go-hig)
- [Bypass SQLite exclusive lock](https://www.codejam.info/2021/10/bypass-sqlite-exclusive-lock.html) · [Mozilla bug 1285041](https://bugzilla.mozilla.org/show_bug.cgi?id=1285041) · [WAL-safe browser SQLite opening](https://docs.rs/browser-core/latest/src/browser_core/sqlite.rs.html)
- [Connecting UWP apps hosted by ApplicationFrameHost](https://stackoverflow.com/questions/39702704/connecting-uwp-apps-hosted-by-applicationframehost-to-their-real-processes) · [WindowsAppSDK issue #329](https://github.com/microsoft/WindowsAppSDK/issues/329) · [ActivityWatch UWP fix](https://github.com/ActivityWatch/aw-watcher-window/commit/ad9f193)
- [YouTube Diet](https://github.com/peterbi/youtube-diet) · [focusfeed](https://github.com/kanmingxu00/focusfeed)

**Benchmarks and footprint**
- [rwg desktop GUI comparison](https://rwg.rs/desktop-comparison/) · [HeyVasily/rust-desktop-comparison](https://github.com/HeyVasily/rust-desktop-comparison) · [rust-ui-benchmark-windows](https://github.com/kkRelation/rust-ui-benchmark-windows) · [Trystan Sarrade: Rust GUI 135 MB → 30 MB](https://trystan-sarrade.com/article/rust-gui-135mb-to-30mb-egui-to-slint/)
- [lleg.dev: Electron vs Tauri memory on Windows](https://lleg.dev/posts/electron-vs-tauri-empty-window-memory/) · [Genbeya runtimes benchmark](https://genbeya.fyi/docs/architecture/runtimes/) · [Wolinski: Tauri vs Electron IPC and memory](https://wolinski.com/blog/tauri-vs-electron-ipc-memory.html)
- [.NET 11 NativeAOT vs .NET 10 size/startup](https://www.csharp-coder.com/2026/11/native-aot-dotnet-11.html) · [SmallestDotnetHelloWorlds](https://github.com/AustinWise/SmallestDotnetHelloWorlds) · [wpfaot](https://github.com/lezzi/wpfaot)
- [ActivityWatch low-level performance measurements](https://forum.activitywatch.net/t/low-level-performance-measurements/343) · [ActivityWatch #262](https://github.com/ActivityWatch/activitywatch/issues/262) · [ActivityWatch #296](https://github.com/ActivityWatch/activitywatch/issues/296) · [aw-server-rust #113](https://github.com/ActivityWatch/aw-server-rust/issues/113)

**Safety / operations**
- [PowerToys full-screen detection PR](https://github.com/microsoft/PowerToys/pull/45891) · [Riot Vanguard support](https://support-valorant.riotgames.com/hc/en-us/articles/360044648213-Understanding-Riot-Vanguard) · [CyrFlip antivirus/SmartScreen notes](https://serzhyale.github.io/CyrFlip/trust.html) · [Protocol0 security notes](https://github.com/lebrunthibault/protocol0/blob/main/SECURITY.md)
- [Windowspersistence: Registry Run keys and StartupApproved](https://www.windowspersistence.com/en/techniques/registry-run-keys) (secondary; treat StartupApproved byte semantics as undocumented and verify per OS build)
