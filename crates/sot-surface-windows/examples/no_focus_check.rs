//! Automated no-focus verification for the no-activate card.
//!
//! Run with `cargo run -p sot-surface-windows --example no_focus_check`.
//! Exit code 0 means every check passed, 1 means at least one failed.
//!
//! Scenarios:
//! 1. Click path: show a card, verify styles and `WM_MOUSEACTIVATE`, click the
//!    primary button through posted `WM_MOUSEMOVE` / `WM_LBUTTONDOWN` /
//!    `WM_LBUTTONUP`, verify the event and the unchanged foreground window.
//! 2. Auto-dismiss path: timed card closes itself with `TimedOut`.
//! 3. External close path: `CardHandle::close()` reports `Dismissed`.
//! 4. Zero-button notice bar: compact layout, layered alpha, click does not
//!    activate or emit a button event, and the timer reports `TimedOut`.
//!
//! The foreground window is sampled with `GetForegroundWindow()` before, during
//! and after each step and must never change. Clicks are injected with
//! `PostMessageW` to the card's own window, so this checks the card's message
//! handling (including `MA_NOACTIVATE`) rather than physical mouse input. In a
//! non-interactive session the foreground window can be null; the check still
//! requires that it never changes and reports that fact.

use std::ffi::c_void;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sot_surface_windows::{
    CardButton, CardEvent, CardHandle, CardSpec, enable_per_monitor_dpi, pack_mouse_lparam,
};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GetForegroundWindow, GetLayeredWindowAttributes, GetWindowLongPtrW, HTCLIENT,
    IsWindow, IsWindowVisible, LAYERED_WINDOW_ATTRIBUTES_FLAGS, LWA_ALPHA, MA_NOACTIVATE,
    PostMessageW, SendMessageW, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE,
    WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
};

#[derive(Default)]
struct Checks {
    passed: usize,
    failed: usize,
}

impl Checks {
    fn check(&mut self, name: &str, ok: bool, detail: String) {
        if ok {
            self.passed += 1;
            println!("  PASS  {name} ({detail})");
        } else {
            self.failed += 1;
            println!("  FAIL  {name} ({detail})");
        }
    }
}

fn foreground() -> isize {
    // SAFETY: no arguments; returns the current foreground window or null.
    unsafe { GetForegroundWindow().0 as isize }
}

fn hwnd(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

/// Returns the window alpha when `LWA_ALPHA` is in effect, else `None`.
fn layered_alpha(target: HWND) -> Option<u8> {
    let mut alpha = 0_u8;
    let mut flags = LAYERED_WINDOW_ATTRIBUTES_FLAGS(0);
    // SAFETY: valid out-pointers for an existing window; failures return None.
    let ok =
        unsafe { GetLayeredWindowAttributes(target, None, Some(&mut alpha), Some(&mut flags)) };
    (ok.is_ok() && flags.0 & LWA_ALPHA.0 != 0).then_some(alpha)
}

fn post_mouse(target: HWND, msg: u32, x: i32, y: i32) {
    // SAFETY: posts a message to an existing window; failure is reported by the
    // following wait timing out.
    unsafe {
        let _ = PostMessageW(
            Some(target),
            msg,
            WPARAM(0),
            LPARAM(pack_mouse_lparam(x, y)),
        );
    }
}

fn button_center(card: &CardHandle, spec: &CardSpec, id: &str) -> Option<(i32, i32)> {
    let layout = card.layout();
    layout.buttons.iter().find_map(|b| {
        let spec_button = spec.buttons.get(b.index)?;
        (spec_button.id == id).then(|| {
            (
                b.rect.left + b.rect.width() / 2,
                b.rect.top + b.rect.height() / 2,
            )
        })
    })
}

fn sample_spec(auto_dismiss_ms: Option<u32>) -> CardSpec {
    CardSpec {
        title: "Time check".to_string(),
        body: "You have been on x.com for 20 minutes today.".to_string(),
        buttons: vec![
            CardButton {
                id: "snooze_5m".to_string(),
                label: "5 more minutes".to_string(),
                primary: false,
            },
            CardButton {
                id: "back_to_it".to_string(),
                label: "Back to it".to_string(),
                primary: true,
            },
        ],
        auto_dismiss_ms,
        accent: None,
    }
}

fn scenario_click(checks: &mut Checks, fg: isize) {
    println!("\n[1] click path");
    let spec = sample_spec(None);
    let callback_events: Arc<Mutex<Vec<CardEvent>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&callback_events);
    let card = match CardHandle::show(spec.clone(), move |event| {
        let mut guard = match sink.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        guard.push(event);
    }) {
        Ok(c) => c,
        Err(err) => {
            checks.check("card shown", false, format!("{err}"));
            return;
        }
    };
    let target = hwnd(card.hwnd());

    // SAFETY: read-only window queries on the live card window.
    let (visible, ex_style) = unsafe {
        (
            IsWindowVisible(target).as_bool(),
            GetWindowLongPtrW(target, GWL_EXSTYLE) as u32,
        )
    };
    let wanted = (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST).0;
    checks.check(
        "window styles include NOACTIVATE | TOOLWINDOW | TOPMOST",
        ex_style & wanted == wanted,
        format!("ex_style={ex_style:#x}, wanted bits={wanted:#x}"),
    );
    checks.check(
        "window has WS_EX_LAYERED for translucency",
        ex_style & WS_EX_LAYERED.0 == WS_EX_LAYERED.0,
        format!("ex_style={ex_style:#x}"),
    );
    checks.check(
        "layered alpha is ~90-93% opaque",
        layered_alpha(target).is_some_and(|alpha| (228..=238).contains(&alpha)),
        format!("alpha={:?} of 255", layered_alpha(target)),
    );
    checks.check(
        "window is visible after show",
        visible,
        format!("visible={visible}"),
    );
    checks.check(
        "foreground unchanged after show",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );

    // WM_MOUSEACTIVATE must answer MA_NOACTIVATE (clicking must not activate).
    let activate_lparam = ((WM_LBUTTONDOWN as isize) << 16) | HTCLIENT as isize;
    // SAFETY: SendMessageW to the card on its GUI thread; it only reads constants.
    let mouse_activate = unsafe {
        SendMessageW(
            target,
            WM_MOUSEACTIVATE,
            Some(WPARAM(card.hwnd() as usize)),
            Some(LPARAM(activate_lparam)),
        )
    };
    checks.check(
        "WM_MOUSEACTIVATE returns MA_NOACTIVATE",
        mouse_activate.0 == MA_NOACTIVATE as isize,
        format!("returned {}", mouse_activate.0),
    );

    let Some((x, y)) = button_center(&card, &spec, "back_to_it") else {
        checks.check(
            "primary button located in layout",
            false,
            "missing".to_string(),
        );
        return;
    };
    post_mouse(target, WM_MOUSEMOVE, x, y);
    post_mouse(target, WM_LBUTTONDOWN, x, y);
    post_mouse(target, WM_LBUTTONUP, x, y);
    let event = card.wait(Duration::from_secs(3));
    checks.check(
        "clicking the primary button reports Button(\"back_to_it\")",
        event == Some(CardEvent::Button("back_to_it".to_string())),
        format!("{event:?} at ({x}, {y})"),
    );
    checks.check(
        "foreground unchanged after click",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );

    let still_open = card.wait(Duration::from_millis(150));
    checks.check(
        "no second terminal event after a click",
        still_open.is_none(),
        format!("{still_open:?}"),
    );
    drop(card); // joins the GUI thread

    checks.check(
        "card window destroyed after click",
        // SAFETY: read-only query; the handle is stale, which IsWindow tolerates.
        unsafe { !IsWindow(Some(target)).as_bool() },
        format!("hwnd={:#x}", target.0 as isize),
    );
    let callback_seen = match callback_events.lock() {
        Ok(guard) => guard.clone(),
        Err(poisoned) => poisoned.into_inner().clone(),
    };
    checks.check(
        "callback received exactly the same event",
        callback_seen == vec![CardEvent::Button("back_to_it".to_string())],
        format!("{callback_seen:?}"),
    );
    checks.check(
        "foreground unchanged after card closed",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
}

fn scenario_click_empty_area(checks: &mut Checks, fg: isize) {
    println!("\n[2] clicking empty card area");
    let spec = sample_spec(Some(2_000));
    let card = match CardHandle::show(spec.clone(), |_| {}) {
        Ok(c) => c,
        Err(err) => {
            checks.check("card shown", false, format!("{err}"));
            return;
        }
    };
    let target = hwnd(card.hwnd());
    // Top-left padding is outside every button.
    post_mouse(target, WM_LBUTTONDOWN, 4, 4);
    post_mouse(target, WM_LBUTTONUP, 4, 4);
    let early = card.wait(Duration::from_millis(200));
    checks.check(
        "clicking padding does not emit Button or close the card",
        early.is_none(),
        format!("{early:?}"),
    );
    checks.check(
        "foreground unchanged after clicking padding",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
    card.close();
    let event = card.wait(Duration::from_secs(2));
    checks.check(
        "external close reports Dismissed",
        event == Some(CardEvent::Dismissed),
        format!("{event:?}"),
    );
    drop(card);
    checks.check(
        "foreground unchanged after external close",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
}

fn scenario_auto_dismiss(checks: &mut Checks, fg: isize) {
    println!("\n[3] auto-dismiss path");
    let spec = sample_spec(Some(400));
    let started = Instant::now();
    let card = match CardHandle::show(spec, |_| {}) {
        Ok(c) => c,
        Err(err) => {
            checks.check("card shown", false, format!("{err}"));
            return;
        }
    };
    let target = hwnd(card.hwnd());
    checks.check(
        "foreground unchanged after timed card shown",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
    let event = card.wait(Duration::from_secs(3));
    let elapsed = started.elapsed();
    checks.check(
        "timed card reports TimedOut",
        event == Some(CardEvent::TimedOut),
        format!("{event:?} after {} ms", elapsed.as_millis()),
    );
    checks.check(
        "auto-dismiss respected ~400 ms (within 350..2000 ms)",
        elapsed >= Duration::from_millis(350) && elapsed < Duration::from_millis(2000),
        format!("{} ms", elapsed.as_millis()),
    );
    checks.check(
        "foreground unchanged after auto-dismiss",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
    drop(card);
    checks.check(
        "card window destroyed after auto-dismiss",
        // SAFETY: read-only query on a possibly stale handle.
        unsafe { !IsWindow(Some(target)).as_bool() },
        format!("hwnd={:#x}", target.0 as isize),
    );
    checks.check(
        "foreground unchanged after timed card cleaned up",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
}

fn scenario_notice_bar(checks: &mut Checks, fg: isize) {
    println!("\n[4] zero-button notice bar");
    let spec = CardSpec {
        title: "Paused".to_string(),
        body: "Nudges are paused until 15:00.".to_string(),
        buttons: vec![],
        auto_dismiss_ms: Some(600),
        accent: None,
    };
    let card = match CardHandle::show(spec, |_| {}) {
        Ok(c) => c,
        Err(err) => {
            checks.check("notice bar shown", false, format!("{err}"));
            return;
        }
    };
    let layout = card.layout();
    let w_dip = layout.width as f32 / layout.scale;
    let h_dip = layout.height as f32 / layout.scale;
    checks.check(
        "notice bar is compact (~300..=330 x 52..=64 DIP, DPI rounding allowed)",
        layout.notice
            && (300.0..=330.0).contains(&w_dip)
            && (52.0..=64.5).contains(&h_dip)
            && layout.buttons.is_empty(),
        format!(
            "notice={} {}x{} px = {w_dip:.1}x{h_dip:.1} DIP at scale {:.2}, buttons={}",
            layout.notice,
            layout.width,
            layout.height,
            layout.scale,
            layout.buttons.len()
        ),
    );
    let target = hwnd(card.hwnd());
    checks.check(
        "notice bar keeps NOACTIVATE | TOOLWINDOW | TOPMOST | LAYERED",
        // SAFETY: read-only style query on the live notice window.
        unsafe {
            let ex = GetWindowLongPtrW(target, GWL_EXSTYLE) as u32;
            let wanted = (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_LAYERED).0;
            ex & wanted == wanted
        },
        format!("ex_style={:#x}", unsafe {
            GetWindowLongPtrW(target, GWL_EXSTYLE) as u32
        }),
    );
    checks.check(
        "notice bar layered alpha is ~90-93% opaque",
        layered_alpha(target).is_some_and(|alpha| (228..=238).contains(&alpha)),
        format!("alpha={:?} of 255", layered_alpha(target)),
    );
    // Clicking the notice bar must neither activate nor emit a button event.
    let (cx, cy) = (layout.width / 2, layout.height / 2);
    post_mouse(target, WM_LBUTTONDOWN, cx, cy);
    post_mouse(target, WM_LBUTTONUP, cx, cy);
    let early = card.wait(Duration::from_millis(150));
    checks.check(
        "clicking the notice bar emits no button event",
        early.is_none(),
        format!("{early:?}"),
    );
    checks.check(
        "foreground unchanged after clicking the notice bar",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
    let event = card.wait(Duration::from_secs(3));
    checks.check(
        "notice bar reports TimedOut",
        event == Some(CardEvent::TimedOut),
        format!("{event:?}"),
    );
    drop(card);
    checks.check(
        "foreground unchanged after notice bar closed",
        foreground() == fg,
        format!("{fg:#x} -> {:#x}", foreground()),
    );
}

fn main() {
    let dpi_set = enable_per_monitor_dpi();
    println!("Per-Monitor-V2 DPI call succeeded: {dpi_set}");
    let fg = foreground();
    println!(
        "Foreground window before any card: {fg:#x}{}",
        if fg == 0 {
            " (none: non-interactive session or no foreground window)"
        } else {
            ""
        }
    );

    let mut checks = Checks::default();
    scenario_click(&mut checks, fg);
    scenario_click_empty_area(&mut checks, fg);
    scenario_auto_dismiss(&mut checks, fg);
    scenario_notice_bar(&mut checks, fg);

    println!(
        "\nno_focus_check: {} passed, {} failed; foreground window {} throughout",
        checks.passed,
        checks.failed,
        if foreground() == fg {
            "unchanged"
        } else {
            "CHANGED"
        }
    );
    if checks.failed > 0 || foreground() != fg {
        std::process::exit(1);
    }
}
