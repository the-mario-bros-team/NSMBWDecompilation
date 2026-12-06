//! Accounted GXLoadTlut descriptor stores after the original FIFO commands.

use super::gx_projection::overlaps;
use guest_cpu::Cpu;
use guest_mem::Mem;

const WORDS: usize = 37;
const BLR: u32 = 0x4e80_0020;
const BCTRL: u32 = 0x4e80_0421;
const FLUSH: u32 = 0x801c_8220;

pub(super) struct TlutTail {
    entry: u32,
    pub resume: u32,
    pub terminal: u32,
    source: usize,
    region: usize,
}

pub(super) struct PreparedTlut {
    pub cpu: Cpu,
    stores: [(u32, u32); 4],
}

impl TlutTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        let bytes = mem.ram(entry, WORDS * 4)?;
        let code = <&[[u8; 4]; WORDS]>::try_from(bytes.as_chunks::<4>().0)
            .ok()?
            .map(u32::from_be_bytes);
        let terminal = entry.checked_add((WORDS as u32 - 1) * 4)?;
        let (&last, body) = code.split_last()?;
        if last != BLR {
            return None;
        }
        let mut branches = body
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, word)| matches!(word >> 26, 16 | 18 | 19));
        let (callback, BCTRL) = branches.next()? else {
            return None;
        };
        let flush_index = |(index, call): (usize, u32)| {
            let pc = entry + index as u32 * 4;
            let displacement = ((call << 6) as i32 >> 6) & !3;
            (call >> 26 == 18 && call & 3 == 1 && pc.wrapping_add_signed(displacement) == FLUSH)
                .then_some(index)
        };
        let first_flush = flush_index(branches.next()?)?;
        let resume_index = flush_index(branches.next()?)? + 1;
        if branches.next().is_some() {
            return None;
        }
        let mut stores = body[resume_index..]
            .iter()
            .copied()
            .filter(|word| word >> 26 == 36)
            .map(|word| {
                let (_, base, offset) = operands(word);
                (base, offset)
            });
        let (region, 4) = stores.next()? else {
            return None;
        };
        if stores.next()? != (region, 8) || stores.next()? != (region, 12) {
            return None;
        }
        let (source, 0) = stores.next()? else {
            return None;
        };
        if stores.next().is_some()
            || source < 14
            || region < 14
            || source == region
            || !body[..callback].contains(&move_register(source, 3))
            || !body[..callback].contains(&move_register(3, 4))
            || !body[callback + 1..first_flush].contains(&move_register(region, 3))
            || !loads_tlut_callback(&body[..callback])
        {
            return None;
        }
        Some(Self {
            entry,
            resume: entry + resume_index as u32 * 4,
            terminal,
            source,
            region,
        })
    }

    pub(super) fn steps(&self) -> u64 {
        u64::from((self.terminal - self.resume) / 4 + 1)
    }

    pub(super) fn prepare(&self, cpu: &Cpu, mem: &mut Mem) -> Option<PreparedTlut> {
        if cpu.pc != self.resume || cpu.lr != self.resume {
            return None;
        }
        let source = cpu.gpr[self.source];
        let region = cpu.gpr[self.region];
        let src = mem.ram(source, 12)?;
        let dst = mem.ram(region, 16)?;
        let code = mem.ram(self.entry, WORDS * 4)?;
        if (source | region) & 3 != 0
            || overlaps(src, dst)
            || overlaps(src, code)
            || overlaps(dst, code)
            || !mem.is_untracked_ram_range(source, 12)
            || !mem.is_untracked_ram_range(region, 16)
        {
            return None;
        }
        let [src0, src1, src2] = <&[[u8; 4]; 3]>::try_from(src.as_chunks::<4>().0)
            .ok()?
            .map(u32::from_be_bytes);
        let region0 = u32::from_be_bytes(*dst.first_chunk::<4>()?);
        let merged = (src0 & !0x3ff) | (region0 & 0x3ff);
        let stores = [
            (region.checked_add(4)?, merged),
            (region.checked_add(8)?, src1),
            (region.checked_add(12)?, src2),
            (source, merged),
        ];

        let mut next = cpu.clone();
        let mut written = 0;
        for pc in (self.resume..self.terminal).step_by(4) {
            let word = super::gx_projection::read_word(mem, pc)?;
            if pc != next.pc {
                return None;
            }
            let (register, base, offset) = operands(word);
            let address = next.gpr[base].wrapping_add_signed(i32::from(offset));
            match word >> 26 {
                36 => {
                    if stores.get(written).copied() != Some((address, next.gpr[register])) {
                        return None;
                    }
                    written += 1;
                    // Keep all writes staged until the integer epilogue succeeds.
                    next.pc += 4;
                    next.cycles += 1;
                    continue;
                }
                32 if (base == self.source
                    && next.gpr[base] == source
                    && (matches!(offset, 4 | 8) || (offset == 0 && written < stores.len())))
                    || (base == self.region && next.gpr[base] == region && offset == 0) => {}
                32 if base == 1 && address & 3 == 0 => {
                    let stack = mem.ram(address, 4)?;
                    if overlaps(stack, mem.ram(source, 12)?)
                        || overlaps(stack, mem.ram(region, 16)?)
                    {
                        return None;
                    }
                }
                14 if word & 0xffff_0000 == 0x3821_0000 => {} // stack pop
                20 | 21 | 24 | 28 | 29 => {}                  // integer field operations
                31 if matches!(word & 0x7fe, 56 | 888) => {}  // and, or
                31 if word & !(31 << 21) == 0x7c08_03a6 => {} // mtlr
                _ => return None,
            }
            next.step(mem).ok()?;
        }
        let return_code = mem.ram(next.lr & !3, 4)?;
        if written != stores.len()
            || next.pc != self.terminal
            || overlaps(return_code, mem.ram(source, 12)?)
            || overlaps(return_code, mem.ram(region, 16)?)
        {
            return None;
        }
        next.step(mem).ok()?;
        Some(PreparedTlut { cpu: next, stores })
    }
}

impl PreparedTlut {
    pub(super) fn publish(self, mem: &mut Mem) -> Cpu {
        for (address, word) in self.stores {
            mem.ram_mut(address, 4)
                .expect("validated TLUT descriptor store")
                .copy_from_slice(&word.to_be_bytes());
        }
        self.cpu
    }
}

fn operands(word: u32) -> (usize, usize, i16) {
    (
        ((word >> 21) & 31) as usize,
        ((word >> 16) & 31) as usize,
        word as i16,
    )
}

fn move_register(dst: usize, src: usize) -> u32 {
    0x7c00_0378 | (src as u32) << 21 | (dst as u32) << 16 | (src as u32) << 11
}

pub(super) fn loads_tlut_callback(prefix: &[u32]) -> bool {
    prefix.iter().copied().enumerate().any(|(index, word)| {
        if word & !(31 << 21) != 0x8002_b108 {
            return false;
        }
        let (state, _, _) = operands(word);
        let after_state = &prefix[index + 1..];
        after_state
            .iter()
            .copied()
            .enumerate()
            .any(|(index, word)| {
                if word & !(31 << 21) != 0x8000_051c | ((state as u32) << 16) {
                    return false;
                }
                let (callback, _, _) = operands(word);
                after_state[index + 1..].contains(&(0x7c09_03a6 | ((callback as u32) << 21)))
            })
    })
}
