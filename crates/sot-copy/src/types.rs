//! Core value types for nudge copy.

/// Hard maximum length, in Unicode scalar values, for a template or fallback.
pub const MAX_LINE_CHARS: usize = 160;

/// Alpha tone levels.
///
/// The slim alpha uses three voices: Quiet (0), Gentle (1, the default) and
/// Coach (2). Snarky and Savage are not part of this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Level {
    /// Level 0: factual numbers only; dashboard and render API, never a card.
    Quiet = 0,
    /// Level 1: warm, curious, asks instead of tells.
    Gentle = 1,
    /// Level 2: reflective, goal-anchored, asks for a small next step.
    Coach = 2,
}

impl Level {
    /// Every alpha level, from Quiet to Coach.
    pub const ALL: [Level; 3] = [Level::Quiet, Level::Gentle, Level::Coach];

    /// The level as its wire value (`0..=2`).
    pub const fn as_u8(self) -> u8 {
        self as u8
    }

    /// Converts a wire value to a level; anything above 2 is rejected.
    pub const fn from_u8(level: u8) -> Option<Self> {
        match level {
            0 => Some(Level::Quiet),
            1 => Some(Level::Gentle),
            2 => Some(Level::Coach),
            _ => None,
        }
    }
}

/// The verified local event that asks for a nudge line.
///
/// The first six variants are the standard triggers in engine priority order.
/// [`CopyTrigger::PositiveWin`] is the positive/recovery family: it always
/// draws from level 1 win lines, whatever valid level the caller passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CopyTrigger {
    /// Usage reached 80% of a daily limit.
    Warning80,
    /// Five minutes remain on the daily limit.
    FiveMinLeft,
    /// Usage reached the daily limit.
    LimitReached,
    /// The target was opened for the third time within ten minutes.
    ThirdOpenIn10Min,
    /// The target was opened again after its limit had been reached.
    ReopenAfterLimit,
    /// First open on a day after an over-limit day.
    NextDayRestart,
    /// A positive outcome, such as leaving early or returning to task.
    PositiveWin,
}

impl CopyTrigger {
    /// The six standard triggers, in priority order (no [`CopyTrigger::PositiveWin`]).
    pub const STANDARD: [CopyTrigger; 6] = [
        CopyTrigger::Warning80,
        CopyTrigger::FiveMinLeft,
        CopyTrigger::LimitReached,
        CopyTrigger::ThirdOpenIn10Min,
        CopyTrigger::ReopenAfterLimit,
        CopyTrigger::NextDayRestart,
    ];

    /// Every trigger: the six standard triggers, then [`CopyTrigger::PositiveWin`].
    pub const ALL: [CopyTrigger; 7] = [
        CopyTrigger::Warning80,
        CopyTrigger::FiveMinLeft,
        CopyTrigger::LimitReached,
        CopyTrigger::ThirdOpenIn10Min,
        CopyTrigger::ReopenAfterLimit,
        CopyTrigger::NextDayRestart,
        CopyTrigger::PositiveWin,
    ];
}

/// Values the engine already knows at the moment a nudge fires.
///
/// Every slot is optional and every value is a preformatted string: durations
/// such as `42m` or `1h 10m`, clock times such as `23:42`, and plain counts.
/// If a template needs a slot that is `None`, the whole line renders its
/// fallback instead of a partial sentence. A `Some("")` value counts as
/// present and is substituted as-is.
///
/// Build one with [`RenderContext::new`] and the `with_*` methods, or set the
/// public fields directly.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderContext {
    /// User-facing site label, never a path or URL (for example `YouTube`).
    pub site: Option<String>,
    /// App or game display label (for example `Discord` or `Steam`).
    pub app: Option<String>,
    /// User-entered focus label for today or this block (for example `the Q4 report`).
    pub task: Option<String>,
    /// Time used today, preformatted (for example `42m`).
    pub used: Option<String>,
    /// Daily limit, preformatted (for example `1h`).
    pub limit: Option<String>,
    /// Time left on today's limit, preformatted (for example `18m`).
    pub remaining: Option<String>,
    /// Time past the limit, preformatted (for example `15m`).
    pub over: Option<String>,
    /// Number of opens in the window, as a plain count (for example `3`).
    pub opens: Option<String>,
    /// Length of the open window in minutes, as a plain count (for example `10`).
    pub window: Option<String>,
    /// Minutes for this visit or since the last stop, as a plain count.
    pub minutes: Option<String>,
    /// Engine-formatted clock time (for example `23:42`).
    pub time: Option<String>,
    /// Focus-block start clock time (for example `09:30`).
    pub focus_start: Option<String>,
    /// Focus-block end clock time (for example `11:00`).
    pub focus_end: Option<String>,
    /// One-based count of visible nudges delivered today.
    pub nudge_count: Option<String>,
}

impl RenderContext {
    /// An empty context: every slot is `None`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets [`RenderContext::site`].
    pub fn with_site(mut self, value: impl Into<String>) -> Self {
        self.site = Some(value.into());
        self
    }

    /// Sets [`RenderContext::app`].
    pub fn with_app(mut self, value: impl Into<String>) -> Self {
        self.app = Some(value.into());
        self
    }

    /// Sets [`RenderContext::task`].
    pub fn with_task(mut self, value: impl Into<String>) -> Self {
        self.task = Some(value.into());
        self
    }

    /// Sets [`RenderContext::used`].
    pub fn with_used(mut self, value: impl Into<String>) -> Self {
        self.used = Some(value.into());
        self
    }

    /// Sets [`RenderContext::limit`].
    pub fn with_limit(mut self, value: impl Into<String>) -> Self {
        self.limit = Some(value.into());
        self
    }

    /// Sets [`RenderContext::remaining`].
    pub fn with_remaining(mut self, value: impl Into<String>) -> Self {
        self.remaining = Some(value.into());
        self
    }

    /// Sets [`RenderContext::over`].
    pub fn with_over(mut self, value: impl Into<String>) -> Self {
        self.over = Some(value.into());
        self
    }

    /// Sets [`RenderContext::opens`].
    pub fn with_opens(mut self, value: impl Into<String>) -> Self {
        self.opens = Some(value.into());
        self
    }

    /// Sets [`RenderContext::window`].
    pub fn with_window(mut self, value: impl Into<String>) -> Self {
        self.window = Some(value.into());
        self
    }

    /// Sets [`RenderContext::minutes`].
    pub fn with_minutes(mut self, value: impl Into<String>) -> Self {
        self.minutes = Some(value.into());
        self
    }

    /// Sets [`RenderContext::time`].
    pub fn with_time(mut self, value: impl Into<String>) -> Self {
        self.time = Some(value.into());
        self
    }

    /// Sets [`RenderContext::focus_start`].
    pub fn with_focus_start(mut self, value: impl Into<String>) -> Self {
        self.focus_start = Some(value.into());
        self
    }

    /// Sets [`RenderContext::focus_end`].
    pub fn with_focus_end(mut self, value: impl Into<String>) -> Self {
        self.focus_end = Some(value.into());
        self
    }

    /// Sets [`RenderContext::nudge_count`].
    pub fn with_nudge_count(mut self, value: impl Into<String>) -> Self {
        self.nudge_count = Some(value.into());
        self
    }

    /// Looks up a slot by its allowlisted placeholder name.
    pub(crate) fn slot(&self, name: &str) -> Option<&str> {
        match name {
            "site" => self.site.as_deref(),
            "app" => self.app.as_deref(),
            "task" => self.task.as_deref(),
            "used" => self.used.as_deref(),
            "limit" => self.limit.as_deref(),
            "remaining" => self.remaining.as_deref(),
            "over" => self.over.as_deref(),
            "opens" => self.opens.as_deref(),
            "window" => self.window.as_deref(),
            "minutes" => self.minutes.as_deref(),
            "time" => self.time.as_deref(),
            "focus_start" => self.focus_start.as_deref(),
            "focus_end" => self.focus_end.as_deref(),
            "nudge_count" => self.nudge_count.as_deref(),
            _ => None,
        }
    }
}

/// One entry in a nudge pack.
///
/// Packs are data, not code. A template may contain only allowlisted `{slot}`
/// placeholders from [`crate::ALLOWED_PLACEHOLDERS`]; its fallback is plain
/// text with no placeholders and replaces the whole message when any needed
/// slot is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NudgeLine {
    /// Stable line id, unique within the pack (for example `gentle.warning80.01`).
    pub id: &'static str,
    /// Delivery tone: 0 Quiet, 1 Gentle or 2 Coach. Win and recovery lines use 1.
    pub level: u8,
    /// Triggers this line may fire on.
    pub triggers: &'static [CopyTrigger],
    /// Context tags. `any` fits every context; `student`, `work`, `gamer` and
    /// `late_night` mark context-specific copy.
    pub tags: &'static [&'static str],
    /// Text with allowlisted `{slot}` placeholders.
    pub template: &'static str,
    /// Placeholder-free text used when any slot in `template` is missing.
    pub fallback: &'static str,
}

/// The result of rendering one line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rendered {
    /// Id of the selected line. A fallback still counts as a delivery of this id.
    pub id: &'static str,
    /// Final plain text: the filled template, or the fallback as a whole.
    pub text: String,
    /// True when a needed slot was missing and `text` is the line's fallback.
    pub used_fallback: bool,
}
