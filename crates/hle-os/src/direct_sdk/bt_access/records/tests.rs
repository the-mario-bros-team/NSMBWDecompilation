//! The application, ACL and power paths share these records for an E1 session.
use super::*;
use crate::direct_sdk::{
    checks::{check, NoIo},
    select,
};
use guest_cpu::{direct::Session, Cpu};

const ALIAS: u32 = 0x4000_0000;
const STACK: u32 = 0x8002_0800;
const DATA: u32 = 0x9001_0200;

#[test]
fn peer_and_service_layouts_match_broadcom_adapter() {
    use std::mem::{offset_of, size_of};
    assert_eq!(size_of::<service::Service>(), 16);
    assert_eq!(size_of::<Peer>(), 44);
    assert_eq!(offset_of!(Peer, trusted), 16);
    assert_eq!(offset_of!(Peer, handle), 24);
    assert_eq!(offset_of!(Peer, flags), 28);
    assert_eq!(offset_of!(Peer, state), 37);
    assert_eq!(offset_of!(Peer, unk_85), 42);
}

#[test]
fn callback_writes_resets_and_reused_peers_stay_local_to_each_slot() {
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    m.write_u32(NEXT_ID, u32::MAX).unwrap();
    for i in 0..16 {
        let p = TABLE + i * STRIDE;
        let s = service::TABLE + i * service::STRIDE;
        allocate(&mut m, p).unwrap();
        assert_eq!(timestamp(&mut m, p | ALIAS), Some(i.wrapping_sub(1)));
        service::set(&mut m, s | ALIAS, 0x200 + i as u16, i as u8, 20 + i).unwrap();
        service::channel(&mut m, s, false, i + 100).unwrap();
        service::publish(&mut m, s, 6).unwrap();
        let required = service::flags(&m, s | ALIAS).unwrap() as u8;
        let r = Request {
            callback: DATA + i * 4,
            context: 13 + i,
            origin: 1,
            required,
        };
        bind(&mut m, p, s).unwrap();
        request::<true>(&mut m, p | ALIAS, r).unwrap();
        set_state(&mut m, p, 3).unwrap();
        connect(&mut m, p, i as u16 + 2).unwrap();
        clock(&mut m, p | ALIAS, i).unwrap();
    }
    m.raw_write_u32(TABLE + 4, 0x8000_1133);
    m.write_u32((TABLE + 8) | ALIAS, DATA + 23).unwrap();
    m.raw_write_u8(TABLE + 0x76, 0x40);
    m.raw_write_u8(TABLE + 0x81, 0xff);
    assert_eq!(callback(&m, TABLE | ALIAS), Some(0x8000_1133));
    assert_eq!(context(&m, TABLE), Some(DATA + 23));
    assert_eq!(mark(&mut m, TABLE, Update::Named), Some(0x48));
    complete(&mut m, TABLE).unwrap();
    assert_eq!(required(&m, TABLE), Some(0xc0));
    let s = service::TABLE;
    m.raw_write_u16(s + 12, 0x7654);
    assert_eq!(service::port(&m, s | ALIAS), Some(0x7654));
    assert_eq!(service::port(&m, s + service::STRIDE), Some(0x201));
    m.ram_mut(TABLE + STRIDE, STRIDE as usize).unwrap().fill(0);
    allocate(&mut m, TABLE + STRIDE).unwrap();
    assert_eq!(handle(&m, TABLE + STRIDE), Some(0));
    with_native_state(|db: &mut Database| {
        assert_eq!(db.next_id, 15);
        assert_eq!(db.peers[0].callback, 0x8000_1133);
        assert_eq!(db.peers[0].context, DATA + 23);
        assert_eq!(db.peers[0].flags, 0x48);
        assert_eq!(db.peers[1].callback, 0);
        assert_eq!(db.peers[1].state, 0);
        for i in 2..16 {
            let d = db.peers[i];
            assert_eq!(d.service, s + i as u32 * service::STRIDE);
            assert_eq!((d.required, d.origin, d.state), (0x86, 1, 3));
            assert_eq!(d.handle, 2 + i as u16);
            assert_eq!(d.clock, 0x8000 + i as u16);
            assert_eq!(d.timestamp, i as u32 - 1);
        }
    })
    .unwrap();
    drop(session);
    let _next = Session::start_with_native(&[], false, true, select).unwrap();
    assert_eq!(
        with_native_state(|db: &mut Database| db.peers[0].flags),
        Some(0)
    );
    assert_eq!(flags(&m, TABLE), Some(0x48));
}

#[test]
fn short_fields_do_not_require_a_complete_record_or_touch_io() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    const END: u32 = 0x8180_0000;
    assert_eq!(set_handle(&mut m, 0xcc00_0000, 4), None);
    assert_eq!(set_handle(&mut m, END - 25, 4), None);
    set_handle(&mut m, END - 26, 0x1234).unwrap();
    assert_eq!(handle(&m, END - 26), Some(0x1234));
    assert_eq!(service::port(&m, END - 14), Some(0x1234));
    assert_eq!(service::publish(&mut m, END - 15, 1), Some(0x34));
    assert_eq!(service::flags(&m, END - 15), Some(0xb5));
    assert_eq!(feature(&m, END - 0x78, 0), Some(0xb5));
    assert_eq!(feature(&m, END - 0x78, 1), None);
    assert_eq!(state(&m, END - 0x80), Some(0xb5));
    assert_eq!(state(&m, END - 0x7f), None);
    assert_eq!(
        with_native_state(|db: &mut Database| db.peers[0].handle),
        Some(0)
    );
}

#[test]
fn registration_and_peer_procedures_match_e1_in_one_session() {
    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for p in [STACK - 256, DATA, API] {
            m.mark_code(p, 8192).unwrap();
        }
        m.write_u32(NEXT_ID, u32::MAX).unwrap();
        for i in 0..6 {
            m.write_u32(DATA + 4 * i, 0x8000_1043 + 4 * i).unwrap();
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8020_0480..=0x8020_a414).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|v| u32::from_str_radix(v, 16).unwrap())
            .collect();
        if let Some(run) = select(pc, &words) {
            for mem in [&mut m, &mut oracle] {
                for (i, w) in words.iter().enumerate() {
                    mem.write_u32(pc + 4 * i as u32, *w).unwrap();
                }
            }
            blocks.insert(pc, (words.len(), run));
        }
    }
    let _session = Session::start_with_native(&[], false, false, select).unwrap();
    let mut c = Cpu::new();
    let mut step = |pc, inputs: &[(usize, u32)]| {
        let &(count, run) = &blocks[&pc];
        c.pc = pc;
        c.gpr[1] = STACK;
        for &(r, value) in inputs {
            c.gpr[r] = value;
        }
        if pc == 0x8020_908c {
            // A callback replaced both words through the other alias.
            let p = c.gpr[31] ^ ALIAS;
            for mem in [&mut m, &mut oracle] {
                mem.write_u32(p + 4, 0x8000_3203).unwrap();
                mem.write_u32(p + 8, DATA + 17).unwrap();
            }
        }
        let mut expected = c.clone();
        m.clear_dirty();
        oracle.clear_dirty();
        for _ in 0..count {
            expected.step(&mut oracle).unwrap();
        }
        assert_eq!(run(&mut c, &mut m), Some(expected.pc), "{pc:x}");
        expected.finish_native_leaf(0);
        expected.pc = pc;
        expected.cycles -= count as u64;
        check(&c, &expected, &m, &oracle);
    };
    step(0x8020_76fc, &[(3, DATA)]);
    step(0x8020_76fc, &[(3, (API - 4) | ALIAS)]);
    step(0x8020_8988, &[(3, 3)]);
    step(0x8020_89a4, &[]);
    step(0x8020_8f6c, &[]);
    for i in 0..24 {
        let s = service::TABLE + i * service::STRIDE;
        step(
            0x8020_79b8,
            &[
                (20, i & 1),
                (22, i + 1),
                (24, 0x100 + i),
                (25, 4 + i),
                (28, i),
            ],
        );
        step(0x8020_79d4, &[(30, s | ALIAS)]);
        step(0x8020_79e8, &[(26, 0x4200 + i)]);
        step(0x8020_7a0c, &[(26, 0x5200 + i)]);
        step(0x8020_7a2c, &[(23, i | 0x62)]);
        step(0x8020_791c, &[]);
        step(0x8020_7928, &[]);
        step(0x8020_7934, &[]);
        step(0x8020_7940, &[]);
        step(0x8020_8228, &[(4, s)]);
        step(0x8020_8238, &[(4, s - service::STRIDE)]);
        step(0x8020_837c, &[(7, s | ALIAS)]);
        step(0x8020_8388, &[(4, service::TABLE)]);
        step(0x8020_86bc, &[(5, s), (27, i + 4)]);
        step(0x8020_86e4, &[(28, i + 0x5200)]);
    }
    for i in 0..16 {
        let p = TABLE + i * STRIDE;
        let s = service::TABLE + (23 - i) * service::STRIDE;
        step(0x8020_2308, &[(31, p)]);
        step(0x8020_2370, &[(31, p | ALIAS), (3, 0x400 + i)]);
        step(0x8020_1ff0, &[(30, p)]);
        step(0x8020_22b8, &[(4, BTM + i * STRIDE)]);
        step(0x8020_20ec, &[(28, DATA), (29, DATA + 48)]);
        step(0x8020_2104, &[]);
        step(0x8020_0480, &[(3, p)]);
        step(0x8020_048c, &[(6, i & 7)]);
        step(0x8020_8200, &[(26, 0x700 + i), (30, p)]);
        step(0x8020_8358, &[(4, s | ALIAS)]);
        step(0x8020_84d0, &[(27, i & 1), (28, 0x8000_5413)]);
        step(0x8020_8588, &[]);
        step(0x8020_859c, &[]);
        step(
            0x8020_87b4,
            &[
                (31, p),
                (5, s),
                (26, i & 1),
                (29, 0x8000_2033),
                (30, DATA + i),
            ],
        );
        step(0x8020_93c8, &[]);
        step(0x8020_95f0, &[]);
        step(0x8020_96d0, &[(28, 0x700 + i), (30, 0)]);
        step(0x8020_96f4, &[]);
        step(0x8020_9714, &[]);
        step(0x8020_a080, &[(3, p | ALIAS), (31, 0xbeef_0000 + i)]);
        step(0x8020_a104, &[(30, p)]);
        step(0x8020_a118, &[]);
        step(0x8020_a180, &[]);
        step(0x8020_a1b4, &[]);
        step(0x8020_8bd4, &[(31, p)]);
        step(0x8020_8bec, &[(29, BTM + 4)]);
        step(0x8020_8c1c, &[]);
        step(0x8020_8cbc, &[]);
        step(0x8020_8cf0, &[]);
        step(0x8020_8cfc, &[(30, 0)]);
        step(0x8020_8d48, &[]);
        step(0x8020_a210, &[(30, p | ALIAS)]);
        step(0x8020_a21c, &[]);
        step(0x8020_a23c, &[]);
        step(0x8020_a248, &[]);
        step(0x8020_a278, &[]);
        step(0x8020_8f0c, &[]);
        step(0x8020_8f98, &[]);
        step(0x8020_9034, &[]);
        step(0x8020_a414, &[]);
        step(0x8020_9058, &[]);
        step(0x8020_9064, &[]);
        step(0x8020_908c, &[]);
        step(0x8020_90a4, &[]);
    }
}
