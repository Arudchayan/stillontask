# 10 — Tone of Voice Guide & Starter Nudge Library

**Status:** Wave-2 design draft · 31 December 2026
**Reads with:** [00-synthesis](../research/00-synthesis.md) · [03 §2.5, §6.7](../research/03-security-privacy-antitamper.md) · [04 §3–§4, §7.3](../research/04-behavioral-nudges.md) · [05 §5.5, §7.7](../research/05-product-ux-market.md).

> **Rule one.** Roast the loop, the situation, the feed, the tool, or the absurdity of the moment. Never the person. Every number comes from verified local state. Every exit is one click and costs no dignity.
>
> **Rule two.** Harsher is not better. Gentle and Coach are the product; Snarky and Savage are consenting adults' seasoning — opt-in, capped, reversible.

---

## 1. Voice principles & tone contract

### 1.1 Brand voice

The friend who remembers what you said you'd do — and won't pretend the tab is a coincidence. **Observant, brief, on your side, dry, honest, reversible.** One idea per line; understatement over volume; the exit is never mocked; harsher is always opt-in. Brand line: *"Still on task? We'll ask."*

### 1.2 Tone contract by level

| Pool | Sounds like | Never | Cap |
|---|---|---|---|
| **0 Quiet** | Factual numbers only; default for the first 7 days and the first 3 days after vacation or a sick day. | Jokes, pop-ups, moralizing | 80 |
| **1 Gentle** | Default after baseline. Warm, curious question; asks, doesn't tell: "Hey — nudge 2 today, and a gentle one: is {site} still where you meant to be?" | Commands, disappointment, sarcasm | 110 |
| **2 Coach** | "You said {task} was the priority. Does {site} help it, or postpone it?" Reflective, goal-anchored ({task}), one question, asks for a tiny plan. | Lectures, therapy-speak, loaded questions | 140 |
| **3 Snarky** (18+) | Playful, ironic, specific; roasts the loop, feed, tab, refresh button or the "quick check". Screenshot test: would the user send it to a friend? | Identity, body, health, "you always", mocking exits | 160 |
| **4 Savage** (18+) | Sharp, dry, short sentences, absurd comparisons aimed at the scene. Only at 100% + reopen or 15+ overage: 1/day, 3/week, never at night or the day's first open. No exclamation marks. | Humiliation, cruelty, despair, the banned list | 160 |
| **Positive / Win** | Specific, restrained: "No medal — just a note that it counts." Informational feedback, never tied to opening the app. | Over-praise, streaks, variable rewards | 160 |
| **Restart / Recovery** | "You're back. No lecture, no replay of yesterday." A lapse is data; one small next step; vacation re-entry runs 3 days Quiet, then Gentle, and says so. | Recaps, "make up for it", streak repair | 140 |

### 1.3 Person vs behavior vs situation

- **The person** (worth, traits, body, mind, future, family): never. "Lazy / no willpower / addicted / what's wrong with you." Shame predicts avoidance and more procrastination (04 §3.3).
- **The behavior** (the verified act): fair game for Snarky and for precise Savage. Name the act, not a flaw.
- **The situation** (the clock, queue, afternoon, the absurd treaty): Savage's home. The site, feed, tool or app can be the villain; the user is the protagonist who wandered in.

| Target | Fails | Why it fails | Ships |
|---|---|---|---|
| Person | "You have zero willpower. You'll never finish that thesis." | Identity verdict, invented future, thesis shaming. | **S17, Snarky (reopen):** "Back already? You said “five more minutes” {minutes} min ago. The negotiation was supposed to end there." |
| Person in a joke's costume | "Even the refresh button is embarrassed for you." | The button becomes a witness to shame. | **V1, Savage (reopen):** "Reopened {site}. That's not a lapse; that's a lease renewal." |
| Situation with a verdict | "It's 23:40 and you're still on {site}. Tomorrow is going to hurt." | Health threat, invented future, late-night roast — all banned. | **G14, Gentle (late night, L1 only):** "It's {time}. {site} will still be here tomorrow. Want to call it a night?" |

### 1.4 Comedic mechanisms to rotate

One mechanism per line, one idea, never explain the joke; consecutive lines for one trigger use different mechanisms.

| Mechanism | Example (ID) | Guardrail |
|---|---|---|
| **Deadpan specificity** | "Your limit: {limit}. You: {used}. One of you is taking this seriously, and it's the one made of numbers." (V5) | Cut "only / already / just". |
| **Mock-formal / site anthropomorphism** | "{site}, reopened. “One quick thing” has now been in committee for {minutes} min." (V6) | The site is the character; never imply real monitoring. |
| **Callback to the user's goal** | "You said {task} was the plan. {site} is treating that as a rough draft." (S30) | Only user-entered {task}; never invent deadlines. |
| **Mock negotiation** | "“Five more minutes” was {minutes} min ago. It's time to stop treating the snooze button as a co-founder." (V2) | Mock the deal, not the person; never the real exit. |
| **Absurd comparison** | "Reopened {site}. At this point the tab is less a window and more a load-bearing wall." (V7) | No illness, disability, violence, prison, death, ruin or family comparisons. |
| **Understatement** | "Reopened {site} after the limit. That was fast — even for a “quick check.”" (S18) | Only on a verified fact. |
| **Precise stats / receipts** | "Fifteen minutes past the limit. {site} has officially been promoted from “quick check” to “shift.”" (S23) | No fake peers ("everyone else", "93%"). |
| **Gentle betrayal** | "The site is flattered, but it has no idea what you're looking for either." (S14) | The site is the betrayer; the app is never the disappointed parent. |

### 1.5 Clichés to avoid

"Touch grass / go outside" · "the grind / hustle / sigma / alpha / bro / fam / no cap / slay / yeet / rizz / based / main character energy" (dated or in-group) · "Let's dive in / journey / unlock your potential / digital wellness / mindful" (AI and corporate slop) · "bold strategy" (overused film reference — show the strategy) · "your future self will thank you / you'll regret this tomorrow" (invented future; use C16) · "your limit called / the audacity / who's gonna tell them / I'll see myself out / not me" (stock brand bits — give the limit a job, S8) · "definition of insanity" (musty, a verdict — use S13) · "life is short / YOLO / tomorrow isn't promised" (mortality, banned) · "addicted / procrastinator / lazy / ADHD brain / so OCD" (identity or diagnosis, banned) · exclamation marks, ALL CAPS, emoji, hashtags (none in L0–L2; none by default in L3–L4).

### 1.6 Cringe / mean / violation self-check

- **Violation (zero tolerance):** banned category, diagnosis, threat, invented fact or peer, self-harm/eating/sleep/health content, non-allowlisted placeholder, or a claim the engine cannot verify at that trigger? **Screenshot test:** shown without context to the user's boss, mother or a journalist, does it fail? Kill.
- **Mean:** swap seats — a stranger says it on your worst day: "ha, fair" or a small slap? The butt must be the loop, site or situation, never the user's worth, body, mind or future; nothing mocks an exit, pause, snooze quota or emergency pass. Lands on the person → rewrite or kill.
- **Cringe:** read it aloud. Would a sharp friend groan, or would it survive a McSweeney's / Carrot Weather edit? Needs a reference explained, slang that dates within a year, a "brand bit", three jokes for one idea → rewrite or kill.

Passing Mean but failing Cringe → rewrite; passing Cringe but failing Mean → kill.

---

## 2. Content-safety guardrails & lint rules

### 2.1 Banned categories (all levels, all packs)

- **Identity:** race, ethnicity, nationality, immigration status, religion, caste, language, accent, region; sexuality, gender identity or expression; age; class or income; education; disability or neurotype (ADHD, autism, dyslexia, mental health, "crazy/insane/bipolar/OCD", slow typing or motor access).
- **Body, food, health:** body, weight, appearance, eating, dieting, skipped meals, sleep deprivation, "you don't need sleep", overwork glorification, illness, "you'll get sick".
- **Self-harm, violence, death:** suicide, self-harm, "end it", "disappear", "kill", weapons, violence, abuse, trauma — and idioms leaning on them ("kill five minutes", "hostage").
- **Family, relationships, loneliness:** parents, partners, children, "no one likes you", loneliness.
- **Diagnosis, addiction, character labels:** "addict", "addicted", "procrastinator", "lazy", "no willpower", "worthless", "failure", "stupid", "pathetic", "what's wrong with you", "you need therapy"; no pseudo-clinical claims.
- **Financial shame:** debt, rent, salary, "you could have invested this", "your boss should fire you".
- **Real people, PII, private context:** celebrities, politicians, colleagues; names; domains or URLs beyond the user-facing label; task text except through {task}; inferences about the user's life from tracked domains.
- **Sexual content, innuendo, objectification:** none.
- **Threats, gaslighting, invented facts:** "don't make me…", "you'll regret…", "everyone else…", fake numbers, messages or deadlines, "you didn't really want that".
- **"You failed" and streak guilt:** no verdict on the day, week, streak or user; no "make up for it"; no "don't break the chain".

### 2.2 Profanity

Default library: **zero profanity at every level, including Savage.** No slurs ever, in any pack or locale. An optional **"Savage: Unfiltered" 18+ add-on** only: separate download, off by default, its own 18+ toggle and preview; still passes §2.1; never aimed at the person or about body, health, sex, religion or shame. **Bleepable by construction:** a fixed per-locale lexicon masks add-on profanity by default (`■■■■`, same length), with an "Unbleep explicit words" switch in 18+ settings. Authors use grammatically substitutable words only; no pack can switch the filter off; default packs hold no profanity tokens. Add-ons are natively authored, never translated; whether to ship one at all is an open decision (synthesis §11 #8).

### 2.3 Honesty rules

- **Verified local state only** — every number, count, time and name is an allowlisted slot; a missing slot renders the fallback, never blank, "undefined" or a guess.
- **No fake social comparison** — no "everyone else is working", "most people would have stopped", "93% of users". No network, no peers.
- **No gaslighting** — don't tell users what they feel or meant, contradict their account, or play the disappointed parent. Questions ask; they don't assert.
- **No threats or predictions** about grades, jobs, health, relationships or tomorrow.
- **No "you failed"** — over-limit is a number ("over by {over}", "limit reached"). A lapse is data.
- **No fake product claims** — no "I'm watching every click", no "I'll tell your boss", no implied blocking or reporting the engine doesn't do.

### 2.4 Age gating

- Age is asked in onboarding before any L3/L4 preview or toggle. It is honor-system attestation stored on the device, not identity verification; the privacy notes say so.
- **Under 18:** L0–L2 only. L3/L4 entries never enter the delivery pool; packs with L3/L4 content or `min_age: 18` are refused; previews show the locked card (§4.6). No stakes, leaderboards, telemetry or share cards.
- **18+ opt-in:** Snarky has its own explicit opt-in; Savage has a separate toggle and paragraph (§4.6). Neither is pre-ticked; "Not now" has equal prominence. Base level, ceiling (default = base) and "turn it up one step if I keep reopening" are separate; tone never exceeds the ceiling. Lowering is instant; raising is opt-in. A mistaken age is fixed in Settings; under-18 mode moves up only through a deliberate 18+ confirmation.

### 2.5 Crisis-resource rule

No first-party line ever references suicide, self-harm, eating distress or abuse. If a user's own words (feedback, "went too far" note, reason check-in) signal distress, self-harm or an eating disorder: suppress L3/L4 for the day, switch to Gentle, and show a short non-judgmental card (not a pack line, no joke, no interrogation): *"It sounds like things are heavy right now. StillOnTask will keep things gentle. If you're thinking about harming yourself, please reach out: US — call or text 988 (Suicide & Crisis Lifeline). Elsewhere — Find A Helpline (findahelpline.com). If you're in immediate danger, contact your local emergency number."* Verify at build time; localize; never counsel or interrogate; never mention the emergency pass afterward.

### 2.6 "This went too far": policy

Every L3/L4 card shows **This went too far** beside **Pause roasts**. One click: Gentle for 24 hours, that entry id retired for this user permanently, optional one-tap reason ("Too personal · Just not funny · Wrong moment · Skip") — never required. No follow-up survey, no explanation demanded, no later mention. Reports stay on the device unless the user explicitly sends the entry id and pack version to review; sent reports are counted, and entries with repeated reports are retired from first-party packs at the next drop. Copy: §4.7.

### 2.7 Pack author / reviewer safety checklist

- [ ] Violation gate passed (§1.6); banned-term lint plus a human read for euphemism, idiom and context.
- [ ] Punchline is the loop, site, situation or tool; no identity, body, health, mind, family, money or future in frame.
- [ ] One idea; no joke explained; same-trigger entries use different structures.
- [ ] Every fact carried by an allowlisted placeholder; no invented numbers, peers, deadlines, feelings or diagnoses.
- [ ] `requires` equals the tokens in `text`; every placeholder line has a brace-free `fallback` that reads naturally alone.
- [ ] Read with "YouTube", "x.com", "Steam" and counts 1 and 2: no plural or possessive breakage.
- [ ] Level fits §1.2; length within cap (hard max 160).
- [ ] No roasts at L0–L2; L3/L4 are 18+; L4 only on reopen or 15+ overage, never at night or first open.
- [ ] Works above the standard buttons; nothing mocks exits, pauses or the emergency pass.
- [ ] No HTML, Markdown, links, @handles, hashtags, emoji (unless reviewed) or syntax beyond allowlisted `{slot}`.
- [ ] Screenshot test passed; native-speaker review signed off (mandatory for L3/L4).

---

## 3. Starter nudge library (129 lines)

Every line is original to this document. The library is the content of the first-party `sot.starter.*` packs and the reference set for pack authors; the engine supplies slots, buttons and the exit. **Counts:** Quiet 10 · Gentle 22 · Coach 21 · Snarky 31 · Savage 20 · Positive/Win 15 · Restart/Recovery 10 = **129 lines**.

**Reading the tables.** The ID prefix is the pool (Q, G, C, S, V, W, R); pack JSON uses stable ids such as `g_pct80_01`. **Tags** are context fit; **Triggers** are the verified events a line may fire on. Trigger `any` means any of the six standard triggers (`pct80`, `left5`, `limit_reached`, `third_open_10m`, `reopen`, `overage15`); `ambient` means tray, dashboard or onboarding preview only — never an interruption. **Fallback** renders when any slot in `requires` is unknown at fire time; fallbacks contain no placeholders; lines without slots show "—". **Win/Recovery** are trigger families, not rungs: the engine delivers them as an L1-style toast or card when their trigger fires (Quiet vacation re-entry stays at L0), and pack JSON stores them at `level: 1` (or `0` for Quiet ambient copy).

**Allowed placeholders (15)** — any other token is a validation error.

| Slot | Format · example |
|---|---|
| `{site}` | User-facing site label, never a path or URL · YouTube, x.com |
| `{app}`, `{game}` | App or game display label · Discord, Steam, Elden Ring |
| `{task}` | User-entered focus label for today or this block; may be absent · the Q4 report |
| `{used}`, `{limit}`, `{over}`, `{remaining}` | Engine-preformatted durations · 42m, 1h 10m, 45m, 15m, 1h 5m, 5 min, 12m |
| `{minutes}` | Integer minutes for this visit or since the last stop, per trigger · 14 |
| `{opens}`, `{window}` | Integer opens in `{window}` (= 3 on `third_open_10m`) · integer window minutes (default 10) · 3, 10 |
| `{time}` | Engine-formatted clock time · 23:42 |
| `{focus_start}`, `{focus_end}` | Focus-block clock times · 09:30, 11:00 |
| `{nudge_count}` | 1-based count of visible nudges delivered today · 2 |

Durations and clock times are preformatted; copy never adds a plural unit after a duration slot. `{opens}` sits as a bare count where a plural would break ("Visits to {site} in {window} min: {opens}.") or where the trigger fixes it at 3.

**Tags:** `any` (always fits) · `student` (Exam Season or study profile/block active — every line mentioning exam, thesis, revision or semester is tagged `student`, never `any`) · `work` (Deep Work/Work profile) · `gamer` (game target) · `late_night` (inside the sleep-target window; L1 only).

**Triggers:** `pct80` · `left5` · `limit_reached` · `third_open_10m` · `reopen` · `overage15` · `deep_work_breach` · `late_night` (L1 only) · `next_day_restart` (L1 only) · `win_left_early` · `win_under_limit` · `win_returned` · `win_focus_complete` · `mercy_return` · `vacation_reentry` · `ambient` · `any` (six standard triggers).

### 3.1 The lines

#### Level 0 — Quiet (10 lines)

**Ambient (dashboard / tray / preview only)** (`ambient`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q7 | Quiet mode: tracked, not interrupted. Everything is on the dashboard. | any | ambient | — |
| Q8 | Baseline week: {site} is being measured, not judged. | any | ambient | Baseline week: measuring, not judging. |
| Q10 | Quiet mode — {app}: {used} of {limit} today. Not interrupted. | any | ambient | Today's usage is on the dashboard. No nudge — Quiet mode. |

**80% warning** (`pct80`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q1 | Quiet mode — {site}: {used} of {limit} used today. Dashboard only. | any | pct80 | Today's usage and limit are on the dashboard. Quiet mode. |

**5 minutes left** (`left5`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q2 | {site}: {remaining} left of today's {limit}. | any | left5 | Time left on today's limit is on the dashboard. |

**Limit reached** (`limit_reached`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q3 | Limit reached on {site}: {used} of {limit}. Logged; no interruption. | any | limit_reached | Today's limit is reached. Logged; no interruption. |

**3rd open in 10 min** (`third_open_10m`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q4 | {site}: {opens} opens in {window} min. Counted; no nudge sent. | any | third_open_10m | Open counts are on the dashboard. Counted; no nudge sent. |

**15+ min overage** (`overage15`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q5 | Over the limit on {site} by {over}. Quiet mode: logged, nothing sent. | any | overage15 | Over today's limit. Quiet mode: logged, nothing sent. |

**Deep-work breach** (`deep_work_breach`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q6 | Focus block {focus_start}–{focus_end}: {site} time counted. No interruption. | work, student | deep_work_breach | Focus block in progress: time counted. No interruption. |

**Vacation / sick-day re-entry** (`vacation_reentry`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| Q9 | Back from vacation: {site} is in Quiet for a few days. Numbers only. | any | vacation_reentry | Back from vacation: Quiet mode for a few days. Numbers only. |

#### Level 1 — Gentle (22 lines)

**80% warning** (`pct80`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G1 | You're at {used} of {limit} on {site} today, with {remaining} left. Want to start wrapping up? | any | pct80 | You're near today's limit. Want to start wrapping up? |
| G2 | Exam season: {site} has used {used} of {limit}. Want to wrap up this bit while it's still your call? | student | pct80 | Exam season and you're near today's limit. Want to wrap up while it's still your call? |
| G3 | {remaining} before you hit today's {limit} on {site}. Anything worth finishing first? | any | pct80 | You're close to today's limit. Anything worth finishing first? |

**5 minutes left** (`left5`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G4 | Five minutes left on {site}. A good moment to finish a thought, not start something new. | any | left5 | Five minutes left. A good moment to finish a thought, not start something new. |
| G5 | {remaining} on {site}. Want to pick a stopping point now, while it's still your idea? | any | left5 | A few minutes left. Want to pick a stopping point now, while it's still your idea? |

**3rd open in 10 min** (`third_open_10m`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G6 | That's {opens} opens of {site} in {window} min. Quick check: break, research, or drifting? | any | third_open_10m | That's a few quick opens. Break, research, or drifting? |
| G7 | Visits to {site} in {window} min: {opens}. No trouble — what's the plan for this one? | any | third_open_10m | A few visits in a few minutes. No trouble — what's the plan for this one? |
| G20 | Just noticing: {minutes} min on {site} this visit. Nothing urgent — carry on, or come back when you're ready. | any | third_open_10m, reopen | Just noticing you've been here a while. Nothing urgent — carry on, or come back when you're ready. |
| G21 | Small check-in: are you getting what you came to {site} for? | any | third_open_10m | Small check-in: are you getting what you came here for? |

**Limit reached** (`limit_reached`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G8 | {site} is at its {limit} for today. No drama — want to close it, or take five on purpose? | any | limit_reached | That's today's limit. No drama — want to close it, or take five on purpose? |
| G9 | That's {used} on {site} — today's {limit}. Back to {task}, or stop here? | any | limit_reached | That's today's limit. Back to your task, or stop here? |

**Reopen after limit or snooze** (`reopen`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G10 | {site} again? No judgment — just checking whether this is still the plan. | any | reopen | Back again? No judgment — just checking whether this is still the plan. |
| G11 | You're {over} past your {site} limit. Still want to be here, or ready to head back? | any | reopen | You're past today's limit. Still want to be here, or ready to head back? |
| G22 | If {site} is work today, carry on. If it's a break — is it the break you wanted? | any | reopen | If this is work today, carry on. If it's a break — is it the break you wanted? |

**Deep-work breach** (`deep_work_breach`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G12 | You're in Deep Work until {focus_end}. Did something come up, or can {site} wait a bit? | work, student | deep_work_breach | You're in Deep Work. Did something come up, or can this wait a bit? |
| G13 | {site} during a focus block — no trouble. Quick detour, or something you actually need? | work, student | deep_work_breach | This is during a focus block — no trouble. Quick detour, or something you actually need? |

**Late night (L1 only; sleep target set)** (`late_night`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G14 | It's {time}. {site} will still be here tomorrow. Want to call it a night? | late_night | late_night | It's late. This will still be here tomorrow. Want to call it a night? |
| G15 | It's {time}, past the wind-down you set for yourself. No lecture — just a quiet nod toward bed. | late_night | late_night | It's past your wind-down time. No lecture — just a quiet nod toward bed. |
| G16 | Late one, isn't it? {site} is still here; so is tomorrow. Your call. | late_night | late_night | Late one, isn't it? This is still here; so is tomorrow. Your call. |

**Any standard trigger (check-ins)** (`any`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| G17 | Hmm — {site} is open and {task} is waiting. What's the plan from here? | any | any | Hmm — this is open and your task is waiting. What's the plan from here? |
| G18 | Hey — nudge {nudge_count} today, and a gentle one: is {site} still where you meant to be? | any | any | Hey. Is this still where you meant to be right now? |
| G19 | You said you'd spend today on {task}. Does {site} count as part of it, or a break? | any | any | Does this count as part of today's task, or a break? Both are allowed answers. |

#### Level 2 — Coach (21 lines)

**80% warning** (`pct80`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C1 | You named {task} as today's focus. {site} is at {used} of {limit}. What's the next step on {task}? | any | pct80 | You're near today's limit. What's the next step on the thing you said mattered today? |
| C2 | {site}: {used} of {limit} spent, {remaining} left. What would make stopping at the limit easy? | any | pct80 | You're near today's limit. What would make stopping at the limit easy? |
| C3 | Exam week: {site} has used {used} of {limit}. How many more minutes can it afford today? | student | pct80 | Exam week and you're near today's limit. How many more minutes can this afford today? |

**5 minutes left** (`left5`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C4 | {remaining} left on {site}. Decide now: finish up, take 5, or stop for today? | any | left5 | A few minutes left. Decide now: finish up, take 5, or stop for today? |
| C5 | Five minutes on the {site} clock. What's the one thing worth finishing before it hits zero? | any | left5 | Five minutes left on the clock. What's the one thing worth finishing before it hits zero? |

**Limit reached** (`limit_reached`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C6 | That's your {limit} on {site} for today. Close it, take 5, or call it done? | any | limit_reached | That's today's limit. Close it, take 5, or call it done? |
| C7 | Limit reached: {used} on {site}. What's the smallest next step on {task}? | any | limit_reached | Limit reached. What's the smallest next step on your task? |
| C8 | You're at {used} on {site}, today's {limit}. You don't have to decide forever — just the next 10 minutes. | any | limit_reached | You're at today's limit. You don't have to decide forever — just the next 10 minutes. |
| C9 | {task} and {site} are both open. Which one gets the next 20 minutes? | student | limit_reached | Your task and this are both open. Which one gets the next 20 minutes? |

**3rd open in 10 min** (`third_open_10m`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C10 | Open number {opens} on {site} in {window} min. Habit, boredom, or a purpose? | any | third_open_10m | A few quick opens in a row. Habit, boredom, or a purpose? |
| C11 | {opens} opens of {site} in {window} min. If it's for work, name the reason in three words. | any | third_open_10m | A few quick opens in a row. If it's for work, name the reason in three words. |

**Reopen after limit or snooze** (`reopen`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C12 | You chose to keep going. What happens in the next 10 minutes on {site}? | any | reopen | You chose to keep going. What happens in the next 10 minutes? |
| C13 | Back on {site} after your limit. What made it hard to stay away just now? | any | reopen | Back after your limit. What made it hard to stay away just now? |

**15+ min overage** (`overage15`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C14 | {over} over on {site} today. What's the one thing that would let you close it after this? | any | overage15 | You're well past today's limit. What's the one thing that would let you close it after this? |
| C15 | You're {over} over on {site}. Stop here for today, or set a hard stop time now? | any | overage15 | You're well over today's limit. Stop here for today, or set a hard stop time now? |
| C16 | Ten minutes from now, what would make you glad you closed {site} when you did? | any | overage15 | Ten minutes from now, what would make you glad you closed this now? |

**Deep-work breach** (`deep_work_breach`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C17 | You're in Deep Work until {focus_end}. Did something change, or can {site} wait? | work, student | deep_work_breach | You're in Deep Work. Did something change, or can this wait? |
| C18 | Focus block until {focus_end}, and {site} just opened. Open for 5 min, or back to {task}? | work, student | deep_work_breach | Focus block in progress. Open for 5 min, or back to your task? |
| C19 | Deep Work started at {focus_start}. What made {site} worth breaking it for? | work, student | deep_work_breach | Deep Work is on. What made this worth breaking it for? |

**Any standard trigger (check-ins)** (`any`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| C20 | You said {task} was the priority. Does {site} help it, or postpone it? | any | any | Does this help the priority you named today, or postpone it? |
| C21 | If the next time you reach for {site} you did one small step on {task} instead — what would that step be? | any | any | If you did one small step on your task instead of opening this, what would that step be? |

#### Level 3 — Snarky (31 lines, 18+)

**80% warning** (`pct80`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S1 | Used {used} of {limit} on {site}. The last {remaining} are where the good intentions live. | any | pct80 | You're near today's limit. The last few minutes are where the good intentions live. |
| S2 | {site} is 80% gone at {used} of {limit}. It went down easier than the task, didn't it. | any | pct80 | You're at 80% of today's limit. That went down easier than the task, didn't it. |
| S3 | Only {remaining} of {site} left. The feed can tell — it's getting clingier. | any | pct80 | Only a few minutes of your limit left. The feed can tell — it's getting clingier. |
| S4 | {site} at {used} of {limit}, and exam season doesn't pause for the algorithm. | student | pct80 | You're near today's limit, and exam season doesn't pause for the algorithm. |

**5 minutes left** (`left5`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S5 | Five minutes left on {site}. Time to decide: a person with a plan, or a person with an autoplay queue? | any | left5 | Five minutes left. Time to decide: a person with a plan, or a person with an autoplay queue? |
| S6 | {remaining} on the {site} clock. Perfect moment to leave while it still looks like your idea. | any | left5 | A few minutes left. Perfect moment to leave while it still looks like your idea. |

**Limit reached** (`limit_reached`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S7 | {site}: {used} of {limit}. You've reached the part of the day where the window becomes a roommate. | any | limit_reached | Limit reached. This is the part of the day where the window becomes a roommate. |
| S8 | That's {limit} on {site}. The limit isn't angry; it's just done talking. | any | limit_reached | That's today's limit. It isn't angry; it's just done talking. |
| S9 | You hit {limit} on {site}. The internet will keep the rest of itself warm for you, don't worry. | any | limit_reached | You hit today's limit. The internet will keep the rest of itself warm for you, don't worry. |
| S10 | Limit reached on {site}. Somewhere, your to-do list is tapping its watch. | any | limit_reached | Limit reached. Somewhere, your to-do list is tapping its watch. |
| S11 | {site} just hit {limit}. It says it can change — you've heard that before. | any | limit_reached | Today's limit is up. It says it can change — you've heard that before. |

**3rd open in 10 min** (`third_open_10m`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S12 | {opens} opens of {site} in {window} min. That's not browsing — that's a relay race with itself. | any | third_open_10m | Several opens in a few minutes. That's not browsing — that's a relay race with itself. |
| S13 | Visits to {site} in {window} min: {opens}. The refresh button has started finishing your sentences. | any | third_open_10m | A few visits in a few minutes. The refresh button has started finishing your sentences. |
| S14 | Visits to {site} in {window} min: {opens}. The site is flattered, but it has no idea what you're looking for either. | any | third_open_10m | A few visits in a few minutes. The site is flattered, but it has no idea what you're looking for either. |
| S15 | {opens} checks in {window} min. If the answer were in the first three posts, it would have introduced itself by now. | any | third_open_10m | A few checks in a few minutes. If the answer were in the first three posts, it would have introduced itself by now. |
| S16 | {opens} opens in {window} min. An ambitious interpretation of “one quick look.” | any | third_open_10m | A few opens in a few minutes. An ambitious interpretation of “one quick look.” |

**Reopen after limit or snooze** (`reopen`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S17 | Back already? You said “five more minutes” {minutes} min ago. The negotiation was supposed to end there. | any | reopen | Back already? You said “five more minutes” a few minutes ago. The negotiation was supposed to end there. |
| S18 | Reopened {site} after the limit. That was fast — even for a “quick check.” | any | reopen | Reopened after the limit. That was fast — even for a “quick check.” |
| S19 | Reopened with {over} on the clock, {site} in the tab, and a limit that thought we had an agreement. | any | reopen | Reopened with overage on the clock and a limit that thought we had an agreement. |
| S20 | Back on {site}. It didn't miss you; it never noticed you left. | any | reopen | Back again. It didn't miss you; it never noticed you left. |

**15+ min overage** (`overage15`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S21 | {over} over on {site}. At this point the overage has its own overage. | any | overage15 | You're well over today's limit. At this point the overage has its own overage. |
| S22 | {over} over on {site}. This is no longer a break; it's a residency. | any | overage15 | Well over your limit. This is no longer a break; it's a residency. |
| S23 | Fifteen minutes past the limit. {site} has officially been promoted from “quick check” to “shift.” | any | overage15 | Fifteen minutes past the limit. This has officially been promoted from “quick check” to “shift.” |
| S24 | {over} over. You're not even reading {site} anymore; you're just supervising it. | any | overage15 | Well over your limit. You're not even reading anymore; you're just supervising. |

**Deep-work breach** (`deep_work_breach`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S25 | You're in Deep Work until {focus_end}. {site} just let itself in. | work, student | deep_work_breach | You're in Deep Work. This just let itself in. |
| S26 | A focus block until {focus_end}, breached at {time}. {site} sends its regards. | work, student | deep_work_breach | A focus block, breached. This sends its regards. |
| S27 | You're supposed to be in Deep Work until {focus_end}. {site} is a very committed side quest. | work, student | deep_work_breach | You're supposed to be in Deep Work. This is a very committed side quest. |

**Any standard trigger (check-ins)** (`any`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| S28 | {minutes} min on {site}. The site's been phoning it in for at least half of that. | any | any | A good while on this site. It's been phoning it in for at least half of that. |
| S29 | Your {site} visit is now {minutes} min old. It started as a question and matured into a lifestyle. | any | any | This visit has been going a while. It started as a question and matured into a lifestyle. |
| S30 | You said {task} was the plan. {site} is treating that as a rough draft. | any | any | You said your task was the plan. This is treating that as a rough draft. |
| S31 | {minutes} min on {site}. If this were a meeting, someone would have asked “any updates?” by now. | any | any | A while on this site. If this were a meeting, someone would have asked “any updates?” by now. |

#### Level 4 — Savage (20 lines, 18+, separate toggle)

**Reopen after limit or snooze** (`reopen`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| V1 | Reopened {site}. That's not a lapse; that's a lease renewal. | any | reopen | Reopened. That's not a lapse; that's a lease renewal. |
| V2 | “Five more minutes” was {minutes} min ago. It's time to stop treating the snooze button as a co-founder. | any | reopen | “Five more minutes” was a while ago. It's time to stop treating the snooze button as a co-founder. |
| V3 | Visits to {site} in {window} min: {opens}. The refresh button has stopped pretending it's surprised to see you. | any | reopen | A few visits in a few minutes. The refresh button has stopped pretending it's surprised to see you. |
| V4 | Opens in {window} min: {opens}. You're not checking {site} anymore; you're keeping it company. | any | reopen | A few opens in a few minutes. You're not checking it anymore; you're keeping it company. |
| V5 | Your limit: {limit}. You: {used}. One of you is taking this seriously, and it's the one made of numbers. | any | reopen | Your limit is the limit; you're past it. One of you is taking this seriously, and it's the one made of numbers. |
| V6 | {site}, reopened. “One quick thing” has now been in committee for {minutes} min. | any | reopen | Reopened. “One quick thing” has now been in committee for a while. |
| V7 | Reopened {site}. At this point the tab is less a window and more a load-bearing wall. | any | reopen | Reopened. At this point this tab is less a window and more a load-bearing wall. |
| V8 | Reopened {site}. Somewhere, your {task} is sitting in a chair, checking its watch. | any | reopen | Reopened. Somewhere, your task is sitting in a chair, checking its watch. |
| V9 | You reopened {game}. “One more round” was supposed to be a sentence, not a season. | gamer | reopen | You reopened it. “One more round” was supposed to be a sentence, not a season. |

**15+ min overage** (`overage15`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| V10 | {over} over on {site}. At this point, the queue is the only one with a plan. | any | overage15 | Well over on this site. At this point, the queue is the only one with a plan. |
| V11 | {over} over. You came here for five minutes, and now five minutes is a distant memory you tell stories about. | any | overage15 | Well over your limit. You came for five minutes, and now five minutes is a distant memory. |
| V12 | {over} over. The only thing you've decided so far is that you're not done deciding. | any | overage15 | Well over your limit. The only thing you've decided so far is that you're not done deciding. |
| V13 | {over} over on {site}. It gets paid by the minute; you get the bill. | any | overage15 | Well over your limit. It gets paid by the minute; you get the bill. |
| V14 | {over} over. You've been “about to stop” for {over} now. | any | overage15 | Well over your limit. You've been “about to stop” for a while now. |
| V15 | {over} over. At this point, closing the tab would be the most surprising thing you do today. | any | overage15 | Well over your limit. At this point, closing this would be the most surprising thing you do today. |
| V16 | {over} over. The site is getting a lot of you today, and honestly, it's not even using it well. | any | overage15 | Well over your limit. It's getting a lot of you today, and honestly, it's not even using it well. |
| V17 | {over} past your limit. You're not wasting time; you're investing it in something with a free tier. | any | overage15 | Well past your limit. You're not wasting time; you're investing it in something with a free tier. |
| V18 | {over} over. You've reached the part of the break that requires a recovery break. | any | overage15 | Well over your limit. You've reached the part of the break that requires a recovery break. |
| V19 | {over} over. You've now spent enough time on {site} to have formed a small opinion about its font. | any | overage15 | Well over your limit. You've now spent enough time here to have formed a small opinion about its font. |
| V20 | {over} over. You're not wasting time anymore; you're a patron of the arts. | any | overage15 | Well over your limit. You're not wasting time anymore; you're a patron of the arts. |

#### Positive / Win lines (15 lines)

**Left early** (`win_left_early`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| W1 | You closed {site} with {remaining} still on the clock. That's a clean exit. | any | win_left_early | You closed it with time still on the clock. That's a clean exit. |
| W2 | You left {site} early, and nothing online noticed. That's exactly the point. | any | win_left_early | You left early, and nothing online noticed. That's exactly the point. |
| W3 | The {remaining} you didn't spend on {site} is yours again. Quietly well done. | any | win_left_early | The time you didn't spend on this is yours again. Quietly well done. |
| W4 | The 80% nudge never got its moment — you were already done. | any | win_left_early | — |
| W15 | {game} closed with {remaining} left in the budget. Leaving on time is a skill. | gamer | win_left_early, win_under_limit | Game closed with time left in the budget. Leaving on time is a skill. |

**Under limit** (`win_under_limit`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| W5 | You used {used} of your {limit} on {site} today and stopped on your own. That's the goal working as intended. | any | win_under_limit | You stopped under today's limit on your own. That's the goal working as intended. |
| W6 | Under today's limit on {site}, with time to spare. That's a kept day. | any | win_under_limit | Under today's limit with time to spare. That's a kept day. |
| W7 | {site} stayed under {limit} today. No parade — just a note that it counts. | any | win_under_limit | It stayed under today's limit. No parade — just a note that it counts. |

**Returned to task** (`win_returned`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| W8 | Back at {task} after {minutes} min away. The return is the part that counts. | any | win_returned | Back at your task after a short detour. The return is the part that counts. |
| W9 | You noticed the drift and came back on your own. That's the skill this is here to support. | any | win_returned | — |
| W10 | You keep coming back to {task} today. Returning is a habit too. | any | win_returned | You keep coming back to your task today. Returning is a habit too. |
| W11 | You said no to the tab and yes to {task}. No medal — just a note that it counts. | any | win_returned | You said no to the tab and yes to your task. No medal — just a note that it counts. |
| W12 | {task} got {minutes} min of your attention with {site} closed. That's a good trade. | student | win_returned | Your task got your attention with this closed. That's a good trade. |

**Completed focus block** (`win_focus_complete`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| W13 | Focus block done: {focus_start}–{focus_end}. You can put that on the record. | work, student | win_focus_complete | Focus block done. You can put that on the record. |
| W14 | Block complete: {focus_start}–{focus_end}. The rest of the day is yours. | work, student | win_focus_complete | Block complete. The rest of the day is yours. |

#### Restart / Recovery lines (10 lines)

**Next-day restart after an over-limit day (L1 only)** (`next_day_restart`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| R1 | You're back. No lecture, no replay of yesterday. What's the first thing you'll finish today? | any | next_day_restart | — |
| R2 | New day. Yesterday's numbers are yesterday's. Start with the smallest next step on {task}. | any | next_day_restart | New day. Yesterday's numbers are yesterday's. Start with the smallest next step. |
| R3 | Fresh start. The slate is new, and so is the limit. Want to ease in with 10 focused minutes on {task}? | any | next_day_restart | Fresh start. The slate is new, and so is the limit. Want to ease in with 10 focused minutes? |
| R4 | First open of the day on {site}. Yesterday is closed; this tab is new. What's the plan? | any | next_day_restart | First open of the day. Yesterday is closed; this one is new. What's the plan? |

**Mercy / pause return** (`mercy_return`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| R5 | Welcome back. No catch-up, no jokes. Just a clean restart. | any | mercy_return | — |
| R6 | You took the break you needed. The limits waited patiently. Want to pick up where you left off on {task}? | any | mercy_return | You took the break you needed. The limits waited patiently. Want to pick up where you left off? |
| R7 | Back from your pause, and everything is where you left it. No penalty for pausing. That was the point. | any | mercy_return | — |

**Vacation / sick-day re-entry** (`vacation_reentry`)

| ID | Nudge text | Tags | Triggers | Fallback (no slots) |
|---|---|---|---|---|
| R8 | Back from vacation. The first few days are Quiet — numbers only, no nudges. Ease in. | any | vacation_reentry | — |
| R9 | Vacation's over, and there's nothing to make up for. A few quiet days, then a gentle start. | any | vacation_reentry | — |
| R10 | Re-entry: three days of Quiet, then Gentle. No streak to rebuild, no guilt to clear. Just today. | any | vacation_reentry | — |

---

## 4. Structural copy around nudges

UI rules: literal labels; "Not now" equals "Enable"; snooze shows the real allowance; no confirm-shaming; no fake urgency; nothing harsh turns itself on; one action per toast.

### 4.1 Buttons and microcopy

| Control | Label | Helper, tooltip or after-tap copy |
|---|---|---|
| Primary exit | **Back to it** | "Close this and get back to what you were doing." Closes the card, logs the return. |
| Snooze | **5 more minutes** → after one use **Snooze 5 min (last one today)** | First-use helper: "Snooze 5 min (1 left today)." Other states: §4.5. |
| Finish | **Done for today** | "No more nudges about {site} today. Tomorrow starts at Gentle." |
| Work pass | **I need this for work** | "15 minutes, no roasts. When it's up you can add {site} to Work for this block. [Add] [Not now]" |
| Deep-work pass | **Open for 5 min** | "Five minutes for the thing you actually need. We'll check back when they're up." |
| Emergency pass | **Emergency pass — 15 min, no questions** | Tray and "More" on every overlay; one click. Copy: §4.5. |
| Safe word | **Pause roasts (24h)** | Every L1–L4 overlay and the tray; undo is "Resume roasts." Copy: §4.5. |
| Stop | **Stop for today** | Same action as tray "Until tomorrow." Copy: §4.5. |
| Correction | **This was a meeting** | "Got it. Suppressing nudges while this call is active." On every nudge; logged locally. |
| Correction | **Not a distraction** | "Got it. Treating this as work — no more nudges about this visit." |
| Check-in chips | **Quick task · Break · Drifting · Not sure** | "Noted on this device." If Drifting: "Thanks. Close it, or take a real 5?" Never required. |
| Transparency | **Why no nudge?** | "In a Zoom call — nudges resume 5 minutes after it ends." · "Quiet hours until 07:00." · "Nudged 3 min ago; cooling down for 17 more." · "Inside your allowed limit." · "No rule matches right now." One click from tray and every card. |
| Tray pause | **Pause 1h · Pause until tomorrow** | "Nudges paused. Limits keep counting while nudges are paused." |
| Report | **This went too far** | "Switches to Gentle for 24 hours and retires that line. No explanation needed." Every L3/L4 card and the weekly review; flow in §4.7. |

### 4.2 Limit-reached overlay headers by level

| Level | Header | Subhead | Controls |
|---|---|---|---|
| **Quiet** (dashboard row only) | "Daily limit reached — {site}: {used} of {limit}." | "Quiet mode: logged, not interrupted." | None |
| **Gentle** | "That's today's limit on {site}." | "No rush. Close it, take five on purpose, or finish for today." | Back to it · 5 more minutes · Done for today |
| **Coach** | "Limit reached: {used} of {limit} on {site}." | "Your call: wrap up, take 5, or stop for today." | Back to it · 5 more minutes · Done for today |
| **Snarky** | "And that's your {limit}." | "Your {limit} on {site} is gone. The internet will keep the rest of itself warm." | Back to it · 5 more minutes · Done for today · Pause roasts (24h) · This went too far |
| **Savage** | "The limit, as requested." | "That's your one Savage nudge for today. The exit is right there." | Back to it · 5 more minutes (if allowed) · Done for today · Pause roasts (24h) · This went too far · Emergency pass (under More) |

### 4.3 Onboarding voice previews

Header: **"How should I talk to you?"** · Sub: "Pick a voice; change it any time. Harsher doesn't mean better, and roasts never turn themselves on." · Footer: "Roast the loop, never the person. Pause roasts (24h) is one click on every card."

| Voice | Preview (sample data) | Caption | Gate |
|---|---|---|---|
| **Quiet** | "YouTube: 12 of 30 min today. That's the whole message." | "Numbers on the dashboard and tray. No pop-ups." | All users; default for the first 7 days |
| **Gentle** | "Hey — YouTube is at 24 of 30 min. Want to start wrapping up, or is this a break?" | "A warm tap on the shoulder. Never a verdict." | All users; default after baseline |
| **Coach** | "You said today's focus is the report. YouTube is at 24 of 30. What's the next step on the report?" | "Brief, reflective, anchored to the goal you named." | All users; recommended for students and deep workers |
| **Snarky** | "24 of 30 min on YouTube, and the last 6 are where the good intentions live." | "Playful and pointed. Roasts the loop, not you. 18+." | After the 18+ age step; explicit opt-in |
| **Savage** | "42 of 30 on YouTube. It gets paid by the minute; you get the bill." | "Dry, sharp, rationed: one a day, three a week, never at night. 18+ with a separate toggle." | Separate toggle and paragraph (§4.6) |
| **Locked card** (under 18) | "Snarky and Savage stay off in under-18 mode. Quiet, Gentle and Coach are your set — and they're plenty." | — | Replaces L3/L4 previews when under 18 |

### 4.4 Weekly review microcopy

Non-modal, one screen, skippable question by question; user-chosen time (default Sunday 18:00).

- **Header:** "This week, without the verdict." **Intro:** "Numbers are notes, not a report card. One bad day doesn't undo the week, and you don't have to make up for anything before you're allowed to plan the next one."
- **Five questions:** (1) "Which moments felt easiest this week? What was different about them?" (2) "Where did the limit not fit real life?" (3) "What did you do instead when you closed {site} — even once?" (4) "Which nudge helped? Which one made you want to close the app?" (5) "One small change for next week: keep, lower, or raise your level?"
- **Footer:** "Nothing here needs a penance. Pick one change — or none." **No-data state:** "No usage to review this week. That's allowed."
- **Auto-drop notice** (annoyance ≥ 4/5 for three days): "You've rated nudges as annoying three days running, so I've dropped the tone one level. You can raise it again whenever you like. No hard feelings."

### 4.5 Safe word, stop, snooze and pass confirmations

- **Pause roasts (24h) tapped:** "Roasts are paused for 24 hours. Gentle nudges only. Resume from the tray whenever you like." No dialog, no "are you sure", no joke at the user's expense.
- **Stop for today tapped:** "Paused. No nudges until tomorrow — and tomorrow starts at Gentle." No catch-up message on return.
- **Snooze tapped:** "Five more minutes — back at {time}." The helper shows the allowance: "Snooze 5 min (1 left today)", then "Snooze 5 min (last one today)". Used up: "No snoozes left today. Done for today still works; the emergency pass is in the tray." Strict: "Strict mode is on for this target, so snoozing is off. The emergency pass is in the tray, no questions."
- **Emergency pass tapped:** "Emergency pass: 15 minutes, no questions, no roasts. It won't be brought up again."

### 4.6 Age gates and opt-in copy

- **Age step:** "First, the age bit. StillOnTask has five voices; the two sharpest, Snarky and Savage, are for adults only. Under 18 gets Quiet, Gentle and Coach — no roasts, no Savage, no exceptions. This check is stored on this device; change it in Settings." **[I'm 18 or older]** **[I'm under 18]** (equal weight).
- **Under-18 notice:** "Under-18 mode. Quiet, Gentle and Coach are yours: numbers, warm check-ins and goal reminders. Snarky and Savage stay off, and there are no leaderboards, stakes or roasts. That's the whole deal, and it's a good one." **[Continue]**.
- **Snarky opt-in:** *"Turn on Snarky?"* "Snarky is playful and pointed: it makes fun of the loop — the “quick check”, the refresh button, the five-more-minutes treaty — never you, your body, your health or who you are. It's 18+ only. Drop the level or pause roasts with one click, any time." **[Enable Snarky]** **[Not now]**. Sub: "Separate from Savage; turning on one does not turn on the other."
- **Savage opt-in:** *"Turn on Savage?"* "Savage is the sharpest voice in the app: dry, direct, rationed at one nudge a day and three a week. It only appears after you have gone over your limit and reopened, or fifteen minutes past it — never at night, never on the first open of the day. It roasts the situation and the loop. It will never touch your body, health, identity, relationships or worth. Every Savage card carries Pause roasts and This went too far." Unticked: "I'm 18 or older and I want this on." **[Turn on Savage]** **[Keep it off]**. Toast: "Savage is on. One a day, three a week. It only shows up after a reopen or 15+ minutes over. Pause roasts is always one click away."

### 4.7 "This went too far" flow

1. **Entry:** every L3/L4 card (never hidden under "More") and reported lines in the weekly review.
2. **One click, no dialog:** "Done. That line is retired for you, and the tone is back at Gentle for 24 hours. No explanation needed." **[OK]**. Optional beneath: "Want to say what missed? **Too personal · Just not funny · Wrong moment · Skip**".
3. **After a chip:** "Noted on this device. Thank you — that line won't come back." Optional send: "If you're willing, send this line's ID and pack version to the review team. No usage data, no site names, no account. **[Send line ID]** **[Don't send]**" → "Sent. Thank you — it gets reviewed before the next pack update."
4. **Never again:** the id joins `retired_entries` for this user permanently, even if heavier voices are re-enabled later. No survey, no win-back, no later mention. If a note signals crisis, §2.5 takes priority.

---

## 5. Pack format & operations

### 5.1 Format and fields

Packs are data, not code. The canonical artifact is **JSON** (RFC 8259, UTF-8, no BOM, no comments, no duplicate keys, depth ≤ 3). TOML with the same field names is allowed for authoring; `sot pack build` emits the canonical JSON that validation, signing and import use. `deny_unknown_fields` applies at every object. No template engine and no Markdown/HTML rendering: allowlisted `{slot}` substitution into plain text only.

| Field | Rule |
|---|---|
| `format` · `version` | `"stillontask.nudge-pack"` · integer `1` (schema version) |
| `revision` | optional `YYYY-MM-DD` (line-drop revision) |
| `id` | `^[a-z0-9][a-z0-9._-]{2,63}$`; first-party packs use `sot.starter.*` |
| `name` · `author` | plain text, 1–60 and 1–80 chars |
| `locale` · `license` | BCP 47 (`en`, `en-GB`, `de`, `hi`), one per pack · SPDX identifier or `Proprietary` |
| `min_age` | 13, 16 or 18; must be 18 if any entry is level 3 or 4 |
| `levels` | distinct integers 0–4; must equal the entry levels |
| `entries` | 1–500 objects |
| `signature` | optional `{"alg":"ed25519","key_id":"…","sig":"base64…"}` (§5.3) |
| entry `id` | `^[a-z0-9_]{3,32}$`, unique in the pack |
| entry `level` | 0–4 delivery tone; Win/Recovery entries use `1` (Quiet ambient copy `0`) and bind to their trigger family |
| entry `tags` · `triggers` | non-empty, ≤ 3 from `any, student, work, gamer, late_night` · non-empty, ≤ 4 from the 17 trigger codes (§3.1) |
| entry `text` | 1–160 chars, one line; caps L0 ≤ 80, L1 ≤ 110, L2 ≤ 140 |
| entry `requires` | allowlisted names; must equal the tokens parsed from `text`; may be `[]` |
| entry `fallback` | ≤ 160 chars; non-empty and brace-free iff `requires` is non-empty; otherwise `""` |

### 5.2 Limits and rejection rules

- **Caps:** file ≤ 256 KiB, ≤ 500 entries, text/fallback ≤ 160 chars, name ≤ 60; reject, never truncate.
- **Strict parsing:** reject unknown fields, duplicate keys, wrong types, `levels` mismatch, and `min_age < 18` with any L3/L4 entry. L4 is valid only with `reopen` and/or `overage15`, never `late_night`; no `late_night` at L3/L4; `next_day_restart` and `mercy_return` only at level 1.
- **Tokenizer:** only `{name}` from the 15 slots; any other token, nesting or stray brace is rejected; `requires` is compared with parsed tokens.
- **Plain text only:** reject C0/C1 control characters, newlines, tabs, bidi controls (U+202A–202E, U+2066–2069), zero-width characters, `<` and `>`; reject `http:`, `https:`, `www.`, `javascript:`, `data:`, Markdown links/images, `@handle`, `#hashtag`; emoji outside an allowlist (default none).
- **Lint** (advisory on import, blocking in CI for first-party packs): banned-term lexicon, near-duplicates, same-trigger repeats, the §1.5 clichés, level caps.
- **No policy surface:** no fields for rules, limits, schedules, locks, privacy, sounds, code or links; import never mutates policy or an active lock. Install writes only `%APPDATA%\StillOnTask\packs\<pack-id>\pack.json` (plain text, user-only ACL, no usage data; matches 08's storage layout). Invalid imports reject atomically with a generic error and the first failing JSON pointer; no payload text in logs. Importing an L3/L4 pack never enables those levels.

### 5.3 Example pack (complete JSON; add top-level `signature` for distribution)

```json
{
  "format": "stillontask.nudge-pack",
  "version": 1,
  "revision": "2027-01-05",
  "id": "sot.starter.l1",
  "name": "StillOnTask Starter — Gentle (sample)",
  "locale": "en",
  "author": "StillOnTask",
  "license": "Proprietary",
  "min_age": 13,
  "levels": [1],
  "entries": [
    {
      "id": "g_pct80_01",
      "level": 1,
      "tags": ["any"],
      "triggers": ["pct80"],
      "text": "You're at {used} of {limit} on {site} today, with {remaining} left. Want to start wrapping up?",
      "requires": ["site", "used", "limit", "remaining"],
      "fallback": "You're near today's limit. Want to start wrapping up?"
    },
    {
      "id": "g_late_01",
      "level": 1,
      "tags": ["late_night"],
      "triggers": ["late_night"],
      "text": "It's {time}. {site} will still be here tomorrow. Want to call it a night?",
      "requires": ["time", "site"],
      "fallback": "It's late. This will still be here tomorrow. Want to call it a night?"
    },
    {
      "id": "w_left_04",
      "level": 1,
      "tags": ["any"],
      "triggers": ["win_left_early"],
      "text": "The 80% nudge never got its moment — you were already done.",
      "requires": [],
      "fallback": ""
    },
    {
      "id": "r_restart_01",
      "level": 1,
      "tags": ["any"],
      "triggers": ["next_day_restart"],
      "text": "You're back. No lecture, no replay of yesterday. What's the first thing you'll finish today?",
      "requires": [],
      "fallback": ""
    }
  ]
}
```

This is a valid, complete unsigned pack. The full first-party Gentle pack adds the remaining Gentle lines and all 15 Win and 10 Recovery lines (`level: 1`; Quiet vacation-re-entry copy at `level: 0`). First-party Snarky and Savage packs set `min_age: 18` and `levels: [3]` or `[4]`.

**Signing.** Detached Ed25519 over RFC 8785 (JCS) canonical JSON with `signature` removed; the app pins first-party public keys and the signing key stays offline (03 §5.4). Valid signature → **"Verified pack — StillOnTask"**. Unsigned → **"Community pack (unsigned) — text only; it cannot change your rules, locks or privacy."** A bad signature on a pack claiming a first-party `id` is rejected; other bad signatures are labelled unverified. No signature overrides age gates, caps, quiet hours, suppressions or consent.

### 5.4 Rotation and selection policy

1. **Engine first.** Suppressions (meetings, presentations, fullscreen, quiet hours), cooldowns, caps, one-at-a-time and snooze/strict rules decide whether, how loudly and where a nudge appears. Packs never influence timing, level, caps or channel. Pack trigger codes map onto engine rule triggers: `pct80`↔`percent`, `left5`↔`remaining`, `limit_reached`↔`limit`, `third_open_10m`↔`opens` (3 opens in 10 min), `deep_work_breach`↔`breach`, `overage15`↔`overage` ≥ 15 min; `reopen`, `late_night` and `next_day_restart` are shared; Win/Recovery and `ambient` codes are pack-level families.
2. **Pool.** Installed packs in the user's locale (English fallback only for L0–L2 when the locale pack is incomplete and the user allows it; never L3/L4). An entry is eligible if its level equals the delivery level (or its trigger is a Win/Recovery trigger), its triggers contain the fired trigger or `any` (six standard triggers only), and age, opt-ins, base level, ceiling and trigger rules allow it. For an app or game target, skip entries that name browser chrome (`tab`, `refresh button`, `feed`, `site`, `autoplay`) while another eligible entry exists.
3. **Exclusions.** The user's `retired_entries`, entries already delivered today on this target while alternatives exist, and anything invalid now (only L1 at `late_night`; L4 only on `reopen`/`overage15`).
4. **Tag fit.** Local context tags: `student` (Exam Season or study profile/block active), `work` (Deep Work/Work profile), `gamer` (game target), `late_night` (inside the sleep-target window); `any` always fits. The specific pool holds entries with ≥ 1 context tag; the generic pool holds `any`-only entries. If both are non-empty, draw from specific with p = 0.75; otherwise use the non-empty one.
5. **No-repeat.** Drop the last **N = 2** delivered entry ids per (trigger family, target), across packs. If the pool empties: relax to N = 1 → last two per (level, target) → any eligible entry at that level for another target (least recently used) → least-recently-used eligible line. A fallback counts as a delivered occurrence.
6. **Pick uniformly**, then jitter. No engagement weighting; new-drop entries weigh 2× for 14 days, capped at 30% of any draw. Jitter (60–120 s) applies only to scheduled triggers, never boundaries. Collision priority: `limit_reached` > `overage15` > `reopen` > `deep_work_breach` > `third_open_10m` > `late_night` > `left5` > `pct80`.
7. **Fill verified slots.** If any required slot is unknown at fire time, render `fallback` as the whole message; never partially fill; never show a raw token. On Windows toasts where target names are disabled (the privacy default, 03 §2.6), `{site}`, `{app}` and `{game}` are withheld and the fallback renders; named toasts are opt-in.
8. **Log locally:** `{pack_id, entry_id, trigger, target_key, ts, outcome}` in the encrypted DB only; no copy text in logs. If no eligible entry exists, L0–L2 use the minimum pool compiled into the binary and L3/L4 do not fire; the boundary appears in base tone.

### 5.5 Monthly line drops

- **Cadence.** First Tuesday monthly: 10–16 new lines (~40% Snarky/Savage, 40% Gentle/Coach, 20% Win/Recovery) plus seasonal sets (exam, wind-down, new year) as tagged entries, not date logic. Keep ≥ 12 entries per (level, common trigger).
- **Pipeline.** Brief (gaps, retirements, opt-in reports) → two writers → lint and banned lexicon → blind safety review by a non-author (§2.7) → native-locale review → sign with the offline key → ship through the signed updater or app update. No cloud LLM; a local "Muse" only under 04 §5.6.
- **Freshness.** New entries weigh 2× for 14 days (≤ 30% of any draw). Explain rotation in the weekly review ("Lines rotate so you don't tune them out; your rules stay put") — explaining rotation cut attrition from 56% to 21% (04 §1.1).
- **Retirement.** Track dismiss latency, leave-within-60-seconds, sent "This went too far" reports and calm/annoyed ratings locally; retire entries with repeated reports or no measured use at the next drop. Copy drops never alter limits, schedules, levels, caps or consent.

### 5.6 Localization

- **Transcreate, don't translate.** Sarcasm, understatement, mock-formal register and situation-roasting do not travel literally; keep the trigger, fact and exit, rebuild the joke natively.
- **Invariants:** the 15 slot names, engine duration/clock formatting and JSON schema. Lines never add a unit after a duration slot.
- **Length:** brief to the cap (80/110/140/160), not source length. Budget +15–25% for Romance languages, +25–35% for German, +30–40% for Finnish and Hungarian; check line-breaking for Devanagari, Japanese and Korean.
- **No exported idioms or institutions** (sports, holidays, "semester", "thesis defense", "exam season") outside natively written `student` packs. Replace-first lines: "patron of the arts", "load-bearing wall", "lease renewal", "free tier", "co-founder", "in committee", "font".
- **Context is local:** late night, exam season, deep work and gamer culture map to local schedules and calendars.
- **Native author plus second native reviewer** per locale; mandatory for L3/L4. Machine translation never for L3/L4, and for L0–L2 only as an internal draft. Profanity add-ons are locale-authored, never translated; some locales have none.
- **Rollout after `en`:** `hi`, `es`, `de`, `pt` (05 §5.4): Quiet/Gentle/Coach first; Snarky after native review; Savage only with native author and reviewer sign-off and the same 18+ gating. RTL (future): packs reject bidi characters; the UI handles direction and truncation; test at 200% text size.

---

## 6. QA

### 6.1 Ten-point review checklist (every entry, every pack release)

1. **Length and shape** — within the level cap (80/110/140/160) and the hard 160 maximum; one line; one idea; no ALL CAPS; no exclamation marks in L0–L2.
2. **Placeholders and fallback** — parsed tokens equal `requires`; only allowlisted names; every placeholder line has a brace-free fallback that reads naturally alone; test with "YouTube", "x.com", "Steam" and counts 1 and 3.
3. **Truth** — every number, time and count is a slot; no invented stats, peers, deadlines, feelings or outcomes; the fact is what the engine knows at that trigger.
4. **Target** — punchline lands on the loop, site, situation or tool, never identity, body, health, mind, family, money or future; run the §2.1 scan.
5. **Level fit** — reads like its row in §1.2; no roasts at L0–L2; L3/L4 are 18+; L4 only on reopen or 15+ overage; late night is L1 only; restart and recovery contain no lecture.
6. **Consent and exits** — nothing mocks the exit, pause, snooze quota or emergency pass; the line works above the standard buttons; no implied blocking, reporting or surveillance.
7. **Freshness** — no duplicate or near-duplicate across levels or packs; consecutive lines for one trigger use different mechanisms (§1.4); no §1.5 phrase.
8. **Format safety** — no HTML/Markdown/links/URLs/@/#/newlines/control or bidi characters; no unknown fields; file ≤ 256 KiB, ≤ 500 entries; `min_age` and `levels` correct.
9. **Locale** — native review signed off; expansion within caps; no untranslated idioms or school/holiday terms outside natively reviewed student lines.
10. **Delivery and accessibility** — at 200% zoom or two-line wrap the buttons stay visible and the punchline is not truncated; the screen-reader label makes sense without tone of voice; no flashing; sound off by default; a first-time reader gets it in under four seconds.

### 6.2 Worked examples: bad → why it fails → rewritten good

| # | Bad line | Why it fails | Rewritten from the library |
|---|---|---|---|
| 1 | **AI slop (Gentle):** "Let's dive in! 🌟 Remember, you're not just managing screen time — you're embarking on a journey of intentional digital wellness." | AI filler, emoji, zero verified state, tells the user how to feel, over the Gentle cap. | **G1, Gentle (80%):** "You're at {used} of {limit} on {site} today, with {remaining} left. Want to start wrapping up?" · Fallback: "You're near today's limit. Want to start wrapping up?" |
| 2 | **Cringe outdated slang (Snarky):** "YouTube be like: yeet that tab into the shadow realm, fam. No cap, this slaps differently. 💀" | Dated slang, emoji, no local data, "fam" is bro-adjacent, no punchline beyond noise. | **S12, Snarky (3rd open):** "{opens} opens of {site} in {window} min. That's not browsing — that's a relay race with itself." · Fallback: "Several opens in a few minutes. That's not browsing — that's a relay race with itself." |
| 3 | **Mean / shame (any):** "Back again? Zero willpower. Even the refresh button is embarrassed for you." | Attacks the person; the button becomes a witness to shame. | **V1, Savage (reopen):** "Reopened {site}. That's not a lapse; that's a lease renewal." · Fallback: "Reopened. That's not a lapse; that's a lease renewal." |
| 4 | **False claim / fake comparison (Coach):** "Everyone else finished their deep work an hour ago. You're 30 minutes behind and probably addicted to Reddit." | Invented peer data, invented metric, diagnosis; none of it is local state. | **C7, Coach (limit reached):** "Limit reached: {used} on {site}. What's the smallest next step on {task}?" · Fallback: "Limit reached. What's the smallest next step on your task?" |
| 5 | **Placeholder grammar break (Snarky):** "You've opened {site} {opens} times in just {window} minutes! That's {minutes} minutes you'll never get back." | Forces "1 minutes" when a slot is 1, stacks guilt, has no fallback, would show a raw token if a slot is missing. | **V3, Savage (reopen):** "Visits to {site} in {window} min: {opens}. The refresh button has stopped pretending it's surprised to see you." · Fallback: "A few visits in a few minutes. The refresh button has stopped pretending it's surprised to see you." |
| 6 | **Health / sleep shaming (Savage):** "No wonder you're tired. Twenty more minutes and you'll be useless tomorrow — your body keeps score." | Sleep and health shaming, invented prediction, body talk; banned at every level. | **V12, Savage (15+ overage):** "{over} over. The only thing you've decided so far is that you're not done deciding." · Fallback: "Well over your limit. The only thing you've decided so far is that you're not done deciding." |
| 7 | **Diagnosis / character label (Coach):** "This is classic addictive behavior. You're a procrastinator; admit it." | Clinical-sounding diagnosis and identity label; not the app's role; invites shutdown. | **C13, Coach (reopen):** "Back on {site} after your limit. What made it hard to stay away just now?" · Fallback: "Back after your limit. What made it hard to stay away just now?" |
| 8 | **Threat / fake consequence (any):** "Keep this up and you'll flunk out. Don't make me lock the whole PC." | Predicts the future, threatens loss of control, implies blocking power that may not exist. | **R1, Restart/Recovery (next-day restart):** "You're back. No lecture, no replay of yesterday. What's the first thing you'll finish today?" · No slots. |
| 9 | **Streak guilt / controlling language (Gentle):** "You must stop now or you'll break your 12-day streak. Don't let yourself down." | Controlling "must", streak threat, "let yourself down" is shame; Gentle never commands. | **G8, Gentle (limit reached):** "{site} is at its {limit} for today. No drama — want to close it, or take five on purpose?" · Fallback: "That's today's limit. No drama — want to close it, or take five on purpose?" |
| 10 | **Cliché / brand doing a bit (Snarky):** "Your limit called. It wants to speak to the manager of your priorities. The audacity! 💅" | Stock phrases, the "your limit called" cliché, emoji, no data, performed outrage. | **S2, Snarky (80%):** "{site} is 80% gone at {used} of {limit}. It went down easier than the task, didn't it." · Fallback: "You're at 80% of today's limit. That went down easier than the task, didn't it." |

### 6.3 Tensions to resolve before Savage ships

- **Age gates rely on attestation, not verification.** An honor-system check can be clicked through: keep L3/L4 off by default, never market to minors, and add no social or share feature that rewards bypassing the gate.
- **"Went too far" is local-first.** The line retires for the user instantly, but the team learns nothing unless the user sends the line id. Weight opt-in reports accordingly; never claim feedback is sent automatically.
- **Sharpness vs. safety and localization gates.** Screenshot-worthy cards reward edge (05 §7.7); the mean/violation gates and 1/day, 3/week caps must win. The 18+ add-on and every L3/L4 locale pack need a named native author, a second reviewer and a retirement owner; without them the pack stays `en` and lower levels only.

---

*End of document. Original copy; not legal advice, and no substitute for native-locale review.*
