# StillOnTask — Product, UX, Market & Go-to-Market Research

**Prepared:** 31 December 2026  
**For:** Arudchayan (solo developer)  
**Scope:** Product strategy, user segments, competitive pricing, name check, UX shape, MVP, distribution, licensing, launch, risks, validation plan.

**Evidence note.** Vendor prices and features were checked between October and 31 December 2026, prioritising official pricing pages. Where a page is JavaScript-rendered or prices vary by region/store, the secondary check and its date are named. Domain and registry data come from RDAP and DNS lookups run on 31 December 2026. This is product research, not legal or tax advice.

---

## 0. Executive summary

1. **Absorb Overstay now; do not run two brands.** Overstay is one month old (created 20 Nov 2026), at v0.2.1, with 1 GitHub star, 0 forks, and no store listing yet ([GitHub API check, 31 Dec 2026](https://github.com/Arudchayan/overstay)). Its browser core is the natural companion for StillOnTask. Keep the extension free/MIT as the companion and lead-gen product; put the system-wide monitor, nudge engine, and Pro features in StillOnTask.
2. **The job is “call me back to the task,” not “block a site.”** Blockers are commoditised and easy to bypass; browser-only tools miss desktop apps and games; hard blocks trigger reactance and workarounds. StillOnTask's wedge is a **context-aware nudge engine** that knows the foreground app, browser domain (including YouTube Shorts vs YouTube), and game, then escalates from a quiet question to an opt-in roast.
3. **“Roast” is validated demand but no longer whitespace.** In 2026 alone, Toxic Coach, Toxic Flamingo (“Productivity through emotional damage”), FocusGuard, Roastr, RoastList, Lock In, Timely, Ruin My Day, DuoDesk, Guilt-3P, and Roast My Focus all shipped roast or tough-love mechanics. Most are mobile- or browser-only, shallow, AI-gated, or not configurable. **The moat is system-wide context + builder-grade configuration + privacy + genuinely funny, well-written packs**, not the existence of a roast.
4. **Primary segment: builders and self-regulating knowledge workers; beachhead within that: developers who procrastinate and hate bloated apps.** Students in exam season are the highest-urgency seasonal wedge; ADHD/neurodivergent users are the strongest emotional fit and word-of-mouth engine, provided shame and false-positive nudges are designed out. Gamers are a good v0.2 preset. **Parents are a separate product — defer.**
5. **One-time Pro is the right opening model.** Free core; Pro at **$29 one-time** (launch founder price **$19**), with the nudge/roast packs, strict enforcement, profiles, and advanced reports paid. No mandatory subscription. This undercuts Cold Turkey Pro at **$45 one-time** and matches Halt at **$29**, while avoiding the subscription fatigue visible in Freedom ($39.99/yr), Opal ($99.99/yr), FocusMe ($119.40/yr), and RescueTime ($84/yr annual). Revisit optional paid pack drops or supporter subscriptions only after validating demand.
6. **Name: usable working name, real confusability risk.** `stillontask.com`, `.app`, `.io`, `.dev`, and `.net` all returned RDAP 404 / NXDOMAIN on 31 Dec 2026; GitHub user/repo, npm, and exact-phrase web searches are clean; the X handle could not be verified because X blocks unauthenticated reads. However, **StayOnTask** (a 2010 Android app and an active `stayontask.com` service), **StillOnIt** (`stillonit.com`, a local time tracker with “still on it?” check-ins), and **OnTask** (Oct 2026 macOS app with “Still on task?” prompts) are confusingly close. Secure domains/handles immediately; do formal trademark clearance before spending heavily on brand; keep **Overstay** as the fallback umbrella brand or the extension name.
7. **UX answer to “configurable as fuck” vs first-run:** five progressive layers — **smart defaults → 3-question onboarding/presets → visual rule cards + local quick-add → TOML config with schema, hot reload, CLI, packs → import/export/share**. Onboarding takes under two minutes, creates one rule and fires one real nudge before the user sees advanced settings.
8. **MVP v0.1 (alpha, 7–9 focused dev-weeks):** Windows 11-first; foreground app + idle tracking; companion extension domain context (Chrome/Edge first); daily budgets + schedules; 3 nudge levels (Curious, Sassy, Roast) with toast/notification/interstitial surfaces; tray with current activity, pause, and a mini dashboard; 2 presets (Deep Work, Exam Season); TOML config hot reload; auto-start; local-only. No blocking, accounts, cloud, mobile, macOS/Linux, AI generation, or parental controls in v0.1.
9. **Launch where the product is filmable.** Short-form video is the highest-leverage channel for “roast mode” (the Wakey alarm app hit 25M TikTok views and 100K downloads in 30 days with raw POV reaction videos). Pair it with Show HN (plain, no signup, technical angle), Product Hunt on a Friday/Saturday, and Reddit only where rules allow. Free signed EXE + `winget` first; Microsoft Store MSIX when stable; Chrome/Edge/Firefox listings for the companion.
10. **The bottleneck is distribution and retention, not code.** The 90-day plan below gates building on 20 interviews, 20–30 alpha testers, 10 paid founder licenses, and retention evidence. The biggest risks are fast-following free competitors, false-positive nudges destroying trust, roast fatigue/shame, browser/AI-browser detection gaps, Windows built-in improvements, and solo-dev sustainability.

---

## 1. Relationship to Overstay: absorb, don't duplicate

Overstay (local repo `E:\Repos\FocusTime`; [github.com/Arudchayan/overstay](https://github.com/Arudchayan/overstay)) is a privacy-first, local-only browser extension built with WXT + Preact. It tracks active time per domain, shows a calm dashboard, enforces per-site/group daily limits, and uses a typing-challenge block page with strict mode. It is MIT-licensed and explicitly says store listings are “coming soon.”

**Recommendation: StillOnTask absorbs Overstay as its browser companion.** The evidence for absorbing rather than maintaining two products:

- Overstay has effectively no installed base or community to fracture yet (1 star, 0 forks, 2 open issues on 31 Dec 2026; first release 20 Nov 2026).
- StillOnTask needs an extension to know *which site* is in a browser. The extension is not an optional accessory; it is half the context layer.
- Two brands, two store listings, two privacy policies, and two onboarding paths would slow a solo developer and confuse users.
- The extension can remain independently useful and free, which gives StillOnTask a no-cost top-of-funnel product and a second store surface.

**What to reuse directly**

| Overstay asset | Reuse in StillOnTask | Notes |
|---|---|---|
| `tldts` base-domain parsing, tracker, limit evaluation | Port into shared core | Proven by 100% line-coverage unit tests per README |
| Weekday/day-reset logic, JSON/CSV export, retention setting | Shared rule/stat schema | Keep export/import from day 1 |
| Typing-challenge block page, escalating sentence length, strict mode | Strict enforcement for desktop + companion | Becomes a Pro/v1 feature, not v0.1 |
| WXT + Preact build, store screenshots, Chrome/Firefox submission docs | Companion extension | Store docs already written (`docs/store/`) |
| Calm visual language (Newsreader + Instrument Sans, light/dark screenshots) | Desktop UI inspiration | StillOnTask needs its own voice/mascot, not a clone |
| Privacy policy structure and permission justifications | Store and onboarding copy | Update for native messaging/local bridge |

**What not to reuse:** Overstay's browser-only blocking as the product model; its separate brand as the primary brand; its assumption that time is counted only while a browser tab is active.

**Licensing fit:** Keeping the companion extension MIT is clean: it can include MIT code from Overstay, stays free, and drives desktop installs. The desktop app can use a different licence (see §7.4). If the desktop app later includes Overstay files directly, retain Overstay's MIT notices for those files.

**Brand architecture recommendation:**

- **StillOnTask** — desktop Windows app, tray icon, “Still on task?” identity, system-wide nudges.
- **Overstay Companion** (store title: “Overstay Companion for StillOnTask”) — free browser extension for site/path context and standalone browser limits.
- Tagline for the bundle: *“Overstay knows where you overstayed. StillOnTask asks if you're still on task.”* Or the sharper: *“Still on task? We'll ask.”*

---

## 2. Market and user segments

### 2.1 Market context: large, crowded, definition-dependent

Third-party market estimates vary by more than an order of magnitude because “blocker,” “focus app,” and “digital detox” are defined differently. Use them for direction, not for a TAM slide.

| Source (date) | Category | Size estimate | Growth / notes |
|---|---|---|---|
| [Dataintelo, Oct 2026](https://dataintelo.com/report/app-blocker-market) | Paid app/website blockers incl. parental control, hardware, workplace | **$2.40B (2025) → $5.53B (2033)**, 11.0% CAGR | North America 40% of revenue; consumer subscriptions 52%; parental control 40%; digital wellbeing fastest at 15.2%/yr. Notes Freedom at 4.5M users and Opal at 1M DAU / 10M installs (May 2026). |
| [Dataintelo, Dec 2026](https://dataintelo.com/report/focus-management-app-market) | Focus management apps incl. blockers, timers, AI calendars, attention analytics | **$2.38B (2025) → $6.46B (2035)**, 10.5% CAGR | Subscriptions 68% of revenue; iOS 37%; individuals 58% of demand. |
| [HTF Market Intelligence, Dec 2026](https://www.htfmarketintelligence.com/report/global-app-blocker-software-market) | App blocker software | **$685.4M (2025) → $1.78B (2033)**, 11.21% CAGR | Personal productivity and digital wellbeing = 46.8% share. |
| [Research and Markets, Sep 2026](https://www.researchandmarkets.com/reports/6122120/digital-detox-apps-market-global-forecast) | Digital detox apps | **$95.12M (2026) → $177.09M (2032)**, 11.95% CAGR | Narrow “digital detox app” definition. |
| [Valuates, Jan 2026](https://reports.valuates.com/market-reports/QYRE-Auto-9Z18571/global-digital-detox-apps) | Digital detox apps | **$498M (2025) → $1.38B (2032)**, 15.9% CAGR | Shows how much definition changes the number. |

**What matters more than the TAM:**

- **Mobile-first leaders leave Windows desktop under-served.** Opal is iPhone/Android/Mac, one sec is phone/Mac/browser extension, Brick is phone hardware, Forest is phone/browser. Windows is dominated by older desktop-first products (Cold Turkey, FocusMe, Freedom's Windows app) and a wave of new, mostly blocking-first indie tools (Halt, Still, Focusd, Focuser, FocusFlow, Focus Blocker).
- **Free/open-source baselines reset price expectations for basic blocking.** LeechBlock NG is free; Still, Focuser, FocusFlow, Hup, and Focus Blocker's core are free/open source; Focusd's core is free. A paid product must sell something those do not: **nudge quality/personality, system-wide context, config depth, and polish.**
- **“Roast” is a 2026 feature wave, not a category gap.** The tone is validated, but the Windows system-wide, configurable, privacy-first version is not yet clearly owned. That is the opening.
- **Privacy is now a differentiator because Windows itself got creepier.** Recall stores periodic screen snapshots on Copilot+ PCs (opt-in, local, encrypted, but still controversial and hit by security criticism in 2026) ([Microsoft Support](https://support.microsoft.com/en-us/windows/privacy/privacy-and-control-over-your-recall-experience); [The Verge, Apr 2026](https://www.theverge.com/report/912101/microsoft-windows-recall-new-security-concerns-response)). StillOnTask should be loudly **metadata-only, no screenshots, no keystrokes, no page content, no cloud**.

### 2.2 Segment attractiveness

| Segment | Job to be done | Urgency | Willingness to pay | Where to reach them | Fit for StillOnTask | Verdict |
|---|---|---|---|---|---|---|
| **Developers / builders** | “Keep me on the thing I said I'd ship without adding another Electron app to my tray.” | Medium-high (deadline-driven) | High for one-time, config-friendly tools | Hacker News, GitHub, r/webdev (Showoff Saturday only), r/SideProject, dev Discords, X build-in-public | Excellent: config/CLI/TOML, low footprint, open-ish licence, funny roasts | **Primary beachhead; user #1** |
| **Students (esp. exam season)** | “Get me through this exam window without losing the evening to Shorts and X.” | Very high in bursts; seasonal | Low-medium; love student pricing and lifetime | TikTok/Reels/Shorts, r/GetStudying, study Discords, campus groups, student creators | Strong: Exam Season preset, date-bounded schedules, strict mode, shareable roast clips | **Volume/seasonal wedge; design for bursts** |
| **Knowledge workers / remote** | “Protect deep-work blocks and after-hours; don't surveil me.” | Medium | Medium-high; expensable if it works | LinkedIn, productivity newsletters, r/productivity (rules!), Cal Newport/Deep Work audiences | Good: calendar/schedule presets, meetings/calls auto-pause, weekly report | **Secondary; privacy-first professional positioning** |
| **ADHD / neurodivergent** | “Be the external stop signal my brain doesn't generate — without shaming me.” | Very high | Medium; high pain, price-sensitive, novelty-sensitive | r/ADHD (participate, don't drop links), ADHD TikTok/creators, ADHD newsletters, Discord | Very strong if tone is opt-in, shame-safe, easy to pause and reconfigure; risk of churn when novelty fades | **Design partner segment and word-of-mouth engine** |
| **Gamers** | “Stop me from queuing 'one more' when I have an exam/early meeting.” | High at night/exams | Medium | r/StopGaming, gaming Discords, Steam friends, TikTok | Good: game/launcher detection, wind-down preset, post-game recap, “one more game” roasts | **v0.2 preset, not the headline** |
| **Parents** | “Limit and monitor my child's PC.” | High but different JTBD | Medium-high (family plans) | Parenting forums, Microsoft Family users | Poor in v1: needs multi-user, tamper resistance, child accounts, reports, legal/COPPA care; Microsoft Family Safety is free and improving | **Defer; do not market as parental control** |

### 2.3 Personas

**Persona A — “Dev” (primary): the deadline-driven builder**
- 27–35, remote/backend or indie developer, Windows 11 laptop + external monitor, 16–32 GB RAM, lives in the tray.
- Wants: “I open YouTube for one syntax fix and resurface 25 minutes later. I hate blockers that treat me like a child and Electron apps that eat 400 MB. Give me a rule file, a CLI, and a nudge that makes me laugh.”
- Triggers: shipping a side project after hours, exam for a certification, Sunday-night dread.
- Success: DMs his friends a screenshot of a roast; sets rules in TOML; forgets the app is running until a nudge lands.
- Quote from the tribe: *“Every Electron app seems to want around 400MB RAM minimum. It's not practical for too many of your day-to-day essential applications to be greedy with resources.”* — HN commenter ([HN, 2022](https://news.ycombinator.com/item?id=32601049)).

**Persona B — “Maya,” the exam-season student**
- 20–23, final-year undergrad, laptop-first: **84% of UK secondary students use a laptop/computer for study**, and **83% use social media to watch study/revision videos**, so YouTube is both a tool and a trap ([Save My Exams, Jul 2026](https://www.savemyexams.com/learning-hub/insights/social-media-statistics-uk/); [Jun 2026](https://www.savemyexams.com/learning-hub/useful-resources/screen-time-statistics-uk/)).
- 39% check their phone or social media every 30 minutes while revising; 69% say screen time hurts concentration (same Jun 2026 survey).
- Wants: a mode that turns on for exam weeks, blocks nothing she needs for study, is cheap, and makes her laugh instead of feeling guilty.
- Success: “Exam Season” turns on, Shorts get roasted, YouTube `/watch` lectures are fine, mode expires automatically.

**Persona C — “Sam,” the ADHD self-regulator**
- 28–38, designer/freelancer, diagnosed adult ADHD, has tried one sec, Opal, Brick, Forest, and phone Screen Time. Knows the tool works for a week, then becomes wallpaper or feels like an accusation.
- Wants: an external cue that notices drift *after* she has opened the site, varies its wording, can be gentle on bad days, and does not turn into a streak-shame machine.
- Success: uses “Mercy mode” on a rough day instead of uninstalling; the weekly report shows a pattern and suggests one concrete rule tweak.
- Related user language: *“one sec became wallpaper I autopiloted past. ScreenZen's 'turn off for 60 min' button killed it. Forest made me feel like a murderer. Cold Turkey triggered reactance so hard I uninstalled it in rage.”* — maker of PullBack, from an ADHD user's experience ([pullback.works/adhd](https://pullback.works/adhd); competitor copy, but consistent with forum themes).

### 2.4 Jobs to be done

1. **When I start work/study and the task is boring or ambiguous, I want an external cue at the moment I drift, so I return before 40 minutes disappear.**
2. **When I reach for a known time sink, I want friction proportional to how weak my resolve is in that moment, so I don't override it reflexively.**
3. **When I look at my week, I want to see where the time went and which nudges actually worked, so I can change my environment without feeling watched.**
4. **When I configure my tools, I want to express rules once — by app, site, game, time, budget, and tone — and trust them to run everywhere, so I stop thinking about the tool.**
5. **When I've had a rough day or I'm on holiday, I want to pause without dismantling the system, so I don't abandon it entirely.**

### 2.5 Pains with current solutions — authentic user language

| User language (quoted) | Source | Product implication |
|---|---|---|
| *“Whenever I used cold turkey, the real problem was I always found a way to circunvent it unless I was too restrictive. Whenever I was too restrive, the blocks would get in the way of productive mode.”* | Reddit r/productivity, Jul 2026, quoted in [trustmebro.reviews](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56) | Binary block/allow is the wrong primitive. Rules need allowances, exceptions, and context; blocking is a last rung, not the first. |
| *“The problem is that I know how to work around these things (you can just edit your clock time to mitigate Cold Turkey ...) and so, eventually, the cravings become enough that I do so even though it's not in my best interest.”* / *“sometimes sites have valuable information... I wish there was an exception to the rule.”* | [Ask HN, Oct 2025](https://news.ycombinator.com/item?id=45523464) | Users bypass brittle enforcement and resent losing legitimate access. Pair low-friction nudges with optional allow-exceptions (e.g., Reddit search, YouTube lectures). |
| *“blocking tools can actually make this worse. Using a blocking tool is tacitly saying 'I can't control myself...' This basically reinforces the belief that you cannot control your problem.”* | Same HN thread | Frame as *regaining agency*, not punishment. Tone and copy matter in onboarding and marketing. |
| *“I had this problem [Screen Time bypass] so I had my son pick a screentime password for me.”* / *“Freedom is very annoying from my experience, the VPN will get in the way of some apps even if they are not in the block list.”* | Reddit users via [Unscroll alternatives to Freedom, Dec 2026](https://www.unscroll.io/alternatives-to/freedom-screen-time-app) | Enforcement leaks and collateral blocking destroy trust. Auto-pause for calls/meetings and app exceptions are must-haves. |
| *“The brick is pricey and it doesn't take a genius to bypass some things, even in Strict Mode, but, man, it's so effective for me.”* | Reddit r/daddit via [Unscroll](https://www.unscroll.io/alternatives-to/freedom-screen-time-app) | People pay for *effective friction*, not theoretically perfect security. Be honest: StillOnTask is a friction/commitment tool, not an anti-tamper boundary. |
| *“Every time I try to open Instagram, I get redirected to the one sec app where I'm forced to wait 10 seconds. This is just long enough for me to think about what I'm doing… saved a whopping 16 hours of time.”* | Reddit r/getdisciplined via [Unscroll](https://www.unscroll.io/alternatives-to/freedom-screen-time-app) | Short, well-timed interruptions can be enough. Design for *one breath of awareness first*, before escalation. |
| *“I have bad ADHD and using this app prevents me from picking up my phone.”* / Forest users report the game layer can become “another number to ignore”; Forest averaged **2.25/5** for reduction strength vs deleting apps (3.38) in Unscroll's Reddit-coded sample. | Forest App Store review & [Unscroll alternatives to Forest, Dec 2026](https://www.unscroll.io/alternatives-to/forest-focus-app) | Do not over-gamify. Streak mechanics and guilt can backfire. A weekly insight + varied cues beats virtual trees. |
| *“I'm actually not distracted, and I feel like I'm being accused... it can't read the room.”* | [Every.to review of Centered.app](https://every.to/superorganizers/review-centeredapp-438838) | **The single best UX warning in the category.** False-positive nudges feel insulting and destroy trust. Context detection and “Why no nudge?” transparency are core features. |
| *“You know how to block everything but then you need YouTube for a tutorial and you disable the blocker and never turn it back on.”* (paraphrase of common HN/Reddit pattern; see [Show HN: ZenBlock](https://news.ycombinator.com/item?id=47112029)) | HN, 2026 | Context-aware rules (work vs distraction; Shorts vs lectures) are the real product. |
| *“I'd just end up using other apps instead”* — an Android Digital Wellbeing user after setting a Reddit timer. | [Sydney Morning Herald](https://www.smh.com.au/technology/can-android-s-digital-wellbeing-feature-help-fight-phone-addiction-20180821-p4zyt2.html) | Track the whole desktop, not one browser or one site. Cross-app/game awareness is the point. |

**Synthesis of pains**

- **Too blunt:** one site/app, one on/off rule; no difference between a YouTube lecture and Shorts, Reddit research and r/all, a game in a tournament and a random Tuesday night.
- **Too easy to beat, or too punitive:** bypass takes five seconds; strict mode then blocks legitimate work. Honest users want escalating friction, not an unwinnable wall.
- **Too expensive / subscription fatigue:** cross-device convenience is sold as $40–$100+/year; desktop-only users subsidise mobile/cloud they don't use.
- **Tone-deaf:** guilt-trip block pages, shame-based streaks, and false-positive accusations; few tools let the user select intensity or ask for mercy.
- **Bloated or opaque:** Electron memory use, cloud accounts, broad telemetry, no CLI/config, data not portable.
- **Not built for the person who will actually configure it:** no config-as-code, no shareable presets/packs, no explainability, no way to test a rule.

### 2.6 Demand signals for ultra-light software

The “extremely lightweight” requirement is not a nice-to-have for this audience; it is a trust signal.

- HN's *“Why aren't there any real alternatives to Electron?”* drew 119 points and 228 comments, with users on 4 GB laptops and complaints that “every Electron app seems to want around 400 MB RAM minimum” ([HN, Mar 2022](https://news.ycombinator.com/item?id=30810724); [HN comment, Aug 2022](https://news.ycombinator.com/item?id=32601049)).
- The 2025 HN thread on Tauri vs Electron (133 points) still concluded that system-WebView apps are usually only about “2x better” than Electron and often “10x worse compared to native apps” ([HN, Nov 2025](https://news.ycombinator.com/item?id=46082291)). **Implication:** don't equate “not Electron” with “lightweight.” Keep the background engine out of any WebView; load a full dashboard only on demand.
- New Windows competitors advertise exactly this: Focus Blocker says “about 9 MB, runs completely offline, no account” ([DEV, Dec 2026](https://dev.to/focusblockerteam/why-i-built-a-strict-hard-to-cheat-windows-blocker-to-stop-pc-gaming-shorts-adult-sites-5273)); Focuser is a Rust tray app; Focusd on the Microsoft Store says “no screen recording, no account, local”; FocusFlow is GPL-2.0 and Windows-only.
- **Recommendation:** publish measured numbers, not adjectives. Claim and prove: installer < 15 MB; idle working set < 25 MB with dashboard closed; < 0.1% idle CPU; one background process; zero network requests in default mode; verifiable with Task Manager, Resource Monitor, and a local firewall/network log.

### 2.7 Demand for humor and roast nudges

**It works when it is layered on a useful product.** Two proven references:

- **Duolingo.** Its passive-aggressive owl notifications became a meme engine. A notification saying “these reminders don't seem to be working; we'll stop sending them” reportedly lifted retention ~3%; the company has said guilt-laden alternatives tested 5–8% less effective ([WSJ transcript](https://pickscribe.com/v/9KqrnBiyBQ8/); [Fast Company, 2022](https://www.fastcompany.com/90741819/how-duolingo-built-a-250-million-brand-by-being-kind-of-a-jerk)). Duolingo grew a 4M-follower TikTok account and 24.2M daily users on the back of the unhinged-owl persona ([El País, Dec 2024](https://english.elpais.com/lifestyle/2024-12-22/we-havent-seen-you-in-a-while-duolingos-passive-aggressive-strategy-for-keeping-users-hooked.html)). **Caveat:** the same coverage documents complaints that guilt-based reminders made some users (and children) feel bad; the tone works best when users can opt out.
- **CARROT Weather.** A weather app with five personalities from “professional” to profanity-laden “overkill,” 4.7 stars from 89K US ratings, Apple Design Award and App of the Year. Apple's own profile stresses that underneath the jokes it had to be a best-in-class weather app; personality can be turned off ([Apple Developer, 2021](https://developer.apple.com/news/?id=kf623ldf); [App Store](https://apps.apple.com/us/app/carrot-weather-alerts-radar/id961390574); [problem2product review](https://problem2product.substack.com/p/does-carrot-weather-solve-a-problem)). **Lesson:** StillOnTask must be a credible tracker/nudge engine first; the roast is the voice, not the product.

**The 2026 roast wave (competitive validation + crowding):**

| Product | What it is | Evidence / price | Takeaway for StillOnTask |
|---|---|---|---|
| [Toxic Coach](https://toxiccoach.com/) | Alarm/habit app with gremlin, drill sergeant, mom, ex voices; mild/spicy/savage; mercy mode; roast cards | 7-day free trial; Pro monthly/yearly/one-time (App Store) | “Roast the excuse, never the person” is the right content policy. Roast cards are a growth loop. |
| [Toxic Flamingo](https://apps.apple.com/fr/app/toxic-flamingo-to-do-tasks/id6759795623?l=en-GB) | iPhone to-do/accountability app with “Productivity through emotional damage,” Rage/Hardcore modes, app blocking | Subscription required; ratings too few to display | The exact phrase “emotional damage” is already used in-market; don't build the brand on that phrase alone. |
| [FocusGuard](https://focus.researchdatamining.com/), [Roastr](https://www.rostr.org/), [Roast My Focus](https://www.roastmyfocus.com/) | Android/browser roast blockers; tone selectors, “shame unlock,” camera/attention tracking, AI lines | Early/beta; Roast My Focus claims 2M+ TikTok views | Strong short-form proof; shallow moats. None is a Windows system-wide config tool. |
| [Lock In](https://github.com/gracezrx/lock-in) | MIT, macOS 13+ (Apple silicon) + Chrome extension; 4-level escalation (corner card → voice → yellow full-screen → red block), personalities, to-dos | Created Nov 2026; 4 GitHub stars at check; free | **Closest conceptual competitor.** Validates escalation ladder + personalities; Mac-only, voice/AI-forward, to-do-centric, not config-as-code. |
| [Timely](https://forums.macrumors.com/threads/timely-your-strict-disapproving-mom-in-focus-timer-form-books.2497710/) | Mac focus timer with “disapproving mom” tone, presence detection, blocking; sarcastic commentary “yet to be added” | Beta, free during beta (Dec 2026) | Tone + presence is a live 2026 theme; speed to a polished Windows build matters. |
| [Ruin My Day](https://ruinmyday.sergiosartorelli.dev/) | Browser extension onboarding for “emotional damage,” roast intensity (Gentle/Spicy/Chaotic), no-go topics | Free, Chrome/Firefox extension | Its onboarding and “no-go topics” are good ideas to match or beat. Browser-only. |
| [Guilt-3P](https://github.com/Astrasv/Guilt-3p) | CLI that roasts developers when distracted; no blocking | MIT, Jan 2026; 0 stars | Shows builder appetite for lightweight/dev-native tools; tiny distribution. |

**Conclusion:** humor/roast nudges are a proven attention and retention mechanic, but the market is already noisy. StillOnTask's differentiation must be **the combination**: system-wide app + site + game context, local-only privacy, measured lightweight footprint, deep configurability/CLI/packs, and a nudge ladder that is funny without being cruel.

---

## 3. Competitive landscape, pricing and business model

### 3.1 Incumbent pricing (checked Oct–Dec 2026)

| Product | Free tier | Paid pricing | Trial / guarantee | Platforms | Notes |
|---|---|---|---|---|---|
| **Cold Turkey Blocker** | Website blocking, exceptions, timed blocks, statistics; 7-day Pro trial in app | **$45 one-time** Pro (US checkout; lifetime updates; all personal PCs) — earlier $39 references are outdated ([pricing](https://getcoldturkey.com/pricing/); [ToolGPA, Oct 2026](https://toolgpa.com/tools/cold-turkey/pricing); [Nudge, Dec 2026](https://nudgefocus.app/blog/cold-turkey-free-vs-pro/)) | 7-day trial; full refund within 30 days; students 20% off | Windows, macOS | Gold standard for strictness and one-time pricing; dated UX, no personality/config ecosystem. |
| **Freedom** | Manual sessions up to 2 hours, unlimited devices, custom blocklists | **$8.99/mo**, **$39.99/yr** (≈$3.33/mo), **Forever** list $199, shown at **$99.50** (Dec 2026) ([pricing](https://freedom.to/premium/); [forever](https://freedom.to/forever/)) | 7-day trial on yearly; web refunds: 30 days yearly/Forever, 72h monthly ([terms, Dec 2026](https://freedom.to/terms)) | Win, Mac, iOS, Android, Chromebook | Cross-device sync is the killer feature; subscription + VPN/Screen Time conflicts are the complaints. |
| **FocusMe** | None (14-day trial) | **$17.95/mo**, **$119.40/yr** (≈$9.95/mo), **$449 lifetime** ([pricing](https://focusme.com/pricing/)) | 14-day trial, no card; 60-day money-back; students/teachers 30% off | Win, Mac, Linux, Android, iPhone | 5 PCs + 3 phones; strongest anti-tamper/enforced mode; expensive and complex. |
| **RescueTime** | Lite (basic tracking/reporting) | Solo: **$7/mo annual ($84/yr)** or $9/mo; Solo+ $12 annual/$15 monthly; Team $10/user annual ([pricing](https://www.rescuetime.com/pricing); [help](https://help.rescuetime.com/article/81-what-are-the-differences-between-premium-and-lite-accounts)) | 14-day trial on paid plans | Win, Mac, Android | Tracking/insights-first, cloud account, not a nudge/roast tool; good benchmark for reports. |
| **Opal** | 3 recurring rules, basic timers, today-only score | **$8.33/mo annual ($99.99/yr)**, **$19.99/mo**, **$399 lifetime** ([pricing](https://opalapp.com/pricing)) | 1-week trial yearly, 3-day monthly; 30-day money-back on web; students 40% off | iPhone, Android, Mac (no Windows) | Polished mobile leader; expensive; Hard Mode; proves premium WTP on mobile. |
| **one sec** | One app of choice, breathing pause | Web store: **$3.99/mo, $19.99/yr, $99.99 lifetime**; App Store US lists $6.99/mo ([store](https://web.one-sec.app/store); [App Store](https://apps.apple.com/us/app/one-sec-screen-time-focus/id1532875441)) | 1-week free trial | iPhone, Android, Mac, browser extension (no native Windows app) | Research-backed pause mechanic; single-purpose; price varies by channel. |
| **ScreenZen** | Full blocker, delays, limits, strict blocks; “completely free” ([site](https://screenzen.co/)) | Donation-supported; tips $5–$40; Halo device $49; late-Dec 2026 US listing shows optional Practice $3.99 and Practice Pro $6.99 per month ([Unrotten, Dec 2026](https://unrotten.app/blog/screenzen/); [Lifestack](https://lifestack.ai/blog/screenzen-review)) | None standard | iOS, Android, Mac, Windows | Free/donation baseline; monetisation evolving; friction-first, no roast/config depth. |
| **Forest** | Free timer, Deep Focus blocking, one soundscape; ads outside sessions | **Plus** subscription; US App Store reference **$5.99/mo or $35.99/yr** (regional variation); old Pro no longer sold ([official FAQ](https://www.forestapp.cc/llms-full.txt); [Nurrow, Dec 2026](https://nurrow.app/forest-app-pricing)) | Free Plus trial; store refunds | iOS, Android, browser extension | Gamified focus; Reddit sample rates reduction weaker than deleting apps; demonstrates risk of novelty and subscription backlash. |
| **Brick** | App free with hardware | **$59 one-time** device; Brick Night $129; optional **Brick Membership $60/yr** on waitlist ([device check](https://www.kickscroll.com/blog/does-brick-need-a-subscription); [membership page](https://getbrick.com/pages/membership-waitlist-a)) | 30-day returns; no subscription required | iOS/Android | Physical friction commands WTP; phone-only; shows “own it once” is a selling point. |
| **LeechBlock NG** | Everything: up to 30 block sets, schedules, limits, lockdown, password | **Free; no Pro tier exists** (MPL-2.0) ([ToolGPA, Oct 2026](https://toolgpa.com/tools/leechblock-ng/pricing)) | N/A | Chrome, Edge, Firefox, Chromium | Strong free browser-only baseline; dense UI; no apps/games/phone. |

### 3.2 New 2026 entrants that compress the “blocker” price

| Product | Price | Notes |
|---|---|---|
| **Halt** ([haltmode.com](https://haltmode.com/)) | Free 7-day Pro trial, then **$29 one-time** for Pro | Windows sites/apps/games, daily limits, locks; no subscription; directly anchors the “cheap one-time Windows blocker” price. |
| **Still** ([stillfocus.fyi](https://stillfocus.fyi/support); [GitHub](https://github.com/limpy183-dev/Still)) | Free, MIT | Windows app + Chrome/Edge extension; sessions, limits, to-dos, alerts; unsigned (SmartScreen warning). |
| **Focusd** ([Microsoft Store](https://apps.microsoft.com/detail/9nf3t8j7fbhd)) | Free core + in-app purchases | Windows; local-first; uses app/window title/page address to block feeds while letting work through. |
| **Focuser** ([GitHub](https://github.com/aadeshrao123/Focuser)) | Free, MIT | Rust tray app; blocks sites/apps, quotas, Pomodoro, lock; Windows primary; ~100 stars. |
| **FocusFlow** ([GitHub](https://github.com/TITANICBHAI/FocusFlow-PC)) | Free, GPL-2.0 | Windows app/site blocker, daily allowances, presets, PIN, Store + winget. |
| **Focus Blocker** ([DEV, Dec 2026](https://dev.to/focusblockerteam/why-i-built-a-strict-hard-to-cheat-windows-blocker-to-stop-pc-gaming-shorts-adult-sites-5273)) | Free core | ~9 MB, Rust + Tauri, offline, strict mode, schedules, open limits; Store + direct. |
| **Hup** ([Yorben, Dec 2026](https://yorben.me/guides/best-website-blockers-students/)) | Free, MIT | Mac/Windows; warns after 10 seconds then closes tab; Windows can't yet distinguish Shorts. |
| **DigitalZen** | Free browser add-on; paid from ~$3/mo | Windows/Mac/Linux/Android; strong anti-bypass; subscription. |

**Strategic read:** basic blocking is being given away. StillOnTask should not compete on “most unbypassable blocker” in v1. It should compete on **the quality and configurability of the nudge experience plus whole-desktop context**, with optional strictness as a Pro feature for users who want it.

### 3.3 Willingness to pay and subscription fatigue

**Evidence that one-time pricing fits this category**

- Cold Turkey has charged a one-time fee for years and still anchors the “privacy-respecting, non-subscription, old-fashioned desktop app” recommendation on HN and Reddit ([trustmebro compilation](https://www.trustmebro.reviews/p/cold-turkey-d02d8c56)).
- Every major player now offers a lifetime/one-time option, even subscription-first ones: Freedom $199 list ($99.50 promo), Opal $399, one sec $99.99, FocusMe $449, Brick $59 hardware. Halt launched at $29 once.
- BSA's March 2026 US survey (n=1,067) found **42% side with the critique that subscriptions force ongoing payments when a one-time option would do** (58% side with subscription benefits), **54% say “too many similar subscriptions” is definitely a reason to cancel**, and **60% cite “signed up for a specific task and no longer need it when that's completed” as a definite reason to cancel** ([BSA PDF](https://www.bsa.org/files/reports/03192026bsausconsurv.pdf)). Exam-season use is exactly a “specific task that ends” — a subscription is a poor fit for the student job.
- Bango's Jan 2026 survey (4,000 US/UK consumers) found **23% of Americans spend more than they can afford on subscriptions, rising to 41% of Gen Z** ([Bango PDF](https://bango.com/wp-content/uploads/2026/04/Bango_Subscription_Signals_Report.pdf)).
- A December 2026 analysis of RevenueCat's 2026 data notes lifetime/one-time options are a minority (4–18% of paywalls), but common alongside subscriptions; this is a wedge, not proof that everyone wants one-time ([Futigo](https://futigo.io/insights/one-time-purchase-vs-subscription-apps-2026)).

**Evidence that subscriptions are still viable:** Opal's monthly plan costs about 2.4× its annual plan over a year, and its Hard Mode is paywalled; Freedom's scheduling and Locked Mode are paywalled; FocusMe and RescueTime sustain recurring revenue. Opal's founder has said moving to freemium cut paid conversion from 20% to 9% while growing daily actives and revenue ([Dataintelo](https://dataintelo.com/report/app-blocker-market)). **Freemium lowers conversion but expands reach; the question is whether StillOnTask can convert enough free users at $29 once.**

**Recommended model: Free core + one-time Pro**

| Tier | Price | Includes | Why this line |
|---|---|---|---|
| **Free forever** | $0 | Local tracking of foreground apps, browser domains, games; unlimited rules (one active profile at a time); daily/weekly budgets and schedules; 2 nudge voices (Gentle/Curious) with 3 surface options; Deep Work + Exam Season presets; tray + today view; TOML config, hot reload, CLI, import/export; 7-day history; pause/Mercy mode | A free tier must be genuinely useful and credible to builders; config/CLI must not be paywalled or the “configurable as fuck” promise looks like bait. |
| **Pro (one-time)** | **$29** regular; **$19** founder/launch price for first 250–500; students 40% off | All nudge packs (Sassy, Roast, Emotional Damage + themed packs + future first-party packs); unlimited profiles + date-bounded modes (Exam Season, Vacation) + ADHD-friendly/Gamer/Wind-Down presets; strict enforcement (typed challenge, cooldown, escalation, optional service); full history + weekly reports/share cards; priority support; Pro badge | Sells *voice, enforcement, and depth*, not basic tracking. Anchored below Cold Turkey $45, level with Halt $29. |
| **Optional later** | Tips; $4.99 seasonal pack drops; supporter subscription with no exclusive core features; team/classroom licences | Only if users ask. No mandatory subscription in v1. | Preserves “own it forever” goodwill; creates upside without betraying the model. |

**Price test plan:** A/B the landing page between $19, $29, and $39 founder/regular framing with pre-orders; run a Van Westendorp-style 4-question price survey with 30 interviewees. Expect students to cluster at free–$15 and developers at $20–$40. **Recommendation: launch founder price $19, then hold $29 for v1; do not start at $39–$45 without broader feature parity with Cold Turkey.** Avoid “lifetime updates forever” wording; say “all 1.x updates included” and reserve the right to charge for a future major version (or commit to 2+ years of updates, matching the FSL spirit).

**Revenue reality check (list $29, Paddle/Polar 5% + $0.50 fee, before tax):** net ≈ $27.05 per sale. 250 sales ≈ $6.8k; 1,000 ≈ $27k; 5,000 ≈ $135k gross. At $19 founder price, net ≈ $17.55/sale. A solo developer can make this a meaningful side income at 1,000–5,000 units/year, but it will not replace a salary on code alone. Distribution is the constraint.

**Payments and merchant of record (MoR):**

- **Paddle:** 5% + $0.50 per checkout transaction, no monthly fee, no listed surcharges; handles tax, fraud, chargebacks, buyer support ([Paddle pricing, 31 Dec 2026](https://www.paddle.com/pricing)).
- **Polar:** Starter free, 5% + $0.50; paid plans lower rates ($20/mo Pro 3.8% + 40¢, etc.); +1.5% for non-US cards ([Polar pricing, 31 Dec 2026](https://polar.sh/resources/pricing)).
- **Lemon Squeezy is not an option:** its homepage says it is no longer accepting new sign-ups and will shut down on 31 March 2027 ([lemonsqueezy.com, 31 Dec 2026](https://www.lemonsqueezy.com/)).
- **Recommendation:** start with **Polar Starter** (developer-friendly, license keys, no monthly fee) or **Paddle** if you want the most established all-in MoR; validate out-of-country card surcharges on your actual buyer mix. Issue a signed offline licence file (email + key) so the app never needs an account or network call to run.

---

## 4. Brand and name check: “StillOnTask”

### 4.1 Availability snapshot (31 Dec 2026)

| Asset | Result | Method |
|---|---|---|
| `stillontask.com` | **Unregistered** | Verisign RDAP returned 404; DNS NXDOMAIN |
| `stillontask.app` | **Unregistered** | Google Registry RDAP 404; DNS NXDOMAIN |
| `stillontask.io` | **Unregistered** | RDAP.org 404; DNS NXDOMAIN |
| `stillontask.dev`, `stillontask.net` | **Unregistered** | RDAP 404 |
| GitHub user/repo `stillontask` | **Available** (404); GitHub repo search `stillontask` = 0 | GitHub API |
| npm package `stillontask` | **Available** (404; search = 0) | registry.npmjs.org |
| Web search `"StillOnTask"` | No exact product found; only related names (see below) | Web search |
| X/Twitter `@stillontask` | **Inconclusive** — x.com returns a JS shell to unauthenticated requests; no mention found in search | Manual check needed |

RDAP 404 means no registration record at query time; domains can be registered by someone else at any moment. **Register `.com` (primary) and defensively `.app`/`.io`/`.dev` within the week if the name is retained.**

### 4.2 Similar names and confusability

| Name | What it is | Risk |
|---|---|---|
| **StayOnTask** | Android app by Jay Muntz (2010) that randomly asks whether you're on task; active [stayontask.com](https://www.stayontask.com/) (“Stay on Task” for ADHD/autism/dementia); reviewed by [ADDitude](https://www.additudemag.com/task-app-review-can-stayontask-help-add-adults/) and [Amazon Appstore](https://www.amazon.com/Jay-Muntz-StayOnTask/dp/B0060M9AAI) | **Highest.** One vowel apart (Still vs Stay), near-identical concept (“checks up on you” vs “still on task?”), likely search/app-store confusion. |
| **StillOnIt** | [stillonit.com](https://stillonit.com/): free Mac/Windows tray time tracker; popup asks “Still on the same task?”; local SQLite, no account | **High.** “StillOnIt” vs “StillOnTask,” same tray/time-tracking context, adjacent positioning. |
| **OnTask** | [GitHub: alejandrovegab/OnTask](https://github.com/alejandrovegab/OnTask) (created Oct 2026): macOS menu-bar app asking “Still on task?” when you drift | **Medium-high.** Uses the exact phrase as its core prompt; different platform and small (1 star), but conceptually closest. |
| **Still** | [stillfocus.fyi](https://stillfocus.fyi/support), [GitHub](https://github.com/limpy183-dev/Still): free Windows focus/blocker app + Chrome/Edge extension | **Medium.** Shares “Still,” Windows focus context, free/open-source. |
| **Stilltask** | iOS lock-screen Google Tasks widget ([stefkuk.com](https://stefkuk.com/mobile_apps/stilltask)) | Low-medium; different job, similar spelling. |
| **Overstay** | Your own browser extension/repo | Existing asset; could be umbrella brand or companion name. |

Also nearby: **OneTask** (AI to-do app, `onetask.me`), **One Thing at a Time**. These dilute “one task” style names in search.

### 4.3 Connotations, memorability and trademark

- **Strengths:** Literal and instantly understandable; reads as a friendly check-in (“Still on task?”), not a punitive blocker; pairs naturally with the nudge ladder and a mascot/voice; easy to say; 11 letters, three words is manageable; `.com` is available.
- **Weaknesses:** Verb phrase + descriptive; hard to trademark alone (likely descriptive of software that checks whether a user is on task). “Still” can feel passive or nagging; “StillOnTask” and “StayOnTask” collapse in spoken English and autocorrect/search. App-store search will surface StayOnTask. It does not signal “roast” or “humor” — the personality has to come from the mascot/copy.
- **Trademark check:** No exact “StillOnTask” product surfaced, but **no formal USPTO/IPO clearance was completed** (the USPTO search UI is interactive/JS-rendered and not a legal opinion). Before spending on a logo, packaging, or a paid launch, pay for a clearance search (USPTO classes 9 and 42; also EU/India if selling there) covering “StayOnTask,” “StillOnIt,” “OnTask,” and “Still.” Treat this report as a quick screen only.

### 4.4 Recommendation

1. **Keep StillOnTask as the working product name.** Its semantic fit is excellent: the product's core question is literally “Still on task?” The `.com` is available, and no exact product exists.
2. **Secure `stillontask.com` and handles now** (GitHub org/user, npm scope, X/Instagram/TikTok/YouTube, Discord). Don't buy expensive trademark or logo work yet.
3. **Differentiate visually and verbally from StayOnTask/StillOnIt.** Use a distinctive wordmark (e.g., the “O” as a clock/tray dot), a defined voice, and the full title in stores: **“StillOnTask — Nudge & Focus Monitor for Windows”** or **“StillOnTask: Still on task?”** Avoid generic blue-shield/blocker imagery.
4. **If formal clearance rejects the mark, fall back to Overstay as the umbrella brand** (you already have the repo and identity) and keep **StillOnTask** as the nudge-engine feature name (“Overstay's StillOnTask nudge engine”). Alternative candidate names to clear only if needed: **OffTask**, **Nudgewright**, **DriftMeter** (none checked here).
5. **Do not rename the companion extension yet if you choose the Overstay umbrella; do rename it now if StillOnTask is the umbrella** — since Overstay has no store listing, this is the cheapest moment. Store title suggestion: **“Overstay Companion for StillOnTask.”**

---

## 5. Product shape and UX

### 5.1 Design principles

1. **Quiet by default, loud on request.** It lives in the tray; the dashboard is optional. Default tone is curious, never roast.
2. **Context over blanket bans.** Know the difference between a YouTube lecture and Shorts, Reddit research and r/all, a scheduled tournament and a random Tuesday night.
3. **Progressive disclosure, not simplification.** Onboarding asks three questions; power users can reach TOML, CLI, and packs in one click.
4. **Explain every intervention and every non-intervention.** “Why no nudge right now? You're in a Zoom call.” “Next nudge in 4m 12s if still on x.com.”
5. **Local by construction.** No account, no network calls by default, no screenshots, no keystrokes, no window titles stored, domain-level aggregates only. Store path only as a transient match/category token, not browsing history.
6. **Funny about behavior, never cruel about the person.** Mercy mode, tone opt-in, no-go topics, and respect for calls/meetings/games.
7. **Friction is user-chosen.** Nudge intensity, dismiss difficulty, and blocking are separate axes.
8. **Measurably tiny.** Native/native-light background engine outside any WebView; full dashboard loaded on demand.

### 5.2 The layered UX model

| Layer | Who it's for | Surface | What it offers |
|---|---|---|---|
| **L0 Smart defaults** | Everyone | Tray + onboarding | Sensible tracking, idle detection, meeting/call auto-pause, built-in voices, one-click pause/Mercy. Zero config required. |
| **L1 Presets & quick add** | 80% of users | Onboarding, tray, Rules tab | Preset profiles: **Deep Work, Exam Season, ADHD-friendly, Wind-Down, Gamer**. Quick-add chips (“Roast me on X during study hours”, “No Steam after midnight”). Visual rule cards in plain language. |
| **L2 Visual rule builder** | Curious tinkerers | Rules tab | Rule = **When** (target + schedule + context) → **Limit** (daily budget, continuous session, per-open) → **Ladder** (time → intensity → surface → consequence). Test button, duplicate, enable/disable, conflict explanation. |
| **L3 Power config** | Builders, user #1 | TOML file, CLI | `%APPDATA%\StillOnTask\config.toml` with JSON Schema, hot reload, profiles/inheritance, per-app/site/game/schedule/nudge rules, imports. CLI: `sot status`, `sot pause 1h`, `sot profile exam_season`, `sot rules test`, `sot export`. GUI edits reflect in TOML and vice versa. |
| **L4 Sharing & packs** | Community | Files, GitHub, in-app import | Export/import rule packs and nudge packs as signed/plain `.zip`/TOML; “Copy TOML” on every rule card; share links via GitHub gist; no remote code execution. |

This gives Arudchayan the “configurable as fuck” system without making a first-time student read a config file. **The rule card is the bridge:** every card has a “View TOML” toggle; editing the TOML validates live, hot-reloads, and updates the card.

### 5.3 Onboarding flow and first win

Target: **under 2 minutes, zero account, one live nudge before the main window appears.**

| Step | Screen | Copy / interaction |
|---|---|---|
| 0 | Install & launch | Tray icon appears. Windows notification: “StillOnTask is watching. No account. No cloud. Click to set it up.” If companion extension is not installed, app-level tracking still works. |
| 1 | **What eats your time?** | Chip grid: YouTube, YouTube Shorts, X, Reddit, TikTok, Instagram, Discord, Steam/games, “Choose an app…”, “Choose a website…”. Installed apps/games auto-detected. Microcopy: *“We see app names and website domains. Never page content, keystrokes, or screenshots.”* |
| 2 | **When should I care?** | Preset cards with plain-language summaries: **Deep Work** (Mon–Fri 09:00–17:00), **Exam Season** (until a date, 08:00–22:00 + wind-down), **ADHD-friendly** (curious tone, adaptive check-ins, Mercy mode visible), **Gamer** (no Steam/game launchers after 23:30; optional), **Custom**. Each shows an “Edit later” hint. |
| 3 | **How should I talk to you?** | Voice cards with **Preview**: Curious (“hmm? what you doing”), Gentle (“Still on task?”), Sassy, Roast, Emotional Damage (preview bleeped; 18+ opt-in). Intensity slider; “Roast the behavior, never the person”; no-go topics under Advanced. Default: **Curious**. |
| 4 | **You're on.** | Summary card: “Watching apps + websites. X and YouTube Shorts after 10 minutes during Deep Work → Curious; after 20 → Roast.” Primary button **“Start watching.”** Secondary: “Install browser companion” with Chrome/Edge/Firefox buttons and live connection indicator. |
| 5 | **First win** | A 5-second on-screen demo nudge fires using a safe built-in demo page/notification: “hmm? what you doing — this is what a nudge feels like. [Back to work] [Preview another voice].” Tray shows live activity and next nudge countdown. |

**Activation metrics to instrument locally (opt-in only):** install → companion connected; first rule created; first real nudge delivered; first nudge acknowledged; day-7 return; rule edited or added. If <50% of users see a real nudge in their first session, onboarding has failed.

**Handling extension installation:** browsers do not allow silent extension installs. Make app-level tracking useful immediately; show a persistent but dismissible tray prompt (“See sites too — install the 30-second companion”), open the right store page, and detect the connection via the local bridge. In v0.1 alpha, a signed sideload ZIP is acceptable; public beta uses stores.

### 5.4 Tray, mini dashboard and nudge surfaces

**Tray flyout (the home screen for 90% of interactions):**

```
┌──────────────────────────────────────┐
│ StillOnTask                  ● active│
│ Now  Chrome · x.com          12m today│
│ ▓▓▓▓▓▓░░░░░░░░░  12 / 20 min         │
│ Next: Roast interstitial in 8m if X   │
│──────────────────────────────────────│
│ Nudge me now   [ Curious ▾ ]   [ ▶ ] │
│ Pause: [15m] [1h] [Until tomorrow]   │
│ Mercy mode (gentle for 24h)          │
│ Open dashboard                  Ctrl+O│
└──────────────────────────────────────┘
```

- Left-click tray: flyout. Right-click: Pause, Quick profile switch, Settings, Quit.
- Tray tooltip: “StillOnTask — Chrome · x.com — 12m today”.
- “Why no nudge?” is one click: shows context (in a call, quiet hours, no active rule, already nudged 3m ago) so users trust silence as much as interruption.

**Main window information architecture**

| Tab | Contents | Primary actions |
|---|---|---|
| **Today** | Now card, timeline, time by app/site/game, active rule progress, nudges received/acknowledged, “time reclaimed” estimate | Pause, start focus session, add quick rule, open weekly report |
| **Rules** | Rule cards grouped by profile; plain-language ladder; conflict/inheritance view; “Test rule”; “View TOML”; add with Quick Add or Form | Create/edit/duplicate/toggle/test; set priority/exception |
| **Packs** | Installed nudge voices, intensity, preview, lines, variables, no-go topics; import/export | Preview, install, edit, import from file, create pack |
| **Insights** | 7/30-day charts, hour-of-day heatmap, nudge response rates, best/worst windows, rule effectiveness; share card export | Change range, export CSV/JSON, suggest rule tweak |
| **Settings** | General, Tracking & Privacy (excluded apps, private windows, retention), Nudges & Notifications (sound, monitor, focus assist), Startup, Shortcuts, Config & CLI, About/Updates | Search settings (`Ctrl+K`), open config folder, copy diagnostics |

- Persistent header: profile selector (Deep Work / Exam Season / Custom), watch/pause toggle, global pause, “Nudge me now.”
- Settings search/command palette (`Ctrl+K`): jumps to any setting, rule, pack, or doc paragraph; actions like “Pause for 1 hour”, “Turn off Emotional Damage”, “Open config.toml”.
- Accessibility: full keyboard navigation, screen-reader labels, high-contrast theme, reduced motion, no flashing, sound off by default for low levels; all hotkeys rebindable.
- Localization-ready: all copy and nudge packs externalized; English first, then Hindi/Spanish/German/Portuguese based on user demand.

**Nudge surfaces (separate from intensity, combine freely):**

- **Tray pulse/toast** — non-modal, top-right, 6–10s, no focus steal.
- **Windows notification** — for high-priority; action buttons “Back to work” / “5 more min”.
- **Interruption card** — centered, 480×280, stays until dismissed or auto-dismisses; supports typed dismissal.
- **Full-screen card** — primary monitor, blurred/dimmed background, chosen sound, strongest copy; never on during calls/games unless explicitly allowed.
- **Optional actions** — close tab/window, minimize, block until time/budget resets (Pro); these are actions, not tone levels.

```
┌──────────────────────────────────────────────┐
│  ROAST · LEVEL 3/5                           │
│                                              │
│  You opened x.com “just to check something”  │
│  22 minutes ago. The exam will not check     │
│  itself.                                     │
│                                              │
│  x.com · 22m today · Deep Work               │
│                                              │
│  [ Back to work ]      [ 5 more minutes ]    │
│  Dismiss: click · 3s cooldown                │
└──────────────────────────────────────────────┘
```

### 5.5 Nudge engine: five intensity levels, one tone contract

Intensity is not the same as blocking. A user can run Emotional Damage without blocking anything, or use Gentle with Strict block. Keep the axes separate and label them clearly.

| Level | Name | Default state | Surface | Example copy | Dismissal |
|---|---|---|---|---|---|
| 0 | **Silent** | On | Tray/dashboard only | None | N/A |
| 1 | **Gentle** | Available | Tray pulse / soft toast | “Still on task?” | Click / auto-fade |
| 2 | **Curious** | **Default** | Toast / notification | “hmm? what you doing — 12 minutes on x.com.” | “Back to work” / “5 more min” |
| 3 | **Sassy / Roast** | Opt-in, 16+ | Interruption card | “You've refreshed x.com 14 times. The feed has no new information. The exam does.” | Buttons or auto after 10s; optional cooldown |
| 4 | **Emotional Damage** | Opt-in, 18+, profanity filter on | Full-screen card + optional sound | “Bold of you to spend 40 minutes on YouTube Shorts during exam week. Your future self is taking notes.” | Typed phrase or 5s wait + explicit “I'm choosing this” (Pro); optional close action |

**Rules for content**

- Roast the **behavior**, never the person: no appearance, body, identity, intelligence, health, trauma, family, self-harm, or slurs. Write this into the pack format and store listing.
- Every pack supports **no-go topics**, a profanity filter, and a **Mercy mode** (one click: gentle/pause for 24h; roasts never fire during Mercy).
- **Read the room:** auto-suppress higher levels during calls/meetings/presentations, desired full-screen media, quiet hours, and when the user is “in flow” on an allowed work app; optional “gaming respect” mode for full-screen games (use Windows toast/outside overlay, never inject into the game, avoid anti-cheat conflicts).
- **Anti-repetition:** each built-in pack ships with 40–80 lines per level; choose with cooldown + “recently used” exclusion; template variables `{app}`, `{site}`, `{minutes}`, `{budget_left}`, `{profile}`, `{time_window}`, `{streak_phrase}`; allow user-edited packs. Freshness is the retention feature — plan free monthly line drops or user/community packs.
- **Escalation ladder per rule**, not global: e.g., at 10m Curious toast; at 20m Roast card (5m cooldown); at 40m Emotional Damage + optional close tab. After “Back to work” resets drift, the ladder cools down; after “5 more min” the next rung advances.
- **Adaptive check-ins (v0.2 idea):** like OnTask's “Still on task?” cadence, extend the gap after each genuine “yes” (3 → 5 → 7 → 10 → 14 → 20 minutes) so focused users are interrupted less; reset on drift. This is a strong ADHD-friendly differentiator and fits the name.
- **Tone preview and consent:** onboarding defaults to Curious; Roast/Emotional Damage require an explicit “Enable” toggle and show a preview. Never surprise a new user with a harsh line.

**Nudge pack format (illustrative TOML):**

```toml
[pack]
id = "deadpan-robot"
name = "Deadpan Robot"
intensity = "roast"          # gentle | curious | sassy | roast | emotional_damage
language = "en"
min_age = 16
version = "1.0.0"

[lines]
roast = [
  "You have been on {site} for {minutes} minutes. Bold strategy, {profile}.",
  "That tab is not going to finish your thesis. I checked.",
  "This is your {nudge_today}th visit to {site} today. The website is not learning anything new.",
]
```

*(Illustrative schema; final schema should be versioned with a JSON Schema and validated on import/export. Packs are data, never executable code.)*

### 5.6 Deep configurability: what “configurable as fuck” should mean

**Rule dimensions**

- **Targets:** executable/process name; optional window-title regex (off by default for privacy); browser registrable domain; domain + path prefix/category token (`youtube.com/shorts`, `youtube.com/watch`, `reddit.com/r/all`); game/launcher (`steam:*`, specific Steam AppID/exe if detected); bundles (`social`, `video`, `games`, user-defined).
- **Conditions:** time-of-day windows; weekdays; date ranges (exam season, vacation); cumulative daily budget; continuous session threshold; per-open count; context (call/meeting, full-screen, presentation, idle, on battery, work profile active); “only when browser foreground” vs “audible background.”
- **Actions/ladder:** level, pack, surface, sound, cooldown, escalation, dismiss options, optional close/block, grace period.
- **Profiles:** named sets with inheritance (`exam_season extends deep_work`), activation by schedule/date/manual/CLI, per-profile tone overrides.
- **Exceptions:** per-rule allowlists/denylists; “work mode” allow; temporary allow for 5/15/60 minutes (logged as a “gave in” event if enabled).
- **Global settings:** idle threshold (default 60s), day reset hour, data retention (default 90 or 365 days), excluded apps/private sites, launch on startup, update channel, backup path.
- **Precedence:** specific rule beats general rule; a documented resolution order with an “Explain” panel. No hidden magic.

**Example `config.toml` (illustrative, compact):**

```toml
schema = 1
active_profile = "exam_season"

[settings]
autostart = true
idle_after_seconds = 60
pause_on_calls = true
store_window_titles = false
check_for_updates = true

[profiles.exam_season]
extends = "default"
active_until = "2027-05-31"
quiet_hours = "23:30-06:30"

[[rules]]
id = "x-during-study"
profile = "exam_season"
target = [{ site = "x.com" }, { site = "twitter.com" }]
when = { days = ["mon","tue","wed","thu","fri"], between = ["08:00","18:00"] }
budget = { daily = "20m" }
ladder = [
  { at = "10m", level = "curious", surface = "toast" },
  { at = "20m", level = "roast", surface = "card", cooldown = "5m" },
  { at = "40m", level = "emotional_damage", surface = "fullscreen", action = "close_tab", cooldown = "10m" },
]

[[rules]]
id = "shorts-in-study"
profile = "exam_season"
target = [{ site = "youtube.com", match = "shorts" }]
when = { between = ["08:00","18:00"] }
budget = { continuous = "10m" }
ladder = [{ at = "10m", level = "roast", surface = "card" }]

[[rules]]
id = "steam-after-midnight"
profile = "exam_season"
target = [{ game = "steam:*" }]
when = { between = ["23:30","06:30"] }
action = { level = "emotional_damage", surface = "fullscreen", dismiss = { type = "type_text", text = "I am choosing to wreck tomorrow's exam." } }
```

**Quick-add / natural-language-ish rule creation (local, deterministic, no cloud AI):**

- Input examples: “Roast me if I'm on x.com for more than 20 minutes during exam hours”; “no Steam after 11:30pm”; “gentle nudge after 45m on Reddit”.
- A local parser extracts target, budget, schedule/profile, and level, then shows a **parsed rule preview** for confirmation. Unknown phrasing falls back to a pre-filled form rather than guessing.
- Builder audience loves this because it produces TOML immediately; non-builders never need to see the TOML.

**CLI examples:**

```
sot status                 # now: Chrome — x.com; rule x-during-study; next nudge 8m
sot pause 25m              # or 1h / --until-tomorrow
sot profile exam_season
sot rules test x.com --at 14:30
sot packs install ./deadpan-robot.zip
sot export --with-config --out backup.zip
sot --json status          # for scripts/status bars
```

**Why TOML over YAML/JSON:** comments, no significant-whitespace traps, familiar to Rust/Windows devs, good editor support. JSON Schema + `sot config validate` gives errors with line numbers in both GUI and CLI. Keep a stable schema version and migration tool.

**Sharing:** rule packs = `config.toml` subset + metadata; nudge packs = data-only. Import always previews what will be added/changed and never executes code. A future pack gallery can be a static GitHub repo or website; no account required.

### 5.7 Weekly report, pause, privacy, and “reading the room”

- **Weekly report card (Sunday or first launch of the week):** total time by app/domain/game; top 3 sinks; “minutes returned” (estimated from nudge-acknowledged drift, labelled as an estimate); nudges shown/acknowledged/ignored; which rules fired and which never did; best/worst focus windows; one suggested tweak (“Your X rule rarely fires after 15:00 — narrow the window” or “You dismiss Roast 80% of the time; try Sassy on weekdays”). Export PNG (user chooses whether names/sites are hidden) and CSV/JSON. This report is both a retention loop and social-share asset.
- **Pause / vacation:** tray one-click 15m / 1h / until tomorrow; scheduled pause (e.g., vacation dates); auto-resume notification; “Mercy mode” for rough days; strict mode can require a typed phrase to pause early. Pausing must be easy; quitting forever should not be.
- **Privacy defaults:** store per-app/domain seconds per minute/hour and nudge events; **never** store window titles, URLs beyond registrable domain, page content, keystrokes, screenshots, or clipboard. Path-specific rules (`/shorts`, subreddits) are evaluated in the extension and stored only as category-level buckets. Excluded apps/sites are not logged at all. Private/incognito windows are ignored by default. Network: zero requests unless the user enables updates or imports a pack from a URL; the update check is a plain version GET with no identifiers. Local database: SQLite in `%APPDATA%\StillOnTask`; export/delete all in one click.
- **Game detection without anti-cheat drama:** detect foreground executable + known game/launcher processes (Steam, Epic, Riot, Roblox, Minecraft, etc.) and optional full-screen/DirectX signal; use Windows toasts or a separate topmost window only after game exit/full-screen toggle; **do not inject overlays into games**. Count time only when game is foreground or full-screen (with optional “count game audio in background” off by default).
- **Idle and calls:** pause counting after 60s idle; auto-suppress nudges when microphone/camera is in use (meeting detection) or when presentation/full-screen video is active; user-configurable allowlist.

---

## 6. MVP scoping and roadmap

### 6.1 Prioritisation (RICE-style, directional)

RICE = (Reach 1–10 × Impact 1–3 × Confidence 0.5–1) ÷ Effort in focused solo dev-weeks. Scores are planning aids, not validated facts; revisit after alpha.

| Capability | Reach | Impact | Confidence | Effort (weeks) | RICE | Priority / release |
|---|---:|---:|---:|---:|---:|---|
| Foreground app + idle tracking (Win32, no admin) | 10 | 3 | 0.9 | 1.0 | **27.0** | P0 — v0.1 |
| Onboarding + 3 presets + first-win demo | 10 | 3 | 0.85 | 1.0 | **25.5** | P0 — v0.1 |
| Tray shell, current activity, pause, basic today stats | 9 | 2 | 0.9 | 1.2 | **13.5** | P0 — v0.1 |
| Nudge engine + Curious/Sassy/Roast packs + toast/card surfaces | 10 | 3 | 0.8 | 2.0 | **12.0** | P0 — v0.1 |
| Auto-start, installer, signing, auto-update | 10 | 2 | 0.9 | 1.5 | **12.0** | P0 — v0.1 |
| Rule engine: budgets, schedules, contexts, TOML hot reload | 9 | 3 | 0.8 | 2.0 | **10.8** | P0 — v0.1 |
| Browser companion: domain context (Chrome/Edge) | 9 | 3 | 0.75 | 2.0 | **10.1** | P0 — v0.1 |
| 5 levels + 2 more packs (Gentle, Emotional Damage) | 7 | 2.5 | 0.8 | 1.5 | **9.3** | P1 — v0.2 |
| CLI + config/pack import-export | 5 | 2 | 0.9 | 1.0 | **9.0** | P1 — v0.2 |
| Game/launcher detection | 5 | 2 | 0.7 | 0.8 | **8.75** | P1 — v0.2 (Gamer preset) |
| Weekly report + share card | 7 | 2 | 0.8 | 1.0 | **11.2** | P1 — v0.2 |
| Visual rule builder + local quick-add | 7 | 2 | 0.75 | 2.0 | **5.25** | P1 — v0.2 |
| Path-level rules (YouTube Shorts, subreddits) | 6 | 2 | 0.7 | 1.5 | **5.6** | P2 — v0.2/v1 |
| Strict enforcement (typed challenge, cooldown, optional service) | 4 | 2.5 | 0.5 | 3.0 | **1.67** | P2 — v1.0 / Pro |
| AI-generated roasts (bring-your-own key or local model) | 4 | 1.5 | 0.5 | 2.0 | **1.5** | P2 — v1.x, opt-in |
| Cloud sync, accounts, mobile apps | 3 | 1.5 | 0.5 | 5.0 | **0.45** | Won't — not in v1 |
| Parental controls / multi-user | 2 | 2 | 0.4 | 4.0 | **0.40** | Won't — separate product |

### 6.2 What is in v0.1, v0.2 and v1.0

| Release | Goal | Must-have scope | Explicitly not included |
|---|---|---|---|
| **v0.1 — Private alpha** (≈7–9 focused dev-weeks; 4–6 weeks if cutting to essentials) | Prove the magic core loop with 20–30 builders/students | Foreground app + idle tracking; Chrome/Edge companion for domains (sideload/signed ZIP); daily budgets + weekday/time-window schedules; **3 levels** (Curious, Sassy, Roast) + 3 packs; toast + interruption card + tray pulse; tray flyout with current activity, progress, pause, “Nudge me now”; 2 presets (Deep Work, Exam Season); TOML config + hot reload; basic today stats; auto-start toggle; installer + auto-update; local logs | Game detection, visual rule builder, CLI, weekly report, Firefox, blocking, strict mode, Pro/licensing, Store listing, Emotional Damage pack, macOS/Linux |
| **v0.2 — Public beta** (≈5–7 more weeks) | Daily-driver and shareable | Game/launcher detection + Gamer/Wind-Down/ADHD-friendly presets; all **5 levels** + 5 built-in packs (incl. 18+ Emotional Damage); visual rule builder + quick-add + “View TOML”; weekly report + share card + CSV/JSON; CLI; import/export rule packs and nudge packs; Firefox companion; Chrome/Edge/Firefox store listings; winget + Microsoft Store MSIX; settings search/command palette; “Why no nudge?” explainer | Strict blocking service, licence keys/Pro, cloud, mobile |
| **v1.0 — Paid launch** (≈6–8 more weeks) | Convert and retain | Pro licence/offline key + Paddle/Polar checkout; strict enforcement (typed phrase, cooldown, optional Windows service for tamper resistance); multiple profiles/date-bounded modes; unlimited history; 1–2 new themed packs; share-card customization; accessibility audit; localization groundwork; polished landing page; referral/student pricing | Accounts, sync, mobile, parental controls, AI cloud |

**Total:** roughly **18–24 focused dev-weeks** from zero to v1.0 for a solo developer, assuming reuse of Overstay's extension code and a native/native-light stack. That is ~4.5–6 months full-time; at 15 hrs/week, double it. The 90-day validation plan (§9) deliberately puts public beta before v1.0 so paid features are built only after demand evidence.

**Stack implication for UX:** keep the always-on engine as a native background process (Rust/C#/C++); use a native UI (WinUI 3/WPF) or load a lightweight WebView2 UI only when the dashboard is open. If you use Tauri, the webview process must not be the tracker, and idle memory budgets must be verified. Avoid Electron outright: it contradicts a core brand promise.

### 6.3 First-win and “magic” checklist for v0.1

- [ ] Installer is signed and <15 MB; no admin prompt for basic use.
- [ ] Within 60 seconds of launch, the tray names the actual foreground app/domain.
- [ ] Onboarding creates a real rule without requiring a config file.
- [ ] A preview nudge fires during onboarding and a real one fires within the first session.
- [ ] “Pause 1h” and “Back to work” work instantly and are discoverable.
- [ ] A `.toml` edit triggers a live rule change without restarting the app.
- [ ] Idle memory <25 MB and zero network requests in default mode, verified publicly.
- [ ] Uninstall leaves no service, scheduled task, or registry residue behind.

---

## 7. Distribution, packaging, licensing and launch

### 7.1 Installer and signing strategy

| Option | Signing cost | Auto-update | Store path | Fit for StillOnTask |
|---|---|---|---|---|
| **Signed EXE (NSIS or Inno Setup), per-user** | Azure Artifact Signing **~$9.99/mo** Basic (5,000 signatures) if eligible; otherwise OV certificate ($129–$300+/yr plus token/cloud HSM) ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options); [Dawloom, Dec 2026](https://dawloom.com/blog/code-signing-certificate-cost/)) | Own updater (Tauri updater, Velopack, WinSparkle) | Not directly; Store accepts MSI/EXE but publisher must sign and handle updates | **Primary for v0.1–v0.2** (fast iteration, no MSIX sandbox constraints, can add service for strict mode later) |
| **MSIX** | **Free if submitted through Microsoft Store** (Store re-signs); direct download requires trusted cert | `.appinstaller` / Store updates | Microsoft Store MSIX | **Add in v0.2** for Store discovery/trust; may not suit a future Windows service |
| **MSI (WiX)** | Own cert required | Own updater | Store MSI/EXE path; Intune/GPO | Defer until IT/enterprise demand |
| **Portable ZIP** | Signed binaries recommended | Manual | No | Alpha testers, `winget` portable? Keep as secondary |

**Signing reality (2026):**

- Microsoft Store MSIX submissions get free re-signing by Microsoft; individual and company Store developer accounts are now free through the new onboarding flow at [storedeveloper.microsoft.com](https://storedeveloper.microsoft.com) (ID + selfie verification; [$19 individual fee waived](https://learn.microsoft.com/en-us/windows/apps/publish/whats-new-individual-developer); [$99 company fee waived May 2026](https://blogs.windows.com/windowsdeveloper/2026/05/07/publish-to-microsoft-store-as-a-company-now-with-free-registration-and-faster-onboarding/)).
- **Azure Artifact Signing** (formerly Trusted Signing): ~$9.99/month Basic; public Trust certificates for individual developers are currently limited to the **US and Canada** (organizations in a broader but still limited country list). If Arudchayan is outside those countries, an OV certificate from a CA (Certum, SSL.com, etc.) is the practical route; EV costs more and **no longer bypasses SmartScreen** since 2024 ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/code-signing-options)).
- **SmartScreen reputation still builds over time with any certificate.** Ship signed releases consistently, and expect some “Unknown publisher” friction early. Being unsigned (like Still and FocusShield) works for alpha but will hurt consumer conversion; sign before public launch.

### 7.2 Distribution channels

**winget (Windows Package Manager)**

- Submit a multi-file manifest (version, installer, locale, defaultLocale; schema 1.28 as of the repo template) to [microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs) — one package version per PR, manifest files only, `winget validate`, local install test, CLA signature ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/package-manager/package/repository); [FirstContribution.md](https://github.com/microsoft/winget-pkgs/blob/master/doc/FirstContribution.md)).
- Requirements: installer runs unattended, uninstalls cleanly for admin and non-admin, stable versioned HTTPS URL from the publisher, no malware. NSIS supports silent mode (`/S`); document it.
- Automate updates with `wingetcreate`/Komac in GitHub Actions after the first manual PR; watch bot labels and respond within 10 days. Expect `winget install --id Arudchayan.StillOnTask` (package ID illustrative until submitted) to be a high-trust conversion moment for developers.

**Microsoft Store**

- **Pros:** free account and free signing for MSIX; trusted install; search discovery; auto-updates; enterprise/Intune reach; “verified” trust signal for a privacy app; 15% fee if using Microsoft commerce, **0% if using your own commerce for non-game apps** ([Microsoft Learn](https://learn.microsoft.com/en-us/windows/apps/publish/get-started)).
- **Cons:** certification review; policies on background monitoring, privacy disclosures, and store listing accuracy; MSIX packaging constraints for startup tasks/services; less control over release timing; support burden. The Store already has free Windows blockers (Focusd, FocusFlow), so it is not a blue ocean.
- **Recommendation:** ship v0.2 as an MSIX to the Store **and** keep the signed EXE/`winget` package for power users; use Paddle/Polar for Pro licences regardless of Store channel (own-commerce allowed). If strict mode needs a Windows service, either submit the signed EXE/MSI path later or keep Store build nudge-first without the service.

**Browser extension stores (companion)**

| Store | Fee | Review expectation | Notes |
|---|---|---|---|
| Chrome Web Store | $5 one-time per account | Days, up to a few weeks; broad host permissions can trigger deeper review | Reuse Overstay's `docs/store/chrome-web-store.md` answers (no data collection, no remote code). Register with a permanent email and 2FA. |
| Microsoft Edge Add-ons | Free | Up to ~7 business days | Almost same Chromium package as Chrome; Partner Center account; distinct listing. |
| Firefox Add-ons (AMO) | No developer fee mentioned | Signing often within 24h; manual review longer | Separate WXT build; source zip may be required for minified/bundled code; must declare data collection; Overstay's docs already cover Firefox 140+. |

Sources: [ExtensionLaunch store comparison, Dec 2026](https://extensionlaunch.com/blog/browser-extension-stores-compared); [Microsoft Edge docs](https://learn.microsoft.com/en-us/microsoft-edge/extensions/publish/create-dev-account); Overstay's existing store checklist. **Start store submissions during alpha**, because extension review can lag the desktop build. The companion should keep standalone Overstay features (site limits) even without the desktop app installed.

**Auto-update**

- Use signed update metadata (Tauri updater signatures or equivalent) over HTTPS, with rollback instructions and a visible “Check for updates” toggle. Never auto-install a silent update without a signed manifest. For MSIX, use `.appinstaller`/Store updates. Publish SHA-256 checksums and a changelog on GitHub Releases. Keep an opt-in beta channel.

### 7.3 Landing page

One page, one primary CTA, no email gate:

1. **Hero:** “Still on task? We'll ask — or roast you.” Subhead: “A tiny, local-only Windows monitor that knows your app, site, or game and nudges you back with the tone you choose.” Primary: **Download for Windows**; secondary: `winget install --id Arudchayan.StillOnTask`; tertiary: GitHub.
2. **20–40s muted demo:** real overlay nudge firing on x.com; switch between Curious and Emotional Damage voices; show tray and quick config.
3. **Three proof points with receipts:** “Under 25 MB idle RAM” (chart), “Zero network requests by default” (network log screenshot), “Configure as code” (TOML snippet + GUI side-by-side).
4. **Preset cards:** Deep Work, Exam Season, ADHD-friendly, Gamer; each links to a `View the TOML` example.
5. **Pricing:** Free vs $29 Pro (launch $19), student discount, “No subscription. No account.”
6. **Privacy:** one-screen policy: what is stored, what is never stored, export/delete.
7. **Footer:** changelog, GitHub, Discord/Discussions, status, security contact.

Avoid stock “productivity” imagery; the demo and the voice are the brand. Include a clear “Windows 10 22H2+ / Windows 11, x64 (ARM later)” requirements line. Optimize for share previews and Product Hunt gallery specs (1270×760).

### 7.4 Licensing choice

| Option | User trust / community | Commercial protection | Solo-dev effort | Fit / trade-offs |
|---|---|---|---|---|
| **MIT / Apache-2.0** | Highest; qualifies as “open source” for HN/Reddit/r/software; contributors and privacy auditors welcome | Weak: anyone can fork/repackages, strip a licence check, or sell a clone | Low | Great for adoption and for the companion extension; risky for the main paid product unless Pro value is ongoing packs/service or you accept honour-system payment. Apache adds patent grant. |
| **Source-available: FSL-1.1-MIT / FCL** | Medium: code is public, every version becomes MIT/Apache after 2 years; cannot call it OSI “open source”; some purists push back | Medium: prohibits competing use during the protected period; FCL adds licence-key gating for self-hostable commercial features | Low–medium: one licence, no dual-repo split; needs plain-English explainer and contributor terms | **Best fit for the desktop app**: users can inspect/modify, clones can't simply outcompete, and the time-boxed conversion aligns with “own it forever.” FSL is designed mainly for SaaS; a free fork that competes is still a grey area — treat the licence as a social/legal signal, not DRM. ([FSL](https://fsl.software/); [FCL](http://fcl.dev/)) |
| **Open core** (MIT core + proprietary Pro modules) | High for core; “open wash” risk if the paywall feels arbitrary | Strongest if Pro modules are real value (pack content, strict service, sync) | Highest: two repos/processes, licence checks, contributor CLA | Viable at v1.0 if you split cleanly: MIT **engine/config/CLI/companion**, proprietary **packs/strict service/Pro installer**. More maintenance than a solo dev needs at launch. |
| **Closed source** | Lowest; contradicts privacy-first “verify it yourself” and builder audience; excluded from r/software self-promo and many “open source” lists | Strongest against clones (but local-first binaries are still crackable) | Low–medium | Not recommended for v0.1. Privacy trust is a core differentiator; closed source makes the “no telemetry” claim harder to believe. |

**Recommendation**

- **Companion extension (Overstay):** **MIT, free**, permanently. It is lead-gen and community trust; standalone browser limits remain useful. Rename listing to Overstay Companion for StillOnTask.
- **StillOnTask desktop app:** licence new code under **FSL-1.1-MIT** from the first public release. Make the app free to use at the Free tier; sell Pro features (packs, strict mode, profiles/reports) with offline licence keys. Every released version automatically becomes MIT two years after publication. Explain this in one plain-English paragraph on the landing page and README; **do not call it “open source”** — call it “Fair Source / source-available, becomes open source after two years.”
- **If community adoption is clearly more valuable than clone protection** (e.g., you decide to monetise only via donations/packs and want r/software/HN open-source positioning), **MIT everything** and sell Pro as a convenience/support bundle. Decide before accepting outside contributions; add a lightweight CLA or DCO if you may change licensing later.
- **Never** use an “open source” label on FSL/FCL or a licence that restricts commercial use. OSI's definition requires free redistribution and use in any field of endeavour ([OSI FAQ](https://opensource.org/faq)).

### 7.5 Launch narrative

**The story:** “I built Overstay to stop myself from losing hours in a browser tab. It worked until I realised the browser wasn't the only place I drifted — my whole desktop was. Blockers were too blunt: they either stopped me opening YouTube (so I disabled them for a tutorial) or shamed me. So I built StillOnTask: a tiny tray app that knows what app, site, or game I'm actually in, asks 'still on task?' in the tone I choose, and can go from gentle to full emotional damage. It runs on my machine, stores nothing sensitive, and is configured in a single TOML file. It's free to try. Tell me if it makes you laugh — or if it misses the moment.”

**Proof points to show, not claim:** measured RAM/CPU, installer size, zero-network screenshot, source code, real nudge lines, user-submitted configs. **Build-in-public assets:** weekly post with one metric (RAM, downloads, activation, funniest nudge), one config tip, one failure/lesson. Keep metrics honest and small; the “solo dev, tiny app, big mouth” angle is more credible than fake traction.

### 7.6 Channel playbook

**Show HN**

- Follow the [Show HN guidelines](https://news.ycombinator.com/showhn.html): something people can run, no signup, post from a personal account with real history, explain how and why, be present all day, **never ask for upvotes/comments**.
- Title: plain and specific, e.g. **“Show HN: StillOnTask – a local-only Windows nudge engine that roasts your distractions”** (no hype, no uppercase).
- First comment written by hand: what it is, why you built it (Overstay → whole desktop), how it works (native foreground/domain tracking, no screenshots, TOML hot reload, packs as data), what's rough (Windows-first, browsers need companion extension, no blocking yet), one specific question (“Would you configure limits in the GUI, TOML, or both?”).
- Lead with the technical constraint HN respects: e.g., “<25 MB idle, one native process, zero network calls, tracks app + domain + game without screenshots.” Link the GitHub release, not a landing page. Have a build/install tested cold in a Windows Sandbox.

**Product Hunt**

- Follow [Product Hunt's launch guide](https://help.producthunt.com/en/articles/17734355-3-set-your-goals-and-pick-your-launch-date): schedule 2–4 weeks ahead, launch goes live 12:01 AM Pacific, pick a day you can work all day, ask for feedback not votes.
- 2026 data suggests **Friday or Saturday** for a smaller maker: Databox's analysis of 4,962 launches (Jan–Sep 2026) found Saturday had the lowest points bar for top five (median 165 vs 235 on Thursday), and Product Hunt says weekend launches got ~15% more clicks on the “Visit” button ([Spreadcast summary](https://spreadcast.app/blog/how-to-launch-on-product-hunt)). Friday is the cheapest weekday.
- Assets: 240×240 logo, at least two 1270×760 gallery images, 60-character tagline (e.g., “A tiny Windows monitor that roasts your distractions” = 55), maker comment, launch-only founder discount ($19), and a demo video. Reply to every comment; don't ask for upvotes.
- Sequence: **Show HN first** with public beta; **Product Hunt a week or two later**; save a second Product Hunt relaunch for v1.0 paid launch if the first is well received.

**Reddit (rules checked Dec 2026; re-read sidebars before posting)**

- **r/SideProject:** built for show-and-tell, real screenshots, live link, feedback request; lead with story and what you learned; avoid bare links ([r/SideProject rules summary](https://www.mediafa.st/subreddit/sideproject); [OneUp 2026](https://oneup.today/blog/best-subreddits-to-promote-your-app)).
- **r/software:** self-promotion only if open source, or on Wednesdays with the right flair and something of value beyond the software; karma threshold applies ([LeadsRover summary](https://leadsrover.io/subreddits/r/software); [VentureList](https://venturelist.app/guides/subreddits-for-founders)). FSL is not OSI open source, so plan for the Wednesday value post or rely on the MIT companion.
- **r/ProductivityApps:** self-promotion once a month, 10 community karma, disclose ([OneUp](https://oneup.today/blog/best-subreddits-to-promote-your-app)).
- **r/webdev:** only Showoff Saturday; no commercial promotion. **r/startups:** no direct promotion. **r/ADHD, r/GetStudying, r/StopGaming, r/productivity:** do not drop launch links; participate for weeks, answer questions, and ask mods about sharing a free tool or recruiting beta testers. Share your own story as a user problem, not an ad.
- **r/Windows10 / r/Windows11:** read rules; a “tiny native tray app, <25 MB, no Electron” story can do well if framed as a technical show-and-tell, not marketing.

**TikTok / Reels / Shorts — the roast engine**

- The format that worked for adjacent apps: raw POV reaction, product visibly doing the annoying/funny thing, text overlay, no production polish. Wakey (alarm with push-up/photo missions) hit **25M views and 100K downloads in 30 days**; Pushscroll's push-up unlock format was the template; Reddit and X were reported as flops for Wakey ([First1000, Mar 2026](https://newsletter.first1000.co/p/how-an-alarm-app-got-25-million-views)). ToneAdapt's first viral screen recording passed 1M views and helped it reach 100K users ([MRR Story, May 2026](https://www.mrrstory.com/stories/how-one-tiktok-video-brought-100000-users)).
- Formats for StillOnTask:
  1. **“POV: you open YouTube during exam week and your focus app chooses violence.”** Screen capture: Shorts opens → Roast card/Emotional Damage full screen with sound → real reaction. 15–25s, trending audio, caption tells the story.
  2. **“I built a focus app meaner than my mom.”** Maker face + overlay demo; show the intensity slider (Gentle → Emotional Damage); ask “which level would break you?”
  3. **“Roast my rules.”** Users submit a config/rule; you read it and let the app roast them (with consent). Doubles as a pack-launch and community loop.
- Post 2–3 short videos/day for 30 days; test 3 hooks × 5 variations; once a format works, brief 3–5 UGC creators with the exact hook structure. Use UTM links in bio to measure installs. Avoid AI-slop captions; write lines yourself. Never show private notifications or real user data; get consent for face/reaction clips.

**Other channels**

- **X/LinkedIn build-in-public:** weekly metrics, config excerpts, funniest line of the week, “what I learned fixing a false-positive nudge.” Useful for developer credibility; lower volume than short-form.
- **Directories/newsletters:** AlternativeTo (list as a Cold Turkey/Freedom alternative), SaaSHub, Indie Hackers, BetaList, Hacker Newsletter, privacy-focused newsletters (privacy angle: metadata-only, no screenshots), productivity newsletters, Microsoft Store editorial/collections pitch. Awesome-lists only if criteria fit.
- **Community/feedback loops:** GitHub Discussions or Discord; public roadmap; weekly “rule/pack of the week”; beta channel; in-app “Send feedback” that copies a redacted diagnostic bundle to clipboard (no auto-upload); opt-in telemetry off by default with transparent dashboard; monthly review-mining of competitor 1–3★ reviews for pain points.

### 7.7 “Roast mode” as a viral mechanic — with guardrails

- **Shareable moments:** full-screen Emotional Damage card is inherently screenshot-able; build “Copy roast card” (PNG with app branding, no private data) and a weekly “best roast received” share card. This turns private nudges into UGC.
- **User-controlled virality:** let users pick a fictional “coach” voice (e.g., Deadpan Robot, Drill Sergeant, Disappointed Tutor, Gremlin) and a “roast a friend” pre-approved line; never allow custom text to be sent to someone else (harassment risk) unless it stays local.
- **Guardrails:** roast the behavior, never the person; no body, appearance, identity, health, trauma, self-harm, or slurs; profanity filter on by default for Level 4; “Mercy mode”; no-go topics; age gate/preview for 18+; easy “this went too far” button that immediately lowers intensity and feeds content review. Store listings must match the actual content (age rating, profanity disclosure).
- **Avoid becoming a one-joke app:** the weekly report, context-aware rules, and config unlock must carry retention after the first laugh. Ship new lines/packs on a cadence; celebrate user-authored packs.

---

## 8. Risks and open questions

### 8.1 Risk register

| Risk | Likelihood | Impact | Mitigation |
|---|---|---|---|
| **Crowded market / fast-following free clones** — Halt, Still, Focusd, Focuser, FocusFlow, Focus Blocker, Lock In, Hup, plus phone-first roast apps | High | High | Win on system-wide context + config/CLI/packs + privacy + polish; ship fast; build community/pack ecosystem; don't compete solely on price or “roast.” |
| **False-positive nudges destroy trust** (“it can't read the room”) | High | High | Auto-pause for calls, meetings, presentations, full-screen video; “Why no nudge?” explainer; easy “not a distraction” button; grace periods; test with real users in real workdays. |
| **Roast fatigue / shame / mental-health harm** | Medium-high | High | Default Curious; explicit opt-in for roast levels; Mercy mode; no-go topics; behavior-focused lines; content advisory; never claim therapeutic benefit; include crisis resources if content touches self-harm (don't joke about it). |
| **Bypass/anti-tamper expectations** | Medium | Medium | Be honest: friction, not security boundary. Offer typed phrases/cooldowns; avoid kernel drivers/anti-cheat injection; don't market as parental control or unbypassable. |
| **Browser URL detection gaps** — companion not installed, Firefox differences, AI browsers/embedded browsers | High | Medium-high | Extension-free app-level tracking always works; browser companion prompt; fallback to window title/host heuristics (privacy-safe); test matrix incl. Chrome, Edge, Brave, Firefox, Comet, ChatGPT desktop browser, Opera, Vivaldi; never promise “all browsers” without testing. |
| **AI browser changes break extension integration** — Atlas shut down 9 Aug 2026; Comet and ChatGPT desktop browser added Chrome-extension support in late 2026, but agent/extension boundaries vary | Medium | Medium | Keep the tracking core browser-agnostic; companion uses standard Chromium/Firefox APIs; monitor AI-browser releases; add title/process-based fallback; don't depend on page DOM for core tracking. |
| **Windows built-ins improve** — Focus Sessions (free timer + DND, no app/site blocking), Family Safety (free app/game limits, web limits weak/Edge-centric; Windows app being deprecated late 2027), Recall privacy backlash | Medium | Medium | Focus on self-directed nudges and config that Microsoft won't build; complement Focus Sessions (Pomodoro mode) rather than duplicate DND; privacy-first positioning benefits from Recall backlash. |
| **Apple Screen Time / macOS parity later** — Apple's built-in Screen Time is free (though easy to dismiss); Opal, one sec, Lock In, Hup, and Timely are Mac-native; Mac App Store sandboxing restricts foreground-app monitoring | Medium | Medium (if expanding) | Stay Windows-first through v1.0. If macOS is pursued later, position as the cross-desktop “config-as-code nudge engine,” accept App Store limitations, and expect a separate paid Mac build rather than parity on day one. |
| **Platform/packaging friction** — SmartScreen warnings, MSIX service limits, Store certification, AV false positives, extension `<all_urls>` review | High | Medium | Sign early; ship signed EXE + winget first; MSIX for Store; transparent permissions; no suspicious hooks; test uninstall/reinstall; budget review time; keep a clean privacy policy and data-flow diagram. |
| **Privacy/legal/regulatory** — tracking app usage, telemetry, GDPR/CCPA, COPPA if parents, store data disclosures | Medium | Medium-high | Local-only by default; no window titles/URLs beyond domains; no accounts; opt-in telemetry with clear policy; data export/delete; age rating/content labels; legal review before parent/family features. |
| **Trademark/name confusion** — StayOnTask, StillOnIt, OnTask, Still | Medium | Medium | Secure domains/handles; visual/verbal differentiation; formal clearance before heavy brand spend; fallback to Overstay umbrella. |
| **Pricing/OSS tension** — free OSS baselines, one-time revenue, Pro conversion, refunds/chargebacks | High | High | Free tier genuinely useful; Pro price $29/$19 founder; student discount; MoR (Polar/Paddle); clear refund policy; no lifetime-update promises you can't fund; measure willingness to pay in first 30 days. |
| **Scope creep / solo-dev burnout** — “configurable as fuck” can eat months | High | High | Timebox v0.1 to the smaller scope; no GUI builder/Strict/Cloud before alpha evidence; use milestones and kill criteria (§9); reuse Overstay assets. |
| **Windows 10 EOL** — Windows 10 reached end of support 14 Oct 2025 | Medium | Low-medium | Support Windows 11 as primary; Windows 10 22H2 best-effort (many students still on it); state requirements clearly. |

### 8.2 Open questions for Arudchayan

1. **Location and signing route:** which country will you sell from? That decides Azure Artifact Signing eligibility (~$10/mo, individuals US/Canada only) versus an OV certificate.
2. **Licence and commercial ambition:** do you want maximum adoption (MIT everything, donate/packs) or a sellable product from day 1 (FSL + Pro)? Are you willing to maintain an MIT companion plus an FSL desktop app?
3. **Brand:** do you want StillOnTask as the umbrella (rename Overstay now) or Overstay as umbrella with StillOnTask as the nudge engine? Are you willing to pay for a trademark clearance before launch?
4. **Platform scope:** Windows 11-only at launch, or Windows 10 too? Any plan for macOS/Linux in year 1, or explicitly Windows-only?
5. **Pricing:** is $29 one-time acceptable, with $19 founder pricing? Would you rather keep everything free and use donations/packs, or test a subscription later?
6. **Enforcement philosophy:** is StillOnTask a nudge-first tool, or must v1 include strict blocking/anti-tamper? Are you willing to build a Windows service, with its MSIX/Store trade-offs?
7. **Roast boundaries:** what will you never write jokes about, and who reviews lines for safety/tone? Is profanity allowed at all, or only bleeped?
8. **Time budget:** how many focused hours/week can you give this for the next 90 days? The validation plan assumes ~15–20 hrs/week minimum.
9. **Overstay future:** keep it standalone, fold it into StillOnTask, or archive it? Do you want to preserve its standalone browser limits for users who never install the desktop app?
10. **Success definition:** is success 1,000 paying users, $1k MRR, a popular open-source project, or a polished personal tool? That changes pricing, licence, and launch intensity.

---

## 9. 30/60/90-day validation plan

Assumes a start the week of **4 January 2027**. Budget: domains/handles (~$50–$100), landing page/hosting (free–$20/mo), design/editing help optional, signing $0–$130+ depending on route, Chrome store $5, Store account free. Keep total cash spend under ~$500 before validation gates are met.

| Window | Goal | Key actions | Evidence to collect | Go / no-go gate |
|---|---|---|---|---|
| **Days 0–30 (Jan 4–Feb 2)** — Discovery, demand test, and core build kickoff | Prove the pain and the message, then start building while interviews are fresh | 15–20 interviews (§10): 6 developers, 5 students, 5 ADHD/neurodivergent users, 3 gamers, 2 lapsed blocker users. Recruit from communities where you already participate; offer a $15–$25 gift card or lifetime founder licence, not spam. Build landing page with three message-test variants (A: “tiny + configurable”; B: “roast your distractions”; C: “knows app, site and game; no screenshots”). Post a 20–30s concept demo (motion mock is fine). Open refundable founder pre-orders ($15–19). After the first 10 interviews, start the v0.1 core (tracker, tray, rule engine) in parallel if early signals are strong. | Interview notes with verbatim quotes; email waitlist conversion by variant; pre-order count; top 3 pains; reactions to five sample roast lines (do they laugh? cringe? feel attacked?); feature ranking. | **Continue building only if:** ≥10/20 interviewees describe the drift problem unprompted; ≥8/20 say they'd install a free version today; ≥40% say they'd pay $19–$29; ≥15 refundable pre-orders or ≥150 waitlist signups from at least two channels. If the “roast” variant wins attention but not intent, test “context-aware + config” as the lead. |
| **Days 31–60 (Feb 3–Mar 3)** — Private alpha v0.1 | Prove the core loop changes behavior and feels good | Finish and ship the smallest v0.1 (~4–5 remaining build weeks if the core began in late January; otherwise extend to 45 days or cut to app + Chrome domain tracking, budgets, 3 voices, tray, TOML). Recruit 20–30 alpha testers from interviewees + r/SideProject + Discord. Weekly builds; 15-min check-in calls after 1 week. Ship with signed installer, crash-free logs, in-app “Send feedback” copy-to-clipboard. Start browser store submissions for the companion. | D1/D7 retention (opt-in local logs or ask), first-rule completion rate, nudges per active day, dismiss/“Back to work” rate, “did a nudge change your behavior?” micro-survey, RAM/CPU measurements, false-positive incidents, top complaints, extension install rate. | **Proceed to public beta if:** ≥10 of 25 testers use it on ≥3 days in week 2–3; ≥60% create ≥2 rules; ≥50% report at least one nudge brought them back; idle RAM target met; false-positive complaints are fixable (not fundamental). **Pause/pivot if:** <5 testers still use after 2 weeks, or most disable nudges within 48h; diagnose tone, timing, setup friction, and trust before adding features. |
| **Days 61–90 (Mar 4–Apr 3)** — Public beta v0.2 and paid test | Prove repeatable acquisition and willingness to pay | Ship v0.2: 5 levels, 5 packs, game detection, visual rule builder, weekly report, CLI, import/export, Firefox companion, winget + Microsoft Store, settings search. Launch: Show HN (Tuesday–Thursday), Product Hunt (Friday/Saturday, 1–2 weeks later), r/SideProject, allowed weekday/threads on other subs, 2–3 short videos/day for 3 weeks. Open founder Pro at $19 (first 250–500), then $29. Hold a public “roast my rules” contest; collect UGC. | Downloads by channel (UTM), install → first rule → first nudge funnel, waitlist conversion, D7/D30 retention, WAU, paid conversions, refund rate, support volume, engagement by pack/level, top feature requests, share-card usage. | **Proceed to v1.0 if:** ≥300 installs, ≥75 weekly active (use ≥3 days/week), ≥15 paying founder customers, ≥40% activation (install → rule within first session), D7 ≥25% (or clear improving trend), ≥10 pieces of genuine UGC/feedback, no unresolved P0 privacy/safety issue. **If not:** keep beta free, narrow to the winning segment (e.g., developers only), or reposition as a free/open-source/pack-supported tool rather than a paid product. |

**Guardrails for the 90 days**

- Do **not** build cloud sync, accounts, mobile, strict kernel enforcement, or AI-generated roasts before the Day-90 gate.
- Do **not** call FSL “open source”; label it “source-available / Fair Source.”
- Do **not** run launch posts in communities where you have not participated; ask mods where unsure.
- Publish one honest metric per week (RAM, activation, downloads, revenue) — the build-in-public compounding is part of the distribution.
- Keep a decision log: every feature request gets a reason, a segment, and a RICE score before entering v0.2.

---

## 10. Ten user interview questions

Use these as a 30–45 minute semi-structured guide. Do not pitch StillOnTask until the end; ask about past behavior, not hypotheticals. Recruit a mix of developers, students, ADHD/neurodivergent users, gamers, and people who tried and abandoned a blocker.

1. **Walk me through the last time you sat down to work or study and “came to” 30+ minutes later somewhere you didn't plan to be.** What were you doing, what site/app pulled you in, and what was happening right before?
2. **What have you tried to stop or shorten that drift** — apps, extensions, phone settings, routines, willpower? What worked, what did you stop using, and why?
3. **Show me what's running on your PC right now** (tray/startup). How do you decide what stays? What would make you uninstall a monitoring or focus app immediately?
4. **When you're drifting, what kind of interruption actually brings you back** — a visual cue, sound, a question, a joke, a consequence, a person? Which tones make you defensive or shut down?
5. **Tell me about a time a productivity app accused you wrongly or nagged at the wrong moment** (a call, a meeting, a YouTube tutorial, a game). What should it have known?
6. **What are the exact “rules in your head”** — e.g., “YouTube lectures are fine, Shorts are not; no X after 11pm before exams”? How would you want to express them, and what exceptions matter?
7. **Would you rather configure this in a GUI, a config file, or both?** What would you automate, script, or share with friends?
8. **If a free version tracked everything and gave gentle nudges, what would make you pay $29 once?** What would feel unfair to paywall? How does that compare with a $3–$10/month subscription?
9. **Have you paid for a blocker/focus app before?** What did you pay, for how long, and why did you stop? What do you think about one-time vs subscription pricing?
10. **What would make you keep this app running for 30 days — and what would make you recommend it to a friend?** Also: what should the app *never* say in a roast?

**Interviewer reminders:** ask “tell me more” and “what happened next?” before offering solutions; capture verbatim phrases for landing-page copy; separate what people *say* they'd pay from what they *do* (pre-orders are the real signal); thank them and share a short summary of what you changed because of them.

---

## Appendix A — Pricing check log

| Vendor | Price used in this report | Source / date |
|---|---|---|
| Cold Turkey Blocker Pro | **$45 one-time** (US checkout) | [Official pricing](https://getcoldturkey.com/pricing/) plus [ToolGPA 9 Oct 2026](https://toolgpa.com/tools/cold-turkey/pricing), [Nudge 11 Dec 2026](https://nudgefocus.app/blog/cold-turkey-free-vs-pro/), [DevHunt 8 Dec 2026](https://devhunt.org/tool/cold-turkey) |
| Freedom | $8.99/mo; $39.99/yr; Forever $199 list / $99.50 shown | [freedom.to/premium](https://freedom.to/premium/), [forever](https://freedom.to/forever/), checked 31 Dec 2026 |
| FocusMe | $17.95/mo; $119.40/yr; $449 lifetime | [focusme.com/pricing](https://focusme.com/pricing/), checked 31 Dec 2026 |
| RescueTime | Solo $7/mo annual ($84/yr) / $9 monthly; Solo+ $12/$15; Team $10/user annual | [rescuetime.com/pricing](https://www.rescuetime.com/pricing), checked 31 Dec 2026 |
| Opal | $99.99/yr ($8.33/mo); $19.99/mo; $399.99 lifetime | [opalapp.com/pricing](https://opalapp.com/pricing), checked 31 Dec 2026 |
| one sec | $3.99/mo; $19.99/yr; $99.99 lifetime (web store); iOS listing shows $6.99/mo | [web.one-sec.app/store](https://web.one-sec.app/store), [App Store](https://apps.apple.com/us/app/one-sec-screen-time-focus/id1532875441), checked 31 Dec 2026 |
| ScreenZen | Free/donations; tips $5–$40; Practice $3.99/mo, Practice Pro $6.99/mo; Halo $49 | [screenzen.co](https://screenzen.co/); [Unrotten 29 Dec 2026](https://unrotten.app/blog/screenzen/) |
| Forest Plus | $5.99/mo; $35.99/yr (US App Store reference; regional variation) | [Nurrow 20 Dec 2026](https://nurrow.app/forest-app-pricing); [official FAQ](https://www.forestapp.cc/llms-full.txt) |
| Brick | $59 device; Brick Night $129; optional Membership $60/yr (waitlist) | [Kickscroll 18 Dec 2026](https://www.kickscroll.com/blog/does-brick-need-a-subscription); [getbrick.com membership page](https://getbrick.com/pages/membership-waitlist-a) |
| LeechBlock NG | Free (no Pro tier) | [ToolGPA 6 Oct 2026](https://toolgpa.com/tools/leechblock-ng/pricing) |
| Halt | $29 one-time Pro after 7-day trial | [haltmode.com](https://haltmode.com/), checked 31 Dec 2026 |
| Paddle / Polar | 5% + $0.50; Polar paid plans from $20/mo | [Paddle pricing](https://www.paddle.com/pricing); [Polar pricing](https://polar.sh/resources/pricing), checked 31 Dec 2026 |
| Lemon Squeezy | Shutting down 31 Mar 2027; no new sign-ups | [lemonsqueezy.com](https://www.lemonsqueezy.com/), checked 31 Dec 2026 |

## Appendix B — Name and registry checks (31 Dec 2026)

- RDAP 404: `stillontask.com` (rdap.verisign.com), `stillontask.app` (pubapi.registry.google/rdap), `stillontask.io` (rdap.org / rdap.identitydigital.services), `stillontask.dev`, `stillontask.net` (rdap.org).
- DNS: NXDOMAIN/no A record for `.com`, `.app`, `.io`, `.dev`.
- GitHub API: `GET /users/stillontask` → 404; repo search `stillontask` → 0; repo search `"still on task"` → 1 unrelated repo (WeeSadtomato/soul-check-focus-monitor).
- npm registry: `stillontask` → 404; search total 0.
- X: `x.com/stillontask` returns JS-only shell without login; no search mention found. Verify manually before printing merchandise or handles.
- Related names: [StayOnTask](https://www.stayontask.com/), [StillOnIt](https://stillonit.com/), [OnTask](https://github.com/alejandrovegab/OnTask), [Still](https://stillfocus.fyi/support), [Stilltask](https://stefkuk.com/mobile_apps/stilltask).

---

*End of report. Prepared for Arudchayan, 31 December 2026.*
