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
/// Offset of the single image inside the `.ico` container (6 + 16 header bytes).
pub const ICON_IMAGE_OFFSET: usize = 22;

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

/// One pixel of the tray glyph as premultiplied BGRA.
///
/// The glyph is a dark disc with a white ring and center dot (a quiet target /
/// eye mark): visible on both dark and light taskbars.
fn glyph_pixel(x: usize, y: usize, size: f64) -> [u8; 4] {
    let nx = (x as f64 + 0.5) / size * 2.0 - 1.0;
    let ny = (y as f64 + 0.5) / size * 2.0 - 1.0;
    let dist = (nx * nx + ny * ny).sqrt();
    let pixel = 2.0 / size;
    let coverage = |edge_distance: f64| (0.5 + edge_distance / pixel).clamp(0.0, 1.0);

    let disc = coverage(0.94 - dist);
    let ring = coverage(0.68 - dist) * coverage(dist - 0.50);
    let dot = coverage(0.16 - dist);
    let white = ring.max(dot);

    let dark_weight = disc * (1.0 - white);
    let alpha = white + dark_weight;
    let red = 20.0 * dark_weight + 255.0 * white;
    let green = 22.0 * dark_weight + 255.0 * white;
    let blue = 28.0 * dark_weight + 255.0 * white;
    [
        blue.round().clamp(0.0, 255.0) as u8,
        green.round().clamp(0.0, 255.0) as u8,
        red.round().clamp(0.0, 255.0) as u8,
        (alpha * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Builds a single-image `.ico` (32 bpp BGRA + AND mask, no PNG compression)
/// that `CreateIconFromResourceEx` accepts.
pub fn build_icon_ico(size: u32) -> Vec<u8> {
    let size = size.clamp(8, 255);
    let side = size as usize;
    let xor_bytes = side * side * 4;
    let mask_stride = side.div_ceil(32) * 4;
    let and_bytes = mask_stride * side;
    let image_bytes = 40 + xor_bytes + and_bytes;

    let mut ico = Vec::with_capacity(22 + image_bytes);
    // ICONDIR: reserved, type 1 (icon), one image.
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    // ICONDIRENTRY.
    ico.push(size as u8);
    ico.push(size as u8);
    ico.push(0);
    ico.push(0);
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(image_bytes as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    // BITMAPINFOHEADER: height is doubled to cover XOR + AND masks.
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(size as i32).to_le_bytes());
    ico.extend_from_slice(&((size as i32) * 2).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    ico.extend_from_slice(&((xor_bytes + and_bytes) as u32).to_le_bytes());
    ico.extend_from_slice(&[0u8; 16]);

    // XOR bitmap, bottom-up rows.
    for y in (0..side).rev() {
        for x in 0..side {
            ico.extend_from_slice(&glyph_pixel(x, y, size as f64));
        }
    }
    // AND mask: zeroed. The 32 bpp alpha channel defines transparency.
    ico.resize(ico.len() + and_bytes, 0);
    ico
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
        let ico = build_icon_ico(size);
        // SAFETY: `&ico[ICON_IMAGE_OFFSET..]` is one RT_ICON image (BITMAPINFOHEADER
        // + XOR bitmap + AND mask) as CreateIconFromResourceEx expects; version
        // 0x00030000 (3.0) + 32 bpp selects alpha-blended icon semantics.
        let icon = unsafe {
            CreateIconFromResourceEx(
                &ico[ICON_IMAGE_OFFSET..],
                true,
                0x0003_0000,
                size as i32,
                size as i32,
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
    fn ico_container_layout_is_consistent() {
        for size in [16u32, 20, 24, 32] {
            let ico = build_icon_ico(size);
            let side = size as usize;
            let xor_bytes = side * side * 4;
            let mask_stride = side.div_ceil(32) * 4;
            let image_bytes = 40 + xor_bytes + mask_stride * side;
            assert_eq!(ico.len(), 22 + image_bytes, "size {size}");

            assert_eq!(&ico[0..6], &[0, 0, 1, 0, 1, 0], "ICONDIR");
            assert_eq!(ico[6], size as u8);
            assert_eq!(ico[7], size as u8);
            assert_eq!(u16::from_le_bytes([ico[10], ico[11]]), 1);
            assert_eq!(u16::from_le_bytes([ico[12], ico[13]]), 32);
            assert_eq!(
                u32::from_le_bytes([ico[14], ico[15], ico[16], ico[17]]),
                image_bytes as u32
            );
            assert_eq!(u32::from_le_bytes([ico[18], ico[19], ico[20], ico[21]]), 22);

            let header = &ico[22..62];
            assert_eq!(u32::from_le_bytes(header[0..4].try_into().unwrap()), 40);
            assert_eq!(u32::from_le_bytes(header[4..8].try_into().unwrap()), size);
            assert_eq!(
                u32::from_le_bytes(header[8..12].try_into().unwrap()),
                size * 2
            );
            assert_eq!(u16::from_le_bytes(header[12..14].try_into().unwrap()), 1);
            assert_eq!(u16::from_le_bytes(header[14..16].try_into().unwrap()), 32);
            assert_eq!(u32::from_le_bytes(header[16..20].try_into().unwrap()), 0);
            assert_eq!(
                u32::from_le_bytes(header[20..24].try_into().unwrap()),
                (xor_bytes + mask_stride * side) as u32
            );
        }
    }

    #[test]
    fn icon_glyph_has_transparent_center_dot_corners_and_ring() {
        let ico = build_icon_ico(32);
        let pixels = &ico[62..];
        let pixel = |x: usize, y: usize| -> [u8; 4] {
            // XOR rows are stored bottom-up.
            let row = 31 - y;
            let offset = (row * 32 + x) * 4;
            [
                pixels[offset],
                pixels[offset + 1],
                pixels[offset + 2],
                pixels[offset + 3],
            ]
        };
        // Corners are fully transparent.
        assert_eq!(pixel(0, 0)[3], 0);
        assert_eq!(pixel(31, 31)[3], 0);
        // Center dot is opaque white.
        let center = pixel(16, 16);
        assert_eq!(center, [255, 255, 255, 255]);
        // A point on the white ring (radius ~0.59 of half-size => ~9.4 px from center).
        let ring = pixel(25, 16);
        assert_eq!(ring, [255, 255, 255, 255]);
        // A point inside the dark disc between center and ring (~5 px from center) is dark & opaque.
        let dark = pixel(21, 16);
        assert_eq!(dark[3], 255);
        assert!(dark[0] < 60 && dark[1] < 60 && dark[2] < 60, "{dark:?}");
    }

    #[test]
    fn icon_resource_is_accepted_by_windows() {
        let size = 32u32;
        let ico = build_icon_ico(size);
        // SAFETY: the bytes after the ICO container are one RT_ICON image; the
        // returned HICON is destroyed.
        let result = unsafe {
            CreateIconFromResourceEx(
                &ico[ICON_IMAGE_OFFSET..],
                true,
                0x0003_0000,
                size as i32,
                size as i32,
                LR_DEFAULTCOLOR,
            )
        };
        match &result {
            Ok(icon) => {
                // SAFETY: `icon` was returned by CreateIconFromResourceEx and is destroyed once.
                let _ = unsafe { DestroyIcon(*icon) };
            }
            Err(err) => panic!("CreateIconFromResourceEx failed: {err} ({err:?})"),
        }
    }

    #[test]
    fn ico_size_is_clamped_to_sane_bounds() {
        let tiny = build_icon_ico(1);
        assert_eq!(tiny[6], 8);
        assert_eq!(tiny[7], 8);
        let huge = build_icon_ico(1024);
        assert_eq!(huge[6], 255);
        assert_eq!(huge[7], 255);
    }
}
