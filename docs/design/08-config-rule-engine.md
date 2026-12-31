# 08 — Config, Rule Engine, State Machine & Persistence

**Status:** Implementation-ready design · 31 Dec 2026
**Depends on:** [00-synthesis](../research/00-synthesis.md) · [02 §4.2, §8.5–8.6, §10.3](../research/02-windows-detection-footprint.md) · [03 §2, §7.3](../research/03-security-privacy-antitamper.md) · [04 §4, §5](../research/04-behavioral-nudges.md) · [05 §5.2, §5.5–5.6](../research/05-product-ux-market.md)
**Scope:** v0.1 (nudge-only); schema reserves v0.2 blocking/strict and game catalog. Everything lives in `sot-core` (pure, no OS calls) except where marked platform.

---

## 1. Principles, non-goals and one source of truth

1. **Rules are data; the engine is fixed.** No scripts, expression languages, regex targets or pack code. Every behavior is reachable from TOML and explained by the same evaluator.
2. **One source of truth: `%APPDATA%\StillOnTask\config.toml`.** The Rust types (`serde` + `schemars`) *are* the schema; `config.schema.json` (JSON Schema 2020-12) is generated from them at build time. GUI edits, quick-add, presets, CLI mutations and rule packs all compile to that typed model and emit canonical TOML.
3. **Sane defaults, explicit overrides.** Only `id` and `targets` are required on a rule; an empty config is valid and tracks quietly at L0 for 7 days. Defaults cascade `[app] → profile → rule → step`.
4. **Deterministic, total, explainable.** Given `(config, state, observation, clock, signals)` the engine returns a Trace and Effects with no hidden inputs; every refusal carries a machine-readable reason code.
5. **Suppression before persuasion** (04 §5.4). Counting stops only where the user carved out scope (schedule, exempt window, allowlist); mercy mechanisms (snooze, passes) suppress *nudges* while usage stays truthful.
6. **Untrusted text in, plain text out.** Config and packs are strictly validated (`deny_unknown_fields`, caps); packs cannot touch `[app]`, other profiles' limits, safety gates or privacy flags; copy renders as plain text with fixed placeholders.

**Non-goals (v0.1):** blocking, typed unlock, strict tiers (fields reserved and rejected when enabled), multiple windows per rule, regex targets, cloud sync, AI parsing, per-rule retention, non-local time zones.

**Layered UX on one truth**

| Layer | Surface | Writes via | Reads |
|---|---|---|---|
| L0 defaults | tray, onboarding | first-run generator emits `config.toml` | compiled defaults |
| L1 presets / quick-add | onboarding, Rules tab | `ConfigStore::apply(Edit)` → canonical TOML | typed model |
| L2 builder | Rules tab, "View TOML" | same ops; cards show their TOML fragment | `Explain` + `CompiledRule` |
| L3 TOML + CLI | `config.toml`, `sot` | hand edit (watcher) or IPC to the running instance | same |
| L4 packs | Packs tab, files | validated import → new profile/pack only, after diff preview | pack schema |

**Single writer, canonical bytes, hot reload.** Only `ConfigStore` (in the tray process) writes `config.toml`: GUI/CLI actions mutate the typed `ConfigDoc` and emit canonical TOML (fixed key order, sorted map keys, normalized durations like `"1h30m"`); identical bytes are never rewritten. Hand-edited formatting survives until the first GUI write, which saves a timestamped backup first. Writes go temp file (same dir) → `sync_all` → `ReplaceFileW`; the watcher discards our own events by hash/generation, and readers retry up to 5×50 ms on sharing violations. `notify` + `notify-debouncer-full` (250 ms trailing debounce) watch `config.toml` and `packs/`. Each change runs `parse → validate → compile → seal`; success swaps `Arc<CompiledConfig>`, updates the DB projection and re-evaluates the current observation. Failure changes nothing: last good config stays live, diagnostics (`code`, `path`, `line:col`, `message`, `hint`) appear on tray badge, Rules tab and `sot config validate`. At startup an invalid user file falls back to `last-good.toml`, then defaults; `backups/` keeps the last 10 good configs.

---

## 2. Data model and schema

**Storage locations.** Config, packs, backups, `last-good.toml`, `config.schema.json` under `%APPDATA%\StillOnTask\`; database, `key.dpapi`, `key_mac.dpapi` under `%LOCALAPPDATA%\StillOnTask\data\` (03 §2.4). Runtime state (pauses, active passes, counters) never lives in TOML — only in the DB.

**Primitive types.** `Duration` = string of `d|h|m|s` groups (`"30m"`, `"1h30m"`); `HmTime` = `"HH:MM"` 24-hour local; `LocalDate` = `"YYYY-MM-DD"` local calendar date; ids match `^[a-z][a-z0-9_]{1,31}$` (rules: `^[a-z][a-z0-9_.-]{1,47}$`). All schedule times are **local wall clock, timezone-less**: schedules follow the PC when travelling, which is what users expect for "after 23:30".

### 2.1 Annotated schema (`config.toml`, schema = 1)

```toml
schema = 1                          # required; unsupported integer → refuse to load (keep last-good)
active_profile = "exam_season"      # default "default"; manual selection; date expiry falls back via extends

[app]                               # every key optional; defaults in table below
level = 1
ceiling = 2
adult = true
savage = false
baseline_days = 7
reentry_quiet_days = 3
reset_hour = 4
idle_threshold_sec = 60
passive_media = true
max_passive_continuous_sec = 10800
default_include_passive = true

[app.quiet_hours]
enabled = true
start = "22:30"
end = "07:00"                       # may cross midnight
max_level = 1                       # clamp inside quiet hours (0..2)

[app.startup]
autostart = true                    # reflected to HKCU Run on apply
start_minimized = true

[app.retention]
minute_days = 2
hour_days = 30
day_days = 90                       # hard cap 365
nudge_days = 30

[app.privacy]
track_intranet_hosts = false
notify_show_target_name = false
path_tokens = false                 # must be true before any path/content target validates
exclude = ["app:keepass"]           # never tracked, never persisted

[app.nudges]
global_max_per_day = 6
min_gap_sec = 480
gap_after_dismiss_sec = 300
double_cooldown_on_dismiss = true
max_cooldown_sec = 7200
snooze_count = 2
snooze_sec = 300
work_pass_sec = 900
work_pass_per_target_per_day = 1
work_pass_per_day = 2
emergency_pass_sec = 900
emergency_pass_per_day = 1
pause_roasts_hours = 24
escalate_on_reopen = false
breach_pass_sec = 300
overage_reset_away_sec = 600
tone_reset_away_sec = 1200
jitter = true

[app.guards]
meeting_guard = true
meeting_resume_delay_sec = 300
fullscreen_keep = true
defer_ttl_warn_sec = 300
defer_ttl_boundary_sec = 1800

[app.weekly_review]
enabled = true
day = "sun"
at = "18:00"

[app.safety]
extra_no_go_topics = []             # appended to built-in no-go list; built-ins cannot be removed

[groups.social]                     # named, acyclic, compile-time expansion
label = "Social"
targets = ["site:x.com", "site:twitter.com", "site:reddit.com", "site:instagram.com"]
[groups.video]
targets = ["site:youtube.com", "site:netflix.com", "site:twitch.tv"]

[profiles.default]
level = 1
ceiling = 2
[profiles.work]
extends = "default"
label = "Work hours"
allow = ["site:youtube.com"]         # purpose allowlist: exempt from all rules in this profile, still tracked
[profiles.deep_work]
extends = "work"
level = 2
[profiles.exam_season]
extends = "deep_work"
starts_on = "2027-05-10"
ends_on = "2027-06-20"              # after this local date the engine falls back down the extends chain
level = 2
ceiling = 3                         # needs app.adult = true
allow = []                          # replaces (does not merge) the inherited allowlist
pack = "deadpan_robot"

[[rules]]
id = "social_budget"
profile = "default"                 # default "default"; a rule id is unique file-wide (child replaces parent)
label = "Social 30 min/day"
enabled = true
priority = 0                        # -100..100, first sort key
exclusive = true                    # silences strictly lower-ranked rules matching the same observation
targets = ["group:social"]          # 1..32 shorthand refs and/or inline tables
except = ["site:reddit.com"]        # optional removals after expansion
level = 1                           # optional; default = effective profile level
ceiling = 2                         # optional; default = effective profile ceiling, never above it
late_night = false                  # opt-in sleep-target nudge inside quiet hours (always L1)
action = "nudge"                    # block|interstitial|typed_unlock reserved, rejected in v0.1
include_passive = true
[rules.schedule]                    # omit = always active
days = ["mon", "tue", "wed", "thu", "fri"]   # start-day filter; omit = all
between = ["09:00", "17:00"]        # end <= start crosses midnight
# from = "2027-01-05"; until = "2027-05-31"   # local dates, inclusive, filter window start dates
[[rules.exempt]]                    # zero or more windows where the rule is out of scope
days = ["mon", "tue", "wed", "thu", "fri"]
between = ["09:00", "17:00"]
[rules.limits]                      # at least one key; absent limits = track-only rule
daily = "30m"                       # "0s" = curfew; weekly/session/per_open optional
[rules.suppress]                    # optional overrides of [app.guards]/[app.nudges]
meeting_guard = true
fullscreen_keep = true
quiet_hours = "clamp"               # clamp|mute|ignore
snooze = true
work_pass = true
[[rules.ladder]]                    # omit = synthesized default ladder
trigger = "percent"
at = { percent = 80 }
channel = "toast"                   # tray|toast|card|fullscreen
cooldown = "20m"
once = "day"                        # day|cooldown|session
sound = false
[[rules.ladder]]
trigger = "limit"
limit_kind = "daily"
channel = "card"
snooze = true
[[rules.ladder]]
trigger = "reopen"
escalate = true                     # base+1, capped at ceiling, only when escalation conditions hold
channel = "card"

[nudge_packs.deadpan_robot]         # pack files live in %APPDATA%\StillOnTask\packs\
enabled = true
levels = [1, 2]                     # levels this pack supplies; others use built-ins
no_go_topics = ["sleep"]            # additive to [app.safety]
profanity = "off"                   # off|bleep|explicit (explicit requires adult = true, applies only at L4)
```

### 2.2 Field tables

**Top level and `[app]`**

| Field | Type | Default | Constraints / notes |
|---|---|---|---|
| `schema` / `active_profile` | int / id | required / `"default"` | `schema` must equal 1; profile must exist; out-of-window → fallback |
| `app.level` / `app.ceiling` / `adult` / `savage` | int, int, bool, bool | `1`, `= level`, `false`, `false` | 0–4, ceiling ≥ level; 3–4 need `adult`, 4 needs `savage` (validated *and* enforced at runtime) |
| `app.baseline_days` / `reentry_quiet_days` | int | `7` / `3` | 0–30 / 0–14; base forced to 0, no nudges |
| `app.reset_hour` / `idle_threshold_sec` | int | `4` / `60` | 0–23 / 30–900 |
| `app.passive_media` / `max_passive_continuous_sec` / `default_include_passive` | bool, int, bool | `true`, `10800`, `true` | 600–14400 s cap (02 §4.2) |
| `app.quiet_hours.enabled` / `start` / `end` / `max_level` | bool, HmTime, HmTime, int | `true`, 22:30, 07:00, `1` | start ≠ end, may cross midnight; max_level 0–2 |
| `app.startup.autostart` / `start_minimized` | bool | `true` / `true` | autostart writes HKCU Run (visible in Task Manager) |
| `app.retention.minute_days` / `hour_days` / `day_days` / `nudge_days` | int | `2` / `30` / `90` / `30` | 1–14, 7–180, 7–365 (hard cap), 7–90 |
| `app.privacy.track_intranet_hosts` / `notify_show_target_name` / `path_tokens` | bool | `false` | `path_tokens` gates `path`/`content` targets |
| `app.privacy.exclude` | [TargetRef] | `[]` | ≤100; dropped before storage |
| `app.nudges.global_max_per_day` / `min_gap_sec` / `gap_after_dismiss_sec` | int | `6` / `480` / `300` | 1–20, 60–3600, 0–1800 |
| `app.nudges.double_cooldown_on_dismiss` / `max_cooldown_sec` / `jitter` | bool, int, bool | `true`, `7200`, `true` | 600–14400; jitter 60–120 s on scheduled non-boundary nudges |
| `app.nudges.snooze_count` / `snooze_sec` | int | `2` / `300` | 0–5 / 60–900 |
| `app.nudges.work_pass_sec` / `work_pass_per_target_per_day` / `work_pass_per_day` | int | `900` / `1` / `2` | 300–3600, 0–5, 0–10 |
| `app.nudges.emergency_pass_sec` / `emergency_pass_per_day` | int | `900` / `1` | 300–3600, 0–3 |
| `app.nudges.pause_roasts_hours` / `breach_pass_sec` | int | `24` / `300` | 1–168; 60–1800 ("Open for 5 min" on `breach`) |
| `app.nudges.escalate_on_reopen` | bool | `false` | opt-in "sharper tone when I keep reopening" |
| `app.nudges.overage_reset_away_sec` / `tone_reset_away_sec` | int | `600` / `1200` | reset overage clock / run level after away |
| `app.guards.meeting_guard` / `meeting_resume_delay_sec` / `fullscreen_keep` | bool, int, bool | `true`, `300`, `true` | 0–900; defer during meetings, `QUNS_BUSY`, D3D fullscreen |
| `app.guards.defer_ttl_warn_sec` / `defer_ttl_boundary_sec` | int | `300` / `1800` | 60–900 / 300–7200 |
| `app.weekly_review.enabled` / `day` / `at` | bool, weekday, HmTime | `true`, `"sun"`, `"18:00"` | non-modal card |
| `app.safety.extra_no_go_topics` | [string] | `[]` | ≤16 items, 1–64 plain chars, unique, additive only |

**Groups, profiles, nudge packs**

| Field | Type | Default | Constraints |
|---|---|---|---|
| `groups.<id>.label` / `.targets` | string / [ref] | id / required | 1–64 refs (atomic or `group:`); cycles, depth >4, wildcards → error |
| `profiles.<id>.extends` | profile id | none | must exist; depth ≤8; `default` always exists implicitly |
| `profiles.<id>.starts_on` / `.ends_on` | date | none | inclusive, ordered; outside window → fall back to parent |
| `profiles.<id>.level` / `.ceiling` | int | inherited | ceiling ≥ level; gates as `[app]` |
| `profiles.<id>.quiet_hours` / `.allow` / `.pack` | table / [ref] / pack id | inherited / inherited / none | specified profile fields **replace** parent values (no deep merge); `allow` ≤100 |
| `nudge_packs.<id>.enabled` / `.levels` / `.no_go_topics` / `.profanity` | bool / [int] / [string] / enum | `true` / manifest / `[]` / `off` | levels 1–4; `explicit` needs `adult` and applies only at L4 |

**Rules**

| Field | Type | Default | Constraints |
|---|---|---|---|
| `id` / `profile` / `label` | string | required / `"default"` / id | id unique file-wide (child profile replaces parent rule wholly); label ≤80 plain text |
| `enabled` / `priority` / `exclusive` | bool, int, bool | `true`, `0`, `true` | priority −100..100 |
| `targets` / `except` | [TargetRef] | required / `[]` | 1–32 / ≤32; ≥1 atomic matcher after expansion/removal |
| `schedule` / `exempt` | table / [schedule] | always / `[]` | keys `days`, `between`, `from`, `until` (≥1); ≤8 exempt entries |
| `limits.daily` / `.weekly` / `.session` / `.per_open` | Duration | track-only if absent | daily 0–24h (0 only alone), weekly 1s–7d, session 1m–24h, per_open 1m–12h |
| `level` / `ceiling` | int | profile | base ≤ ceiling ≤ profile ceiling; 3–4 gated |
| `late_night` / `include_passive` | bool | `false` / app default | sleep-target L1 trigger inside quiet hours |
| `action` / `strict` | enum / bool | `nudge` / `false` | non-nudge actions and `strict = true` → `E_FEATURE_RESERVED` in v0.1 |
| `ladder` | [step] | synthesized | ≤16 steps; omit → default ladder (§2.2) |
| `suppress` | table | inherited | `meeting_guard`, `fullscreen_keep`, `quiet_hours` (`clamp|mute|ignore`), `snooze`, `work_pass` |

**Ladder steps**

| Field | Type | Default | Constraints |
|---|---|---|---|
| `trigger` | enum | required | `percent`, `remaining`, `limit`, `overage`, `reopen`, `opens`, `breach`, `late_night`, `next_day_restart` |
| `at` | table | per trigger | `percent` 1–99 (needs daily limit); `remaining` 1m–4h (daily ≥ 20m); `overage` 1m–4h; `opens` 2–10 + `within` 1m–60m; otherwise forbidden |
| `limit_kind` | enum | auto | `limit` only: `daily|weekly|session|per_open`; default first present in that order |
| `level` / `escalate` | int / bool | base / `false` | level is a floor when `run_level` is higher; `escalate` (`reopen`/`overage`) allows +1 up to ceiling |
| `channel` | enum | by trigger | toast for percent/remaining/opens/late_night/restart; card for limit/overage/reopen/breach; level 0 → tray; limit boundary floor = card |
| `cooldown` | Duration | 20m/30m/45m/90m by level | 1m–24h |
| `once` | enum | by trigger | `day`: percent, remaining, limit (daily/weekly), restart; `session`: limit (session/per_open); `cooldown`: opens, overage, reopen, breach, late_night |
| `snooze` / `sound` | bool | `true` for limit/overage/reopen/breach / `false` | sound never during quiet hours or fullscreen deferral |

**Target refs.** Shorthand strings compile to atomic canonical keys:

| Kind | Shorthand | Canonical key | Specificity | Inline table form |
|---|---|---|---|---|
| content | `content:youtube.com:shorts` | same | 50 | `{ kind = "content", domain = "youtube.com", token = "shorts" }` |
| path | `path:youtube.com/shorts` | same | 40 | `{ kind = "path", domain = "youtube.com", prefix = "/shorts" }` |
| game (v0.2) | `game:steam:730` | same | 35 | `{ kind = "game", game_id = "steam:730", exe = "cs2" }` |
| site | `site:x.com` | same | 30 | `{ kind = "site", domains = ["x.com", "twitter.com"] }` (one ref, several matchers) |
| group | `group:social` | — | 20 | — |
| app | `app:discord` | same (lowercase exe stem) | 10 | `{ kind = "app", exe = "discord", signer = "Discord Inc" }` |
| wildcard | `app:*` | — | 0 | — |

`path`/`content` require `app.privacy.path_tokens = true`. The companion receives only the list of configured prefixes/tokens at connect and reports the *matched* token, never a raw path (03 §2.1). `app:*` matches any foreground app not matched by a more specific pattern; unknown/unidentifiable foreground resolves to `unknown:browser` or `app:unknown`. **Rule pack / nudge pack schemas** are separate files (`pack = "rules"` / `pack = "nudge"`, `pack_version = 1`, caps 256 KiB, ≤500 lines, ≤280 chars/line, allowlisted placeholders `{target} {app} {site} {used} {limit} {remaining} {over} {opens} {window} {minutes} {time} {profile} {task}`; unknown keys rejected; packs can never carry `[app]`, `[profiles.*]` settings or another pack's limits).

**Default ladder synthesis** (when `ladder` omitted). If `limits.daily == "0s"`: `breach` (base, card, cooldown 20m) + `reopen` (base, card, escalate per global flag). Otherwise, per configured limit kind a `limit` step (base, card, `once` as above, snooze), plus `percent 80` (toast), `remaining 5m` (toast), `overage 15m` (card, escalate per global flag, cooldown 30m), `reopen` (card, escalate per global flag), `opens 3/10m` (toast, level ≤2 check-in), `next_day_restart` (L1, toast), and — only if `late_night = true` — `late_night` (L1, toast). Percent and remaining appear only when a daily limit ≥ 20 min exists.

**Validation caps** (whole config): ≤1 MiB, ≤300 rules, ≤64 groups, ≤32 profiles, ≤64 distinct atomic targets referenced, ≤32 nudge packs installed; the DB tracks at most 512 distinct target keys. Diagnostics use codes such as `E_TOML_SYNTAX`, `E_UNKNOWN_FIELD`, `E_RANGE`, `E_REF`, `E_CYCLE`, `E_SCHEDULE`, `E_ADULT_REQUIRED`, `E_CEILING`, `E_PATH_TOKENS_DISABLED`, `E_FEATURE_RESERVED`, `E_DUPLICATE_ID`, with JSON-pointer path, line:col and hint.

---

## 3. Matching, accounting and precedence

**Observation.** Each resolved foreground sample yields `Observation { primary, host_app, ancestors, mode, ... }`. `primary` is the most specific identity: `content`/`path` token > `site` > `game` (v0.2) > `app`. When the companion observation is fresh (≤1.5 s or tab-change event) the primary is the site/path/content target and `host_app` is the browser app; when it is stale the primary is the browser app itself (`host_app = 0`). Every second is stored **once**, under its primary target with `host_app_id` set for browser-hosted targets — this is what prevents browser-app/site double counting.

**Rule predicate.** Expand `targets` (groups recursively, minus `except`) into a set `S(R)` of atomic matchers. An observation matches rule `R` iff `S(R) ∩ (ancestors ∪ {primary}) ≠ ∅` or `host_app ∈ S(R)`. The matched specificity is the highest tier among matched matchers. Consequences: a `site:youtube.com` rule counts Shorts (`content:youtube.com:shorts`) because the site is an ancestor; a `content:…:shorts` rule counts only Shorts; an `app:chrome` rule counts every site/path/content second hosted by Chrome plus browser-unknown time, and a rule listing both counts each second once.

**Scope vs. suppression matrix.**

| Mechanism | Stops counting toward rule limits? | Stops nudges? | Notes |
|---|---|---|---|
| Rule `schedule` / `exempt` window | yes (rule out of scope) | yes | budgets are window-scoped |
| Profile `allow` (purpose allowlist) | yes | yes | still tracked; dashboard labels "allowed" |
| `except` | removal from `S(R)` | via not matching | compile-time |
| Pause all (`sot pause`), vacation, sick day | yes | yes | raw tracking continues |
| Baseline days, quiet hours | no | baseline: yes; quiet: clamp level | level computed per candidate |
| Snooze, work pass, emergency pass, breach open-pass | **no** | yes (scoped) | usage stays truthful |
| Stop for today, pause roasts | no | stop: all until reset day; roasts: clamp ≤ L1 for 24 h | |

**Ranking.** Every rule-derived candidate is keyed by `(priority, matched_tier, trigger_rank, rule_id)` descending, with `trigger_rank`: `limit 100 > breach 95 > overage 80 > reopen 70 > late_night 60 > opens 50 > next_day_restart 40 > remaining 30 > percent 20`. Priority is the explicit escape hatch; at default 0 specificity decides. **Exclusivity:** a candidate from rule `r` is dropped for the current observation if some rule `r'` is active and matches the observation, has nudging content, `r'.exclusive = true`, and `(r'.priority, r'.tier) > (r.priority, r.tier)` strictly. Equal `(priority, tier)` rules both own the moment (tie broken by id for ordering; second one fires after the global gap if still due) and trigger a conflict diagnostic. `exclusive = false` on `r'` means "do not silence less specific rules". Accounting is never exclusive: one second increments every in-scope matching rule once. Multiple due candidates produce one nudge at a time; losers remain due and re-rank next tick.

**Deterministic matching algorithm**

```text
fn candidates(obs, now, cfg, state) -> Vec<Candidate>:
  out = []
  d = reset_day(now.local, cfg.reset_hour)
  for r in cfg.index.by_impression(obs):            # inverted index over atomic matchers
      m = r.match(obs)                               # Option<{tier, matcher}>; highest tier wins
      if m is None or !r.enabled: continue
      if !in_scope(r, now.local, d): continue        # schedule ∧ dates ∧ ¬exempt ∧ ¬allow ∧ ¬paused ∧ ¬vacation
      if r.nudges and state.is_paused_for(r): continue
      for step in r.ladder:
          if due(r, step, state.usage[r,d], state.rule_state[r,d], obs, now):
              out.push(Candidate{r, step, tier: m.tier, rank: (r.priority, m.tier, TRIGGER_RANK[step.trigger], r.id)})
  out.sort_desc_by(|c| c.rank)
  return out

fn owners(cands, obs, cfg, state):                   # exclusivity
  owners = cfg.rules_active_and_matching(obs, state) # in scope, has nudges, matches obs — due or not
  return cands.filter(|c| !exists o in owners:
      o.rule.exclusive && o.rule.id != c.rule.id &&
      (o.rule.priority, o.tier) > (c.rule.priority, c.tier))   # strictly higher owns the moment
  # then sort by (priority, tier, trigger_rank, rule_id) descending
```

Validation emits `W_SHADOWED` when an active-capable rule can never own any observation (fully covered by a strictly higher-ranked exclusive rule with the same or broader matcher) and `W_TIE` for overlapping equal-rank nudging rules.

**Worked examples**

*1. "YouTube counts as Entertainment except weekdays 9–5 when only Shorts count."* Entertainment runs 60 min/day, exempt Mon–Fri 09:00–17:00; Shorts (content target) runs 20 min/day Mon–Fri 09:00–17:00.

```toml
[[rules]]
id = "youtube_entertainment"
targets = ["site:youtube.com"]
limits = { daily = "60m" }
exempt = [{ days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }]

[[rules]]
id = "shorts_study_hours"
label = "Shorts, study hours"
targets = [{ kind = "content", domain = "youtube.com", token = "shorts" }]
schedule = { days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }
limits = { daily = "20m" }
level = 2
```

Tue 10:00, Shorts: Shorts rule is in scope (tier 50), Entertainment is exempt → only `shorts_study_hours` counts, 20 min budget. Tue 10:00, long-form: nothing in scope → tracked only. Tue 18:00, Shorts or long-form: only Entertainment is in scope → 60 min daily budget. If a user instead wants Shorts excluded from Entertainment *only while the Shorts rule is active*, give Entertainment no exempt window; exclusivity then stops Entertainment from nudging on Shorts observations (Shorts is tier 50 vs 30) while Shorts seconds still count toward both budgets.

*2. "No Steam after 23:30."* Curfew = zero daily budget + `breach` step.

```toml
[[rules]]
id = "no_steam_late"
targets = ["game:steam:730", "game:steam:570", "app:steam"]  # game ids are v0.2; app:steam works in v0.1
schedule = { between = ["23:30", "06:30"] }
limits = { daily = "0s" }
ladder = [
  { trigger = "breach", channel = "card", cooldown = "30m", snooze = true },
  { trigger = "reopen", channel = "card", cooldown = "30m" },
]
```

`between 23:30–06:30` with no `days` runs every night; the first second in scope makes remaining 0, `breach` fires (level = base), then further opens hit `reopen`. With `days = ["fri"]` it would run Friday 23:30 → Saturday 06:30 only (day filter applies to the window's start date). The 04:00 reset splits a night into two day keys; with a zero budget nothing changes, and with a non-zero budget the after-midnight portion lands on the new day — documented and visible in `sot why`.

*3. "Social 30 min/day, work hours exempt."* Either a rule-level exempt window (schedule-driven) or a purpose profile: `[profiles.work] extends="default"; allow=["group:social"]` switched with `sot profile work`. The exempt version is:

```toml
[[rules]]
id = "social_30"
targets = ["group:social"]          # expands to x.com, twitter.com, reddit.com, instagram.com (tier 20)
limits = { daily = "30m" }
exempt = [{ days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }]
```

Mon 11:00 social time is out of scope: not counted, not nudged, still in dashboard totals. Mon 17:00: the budget starts at 0/30 min and the 80% warning fires at 24 min. A site-specific rule `x_exam` on `site:x.com` (tier 30, priority 0) outranks the group rule (tier 20) for x.com observations and silences the group rule there, while reddit.com is still governed by `social_30`.

---

## 4. Runtime state machine

**Accounting.** 02 §10.3's segment loop feeds the engine: `mode ∈ {ACTIVE, PASSIVE, NONE}` from session/QUNS, idle and passive-media evidence; one segment open at a time keyed by `(primary, host_app, mode)`; whole seconds only; flush on switch, idle crossing (backdated to `last_input_at`), lock, suspend, 30 s cadence, shutdown; catch-up clamp 2 s. Each flushed second is split at local hour and reset-day boundaries and added to `usage_minute`, `usage_hour`, `usage_day` and each in-scope rule's `rule_usage` counter. `session` limit = usage since the rule last left scope of observation for ≥ `overage_reset_away_sec` (10 min); `per_open` resets on any switch away; `daily`/`weekly` are reset-day keyed.

**Events that trigger evaluation** (besides every accounted second): threshold/limit crossing, open (confirmed after 2 s dwell to defeat alt-tab churn — counts toward opens/reopen/breach/restart), schedule entry/exit, day reset, pass/snooze expiry, unlock/resume, config reload (re-run with `fired_mask` cleared only for rules whose ladder hash changed; steps already below current usage do not re-fire except `limit` if still ≥ 100%), and deferred retry.

**Escalation and recovery** (04 §4.6). `run_level` starts at effective base; +1 once per qualifying event (bounded by ceiling, 4, adult gates) only when a due step has `escalate = true` and either the target is re-entered within 15 min of leaving/snooze expiry after the limit was hit, or the session's over-limit run reaches the `overage` threshold. Reset `run_level` to base after `tone_reset_away_sec` (20 min) continuously away, after "Back to it", and at day reset. Day reset sets `prev_day_over_limit` and `next_day_restart_pending` for rules whose daily limit was exceeded so the first open triggers the L1 restart step. Level clamps applied in order: baseline/re-entry → 0, stop-for-today day → 1, pause roasts → 1, late-night/next-day-restart → 1, opens check-in → ≤ 2, quiet hours → `quiet_hours.max_level` (default 1), ceiling, 4.

**State diagram** — per `(rule, reset-day)`; cooldown, deferral and suppression are orthogonal delivery gates.

```mermaid
stateDiagram-v2
    [*] --> Dormant
    Dormant --> InScope: enters scope (schedule, dates, profile, not exempt/allow)
    InScope --> InScope: usage += 1s · warn steps (percent, remaining, opens)
    InScope --> OverLimit: limit crossed (daily, weekly, session, per_open)
    InScope --> OnPass: work / emergency pass granted
    OverLimit --> Snoozed: "5 more minutes" (≤ snooze_count/day)
    Snoozed --> OverLimit: snooze_until passes, target still observed
    OverLimit --> OnPass: work / emergency / breach pass
    OnPass --> OverLimit: pass expires, budget still exceeded
    OverLimit --> Escalated: reopen ≤15 min or overage step · escalate on · run_level < ceiling
    Escalated --> Escalated: another qualifying reopen/overage (+1 up to ceiling)
    Escalated --> OverLimit: "Back to it" (run_level = base)
    OverLimit --> OverLimit: 20 min away (run_level = base, budget kept)
    Escalated --> OverLimit: 20 min away (run_level = base, budget kept)
    Snoozed --> OverLimit: 20 min away
    InScope --> Dormant: window ends, profile switch, pause, vacation
    OverLimit --> Dormant: day reset (pending restart if over limit)
    Snoozed --> Dormant: day reset
    OnPass --> Dormant: day reset
    Dormant --> [*]: day closed and pruned
```

**1 Hz tick (pseudocode)**

```text
fn tick(now: LocalTime, utc: i64, mono: Mono, sig: Signals, cfg: &CompiledConfig, st: &mut State) -> Vec<Effect> {
    let dt = clamp(mono - st.last_mono, 0, 2s); st.last_mono = mono;
    let day = reset_day(now, cfg.app.reset_hour);

    // wall-clock jumps: use mono for durations; never replay skipped windows
    if abs(utc - (st.last_utc + dt)) > 5s { log_integrity(if jumped_back { ClockRollback } else { ClockJump }); st.reanchor(utc, mono); }
    if day != st.day { rollover(st, day, now, utc); }             // finalize prev day, pending restart, prune, reset passes/snoozes

    let sess_ok = sig.unlocked && !sig.suspended && sig.quns_present;
    let obs = resolve_observation(sig, cfg);                      // primary, host_app, ancestors, excluded?
    let mode = if !sess_ok { None }
               else if sig.idle_ms < cfg.idle_threshold_sec * 1000 { Active }
               else if passive_valid(sig, cfg, mono) { Passive } else { None };

    // 1. segment bookkeeping (close at last_input_at when going idle, per 02 §10.3)
    if let Some(seg) = st.seg {
        let keep = mode != None && obs.key() == seg.key;
        if !keep { let cut = if mode == None && sig.was_active { mono - sig.idle_ms.min(seg.pending_or(dt)) } else { mono };
                   account(seg, cut, &mut st); st.seg = None; }
    }
    if mode != None && st.seg.is_none() && !obs.excluded {
        st.seg = Some(open_segment(obs, mode, mono, utc, day));
        st.pending_opens.push(ObsOpen{obs, confirm_at: mono + 2s}); // dwell confirms open/reopen/breach/restart
    }

    // 2. account elapsed seconds, split at hour and reset-day boundaries
    if let Some(seg) = st.seg {
        for (sec_day, sec_local, n) in take_seconds(seg, dt, cfg.app.reset_hour) {
            upsert_usage_dirty(seg.obs, sec_day, sec_local, n, seg.mode);   // minute/hour/day, primary target + host
            for r in cfg.rules_matching(seg.obs) {
                if !in_scope(r, sec_local, sec_day, st) { continue; }
                let (before, after) = st.add_rule_usage(r, sec_day, n);      // rule_usage row, +n
                st.cands.extend(threshold_steps(r, before, after, seg.obs, now, st));
            }
        }
    }

    // 3. event-driven candidates
    for e in st.events.drain(now, mono) {                        // confirmed opens, schedule edges, snooze/pass expiry, reload, retry
        st.cands.extend(event_candidates(e, obs, cfg, st, now));
    }

    // 4. rank → exclusivity → delivery gates → at most one nudge
    let mut effects = Vec::new();
    for c in order_and_filter(st.cands.drain(..), obs, cfg, st) {
        match gate(c, cfg, st, now, mono) {
            Suppress(code)          => st.trace_only(c, code),                  // ring buffer for "why no nudge?"
            Defer(code, retry_at)   => { st.defer(c, retry_at, ttl(c)); effects.push(RecordDeferred(c, code)); }
            Show { level, channel } => { effects.push(ShowNudge(c, render_copy(c, level))); st.on_shown(c, level, channel, now); break; }
        }
    }

    // 5. batched commit: every 30 s, on any state change, or on close/lock/suspend
    if st.dirty && (mono >= st.next_flush || effects.iter().any(is_stateful)) { db.commit(st, cfg, utc); st.next_flush = mono + 30s; }
    effects
}
```

**Delivery gates** (first failure wins; every code is explainable): `paused_all` → `stop_for_today` → `vacation` → `not_in_scope` → `emergency_pass` → `work_pass` / `breach_pass` → `quiet_hours` clamp/mute → `adult_gate` → level caps (L4 ≤1/day and ≤3/week, L3 ≤2/day, L2 ≤3/day, L1 ≤4/day per rule; global ≤6/day; tray-only L0 updates excluded) → `meeting_guard` (defer to resume + 5 min) → `fullscreen_keep` / game (defer to safe break) → `locked`/`suspended` (defer) → `deferred_expired` (TTL: warnings 5 min, boundary 30 min; boundary re-checks that the rule is still in scope) → `cooldown` (per step; doubled on a dismissal without action, capped at 2 h; snooze expiry sets cooldown from snooze end) → `min_gap` (8 min between non-boundary nudges; boundary exempt) → `gap_after_dismiss` (5 min) → `recent_nudge` (remaining step skipped if any rule nudged < 15 min ago) → `one_at_a_time` (a lower-ranked candidate while a card/overlay is visible; boundary may replace) → `jitter` (scheduled non-boundary triggers shifted 60–120 s) → channel floor (limit boundary promoted to at least `card`; level 0 forced to `tray`).

**Trigger → delivery interface**

```rust
pub struct TriggerEvent {
    pub rule_id: RuleId, pub step_idx: u8, pub target_id: TargetId,
    pub trigger: Trigger, pub limit_kind: Option<LimitKind>,
    pub desired_level: u8, pub channel: Channel, pub boundary: bool,
    pub rank: (i16, u8, u8),           // priority, tier, trigger_rank
    pub usage_sec: u32, pub limit_sec: Option<u32>,
    pub dedupe: DedupeKey,             // (rule_id, step_idx, day, target_id)
    pub expires_at: Option<i64>, pub ideal_at: i64,
}
pub enum Verdict { Shown { nudge_id: i64, line: RenderedLine }, Deferred { reason: DeferReason, retry_at: i64 },
                   Suppressed { code: ReasonCode, until: Option<i64> }, Expired }
```

Delivery is a pure `fn decide(events, ctx) -> Vec<Verdict>`; the platform layer only renders `Shown` verdicts (toast/card/fullscreen/tray), returns action callbacks (`Back to it` = drop run level and dismiss; `5 more minutes` = snooze if budget; `Done for today` = stop-for-today; `This was a meeting` = mark `corrected_meeting` and start resume delay), and writes outcomes back.

**Persistence, crash and clock recovery.** State changes commit in the same transaction as the `nudges` row they cause. Crash loses ≤30 s of usage (acceptable; not billing) and never double-fires a once-per-day step because `fired_mask`, cooldown rows and nudge audit commit atomically. Startup: load config (last-good fallback) → open DB → recompute today from `rule_usage`/`rule_state` → open a fresh segment and treat the first confirmed open as an open event. Time: intervals from `Instant`/`QueryPerformanceCounter`; wall clock (UTC) only for day keys, schedules, cooldowns and audit. DST fall-back merges the repeated local hour into the same bucket (bounds raised to 120/7200/90000 s); spring-forward skips an hour; limits use elapsed seconds so they are unaffected. Backward jumps are logged and cannot extend cooldowns beyond `max_cooldown_sec`; forward jumps crossing `reset_hour` roll the day once without catch-up nudges.

---

## 5. SQLite schema (SQLCipher)

Reconciliation of 02 §8.5 and 03 §2.7: `time_buckets` becomes three write-through rollups (`usage_minute/hour/day`) with `host_app_id` and separate active/passive seconds; `rules` and 03's `limits` become a read-only **projection** of compiled config (config stays authoritative); `targets` gains `path`/`content`/`unknown` kinds, hierarchy via `parent_id`; `rule_state` is keyed by text rule id and day and extended; `nudges` is the audit; `commitments` and `integrity_events` are kept from 03; `settings` becomes the sealed policy snapshot (`canonical` + HMAC, 03 §2.5); new tables `app_state`, `rule_usage`, `step_cooldowns`, `passes`, `reason_events`.

```sql
PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;
PRAGMA temp_store=MEMORY; PRAGMA auto_vacuum=INCREMENTAL;

CREATE TABLE meta (key TEXT PRIMARY KEY, value BLOB NOT NULL) WITHOUT ROWID; -- schema_version, created_at, last_prune_day

CREATE TABLE settings (                 -- sealed policy snapshot (HMAC-SHA256, key_mac wrapped by DPAPI)
  key TEXT PRIMARY KEY, canonical BLOB NOT NULL, hmac BLOB NOT NULL, updated_at INTEGER NOT NULL
) WITHOUT ROWID;

CREATE TABLE app_state (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at INTEGER NOT NULL) WITHOUT ROWID;
-- pause_all_until, roasts_paused_until, stop_day, vacation_until, sick_until, quiet_reentry_until,
-- baseline_start_day, nudges_today, nudges_today_day, last_nudge_at, visible_nudge_id, deferred_json

CREATE TABLE targets (
  id INTEGER PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('app','site','path','content','game','unknown')),
  target_key TEXT NOT NULL UNIQUE,      -- 'site:youtube.com', 'path:youtube.com/shorts', 'app:chrome'
  display_name TEXT NOT NULL,           -- 'youtube.com', 'Chrome'; never a URL, title or path
  parent_id INTEGER REFERENCES targets(id) ON DELETE SET NULL,  -- content/path -> site; site -> NULL
  first_seen_utc INTEGER NOT NULL, last_seen_utc INTEGER NOT NULL
);
CREATE INDEX targets_kind ON targets(kind);

CREATE TABLE usage_minute (
  day TEXT NOT NULL, minute INTEGER NOT NULL CHECK (minute BETWEEN 0 AND 1439),
  target_id INTEGER NOT NULL REFERENCES targets(id),
  host_app_id INTEGER NOT NULL DEFAULT 0,                      -- browser app for site/path/content, else 0
  active_sec INTEGER NOT NULL DEFAULT 0 CHECK (active_sec BETWEEN 0 AND 120),   -- 120: DST fall-back merge
  passive_sec INTEGER NOT NULL DEFAULT 0 CHECK (passive_sec BETWEEN 0 AND 120),
  PRIMARY KEY (day, minute, target_id, host_app_id)
) WITHOUT ROWID;

CREATE TABLE usage_hour (
  day TEXT NOT NULL, hour INTEGER NOT NULL CHECK (hour BETWEEN 0 AND 23),
  target_id INTEGER NOT NULL REFERENCES targets(id), host_app_id INTEGER NOT NULL DEFAULT 0,
  active_sec INTEGER NOT NULL DEFAULT 0 CHECK (active_sec BETWEEN 0 AND 7200),
  passive_sec INTEGER NOT NULL DEFAULT 0 CHECK (passive_sec BETWEEN 0 AND 7200),
  PRIMARY KEY (day, hour, target_id, host_app_id)
) WITHOUT ROWID;
CREATE INDEX usage_hour_target ON usage_hour(target_id, day);

CREATE TABLE usage_day (
  day TEXT NOT NULL, target_id INTEGER NOT NULL REFERENCES targets(id), host_app_id INTEGER NOT NULL DEFAULT 0,
  active_sec INTEGER NOT NULL DEFAULT 0 CHECK (active_sec BETWEEN 0 AND 90000),   -- 90000: 25-hour DST day
  passive_sec INTEGER NOT NULL DEFAULT 0 CHECK (passive_sec BETWEEN 0 AND 90000),
  PRIMARY KEY (day, target_id, host_app_id)
) WITHOUT ROWID;
CREATE INDEX usage_day_target ON usage_day(target_id, day);

CREATE TABLE rules (                    -- projection of compiled config; safe to rebuild at any time
  id TEXT PRIMARY KEY, profile TEXT NOT NULL, priority INTEGER NOT NULL, enabled INTEGER NOT NULL,
  daily_limit_sec INTEGER, weekly_limit_sec INTEGER, summary TEXT NOT NULL,   -- plain-language card text
  compiled_json TEXT NOT NULL, spec_hash BLOB NOT NULL, active INTEGER NOT NULL, synced_at INTEGER NOT NULL
) WITHOUT ROWID;

CREATE TABLE rule_usage (               -- authoritative rule-scoped seconds per reset-day (window-exact)
  rule_id TEXT NOT NULL, day TEXT NOT NULL,
  usage_sec INTEGER NOT NULL DEFAULT 0 CHECK (usage_sec BETWEEN 0 AND 604800),
  updated_at INTEGER NOT NULL, PRIMARY KEY (rule_id, day)
) WITHOUT ROWID;

CREATE TABLE rule_state (
  rule_id TEXT NOT NULL, day TEXT NOT NULL, profile TEXT NOT NULL,
  fired_mask INTEGER NOT NULL DEFAULT 0,          -- bit i = once-per-day ladder step i fired today (<= 62 steps)
  run_level INTEGER NOT NULL,                     -- current tone, base..ceiling
  last_nudge_at INTEGER, last_nudge_level INTEGER, last_nudge_target_id INTEGER,
  last_trigger TEXT, last_outcome TEXT,
  limit_hit_at INTEGER, overage_run_sec INTEGER NOT NULL DEFAULT 0, over_limit INTEGER NOT NULL DEFAULT 0,
  away_since INTEGER, last_seen_at INTEGER,
  prev_day_over_limit INTEGER NOT NULL DEFAULT 0, next_day_restart_pending INTEGER NOT NULL DEFAULT 0,
  snooze_until INTEGER, snooze_count INTEGER NOT NULL DEFAULT 0, breach_pass_until INTEGER,
  updated_at INTEGER NOT NULL, PRIMARY KEY (rule_id, day)
) WITHOUT ROWID;
CREATE INDEX rule_state_day ON rule_state(day);

CREATE TABLE step_cooldowns (
  rule_id TEXT NOT NULL, day TEXT NOT NULL, step_idx INTEGER NOT NULL, trigger TEXT NOT NULL,
  fires INTEGER NOT NULL DEFAULT 0, last_at INTEGER, cooldown_until INTEGER, dismiss_streak INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (rule_id, day, step_idx)
) WITHOUT ROWID;

CREATE TABLE passes (                   -- work pass per target-day; emergency pass with target_id = 0
  day TEXT NOT NULL, kind TEXT NOT NULL CHECK (kind IN ('work','emergency')),
  target_id INTEGER NOT NULL, used INTEGER NOT NULL DEFAULT 1, until INTEGER NOT NULL, reason TEXT,
  PRIMARY KEY (day, kind, target_id)
) WITHOUT ROWID;

CREATE TABLE nudges (                   -- local audit, bounded retention
  id INTEGER PRIMARY KEY, ts_utc INTEGER NOT NULL, day TEXT NOT NULL, profile TEXT NOT NULL,
  rule_id TEXT, target_id INTEGER, trigger TEXT NOT NULL, step_idx INTEGER,
  level INTEGER NOT NULL CHECK (level BETWEEN 0 AND 4),
  channel TEXT NOT NULL CHECK (channel IN ('tray','toast','card','fullscreen')),
  reason TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('shown','deferred','expired','dismissed','acted','snoozed','done_today','pass','superseded')),
  outcome_ts INTEGER,
  defer_reason TEXT CHECK (defer_reason IN ('meeting','fullscreen','locked','expired')),
  corrected_meeting INTEGER NOT NULL DEFAULT 0, pack_id TEXT, line_idx INTEGER, dismiss_ms INTEGER
);
CREATE INDEX nudges_day ON nudges(day, rule_id);
CREATE INDEX nudges_ts ON nudges(ts_utc);

CREATE TABLE reason_events (            -- one-tap check-in chips and pass reasons; free text never stored
  id INTEGER PRIMARY KEY, ts_utc INTEGER NOT NULL, target_id INTEGER NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('checkin','work_reason','pass_reason')),
  reason TEXT NOT NULL, closed_60s INTEGER
);
CREATE INDEX reason_events_ts ON reason_events(ts_utc);

CREATE TABLE commitments (
  id INTEGER PRIMARY KEY, tier TEXT NOT NULL CHECK (tier IN ('normal','stubborn','locked')),
  started_at INTEGER NOT NULL, ends_at INTEGER, rules_hash BLOB NOT NULL, ended_at INTEGER,
  ended_reason TEXT CHECK (ended_reason IN ('expired','challenge','abandoned','tamper','uninstall'))
);

CREATE TABLE integrity_events (
  id INTEGER PRIMARY KEY, ts_utc INTEGER NOT NULL, kind TEXT NOT NULL, detail TEXT  -- codes only, no target names
);
CREATE INDEX integrity_events_ts ON integrity_events(ts_utc);
```

**Rules for the data.** `rule_usage` is authoritative for limits because schedules make re-deriving window-exact usage from raw buckets impossible; it is updated in the same transaction as buckets and survives restarts. Editing a rule keeps today's `rule_usage[rule_id]`; renaming the id starts from zero. Caps are counted from `nudges` (≤6 rows/day). The canonical sealed payload in `settings['policy']` is `{active_profile, commitments[], locked_rules_hash, privacy_flags, tier}`; mismatch → `policy_mac_bad` integrity event, Normal tier falls back to config, Stubborn marks the commitment `tamper` and applies the recovery path from 03 §2.5; a second sealed copy mirrors in `HKCU\Software\StillOnTask\State`.

**Pruning** runs at startup and at each day reset, inside one transaction: delete `usage_minute` older than `minute_days`, `usage_hour` and `rule_usage` older than `hour_days`, `usage_day` older than `day_days`, `nudges`/`rule_state`/`step_cooldowns`/`passes`/`reason_events` older than `nudge_days`, `integrity_events` older than 90 days, ended `commitments` 30 days after `ended_at`, unreferenced `targets` unseen for 90 days. `PRAGMA incremental_vacuum` after prune; database soft cap 10 MiB (02 §5.3).

**Export.** `sot export` defaults to an encrypted `.sotbackup` (passphrase + Argon2id + AEAD envelope from 03 §2.6, explicit user path). Plaintext `--format json|csv` requires confirmation and contains only aggregate data:

```json
{ "format": "sot.backup", "version": 1, "exported_at": "2027-01-12T09:00:00Z", "schema": 1,
  "config": { "schema": 1, "app": {}, "profiles": {}, "groups": {}, "rules": [], "nudge_packs": {} },
  "packs": [{ "id": "deadpan_robot", "kind": "nudge", "unsigned": true }],
  "usage_day": [{ "day": "2027-01-11", "target": "site:x.com", "host_app": "app:chrome", "active_sec": 1080, "passive_sec": 0 }],
  "usage_hour": [], "rule_usage": [{ "rule_id": "social_30", "day": "2027-01-11", "usage_sec": 1080 }],
  "nudges": [{ "ts": 1799900000, "rule_id": "social_30", "trigger": "percent", "level": 1, "channel": "toast", "outcome": "dismissed" }],
  "rule_state": [], "integrity_events": [] }
```

---

## 6. "Why did this fire?" and "Why no nudge now?"

`Explain` is produced by the same pure evaluator in **dry-run** (no DB writes, no delivery). It contains: resolved profile chain (`requested` vs `effective`, with expiry reason), reset-day, observation and mode, one `RuleTrace` per rule (matched target and basis `primary`/`ancestor`/`host_app`, tier, priority, `in_schedule`, `exempt`, allowlisted, usage/limit/percent, fired steps, next step and ETA or "needs use", blockers with codes and expiry), global suppressors (meeting, fullscreen, locked, quiet hours, pause, vacation, passes), capacity (nudges today, global max, cooldowns) and `next_evaluation` (earliest of cooldown expiry, schedule boundary, day reset, deferred retry, next step ETA if the target stays open).

```json
{ "at": "2027-01-12T10:00:00+05:30", "profile": { "requested": "exam_season", "effective": "exam_season",
    "chain": ["default", "work", "deep_work", "exam_season"] }, "day": "2027-01-12",
  "observation": { "primary": "site:x.com", "host_app": "app:chrome", "mode": "active" },
  "decision": { "kind": "suppressed", "code": "cooldown", "rule_id": "x_exam", "until": "2027-01-12T10:03:12+05:30" },
  "rules": [
    { "id": "x_exam", "matched": true, "basis": "primary", "tier": 30, "priority": 0, "in_schedule": true, "exempt": false,
      "usage_sec": 1320, "limit_sec": 1200, "percent": 110, "over_limit": true, "fired": ["opens:0", "percent:1", "limit:3"],
      "next_step": { "trigger": "reopen", "step": 2, "escalated_level": 3 }, "blockers": [{ "code": "cooldown", "until": "2027-01-12T10:03:12+05:30" }] },
    { "id": "social_30", "matched": true, "basis": "primary", "tier": 20, "suppressed_by": "x_exam", "usage_sec": 1320, "limit_sec": 1800, "percent": 73 },
    { "id": "shorts_study", "matched": false, "reason": "primary_not_matched" }
  ],
  "global_suppressors": [], "capacity": { "nudges_today": 2, "global_max": 6, "next_slot_at": null },
  "next_evaluation": { "at": "2027-01-12T10:03:12+05:30", "reason": "cooldown_expiry" } }
```

```text
$ sot why
NOW     Tue 12 Jan 10:00 · exam_season (default → work → deep_work → exam_season) · Chrome · x.com · active
NO NUDGE  cooldown on x_exam until 10:03:12 (3m 12s) · x.com 22m / 20m limit
  x_exam          owns x.com (tier 30, priority 0) · in 08:00–18:00 · limit fired 09:31 · reopen step (escalates to Snarky) waiting on cooldown
  social_30       shadowed by x_exam for x.com · 22m / 30m
NEXT    cooldown expires 10:03:12; if x.com is still open the reopen step fires (escalated to Snarky, ceiling 3)

$ sot why --last
FIRED   Tue 12 Jan 09:31:04 · x_exam · site:x.com · trigger limit (daily) · 20m00s / 20m00s
WHY     daily limit reached while in schedule Mon–Fri 08:00–18:00 (exam_season), no suppression active
SHOWN   level 2 Coach · card · pack deadpan_robot · line 4 · jitter none
OUTCOME dismissed after 2.1s → no action → cooldown doubled to 60m; run_level stays base
```

**Dry-run and simulation.** `sot rules test` runs offline (no running instance needed) against a synthetic state:

```text
$ sot rules test --at "Tue 10:00" --target site:x.com --used 18m --profile exam_season
resolved 2027-01-12 10:00 local · exam_season (default → work → deep_work → exam_season) · synthetic state: x.com 18m used, 0 opens, away 30m
IN SCOPE   x_exam (tier 30, owner) · social_30 (tier 20, shadowed by x_exam) · youtube_evening: no (exempt 09:00–17:00)
x_exam     18m / 20m (90%) · fired: none · seed is already past percent 80 and remaining 5m: neither can cross, so neither fires
PLAN       no nudge now · next: limit (step 3) at 10:02 after 2m of use → Coach card; then reopen (step 2) on re-entry, escalated to Snarky
```

Flags: `--at "Tue 10:00"` (resolves within the current ISO week and echoes the resolved datetime; `--at "2027-01-12T10:00"` for exact dates), `--target` (canonical key or bare domain → `site:`), `--profile`, `--used`, `--opens N --within W`, `--away D`, `--meeting`, `--fullscreen`, `--locked`, `--snooze-used N`, `--pass work|emergency`, `--vacation`, `--json`, `--live` (read today's real state, no writes), `--simulate 2h` (virtual clock, target held foreground, prints each firing with its gate result). The simulator doubles as the property-test harness.

---

## 7. Starter presets and kitchen sink

Each preset is an embedded TOML fragment (`include_str!`) adding a profile and rules; applying it merges into `config.toml` after a diff preview, rejects id collisions, then activates the profile. Presets reference the built-in starter groups (`social`, `video`, `games`, `leisure` = social+video+games) generated on first run. Date-bounded presets ship with placeholder dates the user or onboarding sets. `game:` targets validate with `W_GAME_CATALOG_ABSENT` and stay inert until v0.2; the `app:` fallbacks in the same rules work in v0.1.

```toml
# presets/deep_work.toml
[profiles.deep_work]
extends = "default"
label = "Deep Work"
level = 2
ceiling = 2

[[rules]]
id = "dw_block_am"
profile = "deep_work"
label = "Deep Work block (morning)"
targets = ["group:social", "group:video"]
schedule = { days = ["mon","tue","wed","thu","fri"], between = ["09:30","11:00"] }
limits = { daily = "0s" }
ladder = [
  { trigger = "breach", channel = "card", cooldown = "20m", snooze = true },
  { trigger = "reopen", channel = "card", cooldown = "20m" },
]

[[rules]]
id = "dw_block_pm"
profile = "deep_work"
label = "Deep Work block (afternoon)"
targets = ["group:social", "group:video"]
schedule = { days = ["mon","tue","wed","thu","fri"], between = ["14:00","15:30"] }
limits = { daily = "15m" }
```

```toml
# presets/exam_season.toml  (requires app.privacy.path_tokens = true for the Shorts rule)
[profiles.exam_season]
extends = "deep_work"
label = "Exam Season"
starts_on = "2027-05-10"
ends_on = "2027-06-20"
level = 2
ceiling = 2

[[rules]]
id = "exam_social"
profile = "exam_season"
label = "Social 20 min/day in study hours"
targets = ["group:social"]
schedule = { between = ["08:00","22:00"] }
limits = { daily = "20m" }

[[rules]]
id = "exam_shorts"
profile = "exam_season"
label = "Shorts 15 min/day in study hours"
targets = [{ kind = "content", domain = "youtube.com", token = "shorts" }]
schedule = { between = ["08:00","22:00"] }
limits = { daily = "15m" }
ladder = [
  { trigger = "percent", at = { percent = 50 }, channel = "toast" },
  { trigger = "limit", channel = "card", snooze = true },
]

[[rules]]
id = "exam_wind_down"
profile = "exam_season"
label = "No leisure 23:00–06:30"
targets = ["group:leisure"]
schedule = { between = ["23:00","06:30"] }
limits = { daily = "0s" }
ladder = [{ trigger = "breach", channel = "toast", cooldown = "30m", snooze = true }]
```

```toml
# presets/adhd_friendly.toml — gentle, predictable, generous exits, no tone escalation
[profiles.adhd_friendly]
extends = "default"
label = "ADHD-friendly"
level = 1
ceiling = 1

[[rules]]
id = "adhd_social"
profile = "adhd_friendly"
targets = ["group:social"]
limits = { daily = "20m" }
ladder = [
  { trigger = "opens", at = { opens = 2, within = "10m" }, channel = "toast", cooldown = "10m" },
  { trigger = "percent", at = { percent = 80 }, channel = "toast" },
  { trigger = "limit", channel = "card", cooldown = "20m", snooze = true },
  { trigger = "overage", at = { overage = "5m" }, channel = "card", cooldown = "20m", snooze = true },
  { trigger = "reopen", channel = "card", cooldown = "20m", snooze = true },
]
```

```toml
# presets/wind_down.toml — quiet hours from 22:00, L1 only, sleep-target late-night nudge
[profiles.wind_down]
extends = "default"
label = "Wind-Down"
level = 1
ceiling = 1
[profiles.wind_down.quiet_hours]
start = "22:00"
end = "07:00"
max_level = 1

[[rules]]
id = "wd_late_leisure"
profile = "wind_down"
label = "No leisure after 22:30"
targets = ["group:leisure"]
schedule = { between = ["22:30","06:30"] }
limits = { daily = "0s" }
late_night = true
ladder = [
  { trigger = "breach", channel = "toast", cooldown = "45m", snooze = true },
  { trigger = "late_night", channel = "toast", cooldown = "60m", snooze = true },
]

[[rules]]
id = "wd_evening_video"
profile = "wind_down"
label = "Evening video 45 min"
targets = ["group:video"]
schedule = { between = ["20:00","22:30"] }
limits = { daily = "45m" }
ladder = [{ trigger = "limit", channel = "card", cooldown = "30m", snooze = true }]
```

```toml
# presets/gamer.toml — ships with v0.2 game catalog; validate warns W_GAME_CATALOG_ABSENT on v0.1
[profiles.gamer]
extends = "default"
label = "Gamer"
level = 2
ceiling = 2

[[rules]]
id = "gamer_no_late_games"
profile = "gamer"
label = "No games after 23:30"
targets = ["game:steam:730", "game:steam:570", "app:steam"]
schedule = { between = ["23:30","06:30"] }
limits = { daily = "0s" }
ladder = [{ trigger = "breach", channel = "card", cooldown = "30m", snooze = true }]

[[rules]]
id = "gamer_daily_games"
profile = "gamer"
label = "Games 90 min/day"
targets = ["group:games"]
limits = { daily = "90m", session = "90m" }
```

```toml
# presets/social_30.toml — the onboarding default ("Social 30 min/day, work hours exempt")
[profiles.social_30]
extends = "default"
label = "Social 30 min/day"
level = 1
ceiling = 2

[[rules]]
id = "social_30"
profile = "social_30"
label = "Social 30 min/day, work hours exempt"
targets = ["group:social"]
limits = { daily = "30m" }
exempt = [{ days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }]
ladder = [
  { trigger = "percent", at = { percent = 80 }, channel = "toast" },
  { trigger = "remaining", at = { remaining = "5m" }, channel = "toast" },
  { trigger = "limit", channel = "card", cooldown = "30m", snooze = true },
  { trigger = "overage", at = { overage = "15m" }, escalate = true, channel = "card", cooldown = "30m" },
]
```

**Kitchen sink** (`examples/kitchen_sink.toml`) — inheritance, override-by-id, groups, content and path targets, curfews, custom ladders, quiet hours, allowlists, custom no-go topics (unlisted keys take defaults):

```toml
schema = 1
active_profile = "exam_season"

[app]
level = 1
ceiling = 2
adult = true
reset_hour = 4
[app.quiet_hours]
start = "22:30"
end = "07:00"
max_level = 1
[app.privacy]
path_tokens = true                     # opt-in: browser emits only matched path/content tokens
exclude = ["app:keepass", "app:bitwarden"]
[app.nudges]
escalate_on_reopen = true
work_pass_per_day = 2
[app.safety]
extra_no_go_topics = ["thesis", "my ex"]

[groups.social]
label = "Social"
targets = ["site:x.com", "site:twitter.com", "site:reddit.com", "site:instagram.com"]
[groups.video]
targets = ["site:youtube.com", "site:twitch.tv"]
[groups.leisure]
targets = ["group:social", "group:video", "app:steam"]

[profiles.default]
level = 1
ceiling = 1

[profiles.work]
extends = "default"
label = "Work (purpose allowlist)"
allow = ["site:youtube.com", "site:twitch.tv"]      # research/streams allowed, still tracked
[profiles.work.quiet_hours]
start = "23:00"
end = "07:00"
max_level = 0

[profiles.deep_work]
extends = "work"
label = "Deep Work"
level = 2
ceiling = 2

[profiles.exam_season]
extends = "deep_work"
label = "Exam Season"
ends_on = "2027-06-20"
level = 2
ceiling = 3
allow = []                              # clear the inherited allowlist: no YouTube during exams
pack = "deadpan_robot"

# --- rules: default profile ---
[[rules]]
id = "social_30"
profile = "default"
targets = ["group:social"]
limits = { daily = "30m" }

[[rules]]
id = "steam_late"
profile = "default"
targets = ["app:steam", "game:steam:730", "game:steam:570"]
schedule = { between = ["23:30","06:30"] }
limits = { daily = "0s" }
ladder = [
  { trigger = "breach", channel = "card", cooldown = "30m", snooze = true },
  { trigger = "reopen", channel = "card", cooldown = "30m" },
]

# --- rules: deep_work overrides social_30 by id; exam_season inherits the override ---
[[rules]]
id = "social_30"
profile = "deep_work"
label = "Social 30 min/day, none before 17:00"
targets = ["group:social"]
limits = { daily = "30m" }
exempt = [{ days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }]

# --- rules: exam_season ---
[[rules]]
id = "x_exam"
profile = "exam_season"
label = "X during study hours"
targets = ["site:x.com", "site:twitter.com"]
schedule = { days = ["mon","tue","wed","thu","fri"], between = ["08:00","18:00"], until = "2027-06-20" }
limits = { daily = "20m" }
ladder = [
  { trigger = "opens", at = { opens = 3, within = "10m" }, channel = "toast", cooldown = "15m" },
  { trigger = "percent", at = { percent = 80 }, channel = "toast", cooldown = "15m" },
  { trigger = "reopen", escalate = true, channel = "card", cooldown = "30m" },
  { trigger = "limit", channel = "card", snooze = true },
  { trigger = "overage", at = { overage = "15m" }, escalate = true, channel = "card", cooldown = "30m", snooze = true },
]

[[rules]]
id = "shorts_study"
profile = "exam_season"
label = "Shorts only, weekdays 9–5"
targets = [{ kind = "content", domain = "youtube.com", token = "shorts" }]
schedule = { days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }
limits = { daily = "20m" }
level = 2

[[rules]]
id = "youtube_evening"
profile = "exam_season"
label = "YouTube outside study hours, 60 min/day"
targets = ["site:youtube.com"]
limits = { daily = "60m" }
exempt = [{ days = ["mon","tue","wed","thu","fri"], between = ["09:00","17:00"] }]
ladder = [
  { trigger = "percent", at = { percent = 80 }, channel = "toast" },
  { trigger = "limit", channel = "card", snooze = true },
  { trigger = "reopen", escalate = true, channel = "card", cooldown = "30m" },
]

[[rules]]
id = "learning_track_only"             # no limits = track-only category, never nudges, never shadows
profile = "exam_season"
label = "Lecture playlists (track only)"
targets = [{ kind = "path", domain = "youtube.com", prefix = "/playlist" }]
suppress = { fullscreen_keep = true, snooze = false }

[nudge_packs.deadpan_robot]
enabled = true
levels = [1, 2, 3]
no_go_topics = ["sleep", "weight"]
profanity = "bleep"
```

Trace of the kitchen sink on Tue 10:00: profile chain `default → work → deep_work → exam_season`; effective `social_30` is deep_work's override (exempt 09:00–17:00); `steam_late` is inherited from `default`; `allow` is `[]`. Watching Shorts: `shorts_study` (tier 50) matches, `youtube_evening` and `social_30` are exempt → 20 min budget. Watching long-form YouTube: nothing in scope, tracked only (`learning_track_only` matches `/playlist` URLs and is track-only anyway). At 18:00: `youtube_evening` and `x_exam` wake up, `shorts_study` sleeps.

---

## 8. CLI, packs, hot reload and Rust implementation notes

**CLI** (`sot` is a tiny launcher for `StillOnTask.exe --cli …`; runtime commands use a per-user named-pipe IPC with owner-SID check and remote clients rejected, config commands go through `ConfigStore`):

```text
sot status [--json]                         # now, active rule progress, next nudge, active suppressors
sot pause 25m | 1h | --until-tomorrow | --off
sot stop-today | sot pause-roasts [24h] | sot resume
sot vacation 7d | sot sick-day
sot profile [<id> | list]                   # writes active_profile via ConfigStore (hot reload applies it)
sot rules list | show <id> | test --at "Tue 10:00" --target site:x.com [flags] [--json] [--simulate 2h]
sot why [--last] [--json]                   # explain current non-decision / last firing
sot config path | validate [file] | schema | fmt
sot pass work [target] | sot pass emergency  # grant passes from tray/CLI
sot packs list | install <file> [--dry-run] [--replace] | remove <id> | export <id> --out <file>
sot export [--with-config] [--format backup|json|csv] --out <file>
sot import <file> [--dry-run] [--replace]   # rule packs only; adds the pack's new profile
sot doctor [--json]                         # detection, DB, watcher, companion, clock status
```

`sot rules test` and `sot why` never write state; `sot profile`, `sot pause`, `sot stop-today` mutate through the owner and are logged. Exit codes: 0 ok, 1 usage, 2 validation, 3 not running, 4 feature reserved.

**Packs and import/export.** Two file kinds, both plain TOML or JSON, both strictly validated and capped (256 KiB, ≤500 entries, ≤280 chars/line): nudge packs (`pack = "nudge"`, lines per level, optional Ed25519 detached `.sig` for a "verified" badge, otherwise labelled "unsigned") and rule packs (`pack = "rules"`, `pack_version = 1`, `schema = 1`, optional `groups`, a single new profile, and rules). Import previews additions/conflicts, rejects id collisions unless `--replace`, and can only write `[groups.new]`, `[profiles.new]` and its rules. It can never modify `[app]`, existing profiles, safety lists, `nudge_packs`, commitments or privacy flags — those fields do not exist in the pack schema. Export emits the same shapes; `sot export` includes config, installed packs and aggregates as shown in §5. Versioning: `schema` (config), `pack_version` (pack envelope), pack `version` (semver string, informational) and optional `min_app` are checked before merge.

**Rust implementation notes.**

| Concern | Choice |
|---|---|
| Crates | `serde` 1, `toml` 1.x (+`toml_edit` 0.25 for surgical GUI edits), `schemars` 1.2, `notify` 9 + `notify-debouncer-full` 0.8, `rusqlite` 0.44 with `bundled-sqlcipher-vendored-openssl`, `jiff` 1.x or Win32 tz APIs for local time, `windows-rs` for DPAPI/`ReplaceFileW`/QUNS/WTS, `hmac`+`sha2`, `serde_path_to_error`, `proptest`, `cargo-fuzz` ([crates.io](https://crates.io/crates/schemars), [rusqlite features](https://github.com/rusqlite/rusqlite#feature-flags)) |
| Schema generation | `#[derive(Serialize, Deserialize, JsonSchema)]` with `#[serde(deny_unknown_fields)]` and `#[schemars(deny_unknown_fields)]` on every object; build script emits `config.schema.json`; CI fails if it drifts. **No `#[serde(flatten)]` anywhere** (incompatible with `deny_unknown_fields`); `TargetRef`, durations and constraints use validated newtypes (`try_from`) |
| Diagnostics | parse to `toml::Value` for spans → typed deserialize with `serde_path_to_error` for field paths → join to line:col; codes are stable |
| Module split | `sot-core` pure: `model`, `compile`, `schedule`, `engine`, `deliver`, `explain`, `simulate` — inputs `(CompiledConfig, StateSnapshot, Signals, Clock)`; outputs `(Vec<Effect>, StateDelta)`; no I/O, no `SystemTime::now()`; `Clock` trait + `TestClock`. Platform crate supplies Win32, DB, watcher, IPC, UI |
| Hot-path budget | inverted index `target_id → rule indices`, bitsets over ≤512 targets, zero allocation per tick, ≤0.2 ms per tick at cap (300 rules), DB write ≤1 txn per 30 s unless a nudge/state change occurs; memory ≤1 MiB compiled state (fits 02 §5.3) |
| Tests | proptest: schedule window membership (including cross-midnight and DST-shaped days), ranking total order, exclusivity antisymmetry, rule usage monotone and additive-per-second, fired_mask at-most-once, canonical TOML round-trip/idempotence, `rule_usage` equals replayed seconds for schedule-free rules, budget/window conservation. Fuzz: config parser, pack parser, importer, `Explain` JSON (must never panic or exceed caps) |

---

## 9. Edge cases and test plan

| Case | Expected behavior | Test |
|---|---|---|
| Two browsers at once / nested app+site | Only one foreground primary; site seconds carry `host_app_id`; `app:chrome` rules include them via predicate, `site:` rules count only the site; no second is counted twice for one rule | two-browser scenario, dump `rule_usage` vs expected |
| Alt-tab churn | Opens confirmed only after 2 s dwell; usage still counts every second; `per_open` resets on any switch; `session` resets only after ≥10 min away | 100 switches in 60 s → opens stable, usage ≈ elapsed |
| Idle then passive video | Active flush backdated to `last_input_at`; passive only with fullscreen + media evidence, revalidated 2–5 s, capped at `max_passive_continuous_sec`; paused video → NONE | lecture simulation; cap boundary |
| Midnight / reset hour | Day key shifts at `reset_hour`; cross-midnight window belongs to start date for `days`, `from`, `until`; 23:30–06:30 splits across reset | virtual clock sweep across 03:59:59→04:00:00 |
| Exam date boundary | `until = 2027-05-31` active through 23:59:59 local; `ends_on` expiry falls back down `extends` and Explain says why; no auto-rewrite of TOML | clock at 23:59:58 and 00:00:01 |
| DST fall-back / spring-forward | Repeated hour merges into one bucket (bounds 120/7200/90000), elapsed-second limits unaffected, day reset on local wall clock | tz-mocked clock; CHECK constraints hold |
| Wall-clock jump | Logged `clock_jump` / `clock_rollback`; no catch-up schedule/nudge replay; cooldown never exceeds `max_cooldown_sec`; monotonic durations | jump ±2 h, ±2 days |
| Config error during hot reload | Last good config stays active; diagnostics with line:col; no partial apply; rapid half-written saves coalesce in debounce | write invalid then valid within 100 ms |
| Startup with invalid config | `last-good.toml` loaded, error surfaced; with none → defaults | corrupt user file |
| Pack load errors | Invalid pack disabled with diagnostic; valid packs load; unknown fields rejected; oversize rejected; import never touches `[app]` | fuzz + malicious pack fixtures |
| Rule edited while snoozed / over limit | Same id keeps today's usage, cooldown, snooze; ladder hash change clears `fired_mask`; removed rule stays in audit | reload mid-day |
| Pass/snooze crossing day reset | All passes, snoozes, fired masks, run levels reset; `rule_usage` new day starts at 0 | pass at 03:59 |
| Multi-user / fast user switching | Per-user config and DPAPI, per-user pipe; WTS/QUNS gating counts only the active console session; no cross-user state | two test accounts, switch |
| Unknown / elevated app | `app:unknown` or `unknown:browser` bucket, tracked, unlimited unless `app:*` rule; no elevation | elevated fixture |
| Uninstall | Offers export, then removes DB(+wal/shm), keys, config, packs, backups, HKCU Run, native-host manifests, WER exclusion, shortcuts; exported files remain | installer test |

**Release gates for the engine:** all property/fuzz suites green, 1 Hz CPU budget met at max caps, every gate reason code reachable and covered by at least one simulator test, no `SystemTime::now()`/I/O inside `sot-core`, and `sot rules test` output reproduced byte-for-byte by the live `Explain` path for the same state.

**Open questions:** (1) whether the tray "Pause 1h" should stop rule accounting (current: yes, like vacation) or only nudges; (2) default `quiet_hours.max_level` 1 vs 2 (sources differ; 1 chosen as the safer reading of 04 §5.4); (3) whether `app:chrome`-type rules are common enough to deserve first-class "browser" targets in v0.2; (4) whether profile `allow` should support its own schedule table instead of requiring rule-level `exempt`.
