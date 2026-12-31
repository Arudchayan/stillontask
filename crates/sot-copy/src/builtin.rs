//! Built-in English alpha copy: Quiet, Gentle, Coach, restart and win lines.
//!
//! Lines are taken from, or adapted from, `docs/design/10-tone-guide-copy-library.md`
//! section 3 (the project's own starter library). Snarky, Savage and profanity
//! are out of scope for the slim alpha. Ids follow `<level>.<family>.<nn>`.

use crate::types::{CopyTrigger, NudgeLine};

use CopyTrigger::{
    FiveMinLeft, LimitReached, NextDayRestart, PositiveWin, ReopenAfterLimit, ThirdOpenIn10Min,
    Warning80,
};

const ANY: &[&str] = &["any"];
const STUDENT: &[&str] = &["student"];
const GAMER: &[&str] = &["gamer"];
const WORK_STUDENT: &[&str] = &["work", "student"];

const T_WARNING80: &[CopyTrigger] = &[Warning80];
const T_FIVEMINLEFT: &[CopyTrigger] = &[FiveMinLeft];
const T_LIMIT: &[CopyTrigger] = &[LimitReached];
const T_THIRDOPEN: &[CopyTrigger] = &[ThirdOpenIn10Min];
const T_THIRDOPEN_REOPEN: &[CopyTrigger] = &[ThirdOpenIn10Min, ReopenAfterLimit];
const T_REOPEN: &[CopyTrigger] = &[ReopenAfterLimit];
const T_RESTART: &[CopyTrigger] = &[NextDayRestart];
const T_WIN: &[CopyTrigger] = &[PositiveWin];

/// The starter library's `any` check-in lines fire on any standard trigger;
/// in this crate they are attached to every standard trigger except the
/// restart, whose pool stays dedicated to restart copy.
const T_STANDARD_CHECKIN: &[CopyTrigger] = &[
    Warning80,
    FiveMinLeft,
    LimitReached,
    ThirdOpenIn10Min,
    ReopenAfterLimit,
];

macro_rules! line {
    ($id:literal, $level:literal, $triggers:expr, $tags:expr, $template:literal, $fallback:literal $(,)?) => {
        NudgeLine {
            id: $id,
            level: $level,
            triggers: $triggers,
            tags: $tags,
            template: $template,
            fallback: $fallback,
        }
    };
    ($id:literal, $level:literal, $triggers:expr, $tags:expr, $template:literal $(,)?) => {
        NudgeLine {
            id: $id,
            level: $level,
            triggers: $triggers,
            tags: $tags,
            template: $template,
            // Slot-free lines still carry a non-empty fallback; it is the text itself.
            fallback: $template,
        }
    };
}

pub(crate) static BUILTIN_EN: &[NudgeLine] = &[
    // ---------------------------------------------------------------- Quiet
    line!(
        "quiet.warning80.01",
        0,
        T_WARNING80,
        ANY,
        "Quiet mode — {site}: {used} of {limit} used today. Dashboard only.",
        "Today's usage and limit are on the dashboard. Quiet mode."
    ),
    line!(
        "quiet.left5.01",
        0,
        T_FIVEMINLEFT,
        ANY,
        "{site}: {remaining} left of today's {limit}.",
        "Time left on today's limit is on the dashboard."
    ),
    line!(
        "quiet.limit.01",
        0,
        T_LIMIT,
        ANY,
        "Limit reached on {site}: {used} of {limit}. Logged; no interruption.",
        "Today's limit is reached. Logged; no interruption."
    ),
    line!(
        "quiet.thirdopen.01",
        0,
        T_THIRDOPEN,
        ANY,
        "{site}: {opens} opens in {window} min. Counted; no nudge sent.",
        "Open counts are on the dashboard. Counted; no nudge sent."
    ),
    line!(
        "quiet.reopen.01",
        0,
        T_REOPEN,
        ANY,
        "Over the limit on {site} by {over}. Quiet mode: logged, nothing sent.",
        "Over today's limit. Quiet mode: logged, nothing sent."
    ),
    line!(
        "quiet.restart.01",
        0,
        T_RESTART,
        ANY,
        "New day. {site} starts fresh at {limit}. Quiet mode: nothing sent.",
        "New day. Today's limit starts fresh. Quiet mode: nothing sent."
    ),
    // --------------------------------------------------------------- Gentle
    line!(
        "gentle.warning80.01",
        1,
        T_WARNING80,
        ANY,
        "You're at {used} of {limit} on {site} today, with {remaining} left. Want to start wrapping up?",
        "You're near today's limit. Want to start wrapping up?"
    ),
    line!(
        "gentle.warning80.02",
        1,
        T_WARNING80,
        STUDENT,
        "Exam season: {site} has used {used} of {limit}. Want to wrap up this bit while it's still your call?",
        "Exam season and you're near today's limit. Want to wrap up while it's still your call?"
    ),
    line!(
        "gentle.warning80.03",
        1,
        T_WARNING80,
        ANY,
        "{remaining} before you hit today's {limit} on {site}. Anything worth finishing first?",
        "You're close to today's limit. Anything worth finishing first?"
    ),
    line!(
        "gentle.left5.01",
        1,
        T_FIVEMINLEFT,
        ANY,
        "Five minutes left on {site}. A good moment to finish a thought, not start something new.",
        "Five minutes left. A good moment to finish a thought, not start something new."
    ),
    line!(
        "gentle.left5.02",
        1,
        T_FIVEMINLEFT,
        ANY,
        "{remaining} on {site}. Want to pick a stopping point now, while it's still your idea?",
        "A few minutes left. Want to pick a stopping point now, while it's still your idea?"
    ),
    line!(
        "gentle.thirdopen.01",
        1,
        T_THIRDOPEN,
        ANY,
        "That's {opens} opens of {site} in {window} min. Quick check: break, research, or drifting?",
        "That's a few quick opens. Break, research, or drifting?"
    ),
    line!(
        "gentle.thirdopen.02",
        1,
        T_THIRDOPEN,
        ANY,
        "Visits to {site} in {window} min: {opens}. No trouble — what's the plan for this one?",
        "A few visits in a few minutes. No trouble — what's the plan for this one?"
    ),
    line!(
        "gentle.thirdopen.03",
        1,
        T_THIRDOPEN_REOPEN,
        ANY,
        "Just noticing: {minutes} min on {site} this visit. Nothing urgent — carry on, or come back when you're ready.",
        "Just noticing you've been here a while. Nothing urgent — carry on, or come back when you're ready."
    ),
    line!(
        "gentle.thirdopen.04",
        1,
        T_THIRDOPEN,
        ANY,
        "Small check-in: are you getting what you came to {site} for?",
        "Small check-in: are you getting what you came here for?"
    ),
    line!(
        "gentle.limit.01",
        1,
        T_LIMIT,
        ANY,
        "{site} is at its {limit} for today. No drama — want to close it, or take five on purpose?",
        "That's today's limit. No drama — want to close it, or take five on purpose?"
    ),
    line!(
        "gentle.limit.02",
        1,
        T_LIMIT,
        ANY,
        "That's {used} on {site} — today's {limit}. Back to {task}, or stop here?",
        "That's today's limit. Back to your task, or stop here?"
    ),
    line!(
        "gentle.reopen.01",
        1,
        T_REOPEN,
        ANY,
        "{site} again? No judgment — just checking whether this is still the plan.",
        "Back again? No judgment — just checking whether this is still the plan."
    ),
    line!(
        "gentle.reopen.02",
        1,
        T_REOPEN,
        ANY,
        "You're {over} past your {site} limit. Still want to be here, or ready to head back?",
        "You're past today's limit. Still want to be here, or ready to head back?"
    ),
    line!(
        "gentle.reopen.03",
        1,
        T_REOPEN,
        ANY,
        "If {site} is work today, carry on. If it's a break — is it the break you wanted?",
        "If this is work today, carry on. If it's a break — is it the break you wanted?"
    ),
    line!(
        "gentle.any.01",
        1,
        T_STANDARD_CHECKIN,
        ANY,
        "Hmm — {site} is open and {task} is waiting. What's the plan from here?",
        "Hmm — this is open and your task is waiting. What's the plan from here?"
    ),
    line!(
        "gentle.any.02",
        1,
        T_STANDARD_CHECKIN,
        ANY,
        "Hey — nudge {nudge_count} today, and a gentle one: is {site} still where you meant to be?",
        "Hey. Is this still where you meant to be right now?"
    ),
    line!(
        "gentle.any.03",
        1,
        T_STANDARD_CHECKIN,
        ANY,
        "You said you'd spend today on {task}. Does {site} count as part of it, or a break?",
        "Does this count as part of today's task, or a break? Both are allowed answers."
    ),
    line!(
        "gentle.restart.01",
        1,
        T_RESTART,
        ANY,
        "You're back. No lecture, no replay of yesterday. What's the first thing you'll finish today?"
    ),
    line!(
        "gentle.restart.02",
        1,
        T_RESTART,
        ANY,
        "New day. Yesterday's numbers are yesterday's. Start with the smallest next step on {task}.",
        "New day. Yesterday's numbers are yesterday's. Start with the smallest next step."
    ),
    line!(
        "gentle.restart.03",
        1,
        T_RESTART,
        ANY,
        "Fresh start. The slate is new, and so is the limit. Want to ease in with 10 focused minutes on {task}?",
        "Fresh start. The slate is new, and so is the limit. Want to ease in with 10 focused minutes?"
    ),
    line!(
        "gentle.restart.04",
        1,
        T_RESTART,
        ANY,
        "First open of the day on {site}. Yesterday is closed; this tab is new. What's the plan?",
        "First open of the day. Yesterday is closed; this one is new. What's the plan?"
    ),
    line!(
        "gentle.restart.05",
        1,
        T_RESTART,
        ANY,
        "New day, clean page. Yesterday stays yesterday — just one small step on {task} when you're ready.",
        "New day, clean page. Yesterday stays yesterday — just one small step when you're ready."
    ),
    line!(
        "gentle.restart.06",
        1,
        T_RESTART,
        ANY,
        "Morning. Yesterday's limit is closed and today's is fresh. Want to start with {task} before {site}?",
        "Morning. Yesterday's limit is closed and today's is fresh. Want to start with your task before anything else?"
    ),
    line!(
        "gentle.restart.07",
        1,
        T_RESTART,
        ANY,
        "Back for a new day. Nothing to make up for — pick up {task} where you left it.",
        "Back for a new day. Nothing to make up for — pick up your task where you left it."
    ),
    line!(
        "gentle.restart.08",
        1,
        T_RESTART,
        ANY,
        "Clean slate. {site} starts at zero and {task} gets first claim. Where do you start?",
        "Clean slate. Today starts at zero and your task gets first claim. Where do you start?"
    ),
    // Positive / win lines (level 1, PositiveWin trigger)
    line!(
        "gentle.win.01",
        1,
        T_WIN,
        ANY,
        "You closed {site} with {remaining} still on the clock. That's a clean exit.",
        "You closed it with time still on the clock. That's a clean exit."
    ),
    line!(
        "gentle.win.02",
        1,
        T_WIN,
        ANY,
        "You left {site} early, and nothing online noticed. That's exactly the point.",
        "You left early, and nothing online noticed. That's exactly the point."
    ),
    line!(
        "gentle.win.03",
        1,
        T_WIN,
        ANY,
        "The {remaining} you didn't spend on {site} is yours again. Quietly well done.",
        "The time you didn't spend on this is yours again. Quietly well done."
    ),
    line!(
        "gentle.win.04",
        1,
        T_WIN,
        ANY,
        "The 80% nudge never got its moment — you were already done."
    ),
    line!(
        "gentle.win.05",
        1,
        T_WIN,
        GAMER,
        "{app} closed with {remaining} left in the budget. Leaving on time is a skill.",
        "Closed with time left in the budget. Leaving on time is a skill."
    ),
    line!(
        "gentle.win.06",
        1,
        T_WIN,
        ANY,
        "You used {used} of your {limit} on {site} today and stopped on your own. That's the goal working as intended.",
        "You stopped under today's limit on your own. That's the goal working as intended."
    ),
    line!(
        "gentle.win.07",
        1,
        T_WIN,
        ANY,
        "Under today's limit on {site}, with time to spare. That's a kept day.",
        "Under today's limit with time to spare. That's a kept day."
    ),
    line!(
        "gentle.win.08",
        1,
        T_WIN,
        ANY,
        "{site} stayed under {limit} today. No parade — just a note that it counts.",
        "It stayed under today's limit. No parade — just a note that it counts."
    ),
    line!(
        "gentle.win.09",
        1,
        T_WIN,
        ANY,
        "Back at {task} after {minutes} min away. The return is the part that counts.",
        "Back at your task after a short detour. The return is the part that counts."
    ),
    line!(
        "gentle.win.10",
        1,
        T_WIN,
        ANY,
        "You noticed the drift and came back on your own. That's the skill this is here to support."
    ),
    line!(
        "gentle.win.11",
        1,
        T_WIN,
        ANY,
        "You keep coming back to {task} today. Returning is a habit too.",
        "You keep coming back to your task today. Returning is a habit too."
    ),
    line!(
        "gentle.win.12",
        1,
        T_WIN,
        ANY,
        "You said no to the tab and yes to {task}. No medal — just a note that it counts.",
        "You said no to the tab and yes to your task. No medal — just a note that it counts."
    ),
    line!(
        "gentle.win.13",
        1,
        T_WIN,
        STUDENT,
        "{task} got {minutes} min of your attention with {site} closed. That's a good trade.",
        "Your task got your attention with this closed. That's a good trade."
    ),
    line!(
        "gentle.win.14",
        1,
        T_WIN,
        WORK_STUDENT,
        "Focus block done: {focus_start}–{focus_end}. You can put that on the record.",
        "Focus block done. You can put that on the record."
    ),
    line!(
        "gentle.win.15",
        1,
        T_WIN,
        WORK_STUDENT,
        "Block complete: {focus_start}–{focus_end}. The rest of the day is yours.",
        "Block complete. The rest of the day is yours."
    ),
    // ---------------------------------------------------------------- Coach
    line!(
        "coach.warning80.01",
        2,
        T_WARNING80,
        ANY,
        "You named {task} as today's focus. {site} is at {used} of {limit}. What's the next step on {task}?",
        "You're near today's limit. What's the next step on the thing you said mattered today?"
    ),
    line!(
        "coach.warning80.02",
        2,
        T_WARNING80,
        ANY,
        "{site}: {used} of {limit} spent, {remaining} left. What would make stopping at the limit easy?",
        "You're near today's limit. What would make stopping at the limit easy?"
    ),
    line!(
        "coach.warning80.03",
        2,
        T_WARNING80,
        STUDENT,
        "Exam week: {site} has used {used} of {limit}. How many more minutes can it afford today?",
        "Exam week and you're near today's limit. How many more minutes can this afford today?"
    ),
    line!(
        "coach.left5.01",
        2,
        T_FIVEMINLEFT,
        ANY,
        "{remaining} left on {site}. Decide now: finish up, take 5, or stop for today?",
        "A few minutes left. Decide now: finish up, take 5, or stop for today?"
    ),
    line!(
        "coach.left5.02",
        2,
        T_FIVEMINLEFT,
        ANY,
        "Five minutes on the {site} clock. What's the one thing worth finishing before it hits zero?",
        "Five minutes left on the clock. What's the one thing worth finishing before it hits zero?"
    ),
    line!(
        "coach.limit.01",
        2,
        T_LIMIT,
        ANY,
        "That's your {limit} on {site} for today. Close it, take 5, or call it done?",
        "That's today's limit. Close it, take 5, or call it done?"
    ),
    line!(
        "coach.limit.02",
        2,
        T_LIMIT,
        ANY,
        "Limit reached: {used} on {site}. What's the smallest next step on {task}?",
        "Limit reached. What's the smallest next step on your task?"
    ),
    line!(
        "coach.limit.03",
        2,
        T_LIMIT,
        ANY,
        "You're at {used} on {site}, today's {limit}. You don't have to decide forever — just the next 10 minutes.",
        "You're at today's limit. You don't have to decide forever — just the next 10 minutes."
    ),
    line!(
        "coach.limit.04",
        2,
        T_LIMIT,
        STUDENT,
        "{task} and {site} are both open. Which one gets the next 20 minutes?",
        "Your task and this are both open. Which one gets the next 20 minutes?"
    ),
    line!(
        "coach.thirdopen.01",
        2,
        T_THIRDOPEN,
        ANY,
        "Open number {opens} on {site} in {window} min. Habit, boredom, or a purpose?",
        "A few quick opens in a row. Habit, boredom, or a purpose?"
    ),
    line!(
        "coach.thirdopen.02",
        2,
        T_THIRDOPEN,
        ANY,
        "{opens} opens of {site} in {window} min. If it's for work, name the reason in three words.",
        "A few quick opens in a row. If it's for work, name the reason in three words."
    ),
    line!(
        "coach.reopen.01",
        2,
        T_REOPEN,
        ANY,
        "You chose to keep going. What happens in the next 10 minutes on {site}?",
        "You chose to keep going. What happens in the next 10 minutes?"
    ),
    line!(
        "coach.reopen.02",
        2,
        T_REOPEN,
        ANY,
        "Back on {site} after your limit. What made it hard to stay away just now?",
        "Back after your limit. What made it hard to stay away just now?"
    ),
    line!(
        "coach.reopen.03",
        2,
        T_REOPEN,
        ANY,
        "{over} over on {site} today. What's the one thing that would let you close it after this?",
        "You're well past today's limit. What's the one thing that would let you close it after this?"
    ),
    line!(
        "coach.reopen.04",
        2,
        T_REOPEN,
        ANY,
        "You're {over} over on {site}. Stop here for today, or set a hard stop time now?",
        "You're well over today's limit. Stop here for today, or set a hard stop time now?"
    ),
    line!(
        "coach.reopen.05",
        2,
        T_REOPEN,
        ANY,
        "Ten minutes from now, what would make you glad you closed {site} when you did?",
        "Ten minutes from now, what would make you glad you closed this now?"
    ),
    line!(
        "coach.any.01",
        2,
        T_STANDARD_CHECKIN,
        ANY,
        "You said {task} was the priority. Does {site} help it, or postpone it?",
        "Does this help the priority you named today, or postpone it?"
    ),
    line!(
        "coach.any.02",
        2,
        T_STANDARD_CHECKIN,
        ANY,
        "If the next time you reach for {site} you did one small step on {task} instead — what would that step be?",
        "If you did one small step on your task instead of opening this, what would that step be?"
    ),
    line!(
        "coach.restart.01",
        2,
        T_RESTART,
        ANY,
        "New day, clean slate. What's the one thing {task} needs from you before {site} gets a turn?",
        "New day, clean slate. What's the one thing your task needs from you before this gets a turn?"
    ),
    line!(
        "coach.restart.02",
        2,
        T_RESTART,
        ANY,
        "{site} opens with a fresh {limit} today. What do you want finished before it runs down?",
        "Today opens with a fresh limit. What do you want finished before it runs down?"
    ),
];
