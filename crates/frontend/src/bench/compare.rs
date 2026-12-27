//! Compare completed benchmark reports using their original measurement scopes.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

struct Report {
    schema_version: u32,
    passed: bool,
    mode: String,
    unpaced: bool,
    timing_source: String,
    game_thread_fields: usize,
    avg_fps: Option<f64>,
    game_thread_fps: Option<f64>,
    p95: Option<f64>,
    p99: Option<f64>,
    ppc_instructions: Option<u64>,
    ppc_instructions_scope: Option<String>,
    audio_dropouts: Option<u64>,
    audio_playback_observed: Option<bool>,
}

impl Report {
    fn read(path: &Path) -> Result<Self, String> {
        std::fs::read(path)
            .map_err(|e| e.to_string())
            .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
            .and_then(|value| Self::parse(&value))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    fn parse(value: &Value) -> Result<Self, String> {
        macro_rules! field {
            ($name:ident) => {
                serde_json::from_value(value[stringify!($name)].clone())
                    .map_err(|error| format!("{}: {error}", stringify!($name)))?
            };
        }

        Ok(Self {
            schema_version: field!(schema_version),
            passed: field!(passed),
            mode: field!(mode),
            unpaced: field!(unpaced),
            timing_source: field!(timing_source),
            game_thread_fields: field!(game_thread_fields),
            avg_fps: field!(avg_fps),
            game_thread_fps: field!(game_thread_fps),
            p95: field!(p95),
            p99: field!(p99),
            ppc_instructions: field!(ppc_instructions),
            ppc_instructions_scope: field!(ppc_instructions_scope),
            audio_dropouts: field!(audio_dropouts),
            audio_playback_observed: field!(audio_playback_observed),
        })
    }

    fn ppc_per_field(&self) -> Option<f64> {
        let instructions = self.ppc_instructions?;
        (self.game_thread_fields != 0).then(|| instructions as f64 / self.game_thread_fields as f64)
    }

    fn measured_dropouts(&self) -> Option<u64> {
        self.audio_dropouts
            .filter(|_| self.audio_playback_observed == Some(true))
    }
}

fn compare(baseline: &Report, candidate: &Report) -> Result<Value, String> {
    if baseline.schema_version != 1 || candidate.schema_version != 1 {
        return Err("expected two schema_version 1 benchmark reports".into());
    }
    if !baseline.passed || !candidate.passed {
        return Err("both benchmark runs must have completed successfully".into());
    }
    if (
        baseline.mode.as_str(),
        baseline.unpaced,
        baseline.timing_source.as_str(),
    ) != (
        candidate.mode.as_str(),
        candidate.unpaced,
        candidate.timing_source.as_str(),
    ) {
        return Err("benchmark mode, pacing and timing source must match".into());
    }

    let same_counter = baseline.ppc_instructions.is_some()
        && candidate.ppc_instructions.is_some()
        && baseline.ppc_instructions_scope == candidate.ppc_instructions_scope;
    let same_length = baseline.game_thread_fields != 0
        && baseline.game_thread_fields == candidate.game_thread_fields;
    let mut metrics = serde_json::Map::new();
    let mut regressions = Vec::new();
    let mut missing_timing = Vec::new();
    for (name, before, after, higher, required) in [
        ("avg_fps", baseline.avg_fps, candidate.avg_fps, true, true),
        (
            "game_thread_fps",
            baseline.game_thread_fps,
            candidate.game_thread_fps,
            true,
            false,
        ),
        ("p95_ms", baseline.p95, candidate.p95, false, true),
        ("p99_ms", baseline.p99, candidate.p99, false, true),
        (
            "ppc_instructions_per_field",
            baseline.ppc_per_field(),
            candidate.ppc_per_field().filter(|_| same_counter),
            false,
            false,
        ),
        (
            "audio_dropouts",
            baseline.measured_dropouts().map(|n| n as f64),
            candidate
                .measured_dropouts()
                .filter(|_| same_length)
                .map(|n| n as f64),
            false,
            false,
        ),
    ] {
        let usable = |v: f64| v.is_finite() && if higher { v > 0.0 } else { v >= 0.0 };
        let before = before.filter(|&v| usable(v));
        let after = after.filter(|&v| usable(v));
        let delta = before.zip(after).map(|(before, after)| after - before);
        if delta.is_some_and(|delta| if higher { delta < 0.0 } else { delta > 0.0 }) {
            regressions.push(name);
        }
        if required && delta.is_none() {
            missing_timing.push(name);
        }
        let change_pct = delta
            .zip(before)
            .filter(|&(_, before)| before != 0.0)
            .map(|(delta, before)| (delta / before) * 100.0);
        metrics.insert(
            name.into(),
            json!({
                "baseline": before,
                "candidate": after,
                "delta": delta,
                "change_pct": change_pct,
            }),
        );
    }
    let ppc_reduction = metrics["ppc_instructions_per_field"]["change_pct"]
        .as_f64()
        .map(|pct| -pct);
    Ok(json!({
        "schema_version": 1,
        "passed": regressions.is_empty() && missing_timing.is_empty(),
        "metrics": metrics,
        "ppc_instructions": {
            "baseline": baseline.ppc_instructions,
            "candidate": candidate.ppc_instructions,
            "reduction_pct_per_field": ppc_reduction,
            "comparable_scope": same_counter,
        },
        "game_thread_fields": {
            "baseline": baseline.game_thread_fields,
            "candidate": candidate.game_thread_fields,
        },
        "regressions": regressions,
        "missing_timing": missing_timing,
    }))
}

pub(crate) fn run(args: impl Iterator<Item = OsString>) -> ExitCode {
    let paths: Vec<_> = args.map(PathBuf::from).collect();
    let [baseline, candidate] = paths.as_slice() else {
        eprintln!("usage: nsmbw-port --bench-compare <baseline.json> <candidate.json>");
        return ExitCode::from(2);
    };
    match Report::read(baseline).and_then(|baseline| compare(&baseline, &Report::read(candidate)?))
    {
        Ok(report) => {
            println!("{report:#}");
            if report["passed"] == true {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("benchmark comparison: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Report {
        Report::parse(&json!({
            "schema_version": 1, "passed": true,
            "mode": "headless", "unpaced": true,
            "timing_source": "completed_headless_fields", "game_thread_fields": 120,
            "avg_fps": 80.0, "game_thread_fps": 100.0, "p95": 11.0, "p99": 15.0,
            "ppc_instructions": 120_000, "ppc_instructions_scope": "port_guest_step_counter",
            "audio_dropouts": 0, "audio_playback_observed": true,
        }))
        .unwrap()
    }

    #[test]
    fn fps_and_frame_time_improvements_report_the_signed_deltas() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.avg_fps = Some(100.0);
        candidate.p95 = Some(10.0);
        candidate.p99 = Some(12.0);
        let report = compare(&baseline, &candidate).unwrap();
        assert_eq!(report["passed"], true);
        assert_eq!(report["metrics"]["avg_fps"]["change_pct"], 25.0);
        assert_eq!(report["metrics"]["p95_ms"]["delta"], -1.0);
        assert_eq!(report["metrics"]["p99_ms"]["delta"], -3.0);
    }

    #[test]
    fn regression_checks_include_latency_throughput_and_observed_dropouts() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.avg_fps = Some(75.0);
        candidate.game_thread_fps = Some(90.0);
        candidate.p99 = Some(16.0);
        candidate.audio_dropouts = Some(1);
        let report = compare(&baseline, &candidate).unwrap();
        assert_eq!(report["passed"], false);
        assert_eq!(
            report["regressions"],
            json!(["avg_fps", "game_thread_fps", "p99_ms", "audio_dropouts"])
        );
        assert!(report["metrics"]["audio_dropouts"]["change_pct"].is_null());
    }

    #[test]
    fn instruction_reduction_uses_guest_steps_per_game_field() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.game_thread_fields = 240;
        candidate.ppc_instructions = Some(180_000);
        let report = compare(&baseline, &candidate).unwrap();
        assert_eq!(report["passed"], true);
        assert_eq!(report["ppc_instructions"]["candidate"], 180_000);
        assert_eq!(report["ppc_instructions"]["reduction_pct_per_field"], 25.0);
        assert!(report["metrics"]["audio_dropouts"]["delta"].is_null());
    }

    #[test]
    fn different_ppc_accounting_scopes_are_not_compared() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.ppc_instructions_scope = Some("other".to_owned());
        let report = compare(&baseline, &candidate).unwrap();
        assert_eq!(report["ppc_instructions"]["comparable_scope"], false);
        assert!(report["ppc_instructions"]["reduction_pct_per_field"].is_null());
    }

    #[test]
    fn older_reports_preserve_comparison_without_inventing_missing_counts() {
        let baseline = Report::parse(&json!({
            "schema_version": 1, "passed": true, "mode": "headless", "unpaced": true,
            "timing_source": "completed_headless_fields", "game_thread_fields": 120,
            "avg_fps": 80.0, "p95": 11.0, "p99": 15.0,
            "audio_dropouts": 0, "audio_output_active": true,
        }))
        .unwrap();
        let report = compare(&baseline, &sample()).unwrap();
        assert_eq!(report["passed"], true);
        assert!(report["ppc_instructions"]["baseline"].is_null());
        assert!(report["metrics"]["audio_dropouts"]["delta"].is_null());
    }

    #[test]
    fn a_missing_or_invalid_required_timing_fails_the_gate() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.avg_fps = Some(0.0);
        candidate.p95 = None;
        let report = compare(&baseline, &candidate).unwrap();
        assert_eq!(report["passed"], false);
        assert_eq!(report["missing_timing"], json!(["avg_fps", "p95_ms"]));
    }

    #[test]
    fn failed_runs_and_incompatible_timing_settings_are_rejected() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.passed = false;
        assert!(compare(&baseline, &candidate)
            .unwrap_err()
            .contains("successfully"));
        candidate.passed = true;
        candidate.unpaced = false;
        assert!(compare(&baseline, &candidate)
            .unwrap_err()
            .contains("pacing"));
    }

    #[test]
    fn an_unknown_benchmark_schema_is_rejected() {
        let baseline = sample();
        let mut candidate = sample();
        candidate.schema_version = 2;
        assert!(compare(&baseline, &candidate)
            .unwrap_err()
            .contains("schema_version"));
    }
}
