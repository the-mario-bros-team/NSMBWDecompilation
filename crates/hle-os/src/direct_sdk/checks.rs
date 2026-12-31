//! Shared RAM, register, fault-retry and patch checks for direct SDK blocks.

use super::{Cpu, Mem, Native};
use guest_mem::snap::{Snap, Snapshot};
use guest_mem::{Mmio, CODE_PAGE_SHIFT};

pub(super) struct NoIo;
impl Mmio for NoIo {
    fn read(&mut self, _: u32, _: u32) -> u32 {
        panic!("unexpected device read")
    }
    fn write(&mut self, _: u32, _: u32, _: u32) {
        panic!("unexpected device write")
    }
}

fn state(cpu: &Cpu) -> (Vec<u8>, u64, u64, u64) {
    let mut s = Snap::saver();
    cpu.clone().snap(&mut s);
    (s.into_bytes(), cpu.calls, cpu.exceptions, cpu.tb_reads)
}

pub(super) fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
    let before = state(cpu);
    let epoch = mem.code_epoch();
    mem.clear_dirty();
    assert_eq!(run(cpu, mem), None);
    assert!(before == state(cpu));
    assert_eq!(mem.code_epoch(), epoch);
    assert_eq!(mem.dirty_pages().next(), None);
}

pub(super) fn check(cpu: &Cpu, expected: &Cpu, mem: &Mem, oracle: &Mem) {
    assert!(state(cpu) == state(expected));
    assert_eq!(mem.code_epoch(), oracle.code_epoch());
    assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
    for page in oracle.dirty_pages() {
        let size = 1 << CODE_PAGE_SHIFT;
        assert!(mem.ram(page, size) == oracle.ram(page, size));
    }
}

pub(super) fn recorded(
    range: std::ops::Range<u32>,
    count: usize,
    memory: fn() -> Mem,
    select: fn(u32, &[u32]) -> Option<Native>,
    differential: fn(u32, usize, Native, &mut Mem, &mut Mem),
) {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let profile = std::fs::read_to_string(path).expect("direct profile unavailable");
    let mut lines = profile.lines();
    assert!(lines.next() == Some("ppc-direct-v1\tE1"));
    let mut mem = memory();
    let mut oracle = memory();
    let mut seen = std::collections::BTreeSet::new();
    for line in lines {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !range.contains(&pc) {
            continue;
        }
        let mut words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
            .collect();
        let Some(run) = select(pc, &words) else {
            continue;
        };
        assert!(seen.insert(pc));
        for (i, &value) in words.iter().enumerate() {
            let addr = pc + 4 * i as u32;
            mem.write_u32(addr, value).unwrap();
            oracle.write_u32(addr, value).unwrap();
        }
        differential(pc, words.len(), run, &mut mem, &mut oracle);
        assert!(select(pc + 4, &words).is_none());
        assert!(select(pc, &words[1..]).is_none());
        for i in 0..words.len() {
            for bit in 0..32 {
                words[i] ^= 1 << bit;
                assert!(select(pc, &words).is_none());
                words[i] ^= 1 << bit;
            }
        }
    }
    assert_eq!(seen.len(), count);
}
