//! Pure, deterministic Settings model helpers and layout. No Win32 calls live
//! here.
//!
//! All geometry is in physical pixels for a DPI `scale` (`dpi / 96.0`). Design
//! tokens are in DIP (100% scale) and scaled with [`crate::layout::px`]. Text
//! widths use the conservative character table from [`crate::layout`], so GDI
//! text drawn later never overflows the boxes computed here.

use std::fmt;

use crate::layout::{Rect, TextLine, px, sanitize_scale, text_width_px, wrap_text};
use crate::settings::{SettingsModel, SettingsRule, SettingsTargetKind};
use crate::today_layout::{TextSlot, ellipsize};

// ----- Copy (shared by layout, painting, tests) ------------------------------

pub const BRAND_NAME: &str = "StillOnTask";
pub const BRAND_SUFFIX: &str = "/ Settings";
pub const SIDEBAR_CAPTION: &str = "SETTINGS";
pub const SIDEBAR_FOOTER: &str = "MIT · local-only";
pub const SAVE_LABEL: &str = "Save";
pub const CLOSE_LABEL: &str = "Close";
pub const ADD_RULE_LABEL: &str = "+ Add rule";
pub const EMPTY_RULES_TEXT: &str = "No rules yet — add one to start.";
pub const QUIET_HOURS_HELPER: &str = "Cap the tone during a daily window.";
pub const QUIET_MAX_LABEL: &str = "Max tone in quiet hours";
pub const IDLE_HELPER: &str = "Counts as away after this much keyboard/mouse inactivity.";
pub const AUTOSTART_HELPER: &str =
    "Off by default. Adds StillOnTask to your per-user startup apps.";
pub const DEFAULT_TONE_HELPER: &str = "Used for new rules that don't set their own tone.";
pub const CONFIG_PATH_DISPLAY: &str = r"%LOCALAPPDATA%\StillOnTask\config.toml";
pub const CONFIG_NOTE: &str = "Edits here rewrite the rules in config.toml when you press Save. Comments in the file are not preserved.";
pub const GROUPS_HELPER: &str = "Read-only names from [groups] in config.toml.";
pub const DISCARD_TITLE: &str = "Discard unsaved changes?";
pub const DISCARD_BODY: &str = "Your edits will be lost.";
pub const KEEP_EDITING_LABEL: &str = "Keep editing";
pub const DISCARD_LABEL: &str = "Discard";
pub const TARGET_PLACEHOLDER_APP: &str = "discord.exe";
pub const TARGET_PLACEHOLDER_SITE: &str = "youtube.com";
pub const TARGET_PLACEHOLDER_GROUP: &str = "Select a group";

// ----- Model limits and labels ----------------------------------------------

pub const MAX_TARGET_CHARS: usize = 64;
pub const LIMIT_STEP_MIN: u32 = 5;
pub const LIMIT_MIN_MIN: u32 = 1;
pub const LIMIT_MAX_MIN: u32 = 720;
pub const DEFAULT_RULE_LIMIT_MIN: u32 = 30;
pub const DEFAULT_RULE_TARGET: &str = "example.com";
pub const IDLE_STEP_SEC: i32 = 15;
pub const IDLE_MIN_SEC: u32 = 15;
pub const IDLE_MAX_SEC: u32 = 900;
pub const QUIET_STEP_MIN: i32 = 15;
pub const MINUTES_PER_DAY: u16 = 1440;
pub const ALL_WEEKDAYS: u8 = 0x7F;
pub const MAX_TONE_LEVEL: u8 = 4;
/// Tone segments always shown for a rule (Quiet, Gentle, Coach).
pub const BASE_TONE_SEGMENTS: usize = 3;
pub const TONE_NAMES: [&str; 5] = ["Quiet", "Gentle", "Coach", "Snarky", "Savage"];
pub const WEEKDAY_LABELS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];

// ----- Layout tokens (DIP) ---------------------------------------------------

pub const DEFAULT_WIDTH_DIP: i32 = 780;
pub const DEFAULT_HEIGHT_DIP: i32 = 600;
pub const MIN_WIDTH_DIP: i32 = 660;
pub const MIN_HEIGHT_DIP: i32 = 500;

pub const HEADER_HEIGHT_DIP: i32 = 64;
pub const HEADER_PAD_X_DIP: i32 = 24;
pub const SIDEBAR_WIDTH_DIP: i32 = 190;
pub const SIDEBAR_PAD_X_DIP: i32 = 14;
pub const NAV_ITEM_HEIGHT_DIP: i32 = 38;
pub const NAV_ITEM_GAP_DIP: i32 = 4;

pub const PANE_PAD_X_DIP: i32 = 26;
pub const PANE_PAD_TOP_DIP: i32 = 20;
pub const PANE_PAD_BOTTOM_DIP: i32 = 18;
pub const TAB_HEADER_HEIGHT_DIP: i32 = 34;
pub const TAB_HEADER_GAP_DIP: i32 = 14;
pub const BANNER_GAP_DIP: i32 = 14;
pub const BANNER_PAD_X_DIP: i32 = 12;
pub const BANNER_PAD_Y_DIP: i32 = 10;
pub const BANNER_MAX_LINES: usize = 3;

pub const BUTTON_HEIGHT_DIP: i32 = 30;
pub const BUTTON_RADIUS_DIP: i32 = 15;
pub const BUTTON_PAD_X_DIP: i32 = 16;
pub const BUTTON_GAP_DIP: i32 = 8;
pub const BUTTON_FONT_DIP: i32 = 12;

pub const CARD_RADIUS_DIP: i32 = 12;
pub const CARD_PAD_DIP: i32 = 14;
pub const SECTION_PAD_DIP: i32 = 18;
pub const CARD_GAP_DIP: i32 = 12;
pub const SECTION_GAP_DIP: i32 = 14;

pub const RULE_ROW1_HEIGHT_DIP: i32 = 28;
pub const RULE_ROW2_HEIGHT_DIP: i32 = 26;
pub const RULE_ROW1_GAP_DIP: i32 = 10;
pub const RULE_ROW_GAP_DIP: i32 = 8;
pub const RULE_CARD_HEIGHT_DIP: i32 = 126;
pub const BADGE_WIDTH_DIP: i32 = 56;
pub const BADGE_HEIGHT_DIP: i32 = 24;
pub const TOGGLE_WIDTH_DIP: i32 = 36;
pub const TOGGLE_HEIGHT_DIP: i32 = 20;
pub const SMALL_TOGGLE_WIDTH_DIP: i32 = 32;
pub const SMALL_TOGGLE_HEIGHT_DIP: i32 = 18;
pub const DELETE_SIZE_DIP: i32 = 26;
pub const STEPPER_BUTTON_DIP: i32 = 24;
pub const STEPPER_LIMIT_VALUE_DIP: i32 = 54;
pub const STEPPER_TIME_VALUE_DIP: i32 = 58;
pub const STEPPER_WIDE_VALUE_DIP: i32 = 64;
pub const CHIP_SIZE_DIP: i32 = 24;
pub const CHIP_GAP_DIP: i32 = 3;
pub const SEGMENT_HEIGHT_DIP: i32 = 26;
pub const SEGMENT_PAD_X_DIP: i32 = 10;
pub const FIELD_PAD_X_DIP: i32 = 10;

pub const MICRO_FONT_DIP: i32 = 11;
pub const BODY_FONT_DIP: i32 = 13;
pub const CONTROL_FONT_DIP: i32 = 12;
pub const CARD_TITLE_FONT_DIP: i32 = 15;
pub const PAGE_TITLE_FONT_DIP: i32 = 24;
pub const BRAND_FONT_DIP: i32 = 15;
pub const BRAND_SUFFIX_FONT_DIP: i32 = 14;
pub const OVERLAY_TITLE_FONT_DIP: i32 = 16;
pub const EMPTY_FONT_DIP: i32 = 13;
pub const MONO_FONT_DIP: i32 = 12;
/// Extra advance (in DIP) between characters of tracked uppercase micro labels.
pub const TRACKING_DIP: i32 = 1;

pub const SCROLLBAR_WIDTH_DIP: i32 = 6;
pub const SCROLLBAR_MIN_THUMB_DIP: i32 = 32;
pub const SCROLLBAR_RIGHT_INSET_DIP: i32 = 12;

pub const OVERLAY_WIDTH_DIP: i32 = 380;
pub const OVERLAY_PAD_DIP: i32 = 20;

/// Vertical advance of `font_px` at `percent` of the font size (rounded up).
fn line_height(font_px: i32, percent: i32) -> i32 {
    let font_px = font_px.max(1);
    ((font_px * percent.max(1) + 99) / 100).max(1)
}

fn lh_130(font_px: i32) -> i32 {
    line_height(font_px, 130)
}

fn lh_140(font_px: i32) -> i32 {
    line_height(font_px, 140)
}

/// Approximate advance width of `text` when drawn with `tracking_px` between
/// characters (used for the uppercase micro labels).
pub fn tracked_width_px(text: &str, font_px: i32, bold: bool, tracking_px: i32) -> i32 {
    let chars = text.chars().count() as i32;
    if chars == 0 {
        return 0;
    }
    text_width_px(text, font_px, bold) + tracking_px.max(0) * (chars - 1)
}

// ----- Target kind helpers ---------------------------------------------------

impl SettingsTargetKind {
    pub const ALL: [SettingsTargetKind; 3] = [
        SettingsTargetKind::App,
        SettingsTargetKind::Site,
        SettingsTargetKind::Group,
    ];

    /// Uppercase badge label (`APP`, `SITE`, `GROUP`).
    pub const fn label(self) -> &'static str {
        match self {
            SettingsTargetKind::App => "APP",
            SettingsTargetKind::Site => "SITE",
            SettingsTargetKind::Group => "GROUP",
        }
    }

    /// Placeholder for an empty target field.
    pub const fn placeholder(self) -> &'static str {
        match self {
            SettingsTargetKind::App => TARGET_PLACEHOLDER_APP,
            SettingsTargetKind::Site => TARGET_PLACEHOLDER_SITE,
            SettingsTargetKind::Group => TARGET_PLACEHOLDER_GROUP,
        }
    }

    /// Next kind in the click cycle: APP -> SITE -> GROUP -> APP. GROUP is
    /// skipped when the config has no groups.
    pub const fn next_kind(self, has_groups: bool) -> SettingsTargetKind {
        match self {
            SettingsTargetKind::App => SettingsTargetKind::Site,
            SettingsTargetKind::Site => {
                if has_groups {
                    SettingsTargetKind::Group
                } else {
                    SettingsTargetKind::App
                }
            }
            SettingsTargetKind::Group => SettingsTargetKind::App,
        }
    }
}

// ----- Formatting and stepping ----------------------------------------------

pub fn format_limit(min: u32) -> String {
    format!("{min} min")
}

/// 24-hour `HH:MM` for minutes since local midnight; wraps at 24 hours.
pub fn format_hhmm(minutes: u16) -> String {
    let m = minutes % MINUTES_PER_DAY;
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// `HH:00` for a logical day-reset hour (0..=23, wrapped).
pub fn format_reset_hour(hour: u8) -> String {
    format!("{:02}:00", hour % 24)
}

/// Idle threshold label: `"1 min"` for multiples of 60 seconds, else `"45 s"`.
pub fn format_idle(sec: u32) -> String {
    if sec > 0 && sec.is_multiple_of(60) {
        format!("{} min", sec / 60)
    } else {
        format!("{sec} s")
    }
}

/// Clamp a tone level to `0..=4`.
pub fn clamp_level(level: u8) -> u8 {
    level.min(MAX_TONE_LEVEL)
}

/// Display name of a tone level 0..=4.
pub fn tone_name(level: u8) -> &'static str {
    TONE_NAMES.get(level as usize).copied().unwrap_or("Tone")
}

/// Ceiling implied by a tone level and the "Sharper on reopen" flag.
pub fn ceiling_for(level: u8, escalate_on_reopen: bool) -> u8 {
    let level = clamp_level(level);
    if escalate_on_reopen {
        (level + 1).min(MAX_TONE_LEVEL)
    } else {
        level
    }
}

/// Number of tone segments to show: always Quiet/Gentle/Coach, plus Snarky
/// and Savage when an existing rule uses level 3 or 4 so it stays visible and
/// is never silently rewritten on load.
pub fn tone_segment_count(level: u8) -> usize {
    ((usize::from(level.min(MAX_TONE_LEVEL))) + 1).max(BASE_TONE_SEGMENTS)
}

/// Next daily limit after `delta` steps of [`LIMIT_STEP_MIN`] minutes in `1..=720`.
pub fn step_limit(current: u32, delta: i32) -> u32 {
    let next = i64::from(current) + i64::from(delta) * i64::from(LIMIT_STEP_MIN);
    next.clamp(i64::from(LIMIT_MIN_MIN), i64::from(LIMIT_MAX_MIN)) as u32
}

/// Idle threshold after `delta` steps of [`IDLE_STEP_SEC`] seconds in `15..=900`.
pub fn step_idle(current: u32, delta: i32) -> u32 {
    let next = i64::from(current) + i64::from(delta) * i64::from(IDLE_STEP_SEC);
    next.clamp(i64::from(IDLE_MIN_SEC), i64::from(IDLE_MAX_SEC)) as u32
}

/// Quiet-hours clock time after `delta` steps of [`QUIET_STEP_MIN`] minutes,
/// wrapping around midnight.
pub fn step_quiet_min(current: u16, delta: i32) -> u16 {
    let day = i64::from(MINUTES_PER_DAY);
    let next = (i64::from(current.min(MINUTES_PER_DAY - 1))
        + i64::from(delta) * i64::from(QUIET_STEP_MIN))
    .rem_euclid(day);
    (next % day) as u16
}

/// Logical day-reset hour after `delta` hours, wrapping 0..=23.
pub fn step_reset_hour(current: u8, delta: i32) -> u8 {
    (i64::from(current.min(23)) + i64::from(delta)).rem_euclid(24) as u8
}

// ----- Rule helpers ----------------------------------------------------------

impl SettingsRule {
    /// Whether weekday `day` (0 = Monday .. 6 = Sunday) is enabled.
    pub fn weekday_on(&self, day: u8) -> bool {
        day < 7 && (self.weekday_mask & (1 << day)) != 0
    }

    /// Toggle weekday `day`; returns `true` when the bit changed.
    pub fn toggle_weekday(&mut self, day: u8) -> bool {
        if day >= 7 {
            return false;
        }
        self.weekday_mask ^= 1 << day;
        true
    }

    /// Step the daily limit; returns `true` when the value changed.
    pub fn step_limit(&mut self, delta: i32) -> bool {
        let next = step_limit(self.limit_min, delta);
        let changed = next != self.limit_min;
        self.limit_min = next;
        changed
    }

    /// Select a base tone level and keep the ceiling consistent with
    /// `escalate_on_reopen`. Returns `true` when the rule changed.
    pub fn set_level(&mut self, level: u8) -> bool {
        let level = clamp_level(level);
        let ceiling = ceiling_for(level, self.escalate_on_reopen);
        let changed = self.level != level || self.ceiling != ceiling;
        self.level = level;
        self.ceiling = ceiling;
        changed
    }

    /// Toggle "Sharper on reopen" and keep the ceiling consistent. Returns
    /// `true` when the rule changed.
    pub fn set_escalate(&mut self, on: bool) -> bool {
        let ceiling = ceiling_for(self.level, on);
        let changed = self.escalate_on_reopen != on || self.ceiling != ceiling;
        self.escalate_on_reopen = on;
        self.ceiling = ceiling;
        changed
    }

    /// Tone segments shown for this rule (3..=5).
    pub fn tone_segment_count(&self) -> usize {
        tone_segment_count(self.level)
    }

    /// Text shown in the target field: the trimmed value, or a placeholder.
    pub fn target_display_text(&self) -> String {
        let value = self.target_value.trim();
        if value.is_empty() {
            self.target_kind.placeholder().to_string()
        } else {
            value.to_string()
        }
    }
}

// ----- Validation ------------------------------------------------------------

/// First validation problem found in a [`SettingsModel`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationError {
    /// Index into [`SettingsModel::rules`] when the problem belongs to a rule.
    pub rule_index: Option<usize>,
    pub message: String,
}

impl ValidationError {
    fn rule(index: usize, message: String) -> Self {
        Self {
            rule_index: Some(index),
            message,
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ValidationError {}

// ----- Model helpers ---------------------------------------------------------

impl SettingsModel {
    /// Validate the draft before saving: every rule needs a non-empty id that
    /// is unique, a non-empty (trimmed) target and a limit of at least 1.
    pub fn validate(&self) -> Result<(), ValidationError> {
        let mut seen: Vec<&str> = Vec::with_capacity(self.rules.len());
        for (index, rule) in self.rules.iter().enumerate() {
            let number = index + 1;
            let id = rule.id.trim();
            if id.is_empty() {
                return Err(ValidationError::rule(
                    index,
                    format!("Rule {number} needs an id."),
                ));
            }
            if seen.contains(&id) {
                return Err(ValidationError::rule(
                    index,
                    format!("Rule {number} has a duplicate id “{id}”."),
                ));
            }
            seen.push(id);
            if rule.target_value.trim().is_empty() {
                let what = if rule.target_kind == SettingsTargetKind::Group {
                    "group"
                } else {
                    "target"
                };
                return Err(ValidationError::rule(
                    index,
                    format!("Rule {number} needs a {what}."),
                ));
            }
            if rule.limit_min < LIMIT_MIN_MIN {
                return Err(ValidationError::rule(
                    index,
                    format!("Rule {number} needs a limit of at least 1 minute."),
                ));
            }
        }
        Ok(())
    }

    /// Next unused `rule-N` id (smallest N >= 1 not present in `rules`).
    pub fn next_rule_id(&self) -> String {
        let mut n = 1_usize;
        loop {
            let candidate = format!("rule-{n}");
            if !self.rules.iter().any(|rule| rule.id == candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    /// A new rule with the defaults requested by the product: site rule for
    /// `example.com`, 30 minutes, every weekday, the model's default tone,
    /// escalation off, enabled.
    pub fn new_rule(&self) -> SettingsRule {
        let level = clamp_level(self.default_level);
        SettingsRule {
            id: self.next_rule_id(),
            target_kind: SettingsTargetKind::Site,
            target_value: DEFAULT_RULE_TARGET.to_string(),
            limit_min: DEFAULT_RULE_LIMIT_MIN,
            weekday_mask: ALL_WEEKDAYS,
            level,
            ceiling: ceiling_for(level, false),
            escalate_on_reopen: false,
            enabled: true,
        }
    }

    /// Append a new default rule and return its index.
    pub fn add_rule(&mut self) -> usize {
        let rule = self.new_rule();
        self.rules.push(rule);
        self.rules.len() - 1
    }

    /// Remove the rule at `index`; returns `None` when out of bounds.
    pub fn remove_rule(&mut self, index: usize) -> Option<SettingsRule> {
        (index < self.rules.len()).then(|| self.rules.remove(index))
    }

    /// Cycle the target kind of rule `index`. Switching to `Group` selects the
    /// first group (or the next group when the current value already names
    /// one); `Group` is skipped when `group_names` is empty. Returns `true`
    /// when the rule changed.
    pub fn cycle_kind(&mut self, index: usize) -> bool {
        let SettingsModel {
            rules, group_names, ..
        } = self;
        let has_groups = !group_names.is_empty();
        let Some(rule) = rules.get_mut(index) else {
            return false;
        };
        let next = rule.target_kind.next_kind(has_groups);
        if next == rule.target_kind {
            return false;
        }
        rule.target_kind = next;
        if next == SettingsTargetKind::Group && !group_names.is_empty() {
            let pos = group_names
                .iter()
                .position(|name| name == &rule.target_value);
            rule.target_value = match pos {
                Some(p) => group_names[(p + 1) % group_names.len()].clone(),
                None => group_names[0].clone(),
            };
        }
        true
    }

    /// Cycle the target value of group rule `index` through `group_names`.
    /// Only applies to `Group` rules; returns `true` when the value changed.
    pub fn cycle_group(&mut self, index: usize) -> bool {
        let SettingsModel {
            rules, group_names, ..
        } = self;
        let Some(rule) = rules.get_mut(index) else {
            return false;
        };
        if rule.target_kind != SettingsTargetKind::Group || group_names.is_empty() {
            return false;
        }
        let pos = group_names
            .iter()
            .position(|name| name == &rule.target_value);
        let next = match pos {
            Some(p) => group_names[(p + 1) % group_names.len()].clone(),
            None => group_names[0].clone(),
        };
        let changed = next != rule.target_value;
        rule.target_value = next;
        changed
    }

    /// Tone segments shown for "Default tone for rules" (3..=5).
    pub fn default_tone_segment_count(&self) -> usize {
        tone_segment_count(self.default_level)
    }
}

// ----- Text-input helpers ----------------------------------------------------

fn is_printable(ch: char) -> bool {
    ch >= ' ' && ch != '\u{7f}' && !ch.is_control()
}

/// Insert one printable character into a target field. A pending select-all
/// is replaced first. Returns `true` when `value` changed.
pub fn input_insert_char(value: &mut String, ch: char, select_all: &mut bool) -> bool {
    if !is_printable(ch) {
        return false;
    }
    if *select_all {
        *select_all = false;
        value.clear();
    }
    if value.chars().count() >= MAX_TARGET_CHARS {
        return false;
    }
    value.push(ch);
    true
}

/// Backspace in a target field: clears everything when all text is selected,
/// otherwise removes the last character. Returns `true` when `value` changed.
pub fn input_backspace(value: &mut String, select_all: &mut bool) -> bool {
    if *select_all {
        *select_all = false;
        if value.is_empty() {
            return false;
        }
        value.clear();
        return true;
    }
    value.pop().is_some()
}

/// Paste into a single-line target field: control characters are stripped, the
/// result is trimmed, a pending select-all is replaced and the field is capped
/// at [`MAX_TARGET_CHARS`] characters. Returns `true` when `value` changed.
pub fn input_paste(value: &mut String, pasted: &str, select_all: &mut bool) -> bool {
    let clean: String = pasted.chars().filter(|ch| is_printable(*ch)).collect();
    let clean = clean.trim();
    if clean.is_empty() {
        return false;
    }
    if *select_all {
        *select_all = false;
        value.clear();
    }
    let room = MAX_TARGET_CHARS.saturating_sub(value.chars().count());
    if room == 0 {
        return false;
    }
    value.extend(clean.chars().take(room));
    true
}

/// Feed one UTF-16 code unit from `WM_CHAR` into a target field, assembling
/// surrogate pairs. Returns `true` when `value` changed.
pub fn push_utf16(
    value: &mut String,
    unit: u16,
    pending_high: &mut Option<u16>,
    select_all: &mut bool,
) -> bool {
    if let Some(high) = pending_high.take()
        && (0xDC00..=0xDFFF).contains(&unit)
    {
        let code = 0x1_0000 + ((u32::from(high) - 0xD800) << 10) + (u32::from(unit) - 0xDC00);
        return match char::from_u32(code) {
            Some(ch) => input_insert_char(value, ch, select_all),
            None => false,
        };
    }
    // A stray high surrogate was dropped; handle this unit normally.
    if (0xD800..=0xDBFF).contains(&unit) {
        *pending_high = Some(unit);
        return false;
    }
    match char::from_u32(u32::from(unit)) {
        Some(ch) => input_insert_char(value, ch, select_all),
        None => false,
    }
}

// ----- Status ----------------------------------------------------------------

/// Save/validation status shown next to the Save button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Draft matches the last loaded/saved model ("All changes saved").
    Clean,
    /// Draft has unsaved edits ("Unsaved changes").
    Dirty,
    /// The last save succeeded ("Saved").
    Saved,
    /// Save was attempted but the draft is invalid; the callback was not called.
    Invalid(ValidationError),
    /// The save callback returned `Err(message)` (or panicked).
    SaveError(String),
}

/// Colour family for a status line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusTone {
    Muted,
    Warning,
    Success,
    Danger,
}

impl Status {
    /// Text shown right-aligned in the header (the validation message for
    /// [`Status::Invalid`]).
    pub fn text(&self) -> String {
        match self {
            Status::Clean => "All changes saved".to_string(),
            Status::Dirty => "Unsaved changes".to_string(),
            Status::Saved => "Saved".to_string(),
            Status::Invalid(err) => err.message.clone(),
            Status::SaveError(_) => "Couldn't save".to_string(),
        }
    }

    pub fn tone(&self) -> StatusTone {
        match self {
            Status::Clean => StatusTone::Muted,
            Status::Dirty => StatusTone::Warning,
            Status::Saved => StatusTone::Success,
            Status::Invalid(_) | Status::SaveError(_) => StatusTone::Danger,
        }
    }

    /// Whether the Save button is painted as enabled (accent).
    pub fn save_enabled(&self) -> bool {
        matches!(self, Status::Dirty | Status::SaveError(_))
    }

    /// Whether clicking Save does anything: disabled-looking when clean, but
    /// still clickable when invalid so the user can retry after fixing a rule.
    pub fn save_clickable(&self) -> bool {
        matches!(
            self,
            Status::Dirty | Status::Invalid(_) | Status::SaveError(_)
        )
    }

    /// Wrapped inline error banner text (only for callback failures).
    pub fn banner(&self) -> Option<&str> {
        match self {
            Status::SaveError(message) => Some(message),
            _ => None,
        }
    }

    /// Rule index to highlight when validation failed on a rule.
    pub fn invalid_rule(&self) -> Option<usize> {
        match self {
            Status::Invalid(err) => err.rule_index,
            _ => None,
        }
    }
}

// ----- Tabs and actions ------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tab {
    Rules,
    Schedule,
    General,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Rules, Tab::Schedule, Tab::General];

    pub const fn label(self) -> &'static str {
        match self {
            Tab::Rules => "Rules",
            Tab::Schedule => "Schedule",
            Tab::General => "General",
        }
    }

    /// Index into per-tab state such as scroll offsets.
    pub const fn index(self) -> usize {
        match self {
            Tab::Rules => 0,
            Tab::Schedule => 1,
            Tab::General => 2,
        }
    }
}

/// One clickable target. Hit-testing returns the action for a client point;
/// the GUI thread applies it to the draft model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Nav(Tab),
    Save,
    Close,
    AddRule,
    /// Click on the kind badge: cycle APP/SITE/GROUP.
    Kind(usize),
    /// Click on the target field: focus the text input for App/Site, or cycle
    /// `group_names` for Group.
    FocusTarget(usize),
    ToggleEnabled(usize),
    DeleteRule(usize),
    /// Step the daily limit: `-1` or `+1`.
    LimitDelta(usize, i32),
    /// Toggle weekday 0..=6 (Monday..Sunday).
    Weekday(usize, u8),
    /// Select tone level 0..=4 on a rule.
    Tone(usize, u8),
    Escalate(usize),
    QuietEnabled,
    QuietStartDelta(i32),
    QuietEndDelta(i32),
    QuietMaxTone(u8),
    ResetHourDelta(i32),
    IdleDelta(i32),
    Autostart,
    DefaultTone(u8),
    ConfirmDiscard,
    ConfirmCancel,
}

impl Action {
    /// Actions that live inside the scrollable content viewport and are only
    /// hittable while inside [`PaneLayout::viewport`].
    pub fn is_scrollable_content(self) -> bool {
        !matches!(
            self,
            Action::Nav(_)
                | Action::Save
                | Action::Close
                | Action::AddRule
                | Action::ConfirmDiscard
                | Action::ConfirmCancel
        )
    }
}

// ----- Layout data -----------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonLayout {
    pub rect: Rect,
    pub enabled: bool,
    pub radius_px: i32,
}

/// Visual interaction state of a clickable button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BtnState {
    pub enabled: bool,
    pub hovered: bool,
    pub pressed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderLayout {
    pub rect: Rect,
    pub divider: Rect,
    pub dot: Rect,
    pub wordmark: TextSlot,
    pub suffix: TextSlot,
    pub status: TextSlot,
    pub save: ButtonLayout,
    pub save_clickable: bool,
    pub close: ButtonLayout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavItemLayout {
    pub tab: Tab,
    pub rect: Rect,
    pub selected: bool,
    pub icon_rect: Rect,
    pub label: TextSlot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SidebarLayout {
    pub rect: Rect,
    pub edge: Rect,
    pub caption: TextSlot,
    pub items: Vec<NavItemLayout>,
    pub footer: TextSlot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BannerLayout {
    /// Whole banner box (danger-tinted rounded rect).
    pub rect: Rect,
    pub lines: Vec<TextLine>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScrollbarLayout {
    pub track: Rect,
    pub thumb: Rect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneLayout {
    pub rect: Rect,
    pub title: TextSlot,
    /// Rules count badge; `rect` is the pill (text is drawn centered inside).
    pub count: Option<TextSlot>,
    pub add_rule: Option<ButtonLayout>,
    pub banner: Option<BannerLayout>,
    pub viewport: Rect,
    pub scrollbar: Option<ScrollbarLayout>,
    pub empty_text: Option<TextSlot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentLayout {
    pub level: u8,
    pub label: String,
    /// Outer hit/box rect of this segment.
    pub rect: Rect,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentedLayout {
    pub rect: Rect,
    pub segments: Vec<SegmentLayout>,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepperLayout {
    pub rect: Rect,
    pub minus: Rect,
    /// `value.rect` spans the value box between minus and plus.
    pub value: TextSlot,
    pub plus: Rect,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToggleLayout {
    pub rect: Rect,
    pub on: bool,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayChipLayout {
    pub day: u8,
    pub label: &'static str,
    pub rect: Rect,
    pub on: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleCardLayout {
    pub index: usize,
    pub rect: Rect,
    /// Kind badge; `rect` is the badge box, text drawn centered.
    pub badge: TextSlot,
    /// Target input box.
    pub target: Rect,
    /// Fitted display text (placeholder when empty) inside `target`.
    pub target_text: TextSlot,
    pub target_is_placeholder: bool,
    pub target_editable: bool,
    pub target_invalid: bool,
    pub enabled: ToggleLayout,
    pub delete: Rect,
    pub limit_label: TextSlot,
    pub limit_stepper: StepperLayout,
    pub limit_invalid: bool,
    pub escalate_label: TextSlot,
    pub escalate: ToggleLayout,
    pub weekdays: Vec<DayChipLayout>,
    pub tone: SegmentedLayout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduleLayout {
    /// Quiet hours, day reset and idle threshold cards, top to bottom.
    pub cards: Vec<Rect>,
    pub quiet_title: TextSlot,
    pub quiet_helper: TextSlot,
    pub quiet_toggle: ToggleLayout,
    pub quiet_start_label: TextSlot,
    pub quiet_start: StepperLayout,
    pub quiet_end_label: TextSlot,
    pub quiet_end: StepperLayout,
    pub quiet_max_label: TextSlot,
    pub quiet_max: SegmentedLayout,
    pub reset_title: TextSlot,
    pub reset_caption: TextSlot,
    pub reset_stepper: StepperLayout,
    pub idle_title: TextSlot,
    pub idle_stepper: StepperLayout,
    pub idle_helper: Vec<TextLine>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupsLayout {
    pub title: TextSlot,
    pub helper: TextSlot,
    /// Read-only group name chips (`rect` is the pill, text drawn centered).
    pub chips: Vec<TextSlot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneralLayout {
    /// Start-with-Windows, default tone, config file, optional groups card.
    pub cards: Vec<Rect>,
    pub autostart_title: TextSlot,
    pub autostart_helper: Vec<TextLine>,
    pub autostart: ToggleLayout,
    pub default_tone_title: TextSlot,
    pub default_tone_helper: Vec<TextLine>,
    pub default_tone: SegmentedLayout,
    pub config_title: TextSlot,
    pub config_path_pill: Rect,
    pub config_path: TextSlot,
    pub config_note: Vec<TextLine>,
    pub groups: Option<GroupsLayout>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayLayout {
    /// Full-client scrim rect (dimmed in paint).
    pub scrim: Rect,
    pub card: Rect,
    pub title: TextSlot,
    pub body: TextSlot,
    pub keep: Rect,
    pub discard: Rect,
    pub button_radius_px: i32,
}

/// Everything the GUI thread needs to paint and hit-test one frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingsLayout {
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub tab: Tab,
    pub header: HeaderLayout,
    pub sidebar: SidebarLayout,
    pub pane: PaneLayout,
    pub rules: Vec<RuleCardLayout>,
    pub schedule: Option<ScheduleLayout>,
    pub general: Option<GeneralLayout>,
    pub overlay: Option<OverlayLayout>,
    /// Vertical scroll offset actually used (clamped to `0..=scroll_max`).
    pub scroll_y: i32,
    pub scroll_max: i32,
    /// Active clickable targets in paint-independent coordinates. When the
    /// confirm overlay is visible only its two buttons are present.
    pub hit_targets: Vec<(Action, Rect)>,
}

/// Inputs to [`SettingsLayout::compute`].
pub struct LayoutInput<'a> {
    pub model: &'a SettingsModel,
    pub tab: Tab,
    pub scroll_y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub status: &'a Status,
    pub focused_rule: Option<usize>,
    pub confirm_discard: bool,
}

// ----- Scroll helpers --------------------------------------------------------

/// Clamp a scroll offset to `0..=(content_h - view_h)` (0 when content fits).
pub fn clamp_scroll(scroll: i32, content_h: i32, view_h: i32) -> i32 {
    let max = (content_h - view_h).max(0);
    scroll.clamp(0, max)
}

/// Thumb rect for a scrollbar of height `track.height()`; `None` when the
/// content fits inside the view (nothing to scroll).
pub fn scrollbar_thumb(
    track: Rect,
    content_h: i32,
    view_h: i32,
    scroll: i32,
    min_thumb_px: i32,
) -> Option<Rect> {
    let track_h = track.height();
    let view_h = view_h.min(track_h).max(0);
    if track_h <= 0 || view_h <= 0 || content_h <= view_h {
        return None;
    }
    let scaled =
        ((i64::from(track_h) * i64::from(view_h)) as f64 / f64::from(content_h)).ceil() as i32;
    let thumb_h = scaled.clamp(min_thumb_px.max(1).min(track_h), track_h);
    let max_scroll = i64::from(content_h - view_h);
    let scroll = i64::from(clamp_scroll(scroll, content_h, view_h));
    let travel = track_h - thumb_h;
    let top = track.top + ((i64::from(travel) * scroll + max_scroll / 2) / max_scroll) as i32;
    Some(Rect::new(track.left, top, track.right, top + thumb_h))
}

/// Scroll offset that places a thumb of height `thumb_h` at `thumb_top`.
pub fn scroll_from_thumb_top(
    track: Rect,
    content_h: i32,
    view_h: i32,
    thumb_top: i32,
    thumb_h: i32,
) -> i32 {
    let max_scroll = (content_h - view_h).max(0);
    let travel = (track.height() - thumb_h).max(0);
    if max_scroll <= 0 || travel <= 0 {
        return 0;
    }
    let top = (thumb_top - track.top).clamp(0, travel);
    ((i64::from(max_scroll) * i64::from(top) + i64::from(travel) / 2) / i64::from(travel)) as i32
}

// ----- Builders --------------------------------------------------------------

fn make_stepper(
    x: i32,
    y: i32,
    button: i32,
    value_w: i32,
    value_text: String,
    enabled: bool,
) -> StepperLayout {
    let minus = Rect::new(x, y, x + button, y + button);
    let value_rect = Rect::new(minus.right, y, minus.right + value_w, y + button);
    let plus = Rect::new(value_rect.right, y, value_rect.right + button, y + button);
    StepperLayout {
        rect: Rect::new(x, y, plus.right, y + button),
        minus,
        value: TextSlot {
            text: value_text,
            rect: value_rect,
        },
        plus,
        enabled,
    }
}

fn segment_widths(labels: &[&str], font_px: i32, pad_x: i32) -> Vec<i32> {
    labels
        .iter()
        .map(|label| text_width_px(label, font_px, true) + 2 * pad_x)
        .collect()
}

fn make_segmented(
    left: i32,
    top: i32,
    widths: &[i32],
    height: i32,
    labels: &[&str],
    selected: u8,
    enabled: bool,
) -> SegmentedLayout {
    let mut segments = Vec::with_capacity(widths.len());
    let mut x = left;
    for (i, width) in widths.iter().enumerate() {
        let level = i as u8;
        segments.push(SegmentLayout {
            level,
            label: labels.get(i).copied().unwrap_or_default().to_string(),
            rect: Rect::new(x, top, x + *width, top + height),
            selected: level == selected,
        });
        x += *width;
    }
    SegmentedLayout {
        rect: Rect::new(left, top, x, top + height),
        segments,
        enabled,
    }
}

fn rule_tone_labels(count: usize) -> Vec<&'static str> {
    (0..count.min(TONE_NAMES.len()))
        .map(|i| TONE_NAMES[i])
        .collect()
}

// ----- Rule cards ------------------------------------------------------------

fn layout_rule_cards(
    model: &SettingsModel,
    top: i32,
    x: i32,
    right: i32,
    scale: f32,
    focused: Option<usize>,
    invalid_rule: Option<usize>,
) -> (Vec<RuleCardLayout>, i32) {
    let pad = px(CARD_PAD_DIP, scale);
    let inner_x = x + pad;
    let inner_right = right - pad;
    let inner_w = (inner_right - inner_x).max(1);
    let card_gap = px(CARD_GAP_DIP, scale);

    let badge_font = px(MICRO_FONT_DIP, scale).max(1);
    let body_font = px(BODY_FONT_DIP, scale).max(1);
    let control_font = px(CONTROL_FONT_DIP, scale).max(1);
    let tracking = px(TRACKING_DIP, scale);
    let control_lh = lh_140(control_font);

    let badge_w = px(BADGE_WIDTH_DIP, scale).min(inner_w);
    let badge_h = px(BADGE_HEIGHT_DIP, scale);
    let toggle_w = px(TOGGLE_WIDTH_DIP, scale);
    let toggle_h = px(TOGGLE_HEIGHT_DIP, scale);
    let small_toggle_w = px(SMALL_TOGGLE_WIDTH_DIP, scale);
    let small_toggle_h = px(SMALL_TOGGLE_HEIGHT_DIP, scale);
    let delete_w = px(DELETE_SIZE_DIP, scale);
    let row1_h = px(RULE_ROW1_HEIGHT_DIP, scale);
    let row2_h = px(RULE_ROW2_HEIGHT_DIP, scale);
    let gap1 = px(RULE_ROW1_GAP_DIP, scale);
    let gap2 = px(RULE_ROW_GAP_DIP, scale);
    let step_btn = px(STEPPER_BUTTON_DIP, scale);
    let step_val_narrow = px(STEPPER_LIMIT_VALUE_DIP, scale);
    let chip = px(CHIP_SIZE_DIP, scale);
    let chip_gap = px(CHIP_GAP_DIP, scale);
    let seg_h = px(SEGMENT_HEIGHT_DIP, scale);
    let seg_pad_x = px(SEGMENT_PAD_X_DIP, scale);
    let field_pad_x = px(FIELD_PAD_X_DIP, scale);
    let small_gap = px(8, scale);
    let tiny_gap = px(6, scale);

    let mut cards = Vec::with_capacity(model.rules.len());
    let mut y = top;
    for (index, rule) in model.rules.iter().enumerate() {
        // Row 1: kind badge | target field | enabled toggle | delete.
        let row1_y = y + pad;
        let badge_top = row1_y + (row1_h - badge_h).max(0) / 2;
        let badge_rect = Rect::new(inner_x, badge_top, inner_x + badge_w, badge_top + badge_h);
        let badge = TextSlot {
            text: rule.target_kind.label().to_string(),
            rect: badge_rect,
        };

        let delete_size = delete_w.min(row1_h);
        let delete_top = row1_y + (row1_h - delete_size) / 2;
        let delete = Rect::new(
            inner_right - delete_size,
            delete_top,
            inner_right,
            delete_top + delete_size,
        );

        let toggle_top = row1_y + (row1_h - toggle_h) / 2;
        let enabled = ToggleLayout {
            rect: Rect::new(
                delete.left - small_gap - toggle_w,
                toggle_top,
                delete.left - small_gap,
                toggle_top + toggle_h,
            ),
            on: rule.enabled,
            enabled: true,
        };

        let field_left = badge_rect.right + small_gap;
        let field_right = (enabled.rect.left - small_gap).max(field_left + 1);
        let target = Rect::new(field_left, row1_y, field_right, row1_y + row1_h);

        let editable = rule.target_kind != SettingsTargetKind::Group;
        let placeholder = rule.target_value.trim().is_empty();
        let shown = rule.target_display_text();
        let text_right = if editable {
            target.right - field_pad_x
        } else {
            (target.right - px(24, scale)).max(target.left + field_pad_x + 1)
        };
        let text_left = target.left + field_pad_x;
        let text_rect = Rect::new(text_left, target.top, text_right, target.bottom);
        let fitted = if editable && focused == Some(index) {
            shown
        } else {
            ellipsize(&shown, body_font, text_rect.width(), false)
        };
        let target_text = TextSlot {
            text: fitted,
            rect: text_rect,
        };
        let is_invalid = invalid_rule == Some(index);
        let target_invalid = is_invalid && placeholder;

        // Row 2: "DAILY LIMIT" + stepper on the left, "Sharper on reopen" + toggle right.
        let row2_y = row1_y + row1_h + gap1;
        let limit_label_text = "DAILY LIMIT";
        let ll_w = tracked_width_px(limit_label_text, badge_font, true, tracking);
        let limit_label = TextSlot {
            text: limit_label_text.to_string(),
            rect: Rect::new(
                inner_x,
                row2_y,
                inner_x + ll_w.min(inner_w),
                row2_y + row2_h,
            ),
        };
        let step_y = row2_y + (row2_h - step_btn) / 2;
        let stepper_x = (limit_label.rect.right + small_gap).min(inner_right);
        let limit_stepper = make_stepper(
            stepper_x,
            step_y,
            step_btn,
            step_val_narrow,
            format_limit(rule.limit_min),
            true,
        );
        let limit_invalid = is_invalid && rule.limit_min < LIMIT_MIN_MIN;

        let escalate_text = "Sharper on reopen";
        // GDI's real advance can run a couple of pixels wider than the table
        // estimate at 13 px; keep a little slack so the label never ellipsizes.
        let esc_label_w = text_width_px(escalate_text, body_font, false) + px(4, scale);
        let esc_toggle_top = row2_y + (row2_h - small_toggle_h) / 2;
        let escalate = ToggleLayout {
            rect: Rect::new(
                inner_right - small_toggle_w,
                esc_toggle_top,
                inner_right,
                esc_toggle_top + small_toggle_h,
            ),
            on: rule.escalate_on_reopen,
            enabled: true,
        };
        let esc_label_right = escalate.rect.left - tiny_gap;
        let esc_label_left = (esc_label_right - esc_label_w).max(inner_x);
        let escalate_label = TextSlot {
            text: ellipsize(
                escalate_text,
                body_font,
                (esc_label_right - esc_label_left).max(0),
                false,
            ),
            rect: Rect::new(
                esc_label_left,
                row2_y,
                esc_label_right.max(esc_label_left),
                row2_y + control_lh.max(row2_h),
            ),
        };

        // Row 3: weekday chips on the left, tone segmented control on the right.
        // When the tone control cannot fit (legacy level 3/4 at narrow widths),
        // it wraps onto its own row and the card grows.
        let row3_y = row2_y + row2_h + gap2;
        let chip_top = row3_y + (row2_h - chip).max(0) / 2;
        let mut weekdays = Vec::with_capacity(7);
        for day in 0..7_u8 {
            let cx = inner_x + i32::from(day) * (chip + chip_gap);
            weekdays.push(DayChipLayout {
                day,
                label: WEEKDAY_LABELS[day as usize],
                rect: Rect::new(cx, chip_top, cx + chip, chip_top + chip),
                on: rule.weekday_on(day),
            });
        }
        let chips_right = inner_x + 7 * chip + 6 * chip_gap;

        let labels = rule_tone_labels(rule.tone_segment_count());
        let widths = segment_widths(&labels, badge_font, seg_pad_x);
        let seg_total: i32 = widths.iter().sum();
        let stacked = chips_right + px(12, scale) + seg_total > inner_right;
        let (seg_left, seg_top, card_bottom) = if stacked {
            let top = row3_y + seg_h + gap2;
            (inner_x, top, top + seg_h + pad)
        } else {
            (inner_right - seg_total, row3_y, row3_y + seg_h + pad)
        };
        let tone = make_segmented(seg_left, seg_top, &widths, seg_h, &labels, rule.level, true);

        let card_rect = Rect::new(x, y, right, card_bottom);
        cards.push(RuleCardLayout {
            index,
            rect: card_rect,
            badge,
            target,
            target_text,
            target_is_placeholder: placeholder,
            target_editable: editable,
            target_invalid,
            enabled,
            delete,
            limit_label,
            limit_stepper,
            limit_invalid,
            escalate_label,
            escalate,
            weekdays,
            tone,
        });
        y = card_bottom + card_gap;
    }
    let content_h = if cards.is_empty() {
        0
    } else {
        y - card_gap - top
    };
    (cards, content_h)
}

// ----- Schedule --------------------------------------------------------------

fn layout_schedule(
    model: &SettingsModel,
    top: i32,
    x: i32,
    right: i32,
    scale: f32,
) -> (ScheduleLayout, i32) {
    let pad = px(SECTION_PAD_DIP, scale);
    let inner_x = x + pad;
    let inner_right = right - pad;
    let inner_w = (inner_right - inner_x).max(1);
    let gap = px(SECTION_GAP_DIP, scale);

    let title_font = px(CARD_TITLE_FONT_DIP, scale).max(1);
    let title_lh = lh_130(title_font);
    let body_font = px(BODY_FONT_DIP, scale).max(1);
    let body_lh = lh_140(body_font);
    let micro_font = px(MICRO_FONT_DIP, scale).max(1);
    let control_font = px(CONTROL_FONT_DIP, scale).max(1);
    let control_lh = lh_140(control_font);

    let toggle_w = px(TOGGLE_WIDTH_DIP, scale);
    let toggle_h = px(TOGGLE_HEIGHT_DIP, scale);
    let step_btn = px(STEPPER_BUTTON_DIP, scale);
    let time_value_w = px(STEPPER_TIME_VALUE_DIP, scale);
    let wide_value_w = px(STEPPER_WIDE_VALUE_DIP, scale);
    let seg_h = px(SEGMENT_HEIGHT_DIP, scale);
    let seg_pad_x = px(SEGMENT_PAD_X_DIP, scale);

    let mut cards = Vec::with_capacity(3);
    let mut y = top;

    // ---- Quiet hours ----
    let card_top = y;
    let row1_y = card_top + pad;
    let row1_h = title_lh.max(toggle_h);
    let quiet_title_text = "Quiet hours";
    let quiet_title = TextSlot {
        text: quiet_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            row1_y + (row1_h - title_lh) / 2,
            inner_x + text_width_px(quiet_title_text, title_font, true) + px(4, scale),
            row1_y + (row1_h - title_lh) / 2 + title_lh,
        ),
    };
    let quiet_toggle = ToggleLayout {
        rect: Rect::new(
            inner_right - toggle_w,
            row1_y + (row1_h - toggle_h) / 2,
            inner_right,
            row1_y + (row1_h - toggle_h) / 2 + toggle_h,
        ),
        on: model.quiet_hours_enabled,
        enabled: true,
    };
    let helper_y = row1_y + row1_h + px(4, scale);
    let quiet_helper = TextSlot {
        text: ellipsize(QUIET_HOURS_HELPER, body_font, inner_w, false),
        rect: Rect::new(inner_x, helper_y, inner_right, helper_y + body_lh),
    };

    let controls_enabled = model.quiet_hours_enabled;
    let row2_y = helper_y + body_lh + px(14, scale);
    let start_text = "Start";
    let start_w = text_width_px(start_text, control_font, false);
    let quiet_start_label = TextSlot {
        text: start_text.to_string(),
        rect: Rect::new(inner_x, row2_y, inner_x + start_w, row2_y + step_btn),
    };
    let quiet_start = make_stepper(
        quiet_start_label.rect.right + px(6, scale),
        row2_y,
        step_btn,
        time_value_w,
        format_hhmm(model.quiet_start_min),
        controls_enabled,
    );
    let end_text = "End";
    let end_w = text_width_px(end_text, control_font, false);
    let end_x = quiet_start.rect.right + px(24, scale);
    let quiet_end_label = TextSlot {
        text: end_text.to_string(),
        rect: Rect::new(end_x, row2_y, end_x + end_w, row2_y + step_btn),
    };
    let quiet_end = make_stepper(
        quiet_end_label.rect.right + px(6, scale),
        row2_y,
        step_btn,
        time_value_w,
        format_hhmm(model.quiet_end_min),
        controls_enabled,
    );

    let row3_y = row2_y + step_btn + px(14, scale);
    let max_label_w = text_width_px(QUIET_MAX_LABEL, control_font, false);
    let max_labels = TONE_NAMES;
    let max_widths = segment_widths(&max_labels, micro_font, seg_pad_x);
    let max_seg_total: i32 = max_widths.iter().sum();
    let max_inline = max_label_w + px(12, scale) + max_seg_total <= inner_w;
    let (quiet_max_label, quiet_max_rect, quiet_bottom) = if max_inline {
        let label = TextSlot {
            text: QUIET_MAX_LABEL.to_string(),
            rect: Rect::new(inner_x, row3_y, inner_x + max_label_w, row3_y + seg_h),
        };
        let seg_left = inner_right - max_seg_total;
        (
            label,
            Rect::new(seg_left, row3_y, inner_right, row3_y + seg_h),
            row3_y + seg_h + pad,
        )
    } else {
        let label = TextSlot {
            text: QUIET_MAX_LABEL.to_string(),
            rect: Rect::new(
                inner_x,
                row3_y,
                inner_x + max_label_w.min(inner_w),
                row3_y + control_lh,
            ),
        };
        let seg_top = row3_y + control_lh + px(6, scale);
        (
            label,
            Rect::new(inner_x, seg_top, inner_x + max_seg_total, seg_top + seg_h),
            seg_top + seg_h + pad,
        )
    };
    let quiet_max = make_segmented(
        quiet_max_rect.left,
        quiet_max_rect.top,
        &max_widths,
        seg_h,
        &max_labels,
        clamp_level(model.quiet_max_level),
        controls_enabled,
    );
    cards.push(Rect::new(x, card_top, right, quiet_bottom));
    y = quiet_bottom + gap;

    // ---- Day reset ----
    let card_top = y;
    let row_y = card_top + pad;
    let row_h = title_lh.max(step_btn);
    let reset_title_text = "Day reset";
    let reset_title = TextSlot {
        text: reset_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            row_y + (row_h - title_lh) / 2,
            inner_x + text_width_px(reset_title_text, title_font, true) + px(4, scale),
            row_y + (row_h - title_lh) / 2 + title_lh,
        ),
    };
    let reset_step_w = 2 * step_btn + time_value_w;
    let reset_stepper = make_stepper(
        inner_right - reset_step_w,
        row_y + (row_h - step_btn) / 2,
        step_btn,
        time_value_w,
        format_reset_hour(model.reset_hour),
        true,
    );
    let caption_y = row_y + row_h + px(8, scale);
    let reset_caption = TextSlot {
        text: ellipsize(
            &format!(
                "Logical day rolls over at {}",
                format_reset_hour(model.reset_hour)
            ),
            body_font,
            inner_w,
            false,
        ),
        rect: Rect::new(inner_x, caption_y, inner_right, caption_y + body_lh),
    };
    let reset_bottom = caption_y + body_lh + pad;
    cards.push(Rect::new(x, card_top, right, reset_bottom));
    y = reset_bottom + gap;

    // ---- Idle threshold ----
    let card_top = y;
    let row_y = card_top + pad;
    let row_h = title_lh.max(step_btn);
    let idle_title_text = "Idle threshold";
    let idle_title = TextSlot {
        text: idle_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            row_y + (row_h - title_lh) / 2,
            inner_x + text_width_px(idle_title_text, title_font, true) + px(4, scale),
            row_y + (row_h - title_lh) / 2 + title_lh,
        ),
    };
    let idle_step_w = 2 * step_btn + wide_value_w;
    let idle_stepper = make_stepper(
        inner_right - idle_step_w,
        row_y + (row_h - step_btn) / 2,
        step_btn,
        wide_value_w,
        format_idle(model.idle_threshold_sec),
        true,
    );
    let helper_y = row_y + row_h + px(8, scale);
    let mut idle_helper = Vec::new();
    let mut ly = helper_y;
    for text in wrap_text(IDLE_HELPER, body_font, inner_w, false, 2) {
        idle_helper.push(TextLine {
            text,
            rect: Rect::new(inner_x, ly, inner_right, ly + body_lh),
        });
        ly += body_lh;
    }
    let idle_bottom = ly + pad;
    cards.push(Rect::new(x, card_top, right, idle_bottom));

    let layout = ScheduleLayout {
        cards,
        quiet_title,
        quiet_helper,
        quiet_toggle,
        quiet_start_label,
        quiet_start,
        quiet_end_label,
        quiet_end,
        quiet_max_label,
        quiet_max,
        reset_title,
        reset_caption,
        reset_stepper,
        idle_title,
        idle_stepper,
        idle_helper,
    };
    (layout, idle_bottom - top)
}

// ----- General ---------------------------------------------------------------

fn layout_general(
    model: &SettingsModel,
    top: i32,
    x: i32,
    right: i32,
    scale: f32,
) -> (GeneralLayout, i32) {
    let pad = px(SECTION_PAD_DIP, scale);
    let inner_x = x + pad;
    let inner_right = right - pad;
    let inner_w = (inner_right - inner_x).max(1);
    let gap = px(SECTION_GAP_DIP, scale);
    let small = px(4, scale);

    let title_font = px(CARD_TITLE_FONT_DIP, scale).max(1);
    let title_lh = lh_130(title_font);
    let body_font = px(BODY_FONT_DIP, scale).max(1);
    let body_lh = lh_140(body_font);
    let micro_font = px(MICRO_FONT_DIP, scale).max(1);

    let toggle_w = px(TOGGLE_WIDTH_DIP, scale);
    let toggle_h = px(TOGGLE_HEIGHT_DIP, scale);
    let seg_h = px(SEGMENT_HEIGHT_DIP, scale);
    let seg_pad_x = px(SEGMENT_PAD_X_DIP, scale);

    let mut cards = Vec::with_capacity(4);
    let mut y = top;

    // ---- Start with Windows ----
    let card_top = y;
    let row_y = card_top + pad;
    let row_h = title_lh.max(toggle_h);
    let autostart_title_text = "Start with Windows";
    let autostart_title = TextSlot {
        text: autostart_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            row_y + (row_h - title_lh) / 2,
            inner_x + text_width_px(autostart_title_text, title_font, true) + px(4, scale),
            row_y + (row_h - title_lh) / 2 + title_lh,
        ),
    };
    let autostart = ToggleLayout {
        rect: Rect::new(
            inner_right - toggle_w,
            row_y + (row_h - toggle_h) / 2,
            inner_right,
            row_y + (row_h - toggle_h) / 2 + toggle_h,
        ),
        on: model.autostart,
        enabled: true,
    };
    let helper_y = row_y + row_h + px(6, scale);
    let mut autostart_helper = Vec::new();
    let mut ly = helper_y;
    for text in wrap_text(AUTOSTART_HELPER, body_font, inner_w, false, 2) {
        autostart_helper.push(TextLine {
            text,
            rect: Rect::new(inner_x, ly, inner_right, ly + body_lh),
        });
        ly += body_lh;
    }
    let autostart_bottom = ly + pad;
    cards.push(Rect::new(x, card_top, right, autostart_bottom));
    y = autostart_bottom + gap;

    // ---- Default tone for rules ----
    let card_top = y;
    let title_y = card_top + pad;
    let default_tone_title_text = "Default tone for rules";
    let default_tone_title = TextSlot {
        text: default_tone_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            title_y,
            inner_x + text_width_px(default_tone_title_text, title_font, true) + px(4, scale),
            title_y + title_lh,
        ),
    };
    let helper_y = title_y + title_lh + small;
    let mut default_tone_helper = Vec::new();
    let mut ly = helper_y;
    for text in wrap_text(DEFAULT_TONE_HELPER, body_font, inner_w, false, 2) {
        default_tone_helper.push(TextLine {
            text,
            rect: Rect::new(inner_x, ly, inner_right, ly + body_lh),
        });
        ly += body_lh;
    }
    let seg_top = ly + px(12, scale);
    let tone_labels = rule_tone_labels(model.default_tone_segment_count());
    let tone_widths = segment_widths(&tone_labels, micro_font, seg_pad_x);
    let default_tone = make_segmented(
        inner_x,
        seg_top,
        &tone_widths,
        seg_h,
        &tone_labels,
        clamp_level(model.default_level),
        true,
    );
    let tone_bottom = seg_top + seg_h + pad;
    cards.push(Rect::new(x, card_top, right, tone_bottom));
    y = tone_bottom + gap;

    // ---- Config file (read-only) ----
    let card_top = y;
    let title_y = card_top + pad;
    let config_title_text = "Config file";
    let config_title = TextSlot {
        text: config_title_text.to_string(),
        rect: Rect::new(
            inner_x,
            title_y,
            inner_x + text_width_px(config_title_text, title_font, true) + px(4, scale),
            title_y + title_lh,
        ),
    };
    let pill_top = title_y + title_lh + px(8, scale);
    let pill_h = px(30, scale);
    let mono_font = px(MONO_FONT_DIP, scale).max(1);
    let path_pad_x = px(10, scale);
    // Consolas advances ~0.55 em (about 7 px at 12 px). The proportional width
    // table is far too conservative for a monospaced path, so reserve space
    // per character directly; paint still ellipsizes if a narrow window clips it.
    let path_text_w = CONFIG_PATH_DISPLAY.chars().count() as i32 * px(7, scale) + px(6, scale);
    let pill_w = (path_text_w + 2 * path_pad_x).min(inner_w);
    let config_path_pill = Rect::new(inner_x, pill_top, inner_x + pill_w, pill_top + pill_h);
    let path_lh = lh_130(mono_font);
    let path_text_rect = Rect::new(
        inner_x + path_pad_x,
        pill_top + (pill_h - path_lh) / 2,
        (config_path_pill.right - path_pad_x).max(inner_x + path_pad_x + 1),
        pill_top + (pill_h - path_lh) / 2 + path_lh,
    );
    let config_path = TextSlot {
        text: CONFIG_PATH_DISPLAY.to_string(),
        rect: path_text_rect,
    };
    let note_y = pill_top + pill_h + px(10, scale);
    let mut config_note = Vec::new();
    let mut ly = note_y;
    for text in wrap_text(CONFIG_NOTE, body_font, inner_w, false, 3) {
        config_note.push(TextLine {
            text,
            rect: Rect::new(inner_x, ly, inner_right, ly + body_lh),
        });
        ly += body_lh;
    }
    let config_bottom = ly + pad;
    cards.push(Rect::new(x, card_top, right, config_bottom));
    y = config_bottom + gap;

    // ---- Groups (read-only chips, only when configured) ----
    let groups = if model.group_names.is_empty() {
        None
    } else {
        let card_top = y;
        let title_y = card_top + pad;
        let groups_title = TextSlot {
            text: "Groups".to_string(),
            rect: Rect::new(
                inner_x,
                title_y,
                inner_x + px(80, scale),
                title_y + title_lh,
            ),
        };
        let helper_y = title_y + title_lh + small;
        let groups_helper = TextSlot {
            text: ellipsize(GROUPS_HELPER, body_font, inner_w, false),
            rect: Rect::new(inner_x, helper_y, inner_right, helper_y + body_lh),
        };
        let chips_top = helper_y + body_lh + px(12, scale);
        let chip_h = px(24, scale);
        let chip_pad_x = px(10, scale);
        let chip_gap = px(6, scale);
        let mut chips: Vec<TextSlot> = Vec::new();
        let mut cx = inner_x;
        let mut cy = chips_top;
        for name in &model.group_names {
            let w = (text_width_px(name, body_font, true) + 2 * chip_pad_x).min(inner_w);
            if cx > inner_x && cx + w > inner_right {
                cx = inner_x;
                cy += chip_h + chip_gap;
            }
            chips.push(TextSlot {
                text: name.clone(),
                rect: Rect::new(cx, cy, cx + w, cy + chip_h),
            });
            cx += w + chip_gap;
        }
        let chips_bottom = if chips.is_empty() {
            chips_top
        } else {
            cy + chip_h
        };
        let groups_bottom = chips_bottom + pad;
        cards.push(Rect::new(x, card_top, right, groups_bottom));
        y = groups_bottom + gap;
        Some(GroupsLayout {
            title: groups_title,
            helper: groups_helper,
            chips,
        })
    };
    let content_h = if cards.is_empty() { 0 } else { y - gap - top };
    (
        GeneralLayout {
            cards,
            autostart_title,
            autostart_helper,
            autostart,
            default_tone_title,
            default_tone_helper,
            default_tone,
            config_title,
            config_path_pill,
            config_path,
            config_note,
            groups,
        },
        content_h,
    )
}

// ----- Overlay ---------------------------------------------------------------

fn layout_overlay(width: i32, height: i32, scale: f32) -> OverlayLayout {
    let pad = px(OVERLAY_PAD_DIP, scale);
    let btn_h = px(BUTTON_HEIGHT_DIP, scale);
    let btn_font = px(BUTTON_FONT_DIP, scale).max(1);
    let btn_pad = px(BUTTON_PAD_X_DIP, scale);
    let btn_gap = px(BUTTON_GAP_DIP, scale);
    let title_font = px(OVERLAY_TITLE_FONT_DIP, scale).max(1);
    let title_lh = lh_130(title_font);
    let body_font = px(BODY_FONT_DIP, scale).max(1);
    let body_lh = lh_140(body_font);

    let card_w = (width - 2 * px(24, scale))
        .min(px(OVERLAY_WIDTH_DIP, scale))
        .max(1);
    let inner_w = (card_w - 2 * pad).max(1);
    let gap_title_body = px(6, scale);
    let gap_body_buttons = px(18, scale);
    let card_h = pad + title_lh + gap_title_body + body_lh + gap_body_buttons + btn_h + pad;
    let card_h = card_h.min(height.max(1));
    let card = Rect::new(
        (width - card_w) / 2,
        (height - card_h) / 2,
        (width - card_w) / 2 + card_w,
        (height - card_h) / 2 + card_h,
    );

    let title = TextSlot {
        text: ellipsize(DISCARD_TITLE, title_font, inner_w, true),
        rect: Rect::new(
            card.left + pad,
            card.top + pad,
            card.right - pad,
            card.top + pad + title_lh,
        ),
    };
    let body_top = title.rect.bottom + gap_title_body;
    let body = TextSlot {
        text: ellipsize(DISCARD_BODY, body_font, inner_w, false),
        rect: Rect::new(
            card.left + pad,
            body_top,
            card.right - pad,
            body_top + body_lh,
        ),
    };

    let discard_w = text_width_px(DISCARD_LABEL, btn_font, true) + 2 * btn_pad;
    let keep_w = text_width_px(KEEP_EDITING_LABEL, btn_font, true) + 2 * btn_pad;
    let btn_y = card.bottom - pad - btn_h;
    let discard = Rect::new(
        card.right - pad - discard_w,
        btn_y,
        card.right - pad,
        btn_y + btn_h,
    );
    let keep = Rect::new(
        discard.left - btn_gap - keep_w,
        btn_y,
        discard.left - btn_gap,
        btn_y + btn_h,
    );

    OverlayLayout {
        scrim: Rect::new(0, 0, width, height),
        card,
        title,
        body,
        keep,
        discard,
        button_radius_px: px(BUTTON_RADIUS_DIP, scale),
    }
}

// ----- Hit target collection -------------------------------------------------

fn collect_hit_targets(layout: &SettingsLayout) -> Vec<(Action, Rect)> {
    if let Some(overlay) = &layout.overlay {
        return vec![
            (Action::ConfirmCancel, overlay.keep),
            (Action::ConfirmDiscard, overlay.discard),
        ];
    }
    let mut hits = Vec::new();
    for item in &layout.sidebar.items {
        hits.push((Action::Nav(item.tab), item.rect));
    }
    if layout.header.save_clickable {
        hits.push((Action::Save, layout.header.save.rect));
    }
    hits.push((Action::Close, layout.header.close.rect));
    if let Some(add) = &layout.pane.add_rule {
        hits.push((Action::AddRule, add.rect));
    }
    for card in &layout.rules {
        let i = card.index;
        hits.push((Action::Kind(i), card.badge.rect));
        hits.push((Action::FocusTarget(i), card.target));
        hits.push((Action::ToggleEnabled(i), card.enabled.rect));
        hits.push((Action::DeleteRule(i), card.delete));
        hits.push((Action::LimitDelta(i, -1), card.limit_stepper.minus));
        hits.push((Action::LimitDelta(i, 1), card.limit_stepper.plus));
        for chip in &card.weekdays {
            hits.push((Action::Weekday(i, chip.day), chip.rect));
        }
        for segment in &card.tone.segments {
            hits.push((Action::Tone(i, segment.level), segment.rect));
        }
        hits.push((Action::Escalate(i), card.escalate.rect));
    }
    if let Some(schedule) = &layout.schedule {
        hits.push((Action::QuietEnabled, schedule.quiet_toggle.rect));
        if schedule.quiet_start.enabled {
            hits.push((Action::QuietStartDelta(-1), schedule.quiet_start.minus));
            hits.push((Action::QuietStartDelta(1), schedule.quiet_start.plus));
            hits.push((Action::QuietEndDelta(-1), schedule.quiet_end.minus));
            hits.push((Action::QuietEndDelta(1), schedule.quiet_end.plus));
            for segment in &schedule.quiet_max.segments {
                hits.push((Action::QuietMaxTone(segment.level), segment.rect));
            }
        }
        hits.push((Action::ResetHourDelta(-1), schedule.reset_stepper.minus));
        hits.push((Action::ResetHourDelta(1), schedule.reset_stepper.plus));
        hits.push((Action::IdleDelta(-1), schedule.idle_stepper.minus));
        hits.push((Action::IdleDelta(1), schedule.idle_stepper.plus));
    }
    if let Some(general) = &layout.general {
        hits.push((Action::Autostart, general.autostart.rect));
        for segment in &general.default_tone.segments {
            hits.push((Action::DefaultTone(segment.level), segment.rect));
        }
    }
    hits
}

// ----- Main layout entry point -----------------------------------------------

impl SettingsLayout {
    /// Compute every rect for one frame. Deterministic for a given input.
    pub fn compute(input: &LayoutInput<'_>) -> SettingsLayout {
        let scale = sanitize_scale(input.scale);
        let width = input.width.max(1);
        let height = input.height.max(1);
        let model = input.model;

        // ---- Header ----
        let header_h = px(HEADER_HEIGHT_DIP, scale);
        let header_pad = px(HEADER_PAD_X_DIP, scale);
        let header_rect = Rect::new(0, 0, width, header_h.min(height));
        let hairline = px(1, scale).max(1);
        let header_divider = Rect::new(
            0,
            (header_h - hairline).max(0),
            width,
            (header_h - hairline).max(0) + hairline,
        );

        let brand_font = px(BRAND_FONT_DIP, scale).max(1);
        let suffix_font = px(BRAND_SUFFIX_FONT_DIP, scale).max(1);
        let micro_font = px(MICRO_FONT_DIP, scale).max(1);
        let body_font = px(BODY_FONT_DIP, scale).max(1);
        let control_font = px(CONTROL_FONT_DIP, scale).max(1);
        let btn_font = px(BUTTON_FONT_DIP, scale).max(1);
        let brand_lh = lh_130(brand_font);
        let brand_top = (header_h - brand_lh) / 2;

        let dot_d = px(10, scale).max(2);
        let dot_top = (header_h - dot_d) / 2;
        let dot = Rect::new(header_pad, dot_top, header_pad + dot_d, dot_top + dot_d);
        let wordmark_left = dot.right + px(10, scale);
        let wordmark_w = text_width_px(BRAND_NAME, brand_font, true) + px(2, scale);
        let wordmark = TextSlot {
            text: BRAND_NAME.to_string(),
            rect: Rect::new(
                wordmark_left,
                brand_top,
                wordmark_left + wordmark_w,
                brand_top + brand_lh,
            ),
        };
        let suffix_left = wordmark.rect.right + px(8, scale);
        let suffix_w = text_width_px(BRAND_SUFFIX, suffix_font, false) + px(2, scale);
        let suffix = TextSlot {
            text: BRAND_SUFFIX.to_string(),
            rect: Rect::new(
                suffix_left,
                brand_top,
                suffix_left + suffix_w,
                brand_top + brand_lh,
            ),
        };

        let btn_h = px(BUTTON_HEIGHT_DIP, scale);
        let btn_pad_x = px(BUTTON_PAD_X_DIP, scale);
        let btn_gap = px(BUTTON_GAP_DIP, scale);
        let btn_radius = px(BUTTON_RADIUS_DIP, scale);
        let min_btn_w = px(64, scale);
        let close_w = (text_width_px(CLOSE_LABEL, btn_font, true) + 2 * btn_pad_x).max(min_btn_w);
        let save_w = (text_width_px(SAVE_LABEL, btn_font, true) + 2 * btn_pad_x).max(min_btn_w);
        let btn_top = (header_h - btn_h) / 2;
        let save_rect = Rect::new(
            width - header_pad - save_w,
            btn_top,
            width - header_pad,
            btn_top + btn_h,
        );
        let close_rect = Rect::new(
            save_rect.left - btn_gap - close_w,
            btn_top,
            save_rect.left - btn_gap,
            btn_top + btn_h,
        );
        let save_enabled = input.status.save_enabled();
        let save_clickable = input.status.save_clickable();
        let save = ButtonLayout {
            rect: save_rect,
            enabled: save_enabled,
            radius_px: btn_radius,
        };
        let close = ButtonLayout {
            rect: close_rect,
            enabled: true,
            radius_px: btn_radius,
        };

        let status_font = control_font;
        let status_lh = lh_140(status_font);
        let status_left = (suffix.rect.right + px(16, scale)).min(close_rect.left);
        let status_right = (close_rect.left - px(14, scale)).max(status_left);
        let status_top = (header_h - status_lh) / 2;
        let status_text = input.status.text();
        let status = TextSlot {
            text: ellipsize(&status_text, status_font, status_right - status_left, false),
            rect: Rect::new(
                status_left,
                status_top,
                status_right,
                status_top + status_lh,
            ),
        };
        let header = HeaderLayout {
            rect: header_rect,
            divider: header_divider,
            dot,
            wordmark,
            suffix,
            status,
            save,
            save_clickable,
            close,
        };

        // ---- Sidebar ----
        let sidebar_w = px(SIDEBAR_WIDTH_DIP, scale).min(width);
        let sidebar_pad_x = px(SIDEBAR_PAD_X_DIP, scale).min(sidebar_w / 2);
        let sidebar_rect = Rect::new(0, header_h, sidebar_w, height);
        let edge_w = hairline.min(sidebar_w);
        let sidebar_edge = Rect::new(sidebar_w - edge_w, header_h, sidebar_w, height);

        let caption_lh = lh_140(micro_font);
        let caption_top = header_h + px(20, scale);
        let caption = TextSlot {
            text: SIDEBAR_CAPTION.to_string(),
            rect: Rect::new(
                px(24, scale).min(sidebar_w.saturating_sub(1)),
                caption_top,
                sidebar_w
                    .saturating_sub(sidebar_pad_x)
                    .max(px(24, scale).min(sidebar_w)),
                caption_top + caption_lh,
            ),
        };
        let nav_top = caption_top + caption_lh + px(10, scale);
        let item_h = px(NAV_ITEM_HEIGHT_DIP, scale);
        let item_gap = px(NAV_ITEM_GAP_DIP, scale);
        let nav_font = px(13, scale).max(1);
        let nav_lh = lh_140(nav_font);
        let mut items = Vec::with_capacity(3);
        for (i, tab) in Tab::ALL.iter().enumerate() {
            let top = nav_top + i as i32 * (item_h + item_gap);
            let rect = Rect::new(
                sidebar_pad_x,
                top,
                (sidebar_w - sidebar_pad_x).max(sidebar_pad_x + 1),
                top + item_h,
            );
            let icon_d = px(14, scale).max(4);
            let icon_left = rect.left + px(14, scale);
            let icon_rect = Rect::new(
                icon_left,
                rect.top + (item_h - icon_d) / 2,
                icon_left + icon_d,
                rect.top + (item_h - icon_d) / 2 + icon_d,
            );
            let text_left = icon_rect.right + px(10, scale);
            let text_top = rect.top + (item_h - nav_lh) / 2;
            let label = TextSlot {
                text: tab.label().to_string(),
                rect: Rect::new(
                    text_left,
                    text_top,
                    (rect.right - px(8, scale)).max(text_left + 1),
                    text_top + nav_lh,
                ),
            };
            items.push(NavItemLayout {
                tab: *tab,
                rect,
                selected: *tab == input.tab,
                icon_rect,
                label,
            });
        }
        let footer_lh = lh_140(micro_font);
        let footer_bottom = (height - px(18, scale)).max(footer_lh);
        let footer_left = px(24, scale).min(sidebar_w.saturating_sub(1));
        let footer = TextSlot {
            text: SIDEBAR_FOOTER.to_string(),
            rect: Rect::new(
                footer_left,
                footer_bottom - footer_lh,
                sidebar_w.saturating_sub(sidebar_pad_x).max(footer_left + 1),
                footer_bottom,
            ),
        };
        let sidebar = SidebarLayout {
            rect: sidebar_rect,
            edge: sidebar_edge,
            caption,
            items,
            footer,
        };

        // ---- Pane, banner and tab header ----
        let pane_rect = Rect::new(sidebar_w, header_h, width, height);
        let pad_x = px(PANE_PAD_X_DIP, scale);
        let content_x = (sidebar_w + pad_x).min(width.saturating_sub(1));
        let content_right = (width - pad_x).max(content_x + 1);
        let content_w = (content_right - content_x).max(1);
        let mut y = header_h + px(PANE_PAD_TOP_DIP, scale);

        let mut banner = None;
        if let Some(message) = input.status.banner() {
            let bpad_x = px(BANNER_PAD_X_DIP, scale);
            let bpad_y = px(BANNER_PAD_Y_DIP, scale);
            let lh = lh_140(body_font);
            let text_lines = wrap_text(
                message,
                body_font,
                (content_w - 2 * bpad_x).max(1),
                false,
                BANNER_MAX_LINES,
            );
            let rect_h = text_lines.len() as i32 * lh + 2 * bpad_y;
            let rect = Rect::new(content_x, y, content_right, y + rect_h);
            let mut lines = Vec::new();
            let mut ly = y + bpad_y;
            for text in text_lines {
                lines.push(TextLine {
                    text,
                    rect: Rect::new(content_x + bpad_x, ly, content_right - bpad_x, ly + lh),
                });
                ly += lh;
            }
            banner = Some(BannerLayout { rect, lines });
            y += rect_h + px(BANNER_GAP_DIP, scale);
        }

        let tab_header_h = px(TAB_HEADER_HEIGHT_DIP, scale);
        let page_font = px(PAGE_TITLE_FONT_DIP, scale).max(1);
        let page_lh = line_height(page_font, 125);
        let title_top = y + (tab_header_h - page_lh).max(0) / 2;
        let title_text = input.tab.label();
        let title_w = text_width_px(title_text, page_font, true) + px(4, scale);
        let title_slot = TextSlot {
            text: title_text.to_string(),
            rect: Rect::new(
                content_x,
                title_top,
                content_x + title_w.min(content_w),
                title_top + page_lh,
            ),
        };

        let mut count = None;
        let mut add_rule = None;
        if input.tab == Tab::Rules {
            let count_text = model.rules.len().to_string();
            let count_w = text_width_px(&count_text, micro_font, true) + px(16, scale);
            let count_h = px(22, scale);
            let count_left = title_slot.rect.right + px(10, scale);
            let count_top = y + (tab_header_h - count_h).max(0) / 2;
            let count_rect = Rect::new(
                count_left,
                count_top,
                count_left + count_w,
                count_top + count_h,
            );
            count = Some(TextSlot {
                text: count_text,
                rect: count_rect,
            });

            let add_w = text_width_px(ADD_RULE_LABEL, btn_font, true) + 2 * px(14, scale);
            let add_top = y + (tab_header_h - btn_h).max(0) / 2;
            let add_rect = Rect::new(
                content_right - add_w,
                add_top,
                content_right,
                add_top + btn_h,
            );
            add_rule = Some(ButtonLayout {
                rect: add_rect,
                enabled: true,
                radius_px: btn_radius,
            });
        }

        let content_top = y + tab_header_h + px(TAB_HEADER_GAP_DIP, scale);
        let viewport_bottom = (height - px(PANE_PAD_BOTTOM_DIP, scale)).max(content_top + 1);
        let viewport = Rect::new(content_x, content_top, content_right, viewport_bottom);
        let view_h = viewport.height();

        // Measure content at top = 0, clamp the scroll offset, then lay out for real.
        let (content_h, scroll_y) = match input.tab {
            Tab::Rules => {
                let (_, h) =
                    layout_rule_cards(model, 0, content_x, content_right, scale, None, None);
                (h, clamp_scroll(input.scroll_y, h, view_h))
            }
            Tab::Schedule => {
                let (_, h) = layout_schedule(model, 0, content_x, content_right, scale);
                (h, clamp_scroll(input.scroll_y, h, view_h))
            }
            Tab::General => {
                let (_, h) = layout_general(model, 0, content_x, content_right, scale);
                (h, clamp_scroll(input.scroll_y, h, view_h))
            }
        };
        let scroll_max = (content_h - view_h).max(0);
        let content_y = viewport.top - scroll_y;

        let mut rules = Vec::new();
        let mut schedule = None;
        let mut general = None;
        let mut empty_text = None;
        match input.tab {
            Tab::Rules => {
                let invalid_rule = input.status.invalid_rule();
                let (cards, _) = layout_rule_cards(
                    model,
                    content_y,
                    content_x,
                    content_right,
                    scale,
                    input.focused_rule,
                    invalid_rule,
                );
                rules = cards;
                if model.rules.is_empty() {
                    let font = px(EMPTY_FONT_DIP, scale).max(1);
                    let lh = lh_140(font);
                    let top = viewport.top + px(56, scale);
                    empty_text = Some(TextSlot {
                        text: ellipsize(EMPTY_RULES_TEXT, font, content_w, false),
                        rect: Rect::new(content_x, top, content_right, top + lh),
                    });
                }
            }
            Tab::Schedule => {
                let (layout, _) =
                    layout_schedule(model, content_y, content_x, content_right, scale);
                schedule = Some(layout);
            }
            Tab::General => {
                let (layout, _) = layout_general(model, content_y, content_x, content_right, scale);
                general = Some(layout);
            }
        }

        let scrollbar = scrollbar_thumb(
            Rect::new(
                width - px(SCROLLBAR_RIGHT_INSET_DIP, scale) - px(SCROLLBAR_WIDTH_DIP, scale),
                viewport.top,
                width - px(SCROLLBAR_RIGHT_INSET_DIP, scale),
                viewport.bottom,
            ),
            content_h,
            view_h,
            scroll_y,
            px(SCROLLBAR_MIN_THUMB_DIP, scale),
        )
        .map(|thumb| ScrollbarLayout {
            track: Rect::new(thumb.left, viewport.top, thumb.right, viewport.bottom),
            thumb,
        });

        let pane = PaneLayout {
            rect: pane_rect,
            title: title_slot,
            count,
            add_rule,
            banner,
            viewport,
            scrollbar,
            empty_text,
        };

        let overlay = input
            .confirm_discard
            .then(|| layout_overlay(width, height, scale));

        let mut layout = SettingsLayout {
            width,
            height,
            scale,
            tab: input.tab,
            header,
            sidebar,
            pane,
            rules,
            schedule,
            general,
            overlay,
            scroll_y,
            scroll_max,
            hit_targets: Vec::new(),
        };
        layout.hit_targets = collect_hit_targets(&layout);
        layout
    }

    /// Action under the client point `(x, y)`, if any. Scrollable content is
    /// clipped to the viewport; the confirm overlay blocks everything behind it.
    pub fn hit(&self, x: i32, y: i32) -> Option<Action> {
        let in_viewport = self.pane.viewport.contains(x, y);
        self.hit_targets.iter().find_map(|(action, rect)| {
            if !rect.contains(x, y) {
                return None;
            }
            if action.is_scrollable_content() && !in_viewport {
                return None;
            }
            Some(*action)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{SettingsModel, SettingsRule, SettingsTargetKind};

    fn make_rule(
        id: &str,
        kind: SettingsTargetKind,
        value: &str,
        limit: u32,
        mask: u8,
        level: u8,
    ) -> SettingsRule {
        SettingsRule {
            id: id.to_string(),
            target_kind: kind,
            target_value: value.to_string(),
            limit_min: limit,
            weekday_mask: mask,
            level,
            ceiling: level,
            escalate_on_reopen: false,
            enabled: true,
        }
    }

    fn sample_model() -> SettingsModel {
        use SettingsTargetKind::{App, Group, Site};
        SettingsModel {
            autostart: false,
            reset_hour: 4,
            idle_threshold_sec: 300,
            default_level: 1,
            quiet_hours_enabled: true,
            quiet_start_min: 22 * 60 + 30,
            quiet_end_min: 7 * 60,
            quiet_max_level: 1,
            group_names: vec![
                "Social".to_string(),
                "Work".to_string(),
                "Evening".to_string(),
            ],
            rules: vec![
                make_rule("x", Site, "x.com", 30, 0x7F, 1),
                make_rule("youtube", Site, "youtube.com", 45, 0x1F, 2),
                make_rule("discord", App, "discord.exe", 60, 0x7F, 1),
                make_rule("social-group", Group, "Social", 30, 0x7F, 0),
            ],
        }
    }

    #[derive(Clone)]
    struct Cfg {
        tab: Tab,
        status: Status,
        scroll_y: i32,
        width: i32,
        height: i32,
        scale: f32,
        focused: Option<usize>,
        confirm: bool,
    }

    impl Default for Cfg {
        fn default() -> Self {
            Self {
                tab: Tab::Rules,
                status: Status::Clean,
                scroll_y: 0,
                width: DEFAULT_WIDTH_DIP,
                height: DEFAULT_HEIGHT_DIP,
                scale: 1.0,
                focused: None,
                confirm: false,
            }
        }
    }

    fn compute(model: &SettingsModel, cfg: &Cfg) -> SettingsLayout {
        SettingsLayout::compute(&LayoutInput {
            model,
            tab: cfg.tab,
            scroll_y: cfg.scroll_y,
            width: cfg.width,
            height: cfg.height,
            scale: cfg.scale,
            status: &cfg.status,
            focused_rule: cfg.focused,
            confirm_discard: cfg.confirm,
        })
    }

    fn center(rect: Rect) -> (i32, i32) {
        (rect.left + rect.width() / 2, rect.top + rect.height() / 2)
    }

    fn hit_rect(layout: &SettingsLayout, rect: Rect) -> Option<Action> {
        let (x, y) = center(rect);
        layout.hit(x, y)
    }

    // ----- Model helpers -----

    #[test]
    fn weekday_labels_bits_and_hit_labels() {
        assert_eq!(WEEKDAY_LABELS, ["M", "T", "W", "T", "F", "S", "S"]);
        let mut rule = make_rule("r", SettingsTargetKind::Site, "x.com", 30, 0x7F, 1);
        for day in 0..7 {
            assert!(rule.weekday_on(day), "day {day}");
        }
        assert!(rule.toggle_weekday(2));
        assert!(!rule.weekday_on(2));
        assert_eq!(rule.weekday_mask, 0x7B);
        // Out-of-range days are ignored.
        assert!(!rule.toggle_weekday(7));
        assert!(!rule.weekday_on(7));
        assert_eq!(rule.weekday_mask, 0x7B);
        assert!(rule.toggle_weekday(2));
        assert_eq!(rule.weekday_mask, 0x7F);
    }

    #[test]
    fn limit_stepper_steps_by_five_and_clamps() {
        assert_eq!(step_limit(30, 1), 35);
        assert_eq!(step_limit(30, -1), 25);
        assert_eq!(step_limit(1, -1), 1);
        assert_eq!(step_limit(0, -1), 1);
        assert_eq!(step_limit(0, 1), 5);
        assert_eq!(step_limit(718, 1), 720);
        assert_eq!(step_limit(719, 1), 720);
        assert_eq!(step_limit(720, 1), 720);
        assert_eq!(step_limit(u32::MAX, 1), 720);
        assert_eq!(format_limit(30), "30 min");
        let mut rule = make_rule("r", SettingsTargetKind::Site, "x.com", 30, 0x7F, 1);
        assert!(rule.step_limit(1));
        assert_eq!(rule.limit_min, 35);
        rule.limit_min = 720;
        assert!(!rule.step_limit(1));
        assert_eq!(rule.limit_min, 720);
    }

    #[test]
    fn quiet_clock_steps_wrap_midnight_and_formats_24h() {
        assert_eq!(format_hhmm(0), "00:00");
        assert_eq!(format_hhmm(22 * 60 + 30), "22:30");
        assert_eq!(format_hhmm(1439), "23:59");
        assert_eq!(format_hhmm(1440), "00:00");
        assert_eq!(step_quiet_min(22 * 60 + 30, 2), 23 * 60);
        assert_eq!(step_quiet_min(22 * 60 + 30, -1), 22 * 60 + 15);
        assert_eq!(step_quiet_min(23 * 60 + 45, 1), 0);
        assert_eq!(step_quiet_min(0, -1), 23 * 60 + 45);
        assert_eq!(step_quiet_min(30, -3), 23 * 60 + 45);
        assert_eq!(format_hhmm(step_quiet_min(23 * 60 + 45, 1)), "00:00");
        assert_eq!(format_hhmm(step_quiet_min(0, -1)), "23:45");
    }

    #[test]
    fn idle_threshold_steps_and_formats() {
        assert_eq!(format_idle(0), "0 s");
        assert_eq!(format_idle(45), "45 s");
        assert_eq!(format_idle(60), "1 min");
        assert_eq!(format_idle(90), "90 s");
        assert_eq!(format_idle(300), "5 min");
        assert_eq!(format_idle(900), "15 min");
        assert_eq!(step_idle(15, -1), 15);
        assert_eq!(step_idle(15, 1), 30);
        assert_eq!(step_idle(900, 1), 900);
        assert_eq!(step_idle(890, 1), 900);
        assert_eq!(step_idle(5, 1), 20);
        assert_eq!(step_idle(905, -1), 890);
        assert_eq!(step_idle(u32::MAX, 1), 900);
        assert_eq!(step_idle(0, -1), 15);
    }

    #[test]
    fn reset_hour_wraps_and_formats() {
        assert_eq!(format_reset_hour(4), "04:00");
        assert_eq!(format_reset_hour(0), "00:00");
        assert_eq!(format_reset_hour(23), "23:00");
        assert_eq!(step_reset_hour(23, 1), 0);
        assert_eq!(step_reset_hour(0, -1), 23);
        assert_eq!(step_reset_hour(4, -1), 3);
        assert_eq!(step_reset_hour(22, 3), 1);
        assert_eq!(step_reset_hour(23, 24), 23);
    }

    #[test]
    fn tone_level_and_ceiling_stay_consistent() {
        let mut rule = make_rule("r", SettingsTargetKind::Site, "x.com", 30, 0x7F, 1);
        assert_eq!((rule.level, rule.ceiling), (1, 1));
        assert!(rule.set_level(2));
        assert_eq!((rule.level, rule.ceiling), (2, 2));
        assert!(!rule.set_level(2));
        assert!(rule.set_escalate(true));
        assert_eq!((rule.escalate_on_reopen, rule.ceiling), (true, 3));
        rule.set_level(3);
        assert_eq!((rule.level, rule.ceiling), (3, 4));
        rule.set_level(4);
        assert_eq!((rule.level, rule.ceiling), (4, 4)); // ceiling caps at 4
        assert!(rule.set_escalate(false));
        assert_eq!((rule.escalate_on_reopen, rule.ceiling), (false, 4));
        rule.set_level(1);
        assert_eq!((rule.level, rule.ceiling), (1, 1));
        rule.set_level(9);
        assert_eq!((rule.level, rule.ceiling), (4, 4));
        assert_eq!(ceiling_for(0, true), 1);
        assert_eq!(ceiling_for(0, false), 0);
        assert_eq!(ceiling_for(3, true), 4);
        assert_eq!(ceiling_for(4, true), 4);
        assert_eq!(clamp_level(7), 4);
    }

    #[test]
    fn legacy_levels_keep_extra_segments_and_names() {
        assert_eq!(tone_segment_count(0), 3);
        assert_eq!(tone_segment_count(1), 3);
        assert_eq!(tone_segment_count(2), 3);
        assert_eq!(tone_segment_count(3), 4);
        assert_eq!(tone_segment_count(4), 5);
        assert_eq!(tone_segment_count(9), 5);
        assert_eq!(TONE_NAMES, ["Quiet", "Gentle", "Coach", "Snarky", "Savage"]);
        assert_eq!(tone_name(0), "Quiet");
        assert_eq!(tone_name(2), "Coach");
        assert_eq!(tone_name(3), "Snarky");
        assert_eq!(tone_name(4), "Savage");
        assert_eq!(tone_name(9), "Tone");
        let rule = make_rule("r", SettingsTargetKind::Site, "x.com", 30, 0x7F, 4);
        assert_eq!(rule.tone_segment_count(), 5);
        assert_eq!(rule.level, 4); // untouched until the user edits it
    }

    #[test]
    fn kind_cycles_and_skips_group_without_groups() {
        let mut model = sample_model();
        let idx = model.add_rule();
        assert_eq!(model.rules[idx].target_kind, SettingsTargetKind::Site);
        assert_eq!(model.rules[idx].target_value, "example.com");
        // Site -> Group picks the first group name.
        assert!(model.cycle_kind(idx));
        assert_eq!(model.rules[idx].target_kind, SettingsTargetKind::Group);
        assert_eq!(model.rules[idx].target_value, "Social");
        // Group -> App keeps the value; App -> Site.
        assert!(model.cycle_kind(idx));
        assert_eq!(model.rules[idx].target_kind, SettingsTargetKind::App);
        assert_eq!(model.rules[idx].target_value, "Social");
        assert!(model.cycle_kind(idx));
        assert_eq!(model.rules[idx].target_kind, SettingsTargetKind::Site);

        // Without groups, Site cycles straight back to App.
        let mut no_groups = model.clone();
        no_groups.group_names.clear();
        assert!(no_groups.cycle_kind(idx));
        assert_eq!(no_groups.rules[idx].target_kind, SettingsTargetKind::App);
        assert!(no_groups.cycle_kind(idx));
        assert_eq!(no_groups.rules[idx].target_kind, SettingsTargetKind::Site);
        assert_eq!(
            SettingsTargetKind::Group.next_kind(false),
            SettingsTargetKind::App
        );
        assert_eq!(
            SettingsTargetKind::Group.next_kind(true),
            SettingsTargetKind::App
        );
        assert!(!no_groups.cycle_kind(99));

        // A value that already names a group advances to the next group.
        let mut with_group = sample_model();
        with_group.rules[0].target_kind = SettingsTargetKind::Site;
        with_group.rules[0].target_value = "Work".to_string();
        assert!(with_group.cycle_kind(0));
        assert_eq!(with_group.rules[0].target_kind, SettingsTargetKind::Group);
        assert_eq!(with_group.rules[0].target_value, "Evening");
    }

    #[test]
    fn group_field_cycles_group_names() {
        let mut model = sample_model();
        assert_eq!(model.rules[3].target_value, "Social");
        assert!(model.cycle_group(3));
        assert_eq!(model.rules[3].target_value, "Work");
        assert!(model.cycle_group(3));
        assert_eq!(model.rules[3].target_value, "Evening");
        assert!(model.cycle_group(3));
        assert_eq!(model.rules[3].target_value, "Social");
        // Only Group rules cycle.
        assert!(!model.cycle_group(0));
        assert_eq!(model.rules[0].target_value, "x.com");
        // Unknown value jumps to the first group.
        model.rules[3].target_value = "Missing".to_string();
        assert!(model.cycle_group(3));
        assert_eq!(model.rules[3].target_value, "Social");
        // Single group: nothing to cycle.
        let mut single = model.clone();
        single.group_names = vec!["Only".to_string()];
        single.rules[3].target_value = "Only".to_string();
        assert!(!single.cycle_group(3));
        single.group_names.clear();
        assert!(!single.cycle_group(3));
    }

    #[test]
    fn add_rule_uses_defaults_and_unique_ids() {
        let mut model = sample_model();
        assert_eq!(model.next_rule_id(), "rule-1");
        let idx = model.add_rule();
        assert_eq!(idx, 4);
        let added = model.rules[idx].clone();
        assert_eq!(added.id, "rule-1");
        assert_eq!(added.target_kind, SettingsTargetKind::Site);
        assert_eq!(added.target_value, "example.com");
        assert_eq!(added.limit_min, 30);
        assert_eq!(added.weekday_mask, 0x7F);
        assert_eq!(added.level, 1);
        assert_eq!(added.ceiling, 1);
        assert!(!added.escalate_on_reopen);
        assert!(added.enabled);
        assert_eq!(model.next_rule_id(), "rule-2");

        // Gaps are filled first, existing ids are never reused.
        model.rules.push(SettingsRule {
            id: "rule-4".to_string(),
            ..added.clone()
        });
        assert_eq!(model.next_rule_id(), "rule-2");
        model.rules.push(SettingsRule {
            id: "rule-2".to_string(),
            ..added
        });
        assert_eq!(model.next_rule_id(), "rule-3");

        // Default tone comes from the model, clamped to 0..=4.
        let mut m2 = sample_model();
        m2.default_level = 3;
        let r = m2.new_rule();
        assert_eq!((r.level, r.ceiling), (3, 3));
        m2.default_level = 9;
        let r = m2.new_rule();
        assert_eq!((r.level, r.ceiling), (4, 4));
        m2.default_level = 0;
        let r = m2.new_rule();
        assert_eq!((r.level, r.ceiling), (0, 0));
    }

    #[test]
    fn remove_rule_handles_bounds_and_keeps_order() {
        let mut model = sample_model();
        let removed = model.remove_rule(1).expect("rule 1 exists");
        assert_eq!(removed.id, "youtube");
        assert_eq!(
            model
                .rules
                .iter()
                .map(|r| r.id.as_str())
                .collect::<Vec<_>>(),
            vec!["x", "discord", "social-group"]
        );
        assert!(model.remove_rule(3).is_none());
        assert!(model.remove_rule(usize::MAX).is_none());
        while model.remove_rule(0).is_some() {}
        assert!(model.rules.is_empty());
        assert_eq!(model.next_rule_id(), "rule-1");
    }

    #[test]
    fn validation_catches_empty_target_limit_and_duplicate_ids() {
        let model = sample_model();
        assert_eq!(model.validate(), Ok(()));
        assert_eq!(
            SettingsModel {
                rules: vec![],
                ..model.clone()
            }
            .validate(),
            Ok(())
        );

        let mut m = model.clone();
        m.rules[1].target_value = "   ".to_string();
        let err = m.validate().unwrap_err();
        assert_eq!(err.rule_index, Some(1));
        assert_eq!(err.message, "Rule 2 needs a target.");
        assert_eq!(err.to_string(), err.message);
        assert_eq!(
            Status::Invalid(err.clone()).text(),
            "Rule 2 needs a target."
        );

        let mut m = model.clone();
        m.rules[3].target_value = " ".to_string();
        let err = m.validate().unwrap_err();
        assert_eq!(err.rule_index, Some(3));
        assert_eq!(err.message, "Rule 4 needs a group.");

        let mut m = model.clone();
        m.rules[0].limit_min = 0;
        let err = m.validate().unwrap_err();
        assert_eq!(err.rule_index, Some(0));
        assert!(err.message.contains("at least 1 minute"), "{}", err.message);

        let mut m = model.clone();
        m.rules[2].id = "  ".to_string();
        let err = m.validate().unwrap_err();
        assert_eq!(err.rule_index, Some(2));
        assert!(err.message.contains("needs an id"), "{}", err.message);

        let mut m = model.clone();
        m.rules[2].id = "x".to_string();
        let err = m.validate().unwrap_err();
        assert_eq!(err.rule_index, Some(2));
        assert!(err.message.contains("duplicate id"), "{}", err.message);

        // Surrounding whitespace in the target is fine.
        let mut m = model.clone();
        m.rules[0].target_value = "  x.com  ".to_string();
        assert_eq!(m.validate(), Ok(()));
    }

    #[test]
    fn text_input_insert_and_backspace() {
        let mut value = "discord".to_string();
        let mut select_all = false;
        assert!(input_insert_char(&mut value, 'x', &mut select_all));
        assert_eq!(value, "discordx");
        assert!(!input_insert_char(&mut value, '\n', &mut select_all));
        assert!(!input_insert_char(&mut value, '\u{7f}', &mut select_all));
        assert_eq!(value, "discordx");

        // Typing while everything is selected replaces the field.
        select_all = true;
        assert!(input_insert_char(&mut value, 'y', &mut select_all));
        assert_eq!(value, "y");
        assert!(!select_all);

        // 64-character cap.
        let mut value = "a".repeat(MAX_TARGET_CHARS);
        let mut select_all = false;
        assert!(!input_insert_char(&mut value, 'b', &mut select_all));
        assert_eq!(value.chars().count(), MAX_TARGET_CHARS);
        select_all = true;
        assert!(input_insert_char(&mut value, 'b', &mut select_all));
        assert_eq!(value, "b");

        // Backspace: last scalar, or clear everything when all is selected.
        let mut value = "abcé".to_string();
        let mut select_all = false;
        assert!(input_backspace(&mut value, &mut select_all));
        assert_eq!(value, "abc");
        select_all = true;
        assert!(input_backspace(&mut value, &mut select_all));
        assert_eq!(value, "");
        assert!(!select_all);
        assert!(!input_backspace(&mut value, &mut select_all));
        select_all = true;
        assert!(!input_backspace(&mut value, &mut select_all));
        assert!(!select_all);
    }

    #[test]
    fn text_input_paste_sanitizes_trims_and_caps() {
        let mut value = "old".to_string();
        let mut select_all = true;
        assert!(input_paste(
            &mut value,
            "  youtube.com \r\n",
            &mut select_all
        ));
        assert_eq!(value, "youtube.com");
        assert!(!select_all);
        // Empty / control-only paste changes nothing.
        assert!(!input_paste(&mut value, "   \n\t", &mut select_all));
        assert_eq!(value, "youtube.com");
        // Overflow is truncated to 64 characters.
        assert!(input_paste(&mut value, &"a".repeat(100), &mut select_all));
        assert_eq!(value.chars().count(), MAX_TARGET_CHARS);
        assert!(value.starts_with("youtube.com"));
        assert!(!input_paste(&mut value, "more", &mut select_all));
        // Paste replaces an active select-all.
        select_all = true;
        assert!(input_paste(&mut value, " x.com ", &mut select_all));
        assert_eq!(value, "x.com");
        assert!(!select_all);
        // Multi-line paste is flattened: control characters are stripped.
        assert!(input_paste(&mut value, "a\nb\tc", &mut select_all));
        assert_eq!(value, "x.comabc");
    }

    #[test]
    fn text_input_utf16_handles_surrogates_and_controls() {
        let mut value = String::new();
        let mut select_all = false;
        let mut high = None;
        assert!(push_utf16(
            &mut value,
            'a' as u16,
            &mut high,
            &mut select_all
        ));
        assert_eq!(value, "a");
        // U+1F600 = D83D DE00.
        assert!(!push_utf16(&mut value, 0xD83D, &mut high, &mut select_all));
        assert_eq!(high, Some(0xD83D));
        assert!(push_utf16(&mut value, 0xDE00, &mut high, &mut select_all));
        assert_eq!(value, "a\u{1F600}");
        assert!(high.is_none());
        // Backspace (0x08) is not printable.
        assert!(!push_utf16(&mut value, 0x08, &mut high, &mut select_all));
        assert_eq!(value, "a\u{1F600}");
        // Stray high surrogate followed by a normal character is dropped.
        assert!(!push_utf16(&mut value, 0xD83D, &mut high, &mut select_all));
        assert!(push_utf16(
            &mut value,
            'b' as u16,
            &mut high,
            &mut select_all
        ));
        assert_eq!(value, "a\u{1F600}b");
        // Unpaired low surrogate is ignored.
        assert!(!push_utf16(&mut value, 0xDE00, &mut high, &mut select_all));
        assert_eq!(value, "a\u{1F600}b");
    }

    #[test]
    fn rule_display_text_and_kind_labels() {
        let mut rule = make_rule("r", SettingsTargetKind::Site, "  ", 30, 0x7F, 1);
        assert_eq!(rule.target_display_text(), "youtube.com");
        rule.target_kind = SettingsTargetKind::App;
        assert_eq!(rule.target_display_text(), "discord.exe");
        rule.target_kind = SettingsTargetKind::Group;
        assert_eq!(rule.target_display_text(), "Select a group");
        rule.target_value = " Work ".to_string();
        assert_eq!(rule.target_display_text(), "Work");
        assert_eq!(SettingsTargetKind::App.label(), "APP");
        assert_eq!(SettingsTargetKind::Site.label(), "SITE");
        assert_eq!(SettingsTargetKind::Group.label(), "GROUP");
        assert_eq!(SettingsTargetKind::ALL.len(), 3);
        assert_eq!(
            tracked_width_px("ABC", 11, true, 1),
            text_width_px("ABC", 11, true) + 2
        );
        assert_eq!(tracked_width_px("", 11, true, 1), 0);
    }

    #[test]
    fn status_texts_tones_and_save_states() {
        let invalid = ValidationError {
            rule_index: Some(1),
            message: "Rule 2 needs a target.".to_string(),
        };
        let cases: [(Status, &str, StatusTone, bool, bool); 5] = [
            (
                Status::Clean,
                "All changes saved",
                StatusTone::Muted,
                false,
                false,
            ),
            (
                Status::Dirty,
                "Unsaved changes",
                StatusTone::Warning,
                true,
                true,
            ),
            (Status::Saved, "Saved", StatusTone::Success, false, false),
            (
                Status::Invalid(invalid.clone()),
                "Rule 2 needs a target.",
                StatusTone::Danger,
                false,
                true,
            ),
            (
                Status::SaveError("disk full".to_string()),
                "Couldn't save",
                StatusTone::Danger,
                true,
                true,
            ),
        ];
        for (status, text, tone, enabled, clickable) in cases {
            assert_eq!(status.text(), text);
            assert_eq!(status.tone(), tone);
            assert_eq!(status.save_enabled(), enabled, "{status:?}");
            assert_eq!(status.save_clickable(), clickable, "{status:?}");
        }
        assert_eq!(
            Status::SaveError("disk full".into()).banner(),
            Some("disk full")
        );
        assert_eq!(Status::Dirty.banner(), None);
        assert_eq!(Status::Invalid(invalid.clone()).invalid_rule(), Some(1));
        assert_eq!(Status::Clean.invalid_rule(), None);
        assert_eq!(invalid.rule_index, Some(1));
    }

    // ----- Layout -----

    #[test]
    fn layout_default_size_header_sidebar_and_rules() {
        let model = sample_model();
        let layout = compute(&model, &Cfg::default());
        assert_eq!((layout.width, layout.height, layout.scale), (780, 600, 1.0));

        // Header.
        assert_eq!(layout.header.rect, Rect::new(0, 0, 780, 64));
        assert_eq!(layout.header.divider, Rect::new(0, 63, 780, 64));
        assert_eq!(layout.header.dot, Rect::new(24, 27, 34, 37));
        assert_eq!(layout.header.wordmark.text, "StillOnTask");
        assert_eq!(layout.header.suffix.text, "/ Settings");
        assert_eq!(layout.header.wordmark.rect.left, 44);
        assert_eq!(
            layout.header.suffix.rect.left,
            layout.header.wordmark.rect.right + 8
        );
        assert_eq!(layout.header.save.rect.right, 780 - 24);
        assert_eq!(
            layout.header.close.rect.right + 8,
            layout.header.save.rect.left
        );
        assert_eq!(layout.header.save.rect.height(), 30);
        assert_eq!(layout.header.save.radius_px, 15);
        assert!(!layout.header.save.enabled);
        assert!(!layout.header.save_clickable);
        assert_eq!(layout.header.status.text, "All changes saved");
        assert_eq!(
            layout.header.status.rect.right,
            layout.header.close.rect.left - 14
        );

        // Sidebar.
        assert_eq!(layout.sidebar.rect, Rect::new(0, 64, 190, 600));
        assert_eq!(layout.sidebar.items.len(), 3);
        assert_eq!(layout.sidebar.items[0].rect, Rect::new(14, 110, 176, 148));
        assert_eq!(layout.sidebar.items[1].rect, Rect::new(14, 152, 176, 190));
        assert_eq!(layout.sidebar.items[2].rect, Rect::new(14, 194, 176, 232));
        assert!(layout.sidebar.items[0].selected);
        assert!(!layout.sidebar.items[1].selected && !layout.sidebar.items[2].selected);
        assert_eq!(layout.sidebar.footer.text, "MIT · local-only");
        assert_eq!(layout.sidebar.footer.rect.bottom, 600 - 18);
        assert_eq!(layout.sidebar.edge, Rect::new(189, 64, 190, 600));

        // Pane header and viewport.
        assert_eq!(layout.pane.title.text, "Rules");
        assert_eq!(layout.pane.count.as_ref().unwrap().text, "4");
        assert_eq!(layout.pane.add_rule.as_ref().unwrap().rect.right, 780 - 26);
        assert_eq!(layout.pane.add_rule.as_ref().unwrap().rect.height(), 30);
        assert!(layout.pane.banner.is_none());
        assert_eq!(layout.pane.viewport, Rect::new(216, 132, 754, 582));
        assert!(layout.pane.empty_text.is_none());

        // Rule cards: 126 DIP tall, 12 DIP apart.
        assert_eq!(layout.rules.len(), 4);
        for (i, card) in layout.rules.iter().enumerate() {
            let top = 132 + i as i32 * (126 + 12);
            assert_eq!(card.rect, Rect::new(216, top, 754, top + 126));
            assert_eq!(card.rect.height(), RULE_CARD_HEIGHT_DIP);
            assert_eq!(card.index, i);
        }
        // 4 * 126 + 3 * 12 = 540 content; viewport 450 -> 90 scrollable.
        assert_eq!(layout.scroll_max, 90);
        assert_eq!(layout.scroll_y, 0);
        let sb = layout.pane.scrollbar.as_ref().expect("rules overflow");
        assert_eq!(sb.track, Rect::new(762, 132, 768, 582));
        assert_eq!(sb.thumb, Rect::new(762, 132, 768, 507));
        assert_eq!(sb.thumb.height(), 375); // ceil(450 * 450 / 540)
        assert!(layout.schedule.is_none() && layout.general.is_none());
    }

    #[test]
    fn rule_card_controls_geometry_and_hit_testing() {
        let model = sample_model();
        let layout = compute(
            &model,
            &Cfg {
                status: Status::Dirty,
                ..Cfg::default()
            },
        );
        let card = &layout.rules[0];
        assert_eq!(card.badge.rect, Rect::new(230, 148, 286, 172));
        assert_eq!(card.badge.text, "SITE");
        assert_eq!(card.delete, Rect::new(714, 147, 740, 173));
        assert_eq!(card.enabled.rect, Rect::new(670, 150, 706, 170));
        assert!(card.enabled.on && card.enabled.enabled);
        assert_eq!(card.target, Rect::new(294, 146, 662, 174));
        assert!(card.target_editable);
        assert!(!card.target_is_placeholder);
        assert_eq!(card.target_text.text, "x.com");
        assert_eq!(card.target_text.rect, Rect::new(304, 146, 652, 174));
        assert!(!card.target_invalid && !card.limit_invalid);

        assert_eq!(card.limit_label.text, "DAILY LIMIT");
        assert_eq!(card.limit_stepper.minus, Rect::new(333, 185, 357, 209));
        assert_eq!(card.limit_stepper.value.rect, Rect::new(357, 185, 411, 209));
        assert_eq!(card.limit_stepper.value.text, "30 min");
        assert_eq!(card.limit_stepper.plus, Rect::new(411, 185, 435, 209));

        assert_eq!(card.escalate.rect, Rect::new(708, 188, 740, 206));
        assert!(!card.escalate.on);
        assert_eq!(card.escalate_label.text, "Sharper on reopen");
        assert_eq!(card.escalate_label.rect.right, 702);

        assert_eq!(card.weekdays.len(), 7);
        for (day, chip) in card.weekdays.iter().enumerate() {
            assert_eq!(chip.day as usize, day);
            assert_eq!(chip.label, WEEKDAY_LABELS[day]);
            let x = 230 + day as i32 * 27;
            assert_eq!(chip.rect, Rect::new(x, 219, x + 24, 243));
            assert!(chip.on);
        }
        assert_eq!(card.tone.rect, Rect::new(570, 218, 740, 244));
        assert_eq!(
            card.tone
                .segments
                .iter()
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Quiet", "Gentle", "Coach"]
        );
        assert_eq!(card.tone.segments[0].rect, Rect::new(570, 218, 623, 244));
        assert_eq!(card.tone.segments[1].rect, Rect::new(623, 218, 683, 244));
        assert_eq!(card.tone.segments[2].rect, Rect::new(683, 218, 740, 244));
        assert!(card.tone.segments[1].selected);
        assert!(!card.tone.segments[0].selected && !card.tone.segments[2].selected);

        // Hit-testing every control.
        assert_eq!(hit_rect(&layout, card.badge.rect), Some(Action::Kind(0)));
        assert_eq!(hit_rect(&layout, card.target), Some(Action::FocusTarget(0)));
        assert_eq!(
            hit_rect(&layout, card.enabled.rect),
            Some(Action::ToggleEnabled(0))
        );
        assert_eq!(hit_rect(&layout, card.delete), Some(Action::DeleteRule(0)));
        assert_eq!(
            hit_rect(&layout, card.limit_stepper.minus),
            Some(Action::LimitDelta(0, -1))
        );
        assert_eq!(
            hit_rect(&layout, card.limit_stepper.plus),
            Some(Action::LimitDelta(0, 1))
        );
        assert_eq!(
            hit_rect(&layout, card.escalate.rect),
            Some(Action::Escalate(0))
        );
        for (day, chip) in card.weekdays.iter().enumerate() {
            assert_eq!(
                hit_rect(&layout, chip.rect),
                Some(Action::Weekday(0, day as u8))
            );
        }
        for segment in &card.tone.segments {
            assert_eq!(
                hit_rect(&layout, segment.rect),
                Some(Action::Tone(0, segment.level))
            );
        }
        // Row 2 of the second rule belongs to rule 1, not rule 0.
        let card1 = &layout.rules[1];
        assert_eq!(
            hit_rect(&layout, card1.limit_stepper.plus),
            Some(Action::LimitDelta(1, 1))
        );
        assert_eq!(
            hit_rect(&layout, card1.weekdays[6].rect),
            Some(Action::Weekday(1, 6))
        );
        assert!(!card1.weekdays[5].on && !card1.weekdays[6].on); // mask 0x1F = Mon..Fri
        assert_eq!(card1.limit_stepper.value.text, "45 min");
        assert!(card1.tone.segments[2].selected); // Coach

        // Group card: not editable, shows the group name.
        let group = &layout.rules[3];
        assert_eq!(group.badge.text, "GROUP");
        assert!(!group.target_editable);
        assert_eq!(group.target_text.text, "Social");
        assert_eq!(hit_rect(&layout, group.badge.rect), Some(Action::Kind(3)));
        assert_eq!(
            hit_rect(&layout, group.target),
            Some(Action::FocusTarget(3))
        );
    }

    #[test]
    fn scrolled_out_card_controls_are_not_hittable() {
        let model = sample_model();
        let cfg = Cfg {
            status: Status::Dirty,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        // The 4th card starts at y=546; its row 1 is visible, row 2 is below the viewport.
        let group = &layout.rules[3];
        assert_eq!(hit_rect(&layout, group.badge.rect), Some(Action::Kind(3)));
        let (x, y) = center(group.limit_stepper.minus);
        assert!(y >= layout.pane.viewport.bottom);
        assert_eq!(layout.hit(x, y), None);

        // Scrolled to the bottom: row 2 is now visible and clickable.
        let scrolled = compute(
            &model,
            &Cfg {
                scroll_y: 90,
                ..cfg.clone()
            },
        );
        assert_eq!(scrolled.scroll_y, 90);
        assert_eq!(
            scrolled.rules[3].rect,
            Rect::new(216, 546 - 90, 754, 672 - 90)
        );
        assert_eq!(
            hit_rect(&scrolled, scrolled.rules[3].limit_stepper.minus),
            Some(Action::LimitDelta(3, -1))
        );
        // Card 0's badge has scrolled above the viewport: clipped, not clickable.
        let (bx, by) = center(scrolled.rules[0].badge.rect);
        assert!(by < scrolled.pane.viewport.top);
        assert_eq!(scrolled.hit(bx, by), None);
        // Its row 3 is still partly visible inside the viewport and stays clickable.
        let (tx, ty) = center(scrolled.rules[0].tone.segments[0].rect);
        assert!(scrolled.pane.viewport.contains(tx, ty));
        assert_eq!(scrolled.hit(tx, ty), Some(Action::Tone(0, 0)));
    }

    #[test]
    fn scroll_offset_clamps_and_scrollbar_tracks_it() {
        let model = sample_model();
        let cfg = Cfg::default();
        let top = compute(&model, &cfg);
        let bottom = compute(
            &model,
            &Cfg {
                scroll_y: 90,
                ..cfg.clone()
            },
        );
        let over = compute(
            &model,
            &Cfg {
                scroll_y: 10_000,
                ..cfg.clone()
            },
        );
        let under = compute(
            &model,
            &Cfg {
                scroll_y: -50,
                ..cfg.clone()
            },
        );
        assert_eq!(top.scroll_y, 0);
        assert_eq!(bottom.scroll_y, 90);
        assert_eq!(over.scroll_y, 90);
        assert_eq!(under.scroll_y, 0);
        assert_eq!(top.scroll_max, 90);
        assert_eq!(top.rules[3].rect.bottom, top.pane.viewport.bottom + 90);
        // At maximum scroll the last card's bottom sits on the viewport bottom.
        assert_eq!(bottom.rules[3].rect.bottom, bottom.pane.viewport.bottom);
        // Thumb travels from the top of the track to the bottom.
        let top_thumb = top.pane.scrollbar.as_ref().unwrap().thumb;
        let bottom_thumb = bottom.pane.scrollbar.as_ref().unwrap().thumb;
        assert_eq!(top_thumb.top, top.pane.viewport.top);
        assert_eq!(bottom_thumb.bottom, bottom.pane.viewport.bottom);
        assert_eq!(bottom_thumb.top, 207); // travel 75 = 450 - 375
        assert_eq!(top_thumb.height(), bottom_thumb.height());
    }

    #[test]
    fn scrollbar_and_scroll_helpers() {
        let track = Rect::new(762, 132, 768, 582); // 450 tall
        assert_eq!(clamp_scroll(-5, 900, 450), 0);
        assert_eq!(clamp_scroll(500, 900, 450), 450);
        assert_eq!(clamp_scroll(50, 300, 450), 0);
        assert_eq!(
            scrollbar_thumb(track, 400, 450, 0, 32),
            None,
            "content fits"
        );
        assert_eq!(scrollbar_thumb(track, 450, 450, 0, 32), None);
        assert_eq!(
            scrollbar_thumb(Rect::new(0, 0, 6, 0), 900, 450, 0, 32),
            None
        );

        let thumb = scrollbar_thumb(track, 900, 450, 0, 32).unwrap();
        assert_eq!(thumb, Rect::new(762, 132, 768, 357)); // 225 tall
        let mid = scrollbar_thumb(track, 900, 450, 225, 32).unwrap();
        assert_eq!(mid.top, 245); // 132 + round(225 * 225 / 450)
        let end = scrollbar_thumb(track, 900, 450, 9999, 32).unwrap();
        assert_eq!(end.bottom, 582);
        let tiny = scrollbar_thumb(track, 50_000, 450, 0, 32).unwrap();
        assert_eq!(tiny.height(), 32);

        assert_eq!(scroll_from_thumb_top(track, 900, 450, 132, 225), 0);
        assert_eq!(scroll_from_thumb_top(track, 900, 450, 582, 225), 450);
        assert_eq!(scroll_from_thumb_top(track, 900, 450, 132 + 112, 225), 224);
        assert_eq!(scroll_from_thumb_top(track, 900, 450, 0, 225), 0);
        assert_eq!(scroll_from_thumb_top(track, 900, 450, 9999, 225), 450);
        assert_eq!(scroll_from_thumb_top(track, 400, 450, 300, 100), 0);
    }

    #[test]
    fn header_buttons_and_status_follow_status() {
        let model = sample_model();
        let invalid = ValidationError {
            rule_index: Some(1),
            message: "Rule 2 needs a target.".to_string(),
        };
        let cases = [
            (
                Status::Clean,
                "All changes saved",
                StatusTone::Muted,
                false,
                false,
            ),
            (
                Status::Dirty,
                "Unsaved changes",
                StatusTone::Warning,
                true,
                true,
            ),
            (Status::Saved, "Saved", StatusTone::Success, false, false),
            (
                Status::Invalid(invalid),
                "Rule 2 needs a target.",
                StatusTone::Danger,
                false,
                true,
            ),
            (
                Status::SaveError("disk full".to_string()),
                "Couldn't save",
                StatusTone::Danger,
                true,
                true,
            ),
        ];
        for (status, text, tone, enabled, clickable) in cases {
            let layout = compute(
                &model,
                &Cfg {
                    status: status.clone(),
                    ..Cfg::default()
                },
            );
            assert_eq!(layout.header.save.enabled, enabled, "{status:?}");
            assert_eq!(layout.header.save_clickable, clickable, "{status:?}");
            assert_eq!(layout.header.status.text, text, "{status:?}");
            assert_eq!(status.tone(), tone, "{status:?}");
            assert_eq!(
                hit_rect(&layout, layout.header.save.rect),
                clickable.then_some(Action::Save),
                "{status:?}"
            );
            assert_eq!(
                hit_rect(&layout, layout.header.close.rect),
                Some(Action::Close)
            );
        }
    }

    #[test]
    fn sidebar_nav_and_add_rule_hit_targets() {
        let model = sample_model();
        let layout = compute(&model, &Cfg::default());
        for item in &layout.sidebar.items {
            assert_eq!(hit_rect(&layout, item.rect), Some(Action::Nav(item.tab)));
        }
        let footer = layout.sidebar.footer.rect;
        assert_eq!(hit_rect(&layout, footer), None);
        assert_eq!(hit_rect(&layout, layout.pane.title.rect), None);
        let add = layout.pane.add_rule.as_ref().unwrap();
        assert_eq!(hit_rect(&layout, add.rect), Some(Action::AddRule));
        // Count badge is not clickable.
        assert_eq!(
            hit_rect(&layout, layout.pane.count.as_ref().unwrap().rect),
            None
        );
    }

    #[test]
    fn confirm_overlay_centers_and_blocks_everything_behind() {
        let model = sample_model();
        let cfg = Cfg {
            status: Status::Dirty,
            confirm: true,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        let overlay = layout.overlay.as_ref().expect("overlay visible");
        assert_eq!(overlay.scrim, Rect::new(0, 0, 780, 600));
        assert_eq!(overlay.card, Rect::new(200, 233, 580, 367));
        assert_eq!(overlay.title.text, "Discard unsaved changes?");
        assert_eq!(overlay.body.text, "Your edits will be lost.");
        assert_eq!(overlay.discard.right, 580 - 20);
        assert_eq!(overlay.discard.bottom, 367 - 20);
        assert_eq!(overlay.keep.right + 8, overlay.discard.left);
        assert_eq!(overlay.keep.top, overlay.discard.top);
        assert_eq!(overlay.discard.height(), 30);
        assert_eq!(hit_rect(&layout, overlay.keep), Some(Action::ConfirmCancel));
        assert_eq!(
            hit_rect(&layout, overlay.discard),
            Some(Action::ConfirmDiscard)
        );

        // Everything behind the overlay is blocked.
        assert_eq!(layout.hit_targets.len(), 2);
        let (sx, sy) = center(layout.header.save.rect);
        assert_eq!(layout.hit(sx, sy), None);
        let nav = layout.sidebar.items[1].rect;
        assert_eq!(hit_rect(&layout, nav), None);
        let add = layout.pane.add_rule.as_ref().unwrap().rect;
        assert_eq!(hit_rect(&layout, add), None);
        let badge = layout.rules[0].badge.rect;
        assert_eq!(hit_rect(&layout, badge), None);

        // No overlay unless requested.
        assert!(compute(&model, &Cfg::default()).overlay.is_none());
    }

    #[test]
    fn layout_scales_at_100_150_200_percent() {
        let model = sample_model();
        let l100 = compute(&model, &Cfg::default());
        let l150 = compute(
            &model,
            &Cfg {
                width: 1170,
                height: 900,
                scale: 1.5,
                ..Cfg::default()
            },
        );
        let l200 = compute(
            &model,
            &Cfg {
                width: 1560,
                height: 1200,
                scale: 2.0,
                ..Cfg::default()
            },
        );

        assert_eq!(l150.header.rect.height(), 96);
        assert_eq!(l150.sidebar.rect.width(), 285);
        assert_eq!(l150.sidebar.items[0].rect.height(), 57);
        assert_eq!(l150.pane.viewport.top, 198); // 96 + 30 + 51 + 21
        assert_eq!(l150.pane.viewport.bottom, 873);
        assert_eq!(l150.rules[0].rect.height(), 189);
        assert_eq!(l150.rules[0].target.height(), 42);
        assert_eq!(l150.rules[0].weekdays[0].rect.width(), 36);
        assert_eq!(l150.rules[0].tone.rect.height(), 39);
        assert_eq!(l150.header.save.rect.height(), 45);
        assert_eq!(l150.header.save.radius_px, 23);
        assert_eq!(l150.scroll_max, (4 * 189 + 3 * 18) - (873 - 198));

        assert_eq!(l200.header.rect.height(), 128);
        assert_eq!(l200.sidebar.rect.width(), 380);
        assert_eq!(l200.pane.viewport, Rect::new(432, 264, 1508, 1164));
        assert_eq!(l200.rules[0].rect.height(), 252);
        assert_eq!(l200.rules[0].rect.left, 432);
        assert_eq!(l200.rules[0].rect.right, 1508);
        assert_eq!(l200.scroll_max, 180); // 4 * 252 + 3 * 24 - 900
        let sb = l200.pane.scrollbar.as_ref().unwrap();
        assert_eq!(sb.track.width(), 12);
        assert_eq!(sb.thumb.height(), 750); // 900 * 900 / 1080

        // f64-free sanity: 100% metrics are unchanged by computing at 1.0 again.
        assert_eq!(l100, compute(&model, &Cfg::default()));
        assert_eq!(l100.scroll_max, 90);
    }

    #[test]
    fn legacy_tone_wraps_at_min_width_but_stays_inline_at_default() {
        let mut model = sample_model();
        model.rules[0].level = 4;
        model.rules[0].ceiling = 4;
        let wide = compute(&model, &Cfg::default());
        let card = &wide.rules[0];
        assert_eq!(
            card.tone
                .segments
                .iter()
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Quiet", "Gentle", "Coach", "Snarky", "Savage"]
        );
        assert!(card.tone.segments[4].selected);
        assert_eq!(card.rect.height(), 126);
        assert_eq!(card.tone.rect.right, 740);
        assert_eq!(card.tone.rect.top, card.weekdays[0].rect.top - 1);
        // The legacy level is displayed as-is; nothing was rewritten.
        assert_eq!(model.rules[0].level, 4);

        let narrow_cfg = Cfg {
            width: MIN_WIDTH_DIP,
            ..Cfg::default()
        };
        let narrow = compute(&model, &narrow_cfg);
        assert_eq!(narrow.width, 660);
        let ncard = &narrow.rules[0];
        assert_eq!(ncard.rect.height(), 160);
        assert_eq!(ncard.tone.rect, Rect::new(230, 252, 230 + 296, 278));
        assert_eq!(ncard.tone.rect.top, ncard.rect.bottom - 14 - 26);
        assert_eq!(ncard.weekdays[0].rect.top, 219);
        assert!(ncard.tone.rect.right <= 620);
        // The 5 tone segments stay inside the card and are hittable.
        assert_eq!(
            hit_rect(&narrow, ncard.tone.segments[4].rect),
            Some(Action::Tone(0, 4))
        );
        assert_eq!(narrow.rules[1].rect.top, ncard.rect.bottom + 12);

        // Three-segment rules fit on row 3 even at minimum width.
        let three = &narrow.rules[1];
        assert_eq!(three.tone.segments.len(), 3);
        assert_eq!(three.rect.height(), 126);
        assert_eq!(three.tone.rect.right, 620);
        assert_eq!(three.tone.rect.top, three.weekdays[0].rect.top - 1);
    }

    #[test]
    fn empty_rules_show_empty_state_copy() {
        let model = SettingsModel {
            rules: vec![],
            ..sample_model()
        };
        let layout = compute(&model, &Cfg::default());
        assert_eq!(layout.pane.count.as_ref().unwrap().text, "0");
        assert!(layout.rules.is_empty());
        let empty = layout.pane.empty_text.as_ref().expect("empty state");
        assert_eq!(empty.text, "No rules yet — add one to start.");
        assert_eq!(empty.rect.top, layout.pane.viewport.top + 56);
        assert_eq!(empty.rect.left, 216);
        assert_eq!(layout.pane.scrollbar, None);
        assert_eq!(layout.scroll_max, 0);
        assert_eq!(hit_rect(&layout, empty.rect), None);
        // Scrolling is a no-op.
        let scrolled = compute(
            &model,
            &Cfg {
                scroll_y: 500,
                ..Cfg::default()
            },
        );
        assert_eq!(scrolled.scroll_y, 0);
    }

    #[test]
    fn invalid_draft_marks_rule_fields_and_keeps_save_clickable() {
        let mut model = sample_model();
        model.rules[1].target_value = "   ".to_string();
        let err = model.validate().unwrap_err();
        let layout = compute(
            &model,
            &Cfg {
                status: Status::Invalid(err),
                ..Cfg::default()
            },
        );
        assert!(layout.rules[1].target_invalid);
        assert!(!layout.rules[1].limit_invalid);
        assert!(!layout.rules[0].target_invalid);
        assert!(layout.rules[1].target_is_placeholder);
        assert_eq!(layout.rules[1].target_text.text, "youtube.com");
        assert_eq!(layout.header.status.text, "Rule 2 needs a target.");
        assert!(!layout.header.save.enabled);
        assert!(layout.header.save_clickable);
        assert_eq!(
            hit_rect(&layout, layout.header.save.rect),
            Some(Action::Save)
        );
        assert!(layout.pane.banner.is_none());

        model.rules[1].target_value = "youtube.com".to_string();
        model.rules[1].limit_min = 0;
        let err = model.validate().unwrap_err();
        let layout = compute(
            &model,
            &Cfg {
                status: Status::Invalid(err),
                ..Cfg::default()
            },
        );
        assert!(!layout.rules[1].target_invalid);
        assert!(layout.rules[1].limit_invalid);
        assert_eq!(layout.rules[1].limit_stepper.value.text, "0 min");
        assert!(layout.header.status.text.contains("at least 1 minute"));
    }

    #[test]
    fn save_error_banner_wraps_truncates_and_shifts_content() {
        let model = sample_model();
        let long = "Could not write config.toml: access is denied. ".repeat(12);
        let layout = compute(
            &model,
            &Cfg {
                status: Status::SaveError(long),
                ..Cfg::default()
            },
        );
        assert_eq!(layout.header.status.text, "Couldn't save");
        assert!(layout.header.save.enabled && layout.header.save_clickable);
        let banner = layout.pane.banner.as_ref().expect("error banner");
        assert_eq!(banner.rect, Rect::new(216, 84, 754, 84 + 20 + 3 * 19));
        assert_eq!(banner.rect.height(), 77);
        assert_eq!(banner.lines.len(), BANNER_MAX_LINES);
        assert!(banner.lines[2].text.ends_with('\u{2026}'));
        for line in &banner.lines {
            assert!(line.rect.left == 228 && line.rect.right == 742);
            assert_eq!(line.rect.height(), 19);
        }
        // Banner pushes the tab header and viewport down.
        assert_eq!(layout.pane.viewport.top, 84 + 77 + 14 + 34 + 14);
        assert_eq!(layout.pane.viewport.top, 223);
        assert_eq!(layout.rules[0].rect.top, layout.pane.viewport.top);
        assert_eq!(layout.scroll_max, 540 - layout.pane.viewport.height());
        // The status error message is shown instead of a banner.
        let short = compute(
            &model,
            &Cfg {
                status: Status::SaveError("Disk full".to_string()),
                ..Cfg::default()
            },
        );
        let sb = short.pane.banner.as_ref().unwrap();
        assert_eq!(sb.lines.len(), 1);
        assert_eq!(sb.lines[0].text, "Disk full");
        assert_eq!(sb.rect.height(), 19 + 20);
        assert_eq!(short.pane.viewport.top, 84 + 39 + 14 + 34 + 14);
        assert_eq!(short.pane.viewport.top, 185);
    }

    #[test]
    fn focused_target_keeps_full_text_for_caret_scrolling() {
        let mut model = sample_model();
        model.rules[0].target_value = "a".repeat(MAX_TARGET_CHARS);
        let unfocused = compute(&model, &Cfg::default());
        assert!(unfocused.rules[0].target_text.text.ends_with('\u{2026}'));
        assert!(unfocused.rules[0].target_text.text.chars().count() < MAX_TARGET_CHARS);

        let focused = compute(
            &model,
            &Cfg {
                focused: Some(0),
                ..Cfg::default()
            },
        );
        assert_eq!(
            focused.rules[0].target_text.text,
            "a".repeat(MAX_TARGET_CHARS)
        );
        // Group fields are never edited in place, so they stay ellipsized.
        let group_focus = compute(
            &model,
            &Cfg {
                focused: Some(3),
                ..Cfg::default()
            },
        );
        assert_eq!(group_focus.rules[3].target_text.text, "Social");
    }

    #[test]
    fn schedule_layout_and_hit_testing() {
        let model = sample_model();
        let cfg = Cfg {
            tab: Tab::Schedule,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        assert_eq!(layout.pane.title.text, "Schedule");
        assert!(layout.pane.count.is_none() && layout.pane.add_rule.is_none());
        assert!(layout.rules.is_empty() && layout.general.is_none());
        let s = layout.schedule.as_ref().expect("schedule tab");
        assert_eq!(
            s.cards,
            vec![
                Rect::new(216, 132, 754, 289),
                Rect::new(216, 303, 754, 390),
                Rect::new(216, 404, 754, 491),
            ]
        );
        assert_eq!(s.cards[0].height(), 157);
        assert_eq!(s.quiet_title.text, "Quiet hours");
        assert!(s.quiet_toggle.on && s.quiet_toggle.enabled);
        assert_eq!(s.quiet_start.value.text, "22:30");
        assert_eq!(s.quiet_end.value.text, "07:00");
        assert!(s.quiet_start.enabled && s.quiet_end.enabled && s.quiet_max.enabled);
        assert_eq!(s.quiet_start_label.text, "Start");
        assert_eq!(s.quiet_end_label.text, "End");
        assert_eq!(s.quiet_max_label.text, "Max tone in quiet hours");
        assert_eq!(s.quiet_max_label.rect.top, s.quiet_max.rect.top);
        assert_eq!(s.quiet_max.rect.right, 736);
        assert_eq!(s.quiet_max.segments.len(), 5);
        assert_eq!(
            s.quiet_max
                .segments
                .iter()
                .map(|x| x.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Quiet", "Gentle", "Coach", "Snarky", "Savage"]
        );
        assert!(s.quiet_max.segments[1].selected);
        assert_eq!(s.reset_title.text, "Day reset");
        assert_eq!(s.reset_caption.text, "Logical day rolls over at 04:00");
        assert_eq!(s.reset_stepper.value.text, "04:00");
        assert_eq!(s.reset_stepper.rect.right, 736);
        assert_eq!(s.idle_title.text, "Idle threshold");
        assert_eq!(s.idle_stepper.value.text, "5 min");
        assert_eq!(s.idle_helper.len(), 1);
        assert_eq!(
            s.idle_helper[0].text,
            "Counts as away after this much keyboard/mouse inactivity."
        );
        assert_eq!(layout.scroll_max, 0);
        assert_eq!(layout.pane.scrollbar, None);

        assert_eq!(
            hit_rect(&layout, s.quiet_toggle.rect),
            Some(Action::QuietEnabled)
        );
        assert_eq!(
            hit_rect(&layout, s.quiet_start.minus),
            Some(Action::QuietStartDelta(-1))
        );
        assert_eq!(
            hit_rect(&layout, s.quiet_start.plus),
            Some(Action::QuietStartDelta(1))
        );
        assert_eq!(
            hit_rect(&layout, s.quiet_end.minus),
            Some(Action::QuietEndDelta(-1))
        );
        assert_eq!(
            hit_rect(&layout, s.quiet_end.plus),
            Some(Action::QuietEndDelta(1))
        );
        for segment in &s.quiet_max.segments {
            assert_eq!(
                hit_rect(&layout, segment.rect),
                Some(Action::QuietMaxTone(segment.level))
            );
        }
        assert_eq!(
            hit_rect(&layout, s.reset_stepper.minus),
            Some(Action::ResetHourDelta(-1))
        );
        assert_eq!(
            hit_rect(&layout, s.reset_stepper.plus),
            Some(Action::ResetHourDelta(1))
        );
        assert_eq!(
            hit_rect(&layout, s.idle_stepper.minus),
            Some(Action::IdleDelta(-1))
        );
        assert_eq!(
            hit_rect(&layout, s.idle_stepper.plus),
            Some(Action::IdleDelta(1))
        );
        // Non-interactive content inside cards is not clickable.
        assert_eq!(hit_rect(&layout, s.reset_caption.rect), None);
        assert_eq!(hit_rect(&layout, s.quiet_title.rect), None);

        // Quiet hours off: its controls are dimmed/disabled and not hittable,
        // while the toggle and the other cards keep working.
        let off = SettingsModel {
            quiet_hours_enabled: false,
            ..sample_model()
        };
        let l_off = compute(&off, &cfg);
        let s_off = l_off.schedule.as_ref().unwrap();
        assert!(!s_off.quiet_toggle.on);
        assert!(!s_off.quiet_start.enabled && !s_off.quiet_end.enabled && !s_off.quiet_max.enabled);
        assert_eq!(
            hit_rect(&l_off, s_off.quiet_toggle.rect),
            Some(Action::QuietEnabled)
        );
        assert_eq!(hit_rect(&l_off, s_off.quiet_start.minus), None);
        assert_eq!(hit_rect(&l_off, s_off.quiet_end.plus), None);
        assert_eq!(hit_rect(&l_off, s_off.quiet_max.segments[2].rect), None);
        assert_eq!(
            hit_rect(&l_off, s_off.reset_stepper.plus),
            Some(Action::ResetHourDelta(1))
        );
        assert_eq!(
            hit_rect(&l_off, s_off.idle_stepper.minus),
            Some(Action::IdleDelta(-1))
        );

        // Out-of-range quiet max is displayed clamped to 4.
        let clamped = SettingsModel {
            quiet_max_level: 9,
            ..sample_model()
        };
        let l_clamped = compute(&clamped, &cfg);
        assert!(l_clamped.schedule.as_ref().unwrap().quiet_max.segments[4].selected);
    }

    #[test]
    fn schedule_stacks_max_tone_row_at_min_width() {
        let model = sample_model();
        let narrow = compute(
            &model,
            &Cfg {
                tab: Tab::Schedule,
                width: MIN_WIDTH_DIP,
                ..Cfg::default()
            },
        );
        let s = narrow.schedule.as_ref().unwrap();
        assert_eq!(narrow.width, 660);
        assert_eq!(s.cards[0].height(), 180);
        assert_eq!(s.quiet_max_label.rect.height(), 17);
        assert_eq!(s.quiet_max.rect.top, s.quiet_max_label.rect.bottom + 6);
        assert_eq!(s.quiet_max.rect.left, 234);
        assert!(s.quiet_max.rect.right <= 616);
        assert_eq!(s.cards[1].top, s.cards[0].bottom + 14);
        // Still fits without scrolling in the minimum window.
        assert_eq!(narrow.scroll_max, 0);
        assert_eq!(
            hit_rect(&narrow, s.quiet_max.segments[4].rect),
            Some(Action::QuietMaxTone(4))
        );
    }

    #[test]
    fn general_layout_cards_hits_and_groups() {
        let model = sample_model();
        let cfg = Cfg {
            tab: Tab::General,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        assert_eq!(layout.pane.title.text, "General");
        assert!(layout.pane.add_rule.is_none() && layout.pane.count.is_none());
        let g = layout.general.as_ref().expect("general tab");
        assert_eq!(
            g.cards,
            vec![
                Rect::new(216, 132, 754, 213),
                Rect::new(216, 227, 754, 344),
                Rect::new(216, 358, 754, 500),
                Rect::new(216, 514, 754, 629),
            ]
        );
        assert!(!g.autostart.on && g.autostart.enabled);
        assert_eq!(g.autostart_title.text, "Start with Windows");
        assert_eq!(
            g.autostart_helper[0].text,
            "Off by default. Adds StillOnTask to your per-user startup apps."
        );
        assert_eq!(g.default_tone_title.text, "Default tone for rules");
        assert_eq!(
            g.default_tone
                .segments
                .iter()
                .map(|s| s.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Quiet", "Gentle", "Coach"]
        );
        assert!(g.default_tone.segments[1].selected);
        assert_eq!(g.config_title.text, "Config file");
        assert_eq!(
            g.config_path.text,
            r"%LOCALAPPDATA%\StillOnTask\config.toml"
        );
        assert_eq!(g.config_path_pill.top, 404);
        assert_eq!(g.config_path_pill.height(), 30);
        assert_eq!(g.config_path_pill.left, 234);
        assert_eq!(g.config_note.len(), 2);
        let groups = g.groups.as_ref().expect("groups card");
        assert_eq!(groups.title.text, "Groups");
        assert_eq!(
            groups
                .chips
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>(),
            vec!["Social", "Work", "Evening"]
        );
        assert_eq!(groups.chips[0].rect.top, 587);
        assert_eq!(groups.chips[0].rect.height(), 24);
        for pair in groups.chips.windows(2) {
            assert_eq!(pair[0].rect.right + 6, pair[1].rect.left);
            assert_eq!(pair[0].rect.top, pair[1].rect.top);
        }
        // 4 cards need 497 px; the viewport is 450 px tall.
        assert_eq!(layout.scroll_max, 47);
        assert!(layout.pane.scrollbar.is_some());

        assert_eq!(hit_rect(&layout, g.autostart.rect), Some(Action::Autostart));
        assert_eq!(
            hit_rect(&layout, g.default_tone.segments[0].rect),
            Some(Action::DefaultTone(0))
        );
        assert_eq!(
            hit_rect(&layout, g.default_tone.segments[2].rect),
            Some(Action::DefaultTone(2))
        );
        // Read-only info is not clickable.
        assert_eq!(hit_rect(&layout, groups.chips[0].rect), None);
        assert_eq!(hit_rect(&layout, g.config_path_pill), None);
        assert_eq!(hit_rect(&layout, g.default_tone_title.rect), None);

        // No groups: three cards fit without a scrollbar.
        let plain = SettingsModel {
            group_names: vec![],
            ..sample_model()
        };
        let l_plain = compute(&plain, &cfg);
        let gp = l_plain.general.as_ref().unwrap();
        assert!(gp.groups.is_none());
        assert_eq!(gp.cards.len(), 3);
        assert_eq!(l_plain.scroll_max, 0);
        assert_eq!(l_plain.pane.scrollbar, None);

        // Legacy default level 4 shows five segments with Savage selected and
        // leaves the model untouched.
        let legacy = SettingsModel {
            default_level: 4,
            ..sample_model()
        };
        let l_legacy = compute(&legacy, &cfg);
        let segs = &l_legacy.general.as_ref().unwrap().default_tone.segments;
        assert_eq!(segs.len(), 5);
        assert!(segs[4].selected);
        assert_eq!(legacy.default_level, 4);
        assert_eq!(
            hit_rect(&l_legacy, segs[4].rect),
            Some(Action::DefaultTone(4))
        );

        // Group chips wrap onto multiple rows when many names exist.
        let many = SettingsModel {
            group_names: (0..20).map(|i| format!("Group number {i}")).collect(),
            ..sample_model()
        };
        let l_many = compute(&many, &cfg);
        let groups = l_many.general.as_ref().unwrap().groups.as_ref().unwrap();
        let rows: std::collections::BTreeSet<i32> =
            groups.chips.iter().map(|c| c.rect.top).collect();
        assert!(rows.len() > 1, "chips should wrap");
        for chip in &groups.chips {
            assert!(chip.rect.left >= 234 && chip.rect.right <= 736, "{chip:?}");
        }
    }

    #[test]
    fn pane_scroll_to_bottom_makes_general_groups_reachable() {
        let model = sample_model();
        let cfg = Cfg {
            tab: Tab::General,
            scroll_y: 47,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        let g = layout.general.as_ref().unwrap();
        let groups = g.groups.as_ref().unwrap();
        let bottom_card = *g.cards.last().unwrap();
        assert_eq!(bottom_card.bottom, layout.pane.viewport.bottom);
        assert!(layout.pane.viewport.contains(
            center(groups.chips[0].rect).0,
            center(groups.chips[0].rect).1
        ));
        // Groups chips remain read-only even when fully visible.
        assert_eq!(hit_rect(&layout, groups.chips[0].rect), None);
        assert_eq!(hit_rect(&layout, g.autostart.rect), None); // scrolled above
        assert_eq!(
            hit_rect(&layout, g.default_tone.segments[0].rect),
            Some(Action::DefaultTone(0))
        );
    }

    #[test]
    fn tab_switch_changes_pane_content_and_nav_selection() {
        let model = sample_model();
        for tab in Tab::ALL {
            let layout = compute(
                &model,
                &Cfg {
                    tab,
                    ..Cfg::default()
                },
            );
            assert_eq!(layout.tab, tab);
            assert_eq!(layout.pane.title.text, tab.label());
            for item in &layout.sidebar.items {
                assert_eq!(item.selected, item.tab == tab);
            }
            assert_eq!(layout.rules.is_empty(), tab != Tab::Rules);
            assert_eq!(layout.schedule.is_some(), tab == Tab::Schedule);
            assert_eq!(layout.general.is_some(), tab == Tab::General);
            assert_eq!(layout.pane.add_rule.is_some(), tab == Tab::Rules);
            assert_eq!(layout.pane.count.is_some(), tab == Tab::Rules);
        }
    }

    #[test]
    fn degenerate_sizes_never_panic_and_keep_rects_ordered() {
        let model = sample_model();
        for (w, h, scale) in [
            (1, 1, 1.0),
            (50, 40, 1.0),
            (300, 200, 2.0),
            (0, 0, 0.0),
            (780, 600, f32::NAN),
            (660, 500, 1.25),
        ] {
            for tab in Tab::ALL {
                for confirm in [false, true] {
                    let layout = compute(
                        &model,
                        &Cfg {
                            tab,
                            width: w,
                            height: h,
                            scale,
                            confirm,
                            ..Cfg::default()
                        },
                    );
                    assert!(layout.width >= 1 && layout.height >= 1);
                    assert!(layout.scroll_y >= 0 && layout.scroll_y <= layout.scroll_max);
                    assert!(
                        layout
                            .rules
                            .iter()
                            .all(|c| c.rect.width() > 0 && c.rect.height() > 0)
                    );
                    if let Some(s) = &layout.schedule {
                        assert!(s.cards.iter().all(|c| c.width() > 0 && c.height() > 0));
                    }
                    if let Some(g) = &layout.general {
                        assert!(g.cards.iter().all(|c| c.width() > 0 && c.height() > 0));
                    }
                }
            }
        }
    }

    #[test]
    fn min_size_layout_fits_rules_and_both_sidebars() {
        let model = sample_model();
        let cfg = Cfg {
            width: MIN_WIDTH_DIP,
            height: MIN_HEIGHT_DIP,
            ..Cfg::default()
        };
        let layout = compute(&model, &cfg);
        assert_eq!((layout.width, layout.height), (660, 500));
        assert_eq!(layout.sidebar.rect.width(), 190);
        assert_eq!(layout.pane.viewport.left, 216);
        assert_eq!(layout.pane.viewport.right, 634);
        // No control overflows the right padding at minimum width.
        for card in &layout.rules {
            assert!(card.delete.right <= 620);
            assert!(card.target.right <= card.enabled.rect.left);
            assert!(card.escalate.rect.right <= 620);
            assert!(card.tone.rect.right <= 620);
        }
        assert_eq!(layout.pane.viewport.bottom, 500 - 18);
        // Window min size must be smaller than the default.
        const { assert!(MIN_WIDTH_DIP < DEFAULT_WIDTH_DIP) };
        const { assert!(MIN_HEIGHT_DIP < DEFAULT_HEIGHT_DIP) };
    }

    #[test]
    fn layout_is_deterministic() {
        let a = compute(&sample_model(), &Cfg::default());
        let b = compute(&sample_model(), &Cfg::default());
        assert_eq!(a, b);
        let s1 = compute(
            &sample_model(),
            &Cfg {
                tab: Tab::Schedule,
                status: Status::Dirty,
                ..Cfg::default()
            },
        );
        let s2 = compute(
            &sample_model(),
            &Cfg {
                tab: Tab::Schedule,
                status: Status::Dirty,
                ..Cfg::default()
            },
        );
        assert_eq!(s1, s2);
    }
}
