//! Compact fixed-tick input recordings for one to four players.
use crate::Input;
use std::fmt;

const MAGIC: &[u8; 4] = b"NIRP";
const VERSION: u8 = 1;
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

/// A complete tick stream. Only changes in packed input are stored.
/// Repeated buttons are held until the next record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartyReplay {
    players: u8,
    ticks: u32,
    changes: Vec<Change>,
    digests: Option<ReplayDigests>,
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
        })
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
        out.extend([VERSION, self.players, u8::from(self.digests.is_some()), 0]);
        out.extend(self.ticks.to_le_bytes());
        for change in &self.changes {
            out.extend(change.tick.to_le_bytes());
            for mask in &change.buttons[..usize::from(self.players)] {
                out.extend(mask.to_le_bytes());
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
        if head[4] != VERSION {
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
