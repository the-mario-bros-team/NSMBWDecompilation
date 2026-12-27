//! Optional local prediction for a deterministic simulation. The TCP session
//! itself runs confirmed lockstep. A client can use this history to advance a
//! preview before the authoritative rows arrive. Keep effects outside the step
//! function: corrections can execute a step more than once.
//!
//! Each checkpoint must be an independent clone, including simulation RNG.
//! Start a new history on roster changes. A reconnect replaces the history
//! with the host's state and the inputs immediately preceding that field.

use hle_ios::{bt::REMOTES, wiimote::Input};
use std::collections::VecDeque;

pub type Row = [Input; REMOTES];
pub type Samples = [Option<Input>; REMOTES];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidConfig,
    InvalidInput,
    UnknownField,
    ConflictingInput,
    /// The oldest field still lacks authoritative input. Pause for the
    /// missing samples or resync from a new checkpoint.
    WindowFull,
}

struct Field<S> {
    before: S,
    samples: Samples,
    used: Row,
}

pub struct Rollback<S, F> {
    players: usize,
    capacity: usize,
    next: u64,
    state: S,
    previous: Row,
    history: VecDeque<Field<S>>,
    step: F,
}

fn valid(input: Input) -> bool {
    (-1.0..=1.0).contains(&input.tilt)
}

fn resolve(samples: Samples, previous: Row) -> Row {
    std::array::from_fn(|s| samples[s].unwrap_or(previous[s]))
}

impl<S: Clone, F: Fn(&mut S, u64, Row)> Rollback<S, F> {
    /// The first `players` slots are active. Supply disconnected inputs for
    /// any vacant seats within that range. Missing inputs repeat the last one.
    pub fn new(
        players: usize,
        capacity: usize,
        first: u64,
        state: S,
        step: F,
    ) -> Result<Self, Error> {
        if !(2..=REMOTES).contains(&players) || !(1..=64).contains(&capacity) || first == u64::MAX {
            return Err(Error::InvalidConfig);
        }
        Ok(Self {
            players,
            capacity,
            next: first,
            state,
            previous: Row::default(),
            history: VecDeque::new(),
            step,
        })
    }

    pub fn state(&self) -> &S {
        &self.state
    }
    pub fn next_field(&self) -> u64 {
        self.next
    }

    pub fn advance(&mut self, samples: Samples) -> Result<Row, Error> {
        let next = self.next.checked_add(1).ok_or(Error::UnknownField)?;
        if samples[self.players..].iter().any(Option::is_some)
            || !samples.iter().flatten().copied().all(valid)
        {
            return Err(Error::InvalidInput);
        }
        if self.history.len() == self.capacity {
            if self
                .history
                .front()
                .is_some_and(|f| f.samples[..self.players].iter().any(Option::is_none))
            {
                return Err(Error::WindowFull);
            }
            if let Some(done) = self.history.pop_front() {
                self.previous = done.used;
            }
        }
        let previous = self.history.back().map_or(self.previous, |f| f.used);
        let used = resolve(samples, previous);
        self.history.push_back(Field {
            before: self.state.clone(),
            samples,
            used,
        });
        (self.step)(&mut self.state, self.next, used);
        self.next = next;
        Ok(used)
    }

    /// Confirm a single zero-based slot. Returns the number of replayed fields.
    /// Repeating a confirmation is harmless; changing it is a protocol error.
    pub fn confirm(&mut self, field: u64, slot: usize, input: Input) -> Result<usize, Error> {
        if slot >= self.players || !valid(input) {
            return Err(Error::InvalidInput);
        }
        let first = self.next - self.history.len() as u64;
        if !(first..self.next).contains(&field) {
            return Err(Error::UnknownField);
        }
        let i = (field - first) as usize;
        let entry = &mut self.history[i];
        let same =
            entry.used[slot] == input && entry.used[slot].tilt.to_bits() == input.tilt.to_bits();
        if entry.samples[slot].is_some() && !same {
            return Err(Error::ConflictingInput);
        }
        entry.samples[slot] = Some(input);
        if same {
            return Ok(0);
        }
        self.state = entry.before.clone();
        let mut previous = if i == 0 {
            self.previous
        } else {
            self.history[i - 1].used
        };
        for (offset, row) in self.history.iter_mut().skip(i).enumerate() {
            row.before = self.state.clone();
            row.used = resolve(row.samples, previous);
            (self.step)(&mut self.state, field + offset as u64, row.used);
            previous = row.used;
        }
        Ok(self.history.len() - i)
    }

    pub fn resync(&mut self, first: u64, state: S, previous: Row) -> Result<(), Error> {
        if first == u64::MAX
            || !previous.iter().copied().all(valid)
            || previous[self.players..]
                .iter()
                .any(|i| *i != Input::default())
        {
            return Err(Error::InvalidConfig);
        }
        self.history.clear();
        self.next = first;
        self.state = state;
        self.previous = previous;
        Ok(())
    }
}
