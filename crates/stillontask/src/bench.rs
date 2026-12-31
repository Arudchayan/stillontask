//! `--benchmark` harness: steady-state footprint of the tray loop.
//!
//! The measurement window starts once the window, tray, hook and 1 Hz timer are
//! armed, so startup CPU never contaminates the idle CPU figure. `tray_ready_ms`
//! and `loop_ready_ms` are measured from the OS process creation timestamp via
//! `process_age`, not from `main`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sot_platform_windows::metrics::{self, ProcessMetrics};

/// Feature flags observed at the end of a run.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BenchFlags {
    pub window_ok: bool,
    pub tray_ok: bool,
    pub hook_ok: bool,
    pub session_notify_ok: bool,
}

/// Live counters for one benchmark run.
pub struct BenchmarkState {
    seconds: u64,
    out_path: PathBuf,
    started: Instant,
    start_cpu_100ns: u64,
    start_metrics: ProcessMetrics,
    tray_ready_ms: Option<f64>,
    loop_ready_ms: Option<f64>,
    tick_count: u64,
    foreground_samples: u64,
    foreground_tick_samples: u64,
    resolve_count: u64,
    resolve_total_ns: u128,
    resolve_max_ns: u128,
}

impl BenchmarkState {
    /// Starts the measurement window now.
    ///
    /// The start footprint snapshot (whose thread enumeration can take tens of
    /// milliseconds) is taken *before* the window opens, and CPU/wall baselines
    /// are read right after it, so harness overhead never lands in the numbers.
    pub fn new(
        seconds: u64,
        out_path: PathBuf,
        tray_ready_ms: Option<f64>,
        loop_ready_ms: Option<f64>,
    ) -> Self {
        let start_metrics = metrics::process_metrics();
        let started = Instant::now();
        let start_cpu_100ns = metrics::process_cpu_time_100ns();
        Self {
            seconds,
            out_path,
            started,
            start_cpu_100ns,
            start_metrics,
            tray_ready_ms,
            loop_ready_ms,
            tick_count: 0,
            foreground_samples: 0,
            foreground_tick_samples: 0,
            resolve_count: 0,
            resolve_total_ns: 0,
            resolve_max_ns: 0,
        }
    }

    pub fn out_path(&self) -> &Path {
        &self.out_path
    }

    /// Records that the tray icon became visible; the first success wins.
    pub fn note_tray_ready(&mut self, age_ms: Option<f64>) {
        if self.tray_ready_ms.is_none() {
            self.tray_ready_ms = age_ms;
        }
    }

    fn record_resolution(&mut self, elapsed: Duration) {
        let ns = elapsed.as_nanos();
        self.resolve_count += 1;
        self.resolve_total_ns = self.resolve_total_ns.saturating_add(ns);
        self.resolve_max_ns = self.resolve_max_ns.max(ns);
    }

    /// One 1 Hz tick: `resolved` says whether a foreground app was resolved.
    pub fn record_tick(&mut self, resolved: bool, elapsed: Duration) {
        self.tick_count += 1;
        if resolved {
            self.foreground_tick_samples += 1;
            self.foreground_samples += 1;
            self.record_resolution(elapsed);
        }
    }

    /// One hook-driven resolution.
    pub fn record_event(&mut self, elapsed: Duration) {
        self.foreground_samples += 1;
        self.record_resolution(elapsed);
    }

    pub fn is_due(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.started) >= Duration::from_secs(self.seconds)
    }

    /// Closes the measurement window.
    ///
    /// `ended_at` and `end_cpu_100ns` must be captured *before* the caller takes
    /// the final `process_metrics()` snapshot, so the snapshot's own CPU and
    /// wall time are excluded from the report.
    pub fn finish(
        self,
        ended_at: Instant,
        end_cpu_100ns: u64,
        end: ProcessMetrics,
        flags: BenchFlags,
    ) -> BenchReport {
        let wall = ended_at.saturating_duration_since(self.started);
        let cpu_delta_100ns = end_cpu_100ns.saturating_sub(self.start_cpu_100ns);
        let (exe_path, exe_size_bytes) = current_exe_info();
        let resolve_avg_us = (self.resolve_count > 0)
            .then(|| self.resolve_total_ns as f64 / self.resolve_count as f64 / 1_000.0);
        let resolve_max_us = (self.resolve_count > 0).then(|| self.resolve_max_ns as f64 / 1_000.0);

        BenchReport {
            duration_s: self.seconds,
            actual_duration_s: wall.as_secs_f64(),
            window_ok: flags.window_ok,
            tray_ok: flags.tray_ok,
            hook_ok: flags.hook_ok,
            session_notify_ok: flags.session_notify_ok,
            tray_ready_ms: self.tray_ready_ms,
            loop_ready_ms: self.loop_ready_ms,
            tick_count: self.tick_count,
            foreground_samples: self.foreground_samples,
            foreground_tick_samples: self.foreground_tick_samples,
            foreground_resolve_avg_us: resolve_avg_us,
            foreground_resolve_max_us: resolve_max_us,
            start: self.start_metrics,
            end,
            cpu_delta_100ns,
            cpu_percent_of_one_core: metrics::cpu_percent_of_core(cpu_delta_100ns, wall),
            exe_path,
            exe_size_bytes,
            process_uptime_ms: metrics::process_age()
                .map_or(0.0, |age| age.as_secs_f64() * 1_000.0),
        }
    }
}

/// Final, serialisable result of a benchmark run.
#[derive(Debug, Clone, PartialEq)]
pub struct BenchReport {
    pub duration_s: u64,
    pub actual_duration_s: f64,
    pub window_ok: bool,
    pub tray_ok: bool,
    pub hook_ok: bool,
    pub session_notify_ok: bool,
    pub tray_ready_ms: Option<f64>,
    pub loop_ready_ms: Option<f64>,
    pub tick_count: u64,
    pub foreground_samples: u64,
    pub foreground_tick_samples: u64,
    pub foreground_resolve_avg_us: Option<f64>,
    pub foreground_resolve_max_us: Option<f64>,
    pub start: ProcessMetrics,
    pub end: ProcessMetrics,
    pub cpu_delta_100ns: u64,
    pub cpu_percent_of_one_core: f64,
    pub exe_path: String,
    pub exe_size_bytes: u64,
    pub process_uptime_ms: f64,
}

fn current_exe_info() -> (String, u64) {
    let Ok(path) = std::env::current_exe() else {
        return (String::new(), 0);
    };
    let size = std::fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
    (path.to_string_lossy().into_owned(), size)
}

fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

fn json_opt(value: Option<f64>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{v:.3}"),
        _ => "null".to_owned(),
    }
}

fn json_bool(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

impl BenchReport {
    /// Serialises the report as pretty-printed JSON (hand-written: no serde in
    /// the tracker binary).
    pub fn to_json(&self) -> String {
        let handles_delta = i64::from(self.end.handle_count) - i64::from(self.start.handle_count);
        let mut s = String::with_capacity(1_200);
        let _ = writeln!(&mut s, "{{");
        let _ = writeln!(&mut s, "  \"schema\": 1,");
        let _ = writeln!(&mut s, "  \"duration_s\": {},", self.duration_s);
        let _ = writeln!(
            &mut s,
            "  \"actual_duration_s\": {:.3},",
            self.actual_duration_s
        );
        let _ = writeln!(&mut s, "  \"window_ok\": {},", json_bool(self.window_ok));
        let _ = writeln!(&mut s, "  \"tray_ok\": {},", json_bool(self.tray_ok));
        let _ = writeln!(&mut s, "  \"hook_ok\": {},", json_bool(self.hook_ok));
        let _ = writeln!(
            &mut s,
            "  \"session_notify_ok\": {},",
            json_bool(self.session_notify_ok)
        );
        let _ = writeln!(
            &mut s,
            "  \"tray_ready_ms\": {},",
            json_opt(self.tray_ready_ms)
        );
        let _ = writeln!(
            &mut s,
            "  \"loop_ready_ms\": {},",
            json_opt(self.loop_ready_ms)
        );
        let _ = writeln!(&mut s, "  \"tick_count\": {},", self.tick_count);
        let _ = writeln!(
            &mut s,
            "  \"foreground_samples\": {},",
            self.foreground_samples
        );
        let _ = writeln!(
            &mut s,
            "  \"foreground_tick_samples\": {},",
            self.foreground_tick_samples
        );
        let _ = writeln!(
            &mut s,
            "  \"foreground_resolve_avg_us\": {},",
            json_opt(self.foreground_resolve_avg_us)
        );
        let _ = writeln!(
            &mut s,
            "  \"foreground_resolve_max_us\": {},",
            json_opt(self.foreground_resolve_max_us)
        );
        let _ = writeln!(
            &mut s,
            "  \"private_working_set_start_bytes\": {},",
            self.start.private_working_set_bytes
        );
        let _ = writeln!(
            &mut s,
            "  \"private_working_set_bytes\": {},",
            self.end.private_working_set_bytes
        );
        let _ = writeln!(
            &mut s,
            "  \"working_set_bytes\": {},",
            self.end.working_set_bytes
        );
        let _ = writeln!(
            &mut s,
            "  \"peak_working_set_bytes\": {},",
            self.end.peak_working_set_bytes
        );
        let _ = writeln!(&mut s, "  \"pagefile_bytes\": {},", self.end.pagefile_bytes);
        let _ = writeln!(
            &mut s,
            "  \"cpu_time_delta_100ns\": {},",
            self.cpu_delta_100ns
        );
        let _ = writeln!(
            &mut s,
            "  \"cpu_time_delta_ms\": {:.3},",
            self.cpu_delta_100ns as f64 / 10_000.0
        );
        let _ = writeln!(
            &mut s,
            "  \"cpu_percent_of_one_core\": {:.4},",
            self.cpu_percent_of_one_core
        );
        let _ = writeln!(
            &mut s,
            "  \"handle_count_start\": {},",
            self.start.handle_count
        );
        let _ = writeln!(&mut s, "  \"handle_count\": {},", self.end.handle_count);
        let _ = writeln!(&mut s, "  \"handles_delta\": {handles_delta},");
        let _ = writeln!(
            &mut s,
            "  \"thread_count_start\": {},",
            self.start.thread_count
        );
        let _ = writeln!(&mut s, "  \"thread_count\": {},", self.end.thread_count);
        let _ = writeln!(
            &mut s,
            "  \"process_uptime_ms\": {:.3},",
            self.process_uptime_ms
        );
        let _ = writeln!(
            &mut s,
            "  \"exe_path\": \"{}\",",
            json_escape(&self.exe_path)
        );
        let _ = writeln!(&mut s, "  \"exe_size_bytes\": {}", self.exe_size_bytes);
        let _ = writeln!(&mut s, "}}");
        s
    }
}

/// Writes the report as JSON to `path` (overwrites; creates missing parent directories).
pub fn write_report(path: &Path, report: &BenchReport) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|err| format!("create {}: {err}", parent.display()))?;
    }
    std::fs::write(path, report.to_json()).map_err(|err| format!("write {}: {err}", path.display()))
}

/// Fallback when even the hidden window cannot be created: measure the idle
/// process for the requested duration and still produce a report with
/// `window_ok: false`.
pub fn run_headless(args: &crate::cli::BenchmarkArgs) -> i32 {
    let state = BenchmarkState::new(args.seconds, args.out_path.clone(), None, None);
    let out_path = state.out_path().to_path_buf();
    std::thread::sleep(Duration::from_secs(args.seconds));
    let end_cpu_100ns = metrics::process_cpu_time_100ns();
    let ended_at = Instant::now();
    let end = metrics::process_metrics();
    let report = state.finish(ended_at, end_cpu_100ns, end, BenchFlags::default());
    i32::from(write_report(&out_path, &report).is_err())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_report() -> BenchReport {
        BenchReport {
            duration_s: 15,
            actual_duration_s: 15.002,
            window_ok: true,
            tray_ok: true,
            hook_ok: true,
            session_notify_ok: false,
            tray_ready_ms: Some(31.25),
            loop_ready_ms: None,
            tick_count: 15,
            foreground_samples: 16,
            foreground_tick_samples: 15,
            foreground_resolve_avg_us: Some(48.5),
            foreground_resolve_max_us: Some(910.0),
            start: ProcessMetrics {
                private_working_set_bytes: 4_000_000,
                working_set_bytes: 9_000_000,
                peak_working_set_bytes: 10_000_000,
                pagefile_bytes: 4_000_000,
                cpu_time_100ns: 1_000_000,
                handle_count: 120,
                thread_count: 4,
            },
            end: ProcessMetrics {
                private_working_set_bytes: 4_100_000,
                working_set_bytes: 9_100_000,
                peak_working_set_bytes: 10_500_000,
                pagefile_bytes: 4_100_000,
                cpu_time_100ns: 1_500_000,
                handle_count: 121,
                thread_count: 4,
            },
            cpu_delta_100ns: 500_000,
            cpu_percent_of_one_core: 0.0333,
            exe_path: r"E:\Repos\StillOnTask\target\release\stillontask.exe".to_owned(),
            exe_size_bytes: 512_000,
            process_uptime_ms: 15_600.0,
        }
    }

    #[test]
    fn json_escape_handles_special_characters() {
        assert_eq!(
            json_escape("C:\\Program Files\\\"StillOnTask\"\n\t\u{1}é"),
            "C:\\\\Program Files\\\\\\\"StillOnTask\\\"\\n\\t\\u0001é"
        );
    }

    #[test]
    fn report_json_has_expected_shape() {
        let json = sample_report().to_json();
        assert!(json.starts_with("{\n  \"schema\": 1,"));
        assert!(json.trim_end().ends_with('}'));
        assert!(json.contains("\"tray_ok\": true,"));
        assert!(json.contains("\"session_notify_ok\": false,"));
        assert!(json.contains("\"tray_ready_ms\": 31.250,"));
        assert!(json.contains("\"loop_ready_ms\": null,"));
        assert!(json.contains("\"handles_delta\": 1,"));
        assert!(json.contains("\"cpu_time_delta_ms\": 50.000,"));
        assert!(json.contains("\"cpu_percent_of_one_core\": 0.0333,"));
        assert!(json.contains(
            "\"exe_path\": \"E:\\\\Repos\\\\StillOnTask\\\\target\\\\release\\\\stillontask.exe\","
        ));
        // Every line except the braces is a `"key": value` pair; all but the
        // last carry a trailing comma and the document ends with a newline.
        let body_lines: Vec<&str> = json.lines().skip(1).take_while(|l| *l != "}").collect();
        assert!(body_lines.len() > 20);
        assert!(json.ends_with("}\n"));
        let (last, fields) = body_lines.split_last().expect("fields");
        for line in fields {
            let trimmed = line.trim();
            assert!(trimmed.starts_with('"'), "bad line: {line}");
            assert!(trimmed.ends_with(','), "bad line: {line}");
            assert!(trimmed.contains("\": "), "bad line: {line}");
        }
        let trimmed = last.trim();
        assert!(trimmed.starts_with('"'), "bad line: {last}");
        assert!(!trimmed.ends_with(','), "bad line: {last}");
        assert!(trimmed.contains("\": "), "bad line: {last}");
    }

    #[test]
    fn counters_track_ticks_and_events() {
        let mut state = BenchmarkState::new(15, PathBuf::from("out.json"), None, None);
        state.record_tick(true, Duration::from_micros(80));
        state.record_tick(false, Duration::from_micros(40));
        state.record_tick(true, Duration::from_micros(120));
        state.record_event(Duration::from_micros(200));
        assert_eq!(state.tick_count, 3);
        assert_eq!(state.foreground_tick_samples, 2);
        assert_eq!(state.foreground_samples, 3);
        assert_eq!(state.resolve_count, 3);
        assert_eq!(state.resolve_total_ns, 400_000);
        assert_eq!(state.resolve_max_ns, 200_000);
        assert_eq!(state.out_path(), Path::new("out.json"));
    }

    #[test]
    fn tray_ready_keeps_first_measurement_only() {
        let mut state = BenchmarkState::new(15, PathBuf::from("out.json"), None, None);
        state.note_tray_ready(Some(40.0));
        state.note_tray_ready(Some(99.0));
        assert_eq!(state.tray_ready_ms, Some(40.0));

        let mut preset = BenchmarkState::new(15, PathBuf::from("out.json"), Some(12.0), Some(15.0));
        preset.note_tray_ready(Some(50.0));
        assert_eq!(preset.tray_ready_ms, Some(12.0));
        assert_eq!(preset.loop_ready_ms, Some(15.0));
    }

    #[test]
    fn due_check_follows_the_requested_duration() {
        let state = BenchmarkState::new(15, PathBuf::from("out.json"), None, None);
        assert!(!state.is_due(state.started));
        assert!(!state.is_due(state.started + Duration::from_millis(14_999)));
        assert!(state.is_due(state.started + Duration::from_secs(15)));
    }

    #[test]
    fn finish_computes_deltas_and_optional_resolution_stats() {
        let mut state = BenchmarkState::new(15, PathBuf::from("out.json"), Some(20.0), Some(25.0));
        state.record_tick(true, Duration::from_micros(100));
        state.record_tick(true, Duration::from_micros(300));
        // Simulate a 10 s window with exactly 5 ms (50 000 x 100 ns) of CPU.
        let ended_at = state.started + Duration::from_secs(10);
        let end_cpu_100ns = state.start_cpu_100ns + 50_000;
        let report = state.finish(
            ended_at,
            end_cpu_100ns,
            metrics::process_metrics(),
            BenchFlags {
                window_ok: true,
                tray_ok: false,
                hook_ok: true,
                session_notify_ok: true,
            },
        );
        assert_eq!(report.duration_s, 15);
        assert_eq!(report.tick_count, 2);
        assert_eq!(report.foreground_samples, 2);
        assert_eq!(report.foreground_resolve_avg_us, Some(200.0));
        assert_eq!(report.foreground_resolve_max_us, Some(300.0));
        assert!((report.actual_duration_s - 10.0).abs() < 1e-6);
        assert_eq!(report.cpu_delta_100ns, 50_000);
        assert!((report.cpu_percent_of_one_core - 0.05).abs() < 1e-9);
        assert!(report.exe_path.ends_with("stillontask.exe") || !report.exe_path.is_empty());
        assert!(report.exe_size_bytes > 0);

        let no_samples = BenchmarkState::new(1, PathBuf::from("out.json"), None, None);
        let ended_at = no_samples.started + Duration::from_secs(1);
        let end_cpu = no_samples.start_cpu_100ns;
        let report = no_samples.finish(
            ended_at,
            end_cpu,
            metrics::process_metrics(),
            BenchFlags::default(),
        );
        assert_eq!(report.foreground_resolve_avg_us, None);
        assert_eq!(report.foreground_resolve_max_us, None);
        assert_eq!(report.tray_ready_ms, None);
        assert_eq!(report.cpu_delta_100ns, 0);
        assert_eq!(report.cpu_percent_of_one_core, 0.0);
    }

    #[test]
    fn write_report_creates_missing_directories_and_the_json_file() {
        let dir = std::env::temp_dir().join(format!("sot-bench-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // Neither `dir` nor `nested` exists yet.
        let path = dir.join("nested").join("report.json");
        write_report(&path, &sample_report()).expect("write report");
        let written = std::fs::read_to_string(&path).expect("read back");
        assert!(written.contains("\"schema\": 1"));
        assert!(written.ends_with("}\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
