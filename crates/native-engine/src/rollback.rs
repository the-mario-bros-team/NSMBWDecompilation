//! Native-engine adapter for the runtime's transport-independent rollback.
use crate::{EngineFrame, EngineSnapshot, NativeEngine};
use native_audio::confirmed::ConfirmedAudio;
use native_runtime::{
    rollback::{Rollback, RollbackError, RollbackMachine, RollbackStats},
    Input,
};
use native_ui::screens::Screen;

impl RollbackMachine for NativeEngine {
    type Snapshot = EngineSnapshot;
    type Frame = EngineFrame;

    fn seat_count(&self) -> usize {
        self.session().players.len()
    }
    fn checkpoint(&self) -> EngineSnapshot {
        self.snapshot()
    }
    fn restore(&mut self, snapshot: &EngineSnapshot) -> Result<(), &'static str> {
        self.load_snapshot(snapshot)
            .map_err(|_| "invalid engine rollback snapshot")
    }
    fn advance(&mut self, connected: u8, inputs: &[Input]) -> Result<EngineFrame, &'static str> {
        if self.screen().screen == Screen::Stage {
            self.session.configure_connected_seats(connected)?;
        }
        self.tick(None, inputs).map_err(|error| match error {
            crate::EngineError::Stage(reason) => reason,
            _ => "engine rejected rollback tick",
        })
    }
}

pub struct NativeRollback {
    timeline: Rollback<NativeEngine>,
    audio: ConfirmedAudio,
}

impl NativeRollback {
    pub fn new(engine: NativeEngine, window: usize) -> Result<Self, RollbackError> {
        if engine.screen().screen != Screen::Stage || engine.demo_tick().is_some() {
            return Err(RollbackError::Simulation(
                "rollback requires an active course with live inputs",
            ));
        }
        Ok(Self {
            timeline: Rollback::new(engine, window)?,
            audio: ConfirmedAudio::default(),
        })
    }

    pub fn engine(&self) -> &NativeEngine {
        self.timeline.machine()
    }
    pub fn stats(&self) -> RollbackStats {
        self.timeline.stats()
    }

    pub fn push(
        &mut self,
        connected: u8,
        inputs: [Option<Input>; 4],
    ) -> Result<u64, RollbackError> {
        self.timeline.push(connected, inputs)
    }

    pub fn receive(&mut self, tick: u64, seat: usize, input: Input) -> Result<(), RollbackError> {
        self.timeline.receive(tick, seat, input)
    }

    /// Speculative visuals may be rendered immediately. Audio and committed
    /// saves are delivered only by `drain_confirmed`.
    pub fn preview(&self) -> Option<EngineFrame> {
        let mut frame = self.timeline.latest()?.clone();
        frame.pcm.fill([0, 0]);
        frame.cues.clear();
        frame.committed_save = None;
        let stats = self.stats();
        frame
            .ui
            .texts
            .push(native_ui::hud::HudRenderer::rollback_status(
                stats.last_arrival_delay,
                stats.corrections,
                stats.last_depth,
            ));
        Some(frame)
    }

    pub fn drain_confirmed(&mut self) -> Vec<(u64, EngineFrame)> {
        self.timeline
            .drain_confirmed()
            .into_iter()
            .filter(|(tick, _)| self.audio.accept(*tick))
            .collect()
    }
}
