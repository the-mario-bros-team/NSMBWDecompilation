//! Opt-in game run timing. BenchmarkSamples start at the first field's work and
//! end at actual completions, rather than the nominal frame deadlines.

use std::path::Path;
use std::time::Duration;
#[cfg(test)]
use std::time::Instant;

use serde_json::{json, Value};

const BUDGET: Duration = Duration::from_micros(16_700);

use crate::{emu::BenchmarkGame, perf::BenchmarkSamples};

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
            "audio_dropouts": self.game.audio_dropouts,
            "native_bodies_run": self.game.native_bodies_run,
            "native_bodies_scope": "direct_and_committed_accounted_game_bodies",
            "fpu_off_skips": self.game.fpu_off_skips,
        })
    }

    pub(crate) fn write(&mut self, path: &Path, error: Option<&str>) -> Result<(), String> {
        let json = format!("{:#}\n", self.report(error));
        std::fs::write(path, json).map_err(|e| format!("--bench-json {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
