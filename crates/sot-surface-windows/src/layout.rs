//! Pure, deterministic card layout. No Win32 calls live here.
//!
//! All geometry is in physical pixels for a given DPI `scale` (`dpi / 96.0`).
//! Design tokens below are in DIP (device-independent pixels at 100% scale) and
//! are multiplied by `scale` and rounded. Text measurement uses a fixed
//! per-character width table (in 1/1000 em), chosen to be slightly conservative
//! for Segoe UI so real GDI text never overflows the boxes computed here.

use crate::spec::{CardSpec, Placement};

/// Base width of a standard (button-carrying) card in DIP (design width at 100%).
pub const BASE_WIDTH_DIP: i32 = 356;
/// Width of a zero-button notification bar in DIP.
pub const NOTICE_WIDTH_DIP: i32 = 316;
/// Smallest width a layout will shrink to.
pub const MIN_WIDTH_DIP: i32 = 300;
pub const PADDING_DIP: i32 = 14;
/// Vertical padding of the compact zero-button notification bar.
pub const NOTICE_PADDING_Y_DIP: i32 = 14;
/// Minimum height of the compact notification bar.
pub const NOTICE_MIN_HEIGHT_DIP: i32 = 54;
/// Font size of the muted eyebrow line in notification-bar mode.
pub const NOTICE_EYEBROW_SIZE_DIP: i32 = 11;
/// Line height (percent of font size) of the eyebrow; tighter than card titles
/// so the notice bar stays within 64 DIP at fractional DPI scales.
pub const NOTICE_EYEBROW_LINE_PERCENT: i32 = 125;
pub const NOTICE_GAP_DIP: i32 = 2;
/// Inset of the notification bar's progress line from the card's bottom edge.
pub const NOTICE_PROGRESS_INSET_DIP: i32 = 6;
pub const TITLE_SIZE_DIP: i32 = 13;
pub const BODY_SIZE_DIP: i32 = 13;
pub const BUTTON_SIZE_DIP: i32 = 12;
pub const TITLE_LINE_PERCENT: i32 = 132;
pub const BODY_LINE_PERCENT: i32 = 140;
pub const TITLE_BODY_GAP_DIP: i32 = 5;
pub const BODY_BUTTONS_GAP_DIP: i32 = 12;
pub const BUTTON_HEIGHT_DIP: i32 = 29;
pub const BUTTON_MIN_WIDTH_DIP: i32 = 64;
pub const BUTTON_PAD_X_DIP: i32 = 10;
pub const BUTTON_GAP_DIP: i32 = 6;
pub const BUTTON_ROW_GAP_DIP: i32 = 7;
pub const BUTTON_RADIUS_DIP: i32 = 8;
pub const PROGRESS_HEIGHT_DIP: i32 = 2;
pub const PROGRESS_GAP_DIP: i32 = 10;
pub const CORNER_RADIUS_DIP: i32 = 11;
pub const BORDER_WIDTH_DIP: i32 = 1;
/// Inset from the monitor work-area edges, in DIP.
pub const MARGIN_DIP: i32 = 24;

/// Maximum wrapped title lines before ellipsis.
pub const MAX_TITLE_LINES: usize = 2;
/// Maximum wrapped body lines before ellipsis.
pub const MAX_BODY_LINES: usize = 3;
/// Maximum lines of the muted eyebrow in notification-bar mode.
pub const MAX_NOTICE_TITLE_LINES: usize = 1;
/// Maximum body lines in notification-bar mode.
pub const MAX_NOTICE_BODY_LINES: usize = 2;

/// Eyebrow text used when a notification bar has neither title nor body.
pub const NOTICE_BRAND_LABEL: &str = "StillOnTask";

/// Pixel rectangle in card-local (or work-area) coordinates.
/// `right` and `bottom` are exclusive for [`Rect::contains`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    pub const fn width(self) -> i32 {
        self.right - self.left
    }

    pub const fn height(self) -> i32 {
        self.bottom - self.top
    }

    /// Half-open hit test: left/top edges are inside, right/bottom are outside.
    pub const fn contains(self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// One wrapped line of text positioned inside the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLine {
    pub text: String,
    /// Line box: `left..right` is the full content column, `top..bottom` is the
    /// line height (useful for single-line vertical centring in GDI).
    pub rect: Rect,
}

/// Position of one button inside the card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonLayout {
    /// Index into [`CardSpec::buttons`].
    pub index: usize,
    pub rect: Rect,
    pub font_px: i32,
}

/// Computed layout of a card at a fixed width and DPI scale.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    /// `true` for the compact zero-button notification bar.
    pub notice: bool,
    pub radius_px: i32,
    pub border_px: i32,
    pub button_radius_px: i32,
    pub title_font_px: i32,
    pub body_font_px: i32,
    pub button_font_px: i32,
    /// Title lines (standard card) or the muted eyebrow line (notice bar).
    pub title_lines: Vec<TextLine>,
    pub body_lines: Vec<TextLine>,
    pub buttons: Vec<ButtonLayout>,
    /// Track for the auto-dismiss progress bar; `None` when the card does not time out.
    pub progress_bar: Option<Rect>,
}

/// Clamp a DPI scale factor to something usable.
pub fn sanitize_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    }
}

/// Scale a DIP value to physical pixels (rounded).
pub fn px(dip: i32, scale: f32) -> i32 {
    ((dip as f32) * sanitize_scale(scale)).round() as i32
}

/// Pixel margin from the work-area edges for a given scale.
pub fn margin_px(scale: f32) -> i32 {
    px(MARGIN_DIP, scale)
}

/// Approximate advance width of one character in 1/1000 em for Segoe UI.
pub fn char_width_units(c: char) -> u32 {
    match c {
        ' ' => 280,
        'i' | 'l' | 'I' | '!' | '|' | '.' | ',' | ':' | ';' | '\'' | '"' | '`' => 280,
        'f' | 't' | 'j' | 'r' | '(' | ')' | '[' | ']' | '-' | '/' | '\\' => 360,
        'm' | 'w' | 'M' | 'W' => 880,
        'A'..='Z' => 660,
        '0'..='9' => 580,
        'a'..='z' => 520,
        c if c.is_ascii() => 600,
        _ => 1000,
    }
}

/// Ceiling division for non-negative `a` and positive `b`.
const fn ceil_div(a: i32, b: i32) -> i32 {
    (a + b - 1) / b
}

fn char_width_px(c: char, font_px: i32, bold: bool) -> i32 {
    let font_px = font_px.max(1) as u64;
    let base = (u64::from(char_width_units(c)) * font_px).div_ceil(1000) as i32;
    if bold {
        ceil_div(base * 106, 100)
    } else {
        base
    }
}

/// Approximate rendered width of `text` in pixels. Each character is rounded up
/// and bold text is widened by 6%, which keeps the estimate conservative.
pub fn text_width_px(text: &str, font_px: i32, bold: bool) -> i32 {
    text.chars().map(|c| char_width_px(c, font_px, bold)).sum()
}

fn line_height_px(font_px: i32, percent: i32) -> i32 {
    ceil_div(font_px.max(1) * percent, 100).max(1)
}

/// Greedy word wrap with long-word breaking, explicit newline support and
/// ellipsis when `max_lines` is exceeded.
///
/// Guarantees, for every returned line: `text_width_px(line, font_px, bold) <= max_width_px`
/// whenever a single character fits, and `lines.len() <= max_lines`.
pub fn wrap_text(
    text: &str,
    font_px: i32,
    max_width_px: i32,
    bold: bool,
    max_lines: usize,
) -> Vec<String> {
    if max_lines == 0 || max_width_px <= 0 || text.trim().is_empty() {
        return Vec::new();
    }
    let space_w = text_width_px(" ", font_px, bold);
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_w = 0_i32;
    let mut truncated = false;

    'paragraphs: for paragraph in text.split('\n') {
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        if words.is_empty() {
            // Preserve intentional blank lines between paragraphs, skip leading ones.
            if !current.is_empty() {
                if lines.len() + 1 >= max_lines {
                    truncated = true;
                    break 'paragraphs;
                }
                lines.push(std::mem::take(&mut current));
                current_w = 0;
            }
            if !lines.is_empty() && !lines.last().is_some_and(String::is_empty) {
                if lines.len() >= max_lines {
                    truncated = true;
                    break 'paragraphs;
                }
                lines.push(String::new());
            }
            continue;
        }
        if lines.len() >= max_lines {
            truncated = true;
            break;
        }
        for word in words {
            let word_w = text_width_px(word, font_px, bold);
            if !current.is_empty() {
                if current_w + space_w + word_w <= max_width_px {
                    current.push(' ');
                    current.push_str(word);
                    current_w += space_w + word_w;
                    continue;
                }
                // Flushing `current` would use the last allowed line and leave
                // no room for `word`.
                if lines.len() + 1 >= max_lines {
                    truncated = true;
                    break 'paragraphs;
                }
                lines.push(std::mem::take(&mut current));
                current_w = 0;
            }
            if word_w <= max_width_px {
                current.push_str(word);
                current_w = word_w;
                continue;
            }
            // Word wider than the column: break it by character.
            for ch in word.chars() {
                let ch_w = char_width_px(ch, font_px, bold);
                if current_w + ch_w > max_width_px && !current.is_empty() {
                    if lines.len() + 1 >= max_lines {
                        truncated = true;
                        break 'paragraphs;
                    }
                    lines.push(std::mem::take(&mut current));
                    current_w = 0;
                }
                current.push(ch);
                current_w += ch_w;
            }
        }
    }

    if !current.is_empty() && lines.len() < max_lines {
        lines.push(current);
    }
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    if truncated {
        while lines.len() > max_lines {
            lines.pop();
        }
        let ell_w = text_width_px("\u{2026}", font_px, bold);
        let mut last = lines.pop().unwrap_or_default();
        while last.ends_with(' ') {
            last.pop();
        }
        while !last.is_empty()
            && text_width_px(&last, font_px, bold).saturating_add(ell_w) > max_width_px
        {
            last.pop();
        }
        last.push('\u{2026}');
        lines.push(last);
    }
    lines
}

impl Layout {
    /// Lay out a card at `width_px` physical pixels and DPI `scale`.
    ///
    /// A spec without buttons is laid out as a compact notification bar: the
    /// title becomes a small muted eyebrow (one line, omitted when empty unless
    /// the whole spec is empty), the body is capped at two lines and there is
    /// no button row. The width is clamped up to [`MIN_WIDTH_DIP`] scaled;
    /// height is always computed from the content.
    pub fn compute(spec: &CardSpec, width_px: i32, scale: f32) -> Layout {
        let scale = sanitize_scale(scale);
        let pad = px(PADDING_DIP, scale);
        let width = width_px.max(px(MIN_WIDTH_DIP, scale));
        let inner_w = (width - 2 * pad).max(1);
        let body_font_px = px(BODY_SIZE_DIP, scale).max(1);
        let body_lh = line_height_px(body_font_px, BODY_LINE_PERCENT);

        if spec.buttons.is_empty() {
            return compute_notice(spec, width, inner_w, pad, scale, body_font_px, body_lh);
        }

        let title_font_px = px(TITLE_SIZE_DIP, scale).max(1);
        let button_font_px = px(BUTTON_SIZE_DIP, scale).max(1);
        let title_lh = line_height_px(title_font_px, TITLE_LINE_PERCENT);

        let mut y = pad;
        let mut title_lines = Vec::new();
        for text in wrap_text(&spec.title, title_font_px, inner_w, true, MAX_TITLE_LINES) {
            title_lines.push(TextLine {
                text,
                rect: Rect::new(pad, y, pad + inner_w, y + title_lh),
            });
            y += title_lh;
        }

        let mut body_lines = Vec::new();
        let body_strings = wrap_text(&spec.body, body_font_px, inner_w, false, MAX_BODY_LINES);
        if !body_strings.is_empty() {
            if !title_lines.is_empty() {
                y += px(TITLE_BODY_GAP_DIP, scale);
            }
            for text in body_strings {
                body_lines.push(TextLine {
                    text,
                    rect: Rect::new(pad, y, pad + inner_w, y + body_lh),
                });
                y += body_lh;
            }
        }

        let button_gap = px(BUTTON_GAP_DIP, scale);
        let button_row_gap = px(BUTTON_ROW_GAP_DIP, scale);
        let button_h = px(BUTTON_HEIGHT_DIP, scale);
        let button_pad_x = px(BUTTON_PAD_X_DIP, scale);
        let button_min_w = px(BUTTON_MIN_WIDTH_DIP, scale).min(inner_w);
        let mut buttons = Vec::new();
        if y > pad {
            y += px(BODY_BUTTONS_GAP_DIP, scale);
        }
        let widths: Vec<i32> = spec
            .buttons
            .iter()
            .map(|b| {
                (text_width_px(&b.label, button_font_px, b.primary) + 2 * button_pad_x)
                    .max(button_min_w)
                    .min(inner_w)
            })
            .collect();
        // Greedy row packing in button order; rows are right-aligned so the
        // last button (typically the primary action) sits at the right edge.
        let mut rows: Vec<Vec<usize>> = Vec::new();
        let mut row: Vec<usize> = Vec::new();
        let mut row_w = 0_i32;
        for (i, w) in widths.iter().enumerate() {
            let extra = if row.is_empty() { *w } else { button_gap + *w };
            if !row.is_empty() && row_w + extra > inner_w {
                rows.push(std::mem::take(&mut row));
                row_w = 0;
            }
            row_w += if row.is_empty() { *w } else { button_gap + *w };
            row.push(i);
        }
        if !row.is_empty() {
            rows.push(row);
        }
        let last_row = rows.len().saturating_sub(1);
        for (r, row) in rows.iter().enumerate() {
            let total: i32 = row.iter().map(|&i| widths[i]).sum::<i32>()
                + button_gap * (row.len() as i32 - 1).max(0);
            let mut x = pad + (inner_w - total).max(0);
            for &i in row {
                let w = widths[i];
                buttons.push(ButtonLayout {
                    index: i,
                    rect: Rect::new(x, y, x + w, y + button_h),
                    font_px: button_font_px,
                });
                x += w + button_gap;
            }
            y += button_h;
            if r != last_row {
                y += button_row_gap;
            }
        }

        let mut progress_bar = None;
        if spec.auto_dismiss_ms.is_some() {
            if y > pad {
                y += px(PROGRESS_GAP_DIP, scale);
            }
            let bar_h = px(PROGRESS_HEIGHT_DIP, scale).max(1);
            progress_bar = Some(Rect::new(pad, y, pad + inner_w, y + bar_h));
            y += bar_h;
        }

        Layout {
            width,
            height: y + pad,
            scale,
            notice: false,
            radius_px: px(CORNER_RADIUS_DIP, scale).max(0),
            border_px: px(BORDER_WIDTH_DIP, scale).max(1),
            button_radius_px: px(BUTTON_RADIUS_DIP, scale).max(0),
            title_font_px,
            body_font_px,
            button_font_px,
            title_lines,
            body_lines,
            buttons,
            progress_bar,
        }
    }

    /// Layout at the design width for `scale`, with height derived from content.
    ///
    /// Button-carrying specs use [`BASE_WIDTH_DIP`]; zero-button specs use the
    /// narrower [`NOTICE_WIDTH_DIP`].
    pub fn ideal(spec: &CardSpec, scale: f32) -> Layout {
        let width_dip = if spec.buttons.is_empty() {
            NOTICE_WIDTH_DIP
        } else {
            BASE_WIDTH_DIP
        };
        Layout::compute(spec, px(width_dip, scale), scale)
    }

    /// Clamp the height (for work areas shorter than the natural card).
    pub fn clamp_height(mut self, max_height: i32) -> Layout {
        self.height = self.height.min(max_height.max(1));
        self
    }

    /// Index into `CardSpec::buttons` under the card-local point, if any.
    pub fn button_at(&self, x: i32, y: i32) -> Option<usize> {
        self.buttons
            .iter()
            .find(|b| b.rect.contains(x, y))
            .map(|b| b.index)
    }
}

/// Layout of the compact zero-button notification bar: muted one-line eyebrow
/// (from the title), up to two body lines, no button row, and a thin progress
/// line tucked into the bottom padding so it never adds height.
fn compute_notice(
    spec: &CardSpec,
    width: i32,
    inner_w: i32,
    pad: i32,
    scale: f32,
    body_font_px: i32,
    body_lh: i32,
) -> Layout {
    let pad_y = px(NOTICE_PADDING_Y_DIP, scale);
    let eyebrow_font_px = px(NOTICE_EYEBROW_SIZE_DIP, scale).max(1);
    let eyebrow_lh = line_height_px(eyebrow_font_px, NOTICE_EYEBROW_LINE_PERCENT);
    let mut y = pad_y;

    let has_title = !spec.title.trim().is_empty();
    let has_body = !spec.body.trim().is_empty();
    let eyebrow_source = if !has_title && !has_body {
        NOTICE_BRAND_LABEL
    } else {
        spec.title.as_str()
    };
    let mut title_lines = Vec::new();
    for text in wrap_text(
        eyebrow_source,
        eyebrow_font_px,
        inner_w,
        true,
        MAX_NOTICE_TITLE_LINES,
    ) {
        title_lines.push(TextLine {
            text,
            rect: Rect::new(pad, y, pad + inner_w, y + eyebrow_lh),
        });
        y += eyebrow_lh;
    }

    let mut body_lines = Vec::new();
    let body_strings = wrap_text(
        &spec.body,
        body_font_px,
        inner_w,
        false,
        MAX_NOTICE_BODY_LINES,
    );
    if !body_strings.is_empty() {
        if !title_lines.is_empty() {
            y += px(NOTICE_GAP_DIP, scale);
        }
        for text in body_strings {
            body_lines.push(TextLine {
                text,
                rect: Rect::new(pad, y, pad + inner_w, y + body_lh),
            });
            y += body_lh;
        }
    }

    let height = (y + pad_y).max(px(NOTICE_MIN_HEIGHT_DIP, scale));
    let mut progress_bar = None;
    if spec.auto_dismiss_ms.is_some() {
        let bar_h = px(PROGRESS_HEIGHT_DIP, scale).max(1);
        let inset = px(NOTICE_PROGRESS_INSET_DIP, scale);
        let top = (height - inset - bar_h).max(0);
        progress_bar = Some(Rect::new(pad, top, pad + inner_w, top + bar_h));
    }

    Layout {
        width,
        height,
        scale,
        notice: true,
        radius_px: px(CORNER_RADIUS_DIP, scale).max(0),
        border_px: px(BORDER_WIDTH_DIP, scale).max(1),
        button_radius_px: px(BUTTON_RADIUS_DIP, scale).max(0),
        title_font_px: eyebrow_font_px,
        body_font_px,
        button_font_px: px(BUTTON_SIZE_DIP, scale).max(1),
        title_lines,
        body_lines,
        buttons: Vec::new(),
        progress_bar,
    }
}

/// Place a card of `size` inside `work` (physical pixels), inset by `margin`
/// and clamped so it never leaves the work area unless it is larger than it.
pub fn place(work: Rect, size: (i32, i32), margin: i32, placement: Placement) -> (i32, i32) {
    let m = margin.max(0);
    let (w, h) = size;
    let raw_x = work.right - m - w;
    let raw_y = match placement {
        Placement::TopRight => work.top + m,
        Placement::BottomRight => work.bottom - m - h,
    };
    let x = if w + 2 * m <= work.width() {
        raw_x
    } else {
        work.left + ((work.width() - w) / 2).max(0)
    };
    let y = if h + 2 * m <= work.height() {
        raw_y
    } else {
        work.top + ((work.height() - h) / 2).max(0)
    };
    (x, y)
}

/// Pointer interaction state machine (hover, press, click).
///
/// A click is reported only when the left button goes down and comes back up
/// over the same button. All coordinates are card-local physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Interaction {
    hovered: Option<usize>,
    pressed: Option<usize>,
}

impl Interaction {
    pub fn hovered(&self) -> Option<usize> {
        self.hovered
    }

    pub fn pressed(&self) -> Option<usize> {
        self.pressed
    }

    pub fn is_hovered(&self, index: usize) -> bool {
        self.hovered == Some(index)
    }

    pub fn is_pressed(&self, index: usize) -> bool {
        self.pressed == Some(index)
    }

    /// Update hover for a pointer position (`None` = pointer left the card).
    /// Returns `true` when repainting is needed.
    pub fn pointer_moved(&mut self, pos: Option<(i32, i32)>, layout: &Layout) -> bool {
        let hovered = pos.and_then(|(x, y)| layout.button_at(x, y));
        let changed = hovered != self.hovered;
        self.hovered = hovered;
        changed
    }

    /// Left button pressed. Returns `true` when repainting is needed.
    pub fn button_down(&mut self, pos: (i32, i32), layout: &Layout) -> bool {
        let hit = layout.button_at(pos.0, pos.1);
        let changed = hit != self.hovered || hit != self.pressed;
        self.hovered = hit;
        self.pressed = hit;
        changed
    }

    /// Left button released. Returns the clicked button's index when press and
    /// release landed on the same button. Always clears the pressed state.
    pub fn button_up(&mut self, pos: (i32, i32), layout: &Layout) -> Option<usize> {
        let hit = layout.button_at(pos.0, pos.1);
        let clicked = if self.pressed.is_some() && self.pressed == hit {
            self.pressed
        } else {
            None
        };
        self.pressed = None;
        self.hovered = hit;
        clicked
    }

    /// Cancel hover and press (mouse left the card, capture lost, card closing).
    /// Returns `true` when state changed.
    pub fn cancel(&mut self) -> bool {
        let changed = self.hovered.is_some() || self.pressed.is_some();
        self.hovered = None;
        self.pressed = None;
        changed
    }
}

/// Auto-dismiss progress in `0.0..=1.0`, or `None` when the card has no timer.
pub fn progress_fraction(elapsed_ms: u64, auto_dismiss_ms: Option<u32>) -> Option<f32> {
    let total = auto_dismiss_ms?;
    if total == 0 {
        return Some(1.0);
    }
    let fraction = (elapsed_ms as f64 / f64::from(total)).clamp(0.0, 1.0);
    Some(fraction as f32)
}

/// Milliseconds left before auto-dismiss, or `None` without a timer.
pub fn remaining_ms(elapsed_ms: u64, auto_dismiss_ms: Option<u32>) -> Option<u32> {
    let total = auto_dismiss_ms?;
    Some(total.saturating_sub(elapsed_ms.min(u64::from(u32::MAX)) as u32))
}

/// Whether the auto-dismiss timer has elapsed.
pub fn is_expired(elapsed_ms: u64, auto_dismiss_ms: Option<u32>) -> bool {
    matches!(auto_dismiss_ms, Some(total) if elapsed_ms >= u64::from(total))
}

/// Pack client coordinates into a `WM_MOUSEMOVE`/`WM_LBUTTONDOWN` `lParam` value.
pub fn pack_mouse_lparam(x: i32, y: i32) -> isize {
    let lo = u32::from(x as u16);
    let hi = u32::from(y as u16);
    ((hi << 16) | lo) as isize
}

/// Unpack client coordinates from a mouse message `lParam` value (sign-extended).
pub fn unpack_mouse_lparam(lparam: isize) -> (i32, i32) {
    let raw = lparam as u32;
    let x = (raw & 0xFFFF) as u16 as i16 as i32;
    let y = ((raw >> 16) & 0xFFFF) as u16 as i16 as i32;
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{CardButton, DEFAULT_ACCENT};

    fn button(id: &str, label: &str, primary: bool) -> CardButton {
        CardButton {
            id: id.to_string(),
            label: label.to_string(),
            primary,
        }
    }

    fn sample_spec() -> CardSpec {
        CardSpec {
            title: "Time check".to_string(),
            body: "You have been on x.com for 20 minutes today.".to_string(),
            buttons: vec![
                button("more", "5 more minutes", false),
                button("back", "Back to it", true),
            ],
            auto_dismiss_ms: None,
            accent: None,
        }
    }

    #[test]
    fn px_scales_and_rounds() {
        assert_eq!(px(440, 1.0), 440);
        assert_eq!(px(440, 1.5), 660);
        assert_eq!(px(440, 2.0), 880);
        assert_eq!(px(20, 1.25), 25);
        assert_eq!(px(3, 1.0), 3);
        assert_eq!(px(3, 1.5), 5); // 4.5 rounds away from zero
        // Invalid scales fall back to 100%.
        assert_eq!(px(440, 0.0), 440);
        assert_eq!(px(440, f32::NAN), 440);
        assert_eq!(px(440, -2.0), 440);
    }

    #[test]
    fn char_metric_is_conservative_and_deterministic() {
        assert_eq!(char_width_units('i'), 280);
        assert_eq!(char_width_units(' '), 280);
        assert_eq!(char_width_units('a'), 520);
        assert_eq!(char_width_units('m'), 880);
        assert_eq!(char_width_units('A'), 660);
        assert_eq!(char_width_units('7'), 580);
        assert_eq!(char_width_units('中'), 1000);
        assert_eq!(text_width_px("", 14, false), 0);
        // 'i' at 14px: ceil(280 * 14 / 1000) = 4px per char.
        assert_eq!(text_width_px("iiii", 14, false), 16);
        // Bold is applied per character: ceil(4 * 1.06) = 5px each.
        assert_eq!(text_width_px("iiii", 14, true), 20);
        assert_eq!(text_width_px("中", 20, false), 20);
        assert!(text_width_px("mmmm", 14, false) > text_width_px("iiii", 14, false));
    }

    #[test]
    fn wraps_at_word_boundaries() {
        // font 14px: 'a' = ceil(7.28) = 8px, space = ceil(3.92) = 4px, "aaaa" = 32px.
        let lines = wrap_text("aaaa aaaa aaaa", 14, 100, false, 10);
        assert_eq!(lines, vec!["aaaa aaaa", "aaaa"]);
        for line in &lines {
            assert!(text_width_px(line, 14, false) <= 100);
        }
    }

    #[test]
    fn wrap_collapses_whitespace_and_preserves_paragraphs() {
        assert_eq!(
            wrap_text("  hello   world  ", 14, 400, false, 10),
            vec!["hello world"]
        );
        assert_eq!(
            wrap_text("one\n\ntwo", 14, 400, false, 10),
            vec!["one", "", "two"]
        );
        assert_eq!(wrap_text("one\n", 14, 400, false, 10), vec!["one"]);
        assert!(wrap_text("   \n\t ", 14, 400, false, 10).is_empty());
        assert!(wrap_text("text", 14, 400, false, 0).is_empty());
        assert!(wrap_text("text", 14, 0, false, 10).is_empty());
    }

    #[test]
    fn breaks_long_words_by_character() {
        // Each lowercase char is 8px at 14px; 32px holds exactly four.
        assert_eq!(
            wrap_text("abcdefghij", 14, 32, false, 10),
            vec!["abcd", "efgh", "ij"]
        );
        // A word after normal text is broken too, starting on a fresh line.
        // Per-char widths at 14px: a-h = 8px except f = 6px, i/j = 4/6px.
        // 40px: "abcde" = 40, then "fghij" = 32.
        assert_eq!(
            wrap_text("hi abcdefghij", 14, 40, false, 10),
            vec!["hi", "abcde", "fghij"]
        );
        // 36px: "abcd" = 32, "efghi" = 34 (narrow i), "j" = 6.
        assert_eq!(
            wrap_text("hi abcdefghij", 14, 36, false, 10),
            vec!["hi", "abcd", "efghi", "j"]
        );
        for line in wrap_text("hi abcdefghij", 14, 36, false, 10) {
            assert!(text_width_px(&line, 14, false) <= 36, "{line:?}");
        }
    }

    #[test]
    fn caps_lines_with_ellipsis() {
        let lines = wrap_text("one two three four five six", 14, 60, false, 2);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('\u{2026}'));
        for line in &lines {
            assert!(text_width_px(line, 14, false) <= 60, "{line:?} too wide");
        }
        // A single over-long word truncated to one line still ends with ellipsis.
        let lines = wrap_text("abcdefghijklmnop", 14, 32, false, 1);
        assert_eq!(lines.len(), 1);
        // 32px - ellipsis (14px) leaves room for "ab" (16px) but not "abc" (24px).
        assert!(lines[0].ends_with('\u{2026}'));
        assert!(lines[0].starts_with("ab"));
        assert!(text_width_px(&lines[0], 14, false) <= 32);
        // Exactly two lines needs no ellipsis.
        let lines = wrap_text("aaaa aaaa aaaa aaaa", 14, 68, false, 2);
        assert_eq!(lines, vec!["aaaa aaaa", "aaaa aaaa"]);
    }

    #[test]
    fn layout_at_100_percent() {
        let spec = sample_spec();
        let layout = Layout::ideal(&spec, 1.0);
        assert_eq!(layout.width, 356);
        assert!(!layout.notice);
        assert_eq!(layout.title_font_px, 13);
        assert_eq!(layout.body_font_px, 13);
        assert_eq!(layout.button_font_px, 12);
        assert_eq!(layout.radius_px, 11);
        assert_eq!(layout.border_px, 1);
        assert_eq!(layout.button_radius_px, 8);
        assert_eq!(layout.title_lines.len(), 1);
        assert_eq!(layout.title_lines[0].rect, Rect::new(14, 14, 342, 32)); // 18px line
        assert_eq!(layout.body_lines.len(), 1);
        assert_eq!(layout.body_lines[0].rect.top, 37); // 32 + 5 gap
        assert_eq!(layout.body_lines[0].rect.height(), 19); // ceil(13 * 1.40)
        assert!(layout.body_lines.len() <= MAX_BODY_LINES);
        assert_eq!(layout.buttons.len(), 2);
        assert_eq!(layout.buttons[0].index, 0);
        assert_eq!(layout.buttons[1].index, 1);
        assert_eq!(layout.buttons[0].rect.height(), 29);
        // Buttons share a row, are right-aligned and do not overlap:
        // "5 more minutes" (113 wide) then "Back to it" (88 wide, bold primary).
        assert_eq!(layout.buttons[0].rect.top, layout.buttons[1].rect.top);
        assert_eq!(layout.buttons[0].rect, Rect::new(135, 68, 248, 97));
        assert_eq!(layout.buttons[1].rect, Rect::new(254, 68, 342, 97));
        assert_eq!(
            layout.buttons[0].rect.right + 6,
            layout.buttons[1].rect.left
        );
        assert_eq!(layout.buttons[1].rect.right, 342);
        assert!(layout.buttons[0].rect.width() >= 64);
        // Card height = button row bottom + padding.
        assert_eq!(layout.height, 97 + 14);
        assert_eq!(layout.height, 111);
        assert!(layout.progress_bar.is_none());
        // Everything stays inside the card.
        for b in &layout.buttons {
            assert!(b.rect.left >= 14 && b.rect.right <= 342);
        }
    }

    #[test]
    fn layout_scales_with_dpi() {
        let spec = sample_spec();
        let l1 = Layout::ideal(&spec, 1.0);
        let l15 = Layout::ideal(&spec, 1.5);
        let l2 = Layout::ideal(&spec, 2.0);

        assert_eq!((l1.width, l15.width, l2.width), (356, 534, 712));
        assert_eq!(
            (l1.title_font_px, l15.title_font_px, l2.title_font_px),
            (13, 20, 26) // 19.5 -> 20
        );
        assert_eq!(
            (l1.body_font_px, l15.body_font_px, l2.body_font_px),
            (13, 20, 26)
        );
        assert_eq!(
            (l1.button_font_px, l15.button_font_px, l2.button_font_px),
            (12, 18, 24)
        );
        assert_eq!((l1.radius_px, l15.radius_px, l2.radius_px), (11, 17, 22));
        assert_eq!(
            (
                l1.title_lines[0].rect.left,
                l15.title_lines[0].rect.left,
                l2.title_lines[0].rect.left
            ),
            (14, 21, 28)
        );
        assert_eq!(
            (
                l1.buttons[0].rect.height(),
                l15.buttons[0].rect.height(),
                l2.buttons[0].rect.height()
            ),
            (29, 44, 58)
        );
        // Scaled buttons stay on one row, inside the content column, and keep gaps.
        for (l, pad, gap) in [(&l1, 14, 6), (&l15, 21, 9), (&l2, 28, 12)] {
            let inner_right = l.width - pad;
            assert_eq!(l.buttons[1].rect.right, inner_right);
            assert_eq!(l.buttons[0].rect.right + gap, l.buttons[1].rect.left);
            assert_eq!(l.buttons[0].rect.top, l.buttons[1].rect.top);
            assert!(l.buttons[0].rect.left >= pad);
        }
        // Height grows with scale: line rounding makes 150% / 200% not exact 1.5x / 2x.
        assert_eq!(l1.height, 111);
        assert_eq!(l15.height, 167);
        assert_eq!(l2.height, 220);
        assert!(l1.height < l15.height && l15.height < l2.height);
    }

    #[test]
    fn long_title_and_body_wrap_and_cap() {
        let spec = CardSpec {
            title: "This title is deliberately long enough that it must wrap onto a second line and then stop with an ellipsis".to_string(),
            body: "word ".repeat(120),
            buttons: vec![button("ok", "OK", true)],
            auto_dismiss_ms: None,
            accent: None,
        };
        let layout = Layout::ideal(&spec, 1.0);
        assert_eq!(layout.title_lines.len(), MAX_TITLE_LINES);
        assert!(layout.title_lines[1].text.ends_with('\u{2026}'));
        assert_eq!(layout.body_lines.len(), MAX_BODY_LINES);
        assert_eq!(MAX_BODY_LINES, 3);
        assert!(
            layout.body_lines[MAX_BODY_LINES - 1]
                .text
                .ends_with('\u{2026}')
        );
        for line in layout.title_lines.iter().chain(&layout.body_lines) {
            assert!(line.rect.left == 14 && line.rect.right == 342);
        }
        // Lines stack without gaps inside each block.
        assert_eq!(
            layout.body_lines[1].rect.top,
            layout.body_lines[0].rect.bottom
        );
    }

    #[test]
    fn three_buttons_share_a_row_then_wrap() {
        let make = |labels: [&str; 3]| CardSpec {
            title: "Pick one".to_string(),
            body: String::new(),
            buttons: vec![
                button("a", labels[0], false),
                button("b", labels[1], false),
                button("c", labels[2], true),
            ],
            auto_dismiss_ms: None,
            accent: None,
        };
        // Short labels: one right-aligned row of three.
        let layout = Layout::ideal(
            &make(["Back to it", "5 more minutes", "Done for today"]),
            1.0,
        );
        assert!(
            layout
                .buttons
                .iter()
                .all(|b| b.rect.top == layout.buttons[0].rect.top)
        );
        assert_eq!(layout.buttons[2].rect.right, 342);
        for pair in layout.buttons.windows(2) {
            assert_eq!(pair[0].rect.right + 6, pair[1].rect.left);
        }
        // 78 + 6 + 113 + 6 + 121 = 324 <= 328 inner width: fits with 4px to spare.
        assert_eq!(layout.buttons[0].rect.left, 14 + 328 - 324);
        // Long labels: wrap onto multiple rows, everything stays inside the card.
        let layout = Layout::ideal(
            &make([
                "Pause roasts for the rest of the day",
                "This was a meeting, not drifting",
                "Done for today",
            ]),
            1.0,
        );
        assert!(layout.buttons[1].rect.top > layout.buttons[0].rect.top);
        assert_eq!(layout.buttons[2].rect.right, 342);
        for b in &layout.buttons {
            assert!(b.rect.left >= 14 && b.rect.right <= 342);
            assert!(b.rect.width() >= 64);
        }
        for (i, a) in layout.buttons.iter().enumerate() {
            for b in &layout.buttons[i + 1..] {
                let overlap = a.rect.left < b.rect.right
                    && b.rect.left < a.rect.right
                    && a.rect.top < b.rect.bottom
                    && b.rect.top < a.rect.bottom;
                assert!(!overlap, "{a:?} overlaps {b:?}");
            }
        }
    }

    #[test]
    fn progress_bar_only_when_timed() {
        let mut spec = sample_spec();
        let no_timer = Layout::ideal(&spec, 1.0);
        assert!(no_timer.progress_bar.is_none());

        spec.auto_dismiss_ms = Some(20_000);
        let timed = Layout::ideal(&spec, 1.0);
        let bar = timed.progress_bar.expect("timed card has a progress bar");
        assert_eq!(bar, Rect::new(14, 107, 342, 109));
        assert_eq!(bar.height(), 2);
        assert_eq!(bar.bottom + 14, timed.height);
        assert_eq!(timed.height, 123);
        assert_eq!(bar.top, timed.buttons[0].rect.bottom + 10);

        // 200% scale doubles the bar.
        let timed2 = Layout::ideal(&spec, 2.0);
        let bar2 = timed2.progress_bar.expect("timed card has a progress bar");
        assert_eq!(bar2.height(), 4);
        assert_eq!(bar2.left, 28);
        assert_eq!(bar2.right, 712 - 28);
        assert_eq!(timed2.height, 244);
    }

    #[test]
    fn empty_spec_renders_brand_notice_bar() {
        let layout = Layout::ideal(&CardSpec::default(), 1.0);
        assert!(layout.notice);
        assert_eq!((layout.width, layout.height), (NOTICE_WIDTH_DIP, 54));
        assert_eq!(layout.title_lines.len(), 1);
        assert_eq!(layout.title_lines[0].text, NOTICE_BRAND_LABEL);
        assert!(layout.body_lines.is_empty());
        assert!(layout.buttons.is_empty());
        assert!(layout.progress_bar.is_none());
        assert!(layout.button_at(10, 10).is_none());
    }

    #[test]
    fn notice_bar_is_compact_with_eyebrow_body_and_progress() {
        let spec = CardSpec {
            title: "Paused".to_string(),
            body: "Nudges are paused until 15:00.".to_string(),
            buttons: vec![],
            auto_dismiss_ms: Some(4_000),
            accent: None,
        };
        let layout = Layout::ideal(&spec, 1.0);
        assert!(layout.notice);
        assert_eq!(layout.width, 316); // 300..=330 DIP
        assert!((52..=64).contains(&layout.height));
        assert_eq!(layout.height, 63);
        assert_eq!(layout.title_font_px, 11);
        assert_eq!(layout.body_font_px, 13);
        assert_eq!(layout.title_lines.len(), 1);
        assert_eq!(layout.title_lines[0].text, "Paused");
        assert_eq!(layout.title_lines[0].rect, Rect::new(14, 14, 302, 28));
        assert_eq!(layout.body_lines.len(), 1);
        assert_eq!(layout.body_lines[0].rect, Rect::new(14, 30, 302, 49));
        assert!(layout.buttons.is_empty());
        assert_eq!(layout.button_at(14, 14), None);
        assert_eq!(layout.button_at(150, 32), None);
        // Thin progress line sits inside the bottom padding and adds no height.
        assert_eq!(layout.progress_bar, Some(Rect::new(14, 55, 302, 57)));
        assert_eq!(layout.height, 63);

        // Without a timer the bar is absent and the height is unchanged.
        let untimed = Layout::ideal(
            &CardSpec {
                auto_dismiss_ms: None,
                ..spec.clone()
            },
            1.0,
        );
        assert!(untimed.progress_bar.is_none());
        assert_eq!(untimed.height, 63);

        // Stays inside 300..=330 x 52..=64 DIP at every common DPI scale
        // (including fractional 125% where rounding is tightest).
        for scale in [1.0_f32, 1.25, 1.5, 2.0] {
            let scaled = Layout::ideal(&spec, scale);
            let w_dip = scaled.width as f32 / scale;
            let h_dip = scaled.height as f32 / scale;
            assert!((300.0..=330.0).contains(&w_dip), "{scale}: {w_dip}");
            assert!((52.0..=64.0).contains(&h_dip), "{scale}: {h_dip}");
            assert!(scaled.notice);
        }
    }

    #[test]
    fn notice_bar_variants_and_scaling() {
        // Body only: no eyebrow, minimum height keeps the bar comfortably tall.
        let body_only = CardSpec {
            title: "   ".to_string(),
            body: "Tracking is paused.".to_string(),
            buttons: vec![],
            auto_dismiss_ms: None,
            accent: None,
        };
        let layout = Layout::ideal(&body_only, 1.0);
        assert!(layout.notice);
        assert!(layout.title_lines.is_empty());
        assert_eq!(layout.body_lines.len(), 1);
        assert_eq!(layout.body_lines[0].rect.top, 14);
        assert_eq!(layout.height, NOTICE_MIN_HEIGHT_DIP);
        assert_eq!(layout.height, 54);

        // Long body is capped at two lines with an ellipsis.
        let long = CardSpec {
            title: "Heads up".to_string(),
            body: "word ".repeat(80),
            buttons: vec![],
            auto_dismiss_ms: None,
            accent: None,
        };
        let layout = Layout::ideal(&long, 1.0);
        assert_eq!(layout.body_lines.len(), MAX_NOTICE_BODY_LINES);
        assert_eq!(MAX_NOTICE_BODY_LINES, 2);
        assert!(layout.body_lines[1].text.ends_with('\u{2026}'));
        assert_eq!(layout.height, 14 + 14 + 2 + 19 + 19 + 14);
        assert_eq!(layout.height, 82);
        for line in layout.title_lines.iter().chain(&layout.body_lines) {
            assert!(line.rect.left == 14 && line.rect.right == 302);
        }

        // Width is clamped to the minimum like regular cards.
        let narrow = Layout::compute(&long, 50, 1.0);
        assert_eq!(narrow.width, MIN_WIDTH_DIP);
        assert_eq!(narrow.title_lines[0].rect.right, MIN_WIDTH_DIP - 14);

        // 150% scale: 316 -> 474 px wide, every metric scaled.
        let spec = CardSpec {
            title: "Paused".to_string(),
            body: "Nudges are paused until 15:00.".to_string(),
            buttons: vec![],
            auto_dismiss_ms: Some(4_000),
            accent: None,
        };
        let hi = Layout::ideal(&spec, 1.5);
        assert_eq!(hi.width, 474);
        assert_eq!(hi.title_font_px, 17); // 16.5 -> 17
        assert_eq!(hi.body_font_px, 20); // 19.5 -> 20
        assert_eq!(hi.height, 21 + 22 + 3 + 28 + 21);
        assert_eq!(hi.height, 95);
        assert_eq!(hi.progress_bar, Some(Rect::new(21, 83, 453, 86)));
        assert_eq!(hi.title_lines.len(), 1);
        assert_eq!(hi.body_lines.len(), 1);

        // A notification bar is smaller than a comparable two-button card.
        let card = Layout::ideal(&sample_spec(), 1.0);
        assert!(layout.width < card.width);
        assert_eq!(card.buttons.len(), 2);
    }

    #[test]
    fn width_is_clamped_to_minimum() {
        let layout = Layout::compute(&sample_spec(), 100, 1.0);
        assert_eq!(layout.width, MIN_WIDTH_DIP);
        assert_eq!(MIN_WIDTH_DIP, 300);
        let layout = Layout::compute(&sample_spec(), 600, 1.5);
        assert_eq!(layout.width, 600);
        assert_eq!(layout.title_lines[0].rect.right, 600 - 21);
    }

    #[test]
    fn clamp_height_never_goes_below_one() {
        let layout = Layout::ideal(&sample_spec(), 1.0);
        assert_eq!(layout.clone().clamp_height(80).height, 80);
        assert_eq!(layout.clone().clamp_height(10_000).height, layout.height);
        assert_eq!(layout.clamp_height(-5).height, 1);
    }

    #[test]
    fn hit_test_boundaries_are_half_open() {
        let spec = sample_spec();
        let layout = Layout::ideal(&spec, 1.0);
        let b0 = layout.buttons[0].rect;
        let b1 = layout.buttons[1].rect;
        assert_eq!(layout.button_at(b0.left, b0.top), Some(0));
        assert_eq!(layout.button_at(b0.right - 1, b0.bottom - 1), Some(0));
        assert_eq!(layout.button_at(b0.right, b0.top), None); // gap starts here
        assert_eq!(layout.button_at(b0.left - 1, b0.top), None);
        assert_eq!(layout.button_at(b0.left, b0.top - 1), None);
        assert_eq!(layout.button_at(b0.left, b0.bottom), None);
        assert_eq!(layout.button_at(b1.left, b1.top), Some(1));
        assert_eq!(layout.button_at(b1.right, b1.top), None); // outside right edge
        assert_eq!(layout.button_at(b1.right - 1, b1.bottom), None); // outside bottom edge
        assert_eq!(layout.button_at(0, 0), None);
        assert_eq!(layout.button_at(layout.width, layout.height), None);
    }

    #[test]
    fn hover_transitions_report_repaint_only_on_change() {
        let spec = sample_spec();
        let layout = Layout::ideal(&spec, 1.0);
        let b0 = layout.buttons[0].rect;
        let b1 = layout.buttons[1].rect;
        let p0 = (b0.left + 5, b0.top + 5);
        let p1 = (b1.left + 5, b1.top + 5);
        let gap = (b0.right + 2, b0.top + 5);
        let mut it = Interaction::default();
        assert_eq!(it.hovered(), None);

        assert!(it.pointer_moved(Some(p0), &layout));
        assert_eq!(it.hovered(), Some(0));
        assert!(it.is_hovered(0) && !it.is_hovered(1));
        assert!(!it.pointer_moved(Some((p0.0 + 1, p0.1 + 1)), &layout)); // same button
        assert!(it.pointer_moved(Some(gap), &layout)); // button -> gap
        assert_eq!(it.hovered(), None);
        assert!(!it.pointer_moved(Some(gap), &layout));
        assert!(it.pointer_moved(Some(p1), &layout)); // gap -> button 1
        assert!(it.pointer_moved(Some(p0), &layout)); // button 1 -> button 0 directly
        assert_eq!(it.hovered(), Some(0));
        assert!(it.pointer_moved(None, &layout)); // leave
        assert_eq!(it.hovered(), None);
        assert!(!it.pointer_moved(None, &layout)); // repeated leave
        assert!(!it.cancel()); // nothing to cancel
    }

    #[test]
    fn click_requires_press_and_release_on_same_button() {
        let spec = sample_spec();
        let layout = Layout::ideal(&spec, 1.0);
        let b0 = layout.buttons[0].rect;
        let b1 = layout.buttons[1].rect;
        let p0 = (b0.left + 10, b0.top + 10);
        let p1 = (b1.left + 10, b1.top + 10);
        let gap = (b0.right + 2, b0.top + 5);
        let outside = (-10, -10);
        let mut it = Interaction::default();

        // Release without press: no click.
        assert_eq!(it.button_up(p0, &layout), None);
        assert_eq!(it.hovered(), Some(0));

        // Press + release on the same button: click.
        assert!(it.button_down(p0, &layout));
        assert_eq!(it.pressed(), Some(0));
        assert!(it.is_pressed(0));
        assert!(!it.button_down(p0, &layout)); // no change on repeat
        assert_eq!(
            it.button_up((b0.right - 1, b0.bottom - 1), &layout),
            Some(0)
        );
        assert_eq!(it.pressed(), None);
        assert_eq!(it.hovered(), Some(0));

        // Drag from button 0 to button 1: no click, hover follows the release point.
        assert!(it.button_down(p0, &layout));
        assert!(it.pointer_moved(Some(p1), &layout)); // hover moves, press stays
        assert_eq!(it.pressed(), Some(0));
        assert_eq!(it.hovered(), Some(1));
        assert_eq!(it.button_up(p1, &layout), None);
        assert_eq!(it.pressed(), None);
        assert_eq!(it.hovered(), Some(1));

        // Drag off the button: no click.
        assert!(it.button_down(p0, &layout));
        assert!(it.pointer_moved(Some(gap), &layout));
        assert_eq!(it.button_up(gap, &layout), None);
        assert_eq!(it.pressed(), None);

        // Press on empty space, release over a button: no click.
        assert!(!it.button_down(outside, &layout));
        assert_eq!(it.pressed(), None);
        assert_eq!(it.button_up(p0, &layout), None);

        // Cancel clears both hover and press.
        assert!(it.button_down(p1, &layout));
        assert!(it.cancel());
        assert_eq!((it.hovered(), it.pressed()), (None, None));
        assert!(!it.cancel());
    }

    #[test]
    fn progress_and_expiry() {
        assert_eq!(progress_fraction(0, None), None);
        assert_eq!(progress_fraction(500, Some(1000)), Some(0.5));
        assert_eq!(progress_fraction(0, Some(1000)), Some(0.0));
        assert_eq!(progress_fraction(1000, Some(1000)), Some(1.0));
        assert_eq!(progress_fraction(5000, Some(1000)), Some(1.0));
        assert_eq!(progress_fraction(1, Some(0)), Some(1.0));
        assert_eq!(progress_fraction(333, Some(1000)), Some(0.333));

        assert_eq!(remaining_ms(0, None), None);
        assert_eq!(remaining_ms(250, Some(1000)), Some(750));
        assert_eq!(remaining_ms(1000, Some(1000)), Some(0));
        assert_eq!(remaining_ms(1200, Some(1000)), Some(0));
        assert_eq!(remaining_ms(1, Some(0)), Some(0));

        assert!(!is_expired(999, Some(1000)));
        assert!(is_expired(1000, Some(1000)));
        assert!(is_expired(5000, Some(1000)));
        assert!(!is_expired(u64::MAX, None));
    }

    fn work(l: i32, t: i32, r: i32, b: i32) -> Rect {
        Rect::new(l, t, r, b)
    }

    #[test]
    fn placement_primary_monitor_with_taskbar() {
        let w = work(0, 0, 1920, 1040);
        assert_eq!(place(w, (440, 260), 24, Placement::TopRight), (1456, 24));
        assert_eq!(
            place(w, (440, 260), 24, Placement::BottomRight),
            (1456, 756)
        );
        // Margin scales with DPI.
        assert_eq!(place(w, (660, 390), 36, Placement::TopRight), (1224, 36));
    }

    #[test]
    fn placement_handles_negative_origin_monitors() {
        // Secondary monitor to the left of the primary.
        let left = work(-1920, 0, 0, 1040);
        let (x, y) = place(left, (440, 260), 24, Placement::TopRight);
        assert_eq!((x, y), (-464, 24));
        assert!(x >= left.left && x + 440 <= left.right - 24 + 1);
        let (x, y) = place(left, (440, 260), 24, Placement::BottomRight);
        assert_eq!((x, y), (-464, 756));

        // Monitor above the primary (negative top).
        let above = work(0, -1080, 1920, 0);
        assert_eq!(
            place(above, (440, 260), 24, Placement::TopRight),
            (1456, -1056)
        );
        assert_eq!(
            place(above, (440, 260), 24, Placement::BottomRight),
            (1456, -284)
        );
    }

    #[test]
    fn placement_clamps_oversized_cards_into_work_area() {
        let w = work(-800, 100, -400, 500); // 400x400 work area
        // 440 wide card + 2*24 margin does not fit horizontally: left edge wins.
        let (x, y) = place(w, (440, 260), 24, Placement::TopRight);
        assert_eq!((x, y), (-800, 124));
        assert!(x >= w.left);

        // Card taller than the margin box: pinned to the top-left rather than off-screen.
        let (x, y) = place(w, (200, 500), 24, Placement::BottomRight);
        assert_eq!((x, y), (-624, 100));

        // Exact fit (352 + 2*24 == 400) still respects the margin on every side.
        let (x, y) = place(w, (352, 352), 24, Placement::TopRight);
        assert_eq!((x, y), (-776, 124));
        let (x, y) = place(w, (352, 352), 24, Placement::BottomRight);
        assert_eq!((x, y), (-776, 124));
    }

    #[test]
    fn mouse_lparam_roundtrip() {
        for (x, y) in [(0, 0), (1, 2), (439, 259), (32767, 32767), (-1, -1)] {
            let packed = pack_mouse_lparam(x, y);
            assert_eq!(unpack_mouse_lparam(packed), (x, y));
        }
        assert_eq!(unpack_mouse_lparam(0x0010_0020_isize), (32, 16));
    }

    #[test]
    fn default_accent_is_valid_rgb() {
        assert_eq!(DEFAULT_ACCENT.to_colorref(), 0x00F8_B48A);
    }
}
