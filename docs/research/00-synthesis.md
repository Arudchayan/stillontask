# StillOnTask — Research Synthesis & Decision Brief (Rev 3)

**Date:** 31 December 2026 · **Status:** Plan of record after the builder's locked decisions ([ADR 0001](../decisions/0001-product-decisions.md)). Supersedes Rev 2.
**Research inputs (wave 1, ~81k words):** [01 Competitive landscape](01-competitive-landscape.md) · [02 Windows detection & footprint](02-windows-detection-footprint.md) · [03 Security, privacy & anti-tamper](03-security-privacy-antitamper.md) · [04 Behavioral nudges](04-behavioral-nudges.md) · [05 Product, UX & market](05-product-ux-market.md)
**Design inputs (wave 2):** [06 Overstay integration audit](../design/06-overstay-integration-audit.md) · [07 Nudge delivery & UX engineering](../design/07-nudge-delivery-ux.md) · [08 Config, rule engine & state machine](../design/08-config-rule-engine.md) · [09 Adversarial architecture review](../design/09-architecture-review.md) · [10 Tone guide & copy library](../design/10-tone-guide-copy-library.md)

> **Document hierarchy:** this brief is the plan of record; [ADR 0001](../decisions/0001-product-decisions.md) holds the builder's locked decisions and wins over everything. The research reports are the evidence base; the design docs are the detailed reference. Where a design doc conflicts with this brief (e.g. 06's dual-purpose extension recommendation, 03's signing requirements, or 08/10 features beyond the slim alpha), **this brief + ADR 0001 win**.

---

## 0. Locked decisions (builder, 31 Dec 2026)

| Decision | Locked answer | Consequences |
|---|---|---|
| **Name** | **StillOnTask** (final for planning; no Overstay rename) | Companion = "StillOnTask Companion"; Overstay stays an upstream code donor. Register `stillontask.com/.app/.io/.dev` + handles; trademark knockout is advisory, not a gate |
| **Price & licence** | **Free & open source, MIT everything** | No Pro tier, no licence keys, no paywall, no pre-orders, no revenue gates. Donations optional. "v1.0 paid launch" → **v1.0 feature launch**; strict enforcement is free |
| **Code signing** | **None for now** | Unsigned builds; SmartScreen "unknown publisher" explained in README; SHA-256 checksums per release; **no silent auto-update while unsigned** (manual updates); still submit AV false positives; Store MSIX (Microsoft re-signs free) remains an optional later path |
| **Roast boundary** | **Bleeped profanity, only at L4 Savage, in an animated "crazy" card** (Hex-mascot / Bloodshot-inspired) | L0–L3 stay profanity-free; L4 converts profanity to bleeped text (`f***ing`) + optional bleep audio (off by default); pre-rendered animated mascot card with bloodshot eyes, glitch/jitter type, censor bars; no live 3D in the tray, ≤3 MiB asset pack, reduced-motion + no-flash fallback; 18+ self-declared opt-in, max 1/day & 3/week |
| **Platforms** | **Windows first; macOS/Linux designed in now, shipped after Windows v1.0** | `sot-core` stays 100% OS-agnostic; CI tests it on Linux/macOS from day one; UI split from engine (Slint is cross-platform for later); extension already cross-OS; macOS (+6–10 focused weeks) then Linux (+5–9; Wayland best-effort) |
| **Schedule & quality** | **Follow the plan; no slop code — every part efficient and tested** | Scope/gates over calendar; engineering standards in §13 (pure tested core, property/fuzz tests, CI gates, footprint benchmarks, no dead code, `unsafe` isolated) |

**Wave-2 corrections still in force:** slim 6-week alpha after a 3-day week-0 gate (Rev 1's 7–9-week scope was ~2× too big); **monitoring-only companion** in v0.1 (`storage` + `tabs` + `nativeMessaging`; no host permissions/DNR/content scripts; Overstay's blocking not promised in v0.1); config in `%LOCALAPPDATA%`; Tier-0 data only in v0.1; generic toasts by default; auto-start opt-in; Gentle after a short watch-only preview (7-day Quiet optional); 18+ is self-declared and L0–L2 are minor-safe; single dedicated `stillontask-nm.exe` host + hardened pipe.

---

## 1. TL;DR — the one-page version

**What StillOnTask is.** A featherweight, free, open-source (MIT), local-first Windows attention monitor. It sees what you are actually doing — the foreground app and, in Chrome/Edge with the companion installed in that profile, the base domain of the active tab (never URLs, titles or page content) — tracks time against rules you design, and nudges you back with a personality you choose: from a gentle *"hmm — what are you doing right now?"* to an opt-in, bleeped, animated roast.

**Positioning.** *"The tiny, free, local-first Windows monitor that knows your app and your site, enforces absurdly configurable rules, and nudges you back with a personality you choose — from a raised eyebrow to emotional damage."*
Category language: **attention monitor / focus monitor with a personality** — not "blocker". In v0.1 never claim "any browser", "exact website", "games", "signed", "auto-update" or "unbypassable"; the honest promise is **foreground apps + base domains in Chrome/Edge with the companion**.

**The opening.** Hard blockers (Cold Turkey, FocusMe, Freedom) are strict, clunky, admin-heavy and increasingly subscription-priced. Trackers (RescueTime, ActivityWatch, ManicTime) are passive, heavier and often cloud-bound. Plain app/site limiting is being commoditised on Windows, but nobody unifies app + site + idle in one tiny, local, admin-free, **MIT** monitor — and desktop roast nudges are unclaimed. **Roast attention is validated; desktop retention is unknown.** The defensible system is *context + config depth + privacy + genuinely funny, safe writing + open source community*.

**Working decisions (Rev 3):**

| Area | Choice |
|---|---|
| Product shape | Native Windows tray app + **monitoring-only** WXT/MV3 companion extension (Chrome + Edge first) |
| Stack (alpha) | **Rust** + `windows-rs`; **pure Win32/GDI** tray, flyout, cards and simple Today window. Slint (software renderer) for the richer dashboard from v0.1.1/v0.2 after spike S4; no Electron/Tauri/WebView2/egui |
| Detection | Win32 `EVENT_SYSTEM_FOREGROUND` hook + 1 Hz watchdog; UWP child resolution; idle via `GetLastInputInfo`; lock/suspend/power via WTS + `WM_POWERBROADCAST`; site = companion extension + dedicated `stillontask-nm.exe` host + per-user pipe. No CDP, history DB, UIA, WASAPI, hooks or injection in v0.1 |
| Footprint budget | **≤12 MiB** tray-only private WS · ≤25 MiB with window open · ≤0.05% of one logical core idle CPU · ≤10 MiB compressed installer · tray ready ≤250 ms · **no networking code in the tracker** |
| Storage | SQLCipher DB + random 256-bit key wrapped by user-scope DPAPI; `%LOCALAPPDATA%\StillOnTask\data\`; **Tier 0 only** (base domains, app IDs, seconds); never URLs/titles/page content/keystrokes/screenshots. Config in `%LOCALAPPDATA%\StillOnTask\config.toml` (plaintext, documented) |
| Nudge ladder | **0 Quiet · 1 Gentle (default after short preview) · 2 Coach · 3 Snarky (18+, opt-in) · 4 Savage (18+, opt-in, 1/day, 3/week; bleeped profanity + animated card)**. No "Nuclear". Alpha ships L0–L2; Snarky/Savage later |
| Enforcement | Nudge-first; **Normal / Stubborn** friction only, free. No admin, service, kernel driver, Task Manager blocking, or "unbypassable" claims. Emergency pass later |
| Auto-start | **Explicit opt-in** (unchecked by default), HKCU Run `--autostart`, visible in Task Manager/Startup apps |
| Distribution | **Unsigned** per-user NSIS installer + SHA-256 checksums on GitHub Releases; `winget` at beta; Store MSIX optional later (S5 gate); companion listings during beta |
| Licence | **MIT** for everything (app, host, companion, crates, packs). Open source, free |
| Schedule | **Week 0 (3 days): spikes S1–S3** → **6-week slim alpha** (v0.1.0) → public beta (v0.2) → **v1.0 feature launch at 24–30 weeks** → macOS port → Linux port |

**Slim alpha scope (6 weeks, 28–32 focused days):** Win32 core + tray + opt-in auto-start; SQLCipher+DPAPI store, rollups, retention, delete-all, plain JSON export with warning; TOML rules (budgets, schedules, groups, precedence, state machine) + "Reload config" menu; Gentle/Coach packs; generic toast + non-activating Win32 card (3 actions); deferral queue; monitoring-only companion (Chrome/Edge, 2 profiles each) + native host; first-run 3-field dialog + "Nudge me now"; unsigned per-user NSIS installer; uninstall cleanup; 24 h soak; 10–20 testers.

**Five biggest risks:** (1) false-positive nudges destroy trust; (2) roast fatigue / shame / reactance; (3) site tracking silently absent (extension missing in that profile, another browser, incognito); (4) solo-dev scope/schedule creep; (5) unsigned SmartScreen/AV friction. **GO/NO-GO:** GO on the slim alpha only if week-0 spikes S1–S3 pass (§10.4).

---

## 2. The idea, sharpened

The original pitch — *"an extremely lightweight monitor that checks what the user is doing, browser/game/Twitter/YouTube, and pings based on chosen limits with a wide variety of nudges up to 'emotional damage'"* — survives research with five corrections:

1. **Awareness alone does not change behavior.** Digital self-control tools average a small-to-medium effect (g = 0.47, 9 studies, 255 participants) and effects fade after a few weeks or when the tool is removed ([TOCHI meta-analysis, 2023](https://dl.acm.org/doi/full/10.1145/3571810), via 04 §1). The active ingredients are a **timely interrupt + friction + an easy "no"**, **user-owned goals and if–then plans**, and a **dignified way back after a lapse** — not dashboards and not venom ([04 §1](04-behavioral-nudges.md)).
2. **"Harsher" is not a strategy.** Humor's average persuasive effect is weak (r = .13) and can backfire at high intensity; shame predicts avoidance and more procrastination; no peer-reviewed trial of an insult-roast self-control intervention exists ([04 §1, §3](04-behavioral-nudges.md)). Roasts are a **delivery flavour** over a behavior-change engine — opt-in, capped, context-aware and rotating. Lead with Gentle/Coach; Snarky/Savage are consenting adults' seasoning (ADR D5).
3. **Context is the moat and the fragility.** The product wins when it knows *which* app/site is in front and *whether now is a good moment* (not in a meeting, presentation, fullscreen game or allowed leisure). One false-positive roast in a client call can cost a user forever ([04 §1.5, 05 §8](05-product-ux-market.md)). Build suppression **before** persuasion.
4. **"Extremely lightweight" is an architecture, not an adjective.** On Windows, Tauri 2 with WebView2 measured ~108–127 MiB private working set and Electron ~103–139 MiB; native Rust + Slint software rendering measured ~10 MiB ([02 §5](02-windows-detection-footprint.md)). Avoid every browser engine in the app; budget and measure from day one.
5. **A 6-week slim alpha beats a 7–9-week over-scoped plan.** Cut the UI toolkit, audio probing, hot reload, wizard, Snarky/Savage packs, updater and Store from the alpha; prove the core loop first (§5.2–5.3, 09 §2). Cross-platform is designed in now, shipped after Windows v1.0 (ADR D6).

The product equation:

> **StillOnTask = context sensing (app + base domain + idle) × rules-as-data × graded nudge engine × local-first trust × a personality worth screenshotting.**

Overstay's codebase (`E:\Repos\FocusTime`, v0.2.1, MIT) remains a source of reusable parts — `tldts` normalization, WXT build, storage/tracker patterns, test harness, block-page code for later — but **its blocking features are not part of v0.1** (see §4 #3 and 09 M2).

---

## 3. Why this can win (condensed evidence)

| Finding | Evidence |
|---|---|
| Two mature poles, a gap between | Hard blockers stop people but are rigid, admin-heavy and costly; trackers inform but rarely intervene in the moment ([01 §1–2](01-competitive-landscape.md)) |
| Plain tracking/limiting is commoditising | TimeWell ($5.90–$12.98 once, local), StayFree (free, Sensor Tower), DigitalZen, Gaming Reset, Store apps already track/limit apps and games ([01 §1, 05 §2](05-product-ux-market.md)) |
| Cross-context coverage is missing | No mainstream tool unifies app + site + idle in one tiny, local, admin-free monitor; games are a coverage hole for adults ([01 §1](01-competitive-landscape.md)) |
| Desktop roasts are unclaimed, but attention ≠ retention | Only toy entrants on desktop vs a visible phone category with intensity ladders and mercy modes; phone traction validates attention, not desktop retention ([01 §1, §2.2](01-competitive-landscape.md); [09 §5](09-architecture-review.md)) |
| Users hate subscriptions and billing traps | Cold Turkey's $45 lifetime is praised; Opal's $99.99/yr and Freedom's billing are top complaint themes; free baselines reset price expectations ([01 §5](01-competitive-landscape.md), [05 §3](05-product-ux-market.md)) — and StillOnTask simply removes price from the equation: **free, MIT** |
| Privacy is a live wedge | RescueTime's cloud model drew HN backlash ("the single most invasive spy tool…"); Recall made Windows users more privacy-sensitive; local-only is credible and valued but no longer unique — the bar is "local + tiny + no admin + auditable MIT" ([01 §1, §5](01-competitive-landscape.md)) |
| "Works for a week, then I ignore it" is structural | 73% of HabitLab heavy users drifted to "no intervention"; 32–61% gone by day 7; one sec users take breaks and rebound; rotating *copy* beats rotating *rules*, and explaining rotation cut attrition 56%→21% ([04 §1](04-behavioral-nudges.md)) |
| Friction works, in moderation | 30-digit task deterred 47.5% of launches vs 13.1% for a pause; strong lockouts cut use most but produced the most negative emotion; the "Goldilocks" review says effortful-but-escapable ([04 §1](04-behavioral-nudges.md)) |
| Timing + easy exit is the strongest cheap lever | one sec: 36% of open attempts abandoned after a breathing pause; 57% fewer actual openings at 6 weeks; in the controlled test the **dismiss option** mattered most, the message alone did not ([04 §1](04-behavioral-nudges.md)) |

**Overstay asset (honest version).** Overstay is a clean, well-tested, ~772 KB WXT/TS/Preact MV3 extension with local-only per-domain tracking, daily limits, a typed-sentence block page, strict mode and export/import — but browser-only, no personality, and effectively no installed base yet (1 GitHub star, no store listing) ([06 §1, 01 §2.3](06-overstay-integration-audit.md)). Reuse its code, domain logic, tests and name lineage only; **do not** commit v0.1 to shipping it as a standalone blocker, and do not promise in-page overlays (they need host permissions/content scripts — a later, explicit decision).

---

## 4. Who it is for

| Segment | Job to be done | Verdict |
|---|---|---|
| **Developers / builders who procrastinate** | "Keep me on the thing I said I'd ship without adding another Electron app to my tray." | **Primary beachhead; user #1** — MIT, config/CLI/TOML, low footprint, humor |
| **Students in exam season** | "Get me through this exam window without losing the evening to Shorts and X." | **Volume/seasonal wedge** — Exam Season preset, date-bounded schedules, shareable clips |
| **ADHD / neurodivergent** | "Be the external stop signal my brain doesn't generate — without shaming me." | **Design-partner segment & word-of-mouth engine** — gentle default, easy pause, no shame; risk of novelty churn |
| Knowledge workers / remote | "Protect deep-work blocks and after-hours; don't surveil me." | Secondary — meeting guard, weekly report, privacy-first positioning |
| Adult gamers | "Stop me queuing 'one more' before an exam or early meeting." | v0.2 preset, not the headline |
| Parents | "Limit and monitor my child's PC." | **Defer** — separate product, multi-user/tamper/legal burden |

---

## 5. Resolved decisions (Rev 3)

| # | Question | Resolution | Notes |
|---|---|---|---|
| 1 | **Name & brand** | **StillOnTask**, final for planning. Companion = **StillOnTask Companion**. Overstay = code donor only (not renamed into the product, not the umbrella). Tagline: *"Still on task? We'll ask."* | ADR D1. Register `stillontask.com` + `.app`/`.io`/`.dev` + GitHub org/npm scope/handles (unregistered 31 Dec 2026). Confusability with StayOnTask/StillOnIt/OnTask/Still noted; knockout is advisory, not a gate |
| 2 | **Companion extension** | **v0.1: a monitoring-only companion** (Chrome + Edge first), permissions `storage` + `tabs` + `nativeMessaging` only; no host permissions, DNR, content scripts, history. New WXT project reusing Overstay's `tldts` domain logic, storage/tracker patterns and tests. | **Overrides 06 for v0.1** (09 M2). Freeze extension IDs/dev key/host name `com.stillontask.host` before alpha; version handshake + N-1 compatibility. v0.2 decides optional-permission merge vs separate Overstay listing |
| 3 | **Browser URL detection** | Companion + dedicated `stillontask-nm.exe` native host + per-user pipe. Extension reduces URL → base domain, skips incognito/intranet/IP/restricted; explicit `domain:null` + reason. If absent/stale: track browser app as "Browser (site unknown)". No CDP, history SQLite, title guessing, or UIA in v0.1. | 06 §2–4; 09 C9 |
| 4 | **UI stack** | **Alpha: pure Win32/GDI** for tray, flyout, cards, menus, simple Today window. **Slint (software renderer)** for the richer dashboard/rules/onboarding/weekly review from v0.1.1/v0.2, after licence compliance + spike S4. Pure Win32 remains the fallback. **No egui** (~31 MiB). | Slint Royalty-free 2.0 permits MIT desktop apps with attribution (`AboutSlint` or #MadeWithSlint badge on the download page); pin version, vendor `LICENSES/` (09 C2/M7) |
| 5 | **Nudge ladder & alpha levels** | **0 Quiet · 1 Gentle (default after preview) · 2 Coach · 3 Snarky (18+ self-declared, opt-in) · 4 Savage (18+, opt-in, 1/day, 3/week; bleeped profanity + animated card)**. No "Nuclear". **Alpha ships L0–L2 built in**; Snarky/Savage arrive with public beta/v1.0. | 04 ladder + ADR D5. "Emotional damage" stays marketing language for the top shelf |
| 6 | **L4 visual & profanity policy** | Profanity **only at L4**, always bleeped/censored in text + optional bleep audio (off by default). L4 card is the one animated surface: Hex-style glossy black mascot with bloodshot eyes, squash/stretch, eye twitch, glitch/jitter type, animated censor bars — pre-rendered offline (Bloodshot pipeline optional) into a ≤3 MiB animated asset played by the card via WIC/GDI+; lazy-loaded; reduced-motion + no-flash (>3 Hz forbidden) fallbacks; 18+ opt-in. No slurs ever; L0–L3 profanity-free. | ADR D5. Prototyped during beta, not alpha |
| 7 | **Default tempo** | First run: **short watch-only preview (10 min or until first rule saved)**, then **Gentle**; 7-day Quiet is an onboarding option. First-win demo is an explicit preview in the chosen voice. | 09 C7/M4 |
| 8 | **Games** | **Not a v0.1 feature**: a game is just a foreground exe (tracked as an app; anti-cheat smoke test still run). Dedicated game/launcher detection + Gamer preset = v0.2. | 09 C10 |
| 9 | **Audio / passive watching** | v0.1: idle + `tab.audible` + fullscreen as a separate weak "watching" bucket; **no WASAPI**. WASAPI is a v0.2 spike. No mic/camera ever. | 09 C11 |
| 10 | **Storage, retention, config** | SQLCipher + DPAPI-wrapped random key; ACL'd `%LOCALAPPDATA%\StillOnTask\data\`; minute buckets 2 days, hourly 30, daily 90, hard cap 365; no plaintext fallback. **Config in `%LOCALAPPDATA%\StillOnTask\config.toml`** (plaintext, documented as listing tracked sites). | 03 §2, 09 C8. Tier-1 path/channel keys are v0.2+, opt-in, rule identifiers only, never exported by default |
| 11 | **Auto-start** | **Explicit opt-in, unchecked by default**; HKCU Run `"…\StillOnTask.exe" --autostart`; visible in Task Manager/Startup apps; one-click re-offer after first real nudge; never parse/repair StartupApproved. | 09 C4/M4 |
| 12 | **Enforcement / anti-tamper** | **Normal** and **Stubborn** (cooldown, typed challenge, visible auto-start, tamper-evident state), free, built after Day-90 gate. No admin, service, driver, Task Manager/Settings/uninstall blocking, watchdogs or kernel tricks. Emergency pass in any strict tier. | Unanimous 02/03/05/09 |
| 13 | **Price & licence** | **Free and MIT for everything** (app, host, companion, crates, packs). No Pro/licence keys/paywalls/pre-orders. Optional GitHub Sponsors/donations only. DCO, no CLA. | ADR D2 |
| 14 | **Signing & updates** | **No code signing for now.** Unsigned NSIS; README explains SmartScreen "unknown publisher" + more-info/run-anyway; SHA-256 checksums per release; **no silent auto-update while unsigned** (manual updates). Still submit Defender/VT false-positive reports; no packers. Store MSIX (re-signed free by Microsoft) is an optional later path after S5. | ADR D3. Never claim "signed"/"verified publisher" until true |
| 15 | **Platforms** | **Windows 11 x64 first** (Windows 10 22H2 best-effort). macOS then Linux ports **after Windows v1.0**, but `sot-core` is OS-agnostic and CI-tested on Linux/macOS from day one; extension cross-OS; UI separated. macOS +6–10 focused weeks; Linux +5–9 (Wayland best-effort: extension + idle; X11 full). | ADR D6 |
| 16 | **Network claims** | v0.1 tracker contains **no networking code**; no telemetry/analytics/remote assets/crash upload; manual update link. Never say unqualified "zero network" if a Store build or updater later exists — use "usage data stays local". | 09 C6/M8 |
| 17 | **AI roasts** | None in v1. Curated local template packs only. No cloud LLM, no free-text prompts in v1. | 03, 04, 09 §4 |

---

## 6. Product blueprint

### 6.1 Core loop (v0.1)

**Sense → Classify → Budget → Nudge → Reflect**

1. **Sense** (`sot-platform-windows`): `EVENT_SYSTEM_FOREGROUND` out-of-context hook + 1 Hz reconciliation poll; resolve PID → `(pid, creation_time)` → exe/packaged identity → UWP child if `ApplicationFrameWindow`; idle via `GetLastInputInfo`; WTS lock/unlock; `WM_POWERBROADCAST`; fullscreen via `SHQueryUserNotificationState` + window/monitor rect; extension snapshots (base domain, audible, focus state, explicit null reasons).
2. **Classify at capture** (`sot-core`): map to a target (`site:youtube.com`, `app:chrome`, `app:discord`) and discard raw URLs/titles immediately. No window titles persisted.
3. **Budget** (`sot-core`, pure state machine with injected clock): add whole seconds to in-memory buckets (split at hour and reset-hour boundaries); evaluate rules by specificity; apply schedule, idle and "watching" rules; persist in batches.
4. **Nudge** (`sot-core` decision → platform surface): triggers (80%, 5 min left, limit reached, 3rd open in 10 min, reopen after limit/snooze, next-day restart, late-night L1) → level/channel → suppression checks (fullscreen, presenting, call heuristic, quiet hours, lock, cooldown, caps) → show or defer (queue) → log outcome locally.
5. **Reflect** (later): weekly review, time reclaimed, give-in counter, "why no nudge?" — v0.1.1/v0.2; alpha shows today totals and give-in count.

### 6.2 Slim alpha v0.1.0 (6 weeks; 28–32 focused days; after 3-day week-0 gate)

| Week | Deliverable | Exit check |
|---|---|---|
| **0 (3 d)** | Spikes **S1–S3** (below); register domains/handles; start 10–15 interviews | S1–S3 pass or scope re-planned |
| **1** | Win32 core, tray, HKCU Run opt-in; single instance; explorer restart; 20-app matrix | >95% correct app attribution; ≤12 MiB tray-only PWS; CPU ≤0.05% of a core idle |
| **2** | SQLCipher + DPAPI store (WAL, rollups, retention, delete-all, plain JSON export with warning); simple Win32 **Today** window (list, not chart, no themes) | No plaintext domains in DB/`-wal`/`-shm`; key-loss reset path works |
| **3** | TOML rules (budgets, schedules, groups, precedence, state machine); "Reload config" menu item | "30 min of X/day" round-trips; tests green |
| **4** | Gentle/Coach packs; **generic toast** + **no-activate Win32 card** (Back to it / 5 more min / Done for today); deferral queue; tray states; Stop for today; snooze 2×5 min; safe word | Never foregrounds; passes fullscreen-video + PowerPoint tests |
| **5** | Monitoring-only companion (WXT, `tldts`), `stillontask-nm.exe`, pipe, HKCU registry manifests, reconnect, Chrome + Edge, 2 profiles each | ≥99.9% within 250 ms; stale → browser app; zero orphan hosts; host exits on port close |
| **6** | First-run 3-field dialog + "Nudge me now"; **unsigned** per-user NSIS installer + SHA-256 checksums; uninstall cleanup; 24 h soak; Defender/VirusTotal; clean-VM test; 10–20 testers | Installer ≤10 MiB; no admin prompt; uninstall leaves nothing; README SmartScreen guidance verified |

**Prototype-first spikes (week 0 gate):**

| Rank | Spike | Time box | Pass / kill |
|---|---|---|---|
| 1 | **S1 Bridge + extension ID strategy**: WXT ↔ `stillontask-nm.exe` ↔ pipe ↔ tracker, Chrome + Edge; dev-key/unlisted listing vs `key`-pinned unpacked; reconnect | 2–3 d | 500 tab switches ≥99.9% <250 ms; reconnect ≤5 s; host exits on port close; ID path independent of store review |
| 2 | **S2 SQLCipher + DPAPI on MSVC**: bundled SQLCipher build, wrap/unwrap, WAL, key loss, ACL | 2–3 d | `strings` on DB/`-wal`/`-shm` shows no domains; exe delta ≤1.5 MiB; open <50 ms; missing key → reset flow. If the build fights MSVC, switch to an AEAD record store at once |
| 3 | **S3 Win32 skeleton + 24 h soak**: hook, poll, UWP, idle, QUNS, WTS, tray, HKCU Run | 2 d + soak | PWS ≤12 MiB, CPU ≤0.05% of a core, ready ≤250 ms, no handle growth, survives lock/suspend/explorer restart |
| 4 | **S4 Nudge surfaces** (before v0.1.1 UI): toast with/without COM activator, no-activate card on mixed-DPI dual monitors, DND/fullscreen deferral | 2 d | Card never becomes foreground; click actions work; deferred nudges deliver. Keyboard access comes from toast/Action Center, tray or a `RegisterHotKey` pause — not from the no-activate card |
| 5 | **S5 MSIX + native messaging + StartupTask** (before promising Store in v0.2) | 2 d | Packaged build launches host and auto-starts; if not, drop Store MSIX and stay EXE/winget |
| 6 | **S6 L4 animated card prototype** (beta, not a gate): pre-rendered mascot loop + text glitch + censor bars inside a no-activate card; measure asset size, memory when loaded, reduced-motion fallback | 2 d | ≤3 MiB asset; lazy load/unload; <2 MiB extra PWS while shown; no flash >3 Hz; static fallback works |

**Alpha scope — included:** Win32 core + tray; SQLCipher+DPAPI; Today list; TOML rules + manual reload; L0–L2; generic toast + no-activate card + tray; deferral queue; QUNS/fullscreen/presentation/lock/quiet-hours suppression; companion + host (Chrome/Edge); opt-in auto-start; first-run dialog + Nudge me now; unsigned NSIS installer + checksums; uninstall cleanup; plain JSON export with warning; uninstaller/privacy docs; unit/property/fuzz tests for core and parsers.

**Alpha scope — explicitly cut (moved to v0.1.1/v0.2+):** Slint UI and charts; WASAPI/OS audio; TOML hot reload; onboarding wizard + voice picker; Snarky/Savage packs and L4 animated card; Firefox; store listings (dev-key ZIP or unlisted listing only); auto-update; COM toast activator; emergency pass; encrypted export; game catalog; blocking/strict; weekly report; CLI; visual rule builder; "why no nudge?" UI; localization; code signing.

**First-win checklist (alpha):** unsigned installer ≤15 MB, no admin (SmartScreen guidance in README); within 60 s the tray names the actual foreground app/domain; first-run creates a real rule without a config file; preview nudge fires at the end of onboarding and a real one in the first session; "Back to it" and "Pause 1h" work instantly; config edits apply via Reload; idle RAM measured; uninstall leaves nothing behind.

### 6.3 Roadmap after the alpha (estimates; scope-driven per D4)

- **v0.1.1 / v0.2 public beta (weeks 7–14):** Slint dashboard + rules/onboarding (after S4 + licence compliance), TOML hot reload, CLI, "why no nudge?", Snarky opt-in (18+) + 5-level UI, weekly report/share card, game/launcher detection + Gamer/Wind-Down/ADHD presets, Firefox companion, passive-watching WASAPI spike, `winget` + Store MSIX only if S5 passes, Chrome/Edge/Firefox store listings, encrypted export, work/emergency passes, meeting-guard heuristics, **L4 Savage with bleeped profanity + animated card** (after S6, content lint, 18+ gate; late beta or v1.0).
- **v1.0 feature launch (weeks 15–28; total ~24–30 weeks):** strict enforcement (typed challenge; browser blocking via extension domain-echoed `block_decision` reusing Overstay's DNR/block page if the v0.2 permissions decision approves it; per-user Task Scheduler for Stubborn — still no service), profiles/date modes, themed/custom packs + sounds, reports/share cards, localization groundwork, accessibility audit, landing page, launch. **Free; no licence infrastructure.**
- **Cross-platform (after Windows v1.0):** macOS port (+6–10 focused weeks) → Linux port (+5–9; Wayland best-effort). Core/CI portable from day one. Community ports welcome under MIT.
- **Deferred / not planned:** cloud accounts/sync, mobile, kernel/service Locks, AI-generated roasts, parental controls, money stakes, plugin marketplace, paid tiers.

### 6.4 Visual direction (for later UI)

Hex-like minimal dark aesthetic: near-black background (#070707 family), crisp white type, restrained greys, one accent; the mascot is a glossy black blob/egg with expressive eyes. The **only** animated surface is the L4 card (bloodshot eyes, jitter glitch, censor bars). Tray/cards/dashboard stay calm and fast. Alpha stays plain Win32/GDI with system fonts — no custom theming before the core works.

---

## 7. Architecture (alpha reference)

```mermaid
flowchart LR
  subgraph BR["Browser (Chrome/Edge profile)"]
    EXT["StillOnTask Companion (WXT MV3)<br/>permissions: storage + tabs + nativeMessaging<br/>computes base domain with tldts, skips incognito/intranet"]
  end
  subgraph NH["Native-host process (per connection)"]
    HOST["stillontask-nm.exe (tiny, dedicated)<br/>stdio ↔ framed JSON, validate ≤16 KiB<br/>no DB, no UI, no network"]
  end
  subgraph ST["StillOnTask.exe (single user-mode process, asInvoker, per-user)"]
    LOOP["sot-platform-windows: message loop, tray,<br/>WinEvent hook, WTS + power"]
    WORK["Worker thread: 1 Hz tick, UWP resolution,<br/>idle, QUNS, DB batching"]
    ENG["sot-core: activity resolver + rule engine +<br/>nudge scheduler/queue (pure, clock-injected)"]
    UI["Win32 Today window (alpha)<br/>Slint dashboard later (lazy)"]
    DB[("SQLCipher DB + DPAPI key<br/>%LOCALAPPDATA%\\StillOnTask\\data")]
  end
  EXT -- "connectNative port, hello + snapshots + heartbeat" --> HOST
  HOST -- "per-user named pipe (validated)" --> WORK
  LOOP --> WORK --> ENG --> DB
  ENG --> LOOP
  UI <--> ENG
```

**Crates / portability (ADR D6):** `sot-core` (pure: config, rules, state machine, nudge policy, stats; `#![forbid(unsafe_code)]`, no OS/IO/time calls) · `sot-platform-windows` (Win32 adapter) · `sot-platform-macos` / `sot-platform-linux` later · `sot-platform-mock` for tests · `stillontask` (tray/dashboard binary) · `stillontask-nm` (native host) · `companion/` (WXT extension). CI builds/tests `sot-core` on Windows, Linux and macOS from day one.

**Process, permissions, IPC** ([06 §2.4, 07 §0, 09 §3](../design/09-architecture-review.md)):
- **Tray process**: standard user, medium integrity, `asInvoker`, **no networking code linked**. Owns hook, idle, DB, engine, tray, UI. Single-instance mutex `Local\StillOnTask.<userSID>.<sessionId>`; `TaskbarCreated` re-adds tray icon.
- **Native host** (`stillontask-nm.exe`; browsers launch manifest `path` without arguments): validates argv origin/ID against a compiled allowlist, connects pipe ≤500 ms, relays frames; on app-not-running writes one `{type:"status",code:"app_not_running"}` frame and exits 0. No mutex/tray/hooks/DB/config/updater/network/admin/child processes. Panic hook never prints to stdout.
- **Pipe**: `\\.\pipe\StillOnTask.<SID>`, `FILE_FLAG_FIRST_PIPE_INSTANCE`, current-user-only DACL, `PIPE_REJECT_REMOTE_CLIENTS`, byte mode, 16 KiB buffers. **Fail closed** on first-instance violation → "site tracking unavailable", never retry without the flag. Server verifies client PID → image path/session; host verifies server PID → image path + session (publisher/signature check becomes meaningful once signed). Receive-only in v0.1. Never return usage/history/limits/commands over the pipe. Rate-cap per domain and cap credited seconds at real elapsed foreground-browser time.
- **Companion**: `storage`, `tabs`, `nativeMessaging` only; skips `tab.incognito || win.incognito` even if incognito access enabled; restricted/intranet/IP/ignored → explicit `domain:null, reason`; debounce 75 ms, dedupe snapshots, cap 10 frames/s, 15 s heartbeat, 15–20 s staleness, capped reconnect backoff; `hello` carries protocol `v1` + extension version; N-1 compatibility tests.
- **No service, no driver, no localhost HTTP server, no WebView2/Electron/Tauri, no UIA or WASAPI in v0.1.**

**Detection rules** ([02 §1–4](02-windows-detection-footprint.md)):
- Foreground: `EVENT_SYSTEM_FOREGROUND` out-of-context hook; callback only posts `(hwnd, time)`; worker resolves. 1 Hz reconciliation poll covers UWP child attach, title refresh, virtual desktops, missed events.
- UWP: if class `ApplicationFrameWindow` and image `ApplicationFrameHost.exe`, pick a foreign-PID child (prefer `Windows.UI.Core.CoreWindow`), keep frame title. Don't gate packaged desktop apps on this.
- Identity = `(pid, creation_time)`, bounded LRU cache; `QueryFullProcessImageNameW` with `PROCESS_QUERY_LIMITED_INFORMATION`; failures → "Administrator app (name unavailable)" / `unknown`, never elevate.
- Fullscreen/games: `SHQueryUserNotificationState` (`QUNS_BUSY`, `QUNS_RUNNING_D3D_FULL_SCREEN`, presentation) + foreground rect vs monitor rect; **defer** nudges while fullscreen/presenting/RDP disconnected; deliver on next safe break (TTL 5 min for boundary nudges). Never `SetForegroundWindow`/`SetFocus`/`SW_SHOW`/`FlashWindowEx`; no-activate cards use `WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW` (+ topmost) + `SetWindowPos(SWP_NOACTIVATE|SWP_SHOWWINDOW)`, `WM_MOUSEACTIVATE → MA_NOACTIVATE`.
- Audio: v0.1 no WASAPI. "Watching" bucket only when fullscreen + extension `tab.audible`, capped and revalidated; never count background audio as active.
- Games: external observation only; v0.1 has no game feature; never hook/inject/overlay in games.

**Data & storage** ([03 §2, 08 §5](08-config-rule-engine.md)):
- SQLCipher (bundled) with random 256-bit key wrapped by user-scope `CryptProtectData(CRYPTPROTECT_UI_FORBIDDEN)`; key blob `%LOCALAPPDATA%\StillOnTask\data\key.dpapi`; DB + WAL/SHM only under ACL'd data dir (explicit current-user DACL; reparse-point/symlink checks). No plaintext fallback; missing/corrupt key → "history unreadable → reset".
- Key zeroization on drop; `VirtualLock` best-effort; no copies; `panic="abort"` + hook logs a code only; WER exclusion (`WerAddExcludedApplication`) for exe/host; production logs off/error codes only — never domains/titles/URLs/keys/payloads.
- Retention: minute 2 days, hourly 30 days, daily 90 days, hard cap 365; daily rollups + pruning separated from commit path.
- Config: `%LOCALAPPDATA%\StillOnTask\config.toml`; HMAC-sealed canonical policy/lock state; packs validated strictly (`deny_unknown_fields`, caps, plain text, placeholder allowlist, character allowlist rejecting bidi/zero-width, no links/@handles/emails).
- Schema/reference: 08 §5 (targets, usage_minute/hour/day, rule_usage, rule_state, step_cooldowns, passes, nudges/nudge_queue/nudge_audit, reason_events, commitments, settings, app_state, integrity_events).

**Windows surfaces** (full spec: [07](../design/07-nudge-delivery-ux.md)):
- **Tray**: clear states (active/paused/limit reached), tooltip "StillOnTask — Chrome · x.com — 12m today", right-click Pause/Settings/Exit, left-click flyout. Tray is always the fallback and source of truth.
- **Toast** (L1/L2 warnings): generic by default ("A limit is almost up"); site names/rich copy only via explicit `notify_show_target_name` opt-in or in the card. Alpha: direct `windows` crate + Start Menu `.lnk` with AUMID, no COM activator/click actions; COM activator later (S4).
- **No-activate Win32 card** (L2+ boundaries/check-ins; L3 later): line (with target name), context stats, up to 3 actions; click actions only; keyboard via tray/toast/hotkey; auto-dismiss; monitor of foreground window using physical pixels; PerMonitorV2. **L4 animated card** (beta): same no-activate window hosting the pre-rendered mascot loop + glitch text/censor bars; reduced-motion → static card.
- **Slint** (later): dashboard/rules/onboarding/weekly review only, lazy-created and destroyed on close; `AboutSlint` attribution or #MadeWithSlint badge; pin version + vendor licence.
- **DND**: undocumented for third-party apps — toast delivery is best-effort and "DND unknown"; never assume seen.

**Resource budget**: ≤12 MiB tray-only private WS (stretch 6–10), ≤25 MiB with window open, ≤0.05% of one logical core idle, tray ready ≤250 ms, installer ≤10 MiB, DB soft cap 10 MiB, 1 Hz watchdog + event-driven updates, lazy UI, LTO/`opt-level="s"`/`strip`, no `timeBeginPeriod`, power-aware throttling, DB commits every ~30 s or on state change.

---

## 8. Nudge system blueprint

### 8.1 The ladder

| Level | Voice | Goal | Typical triggers | Delivery | Availability |
|---|---|---|---|---|---|
| **0 Quiet** | Factual, neutral | Observe without interrupting | None; dashboard only | Tray tooltip, Today window | Alpha |
| **1 Gentle** | Warm, curious, asks not tells | Interrupt automaticity without judgment | 80% / 5-min warnings; 3rd open in 10 min; optional check-in; next-day restart; late-night L1 only | Generic toast (6–8 s) + tray badge | **Alpha (default after short preview)** |
| **2 Coach** | Concise, reflective, goal-anchored, autonomy-supportive | Turn awareness into a plan | Limit reached; deep-work breach; repeated reopen | Toast at 80%; no-activate Win32 card at limit/check-in | **Alpha** |
| **3 Snarky** | Playful, witty; roasts the loop, not the person | Hard to ignore without insulting | Limit reached, reopen after snooze, re-entry overage | Card (+ in-page overlay later) | **Public beta; 18+ opt-in** |
| **4 Savage** | Sharp, dry, capped; roasts the situation; **bleeped profanity + animated card** | High-salience wake-up for consenting adults | 100% + reopen, once/day, max 3/week | **Animated** no-activate/full-screen card at safe break; bleep audio optional (off) | **Late beta / v1.0; 18+ opt-in** |

**No "Nuclear" tier.** No slurs, ever.

### 8.2 Triggers, caps, defaults (04 + 09 + ADR D5)

| Mechanism | Default |
|---|---|
| First run | Short watch-only preview (10 min or until first rule saved) → Gentle. 7-day Quiet optional. Preview nudge is a demo, not a rule trigger |
| 80% warning | Limits ≥20 min, once/target/day, generic toast + remaining minutes + one action; if suppressed, tray state updates |
| 5 min left | Only if no other nudge in 15 min and 80% warning was ≥15 min ago |
| Limit reached | Boundary → no-activate card in base tone; actions "Back to it", "5 more minutes" (if allowed), "Done for today" |
| 3rd open in 10 min | One-tap check-in (Quick task / Break / Drifting / Not sure); capped at L2; card with those choices |
| Reopen / repeated overage | **Escalate only on re-entry after a boundary** (reopen after limit or snooze), only if sharpening enabled and below ceiling; continuous overage gets one base-tone notice then silence until they leave. Reset after 20 min away or at day reset |
| Next-day restart | First open after an over-limit day: no-lecture L1 restart line regardless of base (unless Quiet) |
| Late night | L1 only; never roasts; only if user set a sleep target |
| Caps | L1 default **max 3/day** per target (global ≤6/day); ≥8 min between non-boundary nudges; after a dismissal without counter-action double that trigger's cooldown up to 2 h; **fast dismissals (<400 ms) auto-back-off** |
| Cooldowns | L1 20 min; L2 30 min; L3 45 min; L4 90 min; one nudge at a time; highest-priority boundary supersedes; jitter 60–120 s fixed at enqueue; randomize copy (never repeat last 2 lines), not mechanics |
| Snooze | "5 more minutes" ×2/day; disabled in strict mode; **Stop for today** immediately available |
| Pause roasts (safe word) | All nudges → L1 Gentle for 24 h; one click, no confirmation; visible in every card/tray/hotkey |
| "This went too far" | Drops tone to Coach for 7 days, retires that line/pack locally immediately; team learns only if user explicitly sends the line ID |
| Quiet hours | 22:30–07:00; no L3/L4; no late-night roasts |
| Meeting/presentation guard | Suppress while fullscreen/presenting (QUNS), locked, or known call process active (Zoom/Teams/Meet/Webex process heuristic in alpha); "This was a meeting" correction once UI exists |
| Work/emergency pass | v0.1.1/v0.2: Work pass 15 min 1/day per target; Emergency pass 15 min 1/day, available in strict mode, never mentioned later |
| Vacation / sick day | v0.2: 1–14 days / 24 h; re-entry 3 days Quiet → Gentle; no streak guilt |
| Weekly review | v0.2: Sunday 18:00 user-set, non-modal, 5 questions; annoyance ≥4/5 for 3 days → auto-drop one tone and say so |
| Under-18 | L0–L2 written to be minor-safe for all ages; L3/L4 require self-declared 18+ confirmation and age-rated store listings. Age cannot be verified. No free text or user-generated packs in v1 |
| Packs | Built-in packs signed/verified. **Unsigned packs limited to L1–L2; L3–L4 text only from signed first-party/verified packs.** No "roast a friend" |
| L4 animation/sound | Pre-rendered mascot loop ≤3 MiB, 12–15 fps, 1.5–3 s; no flashing >3 Hz; reduced-motion → static card; bleep audio off by default, respects quiet hours/fullscreen; asset lazy-loaded and freed |

### 8.3 Copy, guardrails, lint

- **129-line starter library** in [10-tone-guide-copy-library.md](../design/10-tone-guide-copy-library.md): Quiet 10 · Gentle 22 · Coach 21 · Snarky 31 · Savage 20 · Positive 15 · Restart/Recovery 10, each with tags, triggers, placeholders, no-slot fallback. Alpha uses Quiet/Gentle/Coach + positive/restart lines. A bleeped Savage addendum will be written before L4 ships (profanity only there).
- **Example lines:** Gentle — *"Hmm — what are you doing right now?"* · *"Small check-in: are you getting what you came to {site} for?"* · Coach — *"Limit reached: {used} on {site}. What's the smallest next step on {task}?"* · Snarky — *"Visits to {site} in {window} min: {opens}. The refresh button has started finishing your sentences."* · Savage — *"{over} over on {site}. It gets paid by the minute; you get the bill."* · Positive — *"You closed {site} with {remaining} still on the clock. That's a clean exit."* · Restart — *"You're back. No lecture. What's the first thing you'll finish?"*
- **Placeholders** (allowlist only): `{site} {app} {game} {task} {used} {limit} {over} {opens} {window} {minutes} {time} {focus_start} {focus_end} {remaining} {nudge_count}`. **Toast privacy rule:** generic toasts must not render `{site}`/`{app}`/`{game}` or rich copy unless the user opts in; the no-activate card may show them.
- **Copy lint:** ≤160 chars for toasts/cards; short, true, specific to verified local state; no invented facts/fake social comparison; **never** identity, race, religion, sexuality, gender, disability/neurotype, body/weight/appearance, family, violence, self-harm/suicide, eating/overwork/health shaming, trauma, sexual content, addiction/diagnosis claims, financial shame; no "you must / you should be ashamed"; no "you'll regret this tomorrow". **Profanity: L4 only, always bleeped (`f***ing`) or censored visually; optional bleep audio off by default; never slurs; L0–L3 profanity-free.** One CTA max per toast; plain text only (no HTML/eval/links/@handles); packs ≤256 KiB, ≤500 lines, ≤280 chars; reject bidi/zero-width controls.
- **Guardrails:** explicit consent + preview before L3/L4; tone ceiling = base by default; safe word + Stop for today; caps, quiet hours, "This went too far"; crisis resources if content ever touches self-harm (US 988, Find A Helpline); no engagement optimization (no punishing streaks, no variable rewards); never diagnose. L0–L2 minor-safe; L3/L4 self-declared 18+.

---

## 9. Security & privacy essentials (condensed from 03 + 09 + ADR D3)

**Threat-model honesty:** DPAPI/SQLCipher and locks raise cost for other users, offline copies and casual tampering; **they do not stop same-user malware, administrators, or physical access**. Never claim "unbypassable", "tamper-proof", "signed", or "100% private".

1. **Minimise first:** Tier-0 only in v0.1 — base domains (eTLD+1), app/game IDs, aggregate seconds. Never URLs, paths, queries, titles, page content, keystrokes, clipboard, screenshots, audio, raw event logs. Incognito and intranet/IP/localhost skipped by default. Generic notifications.
2. **Local storage:** SQLCipher + DPAPI-wrapped random 256-bit key (`CRYPTPROTECT_UI_FORBIDDEN`, user scope), explicit current-user DACL, reparse-point checks, temp/WAL/SHM under the protected dir, no plaintext fallback, `PRAGMA temp_store=MEMORY`, `secure_delete=ON`, key zeroization/`VirtualLock`, panic=abort + code-only hook, WER exclusion. Tiered retention (2 d / 30 d / 90 d / 365 d cap).
3. **Config & packs:** config in `%LOCALAPPDATA%\StillOnTask\config.toml` (plaintext by design, documented); canonical policy sealed with HMAC + DPAPI-wrapped MAC key; strict parsers (`deny_unknown_fields`, caps); packs plain text, allowlisted placeholders, character allowlist, no HTML/eval, only signed packs at L3–L4; packs cannot change limits/locks/privacy.
4. **No invasive APIs:** no admin, service, driver, UIAccess, global keyboard/mouse hooks, UIA, CDP/remote debugging, history files, clipboard, screenshots or mic/camera. `GetLastInputInfo` is the documented idle API.
5. **Extension least privilege (v0.1):** `storage` + `tabs` + `nativeMessaging`; no host permissions/content scripts/DNR/history. Validate sender; skip incognito; reduce URL→domain in the extension; never send paths/queries/titles/tab IDs.
6. **Native host & pipe:** dedicated `stillontask-nm.exe`; pinned `allowed_origins`; exact origin check (defense-in-depth); ≤16 KiB frames; strict typed schema; `hello` v1 handshake + N-1 compatibility; no DB/network/admin; receive-only; `FIRST_PIPE_INSTANCE` fail-closed; user-only DACL; `PIPE_REJECT_REMOTE_CLIENTS`; verify client PID → image path + session (server side) and server PID → image path + session (host side); rate caps and credited-seconds sanity cap.
7. **Network claims:** v0.1 tracker contains no networking code; no telemetry, analytics, remote assets or crash upload; manual update link only. No auto-update while unsigned. Once a Store build or signed updater exists: Ed25519-signed manifest with pinned key, version floor/expiry, SHA-256/size, Authenticode check, fixed HTTPS host, staged rollout, rollback protection; updater separate from DB. From then on say "usage data stays local", not "zero network".
8. **Unsigned distribution (ADR D3):** no certificate for now; publish **SHA-256 checksums** for every release asset; README explains SmartScreen "More info → Run anyway" and "Smart App Control may block unsigned builds"; no packers/UPX; pre-submit to Microsoft Defender/VirusTotal and handle false positives; per-user NSIS (no admin); uninstall removes DB/keys/config/autostart/native-host manifests/WER exclusion/shortcuts, never blocks forever. Optional trusted path later: Microsoft Store MSIX (Store re-signs free) or an OV/Azure certificate if adoption justifies it. Authenticode verification stays in the updater design for that day.
9. **Supply chain:** 2FA, branch protection, lockfiles, dependency audits (`cargo deny`/`cargo audit`, `npm audit`), SHA-pinned Actions, minimal `GITHUB_TOKEN`, protected release environment, offline signing key only if/when signing/updates exist. SBOM + SHA-256 checksums + reproducible build steps for releases.
10. **Legal/docs:** `SECURITY.md`, privacy policy with retention/export/deletion, permissions table, threat model in repo; local-only GDPR posture; ToS/README prohibit covert monitoring of others; no parental/employee monitoring marketing; accurate store data-collection disclosures; **no "signed" claims**; MIT licence + third-party notices. One-click delete-all + export; plaintext export requires warning (encrypted export later).

---

## 10. Open source, distribution & launch

- **Price & licence:** **Free, MIT everything** (app, host, companion, crates, packs, docs). No accounts, no Pro, no licence keys, no telemetry. Optional GitHub Sponsors/Open Collective for donations only; nothing paywalled. DCO for contributions; no CLA.
- **Distribution:** v0.1 **unsigned** per-user NSIS installer + SHA-256 checksums on GitHub Releases (+ dev-key/unlisted companion for testers); `winget` at public beta; Chrome Web Store ($5) and Edge Add-ons listings for the companion during beta; Firefox AMO at public beta; Microsoft Store MSIX optional later only if spike S5 passes (Store re-signs, free individual account, 0% fee on own commerce — the one trusted-install path that doesn't need buying a certificate).
- **Updates:** **manual** while unsigned — in-app/tray "Check for updates" opens the GitHub Releases page; publish checksums + changelog; no silent auto-update. Signed updater design stays in reserve until signing exists.
- **Landing page (one screen):** hero *"Still on task? We'll ask — or roast you."* · 20–40 s muted demo · proof points: measured RAM/CPU/installer size, zero network in v0.1 (packet capture), MIT + GitHub, TOML config snippet, detection matrix · privacy one-pager · download + `winget` + "Unsigned build: here's what SmartScreen will say" note · no email gate, no pricing table.
- **Launch narrative:** *"I built a local-only browser tracker to stop losing hours in a tab. Then I realised the whole desktop was the problem. So I built a tiny tray app — pure Win32, MIT, under 15 MB, no admin, no account — that knows the app and the site, asks 'still on task?' in the tone I choose, and can go from gentle to full emotional damage. Config is TOML. Nothing leaves my machine."*
- **Channels (in order):** build-in-public → **Show HN** at public beta (MIT + tiny + native is HN-native; plain, technical, no signup, personal account, present all day, never ask for upvotes) → **Product Hunt** Friday/Saturday 1–2 weeks later → Reddit only where rules allow (r/SideProject; r/software now eligible as open source; r/ProductivityApps monthly; participate — don't drop links — in r/ADHD, r/GetStudying, r/StopGaming, r/productivity, r/Windows11 as show-and-tell) → short video **3–5 batch-recorded clips/week** from alpha day 1 with a channel kill metric (profile click → install → companion connected); keep Savage/bleeped content away from under-18 top-of-funnel clips → directories/newsletters (AlternativeTo, privacy newsletters, Awesome lists since MIT).
- **Proof (show, don't claim):** measured footprint; packet capture showing no tracker traffic; detection matrix (20 apps, Chrome/Edge with/without companion); test/CI status; fuzz/coverage report; privacy page; license; roast content policy; SmartScreen guidance.
- **Claims matrix by build/channel:** v0.1 installer/GitHub: "no networking code in the tracker; no telemetry; usage data never leaves your device; unsigned build." Store/updater build (later): "usage data stays local; the updater contacts <host> only to check for updates; signed by <publisher>." Companion listing: "sends the base domain of the active tab to StillOnTask on this computer when installed; no URLs, titles, or page content." Never say "any browser", "exact website", "unbypassable", "signed", "100% private", or "auto-updates" while unsigned.

---

## 11. Risks, assumptions and validation

### 11.1 Top risks

| Risk | Likelihood / impact | Mitigation |
|---|---|---|
| **Schedule/scope creep** | High / High | 6-week slim alpha; hard cut list; week-0 spikes; stop-at-gate; quality bar (§13) |
| False-positive nudges ("can't read the room") | High / High | Suppression first (fullscreen/presentation/lock/quiet hours/call heuristic); generic toasts; "This was a meeting" correction; ≥95% good-timing precision gate before L2–L4 |
| Roast fatigue / shame / reactance / L4 media risk | Med-High / High | Gentle default after short preview; opt-in 18+ only; caps (L1 ≤3/day), cooldowns, rotation, safe word, Stop for today, "This went too far"; animated card gated by S6, reduced-motion, no-flash; N-of-1 test of harsher vs Coach |
| Site tracking silently absent (extension missing in that profile, other browser, incognito, intranet) | High / Med-High | App-level tracking always works; visible "Site tracking: inactive / not in this profile" state; stale domain dropped ≤20 s; honest coverage; no "any browser" claims |
| Crowded market / free clones (Halt, Still, Focusd, Focuser, StayFree) | High / Medium | Win on cross-context + config depth + personality + privacy + MIT community + quality; ship fast; no pricing war to fight |
| **Unsigned SmartScreen / AV / SAC abandonment** | High / Medium | README guidance up front; SHA-256 checksums; benign APIs only; no hooks/packers; pre-submit to Defender/VirusTotal; winget; optional Store MSIX if S5 passes; signing only if data says it blocks adoption |
| Privacy overreach / overclaiming / leak | Medium / High | §9 P0 list; generic toasts; no URLs/titles; LocalAppData config; honest limits; privacy policy; never say "unbypassable"/"signed" |
| Novelty churn (week 1–4) | High / High | Boundary friction + goal tie-in + restart-after-lapse + check-in from day one; track D7 and D28 |
| **Maintainer sustainability (no revenue)** | Medium / Medium | Scope discipline; DCO/contributors; issue templates; release cadence; optional Sponsors; MIT lets others fork/help |
| Windows built-ins improve (Focus Sessions, Family Safety) | Medium / Medium | Don't duplicate Pomodoro/DND; own self-directed config + cross-context + humor |
| MSIX + native messaging unproven | Medium / Medium | Spike S5; fallback EXE/winget or Store build without companion |
| Cross-platform scope creep | Medium / Medium | Ports only after Windows v1.0; core portability costs are small now; Wayland degraded mode explicit |

### 11.2 Five assumptions to test first

| # | Assumption | Test | Keep / kill signal |
|---|---|---|---|
| A1 | Harsher roasts add durable behavior change beyond Gentle/Coach | After 2+ weeks on Coach, randomize boundary moments/2-week blocks between Coach vs Snarky/Savage among consenting adults | Keep Savage only if primary outcome improves ≥5 pp (or ≥10% relative overage) **and** guilt/annoyance doesn't rise >0.5 or retention fall; if only "fun", keep it cosmetic/opt-in |
| A2 | Context detection is accurate enough to trust | Log every suppression and nudge; sample one-tap "was this a good time?" | ≥95% good-time precision before L2–L4; if <1 in 20 flagged bad, fix first or ship manual "Meeting mode" only |
| A3 | The "what are you doing?" check-in is welcomed and works | Randomize third-open prompts on/off for 3 weeks | Keep if completion ≥60% and close-rate rises without annoyance >3.5/5; if <40%, make opt-in or simplify |
| A4 | People (incl. the builder) still use it at week 4 with low-touch defaults | Compare 2-min default vs guided setup; track D7 and D28; builder's own 4.5-week N-of-1 (3 days Quiet → 14-day Gentle/Coach vs 30% holdout → 14-day Coach vs Snarky at boundaries) | Favor the arm with higher D28 retention and lower false positives; if both <40–50% at week 4, cut scope and fix context before adding roasts |
| A5 | Curated templates are good enough; LLM not worth it | Later: templates vs local rephrase vs opt-in cloud, same triggers | Ship "Muse" only if ≥5 pp leave-rate or ≥0.5 helpfulness gain, zero safety violations, no creepy increase |

### 11.3 Validation plan (window-based, not calendar-gated; start ~week of 4 Jan 2027)

| Window | Goal | Actions / evidence | Gate |
|---|---|---|---|
| **Days 0–30** — discovery, demand test, build kickoff | Prove pain + message; de-risk tech | **Week 0:** spikes S1–S3; domains/handles; 10–15 interviews (6 devs, 5 students, 5 ADHD/ND, 3 gamers, 2 lapsed blocker users — adapt as needed). Landing page with 3 message variants (A tiny+MIT+configurable; B roast your distractions; C knows app+site, no screenshots) + 20–30 s concept demo; waitlist. Start slim-alpha core in parallel after first interviews | Continue only if ≥10/20 interviewees describe drift unprompted; ≥8/20 would install a free version today; **≥100 waitlist signups from ≥2 channels**; S1–S3 pass. Kill/pivot if no channel responds after 2 iterations |
| **Days 31–60** — slim alpha testing | Prove core loop feels good and changes behavior | Finish slim alpha; recruit 15–25 testers (interviewees + r/SideProject + Discord); weekly builds; unsigned installer + checksums; local activation/D1/D7 metrics (opt-in/asked); RAM/CPU; false-positive incidents; 15-min check-ins; start companion store submissions (unlisted/dev key) | Proceed to public beta if **≥8 of 20 testers use ≥3 days in week 2–3**, ≥60% create ≥2 rules, ≥50% report a nudge brought them back, budget met, false positives fixable. Pause if <5 of 20 still use after 2 weeks, most disable nudges within 48 h, extension attach <50%, or false positives are fundamental |
| **Days 61–90** — public beta "v0.2-lite" + launch | Repeatable acquisition + retention | Ship public beta: Snarky opt-in (18+) + 5-level UI, Slint dashboard/rules (if S4 done) or polished Win32, weekly report, CLI, game scan (if on track), Firefox if ready; `winget`; Store only if S5 passed. Launch **Show HN** (primary), Product Hunt 1–2 weeks later, allowed Reddit, 3–5 batch-recorded clips/week with channel kill metric. No paid tier | Proceed to v1.0 if ≥300 installs, ≥75 weekly active (≥3 days/week), ≥40% activation (install → rule in first session), D7 ≥25%, ≥10 genuine UGC/feedback pieces, no unresolved P0 privacy/safety issue. If not: keep beta, narrow to winning segment, or keep polishing core |
| **Guardrails** | — | No cloud/mobile/service/AI before Day-90 gate; no unqualified "zero network"; no revenue features; only post where you participate; publish one honest metric/week; decision log per feature | — |

### 11.4 Go/no-go to start building now (from 09 §8, adjusted for D3)

- **NO-GO** on the Rev 1 scope (Slint dashboard, WASAPI, hot reload, wizard, Snarky, 7–9 weeks).
- **GO** on the 6-week slim alpha **after** the week-0 gate: **S1** (bridge + extension ID), **S2** (SQLCipher+DPAPI on MSVC), **S3** (Win32 skeleton + footprint) pass; interviews and landing/waitlist in motion.
- **Kill/pivot signals:** <5 of 20 testers still using after 2 weeks; most disable nudges within 48 h; extension attach <50% among testers; false-positive complaints fundamental; no channel responds after two launch attempts.

---

## 12. Remaining decisions / notes for the builder

These are **not blockers** — defaults below apply unless changed:

1. **Strict enforcement scope at v1.0** — default: ship Normal/Stubborn free (typed challenge, cooldowns) using the extension's domain-echoed block decision; no service.
2. **Extension path at v0.2** — default: optional host permissions on the same companion only if blocking is chosen; otherwise keep two listings (monitoring companion + Overstay).
3. **macOS vs Linux order** — default: macOS then Linux after Windows v1.0 (ADR D6).
4. **Signing** — default: none; revisit if SmartScreen/Store friction measurably blocks adoption.
5. **Visual identity** — default: Hex-inspired calm dark + glossy black mascot; L4 animated card is the only animated surface; prototype in beta (S6).
6. **L4 bleeped copy** — a Savage addendum with bleeped profanity will be written before L4 ships; L0–L3 stay clean.
7. **Contribution process** — default: DCO, issue templates, `good first issue`, small PRs, CI gates; no CLA.

---

## 13. Engineering quality bar (ADR D4 — "no slop code, efficient and tested")

- **Pure core:** all rules, escalation, scheduling and state transitions live in `sot-core` with an injected clock/time source; no OS calls, no I/O, `#![forbid(unsafe_code)]`.
- **Tests are part of the feature:** unit tests + property tests for state machines, fuzz targets for every untrusted parser (TOML config, packs, imports, native-message frames), regression test for every bug. ≥90% line coverage on `sot-core`; parser fuzz corpus in CI.
- **CI gates:** `cargo fmt --check`, `clippy -D warnings`, `cargo test`, `cargo deny` (licences/advisories), `cargo audit`; companion: ESLint/Prettier, `tsc --noEmit`, Vitest coverage, Playwright e2e, `web-ext lint`; Actions pinned by SHA.
- **Footprint/perf budget enforced:** `--benchmark` soak harness measures private WS, CPU, handles, DB size, startup; release blocked on regression (§7 budget). SQLite queries indexed and bounded; hot path ~1 Hz.
- **`unsafe` discipline:** only in `sot-platform-windows` (later macOS/Linux), each block has a `// SAFETY:` proof; no `unwrap`/`expect` on runtime input; errors typed.
- **Dependencies:** minimal, maintained, licence-compatible; every addition justified in the PR; lockfiles committed; no duplicate/unused crates.
- **No dead code / TODOs shipped:** remove rather than comment out; TODOs tracked as issues. Every public function used; no speculative abstraction.
- **Docs-as-code:** README claims match tests/checks; ADRs for decisions; protocol/config schema versioned; changelog per release; migration tests for schema changes.
- **Security tests:** ACL/second-user test, egress check (no networking symbols in tracker), pipe spoofing tests, fuzz parser, key-loss path, uninstall cleanliness, 24 h soak.
- **Accessibility checks:** keyboard + Narrator/NVDA passes for cards/dashboard; reduced-motion fallback for L4; high-contrast legibility.
- **Small commits, reviewable PRs, green CI before merge; release checklist** (install, upgrade, uninstall, checksums, SmartScreen note, privacy diff).

---

## 14. Deliverables map

**Decisions (`docs/decisions/`)**
- `0001-product-decisions.md` — **locked decisions (D1–D6)** + engineering standards; wins over everything else.

**Research (`docs/research/`)**
- `00-synthesis.md` — this plan of record (Rev 3)
- `01-competitive-landscape.md` — 30+ tools, market pricing, user sentiment, white space, positioning, features not to build
- `02-windows-detection-footprint.md` — Win32 detection, browser URL options, games, idle, stack benchmarks, auto-start, reference architecture, spikes
- `03-security-privacy-antitamper.md` — threat model, data minimization, SQLCipher+DPAPI, extension/native-messaging security, anti-tamper limits, signing/updates design, compliance, P0 checklist
- `04-behavioral-nudges.md` — DSCT evidence, 15-nudge taxonomy, roast assessment, 0–4 ladder, triggers/caps, starter copy, measurement
- `05-product-ux-market.md` — segments, name check, layered config UX, MVP scoping, launch playbook, interview guide

**Design (`docs/design/`)**
- `06-overstay-integration-audit.md` — Overstay code audit, companion module/protocol, native-messaging manifests/registry, file-level change map, effort. *For v0.1 use the protocol/host ideas for a monitoring-only companion; dual-purpose extension decision deferred to v0.2.*
- `07-nudge-delivery-ux.md` — channel engineering (toast, no-activate card, tray, later Slint/full-screen/in-page), delivery state machine, timing, flyout/card spec, edge cases, test matrix
- `08-config-rule-engine.md` — full TOML v1 schema, matching/precedence, runtime state machine, SQLite DDL, explain/dry-run, presets, CLI, implementation notes. *Alpha implements the subset in §6.2.*
- `09-architecture-review.md` — pre-code red team: contradictions, schedule, security deltas, behavioral holes, business critique, M1–M10, scorecard, go/no-go
- `10-tone-guide-copy-library.md` — voice principles, guardrails/lint, 129 lines across L0–L4 + positive/recovery, UI microcopy, pack schema, rotation policy, localization, QA. *Alpha uses L0–L2 lines; Snarky/Savage + bleeped Profanity addendum from public beta.*
