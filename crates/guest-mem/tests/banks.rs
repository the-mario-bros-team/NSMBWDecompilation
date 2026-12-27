//! Checked guest accesses must fault before touching either bank.
use guest_mem::{Fault, Mem, NullMmio, LOCKED_CACHE_SIZE, MEM1_SIZE, MEM2_SIZE};

fn memory() -> Mem {
    Mem::new(Box::new(NullMmio))
}
const BANKS: [(u32, usize); 3] = [
    (0x8000_0000, MEM1_SIZE),
    (0x9000_0000, MEM2_SIZE),
    (0xe000_0000, LOCKED_CACHE_SIZE),
];

#[test]
fn oversized_ranges_reject_without_arithmetic_overflow() {
    let mut m = memory();
    for (start, _) in BANKS {
        assert!(m.ram(start + 1, usize::MAX).is_none());
        assert!(m.ram_mut(start + 1, usize::MAX).is_none());
        assert!(m.mark_code(start + 1, usize::MAX).is_none());
        assert_eq!(m.view().offset(start + 1, usize::MAX), None);
    }
}

#[test]
fn oversized_chunk_watch_cannot_wrap_to_first_chunk() {
    let m = memory();
    let view = m.view();
    assert!(!view.watch(usize::MAX));
    assert_eq!(view.chunk_gen(usize::MAX), 0);
    assert_eq!(m.code_gen(u32::MAX), 0);
    assert!(view.watch(0));
    assert!(!view.watch(0));
}

#[test]
fn last_byte_is_accessible_in_every_bank() {
    let mut m = memory();
    for (start, len) in BANKS {
        let last = start + len as u32 - 1;
        m.write_u8(last, 0x5a).unwrap();
        assert_eq!(m.read_u8(last), Ok(0x5a));
        assert_eq!(
            m.read_u8(last + 1),
            Err(Fault {
                addr: last + 1,
                write: false
            })
        );
    }
}

#[test]
fn straddling_writes_are_atomic() {
    let mut m = memory();
    for (start, len) in BANKS {
        let end = start + len as u32;
        m.write_u64(end - 8, u64::MAX).unwrap();
        for n in 1..8 {
            let addr = end - n;
            assert_eq!(m.write_u64(addr, 0), Err(Fault { addr, write: true }));
            assert_eq!(m.read_u64(addr), Err(Fault { addr, write: false }));
        }
        assert_eq!(m.read_u64(end - 8), Ok(u64::MAX));
    }
}

#[test]
fn unaligned_big_endian_across_fast_page() {
    let mut m = memory();
    for base in [0x8000_0000, 0x9000_0000] {
        let p = base + 0x3f_fffd;
        m.write_u64(p, 0x0123_4567_89ab_cdef).unwrap();
        assert_eq!(m.read_u16(p + 1), Ok(0x2345));
        assert_eq!(m.read_u32(p + 3), Ok(0x6789_abcd));
        m.write_u32(p + 1, 0xaabb_ccdd).unwrap();
        m.write_u16(p + 5, 0x1234).unwrap();
        assert_eq!(m.read_u64(p), Ok(0x01aa_bbcc_dd12_34ef));
    }
}

#[test]
fn mirrors_share_writes_but_banks_are_distinct() {
    let mut m = memory();
    m.write_u32(3, 0xfeed_face).unwrap();
    m.write_u32(0xd000_0003, 0xcafe_babe).unwrap();
    for addr in [3, 0x8000_0003, 0xc000_0003] {
        assert_eq!(m.read_u32(addr), Ok(0xfeed_face));
    }
    for addr in [0x1000_0003, 0x9000_0003, 0xd000_0003] {
        assert_eq!(m.read_u32(addr), Ok(0xcafe_babe));
    }
}

#[test]
fn invalid_dma_source_or_destination_leaves_ram_unchanged() {
    let mut m = memory();
    let dst = 0x8000_3000;
    assert!(m.fill_ram(dst, 0xab, 32));
    for bad in [0x817f_fff0, 0x93ff_fff0, 0xe000_3ff0, 0xcc00_3000, u32::MAX] {
        assert!(!m.copy_ram_nonoverlapping(dst, bad, 32));
        assert!(!m.move_ram(bad, dst, 32));
        assert!(!m.fill_ram(bad, 1, 32));
        assert_eq!(m.ram(dst, 32), Some([0xab; 32].as_slice()));
    }
}

#[test]
fn overlapping_alias_requires_move() {
    let mut m = memory();
    m.write_u64(0x8000, 0x0123456789abcdef).unwrap();
    assert!(!m.copy_ram_nonoverlapping(0xc000_8001, 0x8000_8000, 7));
    assert!(m.move_ram(0xc000_8001, 0x8000_8000, 7));
    assert_eq!(m.read_u64(0x8000), Ok(0x010123456789abcd));
}

#[test]
fn dma_invalidates_both_code_pages_only_on_success() {
    let mut m = memory();
    let dst = 0x9000_0ff0;
    let (a, b) = m.mark_code(dst, 32).unwrap();
    assert_ne!(a, b);
    let before = (m.code_gen(a), m.code_gen(b));
    assert!(!m.copy_ram_nonoverlapping(dst, u32::MAX, 32));
    assert_eq!((m.code_gen(a), m.code_gen(b)), before);
    assert!(m.copy_ram_nonoverlapping(dst, 0x2000, 32));
    assert_ne!(m.code_gen(a), before.0);
    assert_ne!(m.code_gen(b), before.1);
}

#[test]
fn empty_dma_is_a_noop_even_at_address_ceiling() {
    let mut m = memory();
    let epoch = m.code_epoch();
    assert!(m.copy_ram_nonoverlapping(0, u32::MAX, 0));
    assert!(m.move_ram(u32::MAX, 1, 0));
    assert!(m.fill_ram(u32::MAX, 0, 0));
    assert_eq!(m.code_epoch(), epoch);
}

#[test]
fn unmapped_addresses_return_typed_faults() {
    let mut m = memory();
    for addr in [0x0180_0000, 0x1400_0000, 0xdead_beef, 0xffff_fffc, u32::MAX] {
        assert_eq!(m.read_u32(addr), Err(Fault { addr, write: false }));
        assert_eq!(m.write_u16(addr, 42), Err(Fault { addr, write: true }));
    }
}
