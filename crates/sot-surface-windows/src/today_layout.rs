//! Pure, deterministic Today-window model, formatting and layout. No Win32 calls.
//!
//! All geometry is in physical pixels for a DPI `scale` (`dpi / 96.0`). Design
//! tokens are in DIP (100% scale) and scaled with [`crate::layout::px`]. Text
//! widths use the conservative character table from [`crate::layout`], so GDI
//! text drawn later never overflows the boxes computed here.

use crate::layout::{Rect, TextLine, px, sanitize_scale, text_width_px, wrap_text};

/// Default client width of the Today window in DIP.
pub const DEFAULT_WIDTH_DIP: i32 = 460;
/// Default client height of the Today window in DIP.
pub const DEFAULT_HEIGHT_DIP: i32 = 560;
/// Smallest sensible client width in DIP (enforced via `WM_GETMINMAXINFO`).
pub const MIN_WIDTH_DIP: i32 = 360;
/// Smallest sensible client height in DIP (enforced via `WM_GETMINMAXINFO`).
pub const MIN_HEIGHT_DIP: i32 = 320;

pub const MARGIN_DIP: i32 = 24;
pub const TITLE_SIZE_DIP: i32 = 22;
pub const STATUS_SIZE_DIP: i32 = 13;
pub const CURRENT_SIZE_DIP: i32 = 14;
pub const NOTE_SIZE_DIP: i32 = 12;
pub const LABEL_SIZE_DIP: i32 = 14;
pub const META_SIZE_DIP: i32 = 12;

pub const TITLE_LINE_PERCENT: i32 = 125;
pub const CURRENT_LINE_PERCENT: i32 = 140;
pub const NOTE_LINE_PERCENT: i32 = 140;
pub const LABEL_LINE_PERCENT: i32 = 132;
pub const META_LINE_PERCENT: i32 = 132;

pub const HEADER_CURRENT_GAP_DIP: i32 = 8;
pub const CURRENT_NOTE_GAP_DIP: i32 = 4;
pub const HEADER_DIVIDER_GAP_DIP: i32 = 16;
pub const LABEL_BAR_GAP_DIP: i32 = 8;
pub const BAR_HEIGHT_DIP: i32 = 6;
pub const BAR_META_GAP_DIP: i32 = 8;
pub const ROW_GAP_DIP: i32 = 16;
pub const MORE_GAP_DIP: i32 = 12;
pub const CHIP_PAD_X_DIP: i32 = 8;
pub const CHIP_RADIUS_DIP: i32 = 4;
pub const LABEL_AMOUNT_GAP_DIP: i32 = 12;
pub const EMPTY_MAX_LINES: usize = 4;

/// Empty-state copy shown when the view model has no rules.
pub const EMPTY_RULES_MESSAGE: &str =
    "No rules yet — edit config.toml and choose Reload config in the tray.";

/// Empty-state copy shown when the view model has no rules.
pub fn empty_rules_message() -> &'static str {
    EMPTY_RULES_MESSAGE
}

/// One rule row in the Today window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodayRule {
    /// Stable rule identifier (for example `"site:x.com"`).
    pub id: String,
    /// Human-readable rule label.
    pub label: String,
    /// Seconds used today.
    pub used_sec: u32,
    /// Daily limit in seconds; `0` means no limit (progress bar stays empty).
    pub limit_sec: u32,
    /// Give-ins recorded today.
    pub give_ins: u32,
    /// Nudge level: 0 Quiet, 1 Gentle, 2 Coach, 3 Snarky, 4 Savage.
    pub level: u8,
}

impl TodayRule {
    /// Seconds left before the limit. Negative when over the limit.
    /// With no limit (`limit_sec == 0`) this is the negated usage.
    pub fn remaining_sec(&self) -> i64 {
        i64::from(self.limit_sec) - i64::from(self.used_sec)
    }

    /// Progress toward the limit, clamped to `0..=100`. `0` when there is no limit.
    pub fn percent(&self) -> u8 {
        if self.limit_sec == 0 {
            return 0;
        }
        let pct = (u64::from(self.used_sec) * 100) / u64::from(self.limit_sec);
        pct.min(100) as u8
    }

    /// Whether usage is strictly beyond a positive limit.
    pub fn is_over(&self) -> bool {
        self.limit_sec > 0 && self.used_sec > self.limit_sec
    }

    /// Signed remaining duration label (for example `"-30m"` when over).
    pub fn remaining_label(&self) -> String {
        format_signed_duration(self.remaining_sec())
    }
}

/// Content of the Today window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TodayViewModel {
    /// Current activity, for example `"chrome.exe · x.com"` or `"No activity"`.
    pub current: String,
    /// Whether tracking/nudging is paused.
    pub paused: bool,
    /// Optional one-line note, for example `"Config error — using defaults"`.
    pub note: Option<String>,
    /// Rules in display order.
    pub rules: Vec<TodayRule>,
}

/// Format a non-negative duration in seconds: `0s`, `59s`, `1m`, `59m`, `1h`,
/// `1h 05m`.
pub fn format_duration(sec: u32) -> String {
    if sec < 60 {
        format!("{sec}s")
    } else if sec < 3600 {
        format!("{}m", sec / 60)
    } else {
        let hours = sec / 3600;
        let minutes = (sec % 3600) / 60;
        if minutes == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {minutes:02}m")
        }
    }
}

/// Format a signed duration (negative values get a leading `-`). Magnitudes
/// beyond `u32::MAX` seconds saturate.
pub fn format_signed_duration(sec: i64) -> String {
    if sec < 0 {
        let magnitude = sec.unsigned_abs().min(u64::from(u32::MAX)) as u32;
        format!("-{}", format_duration(magnitude))
    } else {
        format_duration(sec.min(i64::from(u32::MAX)) as u32)
    }
}

/// Right-hand usage text for a rule row: `"12m / 30m"`, `"1h 05m / 45m"`.
/// A rule without a limit renders as `"12m / —"`.
pub fn format_used_limit(used_sec: u32, limit_sec: u32) -> String {
    if limit_sec == 0 {
        format!("{} / —", format_duration(used_sec))
    } else {
        format!(
            "{} / {}",
            format_duration(used_sec),
            format_duration(limit_sec)
        )
    }
}

/// Display name of a nudge level. Unknown levels fall back to `"Level N"`.
pub fn level_name(level: u8) -> String {
    match level {
        0 => "Quiet".to_string(),
        1 => "Gentle".to_string(),
        2 => "Coach".to_string(),
        3 => "Snarky".to_string(),
        4 => "Savage".to_string(),
        other => format!("Level {other}"),
    }
}

/// Header status text.
pub fn status_label(paused: bool) -> &'static str {
    if paused { "Paused" } else { "Watching" }
}

/// Overflow line shown after the last row that fits.
pub fn more_rules_text(more: usize) -> String {
    format!("... and {more} more")
}

/// Truncate `text` to `max_width_px` using the conservative width table and a
/// trailing ellipsis. Returns an empty string when not even `…` fits.
pub fn ellipsize(text: &str, font_px: i32, max_width_px: i32, bold: bool) -> String {
    if text.is_empty() || max_width_px <= 0 {
        return String::new();
    }
    if text_width_px(text, font_px, bold) <= max_width_px {
        return text.to_string();
    }
    const ELLIPSIS: char = '\u{2026}';
    let ellipsis_w = text_width_px("\u{2026}", font_px, bold);
    if ellipsis_w > max_width_px {
        return String::new();
    }
    let mut out = String::new();
    let mut width = 0_i32;
    for ch in text.chars() {
        let mut buf = [0_u8; 4];
        let ch_w = text_width_px(ch.encode_utf8(&mut buf), font_px, bold);
        if width + ch_w + ellipsis_w > max_width_px {
            break;
        }
        out.push(ch);
        width += ch_w;
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out.push(ELLIPSIS);
    out
}

/// Width in pixels of the progress fill inside a `track_w`-pixel track.
/// `0` when there is no limit or no usage; `track_w` once usage reaches or
/// exceeds the limit; otherwise at least `1` so any usage shows a sliver.
pub fn bar_fill_width(track_w: i32, used_sec: u32, limit_sec: u32) -> i32 {
    if track_w <= 0 || limit_sec == 0 || used_sec == 0 {
        return 0;
    }
    let fraction = (f64::from(used_sec) / f64::from(limit_sec)).clamp(0.0, 1.0);
    let width = (f64::from(track_w) * fraction).round() as i32;
    width.clamp(1, track_w)
}

/// A single-line text slot with its fitted, ellipsized display text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextSlot {
    pub text: String,
    pub rect: Rect,
}

/// Position of one visible rule row. `index` refers to [`TodayViewModel::rules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRow {
    pub index: usize,
    /// Whole row box (label line, progress bar and meta line).
    pub rect: Rect,
    /// Ellipsized label text.
    pub label: String,
    pub label_rect: Rect,
    /// Right-hand usage text, for example `"12m / 30m"`.
    pub amount: String,
    pub amount_rect: Rect,
    /// Full-width progress track.
    pub bar_rect: Rect,
    /// Progress fill clipped inside `bar_rect`; `None` when empty.
    pub bar_fill: Option<Rect>,
    /// Whether the rule is over a positive limit (paints the bar red-ish).
    pub over: bool,
    /// Level tag text (`"Quiet"`, `"Gentle"`, ...).
    pub level: String,
    /// Pill rect for the level tag.
    pub level_rect: Rect,
    /// Give-ins text (`"gave in ×2"`) when `give_ins > 0`.
    pub give_ins: Option<String>,
    pub give_ins_rect: Option<Rect>,
}

/// Computed layout of the Today window at a fixed client size and DPI scale.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayLayout {
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub margin: i32,
    pub title_font_px: i32,
    pub status_font_px: i32,
    pub current_font_px: i32,
    pub note_font_px: i32,
    pub label_font_px: i32,
    pub meta_font_px: i32,
    pub title: TextSlot,
    pub status: TextSlot,
    pub current: TextSlot,
    pub note: Option<TextSlot>,
    pub divider_rect: Rect,
    /// Area below the divider available to rules (client bottom minus margin).
    pub rules_area: Rect,
    /// First rows that fit; at most `model.rules.len()`.
    pub rows: Vec<RuleRow>,
    /// Overflow line (`"... and K more"`) when not all rules fit.
    pub more: Option<TextSlot>,
    /// Wrapped empty-state lines when `model.rules` is empty.
    pub empty_lines: Vec<TextLine>,
    pub chip_radius_px: i32,
    pub bar_radius_px: i32,
}

/// Exact line height in pixels for a font size and line percentage.
fn line_height(font_px: i32, percent: i32) -> i32 {
    let font_px = font_px.max(1);
    (font_px * percent.max(1) + 99) / 100
}

impl TodayLayout {
    /// Lay out the Today window for a client size (`width` x `height` in
    /// physical pixels) and DPI `scale`.
    ///
    /// Rows that do not fit in [`TodayLayout::rules_area`] are not laid out;
    /// instead the first N that fit are shown plus `"... and K more"`.
    pub fn compute(model: &TodayViewModel, width: i32, height: i32, scale: f32) -> TodayLayout {
        let scale = sanitize_scale(scale);
        let width = width.max(1);
        let height = height.max(1);
        let pad = px(MARGIN_DIP, scale);
        let inner_w = (width - 2 * pad).max(1);
        let content_left = pad;
        let content_right = pad + inner_w;

        let title_font_px = px(TITLE_SIZE_DIP, scale).max(1);
        let status_font_px = px(STATUS_SIZE_DIP, scale).max(1);
        let current_font_px = px(CURRENT_SIZE_DIP, scale).max(1);
        let note_font_px = px(NOTE_SIZE_DIP, scale).max(1);
        let label_font_px = px(LABEL_SIZE_DIP, scale).max(1);
        let meta_font_px = px(META_SIZE_DIP, scale).max(1);

        let title_lh = line_height(title_font_px, TITLE_LINE_PERCENT);
        let current_lh = line_height(current_font_px, CURRENT_LINE_PERCENT);
        let note_lh = line_height(note_font_px, NOTE_LINE_PERCENT);
        let label_lh = line_height(label_font_px, LABEL_LINE_PERCENT);
        let meta_lh = line_height(meta_font_px, META_LINE_PERCENT);

        // Header: title on the left, status right-aligned on the same line.
        let y = pad;
        let status_text = status_label(model.paused).to_string();
        let status_w = text_width_px(&status_text, status_font_px, true);
        let status_rect = Rect::new(
            (content_right - status_w).max(content_left),
            y,
            content_right,
            y + title_lh,
        );
        let title_max_w =
            (status_rect.left - content_left - px(LABEL_AMOUNT_GAP_DIP, scale)).max(0);
        let title_rect = Rect::new(content_left, y, content_left + title_max_w, y + title_lh);
        let title = TextSlot {
            text: ellipsize("StillOnTask", title_font_px, title_max_w, true),
            rect: title_rect,
        };
        let status = TextSlot {
            text: ellipsize(&status_text, status_font_px, inner_w, true),
            rect: status_rect,
        };
        let mut y = y + title_lh;

        // Current activity line.
        y += px(HEADER_CURRENT_GAP_DIP, scale);
        let current_rect = Rect::new(content_left, y, content_right, y + current_lh);
        let current = TextSlot {
            text: ellipsize(&model.current, current_font_px, inner_w, false),
            rect: current_rect,
        };
        y += current_lh;

        // Optional note line.
        let note = model.note.as_ref().map(|note| {
            y += px(CURRENT_NOTE_GAP_DIP, scale);
            let rect = Rect::new(content_left, y, content_right, y + note_lh);
            let slot = TextSlot {
                text: ellipsize(note, note_font_px, inner_w, false),
                rect,
            };
            y += note_lh;
            slot
        });

        // Divider.
        y += px(HEADER_DIVIDER_GAP_DIP, scale);
        let divider_h = px(1, scale).max(1);
        let divider_rect = Rect::new(content_left, y, content_right, y + divider_h);
        y += divider_h + px(HEADER_DIVIDER_GAP_DIP, scale);

        let rules_top = y;
        let rules_bottom = (height - pad).max(rules_top);
        let rules_area = Rect::new(content_left, rules_top, content_right, rules_bottom);
        let available_h = (rules_bottom - rules_top).max(0);

        let gap_label_bar = px(LABEL_BAR_GAP_DIP, scale);
        let bar_h = px(BAR_HEIGHT_DIP, scale).max(1);
        let gap_bar_meta = px(BAR_META_GAP_DIP, scale);
        let row_gap = px(ROW_GAP_DIP, scale);
        let more_gap = px(MORE_GAP_DIP, scale);
        let chip_pad_x = px(CHIP_PAD_X_DIP, scale);
        let label_amount_gap = px(LABEL_AMOUNT_GAP_DIP, scale);
        let row_h = label_lh + gap_label_bar + bar_h + gap_bar_meta + meta_lh;

        let total_rules = model.rules.len();
        let rows_height = |count: usize| -> i32 {
            if count == 0 {
                0
            } else {
                (count as i32) * row_h + ((count as i32) - 1) * row_gap
            }
        };

        let mut rows = Vec::new();
        let mut more = None;
        let mut empty_lines = Vec::new();

        if total_rules == 0 {
            let wrapped = wrap_text(
                EMPTY_RULES_MESSAGE,
                current_font_px,
                inner_w,
                false,
                EMPTY_MAX_LINES,
            );
            let mut ly = rules_top;
            for text in wrapped {
                empty_lines.push(TextLine {
                    text,
                    rect: Rect::new(content_left, ly, content_right, ly + current_lh),
                });
                ly += current_lh;
            }
        } else {
            let more_block_h = more_gap + meta_lh;
            let (visible, overflow) = if rows_height(total_rules) <= available_h {
                (total_rules, false)
            } else {
                // Reserve room for the overflow line and fit as many whole
                // rows as possible; always leave at least one rule hidden.
                let mut count = 0_usize;
                while count + 1 < total_rules
                    && rows_height(count + 1) + more_block_h <= available_h
                {
                    count += 1;
                }
                (count, true)
            };

            for (index, rule) in model.rules.iter().take(visible).enumerate() {
                let row_top = rules_top + index as i32 * (row_h + row_gap);
                let row_rect = Rect::new(content_left, row_top, content_right, row_top + row_h);

                // Label line: amount right-aligned, label ellipsized into the rest.
                let amount_text = format_used_limit(rule.used_sec, rule.limit_sec);
                let amount_w = text_width_px(&amount_text, meta_font_px, false);
                let amount_rect = Rect::new(
                    (content_right - amount_w).max(content_left),
                    row_top,
                    content_right,
                    row_top + label_lh,
                );
                let label_max_w = (amount_rect.left - label_amount_gap - content_left).max(0);
                let label_rect = Rect::new(
                    content_left,
                    row_top,
                    content_left + label_max_w,
                    row_top + label_lh,
                );
                let label_text = ellipsize(&rule.label, label_font_px, label_max_w, true);

                // Progress track and fill.
                let bar_top = row_top + label_lh + gap_label_bar;
                let bar_rect = Rect::new(content_left, bar_top, content_right, bar_top + bar_h);
                let fill_w = bar_fill_width(bar_rect.width(), rule.used_sec, rule.limit_sec);
                let bar_fill = (fill_w > 0).then(|| {
                    Rect::new(
                        bar_rect.left,
                        bar_rect.top,
                        bar_rect.left + fill_w,
                        bar_rect.bottom,
                    )
                });

                // Meta line: level chip on the left, give-ins on the right.
                let meta_top = bar_top + bar_h + gap_bar_meta;
                let level_text = level_name(rule.level);
                let level_w = text_width_px(&level_text, meta_font_px, true) + 2 * chip_pad_x;
                let level_rect = Rect::new(
                    content_left,
                    meta_top,
                    (content_left + level_w).min(content_right),
                    meta_top + meta_lh,
                );
                let (give_ins, give_ins_rect) = if rule.give_ins > 0 {
                    let text = format!("gave in ×{}", rule.give_ins);
                    let w = text_width_px(&text, meta_font_px, false);
                    let rect = Rect::new(
                        (content_right - w).max(content_left),
                        meta_top,
                        content_right,
                        meta_top + meta_lh,
                    );
                    (Some(text), Some(rect))
                } else {
                    (None, None)
                };

                rows.push(RuleRow {
                    index,
                    rect: row_rect,
                    label: label_text,
                    label_rect,
                    amount: amount_text,
                    amount_rect,
                    bar_rect,
                    bar_fill,
                    over: rule.is_over(),
                    level: level_text,
                    level_rect,
                    give_ins,
                    give_ins_rect,
                });
            }

            if overflow {
                let more_top =
                    rules_top + rows_height(visible) + if visible > 0 { more_gap } else { 0 };
                let more_rect =
                    Rect::new(content_left, more_top, content_right, more_top + meta_lh);
                more = Some(TextSlot {
                    text: more_rules_text(total_rules - visible),
                    rect: more_rect,
                });
            }
        }

        TodayLayout {
            width,
            height,
            scale,
            margin: pad,
            title_font_px,
            status_font_px,
            current_font_px,
            note_font_px,
            label_font_px,
            meta_font_px,
            title,
            status,
            current,
            note,
            divider_rect,
            rules_area,
            rows,
            more,
            empty_lines,
            chip_radius_px: px(CHIP_RADIUS_DIP, scale),
            bar_radius_px: (bar_h / 2).max(0),
        }
    }

    /// Layout at the default client size (`DEFAULT_WIDTH_DIP` x
    /// `DEFAULT_HEIGHT_DIP`) scaled for `scale`.
    pub fn default_size(model: &TodayViewModel, scale: f32) -> TodayLayout {
        TodayLayout::compute(
            model,
            px(DEFAULT_WIDTH_DIP, scale),
            px(DEFAULT_HEIGHT_DIP, scale),
            scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(
        id: &str,
        label: &str,
        used_sec: u32,
        limit_sec: u32,
        give_ins: u32,
        level: u8,
    ) -> TodayRule {
        TodayRule {
            id: id.to_string(),
            label: label.to_string(),
            used_sec,
            limit_sec,
            give_ins,
            level,
        }
    }

    fn sample_model() -> TodayViewModel {
        TodayViewModel {
            current: "chrome.exe · x.com".to_string(),
            paused: false,
            note: None,
            rules: vec![
                rule("site:x.com", "x.com", 720, 1800, 0, 1),
                rule("site:youtube.com", "youtube.com", 2700, 1800, 2, 2),
                rule("site:reddit.com", "reddit.com", 3900, 2700, 0, 1),
                rule("app:steam", "Steam", 0, 3600, 0, 0),
            ],
        }
    }

    fn model_with_rules(count: usize) -> TodayViewModel {
        TodayViewModel {
            current: "chrome.exe · x.com".to_string(),
            paused: false,
            note: None,
            rules: (0..count)
                .map(|i| {
                    rule(
                        &format!("r{i}"),
                        &format!("Rule {i}"),
                        60 * (i as u32 + 1),
                        3600,
                        0,
                        1,
                    )
                })
                .collect(),
        }
    }

    fn rect_inside(rect: Rect, width: i32, height: i32) -> bool {
        rect.left >= 0 && rect.top >= 0 && rect.right <= width && rect.bottom <= height
    }

    #[test]
    fn format_duration_seconds_and_minutes() {
        assert_eq!(format_duration(0), "0s");
        assert_eq!(format_duration(1), "1s");
        assert_eq!(format_duration(59), "59s");
        assert_eq!(format_duration(60), "1m");
        assert_eq!(format_duration(61), "1m");
        assert_eq!(format_duration(125), "2m");
        assert_eq!(format_duration(59 * 60), "59m");
        assert_eq!(format_duration(3599), "59m");
    }

    #[test]
    fn format_duration_hours() {
        assert_eq!(format_duration(3600), "1h");
        assert_eq!(format_duration(3601), "1h");
        assert_eq!(format_duration(3660), "1h 01m");
        assert_eq!(format_duration(3900), "1h 05m");
        assert_eq!(format_duration(7200), "2h");
        assert_eq!(format_duration(7325), "2h 02m");
        assert_eq!(format_duration(25 * 3600 + 30 * 60), "25h 30m");
    }

    #[test]
    fn format_signed_duration_handles_negative_remaining() {
        assert_eq!(format_signed_duration(0), "0s");
        assert_eq!(format_signed_duration(59), "59s");
        assert_eq!(format_signed_duration(-30), "-30s");
        assert_eq!(format_signed_duration(-60), "-1m");
        assert_eq!(format_signed_duration(-1800), "-30m");
        assert_eq!(format_signed_duration(-3900), "-1h 05m");
        // Saturation for absurd inputs keeps formatting total.
        assert_eq!(
            format_signed_duration(i64::MIN),
            format!("-{}", format_duration(u32::MAX))
        );
    }

    #[test]
    fn rule_remaining_sec_is_signed_and_negative_over_limit() {
        let under = rule("a", "A", 600, 1800, 0, 1);
        assert_eq!(under.remaining_sec(), 1200);
        let exact = rule("b", "B", 1800, 1800, 0, 1);
        assert_eq!(exact.remaining_sec(), 0);
        let over = rule("c", "C", 2700, 1800, 0, 1);
        assert_eq!(over.remaining_sec(), -900);
        assert_eq!(over.remaining_label(), "-15m");
        let no_limit = rule("d", "D", 120, 0, 0, 0);
        assert_eq!(no_limit.remaining_sec(), -120);
        assert_eq!(no_limit.remaining_label(), "-2m");
        // No overflow even at u32 extremes.
        let extreme = rule("e", "E", u32::MAX, 0, 0, 0);
        assert_eq!(extreme.remaining_sec(), -i64::from(u32::MAX));
    }

    #[test]
    fn rule_percent_clamps_and_handles_zero_limit() {
        assert_eq!(rule("z", "Z", 0, 0, 0, 0).percent(), 0);
        assert_eq!(rule("z", "Z", 999, 0, 0, 0).percent(), 0);
        assert_eq!(rule("a", "A", 0, 1000, 0, 0).percent(), 0);
        assert_eq!(rule("b", "B", 500, 1000, 0, 0).percent(), 50);
        assert_eq!(rule("c", "C", 999, 1000, 0, 0).percent(), 99);
        assert_eq!(rule("d", "D", 1000, 1000, 0, 0).percent(), 100);
        assert_eq!(rule("e", "E", 1500, 1000, 0, 0).percent(), 100);
        assert_eq!(rule("f", "F", 1, 3, 0, 0).percent(), 33);
        assert_eq!(rule("g", "G", u32::MAX, 1, 0, 0).percent(), 100);
    }

    #[test]
    fn rule_is_over_only_with_positive_limit() {
        assert!(!rule("a", "A", 50, 100, 0, 0).is_over());
        assert!(!rule("b", "B", 100, 100, 0, 0).is_over());
        assert!(rule("c", "C", 101, 100, 0, 0).is_over());
        assert!(!rule("d", "D", 100, 0, 0, 0).is_over());
        assert!(!rule("e", "E", 0, 0, 0, 0).is_over());
    }

    #[test]
    fn format_used_limit_examples() {
        assert_eq!(format_used_limit(720, 1800), "12m / 30m");
        assert_eq!(format_used_limit(2700, 1800), "45m / 30m");
        assert_eq!(format_used_limit(3900, 2700), "1h 05m / 45m");
        assert_eq!(format_used_limit(0, 3600), "0s / 1h");
        assert_eq!(format_used_limit(120, 0), "2m / —");
        assert_eq!(format_used_limit(0, 0), "0s / —");
    }

    #[test]
    fn level_names_cover_zero_to_four_and_fallback() {
        assert_eq!(level_name(0), "Quiet");
        assert_eq!(level_name(1), "Gentle");
        assert_eq!(level_name(2), "Coach");
        assert_eq!(level_name(3), "Snarky");
        assert_eq!(level_name(4), "Savage");
        assert_eq!(level_name(5), "Level 5");
        assert_eq!(level_name(255), "Level 255");
    }

    #[test]
    fn status_and_overflow_copy() {
        assert_eq!(status_label(false), "Watching");
        assert_eq!(status_label(true), "Paused");
        assert_eq!(more_rules_text(1), "... and 1 more");
        assert_eq!(more_rules_text(7), "... and 7 more");
        assert_eq!(
            EMPTY_RULES_MESSAGE,
            "No rules yet — edit config.toml and choose Reload config in the tray."
        );
    }

    #[test]
    fn ellipsize_keeps_short_text_and_fits_long_text() {
        assert_eq!(ellipsize("", 14, 100, false), "");
        assert_eq!(ellipsize("short", 14, 1000, false), "short");
        assert_eq!(ellipsize("short", 14, 0, false), "");
        let long = "a very long rule label that cannot possibly fit into this narrow column";
        let out = ellipsize(long, 14, 120, false);
        assert!(out.ends_with('\u{2026}'));
        assert!(text_width_px(&out, 14, false) <= 120);
        assert!(out.len() < long.len());
        // Trims a trailing space before appending the ellipsis.
        let spaced = ellipsize("aaaa aaaa aaaa", 14, 80, false);
        assert!(!spaced.contains(" \u{2026}"));
        assert!(text_width_px(&spaced, 14, false) <= 80);
        // Unicode text is truncated on character boundaries.
        let unicode = "日本語のラベルがとても長い場合の省略表示";
        let out = ellipsize(unicode, 14, 60, false);
        assert!(out.ends_with('\u{2026}'));
        assert!(text_width_px(&out, 14, false) <= 60);
        // When even the ellipsis does not fit, nothing is drawn.
        assert_eq!(ellipsize("abc", 14, 5, false), "");
    }

    #[test]
    fn bar_fill_width_handles_zero_tiny_and_over() {
        assert_eq!(bar_fill_width(400, 0, 100), 0);
        assert_eq!(bar_fill_width(400, 50, 0), 0);
        assert_eq!(bar_fill_width(0, 50, 100), 0);
        assert_eq!(bar_fill_width(400, 1, 1_000_000), 1);
        assert_eq!(bar_fill_width(400, 40, 100), 160);
        assert_eq!(bar_fill_width(400, 100, 100), 400);
        assert_eq!(bar_fill_width(400, 250, 100), 400);
        // 12m of 30m is 40% of a 412px track.
        assert_eq!(bar_fill_width(412, 720, 1800), 165);
    }

    #[test]
    fn layout_default_size_shows_four_rules_without_overflow() {
        let model = sample_model();
        let layout = TodayLayout::default_size(&model, 1.0);
        assert_eq!((layout.width, layout.height), (460, 560));
        assert_eq!(layout.margin, 24);
        assert_eq!(layout.rows.len(), 4);
        assert!(layout.more.is_none());
        assert!(layout.empty_lines.is_empty());
        assert_eq!(layout.title.text, "StillOnTask");
        assert_eq!(layout.title.rect.left, 24);
        assert_eq!(layout.title.rect.top, 24);
        assert_eq!(layout.status.text, "Watching");
        assert_eq!(layout.status.rect.right, 460 - 24);
        assert_eq!(layout.current.text, "chrome.exe · x.com");
        assert!(layout.current.rect.top > layout.title.rect.bottom);
        assert!(layout.note.is_none());

        let r0 = &layout.rows[0];
        assert_eq!(r0.index, 0);
        assert_eq!(r0.label, "x.com");
        assert_eq!(r0.amount, "12m / 30m");
        assert_eq!(r0.amount_rect.right, 460 - 24);
        assert_eq!(r0.level, "Gentle");
        assert!(r0.give_ins.is_none());
        assert!(!r0.over);
        let bar = r0.bar_rect;
        assert_eq!((bar.left, bar.right), (24, 436));
        assert_eq!(bar.height(), 6);
        assert_eq!(
            r0.bar_fill,
            Some(Rect::new(24, bar.top, 24 + 165, bar.bottom))
        );

        let r1 = &layout.rows[1];
        assert_eq!(r1.label, "youtube.com");
        assert_eq!(r1.amount, "45m / 30m");
        assert!(r1.over);
        assert_eq!(r1.give_ins.as_deref(), Some("gave in ×2"));
        let give = r1.give_ins_rect.expect("give-ins rect");
        assert_eq!(give.right, 460 - 24);
        assert_eq!(r1.level, "Coach");
        assert!(give.left > r1.level_rect.right);
        assert_eq!(r1.bar_fill.map(|f| f.width()), Some(r1.bar_rect.width()));

        let r2 = &layout.rows[2];
        assert_eq!(r2.amount, "1h 05m / 45m");
        assert!(r2.over);
        assert_eq!(r2.level, "Gentle");

        let r3 = &layout.rows[3];
        assert_eq!(r3.amount, "0s / 1h");
        assert_eq!(r3.level, "Quiet");
        assert!(r3.bar_fill.is_none());

        for row in &layout.rows {
            assert!(
                rect_inside(row.rect, layout.width, layout.height),
                "{row:?}"
            );
            assert!(row.rect.bottom <= layout.height - layout.margin);
            assert_eq!(row.label_rect.right + 12, row.amount_rect.left);
            assert!(row.label_rect.top == row.amount_rect.top);
            assert!(row.level_rect.bottom <= row.rect.bottom);
        }
        // Rows stack in order with no overlap.
        for pair in layout.rows.windows(2) {
            assert!(pair[0].rect.bottom < pair[1].rect.top);
        }
        assert!(layout.divider_rect.bottom <= layout.rules_area.top);
    }

    #[test]
    fn layout_scales_with_dpi() {
        let model = sample_model();
        let l1 = TodayLayout::default_size(&model, 1.0);
        let l15 = TodayLayout::default_size(&model, 1.5);
        let l2 = TodayLayout::default_size(&model, 2.0);
        assert_eq!((l15.width, l15.height), (690, 840));
        assert_eq!((l2.width, l2.height), (920, 1120));
        assert_eq!(
            (l1.title_font_px, l15.title_font_px, l2.title_font_px),
            (22, 33, 44)
        );
        assert_eq!(
            (l1.current_font_px, l15.current_font_px, l2.current_font_px),
            (14, 21, 28)
        );
        assert_eq!((l1.margin, l15.margin, l2.margin), (24, 36, 48));
        for layout in [&l15, &l2] {
            assert_eq!(layout.rows.len(), 4, "four rules must fit at {layout:?}");
            for row in &layout.rows {
                assert!(rect_inside(row.rect, layout.width, layout.height));
            }
        }
        // Row boxes grow with the scale.
        assert!(l1.rows[0].rect.height() < l15.rows[0].rect.height());
        assert!(l15.rows[0].rect.height() < l2.rows[0].rect.height());
        assert_eq!(l1.rows[0].rect.height(), 57);
        assert_eq!(l15.rows[0].rect.height(), 85); // 29+12+9+12+24, rounding per part
        // Progress bar height scales too.
        assert_eq!(l2.rows[0].bar_rect.height(), 12);
    }

    #[test]
    fn layout_overflow_shows_first_n_and_more() {
        let model = model_with_rules(20);
        let layout = TodayLayout::default_size(&model, 1.0);
        let shown = layout.rows.len();
        assert!(shown > 0 && shown < 20, "shown={shown}");
        let more = layout.more.as_ref().expect("overflow line");
        assert_eq!(more.text, format!("... and {} more", 20 - shown));
        for (i, row) in layout.rows.iter().enumerate() {
            assert_eq!(row.index, i);
        }
        let last = layout.rows.last().expect("rows");
        assert!(last.rect.bottom < more.rect.top);
        assert!(rect_inside(more.rect, layout.width, layout.height));
        assert!(more.rect.bottom <= layout.height - layout.margin);
        // At 100% a 460x560 client fits five rows plus the overflow line
        // (six rows fit only when no overflow line is needed).
        assert_eq!(shown, 5);
        assert_eq!(more.text, "... and 15 more");
    }

    #[test]
    fn fit_count_responds_to_height_and_note() {
        let tall = model_with_rules(30);
        let layout_tall = TodayLayout::compute(&tall, 460, 900, 1.0);
        let layout_default = TodayLayout::compute(&tall, 460, 560, 1.0);
        assert!(layout_tall.rows.len() > layout_default.rows.len());
        assert!(layout_tall.rows.len() < 30);
        assert!(layout_tall.more.is_some());

        // Six rows fit at 560px without a note; adding a note pushes the sixth
        // row out, so five rows plus the overflow line are shown instead.
        let mut six = model_with_rules(6);
        let without_note = TodayLayout::compute(&six, 460, 560, 1.0);
        assert_eq!(without_note.rows.len(), 6);
        assert!(without_note.more.is_none());
        six.note = Some("Config error — using defaults".to_string());
        let with_note = TodayLayout::compute(&six, 460, 560, 1.0);
        assert!(with_note.note.is_some());
        assert_eq!(with_note.rows.len(), 5);
        assert_eq!(
            with_note.more.as_ref().map(|m| m.text.as_str()),
            Some("... and 1 more")
        );
        assert!(rect_inside(with_note.more.as_ref().unwrap().rect, 460, 560));

        // Even a tiny client degrades gracefully to "... and K more" with zero rows.
        let tiny = TodayLayout::compute(&model_with_rules(4), 460, 220, 1.0);
        assert!(tiny.rows.is_empty());
        assert_eq!(
            tiny.more.as_ref().map(|m| m.text.as_str()),
            Some("... and 4 more")
        );
    }

    #[test]
    fn layout_shows_all_rules_when_they_fit_without_more_line() {
        let model = model_with_rules(2);
        let layout = TodayLayout::default_size(&model, 1.0);
        assert_eq!(layout.rows.len(), 2);
        assert!(layout.more.is_none());
        // Exactly the edge: 423px of rule area fits 6 rows (422px) but no more line.
        let six = model_with_rules(6);
        let layout_six = TodayLayout::default_size(&six, 1.0);
        assert_eq!(layout_six.rows.len(), 6);
        assert!(layout_six.more.is_none());
        let seven = model_with_rules(7);
        let layout_seven = TodayLayout::default_size(&seven, 1.0);
        assert_eq!(layout_seven.rows.len(), 5);
        assert_eq!(
            layout_seven.more.as_ref().map(|m| m.text.as_str()),
            Some("... and 2 more")
        );
    }

    #[test]
    fn layout_empty_rules_shows_wrapped_message() {
        let model = TodayViewModel {
            current: "No activity".to_string(),
            paused: false,
            note: None,
            rules: Vec::new(),
        };
        let layout = TodayLayout::default_size(&model, 1.0);
        assert!(layout.rows.is_empty());
        assert!(layout.more.is_none());
        assert!(!layout.empty_lines.is_empty());
        assert!(layout.empty_lines.len() <= EMPTY_MAX_LINES);
        let joined = layout
            .empty_lines
            .iter()
            .map(|line| line.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(joined, EMPTY_RULES_MESSAGE);
        let inner_w = layout.width - 2 * layout.margin;
        for line in &layout.empty_lines {
            assert!(text_width_px(&line.text, layout.current_font_px, false) <= inner_w);
            assert!(rect_inside(line.rect, layout.width, layout.height));
            assert!(line.rect.top >= layout.rules_area.top);
        }
        for pair in layout.empty_lines.windows(2) {
            assert_eq!(pair[0].rect.bottom, pair[1].rect.top);
        }
    }

    #[test]
    fn layout_note_slot_ellipsizes_and_pushes_rules_down() {
        let base = sample_model();
        let plain = TodayLayout::default_size(&base, 1.0);
        let mut noted = sample_model();
        noted.note = Some(
            "Config error — using defaults because the file could not be parsed and this note is long"
                .to_string(),
        );
        let layout = TodayLayout::default_size(&noted, 1.0);
        let note = layout.note.as_ref().expect("note slot");
        assert!(note.rect.top > layout.current.rect.bottom);
        assert!(note.rect.right == layout.width - layout.margin);
        assert!(note.text.ends_with('\u{2026}'));
        assert!(text_width_px(&note.text, layout.note_font_px, false) <= note.rect.width());
        assert!(layout.divider_rect.top > note.rect.bottom);
        assert!(layout.rules_area.top > plain.rules_area.top);
        assert!(layout.rows[0].rect.top > plain.rows[0].rect.top);
    }

    #[test]
    fn layout_paused_status_and_long_current_ellipsis() {
        let mut model = sample_model();
        model.paused = true;
        model.current =
            "a-very-long-process-name.exe · some-long-subdomain.example.com".to_string();
        let layout = TodayLayout::default_size(&model, 1.0);
        assert_eq!(layout.status.text, "Paused");
        assert_eq!(layout.status.rect.right, layout.width - layout.margin);
        assert!(layout.title.rect.right < layout.status.rect.left);
        assert!(layout.current.text.ends_with('\u{2026}'));
        assert!(
            text_width_px(&layout.current.text, layout.current_font_px, false)
                <= layout.current.rect.width()
        );
        assert!(layout.current.rect.right == layout.width - layout.margin);
    }

    #[test]
    fn layout_label_is_ellipsized_and_amount_stays_right_aligned() {
        let model = TodayViewModel {
            current: "chrome.exe · x.com".to_string(),
            paused: false,
            note: None,
            rules: vec![rule(
                "site:long",
                "A very long rule label that must be truncated so the usage text on the right stays readable",
                3900,
                2700,
                0,
                2,
            )],
        };
        let layout = TodayLayout::default_size(&model, 1.0);
        let row = &layout.rows[0];
        assert!(row.label.ends_with('\u{2026}'));
        assert!(text_width_px(&row.label, layout.label_font_px, true) <= row.label_rect.width());
        assert_eq!(row.amount, "1h 05m / 45m");
        assert_eq!(row.amount_rect.right, layout.width - layout.margin);
        assert!(row.label_rect.right < row.amount_rect.left);
        assert!(rect_inside(row.amount_rect, layout.width, layout.height));
        assert_eq!(row.level, "Coach");
        assert!(row.over);
    }

    #[test]
    fn layout_rows_with_zero_or_missing_give_ins() {
        let model = TodayViewModel {
            current: "No activity".to_string(),
            paused: true,
            note: Some("Config error — using defaults".to_string()),
            rules: vec![
                rule("a", "A", 0, 0, 0, 0),
                rule("b", "B", 120, 0, 1, 4),
                rule("c", "C", 3600, 1800, 12, 3),
            ],
        };
        let layout = TodayLayout::default_size(&model, 1.0);
        assert_eq!(layout.rows.len(), 3);
        assert_eq!(layout.rows[0].amount, "0s / —");
        assert!(layout.rows[0].bar_fill.is_none());
        assert!(!layout.rows[0].over);
        assert_eq!(layout.rows[1].amount, "2m / —");
        assert!(layout.rows[1].bar_fill.is_none());
        assert_eq!(layout.rows[1].give_ins.as_deref(), Some("gave in ×1"));
        assert_eq!(layout.rows[1].level, "Savage");
        assert!(layout.rows[0].give_ins_rect.is_none());
        assert_eq!(layout.rows[2].amount, "1h / 30m");
        assert_eq!(layout.rows[2].give_ins.as_deref(), Some("gave in ×12"));
        assert!(
            layout.rows[2].bar_fill.map(|f| f.width()) == Some(layout.rows[2].bar_rect.width())
        );
        assert_eq!(layout.rows[2].level, "Snarky");
        assert!(layout.rows[2].over);
        // Each level chip gets a nonzero pill.
        for row in &layout.rows {
            assert!(row.level_rect.width() > 2 * 8);
            assert!(row.level_rect.height() > 0);
        }
    }

    #[test]
    fn layout_is_deterministic_and_survives_degenerate_sizes() {
        let model = sample_model();
        let a = TodayLayout::compute(&model, 460, 560, 1.0);
        let b = TodayLayout::compute(&model, 460, 560, 1.0);
        assert_eq!(a, b);
        // Tiny and invalid inputs never panic.
        let tiny = TodayLayout::compute(&model, 10, 10, 1.0);
        assert_eq!(tiny.width, 10);
        assert!(tiny.rows.is_empty());
        let zero = TodayLayout::compute(&model, 0, 0, 0.0);
        assert_eq!((zero.width, zero.height), (1, 1));
        assert_eq!(zero.scale, 1.0);
        let negative = TodayLayout::compute(&model, -100, -50, -2.0);
        assert_eq!((negative.width, negative.height), (1, 1));
        // Very narrow windows still ellipsize labels instead of panicking.
        let narrow = TodayLayout::compute(&model, 120, 560, 1.0);
        for row in &narrow.rows {
            assert!(
                rect_inside(row.rect, narrow.width, narrow.height)
                    || row.rect.right <= narrow.width
            );
        }
    }
}
