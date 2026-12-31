# 04 — Behavioral Nudges: Evidence, Ethics, and a Graded System for StillOnTask

**Status:** Research report and design recommendation for the builder
**Date:** 31 December 2026
**Scope:** Digital self-control evidence, nudge taxonomy, "emotional damage" / roast evaluation, a 0–4 nudge ladder, personalization, measurement, and a concrete starter configuration.
**Read this first:** StillOnTask has a real behavior-change opportunity, but the evidence does **not** support "harsher = better." Average effects of digital self-control tools are small-to-moderate and fade after a few weeks; the strongest ingredients are well-timed friction, user-owned goals, and a dignified way back after a lapse. Roasts are a **delivery flavor**, not an active ingredient. Ship gentle/coach nudges first; make Snarky and Savage opt-in, capped, and clearly consent-gated.

---

## 0. Executive summary

1. **The average effect is real but modest.** A TOCHI meta-analysis of 9 studies (255 participants) found \(g = 0.4734\) (95% CI 0.2657–0.6811) for reducing time on devices/sites/apps; average study duration was 22.57 days, and time spent returned toward baseline after the tool was withdrawn ([Monge Roffarello & De Russis, 2023](https://dl.acm.org/doi/full/10.1145/3571810)).
2. **What moves behavior:** well-timed interruption + friction + an explicit choice to stop, not passive information. The `one sec` field study reported 36% of attempted opens abandoned after a breathing pause, 37% fewer attempts over six weeks, and 57% fewer actual openings; in a controlled experiment, the **option to dismiss** was the strongest component, the delay worked, and the deliberation message alone did not ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). A 30-digit lockout task deterred 47.5% of launches versus 13.1% for a pause-only task ([Kim et al., 2019](https://doi.org/10.1145/3290605.3300927)).
3. **Goal reminders and if–then plans work when they are personal and context-sensitive.** A Facebook field experiment cut median daily time from 27m14s to 15m5s with goal reminders, but participants found them annoying when they fired during legitimate messaging ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). Implementation intentions improve goal attainment by \(d = 0.65\) across 94 tests ([Gollwitzer & Sheeran, 2006](https://doi.org/10.1016/s0065-2601(06)38002-1)).
4. **Awareness alone is weak; habituation and abandonment are the norm.** Pure awareness interventions were "barely effective" in a systematic review ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)). In HabitLab, 32% of users in the static condition were gone by day 7; rotating interventions slowed time on site but only 39% remained at day 7 versus 68% in the static arm ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf)). In another HabitLab analysis, 73% of users making 200+ choices had drifted to "No Intervention" ([Kovacs et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695)).
5. **"Emotional damage" is mostly an untested wrapper.** Humor has a weak average persuasive effect (\(r = .13\) across 89 studies) with an inverted-U relationship to intensity: a little helps attention, too much backfires ([Walter et al., 2018](https://doi.org/10.1093/hcr/hqy005)). Humor can reduce reactance and avoidance in some health-message studies, but evidence is mixed and caution is advised for youth and vulnerable groups ([Health Communication systematic review, 2026](https://doi.org/10.1080/10410236.2025.2609216)). Shame is associated with avoidance, rumination, more procrastination, and worse mental-health outcomes; self-forgiveness and self-compassion are associated with less avoidance ([Oflazian & Borders, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/); [Wohl et al., 2010](https://doi.org/10.1016/j.paid.2010.01.029)). I found no peer-reviewed trial of an insult-roast self-control intervention.
6. **Recommended ladder:** **0 Quiet → 1 Gentle → 2 Coach → 3 Snarky → 4 Savage.** Quiet is observation-only; Gentle is the default after a one-week baseline; Coach adds reflection and goals; Snarky and Savage are 18+, explicit opt-ins with caps and a safe word. **Do not ship "Nuclear."** A fifth roast tier adds risk without evidence.
7. **Guardrails are part of the product, not a policy page.** Consent, age limits, safe word, caps, quiet hours, no protected-class or identity attacks, no self-harm/eating-disorder content, no gaslighting, no fake data, no unmoderated custom packs, and real crisis resources. These are specified in §3.7.
8. **Measure outcomes that matter and run N-of-1 experiments.** Primary outcomes: limit-day success, overage minutes, override rate, dismissal latency, time-to-return, and retention at weeks 1 and 4—not "engagement." Randomize nudge vs. hold and copy variants at eligible moments; pre-register decision rules (§6).

---

## 1. What the evidence says about digital self-control

### 1.1 The evidence at a glance

| Source | Design / participants | Key findings | Implication for StillOnTask |
|---|---|---|---|
| [Lyngs et al., 2019](https://dl.acm.org/doi/10.1145/3290605.3300361) (CHI) | Feature review of 367 apps and browser extensions, framed with dual-systems theory | Block/removal in 74% of tools; self-tracking 38%; goal advancement 35%; reward/punishment 22%; only 2 tools combined all four clusters. Features that scaffold habit formation were least common (18%). | The market is crowded with blockers and dashboards, thin on context-aware, multi-pattern tools that support habit change. |
| [Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672) (CHI) | Field experiment on Facebook with university students (49 survey, 47 usage logs) | Goal reminders cut median daily time from 27m14s to 15m5s and daily visits from 29.4 to 10.6; passive newsfeed scrolling fell 42%. Post-intervention visits stayed lower (9.8). Participants said it "snaps you out of that trance," but it was "frequently annoying" when context-insensitive. | A short, well-placed "why are you here?" can work; the same prompt at the wrong moment creates reactance and uninstalls. |
| [Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581) (JCAL) | Systematic review: 16 publications, 28 interventions | Awareness-only interventions were "barely effective." Insistent notifications outperformed easily dismissed ones. A 30-digit input task was more effective than 10 digits or a warning (\(d \approx 0.47, 0.27, 0.13\)). Lockouts reduced use (\(d \approx 0.35\)–\(0.54\)). Confidence in the literature is low: small samples, short duration, mean active time 14.6 days, no lasting follow-up effects, no adolescent studies. | Insistence matters, but "sufficiently difficult" sanctions are a balancing act. Evidence is not strong enough to justify harsh defaults. |
| [Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869) (IJHCS) | Thematic analysis of user reviews, ratings and installation data | The "Goldilocks level": too little support fails; too much frustrates, annoys, or dejects. Blocking should be effortful to override but must allow emergencies; reminders should be infrequent enough not to annoy; punishments that feel like "you've failed" hurt; tools combining patterns were rated slightly higher. | Design for a user-adjustable middle. Offer moderate override friction, automatic schedules, and an explicit emergency path. Combine patterns rather than betting on one. |
| [Monge Roffarello & De Russis, 2023](https://dl.acm.org/doi/full/10.1145/3571810) (TOCHI) | Systematic review and meta-analysis; meta-analysis of 9 studies, 255 participants | Pooled \(g = 0.4734\) (95% CI 0.2657–0.6811) for reducing time spent; average duration 22.57 days. Effects generally did not survive tool withdrawal; fields suffer from short-term designs, weak theory, and little ethics discussion. | A small-to-medium effect is worth having, but do not promise transformation. Build for maintenance and post-use persistence; test withdrawal. |
| [Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120) (PNAS) | 6-week field study of `one sec` (719 recruits; 280 retained/completers) plus preregistered controlled online experiment (\(N = 500\)) | 36% of attempts were cancelled after the pause; attempts fell 37%; combined actual openings fell 57% after six weeks. Self-reported daily use fell 77 minutes/day (\(d = -0.56\)). In the component experiment, the explicit option to dismiss was strongest; time delay helped; the deliberation message alone did not. | Timing friction at the moment of opening—and giving an easy "no"—is more important than a clever sentence. Correlation/selection caveats apply to the field study. |
| [one sec longitudinal study, 2024](https://dl.acm.org/doi/full/10.1145/3613904.3642370) (CHI) | 1,039 users over an average of 13.4 weeks, plus 249 survey responses | Open attempts fell steeply at first and then flattened (exponential decline). Users took periodic breaks from the intervention and "quickly rebound[ed]" to overuse when returning from breaks. | Expect lapses and returns. Design for re-entry, not for a perfect streak. |
| [Gollwitzer & Sheeran, 2006](https://doi.org/10.1016/s0065-2601(06)38002-1) | Meta-analysis, 94 independent tests, 8,461 participants | Forming "if situation Y, then I will do X" plans improved goal attainment by \(d = 0.65\) (95% CI 0.60–0.70); objective outcomes \(d = 0.67\); effects on suppressing unwanted attention responses \(d = 0.90\). | StillOnTask should ask users for a concrete "when I open X, I will Y" plan and bring that plan back at the moment of temptation. |
| [Kim et al., 2019](https://doi.org/10.1145/3290605.3300927) (LocknType, CHI) | 3-week in-situ study, \(N = 40\) | A pause-only task deterred 13.1% of app launches; a 30-digit typing task deterred 47.5%. A small 7-person field trial suggested adaptive workload can feel acceptable when people choose it. | Effort-based friction works, but dose matters. Keep typing challenges adjustable and capped. |
| [Kim et al., 2019 (GoalKeeper)](https://dl.acm.org/doi/10.1145/3314403) | 4-week field experiment, \(N = 36\) analyzed | Non-lockout version was ignored 92% of the time. Weekday use fell 32.1 min/day (non-significant, \(d = 0.21\)), 50.4 min (weak lockout, \(d = 0.35\)), and 73.7 min (strong lockout, \(d = 0.54\)). The strong lockout produced the most negative emotion; 52.8% preferred weak, 33.3% strong, 13.9% non-lockout. | Hard blocks are the most effective single lever and the most likely to generate frustration. Make intensity selectable and give emergencies a door. |
| [Lally et al., 2010](https://onlinelibrary.wiley.com/doi/full/10.1002/ejsp.674) | 96 volunteers forming a daily eating/drinking/exercise habit over 12 weeks | Among good-fit participants, median time to 95% of automaticity was 66 days (range 18–254). Missing one opportunity did not materially affect habit formation. | Digital habits may take weeks to months to shift. One lapse is not a reason for an all-or-nothing collapse. (Behaviors studied were not digital.) |
| [Stawarz et al., 2015](https://dl.acm.org/doi/10.1145/2702123.2702230) (CHI) | 4-week study, 133 participants; 3×2 cue × reinforcement design | Time-based reminders increased adherence (93–95% vs 75–76% for no cue) but produced lower automaticity (15–16 vs 19–22); event-based cues produced higher automaticity than reminders. Positive reinforcement messages were ineffective. | Reminders keep people engaged but can become a crutch. Use event anchors and phase reminders out. |
| [Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf) (CSCW) | Three field experiments in HabitLab (217, 409, and 93 users in the relevant analyses) | Rotating interventions lowered time on target sites by 34% versus static (146 to 96 seconds/day) but increased attrition: 39% vs 68% remained at day 7. Explaining the rotation cut attrition from 56% to 21% without reducing effectiveness. | Rotating *copy* and giving transparent explanations are useful; rotating *rules* too aggressively drives people away. |
| [Kovacs et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695) (CHI) | 8,000+ HabitLab users; 1,240 with 200+ difficulty choices; prompt-frequency experiment | Users began with harder interventions and drifted easier: 73% chose "No intervention" by their 200th choice. Prompting at 25% of visits improved retention versus 100% (HR 0.78, \(p = .003\)). Asking again next visit was the most common request (44%). | Do not ask for preferences at every trigger. Make "no intervention now, ask me again" a legitimate, non-punitive option. |
| [Lee et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445295) (CHI, sticky goals) | Large observational stickK dataset | Goals with a financial stake showed a 79.9% success rate vs 9.8% without; anti-charity stakes were strongest. Authors explicitly warn about self-selection and self-report. | Stakes can be powerful for a motivated minority, but they are not a default feature and need strong safety rails. |

### 1.2 What works, in order of confidence

**1. A timely interrupt that makes stopping easier than continuing.** The strongest consistent finding is that an intervention placed at the moment of temptation, which adds a small delay and makes "no" a one-click option, changes behavior. `one sec` works through this pathway, and its component experiment showed the explicit dismiss option mattered more than the message ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). LocknType showed a dose–response relationship between required effort and abandoned launches ([Kim et al., 2019](https://doi.org/10.1145/3290605.3300927)). GoalKeeper showed the same gradient for lockouts ([Kim et al., 2019 (GoalKeeper)](https://dl.acm.org/doi/10.1145/3314403)).

**2. User-owned goals and if–then plans.** The Facebook goal-reminder study helped participants "snap out of automatic use" and led some to keep asking themselves why they were opening Facebook after the intervention ended ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). Implementation intentions are one of the best-supported psychological mechanisms available to a lightweight app ([Gollwitzer & Sheeran, 2006](https://doi.org/10.1016/s0065-2601(06)38002-1)). The design instruction is specific: get the user to name their task and their trigger, not their "screen time" in general.

**3. Moderate friction and commitment, adjustable by the user.** People want blocking that cannot be brushed aside in a moment of weakness, but they punish tools that make emergencies impossible ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). The "Goldilocks" recommendation is: effortful to override, easy to initiate, and adjustable. This matches Overstay's escalating-sentence unlock, with one modification: cap the escalation, offer an emergency pass, and make strict mode opt-in per target rather than a global ideology.

**4. Combining patterns instead of betting on one.** Tools that combined two or more design patterns received slightly higher ratings than single-pattern tools ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). Implementation intentions + timely reminders + friction + recovery is a plausible bundle; a dashboard alone is not. The meta-analytic mean benefit of DSCTs is small-to-medium, not zero ([Monge Roffarello & De Russis, 2023](https://dl.acm.org/doi/full/10.1145/3571810)).

**5. Event-based cues and a plan to fade reminders.** Reminders improved adherence but lowered automaticity, and event-based cues (implementation intentions) produced stronger automaticity than time-based reminders ([Stawarz et al., 2015](https://dl.acm.org/doi/10.1145/2702123.2702230)). StillOnTask can be the event anchor—"when you open X, do Y"—rather than a permanent alarm clock.

**6. Commitment devices for the motivated minority.** Commitment contracts and stakes have solid evidence in savings, smoking, and weight loss, and strong observational evidence in stickK ([Bryan et al., 2010](https://www.annualreviews.org/content/journals/10.1146/annurev.economics.102308.124324); [Lee et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445295)). They are not necessary for an MVP and carry financial, accessibility, and mental-health risks.

**7. Variable rewards work—and that is exactly why this product should not use them.** A review of digital behavior-change interventions notes that variable reinforcement schedules are the most effective way to produce behavior that is stable and resistant to extinction, which is why slot-machine mechanics pervade social feeds and games ([Pinder et al., 2018](https://dl.acm.org/doi/pdf/10.1145/3196830)). Using unpredictable rewards to pull someone back to StillOnTask would imitate the problem the app is meant to solve. Randomize **copy**, not rewards; never add loot boxes, surprise bonuses, or variable-ratio praise for opening the app. The mild version—a virtual pet or garden that grows with focus—has qualitative appeal and thin outcome evidence ([JMIR review, 2023](https://www.jmir.org/2023/1/e42541/); [Chen & Kent, 2026](https://journals.sagepub.com/doi/10.1177/13548565261423992)), and should remain optional and non-punitive.

### 1.3 How big are the effects, honestly?

- **Digital self-control tools overall:** \(g \approx 0.47\), a small-to-medium effect, based on 9 studies and 255 people, with average follow-up around three weeks and signs that benefits disappear when the tool is removed ([Monge Roffarello & De Russis, 2023](https://dl.acm.org/doi/full/10.1145/3571810)).
- **Opening friction:** 57% fewer actual openings after six weeks in the `one sec` field sample of completers; 36% of attempts abandoned; message alone not effective ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). The field study was not a randomized controlled trial and excluded dropouts in the main analysis ([2025 preprint](https://doi.org/10.31234/osf.io/wjuqm_v1)); the controlled component experiment is stronger causal evidence for the mechanism.
- **Effortful override:** 47.5% of launches deterred by a 30-digit task vs. 13.1% by a pause; lockouts reduced weekday use by roughly 50–74 minutes/day in a 36-person field study ([Kim et al., 2019](https://doi.org/10.1145/3290605.3300927); [Kim et al., 2019 (GoalKeeper)](https://dl.acm.org/doi/10.1145/3314403)).
- **Implementation intentions:** \(d = 0.65\), a medium-to-large effect on goal attainment across many behaviors, not specifically digital use ([Gollwitzer & Sheeran, 2006](https://doi.org/10.1016/s0065-2601(06)38002-1)).
- **Reminders:** large adherence gains in a contrived SMS task, but lower automaticity; effects on unwanted digital use are smaller and context-dependent ([Stawarz et al., 2015](https://dl.acm.org/doi/10.1145/2702123.2702230); [Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)).

The practical reading: **a well-built tool can buy meaningful minutes and reduce mindless opens; it will not reliably rewire a person in two weeks.** Plan for maintenance, expect decay, and treat long-term retention as a primary product metric.

### 1.4 Failure modes to design against

| Failure mode | What the evidence shows | Design response |
|---|---|---|
| **Novelty effect** | Effects are often strongest at the start; Biedermann et al. note that several studies saw larger early effects, suggesting novelty ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)). `one sec`'s dismissal rate fell from 43% in week 1 to 33% by week 3, then stabilized around 32–34% ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). | Do not interpret week-1 success as durable. Vary wording, keep rules stable, and measure week 4–8 outcomes. |
| **Habituation / ignoring** | Static interventions lose force as users tune them out ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf)). In a five-week reflective-prompt study, participants described the "faded novelty" of the chatbot and lost patience with repeated questions ([Li et al., 2024](https://dl.acm.org/doi/10.1145/3613904.3642479)). | Rotate copy from a large pool, jitter timing within windows, and never fire the same line twice in a row. Escalate only on behavioral evidence (override/reopen), not on time alone. |
| **Abandonment in the first week or two** | 32% of static HabitLab users and 61% of rotation users were gone by day 7; only 280 of 719 `one sec` recruits contributed to the six-week completer analysis ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf); [Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). Users take breaks and rebound after returning ([one sec longitudinal study, 2024](https://dl.acm.org/doi/full/10.1145/3613904.3642370)). | Use a gentle default, explain what the tool is doing, make pausing/vacation easy, and make re-entry low-friction without streak loss. |
| **Reactance / boomerang** | High freedom-threatening language increased anger (\(r = .21\)), negative cognitions (\(r = .17\)), and reactance (\(r = .20\)) versus low-threat language; anger (\(r = -.23\)) and negative cognitions (\(r = -.18\)) were negatively associated with persuasion ([message-effects meta-analysis, 2025](https://academic.oup.com/hcr/article/52/1/38/8178818)). | Use questions and choices, not commands. Prefer "you said," "your call," and "want to" over "you must" and "stop." |
| **Snooze creep / weakening standards** | HabitLab users drifted to easier interventions: 73% chose "No intervention" by their 200th difficulty choice ([Kovacs et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695)). | Cap snoozes, name the drift without shaming, and schedule a weekly review rather than asking about difficulty on every visit. |
| **Dependence on reminders** | Reminder groups had higher adherence but lower automaticity than event-cue groups; positive reinforcement messages did not help ([Stawarz et al., 2015](https://dl.acm.org/doi/10.1145/2702123.2702230)). | Anchor nudges to user events and phase down reminder frequency when behavior stabilizes. |
| **Compensation after friction** | In Biedermann's review, task-based delay was the only intervention type for which an *increase* in time on the distraction was reported: participants sometimes stayed longer after overcoming the hurdle ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)). | Track overage minutes, not just number of launches. If override leads to longer sessions, raise friction at the boundary rather than adding more launch warnings. |
| **Shame and rumination** | Shame uniquely predicted more procrastination in a cross-sectional study of 235 students; brooding rumination mediated the link. Self-forgiveness for procrastination predicted less later procrastination via reduced negative affect ([Oflazian & Borders, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/); [Wohl et al., 2010](https://doi.org/10.1016/j.paid.2010.01.029)). | Avoid "you failed" and identity attacks. Build a restart path with a specific next action and no lecture. |
| **Context mismatch** | Goal reminders were "frequently annoying" when they fired during legitimate uses, such as messaging ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). Notifications are more disruptive mid-task, at work, and during complex tasks ([Mehrotra et al., 2016](https://dl.acm.org/doi/10.1145/2858036.2858566)). | Suppress during meetings, presentations, allowlisted work, and allowed leisure. Give a one-click "this was work/meeting" correction. |

### 1.5 Moderators: for whom and when does it work?

- **Autonomy and trait reactance.** Self-determination theory identifies autonomy, competence, and relatedness as basic psychological needs; controlling contexts and contingent tangible rewards undermine intrinsic motivation ([Ryan & Deci, 2000](https://doi.org/10.1037/0003-066X.55.1.68)). A meta-analysis of 128 experiments found that engagement-, completion-, and performance-contingent rewards reduced free-choice intrinsic motivation (\(d = -0.40, -0.36, -0.28\)), while positive feedback increased it ([Deci et al., 1999](https://doi.org/10.1037/0033-2909.125.6.627)). People higher in trait reactance respond more defensively to freedom threats ([Frontiers review, 2019](https://www.frontiersin.org/journals/communication/articles/10.3389/fcomm.2019.00056/full)). Design implication: let users pick tone, snooze length, and exit; give positive informational feedback, not contingent rewards.
- **Self-efficacy.** Rewards or punishments that are "too much" can "undermine users' sense of self-efficacy when they fail" ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). A harsh tool that makes failure feel like a verdict on the self will lose users precisely when they most need a restart. Small wins, visible recovery, and self-forgiveness scripts are more defensible than escalating shame.
- **ADHD and neurodivergence.** Reviews of user reviews suggest DSCTs are valued by people who describe higher self-regulation difficulties, including ADHD ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). Digital interventions for ADHD show modest average benefits on symptoms (25 RCTs, \(N = 1780\), SMD = −0.33) but the literature is heterogeneous and mostly focused on psychoeducation/CBT, not blockers ([meta-analysis, 2024](https://pubmed.ncbi.nlm.nih.gov/39191306/)). A rapid review of adult digital self-management tools found mixed evidence, common dropout, and no clear signal that punitive blocking is superior ([rapid review, 2026](https://healthinnovation-em.org.uk/images/Digital_tools_for_adult_ADHD_self-management_March26_Final.pdf)). Rejection-sensitive dysphoria (RSD) is a widely used community term, but it is not an established diagnostic construct; a critical review warns that clinical use risks self-stigmatization and over-attribution to innate traits, while a qualitative study finds many adults with ADHD report real rejection-related distress ([critical reflection, 2026](https://pubmed.ncbi.nlm.nih.gov/41944472/); [qualitative study, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10569543/)). Design for criticism sensitivity without pathologizing: let users opt out of roasts, offer a "gentle only" mode, and never make "you're too sensitive" part of the product.
- **Context.** Interruptions were rated most disruptive during work and in the middle of a task, least disruptive when idle or transitioning; task complexity correlated positively with perceived disruption (\(R_\tau = .477\)) ([Mehrotra et al., 2016](https://dl.acm.org/doi/10.1145/2858036.2858566)). Context-aware delivery improved satisfaction and response times ([Pejovic & Musolesi, 2014](https://doi.org/10.1145/2632048.2632062)). This is why context suppression is not optional for StillOnTask.
- **Age.** None of the interventions in Biedermann's review were tested with adolescents, described as an "especially susceptible" group ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)); a 2026 systematic review of humor appeals cautions against their use with youth ([Health Communication review, 2026](https://doi.org/10.1080/10410236.2025.2609216)). Under-18s should get Quiet/Gentle/Coach only, no stakes, and no Savage content. Age verification is imperfect, so gate at purchase/onboarding and design for safety by default.
- **Culture and language.** Humor is the least portable part of the product; idioms, sarcasm, and taboos vary. Curated packs need native-speaker review, and "Savage" should not be enabled in markets without locally reviewed copy.

### 1.6 What this means for StillOnTask

1. **Win the moment, not the dashboard.** Invest in opening interception, a 5–10 second pause, a clear choice, and a fast way back to the task.
2. **Ask for the user's task and plan.** A 15-second setup ("Today's main thing" + "When I open X, I will Y") converts generic nagging into an implementation intention.
3. **Default gentle; make intensity earned.** Harshness is not the active ingredient. Use tone as a user-selected layer over a behavior-change engine.
4. **Design for the lapse.** Restart cards, self-forgiveness copy, pause/vacation, and re-entry matter as much as first-run onboarding.
5. **Build context suppression before building persuasion.** Meetings, presentations, allowlisted work, and allowed leisure must be quiet, or the tool will be uninstalled for being wrong.

---

## 2. Nudge taxonomy and evidence ratings

### 2.1 Rating scheme

- **A — Strong:** consistent evidence from meta-analyses or multiple controlled trials in digital self-control or closely related domains.
- **B — Moderate:** several field, experimental, or observational studies, or strong indirect evidence, with mixed results or caveats.
- **C — Emerging / mixed:** small or short studies, qualitative evidence, mechanism plausibility, or evidence mainly from adjacent domains.
- **D — Weak / indirect:** little direct evidence, contradictory evidence, or meaningful risk that dominates any plausible benefit.

Ratings are for **behavior change in a desktop digital self-control context**, not for user satisfaction or novelty. On this strict reading, no single nudge earns an unqualified **A**; the strongest are delay/interstitial and effortful friction (**B+**).

### 2.2 Taxonomy

| Nudge | Mechanism | Evidence | Rating | Best use | Main risks |
|---|---|---|---|---|---|
| **Passive dashboard / awareness** | Supports conscious self-monitoring (System 2); feedback loop. | Awareness-only interventions were "barely effective"; dashboards reduced time only with distraction-framed content and short 2-day studies; reviewers called tracking a first step, not sufficient alone ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581); [Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). | **C for awareness; D if relied on alone for behavior change** | Baseline measurement, weekly reflection, quiet mode, low-motivation moments. | Data without action; "dashboard theater"; guilt from red numbers; privacy unease. |
| **Soft toast reminders** | External cue interrupts automaticity; brings goal to mind. | Goal reminders cut Facebook time significantly, but annoyed users when context-insensitive ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)); awareness notifications worked only when insistent ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)); a message alone did not change consumption in `one sec`'s lab test ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). | **C** | Gentle check-ins, 80% warnings, context-aware nudges with one-tap responses. | Banner blindness; ignored toasts; annoyance; no action attached. |
| **Reflection prompts ("what are you doing right now?")** | Deliberation, self-monitoring, justification, and intention clarification. | Asking why participants opened Facebook was described as helpful and made aimless browsing harder to justify ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). In a 5-week, 36-student study, reflective prompts at the moment of leaving a focus session helped participants focus longer and resist distraction; chatbot support seemed to preserve gains, though novelty faded ([Li et al., 2024](https://dl.acm.org/doi/10.1145/3613904.3642479)). | **B−/C+** | At app/site open for high-risk targets, before leaving a focus session, after snooze request. | Repetitive prompts become annoying; forced essays at the wrong time; self-report bias. |
| **Delay / interstitial ("breathe", countdown, "are you sure?")** | Imposes a short cooling-off period; changes default from automatic continue to explicit continue. | 36% of attempts cancelled; 57% fewer openings after six weeks; in the controlled test, option to dismiss was strongest, delay helped, message alone didn't ([Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). Openings decline over time but rebound after breaks ([2024 longitudinal study](https://dl.acm.org/doi/full/10.1145/3613904.3642370)). | **B+** | Launch interception on chosen sites/apps; transitions into high-risk sessions. | Compensation (staying longer once in); short delay may be ignored; escalation of delay did not improve retention in a 2026 preregistered trial ([preprint](https://doi.org/10.31234/osf.io/9eq3x_v3)). |
| **Goal reminders** | Activates conscious goals and implementation intentions at the moment of temptation. | Goal reminders cut median daily time 27m14s → 15m5s and visits 29.4 → 10.6; post-intervention visits remained lower ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). Implementation intentions \(d = 0.65\) ([Gollwitzer & Sheeran, 2006](https://doi.org/10.1016/s0065-2601(06)38002-1)). | **B** | "You said today's focus is X" prompts tied to the user's own task; if–then plans. | Context-insensitive nagging; generic quotes; dependence if reminders never fade. |
| **Self-audit / confession** | Accountability, reason-giving, making automatic behavior explicit. | Components appear in reflective-prompt studies ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672); [Li et al., 2024](https://dl.acm.org/doi/10.1145/3613904.3642479)), but pure self-monitoring is insufficient ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)). No trials isolate "confession" as a mechanism. | **C** | Optional one-tap reason logging; a line of text at the limit; weekly "what happened?" review. | Shame and rumination; performative answers; forced typing feels punitive; "confession" without a path forward. |
| **Social accountability / body doubling** | Relatedness, observation, commitment, social pressure. | Adding social support to a goal-advancement intervention was associated with more goals set (\(d = 1.87\)), lower time on device (\(d = 0.83\)), and fewer distraction starts (\(d = 0.56\)) ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)). Body-doubling accounts are largely qualitative; Focusmate's high social pressure helps some and stresses others ([TACCESS, 2024](https://dl.acm.org/doi/full/10.1145/3689648)). A small EEG study found no significant performance differences but 61.5% preferred a body double ([ASSETS, 2025](https://dl.acm.org/doi/full/10.1145/3663547.3759743)). | **C** | Optional co-working sessions, accountability buddy check-ins, shared focus rooms. | Social anxiety; guilt/shame ("so I won't look lazy"); privacy; dependency; false sense of productivity. |
| **Friction (typing, password, effortful override)** | Adds effort cost and interruption; makes automatic action harder to complete. | 30-digit task deterred 47.5% of launches vs. 13.1% for pause-only ([Kim et al., 2019](https://doi.org/10.1145/3290605.3300927)); Biedermann reports \(d \approx 0.47\) vs. 0.27 vs. 0.13 ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)); moderate effort to override, adjustable, was the "Goldilocks" pattern ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). | **B+** | Limit overrides, strict mode, important boundaries; optional typing challenge. | Compensation (longer sessions afterward); accessibility and motor burden; typos; workarounds; too-long sentences feel punitive. |
| **Forced breaks** | Recovery, preventing resource depletion, creating a pause between sessions. | Micro-break meta-analysis: vigor \(d = 0.36\), fatigue \(d = 0.35\), performance \(d = 0.16\) (non-significant); benefits on performance only for less cognitively demanding tasks and with longer breaks ([Albulescu et al., 2022](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0272460)). Not tested as desktop app lockouts. | **C** | Optional scheduled break windows around deep work; post-session break recommendations. | Interrupting flow; meeting collisions; false positives; reactance. |
| **Hard blocks** | Removes the action possibility; strongest commitment signal. | GoalKeeper: strong lockout produced the largest weekday reduction (\(d = 0.54\)) and the most negative emotion; weak lockout \(d = 0.35\) ([Kim et al., 2019 (GoalKeeper)](https://dl.acm.org/doi/10.1145/3314403)). Blocking is the most common DSCT feature ([Lyngs et al., 2019](https://dl.acm.org/doi/10.1145/3290605.3300361)). | **B** | Daily limits, focus blocks, strict mode chosen per target. | Emergencies; work/play misclassification; frustration; uninstall or workaround. |
| **Escalating lockouts** | Increasing cost after repeated override/reopen; leverages commitment. | Components show a dose–response gradient ([Kim et al., 2019](https://doi.org/10.1145/3290605.3300927); [Kim et al., 2019 (GoalKeeper)](https://dl.acm.org/doi/10.1145/3314403)); no direct trial of multi-day escalating sentence lengths. Reviews warn that blocks too hard to disable are criticized for lacking emergency accommodation ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). | **C+** | Optional strict mode with 2–3 capped steps, grace periods, emergency pass. | Punishment spiral; shame; abandonment; accessibility; endless escalation. |
| **Streaks / loss aversion** | Loss aversion, sunk cost, identity consistency. | Financial stakes show large associations in stickK (79.9% vs. 9.8%), but observational and self-selected ([Lee et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445295)). Forest's withered trees are motivating for some and "too punishing" for others ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). No strong RCT evidence for app streaks. | **C** | Low-stakes "kept days" summary, repair tokens, "best week" rather than fragile chains. | All-or-nothing collapse; guilt; dejection; extrinsic rewards undermining intrinsic motivation ([Deci et al., 1999](https://doi.org/10.1037/0033-2909.125.6.627)). |
| **Gamification / pets** | Play, feedback, relatedness, mild loss aversion, collection. | Forest reduced phone use in one small study (\(n = 26\)); a review of 19 studies across 13 apps found only 4 apps effective and 11 studies of weak quality ([JMIR review, 2023](https://www.jmir.org/2023/1/e42541/)). Qualitative users describe attachment to trees and dislike of dead trees; critics note commodification of "detox" ([Chen & Kent, 2026](https://journals.sagepub.com/doi/10.1177/13548565261423992)). | **C** | Optional, light, non-punitive pet/avatar with recovery mechanics. | Guilt, compulsion, distraction; variable-reward mechanics; design bloat for a "lightweight" tool. |
| **Monetary commitments** | Hard commitment; loss aversion; external accountability. | Commitment-device review supports demand and behavior change, with welfare caveats ([Bryan et al., 2010](https://www.annualreviews.org/content/journals/10.1146/annurev.economics.102308.124324)); 79.9% vs. 9.8% success in stickK with stakes ([Lee et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445295)); 742,923-user dataset finds stakes, external referees, and weekly check-ins associated with success ([ICWSM, 2024](https://doi.org/10.1609/icwsm.v18i1.31440)); deposits and weight loss are observational ([PMC, 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5316505/)). Evidence is mostly on stickK and commitment contracts generally, not Beeminder specifically. | **B for commitment contracts broadly; C for desktop app use** | Optional 18+ integration with a commitment service (e.g., Beeminder or stickK), after behavior is stable. | Financial harm; self-selection; shame; eating/body triggers; not for minors or financially stressed users. |
| **Humor / roasts** | Attention, positive affect, reduced counter-arguing; sometimes lower reactance. | Humor's average persuasive effect is weak (\(r = .13\), 89 studies), with an inverted-U intensity effect; related humor works better for highly involved audiences ([Walter et al., 2018](https://doi.org/10.1093/hcr/hqy005)). Humorous health ads drew longer attention and were rated more convincing ([PubMed, 2014](https://pubmed.ncbi.nlm.nih.gov/24160572/)); humor reduced reactance versus fear in one PSA experiment ([IJERPH, 2022](https://www.mdpi.com/1660-4601/19/19/12340)), but mediation was absent in an organ-donation trial ([PMC, 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7678957/)). A 2026 review cautions against humor with youth and vulnerable groups ([Health Communication review, 2026](https://doi.org/10.1080/10410236.2025.2609216)). No trials of insult-based self-control roasts. | **C for humor as flavor; D for insult roasts as an active technique** | Opt-in Snarky/Savage lines that roast the loop, not the person; keep them short and varied. | Shame, reactance, mental-health harm, brand damage, abuse via custom packs, translation failure. |

### 2.3 Cross-cutting lessons

- **Persuasion is a stack, not a sentence.** The most effective sequence is: detect moment → small delay/friction → bring the user's own goal to mind → offer a clear, easy exit → log what happened. The text is the smallest part of the effect.
- **The evidence is strongest for friction/interstitial, goal reminders, and overrides; weakest for dashboards, roasts, streaks, and gamification.** Budget engineering effort accordingly.
- **User experience is a safety mechanism.** Tools that feel too coercive stop being used ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)); tools that rotate too aggressively lose more users than they help ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf)). Friction and autonomy are not opposites; the best designs pair them.

---

## 3. The "emotional damage" roast: an honest assessment

### 3.1 Bottom line

**Humor can make a nudge more noticeable, more memorable, and sometimes less reactance-inducing.** That is a real but modest benefit. **Roasts are not a validated behavior-change technique, and "emotional damage" is not a mechanism with evidence behind it.** Shame-based self-talk tends to predict avoidance and rumination, not repair. The defensible use of roasts is therefore narrow:

> Roast the **situation, loop, feed, or absurdity of the moment**; never roast the user's worth, body, mind, identity, or future. Keep the exit wide open. Make the whole thing opt-in, capped, and reversible.

### 3.2 Humor: what it can and cannot do

- **Average effect is weak.** A meta-analysis of 89 studies found humor had a weak, significant effect on persuasion (\(r = .13\)); knowledge \(r = .23\), attitudes \(r = .12\), behavioral intent \(r = .09\). Related humor was more effective for highly involved audiences, and there was an **inverted-U** effect of intensity ([Walter et al., 2018](https://doi.org/10.1093/hcr/hqy005)).
- **Attention and memory can improve.** Humorous print health ads received longer viewing, were judged more convincing, and were better recognized than non-humorous ads ([PubMed, 2014](https://pubmed.ncbi.nlm.nih.gov/24160572/)); eye-tracking showed longer dwell time, more fixations, and more revisits, and humor reduced smokers' avoidance of anti-tobacco messages ([Frontiers, 2021](https://pmc.ncbi.nlm.nih.gov/articles/PMC8203314/)).
- **Reactance can drop—sometimes.** A 2009 experiment found positive emotion increased perceived credibility and decreased reactance ([Communication Studies, 2009](https://doi.org/10.1080/01463370902881619)). A 2022 PSA experiment found humor produced lower reactance than fear ([IJERPH, 2022](https://www.mdpi.com/1660-4601/19/19/12340)); a 2018 MMR-vaccine study found satire reduced reactance ([JHC, 2018](https://doi.org/10.1080/10810730.2018.1473533)). But in a preregistered organ-donation study, humor did not significantly mediate lower reactance or change attitudes/intentions, even though perceived funniness correlated with lower reactance ([PMC, 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7678957/)).
- **Boundary conditions matter.** A 2026 systematic review of 62 experimental studies found humor appeals can affect attitudes and behavior but cautioned against their use with youth, severe/high-risk health conditions, and vulnerable populations; they appear most useful for people with low motivation or ability to process a message ([Health Communication review, 2026](https://doi.org/10.1080/10410236.2025.2609216)).
- **No direct evidence for roasts.** I found no peer-reviewed trial evaluating insult-based "roasts" as a digital self-control intervention. Any claim that Savage lines improve outcomes is a hypothesis, not a finding.

The implication: **use humor as seasoning.** It may keep a nudge from being instantly tune-out, but it does not replace timely friction, choice, and follow-through. Keep the behavior-change engine working even when the joke falls flat.

### 3.3 Shame vs. guilt vs. self-compassion

- **Definitions.** Guilt is "I did something bad" and tends to motivate repair; shame is "I am bad" and tends to motivate withdrawal or defensiveness. In a college sample, shame uniquely predicted *more* procrastination (\(\beta = 0.25\)), while guilt uniquely predicted *less* (\(\beta = -0.18\)); brooding rumination mediated the shame–procrastination link ([Oflazian & Borders, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/)).
- **Self-forgiveness helps restart.** Among 119 students tracked across two exams, forgiving oneself for procrastinating before the first exam predicted less negative affect and less procrastination before the second, mediated by reduced negative affect; the effect appeared at high levels of initial procrastination ([Wohl et al., 2010](https://doi.org/10.1016/j.paid.2010.01.029)).
- **Self-compassion is associated with approach, not avoidance.** Self-compassion was positively associated with mastery goals and negatively associated with fear of failure and avoidance-oriented coping in two studies ([Neff et al., 2005](https://doi.org/10.1080/13576500444000317)). Across four samples, lower self-compassion mediated the link between procrastination and stress ([Sirois, 2014](https://doi.org/10.1080/15298868.2013.763404)).
- **Mental-health risk is not hypothetical.** Shame is associated with eating-disorder symptoms at medium-to-large effect sizes (\(r_s = .40\)–\(.52\) across 195 studies) ([Nechita, 2021](https://onlinelibrary.wiley.com/doi/10.1002/eat.23583)); self-criticism is associated with disordered eating (\(r = .37\) across 135 studies) and lower self-compassion ([meta-analysis, 2024](https://doi.org/10.1002/eat.24166)). A longitudinal study found body shame and internal shame predicted later eating-disorder symptoms ([Nechita & David, 2022](https://link.springer.com/article/10.1007/s12144-022-03513-0)). A systematic review of prospective studies found self-criticism predicted later depression symptoms ([MHP, 2018](https://doi.org/10.1016/j.mhp.2018.02.003)). These are associations and not proof that an app roast causes illness, but they are more than enough reason not to build a product that trains self-criticism.

**Design translation:** guilt can be informative when it is *specific and reparative* ("You went over by 10 minutes; want to close it and start the next block?")—not when it becomes a global judgment ("You always ruin everything"). Shame-based lines such as "you're pathetic," "you have no willpower," "what is wrong with you," or "you're addicted" are not edgy; they are the exact cognitive style associated with avoidance. Self-compassion is not lowering standards; it is what makes returning to the standard possible.

### 3.4 Reactance and autonomy

Psychological reactance theory holds that threats to valued freedoms motivate people to restore freedom, sometimes by doing the discouraged behavior ([Brehm, 1966; 50-year review](https://doi.org/10.1037/mot0000091)). A 2025 meta-analysis of 28 articles/33 studies found high freedom-threatening language increased anger, negative cognitions, and reactance, and that anger and negative cognitions were negatively associated with persuasion outcomes ([Human Communication Research, 2025](https://academic.oup.com/hcr/article/52/1/38/8178818)). A review of health communication identifies controlling language ("you must," "you should"), lack of choice, and loss framing as reactance risk factors, and restoration postscripts, choice, narratives, and empathy as mitigators, though replication is mixed ([Frontiers, 2019](https://www.frontiersin.org/journals/communication/articles/10.3389/fcomm.2019.00056/full)).

SDT adds a second lens: autonomy, competence, and relatedness support internalization; controlling rewards and threats produce external or introjected regulation, which is less stable ([Ryan & Deci, 2000](https://doi.org/10.1037/0003-066X.55.1.68); [Deci et al., 1999](https://doi.org/10.1037/0033-2909.125.6.627)). A harsh roast may produce immediate compliance through introjected guilt while corroding the user's sense that the change is theirs. That is a bad trade for a tool meant to be used for months.

**Voice rules that follow:**
- Prefer questions and choices ("Your call," "Want to...?") to commands.
- Remind users of *their own* stated goal and values rather than lecturing.
- Acknowledge the legitimate reason ("You may need this for work—take 15 minutes") instead of treating every use as failure.
- Never remove all agency: every nudge has an exit, and every exit is honored without a debate.

### 3.5 Vulnerable users and mental health

- **ADHD / rejection sensitivity.** Many people with ADHD value external scaffolds and report real rejection-related distress, even though RSD is not a validated diagnosis and the term has been criticized for self-stigmatization ([critical reflection, 2026](https://pubmed.ncbi.nlm.nih.gov/41944472/); [qualitative study, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC10569543/)). A harsh "just focus" roast that lands as criticism may produce shutdown, not productivity.
- **Depression, anxiety, eating disorders.** Shame and self-criticism are transdiagnostic risk correlates ([Oflazian & Borders, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/); [meta-analysis, 2024](https://doi.org/10.1002/eat.24166)). Roasts that touch body weight, food, laziness, productivity-as-worth, or "you're wasting your life" are specifically unsafe. If a user indicates distress or disordered eating in any free-text field, the tool should stop humor and surface support.
- **Self-harm / suicidality.** Safe-messaging guidance is clear: do not present suicide as a solution, do not describe methods, lead with hope and resources, and do not let an automated system role-play a crisis counselor ([AFSP](https://afsp.org/how-to-talk-safely-about-suicide/); [988 crisis communications guide](https://988crisissystemshelp.samhsa.gov/sites/default/files/2026-12/CrisisCommunications_TipSheet-508.pdf); [AI suicide-prevention guidance, 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC13102457/)). A "Savage" line like "just end it" is obviously disqualifying, but so are subtler "you'd be better off gone" jokes and any "you don't need sleep/food/breaks" framing.
- **Age.** Under-18s should not receive Snarky/Savage content, financial stakes, social leaderboards, or telemetry/sharing. The evidence base for DSCTs in adolescents is essentially absent ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)), and humor guidance cautions against use with youth ([Health Communication review, 2026](https://doi.org/10.1080/10410236.2025.2609216)).

### 3.6 Abuse, custom packs, and brand risk

A local-first app can still cause social harm. Custom "roast packs" are user-generated text shown at intimate moments; without rules they can become:

- **Harassment vectors:** packs imported from a friend/partner/boss that insult the user's appearance, intelligence, or identity; screenshots of a "Savage" overlay can be used to humiliate.
- **Hate and stereotype delivery:** targeted attacks on protected traits disguised as jokes.
- **Self-harm facilitation:** "you should just..." or eating/sleep-deprivation "challenges."
- **Brand contagion:** a single screenshot of an ableist, misogynistic, racist, or suicide-adjacent line can define the product. The LLM-persuasion literature warns that personalized persuasive systems raise autonomy, privacy, and fairness risks at scale ([survey, 2024](https://arxiv.org/abs/2411.06837)); computational persuasion reviews similarly flag under-explored consent and manipulation concerns ([CHBR, 2024](https://doi.org/10.1016/j.chbr.2024.100577)).

If StillOnTask later supports custom packs, they should be **data, not code**; imported into a JSON schema with a fixed placeholder whitelist; scanned by a local content filter; rejected for protected-class terms, self-harm/eating/overdose/violence content, real names, and sexual or hateful language; and never eligible for "Savage" unless the user is 18+ and has separately enabled it. Shared packs need human review and a reporting channel. Do not ship a "prompt your own roast" free-text box in v1.

### 3.7 Ethical guardrails

| # | Rule | Concrete implementation |
|---|---|---|
| **G1** | **Informed consent and age gating** | Onboarding states what is tracked (active time per app/domain, not full URLs, page titles, or keystrokes), where it stays (local), and that roasts are optional. Under-18: levels 0–2 only and no telemetry. L3/L4: 18+ confirmation. Do not pre-tick roasts. |
| **G2** | **Intensity presets and a ceiling** | User picks base level 0–4 and an optional maximum (default = base). Tone never exceeds the chosen ceiling. L3 and L4 each require a separate opt-in; L4 requires an additional "I want Savage mode" toggle with a one-paragraph explanation. |
| **G3** | **Safe word and one-click stop** | Every overlay (L1–L4) and the tray menu offers **"Pause roasts"** (all nudges become L1 Gentle for 24 hours) and **"Stop for today"** (no nudges until the next day, which starts at L1). One click, no confirmation maze, no joke at the user's expense for using it. A keyboard shortcut does the same. |
| **G4** | **Caps and quiet hours** | Per-level cooldowns and daily caps (§4.5). No L3/L4 messaging during quiet hours (default 22:30–07:00). Global max 6 nudges/day. One visible nudge at a time. |
| **G5** | **Punch at the loop, not the person** | Ban attacks on intelligence, body, weight, appearance, mental health, neurotype, disability, race, ethnicity, nationality, religion, gender, sexuality, age, class, family, trauma, or worth. Ban global labels: "lazy," "worthless," "failure," "addict," "pathetic," "stupid," "insane." Ban profanity by default. |
| **G6** | **No self-harm, eating, or overwork encouragement** | No suicide/self-harm references, no skipping meals/sleep/breaks as punchlines or advice, no "grind" glorification. A "you don't need sleep" joke is a red line, not a roast. |
| **G7** | **No gaslighting or invented facts** | Every number and claim comes from local telemetry; if uncertain, say "I think" or omit it. Never invent social comparisons ("everyone else is working"), fake deadlines, or fake messages. Explain the rule that fired ("You set a 30-minute limit"). |
| **G8** | **Crisis and distress protocol** | If free text (reason check-in, custom pack, feedback) contains signals of self-harm, eating distress, or abuse: immediately suppress roasts, show a brief, non-judgmental message, and surface verified resources (below). Do not attempt therapy or interrogate. |
| **G9** | **Custom pack moderation** | JSON schema + placeholder whitelist + local lint (protected classes, self-harm, violence, sexual content, PII, real names, profanity level) + human review for sharing. No free-text prompts. Users can block/report packs. |
| **G10** | **Transparency and data minimization** | Local-only by default. No raw keystrokes, no full URL history, no screenshots, no audio. Reasons and check-ins stay local; export and delete are one click. State whether an LLM is involved, and never let an LLM make timing/level decisions. |
| **G11** | **Accessibility** | Screen-reader labels, keyboard-only operation, adjustable font/time-on-screen, no flashing, no sound by default, motor-friendly alternative to timed typing, colorblind-safe dashboard, plain language. Never punish slow typing. |
| **G12** | **No engagement optimization** | Success is fewer unwanted minutes and better self-reported control—not time in StillOnTask, streaks, or clicks. No re-engagement notifications from StillOnTask itself ("We miss you!"). No variable rewards or loot boxes. No ads. |

**Crisis resources (verify at build time and localize):**
- **US:** call or text **988** (Suicide & Crisis Lifeline); text **HOME to 741741** ([Crisis Text Line](https://www.crisistextline.org/)). If immediate danger, call local emergency services ([AFSP](https://afsp.org/how-to-talk-safely-about-suicide/)).
- **International:** [Find A Helpline](https://findahelpline.com/) (verified helplines in 175+ countries) and [Befrienders Worldwide](https://befrienders.org/). If immediate danger, call the local emergency number.
- Keep the resource card short, non-judgmental, and separate from product marketing. Follow the 988 guide's principles: hopeful, accurate, person-centered, and action-oriented ([988 guide](https://988crisissystemshelp.samhsa.gov/sites/default/files/2026-12/CrisisCommunications_TipSheet-508.pdf)). Automated messages should bridge to humans, not replace them ([AI suicide-prevention guidance, 2026](https://pmc.ncbi.nlm.nih.gov/articles/PMC13102457/)).

---

## 4. Recommended nudge ladder for StillOnTask

### 4.1 Design decision: Quiet, Gentle, Coach, Snarky, Savage — and why no "Nuclear"

**Ship five levels: 0 Quiet, 1 Gentle, 2 Coach, 3 Snarky, 4 Savage.** Do **not** ship "Nuclear."

- **Quiet (0)** is a real level: observation without interruption. It is the default for the first 7 days and for re-entry after vacation or illness.
- **Gentle (1)** is the default after baseline. It is curious and warm ("hmm — what are you doing right now?").
- **Coach (2)** is the reflective, goal-oriented mode. This is the recommended level for students and knowledge workers who want to change behavior, not just be interrupted.
- **Snarky (3)** is witty and playful. It roasts the loop, not the person. 18+, explicit opt-in.
- **Savage (4)** is the sharpest tone recommended: sarcastic, capped, consent-gated, never humiliating. 18+, separate toggle, one per day at most, available only in response to a boundary/reopen—not the first open of the day.

"Nuclear" is rejected because it (a) invites unbounded personal attacks with no evidence of benefit, (b) is hard to write safely across cultures and languages, (c) raises brand and crisis risk, and (d) makes escalation the product's personality. **"Savage" should be marketed as the top shelf, not a stepping stone to something worse.**

### 4.2 Levels at a glance

| Level | Voice | Goal | Typical triggers | Delivery | Default? |
|---|---|---|---|---|---|
| **0 — Quiet** | Factual, neutral | Let the user observe without interruption | None while working; dashboard updates | Tray tooltip, dashboard card, optional weekly review | Default for first 7 days and re-entry |
| **1 — Gentle** | Warm, curious, brief; asks not tells | Interrupt automaticity without judgment | 80% / 5-min warning; third open in 10 min; late-night sleep target; optional check-in | Soft Windows toast (6–8 s) + tray badge | Default after baseline |
| **2 — Coach** | Concise, reflective, autonomy-supportive; ties to user's goal | Turn awareness into a plan | Limit reached; deep-work breach; repeated reopens; post-override check-in | Toast at 80%; in-page overlay (sites) or full-screen overlay at limit; block page if enforced | Opt-in (recommended for students/knowledge workers) |
| **3 — Snarky** | Playful, witty, ironic; roast of the loop | Make the moment hard to ignore without insulting the user | Limit reached, reopen after snooze, 15+ min overage; only when L3 is enabled, or when escalation is allowed by the ceiling | Full-screen or in-page overlay + block page | Opt-in, 18+ only |
| **4 — Savage** | Sharp, dry, capped; "roast the situation" | High-salience wake-up for consenting adults | 100% + reopen or 15+ min overage, once per day | Full-screen overlay or block page; safe-word button always visible | Explicit opt-in, 18+ only |

### 4.3 Trigger and timing specification

| Trigger | Condition | Level/tone | Channel | Rules |
|---|---|---|---|---|
| **80% warning** | Limit ≥ 20 min; 80% reached; once per target/day | Base level (if 0, dashboard only) | Toast + badge | No sound by default; include remaining minutes and one action. |
| **5 minutes left** | Limit ≥ 20 min; 5 minutes remain; only if no other nudge in last 15 min | Base level | Toast | Skip if 80% warning was < 15 min ago, to avoid stacking. |
| **Limit reached (100%)** | Daily limit reached; boundary | Base tone; channel becomes overlay/block regardless of tone | Full-screen overlay (apps), in-page overlay (sites), or block page if strict/limit enforcement enabled | 3 buttons: "Back to it," "5 more minutes" (if allowed), "Done for today." Coach+ adds one-tap reason chips; no typing required. |
| **Repeat reopen** | Reopen after limit, after snooze, or within 15 min of a blocked attempt | Base +1 if "allow sharper tone when I keep reopening" is on and below ceiling; otherwise base | Overlay/block | Only once per cooldown; resets after 20 min away. Counts as an override if user proceeds. |
| **Third open in 10 min** | Before limit; any target site/app; optional for high-risk targets | Base level, capped at L2 for this pre-limit check-in | Toast or small in-page card | One-tap check-in: "Quick task / Break / Drifting / Not sure." No forced typing. |
| **Deep-work breach** | User-started/scheduled focus block; target opened | `min(base, 2)` on a first breach; further reopens follow escalation rules | Center overlay with "Open for 5 min" pass + goal reminder | Meeting/presentation guard overrides. Logs reason. |
| **Late-night** | After quiet-hours start and before wake time; only if user set a sleep target and target is leisure | **L1 only**, toast; no Snarky/Savage | Toast + tray | Never mention "you'll regret this tomorrow"; no body/health shaming. |
| **Overage +15 min** | Continues 15 min past limit in a session | Base +1 if escalation allowed, else base | Overlay/block | Overage clock resets when user leaves for 10+ min or ends session. |
| **Next-day restart** | First open of a target after an over-limit day or lapse | L1 only, regardless of base (unless Quiet) | In-page card or toast | "No lecture" restart copy; no reference to streak loss. |
| **Safe word / pause** | User clicks "Pause roasts" or triggers the shortcut | All nudges drop to L1 for 24 h | Overlay closes; confirmation toast | No confirmation loop, no guilt. A separate "Stop for today" button silences everything until the next day, which starts at L1. |

**Timing details**
- **Never nudge after a dismissal within the cooldown.** Dismissal latency is a signal: very fast closes mean the user is swatting the nudge away.
- **Jitter within a 60–120 second window** around scheduled moments (5-min warning, check-ins) so users do not learn to expect a clockwork interruption.
- **One nudge at a time.** If two triggers coincide, show the higher-priority boundary nudge (limit reached > overage > repeated reopen > check-in > warning).
- **No more than one "close" call to action per toast.** "Back to it" and "5 more minutes" are enough.

### 4.4 Delivery channels

| Channel | Best for | Strengths | Constraints |
|---|---|---|---|
| **Tray icon / badge / tooltip** | L0; persistent ambient status | Zero interruption; always available; accessible | Easy to ignore; keep tooltip factual. |
| **Windows toast** | L1; 80%/5-min; check-ins | Low cost; can include 2 action buttons; respects Focus Assist / Do Not Disturb if using standard Windows notifications | Can be missed or suppressed; do not rely on it for hard boundaries. |
| **In-page browser overlay** | Sites; L1/L2 check-ins, limit overlay | Contextual, lighter than full-screen, can show exact site data | Requires browser extension; must not break page layout; must be accessible and dismissible. |
| **Full-screen overlay** | Limit reached, deep-work breach, L2–L4 reminders | High salience; supports a clear decision; works for apps | Must be topmost but not steal focus during full-screen exclusive games; never during meetings/presentations; keyboard-operable. |
| **Block page / app block screen** | Hard limit, strict mode, typing challenge | Strongest friction; clear boundary; good for Overstay-style unlock | Make the challenge adjustable and accessible; cap escalation; emergency pass remains available. |
| **Sound** | Optional only | Can pull attention when visual channel is missed | Off by default; optional soft chime once; never alarm, never over full-screen media, never in quiet hours. |
| **Weekly reflection card** | Dashboard | Supports self-forgiveness, planning, and measurement | Non-modal; no "You failed" framing; one screen, 5 questions max. |

### 4.5 Cooldowns, caps, and randomization

| Level | Minimum cooldown per target | Daily cap (excluding hard-limit block) | Quiet hours | Escalation | Notes |
|---|---|---|---|---|---|
| **0 Quiet** | — | 0 | — | No | Dashboard only; no limits enforced. Choose L1 or higher to enable limits, notifications, and blocking. |
| **1 Gentle** | 20 min | 4 | No L3/L4; optional sleep-target L1 toast | Channel only unless user opted into tone escalation | After a dismissal, double cooldown (max 2 h). |
| **2 Coach** | 30 min | 3 | No L3/L4 | One step to Snarky only if user set ceiling ≥3 | Reflection prompts count toward cap. |
| **3 Snarky** | 45 min | 2 | Muted 22:30–07:00 | One step to Savage only if user set ceiling 4 | Max 2 Snarky/day; never first open of day. |
| **4 Savage** | 90 min | 1 (max 3/week) | Muted 22:30–07:00 | Ceiling 4 only | Only at 100% + reopen or 15+ min overage; safe word always visible. |

**Global rules**
- **Maximum 6 nudges per day across all levels** (toasts + overlays; block-page enforcements at limit are separate when blocking is enabled).
- **Minimum 8 minutes between any two non-boundary nudges** across targets. Boundary events may fire even if another target's nudge is cooling down, but never stack two overlays.
- **Caps apply to persuasion, not enforcement.** If the user has enabled a hard limit/block and the cap is reached, the block still works; the system simply stops adding extra messages.
- **Randomize copy, not mechanics.** Pick a line from the current level's pool without repeating the last two seen. Do not randomize level, timing rules, or cap counts. Stable rules + varied wording avoids both habituation and perceived unpredictability.
- **Per-trigger cooldown doubling:** after a dismissal without a counter-action, double that trigger's cooldown up to 2 h. After a snooze, wait until the snooze ends, then use the normal cooldown.
- **No nudges during the first 5 minutes after a previous nudge is dismissed**; if the user returns to the target and remains, wait for the cooldown, not the next click.

### 4.6 Escalation, de-escalation, and recovery

**Escalation rules**
1. The user's **base level** sets the voice; the **ceiling** (default = base) is the maximum tone ever shown.
2. **Channel escalation is automatic:** 80% → toast; 100% → overlay/block; repeated reopen → overlay/block. This does not change tone.
3. **Tone escalation is opt-in.** A setting: *"If I keep reopening after my limit, turn the tone up one step (up to my ceiling)."* Default off. When on:
   - Start at base on the first boundary of the day.
   - +1 step if the user is over the limit and reopens within 15 minutes of leaving/snoozing, or reaches 15 minutes overage.
   - Cap at `min(base + steps, ceiling, 4)`. If the ceiling is 4, L4 requires the separate 18+ Savage toggle.
   - Reset to base after 20 minutes away from the target, or at the next day reset.
4. **No escalation from quiet hours, meetings, or a single accidental open.** Only behavioral evidence of continued use counts.
5. **Tone rises at most one step, only when the user enabled escalation and the ceiling allows it.** Otherwise the boundary overlay appears in the base tone. If the user clicks "Back to it," drop to base immediately and say nothing more.

**De-escalation and recovery**
- **The session resets to base** after the user leaves the target for 20 minutes, or when the day resets. No "carry-over grudge" into the next morning.
- **If the user clicks "Pause roasts,"** all nudges are L1 Gentle for 24 hours. If they click **"Stop for today,"** all nudges stop until the next day, which starts at L1. At the next weekly review, ask whether to change the ceiling.
- **If the user overrides or snoozes twice**, the next prompt is not angrier by default; it asks a Coach-style question: "You've chosen to keep going twice. What's the plan for the next 10 minutes?" If the ceiling allows and the user keeps going, the next boundary may use base+1.
- **Restart copy after a lapse:** The first open of a target on the next day after an over-limit day always uses a no-lecture restart line (L1), even if the user's base level is higher. Example: "You're back. No lecture. What's the first thing you'll finish?" This operationalizes self-forgiveness and reduces avoidance ([Wohl et al., 2010](https://doi.org/10.1016/j.paid.2010.01.029)).
- **Weekly review:** each week, show limit-days, overage minutes, most common reason, most annoying nudge, and one suggested adjustment. Ask: "Keep, lower, or raise your level?" Do not auto-raise. If self-reported annoyance is ≥4/5 for three consecutive days, auto-drop one tone level and say so.

### 4.7 Snooze, vacation, emergency, and strict mode

| Mechanism | What it does | Limits | Behavior |
|---|---|---|---|
| **"5 more minutes"** | Snoozes the current limit overlay for 5 min | 2 per day; not in strict mode | No lecture. After second snooze, offer "Done for today" or "Emergency pass" instead of a third. |
| **"I need this for work"** | 15-minute purposeful-use pass; logs reason | 1 per day per target; 2 per day total | No roasts during the pass. At the end: "Want to add this to your Work allowlist for this block?" with one-click yes/no. |
| **Meeting / presentation guard** | Suppresses toasts, overlays, and roasts during detected calls/presentations; resumes 5 min after | Automatic; unlimited | Known conferencing processes + mic/camera/fullscreen-presentation heuristics. Every suppression is logged locally; users can toggle "This was a meeting" on any nudge. |
| **Emergency pass** | 15 minutes of access, no roast, no questions | 1 per day; available even in strict mode; unlimited for allowlisted work-critical tools | One click. Logged only as "emergency pass." If used, never mention it in later copy. |
| **Pause roasts (safe word)** | All nudges become L1 Gentle for 24 h; no Snarky/Savage content | Unlimited; one click | "Roasts paused for 24 hours. I'll stick to gentle nudges." No confirmation dialog. |
| **Stop for today** | Disables all nudges until the next day; next day starts at L1 | Unlimited; one click | "Paused. No jokes." No confirmation dialog. No catch-up message on return. |
| **Vacation / sick day** | Pauses limits and nudges | Vacation 1–14 days; sick day 24 h | No streak loss, no catch-up guilt. Re-entry: 3 days at L0, then L1. |
| **Strict mode** | Removes snooze; override requires typing/effort | Optional per target; default off | Override challenge: 12–30 characters/digits (adjustable) with paste disabled, capped; emergency pass remains. Explain that strict mode is on whenever the user edits settings. |
| **Custom allowance (allowlist)** | Exempts a site/app/purpose or schedule window | Per profile (Work/Study/Personal) | Adding something to Work stops play nudges for that profile/time; dashboard still counts it separately. |

### 4.8 Starter copy library (38 lines)

**Placeholders:** `{site}`, `{task}`, `{used}`, `{limit}`, `{over}`, `{opens}`, `{window}`, `{minutes}`, `{time}`, `{focus_start}`, `{focus_end}`. Fill only from verified local state; if a slot is missing, use the fallback line for that level. Lines are starter copy, not immutable scripts—run them through the lint rules in §4.10.

#### Level 0 — Quiet (ambient-only; no interruption)

1. `{site}: {used} of {limit} today.`
2. `{site}: {over} over today's limit. Dashboard only — no interruptions.`
3. `{site} opened {opens} times today. Nothing to do about it here; just the count.`
4. `Next focus block: {focus_start}–{focus_end}. {site} is off until then.`
5. `Today: {minutes} on leisure sites and {used} on {site}. Your call what to do with that.`
6. `Quiet mode: I'll only show numbers until you ask for more.`

#### Level 1 — Gentle (soft toast; default after baseline)

1. `Hmm — what are you doing right now?`
2. `Hey. Is this still the thing you meant to be doing?`
3. `{site} is at {used} of {limit} today. Just a heads-up.`
4. `You opened {site} {minutes} minutes ago. Still the plan?`
5. `Quick check: is this a break, or a drift?`
6. `You said you'd work on {task}. Want to head back, or take 5 minutes on purpose?`
7. `You've been on {site} for {minutes} minutes. No emergency — just noticing.`
8. `Your call: back to it, or a real 5-minute break. Both count.`

#### Level 2 — Coach (reflective; goal reminder; opt-in recommended)

1. `Why did you open {site} just now — habit, boredom, or a specific reason?`
2. `You said today's focus is {task}. Does {site} help that right now?`
3. `You opened {site} for a quick look {minutes} minutes ago. What would make stopping easy?`
4. `{site}: {opens} opens in {window} minutes. What are you actually looking for?`
5. `Your limit is {limit}; you're at {used}. Wrap up, take 5, or finish for today?`
6. `If you keep going past the limit, what's your plan for the next 10 minutes?`
7. `What would future-you thank you for doing in the next 10 minutes?`
8. `Two minutes from today's limit. Finish the thought or stop here?`

#### Level 3 — Snarky (witty; roasts the loop; opt-in, 18+)

1. `You opened YouTube for a 3-minute video {minutes} minutes ago. The video ended. You didn't.`
2. `{site}: {used} of {limit} used, and the timeline is still the same as it was at breakfast.`
3. `{opens} visits to {site} in {window} minutes. The feed isn't going to miss you.`
4. `Ah, the classic "quick check" — now {minutes} minutes long. Time's up.`
5. `Your limit called: you're {over} minutes over, and it would like a word.`
6. `You came to Reddit for one answer. You now know everything except the answer.`
7. `YouTube has suggested a whole new career for you. Your actual task is still waiting.`
8. `You refreshed {site} again. It's still the same internet. See you after the break.`

#### Level 4 — Savage (sharp; capped; opt-in, 18+)

1. `{opens} opens in {window} minutes. That's not a habit anymore — that's a timeshare.`
2. `YouTube: {minutes} minutes into a 3-minute video. The video ended; the rabbit hole didn't.`
3. `You're {over} minutes over your limit and negotiating with a toast. The toast has read your terms and says no.`
4. `{opens} tabs into "just checking one thing" and the thing has filed a missing-person report.`
5. `You refreshed {site} again. The feed didn't change, but your afternoon did.`
6. `You asked for Savage. Bold move. You're now {minutes} minutes into content you won't remember, avoiding work you will.`
7. `The algorithm knows your taste better than your to-do list does. Fortunately, your to-do list has a deadline.`
8. `You came for one video and stayed for a career in watching other people live theirs. The exit is one click away.`

**Why these pass the guardrails:** every line targets the loop, feed, tab count, autoplay, or the tool itself; none attacks intelligence, body, mental health, or identity; each is short and offers a clear exit via the surrounding UI buttons ("Back to it," "5 more minutes," "Done for today," "Pause roasts").

### 4.9 Context-aware nudge examples

| Context | Level / channel | Copy |
|---|---|---|
| **Deep-work block breach** | L2, in-page/in-app overlay | "You're in Deep Work until {focus_end}. Did something change, or can this wait? [Back to it] [Open for 5 min]" |
| **Repeated reopens** (3rd in 10 min) | L2, toast | "Third open in 10 minutes. Habit or intention? If it's intention, name it in three words." |
| **Late night** (sleep target) | L1 only, toast | "It's {time}. Whatever you're watching can probably wait until tomorrow. [Close] [5 more minutes]" |
| **Deadline mode** (user-marked) | Auto-drop one tone level; no 80% nudge | "Deadline mode is on. I'll keep it to a single heads-up at {limit}. You can turn it off anytime." |
| **After a meeting** (post-meeting dip) | L2, toast | "You just left a meeting. Is this a real break, or a scroll taking over the afternoon?" |
| **Restart after lapse** (next day, first open) | L1, in-page card | "You're back. No lecture. What's the first thing you'll finish today?" |
| **Allowed leisure** (inside budget) | L0; optional L1 at 80% | "10 minutes left in your game budget. Finish the round." (No roast while inside allowed time.) |
| **Work allowlist suggestion** | L1, toast after 2 work reasons | "You've marked YouTube as research twice today. Add it to Work for this block? You can undo anytime." |
| **Overage +15 min** | L3, overlay/block | "Fifteen minutes past your limit. The internet will still be here tomorrow; your afternoon won't." |
| **Second snooze used** | L2, overlay | "That's two snoozes. I'm not offering a third — but the emergency pass is there if you need it. [Done for today] [Emergency pass]" |
| **Weekly reflection card** | L0, dashboard | "This week: {limit_days}/7 days within limits. What made the good days easier?" |
| **Safe-word confirmation** | Any level, toast | "Roasts paused for 24 hours. I'll stick to gentle nudges. [OK]" |

### 4.10 Copy lint rules for pack authors

1. **Length:** toast ≤ 110 characters; overlay ≤ 180 characters; one idea per line.
2. **Tone:** prefer questions and choices ("want to," "your call," "you said") over commands ("must," "should," "stop"). No ALL CAPS.
3. **Attack surface:** target the loop, feed, autoplay, tabs, the tool, or the situation. Never the user's worth, body, mind, identity, or future. No clinical labels ("addict," "procrastinator," "lazy").
4. **Banned themes:** self-harm, suicide, eating/weight/body, sleep deprivation, overwork glorification, violence, sexual content, protected traits, real people, PII, gaslighting/fake data. Enforced by local lint + human review.
5. **Facts only:** slots come from local telemetry; if a slot is unknown, omit it or use "I think." Never fabricate comparisons or deadlines.
6. **Exit always attached:** the UI—not the line—must offer "Back to it," "Done for today," and a pause path.
7. **Quiet hours and crisis override:** no snark at night; crisis protocol beats everything.
8. **Localization:** review idioms and sarcasm with a native speaker; do not ship machine-translated roasts without review.

---

## 5. Personalization and adaptation

### 5.1 Context signals

| Signal | What it tells you | Use | Cautions |
|---|---|---|---|
| **Repeated opens** | Habitual loop, not a single purposeful visit | Trigger check-in at 3rd open in 10 min; raise escalation if reopening after limit | Could be legitimate rapid lookups (e.g., copying a code); allow "I'm working" one-click. |
| **Time of day** | Routines, late-night vulnerability, lunch break | Quiet hours; different limits for work vs. evening; no roasts late night | Don't assume shift workers; learn from user schedules. |
| **Idle time** | Whether time is active or forgotten | Track active time only; pause timers when idle; ignore background tabs | Idle thresholds vary (Overstay uses 60 s); user should adjust. |
| **Session length** | A single long session vs. many micro-visits | Long session → overlay/break prompt at boundary; micro-visits → check-in | Long sessions can be legitimate work (video call, tutorial). |
| **Day-of-week schedule** | Weekends and days off differ | Limit only weekdays; vacation mode; no streak penalty for day off | Don't infer "lazy weekend"; just respect schedule. |
| **Streak / kept-days history** | Long-run consistency; also a shame trigger | Use only to show recovery and context ("3 of last 7 days within limit"), never to threaten loss | Do not break a single global streak or offer streak-repair purchases; skip days off, vacation, and sick days. High streak focus can turn one lapse into abandonment ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). |
| **App category** | Social, video, games, work tools | Default limits per category; allowlist overrides | Same app can be work or play (YouTube, Discord, Slack). Category alone is too crude. |
| **Self-declared task** | What the user intends to do now | "You said today's focus is {task}" + implementation intention | One task per day, editable; don't nag to fill it in. |
| **Reason check-in** | Why the user opened the target | Train awareness, route to allowlist, detect boredom/drift | Self-report may be impulsive; use one tap, not an essay. |
| **Override / snooze history** | Whether the limit is too tight or the user is negotiating | Weekly review, auto-drop if annoyance high | Overrides are not moral failures; they are data. |
| **Meeting / presentation state** | Whether interrupting would be harmful | Suppress nudges; resume 5 min after | Detection is imperfect; offer "This was a meeting" correction. |
| **Self-reported annoyance/guilt** | Whether the tone is helping or hurting | Auto-drop level if annoyance ≥4/5 for 3 days; never ignore | Sample sparingly (≤1/day) to avoid survey fatigue. |

### 5.2 The "what are you doing right now?" check-in

This is the product's signature move and should be designed as a **one-tap attention training loop**, not an interrogation.

- **When:** At the third launch of a target within 10 minutes (before limits), on an early exit from a focus session, or after a user marks "I need this" at a limit. Not on every open.
- **What it asks:** "Hmm — what are you doing right now?" with four buttons: **Quick task**, **Break**, **Just drifting**, **Not sure**. Optional one-line "what for?" free text (never required in L1).
- **What happens next:**
  - **Quick task:** "Good. Close it when you're done." No further nudge for 20 min.
  - **Break:** "Enjoy it — I'll check back at {time}." Shows a break timer if the user wants.
  - **Just drifting / Not sure:** "Want to close it, or set a 5-minute limit?" with "Close" and "5 more minutes." Never "Gotcha."
  - **Work reason twice on a site:** offer to add the site to the Work allowlist for that block/profile.
- **What gets logged:** timestamp, target, reason chip, optional text, subsequent action (closed within 60 s, continued, snoozed). This trains awareness and becomes the weekly reflection's "why" data.
- **What never happens:** no forced essay in L1/L2, no automatic posting, no sharing with others, no using the free text to personalize roasts unless the user explicitly allows it. Crisis language in the free text triggers the G8 protocol, not a joke.

### 5.3 Teaching work vs. play: purpose-based allowlists

The same domain can be work or play. Static blocklists fail the "I need YouTube for a lecture" test, which is one reason context-insensitive reminders are annoying ([Lyngs et al., 2020](https://dl.acm.org/doi/10.1145/3313831.3376672)). Use **profiles by purpose, not domains by category**:

- Profiles: **Work**, **Study**, **Personal**, **Custom** (e.g., "Job search").
- Each profile has its own **allowlist**, **schedule**, and **limit set**. Work allows `youtube.com` and `docs.google.com` during 09:00–18:00; Personal still treats YouTube as leisure.
- A URL can belong to more than one profile. A temporary pass is a one-off allowlist entry with an expiry and reason.
- Dashboard separates "counted but allowed" from "over limit" so the user can see the truth without being punished for work.
- **Auto-suggestion, never auto-add:** after two "work/research" reasons on the same domain in the same profile, suggest adding it to that profile for this block. After three "break/drifting" reasons and repeated overrides, suggest lowering the limit or moving the profile boundary.
- Path-level allowlisting (e.g., `youtube.com/watch` for study playlists vs. Shorts) is a later feature; Overstay's roadmap already anticipates per-URL-path limits.

### 5.4 When NOT to nudge

Hard suppression rules (default on):
1. **Meetings and presentations:** active conferencing processes, active mic/camera, or presentation/fullscreen slideshow. Resume 5 minutes after.
2. **Allowed leisure:** inside an allowlisted leisure session or within a user-set game/video budget—no roasts, no check-ins; at most the 80% heads-up.
3. **Quiet hours and sleep target:** default 22:30–07:00; L1 only at most.
4. **Onboarding and baseline:** first 7 days at L0 Quiet; setup screens never interrupted.
5. **Vacation, sick day, or stop-for-today:** all nudges off; no catch-up on return.
6. **After a nudge:** cooldown + 5-minute silence; never two overlays.
7. **Allowlisted work/study context:** no play-nudges; dashboard still counts.
8. **Emergency pass or work pass:** no nudges for the duration.
9. **High-distress signals or safe word:** no roasts; crisis protocol or gentle-only mode.
10. **Full-screen exclusive games/video while inside allowed time:** do not steal focus, do not overlay, do not toast. This is both a UX and technical requirement (Windows exclusive full-screen can ignore topmost overlays; schedule blocks should act at the boundary instead).

Interruptions during work and mid-task are rated most disruptive, and notifications arriving mid-task are more disruptive than when idle or starting a task ([Mehrotra et al., 2016](https://dl.acm.org/doi/10.1145/2858036.2858566)). Conservative suppression is not a compromise on the product; it is the product being trustworthy.

### 5.5 Adaptation, habituation, and "Goldilocks" learning

- **Start with rules, not a model.** A deterministic context-aware rule set is testable, explainable, and privacy-preserving. JITAIs—time-varying interventions triggered at moments of need—have small average benefits in mental health (pooled \(g = 0.15\), 23 studies, 2,563 participants), with high risk of bias and heterogeneity ([BMJ Mental Health meta-analysis, 2025](https://mentalhealth.bmj.com/content/28/1/e301641)). Micro-randomized trials are the right way to learn which components work ([Klasnja et al., 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9276848/)).
- **Adapt frequency, not identity.** Learn whether a target is best served by a launch pause (one sec-style), an 80% warning, or a check-in. Adapt cooldown upward when fast dismissal is high; adapt reminder frequency down when the user consistently responds.
- **Don't chase the user into the ground.** Habituation research shows effects fading and users drifting to weaker settings ([Kovacs et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695); [Li et al., 2024](https://dl.acm.org/doi/10.1145/3613904.3642479)). Pause prompts that get dismissed 3 times in a row; ask once a week, not every visit.
- **Ask about preferences ~25% as often as you think you should.** Prompting at 25% of visits retained better than 100% in HabitLab ([Kovacs et al., 2021](https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695)). For StillOnTask, once weekly plus an "adjust" button is enough.
- **Explain the system.** HabitLab's mental-model explanation cut attrition from 56% to 21% without losing effectiveness ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf)). Tell users what fires when, and why.

### 5.6 Local vs. LLM-generated text: recommendation

| Approach | Strengths | Weaknesses | Role in StillOnTask |
|---|---|---|---|
| **Curated deterministic packs + slots** | Zero network, zero inference cost, predictable, testable, no hallucination, easy localization and linting, works offline | Can feel repetitive; fixed voice; limited truly personal detail | **Core engine. 100% of v1 nudges.** Write a large pool per level and rotate. |
| **Local small language model (3–8B) for rephrasing** | Keeps text local if truly offline; can vary wording and use user's own task phrase; can run locally on some modern machines (hardware-dependent) | Hardware/battery cost; smaller models are less reliable and less safe. An evaluation of on-device SLMs found more stereotypical, unfair, privacy-breaching and harmful outputs than server models and showed "OkNow" prompt attacks ([arXiv, 2024](https://arxiv.org/abs/2406.05364)). In a medical chatbot study, sub-3B models produced dangerously wrong advice while ~3B models approached ground truth on some tasks ([IBM, 2024](https://doi.org/10.1016/j.ibmed.2024.100197)). | **Optional "Muse" add-on later:** rephrase one pre-approved template in the user's selected tone, constrained by JSON schema and length; output must pass the same lint and banned-content filter; fallback to template on failure. Never let it choose tone, timing, facts, or level. No free-form chat. |
| **Cloud LLM** | Highest fluency and personalization; LLM persuasion can be human-level or stronger in some settings ([survey, 2024](https://arxiv.org/abs/2411.06837)); GPT-3 pro-vaccination messages were rated more effective than CDC copy, though AI-labeled messages were dispreferred ([CSCW, 2023](https://dl.acm.org/doi/pdf/10.1145/3579592)); a fine-tuned coaching model was preferred by 68% of participants for stage-matched messages and rated higher by experts, with no systematic hallucination test ([npj Cardiovascular Health, 2025](https://www.nature.com/articles/s44325-025-00083-5)) | Sends intimate behavioral data off-device; recurring cost; network dependency; prompt injection via custom packs; moderation burden; data protection/regulatory exposure; brand risk if a model invents an insult or "fact" | **Not for v1.** If ever explored: explicit opt-in, local redaction (category + reason + duration only; never raw URLs/window titles), server-side moderation, output caps, audit logs, and clear AI disclosure. |

**Recommendation:** **Curated Core + optional constrained local "Muse" later.** Curated packs are not a cop-out; they are the only approach that is simultaneously fast, auditable, free, offline, and safe enough for "Savage" content. Copy variety is a writing problem first. Add a local model only if N-of-1 tests show a meaningful lift in behavior or helpfulness with no safety incidents. Avoid cloud generation until there is a privacy-preserving reason that outweighs its risks. Even local models need the same guardrails—on-device does not mean safe.

---

## 6. Measurement and N-of-1 experiments

### 6.1 What to track

| Metric | Definition | Why it matters | Cadence |
|---|---|---|---|
| **Limit-day success** | Days with target time ≤ limit ÷ days target was opened | Captures daily adherence without punishing days off | Weekly |
| **Overage minutes** | Σ max(0, session/day minutes − limit) | The actual harm; catches compensation after override ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)) | Daily / weekly |
| **Override rate** | (Snoozes + passes + typing unlocks) ÷ limit-boundary hits | High rate = limit too strict, context mismatch, or friction too low | Weekly |
| **Compliance / leave rate** | Boundary hits where user leaves target within 60 s and stays away ≥ 5 min ÷ boundary hits | Near-term response to the nudge; distinguish from mindless dismissal | Per nudge / weekly |
| **Dismissal latency** | Median time from nudge render to click; flag < 400 ms as reflexive | Very fast dismissals indicate banner blindness or annoyance | Weekly |
| **Time-to-return** | Median seconds from nudge to 5 continuous minutes away from target | Better than "clicked OK" as a success signal | Weekly |
| **Reopen rate** | Target reopens within 10 / 30 min after nudge ÷ nudges | Habit loop strength; guides cooldown and check-in timing | Weekly |
| **Restart / next-day recovery** | After an over-limit day, percentage of next days within limit or with a restart action completed | Tests whether the tool supports recovery rather than shame | Weekly |
| **Abandonment / retention** | Uninstall or no events for 7 days (separate from deliberate pause/vacation); active at week 1 and week 4 | HabitLab and one sec show early attrition is the main threat ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf)) | Weekly / monthly |
| **Annoyance, guilt, helpfulness, autonomy** | 1–5 micro-items sampled ≤ 1/day and in weekly review: "Last nudge felt: helpful / annoying / guilt-inducing / respectful of my choice" | Detects hidden costs that time metrics miss; required for tone decisions | Weekly |
| **Check-in completion and reason mix** | Completion rate; % Quick task / Break / Drifting / Not sure / Work | Whether "what are you doing?" is welcomed and whether it trains awareness | Weekly |
| **Context accuracy** | % of nudges flagged "this was a meeting/work/allowed" ÷ nudges; false-suppression reports ("why didn't you stop me?") | Context suppression is a safety feature; measure it | Weekly |
| **Reason-to-action follow-through** | After "Drifting" or "Not sure," % who close or take a 5-min limit | Tests the awareness → action link | Weekly |

**Avoid:** time spent in StillOnTask, number of nudges shown, streak length, "engagement," and click-through on roasts as primary success metrics. Those reward the wrong behavior.

### 6.2 Weekly reflection

Non-modal card, 5 questions, 3 minutes:

1. **The numbers:** "{limit_days}/7 days within limits; {overage} minutes over in total; {top_site} took {minutes}."
2. **The why:** "Most common reason you logged: {reason}. Was that true, or were you being polite to me?"
3. **The nudge:** "Which nudge helped? Which one annoyed you? (tap one each)"
4. **The restart:** "If you went over, what made coming back easier or harder?"
5. **One change:** "Keep, lower, or raise your level? Change one limit? [Keep] [Lower] [Raise] [Edit limits]"

Future-you tone, no grades, no "failed" language. If the week was bad, lead with what was learned, not what was lost.

### 6.3 A small-N plan the builder can run on themselves

N-of-1 experiments cannot prove universal effectiveness, but they can stop you from shipping your favorite idea instead of the one that works. Use micro-randomization: at each eligible trigger, flip a coin (or use 70/30) between options, then compare outcomes at the level of the moment. This is a micro-randomized trial (MRT) design ([Klasnja et al., 2022](https://pmc.ncbi.nlm.nih.gov/articles/PMC9276848/)).

**Phase 0 — Baseline (week 1).**
Run L0 Quiet on your real machine. Track all candidates. No behavior change. Establish baseline time-per-target, open frequency, session length, and your own annoyance baseline.

**Phase 1 — Does nudging work at all? (weeks 2–4).**
At every eligible moment (80% warning, limit reached, repeated reopen—whichever you are testing), randomize 70% to the planned nudge and 30% to "hold until next natural trigger." Primary outcome: leave within 60 s or overage avoided; secondary: reopening within 10 min.
- With ~5 eligible moments/day, 3 weeks gives ~105 events, ~30 in the hold arm—enough only for large differences. Extend to 6–8 weeks or pool across sites if effects look small. Low power is a feature to respect, not hide.
- Pre-register: "If the nudge arm reduces overage minutes by ≥10% relative to hold with a confidence interval excluding zero, keep it; if not, simplify."

**Phase 2 — Which tone? (weeks 5–8).**
Pick one target (e.g., X) and randomize in 2-week blocks between L1 Gentle and L3 Snarky (or L2 vs L3), keeping a second target at your normal level as a control. Outcomes: limit-day success, overage minutes, override rate, 7-day retention, and weekly annoyance/guilt/helpfulness. Alternative: if events are plentiful, micro-randomize tone at boundary moments (Coach vs Snarky) among consented moments and estimate the causal effect of tone on leaving. This is the direct test of the "emotional damage" hypothesis.
- **Note:** tone experiments require that you, the builder, actually consent to both tones during the trial. Do not run Savage on yourself if you are in a low mood or would find it harmful.

**Phase 3 — Copy and timing tests (ongoing).**
Once tone is fixed, A/B two copy variants within the same level (e.g., "what are you doing?" vs. "is this still the plan?"). Test one variable at a time. Hold 10% of eligible moments as a no-nudge control so the baseline doesn't vanish.

**Analysis without a stats package:** count events per arm; compare means and plot the difference; use a permutation test (shuffle arm labels 10,000 times) for a p-value; report a confidence interval. For your own decisions, effect size and consistency across weeks matter more than \(p < .05\).

**Decision rules (set before looking):**
- Keep a variant if it improves the primary outcome by at least 5 percentage points (leave rate) or 10% relative (overage) without raising annoyance/guilt by more than 0.5 points or lowering next-week return.
- Drop a variant if override rate > 60%, fast dismissals (< 400 ms) > 50%, or week-4 retention falls versus control.
- After any change, wait two weeks before judging; novelty is a confound.

---

## 7. Concrete recommendations

### 7.1 Starter defaults

These are intentionally conservative **starting points**, not evidence-based universal optima. Digital self-control effects vary by person and context ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)), so the baseline week and weekly review are where the real calibration happens.

| Setting | Default | Rationale |
|---|---|---|
| **First week** | Level 0 Quiet; tracking only; no limits enforced | Avoid a novelty-driven false signal and early reactance; gather personal baseline. |
| **Default level after baseline** | Level 1 Gentle | Lowest-risk tone; easy to raise later. L2 Coach recommended for users who explicitly want behavior change. |
| **Tone ceiling** | Equal to base level | No surprises. "Turn it up when I keep reopening" is optional and off by default. |
| **Starter limits (onboarding suggestion)** | Social sites (X, Reddit, Instagram, TikTok): **30 min/day**; video (YouTube, Netflix, Twitch): **45 min/day**; leisure games: **60 min/day**; work/study allowlist excluded | Concrete, familiar starting points; user can adjust after baseline. No single minute value is empirically "correct." |
| **Warning schedule** | 80% and 5 minutes left; only for limits ≥ 20 minutes; once each per target/day | Matches common DSCT practice and avoids stacked warnings. |
| **Check-in** | Third launch within 10 minutes on a target; one-tap reason chips | Catches repeated opens without interrogating every launch. |
| **Work / focus schedule** | Two optional 90-minute Deep Work blocks per day (e.g., 09:30–11:00, 14:00–15:30), with meetings auto-exempt | Gives context-aware enforcement; user chooses times. |
| **Quiet hours** | 22:30–07:00; L1 sleep-target toast only if user requests one | Respects interruptibility research; no late-night roasts. |
| **Cooldowns / caps** | Per §4.5: L1 20 min/4 per day; L2 30 min/3; L3 45 min/2; L4 90 min/1 (3/week); global max 6/day | Balances salience against habituation and annoyance. |
| **Snooze** | 2 × 5 minutes per day; disabled in strict mode | Preserves autonomy; caps drift. |
| **Work / emergency passes** | Work pass: 15 min, 1/day; Emergency pass: 15 min, 1/day, no questions, available in strict mode | Real life requires an exit; hiding it causes workarounds and uninstalls. |
| **Meeting/presentation guard** | On automatically; "This was a meeting" correction on every nudge; resume 5 min after | Prevents the most damaging false positives. |
| **Vacation / sick day** | 1–14 days / 24 h; re-entry 3 days Quiet, then Gentle | No streak loss; creates a fresh start. |
| **Strict mode** | Off; per-target opt-in; 12–30 character typing challenge, capped; no snooze; emergency pass remains | Moderate friction is defensible; unbounded friction is not ([Lyngs et al., 2022](https://doi.org/10.1016/j.ijhcs.2022.102869)). |
| **Weekly review** | Sunday 18:00 (or user-chosen), non-modal, 5 questions | Supports self-forgiveness, planning, and measurement without nagging. |
| **Sound** | Off by default; optional soft chime | Accessibility and non-startle; visual channel is enough for most users. |
| **Data** | Local only; export JSON/CSV; delete all one click; no analytics by default | Matches Overstay's privacy posture and reduces regulatory/ethical risk. |
| **Under-18 policy** | Levels 0–2 only; no stakes, no social leaderboards, no Snarky/Savage; no telemetry or sharing | Evidence gap and humor cautions for youth. |
| **LLM** | None in v1; optional local "Muse" only after validation | See §5.6. |

### 7.2 Build order (MVP)

1. **Tracking + L0 dashboard** (per-app/site active time, limits, allowlists, export/delete).
2. **Limit boundaries + L1/L2 notifications**: 80%/5-min toast, limit overlay/block page, 5-minute snooze, emergency pass.
3. **One-tap "what are you doing?" check-in** with local reason log and Work/Study/Personal allowlist suggestions.
4. **Context guards**: meeting/presentation suppression, quiet hours, allowed leisure, full-screen detection, "this was a meeting" correction.
5. **Weekly reflection + metric dashboard** and local N-of-1 logging/holdout.
6. **Opt-in Snarky pack + caps + safe word** after L1/L2 retention and false-positive rates are acceptable.
7. **Savage pack** only after explicit 18+ gating, content lint, human review, and N-of-1 evidence that it adds something beyond Coach without raising guilt/annoyance/abandonment.
8. **Later / optional:** custom packs (moderated), strict mode with capped typing, social accountability, Forest-style pet, monetary commitments, local Muse.

### 7.3 Anti-patterns to avoid

- **Dashboard as the product.** Numbers are a starting point, not behavior change ([Biedermann et al., 2021](https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581)).
- **Surprise roasts or default harshness.** "Emotional damage" requires informed, opt-in consent.
- **Attacking the person.** No "lazy," "worthless," "addicted," "stupid," body, weight, appearance, neurotype, identity, family, or mental-health jokes.
- **"Nuclear" escalation with no off switch.** No unbounded tiers, no escalating embarrassment, no unclosable overlays.
- **Roasts during vulnerable moments.** No late-night roasts, no crisis jokes, no "you don't need sleep/food/breaks."
- **Streaks that punish lapses.** No "don't break the chain" guilt; show recovery and repair.
- **Variable rewards or loot boxes.** Do not use unpredictable rewards to pull people back to the tool ([Pinder et al., 2018](https://dl.acm.org/doi/pdf/10.1145/3196830)).
- **Controlling language.** Cut "you must," "you should be ashamed," "stop being [X]."
- **Invented facts or fake social comparison.** Never say "everyone else is working"; never inflate numbers.
- **Nudging in meetings, presentations, or full-screen allowed play.** One false-positive roast in a client call can cost the product.
- **Multi-channel pile-ons.** No simultaneous toast + sound + overlay + badge; one message at a time.
- **Unmoderated custom packs or free-text "roast me" prompts.** They are a harassment and self-harm vector.
- **LLM making decisions.** No model-chosen timing, level, or facts; no unconstrained generation.
- **Calling the user "addicted" or diagnosing them.** Not your role; not evidence-based.
- **Success measured by engagement.** Time in app, nudges shown, and clicks are vanity; limit-day success and overage minutes are the point.
- **A strict mode with no emergency exit.** Users will find a darker exit: uninstall.
- **A 12-field onboarding.** Time-to-first-nudge must be low; the baseline week should feel like setup, not homework.

### 7.4 The five riskiest assumptions to test first

| # | Assumption | Why it is risky | Test | Keep / kill signal |
|---|---|---|---|---|
| **A1** | **Harsher roasts add durable behavior change beyond Gentle/Coach** (and don't just entertain the builder) | Humor's average persuasive effect is weak (\(r = .13\)) and too much backfires; shame predicts avoidance; no direct roast trials ([Walter et al., 2018](https://doi.org/10.1093/hcr/hqy005); [Oflazian & Borders, 2023](https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/)). | After 2+ weeks on Coach, randomize boundary moments or 2-week blocks between Coach and Snarky/Savage among consenting adults. Measure leave rate, overage minutes, override rate, fast dismissals, weekly annoyance/guilt, and week-4 retention. | Keep Savage only if it improves the primary outcome by ≥ 5 percentage points (or ≥ 10% relative overage) **and** doesn't raise guilt/annoyance by > 0.5 or reduce retention. If it only improves "fun," make it cosmetic/opt-in, not a core tier. |
| **A2** | **Context detection is accurate enough to trust** (meetings, presentations, allowed play, full-screen) | Notifications during work/complex tasks are most disruptive ([Mehrotra et al., 2016](https://dl.acm.org/doi/10.1145/2858036.2858566)); one false-positive roast in a meeting can burn trust. | Log every eligible trigger where suppression fired and every nudge; ask "was this a good time?" (one tap) on a sample. Track meeting hours to estimate false-suppression rate. | Need ≥ 95% precision on "good time" before showing L2–L4; if < 1 in 20 nudges is flagged "bad time," fix before adding features. If not achievable, ship manual "Meeting mode" only. |
| **A3** | **The "what are you doing?" check-in is welcomed and changes behavior, not just annoys** | Reflection prompts helped in one small 5-week study but novelty faded and repeated prompts frustrated users ([Li et al., 2024](https://dl.acm.org/doi/10.1145/3613904.3642479)). | Randomize third-open prompts on/off for 3 weeks; measure completion, subsequent close-within-60s, reopen within 10 min, annoyance, and reason distribution. | Keep if completion ≥ 60% and close rate rises without annoyance > 3.5/5. If completion < 40% or "just drifting" doesn't predict later overage, make it opt-in or simplify to one tap. |
| **A4** | **People (including the builder) will still use it at week 4 with low-touch defaults** | Attrition is the main failure mode: 32–61% gone by day 7 in HabitLab, only 39% of `one sec` recruits in the 6-week completer analysis ([Kovacs et al., 2018](https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf); [Grüning et al., 2023](https://www.pnas.org/doi/10.1073/pnas.2213114120)). | Compare two onboarding arms: (a) 2-minute starter defaults, (b) 10-minute guided setup with allowlist and plan. Track setup completion, time-to-first-nudge, week-1 and week-4 active retention, and relevance ratings. | Favor the arm with higher week-4 retention and lower false positives—not the one with more features. If both below ~40–50% at week 4, cut scope and fix context before adding roasts. |
| **A5** | **Curated templates are "good enough"; LLM personalization isn't worth the privacy/safety cost** | Local SLMs are less safe and less reliable; cloud LLMs send intimate data off-device and can hallucinate or escalate ([arXiv, 2024](https://arxiv.org/abs/2406.05364); [LLM persuasion survey, 2024](https://arxiv.org/abs/2411.06837)). | In a later controlled side-by-side (same user, same trigger): template vs. locally rephrased template vs. (if ever) opt-in cloud. Measure leave rate, helpfulness, annoyance, "creepy" rating, latency, lint violations. | Ship Muse only if it adds ≥ 5 percentage points leave rate or ≥ 0.5 helpfulness with zero safety violations, no creepy increase, and acceptable CPU latency. Otherwise invest in better human copy, lower cost, and privacy. |

---

## Closing note

StillOnTask's best differentiator is not that it can insult the user. It is that it can **see the moment**—repeat opens, late-night YouTube, the third "quick check" of X, the deep-work block—and respond with something **short, true, well-timed, and easy to leave**. The evidence favors friction + goals + recovery over volume and venom. Build the gentle, context-aware engine first; make Snarky and Savage a consenting adult's seasoning, not the meal. If you test only one thing, test whether a roast still helps in week four—and whether it makes the user want to come back after a lapse.

---

## References

1. Lyngs, U., Lukoff, K., Slovak, P., Binns, R., Slack, A., Inzlicht, M., Van Kleek, M., & Shadbolt, N. (2019). Self-Control in Cyberspace: Applying Dual Systems Theory to a Review of Digital Self-Control Tools. *CHI 2019*. https://dl.acm.org/doi/10.1145/3290605.3300361
2. Lyngs, U., Lukoff, K., Slovak, P., Seymour, W., Webb, H., Jennett, C., Van Kleek, M., & Shadbolt, N. (2020). "I Just Want to Hack Myself to Not Get Distracted": Evaluating Design Interventions for Self-Control on Facebook. *CHI 2020*. https://dl.acm.org/doi/10.1145/3313831.3376672
3. Lyngs, U., Lukoff, K., Csuka, L., Slovák, P., Van Kleek, M., & Shadbolt, N. (2022). The Goldilocks level of support: Using user reviews, ratings, and installation numbers to investigate digital self-control tools. *International Journal of Human-Computer Studies*, 102869. https://doi.org/10.1016/j.ijhcs.2022.102869
4. Biedermann, D., Schneider, J., & Drachsler, H. (2021). Digital self-control interventions for distracting media multitasking — A systematic review. *Journal of Computer Assisted Learning, 37*(5), 1217–1231. https://onlinelibrary.wiley.com/doi/full/10.1111/jcal.12581
5. Monge Roffarello, A., & De Russis, L. (2023). Achieving Digital Wellbeing Through Digital Self-Control Tools: A Systematic Review and Meta-Analysis. *ACM Transactions on Computer-Human Interaction, 30*(4), 1–66. https://dl.acm.org/doi/full/10.1145/3571810
6. Grüning, D. J., et al. (2023). Directing smartphone use through the self-nudge app one sec. *PNAS*. https://www.pnas.org/doi/10.1073/pnas.2213114120 (PMC: https://pmc.ncbi.nlm.nih.gov/articles/PMC9974409/)
7. A longitudinal in-the-wild investigation of design frictions to prevent smartphone overuse. (2024). *CHI 2024*. https://dl.acm.org/doi/full/10.1145/3613904.3642370
8. Gollwitzer, P. M., & Sheeran, P. (2006). Implementation intentions and goal achievement: A meta-analysis of effects and processes. *Advances in Experimental Social Psychology, 38*, 69–119. https://doi.org/10.1016/s0065-2601(06)38002-1
9. Bryan, G., Karlan, D., & Nelson, S. (2010). Commitment Devices. *Annual Review of Economics, 2*, 671–698. https://www.annualreviews.org/content/journals/10.1146/annurev.economics.102308.124324
10. Kim, J., Park, J., Lee, H., Ko, M., & Lee, U. (2019). LocknType: Lockout Task Intervention for Discouraging Smartphone App Use. *CHI 2019*. https://doi.org/10.1145/3290605.3300927
11. Kim, J., Jung, H., Ko, M., & Lee, U. (2019). GoalKeeper: Exploring Interaction Lockout Mechanisms for Regulating Smartphone Use. *IMWUT*. https://dl.acm.org/doi/10.1145/3314403
12. Lally, P., van Jaarsveld, C. H. M., Potts, H. W. W., & Wardle, J. (2010). How are habits formed: Modelling habit formation in the real world. *European Journal of Social Psychology, 40*, 998–1009. https://onlinelibrary.wiley.com/doi/full/10.1002/ejsp.674
13. Stawarz, K., Cox, A. L., & Blandford, A. (2015). Beyond Self-Tracking and Reminders: Designing Smartphone Apps That Support Habit Formation. *CHI 2015*. https://dl.acm.org/doi/10.1145/2702123.2702230
14. Pinder, C., Vermeulen, J., Cowan, B. R., & Beale, R. (2018). Digital Behaviour Change Interventions to Break and Form Habits. *ACM Transactions on Computer-Human Interaction*. https://dl.acm.org/doi/pdf/10.1145/3196830
15. Kovacs, G., et al. (2018). Rotating Online Behavior Change Interventions Increases Effectiveness But Also Increases Attrition. *CSCW 2018*. https://hci.stanford.edu/publications/2018/habitlab/habitlab-cscw18.pdf
16. Kovacs, G., Wu, Z., & Bernstein, M. (2021). Not Now, Ask Later: Users Weaken Their Behavior Change Regimen Over Time, But Expect To Re-Strengthen It Imminently. *CHI 2021*. https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445695
17. Message effects on psychological reactance: Meta-analyses. (2025). *Human Communication Research, 52*(1), 38–. https://academic.oup.com/hcr/article/52/1/38/8178818
18. A 50-year review of psychological reactance theory: Do not read this article. (2018). *Motivation Science*. https://doi.org/10.1037/mot0000091
19. Psychological Reactance and Persuasive Health Communication: A Review of the Literature. (2019). *Frontiers in Communication*. https://www.frontiersin.org/journals/communication/articles/10.3389/fcomm.2019.00056/full
20. Ryan, R. M., & Deci, E. L. (2000). Self-determination theory and the facilitation of intrinsic motivation, social development, and well-being. *American Psychologist, 55*(1), 68–78. https://doi.org/10.1037/0003-066X.55.1.68
21. Deci, E. L., Koestner, R., & Ryan, R. M. (1999). A meta-analytic review of experiments examining the effects of extrinsic rewards on intrinsic motivation. *Psychological Bulletin, 125*(6), 627–668. https://doi.org/10.1037/0033-2909.125.6.627
22. Evaluating the evidence: a systematic review of reviews of the effectiveness and safety of digital interventions for ADHD. (2025). https://pmc.ncbi.nlm.nih.gov/articles/PMC12016436/
23. The effect of digital interventions on attention deficit hyperactivity disorder (ADHD): A meta-analysis of randomized controlled trials. (2024). *PubMed*. https://pubmed.ncbi.nlm.nih.gov/39191306/
24. Digital tools for self-management of adult ADHD: rapid mixed-methods review. (2026). https://healthinnovation-em.org.uk/images/Digital_tools_for_adult_ADHD_self-management_March26_Final.pdf
25. [Rejection sensitivity dysphoria: a critical reflection]. (2026). *PubMed*. https://pubmed.ncbi.nlm.nih.gov/41944472/
26. “Dysregulated not deficit”: A qualitative study on symptomatology of ADHD in young adults. (2023). *PMC*. https://pmc.ncbi.nlm.nih.gov/articles/PMC10569543/
27. Rejection Sensitivity Dysphoria in Autistic Adults: A Scoping Review. (2026). *Autism in Adulthood*. https://journals.sagepub.com/doi/10.1177/27546330261441753
28. Walter, N., et al. (2018). A Priest, a Rabbi, and a Minister Walk into a Bar: A Meta-Analysis of Humor Effects on Persuasion. *Human Communication Research*. https://doi.org/10.1093/hcr/hqy005
29. Humor in print health advertisements: enhanced attention, privileged recognition, and persuasiveness of preventive messages. (2014). *PubMed*. https://pubmed.ncbi.nlm.nih.gov/24160572/
30. Your Eyes Do Not Lie! Dissecting Humor Effects in Health Messages Using Eye Tracker Technology. (2021). *Frontiers in Public Health*. https://pmc.ncbi.nlm.nih.gov/articles/PMC8203314/
31. Effects of Humor on Presence and Recall of Persuasive Messages. (2009). *Communication Studies*. https://doi.org/10.1080/01463370902881619
32. Effects of Fear and Humor Appeals in Public Service Announcements (PSAs) on Intentions to Purchase Medications via Social Media. (2022). *IJERPH*. https://www.mdpi.com/1660-4601/19/19/12340
33. The Role of Humor in Messaging about the MMR Vaccine. (2018). *Journal of Health Communication*. https://doi.org/10.1080/10810730.2018.1473533
34. Increasing the willingness to participate in organ donation through humorous health communication. (2020). *PMC*. https://pmc.ncbi.nlm.nih.gov/articles/PMC7678957/
35. Health Message Outcomes of Humor Appeals: A Systematic Review. (2026). *Health Communication*. https://doi.org/10.1080/10410236.2025.2609216
36. Wohl, M. J. A., Pychyl, T. A., & Bennett, S. H. (2010). I forgive myself, now I can study: How self-forgiveness for procrastinating can reduce future procrastination. *Personality and Individual Differences, 48*(7), 803–808. https://doi.org/10.1016/j.paid.2010.01.029
37. Oflazian, J. S., & Borders, A. (2023). Does Rumination Mediate the Unique Effects of Shame and Guilt on Procrastination? *Journal of Rational-Emotive & Cognitive-Behavior Therapy, 41*, 237–246. https://pmc.ncbi.nlm.nih.gov/articles/PMC9274181/
38. Neff, K. D., Hsieh, Y.-P., & Dejitterat, K. (2005). Self-compassion, Achievement Goals, and Coping with Academic Failure. *Self and Identity, 4*(3), 263–287. https://doi.org/10.1080/13576500444000317
39. Sirois, F. M. (2014). Procrastination and Stress: Exploring the Role of Self-compassion. *Self and Identity*. https://doi.org/10.1080/15298868.2013.763404
40. Nechita, D.-M., et al. (2021). Shame and eating disorders symptoms: A meta-analysis. *International Journal of Eating Disorders*. https://onlinelibrary.wiley.com/doi/10.1002/eat.23583
41. A meta-analysis of disordered eating and its association with self-criticism and self-compassion. (2024). *International Journal of Eating Disorders*. https://doi.org/10.1002/eat.24166
42. The longitudinal links between shame, eating disorders and social anxiety symptoms: a cross-lagged panel analysis. (2022/2023). *Current Psychology*. https://link.springer.com/article/10.1007/s12144-022-03513-0
43. The role of self-criticism in common mental health difficulties in students: A systematic review of prospective studies. (2018). *Mental Health & Prevention*. https://doi.org/10.1016/j.mhp.2018.02.003
44. “It Was Something I Naturally Found Worked and Heard About Later”: An Investigation of Body Doubling with Neurodivergent Participants. (2024). *ACM Transactions on Accessible Computing*. https://dl.acm.org/doi/full/10.1145/3689648
45. Reading Between the Lines: Exploring Body Doubling in ADHD Using EEG. (2025). *ASSETS 2025*. https://dl.acm.org/doi/full/10.1145/3663547.3759743
46. Beyond Individual Accommodations: The Collaborative Practices of ADHD Students in Post-Secondary Education. (2025). *ASSETS 2025*. https://dl.acm.org/doi/10.1145/3663547.3746324
47. Evaluating the Effectiveness of Apps Designed to Reduce Mobile Phone Use and Prevent Maladaptive Mobile Phone Use: Multimethod Study. (2023). *JMIR*. https://www.jmir.org/2023/1/e42541/
48. Chen, J., & Kent, R. (2026). Digital detox: How digital well-being application 'Forest' helps users improve digital health in China. *New Media & Society*. https://journals.sagepub.com/doi/10.1177/13548565261423992
49. Lee, K., et al. (2021). Sticky Goals: Understanding Goal Commitments for Behavioral Changes in the Wild. *CHI 2021*. https://dl.acm.org/doi/fullHtml/10.1145/3411764.3445295
50. Put Your Money Where Your Mouth Is: Dataset and Analysis of Real World Habit Building Attempts. (2024). *ICWSM*. https://doi.org/10.1609/icwsm.v18i1.31440
51. Association Between Monetary Deposits and Weight Loss in Online Commitment Contracts. (2016). *PMC*. https://pmc.ncbi.nlm.nih.gov/articles/PMC5316505/
52. Albulescu, P., et al. (2022). "Give me a break!" A systematic review and meta-analysis on the efficacy of micro-breaks for increasing well-being and performance. *PLOS ONE*. https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0272460
53. Pejovic, V., & Musolesi, M. (2014). InterruptMe: designing intelligent prompting mechanisms for pervasive applications. *UbiComp 2014*. https://doi.org/10.1145/2632048.2632062
54. Mehrotra, A., Pejovic, V., Vermeulen, J., Hendley, R., & Musolesi, M. (2016). My Phone and Me: Understanding People's Receptivity to Mobile Notifications. *CHI 2016*. https://dl.acm.org/doi/10.1145/2858036.2858566
55. Attention and engagement-awareness in the wild: A large-scale study with adaptive notifications. (2017). *PerCom*. https://doi.org/10.1109/percom.2017.7917856
56. Effectiveness of just-in-time adaptive interventions for improving mental health and psychological well-being: a systematic review and meta-analysis. (2025). *BMJ Mental Health*. https://mentalhealth.bmj.com/content/28/1/e301641
57. Klasnja, P., et al. (2022). The Micro-Randomized Trial for Developing Digital Interventions: Experimental Design and Data Analysis Considerations. *PMC*. https://pmc.ncbi.nlm.nih.gov/articles/PMC9276848/
58. Is On-Device AI Broken and Exploitable? Assessing the Trust and Ethics in Small Language Models. (2024). *arXiv*. https://arxiv.org/abs/2406.05364
59. Open-source small language models for personal medical assistant chatbots. (2024/2025). *Intelligence-Based Medicine*. https://doi.org/10.1016/j.ibmed.2024.100197
60. Persuasion with Large Language Models: A Survey of Empirical Evidence, Study Methodologies, and Ethical Implications. (2024). *arXiv*. https://arxiv.org/abs/2411.06837
61. Working With AI to Persuade: Examining a Large Language Model's Ability to Generate Pro-Vaccination Messages. (2023). *CSCW*. https://dl.acm.org/doi/pdf/10.1145/3579592
62. Fine-tuning LLMs in behavioral psychology for scalable health coaching. (2025). *npj Cardiovascular Health*. https://www.nature.com/articles/s44325-025-00083-5
63. Li, Z., Liang, M., LC, R., & Luo, Y. (2024). StayFocused: Examining the Effects of Reflective Prompts and Chatbot Support on Compulsive Smartphone Use. *CHI 2024*. https://dl.acm.org/doi/10.1145/3613904.3642479
64. Computational persuasion technologies, explainability, and ethical-legal implications: A systematic literature review. (2024). *Computers in Human Behavior Reports*. https://doi.org/10.1016/j.chbr.2024.100577
65. How to Talk Safely About Suicide. *American Foundation for Suicide Prevention*. https://afsp.org/how-to-talk-safely-about-suicide/
66. Messaging for Hope and Help: A Guide to Safe Crisis Communications. *988 Crisis Systems Help / SAMHSA*. https://988crisissystemshelp.samhsa.gov/sites/default/files/2026-12/CrisisCommunications_TipSheet-508.pdf
67. Urgent considerations for suicide prevention in the safe and ethical use of artificial intelligence. (2026). *PMC*. https://pmc.ncbi.nlm.nih.gov/articles/PMC13102457/
68. Find A Helpline. https://findahelpline.com/
69. Befrienders Worldwide. https://befrienders.org/
70. Gradual delays do not affect the tolerability of a smartphone friction intervention. (2026). *OSF preprint*. https://doi.org/10.31234/osf.io/9eq3x_v3
71. Boosting digital agency through a self-nudge app. (2025). *OSF preprint*. https://doi.org/10.31234/osf.io/wjuqm_v1
72. Crisis Text Line. https://www.crisistextline.org/
