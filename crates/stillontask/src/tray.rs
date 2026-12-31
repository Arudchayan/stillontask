//! Minimal Win32 tray icon: direct `Shell_NotifyIconW`, code-generated icon,
//! classic (non-version-4) callback message, and a small right-click menu.
//! No `tray-icon`/`muda`/winit dependencies are linked.

use core::mem::size_of;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_NOSOUND, NIIF_RESPECT_QUIET_TIME, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_DATA_FLAGS, NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW,
    Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos,
    GetSystemMetrics, HICON, LR_DEFAULTCOLOR, MF_SEPARATOR, MF_STRING, PostMessageW, SM_CXSMICON,
    SetForegroundWindow, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
};
use windows::core::{PCWSTR, w};

/// Icon id inside our window (only one icon).
pub const TRAY_ICON_ID: u32 = 1;
/// Tray menu command: toggle the 1 hour pause.
pub const MENU_PAUSE: u32 = 1;
/// Tray menu command: exit the process.
pub const MENU_EXIT: u32 = 2;
/// Tray menu command: show a preview nudge card.
pub const MENU_NUDGE_NOW: u32 = 3;
/// Tray menu command: silence nudges until the next logical day.
pub const MENU_STOP_TODAY: u32 = 4;
/// Tray menu command: re-read `config.toml`.
pub const MENU_RELOAD_CONFIG: u32 = 5;
/// Tray menu command: open the config folder in Explorer.
pub const MENU_OPEN_CONFIG: u32 = 6;
/// Tray menu command: toggle the per-user auto-start entry.
pub const MENU_AUTOSTART: u32 = 7;
/// Tray menu command: open the Today window.
pub const MENU_TODAY: u32 = 8;
/// Tray menu command: export plaintext usage data as JSON.
pub const MENU_EXPORT_DATA: u32 = 9;
/// Tray menu command: delete all usage history and encryption keys.
pub const MENU_DELETE_DATA: u32 = 10;
/// Tray menu command: open the Settings window.
pub const MENU_SETTINGS: u32 = 11;
/// `NOTIFYICONDATAW::szTip` holds 128 UTF-16 units including the terminator.
const TIP_MAX_UNITS: usize = 127;
/// `NOTIFYICONDATAW::szInfoTitle` holds 64 UTF-16 units including the terminator.
const BALLOON_TITLE_MAX_UNITS: usize = 63;
/// `NOTIFYICONDATAW::szInfo` holds 256 UTF-16 units including the terminator.
const BALLOON_TEXT_MAX_UNITS: usize = 255;
/// The Blood-rendered StillOnTask mark as a multi-resolution `.ico`
/// (16–256 px, 32 bpp with alpha). The same file is embedded as the exe icon.
pub const LOGO_ICO: &[u8] = include_bytes!("../../../assets/logo/stillon-task.ico");

fn le16(bytes: &[u8], offset: usize) -> Option<u16> {
    let s = bytes.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([s[0], s[1]]))
}

fn le32(bytes: &[u8], offset: usize) -> Option<u32> {
    let s = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Picks the `.ico` entry closest to `target` pixels and returns its dimension
/// plus the raw RT_ICON image bytes accepted by `CreateIconFromResourceEx`.
///
/// Prefers the smallest entry at or above `target` (crisp down-scaling), then
/// the largest below it. Malformed containers or entries return `None`.
pub fn ico_image_for_size(ico: &[u8], target: u32) -> Option<(u32, &[u8])> {
    if le16(ico, 0)? != 0 || le16(ico, 2)? != 1 {
        return None;
    }
    let count = le16(ico, 4)? as usize;
    if count == 0 {
        return None;
    }
    let directory_end = 6usize.checked_add(count.checked_mul(16)?)?;
    if ico.len() < directory_end {
        return None;
    }
    let mut smallest_ge: Option<(u32, &[u8])> = None;
    let mut largest_le: Option<(u32, &[u8])> = None;
    for index in 0..count {
        let entry = 6 + index * 16;
        let width = u32::from(ico[entry]);
        let height = u32::from(ico[entry + 1]);
        let dim = if width == 0 { 256 } else { width };
        let hdim = if height == 0 { 256 } else { height };
        if dim != hdim {
            continue;
        }
        let size = le32(ico, entry + 8)? as usize;
        let offset = le32(ico, entry + 12)? as usize;
        let end = offset.checked_add(size)?;
        if size == 0 || end > ico.len() {
            continue;
        }
        let image = &ico[offset..end];
        if dim >= target && smallest_ge.is_none_or(|(best, _)| dim < best) {
            smallest_ge = Some((dim, image));
        }
        if dim <= target && largest_le.is_none_or(|(best, _)| dim > best) {
            largest_le = Some((dim, image));
        }
    }
    smallest_ge.or(largest_le)
}

/// Tooltip for the tray icon: `StillOnTask — <exe> · <site>` while a browser
/// with a fresh, focused companion observation is in front; the paused variant
/// drops the site. Always fits `NOTIFYICONDATAW::szTip`; never carries URLs or
/// titles.
pub fn tooltip_text(paused: bool, exe: Option<&str>, site: Option<&str>) -> String {
    let app = exe.filter(|name| !name.is_empty()).unwrap_or("unknown");
    let raw = if paused {
        format!("StillOnTask — Paused ({app})")
    } else {
        match site.filter(|site| !site.is_empty()) {
            Some(site) => format!("StillOnTask — {app} · {site}"),
            None => format!("StillOnTask — {app}"),
        }
    };
    clamp_tip(raw)
}

/// At most `max_units` UTF-16 code units of `text`, never splitting a surrogate pair.
fn wide_units(text: &str, max_units: usize) -> Vec<u16> {
    let mut out = Vec::new();
    for ch in text.chars() {
        let width = ch.len_utf16();
        if out.len() + width > max_units {
            break;
        }
        let mut buf = [0u16; 2];
        out.extend_from_slice(ch.encode_utf16(&mut buf));
    }
    out
}

fn clamp_tip(text: String) -> String {
    if text.encode_utf16().count() <= TIP_MAX_UNITS {
        return text;
    }
    String::from_utf16_lossy(&wide_units(&text, TIP_MAX_UNITS))
}

fn system_icon_size() -> u32 {
    // SAFETY: GetSystemMetrics is a pure query for SM_CXSMICON.
    let size = unsafe { GetSystemMetrics(SM_CXSMICON) };
    if size <= 0 {
        16
    } else {
        size.clamp(16, 64) as u32
    }
}

/// Tray icon bound to `hwnd`. `Drop` removes the icon and destroys `HICON`.
pub struct TrayIcon {
    hwnd: HWND,
    icon: HICON,
    added: bool,
    last_tip: String,
}

impl TrayIcon {
    /// Creates the icon resource and binds it to `hwnd`. The icon is not added
    /// to the taskbar until [`TrayIcon::apply_tip`] is called. Returns `None`
    /// only if the icon resource itself cannot be created.
    pub fn new(hwnd: HWND) -> Option<Self> {
        let size = system_icon_size();
        let (dim, image) = ico_image_for_size(LOGO_ICO, size)?;
        // SAFETY: `image` is one RT_ICON image (DIB or PNG for 256 px) from the
        // embedded .ico at the exact dimensions `dim`; CreateIconFromResourceEx
        // copies it and returns an owned HICON; version 0x00030000 (3.0) + 32 bpp
        // selects alpha-blended icon semantics.
        let icon = unsafe {
            CreateIconFromResourceEx(
                image,
                true,
                0x0003_0000,
                dim as i32,
                dim as i32,
                LR_DEFAULTCOLOR,
            )
        }
        .ok()?;
        Some(Self {
            hwnd,
            icon,
            added: false,
            last_tip: String::new(),
        })
    }

    fn notify(
        &self,
        message: NOTIFY_ICON_MESSAGE,
        flags: NOTIFY_ICON_DATA_FLAGS,
        tip: &str,
    ) -> bool {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_ICON_ID,
            uFlags: flags,
            uCallbackMessage: crate::WM_APP_TRAY,
            hIcon: self.icon,
            ..Default::default()
        };
        if flags.contains(NIF_TIP) {
            let units: Vec<u16> = tip.encode_utf16().take(TIP_MAX_UNITS).collect();
            data.szTip[..units.len()].copy_from_slice(&units);
        }
        // SAFETY: `data` is a fully initialised NOTIFYICONDATAW with cbSize set;
        // `hwnd` is our live hidden window and `hIcon` our live icon.
        unsafe { Shell_NotifyIconW(message, &data) }.as_bool()
    }

    fn record_tip(&mut self, tip: &str) -> bool {
        self.added = true;
        self.last_tip.clear();
        self.last_tip.push_str(tip);
        true
    }

    /// Adds the icon to the taskbar (or re-adds it after an Explorer restart).
    pub fn readd(&mut self, tip: &str) -> bool {
        let ok = self.notify(NIM_ADD, NIF_MESSAGE | NIF_ICON | NIF_TIP, tip);
        if ok { self.record_tip(tip) } else { false }
    }

    /// Shows `tip`, adding the icon if needed or modifying it only when the
    /// text changed. Returns whether the icon is currently on the taskbar.
    pub fn apply_tip(&mut self, tip: &str) -> bool {
        if self.added {
            if self.last_tip == tip {
                return true;
            }
            if self.notify(NIM_MODIFY, NIF_TIP, tip) {
                return self.record_tip(tip);
            }
            // Explorer likely restarted: fall back to NIM_ADD on the next attempt.
            self.added = false;
            false
        } else {
            self.readd(tip)
        }
    }

    pub fn is_added(&self) -> bool {
        self.added
    }

    /// Shows a tray balloon notification (no sound, respects quiet time).
    /// Best effort: returns false when the shell rejects the notification.
    pub fn show_balloon(&mut self, title: &str, text: &str) -> bool {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: TRAY_ICON_ID,
            uFlags: NIF_INFO,
            dwInfoFlags: NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME,
            ..Default::default()
        };
        let title_units = wide_units(title, BALLOON_TITLE_MAX_UNITS);
        data.szInfoTitle[..title_units.len()].copy_from_slice(&title_units);
        let text_units = wide_units(text, BALLOON_TEXT_MAX_UNITS);
        data.szInfo[..text_units.len()].copy_from_slice(&text_units);
        // SAFETY: `data` is fully initialised with cbSize set; `hwnd` is our
        // live hidden window and the icon was added with the same hWnd/uID.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool()
    }

    /// Shows the right-click menu at the cursor and returns the chosen
    /// `MENU_*` id, or 0 when dismissed. `autostart_enabled` selects the label
    /// of the auto-start toggle.
    pub fn show_menu(&self, paused: bool, autostart_enabled: bool) -> u32 {
        // SAFETY: CreatePopupMenu takes no pointers; the handle is destroyed below.
        let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
            return 0;
        };
        let pause_label = if paused { w!("Resume") } else { w!("Pause 1h") };
        let autostart_label = if autostart_enabled {
            w!("Disable auto-start")
        } else {
            w!("Enable auto-start")
        };
        let mut command = 0u32;
        // SAFETY: `menu` is a live HMENU; labels are static NUL-terminated wide
        // strings; TrackPopupMenu runs the modal menu loop on this UI thread.
        unsafe {
            let _ = AppendMenuW(menu, MF_STRING, MENU_TODAY as usize, w!("Open Today"));
            let _ = AppendMenuW(menu, MF_STRING, MENU_SETTINGS as usize, w!("Settings…"));
            let _ = AppendMenuW(menu, MF_STRING, MENU_PAUSE as usize, pause_label);
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, MENU_NUDGE_NOW as usize, w!("Nudge me now"));
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_STOP_TODAY as usize,
                w!("Stop for today"),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_RELOAD_CONFIG as usize,
                w!("Reload config"),
            );
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_OPEN_CONFIG as usize,
                w!("Open config folder"),
            );
            let _ = AppendMenuW(menu, MF_STRING, MENU_AUTOSTART as usize, autostart_label);
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_EXPORT_DATA as usize,
                w!("Export data…"),
            );
            let _ = AppendMenuW(
                menu,
                MF_STRING,
                MENU_DELETE_DATA as usize,
                w!("Delete all data…"),
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT as usize, w!("Exit"));
            // Required so the menu dismisses when clicking elsewhere.
            let _ = SetForegroundWindow(self.hwnd);
            let mut point = POINT::default();
            if GetCursorPos(&mut point).is_ok() {
                let result = TrackPopupMenu(
                    menu,
                    TPM_RIGHTBUTTON | TPM_RETURNCMD | TPM_NONOTIFY,
                    point.x,
                    point.y,
                    Some(0),
                    self.hwnd,
                    None,
                );
                // With TPM_RETURNCMD the return payload is the selected item id.
                command = result.0 as u32;
            }
            let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        }
        // SAFETY: `menu` was created by CreatePopupMenu and is destroyed once.
        let _ = unsafe { DestroyMenu(menu) };
        command
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if self.added {
            // SAFETY: only cbSize/hWnd/uID matter for NIM_DELETE; all are set.
            let _ = self.notify(NIM_DELETE, NOTIFY_ICON_DATA_FLAGS(0), "");
        }
        // SAFETY: `self.icon` came from CreateIconFromResourceEx and is destroyed once.
        let _ = unsafe { DestroyIcon(self.icon) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_formats_running_and_paused_states() {
        assert_eq!(
            tooltip_text(false, Some("chrome.exe"), None),
            "StillOnTask — chrome.exe"
        );
        assert_eq!(
            tooltip_text(true, Some("chrome.exe"), None),
            "StillOnTask — Paused (chrome.exe)"
        );
        assert_eq!(tooltip_text(false, None, None), "StillOnTask — unknown");
        assert_eq!(tooltip_text(false, Some(""), None), "StillOnTask — unknown");
        assert_eq!(
            tooltip_text(true, None, None),
            "StillOnTask — Paused (unknown)"
        );
    }

    #[test]
    fn tooltip_includes_the_site_only_while_running() {
        assert_eq!(
            tooltip_text(false, Some("chrome.exe"), Some("x.com")),
            "StillOnTask — chrome.exe · x.com"
        );
        assert_eq!(
            tooltip_text(false, Some("chrome.exe"), Some("")),
            "StillOnTask — chrome.exe"
        );
        assert_eq!(
            tooltip_text(true, Some("chrome.exe"), Some("x.com")),
            "StillOnTask — Paused (chrome.exe)"
        );
        // A long domain still fits the 127-unit tooltip buffer.
        let domain = format!("{}.example", "a".repeat(250));
        let tip = tooltip_text(false, Some("chrome.exe"), Some(&domain));
        assert!(tip.encode_utf16().count() <= TIP_MAX_UNITS);
        assert!(tip.starts_with("StillOnTask — chrome.exe · "));
    }

    #[test]
    fn tooltip_is_clamped_to_the_notify_icon_buffer() {
        let long = "x".repeat(500);
        let tip = tooltip_text(false, Some(&long), None);
        assert_eq!(tip.encode_utf16().count(), TIP_MAX_UNITS);
        assert!(tip.starts_with("StillOnTask — xxx"));
        // Multi-unit characters are never split.
        let emoji = "😀".repeat(200);
        let tip = tooltip_text(false, Some(&emoji), None);
        assert!(tip.encode_utf16().count() <= TIP_MAX_UNITS);
        assert!(tip.encode_utf16().count() >= TIP_MAX_UNITS - 1);
        // Same guarantee for balloon fields.
        let title = wide_units(&"😀".repeat(100), BALLOON_TITLE_MAX_UNITS);
        assert!(title.len() <= BALLOON_TITLE_MAX_UNITS);
        assert_eq!(title.len() % 2, 0);
        let body = wide_units(&"y".repeat(500), BALLOON_TEXT_MAX_UNITS);
        assert_eq!(body.len(), BALLOON_TEXT_MAX_UNITS);
    }

    #[test]
    fn embedded_logo_ico_has_expected_sizes_and_picks_nearest() {
        assert_eq!(le16(LOGO_ICO, 0), Some(0));
        assert_eq!(le16(LOGO_ICO, 2), Some(1));
        let count = le16(LOGO_ICO, 4).expect("count") as usize;
        let mut dims: Vec<u32> = (0..count)
            .map(|i| {
                let w = LOGO_ICO[6 + i * 16];
                if w == 0 { 256 } else { u32::from(w) }
            })
            .collect();
        dims.sort_unstable();
        for expected in [16u32, 20, 24, 32, 40, 48, 64, 128, 256] {
            assert!(
                dims.contains(&expected),
                "missing {expected}px, have {dims:?}"
            );
        }
        // Exact matches win, above-target picks the smallest larger entry, and
        // oversized requests fall back to the largest available entry.
        assert_eq!(ico_image_for_size(LOGO_ICO, 16).map(|(d, _)| d), Some(16));
        assert_eq!(ico_image_for_size(LOGO_ICO, 32).map(|(d, _)| d), Some(32));
        assert_eq!(ico_image_for_size(LOGO_ICO, 45).map(|(d, _)| d), Some(48));
        assert_eq!(ico_image_for_size(LOGO_ICO, 100).map(|(d, _)| d), Some(128));
        assert_eq!(ico_image_for_size(LOGO_ICO, 300).map(|(d, _)| d), Some(256));
        let (_, image) = ico_image_for_size(LOGO_ICO, 32).expect("32px image");
        assert!(image.len() > 40);
    }

    #[test]
    fn ico_parser_rejects_malformed_containers_without_panicking() {
        assert_eq!(ico_image_for_size(&[], 16), None);
        assert_eq!(ico_image_for_size(&[0, 0, 1, 0, 1, 0], 16), None);
        // Wrong type (cursor, not icon).
        let mut cursor = LOGO_ICO.to_vec();
        cursor[2] = 2;
        assert_eq!(ico_image_for_size(&cursor, 16), None);
        // Truncated directory.
        assert_eq!(ico_image_for_size(&LOGO_ICO[..20], 16), None);
        // Entry pointing past the end is skipped; an all-bad directory yields None.
        let mut bad = LOGO_ICO.to_vec();
        for i in 0..le16(&bad, 4).unwrap_or(0) as usize {
            let entry = 6 + i * 16;
            let huge = u32::MAX - 4;
            bad[entry + 8..entry + 12].copy_from_slice(&huge.to_le_bytes());
        }
        assert_eq!(ico_image_for_size(&bad, 16), None);
    }

    #[test]
    fn icon_resource_is_accepted_by_windows() {
        for size in [16u32, 24, 32, 48] {
            let (dim, image) = ico_image_for_size(LOGO_ICO, size).expect("embedded icon entry");
            // SAFETY: `image` is one RT_ICON image from the embedded .ico; the
            // returned HICON is destroyed once below.
            let result = unsafe {
                CreateIconFromResourceEx(
                    image,
                    true,
                    0x0003_0000,
                    dim as i32,
                    dim as i32,
                    LR_DEFAULTCOLOR,
                )
            };
            match result {
                Ok(icon) => {
                    // SAFETY: `icon` came from CreateIconFromResourceEx and is destroyed once.
                    let _ = unsafe { DestroyIcon(icon) };
                }
                Err(err) => panic!("CreateIconFromResourceEx failed for {dim}px: {err}"),
            }
        }
    }
}
