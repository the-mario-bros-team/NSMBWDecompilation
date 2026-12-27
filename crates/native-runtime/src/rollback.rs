//! Bounded deterministic input prediction and replay. Transport is caller-owned.
use crate::{GameSession, Input, SessionPhase, SessionTick};
use std::{collections::VecDeque, fmt};

pub trait RollbackMachine {
    type Snapshot;
    type Frame;
    fn seat_count(&self) -> usize;
    fn checkpoint(&self) -> Self::Snapshot;
    fn restore(&mut self, snapshot: &Self::Snapshot) -> Result<(), &'static str>;
    fn advance(&mut self, connected: u8, inputs: &[Input]) -> Result<Self::Frame, &'static str>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollbackError {
    Configuration,
    InvalidSeat,
    OutsideWindow,
    WindowFull,
    ConflictingInput,
    Simulation(&'static str),
}

impl fmt::Display for RollbackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Configuration => "rollback requires 2–4 seats and a window of 1–240 ticks",
            Self::InvalidSeat => "invalid or disconnected rollback seat",
            Self::OutsideWindow => "input tick is outside the pending rollback window",
            Self::WindowFull => "rollback window full; confirm earlier inputs before advancing",
            Self::ConflictingInput => "authoritative input conflicts with an earlier packet",
            Self::Simulation(reason) => reason,
        })
    }
}
impl std::error::Error for RollbackError {}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RollbackStats {
    pub corrections: u64,
    pub last_depth: usize,
    pub last_arrival_delay: u64,
}

struct Pending<M: RollbackMachine> {
    before: M::Snapshot,
    previous: [Input; 4],
    inputs: [Option<Input>; 4],
    connected: u8,
    output: M::Frame,
}

/// Frame zero is the supplied checkpoint. Frames remain speculative until all
/// connected seats have provided input. The confirmed stream is drained once.
pub struct Rollback<M: RollbackMachine> {
    machine: M,
    seats: usize,
    capacity: usize,
    base: u64,
    previous: [Input; 4],
    pending: VecDeque<Pending<M>>,
    stats: RollbackStats,
}

impl<M: RollbackMachine> Rollback<M> {
    pub fn new(machine: M, window: usize) -> Result<Self, RollbackError> {
        let seats = machine.seat_count();
        if !(2..=4).contains(&seats) || !(1..=240).contains(&window) {
            return Err(RollbackError::Configuration);
        }
        Ok(Self {
            machine,
            seats,
            capacity: window,
            base: 0,
            previous: [Input::default(); 4],
            pending: VecDeque::with_capacity(window),
            stats: RollbackStats::default(),
        })
    }

    pub fn machine(&self) -> &M {
        &self.machine
    }
    pub fn stats(&self) -> RollbackStats {
        self.stats
    }
    pub fn next_tick(&self) -> u64 {
        self.base + self.pending.len() as u64
    }
    pub fn confirmed_ticks(&self) -> u64 {
        self.base
    }
    pub fn latest(&self) -> Option<&M::Frame> {
        self.pending.back().map(|row| &row.output)
    }

    /// The mask is authoritative membership for this tick. A missing input
    /// predicts held movement only. One-shot actions are never repeated.
    pub fn push(
        &mut self,
        connected: u8,
        inputs: [Option<Input>; 4],
    ) -> Result<u64, RollbackError> {
        if connected == 0
            || connected >> self.seats != 0
            || inputs
                .iter()
                .enumerate()
                .any(|(seat, input)| input.is_some() && connected & (1 << seat) == 0)
        {
            return Err(RollbackError::InvalidSeat);
        }
        if self.pending.len() == self.capacity {
            return Err(RollbackError::WindowFull);
        }
        let tick = self.next_tick();
        let previous = self.pending.back().map_or(self.previous, |last| {
            predict(last.previous, last.inputs, last.connected)
        });
        let before = self.machine.checkpoint();
        let actual = predict(previous, inputs, connected);
        let output = match self.machine.advance(connected, &actual[..self.seats]) {
            Ok(frame) => frame,
            Err(reason) => {
                self.machine
                    .restore(&before)
                    .map_err(RollbackError::Simulation)?;
                return Err(RollbackError::Simulation(reason));
            }
        };
        self.pending.push_back(Pending {
            before,
            previous,
            inputs,
            connected,
            output,
        });
        Ok(tick)
    }

    /// Correct one missing input and replay the pending suffix if its
    /// prediction changed. Identical retransmissions are idempotent.
    pub fn receive(&mut self, tick: u64, seat: usize, input: Input) -> Result<(), RollbackError> {
        let index = tick
            .checked_sub(self.base)
            .and_then(|i| usize::try_from(i).ok())
            .filter(|&i| i < self.pending.len())
            .ok_or(RollbackError::OutsideWindow)?;
        let row = &self.pending[index];
        if seat >= self.seats || row.connected & (1 << seat) == 0 {
            return Err(RollbackError::InvalidSeat);
        }
        if let Some(old) = row.inputs[seat] {
            return if old == input {
                Ok(())
            } else {
                Err(RollbackError::ConflictingInput)
            };
        }
        let delay = self.next_tick() - tick - 1;
        let predicted = predict(row.previous, row.inputs, row.connected)[seat];
        if predicted == input {
            self.pending[index].inputs[seat] = Some(input);
        } else {
            let latest = self.machine.checkpoint();
            self.machine
                .restore(&row.before)
                .map_err(RollbackError::Simulation)?;
            let mut previous = row.previous;
            let mut replacement = Vec::with_capacity(self.pending.len() - index);
            for (offset, row) in self.pending.iter().skip(index).enumerate() {
                let mut inputs = row.inputs;
                if offset == 0 {
                    inputs[seat] = Some(input);
                }
                let before = self.machine.checkpoint();
                let actual = predict(previous, inputs, row.connected);
                let output = match self.machine.advance(row.connected, &actual[..self.seats]) {
                    Ok(frame) => frame,
                    Err(reason) => {
                        self.machine
                            .restore(&latest)
                            .map_err(RollbackError::Simulation)?;
                        return Err(RollbackError::Simulation(reason));
                    }
                };
                replacement.push(Pending {
                    before,
                    previous,
                    inputs,
                    connected: row.connected,
                    output,
                });
                previous = actual;
            }
            self.stats.last_depth = replacement.len();
            self.stats.corrections = self.stats.corrections.saturating_add(1);
            self.pending.truncate(index);
            self.pending.extend(replacement);
        }
        self.stats.last_arrival_delay = delay;
        Ok(())
    }

    /// Drain the contiguous authoritative prefix, including frames corrected
    /// by late input. Only this stream should reach audio and persistence.
    pub fn drain_confirmed(&mut self) -> Vec<(u64, M::Frame)> {
        let mut frames = Vec::new();
        while self.pending.front().is_some_and(|row| {
            row.inputs
                .iter()
                .enumerate()
                .all(|(seat, input)| row.connected & (1 << seat) == 0 || input.is_some())
        }) {
            let frame = self.pending.pop_front().unwrap();
            self.previous = predict(frame.previous, frame.inputs, frame.connected);
            frames.push((self.base, frame.output));
            self.base += 1;
        }
        frames
    }
}

fn predict(previous: [Input; 4], inputs: [Option<Input>; 4], connected: u8) -> [Input; 4] {
    std::array::from_fn(|seat| {
        if connected & (1 << seat) == 0 {
            return Input::default();
        }
        let held = previous[seat];
        inputs[seat].unwrap_or(Input {
            left: held.left,
            right: held.right,
            jump_held: held.jump_held,
            crouch: held.crouch,
            ..Input::default()
        })
    })
}

impl RollbackMachine for GameSession {
    type Snapshot = Vec<u8>;
    type Frame = Option<SessionTick>;

    fn seat_count(&self) -> usize {
        self.players.len()
    }
    fn checkpoint(&self) -> Vec<u8> {
        self.snapshot()
    }
    fn restore(&mut self, snapshot: &Vec<u8>) -> Result<(), &'static str> {
        *self = Self::from_snapshot(snapshot).map_err(|_| "invalid runtime rollback snapshot")?;
        Ok(())
    }
    fn advance(&mut self, connected: u8, inputs: &[Input]) -> Result<Self::Frame, &'static str> {
        if self.phase() != SessionPhase::Stage {
            return Ok(None);
        }
        self.configure_connected_seats(connected)?;
        self.tick(inputs).map(Some)
    }
}
