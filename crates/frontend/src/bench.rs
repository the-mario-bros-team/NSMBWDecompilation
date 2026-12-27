//! Opt-in game run timing. BenchmarkSamples start at the first field's work and
//! end at actual completions, rather than the nominal frame deadlines.

use std::path::Path;
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

use serde_json::{json, Value};

const BUDGET: Duration = Duration::from_micros(16_700);

use crate::{emu::BenchmarkGame, perf::BenchmarkSamples};

mod compare;
pub(crate) use compare::run as compare_reports;

#[derive(Default)]
pub(crate) struct Assertions {
    pub min_fps: Option<f64>,
    pub zero_dropouts: bool,
}

impl Assertions {
    pub fn enabled(&self) -> bool {
        self.min_fps.is_some() || self.zero_dropouts
    }

    pub fn failures(&self, run: &Run) -> Vec<String> {
        let mut failures = Vec::new();
        if let Some(min) = self.min_fps {
            match run.output.fps() {
                Some(fps) if fps >= min => (),
                Some(fps) => failures.push(format!(
                    "measured {fps:.3} FPS, below the {min} FPS minimum"
                )),
                None => failures.push("minimum FPS: no field timings were measured".into()),
            }
        }
        if self.zero_dropouts {
            if !run.game.audio_playback_observed {
                failures.push("zero audio dropouts: audio playback was not measured".into());
            } else if run.game.audio_dropouts != 0 {
                failures.push(format!(
                    "measured {} audio dropouts, expected zero",
                    run.game.audio_dropouts
                ));
            }
        }
        failures
    }
}

pub(crate) struct Run {
    headless: bool,
    unpaced: bool,
    pub output: BenchmarkSamples,
    pub game: BenchmarkGame,
}

impl Run {
    pub(crate) fn new(headless: bool, unpaced: bool) -> Self {
        Self {
            headless,
            unpaced,
            output: BenchmarkSamples::default(),
            game: BenchmarkGame::default(),
        }
    }

    fn report(&mut self, error: Option<&str>) -> Value {
        let [p50, p95, p99, max_ms] = self.output.stats();
        json!({
            "schema_version": 1,
            "passed": error.is_none(),
            "error": error,
            "mode": if self.headless { "headless" } else { "windowed" },
            "unpaced": self.unpaced,
            "timing_source": if self.headless { "completed_headless_fields" } else { "native_window_presents" },
            "frame_budget_ms": BUDGET.as_secs_f64() * 1000.0,
            "fields": self.output.times.len(),
            "elapsed_ms": self.output.elapsed.as_secs_f64() * 1000.0,
            "p50": p50,
            "p95": p95,
            "p99": p99,
            "max_ms": max_ms,
            "fields_over_16_7ms": self.output.times.iter().filter(|&&duration| duration > BUDGET).count(),
            "avg_fps": self.output.fps(),
            "game_thread_fields": self.game.fields.times.len(),
            "game_thread_fps": self.game.fields.fps(),
            "audio_output_active": self.game.audio_output_active,
            "audio_playback_observed": self.game.audio_playback_observed,
            "audio_dropouts": self.game.audio_dropouts,
            "native_bodies_run": self.game.native_bodies_run,
            "native_bodies_scope": "direct_and_committed_accounted_game_bodies",
            "ppc_instructions": self.game.ppc_instructions,
            "ppc_instructions_scope": "port_guest_step_counter",
            "fpu_off_skips": self.game.fpu_off_skips,
            "fpu_off_skips_observed": self.game.fpu_off_skips_observed,
        })
    }

    pub(crate) fn write(
        &mut self,
        path: &Path,
        error: Option<&str>,
        assertions: &Assertions,
    ) -> Result<(), String> {
        let mut report = self.report(error);
        if assertions.enabled() {
            report["assertions"] = json!({
                "minimum_fps": assertions.min_fps,
                "zero_audio_dropouts": assertions.zero_dropouts,
            });
        }
        let json = format!("{report:#}\n");
        std::fs::write(path, json).map_err(|e| format!("--bench-json {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn measured_run(interval: Duration) -> Run {
        let start = Instant::now();
        let mut run = Run::new(true, false);
        run.output.record(start, start + interval);
        run
    }

    #[test]
    fn exact_fps_threshold_passes() {
        let run = measured_run(Duration::from_millis(20));
        let assertions = Assertions {
            min_fps: Some(50.0),
            zero_dropouts: false,
        };
        assert!(assertions.failures(&run).is_empty());
    }

    #[test]
    fn minimum_fps_uses_completed_output_fields() {
        let mut run = measured_run(Duration::from_millis(20));
        let start = Instant::now();
        run.game
            .fields
            .record(start, start + Duration::from_millis(10));
        let assertions = Assertions {
            min_fps: Some(60.0),
            zero_dropouts: false,
        };
        assert_eq!(
            assertions.failures(&run),
            ["measured 50.000 FPS, below the 60 FPS minimum"]
        );
    }

    #[test]
    fn no_elapsed_timing_cannot_pass_the_fps_gate() {
        let run = measured_run(Duration::ZERO);
        let assertions = Assertions {
            min_fps: Some(1.0),
            zero_dropouts: false,
        };
        assert_eq!(
            assertions.failures(&run),
            ["minimum FPS: no field timings were measured"]
        );
    }

    #[test]
    fn opening_an_audio_device_without_playback_is_insufficient() {
        let mut run = Run::new(true, false);
        run.game.audio_output_active = true;
        let assertions = Assertions {
            min_fps: None,
            zero_dropouts: true,
        };
        assert_eq!(
            assertions.failures(&run),
            ["zero audio dropouts: audio playback was not measured"]
        );
    }

    #[test]
    fn observed_playback_with_zero_dropouts_passes() {
        let mut run = Run::new(true, false);
        run.game.audio_playback_observed = true;
        let assertions = Assertions {
            min_fps: None,
            zero_dropouts: true,
        };
        assert!(assertions.failures(&run).is_empty());
    }

    #[test]
    fn fps_and_dropout_failures_are_both_reported() {
        let mut run = measured_run(Duration::from_millis(20));
        run.game.audio_playback_observed = true;
        run.game.audio_dropouts = 1;
        let assertions = Assertions {
            min_fps: Some(60.0),
            zero_dropouts: true,
        };
        assert_eq!(
            assertions.failures(&run),
            [
                "measured 50.000 FPS, below the 60 FPS minimum",
                "measured 1 audio dropouts, expected zero"
            ]
        );
    }

    #[test]
    fn percentiles_use_nearest_rank_with_a_retained_tail() {
        let mut values = BenchmarkSamples::default();
        let start = Instant::now();
        let mut now = start;
        for ms in (1..=100).rev() {
            now += Duration::from_millis(ms);
            values.record(start, now);
        }
        assert_eq!(
            values.stats(),
            [Some(50.0), Some(95.0), Some(99.0), Some(100.0)]
        );
    }

    #[test]
    fn no_samples_report_unknown_rates_and_percentiles() {
        let result = Run::new(false, false).report(Some("window creation failed"));
        assert_eq!(result["passed"], false);
        assert_eq!(result["error"], "window creation failed");
        for key in ["p50", "p95", "p99", "max_ms", "avg_fps", "game_thread_fps"] {
            assert!(result[key].is_null(), "{key}");
        }
    }

    #[test]
    fn consumer_and_game_rates_use_distinct_completion_clocks() {
        let start = Instant::now();
        let mut run = Run::new(false, false);
        for ms in [10, 20, 30, 40] {
            run.game
                .fields
                .record(start, start + Duration::from_millis(ms));
        }
        for ms in [20, 40] {
            run.output.record(start, start + Duration::from_millis(ms));
        }
        run.game.audio_output_active = true;
        run.game.audio_dropouts = 2;
        run.game.native_bodies_run = 300;
        run.game.ppc_instructions = 10_200;
        run.game.fpu_off_skips = 3;
        let result = run.report(None);
        assert_eq!(result["mode"], "windowed");
        assert_eq!(result["timing_source"], "native_window_presents");
        assert_eq!(result["avg_fps"], 50.0);
        assert_eq!(result["game_thread_fps"], 100.0);
        assert_eq!(result["fields"], 2);
        assert_eq!(result["game_thread_fields"], 4);
        assert_eq!(result["audio_output_active"], true);
        assert_eq!(result["audio_dropouts"], 2);
        assert_eq!(result["native_bodies_run"], 300);
        assert_eq!(result["ppc_instructions"], 10_200);
        assert_eq!(result["ppc_instructions_scope"], "port_guest_step_counter");
        assert_eq!(result["fpu_off_skips"], 3);
    }

    #[test]
    fn a_field_equal_to_the_budget_is_on_time() {
        let start = Instant::now();
        let mut run = Run::new(true, true);
        run.output.record(start, start + BUDGET);
        run.output
            .record(start, start + BUDGET * 2 + Duration::from_nanos(1));
        let result = run.report(None);
        assert_eq!(result["unpaced"], true);
        assert_eq!(result["fields_over_16_7ms"], 1);
        assert_eq!(result["timing_source"], "completed_headless_fields");
    }
}
