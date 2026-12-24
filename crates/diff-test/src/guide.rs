//! Follows where the values the original compares and dereferences came from,
//! so the next state can be steered: a loaded word made a pointer, or changed
//! so that a branch goes the other way. Random words alone rarely get through
//! several virtual calls and an exact flag test.

use std::collections::{BTreeMap, HashMap};

use guest_cpu::Cpu;

use crate::machine::stackish;

/// A word a state can set.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    /// Memory at an address, of 1, 2, 4 or 8 bytes.
    Mem(u32, u8),
    /// A general register at entry.
    Reg(u8),
}

#[derive(Clone, Copy)]
pub struct Operand {
    pub source: Option<Source>,
    pub value: f64,
    pub float: bool,
}

/// One word to set before a run.
#[derive(Clone, Copy, Debug)]
pub struct Patch {
    pub at: Source,
    pub bytes: [u8; 8],
}

impl Patch {
    pub fn int(at: Source, value: u32) -> Patch {
        let size = match at {
            Source::Mem(_, size) => size.min(4) as usize,
            Source::Reg(_) => 4,
        };
        let mut bytes = [0; 8];
        bytes[..size].copy_from_slice(&value.to_be_bytes()[4 - size..]);
        Patch { at, bytes }
    }

    fn float(at: Source, value: f64) -> Option<Patch> {
        let mut bytes = [0; 8];
        match at {
            Source::Mem(_, 4) => bytes[..4].copy_from_slice(&(value as f32).to_be_bytes()),
            Source::Mem(_, 8) => bytes.copy_from_slice(&value.to_be_bytes()),
            _ => return None,
        }
        Some(Patch { at, bytes })
    }
}

fn ram(v: u32) -> bool {
    (0x8000_0000..0x8180_0000).contains(&v) || (0x9000_0000..0x9400_0000).contains(&v) || (0xE000_0000..0xE000_4000).contains(&v)
}

#[derive(Default)]
pub struct Trail {
    gpr: [Option<Source>; 32],
    fpr: [Option<Source>; 32],
    cmp: [Option<(Operand, Operand)>; 8],
    stack: HashMap<u32, Option<Source>>,
    /// Per conditional branch: the compare it last tested.
    pub tested: BTreeMap<u32, (Operand, Operand)>,
}

impl Trail {
    pub fn reset(&mut self) {
        *self = Trail::default();
        for r in 3..11 {
            self.gpr[r] = Some(Source::Reg(r as u8));
        }
    }

    /// A call's result is nobody's word.
    pub fn called(&mut self) {
        for r in [0, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12] {
            self.gpr[r] = None;
        }
        self.fpr[..14].fill(None);
    }

    fn address(word: u32, cpu: &Cpu) -> u32 {
        let (op, a, b) = (word >> 26, (word >> 16) as usize & 31, (word >> 11) as usize & 31);
        let base = if a == 0 { 0 } else { cpu.gpr[a] };
        if op == 31 {
            base.wrapping_add(cpu.gpr[b])
        } else {
            base.wrapping_add(word as u16 as i16 as u32)
        }
    }

    fn load(&mut self, word: u32, cpu: &Cpu, size: u8, float: bool) {
        let at = Self::address(word, cpu);
        // It is going to fault: what the base came from must survive that.
        if !ram(at) && !stackish(at) {
            return;
        }
        let d = (word >> 21) as usize & 31;
        let source = if stackish(at) { self.stack.get(&at).copied().flatten() } else { Some(Source::Mem(at, size)) };
        if float {
            self.fpr[d] = source;
        } else {
            self.gpr[d] = source;
        }
    }

    fn compare(&mut self, field: usize, a: (Option<Source>, f64), b: (Option<Source>, f64), float: bool) {
        let operand = |(source, value)| Operand { source, value, float };
        self.cmp[field & 7] = Some((operand(a), operand(b)));
    }

    /// Before the instruction `word` at `pc` runs.
    pub fn step(&mut self, pc: u32, word: u32, cpu: &Cpu) {
        let op = word >> 26;
        let (d, a, b) = ((word >> 21) as usize & 31, (word >> 16) as usize & 31, (word >> 11) as usize & 31);
        let record = word & 1 != 0;
        match op {
            32 | 33 => self.load(word, cpu, 4, false),
            34 | 35 => self.load(word, cpu, 1, false),
            40..=43 => self.load(word, cpu, 2, false),
            48 | 49 => self.load(word, cpu, 4, true),
            50 | 51 => self.load(word, cpu, 8, true),
            36..=39 | 44 | 45 | 52..=55 => {
                let at = Self::address(word, cpu);
                if stackish(at) {
                    let from = if op >= 52 { self.fpr[d] } else { self.gpr[d] };
                    self.stack.insert(at, from);
                }
            }
            10 => self.compare(d >> 2, (self.gpr[a], f64::from(cpu.gpr[a])), (None, f64::from(word as u16)), false),
            11 => {
                let imm = word as u16 as i16;
                self.compare(d >> 2, (self.gpr[a], f64::from(cpu.gpr[a] as i32)), (None, f64::from(imm)), false);
            }
            // addic. reaches zero when its source is minus the immediate.
            13 => {
                let source = self.gpr[a];
                self.compare(0, (source, f64::from(cpu.gpr[a] as i32)), (None, -f64::from(word as u16 as i16)), false);
                self.gpr[d] = source;
            }
            7 | 8 | 12 => self.gpr[d] = self.gpr[a],
            14 | 15 => self.gpr[d] = if a == 0 { None } else { self.gpr[a] },
            20..=29 => {
                self.gpr[a] = self.gpr[d];
                if record && op <= 23 || op == 28 || op == 29 {
                    self.compare(0, (self.gpr[d], f64::from(cpu.gpr[d])), (None, 0.0), false);
                }
            }
            31 => match (word >> 1) & 0x3FF {
                0 => self.compare(d >> 2, (self.gpr[a], f64::from(cpu.gpr[a] as i32)), (self.gpr[b], f64::from(cpu.gpr[b] as i32)), false),
                32 => self.compare(d >> 2, (self.gpr[a], f64::from(cpu.gpr[a])), (self.gpr[b], f64::from(cpu.gpr[b])), false),
                23 | 55 => self.load(word, cpu, 4, false),
                87 | 119 => self.load(word, cpu, 1, false),
                279 | 311 | 343 | 375 => self.load(word, cpu, 2, false),
                535 | 567 => self.load(word, cpu, 4, true),
                599 | 631 => self.load(word, cpu, 8, true),
                // Logical and shifts write rA from rS.
                24 | 26 | 28 | 60 | 124 | 316 | 444 | 476 | 536 | 792 | 824 | 922 | 954 => {
                    self.gpr[a] = self.gpr[d].or(if op == 31 && (word >> 1) & 0x3FF != 824 { self.gpr[b] } else { None });
                    if record {
                        self.compare(0, (self.gpr[a], f64::from(cpu.gpr[d])), (None, 0.0), false);
                    }
                }
                8 | 10 | 40 | 104 | 136 | 138 | 200 | 202 | 235 | 266 | 459 | 491 => {
                    self.gpr[d] = self.gpr[a].or(self.gpr[b]);
                    if record {
                        self.compare(0, (self.gpr[d], f64::from(cpu.gpr[a] as i32)), (None, 0.0), false);
                    }
                }
                _ => {}
            },
            59 | 63 => {
                let c = (word >> 6) as usize & 31;
                match ((word >> 1) & 0x3FF, (word >> 1) & 31) {
                    (0 | 32, _) if op == 63 => self.compare(d >> 2, (self.fpr[a], cpu.fpr[a][0]), (self.fpr[b], cpu.fpr[b][0]), true),
                    (12 | 14 | 15 | 40 | 72 | 136 | 264, _) => self.fpr[d] = self.fpr[b],
                    (_, 18 | 20 | 21) => self.fpr[d] = self.fpr[a].or(self.fpr[b]),
                    (_, 25) => self.fpr[d] = self.fpr[a].or(self.fpr[c]),
                    (_, 28..=31) => self.fpr[d] = self.fpr[a].or(self.fpr[c]).or(self.fpr[b]),
                    _ => self.fpr[d] = None,
                }
            }
            // A branch that tests a condition register field.
            16 | 19 if d & 0x10 == 0 && (op == 16 || matches!((word >> 1) & 0x3FF, 16 | 528)) => {
                if let Some(c) = self.cmp[a >> 2] {
                    self.tested.insert(pc, c);
                }
            }
            _ => {}
        }
    }

    /// After the load or store `word` faulted: what to set so it may not.
    pub fn repair(&self, word: u32, cpu: &Cpu, pointer: u32) -> Option<Patch> {
        let op = word >> 26;
        let (a, b) = ((word >> 16) as usize & 31, (word >> 11) as usize & 31);
        if !(32..=55).contains(&op) && op != 31 {
            return None;
        }
        if a != 0 && !ram(cpu.gpr[a]) && !stackish(cpu.gpr[a]) {
            return self.gpr[a].map(|s| Patch::int(s, pointer));
        }
        // A good base: the offset from it is wild.
        let index = if op == 31 { b } else { a };
        self.gpr[index].map(|s| Patch::int(s, 0))
    }
}

/// The `n`th thing to try so that the compare of `x` with `y` comes out another
/// way; which relation the branch wants is not known, so each in turn.
pub fn flip(x: Operand, y: Operand, n: usize) -> Option<Patch> {
    let mut tries = Vec::new();
    for (this, other) in [(x, y), (y, x)] {
        let Some(at) = this.source else { continue };
        if this.float {
            let o = if other.value.is_finite() { other.value } else { 0.0 };
            for v in [o - 1.0 - o.abs(), o + 1.0 + o.abs(), o] {
                tries.extend(Patch::float(at, v));
            }
        } else {
            let o = other.value as i64;
            for v in [o, o.wrapping_add(1), o.wrapping_sub(1), 0] {
                if v as f64 != this.value {
                    tries.push(Patch::int(at, v as u32));
                }
            }
        }
    }
    tries.get(n).copied()
}
