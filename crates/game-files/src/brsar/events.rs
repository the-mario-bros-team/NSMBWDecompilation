//! Bounded RSEQ DATA decoding. Operand widths and prefix order follow
//! doldecomp/ogws, nw4r/snd/snd_MmlParser.{h,cpp} (format reference).
//! Timed prefixes follow <https://www.mkwiiki.org/wiki/BRSEQ>.
use super::Sequence;
use crate::Error;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    Literal(i32),
    Random { min: i16, max: i16 },
    Variable(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Note {
        key: u8,
        velocity: u8,
        length: Operand,
    },
    Wait(Operand),
    Program(Operand),
    OpenTrack {
        track: u8,
        target: usize,
    },
    Jump(usize),
    Call(usize),
    /// Byte or signed word controller, preserving its MML opcode.
    Control {
        opcode: u8,
        value: Operand,
    },
    Tempo(Operand),
    LoopStart(Operand),
    LoopEnd,
    Return,
    Allocate(u16),
    Variable {
        opcode: u8,
        register: u8,
        value: Operand,
    },
    UserProc(Operand),
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub conditional: bool,
    /// Optional ramp time appended after the command operands.
    pub time: Option<Operand>,
    pub command: Command,
    /// Byte offset immediately after this event, before taking any branch.
    pub next: usize,
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn byte(&mut self) -> Option<u8> {
        let b = *self.data.get(self.pos)?;
        self.pos += 1;
        Some(b)
    }

    fn word(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes([self.byte()?, self.byte()?]))
    }

    fn target(&mut self) -> Option<usize> {
        let address = (usize::from(self.byte()?) << 16) | usize::from(self.word()?);
        (address < self.data.len()).then_some(address)
    }

    fn variable_length(&mut self) -> Option<i32> {
        let mut n = 0i32;
        for _ in 0..5 {
            let b = self.byte()?;
            n = n.checked_mul(128)?.checked_add(i32::from(b & 127))?;
            if b & 128 == 0 {
                return Some(n);
            }
        }
        None
    }

    fn event(&mut self) -> Option<Event> {
        let mut op = self.byte()?;
        let conditional = op == 0xa2;
        if conditional {
            op = self.byte()?;
        }
        let timed = if matches!(op, 0xa3..=0xa5) {
            let p = op;
            op = self.byte()?;
            p
        } else {
            0
        };
        let prefix = match op {
            0xa0 | 0xa1 => {
                let p = op;
                op = self.byte()?;
                p
            }
            _ => 0,
        };
        let argument = |c: &mut Self| {
            Some(match prefix {
                0xa0 => Operand::Random {
                    min: c.word()? as i16,
                    max: c.word()? as i16,
                },
                0xa1 => Operand::Variable(c.byte()?),
                _ => Operand::Literal(match op {
                    0..=0x81 => c.variable_length()?,
                    0xc3 | 0xc4 => i32::from(c.byte()? as i8),
                    0xb0..=0xdf => i32::from(c.byte()?),
                    _ => i32::from(c.word()? as i16),
                }),
            })
        };
        let command = match op {
            0..=127 => Command::Note {
                key: op,
                velocity: self.byte()?,
                length: argument(self)?,
            },
            0x80 => Command::Wait(argument(self)?),
            0x81 => Command::Program(argument(self)?),
            0x88 if prefix == 0 => Command::OpenTrack {
                track: self.byte()?,
                target: self.target()?,
            },
            0x89 if prefix == 0 => Command::Jump(self.target()?),
            0x8a if prefix == 0 => Command::Call(self.target()?),
            0xd4 => Command::LoopStart(argument(self)?),
            0xe1 => Command::Tempo(argument(self)?),
            0xb0..=0xe3 => Command::Control {
                opcode: op,
                value: argument(self)?,
            },
            0xf0 => match self.byte()? {
                opcode @ (0x80..=0x8b | 0x90..=0x95) => Command::Variable {
                    opcode,
                    register: self.byte()?,
                    value: argument(self)?,
                },
                0xe0 => Command::UserProc(argument(self)?),
                _ => return None,
            },
            0xfc if prefix == 0 => Command::LoopEnd,
            0xfd if prefix == 0 => Command::Return,
            0xfe if prefix == 0 => Command::Allocate(self.word()?),
            0xff if prefix == 0 => Command::End,
            _ => return None,
        };
        let time = match timed {
            0xa3 => Some(Operand::Literal(i32::from(self.word()? as i16))),
            0xa4 => Some(Operand::Random {
                min: self.word()? as i16,
                max: self.word()? as i16,
            }),
            0xa5 => Some(Operand::Variable(self.byte()?)),
            _ => None,
        };
        Some(Event {
            conditional,
            time,
            command,
            next: self.pos,
        })
    }
}

impl Sequence<'_> {
    /// Decode a single command at a sound, label or branch offset.
    pub fn event(&self, offset: usize) -> Result<Event, Error> {
        Cursor {
            data: self.commands,
            pos: offset,
        }
        .event()
        .ok_or_else(|| Error(format!("invalid RSEQ event at {offset:#x}")))
    }

    /// Reachable commands keyed by DATA offset, not a playback timeline.
    /// Visits both conditional paths, call continuations and child tracks.
    /// Loops and recursive calls never require unrolling.
    pub fn events(&self, start: usize) -> Result<BTreeMap<usize, Event>, Error> {
        let mut events = BTreeMap::new();
        let mut pending = vec![start];
        while let Some(at) = pending.pop() {
            if events.contains_key(&at) {
                continue;
            }
            let event = self.event(at)?;
            match event.command {
                Command::OpenTrack { target, .. }
                | Command::Call(target)
                | Command::Jump(target) => pending.push(target),
                _ => {}
            }
            if event.conditional
                || !matches!(
                    event.command,
                    Command::Jump(_) | Command::Return | Command::End
                )
            {
                pending.push(event.next);
            }
            events.insert(at, event);
        }
        // A branch can fit in DATA but land inside another event's operands.
        // Check in offset order so the result is independent of visit order.
        let mut end = 0;
        for (&at, event) in &events {
            if at < end {
                return Err(Error(format!("overlapping RSEQ event at {at:#x}")));
            }
            end = event.next;
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests;
