//! E1 bta_hh_get_acl_q_info. See src/runtime/input.rs for the HID table
//! and event, src/runtime/bt.rs for L2CAP channel owners and queue fields.
//! Each call, including the register helpers, returns to the dispatcher.

use super::{
    bt_devices::{host, HID as HID_HOST},
    bt_l2cap::native,
    bt_reports::native as hid,
    compare, store, word, Native,
};
use guest_cpu::Cpu;
use guest_mem::Mem;

const HID_LINKS: u32 = 0x803d_4838;
#[cfg(test)]
const APP_CALLBACK: u32 = HID_HOST + 0x224;
const LOAD_PENDING: u32 = 0x803d_4c42;
const CREDITED: u32 = 0x803d_4c44;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801f_f024, 5) => (0x6363_6d13_3ea1_2e85, enter),
        (0x801f_f038, 5) => (0xb9d3_bbed_0deb_4641, clear_payload),
        (0x801f_f04c, 10) => (0x02a8_1897_747b_b9f6, check_slot::<true>),
        (0x801f_f060, 5) => (0x7f1d_1556_cfd7_7ef1, check_slot::<false>),
        (0x801f_f074, 3) => (0x5a00_b978_9713_babf, check_state),
        (0x801f_f080, 11) => (0x6d78_85d6_0223_b418, find_channel),
        (0x801f_f0ac, 2) => (0xd772_e4b6_4e46_bc97, check_channel),
        (0x801f_f0b4, 3) => (0x20a5_1bc3_2731_41fe, load_owner),
        (0x801f_f0c0, 3) => (0x9fb9_8a89_48f5_1147, check_owner),
        (0x801f_f0cc, 8) => (0x33ef_67c9_3c26_0098, copy_counts),
        (0x801f_f0e0, 3) => (0x29ed_8b67_ab7b_b477, next_slot),
        (0x801f_f0ec, 15) => (0x2c24_8c91_0ca4_7c6f, post_event),
        (0x801f_f128, 2) => (0x134c_2715_fff3_1b23, restore),
        (0x801f_f130, 4) => (0x5d54_2790_333b_3dda, leave),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn call(cpu: &mut Cpu, target: u32, resume: u32) -> Option<u32> {
    cpu.lr = resume;
    cpu.calls += 1;
    Some(target)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let frame = sp.wrapping_sub(0x40);
    let saved_lr = sp.wrapping_add(4);
    mem.ram(saved_lr, 4)?;
    store(mem, frame, sp)?;
    mem.write_u32(saved_lr, cpu.lr).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = frame;
    cpu.gpr[11] = sp;
    call(cpu, 0x802d_cd74, 0x801f_f038)
}

fn clear_payload(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[1].wrapping_add(8);
    cpu.gpr[4] = 0;
    cpu.gpr[5] = 0x1e;
    cpu.gpr[31] = 0;
    call(cpu, 0x8000_46b4, 0x801f_f04c)
}

fn check_slot<const FIRST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // r3 points 16 bytes before the control block. Only the low byte
    // indexes the table, but the loop comparison uses the full register.
    let slot = if FIRST {
        HID_HOST
    } else {
        cpu.gpr[29].wrapping_add((cpu.gpr[27] & 0xff) * 0x20)
    };
    let active = host::used(mem, slot.wrapping_add(16))?;
    if FIRST {
        cpu.gpr[27] = 0;
        cpu.gpr[29] = HID_HOST;
        cpu.gpr[30] = HID_LINKS;
    }
    cpu.gpr[0] = active;
    cpu.gpr[3] = slot;
    compare(cpu, active.cmp(&0));
    Some(if active == 0 {
        0x801f_f0e0
    } else {
        0x801f_f074
    })
}

fn check_state(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = host::state(mem, cpu.gpr[3].wrapping_add(16))?;
    cpu.gpr[0] = state;
    compare(cpu, state.cmp(&3));
    Some(if state == 3 { 0x801f_f080 } else { 0x801f_f0e0 })
}

// Field addresses relative to r28, which precedes the record by the
// six-byte header. The handle and the two halfwords span separate blocks.
struct AclRecord {
    handle: u32,
    recv_pending: u32,
    load: u32,
}

impl AclRecord {
    fn at(cursor: u32) -> Self {
        Self {
            handle: cursor.wrapping_add(6),
            recv_pending: cursor.wrapping_add(8),
            load: cursor.wrapping_add(10),
        }
    }
}

fn find_channel(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let handle = host::handle(mem, cpu.gpr[3].wrapping_add(16))? as u8;
    let offset = (cpu.gpr[31] & 0xff) * 6;
    let cursor = cpu.gpr[1].wrapping_add(8 + offset);
    let record = AclRecord::at(cursor);
    let link = u32::from(handle) * 0x34;
    let cid = cpu.gpr[30].wrapping_add(link + 0x16);
    mem.ram(record.handle, 1)?;
    mem.ram(cid, 2)?;
    // The handle can alias either byte of the channel id.
    mem.write_u8(record.handle, handle).unwrap();
    cpu.gpr[4] = u32::from(hid::channel(mem, cpu.gpr[30].wrapping_add(link), true).unwrap());
    cpu.gpr[0] = link;
    cpu.gpr[3] = 0;
    cpu.gpr[5] = offset;
    cpu.gpr[28] = cursor;
    call(cpu, 0x8021_7f88, 0x801f_f0ac)
}

// Missing channels and owners branch to the separate count increment.
fn check_channel(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let channel = cpu.gpr[3] as i32;
    compare(cpu, channel.cmp(&0));
    Some(if channel == 0 {
        0x801f_f0dc
    } else {
        0x801f_f0b4
    })
}

fn load_owner(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = native::owner(mem, cpu.gpr[3])?;
    cpu.gpr[3] = owner;
    compare(cpu, (owner as i32).cmp(&0));
    Some(if owner == 0 { 0x801f_f0dc } else { 0x801f_f0c0 })
}

fn check_owner(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let active = native::link_active(mem, cpu.gpr[3])?;
    cpu.gpr[0] = active;
    compare(cpu, active.cmp(&0));
    Some(if active == 0 {
        0x801f_f0dc
    } else {
        0x801f_f0cc
    })
}

fn halfword(mem: &Mem, addr: u32) -> Option<u16> {
    Some(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?))
}

fn copy_counts(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let owner = cpu.gpr[3];
    let record = AclRecord::at(cpu.gpr[28]);
    let pending = halfword(mem, owner.wrapping_add(0x4c))?;
    let load_addr = owner.wrapping_add(0x38);
    mem.ram(record.recv_pending, 4)?;
    mem.ram(load_addr, 2)?;
    mem.write_u16(record.recv_pending, pending).unwrap();
    // The first store may overlap the second source through a RAM mirror.
    let load = native::outstanding(mem, owner).unwrap();
    mem.write_u16(record.load, load).unwrap();
    cpu.gpr[0] = u32::from(load);
    cpu.gpr[31] = cpu.gpr[31].wrapping_add(1);
    next_slot(cpu, mem)
}

fn next_slot(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let index = cpu.gpr[27].wrapping_add(1);
    cpu.gpr[27] = index;
    compare(cpu, index.cmp(&16));
    Some(if index < 16 { 0x801f_f060 } else { 0x801f_f0ec })
}

struct AclHeader {
    credited: u16,
    load_pending: u16,
    count: u8,
}

fn post_event(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let payload = cpu.gpr[1].wrapping_add(8);
    // Snapshot all three inputs before writing an overlapping header.
    let header = AclHeader {
        credited: halfword(mem, CREDITED)?,
        load_pending: halfword(mem, LOAD_PENDING)?,
        count: cpu.gpr[31] as u8,
    };
    let callback = host::callback(mem, HID_HOST)?;
    mem.ram(payload, 6)?;
    mem.write_u16(payload, header.credited).unwrap();
    mem.write_u16(payload + 2, header.load_pending).unwrap();
    mem.write_u16(payload + 4, u16::from(header.count)).unwrap();
    cpu.gpr[0] = u32::from(header.count);
    cpu.gpr[3] = 0x0f;
    cpu.gpr[4] = payload;
    cpu.gpr[5] = u32::from(header.load_pending);
    cpu.gpr[6] = u32::from(header.credited);
    cpu.gpr[12] = callback;
    cpu.ctr = callback;
    // This block links through CTR even when the callback is zero.
    call(cpu, callback & !3, 0x801f_f128)
}

fn restore(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[11] = cpu.gpr[1].wrapping_add(0x40);
    call(cpu, 0x802d_cdc0, 0x801f_f130)
}

fn leave(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let lr = word(mem, cpu.gpr[1].wrapping_add(0x44))?;
    cpu.gpr[0] = lr;
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(0x40);
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::{Stop, XER_CA, XER_SO};
    use guest_mem::snap::{Snap, Snapshot};
    use guest_mem::{Mmio, CHUNK, CODE_PAGE_SHIFT};

    const SP: u32 = 0x8000_6000;
    const SLOT: u32 = 0x9000_2000;
    const LINKS: u32 = 0x8000_9000;
    const MIRROR: u32 = 0xd000_2000;

    struct NoIo;
    impl Mmio for NoIo {
        fn read(&mut self, _: u32, _: u32) -> u32 {
            panic!("unexpected device read")
        }
        fn write(&mut self, _: u32, _: u32, _: u32) {
            panic!("unexpected device write")
        }
    }

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for (addr, len) in [
            (SP - 0x40, 0x680),
            (SLOT, 0x50),
            (APP_CALLBACK, 6),
            (LOAD_PENDING, 6),
        ] {
            mem.mark_code(addr, len).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32, seed: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr = std::array::from_fn(|i| seed ^ (i as u32 * 0x0707_0707));
        cpu.gpr[1] = SP;
        cpu.gpr[3] = SLOT;
        cpu.gpr[27] = 0;
        cpu.gpr[28] = SP + 8;
        cpu.gpr[29] = SLOT;
        cpu.gpr[30] = LINKS;
        cpu.gpr[31] = 0;
        cpu.cr = 0xf123_4567 ^ seed;
        cpu.xer = (XER_SO | XER_CA) ^ seed;
        cpu.ctr = !seed;
        cpu.lr = 0x8000_1103 ^ seed;
        cpu.msr = seed;
        cpu.cycles = 73;
        cpu.calls = 17;
        cpu
    }

    fn check_cpu(cpu: &Cpu, expected: &Cpu) {
        let snapshot = |cpu: &Cpu| {
            let mut data = Snap::saver();
            cpu.clone().snap(&mut data);
            data.into_bytes()
        };
        assert!(snapshot(cpu) == snapshot(expected));
        assert_eq!(cpu.calls, expected.calls);
        assert_eq!(cpu.exceptions, expected.exceptions);
        assert_eq!(cpu.tb_reads, expected.tb_reads);
    }

    #[test]
    fn frame_and_slot_checks_stop_at_each_call_and_branch() {
        let mut mem = memory();
        let mut cpu = registers(0x801f_f024, 0);
        let lr = cpu.lr;
        assert_eq!(enter(&mut cpu, &mut mem), Some(0x802d_cd74));
        assert_eq!((cpu.gpr[11], cpu.lr, cpu.calls), (SP, 0x801f_f038, 18));
        assert_eq!(mem.read_u32(SP - 0x40), Ok(SP));
        assert_eq!(mem.read_u32(SP + 4), Ok(lr));
        mem.clear_dirty();
        assert_eq!(clear_payload(&mut cpu, &mut mem), Some(0x8000_46b4));
        assert_eq!(cpu.gpr[3..6], [SP - 0x38, 0, 0x1e]);
        assert!(mem.dirty_pages().next().is_none());
        assert_eq!(check_slot::<true>(&mut cpu, &mut mem), Some(0x801f_f0e0));
        assert_eq!((cpu.gpr[29], cpu.gpr[30]), (HID_HOST, HID_LINKS));
        let slot = HID_HOST + 0x20;
        mem.write_u8(slot + 0x28, 1).unwrap();
        mem.write_u8(slot + 0x2c, 3).unwrap();
        cpu.gpr[27] = 0x8000_0001;
        assert_eq!(check_slot::<false>(&mut cpu, &mut mem), Some(0x801f_f074));
        assert_eq!(cpu.gpr[3], slot);
        assert_eq!(check_state(&mut cpu, &mut mem), Some(0x801f_f080));
        assert_eq!(next_slot(&mut cpu, &mut mem), Some(0x801f_f0ec));
        assert_eq!(cpu.cr, 0x5123_4567);
        assert_eq!(restore(&mut cpu, &mut mem), Some(0x802d_cdc0));
        assert_eq!(leave(&mut cpu, &mut mem), Some(lr & !3));
        assert_eq!((cpu.gpr[1], cpu.lr, cpu.calls), (SP, lr, 20));
    }

    #[test]
    fn handle_and_counts_read_overlapping_mirrors_in_guest_order() {
        let mut mem = memory();
        let mut cpu = registers(0x801f_f080, 0);
        cpu.gpr[31] = 0x1234_5601;
        cpu.gpr[30] = (SP | 0x4000_0000) + 19 - 0x16 - 0x34 * 5;
        mem.write_u8(SLOT + 0x26, 5).unwrap();
        mem.write_u16(SP + 19, 0xabcd).unwrap();
        assert_eq!(find_channel(&mut cpu, &mut mem), Some(0x8021_7f88));
        assert_eq!(cpu.gpr[3..6], [0, 0xab05, 6]);
        assert_eq!(cpu.gpr[28], SP + 14);
        assert_eq!(check_channel(&mut cpu, &mut mem), Some(0x801f_f0dc));
        cpu.gpr[3] = LINKS;
        mem.write_u32(LINKS + 0x10, SLOT).unwrap();
        assert_eq!(load_owner(&mut cpu, &mut mem), Some(0x801f_f0c0));
        assert_eq!(cpu.cr_field(0), 9);
        mem.write_u8(SLOT, 1).unwrap();
        assert_eq!(check_owner(&mut cpu, &mut mem), Some(0x801f_f0cc));

        cpu.gpr[28] = MIRROR + 0x39 - 8;
        cpu.gpr[27] = u32::MAX;
        cpu.gpr[31] = u32::MAX;
        mem.write_u16(SLOT + 0x4c, 0x89ab).unwrap();
        mem.write_u16(SLOT + 0x38, 0xcdef).unwrap();
        let view = mem.view();
        let chunk = view.offset(SLOT, 0x50).unwrap() / CHUNK;
        view.watch(chunk);
        let generation = view.chunk_gen(chunk);
        let epoch = mem.code_epoch();
        mem.clear_dirty();
        assert_eq!(copy_counts(&mut cpu, &mut mem), Some(0x801f_f060));
        assert_eq!(mem.read_u32(SLOT + 0x39), Ok(0x89ab_cd89));
        assert_eq!((cpu.gpr[0], cpu.gpr[27], cpu.gpr[31]), (0xcd89, 0, 0));
        assert_eq!((cpu.cr, cpu.xer), (0x9123_4567, XER_SO | XER_CA));
        assert_eq!(mem.dirty_pages().count(), 1);
        assert_eq!(mem.code_epoch(), epoch + 2);
        assert_eq!(view.chunk_gen(chunk), generation + 2);
    }

    #[test]
    fn header_snapshots_live_fields_and_links_even_to_zero() {
        let mut mem = memory();
        for (payload, callback) in [(LOAD_PENDING, 0), (APP_CALLBACK, 0x8000_1237)] {
            let mut cpu = registers(0x801f_f0ec, 0);
            cpu.gpr[1] = (payload | 0x4000_0000) - 8;
            cpu.gpr[31] = 0xffff_ff83;
            mem.write_u16(CREDITED, 0x8123).unwrap();
            mem.write_u16(LOAD_PENDING, 0x45fe).unwrap();
            mem.write_u32(APP_CALLBACK, callback).unwrap();
            let epoch = mem.code_epoch();
            assert_eq!(post_event(&mut cpu, &mut mem), Some(callback & !3));
            assert_eq!(
                mem.ram(payload, 6).unwrap(),
                [0x81, 0x23, 0x45, 0xfe, 0, 0x83]
            );
            assert_eq!(cpu.gpr[3..7], [15, cpu.gpr[1] + 8, 0x45fe, 0x8123]);
            assert_eq!((cpu.gpr[12], cpu.ctr), (callback, callback));
            assert_eq!((cpu.lr, cpu.calls), (0x801f_f128, 18));
            assert_eq!(mem.code_epoch(), epoch + 3);
        }
    }

    // The first store is valid on several of these paths. The owner near
    // u32::MAX wraps the pending read into RAM but faults on the load read.
    const FAULTS: &[(u32, Native, usize, u32)] = &[
        (0x801f_f024, enter, 1, 0x817f_fffc),
        (0x801f_f060, check_slot::<false>, 29, 0x817f_ffd8),
        (0x801f_f074, check_state, 3, 0x9400_0000),
        (0x801f_f080, find_channel, 3, 0x8180_0000),
        (0x801f_f080, find_channel, 1, 0x817f_fff2),
        (0x801f_f080, find_channel, 30, 0x817f_ffe9),
        (0x801f_f0b4, load_owner, 3, 0x93ff_ffed),
        (0x801f_f0c0, check_owner, 3, 0xe000_4000),
        (0x801f_f0cc, copy_counts, 3, 0xffff_ffb4),
        (0x801f_f0cc, copy_counts, 28, 0x817f_fff6),
        (0x801f_f0ec, post_event, 1, 0x93ff_fff4),
        (0x801f_f130, leave, 1, 0xe000_3fb9),
    ];

    fn decline(run: Native, cpu: &mut Cpu, mem: &mut Mem) {
        let before = cpu.clone();
        let epoch = mem.code_epoch();
        assert!(run(cpu, mem).is_none());
        check_cpu(cpu, &before);
        assert_eq!(mem.code_epoch(), epoch);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn faults_and_devices_decline_before_any_mutation() {
        let mut mem = memory();
        for &(pc, run, reg, addr) in FAULTS {
            let mut cpu = registers(pc, 1);
            for invalid in [addr, 0xcc00_0100] {
                cpu.gpr[reg] = invalid;
                decline(run, &mut cpu, &mut mem);
            }
        }
    }

    fn example(pc: u32, case: usize, mem: &mut Mem) -> Cpu {
        let seed = (case as u32).wrapping_mul(0x9e37_79b9);
        let mut cpu = registers(pc, seed);
        cpu.gpr[1] += case as u32;
        cpu.gpr[27] = [0, 14, 15, 16, 0x8000_0001, u32::MAX][case % 6];
        cpu.gpr[31] = [0, 1, 0xff, 0x100, 0x1234_ff02, u32::MAX][case % 6];
        let active = [0, 1, 0x80, 0xff][case % 4];
        let pointer = [0, 1, SLOT, u32::MAX][case % 4];
        let handle = [0, 3, 0xff, 0x80][case % 4];
        let link = u32::from(handle) * 0x34 + 0x16;
        let dest = cpu.gpr[1] + 14 + (cpu.gpr[31] & 0xff) * 6;
        let slot = SLOT + (cpu.gpr[27] & 0xff) * 0x20;
        mem.write_u8(HID_HOST + 0x28, active).unwrap();
        mem.write_u8(slot + 0x28, active).unwrap();
        mem.write_u8(SLOT + 0x2c, [0, 2, 3, 0xff][case % 4])
            .unwrap();
        mem.write_u8(SLOT + 0x26, handle).unwrap();
        mem.write_u32(SLOT + 0x10, pointer).unwrap();
        mem.write_u8(SLOT, active).unwrap();
        mem.write_u16(SLOT + 0x4c, seed as u16).unwrap();
        mem.write_u16(SLOT + 0x38, (seed >> 16) as u16).unwrap();
        mem.write_u16(CREDITED, seed as u16).unwrap();
        mem.write_u16(LOAD_PENDING, (seed >> 16) as u16).unwrap();
        mem.write_u32(APP_CALLBACK, pointer).unwrap();
        mem.write_u32(cpu.gpr[1] + 0x44, !seed).unwrap();
        // Exercise independent live inputs at each block boundary.
        match (pc, case) {
            (0x801f_f038 | 0x801f_f128, _) => cpu.gpr[1] = !seed,
            (0x801f_f080, 4..=7) => cpu.gpr[30] = (dest | 0x4000_0000) - link - (seed & 1),
            (0x801f_f0ac, _) => cpu.gpr[3] = pointer,
            (0x801f_f0cc, 4..=6) => cpu.gpr[28] = MIRROR + 0x30 + case as u32 - 5,
            (0x801f_f0cc, 7) => cpu.gpr[28] = 0xffff_fff8,
            (0x801f_f0ec, 4..=7) => cpu.gpr[1] = (LOAD_PENDING | 0x4000_0000) - 8,
            (0x801f_f0ec, 8..=11) => cpu.gpr[1] = (APP_CALLBACK | 0x4000_0000) - 8,
            _ => {}
        }
        if pc == 0x801f_f080 {
            mem.write_u16(cpu.gpr[30] + link, seed as u16).unwrap();
        }
        mem.clear_dirty();
        cpu
    }

    fn check_writes(mem: &Mem, oracle: &Mem) {
        assert_eq!(mem.code_epoch(), oracle.code_epoch());
        assert!(mem.dirty_pages().eq(oracle.dirty_pages()));
        for page in oracle.dirty_pages() {
            let size = 1 << CODE_PAGE_SHIFT;
            assert!(mem.ram(page, size) == oracle.ram(page, size));
        }
    }

    fn compare_steps(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        for case in 0..12 {
            let mut cpu = example(pc, case, mem);
            let mut reference = example(pc, case, oracle);
            assert!(step(&mut reference, oracle).is_ok());
            assert!(run(&mut cpu, mem) == Some(reference.pc));
            // Undo only the retirement fields owned by direct::dispatch.
            reference.finish_native_leaf(0);
            reference.pc = pc;
            reference.cycles -= len as u64;
            check_cpu(&cpu, &reference);
            check_writes(mem, oracle);
        }
        for &(_, _, reg, addr) in FAULTS.iter().filter(|f| f.0 == pc) {
            let mut cpu = example(pc, 0, mem);
            let mut reference = example(pc, 0, oracle);
            cpu.gpr[reg] = addr;
            reference.gpr[reg] = addr;
            let fault = step(&mut reference, oracle);
            assert!(matches!(fault, Err(Stop::Fault { .. })));
            decline(run, &mut cpu, mem);
            assert!(step(&mut cpu, mem) == fault);
            check_cpu(&cpu, &reference);
            check_writes(mem, oracle);
        }
    }

    #[test]
    fn recorded_e1_blocks_match_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut mem = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(0x801f_f024..0x801f_f140).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            seen.insert(pc);
            assert!(words.len() > 1);
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                mem.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                oracle.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            compare_steps(pc, words.len(), run, &mut mem, &mut oracle);
        }
        assert_eq!(seen.len(), 14);
    }
}
