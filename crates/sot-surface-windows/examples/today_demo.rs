//! Manual demo: opens the Today window with a sample model (current activity
//! and four rules, one of them over limit) and closes it after N milliseconds
//! (default 4000) or when the user closes it.
//!
//! Run with `cargo run -p sot-surface-windows --example today_demo` or
//! `cargo run -p sot-surface-windows --example today_demo -- 8000`.

use std::mem::size_of;
use std::time::{Duration, Instant};

use sot_surface_windows::{
    TodayLayout, TodayRule, TodayViewModel, TodayWindow, enable_per_monitor_dpi, format_used_limit,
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

fn sample_model() -> TodayViewModel {
    TodayViewModel {
        current: "chrome.exe · x.com".to_string(),
        paused: false,
        note: None,
        rules: vec![
            TodayRule {
                id: "site:x.com".to_string(),
                label: "x.com".to_string(),
                used_sec: 12 * 60,
                limit_sec: 30 * 60,
                give_ins: 0,
                level: 1,
            },
            TodayRule {
                id: "site:youtube.com".to_string(),
                label: "youtube.com".to_string(),
                used_sec: 45 * 60,
                limit_sec: 30 * 60,
                give_ins: 2,
                level: 2,
            },
            TodayRule {
                id: "site:reddit.com".to_string(),
                label: "reddit.com".to_string(),
                used_sec: 65 * 60,
                limit_sec: 45 * 60,
                give_ins: 0,
                level: 1,
            },
            TodayRule {
                id: "app:steam".to_string(),
                label: "Steam".to_string(),
                used_sec: 0,
                limit_sec: 60 * 60,
                give_ins: 0,
                level: 0,
            },
        ],
    }
}

fn main() {
    let dpi_enabled = enable_per_monitor_dpi();
    println!("Per-Monitor-V2 DPI awareness set by this call: {dpi_enabled}");

    let auto_close_ms = std::env::args()
        .nth(1)
        .and_then(|arg| arg.parse::<u64>().ok())
        .unwrap_or(4_000);
    let model = sample_model();

    println!("Sample model: current=\"{}\"", model.current);
    for rule in &model.rules {
        println!(
            "  {:<14} {:>14}  {}  level={} give_ins={}",
            rule.label,
            format_used_limit(rule.used_sec, rule.limit_sec),
            if rule.is_over() { "OVER" } else { "ok" },
            rule.level,
            rule.give_ins
        );
    }
    let layout = TodayLayout::default_size(&model, 1.0);
    println!(
        "Pure layout at 100%: {}x{} DIP, showing {}/{} rules, more={:?}, empty={}",
        layout.width,
        layout.height,
        layout.rows.len(),
        model.rules.len(),
        layout.more.as_ref().map(|more| more.text.clone()),
        layout.empty_lines.len()
    );

    let handle = match TodayWindow::show(model.clone()) {
        Ok(handle) => handle,
        Err(err) => {
            eprintln!("could not show Today window: {err}");
            std::process::exit(1);
        }
    };
    println!("Today window shown; is_open={}", handle.is_open());

    // Give the GUI thread a moment to process its first WM_PAINT before sampling.
    std::thread::sleep(Duration::from_millis(150));
    if let Some(kib) = private_working_set_kib() {
        println!("Private working set while Today window is open: {kib} KiB");
    }

    let started = Instant::now();
    while handle.is_open() && started.elapsed() < Duration::from_millis(auto_close_ms) {
        std::thread::sleep(Duration::from_millis(25));
    }
    let closed_by_timer = handle.is_open();
    handle.close();
    let marked_closed = !handle.is_open();
    // Updates after close must be rejected, not delivered.
    let delivered_after_close = handle.update(model);
    drop(handle); // closes if still open and joins the GUI thread
    println!(
        "Closed after {} ms ({}); close marked closed: {marked_closed}; update after close delivered: {delivered_after_close}",
        started.elapsed().as_millis(),
        if closed_by_timer {
            "timer"
        } else {
            "user close button"
        }
    );

    std::thread::sleep(Duration::from_millis(50));
    if let Some(kib) = private_working_set_kib() {
        println!("Private working set after Today window closed and thread joined: {kib} KiB");
    }
}
