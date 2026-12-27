//! Compact fixed-tick input recordings for one to four players.
use crate::Input;
use std::fmt;

const MAGIC: &[u8; 4] = b"NIRP";
const LEGACY_VERSION: u8 = 1;
const TRACED_VERSION: u8 = 2;
const HEADER: usize = 12;
const DIGEST_BYTES: usize = 24;
const INPUT_MASK: u16 = 0x01ff;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplayDigests {
    pub initial_state: u64,
    pub final_state: u64,
    pub frames: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplayError {
    InvalidHeader,
    UnsupportedVersion(u8),
    InvalidParty,
    InvalidRecords,
    TooManyTicks,
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidHeader => f.write_str("invalid replay header"),
            Self::UnsupportedVersion(version) => write!(f, "unsupported replay version {version}"),
            Self::InvalidParty => {
                f.write_str("replay expects the same party of one to four players each tick")
            }
            Self::InvalidRecords => f.write_str("invalid or noncanonical tick records"),
            Self::TooManyTicks => f.write_str("replay exceeds the 32-bit tick count"),
        }
    }
}
impl std::error::Error for ReplayError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    tick: u32,
    buttons: [u16; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Trace {
    seed: u64,
    outcomes: Vec<u64>,
}

/// A complete tick stream. Only changes in packed input are stored.
/// Repeated buttons are held until the next record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartyReplay {
    players: u8,
    ticks: u32,
    changes: Vec<Change>,
    digests: Option<ReplayDigests>,
    trace: Option<Trace>,
}

impl PartyReplay {
    pub fn new(players: u8) -> Result<Self, ReplayError> {
        if !(1..=4).contains(&players) {
            return Err(ReplayError::InvalidParty);
        }
        Ok(Self {
            players,
            ticks: 0,
            changes: Vec::new(),
            digests: None,
            trace: None,
        })
    }

    pub fn with_seed(players: u8, seed: u64) -> Result<Self, ReplayError> {
        let mut tape = Self::new(players)?;
        tape.trace = Some(Trace {
            seed,
            outcomes: Vec::new(),
        });
        Ok(tape)
    }

    pub fn seed(&self) -> Option<u64> {
        self.trace.as_ref().map(|trace| trace.seed)
    }

    pub fn outcome_at(&self, tick: u32) -> Option<u64> {
        self.trace.as_ref()?.outcomes.get(tick as usize).copied()
    }

    pub fn players(&self) -> u8 {
        self.players
    }

    pub fn ticks(&self) -> u32 {
        self.ticks
    }

    pub fn digests(&self) -> Option<ReplayDigests> {
        self.digests
    }

    pub fn set_digests(&mut self, digests: ReplayDigests) {
        self.digests = Some(digests);
    }

    pub fn push(&mut self, inputs: &[Input]) -> Result<(), ReplayError> {
        if self.trace.is_some() {
            return Err(ReplayError::InvalidRecords);
        }
        self.push_inputs(inputs)
    }

    pub fn push_traced(&mut self, inputs: &[Input], outcome: u64) -> Result<(), ReplayError> {
        if self.trace.is_none() {
            return Err(ReplayError::InvalidRecords);
        }
        self.push_inputs(inputs)?;
        self.trace.as_mut().unwrap().outcomes.push(outcome);
        Ok(())
    }

    fn push_inputs(&mut self, inputs: &[Input]) -> Result<(), ReplayError> {
        if inputs.len() != usize::from(self.players) {
            return Err(ReplayError::InvalidParty);
        }
        let next = self.ticks.checked_add(1).ok_or(ReplayError::TooManyTicks)?;
        let mut buttons = [0; 4];
        for (mask, &input) in buttons.iter_mut().zip(inputs) {
            *mask = pack(input);
        }
        if self
            .changes
            .last()
            .is_none_or(|last| last.buttons != buttons)
        {
            self.changes.push(Change {
                tick: self.ticks,
                buttons,
            });
        }
        self.ticks = next;
        self.digests = None;
        Ok(())
    }

    /// Slots outside the recorded party are neutral.
    pub fn input_at(&self, tick: u32) -> Option<[Input; 4]> {
        if tick >= self.ticks {
            return None;
        }
        let index = self.changes.partition_point(|change| change.tick <= tick);
        Some(self.changes[index - 1].buttons.map(unpack))
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        let version = if self.trace.is_some() {
            TRACED_VERSION
        } else {
            LEGACY_VERSION
        };
        out.extend([version, self.players, u8::from(self.digests.is_some()), 0]);
        out.extend(self.ticks.to_le_bytes());
        if let Some(trace) = &self.trace {
            out.extend(trace.seed.to_le_bytes());
        }
        for change in &self.changes {
            out.extend(change.tick.to_le_bytes());
            for mask in &change.buttons[..usize::from(self.players)] {
                out.extend(mask.to_le_bytes());
            }
        }
        if let Some(trace) = &self.trace {
            for outcome in &trace.outcomes {
                out.extend(outcome.to_le_bytes());
            }
        }
        if let Some(digests) = self.digests {
            for value in [digests.initial_state, digests.final_state, digests.frames] {
                out.extend(value.to_le_bytes());
            }
        }
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ReplayError> {
        let Some((head, data)) = bytes.split_first_chunk::<HEADER>() else {
            return Err(ReplayError::InvalidHeader);
        };
        if &head[..4] != MAGIC || head[6] > 1 || head[7] != 0 {
            return Err(ReplayError::InvalidHeader);
        }
        if !matches!(head[4], LEGACY_VERSION | TRACED_VERSION) {
            return Err(ReplayError::UnsupportedVersion(head[4]));
        }
        let mut tape = Self::new(head[5])?;
        tape.ticks = u32::from_le_bytes(head[8..12].try_into().unwrap());
        let mut data = data;
        if head[6] == 1 {
            let (records, seal) = data
                .split_last_chunk::<DIGEST_BYTES>()
                .ok_or(ReplayError::InvalidRecords)?;
            let word = |i| u64::from_le_bytes(seal[i..i + 8].try_into().unwrap());
            tape.digests = Some(ReplayDigests {
                initial_state: word(0),
                final_state: word(8),
                frames: word(16),
            });
            data = records;
        }
        if head[4] == TRACED_VERSION {
            let (seed, after_seed) = data
                .split_first_chunk::<8>()
                .ok_or(ReplayError::InvalidRecords)?;
            let trace_bytes = usize::try_from(tape.ticks)
                .ok()
                .and_then(|ticks| ticks.checked_mul(8))
                .ok_or(ReplayError::InvalidRecords)?;
            let record_len = after_seed
                .len()
                .checked_sub(trace_bytes)
                .ok_or(ReplayError::InvalidRecords)?;
            let (records, trace) = after_seed.split_at(record_len);
            tape.trace = Some(Trace {
                seed: u64::from_le_bytes(*seed),
                outcomes: trace
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|x| u64::from_le_bytes(*x))
                    .collect(),
            });
            data = records;
        }
        let record_bytes = 4 + 2 * usize::from(tape.players);
        if !data.len().is_multiple_of(record_bytes) || data.is_empty() != (tape.ticks == 0) {
            return Err(ReplayError::InvalidRecords);
        }
        for row in data.chunks_exact(record_bytes) {
            let tick = u32::from_le_bytes(row[..4].try_into().unwrap());
            let mut buttons = [0; 4];
            for (slot, word) in buttons.iter_mut().zip(row[4..].as_chunks::<2>().0) {
                *slot = u16::from_le_bytes(*word);
            }
            if tick >= tape.ticks
                || buttons.iter().any(|bits| bits & !INPUT_MASK != 0)
                || tape.changes.last().map_or(tick != 0, |last| {
                    last.tick >= tick || last.buttons == buttons
                })
            {
                return Err(ReplayError::InvalidRecords);
            }
            tape.changes.push(Change { tick, buttons });
        }
        Ok(tape)
    }
}

fn pack(input: Input) -> u16 {
    let Input {
        left,
        right,
        jump,
        jump_held,
        crouch,
        ground_pound,
        spin,
        bubble,
        interact,
    } = input;
    [
        left,
        right,
        jump,
        jump_held,
        crouch,
        ground_pound,
        spin,
        bubble,
        interact,
    ]
    .into_iter()
    .enumerate()
    .fold(0, |bits, (index, down)| bits | (u16::from(down) << index))
}

fn unpack(bits: u16) -> Input {
    let pressed = |index: u32| (bits & (1u16 << index)) != 0_u16;
    Input {
        left: pressed(0),
        right: pressed(1),
        jump: pressed(2),
        jump_held: pressed(3),
        crouch: pressed(4),
        ground_pound: pressed(5),
        spin: pressed(6),
        bubble: pressed(7),
        interact: pressed(8),
    }
}

#[cfg(test)]
mod trace_tests {
    use super::*;

    fn input() -> [Input; 4] {
        [
            Input {
                interact: true,
                ..Input::default()
            },
            Input {
                spin: true,
                ..Input::default()
            },
            Input {
                left: true,
                ..Input::default()
            },
            Input {
                jump: true,
                ..Input::default()
            },
        ]
    }

    fn tape() -> PartyReplay {
        let mut tape = PartyReplay::with_seed(4, 0xffee_abcd_1234_5678).unwrap();
        tape.push_traced(&input(), 19).unwrap();
        tape.push_traced(&input(), 53).unwrap();
        tape.set_digests(ReplayDigests {
            initial_state: 1,
            final_state: 2,
            frames: 3,
        });
        tape
    }

    #[test]
    fn traced_encoding_keeps_unsigned_seed_and_four_independent_inputs() {
        let tape = tape();
        let decoded = PartyReplay::from_bytes(&tape.to_bytes()).unwrap();
        assert_eq!(decoded.seed(), Some(0xffee_abcd_1234_5678));
        assert_eq!(decoded.input_at(1), Some(input()));
        assert_eq!(decoded.to_bytes(), tape.to_bytes());
    }

    #[test]
    fn trace_has_only_one_input_change_for_held_buttons() {
        let tape = tape();
        assert_eq!(
            tape.to_bytes().len(),
            HEADER + 8 + 12 + 2 * 8 + DIGEST_BYTES
        );
        assert_eq!(tape.outcome_at(0), Some(19));
        assert_eq!(tape.outcome_at(1), Some(53));
        assert_eq!(tape.outcome_at(2), None);
    }

    #[test]
    fn traces_do_not_remove_the_existing_aggregate_seal() {
        let tape = tape();
        let decoded = PartyReplay::from_bytes(&tape.to_bytes()).unwrap();
        assert_eq!(decoded.digests(), tape.digests());
    }

    #[test]
    fn legacy_encoding_keeps_v1_and_has_no_seed_or_outcomes() {
        let mut tape = PartyReplay::new(1).unwrap();
        tape.push(&input()[..1]).unwrap();
        let bytes = tape.to_bytes();
        assert_eq!(bytes[4], LEGACY_VERSION);
        let decoded = PartyReplay::from_bytes(&bytes).unwrap();
        assert_eq!((decoded.seed(), decoded.outcome_at(0)), (None, None));
    }

    #[test]
    fn empty_traced_tape_round_trips_its_seed() {
        let empty = PartyReplay::with_seed(1, 5).unwrap();
        let decoded = PartyReplay::from_bytes(&empty.to_bytes()).unwrap();
        assert_eq!(decoded, empty);
        assert_eq!(decoded.ticks(), 0);
    }

    #[test]
    fn traced_decoder_rejects_a_truncated_seed() {
        let empty = PartyReplay::with_seed(1, 5).unwrap().to_bytes();
        assert_eq!(
            PartyReplay::from_bytes(&empty[..HEADER + 7]),
            Err(ReplayError::InvalidRecords)
        );
    }

    #[test]
    fn traced_decoder_rejects_an_incomplete_outcome_section() {
        let mut tape = PartyReplay::with_seed(4, 5).unwrap();
        tape.push_traced(&input(), 77).unwrap();
        let mut data = tape.to_bytes();
        data.pop();
        assert_eq!(
            PartyReplay::from_bytes(&data),
            Err(ReplayError::InvalidRecords)
        );
    }

    #[test]
    fn trace_tick_count_is_bounded_by_bytes_before_allocation() {
        let mut bytes = tape().to_bytes();
        bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(
            PartyReplay::from_bytes(&bytes),
            Err(ReplayError::InvalidRecords)
        );
    }

    #[test]
    fn missing_outcome_or_wrong_party_size_leaves_the_recording_unchanged() {
        let mut tape = tape();
        let before = tape.clone();
        assert_eq!(tape.push(&input()), Err(ReplayError::InvalidRecords));
        assert_eq!(
            tape.push_traced(&input()[..2], 23),
            Err(ReplayError::InvalidParty)
        );
        assert_eq!(tape, before);
    }

    #[test]
    fn editing_one_outcome_does_not_shift_the_following_tick() {
        let mut bytes = tape().to_bytes();
        let outcomes = bytes.len() - DIGEST_BYTES - 16;
        bytes[outcomes] ^= 1;
        let decoded = PartyReplay::from_bytes(&bytes).unwrap();
        assert_eq!(decoded.outcome_at(0), Some(18));
        assert_eq!(decoded.outcome_at(1), Some(53));
        assert_eq!(decoded.input_at(0), Some(input()));
    }
}
