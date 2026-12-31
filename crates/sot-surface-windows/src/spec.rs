//! Plain data types shared by the pure layout module and the Win32 card.

use std::fmt;

/// Maximum number of buttons a card accepts.
pub const MAX_BUTTONS: usize = 3;

/// Default accent colour for the primary button and the auto-dismiss bar.
pub const DEFAULT_ACCENT: Color = Color::rgb(0x8A, 0xB4, 0xF8);

/// 24-bit sRGB colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Win32 `COLORREF` (`0x00BBGGRR`).
    pub const fn to_colorref(self) -> u32 {
        (self.r as u32) | ((self.g as u32) << 8) | ((self.b as u32) << 16)
    }

    /// Blend `weight_num / weight_den` of `other` into `self` (sRGB, rounded).
    pub fn blend(self, other: Color, weight_num: u32, weight_den: u32) -> Color {
        let den = weight_den.max(1);
        let num = weight_num.min(den);
        let mix = |a: u8, b: u8| -> u8 {
            (((a as u32) * (den - num) + (b as u32) * num + den / 2) / den).min(255) as u8
        };
        Color {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
        }
    }
}

/// One action button on a card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CardButton {
    /// Identifier reported back in [`CardEvent::Button`].
    pub id: String,
    pub label: String,
    /// Primary buttons are painted with the accent colour.
    pub primary: bool,
}

/// Content of a no-activate nudge card.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardSpec {
    pub title: String,
    pub body: String,
    /// Up to [`MAX_BUTTONS`] buttons, laid out in order.
    pub buttons: Vec<CardButton>,
    /// When set, the card closes itself after this many milliseconds and
    /// reports [`CardEvent::TimedOut`]. `Some(0)` behaves as an immediate timeout.
    pub auto_dismiss_ms: Option<u32>,
    /// Accent colour for the primary button and progress bar.
    pub accent: Option<Color>,
}

impl CardSpec {
    /// Check the spec against surface limits before showing it.
    pub fn validate(&self) -> Result<(), SurfaceError> {
        if self.buttons.len() > MAX_BUTTONS {
            return Err(SurfaceError::TooManyButtons(self.buttons.len()));
        }
        Ok(())
    }
}

/// Lifecycle event of a card. Exactly one terminal event is reported per card
/// (unless the card is force-destroyed by the system without a window message).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardEvent {
    /// A button was clicked; carries the button `id`.
    Button(String),
    /// The card was closed externally (for example [`crate::CardHandle::close`]).
    Dismissed,
    /// The auto-dismiss timer elapsed.
    TimedOut,
}

/// Screen corner the card is anchored to inside the foreground monitor's work area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    /// Top-right corner, inset by the DPI-scaled margin.
    #[default]
    TopRight,
    /// Bottom-right corner, inset by the DPI-scaled margin (used for check-ins).
    BottomRight,
}

/// Errors returned when a card cannot be shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceError {
    /// [`CardSpec`] carried more than [`MAX_BUTTONS`] buttons.
    TooManyButtons(usize),
    /// A Win32 call failed; `call` names it and `code` is the Win32 error code.
    Win32 { call: &'static str, code: u32 },
    /// The dedicated GUI thread could not be spawned.
    ThreadSpawn(String),
    /// The GUI thread ended before the card window existed.
    ThreadExited,
}

impl fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SurfaceError::TooManyButtons(n) => {
                write!(f, "card has {n} buttons; at most {MAX_BUTTONS} are allowed")
            }
            SurfaceError::Win32 { call, code } => {
                write!(f, "{call} failed with Win32 error {code}")
            }
            SurfaceError::ThreadSpawn(msg) => write!(f, "could not spawn card GUI thread: {msg}"),
            SurfaceError::ThreadExited => {
                write!(f, "card GUI thread exited before the window was created")
            }
        }
    }
}

impl std::error::Error for SurfaceError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colorref_uses_bbggrr_order() {
        assert_eq!(Color::rgb(0x11, 0x22, 0x33).to_colorref(), 0x0033_2211);
        assert_eq!(Color::rgb(0xFF, 0x00, 0x80).to_colorref(), 0x0080_00FF);
    }

    #[test]
    fn blend_hits_both_ends_and_rounds() {
        let a = Color::rgb(0, 100, 200);
        let b = Color::rgb(255, 255, 255);
        assert_eq!(a.blend(b, 0, 100), a);
        assert_eq!(a.blend(b, 100, 100), b);
        assert_eq!(a.blend(b, 50, 100), Color::rgb(128, 178, 228));
        // Clamps out-of-range weights and survives a zero denominator.
        assert_eq!(a.blend(b, 200, 100), b);
        assert_eq!(a.blend(b, 1, 0), b);
    }

    #[test]
    fn validate_enforces_button_cap() {
        let button = |i: usize| CardButton {
            id: format!("b{i}"),
            label: format!("Button {i}"),
            primary: i == 0,
        };
        let mut spec = CardSpec {
            buttons: (0..MAX_BUTTONS).map(button).collect(),
            ..CardSpec::default()
        };
        assert_eq!(spec.validate(), Ok(()));
        spec.buttons.push(button(MAX_BUTTONS));
        assert_eq!(spec.validate(), Err(SurfaceError::TooManyButtons(4)));
        assert!(
            spec.validate()
                .unwrap_err()
                .to_string()
                .contains("4 buttons")
        );
    }
}
