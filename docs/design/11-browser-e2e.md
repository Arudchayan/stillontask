# 11 — Real-browser end-to-end verification of the companion path

**Date:** 31 December 2026 · **Status:** Verified (Edge 159 stable, Chrome for Testing 151) · branded Google Chrome 159 blocked by design · **Verification time:** ~11:06–11:18 local (UTC+1)

**Path exercised:**

```text
companion/.output/chrome-mv3 (MV3, pinned ID gmhmgdaeinjaaajfejdjidgeclaemmjb)
  └─ nativeMessaging (connectNative "com.stillontask.host")
       └─ stillontask-nm.exe (copied release binary)
            └─ \\.\pipe\StillOnTask.<user SID>
                 └─ stillontask.exe (copied release tray, --log <temp>)
                      ├─ bridge ingest: "bridge: client connected" / "bridge: disconnected"
                      └─ Today window: "msedge.exe · beta.test" / "chrome.exe · beta.test"
```

**Bottom line:** The real browser path works end to end on **Microsoft Edge 159** (stable branded build) and on **Chrome for Testing 151** (the Playwright `chromium-1234` build already on the machine). Both loaded the unpacked extension under the pinned ID, launched the registered native host, received `hello_ack` from the tray via the named pipe, reported domain changes across navigation and tab switches, rendered the popup, and produced the domain in the tray's Today window (`<browser exe> · beta.test`). **Branded Google Chrome 159 ignores `--load-extension` and `--disable-extensions-except`** (hardcoded block since Chrome 142; `--disable-features=DisableLoadExtensionCommandLineSwitch` no longer helps), so Chrome 159 needs the manual `chrome://extensions` → **Load unpacked** step. **No companion code or config fix was needed.** All per-user registry/manifest changes and temp artifacts were removed afterwards; the machine is back to its before-state.

---

## 1. Browser matrix

| Browser | Version | Binary | `--load-extension` honoured? | Pinned ID loaded | Bridge connect + `hello_ack` | Domain reporting | Popup | Today window |
|---|---|---|---|---|---|---|---|---|
| Microsoft Edge (stable) | 159.0.4402.78 | `C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe` | **Yes** | **Yes** (`gmhmgdaeinjaaajfejdjidgeclaemmjb`) | **Yes** (`hostVersion: "0.0.1"`) | **Yes** α→β→γ→β | **Yes** (`Connected`, `beta.test`) | **Yes** (`msedge.exe · beta.test`) |
| Chrome for Testing (Playwright `chromium-1234`) | 151.0.7922.34 | `%LOCALAPPDATA%\ms-playwright\chromium-1234\chrome-win64\chrome.exe` | **Yes** | **Yes** | **Yes** (`hostVersion: "0.0.1"`) | **Yes** α→β→γ→β | **Yes** (`Connected`, `beta.test`) | **Yes** (`chrome.exe · beta.test`) |
| Google Chrome (branded stable) | 159.0.8154.113 | `C:\Program Files (x86)\Google\Chrome\Application\chrome.exe` | **No** (silently ignored; warned in stderr) | No | n/a | n/a | n/a | n/a |
| Google Chrome (branded) + `--disable-features=DisableLoadExtensionCommandLineSwitch` | 159.0.8154.113 | same | **No** (feature removed in Chrome 142) | No | n/a | n/a | n/a | n/a |

The test pages were local HTTP pages on `alpha.test`, `beta.test` and `gamma.test`, mapped to a `127.0.0.1` Node HTTP server with `--host-resolver-rules="MAP alpha.test 127.0.0.1, MAP beta.test 127.0.0.1, MAP gamma.test 127.0.0.1"`. That keeps the test deterministic and offline while still producing ordinary `http://alpha.test:<port>/a` URLs for the extension (registrable domain `alpha.test`; `.test` is not on the intranet suffix blocklist and `tldts` returns `alpha.test`).

---

## 2. Environment and before-state snapshot (captured before any change)

- Windows 11, Node **v24.19.0**, PowerShell **7.6.11**.
- Release binaries copied from `target\release` **before** any test (so other builds could not affect the run):
  - `stillontask.exe` — 714,752 bytes, SHA-256 `20CC8100069FFBC25D2FCF4375666BE6288D7E75DCB6CF6E0FC7504838592A46`
  - `stillontask-nm.exe` — 244,224 bytes, SHA-256 `65BBD1E701603B6EAACE69897EBAB21CAE7942F38C65B090C93588808129C2D0`
  - Copied into a temp directory keeping the exact base names (`stillontask.exe`, `stillontask-nm.exe`) because the tray's `PipeHub` accepts clients whose image base name is `stillontask-nm.exe`, and the host verifies the pipe server image base name is `stillontask.exe`.
- HKCU native-messaging keys for `com.stillontask.host` (Chrome, Edge, Brave, Chromium): **all absent**.
- `%LOCALAPPDATA%\StillOnTask\native-host\com.stillontask.host.json`: **absent** (no `native-host` directory existed).
- `%LOCALAPPDATA%\StillOnTask\`: **existed** with real dev data — `config.toml` (673 B) and `data\{key.blob,state.bin,state.bak}`. These were **not deleted, overwritten or uninstalled**; running the tray updated `data\state.bin` / `state.bak` as normal runtime state (acceptable, same as launching the app).
- `%LOCALAPPDATA%\Programs\StillOnTask`: **absent**.
- No `stillontask.exe` / `stillontask-nm.exe` processes running; no `StillOnTask.*` pipe present.

---

## 3. What was run

All scripts, profiles, log files and binary copies lived in one temp directory (`%TEMP%\opencode\sot-browser-e2e-<timestamp>`), deleted after the run.

### 3.1 Tray copy

```powershell
Start-Process -FilePath <temp>\stillontask.exe -ArgumentList '--log', '<temp>\tray.log' -PassThru
```

Log confirmed the tray was up (`loop ready`, PID 23324), and the per-user pipe appeared (name `\\.\pipe\StillOnTask.<current user SID>`; the actual SID is omitted here).

The tray's Today window was opened via `WM_COMMAND` 8 to the hidden window (`StillOnTask.HiddenWindow` / `StillOnTask`); tray log recorded `today opened`. Keeping it open in the background lets the tray's 1 Hz `refresh_today` push its view model (foreground exe + fresh focused site) into the window, which was then captured non-activating with `PrintWindow(..., PW_RENDERFULLCONTENT)`.

### 3.2 Native-host registration (real, reversible)

```powershell
# Dry-run first (writes only a temp manifest, no registry change)
pwsh -NoProfile -File companion\scripts\install-host.ps1 -HostExe <temp>\stillontask-nm.exe -WhatIf

# Real per-user registration
pwsh -NoProfile -File companion\scripts\install-host.ps1 -HostExe <temp>\stillontask-nm.exe
```

Written manifest (`%LOCALAPPDATA%\StillOnTask\native-host\com.stillontask.host.json`):

```json
{
  "name": "com.stillontask.host",
  "description": "StillOnTask companion bridge",
  "path": "C:\\Users\\DELL\\AppData\\Local\\Temp\\opencode\\sot-browser-e2e-20261231-110646\\stillontask-nm.exe",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/"]
}
```

Registry keys written: `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host`, `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host`, `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host` (default value = manifest path).

### 3.3 Direct host ↔ tray probe (isolating the pipe path)

Before the browser runs, the copied host was invoked directly with a framed `hello` and one observation on stdin:

```text
argv: chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/ --parent-window=0
stdout frame: {"kind":"hello_ack","v":1,"protocol":1,"host_version":"0.0.1"}
exit: 0
tray.log: bridge: client connected   (line 423)
tray.log: bridge: disconnected       (line 425)
```

This proves host ↔ pipe ↔ tray ingest works independently of the browser.

### 3.4 Browser launches (exact flags)

Common flags for every attempt (fresh temp `--user-data-dir` per label, so no real profile was touched):

```text
--user-data-dir=<temp>\<label>-profile
--no-first-run --no-default-browser-check --disable-default-apps --disable-sync
--disable-background-networking --disable-component-update --disable-search-engine-choice-screen
--remote-debugging-port=<free port> --remote-allow-origins=*
--load-extension=E:\Repos\StillOnTask\companion\.output\chrome-mv3
--disable-extensions-except=E:\Repos\StillOnTask\companion\.output\chrome-mv3
--enable-logging=stderr
--host-resolver-rules=MAP alpha.test 127.0.0.1, MAP beta.test 127.0.0.1, MAP gamma.test 127.0.0.1
http://alpha.test:<httpPort>/a
```

Chrome 159 attempts (plain, and with extra `--disable-features=DisableLoadExtensionCommandLineSwitch`) used the branded Chrome binary above; Edge 159 and Chrome for Testing 151 used no extra flags.

A Node 24 script (built-in `WebSocket`, no Playwright package needed) served the local pages, launched the browser via `spawn`, connected to the browser-level CDP WebSocket (`/json/version`), and:

1. waited for a target whose URL starts with `chrome-extension://gmhmgdaeinjaaajfejfdjidgeclaemmjb/` (`background.js` service worker). Built-in component-extension service workers (e.g. `nkeimhogjdpnpccoofpliimaahmaaome`) were ignored;
2. attached to the service worker (`Target.attachToTarget` flattened), called `Runtime.enable`, and waited until `chrome.runtime.id` equalled the pinned ID;
3. brought the browser window to OS foreground (CDP `Page.bringToFront` plus a Win32 `SetForegroundWindow` helper keyed on the spawned browser PID — user Chrome/console windows were competing for focus on this shared desktop);
4. polled `chrome.storage.local.get(null)` → `companionStatus`, read window/tab diagnostics via `chrome.windows.getLastFocused` / `chrome.tabs.query`, and drove navigation via `Page.navigate`, new tabs via `Target.createTarget`, tab close via `Target.closeTarget`;
5. opened `chrome-extension://<pinned-id>/popup.html` in a **background** tab and read the rendered popup DOM (`#pill-label`, `#domain`, `#detail`) plus its `chrome.storage.local.get(null)`;
6. captured the tray's Today window with `PrintWindow` while the browser window was foreground and connected;
7. closed only the browser process tree it spawned (`Browser.close`, then `taskkill /PID <spawned pid> /T /F` fallback) and verified `bridge: disconnected` in the tray log.

---

## 4. Results and evidence

### 4.1 Edge 159 (stable) — verified end to end

- Extension target: `chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/background.js`; `chrome.runtime.id` = pinned ID; manifest `StillOnTask Companion` v0.1.0, permissions `storage,tabs,nativeMessaging`.
- Storage transitions (`companionStatus` observed from the service worker, timestamps UTC from `updatedAt`):

| Phase | `connection` | `domain` | `reason` | `hostVersion` | `updatedAt` (ms) |
|---|---|---|---|---|---|
| initial connect | `connected` | `alpha.test` | `null` | `0.0.1` | 1798712078879 |
| navigate to `http://beta.test:<port>/b` | `connected` | `beta.test` | `null` | `0.0.1` | 1798712081525 |
| new active tab `http://gamma.test:<port>/c` | `connected` | `gamma.test` | `null` | `0.0.1` | 1798712087269 |
| close gamma tab (back to beta tab) | `connected` | `beta.test` | `null` | `0.0.1` | 1798712089219 |
| after background popup tab closed | `connected` | `beta.test` | `null` | `0.0.1` | 1798712089219 (unchanged, deduped) |

- Popup rendered in the background tab (also the popup's own `chrome.storage.local.get(null)` showed the same `companionStatus` `{connection:"connected", domain:"beta.test", reason:null, hostVersion:"0.0.1"}`):

```json
{
  "pillLabel": "Connected",
  "domain": "beta.test",
  "detail": "Sharing the active site with StillOnTask.",
  "pillClass": "pill pill--connected"
}
```

- Tray log (`tray.log`) evidence, lines 485–522 (code-only log; tick/foreground lines elided):

```text
485: bridge: client connected
488: fg exe=msedge.exe pid=26752 class=Chrome_WidgetWin_1 fullscreen=false has_title=true
...
522: bridge: disconnected          ← after the spawned Edge process exited
```

- Tray-side domain ingestion (Today window, captured while Edge was foreground at `Beta Page - Personal - Microsoft Edge`): window titled `StillOnTask — Today` showed **`Watching`** and **`msedge.exe · beta.test`** above the `Social 0s / 30m` and `Video 0s / 45m` rules. (The running log never contains domains, so the Today window is the direct tray-side proof.)
- Edge during test showed its unpacked-extension prompt "Turn off extensions in developer mode" once (it briefly took foreground during one intermediate capture); after re-focusing the page, the final capture showed `msedge.exe · beta.test` as above.

### 4.2 Chrome for Testing 151 — verified end to end

- Browser product via CDP: `Chrome/151.0.7922.34` (window titles read `Google Chrome for Testing`); binary is the local Playwright build `%LOCALAPPDATA%\ms-playwright\chromium-1234\chrome-win64\chrome.exe`.
- Extension target and `chrome.runtime.id`: pinned `gmhmgdaeinjaaajfejdjidgeclaemmjb`, same manifest (v0.1.0, `storage,tabs,nativeMessaging`).
- Storage transitions:

| Phase | `connection` | `domain` | `reason` | `updatedAt` (ms) |
|---|---|---|---|---|
| initial | `connected` | `alpha.test` | `null` | 1798712189953 |
| beta navigation | `connected` | `beta.test` | `null` | 1798712194922 |
| gamma new active tab | `connected` | `gamma.test` | `null` | 1798712200695 |
| back to beta tab | `connected` | `beta.test` | `null` | 1798712201144 |
| after popup tab closed | `connected` | `beta.test` | `null` | 1798712204746 |

- Popup DOM:

```json
{
  "pillLabel": "Connected",
  "domain": "beta.test",
  "detail": "Sharing the active site with StillOnTask.",
  "pillClass": "pill pill--connected"
}
```

- Tray log evidence (lines 629–673):

```text
629: bridge: client connected
632: fg exe=chrome.exe pid=24824 class=Chrome_WidgetWin_1 fullscreen=false has_title=true
...
673: bridge: disconnected
```

- Today window capture (foreground title `Beta Page - Google Chrome for Testing`): **`StillOnTask — Today`**, `Watching`, **`chrome.exe · beta.test`**, `Social 0s / 30m`, `Video 0s / 45m`.

### 4.3 Not-focused behaviour (observed during a debug run)

Before any page was focused (Edge window in background), the extension still connected and reported the unfocused state instead of a stale domain:

```json
"companionStatus": { "connection": "connected", "domain": null, "hostVersion": "0.0.1", "reason": "not_focused", "updatedAt": 1798712047487 }
```

Popup in that state rendered: pill `Connected`, domain `—`, detail `Browser is not in focus.`, class `pill pill--connected`.

### 4.4 Branded Google Chrome 159 — blocked (expected, documented)

Attempts: plain `--load-extension` + `--disable-extensions-except`, and with `--disable-features=DisableLoadExtensionCommandLineSwitch`.

- `extensionLoaded: false`; no target URL started with `chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/`. Targets present were only Chrome's built-in component extensions (`nkeimhogjdpnpccoofpliimaahmaaome`, `admccjkmockfdflocgggjfgdacdodkdf`, `fignfifoniblkonapihmkfakmlgkbkcf`) and the `http://alpha.test:<port>/a` page.
- `Default\Preferences` and `Default\Secure Preferences` in the fresh profile contained **no** mention of the pinned ID.
- Chrome stderr (`--enable-logging=stderr`) for both attempts:

```text
WARNING:chrome\browser\extensions\extension_service.cc:450] --disable-extensions-except is not allowed in Google Chrome, ignoring.
```

- This matches Chromium's removal of the command-line extension switches in branded builds (Chrome 137; `extensions_features::kDisableLoadExtensionCommandLineSwitch` itself was removed in Chrome 142, so `--disable-features=...` is dead). Manual **Load unpacked** from `chrome://extensions` (Developer mode) remains the supported path for branded Chrome; the manifest `key` still yields the same pinned ID there.

### 4.5 Privacy check on the tray log

`tray.log` across the whole session was searched for `alpha.test`, `beta.test`, `gamma.test`: **0 matches**. The tray log records only code strings and the foreground executable name (`fg exe=...`), never domains, URLs or titles, consistent with the design. Domains reached the tray only in the Today window (`msedge.exe · beta.test`, `chrome.exe · beta.test`).

---

## 5. Cleanup verification

| Item | Before | After |
|---|---|---|
| `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.stillontask.host` | absent | **absent** |
| `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.stillontask.host` | absent | **absent** |
| `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.stillontask.host` | absent | **absent** |
| `HKCU\Software\Chromium\NativeMessagingHosts\com.stillontask.host` | absent | **absent** |
| `%LOCALAPPDATA%\StillOnTask\native-host\com.stillontask.host.json` | absent | **absent** (empty `native-host` dir also removed) |
| `%LOCALAPPDATA%\Programs\StillOnTask` | absent | **absent** |
| `%LOCALAPPDATA%\StillOnTask\config.toml` + `data\*` | present | **present** (config untouched; tray runtime updated `data\state.bin`/`state.bak`, as expected; nothing uninstalled) |
| Temp test dir, browser profiles, copies, logs, dry-run manifest dir | — | **deleted** |
| `stillontask.exe` / `stillontask-nm.exe` processes; test browser processes; `\\.\pipe\StillOnTask.*` | none | **none** |

How cleanup was done: closed Today window (`today closed` in log) → `WM_CLOSE` to the copied tray's hidden window after confirming PID 23324's path was the temp copy (exited cleanly) → `pwsh -File companion\scripts\uninstall-host.ps1` (removed the 3 HKCU keys and deleted the manifest) → removed the now-empty `native-host` directory → deleted the temp workspace and the `install-host.ps1 -WhatIf` temp directory.

---

## 6. Companion code/config fixes needed

**None.** The extension, popup, native host, pipe hub and tray bridge worked as designed on the first full runs; no source or config was changed. For the record, the companion checks were rerun after the session and stay green:

- `npm test` → 4 files, **56 tests passed**
- `npm run typecheck` → exit 0
- `node scripts/check-manifest.mjs` → `manifest OK: v0.1.0, id=gmhmgdaeinjaaajfejdjidgeclaemmjb, permissions=nativeMessaging,storage,tabs, no host_permissions/content_scripts, background.js=7709 B`

The only edit is documentation: the stale "Not yet run" bullet in `companion/README.md` now reflects the verified browser E2E and points here.

### Test-harness pitfalls (for future automation, not product bugs)

- Match the extension service worker by the **pinned origin** (`chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/`); Chromium/Edge expose several built-in component-extension `service_worker` targets (e.g. `nkeimhogjdpnpccoofpliimaahmaaome`).
- After `Target.attachToTarget` on an MV3 worker, call `Runtime.enable` and wait until `chrome.runtime.id === <pinned id>` before evaluating; otherwise `chrome` can be `undefined` or `chrome.runtime` unbound for the first second.
- On a shared/busy desktop, launching the browser is not enough to guarantee OS focus; activate the test window explicitly (`Page.bringToFront` plus `SetForegroundWindow` on the spawned PID's `Chrome_WidgetWin_1` window) before asserting `focused: true`. Opening the Today window for verification takes foreground, so capture it with `PrintWindow` while the browser is foreground (or expect the tray to show `stillontask.exe`).
- Branded Chrome 137+ silently ignores `--load-extension`; verify via targets/profile, not by looking at the toolbar.

---

## 7. Manual verification steps (human, ~5 minutes)

### Prerequisites

1. Build the extension once:

   ```powershell
   cd companion
   npm ci
   npm run build          # -> companion\.output\chrome-mv3, runs the manifest guard
   ```

2. Start StillOnTask (installed app, or a copy of the release binaries in a temp dir with the same base names) with a log so the bridge events are visible:

   ```powershell
   <dir>\stillontask.exe --log <dir>\tray.log
   ```

   Wait for `loop ready`. Leave it running.

3. Register the native host for the current user (adjust `-HostExe` to the built/installed `stillontask-nm.exe`; default is `%LOCALAPPDATA%\Programs\StillOnTask\stillontask-nm.exe`):

   ```powershell
   pwsh -NoProfile -File companion\scripts\install-host.ps1 -HostExe <dir>\stillontask-nm.exe
   ```

   Optional sanity check: `tray.log` is code-only; `install-host.ps1` prints the manifest path and the three HKCU keys it wrote.

### Load the extension

- **Edge (stable) — command line works:** launch from a terminal (close Edge windows using a real profile first, or use a throwaway profile dir; the command below opens a separate instance):

  ```powershell
  & 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe' `
    --user-data-dir="$env:TEMP\sot-companion-profile" --no-first-run --no-default-browser-check `
    --load-extension="<repo>\companion\.output\chrome-mv3" `
    --disable-extensions-except="<repo>\companion\.output\chrome-mv3" `
    https://example.com/
  ```

  (Replace `<repo>` with the checkout path, e.g. `E:\Repos\StillOnTask`.)

  If Edge shows the "Turn off extensions in developer mode" bubble, dismiss it / click back into the page (the extension only reports while its window is focused).

- **Chrome 159 (branded) — manual load required** (the flags above are ignored on Chrome 137+):
  1. Open `chrome://extensions`, turn on **Developer mode**.
  2. Click **Load unpacked** and select `<repo>\companion\.output\chrome-mv3` (e.g. `E:\Repos\StillOnTask\companion\.output\chrome-mv3`).
  3. Confirm the card shows `StillOnTask Companion` 0.1.0 and ID `gmhmgdaeinjaaajfejdjidgeclaemmjb` (pinned by `key`). Same flow on Edge via `edge://extensions` if you prefer manual loading.

### Verify behaviour

1. Keep the browser window in the foreground with an `http(s)` page open (e.g. `https://example.com/`). The tray log should gain `bridge: client connected` (within a second or two).
2. Click the StillOnTask Companion toolbar icon: popup should show pill **Connected**, domain **`example.com`**, text "Sharing the active site with StillOnTask." (If the app is stopped, the pill shows **App not running** with a `!` badge; private/incognito, `chrome://`/`edge://`, localhost/IP/intranet and ignored sites show a reason instead of a domain, and a blurred browser shows "Browser is not in focus.")
3. Navigate to a different base domain (e.g. `https://www.iana.org/`) and open/switch a second tab. Popup domain should follow the active tab in the focused window (`iana.org`, …).
4. Tray-side confirmation while the browser stays focused: hover the tray icon — the tooltip should read `StillOnTask — <browser>.exe · <domain>` (e.g. `StillOnTask — msedge.exe · iana.org` or `StillOnTask — chrome.exe · iana.org`).
5. Today window: with the browser kept in the foreground, open Today (this is what the automated run did by posting `WM_COMMAND 8` to `StillOnTask.HiddenWindow`). The line under **StillOnTask** should read `<browser>.exe · iana.org`. **Caveat for manual use:** clicking the tray icon and choosing **Open Today** normally moves focus away from the browser before the window opens, so the "current" line then shows whatever is actually in front (`stillontask.exe`, `explorer.exe`, …) and refreshes to it every tick; that is expected from the current foreground-based model, not a bridge failure. Use the tooltip (step 4) or the automated `WM_COMMAND 8` approach to see the site in Today.
6. Close the browser (or navigate away from the app): `tray.log` should gain `bridge: disconnected` (or `bridge: client disconnected` if another connection still holds the shared state).
7. `tray.log` must **not** contain any visited domain or URL.

### Cleanup

```powershell
# Quit StillOnTask from the tray (or close it cleanly if it was a temp copy)
pwsh -NoProfile -File companion\scripts\uninstall-host.ps1
```

`uninstall-host.ps1` removes only the three `com.stillontask.host` HKCU keys that point at its manifest and deletes `com.stillontask.host.json`; it does not touch `config.toml` or `data\`. You may remove the empty `%LOCALAPPDATA%\StillOnTask\native-host` folder and your temp browser profile afterwards. If you loaded the extension manually in a real browser profile, remove it from `chrome://extensions` / `edge://extensions`.

### Troubleshooting

| Symptom | Likely cause / fix |
|---|---|
| Popup says **App not running** | Tray is not running, or the running tray is not a bridge-enabled build / wrong pipe user. Start the tray and check `loop ready`. |
| Popup stays **Waiting** and log never shows `bridge: client connected` | Extension loaded under the wrong ID (must be `gmhmgdaeinjaaajfejdjidgeclaemmjb` — check `chrome://extensions`), host manifest missing/mismatched (re-run `install-host.ps1` and inspect `com.stillontask.host.json` `allowed_origins`), or `stillontask-nm.exe` cannot pass the pipe checks (tray server image name must be `stillontask.exe` in the same session; host client image name `stillontask-nm.exe`). |
| Popup shows **Connected** but domain is `—` with reason | Browser window isn't focused; page is `chrome://`/`edge://`/PDF/incognito; or host is localhost/IP/intranet/ignored. Focus the browser window on an `http(s)` page. |
| Chrome ignores `--load-extension` | Expected on branded Chrome 137+; use `chrome://extensions` → Load unpacked, or Edge / Chrome for Testing for automation. |
| `bridge: bad hello` / no connection | Ensure the manifest's `allowed_origins` is exactly `chrome-extension://gmhmgdaeinjaaajfejdjidgeclaemmjb/` (trailing slash) and `stillontask-nm.exe` is the release binary matching this manifest. |

---

## 8. Limits of this verification

- Test pages were local `http://*.test` pages mapped to `127.0.0.1` via Chromium's host resolver; public HTTPS sites (e.g. `https://example.com/`) were not required and were not part of the automated run. Domain reduction and the protocol treat them identically (`https://` is covered by the unit tests and the same `http(s)` observer path).
- Only Chrome/Edge MV3 (Chromium) was tested; Firefox is not wired (`ALLOWED_FIREFOX_EXTENSIONS` stays empty).
- Incognito/private windows, audible tabs, ignored-domain UI and the actual `--log`-less production run were not re-exercised here (covered by the Vitest suite: 56 tests). Branded Chrome 159 was verified as blocked for command-line loading, not verified via a manual Load unpacked click in this automated session.
- The tray's runtime state under `%LOCALAPPDATA%\StillOnTask\data\` was updated by running the copied tray, as any normal app launch would; `config.toml` was untouched and nothing was uninstalled.
