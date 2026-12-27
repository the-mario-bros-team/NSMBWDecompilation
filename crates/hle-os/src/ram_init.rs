//! RAM-only SDK initializers guarded by the currently mapped instructions.

use crate::{ram_alarm_cancel::reserve_span, AccountedLeaf};
use guest_cpu::Cpu;
use guest_mem::Mem;

const CONDITION_INIT: u32 = 0x801b_3140;
pub(super) const CONDITION_INIT_TARGET: u32 = 0x801b_4b20;
pub(super) const CONDITION_INIT_TARGET_BLR: u32 = CONDITION_INIT_TARGET + 12;
pub(super) const HEAP_LIST_INIT: u32 = 0x801d_55c0;
pub(super) const HEAP_LIST_INIT_BLR: u32 = 20;

/// Accounts for the E1 MEMInitList leaf's four ordered RAM stores.
pub(super) fn run_heap_list_init(pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
    const CODE_BYTES: u32 = HEAP_LIST_INIT_BLR + 4;
    const CYCLES: u64 = (CODE_BYTES / 4) as u64;
    let header = cpu.gpr[3];
    let return_to = cpu.lr & !3;
    if pc != HEAP_LIST_INIT || cpu.pc != pc || header == 0 || return_to == 0 {
        return AccountedLeaf::Unsupported;
    }
    let Some(code) = mem.ram(pc, CODE_BYTES as usize) else {
        return AccountedLeaf::Unsupported;
    };
    let mut words = code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes);
    let zero = words.next().expect("fixed initializer body");
    let scratch = zero & 0x03e0_0000;
    if !matches!(scratch >> 21, 0 | 5..=12)
        || zero != (0x3800_0000 | scratch)
        || !words.eq([
            0x9003_0000 | scratch, // stw scratch,0(r3)
            0x9003_0004 | scratch, // stw scratch,4(r3)
            0xb003_0008 | scratch, // sth scratch,8(r3)
            0xb083_000a,           // sth r4,10(r3)
            0x4e80_0020,
        ])
    {
        return AccountedLeaf::Unsupported;
    }
    let mut protected = Vec::new();
    for (address, bytes) in [(pc, CODE_BYTES), (return_to, 4), (header, 12)] {
        if reserve_span(mem, &mut protected, address, bytes).is_none() {
            return AccountedLeaf::Unsupported;
        }
    }
    if end.saturating_sub(cpu.cycles) <= CYCLES {
        return AccountedLeaf::Poll;
    }
    let mut next = cpu.clone();
    if next.step(mem).is_err() {
        return AccountedLeaf::Unsupported;
    }
    // The four matched stores only touch RAM. Retire the original BLR before
    // publishing the stores so a failed check leaves the original state live.
    next.cycles += CYCLES - 2;
    next.pc = pc + HEAP_LIST_INIT_BLR;
    if next.step(mem).is_err() {
        return AccountedLeaf::Unsupported;
    }
    mem.write_u32(header, 0).expect("validated heap list RAM");
    mem.write_u32(header + 4, 0)
        .expect("validated heap list RAM");
    mem.write_u16(header + 8, 0)
        .expect("validated heap list RAM");
    mem.write_u16(header + 10, cpu.gpr[4] as u16)
        .expect("validated heap list RAM");
    *cpu = next;
    AccountedLeaf::Retired(CYCLES)
}

/// Accounts for the E1 OSInitCond tail branch and the shared queue initializer.
pub(super) fn run_condition_init(pc: u32, cpu: &mut Cpu, mem: &mut Mem, end: u64) -> AccountedLeaf {
    const BRANCH: [u8; 4] = 0x4800_19e0u32.to_be_bytes();
    const CYCLES: u64 = 5;
    let queue = cpu.gpr[3];
    if pc != CONDITION_INIT
        || mem.ram(pc, 4) != Some(BRANCH.as_slice())
        || !can_clear_pair(mem, CONDITION_INIT_TARGET, queue)
    {
        return AccountedLeaf::Unsupported;
    }
    let mut protected = Vec::new();
    for (address, bytes) in [(pc, 4), (cpu.lr & !3, 4), (queue, 8)] {
        if reserve_span(mem, &mut protected, address, bytes).is_none() {
            return AccountedLeaf::Unsupported;
        }
    }
    // A poll at the original tail branch must still see the unmodified queue.
    if end.saturating_sub(cpu.cycles) <= CYCLES {
        return AccountedLeaf::Poll;
    }
    let mut next = cpu.clone();
    if next.step(mem).is_err() || next.pc != CONDITION_INIT_TARGET || next.step(mem).is_err() {
        return AccountedLeaf::Unsupported;
    }
    // The target's two checked stores have no CPU effects. Retire its BLR
    // before committing the queue clear in the original order.
    next.cycles += 2;
    next.pc = CONDITION_INIT_TARGET_BLR;
    if next.step(mem).is_err() || clear_pair(mem, CONDITION_INIT_TARGET, queue).is_none() {
        return AccountedLeaf::Unsupported;
    }
    *cpu = next;
    AccountedLeaf::Retired(CYCLES)
}

/// Recognizes a leaf that loads zero into a volatile scratch register, stores
/// it at offsets 0 and 4 through r3, and returns without a call or a frame.
pub(super) fn can_clear_pair(mem: &Mem, entry: u32, record: u32) -> bool {
    if record == 0 || (entry | record) & 3 != 0 {
        return false;
    }
    let Some(code) = mem.ram(entry, 16) else {
        return false;
    };
    let Some(fields) = mem.ram(record, 8) else {
        return false;
    };
    let code_range = code.as_ptr_range();
    let field_range = fields.as_ptr_range();
    if code_range.start.addr() < field_range.end.addr()
        && field_range.start.addr() < code_range.end.addr()
    {
        return false;
    }
    let mut words = code
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(u32::from_be_bytes);
    let load = words.next().unwrap();
    let scratch = (load >> 21) & 31;
    if entry == CONDITION_INIT_TARGET
        && load == 0x3800_0000
        && words.clone().eq([0x9003_0004, 0x9003_0000, 0x4e80_0020])
    {
        return true;
    }
    matches!(scratch, 0 | 4..=12)
        && load == (0x3800_0000 | (scratch << 21))
        && words.eq([
            0x9003_0000 | (scratch << 21),
            0x9003_0004 | (scratch << 21),
            0x4e80_0020,
        ])
}

/// Writes the two fields. Accounted PPC execution supplies the scratch
/// register, elapsed cycles and other CPU state.
pub(super) fn clear_pair(mem: &mut Mem, entry: u32, record: u32) -> Option<u32> {
    if !can_clear_pair(mem, entry, record) {
        return None;
    }
    // The E1 thread queue stores tail before head. Follow the validated body.
    let first = mem.read_u32(entry + 4).ok()? & 4;
    for offset in [first, first ^ 4] {
        mem.write_u32(record + offset, 0)
            .expect("validated initializer RAM");
    }
    Some(record)
}

#[cfg(test)]
mod tests {
    use super::clear_pair;
    use guest_mem::{Mem, NullMmio};

    #[test]
    fn pair_initializer_declines_bad_ram_and_modified_instructions() {
        const ENTRY: u32 = 0x8000_4000;
        const RECORD: u32 = 0x9000_4000;
        let mut mem = Mem::new(Box::new(NullMmio));
        for (i, word) in [0x3800_0000, 0x9003_0000, 0x9003_0004, 0x4e80_0020]
            .into_iter()
            .enumerate()
        {
            mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
        }
        assert!(mem.fill_ram(RECORD, 0x5a, 12));
        for bad in [0, RECORD + 1, 0x817f_fffc, 0xcc00_0000, ENTRY + 0x4000_0000] {
            assert_eq!(clear_pair(&mut mem, ENTRY, bad), None);
        }
        mem.write_u32(ENTRY + 8, 0x9003_0008).unwrap();
        assert_eq!(clear_pair(&mut mem, ENTRY, RECORD), None);
        assert_eq!(mem.ram(RECORD, 12), Some(&[0x5a; 12][..]));
        mem.write_u32(ENTRY + 8, 0x9003_0004).unwrap();
        assert_eq!(clear_pair(&mut mem, ENTRY, RECORD), Some(RECORD));
        assert_eq!(mem.ram(RECORD, 8), Some(&[0; 8][..]));
        assert_eq!(mem.ram(RECORD + 8, 4), Some(&[0x5a; 4][..]));
    }
}
