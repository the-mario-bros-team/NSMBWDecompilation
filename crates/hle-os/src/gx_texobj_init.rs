//! Accounted texture constructor stores after the original initialization helpers.

use super::gx_projection::{overlaps, read_word};
use guest_cpu::Cpu;
use guest_mem::Mem;

const BASE: u32 = 0x801c_6d90;
const ZERO: u32 = 0x8000_46b4;
const RESTORE: u32 = 0x802d_cdb4;
const BLR: u32 = 0x4e80_0020;
const BASE_WORDS: usize = 131;
const CI_WORDS: usize = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Constructor {
    Tile,
    Indexed,
}

enum Inputs {
    Tile {
        object: usize,
        width: usize,
        height: usize,
        format: usize,
        mipmap: usize,
    },
    Indexed {
        object: usize,
        tlut: usize,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Store {
    address: u32,
    width: usize,
    value: u32,
}

pub(super) struct InitTail {
    entry: u32,
    words: usize,
    pub resume: u32,
    pub terminal: u32,
    inputs: Inputs,
}

pub(super) struct PreparedInit {
    pub cpu: Cpu,
    stores: [Store; 2],
}

impl InitTail {
    pub(super) fn discover(mem: &Mem, entry: u32, kind: Constructor) -> Option<Self> {
        let words = if kind == Constructor::Tile {
            BASE_WORDS
        } else {
            CI_WORDS
        };
        let bytes = mem.ram(entry, words * 4)?;
        let mut code = [0; BASE_WORDS];
        for (word, &bytes) in code.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *word = u32::from_be_bytes(bytes);
        }
        let code = &code[..words];
        if *code.last()? != BLR {
            return None;
        }
        let (resume, terminal, inputs) = match kind {
            Constructor::Tile => {
                // The full constructor retains its format jump table and LOD
                // calculation. Start only at the common integer tile count.
                if code[0] != 0x9421_ffc0 {
                    return None;
                }
                let cleared = one_call(code, entry, ZERO)?;
                if code.get(cleared.checked_sub(2)?..cleared)? != [0x3880_0000, 0x38a0_0020] {
                    return None;
                }
                let end = one_call(code, entry, RESTORE)?;
                let prefix = &code[..cleared];
                let object = saved(prefix, 3)?;
                if cleared >= end
                    || code[end - 1] & !(31 << 21) != 0xb000_001c | (object as u32) << 16
                {
                    return None;
                }
                let flags = (cleared + 1..end).rev().find(|&index| {
                    code[index] & !(31 << 21) == 0x8800_001f | (object as u32) << 16
                })?;
                if code[flags - 1] & !(31 << 21) != 0x3800_0001 {
                    return None;
                }
                let inputs = Inputs::Tile {
                    object,
                    width: saved(prefix, 5)?,
                    height: saved(prefix, 6)?,
                    format: saved(prefix, 7)?,
                    mipmap: saved(prefix, 10)?,
                };
                (flags - 1, end, inputs)
            }
            Constructor::Indexed => {
                if code[0] != 0x9421_fff0 {
                    return None;
                }
                let call = one_call(code, entry, BASE)?;
                let object = saved(&code[..call], 3)?;
                let mut loads = code[..call].iter().copied().filter_map(|word| {
                    let register = ((word >> 21) & 31) as usize;
                    (register >= 14 && word & !(31 << 21) == 0x8001_0018).then_some(register)
                });
                let tlut = loads.next()?;
                if loads.next().is_some() || object == tlut {
                    return None;
                }
                (call + 1, words - 1, Inputs::Indexed { object, tlut })
            }
        };
        Some(Self {
            entry,
            words,
            resume: entry.checked_add(4 * resume as u32)?,
            terminal: entry.checked_add(4 * terminal as u32)?,
            inputs,
        })
    }

    pub(super) fn steps(&self) -> u64 {
        u64::from((self.terminal - self.resume) / 4 + 1)
    }

    pub(super) fn prepare(&self, cpu: &Cpu, mem: &mut Mem) -> Option<PreparedInit> {
        if cpu.pc != self.resume {
            return None;
        }
        let stack = cpu.gpr[1];
        let (object, frame_bytes) = match self.inputs {
            Inputs::Tile { object, .. } => (cpu.gpr[object], 64),
            Inputs::Indexed { object, .. } => (cpu.gpr[object], 16),
        };
        let descriptor = mem.ram(object, 32)?;
        if (object | stack) & 3 != 0
            || !mem.is_untracked_ram_range(object, 32)
            || overlaps(descriptor, mem.ram(stack, frame_bytes + 12)?)
            || overlaps(descriptor, mem.ram(self.entry, self.words * 4)?)
        {
            return None;
        }
        let flags = object.checked_add(31)?;
        let old = u32::from(mem.ram(flags, 1)?[0]);
        let (stores, stack_loads, target) = match self.inputs {
            Inputs::Tile {
                width,
                height,
                format,
                mipmap,
                ..
            } => {
                let (width, height, format) = (cpu.gpr[width], cpu.gpr[height], cpu.gpr[format]);
                let class = match format {
                    0 | 8 => 1,
                    1..=5 | 9 => 2,
                    6 => 3,
                    14 => 0,
                    _ => return None,
                };
                if !(1..=1024).contains(&width)
                    || !(1..=1024).contains(&height)
                    || old != u32::from(cpu.gpr[mipmap] != 0)
                    || mem.ram(object.checked_add(30)?, 1)? != [class]
                    || read_word(mem, object.checked_add(20)?)? != format
                    || read_word(mem, object.checked_add(8)?)?
                        != (format << 20) | ((height - 1) << 10) | (width - 1)
                {
                    return None;
                }
                let (bw, bh, _) = gx::texture::block(format);
                let count = (width.div_ceil(bw as u32) * height.div_ceil(bh as u32)) & 0x7fff;
                (
                    [
                        Store {
                            address: flags,
                            width: 1,
                            value: old | 2,
                        },
                        Store {
                            address: object.checked_add(28)?,
                            width: 2,
                            value: count,
                        },
                    ],
                    false,
                    Some(RESTORE),
                )
            }
            Inputs::Indexed { tlut, .. } => {
                let tlut = cpu.gpr[tlut];
                if cpu.lr != self.resume
                    || old & 2 == 0
                    || tlut != read_word(mem, stack.checked_add(24)?)?
                    || !gx::texture::is_paletted(read_word(mem, object.checked_add(20)?)?)
                {
                    return None;
                }
                (
                    [
                        Store {
                            address: object.checked_add(24)?,
                            width: 4,
                            value: tlut,
                        },
                        Store {
                            address: flags,
                            width: 1,
                            value: old & !2,
                        },
                    ],
                    true,
                    None,
                )
            }
        };
        let mut next = cpu.clone();
        let mut written = 0;
        for pc in (self.resume..self.terminal).step_by(4) {
            let word = read_word(mem, pc)?;
            let rt = ((word >> 21) & 31) as usize;
            let base = ((word >> 16) & 31) as usize;
            let address = (if base == 0 { 0 } else { next.gpr[base] })
                .wrapping_add_signed(i32::from(word as i16));
            if next.pc != pc {
                return None;
            }
            match word >> 26 {
                op @ (36 | 38 | 44) => {
                    let width = match op {
                        36 => 4,
                        38 => 1,
                        _ => 2,
                    };
                    let mask = u32::MAX >> (8 * (4 - width));
                    if stores.get(written)
                        != Some(&Store {
                            address,
                            width,
                            value: next.gpr[rt] & mask,
                        })
                    {
                        return None;
                    }
                    written += 1;
                    next.pc += 4;
                    next.cycles += 1;
                    continue;
                }
                34 if written == 0 && address == flags => {}
                32 if stack_loads
                    && base == 1
                    && address & 3 == 0
                    && (stack..=stack.checked_add(frame_bytes as u32 + 8)?).contains(&address) => {}
                14 | 21 | 24 => {}
                31 if matches!((word >> 1) & 1023, 24 | 235 | 266 | 792) => {} // slw, mullw, add, sraw
                31 if stack_loads && word & !(31 << 21) == 0x7c08_03a6 => {}   // mtlr
                _ => return None,
            }
            next.step(mem).ok()?;
        }
        if written != stores.len()
            || next.pc != self.terminal
            || overlaps(
                mem.ram(object, 32)?,
                mem.ram(target.unwrap_or(next.lr & !3), 4)?,
            )
        {
            return None;
        }
        next.step(mem).ok()?;
        Some(PreparedInit { cpu: next, stores })
    }
}

impl PreparedInit {
    pub(super) fn publish(self, mem: &mut Mem) -> Cpu {
        for store in self.stores {
            mem.ram_mut(store.address, store.width)
                .expect("validated texture constructor store")
                .copy_from_slice(&store.value.to_be_bytes()[4 - store.width..]);
        }
        self.cpu
    }
}

fn one_call(code: &[u32], entry: u32, target: u32) -> Option<usize> {
    let mut calls = code
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(index, word)| {
            let pc = entry.checked_add(4 * index as u32)?;
            let displacement = ((word << 6) as i32 >> 6) & !3;
            (word >> 26 == 18 && word & 3 == 1 && pc.wrapping_add_signed(displacement) == target)
                .then_some(index)
        });
    let call = calls.next()?;
    calls.next().is_none().then_some(call)
}

fn saved(prefix: &[u32], src: u32) -> Option<usize> {
    let mut matches = (14..32).filter(|&reg| {
        prefix.contains(&(0x7c00_0378 | src << 21 | (reg as u32) << 16 | src << 11))
    });
    let register = matches.next()?;
    matches.next().is_none().then_some(register)
}
