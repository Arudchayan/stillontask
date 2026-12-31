# 09 — Adversarial Architecture Review of the StillOnTask Synthesis

**Date:** 31 December 2026
**Reviewer:** independent principal engineer + product critic (pre-code red team)
**Inputs:** `00-synthesis.md` (cited as *S§n*) read in full; reports `01`–`05` skimmed to verify claims; Overstay's `package.json`/`wxt.config.ts` inspected; Slint and FSL licences checked at source.

**Verdict:** **Conditional GO** for a cut, 6-week **v0.1 alpha**; **NO-GO** for the S§5.2 scope on the 7–9-week budget. The architecture is sound; the plan is ~2× over-scoped, has material internal contradictions, and carries three claim risks (extension permissions, "domains only", "zero network") that get expensive to unwind after launch.

---

## 1. Internal contradictions and bad resolutions

| # | Conflict (where) | Resolution |
|---|---|---|
| **C1 (a)** | **Extension least privilege vs absorbed Overstay + overlays.** S§0/§6/§8.5: only `storage`+`tabs`+`nativeMessaging`. S§2: absorb Overstay, "keep it standalone-useful" (needs `declarativeNetRequestWithHostAccess`+`<all_urls>`, per `wxt.config.ts`). S§7.1 promises "in-page card/overlay" and "block page"; S§5.3 adds blocking in v0.2. | With `tabs` the extension can observe the active tab and at most reactively `tabs.update` it to an extension-owned block page. It **cannot** inject in-page cards, block before render, or use DNR; and adding required permissions in an update disables it until each user re-approves (03 §3.1). v0.1 = monitoring-only companion; drop "standalone Overstay blocking" and "in-page overlay" promises. Later blocking = optional host permissions with an in-app prompt, or a second listing. |
| **C2 (b)** | **Slint licence "needs a check"** (S§4.5; 02 §5.2). | **Resolved: compatible.** Slint Royalty-free Desktop/Mobile/Web License 2.0 permits proprietary/FSL desktop apps, no royalty, no device cap, conditioned on attribution: `AboutSlint` in an About dialog reachable from the top-level menu, **or** the #MadeWithSlint badge on the public download page; no embedded use; no exposing Slint APIs. Version-specific: pin Slint, vendor its `LICENSES/`, re-check on upgrade. Fallback is **pure Win32/GDI**, not egui (~31 MiB GPU default breaks the 25 MiB dashboard budget, 02 §5.1). |
| **C3 (c)** | **7–9 dev-weeks for S§5.2** vs S§10.3's "≥15–20 hrs/week" and 05 §6.2's "double it at 15 hrs/week". | Bottom-up is **65–96 person-days** (13–19 full-time weeks; 5–7 months part-time). "Focused dev-week" silently switches between full- and part-time. Cut to the 6-week alpha (§2.2). |
| **C4 (d)** | **Auto-start default.** 01 §10.2 "on by default"; 02 §6.2 "default off or explicit opt-in"; S§4.12/§5.2 say only "toggle". | Unchecked-by-default, clearly worded opt-in in onboarding; one-click re-offer after the first real nudge. Silent logon monitoring is the textbook PUA pattern (03 §5.6). |
| **C5 (e)** | **Free/Pro split.** 01 §7.3: all tone presets free, Pro $9–19. 05 §3.3: two voices free, all packs + strict Pro; CLI/TOML must **not** be paywalled. S§9: free built-in voices; Pro = custom packs, CLI/local API, profiles, unlimited rules. | Free: engine, TOML, CLI, built-in voices through Snarky. Pro: **strict enforcement/blocking (Overstay's typed challenge), profiles/date modes, reports/share cards, themed + custom packs/sounds, priority support**. Unlimited rules stay free. Validate before building licence keys. |
| **C6 (f)** | **"Zero network"** test (S§5.2) and landing proof (S§9) vs updater (S§6), `auto_update=true` default (03 §2.7), Store/extension auto-updates. | v0.1 ships **no updater**; update = manual link. Claim: "tracker contains no networking code; no telemetry; usage data never leaves your device." Drop unqualified "zero network" once any updater or Store build ships. |
| **C7 (g)** | **Seven days Quiet by default** (S§7.1; 04 §7.1) vs "first real nudge in first session", first-win demo, activation gate "rule in first session", TikTok roast promise (S§5.2, §10.3, 05 §6.3/§9). | Default: short watch-only preview (10 min or until first rule saved) then **Gentle**. Seven-day Quiet is an onboarding *option*. The demo is an explicit preview in the chosen voice. |
| **C8 (h)** | **"Domains only"** (S§0, §8.1) vs "exact site", precedence `content/channel > path > domain/group`, Shorts, block page (S§5.1, §5.3, §6, §7.1). Also S§5.4 puts config (domains, groups) in `%APPDATA%` (Roaming) while 03 §2.4 says never Roaming. | Two tiers. **Tier 0 (v0.1):** registrable domain, app ID, seconds; extension reduces URL→domain; config in `%LOCALAPPDATA%\StillOnTask\config.toml`, documented as plaintext. **Tier 1 (v0.2+, opt-in):** extension extracts allowlisted path/channel keys (`/shorts`, `yt:channel:…`); raw URL/query never leaves the browser; keys are rule identifiers only, never in analytics/exports by default. Say "base domain", not "exact website". |
| **C9 (i,k)** | **No UIA** (S§4.6) vs "exact site in any browser" (01 §7.1) and 05 §8.1's title/host-heuristic fallback. | Unsupported browsers, extra profiles, or a disabled extension mean **no site limits fire**. Position: "site tracking in Chrome and Edge where the companion is installed in that profile, non-incognito; other browsers are tracked as apps." Add app-level browser budgets and a visible "Site tracking: inactive". |
| **C10 (j)** | **Games.** S§4.7 tracks them as apps in v0.1; S§0/§5.2 omit them; S§5.3 defers game/launcher detection to v0.2; positioning says "app, site, and game". | v0.1 has no game feature; a game is just a foreground exe. Add a 0.5-day Steam/Epic folder scan only if games anchor the launch story; otherwise market games at v0.2. Run one anti-cheat smoke test anyway (02 §9). |
| **C11** | **WASAPI audio in v0.1** (S§5.1, §5.2, §6) vs 03 §5.1/§5.6/§7.2 ("no audio" in tray; use extension `audible`) and 02 §9 (passive watching is P0-uncertain). | v0.1: idle + `tab.audible` + fullscreen only, as a weak separate "watching" bucket; no OS audio sessions. WASAPI becomes a v0.2 spike (2-hour lecture test). |
| **C12 (l)** | **Under-18 = L0–L2 only** (S§7.2/§7.4; 04 G1) with self-declared 18+. | Unenforceable. Reword: "L0–L2 are written to be safe for all ages; L3/L4 need self-declared 18+ confirmation and store age ratings; age cannot be verified." Make accidental minor exposure non-catastrophic: no sexual, substance, self-harm or body content; no free text in v1; decide profanity before copy. |
| **C13** | **"Owner-SID check"** (S§8.5) and same-exe host vs 03 §3.2/§7.2's dedicated `stillontask-nm.exe`. | Sender reversed: the host verifies the *server's* SID; the server verifies client PID/image/session. Same-exe host puts the full parser/DB binary in the browser-launched process: ship a separate tiny host, or document the risk, keep `--native-host` a first-branch mode that never opens DB/config, and fuzz its parser. |

---

## 2. Feasibility and schedule

### 2.1 Bottom-up estimate of S§5.2 as written

| Workstream | Days |
|---|---|
| Win32 core: window/loop, tray, single instance, HKCU Run, WinEvent hook + watchdog, process identity, UWP child, virtual desktop, QUNS, WTS/power/idle, explorer restart | 9–13 |
| Activity engine + storage: resolver, idle gates, monotonic clock, buckets, day reset, lock/suspend; SQLCipher build/link, DPAPI, WAL, batching, rollups, retention, export/import, delete-all | 9–13 |
| Config + rules: TOML schema/validation, hot reload, precedence, budgets, schedules, groups, explain | 6–9 |
| Nudge engine + delivery: triggers, caps, rotation, snooze, passes, safe word, quiet hours; toasts (AUMID shortcut, COM activator, actions), no-activate overlay (DPI/multi-monitor), tray states | 11–16 |
| Bridge + extension: `--native-host`, framing/schema, pipe checks, registry, reconnect, version hello; fork Overstay → monitoring build, worker keepalive, multi-profile, Chrome/Edge, IDs | 9–14 |
| Slint UI + onboarding: flyout, mini dashboard (today, contexts, hourly timeline, progress, give-ins, light/dark); presets, live preview, voice picker, first-win demo | 12–18 |
| Installer/signing/release + QA: NSIS per-user, uninstall cleanup, cert, SmartScreen/Defender/VT, clean-VM matrix; soak, accessibility, egress + ACL tests, privacy docs | 9–13 |
| **Total** | **65–96 days = 13–19 full-time weeks** (5–7 months at 15–20 h/wk) |

Blow-out risks: `windows-rs` unsafe/COM friction, toy UI widgets, SQLCipher on MSVC, COM toast activation, mixed-DPI overlays.

### 2.2 Six-week slim alpha (28–32 days)

**Cut to v0.1.1/v0.2:** Slint entirely (**pure Win32** tray + simple Today list window, no chart, no light/dark); WASAPI; TOML hot reload (menu "Reload config"); onboarding wizard (3-field first-run dialog + "Nudge me now"); Snarky pack; encrypted export (plain JSON with explicit warning); Firefox; store listings (unlisted listings or dev-key ZIP); auto-update; COM toast activator (generic toast, no click); emergency pass (Stop for today + snooze cover it).

| Week | Deliverable | Exit check |
|---|---|---|
| 0 (3 d) | Spikes S1–S3 (§2.3); cert application, domains, interviews start | S1–S3 pass or scope re-planned |
| 1 | Win32 core, tray, auto-start opt-in; 20-app matrix | >95% correct; ≤12 MiB tray-only; CPU ≤0.05% |
| 2 | SQLCipher+DPAPI store, rollups, retention, delete-all, export; Win32 Today window | No plaintext domains in DB/‑wal/‑shm; key-loss reset path |
| 3 | TOML rules, precedence, budgets, schedules, groups, state machine, Reload config | "30 min of X/day" round-trips; tests green |
| 4 | Gentle/Coach packs; generic toast + no-activate card (3 actions); deferral queue; tray states | Never foregrounds; passes fullscreen video + PowerPoint tests |
| 5 | Companion (WXT, `tldts`), `--native-host`, pipe, registry, reconnect; Chrome + Edge, 2 profiles each | ≥99.9% within 250 ms; stale → browser app; zero orphan hosts |
| 6 | First-run, signed NSIS, uninstall cleanup, 24 h soak, Defender/VT, clean-VM test, 10–20 testers | Installer ≤10 MiB; no admin; uninstall leaves nothing |

### 2.3 Prototype-first spikes (ranked)

| Rank | Spike | Time box | Pass / kill |
|---|---|---|---|
| 1 | **S1 Bridge + extension ID strategy**: WXT ↔ `--native-host` ↔ pipe ↔ tracker, Chrome + Edge; unlisted listing vs pinned dev `key`; reconnect | 2–3 d | 500 tab switches ≥99.9% <250 ms; reconnect ≤5 s; host exits on port close; ID path independent of store review. If IDs need review, submit unlisted listings immediately |
| 2 | **S2 SQLCipher + DPAPI on MSVC**: bundled-sqlcipher build, wrap/unwrap, WAL, key loss, ACL | 2–3 d | `strings` on DB/‑wal/‑shm shows no domains; exe delta ≤1.5 MiB; open <50 ms; missing key → reset flow. If the build fights MSVC, switch to AEAD record store (03 §2.4) at once |
| 3 | **S3 Win32 skeleton + 24 h soak**: hook, poll, UWP, idle, QUNS, WTS, tray, HKCU Run | 2 d + soak | PWS ≤12 MiB, CPU ≤0.05% core, ready ≤250 ms, no handle growth, survives lock/suspend/explorer restart |
| 4 | **S4 Nudge surfaces**: toast with/without COM activator, no-activate overlay on mixed-DPI dual monitors, DND/fullscreen deferral | 2 d | Overlay never becomes foreground; actions work; deferred nudges deliver. A `WS_EX_NOACTIVATE` window is click-only: keyboard access must come from toast/Action Center, tray, or a `RegisterHotKey` pause, not the overlay |
| 5 | **S5 MSIX + native messaging + StartupTask** (v0.2 Store gate) | 2 d | Packaged build launches host and auto-starts; if not, drop Store MSIX from v0.2 and ship EXE/winget |

---

## 3. Security and privacy weaknesses missed or under-specified

| Issue | Severity | Fix |
|---|---|---|
| **Plaintext config in Roaming `%APPDATA%`** reveals tracked domains/groups; contradicts 03 §2.4/§2.7 | **High** (claims) | `%LOCALAPPDATA%\StillOnTask\config.toml`; state in the privacy policy that config is editable plaintext listing tracked sites |
| **Toast leakage**: Action Center retains text; Phone Link can mirror notifications; lock screen shows them. S§5.2 wants toast roast copy with `{site}`; S§8.1 says generic | **High** | Generic toast by default ("A limit is almost up"); site names/roast copy only in the no-activate card, or explicit `notify_show_target_name` opt-in; test lock screen and Phone Link |
| **Extension↔app version skew and ID churn**: store extension updates asynchronously; permission increases disable it; unpacked IDs differ per machine; Chrome ≠ Edge IDs | **High** (reliability) | Version handshake, N-1 compatibility, feature flags; extension stays standalone-safe when app is absent/old; freeze host name + IDs; unlisted listings early or pinned `key`; cross-version CI tests |
| **Pipe/host spoofing**: same-user process pre-creates the pipe (`FIRST_PIPE_INSTANCE` DoS) or launches `--native-host` with a valid-looking origin (argv is not auth) to inject forged domains | **Medium** | Fail closed on first-instance violation → "site tracking unavailable", never retry without the flag; host verifies server PID → image path + publisher/signature + session; server verifies client PID/image/session; never return usage/history/limits over the pipe; rate-cap per domain and cap credited seconds at real elapsed foreground-browser time. Drop the S§6 "give me current tab" app→extension request (breaks receive-only) or whitelist it as stateless |
| **Signing/AV/SAC on the critical path**: unsigned alpha blocked on SAC machines; OV lead time; "foreground monitor + HKCU Run + pipe + native messaging + DPAPI + SQLCipher" resembles infostealer heuristics | **High** (adoption) | Cert application week 0; signed alpha; pre-submit to Microsoft/Defender and VirusTotal; no packers; publish the API list; budget "unknown publisher" warnings for weeks |
| **DPAPI key loss and in-memory key**: admin password reset or corrupted profile loses history; key sits in memory, crash dumps, pagefile | **Low–Med** | `zeroize` on drop, `VirtualLock` best-effort, no copies, `panic="abort"` + panic hook logging only a code; explicit "history unreadable → reset" flow; document password-reset loss |
| **Custom pack parsing** (v1): bidi/zero-width controls, homoglyphs, links, handles | **Medium** (v1) | Character allowlist, reject U+202A–202E, U+200B–200F, U+2066–2069, 280-char cap, no links/@handles/emails |
| **MSIX/Store + native messaging unproven**: HKCU writes virtualized unless `desktop6:RegistryWriteVirtualization` is disabled; host path under `WindowsApps` is versioned | **Medium** (v0.2) | Spike S5 before promising Store; fallback = Store build without companion, or stay EXE/winget |


---

## 4. Behavioral and ethical holes

- **Roasts under guardrails.** Behavior-directed lines can still read as contempt to RSD-prone or depressed users. Add one-click **"this went too far"**: drops tone to Coach for 7 days, disables that line/pack, logs locally. Never make the user argue with the app.
- **Custom packs (v1) are the biggest hole.** A pack from a partner or boss is a harassment vector; local lint cannot judge context. **Unsigned packs limited to L1–L2; L3–Savage text only from signed first-party/verified packs.** No "roast a friend", no free-text prompts in v1.
- **Escalation drift.** 04 §4.6 escalates at "15+ min overage" while the user is *continuously* working — nagging a busy person, not catching a loop. **Escalate only on re-entry after a boundary** (reopen after limit/snooze); continuous overage gets one base-tone notice, then silence until they leave.
- **Notification fatigue.** Global 6/day is too high for a Gentle default: L1 default max **3/day**, one per target boundary; fast dismissals (<400 ms) auto-back off.
- **Mercy discoverability.** "Pause roasts"/"Stop for today" in every card, tray menu, and on a `RegisterHotKey`; never turn mercy into a joke.
- **Age/profanity.** Self-declared 18+ only; L0–L2 minor-safe; decide profanity (recommend none or bleeped-only at L4) and mature-humor store ratings before Savage copy exists. TikTok skews under-18: keep Savage out of top-of-funnel clips.
- **Sticky to week 4?** Gentle/Coach alone probably not. DSCT effects fade; 73% of HabitLab heavy users drifted to "no intervention"; 32–61% are gone by day 7. Stickiness = boundary friction + goal tie-in + restart-after-lapse. v0.1's only limit surface is a dismissible card, so expect fade by week 3 unless the third-open check-in and "Back to it" ship on day one. Watch D28, not D7.
- **Defaults for the solo builder.** Seven silent days is good research design, bad product default, slow self-testing. 30/45/60 min are fine user placeholders; set your own limits at ~70% of your measured baseline.
- **Cheapest N-of-1 test** ($0, ~4.5 weeks): 3 days Quiet on your real machine → 14-day micro-randomized trial on X and YouTube, each eligible boundary moment 70% Gentle/Coach vs 30% hold (~70–100 events); primary outcome overage minutes or leave-within-60 s; pre-register 04 §6.3's rule → 14-day Coach vs Snarky at boundary moments only when you consent; weekly 4-item annoyance/guilt/helpfulness/autonomy survey. Trigger-level randomization blunts expectancy bias; keep a 10% holdout. No Savage on yourself in a low week. Missing evidence: no roast RCT, no desktop nudge trial, no Windows retention data, no validation of caps. Pre-build, run a Wizard-of-Oz cadence trial (Overstay + scheduled test cards).


---

## 5. Product, market, business critique

- **"Roast demand is validated" (S§0) overclaims.** Phone roast apps validate attention; S§10.1 rates novelty churn High/High and 01 §11.7 calls the evidence indirect. Reword: "attention validated; desktop retention and WTP unknown."
- **$29 Pro vs free.** Halt is $29 one-time *with* blocking sites/apps/games/locks; Still, Focuser, FocusFlow, Focus Blocker, StayFree are free. "Packs + analytics + custom rules" is thin, and paywalling unlimited rules/CLI will be resented by the builder beachhead. Pro becomes credible only with **strict enforcement + blocking/typed unlock** (Overstay's actual functions) plus profiles, reports, packs. Until then: free/name-your-price alpha; pre-orders before licence infrastructure.
- **"Absorb Overstay" is right for code and brand hygiene, wrong as a v0.1 feature commitment.** With 1 star there is no installed base to preserve; "standalone-useful" costs host permissions, review scrutiny, and dual-mode QA. Reuse `tldts`, WXT build, store docs, block-page code; skip dual-mode in v0.1. Decide at v0.2: optional permissions on one listing, or a separate "Overstay" listing.
- **FSL-1.1-MIT on Windows desktop** is workable, but anti-clone value is mostly social: source-available code is forkable and local Pro checks are patchable. It costs OSI-open-source positioning on HN/r/software (05 §7.6). Acceptable if Pro is the enforcement/packs layer; don't market FSL as clone protection; use a CLA (not just DCO) if accepting contributions and selling Pro.
- **Name.** "StillOnTask" is descriptive (weak mark); StayOnTask (same check-in concept since 2010) and StillOnIt (tray tracker, "Still on the same task?") are close in the same context. Free domains ≠ clearance. Overstay is arguably more distinctive; run a knockout search on both in week 1, buy no logos before counsel, keep the fallback.
- **TikTok-led GTM is unrealistic as written.** 2–3 raw videos/day for 30 days + building + Show HN/PH/Reddit/support = two jobs. Wakey's 25M views is a mass-teen consumer alarm; StillOnTask needs Windows + SmartScreen + an extension, and the audience skews under 18. Do 3–5 batch-recorded clips/week from alpha day 1, with a channel kill metric (profile click → install → extension connected). HN/build-in-public stay primary.
- **What kills it in 6 months:** site tracking silently absent for a user's browser/profile; a false-positive nudge in a call/fullscreen; TikTok installs with no week-3 use; v0.1 taking 14+ weeks; SmartScreen/AV abandonment; a free clone adding "roast mode" in a week. **Leading indicators:** extension attach rate, activation (rule in first session), D7/**D28** return, "Back to it" rate, fast-dismissal share, false positives per 100 nudges, download→install conversion, pre-orders, channel-level activation (not views), burndown vs gate.

---

## 6. Top 10 amendments

| # | Priority | Amendment | Rationale | Touches |
|---|---|---|---|---|
| M1 | **Must** | Replace the 7–9-week v0.1 with the 6-week slim alpha (§2.2); re-baseline v1.0 at 24–30 weeks; move Slint, WASAPI, hot reload, onboarding wizard, Snarky, auto-update, encrypted export, Firefox, store listings out of v0.1 | Real scope is 65–96 days; 6 weeks preserves momentum and the Day-90 gate | S§0, §5.2, §5.3, §6, §10.3 |
| M2 | **Must** | One companion, monitoring-only (`storage`+`tabs`+`nativeMessaging`) in v0.1; drop "standalone Overstay limits" and "in-page overlay/block" promises until the permissions plan is explicit; define ID strategy and version handshake/N-1 compat | Permission increases disable extensions; IDs gate alpha installs | S§0, §2, §4.6, §5.2–5.3, §6, §7.1, §8.5 |
| M3 | **Must** | Data truth: config in `%LOCALAPPDATA%`; v0.1 Tier-0 only; extension does reduction; Tier-1 keys later as rule identifiers; rewrite "exact site"/"domains only" copy; generic toast, rich copy only in the card | Roaming plaintext config and URL/path promises contradict the privacy spine | S§0, §5.4, §6, §7.3, §8.1, §8.6 |
| M4 | **Must** | Defaults: auto-start explicit opt-in; Gentle after a short watch-only preview with 7-day Quiet optional; demo in chosen voice; under-18 = self-declared 18+, L0–L2 minor-safe, store ratings | Least surprise/PUA rules vs magic; enforceability | S§4.12, §5.2, §7.1–7.4, §8 |
| M5 | **Must** | Free/Pro: engine, TOML, CLI, built-in voices free; Pro = strict enforcement/blocking + profiles + reports/share cards + themed/custom packs + priority support; decide Snarky/Savage placement before Day 90 | Makes $29 credible against Halt/free tools; protects config-as-code identity | S§0, §4.10, §9, §11 |
| M6 | **Must** | Security deltas (§3): fail-closed pipe, both-side PID/path/session checks, receive-only host, rate/sanity caps; zeroize/hook/key-loss tests; signing week 0 and signed alpha; record same-exe vs dedicated host; reparse-point checks | Closes spoofing/DoS and claim risk; signing blocks alpha and SAC users | S§6, §8, §9 |
| M7 | **Must** | Record Slint royalty-free 2.0 resolution (AboutSlint or landing-page badge, pin version, vendor licence); fallback pure Win32, not egui; adopt Slint only after S4 passes | Removes the licence blocker | S§0, §4.5, §5.2 |
| M8 | **Should** | Claims matrix by build/channel; v0.1 has no updater; manual update link; no unqualified "zero network" once updater/Store ships | Prevents self-inflicted trust collapse | S§5.2, §8.3, §9 |
| M9 | **Should** | Behavioral hardening: escalate only on re-entry; unsigned packs L1–L2 only; Unicode/format filter; "too far" drops tone 7 days; L1 cap 3/day; 3-day baseline + 14-day MRT; decide profanity | Fixes nagging drift, pack abuse, slow self-test | S§7.1–7.4, §10.2 |
| M10 | **Should** | Week-1 knockout + counsel on StillOnTask vs Overstay before brand spend; TikTok 3–5 clips/week with channel kill metric; reword "roast demand validated" | Trademark and channel realism | S§0, §2, §4.2, §9, §10.3 |

*Nice to have:* "why no nudge?" explainer (v0.1.1); `sot rules test`/dry-run (v0.2); copy-to-clipboard redacted diagnostics.

---

## 7. Scorecard

| Dimension | Confidence | One-paragraph judgement |
|---|---|---|
| **Technical feasibility of the 7–9-week budget** | **Low** | 65–96 person-days by bottom-up estimate (13–19 full-time weeks); the plan mixes full-time and 15–20 h/week assumptions. The architecture is feasible (02 §5–8); the calendar fails. A 6-week slim alpha is Medium-confidence feasible if S1–S3 pass in week 0. |
| **Detection accuracy in the wild** | **Medium** (apps) / **Low–Medium** (sites as marketed) | Foreground app, UWP, idle, lock/suspend techniques are proven; >95% on 20 common apps is plausible, with degraded cases for elevated/protected/anti-cheat windows. Site coverage depends on extension install per browser *and per profile*, non-incognito, Chrome/Edge only in v0.1; "any browser" is untrue. Passive watching is hard and deferred. |
| **Security claims** | **Medium** (design High, claims Medium) | The threat model, SQLCipher+DPAPI, no-network tracker and "friction, not security" stance beat most competitors (03). Confidence drops that a 6-week build executes the full P0 list *and* keeps "domains only / zero network" true once toasts, path rules, updater and Store arrive. C1/C6/C8 are the breaks to watch. |
| **Behavioral efficacy** | **Low** | DSCT effects are small-to-medium and fade (04 §1); no trial supports roasts. Gentle/Coach + timely interrupt + easy exit is the best-supported core, but a dismissible card alone is unlikely to hold week-4 retention. Medium confidence it matches typical DSCT outcomes; low that "roast" adds durable change. |
| **Willingness to pay** | **Low–Medium** | One-time pricing fits (Cold Turkey $45, Halt $29) and subscription fatigue is real, but free baselines reset expectations and the synthesis's Pro list is not yet worth $29; the Days 0–30 pre-order test is decisive. |
| **Name / trademark safety** | **Low** | Descriptive wordmark, one vowel from StayOnTask (same check-in concept), near-identical to StillOnIt ("Still on the same task?"), OnTask, Still. Free `.com` is not clearance. Counsel + fallback (Overstay) before brand spend. |
| **90-day plan realism** | **Low** | 4 Jan → 3 Apr is 13 weeks; the plan asks for interviews + pre-orders (Days 0–30), a 7–9-week v0.1 by Day 60, and a v0.2 *with* game detection, visual builder, weekly report, CLI, Firefox, MSIX Store, winget, plus 300 installs/75 WAU/15 paying customers by Day 90 — the synthesis's own 12–16-week v0.1+v0.2 estimate does not fit. With the 6-week slim alpha and one launch channel, it is aggressive but possible. |

---

## 8. Go / no-go

- **NO-GO** on starting S§5.2 as written (Slint dashboard, WASAPI, hot reload, onboarding wizard, Snarky, 7–9 weeks).
- **GO** on a 6-week slim alpha **after** the week-0 gate: S1 (bridge + IDs), S2 (SQLCipher+DPAPI), S3 (Win32 skeleton + footprint) pass; cert application, name knockout, and 10–15 interviews/pre-order page are in motion.
- **Kill/pivot signals** (S§10.2, measured on the slim alpha): <5 of 20 testers still using after 2 weeks; most disable nudges within 48 h; extension attach <50% among testers; false-positive complaints fundamental; <15 founder pre-orders by Day 30.
