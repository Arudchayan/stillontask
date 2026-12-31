# 01 · Competitive Landscape & Prior Art — StillOnTask

**Prepared:** 31 December 2026  
**For:** Arudchayan / StillOnTask (`E:\Repos\StillOnTask`)  
**Scope:** Desktop focus/blockers, automatic time trackers, browser extensions, mobile digital wellbeing, novelty/roast/accountability tools. Overstay (`E:\Repos\FocusTime`) is treated as the existing first-party asset.

> **Method and confidence.** Desk research done on 31 Dec 2026 from vendor pricing/feature pages, app-store listings, independent review aggregators, quoted Reddit/Hacker News excerpts, and peer-reviewed HCI literature. Prices are USD unless noted, exclude tax, and change often; they were re-checked where possible on 31 Dec 2026 and otherwise carry the date of the source. Many "best alternatives" pages in this category are content marketing written by competitors (Hugo, FocusMe, DigitalZen, StayFree, TimeWell, Gaming Reset, Unscroll and others); they are used for leads and flagged as competitor/vendor sources, not treated as neutral. Reddit quotes mostly come through aggregators that reproduce verbatim excerpts (trustmebro.reviews, Tooltivity, Chrome-Stats); they are useful signals, not a representative sample.

---

## 1. Executive summary

1. **The market has two mature poles and a gap between them.** Hard blockers (Cold Turkey, FocusMe, Freedom, Opal) really stop people, but they are brittle, admin-heavy, and increasingly subscription-priced. Automatic trackers (RescueTime, ActivityWatch, ManicTime, Timing, Rize) show where time went but rarely intervene in the moment; RescueTime's Focus Sessions are a paid, cloud-based partial exception.
2. **Plain tracking and app limits are being commoditized on Windows right now.** TimeWell (local, one-time $5.90–$12.98), StayFree (free, Sensor Tower), DigitalZen ($3/mo), Gaming Reset, and a long tail of Microsoft Store "screen time" apps already track or limit apps and games. "We track your apps and block them" is no longer a differentiated pitch.
3. **No mainstream tool unifies app + exact website + game + idle in one tiny, local, admin-free monitor with per-context budgets.** StayFree comes closest functionally (apps, games, sites via extension, free) but needs an optional account for sync, stops counting after 60 seconds without input, and belongs to Sensor Tower. TimeWell tracks sites without an extension but has no game-specific model and no personality. Cold Turkey's allowance timer only counts while the mouse has moved in the last three minutes, so controller play barely counts.
4. **Games are the clearest coverage hole for adults.** Microsoft Family Safety and Steam Families only limit child accounts; adults can opt out of Family Safety settings. Cold Turkey's allowance logic under-counts controller play. Gaming Reset is a real game-only entrant for adults (Steam/Epic/Riot/Battle.net, no admin, no injection) but needs an account, sends daily totals to its cloud, covers only games, and charges $5 per extra hour and $8 per confirmed tray exit.
5. **"Roast" nudges are effectively unclaimed on desktop.** The only desktop entrants found are novelty apps: Faahh ($5 one-time idle soundboard with desk-slap detection), Petto (a Gemini-powered AI pet), a Microsoft Store listing called Sharminda, and a few zero-star GitHub experiments. Meanwhile phone "toxic coach" apps (Toxic Coach, FURY, Kickmyass, HARSH, ZeroExcuses) are a visible, fast-growing category with explicit intensity ladders and "mercy mode". Nobody has paired context-aware roasting with real attention tracking on Windows.
6. **Humor and shame are powerful but easy to get wrong.** Research shows static interventions lose effectiveness as users habituate (73% of HabitLab users had slid to "no intervention" by their 200th visit); scolding notifications can provoke avoidance; aggressive humor that violates expectations lowers trust and usage intent; guilt-tripping and passive-aggressive "social" notifications are perceived as manipulative. Graded, opt-in, behavior-directed, rotatable roasts with a mercy switch are the defensible design.
7. **Privacy is a live wedge.** RescueTime's cloud model drew sustained Hacker News backlash ("the single most invasive spy tool you could possibly install"); FocusMe syncs plans and daily usage totals by default when signed in; StayFocusd and StayFree are Sensor Tower companies; even ActivityWatch runs an open local server with an unencrypted database. Cold Turkey, TimeWell and Overstay show local-only is credible and valued — but no longer unique, so the bar is "local + signed + tiny + no admin".
8. **Users reward one-time pricing and punish subscription and billing friction.** Cold Turkey's $45 lifetime Pro is routinely praised; TimeWell and DigitalZen sell lifetime access for under $120; Jomo, one sec and Freedom sell ~$99.50–$99.99 lifetime unlocks. Opal's $99.99/yr and Freedom's trials/billing are the largest complaint themes in their reviews. StillOnTask should be free or cheap one-time, never subscription-gated for core enforcement.
9. **"Works for a week, then I ignore it" is structural, not a bug.** one sec's long-term data shows users take breaks and rebound; blocker users describe crossing their own limits when willpower drops. Countermeasures with evidence are friction with an easy exit, rotating/refreshing interventions, periodic reconfiguration prompts, and visible commitment. Overstay's escalating typed-sentence unlock and "times you gave in" counter are already in this spirit; StillOnTask can extend them system-wide.
10. **Recommended position.** *"Overstay's tiny, private, system-wide Windows sibling: it sees the app, the exact site, and the game, enforces absurdly configurable rules, and nudges you back with a personality you choose — from a raised eyebrow to emotional damage."* Win on cross-context awareness, graded personality, config depth with sane defaults, local-first trust, and Overstay synergy; do not win on cloud, mobile, AI chat, or sledgehammer lockouts.

---

## 2. Market map

### 2.1 The five categories

| Category | Job to be done | Representative tools | Typical price (checked Dec 2026) | Where it falls short for StillOnTask's user |
|---|---|---|---|---|
| **A. Desktop focus & blockers** | Stop me from doing X for a while | Cold Turkey Blocker / Micromanager, FocusMe, Freedom, Opal (Mac only), Session (Mac), SelfControl (Mac), DigitalZen, Gaming Reset (games only) | $0–$17.95/mo; lifetime $45–$449; many subscriptions | Hard to configure well, brittle, admin-heavy, subscription fatigue, little personality, blind spots (sites vs apps vs games) |
| **B. Automatic time trackers** | Tell me where my time went | RescueTime, ActivityWatch, ManicTime, Timing, Rize, Toggl Track, Clockify, TimeWell, StayFree | Free tiers; $7–$29/mo; $87 one-time; $5.90–$12.98 one-time | Passive; diagnosis without treatment; cloud privacy; heavy (Timing ~250 MB); no in-the-moment nudges |
| **C. Browser extensions** | Control sites in this browser | Overstay, LeechBlock NG, StayFocusd, BlockSite, one sec (extension), Respite/Stillwood, Unhook | Free; freemium $3.99–$14.99/mo | One browser only; circumvented by another browser or app; blind to desktop apps and games |
| **D. Mobile digital wellbeing** | Pause, limit or block apps/sites on my phone | one sec, Opal, Jomo, ScreenZen, Brick, Unpluq, Forest, AppBlock | Free tiers; $19.99–$99.99/yr; lifetime $99.99–$399.99; Brick $59 | Ideas transfer (friction, NFC, strict mode, waits), but none run on Windows |
| **E. Novelty, roast & accountability** | Make me feel something so I act | Carrot Weather, Duolingo, Beeminder, stickK, Focusmate, Toxic Coach, FURY, Kickmyass, HARSH, Faahh, Petto | Free; $3.99/wk–$59.90/yr; $8/mo; financial stakes | Entertaining but not context-aware; money stakes are niche; desktop entrants are toys |

### 2.2 What changed in 2025–2026

- **Consolidation of free tools under Sensor Tower.** StayFocusd is now published by Sensor Tower and StayFree by "ST Pulse, a Sensor Tower company"; StayFree claims "more than 30 million people" across platforms and is free on the Windows Microsoft Store (4.7 rating, 10,000+ users) ([StayFocusd listing](https://chromewebstore.google.com/detail/stayfocusd-%E2%80%93-website-bloc/laankejkbhbdhmipfmgcngdelahlfoji), [StayFree Windows](https://stayfreeapps.com/windows), [StayFree llms.txt](https://stayfreeapps.com/llms.txt)). This makes "independent, local-only" a stronger story for privacy-sensitive users.
- **A local-first Windows screen-time wave.** TimeWell, Scolect, Soft Halo, "Screen Time", "Screen Time – Digital Wellbeing", Raw Time, and older players such as ActivityWatch and ManicTime all compete for "where did my day go?" on Windows. Several are one-time purchase or free; a few are explicitly local-only ([TimeWell](https://timewell.in/), [Soft Halo](https://softhalo.app/windows), [Scolect](https://apps.microsoft.com/detail/9phbzxnpvhsq)).
- **Subscriptions are pushed and pushed back on.** FocusMe ($17.95/mo, $449 lifetime), Freedom ($8.99/mo, $99.50–$199 lifetime), Opal ($19.99/mo, $99.99/yr, $399.99 lifetime), Rize ($12.99–$28.99/mo), Timing ($11–$20/mo). At the same time Cold Turkey ($45 once), TimeWell, DigitalZen ($119 lifetime) and phone apps with lifetime unlocks (one sec $99.99, Jomo $99.99) market "no subscription" aggressively ([FocusMe pricing](https://focusme.com/pricing/), [Freedom pricing](https://freedom.to/premium/), [Opal pricing](https://opalapp.com/pricing), [Rize pricing](https://rize.io/pricing)).
- **AI arrives in trackers and roasts.** Rize meters "AI credits", ManicTime sells an AI tier, Timing offers AI summaries and MCP, FocusMe has an optional cloud "Coach", Petto uses Gemini, and TouchGrass Duck uses local Ollama. Most of this is cloud-dependent and metered — an opening for a local, predictable alternative ([Rize docs](https://docs.rize.io/account-management/plans-and-billing), [ManicTime pricing](https://manictime.com/pricing/), [FocusMe Coach docs](https://docs.focusme.com/concepts/coach), [Petto](https://pettoai.netlify.app/)).
- **Phone "toxic motivation" goes mainstream.** Toxic Coach, FURY, Kickmyass, HARSH and ZeroExcuses sell roast alarms and habit shaming with intensity tiers ("Mild, Spicy, Savage, Uncensored"; "Mercy mode"). Desktop equivalents are still toy-grade ([Toxic Coach](https://toxiccoach.com/), [FURY](https://www.motivationfury.com/), [Kickmyass](https://kickmyass.io/), [HARSH](https://harshapp.com/)).
- **Hard blockers remain hard to dislodge.** Cold Turkey still owns "unbypassable for one payment" and FocusMe owns "strictest across platforms"; their weaknesses (admin rights, bugs, Mac issues, weak per-context awareness) are stable.

### 2.3 Where Overstay sits today

Overstay (`E:\Repos\FocusTime`, v0.2.1, MIT) is a WXT/TypeScript/Preact/Chart.js browser extension for Chrome, Edge, Brave (MV3) and Firefox 140+. Its Chromium MV3 build measures **771.8 KB across 31 files** (Firefox MV3 771.5 KB, measured locally in `.output`). It tracks active time per base domain (tab active + window focused + not idle, 60 s default), groups sites (e.g. "Twitter" = `twitter.com` + `x.com`), sets daily limits per site/group with weekday filters, warns at 80% and with five minutes left, redirects to a block page with a paste-proof exact-typing unlock whose sentence grows with each override, offers strict mode, a configurable day reset, 365-day retention (configurable), JSON/CSV export and import, and makes **no network requests**; it stores only seconds per domain per hour and never stores URLs, paths, titles, or history. Store listings are "coming soon" (`E:\Repos\FocusTime\README.md`, `E:\Repos\FocusTime\PRIVACY.md`; [GitHub](https://github.com/Arudchayan/overstay)).

What Overstay does not do, and StillOnTask can: see desktop apps and games; see sites when the extension is absent (another browser, a PWA, the YouTube app); distinguish video/audio-backed attention; apply per-path rules (on the roadmap); nudge in the moment with any personality; adapt to habituation; and manage system-wide budgets.

---

## 3. Competitor profiles

Each profile covers platforms, verified pricing (checked December 2026), detection, interventions, configuration depth, privacy posture, auto-start/footprint where data exists, and what it means for StillOnTask.

### A. Desktop focus & blockers

#### A1. Cold Turkey Blocker (+ Micromanager, Writer)

- **Platforms:** Windows, macOS only. Linux, ChromeOS, Android, iOS unsupported.
- **Price (checked Dec 2026):** Blocker Free — website blocks, exceptions, timed blocks, statistics, 7-day Pro trial. Blocker Pro — **$45 one-time** (US; localized, e.g. ₹2,499 in India), lifetime updates, 20% student discount, 30-day refund, valid on all computers you personally use. Micromanager: free (one whitelisted app, 24 h cap); Pro ~$17.99–$19 one-time, no trial. Writer Pro ~$9 ([pricing](https://getcoldturkey.com/pricing/), [Micromanager pricing](https://getcoldturkey.com/micromanager/pricing/), [ToolGPA](https://toolgpa.com/tools/cold-turkey/pricing), [showcase prices](https://shouldiuse.io/r/getcoldturkey)).
- **Detects:** blocked websites in Chrome, Edge, Firefox, Opera, Brave and others via extension; applications; windows and window titles in statistics. Time counts only while the app or tab is in the foreground, and allowance time only counts if the mouse moved in the last three minutes — so controller-driven games barely consume an allowance ([user guide](https://getcoldturkey.com/support/user-guide/), [Gaming Reset guide](https://gamingreset.com/writing/how-to-block-games-on-pc)).
- **Interventions:** site/app blocks; scheduled blocks; "Frozen Turkey" lock/logoff/shutdown; breaks and allowances (Pomodoro, daily limits); statistics; "Pause for a Cause" (donate to WWF for a 10-minute break, can be disabled); lock types include password, random text, delay, restart. Micromanager is whitelist-only: minimize or close every non-whitelisted app during a sprint ([features](https://getcoldturkey.com/micromanager/features/), [KeenVerdict](https://keenverdict.com/best/best-free-focus-apps)).
- **Config depth:** high for blocking: wildcard and URL rules, YouTube-channel/keyword rules, per-weekday schedules, exceptions, custom user selection, many lock types. UI is functional rather than modern.
- **Privacy:** local-only settings and statistics, no cloud collection ([Micromanager](https://getcoldturkey.com/micromanager/), [user guide](https://getcoldturkey.com/support/user-guide/)).
- **Auto-start / footprint:** tray UI has an "Open on startup" option; the block engine is a background Windows service; **admin rights are mandatory** ("there's no way around this") ([user guide](https://getcoldturkey.com/support/user-guide/)). No official RAM/install figures; release notes cite "Lowered RAM usage" (4.0) and high-CPU fixes (4.5–4.6) ([release notes](https://getcoldturkey.com/news/)); a competitor's comparison claims a 25 MB+ bundle ([Faahh](https://www.faahhh.fun/)).
- **Read for StillOnTask:** the benchmark for strictness and one-time pricing, and a catalogue of what not to repeat: admin requirement, browser-closing watchdog, Mac reliability complaints, no personality, and controller-play blind spots.

#### A2. Freedom

- **Platforms:** Mac, Windows, iOS, Android, Chromebook, unlimited devices; sessions sync across devices.
- **Price (checked Dec 2026):** Free — app/site/internet blocking, custom blocklists, Start Now sessions up to 2 hours. Premium — **$8.99/mo** or **$3.33/mo billed yearly ($39.99/yr)**, 7-day trial; "Forever" lifetime listed at $199 but shown at **$99.50 (50% off)** on the pricing page ([freedom.to/premium](https://freedom.to/premium/), [Ascension review](https://ascensionapp.ai/freedom-app-review)). App Store lists additional yearly SKUs ([App Store](https://apps.apple.com/us/app/freedom-screen-time-control/id1269788228)).
- **Detects:** sites and apps, desktop and mobile, per platform; iOS blocking uses Apple's Screen Time plus optional VPN (per recent reviews, iOS 7.19+ uses Screen Time and only uses the VPN for optional "Advanced Blocking") ([Unscroll](https://www.unscroll.io/alternatives-to/freedom-screen-time-app)).
- **Interventions:** timed sessions, scheduling, recurring and advance sessions, Locked Mode (Premium), focus music, desktop app blocking, website exceptions on Mac/Windows. No per-site daily budget or activity dashboard comparable to RescueTime; it is a session blocker.
- **Config depth:** moderate: blocklists, schedules, exceptions; Locked Mode has platform quirks (weekly early exit, first-minute window, separate per-device enabling) ([Ascension](https://ascensionapp.ai/freedom-app-review)).
- **Privacy:** account-based, cloud sync of sessions and devices.
- **Auto-start / footprint:** a recurring complaint is that scheduled sessions "don't start until Freedom has been opened recently" and a Trustpilot reviewer says it "Doesnt automatically run when you open your pc"; no official footprint figures (competitor claims 40 MB+) ([Trustpilot](https://www.trustpilot.com/review/freedom.to), [JustUseApp review](https://justuseapp.com/en/app/1269788228/freedom-block-distractions/reviews)).
- **Read for StillOnTask:** Freedom's cross-device sync is its moat, but its desktop experience illustrates the cost of account/cloud architecture and the importance of reliable auto-start.

#### A3. FocusMe

- **Platforms:** Windows, macOS, Linux, Android, iOS; browser extensions for Chrome, Edge, Firefox are optional; one licence covers 5 computers and 3 mobile devices.
- **Price (checked Dec 2026):** **$17.95/mo**, **$119.40/yr ($9.95/mo)**, **$449 lifetime**; 14-day trial without card, 60-day money-back, 30% student/teacher discount. (G2 lists a $6.95 monthly plan; the vendor page's current individual plans are the three above.) ([FocusMe pricing](https://focusme.com/pricing/), [iTechGuides](https://www.itechguides.com/products/focusme/pricing/), [G2](https://www.g2.com/products/focusme/pricing)).
- **Detects:** websites in every browser without an extension (optional extension for faster URL detection), desktop apps, and games (select from installed apps, type a process name, or point at a folder such as a Steam library); records activity per site/app.
- **Interventions:** blocks (closed or minimised on launch), schedules, quick timers, **per-site/app daily, weekly or monthly allowances**, launch limits with cooldowns, Pomodoro, **enforced screen breaks that lock the screen**, four strictness levels (from one-click stop to **Enforced Mode** where plans cannot be stopped or weakened, FocusMe cannot be quit, Settings/Task Manager can be blocked, and an "Extra Protection Service" survives restarts), typed random-text challenges up to 2,000 characters, and an **accountability partner** who can approve stopping ([FocusMe Windows](https://focusme.com/windows/), [DigitalZen comparison](https://www.digitalzen.app/blog/cold-turkey-alternative-for-windows/)).
- **Config depth:** the deepest in the category: schedules, allowances, launch limits, breaks, protection tiers, partner approval, activity sync.
- **Privacy:** blocking runs locally; licence/trial checks contact the server. **If you sign in, plans and daily per-site/per-app totals sync to the account by default** (can be switched off); optional "Coach" sends site/app names with times, linked to a pseudonymous token; data stored via Back4App; full URLs and page titles never leave the PC ([FocusMe privacy policy](https://focusme.com/privacy/), [Activity docs](https://docs.focusme.com/concepts/activity), [Coach docs](https://docs.focusme.com/concepts/coach)).
- **Auto-start / footprint:** Enforced Mode's Extra Protection Service explicitly survives restarts; no official RAM/install figures.
- **Read for StillOnTask:** FocusMe proves people will pay a lot for strictness and cross-device coverage; it also shows the complexity cliff and the privacy cost of accounts. StillOnTask can borrow the *idea* of graduated strictness and accountability without the cloud or the price.

#### A4. Opal

- **Platforms:** iPhone, iPad, Android, Mac (macOS 13+). **No Windows version** as of November 2026 ([Opal Help Center](https://help.opalapp.com/article/does-opal-have-a-windows-or-android-edition)).
- **Price (checked Dec 2026):** Free forever — 3 Rules, app blocking, basic timers/sounds, today's Opal Score. Pro — **$19.99/mo**, **$99.99/yr ($8.33/mo)**, **$399.99 lifetime**; one week free trial on yearly/monthly; 30-day refund on web purchases; student discounts (~40%) ([opalapp.com/pricing](https://opalapp.com/pricing), [Help Center](https://help.opalapp.com/article/how-much-does-opal-pro-cost-and-what-does-it-give-me)).
- **Detects:** iOS/Android: apps and websites via Apple Screen Time / Android accessibility. Mac: apps and websites in Chrome, Safari, Opera, Edge, Brave, Arc; **no Firefox**; the Mac app "must be open to track your screen time" and keeps no historical days ([Opal Help Center](https://help.opalapp.com/article/how-do-i-use-the-mac-app)).
- **Interventions:** rules (schedules, time limits, open limits), timers, "Hard Mode" (no unblocking, no resets), Allow Only lists, focus score, soundscapes, leaderboards/gems on mobile.
- **Config depth:** moderate; phone-first; Mac has overlapping-session limits, no Firefox, no cross-device sync of rules or screen time ("for privacy").
- **Privacy:** data stays on each device; still requires a phone-first account and subscription; privacy label reportedly lists data used to track you ([FOCO review](https://www.tryfoco.com/opal-app-review/)).
- **Auto-start / footprint:** no background service on Mac; sessions don't sync across devices.
- **Read for StillOnTask:** Opal is the category's design and marketing idol and its pricing cautionary tale; its Mac app shows how hard cross-surface enforcement is, and that **Windows is wide open**.

#### A5. Session

- **Platforms:** macOS 12+ and iOS/iPadOS; no Windows. Site and app blocking works on Mac only.
- **Price (checked Dec 2026):** Free — unlimited sessions/rests, 2-day analytics. Pro — **$4.99/mo** or **$39.99/yr**, 7-day trial, ~30% student discount; included in Setapp ([stayinsession.com/pricing](https://www.stayinsession.com/pricing), [Setapp](https://setapp.com/apps/session)).
- **Detects:** apps and websites during an active session; Slack muting; calendar events; no continuous activity tracking or limits outside sessions.
- **Interventions:** Pomodoro-style focus/rest intervals, blocking during sessions, Slack mute, automations (Apple Shortcuts/AppleScript), rich analytics and session logs, calendar integration.
- **Config depth:** moderate: custom session/break lengths, automations, calendar sync.
- **Privacy:** account + cloud backup and cross-device sync.
- **Footprint / auto-start:** Setapp lists **151.6 MB** for the Mac app — heavy relative to a monitor, fine for a Mac menu-bar timer ([Setapp](https://setapp.com/apps/session)).
- **Read for StillOnTask:** a well-loved Mac-only timer; its "focus session" model is what Cold Turkey and Opal also sell. StillOnTask's continuous monitor with limits is a different job.

#### A6. SelfControl

- **Platforms:** macOS only (10.10+), open source (GPL-3.0).
- **Price:** free ([selfcontrolapp.com](https://selfcontrolapp.com/)).
- **Detects:** blocklisted domains/hosts at the network level; no apps, no usage tracking.
- **Interventions:** a hard timed block that survives restart and app deletion; no early stop, no scheduling (top feature request), no password, no stats; blocks fail with VPNs; DNS-over-HTTPS in Firefox can bypass ([FAQ](https://github.com/selfcontrolapp/selfcontrol/wiki/faq)).
- **Config depth:** minimal by design.
- **Privacy:** local; no accounts.
- **Read for StillOnTask:** proof that "free + unbypassable + no subscription" earns extraordinary loyalty (4.4k GitHub stars), and that minimalism has a ceiling. Volunteer maintenance is slow; no Windows equivalent.

#### A7. DigitalZen

- **Platforms:** Windows, macOS, Linux, Android; iOS "coming soon"; standalone free browser extension.
- **Price (checked Dec 2026):** 14-day free trial; Premium **$3/mo billed yearly** or **$119 lifetime** ([DigitalZen Windows](https://www.digitalzen.app/windows-website-blocker-app-blocker/), [comparison](https://www.digitalzen.app/blog/cold-turkey-alternative-for-windows/)). Requires a free account.
- **Detects:** desktop apps, games (including Steam libraries), websites in modern browsers, with unknown/unsupported browsers blocked automatically; URL patterns/categories.
- **Interventions:** blocks, schedules, daily allowances, focus sessions, "Team Focus", doomscroll protection (hides feeds/Shorts/Reels on YouTube, Instagram, Facebook, TikTok, X, Reddit, LinkedIn), adult-content filters, adaptive locks (cooldown, friend verification), anti-uninstall protection.
- **Config depth:** high.
- **Privacy:** account-based sync across devices; cloud DNS filtering (Cloudflare for Families) optional.
- **Read for StillOnTask:** a newer, cheaper, feature-broad competitor that markets directly against Cold Turkey; shows the price floor collapsing and the feature arms race (feed hiding, DNS filtering, adult filters) that StillOnTask should *not* join.

#### A8. Gaming Reset

- **Platforms:** Windows 10 22H2+/11, 64-bit; Microsoft Store; per-user install, no admin, no drivers, no injection; auto-start is the user's choice.
- **Price (checked Dec 2026):** no subscription; first 2 days free without a card, then card required. **$0** when you stay within your daily limit; **$5 per extra hour** above the limit (rate chosen at setup) and **$8 per confirmed tray exit**; settled weekly ([gamingreset.com/desktop](https://gamingreset.com/desktop), [plans](https://gamingreset.com/plans)).
- **Detects:** play time from Steam, Epic Games Launcher, Riot Client, Battle.net plus manually added games; counts while the game/launcher runs, excludes sleep and sub-minute sessions; best-effort detection; no consoles/phones.
- **Interventions:** launch-time card with today's total vs limit, "your own mission first" suggestions, 6-second skip delay (0–60 s configurable), a stopping point the user chooses (close with warnings at 5 min and 1 min), hourly Windows notifications, voluntary 1–12 h launcher blocks whose early end takes 15 minutes (one early end/day), and financial charges above the limit or for confirmed exits. **Reaching the limit never closes a game by itself**; blocks close launchers, not a game in progress; exclusive fullscreen hides ordinary windows.
- **Config depth:** gaming-only but thoughtful (limit, rate, stopping points, blocks, skip delay).
- **Privacy:** account + cloud; daily totals, session times, confirmed exits and launch choices go to the account; game name sent only when the app steps in, deleted after 60 days; local settings and active blocks ([privacy policy](https://gamingreset.com/privacy)).
- **Read for StillOnTask:** the most sophisticated "adult gaming limit" product found. It validates gaming-specific demand and the "decision at launch" pattern, while leaving cross-context (apps/sites), local-only, and non-monetary accountability wide open.

#### A9. Other desktop blockers (long tail)

- **Pluckeye** — free, open source, Windows/macOS/Linux/Android; extremely configurable, command-line-ish, steep learning curve, delayed changes; for tinkerers.
- **ScreenRhythm** — Windows screen-time app with whole-PC limits free and per-app/per-game limits in Pro; family-oriented "ask for time" flows ([ScreenRhythm](https://screenrhythm.com/blog/block-steam-windows-11.html)).
- **Cisdem AppCrypt, HT Parental Controls, KidCTL, Game Blocker, Qustodio, etc.** — parental-control or password-lock tools, not self-directed attention tools.
- **Nudge, Hugo, Unless, Stillwood, Respite, Orbit, Wrinkle/FOCO** and similar 2025–2026 indie entrants — mostly mobile-first or browser-first, with heavy comparison-content marketing; watch them for feature ideas and messaging, not as desktop threats yet.

### B. Automatic time trackers & screen-time monitors

#### B1. RescueTime

- **Platforms:** Windows 10/11, macOS 11+, iOS 17+, Android 8+; Firefox extension required on macOS ([FAQ](https://help.rescuetime.com/article/469-frequently-asked-questions)).
- **Price (checked Dec 2026):** Lite free — automatic app/site tracking, 2 weeks of report history, 1 goal, weekly summaries, no Focus Sessions, no alerts, no offline tracking. **Solo Focus $9/mo or $7/mo annual ($84/yr)**; **Solo+ $15/mo or $12/mo annual ($144/yr)**; Team $12/$10 per user; 14-day trial ([rescuetime.com/pricing](https://www.rescuetime.com/pricing/), [plan comparison](https://help.rescuetime.com/article/81-what-are-the-differences-between-premium-and-lite-accounts)).
- **Detects:** foreground app, window title, and the URL/website in recognized browsers; idle; documents/file names on paid plans.
- **Interventions:** reports and productivity scores, goals/alerts, **Focus Sessions** (blocks activities categorised Personal/Distracting; can start manually, from calendar, or automatically when you've spent too long on something distracting). Desktop-app blocking is soft: a browser block page opens in front of the app, which stays open behind it. Strict blocking = turning off "Allow Unblocking". Sessions propagate across devices within ~1 minute.
- **Config depth:** activity categorisation, blocking exceptions, goals, alerts, focus settings; not a rules engine.
- **Privacy:** cloud by default — usage history, URLs/window titles on the company's servers; company says data is analysed in aggregate and is GDPR-compliant (RescueTime founder on HN) ([HN 2021](https://news.ycombinator.com/item?id=28683597)).
- **Auto-start / footprint:** the "Assistant" must be running; it lives in the tray/menu bar with startup options; a hands-on review measured **~50–80 MB RAM and 1–2% CPU**, and a process database lists **40–160 MB** ([Workflow Automation review](https://workflowautomation.net/reviews/rescuetime), [whatisthisprocess](https://whatisthisprocess.com/processes/rescuetime-exe)).
- **Read for StillOnTask:** the category's brand-name incumbent. Its own users say "diagnosis is not treatment"; its Focus Sessions show demand for in-the-moment intervention but are bolted onto a cloud subscription and a soft block. That is the opening.

#### B2. ActivityWatch

- **Platforms:** Windows 10+, macOS 12+, Linux, Android; browser extensions for Chrome, Edge, Firefox; editor watchers for many IDEs; v0.14.6 (Dec 2026).
- **Price:** free and open source (MPL-2.0), no feature gates, no ads, no usage limits; optional community patronage/donations ([activitywatch.net](https://activitywatch.net/), [FAQ](https://docs.activitywatch.net/en/latest/faq.html)).
- **Detects:** active app + window title (`aw-watcher-window`), AFK after 3 minutes without input (`aw-watcher-afk`; browser sound playing counts as active by default if the web watcher runs), active tab title/URL via browser extension, editor files via plugins. Categories are regex rules over app name + window title; URL matching in categories is "a planned feature."
- **Interventions:** none — no blocking, no nudges, no limits; dashboards at `localhost:5600`, raw data in SQLite, REST API, 40+ community watchers.
- **Config depth:** maximal for developers, minimal for normal people: no setup wizard for categories, regex required, localhost UI can feel slow/buggy ([forum](https://forum.activitywatch.net/t/new-user-point-of-view/2207), [Knowledgework review](https://knowledgework.ai/guides/activitywatch-review)).
- **Privacy:** local-first SQLite, no analytics, optional folder-based sync (Syncthing/Dropbox). Caveats: the local server is open by default ("any process that can reach the server can read, write, and delete all data"), the database is unencrypted, and there has been no security audit; Windows builds are **not code-signed**, so Smart App Control can block them ([FAQ](https://docs.activitywatch.net/en/latest/faq.html), [downloads](https://activitywatch.net/downloads/), [Knowledgework](https://knowledgework.ai/guides/activitywatch-review)).
- **Auto-start / footprint:** "Start at login" checkbox in the tray (off by default for aw-qt, on for aw-tauri); the server has used ~70 MB RAM plus a few MB per watcher (2019 forum measurement); DB grows ~200 MB/year ([getting started](https://docs.activitywatch.net/en/latest/getting-started.html), [forum](https://forum.activitywatch.net/t/low-level-performance-measurements/343)).
- **Read for StillOnTask:** Overstay's closest philosophical cousin on desktop: free, open, local, extensible, and completely passive. Its users' "months of data I don't look at" problem is StillOnTask's opportunity.

#### B3. ManicTime

- **Platforms:** Windows client (free tier and Pro), plus Mac/Linux/Android/iOS with a licence or cloud; self-hosted ManicTime Server.
- **Price (checked Dec 2026):** Free Windows version (timeline, manual tags; lacks auto-tagging, timesheets, away-time prompt, stopwatch/Pomodoro, advanced search, tag plugins, server). **Pro licence $87 per user, one-time**, with one year of updates (keep that version forever; renew at 50% within a year, 30% later); cloud **$9/$11/$20 per month** ($7/$9/$15 annual) for Standard/Ultimate/Ultimate AI; 30-day trial; 80% student/retiree discount on licences ([ManicTime pricing](https://manictime.com/pricing/), [licence pricing](https://www.manictime.com/pricing/license), [price-change blog](https://blog.manictime.com/articles/jun-2025/price-change/), [ToolGPA](https://toolgpa.com/tools/manictime/pricing)).
- **Detects:** apps, documents, websites, screenshots (optional), away time, manual and automatic tags, timesheets.
- **Interventions:** none (tracking/timesheets/auto-tagging only).
- **Config depth:** high for categorisation/tagging/rules; aimed at consultants and timesheets.
- **Privacy:** local by default; optional self-hosted server; cloud plans store data (and screenshots on Ultimate) with ManicTime; Ultimate AI adds AI tagging and chat with history.
- **Auto-start / footprint:** no official footprint found; Windows client is a long-standing native app.
- **Read for StillOnTask:** the "serious local tracker" alternative for people who don't want cloud, but invoicing/timesheet-first and passive.

#### B4. Timing (Timing Software GmbH)

- **Platforms:** macOS 14.4+; **Timing for Windows** (Windows 11 24H2+, 64-bit Intel/AMD; third-party reviewers still call it a beta; no Arm, no Windows 10); web app; no mobile app.
- **Price (checked Dec 2026):** no free plan, 30-day trial. **Professional $11/mo or $9/mo annual ($108/yr)** (1 computer); **Expert $14/mo or $11/mo annual ($132/yr)** (2 computers, filters, AI summaries, full web app); **Connect $20/mo or $16/mo annual ($192/yr)** (3 computers, teams, API/Zapier, MCP, ClickUp/Linear/Clio) ([timingapp.com/pricing](https://timingapp.com/pricing?lang=en), [ToolGPA](https://toolgpa.com/tools/timing/pricing)).
- **Detects:** apps, documents with full file paths, and websites in Chrome, Edge, Firefox, Brave, Opera, Vivaldi **without an extension** on Windows (not private windows); idle exclusion; calendar, meeting detection, phone calls; AI summaries of activity.
- **Interventions:** none (retrospective time tracking, projects, billing status, reports, AI grouping, MCP).
- **Config depth:** high for timesheets/projects/rules; not a blocker.
- **Privacy:** local by default, sync/cloud optional; private windows never recorded; no admin rights needed.
- **Auto-start / footprint:** **starts with Windows by default** (can be disabled); a running tracker keeps going when the window is closed; Windows app uses **~250 MB RAM (up to ~600 MB with years of data)** and 500 MB disk, and the installer may download ~107 MB of Windows App Runtime ([system requirements](https://timingapp.com/help/windows/system-requirements), [install notes](https://timingapp.com/help/windows/install)).
- **Read for StillOnTask:** the anti-footprint. Timing's own docs put it at ~250 MB; StillOnTask's "featherweight" claim is meaningful against this and against Electron-style apps — and Timing's no-extension website tracking shows users expect site awareness without browser plugins.

#### B5. Rize

- **Platforms:** macOS 10.14.6+, Windows 10+ desktop apps, web dashboard; Linux announced; no mobile app.
- **Price (checked Dec 2026):** 7-day trial, no free plan. **Basic $12.99/mo ($9.99/mo annual)**; **Pro $28.99/mo ($23.99/mo annual)**; Team $39.99/seat/mo ($29.99 annual); Enterprise custom; AI credits metered (500/1,000/2,000 per month; top-ups $10–$50) ([rize.io/pricing](https://rize.io/pricing), [docs](https://docs.rize.io/account-management/plans-and-billing)).
- **Detects:** focused window (app), URL in browsers via Rize's Chrome/Firefox extension on Windows ("Windows requires no system permissions for tracking; the extension adds URL-level website tracking"), meetings via calendar, optional "Vision" screen-content reading; AI auto-categorisation.
- **Interventions:** reports, AI chat, productivity/focus insights, focus music, "smart breaks"; no blocking.
- **Config depth:** moderate (projects, clients, tags, automations, API/MCP).
- **Privacy:** cloud-first; vendor says "not employee monitoring", no screenshots/keystrokes by default, team members approve their own time.
- **Auto-start / footprint:** runs in background; no official figures found.
- **Read for StillOnTask:** the premium AI-tracker pole ($12.99–$28.99/mo). Its existence proves willingness to pay for automatic categorisation, but also that the category has drifted toward billing and teams, away from "help me stop right now".

#### B6. Toggl Track and Clockify (adjacent)

- **Toggl Track:** manual/real-time timers, calendar, focus mode; free for up to 3 users; Starter **$9/user/mo annual ($12 monthly)**; Premium $16/$24 ([toggl.com/pricing](https://toggl.com/pricing)). Not a distraction monitor.
- **Clockify:** free for up to 5 users with unlimited tracking, auto-tracker, idle detection, Pomodoro; Basic $3.99, Standard $5.49, Pro $7.99 per seat/month annual (Pro adds activity monitoring and GPS) ([clockify.me/pricing](https://clockify.me/pricing)). Timesheet-first.
- **Read for StillOnTask:** do not drift here. Timesheets, invoicing, and billable rates are a different buyer and a support-heavy business.

#### B7. TimeWell

- **Platforms:** Windows 10/11 (64-bit, x64 and Arm64) only.
- **Price (checked Dec 2026):** everything free for 7 days, then **one-time Pro** with a rising price: **$5.90 for the first 100 customers, $9.99 next 100, $12.98 after that** on the buy page (the home page shows different early-bird counts, 10 then 20 — verify at checkout), valid on up to 2 PCs, every future update, no subscription, no account needed to buy ([timewell.in](https://timewell.in/), [buy page](https://timewell.in/buy)).
- **Detects:** time per app and website by domain across Chrome, Edge, Firefox, Brave, Opera, Vivaldi, Arc and Firefox forks **without an extension** (reads the address bar via Windows' accessibility interface; keeps only the domain); pickups, per-app notification counts, hourly charts, categories; reading/watching count and quiet time is dropped only when the screen turns off/locks/sleeps or passes an allowance (15 min default).
- **Interventions:** daily limits for one app, one website, one category, or total screen time — each can **block or just remind**; Pomodoro-style focus with a floating pill; habits with streaks; wallpaper widgets.
- **Config depth:** moderate (limits, habits, widgets, categories, exclusions); no game-specific rules, no roast/personality, no rules DSL.
- **Privacy:** activity stays in a local database in the user folder, **no telemetry**; only trial/licence checks go online; Rust tracker sits at ~0% CPU in Windows Efficiency mode.
- **Auto-start / footprint:** "starts with Windows and counts quietly"; no sync to cloud or phone ([TimeWell](https://timewell.in/), [TimeWell's guide](https://timewell.in/guides/best-screen-time-apps-windows)).
- **Read for StillOnTask:** the closest *local-first Windows* competitor in posture and price. Its gaps — Windows only (a strength for focus, a limit for reach), no game awareness, no personality, no Overstay-style browser/path control, no shareable rule presets — outline StillOnTask's minimum bar.

#### B8. StayFree

- **Platforms:** Windows 10/11 (Microsoft Store, free), Mac, Linux, Android, iPhone/iPad, Chrome/Firefox/Edge extensions; made by ST Pulse, a Sensor Tower company; "more than 30 million people".
- **Price:** Windows app **free, no ads, no in-app purchases**; 4.7 on the Microsoft Store from 10,000+ users; no account needed unless syncing ([stayfreeapps.com/windows](https://stayfreeapps.com/windows), [llms.txt](https://stayfreeapps.com/llms.txt)).
- **Detects:** every desktop app and **game** (including launchers like Steam), time and sessions, hourly/daily charts, categories; websites only via the free browser extension (Chrome, Edge, Firefox); stops counting after 60 s without keyboard/mouse input and pauses when the screen is locked — but Chrome/Edge/Firefox/Safari, Zoom, and VLC keep counting while idle so videos/calls count.
- **Interventions:** permanent blocks, schedules, daily limits (3-minute warning), session limits with cooldown, block screen over the app, PIN or text-challenge lock, Pomodoro, in-app blocking (Shorts/Reels/stories/comments), category limits, sync across devices, CSV export.
- **Config depth:** broad and presets-driven; no user-authored rules engine or DSL.
- **Privacy:** local use without an account; optional account/pairing for sync; sensor-tower data practices apply to the company; its Store listing doesn't clearly say where synced data is kept per TimeWell's review.
- **Auto-start / footprint:** not verified; native Windows app from Microsoft Store.
- **Read for StillOnTask:** the strongest free functional competitor on Windows: apps + games + (with extension) sites + limits. StillOnTask must beat it on **local-first independence, configurability, path-level control, and personality** — not on "we can block apps too".

#### B9. Microsoft Family Safety / Windows built-ins

- **Platforms:** Windows 10/11, Xbox, Android (Family Safety); Windows Settings → Focus (notification silencing only).
- **Price:** free with Microsoft accounts.
- **Detects/limits:** app and game time limits, device schedules, activity summaries, content filters — **for child accounts only**. Microsoft's own docs: "Time limits do not work on websites" (you can only "Block related websites" attached to an app, and web filters work only in Edge, blocking other browsers). Adults in a family group can disable all settings; adults not in a family cannot set limits for themselves ([Microsoft: app and game limits](https://support.microsoft.com/en-us/family-safety/set-app-and-game-limits), [Microsoft: settings enforced on adults](https://support.microsoft.com/en-us/family-safety/family-safety-settings-enforced-on-adults), [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4356037/how-to-set-screen-time-and-content-filters-for-mys), [TimeWell guide](https://timewell.in/guides/screen-time-limits-windows)).
- **Read for StillOnTask:** the default answer for parents, and no answer at all for self-directed adults. "Windows has no limits you can set on yourself" is literally true and is the category's founding pitch.

### C. Browser extensions

#### C1. Overstay (first-party)

Covered in §2.3. Strengths to preserve: 100% local, no network, no URL/history storage, <1 MB build, clear calm dashboard, escalating paste-proof typed-sentence unlock, strict mode, day-reset control, site groups, weekday limits, no accounts. Gaps that StillOnTask resolves: system-wide apps/games, other browsers/PWAs, audio-aware timing, per-path rules (roadmap), in-page banner (roadmap), personality, anti-habituation, and discoverability (store listings still "coming soon").

#### C2. LeechBlock NG

- **Platforms:** Firefox (desktop and Android), Chrome, Edge, other Chromium browsers; MV3; open source.
- **Price:** free; no upsell; 4.9★ from ~1.7K reviews; no data collection declared ([proginosko.com/leechblock](https://www.proginosko.com/leechblock/), [Chrome Web Store](https://chromewebstore.google.com/detail/leechblock-ng/blaaajhemilngeeffpbfkdjjoefldkok)).
- **Detects:** URLs in the browser; time counted only while the tab is active and window focused (default) or only while audio plays (optional); keyword and referrer rules.
- **Interventions:** up to 30 block sets; time periods, "X minutes per Y period" with rollover, combined; delay page with countdown, password page, blank/custom page; lockdown; temporary overrides; options locked by password or 32/64-character code and time windows; experimental sync storage; no built-in usage dashboard; no mobile app; cannot stop you disabling the extension ([documentation](https://www.proginosko.com/leechblock/documentation/), [Teczpert](https://teczpert.com/best-website-blocker-extensions/)).
- **Read for StillOnTask:** the gold standard for free, private, deeply configurable *site* blocking. Its weaknesses (dense 2000s-era options UI, browser-only, no dashboard/personality) are StillOnTask's opportunity: make similar depth delightful and system-wide.

#### C3. StayFocusd

- **Platforms:** Chrome (MV3), ~600K–700K users; Android sync of limits/usage.
- **Price:** free; published by Sensor Tower; 4.4★ lifetime from ~8.9K ratings, **9.89 MiB** package ([Chrome Web Store](https://chromewebstore.google.com/detail/stayfocusd-%E2%80%93-website-bloc/laankejkbhbdhmipfmgcngdelahlfoji), [Chrome-Stats](https://chrome-stats.com/d/laankejkbhbdhmipfmgcngdelahlfoji/reviews)).
- **Detects:** sites, subdomains, paths, individual pages, in-page content (videos, images, forms); YouTube Shorts/comments/recommendations; AI-chat usage analytics; Android usage via connection.
- **Interventions:** one shared daily allowance per group of blocked sites; Active Days/Hours; The Nuclear Option (time block that can't be cancelled); Require Challenge (tedious typing before settings changes); Focus Timer. 2026 additions include "Gen AI Analytics" and "Sync Usage Limits across devices".
- **Privacy:** store listing discloses handling of web history, user activity and website content; setup asks consent to share de-identified browsing data with Sensor Tower ("If you decline, nothing is shared and StayFocusd still works on your device") ([listing](https://chromewebstore.google.com/detail/stayfocusd-%E2%80%93-website-bloc/laankejkbhbdhmipfmgcngdelahlfoji)).
- **Sentiment:** reliability and pop-up fatigue dominate recent criticism; last-100-review average has sagged into the low 3s (T-3.42★ in late Dec; 3.82★ in an earlier snapshot), with "stops working or loses state" the top negative theme ([Tooltivity](https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer/advisor), [Chrome-Stats](https://chrome-stats.com/d/laankejkbhbdhmipfmgcngdelahlfoji/reviews)).
- **Read for StillOnTask:** shows the ceiling of a free extension and how quickly trust erodes when reliability slips and data practices look corporate. Its "Nuclear Option" brand language is memorable — StillOnTask needs equally quotable mechanics.

#### C4. BlockSite

- **Platforms:** Chrome (1M+ users per third-party comparison), Edge, Firefox, iOS, Android; 4.5★ / 32.5K ratings on Chrome.
- **Price (checked Dec 2026):** free plan = 1 blocking rule per platform; Premium **$14.99/mo**, **$47.88/yr ($3.99/mo)**, $71.82/2 years; one subscription covers up to 4 devices; password protection and custom block page are Premium; 30-day money-back ([BlockSite AI info](https://blocksite.co/ai-info), [checkout plans](https://premium.blocksite.co/plans), [ToolResearcher](https://toolresearcher.com/answers/blocksite-lifetime/)).
- **Detects/interventions:** site/keyword/category blocking, schedules, Focus Mode (Pomodoro), usage limits, password/uninstall protection, redirects, Insights, mobile sync; websites sync between desktop extension and phone apps.
- **Read for StillOnTask:** the volume leader and the "freemium paywall" cautionary tale; its free tier is thin (one rule) and its most useful features are paid.

#### C5. Mindful-pause and feed-removal extensions

- **one sec** browser extension: adds a breathing pause before distracting sites on Windows/macOS/Linux browsers (Pro feature; see D1).
- **Respite, Stillwood, Impulse Blocker**: free/indie Chrome extensions that insert a pause, ask "why are you opening this?", or require a typed intention before loading a distracting site ([Respite](https://respite.liveintently.app/blog/stayfocusd-alternatives/), [Stillwood](https://www.stillwood.app/guides/stayfocusd-alternative)).
- **Unhook, News Feed Eradicator, DF YouTube**: remove YouTube recommendations/feeds rather than block sites.
- **Read for StillOnTask:** "friction + intention" is a crowded browser-extension niche and a source of ideas for StillOnTask's site-level nudges; none of them follows the user into apps and games.

### D. Mobile digital wellbeing (idea donors)

#### D1. one sec

- **Platforms:** iPhone/iPad, Android, Mac, browser extensions for Chrome, Safari, Firefox, Edge (Windows/macOS/Linux).
- **Price (checked Dec 2026):** free for one app/site with breathing interruption, no ads. Pro: **$3.99/mo, $19.99/yr, $99.99 lifetime** on the web store; App Store lists **$6.99/mo, $19.99/yr, $99.99 lifetime**; family plans $9.99/mo, $29.99/yr, $149 lifetime; one week trial; 50% student discount ([web store](https://web.one-sec.app/store), [FAQ](https://one-sec.app/faq/), [ToolGPA](https://toolgpa.com/tools/one-sec/pricing)).
- **Mechanic:** a short breathing pause before the app/site opens, optional "re-intervention", strict blocker, doomscroll emergency brake, intentional app switching, schedules, Cheat Lock, journaling (iOS).
- **Evidence:** a six-week field study with 280 users found people turned back 36% of attempts to open targeted apps and opened them 57% less by the end; the "easy way out" mattered most. one sec's own longitudinal study (N=1,039, ~13.4 weeks) found users take periodic breaks and quickly rebound when returning ([Unrotten summary](https://unrotten.app/blog/screenzen/), [CHI 2024](https://dl.acm.org/doi/10.1145/3613904.3642370)).
- **Read for StillOnTask:** the best-evidenced friction mechanic, with a priced lifetime option. StillOnTask can adapt "pause + intentional choice" to desktop contexts and pair it with budgets and roasts.

#### D2. Jomo

- **Platforms:** iPhone, iPad, Mac; built on Apple's Screen Time API.
- **Price (checked Dec 2026):** free — 1 session, 1 action or limit, 1 budget; **Plus $5.99/mo, $29.99/yr, $99.99 lifetime** on jomo.so (App Store listings also show an ~$84.99 lifetime variant), $14.99 student annual; lifetime shareable with 5 family members; 3-day trial on annual ([jomo.so/pricing](http://jomo.so/pricing), [screentimecontrolapp review](https://screentimecontrolapp.com/jomo-app-review/), [Warden](https://warden.to/blog/app-blocker-prices-compared)).
- **Mechanics:** rules block apps at set times, after limits, or **until you complete an action** (steps, NFC tag, habit); strict mode; NFC tags (`NTAG215`); squads/leaderboards; NFC-based "physical separation" ideas.
- **Read for StillOnTask:** "unlock by doing something real" (steps/NFC) is a strong alternative to typing sentences; a desktop-friendly analog could be "scan a QR code on your phone across the room" later.

#### D3. ScreenZen

- **Platforms:** iPhone/iPad, Android, Mac, Windows (per recent reviews); 4.9★ from ~58K US ratings; 228.1 MB iOS app.
- **Price (checked Dec 2026):** blocking tools free; optional tips $5–$40; new "Practice" passes $3.99/$6.99 per month; Halo device $49 ([App Store](https://apps.apple.com/us/app/screenzen-screen-time-control/id1541027222), [Unrotten](https://unrotten.app/blog/screenzen/), [ProdApps](https://productivity-apps.com/apps/screenzen)).
- **Mechanics:** wait before opening (can grow each time) with prompts like "Is this important?"; open/session limits; strict schedules; settings locks (timer, passcode, accountability partner, uninstall protection); Minimal mode stripping Reels/Shorts/feeds; Practice (breathe/journal/learn to earn opens); streaks.
- **Read for StillOnTask:** proof that generous free friction can win massive goodwill; its "earn your opens" and "Minimal" (feedless) ideas are cheap to replicate in spirit on desktop; its optional Halo device shows appetite for physical friction.

#### D4. Brick

- **Platforms:** iOS 17+/Android 12+ phone app + $59 NFC puck.
- **Price:** **$59** one-time per Brick, no subscription; two for $106; optional mount $15; 5 emergency "unbricks" replenished only via support ([Tom's Guide](https://www.tomsguide.com/phones/brick-review), [NBC Select](https://www.nbcnews.com/select/shopping/brick-phone-app-blocker-review-rcna259740)).
- **Mechanics:** tap phone to Brick to lock chosen apps (or allowlist a few); only tapping the puck again unlocks; up to 10 modes/schedules auto-brick; strict mode resists app deletion; one Brick serves unlimited devices; **does not touch desktop/laptop** ([NBC](https://www.nbcnews.com/select/shopping/brick-phone-app-blocker-review-rcna259740), [GMA](https://www.goodmorningamerica.com/shop/story/brick-review-134547488)).
- **Read for StillOnTask:** the physical-friction model is beloved (Tom's Guide's product of the year) and proves people pay once for "no subscription". A desktop analog (unlock by scanning a QR/NFC tag away from the PC) could be a killer optional feature later.

#### D5. Unpluq

- **Platforms:** iPhone 8+/iOS 16+, Android with NFC; one subscription covers one phone + one tablet.
- **Price (checked Dec 2026):** free — 2 apps, 1 schedule, 2 barriers (shake, tap pattern); Premium **$6.99/mo, $59.99/yr**; Tag $26.50 (requires Premium); web bundles $29/3 months, $46–$81/6–12 months with Tag; family plans $79.95–$99.95/yr ([FAQ](https://www.unpluq.com/pages/faq), [product page](https://www.unpluq.com/products/premium-subscription), [ToolGPA](https://toolgpa.com/tools/unpluq/pricing)).
- **Mechanics:** distraction barriers before opening blocked apps — shake phone 5 s, random tap pattern, QR code, NFC Tag, scroll blank space, random barrier, walk (Android-only); lost-Tag workaround 5 times lifetime; emergency 5-minute access.
- **Read for StillOnTask:** a catalogue of unlock barriers ranked by effort; note the subscription-for-hardware model that Brick undercuts.

#### D6. Forest

- **Platforms:** iPhone, iPad, Android, Chrome/Firefox extension; 865.3 MB on the App Store.
- **Price (checked Dec 2026):** free with occasional ads (never during sessions), core timer + Deep Focus app blocking + Time Guard (1 app/site) + Plant Together; **Plus $5.99/mo or $35.99/yr** (US App Store, "Early Bird" pricing); old one-time Pro (was $1.99–$3.99) is **no longer sold**; existing Pro owners keep it ([forestapp.cc](https://forestapp.cc/), [App Store](https://apps.apple.com/us/app/forest-focus-for-productivity/id866450515), [Nurrow](https://nurrow.app/forest-app-pricing)).
- **Mechanics:** plant a virtual tree during a focus session; leaving the app kills it; coins plant real trees; group rooms; analytics and custom allowlists in Plus.
- **Read for StillOnTask:** loss aversion + visible streak is powerful, but Forest has drifted toward ads, consumables, and a subscription; 865 MB is the opposite of featherweight. Avoid gamification bloat; borrow at most a lightweight "streak/wins" line.

#### D7. AppBlock, StayFree Mobile, Opal (cross-ref)

- AppBlock (Android/iOS, free extension, freemium) and StayFree's mobile apps are full-featured screen-time blockers with ads/premium; Opal is covered in A4. All are phone-only.

### E. Novelty, roast and accountability tools

#### E1. CARROT Weather

- **Platforms:** iOS/iPadOS/macOS/watchOS (Apple-only).
- **Price (checked Dec 2026):** free with personality; Premium **$4.99/mo or $19.99/yr**; Premium Ultra **$9.99/mo or $39.99/yr**; Family **$14.99/mo or $59.99/yr**; 7-day trial; no lifetime tier ([support](https://support.meetcarrot.com/weather/), [AppsPicks](https://appspicks.com/articles/carrot-weather-worth-it)).
- **Mechanic:** five personalities — **professional, friendly, snarky, homicidal, overkill** — plus profanity and political-commentary toggles; "professional" turns the snark completely off.
- **Read for StillOnTask:** the cleanest proof that a *personality dial* (including "off") can be a beloved product feature, even in a utility. Copy the dial and the "off" switch, not the specific voices.

#### E2. Duolingo (as a cautionary benchmark)

- **Mechanic:** passive-aggressive streak reminders and notifications in a mascot's voice. Duolingo has said guilt-laden subject lines tested **5–8% more effective** than alternatives; its retention team varies tone across a 7-day notification schedule because "variation in tone is good" ([Fast Company](https://www.fastcompany.com/90741819/how-duolingo-built-a-250-million-brand-by-being-kind-of-a-jerk), [GTM Sauce](https://gtmsauce.com/tactics/duolingo-mix-cheerful-and-passive-aggressive-reminders-in-the-mascots-voice), [Lenny's Newsletter](https://www.lennysnewsletter.com/p/how-duolingo-reignited-user-growth)).
- **Backlash:** users and parents complain about anxiety and guilt; commentators warn that shame-driven reminders can trigger defensiveness and churn ([EL PAÍS](https://english.elpais.com/lifestyle/2024-12-22/we-havent-seen-you-in-a-while-duolingos-passive-aggressive-strategy-for-keeping-users-hooked.html), [Business Insider](https://www.businessinsider.com/duolingo-meanest-app-nagging-notifications-melting-icon-gen-z-marketing-2024-7)).
- **Read for StillOnTask:** tone variation and light guilt work in the short term; without a dial and mercy mode, they burn goodwill. Duolingo's "protect the channel" rule (never let notification quantity destroy the notification channel) is a good north star.

#### E3. Beeminder

- **Platforms:** web, iOS, Android, email, Slack; dozens of autodata integrations.
- **Price (checked Dec 2026):** free core; premium **$8/mo (Infinibee), $16/mo (Bee Plus), $81/mo (Beemium)**; money is made on **pledges** — $0, $5, $10, $30, $90, $270, $810, $2,430, $7,290 — charged when you "derail" past your bright red line; pledges rise after each derailment up to your cap; 7-day wait to lower a pledge; a $5 charge if you don't create a goal in your first week ([premium](https://www.beeminder.com/premium), [cost FAQ](https://help.beeminder.com/article/19-how-much-does-beeminder-cost), [pledges](https://help.beeminder.com/article/20-how-much-do-i-pledge-on-my-goals)).
- **Read for StillOnTask:** financial stakes are potent but niche and stressful; StillOnTask could offer *optional* "sting" mechanics (loss of streak, donation on give-in, buddy notifications) without running a payments/accountability business.

#### E4. stickK

- **Platforms:** web, iOS, Android.
- **Price:** personal commitment contracts free; optional stakes charged only on failure; new staked contracts can send forfeited money to an **anti-charity** (stickK keeps 50% of forfeited stakes) or to stickK; a Referee's report is final ([terms](https://stickk.zendesk.com/hc/en-us/articles/206119378-Terms-and-Conditions-of-Commitment-Contract), [ToolGPA](https://toolgpa.com/tools/stickk)).
- **Read for StillOnTask:** social/referee accountability works for some, but requires other people and real money; not an MVP feature.

#### E5. Focusmate

- **Platforms:** web/app; live 1:1 virtual co-working sessions ("body doubling").
- **Price (checked Dec 2026):** free 3 sessions/week; **Plus $8/mo billed annually or $12/mo monthly**, unlimited sessions ([focusmate.com/pricing](https://www.focusmate.com/pricing/)).
- **Read for StillOnTask:** human accountability is a separate product; a "co-working room" or "accountability buddy ping" is a possible later integration, not core.

#### E6. Phone roast / "toxic coach" apps

- **Toxic Coach** (iOS/Android; 7-day trial, Pro monthly/yearly/one-time): alarm + habit tracker with four AI-voiced characters (Toxi, Sarge, Mom, The Ex), escalating tone **Mild → Spicy → Savage** plus Uncensored (adults), "roasts your excuses, never you", **Mercy mode** (24 h pause, coach turns kind; sickness never roasted), roast cards and "roast a friend" links ([toxiccoach.com](https://toxiccoach.com/)).
- **FURY** (iPhone, iOS 16.4+): hourly Lock Screen/Home Screen lines, 1,899 lines across 12 topics, intensity from firm to brutal; 3-day trial then **$3.99/week** ([motivationfury.com](https://www.motivationfury.com/)).
- **Kickmyass** (AI accountability "bosses" that text you when you duck tasks): **$9.90/week, $17.90/mo, $59.90/yr**, 3-day trial, no free tier; share-card roasts; AI boss, crisis-resource fallback ([kickmyass.io](https://kickmyass.io/)).
- **HARSH** (iPhone): up to five roasts a day across 16 topics; Passive-Aggressive free, Drill Sergeant, No Mercy (18+, Pro) ([harshapp.com](https://harshapp.com/)).
- **ZeroExcuses** (iPhone): "Tough-Love Roasts", Wall of Shame, "Amber Alert Mode", roast levels from "Gentle" to "Destroy My Ego"; **$3.99/mo, $22.99/yr** ([App Store](https://apps.apple.com/us/app/zeroexcuses-timer-roasts/id6745527811)).
- **BeFrank, PROVE IT** and others: waitlist/demo-stage variants of the same formula.
- **Pattern:** explicit intensity tiers, a mercy/off switch, AI-written lines, sharing mechanics, phone-only, alarm/habit-centric rather than attention-context-aware. Prices cluster at $3.99–$9.90/week (impulse pricing).

#### E7. Desktop roast experiments

- **Faahh** (macOS/Windows/Linux): "the idle reminder app that roasts you back to work." **$5 one-time** (list $15), 30-day refund; runs in the menu bar, detects idle from 1–30 min, plays one of 10 built-in "roast sounds" (Goat, Yamete, etc.) or custom MP3s, repeat/escalating nagging, streak stats, **desk-slap detection via mic** and USB-unplug alarm on Windows; "Run at login (always watching)"; claims **<15 MB bundle**; explicitly **"not a blocker"**; does not know which app or site you are on ([faahhh.fun](https://www.faahhh.fun/)).
- **Petto** (Windows, v0.1.20): taskbar AI pet that "watches what you do" and reacts; five pets; 24-hour free trial; Pro **₹199/month** via Razorpay; powered by Gemini (cloud); no sign-up to start; no evidence of tracking/limits ([pettoai.netlify.app](https://pettoai.netlify.app/)).
- **Sharminda — PC Screen Time & Roast Tracker** (Microsoft Store listing, app ID 9nxk52bd1q07): title and existence verified; feature/pricing details could not be verified from the static page ([Microsoft Store](https://apps.microsoft.com/detail/9nxk52bd1q07)).
- **TouchGrass Duck (`aw-touchgrass`)**: Python tray utility that reads ActivityWatch telemetry (long unbroken sessions) and uses a **local Ollama** model to generate roasts via an animated Tkinter overlay; a Hacktoberfest 2026 project, GitHub repo shows 0 stars at capture ([GitHub](https://github.com/A11-Code/aw-touchgrass), [DEV post](https://dev.to/anirudh645/touchgrass-duck-a-desktop-companion-that-pulls-you-away-from-the-screen-using-local-ai-roasts--epe)).
- **FocusDuck**: PyQt5 desktop duck that "roasts you when you get distracted" (Windows; 1 GitHub star) ([GitHub](https://github.com/GURSEWAKSINGHSANDHU/FocusDuck)).
- **Read for StillOnTask:** the concept is being independently reinvented, mostly as toys with no real rules, no site awareness, no privacy posture, and no traction. That is both validation and a warning: the roast is a hook, not a moat — the moat is **context + rules + reliability + trust**.

---

## 4. Comparison tables

### 4.1 Detection and coverage

| Tool | Desktop apps | Websites (how / coverage) | Games | Idle / AFK | Audio-aware | Per-path control |
|---|---|---|---|---|---|---|
| **Cold Turkey Blocker Pro** | Yes | Yes — via extension in Chrome, Edge, Firefox, Opera, Brave, etc.; browser blocked if extension missing in locked mode | As apps (block the Steam folder); allowance under-counts controller play (needs mouse movement in last 3 min) | Foreground-only; allowance pauses after 3 min without mouse (video excepted) | No | Yes (URL paths, YouTube channels, keywords) |
| **Cold Turkey Micromanager** | Yes (whitelist-only) | No | As apps | Block duration; no tracking | No | n/a |
| **Freedom** | Yes (desktop + mobile) | Yes — all browsers via desktop app; website exceptions on Mac/Win | As apps | Not documented | No | Limited |
| **FocusMe** | Yes | Yes — all browsers, no extension needed (optional extension for precise URLs) | Yes — installed apps, process names, folders (e.g. Steam library) | Activity tracking with idle detection; enforced screen breaks | No | Partial (sites/subpages/allowlists) |
| **Opal (Mac)** | Yes | Chrome, Safari, Opera, Edge, Brave, Arc; **no Firefox** | As apps | No (app must be open to track) | No | Unknown |
| **Session (Mac)** | Yes (during session) | Yes (during session; Mac only) | As apps | No continuous tracking | No | Unknown |
| **SelfControl** | No | Yes — domain/host blocklist | No | n/a | No | No |
| **DigitalZen** | Yes | Yes — all browsers, unknown browsers auto-blocked | Yes — incl. automatic Steam-library detection | Not documented | No | URL patterns/categories |
| **Gaming Reset** | No | No | Yes — Steam, Epic, Riot, Battle.net + manual exes; counts while game runs | Sleep excluded; stepping away still counts as play | No | n/a |
| **RescueTime** | Yes | Yes — URL in recognised browsers (Firefox ext. required on macOS) | As apps | Yes | No | URLs/categories |
| **ActivityWatch** | Yes (+ editors via plugins) | Browser extension (Chrome, Edge, Firefox): title + URL | As apps (window title) | AFK after 3 min; browser audio counts as active | Browser-tab audio | URLs recorded, but category rules match app + title, not URL (planned) |
| **ManicTime** | Yes (+ documents) | Yes | As apps | Away time | No | URLs/categories |
| **Timing (Win 11)** | Yes (+ documents) | Chrome, Edge, Firefox, Brave, Opera, Vivaldi **without extension**; private windows excluded | As apps | Idle excluded | No | Full URL/file path recorded locally |
| **Rize** | Yes | Chrome/Firefox extension on Windows | As apps | Yes | No | URLs/categories |
| **TimeWell** | Yes | Chrome, Edge, Firefox, Brave, Opera, Vivaldi, Arc, Firefox forks **without extension**; domain only | As apps only (no game model) | Drops quiet time only on screen off/lock/sleep or after allowance (15 min default); reading/video count | No | Domain only |
| **StayFree (Win)** | Yes | Via free extension (Chrome, Edge, Firefox) | Yes — every app and game, incl. launchers | Stops after 60 s without input; browsers/Zoom/VLC keep counting while idle | Browsers, Zoom, VLC continue while idle | URL/keyword blocking via extension |
| **Microsoft Family Safety** | Child accounts only | Edge filters only; **no website time limits** | Child accounts only | n/a | No | No |
| **Overstay** | No | Chrome, Edge, Brave, Firefox 140+ where installed | No | 60 s default, configurable | No | Roadmap |
| **LeechBlock NG** | No | Firefox/Chrome/Edge/Chromium | No | Active-tab + focused-window counting (default); optional "only while playing audio" | Optional | Paths, wildcards, keywords, referrers |
| **StayFocusd** | No | Chrome; Android usage sync | No | Active time | No | Paths, pages, in-page elements (Shorts, comments, etc.) |
| **BlockSite** | No | Chrome/Edge/Firefox + mobile apps | Mobile apps | Not documented | No | Keywords/paths limited |
| **Faahh** | Only idle state (no app/site identity) | No | No | Idle 1–30 min | No | n/a |
| **Petto** | Claimed ("watches what you do", Gemini cloud) | Claimed | Claimed | Unknown | Unknown | Unknown |
| **StillOnTask (target)** | **Yes** | **Yes — Overstay bridge for exact domain/path across browsers + fallback domain detection; no URL history** | **Yes — launcher + process/window heuristics; controller-safe session timing** | **Yes — idle configurable, audio/video-aware** | **Yes (audio heuristic + extension)** | **Yes — via Overstay** |

### 4.2 Interventions

| Tool | In-the-moment prompts | Blocking | Delay / friction | Unlock friction | Stats / dashboard | Tone / roast |
|---|---|---|---|---|---|---|
| Cold Turkey | Block page; notifications | Hard (sites, apps, PC lock/logoff) | Typed random text, delays, passwords | Locked until timer / restart | Yes | None |
| Freedom | Block page | Hard sessions; Locked Mode | Locked Mode; first-minute window; weekly early exit | End session (unless locked) | Limited | None |
| FocusMe | Block/close messages, break screens | Hard (apps closed/minimised; Enforced Mode) | Typed 8–2,000 random chars, 10-min waits, partner approval | Graduated by strictness level | Yes (activity page) | None (AI "Coach" gives reports, not roasts) |
| Opal | Block screens, focus score | Hard Mode (no unblock, no reset) | Timers, breathing | Hard Mode removes exits | Yes (mobile; Mac only today) | Gems/leaderboards; no roast |
| Session | Timer; block page | Sessions only | — | End session | Rich analytics | None |
| SelfControl | Block page | Hard timed block | — | None until timer ends | No | None |
| DigitalZen | Block screens; feed hiding | Yes, incl. anti-uninstall | Cooldown lock, friend verification | Adaptive | Yes | None |
| Gaming Reset | Launch-time card, hourly notifications | Optional launcher blocks (1–12 h) | 6 s skip delay (0–60 s) | 15-min early-end delay; $8 exit fee | Today/week dashboard | Encouraging "missions", not roast |
| RescueTime | Alerts, Focus Session block page | Soft app block (browser overlay in front) + site block | Focus Session | "Continue" (unless strict) | Yes, excellent | None |
| ActivityWatch | None | None | None | n/a | Raw dashboards | None |
| ManicTime | None | None | None | n/a | Timeline, timesheets | None |
| Timing | None | None | None | n/a | Projects, AI summaries | None |
| Rize | "Smart breaks" | None | None | n/a | AI reports | None |
| TimeWell | Reminders; limit blocks | Optional per-limit block | Pomodoro pill | Not documented | Yes, widgets | None |
| StayFree | 3-min warning; block screen | Yes (apps/games/sites) | PIN/text challenge | PIN/text challenge | Yes | None |
| LeechBlock NG | Block/delay pages | Yes | Countdown delay | Password, random 32/64-char code, lockdown | None built-in | None |
| StayFocusd | Block page, humorous warnings | Nuclear Option | Typed challenge for settings; many pop-ups | Challenge; Nuclear can't be cancelled | Usage history | Mild humor in warnings |
| BlockSite | Block page | Yes (Premium features) | Pomodoro | Password (Premium) | Insights | None |
| one sec | Breathing pause on mobile; site pause via extension | Strict app blocker (Pro) | Wait; re-intervention | Back-out option | Yes (Pro) | Neutral, reflective |
| Overstay | 80% and 5-minute notifications | Block page redirect | — | Exact-typed sentence, longer each time; grace period | Calm dashboard | Guilt-trip sentence copy |
| Brick / Unpluq / Jomo / ScreenZen | Blocks; prompts | Brick, Unpluq, Jomo, ScreenZen strict | Wait, shake, tap pattern, blank scroll, walk | NFC tag / QR / steps / timer | Varies | Brick: message "This is a Distraction"; otherwise neutral |
| Toxic Coach / FURY / Kickmyass / HARSH | Alarm + notifications | Partial (Toxic Coach focus timer; others mostly remind) | Wake-up missions (shake, math, type) | Missions | Streaks/XP | **Yes — tiered roasts, mercy mode** |
| Faahh | Idle sound roast | No | Repeat nagging | Slap/acknowledge | Minimal | Sound-based "roasts" |
| **StillOnTask (target)** | **Contextual nudge cards + notifications** | **Optional block at limit (app/game overlay; site via Overstay)** | **Breathing pause / "why are you here?" optional** | **Typed escalating sentence + cooldown + strict per rule** | **Today/7/30 days, give-ins, streaks** | **Graded, context-aware, rotatable, mercy mode** |

### 4.3 Pricing and platforms (verified December 2026)

| Tool | Model | Current price | Free tier / trial | Platforms |
|---|---|---|---|---|
| Cold Turkey Blocker | One-time | **$45** Pro (Free tier exists); Micromanager Pro ~$18–19; Writer ~$9 | Free tier + 7-day Pro trial | Win, macOS |
| Freedom | Subscription + lifetime | **$8.99/mo; $39.99/yr ($3.33/mo); $99.50–$199 lifetime** | Free: Start Now sessions ≤2 h; 7-day yearly trial | Win, macOS, iOS, Android, Chromebook |
| FocusMe | Subscription + lifetime | **$17.95/mo; $119.40/yr; $449 lifetime** | 14-day trial (no card) | Win, macOS, Linux, Android, iOS |
| Opal | Subscription + lifetime | **$19.99/mo; $99.99/yr; $399.99 lifetime** | Free: 3 rules; 1-week trial | iOS, iPadOS, Android, macOS (no Windows) |
| Session | Subscription | **$4.99/mo; $39.99/yr** | Free tier; 7-day trial | macOS, iOS |
| SelfControl | Free OSS | **$0** | n/a | macOS |
| DigitalZen | Subscription + lifetime | **$3/mo (annual); $119 lifetime** | 14-day trial | Win, macOS, Linux, Android |
| Gaming Reset | Pay-for-overage | **$0 in-limit; ~$5/extra hour; $8/confirmed tray exit** | 2 days | Windows |
| RescueTime | Subscription | **$9/mo ($7/mo annual); Solo+ $15 ($12 annual); Team $12 ($10)** | Lite free (2 weeks history); 14-day trial | Win, macOS, iOS, Android |
| ActivityWatch | Free OSS | **$0** | n/a | Win, macOS, Linux, Android |
| ManicTime | One-time + cloud | **$87/licence (1 yr updates); cloud $9–$20/mo ($7–$15 annual)** | Free Windows tier; 30-day trial | Win, macOS, Linux, Android, iOS |
| Timing | Subscription | **$11/mo ($9 annual); Expert $14 ($11); Connect $20 ($16)** | 30-day trial | macOS, Windows 11 (24H2+) |
| Rize | Subscription | **$12.99/mo ($9.99 annual); Pro $28.99 ($23.99); Team $39.99/seat** | 7-day trial | macOS, Windows |
| Toggl Track | Freemium | **$9–$16/user/mo annual** | Free for small teams | Web, desktop, mobile |
| Clockify | Freemium | **$3.99–$11.99/seat/mo annual** | Free up to 5 users | Web, desktop, mobile |
| TimeWell | One-time | **$5.90 → $9.99 → $12.98 one-time** (price rises) | 7 days full | Windows only |
| StayFree | Free | **$0** on Windows (no ads/IAP) | Free | Win, macOS, Linux, Android, iOS, browsers |
| Microsoft Family Safety | Free | **$0** | n/a | Windows, Xbox, Android (child accounts) |
| LeechBlock NG | Free OSS | **$0** | n/a | Firefox, Chrome, Edge, Chromium |
| StayFocusd | Free | **$0** | n/a | Chrome |
| BlockSite | Freemium | **$14.99/mo; $47.88/yr; $71.82/2 yr** | Free: 1 rule | Chrome/Edge/Firefox, iOS, Android |
| Overstay | Free OSS | **$0** (MIT) | n/a | Chrome, Edge, Brave, Firefox 140+ |
| one sec | Freemium + lifetime | **$3.99/mo; $19.99/yr; $99.99 lifetime** (App Store $6.99/mo) | Free for 1 app | iOS, Android, Mac, browser extensions |
| Jomo | Subscription + lifetime | **$5.99/mo; $29.99/yr; $99.99 lifetime** | Free: 1 session/limit/budget | iOS, iPadOS, macOS |
| ScreenZen | Free + tips | **$0 blocking; Practice $3.99/$6.99/mo; Halo $49** | Free core | iOS, Android, Mac, Windows (reported) |
| Brick | Hardware | **$59** once; no subscription | — | iOS, Android |
| Unpluq | Subscription + Tag | **$6.99/mo; $59.99/yr; Tag $26.50; $29–$81 bundles** | Free: 2 apps, 1 schedule | iOS, Android |
| Forest | Freemium | **$5.99/mo; $35.99/yr** (Plus); Pro discontinued | Free with ads | iOS, Android, browser ext. |
| Beeminder | Free + pledges + premium | **Pledges $5–$7,290**; premium **$8/$16/$81 per month** | Free core | Web, iOS, Android |
| stickK | Free + stakes | Personal contracts free; stakes paid on failure | n/a | Web, iOS, Android |
| Focusmate | Freemium | **$8/mo annual; $12/mo monthly** | 3 sessions/week | Web/app (video) |
| Faahh | One-time | **$5** (list $15) | — | Win, macOS, Linux |
| Petto | Subscription | **₹199/mo** (~$2.40) | 24-hour full trial | Windows |
| **StillOnTask (recommended)** | Free / one-time Pro | **Free core; Pro ~$9–$19 once (hypothesis)** | Free core | **Windows 10/11** (+ Overstay bridge) |

### 4.4 Footprint, privacy, startup and privilege

| Tool | Footprint evidence | Where data lives | Account needed | Auto-start behavior | Admin / elevation | Signing / AV notes |
|---|---|---|---|---|---|---|
| Cold Turkey | No official figure; competitor claims 25 MB+ bundle; release notes cite RAM reduction and CPU fixes | Local only | No | Tray UI "Open on startup"; blocking works regardless | **Admin required** | Native Windows service |
| Micromanager | No figure | Local | No | Tray/background | Admin (elevated install) | Native |
| Freedom | Competitor claims 40 MB+ | Vendor cloud (sync) | Yes | Reported unreliable; scheduled sessions need app recently open | Likely per-user | Native + VPN/Screen Time on mobile |
| FocusMe | No figure | Local + account sync by default when signed in; optional cloud Coach | No for local; yes to sync | Extra Protection Service keeps it running through restarts (Enforced Mode) | Enforced Mode needs elevation/service | Native |
| Opal (Mac) | No figure | On-device per device | Yes (phone-first) | Must be open to track; no background service | No | Masks |
| Session | **151.6 MB** (Setapp) | Account + cloud sync | Yes for Pro | Menu bar (not verified) | No | Masks |
| SelfControl | Tiny | Local (hosts) | No | Persistent block agent | Admin to install/run | Open source |
| RescueTime | **~50–80 MB RAM, 1–2% CPU** (review); 40–160 MB range | Vendor cloud | Yes | Assistant must run; startup configurable | No | Signed installer |
| ActivityWatch | Server ~70 MB + watchers (2019); DB ~200 MB/yr | Local SQLite; optional folder sync | No | "Start at login" checkbox (off by default for aw-qt) | No | **Windows builds unsigned; Smart App Control can block** |
| ManicTime | No figure | Local; self-hosted server optional; cloud plans | Only for cloud | Windows client (startup not verified) | No | Signed commercial |
| Timing (Win) | **~250 MB RAM (up to ~600 MB), 500 MB disk**, ~107 MB runtime download | Local; optional sync/cloud | For sync/licence | **Starts with Windows by default**; keeps tracking when window closed | No | Signed commercial |
| Rize | No figure | Vendor cloud | Yes | Background app (not verified) | No | Commercial; SOC 2 in progress (Enterprise) |
| TimeWell | "~0% CPU in Efficiency mode"; no RAM figure | Local DB; no telemetry | No | **Starts with Windows** | No | Commercial |
| StayFree | Native Store app; no figure | Local without account; optional sync | Optional | Not verified | No | Microsoft Store |
| Gaming Reset | No figure | Local settings/blocks; daily totals to cloud | Yes | User chooses | No | Microsoft Store; no injection/driver |
| Overstay | **771.8 KB Chromium build** (31 files) | `browser.storage.local` only; no network | No | Browser-managed service worker | No | Store listings pending |
| LeechBlock NG | Small extension | Local (experimental sync optional) | No | Browser-managed | No | Open source |
| StayFocusd | **9.89 MiB** package | Local + disclosed data sharing (opt-out) + sync | Optional for sync | Browser-managed | No | Chrome Web Store |
| BlockSite | Extension + apps | Vendor service | Yes for sync/premium | Browser-managed | No | Commercial |
| one sec | No figure (mobile/extension) | Account for Pro | Yes for Pro | Mobile OS integrations / extension | No | Commercial |
| ScreenZen | 228.1 MB iOS app | Local + account optional | No | Mobile OS integrations | No | Commercial |
| Brick | 2×2 in, 3.17 oz puck; app size not listed | Local/account (not verified) | Yes (account to link Brick) | Manual tap or schedules | No | Hardware |
| Faahh | Claimed **<15 MB bundle**; native Win32/macOS | Local; "no cloud, no logs" | No | **Run at login** | No | Native; Dodo Payments |
| Petto | No figure | **Gemini cloud** | No sign-up; Google sign-in for Pro | Taskbar app | No | Early-stage |
| **StillOnTask (target)** | **Installer <10 MB, idle RAM <30 MB (stretch <20 MB), ~0% CPU, <10 MB data/yr** | **Local only; no network** | **No** | **On by default, configurable; starts before login UI settles; never needs to be opened** | **No by default; optional elevated strict mode later** | **Code-signed installer; Smart App Control clean; no injection** |

### 4.5 Configurability and bypass resistance (analyst ratings, 0–5)

Ratings are judgment calls from the documented features above, intended for relative comparison only.

| Tool | Rule depth | Schedules | Per-context budgets | Unlock friction | Anti-bypass / strictness | Extensibility | Overall "configurable as fuck" |
|---|---|---|---|---|---|---|---|
| Cold Turkey Blocker Pro | 4.5 | 5 | 4 | 5 | 5 | 2 | 4.5 |
| FocusMe | 5 | 5 | 5 | 5 | 5 | 2.5 | 5 (at a price) |
| Freedom | 3 | 4 | 2 | 4 | 4 | 1 | 3 |
| Opal | 3.5 | 4 | 3 | 4 | 4 (phone) / 1.5 (Mac) | 1 | 3 |
| DigitalZen | 4 | 4 | 4 | 4 | 4.5 | 2 | 4 |
| RescueTime | 3 | 3 | 2.5 | 2 | 2 | 3 | 3 |
| ActivityWatch | 4 (regex, API) | 1 (no blocking) | 1 | n/a | 0 | 5 | 3.5 (for coders) |
| LeechBlock NG | 4.5 | 5 | 4 | 4.5 | 3.5 | 2 | 4.5 (sites only) |
| StayFocusd | 3.5 | 4 | 3 | 3.5 | 3 | 1 | 3.5 |
| TimeWell | 3 | 3 | 4 | 2 | 2 | 1.5 | 3 |
| StayFree | 3.5 | 4 | 4 | 4 | 3 | 2 | 3.5 |
| Overstay | 3 | 4 | 4 | 4.5 | 4 | 1.5 | 3.5 |
| **StillOnTask (target)** | **5** | **5** | **5** | **5** | **4 (opt-in hard mode)** | **4 (JSON rules, CLI/API)** | **5** |

### 4.6 Personality and nudge design

| Tool | Tone dial | Escalation | Context-aware copy | Mercy / off switch | Cadence / anti-habituation |
|---|---|---|---|---|---|
| CARROT Weather | 5 personalities incl. Professional (off) + profanity toggle | None | Weather context | Professional = off | None |
| Duolingo | Mascot voice; varied tone | Streak pressure | Streak/name | Ignore/archive | Bandit-tested tone variation |
| Toxic Coach | Mild / Spicy / Savage / Uncensored | Yes (closer to deadline = harsher) | Goal + excuse reply | **Mercy mode** (24 h) | By deadline |
| FURY | Firm → Brutal | Hourly lines | Topic-based | Choose battles | Hourly widget rotation |
| Kickmyass | 5 boss personas | Yes (day 1 → day 6) | Task + ducking streak | Cancel | Escalates on ducking |
| HARSH | Passive-Aggressive / Drill Sergeant / No Mercy | Tiered | Topic-based | Free tier | Up to 5/day, scheduled |
| ZeroExcuses | Gentle → "Destroy My Ego" | Yes | Task/streak | Custom punishments | Not documented |
| Faahh | Sound packs + custom MP3 | Repeat mode | Idle time only | Turn off | Interval |
| Petto | 5 pets / personalities | Pet reactions | Claims screen context | Unknown | Unknown |
| Cold Turkey / FocusMe / Opal / StayFree / TimeWell | None | None | None | n/a | n/a |
| Overstay | One guilt-trip voice | Longer sentence per unlock | Limit + time left | Strict mode | Give-in counter |
| **StillOnTask (target)** | **Off / Calm / Snark / Savage / Unhinged (+ profanity, language, custom lines)** | **Tied to real behavior (over budget, repeated opens, late night, streak)** | **Yes: app/site/game name, minutes, time of day, unlock count, "times you gave in"** | **Mercy mode (24 h / rest of day), snooze, quiet hours** | **Rotating line pools, frequency caps, cooldowns, weekly reconfiguration prompt** |

---

## 5. User sentiment: what people love and hate

Recurring themes from Trustpilot, app-store and extension reviews, Hacker News threads, Reddit excerpts (as reproduced by aggregators), forum posts, and HCI studies. Quotes are verbatim as captured by the linked source; Reddit/HN handles in the aggregators are masked.

### Theme 1 — "It works, until it doesn't": reliability and collateral damage

Hard blockers win loyalty when they work and generate the loudest anger when they misfire.

- Cold Turkey's Trustpilot page sits at **3.8/5 from 88 reviews**, with **67% five-star and 23% one-star** reviews. Recent one-star titles and lines include *"Gets half of the job done"* — *"the 'Please enable ____ extension!' keeps going off every few seconds even though all my extensions are enabled"* (Jayden, AU, 30 Nov 2026) — and *"Cold Turkey quickly turns into the worst Malware you can possibly have… it didn't block the things I asked it to block"* (Michael Windsor, US, 4 Oct 2026) ([Trustpilot](https://www.trustpilot.com/review/getcoldturkey.com)).
- Tooltivity's review of 500 store reviews found **12 of 47 low reviews** describe the browser being closed by mistake, and the desktop-app "watchdog" (which closes the browser when it thinks the extension is missing) misfired for a noticeable group of Chrome/Brave/Mac users through much of 2025; literal keyword rules also blocked innocent URLs ([Tooltivity](https://tooltivity.com/extensions/cold-turkey-blocker)). A competitor's review quotes Trustpilot users: *"I started a block on a Chrome website for 7 days and for this whole period I could not access Chrome"* and *"Since installing Cold Turkey, my MacBook hasn't been working properly. Simple programs can take up to 10 minutes to open"* ([Hugo review](https://www.tryhugo.app/blog/cold-turkey-review-2026) — competitor source).
- StayFocusd's recent reviews have slid: Tooltivity measured the last 100 reviews at **3.42★** (from a 4.65★ peak), with "stops working or loses state" the top negative theme (28 mentions, 64% negative). Examples: *"I've used this extension for 8 years, and it worked great.... Until the updates and bug fixes seemingly stopped, and the extension started going rogue"* (1★, 8 Feb 2026); *"I liked it while it worked, but it randomly stopped working"* (3★, 4 Dec 2026); *"extension causes browser slow-down and is easy to disable"* (3★, 6 Jan 2026) ([Tooltivity](https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer/advisor), [Chrome-Stats](https://chrome-stats.com/d/laankejkbhbdhmipfmgcngdelahlfoji/reviews)).
- Opal's Mac app is officially *"not yet as robust as my iPhone app"* and must stay open to track; reviewers document a bypass bug, no Firefox support, no history, and no cross-device sync ([Opal Help Center](https://help.opalapp.com/article/how-do-i-use-the-mac-app), [Hugo review](https://www.tryhugo.app/blog/opal-app-review-2026)).

**So what for StillOnTask:** reliability is the product. Never close, kill, or hold the user's browser hostage; fail soft (a missed nudge is better than lost work); make auto-start verifiable ("running since boot"); ship signed binaries and a visible health indicator.

### Theme 2 — "Works for a week, then I ignore it": habituation and willpower

This is the most consistent complaint across every category — blockers, trackers, and nudgers alike.

- Hacker News, on "noprocrast"-style limits: *"Scheduled or ad-hoc downtimes for apps … just train you to hit the 'Ignore limits for the next X minutes' button"* and *"'Screen time reports' … feels more like a guilt trip than an actual anti-procrastination measure. You know where your time has gone, but not how to fix it."* ([Ask HN, 2020](https://news.ycombinator.com/item?id=24761297)).
- Hacker News, on blocking tricks: *"Technical tricks (blocking apps, websites, or DNS) are unfortunately too gimmicky because it's so easy to bypass. And personally I had no results with those."* ([HN, 2022](https://news.ycombinator.com/item?id=32583257)).
- Reddit: *"Deleting apps and paying for blockers like Freedom or Jomo will always fail. Why? Because software cannot restrict software when the brain knows the bypass code."* and *"I've even paid for apps like Freedom and Jomo to set limits, but I always end up bypassing them"* ([r/digitalminimalism, Apr 2026, via trustmebro](https://www.trustmebro.reviews/p/freedom-d282b75e)).
- Cold Turkey: *"Whenever I used cold turkey, the real problem was I always found a way to circunvent it unless I was too restrictive. Whenever I was too restrive, the blocks would get in the way of productive mode."* ([r/productivity, Jul 2026, via trustmebro](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)); *"you can just edit your clock time to mitigate Cold Turkey … and so, eventually, the cravings become enough that I do so"* ([HN, Oct 2025, same source](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)).
- Trackers: *"I had a love & hate relationship with Rescue Time. Just because one can track something does not mean it is easy to change behaviour. Diagnosis is not (yet) a treatment."* ([HN, Sep 2020, via trustmebro](https://www.trustmebro.reviews/p/rescuetime-6915cb8e)); *"I've got months of ActivityWatch data and honestly I mostly... don't look at it"* ([r/ActivityWatch, via Knowledgework](https://knowledgework.ai/guides/activitywatch-review)).
- Evidence: HabitLab's CHI 2021 analysis of 8,000+ users found people start with high-challenge interventions, then slide to easier ones — **73% of 1,240 users chose "no intervention" by their 200th visit** ([Not Now, Ask Later](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695)). Static interventions decline in effectiveness; rotating them increased effectiveness but also uninstalls unless explained ([Rotating Online Behavior Change Interventions](https://dl.acm.org/doi/10.1145/3274364)). A survey of 273 higher-education students found circumvention (*"used to just extend the limit time"*, *"find other ways … opening the app on my tablet"*), negative emotions, and notification annoyance among the top reasons for quitting ([Springer, 2023](https://link.springer.com/article/10.1007/s10639-023-12198-2)). one sec's 13.4-week study of 1,039 users found users take breaks from interventions and rebound quickly ([CHI 2024](https://dl.acm.org/doi/10.1145/3613904.3642370)).

**So what for StillOnTask:** anti-habituation must be a first-class feature: rotating phrasings and tones, weekly "want to change your rules?" prompts (nudge-reconfiguration prompts raised user–nudge interaction from 29.7% to 58.5% in a 2026 quasi-experiment, [PMC](https://pmc.ncbi.nlm.nih.gov/articles/PMC13123756/)), visible give-ins, gradual strictness, and friction that is annoying enough to interrupt autopilot but never punitive enough to trigger a defiant uninstall.

### Theme 3 — Subscription fatigue and billing betrayal

- Opal's own forum: *"I have never seen any app cost 99.99/year.… That is almost as much as NETFLIX"* (Apr 2024); *"€100 a year or €450 for lifetime access for essentially an app blocker feels excessive"* (Jan 2025); *"Without the paid version it's annoying constantly clicking on things you can't access, but I can't afford the paid version"* (Feb 2026) ([Opal community](https://community.opalapp.com/t/pricing-is-too-high/3246)).
- Freedom: *"Free tier only allows setting blocking for 2 hours. So much for preventing addictive app use. The subscription model is killing the internet"* (Trustpilot, 12 Oct 2026) ([Trustpilot](https://www.trustpilot.com/review/freedom.to)). An analysis of 300 recent App Store reviews found 23% rated 1–3★, with **pricing/subscription mentioned in 47%** of those low reviews and bugs in 45% ([Revunda](https://revunda.xyz/apps/reviews/freedom/)).
- RescueTime: *"Refused a full refund, avoid. My annual plan auto-renewed ($78)"* (2 Dec 2026); *"Buggy app and absurdly high unwanted subscription charge"* ([Trustpilot](https://www.trustpilot.com/review/www.rescuetime.com)); *"they just changed their paid subscription terms without warning, taking away features I've been working with for at least a year"* ([r/productivity, Apr 2026, via trustmebro](https://www.trustmebro.reviews/p/rescuetime-6915cb8e)).
- The other side: Cold Turkey *"for my system i bought cold turkey on student discount absolutely worth every penny"* ([r/GetStudying, Aug 2026](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)); *"This program blocks websites and only needs a one-time payment"* ([r/CPA, May 2026](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)). TimeWell and DigitalZen market one-time pricing as a feature; Brick's "$59, no subscription ever" is central to its appeal ([Tom's Guide](https://www.tomsguide.com/phones/brick-review)).

**So what for StillOnTask:** free core + one-time Pro; no auto-renewing trial; no "lifetime" price that is really a 3-year subscription; say "no subscription, ever" on the tin.

### Theme 4 — Privacy: cloud, URLs, window titles, and corporate ownership

- RescueTime, 2018: *"With all the privacy issues lately, I finally realized how much data I'm sending RescueTime… A breach of the RescueTime database would be insanely invasive"* ([HN](https://news.ycombinator.com/item?id=18417691)).
- RescueTime's 2021 Launch HN thread is a masterclass in this objection: *"It amounts to the single most invasive spy tool you could possibly install, since it's literally tracking every single thing I do"* (dbingham); *"I was a paying customer, but eventually got uncomfortable with the remote data and cancelled my subscription"* (stonedge); *"I would gladly use a local-only version"* (TeMPOraL). The founder replied they wanted to move away from requiring a remote server ([HN](https://news.ycombinator.com/item?id=28683597)).
- RescueTime Trustpilot: *"for an app that tracks what you do on your computer, this already feels uncomfortable"* ([Trustpilot](https://www.trustpilot.com/review/www.rescuetime.com)).
- StayFocusd: the store listing discloses handling of web history, user activity, and website content, with consent sought to share de-identified browsing data with Sensor Tower; Tooltivity's review counts privacy/data handling among negative themes, including a review claiming a sync feature "REQUIRES you give them FULL READ ACCESS to your Gmail email inbox" (a user claim, not independently verified) ([listing](https://chromewebstore.google.com/detail/stayfocusd-%E2%80%93-website-bloc/laankejkbhbdhmipfmgcngdelahlfoji), [Tooltivity](https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer/advisor)).
- Even local-first ActivityWatch draws caveats: open local server, unencrypted DB, no audit, unsigned Windows binaries ([Knowledgework](https://knowledgework.ai/guides/activitywatch-review), [downloads](https://activitywatch.net/downloads/)).

**So what for StillOnTask:** "local-first" is necessary but no longer sufficient. The trust story must be concrete: no network code, no accounts, aggregate-only storage (hourly seconds per app/domain/game), signed installer, no admin by default, published privacy tests, and an easy "delete everything" button.

### Theme 5 — Too heavy, needs admin, feels like malware

- Cold Turkey's own guide: *"Do I need admin rights? Yes, there's no way around this."* ([user guide](https://getcoldturkey.com/support/user-guide/)). Trustpilot reviews call it hard to remove and system-intrusive; a competitor's review quotes *"Felt like I downloaded a virus, not a helpful tool"* and describes slow Macs and browser lockouts ([Hugo](https://www.tryhugo.app/blog/cold-turkey-review-2026)).
- Footprints: Timing for Windows **~250 MB RAM** (up to ~600 MB) and 500 MB disk ([Timing](https://timingapp.com/help/windows/system-requirements)); Forest **865.3 MB** and ScreenZen **228.1 MB** on the App Store ([Forest](https://apps.apple.com/us/app/forest-focus-for-productivity/id866450515), [ScreenZen](https://apps.apple.com/us/app/screenzen-screen-time-control/id1541027222)); ActivityWatch's server ~70 MB in 2019 ([forum](https://forum.activitywatch.net/t/low-level-performance-measurements/343)); RescueTime had a community thread titled *"CPU stays at 75-85%"* ([RescueTime community](https://community.rescuetime.com/t/cpu-stays-at-75-85/743)).
- ActivityWatch is unsigned on Windows and blocked by Smart App Control unless the user disables it system-wide ([downloads](https://activitywatch.net/downloads/)).

**So what for StillOnTask:** "featherweight" is a real, provable differentiator if StillOnTask ships at <10 MB installer and <30 MB idle RAM. Treat those numbers as product requirements and publish them on the landing page next to Timing and Forest.

### Theme 6 — Rigidity and context blindness: "YouTube is fine for study, but not for rabbit holes"

- A competitor's Cold Turkey review puts the problem bluntly: *"youtube.com is either blocked or it isn't. There's no 'YouTube is fine because I'm watching a tutorial but not fine because I'm in a rabbit hole.'"* ([Hugo](https://www.tryhugo.app/blog/cold-turkey-review-2026) — competitor source, but the complaint is widely echoed).
- Survey quotes from students: the tool would *"block apps I needed when studying, e.g. YouTube"*; *"I use my phone to listen to music whilst I work and the app interferes with that"* ([Springer, 2023](https://link.springer.com/article/10.1007/s10639-023-12198-2)).
- Old HN complaint about domain-level blocking: blocking `youtube.com` or `plus.google.com` "tends to block other parts of Google (including Search and Docs), which is a big dealbreaker" ([HN, 2012](https://news.ycombinator.com/item?id=4664315)).
- On Windows, per-site control does exist — FocusMe (paid, cloud-sync), Cold Turkey Pro ($45, per-block allowances), TimeWell (one-time, domain-only), StayFree (free, extension-bound) — but the complaint is that it is fragmented: the tools that offer it are paid/cloud, extension-dependent, or shallow, and none pairs per-site budgets with game awareness, deep rules, and personality in one local monitor. Cold Turkey's Free tier is website-only; app blocking and allowances are Pro. StayFocusd shares one daily allowance across a group; StayFree's site rules need its extension.

**So what for StillOnTask:** model *contexts*, not just domains: app vs site vs path vs game vs group; allow exceptions by time window, by referring context, and by "work mode"; let rules say "YouTube counts toward Entertainment except during Study hours, when only Shorts count."

### Theme 7 — Nudge tone: annoying, cringe, shame, notification fatigue

- StayFocusd's confirmation pop-ups split users down the middle: *"Would be nice if changing options didn't require 50 popups treating me like i am retarded"* (2★, 6 Dec 2026) versus *"i love that every time you want to change time limits, it threatens you like 20 times"* (5★, 22 Dec 2026) and *"this may start a thermonuclear war still wanna continue"* (5★, 17 Dec 2026) ([Chrome-Stats](https://chrome-stats.com/d/laankejkbhbdhmipfmgcngdelahlfoji/reviews)).
- Opal: users describe feeling "locked out of their own device" and "grounded rather than empowered"; gamification elements (gems, leaderboards) are called clutter by some ([trustmebro summary](https://www.trustmebro.reviews/p/opal-79b18a0e)).
- Duolingo: *"I'm getting tired of these passive-aggressive reminders"*; parents complain the app makes children cry; commentators warn shame-based marketing evokes guilt and a defensive response ([EL PAÍS](https://english.elpais.com/lifestyle/2024-12-22/we-havent-seen-you-in-a-while-duolingos-passive-aggressive-strategy-for-keeping-users-hooked.html)).
- Research: "Computers as Bad Social Actors" documents guilt-tripping, pushiness, mothering, and passive-aggression as manipulative anti-patterns users resent ([CSCW 2024](https://dl.acm.org/doi/10.1145/3653693)); a 2026 CHI EMA study found positive framing raised willingness to re-engage while negative "scolding" messages reduced it — which the authors read as avoidance rather than course correction ([CHI 2026](https://dl.acm.org/doi/full/10.1145/3772363.3799089)); "When Humor Backfires" found aggressive humor mismatched to an entertainment device's role reduced trust and usage intentions ([SIGHCI 2024](https://aisel.aisnet.org/cgi/viewcontent.cgi?article=1007&context=sighci2024)); and a 2026 study of humorous vs factual feedback found humor buffers negative affect only when it resonates — otherwise it can be worse than neutral ([T&F 2026](https://www.tandfonline.com/doi/full/10.1080/0144929X.2026.2719738)).
- The phone roast category already ships the guardrails that make this workable: Toxic Coach — *"It roasts your excuses, never you"*, mild → spicy → savage → uncensored, and **Mercy mode** where "being sick never gets roasted" ([Toxic Coach](https://toxiccoach.com/)); HARSH gates "No Mercy" (full profanity) behind an 18+ confirmation ([HARSH](https://harshapp.com/)); Kickmyass breaks character to surface crisis resources ([Kickmyass](https://kickmyass.io/)).

**So what for StillOnTask:** tone must be a dial the user owns (default gentle), profanity double opt-in, roast behavior not identity, mercy mode, quiet hours, frequency caps, and rotation. The humor should be a reward for engagement, never a reason to uninstall.

### Theme 8 — Cross-device promises vs desktop reality

- Freedom: *"Doesnt automatically run when you open your pc, which means you have to activate it all the time, which makes it easy to avoid doing that, cant recommend it"* ([Trustpilot](https://www.trustpilot.com/review/freedom.to)); scheduled sessions allegedly do not start until the app has been opened recently ([JustUseApp](https://justuseapp.com/en/app/1269788228/freedom-block-distractions/reviews)).
- Opal: no Windows; Mac must be open; no Firefox; no sync of rules or screen time ([Help Center](https://help.opalapp.com/article/how-do-i-use-the-mac-app)).
- Cold Turkey: no mobile, no Linux; 21 of the low reviews analyzed by Tooltivity ask for a mobile version ([Tooltivity](https://tooltivity.com/extensions/cold-turkey-blocker)).
- Brick: "doesn't touch your desktop or laptop" ([GMA](https://www.goodmorningamerica.com/shop/story/brick-review-134547488)).

**So what for StillOnTask:** do not promise "everywhere". Promise "always on, on your PC" and make it true: starts with Windows before the user can open a distraction, survives reboots, visible in the tray, no dependence on the dashboard being opened. Overstay covers the browsers; phone is out of scope.

### Theme 9 — What users genuinely love (features to emulate)

- **Unbypassable when they want it.** Freedom reviews: *"This is the only app I've found that truly makes it impossible to override the safeguards you've put up for yourself"* ([Unscroll](https://www.unscroll.io/alternatives-to/freedom-screen-time-app)); Cold Turkey's Reddit sentiment is **85% positive across 213 mentions** ([trustmebro](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)).
- **One-time price and privacy.** Cold Turkey's recurring praise is "privacy respecting (non-cloud) and non-subscription… an old-fashioned desktop application" ([HN, Aug 2022, via trustmebro](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)).
- **Clever friction with humor.** StayFocusd's typed paragraph and fake-nuclear warnings are quoted fondly even in mixed reviews: *"the thing where you have to type a whole paragraph about procrastination perfectly to disable it, is so clever"* ([Tooltivity](https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer/advisor)).
- **Physicality.** Brick: *"I've reviewed 105 gadgets this year, but the $59 Brick came out on top"* ([Tom's Guide](https://www.tomsguide.com/phones/ive-reviewed-105-products-this-year-and-the-best-one-costs-less-than-usd60-has-zero-controls-and-no-battery-heres-why-the-brick-is-my-top-product-of-2026)).
- **Being known over time.** RescueTime: *"I look at any day in time and see what apps I was using, what sites I visited… I don't even need to think about it but the data is all there"* ([r/Notion, Jul 2025, via trustmebro](https://www.trustmebro.reviews/p/rescuetime-6915cb8e)).
- **A pause that feels like care, not punishment.** one sec's design frictions reduce openings (36% turn-backs, 57% fewer opens in the six-week study) ([Unrotten](https://unrotten.app/blog/screenzen/), [CHI 2024](https://dl.acm.org/doi/10.1145/3613904.3642370)).

---

## 6. White space and differentiation

### 6.1 Seven unmet needs, with evidence

**1. Unified cross-context awareness in one tiny local process.**
Sites almost always require an extension (StayFree, ActivityWatch, RescueTime, Cold Turkey; Rize on Windows), games are treated as generic apps or ignored, and footprint ranges from roughly 50–80 MB (RescueTime) to ~250 MB (Timing for Windows). No consumer tool observed combines app + exact domain across browsers + game identity + idle/audio awareness in a single signed local backend under 30 MB. StayFree (free, Sensor Tower) already covers apps/games/sites via extension and TimeWell covers apps/domains locally — so the gap is the *combination* of true local-first independence, game-awareness, path-level control via Overstay, and personality, not any single capability. **Fit: high.**

**2. Graded, context-aware humor/roast nudges on desktop.**
Desktop "roast" apps are novelty: Faahh is an idle soundboard that is "not a blocker" ($5); Petto is a cloud-Gemini pet; TouchGrass Duck and FocusDuck are near-zero-star GitHub experiments; Sharminda is an opaque Store listing. Phone roast apps have intensity tiers and mercy modes but only know goals, alarms, and streaks. Nobody pairs "knows you're on X at 2pm on a Tuesday" with a tone dial. **Fit: very high.**

**3. Extreme configurability with sane defaults and shareable recipes.**
LeechBlock NG proves people will tolerate a dense options page for depth — but it has no dashboard, no personality, and is browser-only. Cold Turkey and FocusMe are deep but rigid and heavy. TimeWell and StayFree are preset-friendly but shallow. ActivityWatch is extensible only through regex and code. Nobody offers rules-as-data (context × schedule × budget × action × tone), shareable presets, dry-run, and an "explain why this fired" debugger in a consumer-friendly package. **Fit: high.**

**4. Games for adults that work with controllers.**
Family Safety and Steam Families are child-account tools ([Gaming Reset guide](https://gamingreset.com/writing/how-to-limit-gaming-time-on-pc)); Cold Turkey's allowance countdown under-counts controller play; Gaming Reset is a real, thoughtful game-only entrant but requires an account, sends daily totals to the cloud, charges per extra hour/exit, and does not see apps or sites. FocusMe, DigitalZen, and StayFree can block games but offer no game-aware nudge personality and little session-aware flow ("one more match"). **Fit: high, if detection is robust and anti-cheat-safe.**

**5. Local-first privacy with credible engineering.**
Hacker News rejected RescueTime's cloud model for years; FocusMe syncs plan and usage totals by default when signed in; StayFocusd and StayFree are Sensor Tower companies; ActivityWatch's Windows builds are unsigned and its local server is open by default; Opal and Freedom require accounts. Cold Turkey, TimeWell, Brick, and Overstay show local-only sells, but the bar is now "local + signed + tiny + no admin + no telemetry". **Fit: high.**

**6. Overstay synergy: browser extension + desktop monitor as one system.**
Cold Turkey and Freedom both pair a desktop app with browser coverage; Overstay + StillOnTask is the privacy-first version of that pair, with the browser half already built, tested, and under 1 MB. Overstay's escalating typed-sentence unlock and give-in counter are distinctive and can become system-wide mechanics; StillOnTask supplies the desktop eyes (apps, games, other browsers) and the personality that an extension cannot deliver outside the browser. **Fit: unique.**

**7. An anti-habituation engine ("still works after week one").**
Static blockers and static notifications decay (73% slide to no-intervention in HabitLab; one sec users take breaks and rebound; reconfiguration prompts doubled nudge interaction). No incumbent systematically rotates phrasings, throttles ignored notifications, schedules weekly rule check-ins, or turns the give-in log into an adaptive strictness ladder. **Fit: high and cheap to build.**

### 6.2 White-space scorecard

Scores are analyst judgment (0–5) from §4; "gap" = 5 minus the best incumbent score.

| Need | Best incumbent today | Incumbent score | Gap | StillOnTask right to win |
|---|---|---|---|---|
| Unified app + site + game + idle awareness | StayFree (free; extension for sites; idle cap), FocusMe (paid, cloud sync) | 4.0 | 1.0 | **Strong** — via Overstay bridge + native game/idle detection, local-only |
| Graded personality / roast | Phone roast apps (context-blind); desktop toys (Faahh, Petto) | 1.5 | 3.5 | **Very strong** — nobody does context-aware desktop roasting |
| Config depth + sane defaults + shareable recipes | LeechBlock NG (sites only), FocusMe/Cold Turkey (deep, rigid) | 4.0 | 1.0 | **Strong** — rules engine + presets + debugger |
| Games for adults (controller-safe) | Gaming Reset (games only, cloud account, fees) | 4.0 | 1.0 | **Strong** — game-aware budgets inside a cross-context tool |
| Local-first trust (no account, signed, no admin) | Cold Turkey (admin, local), TimeWell (local, Windows only) | 4.5 | 0.5 | **Moderate** — must earn with signing, tests, transparency |
| Featherweight footprint | Overstay (772 KB), TimeWell (~0% CPU), ActivityWatch (~70 MB) | 4.5 | 0.5 | **Moderate** — must be measured and published; <30 MB target |
| Overstay synergy | Nobody has this pair | 0 | 5.0 | **Unique** — existing code, users, and trust |
| Anti-habituation / adaptation | Nobody systematically; Overstay counts give-ins | 1.5 | 3.5 | **Strong** — rotation, reconfiguration prompts, adaptive cadence |
| One-time/free pricing | Cold Turkey, TimeWell, DigitalZen, one sec lifetime | 4.5 | 0.5 | **Moderate** — table stakes in this niche, not a moat alone |

### 6.3 The three jobs StillOnTask should own

1. **"Catch me in the act."** In-the-moment, context-aware interruption before a 5-minute check becomes a 50-minute hole (something trackers can't do and blockers do too bluntly).
2. **"Let me tune it exactly how my brain works."** A rules engine and tone dial that treat the user as an adult who knows their own failure modes.
3. **"Never leave my PC — and never spy on me."** Always-on, featherweight, signed, local-only, zero-account software the user forgets is running until it speaks.

The fourth, supporting job: **"Make me laugh while it does it."** That is the marketing hook, the shareability engine, and the reason people will tolerate being interrupted.

---

## 7. Positioning recommendation

### 7.1 Positioning statement

> **For Windows users who lose hours to apps, sites, and games and have outgrown both dumb blockers and passive dashboards, StillOnTask is a featherweight, local-first attention monitor that sees which app, which site (in any browser), or which game is in front of you, enforces rules you designed, and nudges you back with a personality you choose — from a gentle "hmm? what are you doing?" to a fully opted-in roast. Unlike Cold Turkey, FocusMe, or Freedom, it needs no admin rights, no subscription, no account, and no sledgehammer. Unlike RescueTime or ActivityWatch, it acts while it matters. Unlike phone roast apps, it actually knows what you're doing.**

Tagline candidates:

- "Know what you're doing. Before it's too late."
- "Limits, with a personality."
- "The tiny monitor with a big mouth."
- "Still on task? Prove it."
- "Overstay's big sibling for everything on your PC."

Category language: lead with **"attention monitor"** or **"focus monitor with a personality"**, not "blocker". "Blocker" invites direct comparison with Cold Turkey's unbypassable reputation and sets expectations of hard lockouts; StillOnTask's default is awareness + nudges, with blocking as an opt-in escalation.

### 7.2 Target users, in priority order

1. **Existing Overstay users (beachhead).** Privacy-conscious, browser-heavy, already trust the author and the typed-sentence mechanic; they get desktop apps/games and personality immediately.
2. **Students and early-career knowledge workers** (ADHD-adjacent attention patterns) who live in browsers plus Discord/Steam and find Cold Turkey too rigid/admin-heavy and RescueTime too passive/cloudy/expensive.
3. **Adult gamers** who want self-set limits that work with a controller and without parental controls, and who respond to a "one more match?" callout.
4. **Config geeks / tinkerers** who will author and share rule packs, line packs, and CLI scripts — a free evangelism engine and the proof of "configurable as fuck".
5. **Refugees from subscriptions and corporate-owned free tools** (Opal, Freedom, Sensor Tower's StayFocusd/StayFree, RescueTime).

### 7.3 Pricing and packaging

- **Free core (forever):** local tracking, today/7/30-day dashboard, basic rules (daily budgets + schedules for apps/sites/games), all tone presets, Overstay bridge, export/import, delete-all. This keeps the Overstay ethos, maximizes installs, and makes the privacy promise credible ("we don't need your money or your data").
- **Optional one-time Pro (~$9–$19, lifetime, 2 PCs, no subscription):** unlimited rules and groups, advanced analytics, custom line packs and sounds, CLI/local API, config profiles, priority support. Precedent: TimeWell $5.90–$12.98, Cold Turkey $45, one-time lifetime unlocks at $99.99 in mobile.
- **Tip jar / "pay what you want"** during beta, like ScreenZen's tips model; no trial-to-subscription, no fake countdowns, no paywalled privacy.
- **Naming:** consider branding StillOnTask as **"Overstay for Windows"** (or "Overstay Desktop") while keeping StillOnTask as the repo/product codename. Overstay is the trust asset; StillOnTask sounds like a task manager. Run a trademark/name search before committing (no claim of availability made here).

### 7.4 Battlecards

| Against | Their strength | StillOnTask counter | Never claim |
|---|---|---|---|
| **Cold Turkey Blocker** | Unbypassable locks, one-time $45, local-only, scheduled allowances | Nudges first, locks only when asked; no admin by default; sees app + exact site + game; lighter; has a personality; no browser-killing watchdog | "Impossible to bypass" — StillOnTask's default is deliberately non-strict |
| **FocusMe / Freedom** | Cross-device sync; strictest enforcement; schedules | No account/subscription/cloud; Windows-native depth; local data; personality; cheaper | "Covers your phone" — it doesn't |
| **Opal** | Beautiful mobile UX; Hard Mode | Actually runs on Windows; no phone-first onboarding; one-time/free; local | "Better mobile app" — no mobile at launch |
| **RescueTime / ActivityWatch / ManicTime / Timing** | Rich history, timesheets, extensibility | Acts in the moment; 10x lighter than Timing; zero cloud vs RescueTime; rules and voice vs raw logs | "We replace your timesheet" — no timesheets/invoicing |
| **TimeWell** | Local-only, cheap one-time, widgets, per-site domain limits, no extension | Games, roast personality, rules engine, Overstay path-level blocking + typed unlock, cross-browser exact-site bridge | "TimeWell steals data" — it is explicitly local and no-telemetry |
| **StayFree** | Free, apps + games + sites (ext), sync, Microsoft Store trust | Independent (not Sensor Tower), no account needed for anything, config depth, path-level control, personality, controller-safe game timing | "They sell your data" — not verified; critique the model, not unproven claims |
| **Phone roast apps** (Toxic Coach, FURY, Kickmyass…) | Fun, tiered, mobile, shareable | Context-aware on the PC ("X at 2pm on a Tuesday"), real tracking/limits, no alarm-gimmick dependency | "Roasts harder" — tone is opt-in and never identity-based |
| **Microsoft Family Safety** | Free, built in, OS-level | Works for adults; no family account; per-site limits; local; personality | "Parental controls" — it is self-directed |
| **Gaming Reset** | Sophisticated game-only limits, launch-time cards, financial stakes | Covers apps and sites too; no account; no cloud; no per-hour fees; roast tone optional; still controller-safe | "We do everything for gamers" — Gaming Reset's launcher coverage (Riot, Battle.net, Epic) is deeper |

### 7.5 Proof that must exist before launch

- Measured **installer size, idle RAM, CPU, and battery impact** published next to Timing (~250 MB), RescueTime (~50–80 MB), and ActivityWatch (~70 MB) numbers.
- A **"zero network calls" test** (packet capture + code-level assertion) and a permissions table, in the spirit of Overstay's PRIVACY.md.
- **Code-signed** installer that passes SmartScreen and does not trip Defender; a note on Smart App Control.
- Public benchmark of detection accuracy on a matrix of apps, browsers (Chrome, Edge, Brave, Firefox, Opera, Vivaldi, Arc), and games (Steam, Epic, Riot, Battle.net, Xbox app, standalone).
- A public **roast content policy**: tone tiers, profanity opt-in, identity exclusions, mercy mode.

---

## 8. Top five differentiators

1. **Three-context awareness in one tiny monitor.**
   It knows the foreground app, the exact website (domain and, via Overstay, path) regardless of browser, and the game (launcher + executable/window heuristics), plus idle/audio state — and it does so locally, with no admin rights and a footprint target under 30 MB. *Why it's defensible:* requires careful Windows engineering (foreground window, UIA, native messaging, launcher detection) plus a browser extension that already exists; most competitors chose cloud sync or extensions-only. *Proof:* side-by-side demo of the same 30 minutes attributed correctly across Chrome, Edge, Firefox, a PWA, Steam, and a standalone game.

2. **A graded "emotional damage" engine that is safe by design.**
   Tone is a user-owned dial (Off / Calm / Snark / Savage / Unhinged with separate profanity gate), lines reference the actual context (app/site/game, minutes, time of day, unlock count, give-in count), escalation is tied to behavior, line pools rotate, there is a mercy mode and a quiet-hours rule, and positive moments are acknowledged too. *Why it's defensible:* it is a content-plus-rules-plus-trust system, not a single joke; competitors are either too corporate to risk it or too toy-like to ground it in real context. *Proof:* nudge response rate, "tone changed/disabled" rate, share-worthy lines, and zero roast-related churn in exit surveys.

3. **Configurable as fuck — with sane defaults.**
   Rules are data: choose a context (process, domain, path, game, group), conditions (weekdays, time windows, daily/weekly budgets, session length, consecutive minutes, launch count, unlock count, streak), actions (nudge tier, breathing pause, block, typed challenge, cooldown), and tone override. Ship with curated starter recipes ("Social 30 min/day", "Steam 90 min/day after 9pm", "Work hours: block video"), JSON import/export and shareable recipe codes, a "why did this fire?" debugger, a dry-run mode, and CLI/local API. *Why it's defensible:* incumbents are either deep-but-rigid (Cold Turkey/FocusMe) or friendly-but-shallow (TimeWell/StayFree); LeechBlock proves demand for depth but is stuck in the browser. *Proof:* % of users who edit at least one rule; community-shared recipes; support tickets about "can I…" answered "yes, here's how".

4. **Local-first, signed, no-admin, featherweight trust.**
   No account, no cloud, no telemetry, no URLs/titles stored (only hourly aggregates per context), no browser-content reading, no keystroke logging, no screenshots. Signed installer, per-user install, auto-start on by default and verifiable, optional elevation only for those who opt into nuclear strict mode. *Why it's defensible:* the biggest players are cloud-first or corporate-owned; changing architecture is expensive for them. *Proof:* published footprint benchmarks, packet-capture proof, privacy policy with a permissions table, independent review.

5. **Overstay synergy: one system for browser and desktop.**
   Overstay remains the free, open, local browser extension (block page, path-level rules, typed-sentence unlock, site groups). StillOnTask pairs with it over native messaging, shares limits and stats, and adds what an extension cannot: desktop apps, games, other browsers, system-wide nudges, and personality. Existing Overstay users are the first cohort; the combined story ("your browser and your PC, one private monitor") is something no competitor can copy quickly. *Why it's defensible:* first-party code, shared brand trust, and a privacy posture competitors would have to rebuild from scratch.

**Honorable mentions (not top five):** native Windows design; controller-safe game timing; "times you gave in" as a first-class metric; no-subscription pricing. These support the five but do not differentiate alone.

---

## 9. Features to NOT build

Each item is a trap observed in a competitor.

| Don't build (in MVP or ever) | Why | Who proves the pain |
|---|---|---|
| **Cloud accounts, cross-device sync, team dashboards, employer monitoring** | Breaks the privacy promise, adds compliance/support/ops burden for a solo dev; sync is Freedom's/FocusMe's game, not StillOnTask's | RescueTime HN backlash; FocusMe default sync; Opal/Freedom account walls |
| **Cloud AI / LLM-generated roasts (or an AI "coach" chat)** | Per-nudge cost, latency, privacy contradiction, and research shows tone can backfire; static/local line packs with context variables deliver most of the value | Rize's metered AI credits; FocusMe's optional cloud Coach consent screens; humor-backfire research |
| **Mobile apps, macOS, Linux at launch** | Massive platform-specific enforcement work; Overstay already gives browser coverage on all major browsers; win Windows first | Opal's weak Mac app; Session/SelfControl Mac-only; FocusMe's sprawling five-OS QA surface |
| **Sledgehammer enforcement: Frozen Turkey/logoff, disabling Task Manager, blocking uninstall, killing browsers when an extension is missing** | Requires admin/service, triggers antivirus heuristics, creates support disasters and lockout horror stories; opt-in "strict" with typed sentences is enough for v1 | Cold Turkey Trustpilot ("malware", browser lockouts); Tooltivity's watchdog misfires; ActivityWatch AV false positives |
| **VPN/DNS/hosts-level network filtering, adult-content filters, feed-scraping** | VPN conflicts, leaky by design, legal/content risk, and far from "local attention monitor"; Overstay's promise is no page-content reading | Freedom VPN complaints; SelfControl VPN breakage; DigitalZen's adult-filter arms race |
| **App whitelisting / "Micromanager" mode** | Different job (short sprints, extreme restriction); Cold Turkey Micromanager already owns it; hurts the "always running, gentle by default" brand | Cold Turkey Micromanager's own docs: whitelists are "too restrictive to be scheduled ahead of time" |
| **Pomodoro timers, focus music, timesheets, invoicing, billable rates, project tracking** | Commodity features owned by Session/ManicTime/Timing/Toggl/Clockify; they dilute the message and add UI bloat | Timing/Rize drift toward agencies and billing; Session/Setapp's 151 MB timer |
| **Heavy gamification: forests, coins, gems, leaderboards, squads, NFT-ish collectibles** | Maintenance-heavy, often cringe, and does little for the "week two" retention problem; phone roast apps already look samey | Forest's ads/consumables/subscription and 865 MB app; Opal reviewers calling gems/leaderboards clutter |
| **Screenshots, screen recording, keystrokes, reading page content or full URLs/window titles** | Directly contradicts the local-first, privacy-respecting brand; creates breach risk and trust deficit | ActivityWatch DB caveats; RescueTime detailed tracking; ManicTime screenshots |
| **Anti-habituation via more notifications (spam)** | Notification channel burnout; users uninstall or mute | Duolingo's "protect the channel" rule; StayFocusd pop-up complaints; Opal paywall nagging |
| **Accountability partners, money stakes, payments, referees** | Legal/payment/compliance complexity; Gaming Reset/Beeminder/stickK already do it; social obligations are a different product | stickK's 50% anti-charity cut and referee disputes; Beeminder pledge stress |
| **A plugin marketplace / theme store / social network** | Premature; solo dev should spend the next year on detection reliability and the rules engine | ActivityWatch's 40+ watchers are impressive but developer-facing; it took a decade |
| **"Impossible to bypass" marketing** | Invites bypass races and trust collapse when something slips; better to say "friction you choose" | Cold Turkey's bypass threads; Freedom's iOS Screen Time bypass; SelfControl's VPN caveat |

---

## 10. MVP definition

### 10.1 MVP principles

- **Boring, native, tiny.** No Electron, no embedded Chromium in the tray process, no admin by default. Every megabyte and megabyte-per-second must justify itself.
- **Watch first, nudge second, lock third.** Default onboarding starts in a calm mode; rules are opt-in; strictness is a dial per rule.
- **Every behavior overridable, every default lovable.** A user should never need to open a config file — and should be able to shape anything if they want to.
- **Overstay-compatible from day one.** The browser half exists; do not rebuild it.
- **Zero network by construction.** The absence of an HTTP client is a feature and a test.

### 10.2 Must-have scope (v1)

| Area | MVP feature | Acceptance criteria |
|---|---|---|
| **Platform & install** | Native Windows 10 22H2+/11 x64 tray app (WinUI/WPF/.NET 8 or Rust + Slint/egui; dashboard UI may use WebView2 loaded on demand only); per-user install; code-signed; single instance; starts hidden. | Installer **<10 MB**; no admin prompt; tray icon in <3 s after login; **idle RAM <30 MB** (stretch <20 MB) after 24 h; CPU ~0%; Defender/SmartScreen clean |
| **Auto-start** | On by default; toggle in tray and onboarding; health indicator ("Watching since boot"); survives reboot; does not depend on opening the dashboard. | Auto-start verified after reboot; scheduled nudge fires with the dashboard never opened; a crash never disables startup |
| **Context sensing — apps** | Foreground app via `GetForegroundWindow` + process name/path; classify to context ID at capture time. | Foreground attribution accuracy >95% vs manual log across 20 common apps |
| **Context sensing — idle/audio/games** | Idle via `GetLastInputInfo` (default 60 s, configurable); audio session detection (WASAPI) so videos/calls count and can be labeled; game detection via launcher + process/window heuristics, treating a foreground fullscreen game as active even without mouse input (controller-safe), optional XInput activity; **no injection/hooking**. | Controller-only game session counts full duration; alt-tab to browser stops game timer within 2 s; five launchers + ten games pass matrix |
| **Context sensing — sites** | Overstay bridge over native messaging: base domain, active tab, audio flag, incognito, optional path for rules; fallback domain detection via UI Automation for Chrome/Edge/Brave/Firefox/Opera/Vivaldi/Arc when Overstay is absent; otherwise "Browser (unspecified)". | Matrix of six browsers (with and without Overstay); no full URLs or titles stored |
| **Storage & privacy** | Local SQLite of hourly aggregates (`context_type`, `identifier`, `date`, `hour`, `seconds`); configurable day reset and retention (default 365 days); JSON/CSV export, JSON import, delete-all. No network code, no analytics, no accounts. | Packet capture shows zero outbound traffic; test fails if an HTTP client is referenced; "Delete all" removes DB in <1 s |
| **Rules engine** | Context types: app, site/domain, site path (via Overstay), game, wildcard, group. Conditions: daily/weekly budget, weekday + time-window schedules, session limit with cooldown, repeated-open threshold, unlock count, late-night window. Actions: nudge at thresholds (default 80% and limit), optional block at limit, typed-sentence unlock, cooldown, strict per rule. Rule priority + exceptions; "why did this fire?" explanation. | Non-technical user creates "30 min of X per day" in <30 s; power user can express "YouTube counts as Entertainment except weekdays 9–5, when only Shorts count" in UI or JSON; import/export round-trips |
| **Nudges & tone** | Non-activating toast/corner card + optional Windows notification, showing context, minutes today, limit, and a line; actions: dismiss, "2 more minutes" (limited snoozes), open rule, "mercy". Tone presets: **Off / Calm (default) / Snark / Savage / Unhinged (18+, profanity gate)**; custom lines with variables `{context} {minutes} {limit} {time} {unlocks} {gave_in}`; built-in pools per tone × situation (50/80/limit/unlock/repeat/late night/game/win/mercy-return); rotation without repeats within 24 h; frequency cap + cooldown after ignored nudges; quiet hours; mercy mode (24 h). | Switching tone changes lines immediately; zero duplicate lines per context per day; disabling nudges stops all non-block popups; fullscreen games never crash or lose focus (defer or use pre-launch nudge) |
| **Blocking & unlock (opt-in)** | Per rule: block at limit — app/game overlay or minimize; sites via Overstay block page or local block overlay; typed-sentence unlock (reuse Overstay sentence bank, sentence grows with daily unlocks; paste/drop disabled); optional strict (no override). | Enter-spam doesn't unlock; typed sentence works identically to Overstay; strict rule cannot be ended early from UI |
| **Dashboard** | Today (total, top contexts, hourly timeline, budget bars, times you gave in, current streak), 7/30-day history, Rules, Tone/Line packs, Settings (startup, idle, day reset, retention, export/delete, Overstay pairing). Calm Overstay-family visual language, light/dark. | Glanceable in <3 s; all views work offline; no account |
| **Onboarding** | 60–90 s: privacy promise → live "right now it sees: Chrome / x.com" preview → tone picker with sample lines → starter packs (opt-out checkboxes: Social 30 m/day, Games 90 m/day, Late-night wind-down, Work-hours focus) → startup/notification toggles → done. "Watch-only for a week" option. | Completable in <90 s; fully skippable; first nudge can fire on day one for chosen packs |
| **Overstay bridge** | Native-messaging host + one-click pairing; import Overstay site groups/limits as contexts (or leave enforcement to Overstay); share stats; works standalone when Overstay is absent. | Installing Overstay + pairing in <60 s; Overstay limits appear in StillOnTask; browser time resolves to exact domain |
| **Diagnostics** | Local rotating log (no titles/URLs), one-click "copy diagnostics", opt-in local-only crash report file; manual update check via browser link. | No automatic network calls; logs contain no user content |

### 10.3 Deferred (v1.1+) and explicitly not in v1

- **v1.1+ candidates:** "why are you here?" intentions + breathing pause on site open; per-path limits UI (leverages Overstay); audio-labeled "watching" vs "reading" rules; weekly reconfiguration prompt and adaptive cadence; shareable recipe/line-pack codes; CLI + localhost API; community packs; NFC/QR "walk away" unlock (Brick/Unpluq/Jomo pattern); "one more match" detection for games; Pro licence, custom sounds, themes; Windows 11 widget; localization.
- **Not in v1 (see §9):** cloud/accounts/sync, mobile/macOS/Linux, AI/LLM roasts, admin-level hard locks, DNS/VPN filtering, app whitelisting, Pomodoro/timesheets/music, gamification, screenshots/keystrokes, money stakes, plugin marketplace.

### 10.4 Windows-specific technical guardrails

- **No admin by default.** Foreground window, idle time, audio sessions, process list, and UI Automation all work per-user without elevation. Request elevation only if the user later opts into an elevated "strict service" mode (and make it clearly optional).
- **Stay clean for security software.** Use documented APIs (`GetForegroundWindow`, `GetWindowThreadProcessId`, `GetLastInputInfo`, UI Automation, WASAPI session enumeration). No low-level keyboard/mouse hooks, no DLL injection, no process suspension. ActivityWatch's unsigned Windows builds already trigger Smart App Control; StillOnTask must be signed and submitted to Microsoft for false-positive review before launch.
- **Fullscreen games.** Exclusive-fullscreen games prevent ordinary overlay windows (Gaming Reset's docs say this explicitly). Show a pre-launch nudge when a launcher/game starts, use Windows notifications or a deferred card at the next focus change, and warn at session checkpoints. Never inject into games.
- **Browser URL fallback is best-effort.** UI Automation address-bar reading varies by browser/version; make the Overstay bridge the recommended path and label unknown browser time honestly.
- **Clock tampering.** Persist using monotonic timers; detect wall-clock jumps; flag or cap anomalies (HN users mention changing the clock to defeat Cold Turkey).
- **Per-user, multi-profile machines.** Keep data per Windows user; never merge accounts; document shared-PC behavior.
- **Classify at capture.** Convert window titles and URLs to context IDs immediately; never persist raw titles or paths.

### 10.5 Roast content system (v1)

- **Local JSON packs** keyed by tone (`calm`, `snark`, `savage`, `unhinged`) × event (`at_80`, `at_limit`, `unlock_1..n`, `repeat_open`, `late_night`, `game_session`, `win`, `mercy_return`) with optional conditions (`work_hours`, `weekend`, `streak_7`).
- **Copy rules:** roast the behavior and the situation, never the person; no slurs, body, family, mental-health, or identity attacks; profanity only in `savage`/`unhinged` behind an explicit 18+ toggle; calm/supportive lines in mercy mode; never roast sickness or emergencies. ("It roasts your excuses, never you." — Toxic Coach's positioning is the right north star.)
- **Sample ladder (to be rewritten by the author in his own voice):**
  - *Calm:* "Hmm? You're on {context}. You've got {remaining} left today."
  - *Snark:* "{context} again? That's {opens} visits and it's not even noon."
  - *Savage:* "{context}, {minutes} minutes deep, and you're supposed to be working. Bold strategy."
  - *Positive:* "You closed {context} at {minutes}. Look at you, being all intentional."
- **Later:** optional local Ollama or user-supplied API key for dynamic roasts — off by default, separate consent, never sends context names without permission.

### 10.6 Metrics and validation

- **North-star:** weekly active rules per user; 28-day rule retention; nudge→action rate (dismiss + close + leave site).
- **Guardrails:** ignored-nudge rate, tone downgrade/disable rate, uninstall reasons, p95 RAM (<30 MB) and CPU (<1%), crash-free sessions, support tickets per 100 users.
- **Experiments (local, opt-in, or survey-based to keep the zero-network promise):** default Calm vs Snark opt-in conversion; fixed vs adaptive nudge cadence; weekly reconfiguration prompt; Overstay-pairing attach rate; which starter packs get edited vs ignored.
- **Beta:** 20–50 Overstay users plus the author's circle; a landing page with waitlist and 10 interviews (students, gamers, ADHD-diagnosed knowledge workers, Cold Turkey/Freedom refugees) before investing in large roast packs.

---

## 11. Risks and open questions

1. **Name and brand.** "StillOnTask" reads like a task manager; "Overstay for Windows" leverages an existing trust asset. Check trademark/domain before launch (not assessed here).
2. **Detection robustness.** Electron apps with many processes (Discord, Slack), PWAs, multiple browser profiles, private windows, launchers that hand off to child processes, anti-cheat-protected games. Budget real time for a detection test matrix and a graceful "unknown browser" label.
3. **Nudge surface reliability.** Windows Focus Assist / Do Not Disturb can suppress notifications; exclusive-fullscreen games hide overlays; non-activating overlays can misbehave across multi-monitor/DPI setups. Always have a fallback.
4. **Humor risk.** "Emotional damage" can tip into feeling abusive or cringe. Mitigate with defaults, tone dials, mercy mode, copy policy, and diverse user testing; be ready to cut lines that test mean-spirited rather than funny.
5. **Solo-dev scope.** Rules engine + dashboard + Overstay bridge + content packs + signing + installer + Store + support is a lot. Sequence: watch-only + budgets + calm/snark nudges + Overstay bridge first; everything else after retention evidence.
6. **Monetization.** A free core with a one-time Pro is attractive to users but may under-monetize; alternatives include tips/donations (Overstay is MIT/free), paid Pro from day one (TimeWell's 7-day trial then $5.90–$12.98), or a "name your own price" launch. Validate willingness to pay before building licence infrastructure.
7. **Demand evidence for desktop roasts is indirect.** Phone roast apps and novelty desktop apps show attention, not retention. Validate with a landing page, waitlist, and interviews before over-investing in content.
8. **Platform risk.** Windows 11 update cadence, UI Automation changes, Smart App Control tightening. A signed, API-minimal tray app is the lowest-risk architecture.
9. **Free-forever competitors.** StayFree (Sensor Tower) and TimeWell are free/cheap; StillOnTask cannot win on price alone. It must win on trust, personality, configurability, and the Overstay ecosystem.

---

## 12. Sources

All URLs accessed 31 December 2026 unless the source itself carries a different date.

**First-party / local**

- Overstay README, PRIVACY.md, package.json and `.output` build measurements — `E:\Repos\FocusTime` ([GitHub](https://github.com/Arudchayan/overstay))

**Desktop blockers**

- Cold Turkey pricing — https://getcoldturkey.com/pricing/
- Cold Turkey Micromanager pricing — https://getcoldturkey.com/micromanager/pricing/
- Cold Turkey Micromanager features — https://getcoldturkey.com/micromanager/features/
- Cold Turkey compare products — https://getcoldturkey.com/compare/
- Cold Turkey user guide — https://getcoldturkey.com/support/user-guide/
- Cold Turkey release notes — https://getcoldturkey.com/news/
- Cold Turkey on Trustpilot — https://www.trustpilot.com/review/getcoldturkey.com
- Tooltivity, Cold Turkey Blocker review — https://tooltivity.com/extensions/cold-turkey-blocker
- trustmebro.reviews, Cold Turkey Reddit/HN excerpts — https://www.trustmebro.reviews/p/cold-turkey-d02d8c56
- Hugo, Cold Turkey review (competitor) — https://www.tryhugo.app/blog/cold-turkey-review-2026
- KeenVerdict, best free focus apps — https://keenverdict.com/best/best-free-focus-apps
- ToolGPA, Cold Turkey pricing — https://toolgpa.com/tools/cold-turkey/pricing
- ShouldIUse, Cold Turkey — https://shouldiuse.io/r/getcoldturkey
- Freedom pricing — https://freedom.to/premium/
- Ascension, Freedom review — https://ascensionapp.ai/freedom-app-review
- Freedom on Trustpilot — https://www.trustpilot.com/review/freedom.to
- Revunda, Freedom reviews analysis — https://revunda.xyz/apps/reviews/freedom/
- Unscroll, Freedom alternatives (Reddit synthesis) — https://www.unscroll.io/alternatives-to/freedom-screen-time-app
- trustmebro.reviews, Freedom excerpts — https://www.trustmebro.reviews/p/freedom-d282b75e
- JustUseApp, Freedom reviews — https://justuseapp.com/en/app/1269788228/freedom-block-distractions/reviews
- Freedom on the App Store — https://apps.apple.com/us/app/freedom-screen-time-control/id1269788228
- FocusMe pricing — https://focusme.com/pricing/
- FocusMe for Windows — https://focusme.com/windows/
- FocusMe privacy policy — https://focusme.com/privacy/
- FocusMe Activity docs — https://docs.focusme.com/concepts/activity
- FocusMe Coach docs — https://docs.focusme.com/concepts/coach
- FocusMe on G2 — https://www.g2.com/products/focusme/pricing
- iTechGuides, FocusMe pricing — https://www.itechguides.com/products/focusme/pricing/
- DigitalZen, Cold Turkey alternatives for Windows — https://www.digitalzen.app/blog/cold-turkey-alternative-for-windows/
- DigitalZen Windows page — https://www.digitalzen.app/windows-website-blocker-app-blocker/
- Opal Help Center, Windows/Android/Mac availability — https://help.opalapp.com/article/does-opal-have-a-windows-or-android-edition
- Opal Help Center, Mac app — https://help.opalapp.com/article/how-do-i-use-the-mac-app
- Opal pricing — https://opalapp.com/pricing
- Opal Help Center, Pro features — https://help.opalapp.com/article/how-much-does-opal-pro-cost-and-what-does-it-give-me
- Opal community, "Pricing is too High" — https://community.opalapp.com/t/pricing-is-too-high/3246
- trustmebro.reviews, Opal excerpts — https://www.trustmebro.reviews/p/opal-79b18a0e
- Hugo, Opal review (competitor) — https://www.tryhugo.app/blog/opal-app-review-2026
- ProdApps, Opal review analysis — https://productivity-apps.com/apps/opal/advisor
- FOCO, Opal review (competitor) — https://www.tryfoco.com/opal-app-review/
- Session pricing — https://www.stayinsession.com/pricing
- Setapp, Session — https://setapp.com/apps/session
- The Useful Media, Session — https://theusefulmedia.com/apps/app/session/
- SelfControl — https://selfcontrolapp.com/
- SelfControl FAQ — https://github.com/selfcontrolapp/selfcontrol/wiki/faq
- OpenMacApps, SelfControl — https://openmacapps.com/apps/selfcontrol/
- Gaming Reset desktop — https://gamingreset.com/desktop
- Gaming Reset plans — https://gamingreset.com/plans
- Gaming Reset terms — https://gamingreset.com/terms
- Gaming Reset, how to block games on PC — https://gamingreset.com/writing/how-to-block-games-on-pc
- Gaming Reset, how to limit gaming time on PC (incl. Steam Families) — https://gamingreset.com/writing/how-to-limit-gaming-time-on-pc
- ScreenRhythm, limit Steam on Windows — https://screenrhythm.com/blog/block-steam-windows-11.html

**Trackers & screen-time monitors**

- RescueTime pricing — https://www.rescuetime.com/pricing/
- RescueTime plan comparison — https://help.rescuetime.com/article/81-what-are-the-differences-between-premium-and-lite-accounts
- RescueTime Focus Sessions — https://help.rescuetime.com/article/297-how-to-start-a-focus-session
- RescueTime FAQ — https://help.rescuetime.com/article/469-frequently-asked-questions
- RescueTime on Trustpilot — https://www.trustpilot.com/review/www.rescuetime.com
- HN, RescueTime privacy (2018) — https://news.ycombinator.com/item?id=18417691
- HN, Launch HN: RescueTime (2021) — https://news.ycombinator.com/item?id=28683597
- trustmebro.reviews, RescueTime excerpts — https://www.trustmebro.reviews/p/rescuetime-6915cb8e
- Workflow Automation, RescueTime review — https://workflowautomation.net/reviews/rescuetime
- WhatIsThisProcess, rescuetime.exe — https://whatisthisprocess.com/processes/rescuetime-exe
- RescueTime community, CPU thread — https://community.rescuetime.com/t/cpu-stays-at-75-85/743
- ActivityWatch — https://activitywatch.net/
- ActivityWatch FAQ — https://docs.activitywatch.net/en/latest/faq.html
- ActivityWatch getting started — https://docs.activitywatch.net/en/latest/getting-started.html
- ActivityWatch downloads — https://activitywatch.net/downloads/
- ActivityWatch forum, new-user view — https://forum.activitywatch.net/t/new-user-point-of-view/2207
- ActivityWatch forum, performance measurements — https://forum.activitywatch.net/t/low-level-performance-measurements/343
- Knowledgework, ActivityWatch review (competitor guide) — https://knowledgework.ai/guides/activitywatch-review
- ActivityWatch GitHub — https://github.com/ActivityWatch/activitywatch
- ManicTime pricing — https://manictime.com/pricing/
- ManicTime licence pricing — https://www.manictime.com/pricing/license
- ManicTime licence types — https://docs.manictime.com/win-client/faq/license-types
- ManicTime price-change blog — https://blog.manictime.com/articles/jun-2025/price-change/
- ToolGPA, ManicTime pricing — https://toolgpa.com/tools/manictime/pricing
- Timing pricing — https://timingapp.com/pricing?lang=en
- Timing for Windows — https://timingapp.com/windows?lang=en
- Timing for Windows system requirements — https://timingapp.com/help/windows/system-requirements
- Timing for Windows install notes — https://timingapp.com/help/windows/install
- ToolGPA, Timing pricing — https://toolgpa.com/tools/timing/pricing
- FruitPunch, Timing review — https://fruitpunch.ai/review/timing
- Rize pricing — https://rize.io/pricing
- Rize plans and billing docs — https://docs.rize.io/account-management/plans-and-billing
- Rize llms.txt (Windows requirements) — https://rize.io/llms.txt
- Toggl pricing — https://toggl.com/pricing
- Clockify pricing — https://clockify.me/pricing
- TimeWell — https://timewell.in/
- TimeWell buy page — https://timewell.in/buy
- TimeWell, best screen-time apps for Windows — https://timewell.in/guides/best-screen-time-apps-windows
- TimeWell, track time on websites — https://timewell.in/guides/track-time-on-websites
- TimeWell, screen-time limits on Windows 11 — https://timewell.in/guides/screen-time-limits-windows
- StayFree for Windows — https://stayfreeapps.com/windows
- StayFree llms.txt — https://stayfreeapps.com/llms.txt
- StayFree on Microsoft Store — https://apps.microsoft.com/detail/9n51fgrv6nhg
- Soft Halo for Windows — https://softhalo.app/windows
- Scolect on Microsoft Store — https://apps.microsoft.com/detail/9phbzxnpvhsq

**Browser extensions**

- LeechBlock NG — https://www.proginosko.com/leechblock/
- LeechBlock NG documentation — https://www.proginosko.com/leechblock/documentation/
- LeechBlock NG on Chrome Web Store — https://chromewebstore.google.com/detail/leechblock-ng/blaaajhemilngeeffpbfkdjjoefldkok
- Teczpert, best website blocker extensions — https://teczpert.com/best-website-blocker-extensions/
- StayFocusd on Chrome Web Store — https://chromewebstore.google.com/detail/stayfocusd-%E2%80%93-website-bloc/laankejkbhbdhmipfmgcngdelahlfoji
- Tooltivity, StayFocusd advisor — https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer/advisor
- Tooltivity, StayFocusd review — https://tooltivity.com/extensions/stayfocusd-website-blocker-and-focus-timer
- Chrome-Stats, StayFocusd reviews — https://chrome-stats.com/d/laankejkbhbdhmipfmgcngdelahlfoji/reviews
- BlockSite AI info — https://blocksite.co/ai-info
- BlockSite checkout plans — https://premium.blocksite.co/plans
- ToolResearcher, BlockSite pricing — https://toolresearcher.com/answers/blocksite-lifetime/
- Respite, StayFocusd alternatives — https://respite.liveintently.app/blog/stayfocusd-alternatives/
- Stillwood, StayFocusd alternative — https://www.stillwood.app/guides/stayfocusd-alternative

**Mobile digital wellbeing**

- one sec web store — https://web.one-sec.app/store
- one sec FAQ — https://one-sec.app/faq/
- ToolGPA, one sec pricing — https://toolgpa.com/tools/one-sec/pricing
- Unrotten, ScreenZen review (includes one sec study summary) — https://unrotten.app/blog/screenzen/
- CHI 2024, one sec longitudinal study — https://dl.acm.org/doi/10.1145/3613904.3642370
- Jomo pricing — http://jomo.so/pricing
- Jomo NFC help — https://help.jomo.so/en/article/how-to-unblock-block-apps-with-a-nfc-tag-ng6zur/
- ScreenTimeControlApp, Jomo review — https://screentimecontrolapp.com/jomo-app-review/
- Warden, app blocker prices compared (Dec 2026) — https://warden.to/blog/app-blocker-prices-compared
- ScreenZen on the App Store — https://apps.apple.com/us/app/screenzen-screen-time-control/id1541027222
- ProdApps, ScreenZen review — https://productivity-apps.com/apps/screenzen
- Tom's Guide, Brick review — https://www.tomsguide.com/phones/brick-review
- NBC Select, Brick review — https://www.nbcnews.com/select/shopping/brick-phone-app-blocker-review-rcna259740
- Good Morning America, Brick review — https://www.goodmorningamerica.com/shop/story/brick-review-134547488
- Unpluq FAQ — https://www.unpluq.com/pages/faq
- Unpluq Tag + Premium — https://www.unpluq.com/products/premium-subscription
- ToolGPA, Unpluq pricing — https://toolgpa.com/tools/unpluq/pricing
- Forest — https://forestapp.cc/
- Forest on the App Store — https://apps.apple.com/us/app/forest-focus-for-productivity/id866450515
- Nurrow, Forest pricing — https://nurrow.app/forest-app-pricing

**Novelty, roast & accountability**

- CARROT Weather support — https://support.meetcarrot.com/weather/
- CARROT Weather on the App Store — https://apps.apple.com/us/app/carrot-weather-alerts-radar/id961390574
- Fast Company, Duolingo's passive-aggressive brand — https://www.fastcompany.com/90741819/how-duolingo-built-a-250-million-brand-by-being-kind-of-a-jerk
- GTM Sauce, Duolingo notification tone — https://gtmsauce.com/tactics/duolingo-mix-cheerful-and-passive-aggressive-reminders-in-the-mascots-voice
- EL PAÍS, Duolingo passive-aggressive strategy — https://english.elpais.com/lifestyle/2024-12-22/we-havent-seen-you-in-a-while-duolingos-passive-aggressive-strategy-for-keeping-users-hooked.html
- Lenny's Newsletter, Duolingo growth — https://www.lennysnewsletter.com/p/how-duolingo-reignited-user-growth
- Beeminder premium — https://www.beeminder.com/premium
- Beeminder cost FAQ — https://help.beeminder.com/article/19-how-much-does-beeminder-cost
- Beeminder pledge FAQ — https://help.beeminder.com/article/20-how-much-do-i-pledge-on-my-goals
- stickK commitment contract terms — https://stickk.zendesk.com/hc/en-us/articles/206119378-Terms-and-Conditions-of-Commitment-Contract
- stickK creating a contract — https://stickk.zendesk.com/hc/en-us/articles/206833247-Create-a-Commitment-Contract
- ToolGPA, stickK review — https://toolgpa.com/tools/stickk
- Focusmate pricing — https://www.focusmate.com/pricing/
- Toxic Coach — https://toxiccoach.com/
- FURY — https://www.motivationfury.com/
- Kickmyass — https://kickmyass.io/
- HARSH — https://harshapp.com/
- ZeroExcuses on the App Store — https://apps.apple.com/us/app/zeroexcuses-timer-roasts/id6745527811
- Faahh — https://www.faahhh.fun/
- Petto — https://pettoai.netlify.app/
- Sharminda on Microsoft Store — https://apps.microsoft.com/detail/9nxk52bd1q07
- TouchGrass Duck on GitHub — https://github.com/A11-Code/aw-touchgrass
- TouchGrass Duck on DEV — https://dev.to/anirudh645/touchgrass-duck-a-desktop-companion-that-pulls-you-away-from-the-screen-using-local-ai-roasts--epe
- FocusDuck on GitHub — https://github.com/GURSEWAKSINGHSANDHU/FocusDuck

**Platform defaults**

- Microsoft, set app and game limits — https://support.microsoft.com/en-us/family-safety/set-app-and-game-limits
- Microsoft, Family Safety settings enforced on adults — https://support.microsoft.com/en-us/family-safety/family-safety-settings-enforced-on-adults
- Microsoft Q&A, limits for myself on Windows 11 — https://learn.microsoft.com/en-us/answers/questions/4356037/how-to-set-screen-time-and-content-filters-for-mys

**Research**

- "Not Now, Ask Later" (CHI 2021) — https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695
- "Rotating Online Behavior Change Interventions Increases Effectiveness But Also Increases Attrition" (CSCW 2018) — https://dl.acm.org/doi/10.1145/3274364
- "Restoring Engagement in Digital Self-Control Tools Using Nudge Reconfiguration Prompts" (2026) — https://pmc.ncbi.nlm.nih.gov/articles/PMC13123756/
- "Use of digital self-control tools in higher education – a survey study" (2023) — https://link.springer.com/article/10.1007/s10639-023-12198-2
- "When Humor Backfires: The Impact of Expectancy Violations in Human-Computer Interaction" (SIGHCI 2024) — https://aisel.aisnet.org/cgi/viewcontent.cgi?article=1007&context=sighci2024
- "The fragile art of humour. Designing between laughter and resistance for behaviour change technology" (2026) — https://www.tandfonline.com/doi/full/10.1080/0144929X.2026.2719738
- "Computers as Bad Social Actors: Dark Patterns and Anti-Patterns in Interfaces that Act Socially" (CSCW 2024) — https://dl.acm.org/doi/10.1145/3653693
- "The Effect of Emotional Feedback in Push Notifications on User Engagement Among Active Smartphone App Users" (CHI EA 2026) — https://dl.acm.org/doi/full/10.1145/3772363.3799089
- "Polite But Boring? Trade-offs Between Engagement and Psychological Reactance to Chatbot Feedback Styles" (CHI 2026) — https://www.nielsvanberkel.com/files/publications/chi2026a.pdf
- Ask HN, website/app blocker equivalent of noprocrast (2020) — https://news.ycombinator.com/item?id=24761297
- Ask HN, mobile phone addiction help (2021) — https://news.ycombinator.com/item?id=27017776
- HN, John Carmack on avoiding distractions (2022) — https://news.ycombinator.com/item?id=32583257
- HN, command-line blocking tool (2012) — https://news.ycombinator.com/item?id=4664315

