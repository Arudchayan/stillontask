//! Manual demo: opens the Settings window with a realistic model (four rules
//! including a group rule, quiet hours 22:30–07:00 enabled) and closes it
//! after N milliseconds, or waits until the user closes it when no duration is
//! given.
//!
//! Run with `cargo run -p sot-surface-windows --example settings_demo` or
//! `cargo run -p sot-surface-windows --example settings_demo -- 5000`.
//! Pass `fail` as the second argument to make the save callback return an
//! inline error instead of `Ok(())`:
//! `cargo run -p sot-surface-windows --example settings_demo -- 5000 fail`.

use std::mem::size_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sot_surface_windows::{
    SettingsModel, SettingsRule, SettingsTargetKind, SettingsWindow, enable_per_monitor_dpi,
};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::GetCurrentProcess;

/// Process private working set in KiB (the closest cheap proxy for private bytes).
fn private_working_set_kib() -> Option<usize> {
    let mut counters = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..PROCESS_MEMORY_COUNTERS_EX::default()
    };
    // SAFETY: valid out-pointer with its declared size; the pseudo handle
    // returned by GetCurrentProcess must not be closed.
    let ok = unsafe {
        K32GetProcessMemoryInfo(
            GetCurrentProcess(),
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            counters.cb,
        )
    };
    ok.as_bool().then_some(counters.PrivateUsage / 1024)
}

#[allow(clippy::too_many_arguments)]
fn rule(
    id: &str,
    kind: SettingsTargetKind,
    value: &str,
    limit_min: u32,
    weekday_mask: u8,
    level: u8,
    ceiling: u8,
    escalate_on_reopen: bool,
) -> SettingsRule {
    SettingsRule {
        id: id.to_string(),
        target_kind: kind,
        target_value: value.to_string(),
        limit_min,
        weekday_mask,
        level,
        ceiling,
        escalate_on_reopen,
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
        group_names: vec!["Social".into(), "Work".into(), "Evening".into()],
        rules: vec![
            rule("social", Site, "x.com", 30, 0x7F, 1, 2, true),
            rule("youtube", Site, "youtube.com", 45, 0x1F, 2, 2, false),
            rule("discord", App, "discord.exe", 60, 0x7F, 1, 1, false),
            rule("social-group", Group, "Social", 30, 0x7F, 1, 1, false),
        ],
    }
}

fn describe(model: &SettingsModel) {
    println!(
        "Settings model: {} rule(s), default tone {}, autostart={}, quiet hours {} ({:02}:{:02}–{:02}:{:02}, max tone {}), reset {:02}:00, idle {} s, groups {:?}",
        model.rules.len(),
        model.default_level,
        model.autostart,
        if model.quiet_hours_enabled {
            "on"
        } else {
            "off"
        },
        model.quiet_start_min / 60,
        model.quiet_start_min % 60,
        model.quiet_end_min / 60,
        model.quiet_end_min % 60,
        model.quiet_max_level,
        model.reset_hour,
        model.idle_threshold_sec,
        model.group_names
    );
    for rule in &model.rules {
        println!(
            "  {:<12} {:<5} {:<12} {:>3} min  mask={:#04x}  tone={} ceiling={} escalate={} enabled={}",
            rule.id,
            rule.target_kind.label(),
            rule.target_value,
            rule.limit_min,
            rule.weekday_mask,
            rule.level,
            rule.ceiling,
            rule.escalate_on_reopen,
            rule.enabled
        );
    }
}

fn main() {
    let dpi_enabled = enable_per_monitor_dpi();
    println!("Per-Monitor-V2 DPI awareness set by this call: {dpi_enabled}");

    let mut args = std::env::args().skip(1);
    let auto_close_ms = args.next().and_then(|arg| arg.parse::<u64>().ok());
    let fail_save = args.any(|arg| arg.eq_ignore_ascii_case("fail"));
    println!(
        "Auto-close: {}; save callback: {}",
        auto_close_ms
            .map(|ms| format!("{ms} ms"))
            .unwrap_or_else(|| "until closed".to_string()),
        if fail_save {
            "Err (simulated failure)"
        } else {
            "Ok"
        }
    );

    let model = sample_model();
    describe(&model);

    let saved = Arc::new(AtomicBool::new(false));
    let saved_in_callback = Arc::clone(&saved);
    let on_save = Box::new(move |draft: SettingsModel| {
        println!("[save callback] received draft on the GUI thread:");
        describe(&draft);
        saved_in_callback.store(true, Ordering::Release);
        if fail_save {
            Err("Could not write %LOCALAPPDATA%\\StillOnTask\\config.toml: access is denied. Check that the file is not read-only and try again.".to_string())
        } else {
            Ok(())
        }
    });

    let handle = match SettingsWindow::show(model.clone(), on_save) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("could not show Settings window: {err}");
            std::process::exit(1);
        }
    };
    println!("Settings window shown; is_open={}", handle.is_open());

    // Give the GUI thread a moment to process its first WM_PAINT before sampling.
    std::thread::sleep(Duration::from_millis(200));
    if let Some(kib) = private_working_set_kib() {
        println!("Private working set while Settings window is open: {kib} KiB");
    }

    let started = Instant::now();
    let closed_by_user = match auto_close_ms {
        Some(ms) => {
            while handle.is_open() && started.elapsed() < Duration::from_millis(ms) {
                std::thread::sleep(Duration::from_millis(25));
            }
            !handle.is_open()
        }
        None => {
            println!("Close the window (or press Ctrl+C) to end the demo...");
            while handle.is_open() {
                std::thread::sleep(Duration::from_millis(25));
            }
            true
        }
    };
    let still_open = handle.is_open();
    handle.close();
    let marked_closed = !handle.is_open();
    // Updates after close must be rejected, not delivered.
    let delivered_after_close = handle.update(model);
    drop(handle); // joins the GUI thread if still running
    println!(
        "Closed after {} ms ({}); close marked closed: {marked_closed}; update after close delivered: {delivered_after_close}; save callback ran: {}",
        started.elapsed().as_millis(),
        if closed_by_user {
            "user closed the window"
        } else if still_open {
            "auto-close timer"
        } else {
            "window already closed"
        },
        saved.load(Ordering::Acquire)
    );

    std::thread::sleep(Duration::from_millis(50));
    if let Some(kib) = private_working_set_kib() {
        println!("Private working set after Settings window closed and thread joined: {kib} KiB");
    }
}
