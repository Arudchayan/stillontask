//! Command-line parsing for the GUI-subsystem binary.
//!
//! Supported: `--benchmark [seconds]`, `--out <json_path>`, `--log <path>`, and
//! `--autostart` (accepted and ignored in normal mode). Unknown arguments are
//! ignored so future flags never break older launchers.

use std::path::PathBuf;

pub const DEFAULT_BENCHMARK_SECONDS: u64 = 15;
pub const MAX_BENCHMARK_SECONDS: u64 = 86_400;
pub const DEFAULT_BENCHMARK_OUT: &str = "stillontask-benchmark.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BenchmarkArgs {
    pub seconds: u64,
    pub out_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cli {
    pub benchmark: Option<BenchmarkArgs>,
    pub log_path: Option<PathBuf>,
}

/// Parses arguments without the program name. Errors are user input errors
/// (the process exits with code 2 and writes nothing, since it has no console).
pub fn parse_args(args: &[String]) -> Result<Cli, String> {
    let mut benchmark_requested = false;
    let mut seconds = DEFAULT_BENCHMARK_SECONDS;
    let mut out_path: Option<PathBuf> = None;
    let mut log_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        match arg {
            "--benchmark" => {
                benchmark_requested = true;
                // Optional numeric value; a following option keeps the default.
                if let Some(next) = args.get(i + 1)
                    && !next.starts_with("--")
                {
                    seconds = next
                        .parse::<u64>()
                        .map_err(|_| format!("invalid --benchmark seconds: {next}"))?;
                    i += 1;
                }
            }
            "--out" => {
                let next = args
                    .get(i + 1)
                    .ok_or_else(|| "--out requires a path".to_owned())?;
                out_path = Some(PathBuf::from(next));
                i += 1;
            }
            "--log" => {
                let next = args
                    .get(i + 1)
                    .ok_or_else(|| "--log requires a path".to_owned())?;
                log_path = Some(PathBuf::from(next));
                i += 1;
            }
            "--autostart" => {}
            _ => {}
        }
        i += 1;
    }

    let benchmark = if benchmark_requested {
        if seconds == 0 || seconds > MAX_BENCHMARK_SECONDS {
            return Err(format!(
                "--benchmark seconds must be between 1 and {MAX_BENCHMARK_SECONDS}"
            ));
        }
        Some(BenchmarkArgs {
            seconds,
            out_path: out_path.unwrap_or_else(|| PathBuf::from(DEFAULT_BENCHMARK_OUT)),
        })
    } else {
        None
    };

    Ok(Cli {
        benchmark,
        log_path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn no_args_is_normal_mode_without_logging() {
        assert_eq!(parse_args(&[]).expect("parse"), Cli::default());
    }

    #[test]
    fn benchmark_with_explicit_seconds_and_out_path() {
        let cli =
            parse_args(&args(&["--benchmark", "30", "--out", r"C:\Temp\sot.json"])).expect("parse");
        assert_eq!(
            cli.benchmark,
            Some(BenchmarkArgs {
                seconds: 30,
                out_path: PathBuf::from(r"C:\Temp\sot.json"),
            })
        );
        assert_eq!(cli.log_path, None);
    }

    #[test]
    fn benchmark_without_seconds_uses_default() {
        let cli = parse_args(&args(&["--benchmark", "--out", "b.json"])).expect("parse");
        assert_eq!(
            cli.benchmark,
            Some(BenchmarkArgs {
                seconds: DEFAULT_BENCHMARK_SECONDS,
                out_path: PathBuf::from("b.json"),
            })
        );

        let trailing = parse_args(&args(&["--out", "b.json", "--benchmark"])).expect("parse");
        assert_eq!(
            trailing.benchmark.expect("benchmark").seconds,
            DEFAULT_BENCHMARK_SECONDS
        );
    }

    #[test]
    fn benchmark_without_out_uses_default_file() {
        let cli = parse_args(&args(&["--benchmark", "5"])).expect("parse");
        assert_eq!(
            cli.benchmark.expect("benchmark").out_path,
            PathBuf::from(DEFAULT_BENCHMARK_OUT)
        );
    }

    #[test]
    fn benchmark_rejects_zero_non_numeric_and_absurd_durations() {
        assert!(parse_args(&args(&["--benchmark", "0"])).is_err());
        assert!(parse_args(&args(&["--benchmark", "abc"])).is_err());
        assert!(parse_args(&args(&["--benchmark", "-5"])).is_err());
        assert!(parse_args(&args(&["--benchmark", "86401"])).is_err());
        assert!(parse_args(&args(&["--benchmark", "86400"])).is_ok());
    }

    #[test]
    fn log_and_autostart_and_unknown_flags() {
        let cli = parse_args(&args(&[
            "--autostart",
            "--log",
            r"C:\Temp\sot.log",
            "--future-flag",
            "value",
        ]))
        .expect("parse");
        assert_eq!(cli.benchmark, None);
        assert_eq!(cli.log_path, Some(PathBuf::from(r"C:\Temp\sot.log")));
    }

    #[test]
    fn missing_values_for_out_or_log_are_errors() {
        assert!(parse_args(&args(&["--out"])).is_err());
        assert!(parse_args(&args(&["--benchmark", "--out"])).is_err());
        assert!(parse_args(&args(&["--log"])).is_err());
    }
}
