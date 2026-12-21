//! Accounted GXLoadTexObjPreLoaded state stores after the guest BP commands.

use super::gx_projection::{overlaps, read_word, state_address, state_slot};
use guest_cpu::Cpu;
use guest_mem::Mem;

const WORDS: usize = 89;
const BLR: u32 = 0x4e80_0020;
const BCTRL: u32 = 0x4e80_0421;

pub(super) struct PreloadedTail {
    entry: u32,
    pub resume: u32,
    pub terminal: u32,
    object: usize,
    map: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Store {
    address: u32,
    bytes: usize,
    value: u32,
}

pub(super) struct PreparedPreloaded {
    pub cpu: Cpu,
    stores: [Store; 4],
}

impl PreloadedTail {
    pub(super) fn discover(mem: &Mem, entry: u32) -> Option<Self> {
        let code = <&[[u8; 4]; WORDS]>::try_from(mem.ram(entry, WORDS * 4)?.as_chunks::<4>().0)
            .ok()?
            .map(u32::from_be_bytes);
        let (&last, body) = code.split_last()?;
        if last != BLR {
            return None;
        }
        let mut branches = body
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, word)| matches!(word >> 26, 16 | 18 | 19));
        let (skip, branch) = branches.next()?;
        let displacement = (branch & 0xfffc) as i16;
        if branch & 0xffff_0003 != 0x4082_0000 || displacement <= 0 {
            return None;
        }
        // The direct path branches around the TLUT callback and its BP write.
        let join = skip + usize::try_from(displacement).ok()? / 4;
        let (callback, BCTRL) = branches.next()? else {
            return None;
        };
        if callback >= join || join >= body.len() || branches.next().is_some() {
            return None;
        }
        let prefix = &body[..skip];
        let saved = |arg: u32| {
            let mut regs = (14..32).filter(|&reg| {
                prefix.contains(&(0x7c00_0378 | arg << 21 | (reg as u32) << 16 | arg << 11))
            });
            let reg = regs.next()?;
            regs.next().is_none().then_some(reg)
        };
        let object = saved(3)?;
        let map = saved(5)?;
        let has_tlut_id =
            body[skip + 1..callback].contains(&(0x8060_0018 | ((object as u32) << 16)));
        let (&flag_load, &flag_test) = (prefix.get(skip.checked_sub(2)?)?, prefix.last()?);
        let flag = (flag_load >> 21) & 31;
        if object == map
            || !has_tlut_id
            || flag_load & !(31 << 21) != 0x8800_001f | ((object as u32) << 16)
            || flag_test & !(31 << 16) != 0x7000_0002 | flag << 21
            || !super::gx_tlut_tail::loads_tlut_callback(&body[..callback])
        {
            return None;
        }
        Some(Self {
            entry,
            resume: entry.checked_add(join as u32 * 4)?,
            terminal: entry.checked_add((WORDS as u32 - 1) * 4)?,
            object,
            map,
        })
    }

    pub(super) fn steps(&self) -> u64 {
        u64::from((self.terminal - self.resume) / 4 + 1)
    }

    pub(super) fn prepare(&self, cpu: &Cpu, mem: &mut Mem) -> Option<PreparedPreloaded> {
        let object = cpu.gpr[self.object];
        let map = cpu.gpr[self.map];
        if cpu.pc != self.resume || map >= 8 {
            return None;
        }
        let state = state_address(mem, cpu.gpr[2])?;
        let image0 = object.checked_add(8)?;
        let dirty = state.checked_add(0x5fc)?;
        let loads = [image0, object, dirty, state_slot(cpu.gpr[2])?];
        let stores = [
            Store {
                address: state.checked_add(0x564 + 4 * map)?,
                bytes: 4,
                value: read_word(mem, image0)?,
            },
            Store {
                address: state.checked_add(0x584 + 4 * map)?,
                bytes: 4,
                value: read_word(mem, object)?,
            },
            Store {
                address: dirty,
                bytes: 4,
                value: read_word(mem, dirty)? | 1,
            },
            Store {
                address: state.checked_add(2)?,
                bytes: 2,
                value: 0,
            },
        ];
        let descriptor = mem.ram(object, 32)?;
        let code = mem.ram(self.entry, WORDS * 4)?;
        for store in stores {
            let dest = mem.ram(store.address, store.bytes)?;
            if overlaps(dest, descriptor)
                || overlaps(dest, code)
                || !mem.is_untracked_ram_range(store.address, store.bytes)
            {
                return None;
            }
        }
        let mut next = cpu.clone();
        let mut written = 0;
        for pc in (self.resume..self.terminal).step_by(4) {
            let word = read_word(mem, pc)?;
            let register = ((word >> 21) & 31) as usize;
            let base = ((word >> 16) & 31) as usize;
            let address = (if base == 0 { 0 } else { next.gpr[base] })
                .wrapping_add_signed(i32::from(word as i16));
            if next.pc != pc {
                return None;
            }
            match word >> 26 {
                36 | 44 => {
                    let bytes = if word >> 26 == 36 { 4 } else { 2 };
                    let mask = u32::MAX >> (8 * (4 - bytes));
                    if stores.get(written)
                        != Some(&Store {
                            address,
                            bytes,
                            value: next.gpr[register] & mask,
                        })
                    {
                        return None;
                    }
                    written += 1;
                    next.pc += 4;
                    next.cycles += 1;
                    continue;
                }
                32 if address & 3 == 0 && (base == 1 || loads.contains(&address)) => {
                    let read = mem.ram(address, 4)?;
                    let staged = if base == 1 {
                        &stores[..]
                    } else {
                        &stores[..written]
                    };
                    for store in staged {
                        if overlaps(read, mem.ram(store.address, store.bytes)?) {
                            return None;
                        }
                    }
                }
                14 if base == 0 || word & 0xffff_0000 == 0x3821_0000 => {}
                21 | 24 => {}                                 // slwi and ori
                31 if word & 0x7fe == 532 => {}               // add
                31 if word & !(31 << 21) == 0x7c08_03a6 => {} // mtlr
                _ => return None,
            }
            next.step(mem).ok()?;
        }
        let return_code = mem.ram(next.lr & !3, 4)?;
        for store in stores {
            if overlaps(return_code, mem.ram(store.address, store.bytes)?) {
                return None;
            }
        }
        if written != stores.len() || next.pc != self.terminal {
            return None;
        }
        next.step(mem).ok()?;
        Some(PreparedPreloaded { cpu: next, stores })
    }
}

impl PreparedPreloaded {
    pub(super) fn publish(self, mem: &mut Mem) -> Cpu {
        for store in self.stores {
            mem.ram_mut(store.address, store.bytes)
                .expect("validated preloaded texture store")
                .copy_from_slice(&store.value.to_be_bytes()[4 - store.bytes..]);
        }
        self.cpu
    }
}
