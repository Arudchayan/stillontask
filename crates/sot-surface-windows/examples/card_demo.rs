//! Manual demo: shows a no-activate nudge card for ~5 seconds or until a button
//! is clicked, then prints the outcome.
//!
//! Run with `cargo run -p sot-surface-windows --example card_demo`.

use std::mem::size_of;
use std::time::Duration;

use sot_surface_windows::{
    CardButton, CardEvent, CardHandle, CardSpec, enable_per_monitor_dpi, progress_fraction,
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

fn main() {
    let dpi_enabled = enable_per_monitor_dpi();
    println!("Per-Monitor-V2 DPI awareness set by this call: {dpi_enabled}");

    let spec = CardSpec {
        title: "Time check".to_string(),
        body: "You have been on x.com for 20 minutes today. Want to get back to what matters?"
            .to_string(),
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
        auto_dismiss_ms: Some(5_000),
        accent: None,
    };

    let card = match CardHandle::show(spec.clone(), |event| {
        println!("[callback] {event:?}");
    }) {
        Ok(card) => card,
        Err(err) => {
            eprintln!("could not show card: {err}");
            std::process::exit(1);
        }
    };

    let layout = card.layout();
    println!(
        "Card shown: hwnd={:#x}, {}x{} px, scale {:.2}, title lines {}, body lines {}, buttons {}",
        card.hwnd(),
        layout.width,
        layout.height,
        layout.scale,
        layout.title_lines.len(),
        layout.body_lines.len(),
        layout.buttons.len()
    );
    println!(
        "Progress at start: {:?}",
        progress_fraction(0, spec.auto_dismiss_ms)
    );
    if let Some(kib) = private_working_set_kib() {
        println!("Private working set while card is shown: {kib} KiB");
    }
    println!("Click a button or wait 5 s...");

    match card.wait(Duration::from_secs(20)) {
        Some(CardEvent::Button(id)) => println!("Clicked button id: {id}"),
        Some(CardEvent::TimedOut) => println!("Auto-dismissed after 5 s (no button clicked)"),
        Some(CardEvent::Dismissed) => println!("Card was dismissed externally"),
        None => {
            println!("No event within 20 s; closing card");
            card.close();
        }
    }
}
