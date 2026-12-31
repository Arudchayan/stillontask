//! Own-process footprint metrics for the `--benchmark` harness.

use core::mem::size_of;
use core::time::Duration;

use windows::Win32::Foundation::{CloseHandle, FILETIME};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetProcessHandleCount, GetProcessTimes,
};

/// Point-in-time footprint of the calling process.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProcessMetrics {
    /// Private working set ("Memory" in Task Manager), from `PrivateUsage`.
    pub private_working_set_bytes: u64,
    /// Total working set (private + shared resident pages).
    pub working_set_bytes: u64,
    pub peak_working_set_bytes: u64,
    /// Committed private bytes (`PagefileUsage`).
    pub pagefile_bytes: u64,
    /// Kernel + user CPU time in 100 ns units.
    pub cpu_time_100ns: u64,
    pub handle_count: u32,
    pub thread_count: u32,
}

fn filetime_to_u64(ft: FILETIME) -> u64 {
    (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime)
}

/// CPU usage as a percentage of one logical core over a wall-clock interval.
///
/// `cpu_delta_100ns` is the process CPU-time delta; `wall` is the monotonic
/// elapsed interval. A single fully busy core reads 100.0.
pub fn cpu_percent_of_core(cpu_delta_100ns: u64, wall: Duration) -> f64 {
    let wall_100ns = wall.as_nanos() as f64 / 100.0;
    if wall_100ns <= 0.0 {
        return 0.0;
    }
    cpu_delta_100ns as f64 / wall_100ns * 100.0
}

fn current_thread_count() -> u32 {
    // SAFETY: GetCurrentProcessId has no preconditions.
    let pid = unsafe { GetCurrentProcessId() };
    // SAFETY: the snapshot handle is closed below on every path.
    let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }) else {
        return 0;
    };
    let mut entry = THREADENTRY32 {
        dwSize: size_of::<THREADENTRY32>() as u32,
        ..Default::default()
    };
    let mut count = 0u32;
    // SAFETY: `entry.dwSize` is initialized before the first call; each call
    // writes into `entry`; the snapshot handle is valid.
    unsafe {
        if Thread32First(snapshot, &mut entry).is_ok() {
            loop {
                if entry.th32OwnerProcessID == pid {
                    count += 1;
                }
                entry.dwSize = size_of::<THREADENTRY32>() as u32;
                if Thread32Next(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
    }
    // SAFETY: `snapshot` came from CreateToolhelp32Snapshot and is closed once.
    let _ = unsafe { CloseHandle(snapshot) };
    count
}

/// Kernel + user CPU time of the calling process in 100 ns units.
///
/// Cheap: a single `GetProcessTimes` call with no handle or thread enumeration.
/// Returns 0 if the query fails.
pub fn process_cpu_time_100ns() -> u64 {
    // SAFETY: GetCurrentProcess returns a pseudo handle; out pointers are valid.
    let process = unsafe { GetCurrentProcess() };
    let (mut creation, mut exit, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: all four out pointers are valid stack FILETIMEs.
    if unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) }
        .is_err()
    {
        return 0;
    }
    filetime_to_u64(kernel).saturating_add(filetime_to_u64(user))
}

/// Samples the calling process: memory, CPU time, handle count, thread count.
/// Fields that cannot be queried stay zero; this function never fails.
///
/// Thread count comes from a system-wide `TH32CS_SNAPTHREAD` Toolhelp snapshot,
/// which costs on the order of 50-100 ms of CPU on a busy desktop. Call it for
/// occasional reporting, not from a 1 Hz loop; use [`process_cpu_time_100ns`]
/// for cheap CPU deltas.
pub fn process_metrics() -> ProcessMetrics {
    // SAFETY: GetCurrentProcess returns a pseudo handle that needs no closing.
    let process = unsafe { GetCurrentProcess() };
    let mut metrics = ProcessMetrics::default();

    let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
    let counter_size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    counters.cb = counter_size;
    // SAFETY: PROCESS_MEMORY_COUNTERS_EX starts with the PROCESS_MEMORY_COUNTERS
    // layout and `cb` tells the API the larger size; pointer is valid for writes.
    let memory_ok = unsafe {
        GetProcessMemoryInfo(
            process,
            (&mut counters as *mut PROCESS_MEMORY_COUNTERS_EX).cast(),
            counter_size,
        )
    }
    .is_ok();
    if memory_ok {
        metrics.private_working_set_bytes = counters.PrivateUsage as u64;
        metrics.working_set_bytes = counters.WorkingSetSize as u64;
        metrics.peak_working_set_bytes = counters.PeakWorkingSetSize as u64;
        metrics.pagefile_bytes = counters.PagefileUsage as u64;
    }

    metrics.cpu_time_100ns = process_cpu_time_100ns();

    let mut handles = 0u32;
    // SAFETY: `handles` is a valid out pointer for the pseudo handle.
    if unsafe { GetProcessHandleCount(process, &mut handles) }.is_ok() {
        metrics.handle_count = handles;
    }
    metrics.thread_count = current_thread_count();
    metrics
}

/// Wall-clock age of the calling process (creation time → now, UTC FILETIMEs).
/// Used to measure tray-ready latency from true process start.
pub fn process_age() -> Option<Duration> {
    // SAFETY: GetCurrentProcess returns a pseudo handle; out pointers are valid.
    let process = unsafe { GetCurrentProcess() };
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: GetCurrentProcess is a pseudo handle and all four out pointers
    // reference valid stack FILETIMEs.
    unsafe { GetProcessTimes(process, &mut creation, &mut exit, &mut kernel, &mut user) }.ok()?;
    // SAFETY: GetSystemTimeAsFileTime has no preconditions and writes one FILETIME.
    let now = unsafe { GetSystemTimeAsFileTime() };
    let created = filetime_to_u64(creation);
    let now = filetime_to_u64(now);
    Some(Duration::from_nanos(
        now.saturating_sub(created).saturating_mul(100),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_percent_is_relative_to_one_core() {
        assert!((cpu_percent_of_core(0, Duration::from_secs(10)) - 0.0).abs() < 1e-9);
        // One full second of CPU over ten seconds of wall time = 10% of a core.
        assert!((cpu_percent_of_core(10_000_000, Duration::from_secs(10)) - 10.0).abs() < 1e-9);
        // 5 ms of CPU over 10 s = 0.05% of a core (the idle budget boundary).
        assert!((cpu_percent_of_core(50_000, Duration::from_secs(10)) - 0.05).abs() < 1e-9);
        // Zero wall duration never divides by zero.
        assert_eq!(cpu_percent_of_core(123, Duration::ZERO), 0.0);
    }

    #[test]
    fn filetime_combines_high_and_low_words() {
        let ft = FILETIME {
            dwLowDateTime: 0x89AB_CDEF,
            dwHighDateTime: 0x0123_4567,
        };
        assert_eq!(filetime_to_u64(ft), 0x0123_4567_89AB_CDEF);
    }

    #[test]
    fn own_process_metrics_look_sane() {
        let m = process_metrics();
        assert!(m.private_working_set_bytes > 0, "{m:?}");
        assert!(m.working_set_bytes >= m.private_working_set_bytes);
        assert!(m.peak_working_set_bytes >= m.working_set_bytes);
        // CPU time can legitimately read 0 right after process start because
        // the kernel updates process times on the ~15.6 ms clock tick.
        assert!(m.handle_count > 0, "{m:?}");
        assert!(m.thread_count >= 1, "{m:?}");

        let age = process_age().expect("process age");
        assert!(age < Duration::from_secs(3600), "test process age {age:?}");
    }

    #[test]
    fn cpu_time_advances_between_samples() {
        let first = process_metrics().cpu_time_100ns;
        let spin_until = std::time::Instant::now() + Duration::from_millis(40);
        let mut acc = 0u64;
        while std::time::Instant::now() < spin_until {
            for i in 0..10_000u64 {
                acc = acc.wrapping_add(i);
            }
        }
        core::hint::black_box(acc);
        let second = process_metrics().cpu_time_100ns;
        assert!(
            second > first,
            "cpu time did not advance: {first} -> {second}"
        );
    }
}
