# 07 — Nudge Delivery & Interaction Engineering Spec

**v0.1 draft for build** · **[v0.2]** = later surfaces · 31 December 2026 · how a decided nudge becomes a non-focus-stealing, measured interruption — and how silence is explained.
**Inputs:** [00](../research/00-synthesis.md) · [02 §5, §7](../research/02-windows-detection-footprint.md) · [03 §2.6–2.7](../research/03-security-privacy-antitamper.md) · [04 §4, §5.4](../research/04-behavioral-nudges.md) · [05 §5](../research/05-product-ux-market.md). Bracketed numbers cite **Sources**.

## 0. Decision summary

| # | Decision | Choice |
|---|---|---|
| D1 | Delivery strategy | Native-first, suppression-first, best-effort toasts. L1 = toast + tray; L2 = toast for warnings, Win32 no-activate card for limits/check-ins; L3 = card; L4 = **[v0.2]** opt-in full-screen card at safe breaks. Tray = fallback + truth. |
| D2 | Toast stack | Direct `windows` crate + Start Menu shortcut (`System.AppUserModel.ID`, `ToastActivatorCLSID`) + HKCU COM `LocalServer32` (`INotificationActivationCallback`). No production wrapper crate. |
| D3 | UI split | **Pure Win32/GDI** for tray, flyout, cards, menus; **Slint (software renderer)** only for lazy dashboard, onboarding, rules, weekly review. |
| D4 | Focus rule | Never `SetForegroundWindow`, `SetFocus`, `SW_SHOW`, or `FlashWindowEx` for automatic nudges; foreground only after explicit user click. |
| D5 | Honesty | DND is **unknown** (no documented API); toasts are never assumed seen; “why no nudge?” reads scheduler state. |

## 1. Channel selection

`level 0` → tray only. Suppressed/OS-blocked → defer or tray. Boundary at L2+ → no-activate card (or in-page card [v0.2]); L1 boundary, warnings, check-ins, restart, late-night → toast (fallbacks §2.2). L4 at a safe break [v0.2] → full-screen card. Tray is fallback + truth. **Toasts are the only OS-retained channel** (generic copy; they persist in Notification Center).

## 2. Channel engineering specs

### 2.1 Tray icon, tooltip, menu, flyout anchor

- `Shell_NotifyIconW`, `NOTIFYICON_VERSION_4`, stable `guidItem`; re-add on `TaskbarCreated`; no taskbar badge drawing [15][16].
- **States** (icon variants, never colour alone): Active · Attention (queued/limit reached) · Paused (pause/mercy/stop/vacation) · Quiet (L0/quiet hours) · Degraded (toasts broken/extension off). Ship 16/20/24/32 px + 200% variants.
- **Tooltip:** `szTip` 128 WCHARs incl. NUL → cap 120 UTF-16 units [15].
- **Mouse/keyboard:** `NIN_SELECT`/`NIN_KEYSELECT`, `WM_CONTEXTMENU` [16]: left-click/Enter opens flyout; right-click/Shift+F10 opens `TrackPopupMenuEx` (`TPM_RETURNCMD | TPM_RIGHTBUTTON`): Pause 15 m / 1 h / until tomorrow · Mercy (24 h) · Nudge me now · Why no nudge? · Open dashboard · Settings · Exit. Tray stays reachable via Win+B.
- **Flyout anchor:** `Shell_NotifyIconGetRect` [17]; fallback `ABM_GETTASKBARPOS` or cursor-monitor `rcWork`. Dock to the real taskbar edge, clamp to `rcWork` minus 8 px. Activatable `WS_POPUP | WS_EX_TOPMOST | WS_EX_TOOLWINDOW`, closes on `WM_KILLFOCUS`/Esc — real focus for keyboard and screen readers.

### 2.2 Native Windows toast

**Registration.** Unpackaged apps need a Start Menu shortcut carrying an AUMID [3][4]. Fixed AUMID `StillOnTask.Desktop`; activator CLSID placeholder `{6F1C2B7A-9D0E-4A55-B6B1-5B0E7C3D9A41}`.
1. `%APPDATA%\Microsoft\Windows\Start Menu\Programs\StillOnTask.lnk` → exe with `IPropertyStore` values `System.AppUserModel.ID` + `System.AppUserModel.ToastActivatorCLSID` [4][5].
2. `HKCU\Software\Classes\CLSID\{CLSID}\LocalServer32 = "...\StillOnTask.exe" --toast-activate` + `HKCU\Software\Classes\AppUserModelId\StillOnTask.Desktop`.
3. `CoRegisterClassObject(CLSID, …, CLSCTX_LOCAL_SERVER, REGCLS_MULTIPLEUSE)`; `INotificationActivationCallback::Activate(...)` [6] forwards args to the single instance. Cold start (`--toast-activate`/`-Embedding`) registers, waits ≤10 s, forwards.

No admin; uninstaller removes all three. Portable ZIP → toasts off, tray+card work.

**Showing.** XML from `GetTemplateContent(ToastText02)` or literal, ≤**2 buttons** [14], `<audio silent="true"/>` by default. `ToastNotification`: `ExpirationTime = now + 2 h`, `ExpiresOnReboot = true`, `Tag = nid` [8][9][10]; `CreateToastNotifier("StillOnTask.Desktop").Show(&toast)` — AUMID on every call [3]. Strict arg grammar (`v=1&nid=<ulid>&a=back`), length-capped.

| Action | Arg `a=` | Effect |
|---|---|---|
| Back to it (toast/card) | `back` | Hide, end segment, reset ladder, `acted` |
| 5 more minutes (if allowed) | `snooze` | `snooze_until = +5 min`, `snoozed`; max 2/day, off in strict |
| Body click | `open` | Open flyout; never toggles pause |
| Done for today / Pause roasts (cards, 2nd-snooze flow) | `stop` / `safe` | Silence until next day / L1 for 24 h; no confirmation |

**Events** (attach before `Show`, detach at terminal state) [3][7][8]: `Activated` → validate `nid` (missing or >24 h = `stale_activation`, open flyout only). `Dismissed`: `UserCanceled` → `dismissed` (trigger cooldown ×2, ≤2 h); `TimedOut` → `missed` (7 s / 25 s [11]; back-off only); `ApplicationHidden` → `hidden`. `Failed` → fallback. No event in 15 s → `unconfirmed`; never re-toast.

**Limits and OS suppression.** `AddToSchedule` supports only WinRT-default apps — desktop apps must **not** schedule toasts; the scheduler calls `Show` [7]. Never use Reminder/Alarm scenarios (sticky/looping). Check `SHQueryUserNotificationState` [1][2] and `ToastNotifier.Setting` [12] first. DND/Focus Assist has no documented state API (community workarounds use undocumented WNF/CloudStore internals [30] — we use neither), so DND appears as `unconfirmed` or silent Notification Center placement. Toasts are best-effort; never loop.

| State | Action |
|---|---|
| `Enabled` + `QUNS_ACCEPTS_NOTIFICATIONS` | Show toast [1][12] |
| `DisabledForApplication` / `DisabledForUser` / `DisabledByGroupPolicy` | No toast; L1 → tray attention; L2 warning → tray; boundary → card if safe; group policy = hard suppression (queue boundary, badge, explain) |
| `QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN`, `QUNS_PRESENTATION_MODE`, `QUNS_NOT_PRESENT`, `QUNS_QUIET_TIME` | Defer/suppress per §3.2 (`QUNS_QUIET_TIME` critical only) [1] |
| Toast fails or registration missing | L1 → `NIF_INFO` balloon (`NIIF_RESPECT_QUIET_TIME | NIIF_NOSOUND`; title 63, text 255 chars [15]); L2 warning → tray; boundary → card |

**Crates.**

| Option | Verdict | Notes |
|---|---|---|
| `windows` 0.101 (`UI_Notifications`, `Win32_UI_Shell`, `Win32_UI_Shell_PropertiesSystem`, `Win32_UI_WindowsAndMessaging`, `Win32_System_Com`, `Win32_UI_Shell_Common`) [32] | **Use** | Already needed for Win32; full XML, COM, shortcut store |
| `tauri-winrt-notification` 0.9 [33] | Spike only | Builder (`add_button`, `on_activated`, `on_dismissed`, `sound`); “incomplete wrapper”, `!Send/!Sync`, no shortcut/COM-activator helper |
| `winrt-notification` 0.5.1 [34], `notify-rust` 4.x | No | Stale since 2022 / not a Windows path |
| `tray-icon` 0.29 / `muda` 0.22 [35][36] | Optional | Prototype-friendly; custom flyout needs raw tray messages, so direct Win32 |

### 2.3 Non-activating interruption card (v0.1, L2–L3)

- **Window:** lazily created `WS_POPUP` with `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED` [18]; GDI/GDI+ into a 32-bit DIB via `UpdateLayeredWindow` (per-pixel alpha, rounded corners). Fade ≤120 ms only when `SPI_GETCLIENTAREAANIMATION` is TRUE [22].
- **Show without activation:** `SetWindowPos(hwnd, HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_SHOWWINDOW)`; never `SetForegroundWindow`/`SetFocus`. `WM_MOUSEACTIVATE` returns `MA_NOACTIVATE` [19]. `WS_EX_NOACTIVATE` windows still receive mouse input, so custom hit-testing in `WM_MOUSEMOVE`/`WM_LBUTTONDOWN`/`WM_LBUTTONUP` drives buttons without activation [18]. Hide with `SW_HIDE`; clear topmost when hidden.
- **Placement/DPI:** PerMonitorV2 (`SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` + manifest) [21]. On show: `MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST)` + `GetMonitorInfoW` — target is the **foreground window’s monitor**. Boundary card centered in `rcWork`; check-in card bottom-right minus 24 px. Size 480×280 DIP base, 360 min; scale by `GetDpiForWindow`; clamp to `rcWork` minus 16 px; reposition on `WM_DPICHANGED` [20]. Fullscreen checks use physical-pixel `GetWindowRect` vs `rcMonitor`.
- **Topmost policy:** topmost only while shown, ≤30 s. Hide immediately (`suppressed_mid`, requeue if valid) on fullscreen, `QUNS != QUNS_ACCEPTS_NOTIFICATIONS`, lock/disconnect, pause/safe-word/stop, or desktop switch; never chase the foreground to another monitor. Auto-dismiss via `SetTimer`: 20 s (L2) / 30 s (L3) → `missed`.
- **Keyboard caveat:** `WS_EX_NOACTIVATE` windows “should not be activated … via keyboard navigation by accessible technology” [18]. While visible, register temporary `RegisterHotKey` bindings [29] (`Ctrl+Alt+1` Back to it, `2` 5 more minutes, `3` Done for today, `Ctrl+Alt+Shift+S` safe word); unregister on hide. **Accessible-cards mode:** toast/tray announces “Press `Ctrl+Alt+N` to open”; that user-initiated hotkey raises an activatable dialog with real focus, Tab order, Esc = Back to it, and full UIA/Narrator exposure. Automatic activation never happens.
- **Layout:** level tag + `×`, 1–2 line message, context stats (`x.com · 20m today · Deep Work`), three buttons — **Back to it** (primary), **5 more minutes** (hidden if snooze off/exhausted/strict; replaced by **Done for today**), plus quiet footer links **Pause roasts (safe word)** and **This was a meeting**. After a second snooze, offer “Done for today” or “Emergency pass”. Coach+ reason chips (Quick task / Break / Drifting / Not sure) live inside the snooze flow.

### 2.4 Full-screen card — **[v0.2]**, opt-in L3/L4

`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST` popup over `rcMonitor` of the active monitor: solid 65% dim (no fake blur) + centered 560×360 DIP card. Requires explicit 18+ opt-in (L4: own toggle, ≤1/day, ≤3/week), boundary/reopen/overage trigger (never first open of day), and the **safe-break gate**: `QUNS_ACCEPTS_NOTIFICATIONS`, foreground not fullscreen, no meeting guard, not quiet hours, no fullscreen media, unlocked, no active pass. Never over games or calls. Auto-collapses to tray attention after 30 s (`missed`); Esc = Back to it; safe word always visible, closes instantly. Not a lock: Alt+Tab and Task Manager stay usable.

### 2.5 In-page card and block page — **[v0.2]**

- **Permissions:** v0.1 has no content scripts/host permissions. v0.2 adds `"optional_host_permissions": ["*://*/*"]` + `scripting`, requested per origin at runtime from a user gesture [42]; no install-time `<all_urls>`; warnings disclosed in the rule UI.
- **In-page card:** content script (Chrome isolated world [41]) mounts one host (`position:fixed; inset:0; pointer-events:none; z-index:2147483647`) with a **closed Shadow DOM** so page CSS/JS cannot reach internals [40]; a bounded `MutationObserver` remounts if removed. `adoptedStyleSheets`; `textContent` only. Card gets `pointer-events:auto`, 16 px margin; never touches page `overflow` or layout (CLS = 0). No autofocus (user may be typing): `role="dialog"`, `aria-modal="false"`, `aria-live="polite"`, real `<button>`s, keyboard-operable once focused. Hidden tabs and fullscreen are skipped — `fullscreenchange` hides it, since fullscreen renders only the fullscreen element and descendants [39]. Re-evaluate URL on SPA navigation. Clicks post `{nid, action}` via service worker → native host; overlay retracts on ack/pause/stop.
- **Block page:** for hard limits/strict mode, never mutate the page; redirect the tab to the extension’s own `blocked.html?nid=…` (CSP-clean, accessible, `dir`/`lang`, Back to it / 5 more minutes / safe word); original URL stays in tab session state only.

### 2.6 Optional sound

Off by default. ≤1 soft chime per nudge, never looping/alarm; only when `sound_enabled`, level ≥2, not quiet hours/fullscreen/presentation/guard, and a visual was shown. Toast channel → the toast’s own `<audio>` (default Windows sound, else `silent="true"`); no second sound. Card channel → bundled ≤1 s chime via `PlaySoundW(path, NULL, SND_FILENAME | SND_ASYNC | SND_NODEFAULT | SND_SYSTEM)`; `SND_SYSTEM` routes it through the system-notification volume slider [28]. Silent when `QUNS != QUNS_ACCEPTS_NOTIFICATIONS` or locked.

### 2.7 Weekly review (non-modal)

User-set local time (default Sunday 18:00, ±5 min jitter). One L1 toast (“Your week in focus is ready”) + tray badge + flyout row → dashboard review pane; never full-screen, never re-toasted if ignored, stays 7 days in flyout. ≤5 questions; no “You failed”; Keep/lower/raise (never auto-raise); annoyance ≥4/5 for 3 days auto-drops one level and says so. Suppressed like any L1.

## 3. Nudge delivery state machine

**Precedence:** `MANUAL` (never competes) > `LIMIT_REACHED` > `OVERAGE_15` > `REOPEN` > `DEEP_WORK_BREACH` > `CHECKIN_3RD_OPEN` > `LATE_NIGHT` > `WARNING_5MIN` > `WARNING_80` > `RESTART` > `WEEKLY_REVIEW`. Ties: `(created_utc, nid)`. Boundary triggers (`LIMIT_REACHED`, `DEEP_WORK_BREACH`, post-snooze `REOPEN`) are not jittered.

| Gate | Signal | Effect / clear |
|---|---|---|
| Lock / inactive / RDP | `WM_WTSSESSION_CHANGE` (`WTS_SESSION_LOCK`, `WTS_REMOTE_DISCONNECT`, `WTS_CONSOLE_DISCONNECT`) [27]; `QUNS_NOT_PRESENT` [1] | Defer all; clear on unlock/connect + 30–60 s settle + fresh input |
| Suspend / resume | `WM_POWERBROADCAST` (`PBT_APMSUSPEND`, `PBT_APMRESUMEAUTOMATIC`) [26] | Flush ≤2 s, cancel timers; resume + settle; discard transient triggers >5 min |
| Fullscreen / D3D / presentation | `SHQueryUserNotificationState` [1][2] + foreground rect covers `rcMonitor` | Defer; clear when `QUNS_ACCEPTS_NOTIFICATIONS` and foreground not fullscreen |
| Meeting / call guard | Conferencing exe foreground (Teams, Zoom, Webex, Slack/Discord call) or active capture audio session ≥10 s (WASAPI session state only) [2]; presentation mode | Suppress toasts/cards/sound; queue; clear 5 min after evidence ends [04 §4.7] |
| Quiet hours | Local schedule, default 22:30–07:00 | No L3/L4, cards, or sound; L1 only if sleep target set |
| Pause 15 m / 1 h / tomorrow | User action (flyout/hotkey/CLI) | Hide active ≤100 ms, clear non-boundary queue; clear at wall-clock deadline/reset |
| Stop for today / vacation / sick day | User action | Silence all; no catch-up; next day starts at L1 |
| Pause roasts / Mercy | One click, no confirm | All nudges L1 for 24 h; active L3/L4 close instantly |
| Snooze / passes / baseline | Per-rule or profile state | Silent until expiry; passes suppress roasts; baseline L0 until day 7 (re-entry 3 days) |

**Caps/cooldowns/gap:** per-level per-target cooldown L1 20 m, L2 30 m, L3 45 m, L4 90 m; daily caps L1 4, L2 3, L3 2, L4 1 (≤3/week); global **6 non-boundary nudges/day**; **≥8 min** between non-boundary nudges; **one visible surface**; **60–120 s jitter** for non-boundary clock triggers [04 §4.5]. Explicit dismissal doubles that trigger’s cooldown (≤2 h). Three consecutive `missed` nudges → one tone step down (not below base) and no more non-boundary prompts for that target today.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Rejected: policy fail
    Idle --> Queued: accepted (base + jitter)
    Queued --> Deferred: suppression gate
    Queued --> Expired: TTL / superseded / stale
    Deferred --> Queued: recheck, still valid
    Deferred --> Expired: TTL / target left
    Queued --> Showing: clear + policy recheck
    Showing --> SuppressedMid: guard / lock / pause / safe word
    SuppressedMid --> Deferred: hide, requeue if valid
    Showing --> Acted: Back to it / Done for today
    Showing --> Snoozed: 5 more minutes
    Showing --> Dismissed: X / Esc / UserCanceled
    Showing --> Missed: TimedOut / auto-dismiss
    Showing --> Failed: Failed / render error
    Failed --> Queued: fallback / defer
    Acted --> Idle: reset ladder
    Snoozed --> Queued: snooze_until + cooldown
    Dismissed --> Idle: cooldown x2 <=2h, backoff +1
    Missed --> Idle: backoff +1; 3x pauses prompts
    Rejected --> [*]
    Expired --> [*]
```

**Coalescing / defer-not-drop.** One active nudge; new triggers queue, never pre-empt. Same target + trigger → keep earliest, refresh stats. Same target, different triggers → highest priority wins (`LIMIT_REACHED` supersedes pending warnings; `REOPEN` supersedes `CHECKIN`; dropped = `coalesced`). Different targets queue; caps/cooldown/gap are rechecked **at dequeue**. TTLs: warnings expire at next boundary or target exit; check-ins 10 min; late-night at wake; restarts at target close; **a boundary deferred by fullscreen/game/meeting survives target exit 5 min** so the session-end card delivers at the safe break; weekly review 7 days. Guard during show → hide, `suppressed_mid`, requeue if valid. On restart, `Showing` rows become `abandoned_by_exit` and requeue once only if boundary with TTL left.

| Outcome | Logged when | Policy update |
|---|---|---|
| `showing` / `deferred` | Toast shown or card visible / gate hit | Start latency clock / throttled audit (first + 5-min) with reason |
| `expired` / `coalesced` / `rejected` | Dropped before show | No cooldown consumed |
| `acted` | Back to it / Done for today | Reset ladder to base; close trigger cooldown |
| `snoozed` | 5 more minutes | `snooze_until = +5 min`; next boundary after expiry |
| `dismissed` | X, Esc, toast `UserCanceled` | Cooldown ×2 (≤2 h); backoff +1 |
| `missed` | Card auto-dismiss, toast `TimedOut` [11] | Backoff +1; 3 in a row pause prompts for target today |
| `unconfirmed` / `failed` | No toast event 15 s / `Failed` or render error | No change, tray holds / one fallback attempt |
| `suppressed_mid` / `blocked` | Gate appears mid-show / block page shown | Requeue if boundary else expire / counted apart from caps |

**Pseudocode.**

```text
on_trigger(now, trig):
  plan = policy.plan(now, trig)          # level, tone, ceiling, caps, cooldown, gap
  if plan.rejected: audit(trig, "rejected", plan.reason); return
  show_at = now + (uniform_60_120s() if trig.jitterable else 0)
  queue.upsert_coalesced(trig, plan, show_at, expires_at = ttl(trig))

on_pump(now, ctx):                       # 1 Hz unlocked + every relevant event
  if active and ctx.blocks(active): hide_active("suppressed_mid"); requeue_if_valid(active)
  for item in queue.sorted(priority desc, show_at asc, nid asc):
    if now < item.show_at: break
    if now >= item.expires_at or not trigger_valid(item, ctx): drop(item, "expired"); continue
    if reason = gate(ctx, item, now): item.defer(reason); audit_deferred_throttled(item, reason); continue
    if reason = policy.recheck(now, item): drop(item, reason); continue   # caps/cooldown/gap fresh
    if active.is_none() and channel_ready(item, ctx):
      active = show(item, ctx); audit(item, "showing"); break
  arm(next_wake = min(next.show_at, next.expires_at, next.recheck, next_reset, tick_if_unlocked))

on_outcome(nid, outcome, latency_ms):
  item = active.take(); audit(item, outcome, latency_ms); policy.apply(outcome, item)
  persist_state(); on_pump(now, probe_context())
```

**Persistence and audit.** All in the SQLCipher DB [03 §2.7]; never plaintext, never toast text/URLs/titles/free text.

```sql
CREATE TABLE nudge_queue (
  nid TEXT PRIMARY KEY, created_utc INT, show_at_utc INT, expires_utc INT,
  rule_id INT, target_id INT, trigger TEXT, priority INT, level INT, tone TEXT,
  channel_hint TEXT, template_id TEXT, slot_json TEXT,   -- allowlisted scalars only
  state TEXT, reason_code TEXT, jitter_s INT, attempts INT);
CREATE TABLE nudge_audit (
  nid TEXT PRIMARY KEY, ts_utc INT, day_local TEXT, rule_id INT, target_id INT,
  trigger TEXT, priority INT, level INT, tone TEXT, channel TEXT, outcome TEXT,
  reason_code TEXT, latency_ms INT, deferred_ms INT, manual INT);
CREATE TABLE nudge_state (key TEXT PRIMARY KEY, value TEXT NOT NULL);
-- pause_until, stop_today_day, safe_word_until, mercy_until, vacation_until,
-- caps_json, cooldowns_json, snooze_json, backoff_json, line_history_json
```

Queue/state rewrite transactionally on each change; deadlines are UTC wall clock, rebuilt to monotonic timers on load; caps rebuilt from `nudge_audit` at day rollover; audit kept 365 days.

**“Why no nudge?”** One pure `explain(now, target?) -> Vec<{code, detail, until}>` shared by scheduler, flyout, dashboard, CLI. Codes: `no_rule`, `below_threshold`, `baseline_quiet`, `in_fullscreen`, `meeting_guard`, `presentation_mode`, `quiet_hours`, `paused`, `stop_today`, `safe_word`, `snoozed`, `pass_active`, `cap_reached`, `cooldown`, `global_gap`, `outside_schedule`, `allowlisted_leisure`, `os_notifications_off`, `toast_unconfirmed`, `queued_for_safe_break`.

## 4. Timing and scheduling mechanics

- **Clocks.** Durations, latency, ticks: `QueryUnbiasedInterruptTime` (excludes sleep) [23] or `Instant`. Persisted deadlines (pause, quiet hours, reset, snooze): UTC wall clock + local zone → monotonic deltas when armed. `GetLastInputInfo` stays the idle signal (session-local, non-monotonic tick) [24].
- **Suspend/lock.** `PBT_APMSUSPEND`: flush ≤2 s, cancel timers, keep wall-clock deadlines. Resume: re-baseline monotonic clock, re-arm, discard transient triggers, require 30–60 s unlocked, non-fullscreen settle before showing. Locked/disconnected/suspended: no periodic timers; the loop blocks on `GetMessage`/`MsgWaitForMultipleObjectsEx` until WTS/power messages.
- **Day reset / DST.** Configurable reset hour (default 00:00 local); day key = local date shifted by reset hour; reset re-arms at rollover, resume, `WM_TIMECHANGE`, and timezone `WM_SETTINGCHANGE`. DST fall-back merges the repeated hour; spring-forward skips it; wall-clock jumps never credit elapsed time. Audit stores UTC + `day_local`.
- **Timers.** One manual-reset waitable timer (`CreateWaitableTimerExW`) armed to the earliest of next `show_at`, TTL/recheck, reset, or pause/quiet-hours end. While unlocked and active, wait timeout = min(next deadline, 1 s); the existing 1 Hz accounting tick doubles as reconciliation (`SHQueryUserNotificationState` + coverage + session flags). No periodic wake locked/suspended; flyout countdown ticks at 1 Hz **only while visible**; no `timeBeginPeriod`, no ms timers.
- **Events.** `SetWinEventHook(EVENT_SYSTEM_FOREGROUND, …, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)` [25]: callback stores `(hwnd, tick)`, posts `WM_APP_FOREGROUND`; pump rechecks fullscreen, guard, target. No QUNS event fires on fullscreen start/stop; presentation and lock/unlock raise `WM_SETTINGCHANGE` [2] — recheck on foreground events, `WM_SETTINGCHANGE`, WTS/power, and the 1 Hz tick.
- **Jitter.** At enqueue only, for jitterable triggers: `jitter_s = 60 + rng() % 61` from the OS RNG, stored in queue/audit; never re-rolled on defer; zero per-tick randomness.

## 5. Flyout, card, and interaction spec

**Flyout (320 DIP, light/dark/high-contrast):** header `StillOnTask · ● Active` (or Paused until / Quiet hours / In a call / Fullscreen deferred / Notifications off); `Now: Chrome · x.com — 12m today`; progress `12 / 20 min`; `Next: nudge in 8m if still on x.com  Why?`; **Nudge me now**; **Open dashboard** (`Ctrl+O`); Pause **15m / 1h / Until tomorrow**; **Mercy mode**; **Stop for today**; expandable **Why no nudge right now?** from live `explain()`. Pause/Stop/Mercy apply immediately, persist; Stop silences until next reset (starts at L1). Keyboard: Tab order, Enter/Space, Esc closes, F5 refreshes, first control focused; opens via tray click or hotkey.

**Card:** see §2.3.

**Onboarding preview & Nudge me now.** Preview uses real surfaces with demo target “Demo” (`manual=1, preview=1`), excluded from caps/cooldowns/line history, exercises the real toast path, and never fires in fullscreen/meeting. **Nudge me now** (flyout, dashboard, hotkey, CLI) is user-initiated: bypasses jitter, caps, cooldowns, quiet hours, and Stop-for-today, but **not** fullscreen/meeting/lock (offers preview card or queue) and never exceeds base/ceiling (`min(base, 2)` for previews). It logs `manual=1`, consumes no caps or cooldowns, and is not “acted”.

| Hotkey | Default | Scope |
|---|---|---|
| Open flyout / dashboard | `Ctrl+Alt+Space` / `Ctrl+Alt+D` (`Ctrl+O` in-app) | Global |
| Open current nudge (activatable) | `Ctrl+Alt+N` | While a nudge is pending/visible |
| Back to it / 5 more min / Done for today | `Ctrl+Alt+1` / `2` / `3` | Only while card visible |
| Pause roasts (safe word) | `Ctrl+Alt+Shift+S` | Global |
| Pause 15 m / 1 h | `Ctrl+Alt+P` / `Ctrl+Alt+Shift+P` | Global |

All rebindable via `RegisterHotKey` [29] (no hooks); conflicts reported inline at bind time; temporary card hotkeys unregister on hide.

**Accessibility & localization.** Screen readers: real controls with `accessibility-*` (Slint/AccessKit) or Win32 roles + UIA names/states; progress exposes value; header repeats tray state. The no-activate card is outside the UIA tree [18]; hotkeys + `Ctrl+Alt+N` are its accessible path. Contrast: WCAG 1.4.3 4.5:1 [44]; never colour-only; `SPI_GETHIGHCONTRAST` → `GetSysColor` [22]; focus ring ≥2 px, never obscured [46]. Reduced motion: `SPI_GETCLIENTAREAANIMATION` FALSE → instant; web `prefers-reduced-motion`; no flashing/bouncing [45]. **+40% text**: buttons wrap, card grows to ≤70% `rcWork`, never clips; web reflows at 320 px [43]; system UI font scaled per DPI. RTL: mirrored layout, start/end alignment, bidi-isolated digits/Latin, `dir="rtl"`/`:dir(rtl)` on web, `WS_EX_LAYOUTRTL` or manual mirroring on Win32. Copy externalized (ICU subset, allowlisted placeholders, no concatenation).

## 6. Windows edge cases

| Case | Detection | Behavior |
|---|---|---|
| Exclusive-fullscreen games + anti-cheat | `QUNS_RUNNING_D3D_FULL_SCREEN`/`QUNS_BUSY` + foreground rect covers `rcMonitor` + known game exe [1][2] | Never toast, overlay, inject, hook, or send input over a game [02 §3.2]; queue/defer; boundary delivers as post-session card ≤5 min after exit/alt-tab. **[v0.2]** pre-launch option: warn when a configured launcher is foreground or at a scheduled boundary (never intercept launches). |
| `QUNS_BUSY` false positives (NVIDIA overlay) | QUNS is heuristic; PowerToys documents NVIDIA overlay triggering `QUNS_BUSY` [31] | Hard defer needs coverage or D3D state; `QUNS_BUSY` alone still defers (false suppression delays; a false interruption costs trust); explained in “Why no nudge?” |
| Presentation mode | `QUNS_PRESENTATION_MODE` [1]; `WM_SETTINGCHANGE` on toggle [2] | Suppress all; resume 5 min after exit |
| Taskbar auto-hide / edge / Explorer restart | `Shell_NotifyIconGetRect` [17], `ABM_GETTASKBARPOS`, `rcWork`, `TaskbarCreated` [16] | Flyout docked to real taskbar edge, clamped to work area; card uses `rcWork`; re-add tray icon with same GUID |
| Virtual desktops | `IVirtualDesktopManager::IsWindowOnCurrentVirtualDesktop` [02 §3.1] | Card lives on current desktop; suppress when foreground is elsewhere; never force-move windows |
| UAC secure desktop / elevated foreground | Not observable via documented APIs; higher-integrity foreground | No drawing over secure desktop or elevated windows; treat as suppressed, hide on return, retry boundary once after 2 s settle; never elevate |
| RDP disconnect / reconnect | `WTS_REMOTE_DISCONNECT` / `WTS_REMOTE_CONNECT` [27] | Stop timers, defer; settle 30–60 s on reconnect |
| Multi-monitor / mixed DPI | `MonitorFromWindow`, `GetMonitorInfoW`, PerMonitorV2, `WM_DPICHANGED` [20][21] | Active monitor only; physical-pixel fullscreen checks; relayout on DPI change; no cross-monitor dimming |
| Notification Center retention | OS retains toasts; `ExpirationTime` limits currency only [10]; `ExpiresOnReboot` [9]; `History.Clear()` [13] | Generic text by default (`notify_show_target_name=false`), never URLs/titles/personal data; `ExpiresOnReboot=true`, `ExpirationTime=+2h`; “Clear StillOnTask notifications” → `History.Clear()` |
| DND / Focus Assist | No documented API [30]; `ToastNotifier.Setting` covers app/user/policy only [12] | Best-effort toasts; no events → `unconfirmed`; tray + “Windows may have hidden this toast”; never bypass DND for L1/L2 |

## 7. Test matrix and acceptance criteria

| ID | Test | Pass criteria |
|---|---|---|
| T1 | 100 forced nudges during borderless-fullscreen game/video; foreground watched via `EVENT_SYSTEM_FOREGROUND` | 0 foreground changes to our PID; 0 surfaces visible; all `deferred` |
| T2 | Boundary during exclusive fullscreen, then exit | Post-session card ≤5 min after exit, once; audit `deferred → showing`; no restart duplicate |
| T3 | Vanguard, EAC, BattlEye, plain Steam titles, ≥30 min each (signed) | No launch block, kick, or anti-cheat warning; no overlay window; audit only `deferred` |
| T4 | Fresh-install toast; click Back to it / 5 more minutes / body; cold click from Notification Center after reboot | Shortcut properties + COM server present; each click routed; cold click opens flyout; stale args (>24 h) only open flyout |
| T5 | App notifications off; policy block; DND on | No `Show` when `Setting != Enabled`; fallback logged; policy block → no toast/card; DND → `unconfirmed`, no re-toast loop |
| T6 | 100/150/200%, mixed-DPI multi-monitor, each taskbar edge, auto-hide, foreground on secondary | Card inside active `rcWork` (16 px margin), centered on foreground monitor, 480×280 DIP ±1 px, no clipping at +40% text |
| T7 | 10k card show/hide + 1k toasts + 24 h idle soak (5 s samples) | Private WS ≤12 MiB tray / ≤25 MiB dashboard; handle delta ≈0; threads ≤4; idle CPU ≤0.05% of one core; 0 wakeups locked |
| T8 | Pause 1 h (flyout/hotkey/CLI) with card visible and toast queued; kill + restart | Card hidden ≤100 ms; queue cleared; silence; pause survives restart; resumes on time |
| T9 | Lock, suspend/resume, RDP disconnect, presentation, meeting + mic-active, quiet hours, `QUNS_QUIET_TIME` | No surface; queued not dropped; “why” names gate + resume time; nothing shown for ≥30 s after resume |
| T10 | Sound off; on during quiet hours/fullscreen/block | Off: zero `PlaySound`, `<audio silent="true"/>`; on: one chime per shown nudge, never suppressed; follows notification volume |
| T11 | Keyboard-only + Narrator/NVDA: flyout, dashboard, activatable nudge, block page | All actions reachable; visible focus; labels/roles announced; conflicts reported; `Ctrl+Alt+N` opens focusable nudge, Esc = Back to it |
| T12 | Pseudo-locales (+40%, RTL), 200% DPI, 320 px web card; 1,000 clock seeds | No truncation/overlap; RTL mirrored; WCAG 1.4.10; caps/priority/coalescing deterministic; ≥8 min gap; jitter 60–120 s; no last-two repeats |
| T13 | Kill while queued, `Showing`, mid-snooze, mid-pause; upgrade/uninstall | State restored; `Showing` requeued ≤1 once if boundary; deadlines exact (UTC); uninstall removes shortcut, CLSID keys, AppUserModelId key, Run value, WER exclusion |
| T14 | **[v0.2]** Hostile page CSS/JS, fullscreen video, SPA nav, page CSP, screen reader | Overlay immune to page CSS; hidden in fullscreen; page CLS = 0; operable; clean block page; no network |

## 8. Open questions and risks

| # | Question / risk | Action |
|---|---|---|
| Q1 | **Slint for flyout/card?** Slint exposes `always-on-top`, `no-frame`, `window_handle()` [37][38] but no no-activate/tool-window flags; winit may activate on show. | Keep flyout/cards native Win32; 1-day spike only if Slint savings look material. |
| Q2 | **Toast registration via NSIS per-user install** (shortcut, HKCU CLSID, upgrades, portable ZIP, MSIX AUMID changes). | Installer runs `StillOnTask.exe --register-shell` (idempotent, self-test; `--unregister-shell`); portable ZIP = tray+card; MSIX is a separate v0.2 path. |
| Q3 | **Anti-cheat / AV false positives** from layered topmost windows, `RegisterHotKey`, COM local server, Start Menu changes [02 §7.1]. | Benign APIs only, no hooks/injection, signed binaries; T3 titles + Defender submissions. |
| Q4 | **DND invisible + OS retention** [30][10]: nudges may look ignored, opt-in sound could play under DND, toast text persists in Notification Center. | Tray state always updates; “why” explains OS may hide toasts; sound off by default, cards only; generic copy, `ExpiresOnReboot=true`, manual “Clear” [13]; use a supported DND API if shipped. |
| Q5 | **Accessible no-activate cards** conflict with keyboard/Narrator navigation [18]. | Accessible-cards mode + `Ctrl+Alt+N` user-initiated dialog; Narrator/NVDA tests (T11). |
| Q6 | **v0.2 extension permission expansion** may hurt install conversion and store review. | v0.1 ships permission-free; per-site request only when a rule opts in; block page is extension-hosted. |
| Q7 | **Toast UX variability**: OS controls 7 s/25 s duration, grouping, sound; no scheduling [7][11][14]. | Never rely on toasts for boundaries; no Reminder/Alarm; matrix-test Windows 11 builds. |
| Q8 | **Localization/RTL**: Win32 mirroring, toast bidi, +40% text, roasts rarely translate cleanly. | Externalize all copy; L0–L2 first per locale; pseudo-locale CI; human review for L3/L4. |

## Sources

1. QUERY_USER_NOTIFICATION_STATE — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ne-shellapi-query_user_notification_state
2. SHQueryUserNotificationState — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shqueryusernotificationstate
3. Desktop toast quickstart — https://learn.microsoft.com/en-us/windows/win32/shell/quickstart-sending-desktop-toast
4. Enable desktop toasts via AppUserModelID — https://learn.microsoft.com/en-us/windows/win32/shell/enable-desktop-toast-with-appusermodelid
5. System.AppUserModel.ToastActivatorCLSID — https://learn.microsoft.com/en-us/windows/win32/properties/props-system-appusermodel-toastactivatorclsid
6. INotificationActivationCallback — https://learn.microsoft.com/en-us/windows/win32/api/notificationactivationcallback/nn-notificationactivationcallback-inotificationactivationcallback
7. ToastNotifier class — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotifier
8. ToastNotification class — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification
9. ToastNotification.ExpiresOnReboot — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expiresonreboot
10. ToastNotification.ExpirationTime — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotification.expirationtime
11. ToastDismissalReason — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastdismissalreason
12. NotificationSetting — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.notificationsetting
13. ToastNotificationHistory.Clear — https://learn.microsoft.com/en-us/uwp/api/windows.ui.notifications.toastnotificationhistory.clear
14. App notification content schema — https://learn.microsoft.com/en-us/windows/apps/design/shell/tiles-and-notifications/toast-schema
15. NOTIFYICONDATAW — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/ns-shellapi-notifyicondataw
16. Shell_NotifyIconW — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyiconw
17. Shell_NotifyIconGetRect — https://learn.microsoft.com/en-us/windows/win32/api/shellapi/nf-shellapi-shell_notifyicongetrect
18. Extended Window Styles — https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles
19. WM_MOUSEACTIVATE — https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-mouseactivate
20. WM_DPICHANGED — https://learn.microsoft.com/en-us/windows/win32/hidpi/wm-dpichanged
21. High DPI Desktop Application Development — https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows
22. SystemParametersInfoW — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow
23. QueryUnbiasedInterruptTime — https://learn.microsoft.com/en-us/windows/win32/api/realtimeapiset/nf-realtimeapiset-queryunbiasedinterrupttime
24. GetLastInputInfo — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getlastinputinfo
25. SetWinEventHook — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwineventhook
26. WM_POWERBROADCAST — https://learn.microsoft.com/en-us/windows/win32/power/wm-powerbroadcast
27. WM_WTSSESSION_CHANGE — https://learn.microsoft.com/en-us/windows/win32/termserv/wm-wtssession-change
28. PlaySound (`SND_SYSTEM`) — https://learn.microsoft.com/en-us/previous-versions/dd743680(v=vs.85)
29. RegisterHotKey — https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey
30. Stack Overflow: detecting Focus Assist — https://stackoverflow.com/questions/53407374/is-there-a-way-to-detect-changes-in-focus-assist-formerly-quiet-hours-in-windo
31. PowerToys PR #45891 (QUNS_BUSY false positives, NVIDIA overlay) — https://github.com/microsoft/PowerToys/pull/45891
32. `windows` 0.101.0 — https://crates.io/crates/windows · features https://docs.rs/crate/windows/latest/features
33. `tauri-winrt-notification` 0.9.0 — https://crates.io/crates/tauri-winrt-notification · https://docs.rs/tauri-winrt-notification/latest/tauri_winrt_notification/struct.Toast.html
34. `winrt-notification` 0.5.1 — https://crates.io/crates/winrt-notification
35. `tray-icon` 0.29.0 — https://crates.io/crates/tray-icon
36. `muda` 0.22.3 — https://crates.io/crates/muda
37. Slint Window reference — https://docs.slint.dev/latest/docs/slint/reference/window/window/
38. `slint::Window` — https://docs.rs/slint/latest/slint/struct.Window.html
39. MDN Fullscreen API — https://developer.mozilla.org/en-US/docs/Web/API/Fullscreen_API
40. MDN Using shadow DOM — https://developer.mozilla.org/en-US/docs/Web/API/Web_components/Using_shadow_DOM
41. Chrome content scripts — https://developer.chrome.com/docs/extensions/develop/concepts/content-scripts
42. Chrome declare permissions — https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions
43. WCAG 2.2 1.4.10 Reflow — https://www.w3.org/WAI/WCAG22/Understanding/reflow.html
44. WCAG 2.2 1.4.3 Contrast — https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
45. WCAG 2.2 2.3.3 Animation from Interactions — https://www.w3.org/WAI/WCAG22/Understanding/animation-from-interactions.html
46. WCAG 2.2 2.4.11 Focus Not Obscured — https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html
