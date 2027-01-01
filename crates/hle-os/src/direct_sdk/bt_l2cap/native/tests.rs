//! Packet, channel and registration records must agree across guest calls.
use super::*;
use crate::direct_sdk::{checks::NoIo, select};
use guest_cpu::direct::Session;

const ALIAS: u32 = 0x4000_0000;

#[test]
fn session_reloads_restored_fields_and_rejects_interior_slots() {
    let mut m = Mem::new(Box::new(NoIo));
    let session = Session::start_with_native(&[], false, true, select).unwrap();
    let p = CHANNELS + 9 * 124;
    let link = LINKS + 3 * 92;
    let service = SERVICES + 7 * 44;
    claim(&mut m, service, 0x11).unwrap();
    connect(&mut m, p | ALIAS, 255, service, 0x42).unwrap();
    m.write_u32(p + 16, link).unwrap();
    m.write_u8(link + 49, 255).unwrap();
    assert_eq!(request(&mut m, p, link | ALIAS), 255);
    assert_eq!(identifier(&m, p, false), Some(0));
    assert_eq!(mark(&mut m, p, 1), Some((1, 0)));
    m.write_u8((p | ALIAS) + 52, 0x81).unwrap();
    assert_eq!(mark(&mut m, p, 2), Some((0x83, 1)));
    m.write_u16((p | ALIAS) + 22, 0x88).unwrap();
    assert_eq!(remote_cid(&m, p), Some(0x88));
    m.write_u32((service | ALIAS) + 36, 0x8000_1053).unwrap();
    assert_eq!(callback(&m, service, 36), Some(0x8000_1053));
    // Synthetic descriptors may not evict a real device, even if they
    // straddle the gap between the channel and service pools.
    assert_eq!(index(&m, p + 1, CHANNELS, 124, 10), None);
    assert_eq!(index(&m, p + 124, CHANNELS, 124, 10), None);
    assert_eq!(index(&m, p | ALIAS, CHANNELS, 124, 10), Some(9));
    let short = 0x8180_0000 - 54;
    m.track_writes();
    m.clear_dirty();
    assert!(connect(&mut m, short, 1, service, 2).is_none());
    assert_eq!(m.dirty_pages().next(), None);
    assert_eq!(mark(&mut m, short, 1), Some((1, 0)));
    with_native_state(|host: &mut Host| {
        let channel = host.channels[9];
        assert_eq!(
            (
                channel.service,
                channel.remote_id,
                channel.remote_cid,
                channel.configured
            ),
            (service, 255, 0x88, 0x83)
        );
        assert_eq!(host.services[7].api[8], 0x8000_1053);
        assert!(host.channels[..9].iter().all(|c| c.service == 0));
    })
    .unwrap();
    drop(session);
    let _new = Session::start_with_native(&[], false, true, select).unwrap();
    with_native_state(|host: &mut Host| {
        assert!(host.services.iter().all(|s| s.active == 0));
        assert!(host.channels.iter().all(|c| c.configured == 0));
    })
    .unwrap();
}

#[test]
fn registered_channels_and_credit_returns_match_e1_in_one_session() {
    use crate::direct_sdk::checks::check;
    use guest_cpu::Cpu;

    let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
        return;
    };
    const STACK: u32 = 0x8002_0800;
    const API: u32 = 0x9001_0200;
    const CFG: u32 = 0x8004_0100;
    let memory = || {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for addr in [STACK - 256, TRACE, API, CFG] {
            m.mark_code(addr, 4096).unwrap();
        }
        m.write_u16(TRACE + 4, 11).unwrap();
        m.write_u16(CFG + 4, 640).unwrap();
        for i in 0..10 {
            m.write_u32(API + i * 4, 0x8000_1013 + i * 4).unwrap();
        }
        m
    };
    let (mut m, mut oracle) = (memory(), memory());
    let mut blocks = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
        let mut fields = line.split('\t');
        let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
        if !(0x8021_2600..0x8021_8400).contains(&pc) {
            continue;
        }
        let words: Vec<_> = fields
            .skip(1)
            .map(|s| u32::from_str_radix(s, 16).unwrap())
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
    for i in 0..10 {
        let p = CHANNELS + i * 124;
        let link = LINKS + (i % 4) * 92;
        let svc = SERVICES + (i % 8) * 44;
        let cid = 64 + i;
        let psm = 1 + 2 * i;
        for mem in [&mut m, &mut oracle] {
            mem.write_u8(p, 1).unwrap();
            mem.write_u32(p + 16, link).unwrap();
            mem.write_u16(p + 20, cid as u16).unwrap();
            mem.write_u16(p + 58, 640).unwrap();
            mem.write_u8(link, 1).unwrap();
        }
        let mut step = |pc, inputs: &[(usize, u32)]| {
            let &(count, run) = &blocks[&pc];
            c.pc = pc;
            c.gpr[1] = STACK;
            for &(r, value) in inputs {
                c.gpr[r] = value;
            }
            let mut expected = c.clone();
            m.clear_dirty();
            oracle.clear_dirty();
            for _ in 0..count {
                expected.step(&mut oracle).unwrap();
            }
            assert_eq!(run(&mut c, &mut m), Some(expected.pc), "{pc:x} slot {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= count as u64;
            check(&c, &expected, &m, &oracle);
        };
        if i < 8 {
            step(0x8021_2718, &[(29, psm)]);
            step(0x8021_8008, &[(3, psm), (4, svc | ALIAS)]);
            step(0x8021_27a0, &[(5, svc), (30, API)]);
            step(0x8021_8064, &[(3, psm), (4, svc)]);
        }
        if i < 4 {
            step(0x8021_6938, &[(31, link | ALIAS)]);
            step(0x8021_47ac, &[(3, 1), (31, link)]);
            step(0x8021_47c4, &[(31, link)]);
            step(0x8021_4948, &[(3, link), (29, 0x20 + i)]);
            step(0x8021_4958, &[(3, link)]);
            step(0x8021_52bc, &[(28, link), (27, 3)]);
        }
        step(0x8021_7f94, &[(4, cid)]);
        step(0x8021_5f3c, &[(3, p), (16, svc), (17, 0x80 + i), (25, 11)]);
        step(0x8021_3240, &[(3, p | ALIAS)]);
        step(0x8021_3470, &[(28, p)]);
        step(0x8021_3718, &[(29, p | ALIAS)]);
        step(0x8021_3758, &[(29, p)]);
        step(0x8021_2bcc, &[(3, p), (27, 11)]);
        step(0x8021_3b20, &[(31, p)]);
        step(0x8021_82a0, &[(3, p), (4, CFG)]);
        step(0x8021_6ff0, &[(3, p), (4, CFG)]);
        step(0x8021_7070, &[(3, p), (30, p | ALIAS)]);
        step(0x8021_62b0, &[(3, p), (25, 0xff)]);
        step(0x8021_3d0c, &[(29, p), (30, CFG)]);
        step(0x8021_3e90, &[(29, p)]);
        step(0x8021_3d44, &[(29, p | ALIAS)]);
        step(0x8021_3d58, &[(29, p)]);
        step(0x8021_3d98, &[(29, p), (30, CFG)]);
        step(0x8021_4190, &[(31, p), (27, CFG)]);
        step(0x8021_2fd4, &[(3, p), (29, CFG)]);
        step(0x8021_4e24, &[(3, link)]);
        step(0x8021_53d0, &[(3, link | ALIAS), (26, 1)]);
        step(0x8021_53f0, &[(3, link)]);
        step(0x8021_5408, &[(3, link), (27, 0), (28, TRACE)]);
        assert_eq!(state(&m, p), Some(6));
        assert_eq!(remaining(&m, link), Some(3));
        assert_eq!(outstanding(&m, link), Some(0));
        assert_eq!(available(&m, TRACE), Some(11));
    }
}

#[test]
fn registration_pairs_follow_every_mirrored_overlap() {
    let _session = Session::start_with_native(&[], false, true, select).unwrap();
    let mut m = Mem::new(Box::new(NoIo));
    let dest = SERVICES + 4;
    for delta in -40i32..=40 {
        let src = dest.wrapping_add_signed(delta);
        let mut image: Vec<u8> = (0..120).map(|i| (i * 37 + 15) as u8).collect();
        m.ram_mut(dest - 40, 120).unwrap().copy_from_slice(&image);
        for off in (0..40).step_by(8) {
            let start = (40 + delta) as usize + off;
            image.copy_within(start..start + 8, 40 + off);
        }
        let r4 = install(&mut m, SERVICES | ALIAS, src).unwrap();
        assert_eq!(m.ram(dest - 40, 120).unwrap(), image, "delta {delta}");
        assert_eq!(r4, word(&m, dest + 32).unwrap());
        with_native_state(|h: &mut Host| {
            for i in 0..10 {
                assert_eq!(h.services[0].api[i], word(&m, dest + i as u32 * 4).unwrap());
            }
        })
        .unwrap();
    }
}
