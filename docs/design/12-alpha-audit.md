# 12 — Alpha Security, Privacy & Correctness Audit

**Date:** 31 December 2026
**Target:** commit `463cbb4` ("Add alpha runtime, hardened bridge, Today window, copy pack, CI and packaging")
**Reviewer:** independent, read-only security & correctness audit
**Verdict:** **Conditional GO for private alpha.** No Critical or High security defects were found in the committed code. There are 7 Medium findings (one data-loss edge, one Rust-soundness issue, two user-visible correctness bugs, a DPI wiring bug, one alpha design gap and one installer-lifecycle gap), 8 Low findings and 4 Info notes. The security spine (pipe DACL, both-side peer verification, host allowlist, strict framing, AEAD+DPAPI store, pinned CI actions) is implemented carefully and tested. Conditions are F-01, F-02 and the cheap correctness fixes F-03–F-05 before handing builds to testers.

## 1. Scope and method

Reviewed at `463cbb4`: `crates/stillontask/src/*`, `crates/sot-bridge/src/*`, `crates/stillontask-nm/src/*`, `crates/sot-store/src/lib.rs`, `crates/sot-core/src/*`, `crates/sot-copy/src/render.rs`, `crates/sot-platform-windows/src/*`, `crates/sot-surface-windows/src/{card,today,today_layout,layout}.rs`, `companion/src/**`, `companion/wxt.config.ts`, `companion/scripts/*`, `packaging/windows/stillon-task.nsi`, `packaging/build-release.ps1`, `.github/workflows/{ci,release}.yml`, and the claims in `README.md`, `PRIVACY.md`, `SECURITY.md`, ADR 0001, synthesis §6–§9 and design 09 §3.

Verification run (temp-dir tests only; no real user data or registry writes): `cargo test --workspace` passed all 389 tests (0 failures) on the working tree at audit time; `npm test` in `companion/` passed 56/56; manual source review plus greps for network APIs, `unsafe`, `unwrap`/`expect` and sensitive log lines.

**Worktree note:** during the audit, four files (`app.rs`, `nudge.rs`, `runtime.rs`, `tray.rs`) received uncommitted edits from another session (plaintext export, generic tray notifications). All findings and line numbers reference `463cbb4`; the uncommitted work was not reviewed.

## 2. Findings summary

| ID | Sev | Area | Finding | Location (`463cbb4`) | Effort |
|---|---|---|---|---|---|
| F-01 | **Medium** | Store / data loss | Transient read error is reported as `Corrupt` → destructive reset (key + history deleted) | `sot-store/src/lib.rs:171-199`, `runtime.rs:65-75,137-147` | S |
| F-02 | **Medium** | UI soundness | `TrackPopupMenu` modal loop re-enters `wndproc` while `state_mut` hands out `&'static mut AppState` → aliased `&mut`, nested ticks during menu | `app.rs:429-433,440-512,924-942`; `tray.rs:288-350` | M |
| F-03 | **Medium** | Correctness | `app.idle_threshold_sec` validated/documented but ignored; 60 s hard-coded | `app.rs:64,170-188`; `config.rs:52-56`; `README.md:150` | S |
| F-04 | **Medium** | Correctness / UX | "5 more minutes" shown when snooze refused (2/day); ignored `false` makes the button silently do nothing | `app.rs:740-746`; `engine.rs:613-634`; `nudge.rs:152-170` | S |
| F-05 | **Medium** | UI / DPI | Per-Monitor-V2 DPI never enabled; card/Today blurry on scaled displays | `card.rs:88-91`, `today.rs:122-123`; `app.rs:203-309` | S |
| F-06 | **Medium** | Product safety | No windowed-call process suppression (Zoom/Teams/Meet/Webex); cards can pop over client calls | `app.rs:676-689`; `nudge.rs:275-284`; `00-synthesis.md:275` | M |
| F-07 | **Medium** | Installer | No running-instance handling on upgrade; uninstaller deletes Chrome/Edge/Brave host keys unconditionally | `stillon-task.nsi:122-164,192-194`; `uninstall-host.ps1:40-58` | S–M |
| F-08 | **Low** | Bridge robustness | One next-instance creation failure permanently ends the bridge accept loop | `pipe.rs:625-630,660-671`; `bridge.rs:199-235` | S |
| F-09 | **Low** | Multi-session | Per-user pipe + per-session mutex + same-session check: second Windows session can never bind pipe | `bridge.rs:177-197`; `pipe.rs:894-921`; `single_instance.rs:28-35` | M |
| F-10 | **Low** | Resources | Unbounded client threads, no read timeout, no frame-rate cap; rejected connects log at 10/s | `bridge.rs:199-291`; `pipe.rs:838-846`; `stillontask-nm/src/main.rs:239-278` | M |
| F-11 | **Low** | Crypto hygiene | DPAPI plaintext output freed with `LocalFree` without zeroing | `dpapi.rs:30-44` | S |
| F-12 | **Low** | Privacy claim | Config parse errors logged with TOML snippet (may contain a domain) vs "log never contains domains" | `paths.rs:103-123`; `app.rs:1083-1089`; `README.md:93`; `PRIVACY.md:24` | S |
| F-13 | **Low** | Design gap | Data dir has no explicit DACL/reparse-point checks (design §7/§9; current docs do not claim them) | `paths.rs:138-158`; `sot-store/src/lib.rs:151,395-407` | M |
| F-14 | **Low** | Attribution | Foreground Firefox (or other no-companion browser) can inherit another browser's fresh domain for up to 20 s | `bridge.rs:28-39,128-138`; `observer.ts:71-111` | M |
| F-15 | **Low** | UI edge | `WM_DPICHANGED` resets Today to default size; tiny race sets `open=true` after close | `today.rs:434-455,514-522` | S |
| F-16 | **Info** | State hygiene | `ExtState.connected` not refcounted/cleared for non-owner disconnect; unused in production | `bridge.rs:61-62,102-109,211-220,266` | S |
| F-17 | **Info** | Bookkeeping | Gate close, pause and "Nudge me now" drop an active card without recording an outcome | `app.rs:621-624,963-965,1177-1179` | S |
| F-18 | **Info** | Release process | Release workflow builds/uploads from tags without tests or a protected environment (matches docs) | `release.yml:19-24,30-34,88-93` | S |
| F-19 | **Info** | Documented trade-off | Same-user process can add pipe instances after bind and run a renamed/real copy of our exes; out of threat model | `pipe.rs:9-25,544-552`; `auth.rs:10-13`; `SECURITY.md:48` | — |

## 3. Detailed findings

### F-01 — Transient store read errors cause destructive reset (Medium)

`EncryptedStore::load` (`sot-store/src/lib.rs:171-199`) treats only `NotFound` on the primary as missing; any other `fs::read` failure falls through, and *any* non-`NotFound` failure reading the backup (or any backup decode failure) returns `StoreError::Corrupt`. `Runtime` classifies `Corrupt` as recoverable and runs `reset_and_reopen` (`runtime.rs:65-75,137-147,101-122`), deleting `state.bin`, `state.bak` **and `key.blob`** and minting a fresh key. A transient sharing/permission error (AV scan, backup tool, sync client) therefore destroys the current logical day's rule state, contradicting the module rule that "unexpected I/O errors keep the engine in memory" (`runtime.rs:4-8`).

**Fix:** Only `ErrorKind::NotFound` may mean missing; map other read errors to `StoreError::Io`. Reserve `Corrupt` for files that were readable and failed authentication/deserialization. Add a test where `state.bin` is unreadable and no backup exists. **Effort:** S.

### F-02 — Re-entrant `wndproc` with `&'static mut AppState` (Medium)

`state_mut` (`app.rs:429-433`) returns `Option<&'static mut AppState>` from `GWLP_USERDATA`. `wndproc` → `handle_message` holds it across `on_tray_message` → `TrayIcon::show_menu` → `TrackPopupMenu` (`tray.rs:288-350`, call at 333), which runs a modal message loop. While the menu is open, `WM_TIMER` and `WM_APP_FOREGROUND` dispatch to the same `wndproc`, creating a second `&mut AppState` while the first is live. The nested `tick` mutates `state.tray` (e.g. `refresh_tray` → `apply_tip` → `record_tip`, mutating `last_tip`), drops/replaces cards and writes files while the outer frame still holds `state.tray.as_ref()` and later calls `handle_menu_command(state, …)`. That is aliased-`&mut` undefined behaviour, and behaviourally lets ticks/cards run behind an open tray menu.

**Fix:** Do not hold `&mut AppState` across `TrackPopupMenu`: copy the `HWND`/menu inputs, run `show_menu` without borrowing `AppState`, then re-borrow afterwards (or suppress timer handling while the menu is open). Do not hand out `&'static mut` from an OS pointer. **Effort:** M.

### F-03 — `app.idle_threshold_sec` is ignored (Medium)

`Config` validates `app.idle_threshold_sec` (1–3600) and calls it "carried for the host that samples idle time" (`config.rs:52-56,313-317`); `README.md:150` and `config.example.toml:14` present it as the idle threshold. The tray uses `const IDLE_THRESHOLD_SECONDS: u64 = 60` (`app.rs:64,182`); nothing reads the config field. A user setting 5 minutes or 15 seconds sees no effect.

**Fix:** Resolve the threshold from `runtime.engine().config().app.idle_threshold_sec` (60 in benchmark/no-runtime mode), pass it into `is_user_active`, add a test. **Effort:** S.

### F-04 — "5 more minutes" silently fails after two snoozes (Medium)

Every card renders three buttons (`nudge.rs:152-170,173-181`). On click, `poll_card` calls `engine.snooze(&rule_id, 5, wall)`, ignores the `bool`, records `Action::Snoozed` and clears any deferred effect (`app.rs:740-746,774-785`). `Engine::snooze` returns `false` once `snooze_count >= MAX_SNOOZES_PER_DAY` (2) (`engine.rs:613-634`). The card vanishes and no snooze starts; because the limit boundary was already emitted, no card returns while the user stays on the target, so the button's promise is simply broken.

**Fix:** Check `rule_status_for(id).snoozes_used < MAX_SNOOZES_PER_DAY` before showing/render the button without "5 more minutes" (or relabel it); handle a refused snooze explicitly in `poll_card`; add a cap test. **Effort:** S.

### F-05 — DPI awareness never enabled (Medium)

`enable_per_monitor_dpi()` exists (`card.rs:88-91`) and both surface docs require it once before creating windows (`today.rs:122-123`, `sot-surface-windows/src/lib.rs:36-38`), matching S4's mixed-DPI criterion (`09-architecture-review.md:69`). `crates/stillontask` never calls it at `463cbb4` (grep-verified) and has no DPI-aware manifest. On 125–200 % displays the card and Today are bitmap-scaled by DWM (blurry text/edges); coordinates stay consistently virtualised so placement still works, but `GetDpiForWindow` returns 96 and the per-monitor code paths never see a real DPI.

**Fix:** Call `enable_per_monitor_dpi()` at the top of `app::run` before creating the hidden window (or ship a PerMonitorV2 manifest). **Effort:** S.

### F-06 — No windowed-call suppression (Medium, design gap)

The show gate checks pause, lock, suspend, session-active, QUNS `AcceptsNotifications` and foreground fullscreen (`app.rs:676-689`; `nudge.rs:275-284`). There is no Zoom/Teams/Meet/Webex process check. A windowed video call is not QUNS busy/presentation/fullscreen, so a Coach card can pop over a client call — the plan's #1 product risk (`00-synthesis.md:63,275`), and §8.2 lists the heuristic as alpha scope. README/PRIVACY do not claim it, so this is an unimplemented guard rather than a false claim.

**Fix:** Gate cards when the foreground process is a known conferencing executable (zoom.exe, ms-teams.exe, teams.exe, webexmta.exe), or explicitly list the omission as a known alpha limitation for testers. **Effort:** M.

### F-07 — Installer upgrade and uninstall ownership (Medium)

1. **Upgrade while running.** The install section overwrites `stillontask.exe`/`stillontask-nm.exe` (`stillon-task.nsi:122-134`) without closing a running tray (the uninstaller does at 169-175). Manual updates are the documented path (`README.md:195`), and `stillontask-nm.exe` is a long-lived native host (`connection.ts:129-171`; `stillontask-nm/src/main.rs:207-230`), so installing with the tray open or a browser profile connected can fail on a locked file.
2. **Uninstall ownership.** Uninstall unconditionally deletes the Chrome/Edge/Brave `com.stillontask.host` keys (`stillon-task.nsi:192-194`). The dev script correctly deletes only when the value equals the manifest path (`uninstall-host.ps1:47-51`). A value pointing at another install dir or dev registration is still deleted.

**Fix:** Ask the running tray to exit (and warn about / close native hosts) in the install section, and replace the bare `DeleteRegKey`s with `ReadRegStr` + conditional delete. **Effort:** S–M.

### F-08 — Bridge dies permanently after one follow-up-instance failure (Low)

After a successful connect, `PipeHub::accept` creates the next listening instance (`pipe.rs:660-671`). If that fails transiently, `state.pending` stays `None` while `stopped` is false; the next `accept` hits `None => Err(PipeError::Closed)` (`pipe.rs:625-630`), and `bridge_loop` breaks on `Closed` (`bridge.rs:226`), ending the bridge thread for the process lifetime with no re-bind.

**Fix:** When `accept` returns `Closed` unexpectedly (or next-instance creation fails), re-enter the outer bind loop with `FILE_FLAG_FIRST_PIPE_INSTANCE` and backoff. **Effort:** S.

### F-09 — Second Windows session cannot use the pipe (Low)

Single instance is per user and session (`Local\StillOnTask.<SID>.<sessionId>`, `single_instance.rs:28-35`), so the same user in two sessions (RDP + console) can run two trays. The pipe name is per user only (`\\.\pipe\StillOnTask.<SID>`, `sot-bridge/src/lib.rs:46-60`). The second tray's `PipeHub::bind` gets `AlreadyExists` and retries every 100→500 ms forever (`bridge.rs:177-197`); even if it bound, both peers require the same session (`pipe.rs:894-921`), so tracking is silently unavailable in the second session.

**Fix:** Include the session id in the pipe name/name lookup, or stop retrying and log a clear "another session owns the pipe" state. **Effort:** M.

### F-10 — Unbounded clients, no read timeout, no frame-rate cap (Low)

Each accepted connection spawns a detached thread (`bridge.rs:199-225`) with no client cap, no idle read timeout and `PIPE_UNLIMITED_INSTANCES` (`pipe.rs:838-846`). A same-user process or buggy extension/profile can open many connections (each holding a blocked read and 256 KiB stack reserve) and send frames as fast as it can write; host and tray validate every frame without rate limiting (`stillontask-nm/src/main.rs:239-278`; `bridge.rs:269-291`). Credited usage is safe because the tray samples once per 1 Hz tick, but CPU and log volume can be driven (each rejected connection logs and the accept loop sleeps 100 ms, `bridge.rs:227-233`).

**Fix:** Cap concurrent verified clients (e.g. 8), add per-connection idle timeouts and a frame-rate limit (design asked for rate caps, `00-synthesis.md:213`), and rate-limit repeated accept-failure logs. **Effort:** M.

### F-11 — DPAPI output buffer not zeroized (Low)

`take_output` (`dpapi.rs:30-44`) copies `output.pbData` into a `Vec` then frees the original with `LocalFree`, which does not scrub; a plaintext key copy remains in freed heap memory. The copied `Vec` is wrapped in `Zeroizing` (`sot-store/src/lib.rs:134-144`) and the cipher key is zeroized, but the DPAPI buffer is a gap against the hygiene claim in `PRIVACY.md:48`.

**Fix:** Zero `output.pbData[..cbData]` before `LocalFree`. **Effort:** S.

### F-12 — Config error detail can put config text into `--log` (Low)

Startup and Reload config log `err.detail` (`app.rs:329-331,1083-1089`), which embeds the full `toml::de::Error` display (`paths.rs:103-123`). TOML parse errors print a snippet of the offending line, which can contain a domain or group name. Config is plaintext by design and the log is opt-in, but `README.md:93` and `PRIVACY.md:24` say log lines never contain domains (they already contain rule ids and exe names).

**Fix:** Log only an error class + line/column (or a short code), or narrow the claim. **Effort:** S.

### F-13 — Data directory ACL and reparse checks absent (Low, design gap)

Synthesis §7 expects an explicit current-user DACL on `data\` plus reparse-point checks (`00-synthesis.md:226`). `paths.rs:138-158` uses plain `create_dir_all` and `create_new` under the profile-inherited ACL; `sot-store` relies on the caller (`sot-store/src/lib.rs:16-19`). Current `SECURITY.md`/`PRIVACY.md` do not claim an explicit DACL, and `%LOCALAPPDATA%` is already user-private (plus admins/SYSTEM, out of scope), so this is an unimplemented hardening layer, not a false claim.

**Fix:** Apply a protected current-user DACL and reject reparse points on `data\` and store files, or record the accepted default-ACL posture in SECURITY.md. **Effort:** M.

### F-14 — Wrong-browser attribution window (Low)

`BROWSER_EXES` includes `firefox.exe`, `opera.exe`, `vivaldi.exe`, `arc.exe` (`bridge.rs:28-36`), and `effective_site` accepts any fresh focused observation regardless of the reporting browser (`bridge.rs:128-133`). Firefox has no companion. If the companion browser's `not_focused` report is delayed or its worker is suspended, a foreground Firefox window can be attributed the other browser's domain for up to `EXT_FRESH` = 20 s (`bridge.rs:39`), mis-attributing site time and potentially firing a site-rule card.

**Fix:** Later carry a browser identity and match it to the foreground exe; short term, clear the focused flag in the tray on any foreground exe change, or reduce `EXT_FRESH`. **Effort:** M.

### F-15 — Today window DPI resize and startup race (Low)

`handle_dpi_changed` (`today.rs:434-455`) ignores Windows' suggested `RECT` and re-applies the default 460×560 DIP size, resetting user resizes when moving across DPI. `gui_thread` shows/activates the window before publishing `shared.hwnd`/`open=true` (`today.rs:513-522`); if the window is destroyed in that gap, `open` is set true after `WM_DESTROY` cleared it and the caller gets `Ok(handle)` for a dead (theoretically reused) HWND until the next tick.

**Fix:** Apply the suggested rect (clamped), and set `hwnd`/`open` before `ShowWindow` or verify `IsWindow` before sending `Ok`. **Effort:** S.

### F-16–F-19 — Info

- **F-16:** `ExtState.connected` (`bridge.rs:61-62`) is set on hello (`266`) but `release_connection` (`102-109`) clears state only for the owner; a client that connects and leaves without focusing leaves `connected=true`, and non-owner disconnects do not touch it. Nothing in production reads it; refcount it or remove it.
- **F-17:** Gate close, pause and "Nudge me now" drop `state.active_card` (`app.rs:621-624,963-965,1177-1179`) without recording an outcome. The engine has already counted the effect/cooldown, so this is only analytics/backoff bookkeeping loss.
- **F-18:** `release.yml` builds and uploads from `v*` tags/dispatch without tests or a protected environment, and never publishes (`release.yml:19-24,30-34,88-93`). Consistent with docs; add test/environment gates before any automated publishing.
- **F-19:** The module docs are explicit that the DACL and first-instance flag are the primary boundary and peer image/session checks are defence in depth; a same-user process can add pipe instances after the first bind or run a same-named exe (`pipe.rs:9-25,544-552`; `auth.rs:10-13`), matching `SECURITY.md:48`. Not a finding against the stated model.

## 4. Verified good (checked, not findings)

- **Pipe DACL/naming:** `is_plain_sid` rejects SDDL metacharacters; `D:P(A;;GA;;;<SID>)` is converted with `ConvertStringSecurityDescriptorToSecurityDescriptorW`, attached via `SECURITY_ATTRIBUTES`, freed with `LocalFree` (`pipe.rs:740-822`); a test reads the live DACL back as exactly `D:P(A;;FA;;;<sid>)` (`pipe.rs:942-1007`). `PIPE_REJECT_REMOTE_CLIENTS`, byte mode, 16 KiB buffers, first-instance fail-closed (`pipe.rs:824-867,923-932`; `pipe_roundtrip.rs`).
- **Peer verification both ways:** server checks client `stillontask-nm.exe` + same session after accept (`pipe.rs:672-682,894-921`); host checks server `stillontask.exe` + same session before relaying (`pipe.rs:301-327`; `stillontask-nm/src/main.rs:116-144`); fail-closed on query failure. Debug-only overrides compiled out of release (`main.rs:58-67,120-139`).
- **Host allowlist/relay:** exact 32-char a–p Chromium ID, reconstructed origin, no prefix matching; Firefox list empty (`auth.rs:23-36,85-161`; 7 unit + 9 integration tests). `pump_stdin` enforces hello-first, strictly increasing seq, strict schema; `pump_pipe` emits only validated host frames; stdout mutex-serialised, diagnostics debug/stderr only, panic hook silent in release (`main.rs:74-84,194-230,233-320`).
- **Parsers:** frame length validated (non-zero, ≤16 KiB) before allocation, UTF-8 checked, `deny_unknown_fields`, version strings restricted, domain validator rejects URLs/IPs/single labels/uppercase/whitespace/overlong (`frame.rs:49-63,95-109`; `protocol.rs:34-38,51-58,87-101,159-203,327-353`; `domain.rs:23-48`). Property tests drive arbitrary config strings, observations and snapshots.
- **Store:** XChaCha20-Poly1305, fresh 24-byte nonce per save, header as AAD, no plaintext fallback; unique `create_new` temp + `sync_all` + rename; backup only copied from a decrypting primary (`sot-store/src/lib.rs:55-66,203-234,278-340`); zeroizing types and `zeroize` feature enabled; tests cover every-byte tamper, corrupt-primary recovery, missing key and nonce uniqueness (`sot-store/tests/store.rs`). DPAPI is user-scope only with `CRYPTPROTECT_UI_FORBIDDEN` and app entropy (`dpapi.rs`; `runtime.rs:25,47-60`).
- **Engine recent changes:** snooze expiry arms `pending_reopen` only when `limit_hit` (`engine.rs:479-481`); `Warning80` is skipped once `five_min_resolved` and `FiveMinLeft` outranks it when both come due (`engine.rs:509-534`), with dedicated tests (`five_min_left_wins_the_same_tick_and_warning80_is_skipped`, `snooze_started_at_limit_rearms_reopen_at_each_expiry`, `boundary_due_during_snooze_waits_until_snooze_expiry`). Caps, cooldowns, fast-dismiss backoff, quiet-hours clamp-0, rollover, restore clamping and snapshot continuity are covered by unit + property tests (`sot-core/tests/engine.rs`, `properties.rs`).
- **No network / least privilege:** no `reqwest`/`hyper`/`ureq`/`TcpStream`/`WinHttp`/`InternetOpen`/`fetch`/`XMLHttpRequest`/`WebSocket` in Rust or companion source; WXT disables the modulepreload `fetch` polyfill (`wxt.config.ts:14-18`); manifest requests only `storage`, `tabs`, `nativeMessaging`, and `check-manifest.mjs` fails on permission growth, forbidden keys, background shape or key/ID drift (`check-manifest.mjs:15-74`). No admin/service/driver/UIA/global input hook/WASAPI; the foreground hook is out-of-context and skips own process (`hook.rs:82-95`). Popup uses `textContent` only (`popup/main.ts:28-35`).
- **Extension privacy logic:** incognito window skips `tabs.query`; tab incognito, restricted/PDF pages, IPs, localhost, single-label and `.local/.internal/...` hosts yield a coded reason with `audible:false`; only eTLD+1 leaves the browser (`browser.ts:39-71`; `observer.ts:47-111`; `domain.ts:49-56,94-101`). Connection rate-limits to 10 frames/s, dedupes, caps reconnect backoff, stores only status + ignored list (`connection.ts:285-351`).
- **Surfaces:** card uses `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, `SWP_NOACTIVATE | SWP_SHOWWINDOW`, `MA_NOACTIVATE`, and never activates (`card.rs:6-7,429-445,526-527,534-548`). GDI objects are restored/deleted, bitmap restored before `DeleteDC`, timers killed on destroy, events emit once (`card.rs:649-674`; `today.rs:669-850`). Today joins its thread on drop; updates after close are rejected, pending cleared under lock (`today.rs:170-198,229-255,581-589,626-636`).
- **Platform:** autostart writes only `HKCU\...\Run\StillOnTask`, never `StartupApproved` (`autostart.rs:19-28,113-143`); foreground uses `PROCESS_QUERY_LIMITED_INFORMATION` with `unknown` fallback and foreign-PID UWP child only (`foreground.rs:73-88,117-142,177-212`); hook single-instance and unhooked on drop (`hook.rs:57-114`); suspend/resume persist and reset timer/idle baseline (`app.rs:1212-1268`).
- **Packaging/CI:** NSIS is `RequestExecutionLevel user`, HKCU-only, deletes only owned files, asks before data deletion and honours `/KEEPDATA` (`stillon-task.nsi:66-68,122-213`). `build-release.ps1` validates `-Version` (no path separators), refuses staging dirs outside `dist\`, verifies artifacts and hashes the staged set (`build-release.ps1:96-120,177-185`). Workflows use full-SHA pinned actions, `contents: read`, `persist-credentials: false`, and pass tag/input values via env into regex-validated PowerShell (`ci.yml:9-10,27-36`; `release.yml:19-24,55-74`).

## 5. Test gaps and recommended additions

1. **Store I/O vs corruption (F-01):** unreadable primary/backup must be `StoreError::Io` and must not delete `key.blob`.
2. **UI re-entrancy (F02):** extract the menu/tick guard and test tick suppression while a menu is open; add a scripted Windows UI smoke (open menu, wait >1 s, verify state).
3. **App-level tests:** `tick_runtime`/`poll_card` (snooze refusal, Done, Back, gate close, rollover while paused/idle, dirty/save on rollover) and idle-threshold plumbing after F-03.
4. **PipeHub fault injection:** next-instance creation failure → re-bind (F-08); max-client, idle-timeout and rate-limit tests (F-10); two-client `serve_client` integration (owner hand-off/disconnect).
5. **Fuzz targets (still missing, `SECURITY.md:75`):** `read_frame_or_eof` + `ClientMessage::from_json_bytes`, `Config::from_toml_str` on arbitrary bytes, `Engine::restore` JSON.
6. **Companion N-1 contract:** shared Rust/TS golden fixtures for hello/ack/observation; negative tests for unknown fields and sequence regressions; real-browser end-to-end (already disclosed as pending).
7. **Installer lifecycle:** silent install → verify files/registry/manifest; upgrade with app + host running (F-07); silent uninstall with and without `/KEEPDATA`; clean-VM matrix (already pending).
8. **Supply chain:** add `cargo deny`/`cargo audit` and `npm audit --omit=dev` to CI (ADR D4 lists this; currently absent); assert benchmark PWS/CPU/handle thresholds instead of only emitting JSON.

## 6. Go / no-go for private alpha

**Conditional GO.** The promised alpha security properties are present and tested: per-user DACL pipe with fail-closed first instance, both-side peer image/session verification, exact-origin host allowlist, strict 16 KiB framing/validation, no plaintext store fallback, DPAPI+AEAD with authenticated header, opt-in autostart only, no network code, least-privilege extension with a build-time manifest guard, SHA-pinned read-only CI, and a per-user NSIS script confined to its own files/keys. No Critical/High finding blocks a small, informed private alpha (10–20 testers) under the documented same-user/administrator exclusions.

Conditions before handing builds to testers:

1. **Fix F-01** (data-loss on transient read error) — small and directly touches the "history reset" promise.
2. **Fix F-02** (re-entrant `&mut AppState`) or at least suppress timer dispatch while the tray menu is open; it is a Rust soundness bug on a normal path.
3. **Fix F-03, F-04, F-05** — each is small and removes a visible "setting ignored / button did nothing / UI is blurry" first impression.
4. **Verify F-07 on a clean VM** (install, upgrade with app and browser running, uninstall with/without data) and either add running-instance handling or state "exit the app and close browsers first" in README.
5. **Accept or mitigate F-06** explicitly: ship the conferencing-process gate or tell testers cards are suppressed only by fullscreen/presentation/DND/lock.
6. Re-run this review once the in-flight export/generic-notification changes land; they touch `runtime.rs`, `app.rs`, `nudge.rs` and `tray.rs` and add a plaintext `export.json` path needing the same path/privacy checks.
