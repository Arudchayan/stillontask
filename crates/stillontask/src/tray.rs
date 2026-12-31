//! Minimal Win32 tray icon: direct `Shell_NotifyIconW`, code-generated icon,
//! classic (non-version-4) callback message, and a small right-click menu.
//! No `tray-icon`/`muda`/winit dependencies are linked.

use core::mem::size_of;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFY_ICON_DATA_FLAGS,
    NOTIFY_ICON_MESSAGE, NOTIFYICONDATAW, Shell_NotifyIconW,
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
/// `NOTIFYICONDATAW::szTip` holds 128 UTF-16 units including the terminator.
const TIP_MAX_UNITS: usize = 127;
/// Offset of the single image inside the `.ico` container (6 + 16 header bytes).
pub const ICON_IMAGE_OFFSET: usize = 22;

/// Tooltip for the tray icon: `StillOnTask — <exe>` or the paused variant.
/// Always fits `NOTIFYICONDATAW::szTip`.
pub fn tooltip_text(paused: bool, exe: Option<&str>) -> String {
    let app = exe.filter(|name| !name.is_empty()).unwrap_or("unknown");
    let raw = if paused {
        format!("StillOnTask — Paused ({app})")
    } else {
        format!("StillOnTask — {app}")
    };
    clamp_tip(raw)
}

fn clamp_tip(text: String) -> String {
    if text.encode_utf16().count() <= TIP_MAX_UNITS {
        return text;
    }
    let mut out = String::new();
    let mut units = 0;
    for ch in text.chars() {
        let width = ch.len_utf16();
        if units + width > TIP_MAX_UNITS {
            break;
        }
        out.push(ch);
        units += width;
    }
    out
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

    /// Shows the right-click menu at the cursor and returns the chosen
    /// [`MENU_PAUSE`]/[`MENU_EXIT`] id, or 0 when dismissed.
    pub fn show_menu(&self, paused: bool) -> u32 {
        // SAFETY: CreatePopupMenu takes no pointers; the handle is destroyed below.
        let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
            return 0;
        };
        let pause_label = if paused { w!("Resume") } else { w!("Pause 1h") };
        let mut command = 0u32;
        // SAFETY: `menu` is a live HMENU; labels are static NUL-terminated wide
        // strings; TrackPopupMenu runs the modal menu loop on this UI thread.
        unsafe {
            let _ = AppendMenuW(menu, MF_STRING, MENU_PAUSE as usize, pause_label);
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
            tooltip_text(false, Some("chrome.exe")),
            "StillOnTask — chrome.exe"
        );
        assert_eq!(
            tooltip_text(true, Some("chrome.exe")),
            "StillOnTask — Paused (chrome.exe)"
        );
        assert_eq!(tooltip_text(false, None), "StillOnTask — unknown");
        assert_eq!(tooltip_text(false, Some("")), "StillOnTask — unknown");
        assert_eq!(tooltip_text(true, None), "StillOnTask — Paused (unknown)");
    }

    #[test]
    fn tooltip_is_clamped_to_the_notify_icon_buffer() {
        let long = "x".repeat(500);
        let tip = tooltip_text(false, Some(&long));
        assert_eq!(tip.encode_utf16().count(), TIP_MAX_UNITS);
        assert!(tip.starts_with("StillOnTask — xxx"));
        // Multi-unit characters are never split.
        let emoji = "😀".repeat(200);
        let tip = tooltip_text(false, Some(&emoji));
        assert!(tip.encode_utf16().count() <= TIP_MAX_UNITS);
        assert!(tip.encode_utf16().count() >= TIP_MAX_UNITS - 1);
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
