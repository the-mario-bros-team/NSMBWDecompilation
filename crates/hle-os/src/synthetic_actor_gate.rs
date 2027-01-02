// The dispatcher uses a Rust-only result type in its native calling convention.
#![allow(improper_ctypes_definitions)]

use super::*;
use guest_cpu::recomp::{self, FnInfo, Rt};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

#[path = "synthetic_ax_snapshot.rs"]
mod synthetic_ax_snapshot;
#[path = "synthetic_direct.rs"]
mod synthetic_direct;
#[path = "synthetic_di_fst.rs"]
mod synthetic_di_fst;
#[path = "synthetic_gx_field.rs"]
mod synthetic_gx_field;
#[path = "synthetic_isfs_vectors.rs"]
mod synthetic_isfs_vectors;

const ACTOR: u32 = 0x817f_0000;
const PARK: u32 = ACTOR + 0x100;
const STATE: u32 = 0x93f0_4000;
const HEADER: u32 = 0x93f0_0000;
const TABLE: u32 = 0x93f0_0100;
const ENTRY: RelAddress = RelAddress {
    module: 1,
    section: 1,
    offset: 0,
};
const WORDS: [u32; 4] = [
    0x8083_0000, // lwz r4,0(r3)
    0x3884_0003, // addi r4,r4,3
    0x9083_0000, // stw r4,0(r3)
    0x4e80_0020, // blr
];
static NATIVE: [FnInfo; 1] = [FnInfo {
    start: ACTOR,
    words: &WORDS,
    entries: &[ACTOR],
    f: tick,
}];

guest_cpu::guest_fn! {
    pub fn tick(cpu: &mut Cpu, mem: &mut Mem, rt: &mut Rt) -> recomp::R {
        if !rt.enter(mem, 0) {
            return Ok(());
        }
        let state = cpu.gpr[3];
        cpu.gpr[4] = mem.read_u32(state).unwrap().wrapping_add(3);
        mem.write_u32(state, cpu.gpr[4]).unwrap();
        cpu.cycles += WORDS.len() as u64;
        recomp::slice(cpu, mem, rt, cpu.lr);
        Ok(())
    }
}

struct DiscFixture(PathBuf);

impl DiscFixture {
    fn new() -> Self {
        static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "hle-native-actor-{}-{nonce}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        let fixture = Self(path);
        let sys = fixture.0.join("sys");
        fs::create_dir(&sys).unwrap();
        let mut boot = [0u8; 0x440];
        boot[..6].copy_from_slice(b"TEST00");
        boot[0x420..0x424].copy_from_slice(&0x1000u32.to_be_bytes());
        boot[0x424..0x428].copy_from_slice(&0x1100u32.to_be_bytes());
        fs::write(sys.join("boot.bin"), boot).unwrap();
        fs::write(sys.join("bi2.bin"), []).unwrap();
        fs::write(sys.join("apploader.img"), []).unwrap();
        let mut dol = [0u8; 0x100];
        dol[0xe0..0xe4].copy_from_slice(&PARK.to_be_bytes());
        fs::write(sys.join("main.dol"), dol).unwrap();
        let mut fst = [0u8; 12];
        fst[0] = 1; // root directory, with no children
        fst[8..].copy_from_slice(&1u32.to_be_bytes());
        fs::write(sys.join("fst.bin"), fst).unwrap();
        fs::write(fixture.0.join("tmd.bin"), [0u8; 0x18c]).unwrap();
        fixture
    }

    fn boot(&self, name: &str) -> System {
        // AUX is a reserved device name on Windows, even under a temp directory.
        let name = if name.eq_ignore_ascii_case("aux") {
            "nand-aux"
        } else {
            name
        };
        let mut system = System::boot(&self.0, self.0.join(name)).unwrap();
        system.memcpy_validator = None;
        system.native_memcpy = None;

        for (index, word) in WORDS.into_iter().enumerate() {
            system
                .mem
                .write_u32(ACTOR + 4 * index as u32, word)
                .unwrap();
        }
        for (address, word) in [
            (PARK, 0x4800_0000), // branch to self until the field ends
            (STATE, 100),
            (MODULE_LIST_HEAD, HEADER),
            (HEADER, ENTRY.module),
            (HEADER + 12, 2),
            (HEADER + 16, TABLE),
            (TABLE + 8, ACTOR | 1),
            (TABLE + 12, WORDS.len() as u32 * 4),
        ] {
            system.mem.write_u32(address, word).unwrap();
        }
        system
    }
}

impl Drop for DiscFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn step_actor(system: &mut System) -> (Vec<u8>, u64) {
    system.cpu.pc = system.resolve_rel_address(ENTRY, 4, true).unwrap();
    system.cpu.gpr[3] = STATE;
    system.cpu.lr = PARK;
    system.run_field(system.cpu.cycles + SLICE).unwrap();
    assert_eq!(system.cpu.pc, PARK);
    let mut snap = Snap::saver();
    system.cpu.snap(&mut snap);
    (snap.into_bytes(), system.mem.hash())
}

mod lockstep_replay {
    use super::*;

    const VALUE: u32 = 0x8050_0000;
    const TAIL: u32 = ACTOR + 16;

    unsafe fn update(
        rt: &mut (dyn GuestRuntime + 'static),
        g: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        let value = rt.memory().read_u32(g[3]).unwrap();
        rt.memory()
            .write_u32(g[3], value + 3 + u32::from(g[5] == 1))
            .unwrap();
        g[3] + u32::from(g[5] == 2)
    }

    fn setup(fixture: &DiscFixture, replay: bool) -> System {
        let mut s = fixture.boot("replay");
        // This loop crosses the first poll before the actor's read/modify/write.
        let delay = [
            0x3880_012c, // li r4,300
            0x7c89_03a6, // mtctr r4
            0x3884_ffff, // addi r4,r4,-1
            0x4200_fffc, // bdnz -4
        ];
        for (i, word) in delay.into_iter().chain(WORDS).enumerate() {
            s.mem.write_u32(ACTOR + i as u32 * 4, word).unwrap();
        }
        s.mem.write_u32(VALUE, 100).unwrap();
        s.cpu.pc = ACTOR;
        s.cpu.lr = PARK;
        s.cpu.gpr[3] = VALUE;
        s.cpu.gpr[5] = 0;
        s.cpu.msr &= !MSR_EE;
        s.set_native_lockstep(true, 1);
        s.register_native(ACTOR, update);
        let mut shadow = ShadowRuntime::new();
        shadow.replay_slices = replay;
        s.native_shadow = Some(shadow);
        s
    }

    #[test]
    fn nested_checks_restore_outer_entry_and_keep_independent_failures() {
        const CHILD: u32 = ACTOR + 0x80;
        unsafe fn parent(
            rt: &mut (dyn GuestRuntime + 'static),
            g: &[u32; 32],
            _: &[[f64; 2]; 32],
        ) -> u32 {
            let value = rt.memory().read_u32(VALUE).unwrap() + 4;
            rt.memory().write_u32(VALUE, value).unwrap();
            rt.memory().write_u32(VALUE + 0x1000, value).unwrap();
            g[3] + u32::from(g[5] == 1)
        }
        unsafe fn child(
            rt: &mut (dyn GuestRuntime + 'static),
            g: &[u32; 32],
            _: &[[f64; 2]; 32],
        ) -> u32 {
            let value = rt.memory().read_u32(VALUE).unwrap() + 3;
            rt.memory().write_u32(VALUE, value).unwrap();
            rt.memory().write_u32(VALUE + 0x1000, value).unwrap();
            if g[5] == 2 {
                rt.memory().write_u32(VALUE + 0x2000, 99).unwrap();
            }
            g[3]
        }
        let caller = [
            0x9421_ffe0, // stwu r1,-32(r1)
            0x7c08_02a6, // mflr r0
            0x9001_0024, // stw r0,36(r1)
            0x8083_0000, // lwz r4,0(r3)
            0x3884_0001, // addi r4,r4,1
            0x9083_0000, // stw r4,0(r3)
            0x4800_0059, // bl CHILD
            0x8001_0024, // lwz r0,36(r1)
            0x7c08_03a6, // mtlr r0
            0x3821_0020, // addi r1,r1,32
            0x4e80_0020,
        ];
        let callee = [WORDS[0], WORDS[1], WORDS[2], 0x9083_1000, WORDS[3]];
        for fault in 0..=2 {
            let fixture = DiscFixture::new();
            let mut s = setup(&fixture, true);
            s.cpu.gpr[1] = 0x8160_0000;
            s.cpu.gpr[5] = fault;
            for (base, words) in [(TAIL, &caller[..]), (CHILD, &callee[..])] {
                for (i, &word) in words.iter().enumerate() {
                    s.mem.write_u32(base + i as u32 * 4, word).unwrap();
                }
            }
            s.register_native(ACTOR, parent);
            s.register_native(CHILD, child);
            s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
            let outer = u64::from(fault == 1);
            let inner = u64::from(fault == 2);
            assert_eq!(
                s.native_per_body(),
                vec![(ACTOR, 1 - outer, outer, 0), (CHILD, 1 - inner, inner, 0)]
            );
            assert_eq!(s.mem.read_u32(VALUE), Ok(104));
            assert_eq!(s.mem.read_u32(VALUE + 0x1000), Ok(104));
            assert_eq!(s.mem.read_u32(VALUE + 0x2000), Ok(0));
            assert_eq!(s.cpu.gpr[3], VALUE);
        }
    }

    const CHAIN: u32 = 0x817f_4000;

    /// Level `r7` of a call chain: adds 1 to every slot from its own down,
    /// as the original and its callees do. `r5` selects one level (1-based)
    /// to get it wrong: low byte writes an extra word, bit 8 returns r3 + 1.
    unsafe fn level(rt: &mut (dyn GuestRuntime + 'static), g: &[u32; 32], _: &[[f64; 2]; 32]) -> u32 {
        let me = g[7];
        for slot in me..CHAIN_LEVELS.get() {
            let at = VALUE + 4 * slot;
            let value = rt.memory().read_u32(at).unwrap();
            rt.memory().write_u32(at, value + 1).unwrap();
        }
        let faulty = g[5] & 0xff == me + 1;
        if faulty {
            let value = rt.memory().read_u32(VALUE + 4 * me).unwrap();
            rt.memory().write_u32(VALUE + 4 * me, value + 1).unwrap();
        }
        g[3] + u32::from(g[5] & 0x100 != 0 && faulty)
    }

    std::thread_local! {
        static CHAIN_LEVELS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// `levels` functions, each spinning past a poll, bumping its own slot,
    /// and calling the next. Returns the system, ready to run level 0.
    fn chain(fixture: &DiscFixture, levels: u32, fault: u32) -> System {
        CHAIN_LEVELS.set(levels);
        let mut s = setup(fixture, true);
        for k in 0..levels {
            let base = CHAIN + k * 0x40;
            let off = 4 * k;
            let words: Vec<u32> = if k + 1 < levels {
                vec![
                    0x9421_ffe0,          // stwu r1,-32(r1)
                    0x7c08_02a6,          // mflr r0
                    0x9001_0024,          // stw r0,36(r1)
                    0x3880_0000 | 300,    // li r4,300
                    0x7c89_03a6,          // mtctr r4
                    0x3884_ffff,          // addi r4,r4,-1
                    0x4200_fffc,          // bdnz -4
                    0x80c3_0000 | off,    // lwz r6,off(r3)
                    0x38c6_0001,          // addi r6,r6,1
                    0x90c3_0000 | off,    // stw r6,off(r3)
                    0x38e0_0000 | (k + 1), // li r7,k+1
                    0x4800_0015,          // bl next level
                    0x8001_0024,          // lwz r0,36(r1)
                    0x7c08_03a6,          // mtlr r0
                    0x3821_0020,          // addi r1,r1,32
                    0x4e80_0020,          // blr
                ]
            } else {
                vec![0x80c3_0000 | off, 0x38c6_0001, 0x90c3_0000 | off, 0x4e80_0020]
            };
            for (i, w) in words.into_iter().enumerate() {
                s.mem.write_u32(base + 4 * i as u32, w).unwrap();
            }
            s.register_native(base, level);
        }
        for k in 0..levels {
            s.mem.write_u32(VALUE + 4 * k, 0).unwrap();
        }
        s.cpu.pc = CHAIN;
        s.cpu.gpr[1] = 0x8160_0000;
        s.cpu.gpr[5] = fault;
        s.cpu.gpr[7] = 0;
        s
    }

    #[test]
    fn a_three_level_chain_validates_every_body_and_each_level_still_fails_alone() {
        for (fault, bad) in [(0, None), (1, Some(0)), (2, Some(1)), (3, Some(2)), (0x101, Some(0)), (0x102, Some(1)), (0x103, Some(2))] {
            let fixture = DiscFixture::new();
            let mut s = chain(&fixture, 3, fault);
            s.run_field(s.cpu.cycles + 12 * SLICE).unwrap();
            let expect: Vec<_> = (0..3)
                .map(|k| (CHAIN + k * 0x40, u64::from(Some(k) != bad), u64::from(Some(k) == bad), 0))
                .collect();
            assert_eq!(s.native_per_body(), expect, "fault {fault:#x}");
            assert_eq!(s.cpu.pc, PARK);
            assert_eq!(s.cpu.gpr[3], VALUE);
            assert_eq!(s.mem.read_u32(VALUE + 8), Ok(1));
        }
    }

    #[test]
    fn exceeding_the_suspended_stack_drops_only_the_oldest_call() {
        let fixture = DiscFixture::new();
        let mut s = chain(&fixture, 10, 0);
        s.run_field(s.cpu.cycles + 60 * SLICE).unwrap();
        let report = s.native_per_body();
        assert_eq!(report.len(), 10);
        assert_eq!(report[0], (CHAIN, 0, 0, 1));
        for (k, row) in report.iter().enumerate().skip(1) {
            assert_eq!(*row, (CHAIN + k as u32 * 0x40, 1, 0, 0), "level {k}");
        }
        assert_eq!(s.native_report().1, 0);
    }

    #[test]
    fn nested_replay_has_its_own_dirty_page_budget() {
        let fixture = DiscFixture::new();
        let mut s = setup(&fixture, true);
        s.register_native(TAIL, update);
        s.cpu.pc = TAIL;
        s.cpu.lr = PARK + 4;
        s.cpu.gpr[1] = 0x8160_0000;
        assert!(!s.run_native(TAIL));
        s.native_pending.as_mut().unwrap().crossed_slice = true;
        for i in 1..=REPLAY_PAGES {
            s.mem.write_u32(VALUE + (i * PAGE) as u32, 1).unwrap();
        }
        // Only the parent exceeds its budget when the child writes VALUE.
        s.cpu.pc = ACTOR;
        s.cpu.lr = PARK;
        s.cpu.gpr[1] -= 32;
        assert!(!s.run_native(ACTOR));
        s.native_pending.as_mut().unwrap().crossed_slice = true;
        for _ in 0..606 {
            s.cpu.step(&mut s.mem).unwrap();
        }
        assert_eq!(s.cpu.pc, PARK);
        s.finish_with_parent();
        assert_eq!(s.native_per_body(), vec![(TAIL, 0, 0, 1), (ACTOR, 1, 0, 0)]);
    }

    #[test]
    fn long_replay_still_checks_ram_and_declines_over_budget() {
        // `li r4,3000` is ~6k cycles, within the replay budget; `lis r4,1`
        // (65536 iterations, ~131k cycles) was over the old cap; `lis r4,3` (196608 iterations, ~393k cycles) is over `REPLAY_CYCLES`.
        for (first, fault, expected) in [
            (0x3880_0bb8u32, 0, (1, 0, 0)),
            (0x3880_0bb8, 1, (0, 1, 0)),
            (0x3c80_0003, 0, (0, 0, 1)),
        ] {
            let fixture = DiscFixture::new();
            let mut s = setup(&fixture, true);
            s.mem.write_u32(ACTOR, first).unwrap();
            s.cpu.gpr[5] = fault;
            s.run_field(s.cpu.cycles + 900 * SLICE).unwrap();
            assert_eq!(s.native_report(), (expected.0, expected.1));
            assert_eq!(s.native_inconclusive(), expected.2);
            assert_eq!(s.mem.read_u32(VALUE), Ok(103));
        }
    }

    #[test]
    fn validates_across_poll_without_changing_machine() {
        let fixture = DiscFixture::new();
        let mut old = setup(&fixture, false);
        let mut new = setup(&fixture, true);
        for s in [&mut old, &mut new] {
            s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
            assert_eq!(s.mem.read_u32(VALUE), Ok(103));
            assert_eq!(s.cpu.pc, PARK);
        }
        assert_eq!(old.native_per_body(), vec![(ACTOR, 0, 0, 1)]);
        assert_eq!(new.native_per_body(), vec![(ACTOR, 1, 0, 0)]);
        assert!(same_cpu_state(&mut old.cpu, &mut new.cpu));
        assert_eq!(old.steps, new.steps);
        assert_eq!(old.mem.hash(), new.mem.hash());
    }

    /// The live call took a `replace` shortcut (zero instructions) where a raw
    /// PowerPC replay would run the target's `blr`: the replay must take the
    /// same shortcut to validate, and a wrong body must still fail.
    #[test]
    fn replay_takes_the_same_replace_shortcut_as_live() {
        for fault in [0, 1] {
            let fixture = DiscFixture::new();
            let mut s = fixture.boot("replay-replace");
            let target = s.addrs.return_at_once[0];
            assert_ne!(target, 0);
            let delay_then_call = [
                0x3880_012c, // li r4,300
                0x7c89_03a6, // mtctr r4
                0x3884_ffff, // addi r4,r4,-1
                0x4200_fffc, // bdnz -4 (crosses the first poll)
                0x7d88_02a6, // mflr r12
                0x3d60_0000 | (target >> 16),     // lis r11,hi
                0x616b_0000 | (target & 0xffff),  // ori r11,r11,lo
                0x7d69_03a6, // mtctr r11
                0x4e80_0421, // bctrl
                0x7d88_03a6, // mtlr r12
                0x8003_0000, // lwz r0,0(r3)
                0x3800_0000 | 0, // placeholder replaced below
                0x9003_0000, // stw r0,0(r3)
                0x4e80_0020, // blr
            ];
            let mut words = delay_then_call;
            words[11] = 0x3000_0003; // addic r0,r0,3 (not addi: r0 would read as 0)
            for (i, word) in words.into_iter().enumerate() {
                s.mem.write_u32(ACTOR + i as u32 * 4, word).unwrap();
            }
            s.mem.write_u32(target, 0x4e80_0020).unwrap(); // blr
            s.mem.write_u32(VALUE, 100).unwrap();
            s.cpu.pc = ACTOR;
            s.cpu.lr = PARK;
            s.cpu.gpr[3] = VALUE;
            s.cpu.gpr[5] = fault;
            s.cpu.msr &= !MSR_EE;
            s.set_native_lockstep(true, 1);
            s.register_native(ACTOR, update);
            let mut shadow = ShadowRuntime::new();
            shadow.replay_slices = true;
            s.native_shadow = Some(shadow);
            s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
            assert_eq!(s.mem.read_u32(VALUE), Ok(103));
            if fault == 0 {
                assert_eq!(s.native_per_body(), vec![(ACTOR, 1, 0, 0)]);
            } else {
                assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 1, 0)]);
            }
        }
    }

    /// A call that reads the time base after crossing a poll validates: the
    /// replay and the body are both fed the original's logged value.
    #[test]
    fn cross_slice_mftb_replays_the_logged_reads() {
        const TIME: u32 = ACTOR + 0x200;
        unsafe fn timed(
            rt: &mut (dyn GuestRuntime + 'static),
            g: &[u32; 32],
            _: &[[f64; 2]; 32],
        ) -> u32 {
            let now = rt.call_registers(TIME, &[], &[]).unwrap().r3;
            let fault = u32::from(g[5] == 1);
            rt.memory().write_u32(g[3] + 4, now ^ fault).unwrap();
            g[3] + u32::from(g[5] == 2)
        }
        for (fault, first) in [(0, false), (1, false), (2, false), (0, true), (1, true), (2, true)] {
            let fixture = DiscFixture::new();
            let mut s = fixture.boot("replay-mftb");
            let mut words = [
                0x3880_012c, // li r4,300
                0x7c89_03a6, // mtctr r4
                0x3884_ffff, // addi r4,r4,-1
                0x4200_fffc, // bdnz -4 (crosses the first poll)
                0x7ccc_42e6, // mftb r6
                0x90c3_0004, // stw r6,4(r3)
                0x4e80_0020, // blr
            ];
            if first {
                // Read the time base before the poll too: the extend check
                // must accept a call whose reads are all in the recording.
                words[..5].rotate_right(1);
            }
            for (i, word) in words.into_iter().enumerate() {
                s.mem.write_u32(ACTOR + i as u32 * 4, word).unwrap();
            }
            s.mem.write_u32(TIME, 0x7c6c_42e6).unwrap(); // mftb r3
            s.mem.write_u32(TIME + 4, 0x4e80_0020).unwrap(); // blr
            s.mem.write_u32(VALUE, 100).unwrap();
            s.cpu.pc = ACTOR;
            s.cpu.lr = PARK;
            s.cpu.gpr[3] = VALUE;
            s.cpu.gpr[5] = fault;
            s.cpu.msr &= !MSR_EE;
            s.set_native_lockstep(true, 1);
            s.register_native(ACTOR, timed);
            let mut shadow = ShadowRuntime::new();
            shadow.replay_slices = true;
            s.native_shadow = Some(shadow);
            s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
            assert_eq!(s.cpu.pc, PARK);
            if fault == 0 {
                assert_eq!(s.native_per_body(), vec![(ACTOR, 1, 0, 0)]);
            } else {
                assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 1, 0)]);
            }
        }
    }

    unsafe fn gather(
        rt: &mut (dyn GuestRuntime + 'static),
        g: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        let writes = match g[5] {
            2 => 1,
            3 => 3,
            _ => 2,
        };
        for _ in 0..writes {
            rt.memory().write_u32(0xCC00_8000, 0x1234 ^ u32::from(g[5] == 1)).unwrap();
        }
        if g[5] == 4 {
            rt.memory().write_u32(VALUE, 1).unwrap();
        }
        g[3]
    }

    /// Runs `ACTOR`: optional poll-crossing delay, then `extra` and two
    /// 4-byte stores of 0x1234 to the gather pipe.
    fn run_gather(fault: u32, delay: bool, extra: &[u32]) -> System {
        let fixture = DiscFixture::new();
        let mut s = fixture.boot("replay-gather");
        let mut words = vec![];
        if delay {
            words.extend([0x3880_012c, 0x7c89_03a6, 0x3884_ffff, 0x4200_fffc]);
        }
        words.extend(extra);
        words.extend([
            0x3880_1234, // li r4,0x1234
            0x3ca0_cc01, // lis r5,0xcc01
            0x9085_8000, // stw r4,-0x8000(r5) -> 0xcc008000
            0x9085_8000,
            0x4e80_0020, // blr
        ]);
        for (i, word) in words.into_iter().enumerate() {
            s.mem.write_u32(ACTOR + i as u32 * 4, word).unwrap();
        }
        s.cpu.pc = ACTOR;
        s.cpu.lr = PARK;
        s.cpu.gpr[3] = VALUE;
        s.cpu.gpr[5] = fault;
        s.cpu.msr &= !MSR_EE;
        s.set_native_lockstep(true, 1);
        s.register_native(ACTOR, gather);
        let mut shadow = ShadowRuntime::new();
        shadow.replay_slices = true;
        s.native_shadow = Some(shadow);
        s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
        assert_eq!(s.cpu.pc, PARK);
        s
    }

    /// Gather-pipe output is compared byte for byte, in one slice and across
    /// a poll. (The original rewrites r5, so `fault` reaches the body only.)
    #[test]
    fn gather_pipe_bytes_are_compared_exactly() {
        for delay in [false, true] {
            let good = run_gather(0, delay, &[]);
            assert_eq!(good.native_per_body(), vec![(ACTOR, 1, 0, 0)], "delay={delay}");
            assert_eq!(good.native_inconclusive(), 0);
            // Flipped byte, one fewer store, one extra store, wrong RAM.
            for fault in [1, 2, 3, 4] {
                let bad = run_gather(fault, delay, &[]);
                assert_eq!(bad.native_per_body(), vec![(ACTOR, 0, 1, 0)], "fault={fault} delay={delay}");
            }
        }
    }

    /// Any other MMIO read in a cross-slice call stays inconclusive.
    #[test]
    fn cross_slice_non_gather_mmio_stays_inconclusive() {
        // lis r6,0xcd00 ; lwz r7,0x6438(r6) (SISR)
        let s = run_gather(0, true, &[0x3cc0_cd00, 0x80e6_6438]);
        assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 0, 1)]);
        assert_eq!(s.native_report(), (0, 0));
    }

    #[test]
    fn wrong_ram_or_return_fails_after_poll() {
        for fault in [1, 2] {
            let fixture = DiscFixture::new();
            let mut s = setup(&fixture, true);
            s.cpu.gpr[5] = fault;
            s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
            assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 1, 0)]);
            assert_eq!(s.native_report(), (0, 1));
            assert_eq!(s.mem.read_u32(VALUE), Ok(103));
            assert_eq!(s.cpu.gpr[3], VALUE);
        }
    }

    #[test]
    fn replay_yields_to_next_registered_entry_and_to_field_end() {
        let fixture = DiscFixture::new();
        let mut s = setup(&fixture, true);
        s.register_native(TAIL, update);
        s.run_field(s.cpu.cycles + 2 * SLICE).unwrap();
        assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 0, 1), (TAIL, 1, 0, 0)]);
        let mut stopped = setup(&fixture, true);
        stopped.run_field(stopped.cpu.cycles + SLICE).unwrap();
        assert!(stopped.native_pending.is_none());
        assert_eq!(stopped.native_per_body(), vec![(ACTOR, 0, 0, 1)]);
    }

    #[test]
    fn replay_requires_exact_guest_cpu_and_all_ram_even_on_stack() {
        for alter_cpu in [false, true] {
            let fixture = DiscFixture::new();
            let mut s = setup(&fixture, true);
            s.cpu.gpr[1] = 0x8160_0000;
            assert!(!s.run_native(ACTOR));
            s.native_pending.as_mut().unwrap().crossed_slice = true;
            for _ in 0..606 {
                s.cpu.step(&mut s.mem).unwrap();
            }
            assert_eq!(s.cpu.pc, PARK);
            if alter_cpu {
                s.cpu.gpr[11] ^= 1;
            } else {
                s.mem.write_u32(s.cpu.gpr[1] - 4, 0x1234).unwrap();
            }
            s.finish_lockstep();
            assert_eq!(s.native_per_body(), vec![(ACTOR, 0, 0, 1)]);
        }
    }
}

#[test]
#[ignore = "full-RAM hashes are slow in debug; run this gate with --profile quick -- --ignored"]
fn synthetic_native_actor_matches_98_checkpoints() {
    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("interpreter");
    let mut native = fixture.boot("native");
    let rt = Rt::new(&NATIVE, &mut native.mem, &[], &[]).unwrap();
    native.set_recomp(rt);

    for checkpoint in 1..=98 {
        let (reference_cpu, reference_hash) = step_actor(&mut interpreted);
        let (native_cpu, native_hash) = step_actor(&mut native);
        assert_eq!(reference_cpu, native_cpu, "CPU at checkpoint {checkpoint}");
        assert_eq!(
            reference_hash, native_hash,
            "RAM at checkpoint {checkpoint}"
        );
        assert_eq!(
            interpreted.steps, native.steps,
            "steps at checkpoint {checkpoint}"
        );
        assert_eq!(native.mem.read_u32(STATE), Ok(100 + 3 * checkpoint));
        assert_eq!(interpreted.recomp_steps, 0);
        assert_eq!(
            native.recomp_steps,
            u64::from(checkpoint) * WORDS.len() as u64
        );
        assert_eq!(native.recomp_entries, u64::from(checkpoint));
    }
}

#[test]
fn synthetic_alarm_runs_guest_callback_once_at_its_deadline() {
    use crate::alarms::GuestAlarm;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("alarm");
    system.cpu.gpr[1] = STATE + 0x100;
    system.cpu.gpr[3] = 0x1122_3344;
    system.cpu.gpr[4] = 0x5566_7788;
    system.cpu.lr = PARK + 4;
    system.cpu.msr = (system.cpu.msr | MSR_EE) & !guest_cpu::MSR_FP;
    let mut expected_cpu = system.cpu.clone();

    let mut alarms = alarms::AlarmQueue::default();
    alarms
        .schedule_after(
            20,
            3,
            GuestAlarm {
                entry: ACTOR,
                gprs: [STATE],
                fprs: [],
            },
        )
        .unwrap();
    let callback_cycles = WORDS.len() as u64;
    for (now, value, elapsed) in [
        (22, 100, 0),
        (23, 103, callback_cycles),
        (23, 103, callback_cycles),
        (24, 103, callback_cycles),
    ] {
        if let Some(result) = alarms.deliver_due(now, &mut system) {
            let result = result.unwrap();
            assert_eq!((result.r3, result.r4), (STATE, 103));
        }
        assert_eq!(system.mem.read_u32(STATE), Ok(value), "tick {now}");
        assert_eq!(
            system.cpu.cycles,
            expected_cpu.cycles + elapsed,
            "tick {now}"
        );
    }

    expected_cpu.cycles += callback_cycles;
    let mut expected = Snap::saver();
    expected_cpu.snap(&mut expected);
    let mut actual = Snap::saver();
    system.cpu.snap(&mut actual);
    assert_eq!(actual.into_bytes(), expected.into_bytes());
}

#[test]
fn synthetic_os_checkpoint_resumes_pending_guest_alarm() {
    use crate::{alarms::GuestAlarm, heap::HeapArena, os_state::OsState};
    use guest_cpu::CYCLES_PER_TICK;

    let fixture = DiscFixture::new();
    let mut uninterrupted = fixture.boot("os-uninterrupted");
    let start_cycle = uninterrupted.cpu.cycles;
    let start_tick = uninterrupted.cpu.timebase();
    let deadline = start_tick + 4;

    let mut os = OsState::<GuestAlarm<1>, u32>::new(HeapArena::new(u64::from(STATE), 16).unwrap());
    uninterrupted.mem.write_u32(STATE + 8, 0x1122_3344).unwrap();
    uninterrupted
        .mem
        .write_u32(STATE + 12, 0x5566_7788)
        .unwrap();
    let address = {
        let mut heap = os.heap.bind_guest_ram(&mut uninterrupted.mem).unwrap();
        let address = heap.allocate(4, 4).unwrap();
        assert_eq!(heap.allocate_zeroed(4, 8), Some(STATE + 8));
        address
    };
    assert_eq!(uninterrupted.mem.read_u32(STATE + 8), Ok(0));
    assert_eq!(uninterrupted.mem.read_u32(STATE + 12), Ok(0x5566_7788));
    uninterrupted.mem.write_u32(address, 140).unwrap();
    uninterrupted
        .mem
        .write_u32(address + 4, 0x99aa_bbcc)
        .unwrap();
    {
        let mut heap = os.heap.bind_guest_ram(&mut uninterrupted.mem).unwrap();
        assert_eq!(heap.resize_in_place(address, 8), Some(8));
        assert_eq!(heap.resize_in_place(address, 12), None);
    }
    os.alarms
        .schedule_after(
            start_tick,
            4,
            GuestAlarm {
                entry: ACTOR,
                gprs: [address],
                fprs: [],
            },
        )
        .unwrap();
    assert!(os.ready.enqueue(1, 2));
    assert!(os.ready.enqueue(2, 1));
    assert!(os.ready.enqueue(3, 2));

    uninterrupted
        .run_slice(2 * CYCLES_PER_TICK, |_, _, _| true)
        .unwrap();
    assert_eq!(uninterrupted.cpu.timebase(), start_tick + 2);
    assert!(os
        .alarms
        .deliver_due(uninterrupted.cpu.timebase(), &mut uninterrupted)
        .is_none());
    let machine_snapshot = uninterrupted.save_state();
    let os_snapshot = os.save();

    let mut resumed = fixture.boot("os-resumed");
    resumed.load_state(machine_snapshot).unwrap();
    let mut restored_os = OsState::restore(os_snapshot).unwrap();
    assert_eq!(resumed.cpu.cycles, uninterrupted.cpu.cycles);
    assert_eq!(resumed.mem.read_u32(address), Ok(140));

    for (system, host_os) in [
        (&mut uninterrupted, &mut os),
        (&mut resumed, &mut restored_os),
    ] {
        assert_eq!(host_os.alarms.next_deadline(), Some(deadline));
        system.run_slice(CYCLES_PER_TICK, |_, _, _| true).unwrap();
        assert_eq!(system.cpu.timebase(), deadline - 1);
        assert!(host_os
            .alarms
            .deliver_due(system.cpu.timebase(), system)
            .is_none());
        assert_eq!(system.mem.read_u32(address), Ok(140));

        system.run_slice(CYCLES_PER_TICK, |_, _, _| true).unwrap();
        assert_eq!(system.cpu.timebase(), deadline);
        let result = host_os
            .alarms
            .deliver_due(deadline, system)
            .unwrap()
            .unwrap();
        assert_eq!((result.r3, result.r4), (address, 143));
        assert_eq!(system.mem.read_u32(address), Ok(143));
        assert_eq!(
            system.cpu.cycles,
            start_cycle + 4 * CYCLES_PER_TICK + WORDS.len() as u64
        );
        assert!(host_os
            .alarms
            .deliver_due(system.cpu.timebase(), system)
            .is_none());
        assert_eq!(host_os.alarms.next_deadline(), None);

        assert_eq!(host_os.ready.pick(), Some(2));
        assert_eq!(host_os.ready.pick(), Some(1));
        assert_eq!(host_os.ready.pick(), Some(3));
        assert_eq!(host_os.ready.pick(), None);
        {
            let mut heap = host_os.heap.bind_guest_ram(&mut system.mem).unwrap();
            assert_eq!(heap.allocate(5, 1), None);
            assert!(!heap.release(address + 1));
            assert_eq!(heap.resize_in_place(address, 4), Some(4));
            assert_eq!(heap.resize_in_place(address, 9), None);
            assert!(heap.release(STATE + 8));
            assert_eq!(heap.resize_in_place(address, 12), Some(12));
        }
        assert_eq!(system.mem.read_u32(address), Ok(143));
        assert_eq!(system.mem.read_u32(address + 4), Ok(0x99aa_bbcc));
        assert_eq!(system.mem.read_u32(address + 8), Ok(0));
        {
            let mut heap = host_os.heap.bind_guest_ram(&mut system.mem).unwrap();
            assert!(heap.release(address));
            assert_eq!(heap.allocate_zeroed(12, 8), Some(address));
        }
        assert_eq!(system.mem.ram(address, 12), Some(&[0; 12][..]));
        assert_eq!(system.mem.read_u32(STATE + 12), Ok(0x5566_7788));
    }

    let mut expected_cpu = Snap::saver();
    uninterrupted.cpu.snap(&mut expected_cpu);
    let mut actual_cpu = Snap::saver();
    resumed.cpu.snap(&mut actual_cpu);
    assert_eq!(actual_cpu.into_bytes(), expected_cpu.into_bytes());
    assert_eq!(resumed.steps, uninterrupted.steps);
    assert_eq!(resumed.mem.hash(), uninterrupted.mem.hash());
    assert_eq!(restored_os.save(), os.save());
}

#[test]
fn synthetic_periodic_alarm_checkpoint_preserves_phase_and_explicit_rearm() {
    use crate::{alarms::GuestAlarm, heap::HeapArena, os_state::OsState};
    use guest_cpu::CYCLES_PER_TICK;

    const START: u64 = 2;
    const PERIOD: u64 = 4;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("periodic-alarm-uninterrupted");
    let mut os = OsState::<GuestAlarm<1>, u32>::new(HeapArena::new(u64::from(STATE), 16).unwrap());
    let call = || GuestAlarm {
        entry: ACTOR,
        gprs: [STATE],
        fprs: [],
    };
    let advance_to = |system: &mut System, tick| {
        let remaining = tick * CYCLES_PER_TICK - system.cpu.cycles;
        system.run_slice(remaining, |_, _, _| true).unwrap();
        assert_eq!(system.cpu.timebase(), tick);
    };
    advance_to(&mut system, 5);
    os.alarms
        .schedule_phase(system.cpu.timebase(), START, PERIOD, call())
        .unwrap();
    assert_eq!(os.alarms.next_deadline(), Some(6));

    let mut resumed = fixture.boot("periodic-alarm-restored");
    resumed.load_state(system.save_state()).unwrap();
    let mut resumed_os = OsState::restore(os.save()).unwrap();
    assert_eq!(resumed_os.save(), os.save());
    for (system, os) in [(&mut system, &mut os), (&mut resumed, &mut resumed_os)] {
        assert!(os.alarms.deliver_due(5, system).is_none());
        assert_eq!(system.mem.read_u32(STATE), Ok(100));
        advance_to(system, 6);
        assert_eq!(os.alarms.deliver_due(6, system).unwrap().unwrap().r4, 103);
        assert_eq!(os.alarms.next_deadline(), None);

        // The caller delays rearming through the phase at tick 10.
        advance_to(system, 10);
        assert!(os.alarms.deliver_due(10, system).is_none());
        os.alarms.schedule_phase(10, START, PERIOD, call()).unwrap();
        assert_eq!(os.alarms.next_deadline(), Some(14));
        advance_to(system, 13);
        assert!(os.alarms.deliver_due(13, system).is_none());
        assert_eq!(system.mem.read_u32(STATE), Ok(103));
        advance_to(system, 14);
        assert_eq!(os.alarms.deliver_due(14, system).unwrap().unwrap().r4, 106);
        assert_eq!(system.cpu.cycles, 14 * CYCLES_PER_TICK + WORDS.len() as u64);
        assert_eq!(system.cpu.pc, PARK);

        let id = os.alarms.schedule_phase(14, START, PERIOD, call()).unwrap();
        assert_eq!(os.alarms.next_deadline(), Some(18));
        assert!(os.alarms.cancel(id).is_some());
        advance_to(system, 18);
        assert!(os.alarms.deliver_due(18, system).is_none());
        assert_eq!(system.mem.read_u32(STATE), Ok(106));
    }
    assert_eq!(resumed_os.save(), os.save());
    assert_eq!(resumed.cpu.cycles, system.cpu.cycles);
}

#[test]
fn registered_alarm_create_matches_ppc_and_rechecks_modified_code() {
    const ENTRY: u32 = ACTOR + 0x500;
    const RECORD: u32 = STATE + 0x500;
    let fixture = DiscFixture::new();
    let mut baseline = None;
    for mode in ["interpreted", "accounted", "lockstep", "direct"] {
        let mut system = fixture.boot(mode);
        if mode != "interpreted" {
            system.register_ram_alarm_create(ENTRY);
        }
        match mode {
            "accounted" => system.set_native_accounted(true, 2),
            "lockstep" => system.set_native_lockstep(true, 2),
            _ => {}
        }
        for (i, word) in [0x3880_0000, 0x9083_0000, 0x9083_0004, 0x4e80_0020]
            .into_iter()
            .enumerate()
        {
            system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
        }
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.msr |= MSR_EE;
        for word in [0, 7] {
            // The second call rewrites the same mapped entry and must run PPC.
            system.mem.write_u32(ENTRY, 0x3880_0000 | word).unwrap();
            assert!(system.mem.fill_ram(RECORD - 4, 0xa5, 0x38));
            system.cpu.gpr[3] = RECORD;
            system.cpu.gpr[4] = u32::MAX;
            system.cpu.pc = ENTRY;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(
                (system.cpu.pc, system.cpu.gpr[3], system.cpu.gpr[4]),
                (PARK, RECORD, word)
            );
            assert_eq!(system.mem.read_u32(RECORD), Ok(word));
            assert_eq!(system.mem.read_u32(RECORD + 4), Ok(word));
            assert_eq!(system.mem.ram(RECORD - 4, 4), Some(&[0xa5; 4][..]));
            assert_eq!(system.mem.ram(RECORD + 8, 0x2c), Some(&[0xa5; 0x2c][..]));
        }
        if matches!(mode, "accounted" | "lockstep") {
            assert_eq!(system.native_per_body(), vec![(ENTRY, 1, 0, 1)]);
        } else {
            assert_eq!(system.native_report(), (0, 0));
        }
        let mut snap = Snap::saver();
        system.cpu.snap(&mut snap);
        let result = (system.steps, snap.into_bytes());
        if let Some(expected) = &baseline {
            assert_eq!(&result, expected, "{mode}");
        } else {
            baseline = Some(result);
        }
    }
}

const LIBC_TEST_RAM: u32 = 0x8000_2000;

#[test]
fn opt_in_ram_libc_calls_the_guest_only_when_the_ram_operation_declines() {
    use crate::ram_libc::RamLibc;

    const ORIGINAL: u32 = ACTOR + 0x200;
    const ORIGINAL_WORDS: [u32; 3] = [
        0x7c63_2278, // xor r3,r3,r4
        0x7c63_2a78, // xor r3,r3,r5
        0x4e80_0020, // blr
    ];
    const RAM_END: u32 = 0x817f_fffe;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("libc-fallback");
    for (index, word) in ORIGINAL_WORDS.into_iter().enumerate() {
        system
            .mem
            .write_u32(ORIGINAL + 4 * index as u32, word)
            .unwrap();
    }
    system
        .mem
        .ram_mut(LIBC_TEST_RAM, 8)
        .unwrap()
        .copy_from_slice(b"abcdefgh");
    system.mem.write_u16(RAM_END, 0x1122).unwrap();
    system.cpu.gpr[3..6].copy_from_slice(&[0x1234, 0x5678, 9]);
    system.cpu.lr = PARK + 4;
    system.cpu.msr = (system.cpu.msr | MSR_EE) & !guest_cpu::MSR_FP;
    let start_steps = system.steps;
    let mut expected_cpu = system.cpu.clone();
    let mut gprs = system.cpu.gpr;

    gprs[3..6].copy_from_slice(&[LIBC_TEST_RAM + 6, LIBC_TEST_RAM, 2]);
    assert_eq!(
        RamLibc::Memcpy.execute_or_call_guest(&mut system, ORIGINAL, &gprs),
        Ok(LIBC_TEST_RAM + 6)
    );
    assert_eq!(system.mem.ram(LIBC_TEST_RAM, 8).unwrap(), b"abcdefab");
    assert_eq!(system.cpu.cycles, expected_cpu.cycles);
    assert_eq!(system.steps, start_steps);

    for [dst, src, len] in [
        [(LIBC_TEST_RAM | 0x4000_0000) + 2, LIBC_TEST_RAM, 4],
        [LIBC_TEST_RAM, RAM_END, 4],
        [LIBC_TEST_RAM, 0xcc00_0000, 4],
    ] {
        gprs[3..6].copy_from_slice(&[dst, src, len]);
        assert_eq!(
            RamLibc::Memcpy.execute_or_call_guest(&mut system, ORIGINAL, &gprs),
            Ok(dst ^ src ^ len)
        );
        expected_cpu.cycles += ORIGINAL_WORDS.len() as u64;
        assert_eq!(system.cpu.cycles, expected_cpu.cycles);
        assert_eq!(system.mem.ram(LIBC_TEST_RAM, 8).unwrap(), b"abcdefab");
        assert_eq!(system.mem.read_u16(RAM_END), Ok(0x1122));
    }

    assert_eq!(system.steps, start_steps + 3 * ORIGINAL_WORDS.len() as u64);
    let mut expected = Snap::saver();
    expected_cpu.snap(&mut expected);
    let mut actual = Snap::saver();
    system.cpu.snap(&mut actual);
    assert_eq!(actual.into_bytes(), expected.into_bytes());
}

#[test]
fn accounted_game_report_tracks_host_commits_and_rollbacks_separately_from_sdk() {
    const OK: u32 = ACTOR + 0x200;
    const FAIL: u32 = ACTOR + 0x220;
    const SDK: u32 = ACTOR + 0x240;
    const PENDING: RelAddress = RelAddress {
        module: ENTRY.module + 1,
        section: 1,
        offset: 0x20,
    };
    unsafe fn succeed(
        _: &mut (dyn GuestRuntime + 'static),
        g: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        g[3] + 1
    }
    unsafe fn disagree(
        _: &mut (dyn GuestRuntime + 'static),
        g: &[u32; 32],
        _: &[[f64; 2]; 32],
    ) -> u32 {
        g[3] + 2
    }
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("game-accounting");
    system.set_native_accounted(true, 3);
    system.register_ram_libc(SDK, ram_libc::RamLibc::Memset);
    assert!(system.native_game_profile().is_none(), "SDK only");
    system.register_native(OK, succeed);
    system.register_native(FAIL, disagree);
    let (_, main_only) = system.native_game_profile().unwrap();
    system.register_native_rel(PENDING, succeed, 1);
    let (budget, configured) = system.native_game_profile().unwrap();
    assert_eq!(budget, 3);
    assert_ne!(configured, main_only);
    system.set_sdk_accounted_budget([SDK].into_iter(), 1);
    assert_eq!(
        system.native_game_profile().unwrap(),
        (budget, configured.clone())
    );

    for (address, insn) in [(OK, 0x3863_0001), (FAIL, 0x3863_0001), (SDK, 0x9883_0000)] {
        system.mem.write_u32(address, insn).unwrap();
        system.mem.write_u32(address + 4, 0x4e80_0020).unwrap();
    }
    for (address, r3, result, counts) in [
        (OK, 9, 10, (1, 0)),
        (SDK, STATE, STATE, (1, 0)),
        (FAIL, 41, 42, (1, 1)),
    ] {
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[3..6].copy_from_slice(&[r3, 0xaa, 1]);
        system.cpu.pc = address;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.gpr[3], result);
        assert_eq!(system.native_game_report(), counts);
    }
    assert_eq!(system.mem.read_u8(STATE), Ok(0xaa));
    assert_eq!(
        system.native_per_body(),
        vec![(OK, 1, 0, 0), (SDK, 1, 0, 0), (FAIL, 0, 1, 0)]
    );
    assert_eq!(system.native_report(), (2, 1));
    system.set_native_lockstep(true, 10);
    assert!(
        system.native_game_profile().is_none(),
        "lockstep is shadow-only"
    );
}

fn compare_accounted_libc(
    words: &[u32],
    operation: crate::ram_libc::RamLibc,
    args: [u32; 3],
    before: &[u8; 8],
    after: &[u8; 8],
    returned: u32,
) -> bool {
    const CALL: u32 = ACTOR + 0x200;
    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("libc-interpreter");
    let mut native = fixture.boot("libc-native");
    native.register_ram_libc(CALL, operation);
    native.set_native_accounted(true, 1);

    for system in [&mut interpreted, &mut native] {
        for (i, &insn) in words.iter().enumerate() {
            system.mem.write_u32(CALL + 4 * i as u32, insn).unwrap();
        }
        system
            .mem
            .ram_mut(LIBC_TEST_RAM, 8)
            .unwrap()
            .copy_from_slice(before);
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[3..6].copy_from_slice(&args);
        if matches!(
            operation,
            ram_libc::RamLibc::Memchr | ram_libc::RamLibc::Memrchr
        ) {
            system.cpu.gpr[0] = 0x7654_3210;
            system.cpu.cr = 0x8765_4321;
            system.cpu.xer = guest_cpu::XER_SO | guest_cpu::XER_OV;
        }
        system.cpu.pc = CALL;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.pc, PARK);
        assert_eq!(system.cpu.gpr[3], returned);
        assert_eq!(system.mem.ram(LIBC_TEST_RAM, 8).unwrap(), after);
    }

    assert_eq!(native.native_report(), (1, 0));
    assert_eq!(native.native_per_body(), vec![(CALL, 1, 0, 0)]);
    assert_eq!(native.steps, interpreted.steps);
    let snapshot = |cpu: &mut Cpu| {
        let mut snap = Snap::saver();
        cpu.snap(&mut snap);
        snap.into_bytes()
    };
    assert_eq!(snapshot(&mut native.cpu), snapshot(&mut interpreted.cpu));
    native.native_shadow.is_none()
}

#[test]
fn accounted_byte_searches_match_guest_direction_bounds_and_pointer_aliases() {
    use crate::ram_libc::RamLibc;

    let forward = [
        0x3863_ffff, // addi r3,r3,-1
        0x38a5_0001, // addi r5,r5,1
        0x5484_063e, // clrlwi r4,r4,24
        0x4800_0010, // b to decrement
        0x8c03_0001, // lbzu r0,1(r3)
        0x7c00_2040, // cmplw r0,r4
        0x4d82_0020, // beqlr
        0x34a5_ffff, // addic. r5,r5,-1
        0x4082_fff0, // bne to lbzu
        0x3860_0000, // li r3,0
        0x4e80_0020, // blr
    ];
    let mut reverse = forward;
    reverse[0] = 0x7c63_2a14; // add r3,r3,r5
    reverse[4] = 0x8c03_ffff; // lbzu r0,-1(r3)
    let mirror = LIBC_TEST_RAM | 0x4000_0000;
    let data = b"a\xffb\xffcc\xffd";
    for (op, code, hit) in [
        (RamLibc::Memchr, forward, 1),
        (RamLibc::Memrchr, reverse, 3),
    ] {
        for (base, byte, len, returned) in [
            (mirror, 0x1234_00ff, 5, mirror + hit),
            (mirror + hit, 0xff, 1, mirror + hit),
            (mirror, u32::from(b'd'), 7, 0),
            (0xcc00_0000, 0, 0, 0),
        ] {
            assert!(compare_accounted_libc(
                &code,
                op,
                [base, byte, len],
                data,
                data,
                returned
            ));
        }
    }
    let mut reordered = reverse;
    reordered.swap(1, 2); // The mask and counter initialization are independent.
    assert!(compare_accounted_libc(
        &reordered,
        RamLibc::Memrchr,
        [mirror, 0xff, 5],
        data,
        data,
        mirror + 3,
    ));
    let mut different = forward;
    different[2] = 0x6084_0000; // ori r4,r4,0, equivalent for this one input only.
    assert!(!compare_accounted_libc(
        &different,
        RamLibc::Memchr,
        [mirror, 0xff, 5],
        data,
        data,
        mirror + 1,
    ));

    // Put the branch into the countdown exactly at the hardware poll.
    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("byte-search-ppc-poll");
    let mut native = fixture.boot("byte-search-native-poll");
    let late_call = ACTOR + 0x1000;
    let start = late_call - 4 * (SLICE as u32 - 4);
    native.register_ram_libc(late_call, RamLibc::Memchr);
    native.set_native_accounted(true, 1);
    for system in [&mut ppc, &mut native] {
        for address in (start..late_call).step_by(4) {
            system.mem.write_u32(address, 0x6000_0000).unwrap();
        }
        for (i, word) in forward.iter().copied().enumerate() {
            system
                .mem
                .write_u32(late_call + 4 * i as u32, word)
                .unwrap();
        }
        system
            .mem
            .ram_mut(mirror, data.len())
            .unwrap()
            .copy_from_slice(data);
        system.cpu.pc = start;
        system.cpu.lr = PARK;
        system.cpu.gpr[3..6].copy_from_slice(&[mirror, 0xff, 5]);
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.pc, late_call + 0x1c);
        assert_eq!(system.cpu.gpr[3..6], [mirror - 1, 0xff, 6]);
    }
    assert_eq!(native.native_report(), (0, 0));
    assert!(native.native_shadow.is_none());
    assert_eq!(native.steps, ppc.steps);
    assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));

    // PPC can return before reaching an unreadable byte. A native scan only
    // handles an entirely mapped span and the dispatcher must keep this answer.
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("byte-search-fallback");
    let call = ACTOR + 0x200;
    let last_byte = 0x817f_ffff;
    for (i, word) in forward.into_iter().enumerate() {
        system.mem.write_u32(call + 4 * i as u32, word).unwrap();
    }
    system.mem.write_u8(last_byte, 0xff).unwrap();
    system.register_ram_libc(call, RamLibc::Memchr);
    system.set_native_accounted(true, 1);
    system.cpu.gpr[3..6].copy_from_slice(&[last_byte, 0xff, 2]);
    system.cpu.pc = call;
    system.cpu.lr = PARK;
    system.run_field(system.cpu.cycles + SLICE).unwrap();
    assert_eq!(system.cpu.gpr[3], last_byte);
    assert_eq!(system.native_per_body(), vec![(call, 0, 0, 1)]);

    for traced in [call + 0x10, PARK] {
        system.blocks.add_stops(&[traced]);
        system.gx_trace_sites = vec![traced];
        system.cpu.gpr[3..6].copy_from_slice(&[last_byte, 0xff, 1]);
        system.cpu.pc = call;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.gpr[3], last_byte);
    }
    assert_eq!(system.native_per_body(), vec![(call, 0, 0, 3)]);
}

#[test]
fn a_mapped_ram_leaf_with_device_access_runs_on_live_hardware() {
    const CALL: u32 = ACTOR + 0x200;
    const PI_MASK: u32 = 0xcc00_3004;
    const READ_MASK: u32 = 0x80e6_3004; // lwz r7,0x3004(r6)
    const WRITE_MASK: u32 = 0x90e6_3004; // stw r7,0x3004(r6)
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("mapped-ram-leaf-mmio");
    system.register_ram_libc(CALL, ram_libc::RamLibc::Memchr);
    system.set_native_accounted(true, 4);
    for (command, mask, r7, expected) in [(WRITE_MASK, 0, 0x100, 0x100), (READ_MASK, 0x80, 0, 0x80)]
    {
        for (i, word) in [0x3cc0_cc00, command, 0x3860_0000, 0x4e80_0020]
            .into_iter()
            .enumerate()
        {
            system.mem.write_u32(CALL + 4 * i as u32, word).unwrap();
        }
        system.mem.write_u32(PI_MASK, mask).unwrap();
        system.cpu.gpr[5] = 0;
        system.cpu.gpr[7] = r7;
        system.cpu.pc = CALL;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.mem.read_u32(PI_MASK), Ok(expected));
        assert_eq!(system.cpu.gpr[7], expected);
        assert_eq!(system.cpu.pc, PARK);
    }
    assert_eq!(system.native_per_body(), vec![(CALL, 0, 0, 2)]);
}

#[test]
fn registered_ram_libc_falls_through_to_the_original_for_overlapping_memcpy() {
    use crate::ram_libc::RamLibc;

    const CALL: u32 = ACTOR + 0x200;
    const COPY_FORWARD: [u32; 10] = [
        0x2c05_0000, // cmpwi r5,0
        0x4d82_0020, // beqlr
        0x7ca9_03a6, // mtctr r5
        0x7c66_1b78, // mr r6,r3
        0x8904_0000, // lbz r8,0(r4)
        0x9906_0000, // stb r8,0(r6)
        0x3884_0001, // addi r4,r4,1
        0x38c6_0001, // addi r6,r6,1
        0x4200_fff0, // bdnz to lbz
        0x4e80_0020, // blr
    ];
    let fixture = DiscFixture::new();
    for mode in ["direct", "accounted", "lockstep"] {
        let mut system = fixture.boot(mode);
        system.addrs.memcpy = CALL;
        system.native_memcpy = Some(native_memcpy::NativeCopy::new(
            CALL..CALL + 4 * COPY_FORWARD.len() as u32,
        ));
        system.register_ram_libc(CALL, RamLibc::Memcpy);
        match mode {
            "accounted" => system.set_native_accounted(true, 2),
            "lockstep" => system.set_native_lockstep(true, 2),
            _ => {}
        }
        for (index, &word) in COPY_FORWARD.iter().enumerate() {
            system.mem.write_u32(CALL + 4 * index as u32, word).unwrap();
        }

        for (offset, expected) in [(4, b"abcdabcd"), (2, b"abababgh")] {
            system
                .mem
                .ram_mut(LIBC_TEST_RAM, 8)
                .unwrap()
                .copy_from_slice(b"abcdefgh");
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[3..7].copy_from_slice(&[LIBC_TEST_RAM + offset, LIBC_TEST_RAM, 4, 0]);
            system.cpu.pc = CALL;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.gpr[3], LIBC_TEST_RAM + offset);
            assert_eq!(system.mem.ram(LIBC_TEST_RAM, 8).unwrap(), expected);
            let guest_r6 = LIBC_TEST_RAM + offset + 4;
            assert_eq!(
                system.cpu.gpr[6],
                if mode == "direct" && offset == 4 {
                    0
                } else {
                    guest_r6
                }
            );
        }
        let audited = u64::from(mode != "direct");
        assert_eq!(system.native_report(), (audited, 0));
        assert_eq!(system.native_inconclusive(), audited);
        assert_eq!(system.native_memcpy_commits(), Some((0, 0)));
    }
}

#[test]
fn accounted_sdk_strings_match_padded_copies_and_nul_bounded_searches() {
    use crate::ram_libc::RamLibc::{Strchr, Strncpy, Strrchr};

    let copy = [
        0x38c3_ffff, // addi r6,r3,-1
        0x3884_ffff, // addi r4,r4,-1
        0x38a5_0001, // addi r5,r5,1
        0x4800_0014, // b to copy countdown
        0x8c04_0001, // lbzu r0,1(r4)
        0x9c06_0001, // stbu r0,1(r6)
        0x2c00_0000, // cmpwi r0,0
        0x4182_0010, // beq to padding
        0x34a5_ffff, // addic. r5,r5,-1
        0x4082_ffec, // bne to lbzu
        0x4e80_0020, // blr
        0x3800_0000, // li r0,0
        0x4800_0008, // b to padding countdown
        0x9c06_0001, // stbu r0,1(r6)
        0x34a5_ffff, // addic. r5,r5,-1
        0x4082_fff8, // bne to stbu
        0x4e80_0020, // blr
    ];
    let mirror = LIBC_TEST_RAM | 0x4000_0000;
    for (dest, limit, expected) in [
        (mirror + 4, 4, b"a\0xya\0\0\0"),
        (mirror + 4, 1, b"a\0xya???"),
        (0xcc00_0000, 0, b"a\0xy????"),
    ] {
        let source = if limit == 0 {
            0xcc00_0000
        } else {
            LIBC_TEST_RAM
        };
        compare_accounted_libc(
            &copy,
            Strncpy,
            [dest, source, limit],
            b"a\0xy????",
            expected,
            dest,
        );
    }

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("sdk-strncpy-ppc-fallback");
    let mut native = fixture.boot("sdk-strncpy-native-fallback");
    let call = ACTOR + 0x1000;
    let late = call - 4 * (SLICE as u32 - 10);
    native.register_ram_libc(call, Strncpy);
    native.set_native_accounted(true, 2);
    for (entry, inputs, expected, return_to) in [
        (
            late,
            [mirror + 4, LIBC_TEST_RAM, 4],
            b"a\0xya???",
            call + 0x20,
        ),
        (call, [mirror + 1, LIBC_TEST_RAM, 4], b"aaaaa???", PARK),
    ] {
        for system in [&mut ppc, &mut native] {
            for address in (late..call).step_by(4) {
                system.mem.write_u32(address, 0x6000_0000).unwrap();
            }
            for (i, word) in copy.iter().copied().enumerate() {
                system.mem.write_u32(call + 4 * i as u32, word).unwrap();
            }
            system
                .mem
                .ram_mut(mirror, 8)
                .unwrap()
                .copy_from_slice(b"a\0xy????");
            system.cpu.pc = entry;
            system.cpu.lr = PARK;
            system.cpu.gpr[3..6].copy_from_slice(&inputs);
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, return_to);
            assert_eq!(system.mem.ram(mirror, 8), Some(expected.as_slice()));
        }
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.steps, ppc.steps);
    }
    assert_eq!(native.native_report(), (0, 0));
    assert_eq!(native.native_inconclusive(), 1);

    let first = [
        0x3863_ffff, // addi r3,r3,-1
        0x5484_063e, // clrlwi r4,r4,24
        0x8c03_0001, // lbzu r0,1(r3)
        0x7c00_2040, // cmplw r0,r4
        0x4d82_0020, // beqlr
        0x2c00_0000, // cmpwi r0,0
        0x4082_fff0, // bne to lbzu
        0x3860_0000, // li r3,0
        0x4e80_0020, // blr
    ];
    let last = [
        0x3983_ffff, // addi r12,r3,-1
        0x3860_0000, // li r3,0
        0x5484_063e, // clrlwi r4,r4,24
        0x8c0c_0001, // lbzu r0,1(r12)
        0x2c00_0000, // cmpwi r0,0
        0x4182_0014, // beq to final NUL case
        0x7c00_2040, // cmplw r0,r4
        0x4082_fff0, // bne to lbzu
        0x7d83_6378, // mr r3,r12
        0x4bff_ffe8, // b to lbzu
        0x2c04_0000, // cmpwi r4,0
        0x4c82_0020, // bnelr
        0x7d83_6378, // mr r3,r12
        0x4e80_0020, // blr
    ];
    let text = b"a\xffb\xff\0c\xffd";
    for (op, code, hit) in [(Strchr, first.as_slice(), 1), (Strrchr, last.as_slice(), 3)] {
        for (needle, result) in [
            (0x1234_00ff, mirror + hit),
            (0, mirror + 4),
            (b'd' as u32, 0),
        ] {
            compare_accounted_libc(code, op, [mirror, needle, 0], text, text, result);
        }
    }

    // The real decrementer becomes pending in the prefix, with the
    // search's return instruction at the first hardware poll.
    for (op, code, cycles) in [
        (Strchr, first.as_slice(), 5),
        (Strrchr, last.as_slice(), 15),
    ] {
        let entry = call - 4 * (SLICE as u32 - cycles);
        native.register_ram_libc(call, op);
        for system in [&mut ppc, &mut native] {
            for address in (entry..call).step_by(4) {
                system.mem.write_u32(address, 0x6000_0000).unwrap();
            }
            system.mem.write_u32(entry, 0x7d16_03a6).unwrap(); // mtdec r8
            for (i, word) in code.iter().copied().enumerate() {
                system.mem.write_u32(call + 4 * i as u32, word).unwrap();
            }
            system
                .mem
                .ram_mut(mirror, 8)
                .unwrap()
                .copy_from_slice(b"a\0xy????");
            system.cpu.pc = entry;
            system.cpu.lr = PARK;
            system.cpu.gpr[3..6].copy_from_slice(&[mirror, b'a' as u32, 0]);
            system.cpu.gpr[8] = 1;
            system.cpu.msr |= MSR_EE;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, 0x900);
            assert_eq!(system.cpu.spr[guest_cpu::SPR_SRR0], PARK);
            assert_eq!(system.cpu.gpr[3], mirror);
        }
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.steps, ppc.steps);
    }
    assert_eq!(native.native_report(), (0, 0));
}

#[test]
fn accounted_sdk_string_appends_match_the_guest_bytes_and_return_state() {
    use crate::ram_libc::RamLibc::{Strcat, Strncat};

    let append = [
        0x38c3_ffff, // addi r6,r3,-1
        0x8c06_0001, // lbzu r0,1(r6)
        0x2c00_0000, // cmpwi r0,0
        0x4082_fff8, // bne to destination scan
        0x38c6_ffff, // addi r6,r6,-1
        0x3884_ffff, // addi r4,r4,-1
        0x8c04_0001, // lbzu r0,1(r4)
        0x9c06_0001, // stbu r0,1(r6)
        0x2c00_0000, // cmpwi r0,0
        0x4082_fff4, // bne to source copy
        0x4e80_0020, // blr
    ];
    let mut bounded = append[..6].to_vec();
    bounded.extend([
        0x38a5_0001, // addi r5,r5,1
        0x4800_0014, // b to countdown
        0x8c04_0001, // lbzu r0,1(r4)
        0x9c06_0001, // stbu r0,1(r6)
        0x2c00_0000, // cmpwi r0,0
        0x4d82_0020, // beqlr
        0x34a5_ffff, // addic. r5,r5,-1
        0x4082_ffec, // bne to source copy
        0x3800_0000, // li r0,0
        0x9806_0001, // stb r0,1(r6)
        0x4e80_0020, // blr
    ]);
    let dest = LIBC_TEST_RAM | 0x4000_0000;
    let text = b"d\0??xy\0?";
    for (op, code, limit, source, expected) in [
        (
            Strcat,
            append.as_slice(),
            0,
            LIBC_TEST_RAM + 4,
            b"dxy\0xy\0?",
        ),
        (Strcat, append.as_slice(), 0, LIBC_TEST_RAM + 6, text),
        (
            Strncat,
            bounded.as_slice(),
            1,
            LIBC_TEST_RAM + 4,
            b"dx\0?xy\0?",
        ),
        (
            Strncat,
            bounded.as_slice(),
            8,
            LIBC_TEST_RAM + 4,
            b"dxy\0xy\0?",
        ),
        (Strncat, bounded.as_slice(), 0, 0xcc00_0000, text),
    ] {
        compare_accounted_libc(code, op, [dest, source, limit], text, expected, dest);
    }

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("sdk-strcat-ppc-poll");
    let mut native = fixture.boot("sdk-strcat-native-poll");
    let call = ACTOR + 0x1000;
    let start = call - 4 * (SLICE as u32 - 13);
    native.register_ram_libc(call, Strcat);
    native.set_native_accounted(true, 1);
    for system in [&mut ppc, &mut native] {
        for address in (start..call).step_by(4) {
            system.mem.write_u32(address, 0x6000_0000).unwrap();
        }
        for (i, word) in append.into_iter().enumerate() {
            system.mem.write_u32(call + 4 * i as u32, word).unwrap();
        }
        system.mem.ram_mut(dest, 8).unwrap().copy_from_slice(text);
        system.cpu.gpr[3..5].copy_from_slice(&[dest, LIBC_TEST_RAM + 4]);
        system.cpu.pc = start;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.pc, call + 0x18);
        assert_eq!(system.mem.ram(dest, 8), Some(b"dx??xy\0?".as_slice()));
    }
    assert_eq!(native.native_report(), (0, 0));
    assert_eq!(native.steps, ppc.steps);
    assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
}

#[test]
fn mapped_strcmp_audits_the_ppc_body_at_the_legacy_hook_address() {
    use crate::ram_libc::RamLibc;

    const CALL: u32 = ACTOR + 0x200;
    const COMPARE_DIFFERING_BYTES: [u32; 4] = [
        0x88a3_0000, // lbz r5,0(r3)
        0x88c4_0000, // lbz r6,0(r4)
        0x7c66_2850, // subf r3,r6,r5
        0x4e80_0020, // blr
    ];
    let fixture = DiscFixture::new();
    for mode in ["legacy", "direct", "reference", "accounted", "lockstep"] {
        let mut system = fixture.boot(mode);
        system.addrs.strcmp = CALL;
        let bit = (CALL >> 2) & 255;
        system.addrs.filter[(bit >> 6) as usize] |= 1 << (bit & 63);
        if mode != "legacy" {
            system.register_ram_libc(CALL, RamLibc::Strcmp);
        }
        match mode {
            "reference" => system.set_native_accounted(true, 0),
            "accounted" => system.set_native_accounted(true, 2),
            "lockstep" => system.set_native_lockstep(true, 2),
            _ => {}
        }
        for (index, &word) in COMPARE_DIFFERING_BYTES.iter().enumerate() {
            system.mem.write_u32(CALL + 4 * index as u32, word).unwrap();
        }
        system
            .mem
            .ram_mut(LIBC_TEST_RAM, 4)
            .unwrap()
            .copy_from_slice(&[1, 0, 255, 0]);
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[3..7].copy_from_slice(&[LIBC_TEST_RAM, LIBC_TEST_RAM + 2, 17, 23]);
        system.cpu.pc = CALL;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();

        let audited = matches!(mode, "accounted" | "lockstep");
        assert_eq!(system.cpu.pc, PARK, "{mode}");
        assert_eq!(system.cpu.gpr[3] as i32, -254, "{mode}");
        assert_eq!(
            system.cpu.gpr[5..7],
            // Lockstep audits against the live legacy shortcut, which preserves
            // r5/r6. Only the accounted runs execute the original byte loads.
            if matches!(mode, "accounted" | "reference") {
                [1, 255]
            } else {
                [17, 23]
            },
            "{mode}"
        );
        assert_eq!(system.native_report(), (u64::from(audited), 0), "{mode}");
        assert_eq!(system.native_inconclusive(), 0, "{mode}");
    }
}

#[test]
fn accounted_ram_memset_matches_the_guest_register_call() {
    use crate::ram_libc::RamLibc;
    const BYTE_FILL: [u32; 8] = [
        0x2c05_0000, // cmpwi r5,0
        0x4d82_0020, // beqlr
        0x7ca9_03a6, // mtctr r5
        0x7c66_1b78, // mr r6,r3
        0x9886_0000, // stb r4,0(r6)
        0x38c6_0001, // addi r6,r6,1
        0x4200_fff8, // bdnz to stb
        0x4e80_0020, // blr
    ];

    compare_accounted_libc(
        &BYTE_FILL,
        RamLibc::Memset,
        [LIBC_TEST_RAM + 1, 0x0012_34a7, 6],
        &[0x55; 8],
        &[0x55, 0xa7, 0xa7, 0xa7, 0xa7, 0xa7, 0xa7, 0x55],
        LIBC_TEST_RAM + 1,
    );
}

#[test]
fn accounted_ram_memmove_matches_a_mirrored_overlapping_guest_call() {
    use crate::ram_libc::RamLibc;
    const BACKWARD_COPY: [u32; 9] = [
        0x2c05_0000, // cmpwi r5,0
        0x4d82_0020, // beqlr
        0x7ca9_03a6, // mtctr r5
        0x7cc3_2a14, // add r6,r3,r5
        0x7ce4_2a14, // add r7,r4,r5
        0x8d07_ffff, // lbzu r8,-1(r7)
        0x9d06_ffff, // stbu r8,-1(r6)
        0x4200_fff8, // bdnz to lbzu
        0x4e80_0020, // blr
    ];

    compare_accounted_libc(
        &BACKWARD_COPY,
        RamLibc::Memmove,
        [LIBC_TEST_RAM + 2, LIBC_TEST_RAM | 0x4000_0000, 4],
        b"abcdefgh",
        b"ababcdgh",
        LIBC_TEST_RAM + 2,
    );
}

#[test]
fn accounted_ram_strlen_matches_the_guest_register_call() {
    use crate::ram_libc::RamLibc;
    const FIND_NUL: [u32; 8] = [
        0x7c64_1b78, // mr r4,r3
        0x88a4_0000, // lbz r5,0(r4)
        0x2c05_0000, // cmpwi r5,0
        0x4182_000c, // beq to subf
        0x3884_0001, // addi r4,r4,1
        0x4bff_fff0, // b to lbz
        0x7c63_2050, // subf r3,r3,r4
        0x4e80_0020, // blr
    ];

    let bytes = b"\xffab\0cd\0z";
    compare_accounted_libc(
        &FIND_NUL,
        RamLibc::Strlen,
        [LIBC_TEST_RAM, 0, 0],
        bytes,
        bytes,
        3,
    );
}

#[test]
fn accounted_ram_vector_matches_paired_guest_calls() {
    use crate::ram_vector::RamVector;

    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("vector-interpreted");
    let mut native = fixture.boot("vector-native");
    native.set_native_accounted(true, 3);
    for (op, program, args, gqr, expected) in [
        (
            RamVector::Add,
            VECTOR_ADD.as_slice(),
            VECTOR_ARGS,
            0,
            [3.0f32, 5.0, 12.0],
        ),
        (
            RamVector::Subtract,
            VECTOR_SUB.as_slice(),
            VECTOR_ARGS,
            0x0303_0202,
            [-1.0, -1.0, -4.0],
        ),
        (
            RamVector::ScaleFpr1Ps0,
            VECTOR_SCALE.as_slice(),
            [VECTOR_LEFT, VECTOR_DEST, VECTOR_RIGHT],
            0,
            [-2.0, -4.0, -8.0],
        ),
    ] {
        native.register_ram_vector(VECTOR_CALL, op);
        for system in [&mut interpreted, &mut native] {
            start_vector_call(system, program, args, gqr);
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            let words: [u32; 3] =
                std::array::from_fn(|i| system.mem.read_u32(VECTOR_DEST + 4 * i as u32).unwrap());
            assert_eq!(words, expected.map(f32::to_bits));
        }
        assert_eq!(native.steps, interpreted.steps);
        let snapshot = |cpu: &mut Cpu| {
            let mut snap = Snap::saver();
            cpu.snap(&mut snap);
            snap.into_bytes()
        };
        assert_eq!(snapshot(&mut native.cpu), snapshot(&mut interpreted.cpu));
    }
    assert_eq!(native.native_report(), (3, 0));
    assert_eq!(native.native_inconclusive(), 0);
}

#[test]
fn accounted_vector_stores_update_aliased_z_before_the_third_lane_load() {
    use crate::ram_vector::RamVector;

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("ordered-vector-ppc");
    let mut native = fixture.boot("ordered-vector-native");
    native.set_native_accounted(true, 8);
    let left_overlap = (VECTOR_LEFT + 4) | 0x4000_0000;
    let right_overlap = (VECTOR_RIGHT + 4) | 0x4000_0000;
    for (op, program, args, dest, expected) in [
        (
            RamVector::Add,
            VECTOR_ADD.as_slice(),
            [VECTOR_LEFT, VECTOR_RIGHT, left_overlap],
            left_overlap,
            [3.0f32, 5.0, 13.0],
        ),
        (
            RamVector::Add,
            VECTOR_ADD.as_slice(),
            [VECTOR_LEFT, VECTOR_RIGHT, right_overlap],
            right_overlap,
            [3.0, 5.0, 9.0],
        ),
        (
            RamVector::Subtract,
            VECTOR_SUB.as_slice(),
            [VECTOR_LEFT, VECTOR_RIGHT, left_overlap],
            left_overlap,
            [-1.0, -1.0, -9.0],
        ),
        (
            RamVector::ScaleFpr1Ps0,
            VECTOR_SCALE.as_slice(),
            [VECTOR_LEFT, left_overlap, VECTOR_RIGHT],
            left_overlap,
            [-2.0, -4.0, 8.0],
        ),
    ] {
        native.register_ram_vector(VECTOR_CALL, op);
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, program, args, 0);
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            let actual: [u32; 3] =
                std::array::from_fn(|i| system.mem.read_u32(dest + 4 * i as u32).unwrap());
            assert_eq!(actual, expected.map(f32::to_bits));
        }
        assert_eq!(native.steps, ppc.steps);
        assert_eq!(native.mem.hash(), ppc.mem.hash());
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
    }
    assert_eq!(native.native_report(), (4, 0));
    assert!(native.native_shadow.is_none());
}

const VECTOR_CALL: u32 = ACTOR + 0x200;
const VECTOR_LEFT: u32 = LIBC_TEST_RAM;
const VECTOR_RIGHT: u32 = VECTOR_LEFT + 0x20;
const VECTOR_DEST: u32 = VECTOR_RIGHT + 0x20;
const VECTOR_ARGS: [u32; 3] = [VECTOR_LEFT, VECTOR_RIGHT, VECTOR_DEST];
const VECTOR_CROSS: [u32; 15] = [
        0xe024_0000, // psq_l f1,0(r4),0,0
        0xc043_0008, // lfs f2,8(r3)
        0xe003_0000, // psq_l f0,0(r3),0,0
        0x10c1_0ca0, // ps_merge10 f6,f1,f1
        0xc064_0008, // lfs f3,8(r4)
        0x1081_00b2, // ps_mul f4,f1,f2
        0x10e1_0018, // ps_muls0 f7,f1,f0
        0x10a0_20f8, // ps_msub f5,f0,f3,f4
        0x1100_39b8, // ps_msub f8,f0,f6,f7
        0x1125_2ce0, // ps_merge11 f9,f5,f5
        0x1145_4460, // ps_merge01 f10,f5,f8
        0xf125_8000, // psq_st f9,0(r5),1,0
        0x1140_5050, // ps_neg f10,f10
        0xf145_0004, // psq_st f10,4(r5),0,0
        0x4e80_0020, // blr
];
const VECTOR_ADD: [u32; 9] = [
    0xe023_0000, // psq_l f1,0(r3),0,0
    0xe044_0000, // psq_l f2,0(r4),0,0
    0x1061_102a, // ps_add f3,f1,f2
    0xf065_0000, // psq_st f3,0(r5),0,0
    0xe023_8008, // psq_l f1,8(r3),1,0
    0xe044_8008, // psq_l f2,8(r4),1,0
    0x1061_102a,
    0xf065_8008, // psq_st f3,8(r5),1,0
    0x4e80_0020, // blr
];
const VECTOR_SUB: [u32; 9] = {
    let mut program = VECTOR_ADD;
    program[2] = 0x1061_1028; // ps_sub f3,f1,f2
    program[6] = program[2];
    program
};
const VECTOR_SCALE: [u32; 7] = [
    0xe043_0000, // psq_l f2,0(r3),0,0
    0x1062_0058, // ps_muls0 f3,f2,f1
    0xf064_0000, // psq_st f3,0(r4),0,0
    0xe043_8008, // psq_l f2,8(r3),1,0
    0x1062_0058,
    0xf064_8008, // psq_st f3,8(r4),1,0
    0x4e80_0020, // blr
];

fn start_vector_call(system: &mut System, program: &[u32], args: [u32; 3], gqr: u32) {
    for (address, words) in [
        (VECTOR_CALL, program),
        (VECTOR_LEFT, &[1.0f32, 2.0, 4.0].map(f32::to_bits)),
        (VECTOR_RIGHT, &[2.0f32, 3.0, 8.0].map(f32::to_bits)),
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(address + 4 * i as u32, word).unwrap();
        }
    }
    system.mem.ram_mut(VECTOR_DEST, 12).unwrap().fill(0x5a);
    system.cpu.gpr[1] = STATE + 0x100;
    system.cpu.gpr[3..6].copy_from_slice(&args);
    system.cpu.gpr[7] = 0;
    system.cpu.fpr[1] = [-2.0, 4.0];
    system.cpu.spr[guest_cpu::SPR_GQR0] = gqr;
    system.cpu.msr |= guest_cpu::MSR_FP;
    system.cpu.pc = VECTOR_CALL;
    system.cpu.lr = PARK;
}

#[test]
fn accounted_cross_product_matches_paired_guest_instructions_and_signed_zero() {
    let fixture = DiscFixture::new();
    let mut reference = fixture.boot("cross-reference");
    let mut native = fixture.boot("cross-accounted");
    native.register_ram_vector(VECTOR_CALL, ram_vector::RamVector::Cross);
    native.set_native_accounted(true, 3);

    for (left, right, dest, expected) in [
        (
            [1.0f32, 2.0, 4.0],
            [2.0f32, 3.0, 8.0],
            VECTOR_DEST,
            Some([4.0f32, -0.0, -1.0]),
        ),
        (
            [1.0, 2.0, 4.0],
            [2.0, 4.0, 8.0],
            VECTOR_LEFT | 0x4000_0000,
            Some([0.0, -0.0, -0.0]),
        ),
        (
            [1.000_000_1, -0.999_999_9, 1.000_000_2],
            [0.999_999_9, -1.000_000_1, 0.999_999_8],
            (VECTOR_RIGHT + 4) | 0x4000_0000,
            None,
        ),
    ] {
        for system in [&mut reference, &mut native] {
            start_vector_call(system, &VECTOR_CROSS, [VECTOR_LEFT, VECTOR_RIGHT, dest], 0);
            for (base, values) in [(VECTOR_LEFT, left), (VECTOR_RIGHT, right)] {
                for (i, word) in values.map(f32::to_bits).into_iter().enumerate() {
                    system.mem.write_u32(base + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(dest + 12, 0x5a5a_5a5a).unwrap();
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(dest + 12), Ok(0x5a5a_5a5a));
            if let Some(expected) = expected {
                for (i, word) in expected.map(f32::to_bits).into_iter().enumerate() {
                    assert_eq!(system.mem.read_u32(dest + i as u32 * 4), Ok(word));
                }
            }
        }
        assert_eq!(native.mem.ram(dest, 12), reference.mem.ram(dest, 12));
        assert_eq!(native.mem.hash(), reference.mem.hash());
        assert_eq!(native.steps, reference.steps);
        let snapshot = |cpu: &mut Cpu| {
            let mut snap = Snap::saver();
            cpu.snap(&mut snap);
            snap.into_bytes()
        };
        assert_eq!(snapshot(&mut native.cpu), snapshot(&mut reference.cpu));
    }
    assert_eq!(native.native_report(), (3, 0));
    assert_eq!(native.native_inconclusive(), 0);
    assert!(native.native_shadow.is_none());
}

#[test]
fn accounted_scalar_vectors_check_f1_and_preserve_the_guest_return_state() {
    use ram_vector::RamVectorScalar::{Dot, SquareDistance};

    let dot = [
        0xe043_0004, // psq_l f2,4(r3),0,0
        0xe064_0004, // psq_l f3,4(r4),0,0
        0x1042_00f2, // ps_mul f2,f2,f3
        0xe0a3_0000, // psq_l f5,0(r3),0,0
        0xe084_0000, // psq_l f4,0(r4),0,0
        0x1065_113a, // ps_madd f3,f5,f4,f2
        0x1023_1094, // ps_sum0 f1,f3,f2,f2
        0x4e80_0020, // blr
    ];
    let distance = [
        dot[0],
        dot[1],
        0x1042_1828, // ps_sub f2,f2,f3
        dot[3],
        dot[4],
        0x1042_00b2, // ps_mul f2,f2,f2
        0x1065_2028, // ps_sub f3,f5,f4
        0x1063_10fa, // ps_madd f3,f3,f3,f2
        dot[6],
        dot[7],
    ];
    let fixture = DiscFixture::new();
    for (op, code, expected, zero) in [
        (Dot, dot.as_slice(), [40.0f64, 32.0], -0.0f64),
        (SquareDistance, distance.as_slice(), [18.0, 16.0], 0.0),
    ] {
        let mut reference = fixture.boot("scalar-vector-reference");
        let mut native = fixture.boot("scalar-vector-accounted");
        native.register_ram_vector_scalar(VECTOR_CALL, op);
        native.set_native_accounted(true, 5);

        for (left, right, gqr, result) in [
            ([1.0f32, 2.0, 4.0], [2.0f32, 3.0, 8.0], 0, Some(expected)),
            ([-0.0; 3], [0.0; 3], 0, Some([zero; 2])),
            (
                [1.000_000_1, -1.0, -0.0],
                [0.999_999_9, 1.0, 1.0],
                0,
                Some(if op == Dot {
                    [-2.0f64.powi(-46), -0.0]
                } else {
                    [5.0, 1.0]
                }),
            ),
            ([f32::MAX; 3], [-f32::MAX; 3], 0, None),
            ([1.0; 3], [2.0; 3], 4 << 16, None),
        ] {
            for system in [&mut reference, &mut native] {
                let args = [VECTOR_LEFT | 0x4000_0000, VECTOR_RIGHT, VECTOR_DEST];
                start_vector_call(system, code, args, gqr);
                for (base, values) in [(VECTOR_LEFT, left), (VECTOR_RIGHT, right)] {
                    for (i, word) in values.map(f32::to_bits).into_iter().enumerate() {
                        system.mem.write_u32(base + 4 * i as u32, word).unwrap();
                    }
                }
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                if let Some(result) = result {
                    assert_eq!(system.cpu.fpr[1].map(f64::to_bits), result.map(f64::to_bits));
                }
                assert_eq!(system.mem.ram(VECTOR_DEST, 12), Some([0x5a; 12].as_slice()));
            }
            assert_eq!(native.steps, reference.steps);
            let snapshot = |cpu: &mut Cpu| {
                let mut snap = Snap::saver();
                cpu.snap(&mut snap);
                snap.into_bytes()
            };
            assert_eq!(snapshot(&mut native.cpu), snapshot(&mut reference.cpu));
            if result.is_some() {
                assert!(native.native_shadow.is_none());
            }
        }
        assert_eq!(native.native_report(), (3, 0));
        assert_eq!(native.native_inconclusive(), 2);

        let mut observed = fixture.boot("scalar-vector-observed");
        observed.register_ram_vector_scalar(VECTOR_CALL, op);
        observed.set_native_accounted(true, 2);
        for traced in [VECTOR_CALL + 8, PARK] {
            observed.blocks.add_stops(&[traced]);
            observed.gx_trace_sites = vec![traced];
            start_vector_call(&mut observed, code, VECTOR_ARGS, 0);
            observed.run_field(observed.cpu.cycles + SLICE).unwrap();
            assert_eq!(observed.cpu.fpr[1], expected);
        }
        assert_eq!(observed.native_report(), (0, 0));
        assert_eq!(observed.native_inconclusive(), 2);

        // The map supplies an ABI, so an entry can lead beyond the nominal
        // leaf's footprint. Keep execution of that other body observable.
        let moved_entry = VECTOR_CALL + 0x40;
        let mut trampoline = vec![0x6000_0000; 16];
        trampoline[0] = 0x4800_0040;
        trampoline.extend_from_slice(code);
        observed.blocks.add_stops(&[moved_entry]);
        observed.gx_trace_sites = vec![moved_entry];
        start_vector_call(&mut observed, &trampoline, VECTOR_ARGS, 0);
        observed.run_field(observed.cpu.cycles + SLICE).unwrap();
        assert_eq!(observed.cpu.fpr[1], expected);
        assert_eq!(observed.native_report(), (0, 0));

        // Retain the wrong guest value and record a mismatch if the live PPC
        // at the mapped site returns a different scalar.
        let altered = [0xfc20_1090, 0x4e80_0020]; // fmr f1,f2; blr
        start_vector_call(&mut native, &altered, VECTOR_ARGS, 0);
        native.cpu.fpr[2][0] = 7.0;
        native.run_field(native.cpu.cycles + SLICE).unwrap();
        assert_eq!(native.cpu.fpr[1][0], 7.0);
        assert_eq!(native.native_report(), (3, 1));
    }
}

#[test]
fn accounted_refined_vectors_match_wii_normalization_and_length() {
    use ram_vector::{RamVector, RamVectorScalar};

    const NORMALIZE: u32 = 0x801c_1470;
    const MAGNITUDE: u32 = 0x801c_14c0;
    const CONSTANTS: u32 = LIBC_TEST_RAM;
    const SOURCE: u32 = LIBC_TEST_RAM + 0x40;
    const OVERLAP: u32 = (SOURCE + 4) | 0x4000_0000;
    const EDGE: u32 = 0xc17f_fff4;
    const GUARD: u32 = 0xaabb_ccdd;
    let fp = |opcode: u32, xo: u32, fd: u32, fa: u32, fb: u32, fc: u32| {
        opcode << 26 | fd << 21 | fa << 16 | fb << 11 | fc << 6 | xo << 1
    };
    let ps = |xo, fd, fa, fb, fc| fp(4, xo, fd, fa, fb, fc);
    let single = |xo, fd, fa, fb, fc| fp(59, xo, fd, fa, fb, fc);
    let estimate = |norm| fp(63, 26, 8, 0, norm, 0);
    let refine = |norm, half, three| {
        [
            single(25, 9, 8, 0, 8),     // square the approximate reciprocal
            single(25, 10, 8, 0, half), // half of the approximate reciprocal
            single(30, 9, 9, three, norm), // fused Newton–Raphson correction
            single(25, 8, 9, 0, 10),    // refined reciprocal
        ]
    };
    let fixture = DiscFixture::new();
    for (entry, half_reg, three_reg) in [
        (NORMALIZE, 17, 18),
        (MAGNITUDE, 17, 18),
        (NORMALIZE, 11, 12),
        (MAGNITUDE, 11, 12),
    ] {
        let length = entry == MAGNITUDE;
        let squared = if length { 1 } else { 6 };
        let half_load = 0xc002_b0e8 | (half_reg << 21);
        let three_load = 0xc002_b0ec | (three_reg << 21);
        let mut code = vec![
            half_load,                                      // lfs one half at -0x4f18(r2)
            0xe043_0000,                                    // psq_l f2,0(r3),0,0
            ps(25, 4, 2, 0, 2),                             // rounded x*x, y*y
            if length { 0xc063_0008 } else { 0xe063_8008 }, // lfs / psq_l f3,8(r3)
        ];
        if length {
            code.push(single(20, 7, half_reg, half_reg, 0)); // zero for the branch comparison
        }
        code.extend([ps(29, 5, 3, 4, 3), ps(10, squared, 5, 4, 3)]);
        if length {
            code.extend([0xfc01_3800, 0x4182_0020, estimate(squared), three_load]);
        } else {
            code.extend([three_load, estimate(squared)]);
        }
        code.extend(refine(squared, half_reg, three_reg));
        if length {
            code.push(single(25, 1, 1, 0, 8));
        } else {
            code.extend([
                ps(12, 2, 2, 0, 8),
                0xf044_0000, // psq_st f2,0(r4),0,0
                ps(12, 3, 3, 0, 8),
                0xf064_8008, // psq_st f3,8(r4),1,0
            ]);
        }
        code.push(0x4e80_0020); // blr
        assert_eq!(code.len(), 17);

        let mut ppc = fixture.boot("refined-vector-ppc");
        let mut native = fixture.boot("refined-vector-native");
        if length {
            native.register_ram_vector_scalar(entry, RamVectorScalar::Magnitude);
        } else {
            native.register_ram_vector(entry, RamVector::Normalize);
        }
        native.set_native_accounted(true, 8);
        for (xyz, dest, half, gqr) in [
            ([0.0f32, -0.0, 1.0], EDGE, 0.5f32, 0),
            (
                [3.148593, -11.27, f32::from_bits(0x3d05_83e8)],
                OVERLAP,
                0.5,
                0,
            ),
            ([-0.0, 0.0, -0.0], EDGE, 0.5, 0),
            ([3.0, -4.0, 0.0], EDGE, 0.25, 0),
            ([3.0, -4.0, 0.0], EDGE, 0.5, 0x0004_0004),
        ] {
            for system in [&mut ppc, &mut native] {
                for (index, word) in code.iter().copied().enumerate() {
                    system
                        .mem
                        .write_u32(entry + 4 * index as u32, word)
                        .unwrap();
                }
                system.mem.write_u32(CONSTANTS, half.to_bits()).unwrap();
                system
                    .mem
                    .write_u32(CONSTANTS + 4, 3.0f32.to_bits())
                    .unwrap();
                system.mem.ram_mut(dest, 12).unwrap().fill(0x5a);
                system.mem.write_u32(dest - 4, GUARD).unwrap();
                if dest == OVERLAP {
                    system.mem.write_u32(dest + 12, GUARD).unwrap();
                }
                for (index, word) in xyz.map(f32::to_bits).into_iter().enumerate() {
                    system
                        .mem
                        .write_u32(SOURCE + 4 * index as u32, word)
                        .unwrap();
                }
                system.cpu.gpr[1] = STATE + 0x100;
                system.cpu.gpr[2] = CONSTANTS + 0x4f18;
                system.cpu.gpr[3] = SOURCE;
                system.cpu.gpr[4] = if length { 0xcc00_0000 } else { dest };
                system.cpu.fpr[1] = [7.0, -9.0];
                system.cpu.spr[guest_cpu::SPR_GQR0] = gqr;
                system.cpu.msr |= guest_cpu::MSR_FP;
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(
                    system.mem.read_u32(dest - 4),
                    Ok(if dest == OVERLAP {
                        xyz[0].to_bits()
                    } else {
                        GUARD
                    })
                );
                if dest == OVERLAP {
                    assert_eq!(system.mem.read_u32(dest + 12), Ok(GUARD));
                }
                if length {
                    let words = std::array::from_fn(|i| {
                        system.mem.read_u32(SOURCE + 4 * i as u32).unwrap()
                    });
                    assert_eq!(words, xyz.map(f32::to_bits));
                    if xyz[2] == 1.0 || xyz == [0.0; 3] {
                        assert_eq!(
                            system.cpu.fpr[1][0].to_bits(),
                            f64::from(xyz[2].abs()).to_bits()
                        );
                    } else if dest == OVERLAP {
                        assert_eq!(
                            system.cpu.fpr[1][0].to_bits(),
                            f64::from(f32::from_bits(0x413b_39c9)).to_bits()
                        );
                    }
                } else if xyz[2] == 1.0 || dest == OVERLAP {
                    let words =
                        std::array::from_fn(|i| system.mem.read_u32(dest + 4 * i as u32).unwrap());
                    let expected = if dest == OVERLAP {
                        [0x3e89_c402, 0xbf76_8ebe, 0x3b36_8f55]
                    } else {
                        xyz.map(f32::to_bits)
                    };
                    assert_eq!(words, expected);
                }
            }
            assert_eq!(native.mem.ram(dest, 12), ppc.mem.ram(dest, 12));
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
            if half == 0.5 && gqr == 0 && (length || xyz != [0.0; 3]) {
                assert!(native.native_shadow.is_none());
            }
        }
        assert_eq!(
            native.native_report(),
            (if length { 3 } else { 2 }, 0),
            "{entry:#x}"
        );
        assert_eq!(native.native_inconclusive(), if length { 2 } else { 3 });
    }
}

#[test]
fn registered_ram_vector_falls_through_for_integer_gqr0_in_each_mode() {
    use crate::ram_vector::RamVector;
    let mut program = VECTOR_ADD.to_vec();
    // Return with a float GQR0 so lockstep must consult the pre-call value.
    program[8] = 0x7cf0_e3a6; // mtspr GQR0,r7
    program.push(0x4e80_0020); // blr
    let fixture = DiscFixture::new();
    for mode in ["direct", "accounted", "lockstep"] {
        let mut system = fixture.boot(mode);
        system.register_ram_vector(VECTOR_CALL, RamVector::Add);
        match mode {
            "accounted" => system.set_native_accounted(true, 2),
            "lockstep" => system.set_native_lockstep(true, 2),
            _ => {}
        }
        for (gqr, expected) in [
            (0x0004_0000, [0x42fe_0000u32, 0x4300_0000, 0x4301_0000]),
            (0x0000_0004, [0x0305_5a5a, 0x5a5a_5a5a, 0x0c5a_5a5a]),
        ] {
            start_vector_call(&mut system, &program, VECTOR_ARGS, gqr);
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.gqr(0), 0);
            let words: [u32; 3] =
                std::array::from_fn(|i| system.mem.read_u32(VECTOR_DEST + 4 * i as u32).unwrap());
            assert_eq!(words, expected, "{mode}, GQR0 {gqr:#x}");
        }
        assert_eq!(system.native_report(), (0, 0));
        assert_eq!(
            system.native_inconclusive(),
            if mode == "direct" { 0 } else { 2 }
        );
    }
}

#[test]
fn accounted_arbitrary_axis_rotation_preserves_guest_trig_calls_and_paired_rows() {
    const AXIS: u32 = 0x801c_0aa0;
    const CALLER: u32 = 0x801c_0b50;
    const SIN: u32 = 0x802e_84c4;
    const COS: u32 = 0x802e_7fbc;
    const CONSTANTS: u32 = LIBC_TEST_RAM;
    const R2: u32 = CONSTANTS + 0x4f48;
    const SOURCE: u32 = CONSTANTS + 0x40;
    const OVERLAP: u32 = (SOURCE + 4) | 0x4000_0000;
    const EDGE: u32 = 0xc17f_ffd0;
    const GUARD: u32 = 0x7654_3210;
    let fp = |op: u32, xo: u32, fd: u32, fa: u32, fb: u32, fc: u32| {
        op << 26 | fd << 21 | fa << 16 | fb << 11 | fc << 6 | xo << 1
    };
    let scalar = |xo, fd, fa, fb, fc| fp(59, xo, fd, fa, fb, fc);
    let paired = |xo, fd, fa, fb, fc| fp(4, xo, fd, fa, fb, fc);
    let frsp = |f| fp(63, 12, f, 0, f, 0);
    let copy = |dest, src| fp(63, 72, dest, 0, src, 0);
    let store_pair = |f: u32, offset: u32| 0xf003_0000 | f << 21 | offset;
    let link = |index: u32, target: u32| {
        0x4800_0001 | (target.wrapping_sub(CALLER + 4 * index) & 0x03ff_fffc)
    };
    let caller = [
        0x7c08_02a6, // mflr r0
        0x9001_0004, // stw r0,4(r1)
        copy(30, 1),
        link(3, SIN),
        copy(31, 1),
        copy(1, 30),
        link(6, COS),
        copy(2, 1),
        copy(1, 31),
        link(9, AXIS),
        0x8001_0004, // lwz r0,4(r1)
        0x7c08_03a6, // mtlr r0
        0x4e80_0020, // blr
    ];
    let sine = [0xd022_0020, 0xc022_0024, 0x4e80_0020];
    let cosine = [0xd022_0028, 0xc022_002c, 0x4e80_0020];
    let axis = [
        0xc182_b0b8, // half in f12
        0xc162_b0bc, // three in f11
        frsp(2),
        0xe064_0000, // psq_l f3,0(r4),0,0
        frsp(1),
        0xc084_0008, // lfs f4,8(r4)
        paired(25, 5, 3, 0, 3),
        scalar(21, 10, 12, 12, 0),
        paired(29, 6, 4, 5, 4),
        scalar(20, 14, 12, 12, 0),
        paired(10, 7, 6, 5, 4),
        scalar(20, 13, 10, 2, 0),
        fp(63, 26, 8, 0, 7, 0),
        scalar(25, 5, 8, 0, 8),
        scalar(25, 6, 8, 0, 12),
        scalar(30, 5, 5, 11, 7),
        scalar(25, 8, 5, 0, 6),
        paired(528, 2, 2, 2, 0), // ps_merge00
        paired(12, 3, 3, 0, 8),
        paired(12, 4, 4, 0, 8),
        paired(12, 7, 3, 0, 13),
        paired(12, 12, 3, 0, 1),
        paired(12, 8, 4, 0, 13),
        paired(13, 6, 7, 0, 3),
        paired(12, 5, 7, 0, 3),
        paired(12, 7, 7, 0, 4),
        scalar(30, 9, 4, 6, 1),
        scalar(29, 10, 4, 6, 1),
        paired(40, 3, 0, 12, 0), // ps_neg
        paired(10, 11, 7, 12, 14),
        paired(10, 5, 5, 2, 9),
        paired(11, 6, 2, 6, 10),
        paired(10, 9, 3, 7, 14),
        store_pair(11, 8),
        paired(10, 3, 7, 3, 7),
        store_pair(5, 0),
        paired(12, 8, 8, 0, 4),
        store_pair(6, 16),
        paired(11, 7, 12, 7, 3),
        store_pair(9, 24),
        paired(10, 8, 8, 2, 14),
        store_pair(7, 32),
        store_pair(8, 40),
        0x4e80_0020, // blr
    ];
    assert_eq!(axis.len(), 44);

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("axis-ppc");
    let mut native = fixture.boot("axis-native");
    native.register_ram_rotation_axis(AXIS);
    native.set_native_accounted(true, 8);
    for (vector, dest, trig, half, gqr, expected) in [
        (
            [0.0f32, 0.0, 1.0],
            EDGE,
            [1.0f32.to_bits(), 0],
            0.5f32,
            0,
            Some(
                [
                    0.0f32, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
                ]
                .map(f32::to_bits),
            ),
        ),
        (
            [3.18, -11.27, 0.4],
            OVERLAP,
            [0x3d93_f102, 0x3f7f_54c9],
            0.5,
            0,
            Some([
                0x3f7f_6166,
                0xbb4e_5032,
                0xbd8e_3fd8,
                0,
                0x3ae9_d7b6,
                0x3f7f_f330,
                0xbca1_4f58,
                0,
                0x3d8e_593a,
                0x3c9f_e786,
                0x3f7f_54fc,
                0,
            ]),
        ),
        ([0.0; 3], EDGE, [0x3d93_f102, 0x3f7f_54c9], 0.5, 0, None),
        (
            [3.0, 4.0, 5.0],
            EDGE,
            [0x3d93_f102, 0x3f7f_54c9],
            0.25,
            0,
            None,
        ),
        (
            [3.0, 4.0, 5.0],
            EDGE,
            [0x3d93_f102, 0x3f7f_54c9],
            0.5,
            0x0004_0004,
            None,
        ),
    ] {
        for system in [&mut ppc, &mut native] {
            for (address, code) in [
                (AXIS, &axis[..]),
                (CALLER, &caller),
                (SIN, &sine),
                (COS, &cosine),
            ] {
                for (i, word) in code.iter().copied().enumerate() {
                    system.mem.write_u32(address + 4 * i as u32, word).unwrap();
                }
            }
            system.mem.write_u32(CONSTANTS, half.to_bits()).unwrap();
            system
                .mem
                .write_u32(CONSTANTS + 4, 3.0f32.to_bits())
                .unwrap();
            for (offset, word) in [
                (0x20, GUARD),
                (0x24, trig[0]),
                (0x28, GUARD),
                (0x2c, trig[1]),
            ] {
                system.mem.write_u32(R2 + offset, word).unwrap();
            }
            system.mem.ram_mut(dest, 48).unwrap().fill(0x5a);
            system.mem.write_u32(dest - 4, GUARD).unwrap();
            if dest == OVERLAP {
                system.mem.write_u32(dest + 48, GUARD).unwrap();
            }
            for (i, value) in vector.into_iter().enumerate() {
                system
                    .mem
                    .write_u32(SOURCE + 4 * i as u32, value.to_bits())
                    .unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2..5].copy_from_slice(&[R2, dest, SOURCE]);
            system.cpu.fpr[1] = [0.125, 7.0];
            system.cpu.spr[guest_cpu::SPR_GQR0] = gqr;
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.pc = CALLER;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            for offset in [0x20, 0x28] {
                assert_eq!(system.mem.read_u32(R2 + offset), Ok(0.125f32.to_bits()));
            }
            assert_eq!(
                system.mem.read_u32(dest - 4),
                Ok(if dest == OVERLAP {
                    vector[0].to_bits()
                } else {
                    GUARD
                })
            );
            if dest == OVERLAP {
                assert_eq!(system.mem.read_u32(dest + 48), Ok(GUARD));
            } else {
                assert!(system.mem.ram(dest, 52).is_none());
            }
            if let Some(expected) = expected {
                let matrix =
                    std::array::from_fn(|i| system.mem.read_u32(dest + 4 * i as u32).unwrap());
                assert_eq!(matrix, expected);
            }
        }
        assert_eq!(native.mem.ram(dest, 48), ppc.mem.ram(dest, 48));
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
    }
    assert_eq!(native.native_report(), (2, 0));
    assert_eq!(native.native_inconclusive(), 3);
}

#[test]
fn accounted_look_at_preserves_guest_basis_calls_and_matches_matrix_stores() {
    const ENTRY: u32 = 0x801c_0da0;
    const NORMALIZE: u32 = 0x801c_1470;
    const CROSS: u32 = 0x801c_1530;
    const EYE: u32 = LIBC_TEST_RAM + 0x40;
    const UP: u32 = LIBC_TEST_RAM + 0x80;
    const TARGET: u32 = LIBC_TEST_RAM + 0xc0;
    const OBSERVED: u32 = LIBC_TEST_RAM + 0x200;
    const EDGE: u32 = 0xc17f_ffd0;
    const MIRROR: u32 = (LIBC_TEST_RAM + 0x400) | 0x4000_0000;
    const GUARD: u32 = 0xffee_ddcc;
    let d =
        |opcode: u32, reg: u32, base: u32, disp: u32| opcode << 26 | reg << 21 | base << 16 | disp;
    let scalar = |op: u32, fd: u32, fa: u32, fb: u32, fc: u32| {
        59 << 26 | fd << 21 | fa << 16 | fb << 11 | fc << 6 | op << 1
    };
    let mr = |dest: u32, src: u32| 0x7c00_0378 | src << 21 | dest << 16 | src << 11;
    let bl = |word: usize, target: u32| {
        0x4800_0001 | (target.wrapping_sub(ENTRY + 4 * word as u32) & 0x03ff_fffc)
    };
    let mut body = vec![
        0x9421_ffb0,
        0x7c08_02a6,
        0x9001_0054, // frame and saved LR
        d(36, 28, 1, 0x40),
        d(36, 29, 1, 0x44),
        d(36, 30, 1, 0x48),
        d(36, 31, 1, 0x4c),
        mr(31, 3),
        mr(30, 4),
        mr(28, 5),
        d(14, 29, 1, 0x24),
    ];
    for offset in [0, 4, 8] {
        body.extend([
            d(48, 0, 30, offset),
            d(48, 1, 6, offset),
            scalar(20, 0, 0, 1, 0),
            d(52, 0, 1, 0x18 + offset),
        ]);
    }
    body.extend([d(14, 3, 1, 0x18), mr(4, 3)]);
    body.push(bl(body.len(), NORMALIZE));
    body.extend([mr(3, 28), d(14, 4, 1, 0x18), mr(5, 29)]);
    body.push(bl(body.len(), CROSS));
    body.extend([mr(3, 29), mr(4, 29)]);
    body.push(bl(body.len(), NORMALIZE));
    body.extend([d(14, 3, 1, 0x18), mr(4, 29), d(14, 5, 1, 0x30)]);
    body.push(bl(body.len(), CROSS));
    let resume = ENTRY + 4 * body.len() as u32;

    for i in 0..3 {
        body.push(d(48, 10 + i, 30, 4 * i));
    }
    let first_product = body.len() + 6;
    for (row, frame_offset) in [0x24, 0x30, 0x18].into_iter().enumerate() {
        let row_offset = 16 * row as u32;
        for i in 0..3 {
            body.push(d(48, 1 + i, 1, frame_offset + 4 * i));
        }
        for i in 0..3 {
            body.push(d(52, 1 + i, 31, row_offset + 4 * i));
        }
        for i in 0..3 {
            body.push(scalar(25, 5 + i, 1 + i, 0, 10 + i));
        }
        body.extend([
            scalar(21, 5, 5, 6, 0),
            scalar(21, 5, 5, 7, 0),
            0xfca0_2850, // fneg f5,f5
            d(52, 5, 31, row_offset + 12),
        ]);
    }
    body.extend([
        d(32, 28, 1, 0x40),
        d(32, 29, 1, 0x44),
        d(32, 30, 1, 0x48),
        d(32, 31, 1, 0x4c),
        0x8001_0054,
        0x7c08_03a6,
        0x3821_0050,
    ]);
    assert!(body.len() <= 92);
    body.resize(92, 0x6000_0000);
    body.push(0x4e80_0020); // blr

    // Each guest callee publishes a caller-visible result and clobbers its
    // volatile argument registers. The native tail must use the live frame.
    let callee = |counter, values, dest| {
        let mut code = vec![
            d(32, 8, 2, counter),
            d(7, 9, 8, 16),
            d(14, 10, 2, values),
            0x7d4a_4a14,
        ];
        for offset in [0, 4, 8] {
            code.extend([d(32, 11, 10, offset), d(36, 11, dest, offset)]);
        }
        code.extend([
            d(14, 8, 8, 1),
            d(36, 8, 2, counter),
            0x3860_0001,
            0x3880_0002,
            0x38a0_0003,
            0x4e80_0020,
        ]);
        code
    };
    let normalize = callee(0, 0x20, 4);
    let cross = callee(4, 0x40, 5);
    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("look-at-ppc");
    let mut native = fixture.boot("look-at-native");
    for system in [&mut ppc, &mut native] {
        for (entry, code) in [(ENTRY, &body), (NORMALIZE, &normalize), (CROSS, &cross)] {
            for (i, word) in code.iter().copied().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
    }
    native.register_ram_look_at(ENTRY);
    native.set_native_accounted(true, 8);
    let expected = [
        1.0f32, -1.0, 1.0, 1.0, 0.0, 1.0, -0.0, -1e8, 0.0, 0.0, 1.0, 1.0,
    ]
    .map(f32::to_bits);
    for (dest, observed, changed) in [
        (EDGE, false, false),
        (MIRROR, false, false),
        (EYE | 0x4000_0000, false, false),
        (EDGE, true, false),
        (EDGE, false, true),
    ] {
        for system in [&mut ppc, &mut native] {
            if changed {
                system
                    .mem
                    .write_u32(ENTRY + 4 * first_product as u32, scalar(25, 5, 1, 0, 12))
                    .unwrap();
            }
            system.mem.ram_mut(dest, 48).unwrap().fill(0x5a);
            system.mem.write_u32(dest - 4, GUARD).unwrap();
            if dest != EDGE {
                system.mem.write_u32(dest + 48, GUARD).unwrap();
            }
            for (address, vector) in [
                (EYE, [1e8f32, 1e8, -1.0]),
                (UP, [0.0, 2.0, 0.0]),
                (TARGET, [1e8, 1e8, 0.0]),
                (OBSERVED + 0x20, [0.0, 0.0, 1.0]),
                (OBSERVED + 0x30, [1.0, -1.0, 1.0]),
                (OBSERVED + 0x40, [4.0, 5.0, 6.0]),
                (OBSERVED + 0x50, [0.0, 1.0, -0.0]),
            ] {
                for (i, value) in vector.into_iter().enumerate() {
                    system
                        .mem
                        .write_u32(address + 4 * i as u32, value.to_bits())
                        .unwrap();
                }
            }
            system.mem.write_u32(OBSERVED, 0).unwrap();
            system.mem.write_u32(OBSERVED + 4, 0).unwrap();
            system.cpu.gpr[1..7].copy_from_slice(&[STATE + 0x100, OBSERVED, dest, EYE, UP, TARGET]);
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.pc = ENTRY;
            system.cpu.lr = PARK;
        }
        native.gx_trace_sites = if observed {
            vec![resume + 4]
        } else {
            Vec::new()
        };
        if observed {
            native.blocks.add_stops(&[resume + 4]);
        }
        for system in [&mut ppc, &mut native] {
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(OBSERVED), Ok(2));
            assert_eq!(system.mem.read_u32(OBSERVED + 4), Ok(2));
            assert_eq!(system.mem.read_u32(dest - 4), Ok(GUARD));
            if dest == EDGE {
                assert!(system.mem.ram(dest, 52).is_none());
            } else {
                assert_eq!(system.mem.read_u32(dest + 48), Ok(GUARD));
            }
            let matrix = std::array::from_fn(|i| system.mem.read_u32(dest + 4 * i as u32).unwrap());
            if changed {
                assert_ne!(matrix, expected);
            } else {
                assert_eq!(matrix, expected);
            }
        }
        assert_eq!(native.mem.ram(dest, 48), ppc.mem.ram(dest, 48));
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
    }
    assert_eq!(native.native_report(), (2, 0));
    assert_eq!(native.native_inconclusive(), 3);
    assert!(native.native_shadow.is_none());
}

#[test]
fn accounted_gx_matrix_uploads_match_guest_fifo_bursts_and_xf_state() {
    use gx_matrix::MatrixUpload;

    const POSITION: u32 = 0x801c_9940;
    const NORMAL: u32 = 0x801c_99c0;
    const FIFO: u32 = 0xcc00_8000;
    const FIFO_BASE: u32 = 0x0021_0000;
    const INITIAL_WP: u32 = FIFO_BASE + 64;
    const PI_WP: u32 = 0xcc00_3014;
    const RAM: u32 = FIFO_BASE | 0x8000_0000;
    const PRELUDE: u32 = ACTOR + 0x1000;
    const SLOT: u32 = 3;
    let d = |op: u32, reg: u32, base: u32, offset: u32| op << 26 | reg << 21 | base << 16 | offset;
    let gx_state = |gpu: &mut gx::thread::GpuPort| {
        let mut state = Snap::saver();
        gpu.snap(&mut state);
        state.into_bytes()
    };
    let fixture = DiscFixture::new();
    for entry in [POSITION, NORMAL] {
        let normal = entry == NORMAL;
        let source = if normal { 0xc17f_ffd4 } else { 0xc17f_ffd0 };
        let mut body = vec![
            d(15, 5, 0, 0xcc01),
            d(14, 6, 0, 0x10),
            d(14, 7, 5, 0x8000),
            d(38, 6, 7, 0),
        ];
        if normal {
            body.extend([d(7, 8, 4, 3), d(14, 8, 8, 0x400), d(25, 8, 8, 8)]);
        } else {
            body.extend([0x5488_103a, d(25, 8, 8, 11)]); // slwi r8,r4,2
        }
        let header_index = body.len() - 1; // oris into the command's high half
        body.push(d(36, 8, 7, 0));
        for (pair, offset) in [0, 8, 16, 24, 32, 40].into_iter().enumerate() {
            let opcode = if normal && pair % 2 == 1 { 48 } else { 56 };
            body.push(d(opcode, 1 + pair as u32, 3, offset));
        }
        for pair in 0..6 {
            let opcode = if normal && pair % 2 == 1 { 52 } else { 60 };
            body.push(d(opcode, 1 + pair, 7, 0));
        }
        if normal {
            body.push(0x6000_0000);
        }
        body.push(0x4e80_0020); // blr
        assert_eq!(body.len(), if normal { 22 } else { 20 });

        for (case, linked, watched, poll, quantized) in [
            ("linked", true, false, false, false),
            ("display-list", false, false, false, false),
            ("watched", true, true, false, false),
            ("poll", true, false, true, false),
            ("integer-store", false, false, false, true),
            ("changed-header", false, false, false, false),
        ] {
            let changed = case == "changed-header";
            let mut ppc = fixture.boot("gx-matrix-ppc");
            let mut native = fixture.boot("gx-matrix-native");
            let operation = if normal {
                MatrixUpload::Normal
            } else {
                MatrixUpload::Position
            };
            native.register_gx_matrix_upload(entry, operation);
            native.set_native_accounted(true, 8);
            if watched {
                let traced = entry + 4 * 9;
                native.blocks.add_stops(&[traced]);
                native.gx_trace_sites = vec![traced];
            }
            let mut matrix = [
                1.0f32, -0.0, 2.0, -11.0, 3.0, 4.0, 5.0, -22.0, 6.0, 7.0, 8.0, -33.0,
            ]
            .map(f32::to_bits);
            if case == "display-list" {
                matrix[0] = 0x7fc1_2345;
                matrix[1] = 1;
            }
            let mut stream = vec![0; 7]; // a pending partial gather with legal GX NOPs
            stream.push(0x10);
            let mut header = if normal {
                0x0008_0400 + SLOT * 3
            } else {
                0x000b_0000 + SLOT * 4
            };
            if changed {
                header ^= 0x0001_0000;
            }
            stream.extend(header.to_be_bytes());
            for row in matrix.as_chunks::<4>().0 {
                for (column, &word) in row.iter().take(if normal { 3 } else { 4 }).enumerate() {
                    if quantized && (!normal || column < 2) {
                        stream.push(f32::from_bits(word) as u8);
                    } else {
                        stream.extend(word.to_be_bytes());
                    }
                }
            }
            let before = gx_state(&mut ppc.hw.borrow_mut().gpu);
            let pending = stream.len();
            stream.resize(pending.next_multiple_of(32), 0);
            let mut expected_gx = gx::thread::GpuPort::default();
            let mut restore = Snap::loader(before);
            expected_gx.snap(&mut restore);
            restore.finish().unwrap();
            if linked {
                expected_gx.feed(&stream, &ppc.mem, &mut Vec::new());
            }
            let expected_state = gx_state(&mut expected_gx);

            for system in [&mut ppc, &mut native] {
                for (i, word) in body.iter().copied().enumerate() {
                    let word = if changed && i == header_index {
                        word ^ 1
                    } else {
                        word
                    };
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
                for (i, word) in matrix
                    .into_iter()
                    .take(if normal { 11 } else { 12 })
                    .enumerate()
                {
                    system.mem.write_u32(source + 4 * i as u32, word).unwrap();
                }
                if normal {
                    assert!(system.mem.ram(source, 48).is_none());
                }
                system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
                system
                    .mem
                    .write_u16(0xcc00_0002, if linked { 0x10 } else { 0 })
                    .unwrap();
                system.mem.write_u32(0xcc00_300c, FIFO_BASE).unwrap();
                system.mem.write_u32(0xcc00_3010, FIFO_BASE + 96).unwrap();
                system.mem.write_u32(PI_WP, INITIAL_WP).unwrap();
                for _ in 0..7 {
                    system.mem.write_u8(FIFO, 0).unwrap();
                }
                system.cpu.gpr[1] = STATE + 0x100;
                system.cpu.gpr[3] = source;
                system.cpu.gpr[4] = SLOT;
                system.cpu.msr |= guest_cpu::MSR_FP;
                system.cpu.spr[guest_cpu::SPR_GQR0] = if quantized { 4 } else { 0 };
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                if poll {
                    // Make the real hardware slice expire at the upload's BLR.
                    // The external field limit is checked only after a slice.
                    let branch = PRELUDE + 4 * (SLICE - body.len() as u64 - 1) as u32;
                    for pc in (PRELUDE..branch).step_by(4) {
                        system.mem.write_u32(pc, 0x6000_0000).unwrap();
                    }
                    let displacement = entry.wrapping_sub(branch) & 0x03ff_fffc;
                    system
                        .mem
                        .write_u32(branch, 0x4800_0000 | displacement)
                        .unwrap();
                    system.cpu.pc = PRELUDE;
                }
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(
                    system.mem.read_u32(PI_WP),
                    Ok(if pending >= 32 { FIFO_BASE } else { INITIAL_WP })
                );
                assert_eq!(system.mem.ram(RAM, 32).unwrap(), &[0xa5; 32]);
                if pending >= 32 {
                    assert_eq!(system.mem.ram(RAM + 64, 32).unwrap(), &stream[..32]);
                } else {
                    assert_eq!(system.mem.ram(RAM + 64, 32).unwrap(), &[0xa5; 32]);
                }
                for _ in pending..stream.len() {
                    system.mem.write_u8(FIFO, 0).unwrap();
                }
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.mem.ram(RAM + 64, 32).unwrap(), &stream[..32]);
                if stream.len() == 64 {
                    assert_eq!(system.mem.read_u32(PI_WP), Ok(FIFO_BASE + 32));
                    assert_eq!(system.mem.ram(RAM, 32).unwrap(), &stream[32..]);
                } else {
                    assert_eq!(system.mem.read_u32(PI_WP), Ok(FIFO_BASE));
                    assert_eq!(system.mem.ram(RAM, 32).unwrap(), &[0xa5; 32]);
                }
                assert_eq!(system.mem.ram(RAM + 32, 32).unwrap(), &[0xa5; 32]);
                assert_eq!(
                    gx_state(&mut system.hw.borrow_mut().gpu),
                    expected_state,
                    "XF: {entry:#x} {case}"
                );
            }
            assert_eq!(native.steps, ppc.steps, "{entry:#x} {case}");
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
            assert_eq!(
                native.native_report(),
                (u64::from(!watched && !poll && !quantized && !changed), 0),
                "{entry:#x} {case}"
            );
            assert!(native.native_shadow.is_none());
        }
    }
}

#[test]
fn accounted_gx_texture_matrices_follow_the_executed_size_and_address_branches() {
    use gx_matrix::MatrixUpload;

    const ENTRY: u32 = 0x801c_9a80;
    const PRELUDE: u32 = ACTOR + 0x1000;
    const FIFO: u32 = 0xcc00_8000;
    const BASE: u32 = 0x0022_0000;
    const RAM: u32 = BASE | 0x8000_0000;
    let d = |op: u32, reg: u32, base: u32, offset: u32| op << 26 | reg << 21 | base << 16 | offset;
    let branch = |code: u32, from: u32, to: u32| code | (4 * (to - from));
    let state = |gpu: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        gpu.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let mut program = vec![
        d(15, 10, 0, 0xcc01),
        d(14, 7, 10, 0x8000),
        d(14, 6, 0, 0x10),
        d(38, 6, 7, 0),
        d(10, 0, 4, 0x40),
        branch(0x4180_0000, 5, 10), // cmplwi and blt
        d(14, 8, 4, 0xffc0),
        0x5508_103a,
        d(14, 8, 8, 0x500),
        branch(0x4800_0000, 9, 11),
        0x5488_103a, // slwi r8,r4,2
        d(11, 0, 5, 1),
        branch(0x4182_0000, 12, 28), // cmpwi and beq
        d(25, 8, 8, 11),
        d(36, 8, 7, 0),
    ];
    for pair in 0..6 {
        program.push(d(56, pair + 1, 3, pair * 8));
    }
    for pair in 0..6 {
        program.push(d(60, pair + 1, 7, 0));
    }
    assert_eq!(program.len(), 27);
    program.extend([branch(0x4800_0000, 27, 44), d(25, 8, 8, 7), d(36, 8, 7, 0)]);
    for pair in 0..4 {
        program.push(d(56, pair + 1, 3, pair * 8));
    }
    for pair in 0..4 {
        program.push(d(60, pair + 1, 7, 0));
    }
    program.push(0x4e80_0020); // the 2x4 path returns early
    program.resize(44, 0x6000_0000);
    program.push(0x4e80_0020);

    let fixture = DiscFixture::new();
    let matrix = [
        1.0f32, -0.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0,
    ]
    .map(f32::to_bits);
    for (id, kind, room, watched, expect_native) in [
        (63u32, 0, None, false, true),
        (57, 1, None, false, true),
        (64, 0, None, false, true),
        (67, 1, Some(24u64), false, true), // the taken body retires 23 instructions
        (67, 1, Some(23), false, false),
        (57, 1, None, true, false),
        (67, 2, None, false, false),
    ] {
        let mut ppc = fixture.boot("texture-matrix-ppc");
        let mut native = fixture.boot("texture-matrix-native");
        native.register_gx_matrix_upload(ENTRY, MatrixUpload::Texture);
        native.set_native_accounted(true, 8);
        if watched {
            let traced = ENTRY + 4 * 28;
            native.blocks.add_stops(&[traced]);
            native.gx_trace_sites = vec![traced];
        }

        let count = if kind == 1 { 8 } else { 12 };
        let source = 0xc180_0000 - count as u32 * 4;
        let address = if id < 64 {
            id * 4
        } else {
            0x500 + (id - 64) * 4
        };
        let header = ((count as u32 - 1) << 16) | address;
        let mut packet = vec![0x10];
        packet.extend(header.to_be_bytes());
        for word in &matrix[..count] {
            packet.extend(word.to_be_bytes());
        }
        let padding = 64 - packet.len();
        packet.resize(64, 0);

        let mut oracle = gx::thread::GpuPort::default();
        let mut start = Snap::loader(state(&mut ppc.hw.borrow_mut().gpu));
        oracle.snap(&mut start);
        start.finish().unwrap();
        oracle.feed(&packet, &ppc.mem, &mut Vec::new());
        let expected = state(&mut oracle);
        for system in [&mut ppc, &mut native] {
            for (i, word) in program.iter().copied().enumerate() {
                system.mem.write_u32(ENTRY + 4 * i as u32, word).unwrap();
            }
            for (i, word) in matrix[..count].iter().copied().enumerate() {
                system.mem.write_u32(source + 4 * i as u32, word).unwrap();
            }
            assert!(system.mem.ram(source, count * 4 + 4).is_none());
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, BASE).unwrap();
            system.mem.write_u32(0xcc00_3010, BASE + 96).unwrap();
            system.mem.write_u32(0xcc00_3014, BASE).unwrap();
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[3..6].copy_from_slice(&[source, id, kind]);
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.cr = 0x09ab_cdef;
            system.cpu.pc = ENTRY;
            system.cpu.lr = PARK;
            if let Some(room) = room {
                let last = PRELUDE + 4 * (SLICE - room - 1) as u32;
                for address in (PRELUDE..last).step_by(4) {
                    system.mem.write_u32(address, 0x6000_0000).unwrap();
                }
                system
                    .mem
                    .write_u32(last, 0x4800_0000 | (ENTRY.wrapping_sub(last) & 0x03ff_fffc))
                    .unwrap();
                system.cpu.pc = PRELUDE;
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.read_u32(0xcc00_3014), Ok(BASE + 64));
            assert_eq!(system.mem.ram(RAM, 64), Some(packet.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(state(&mut system.hw.borrow_mut().gpu), expected);
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (u64::from(expect_native), 0),
            "id={id} kind={kind} room={room:?}"
        );
        assert!(native.native_shadow.is_none());
    }
}

#[path = "synthetic_gx_e1.rs"]
mod synthetic_gx_e1;
#[path = "synthetic_gx_viewport.rs"]
mod synthetic_gx_viewport;
#[path = "synthetic_gx_scissor.rs"]
mod synthetic_gx_scissor;
#[path = "synthetic_gx_registers.rs"]
mod synthetic_gx_registers;
#[path = "synthetic_gx_pixel_format.rs"]
mod synthetic_gx_pixel_format;
#[path = "synthetic_gx_nested.rs"]
mod synthetic_gx_nested;
#[path = "synthetic_gx_lighting.rs"]
mod synthetic_gx_lighting;
#[path = "synthetic_gx_tev_select.rs"]
mod synthetic_gx_tev_select;
#[path = "synthetic_gx_fog.rs"]
mod synthetic_gx_fog;
#[path = "synthetic_sdk_e1.rs"]
mod synthetic_sdk_e1;

#[test]
fn accounted_gx_projection_state_round_trips_and_flushes_exact_xf_words() {
    use gx_matrix::MatrixUpload;
    use gx_projection::ProjectionState;

    const FLUSH: u32 = 0x801c_97f0;
    const SET: u32 = 0x801c_9840;
    const SET_VECTOR: u32 = 0x801c_98b0;
    const GET_VECTOR: u32 = 0x801c_9900;
    const STATE_SLOT: u32 = LIBC_TEST_RAM;
    const R2: u32 = STATE_SLOT + 0x4ef8;
    const GX_STATE: u32 = STATE + 0x5000;
    const PROJECTION: u32 = GX_STATE + 0x528;
    const DIRTY: u32 = GX_STATE + 0x5fc;
    const MATRIX: u32 = STATE + 0x7000;
    const VECTOR: u32 = STATE + 0x7200;
    const READBACK: u32 = STATE + 0x7400;
    const FIFO: u32 = 0xcc00_8000;
    const PI_WP: u32 = 0xcc00_3014;
    const RING: u32 = 0x0022_0000;
    const RAM: u32 = RING | 0x8000_0000;
    const GUARD: u32 = 0xaabb_ccdd;
    const INITIAL_DIRTY: u32 = 0x2010_0103;
    let d = |op: u32, reg: u32, base: u32, offset: u32| op << 26 | reg << 21 | base << 16 | offset;
    let jump = |opcode: u32, from: u32, to: u32| opcode | (4 * (to - from));
    let gpu_state = |gpu: &mut gx::thread::GpuPort| {
        let mut snapshot = Snap::saver();
        gpu.snap(&mut snapshot);
        snapshot.into_bytes()
    };
    let read_words = |system: &mut System, base: u32| {
        std::array::from_fn::<_, 7, _>(|i| system.mem.read_u32(base + i as u32 * 4).unwrap())
    };
    let dirty = [d(32, 9, 8, 0x5fc), d(25, 9, 9, 0x0800), d(36, 9, 8, 0x5fc)];
    let mut set_matrix = vec![d(32, 8, 2, 0xb108), d(36, 4, 8, 0x528)];
    for (src, dest) in [(0, 0x52c), (0x14, 0x534), (0x28, 0x53c), (0x2c, 0x540)] {
        set_matrix.extend([d(32, 9, 3, src), d(36, 9, 8, dest)]);
    }
    set_matrix.extend([
        d(11, 0, 4, 1),
        jump(0x4082_0000, 11, 17),
        d(32, 9, 3, 0x0c),
        d(36, 9, 8, 0x530),
        d(32, 9, 3, 0x1c),
        d(36, 9, 8, 0x538),
        jump(0x4800_0000, 16, 21),
        d(32, 9, 3, 8),
        d(36, 9, 8, 0x530),
        d(32, 9, 3, 0x18),
        d(36, 9, 8, 0x538),
    ]);
    set_matrix.extend(dirty);
    set_matrix.push(0x4e80_0020);
    let mut set_vector = vec![
        d(32, 8, 2, 0xb108),
        d(48, 0, 2, 0xb228),
        d(48, 1, 3, 0),
        0xfc01_0000,
        d(14, 9, 0, 1),
        jump(0x4082_0000, 5, 7),
        d(14, 9, 0, 0),
        d(36, 9, 8, 0x528),
    ];
    for i in 0..3 {
        set_vector.push(d(56, i + 2, 3, 4 + i * 8));
    }
    for i in 0..3 {
        set_vector.push(d(60, i + 2, 8, 0x52c + i * 8));
    }
    set_vector.extend(dirty);
    set_vector.extend([0x6000_0000, 0x4e80_0020]);
    let mut get_vector = vec![
        d(32, 8, 2, 0xb108),
        d(32, 9, 8, 0x528),
        d(11, 0, 9, 0),
        jump(0x4182_0000, 3, 6),
        d(32, 9, 2, 0xb22c),
        jump(0x4800_0000, 5, 7),
        d(32, 9, 2, 0xb228),
        d(36, 9, 3, 0),
    ];
    for i in 0..3 {
        get_vector.push(d(56, i + 2, 8, 0x52c + i * 8));
    }
    for i in 0..3 {
        get_vector.push(d(60, i + 2, 3, 4 + i * 8));
    }
    get_vector.extend([0x6000_0000, 0x4e80_0020]);
    let mut flush = vec![
        d(15, 5, 0, 0xcc01),
        d(14, 6, 5, 0x8000),
        d(14, 7, 0, 0x10),
        d(38, 7, 6, 0),
        d(15, 7, 0, 6),
        d(24, 7, 7, 0x1020),
        d(36, 7, 6, 0),
        d(32, 8, 2, 0xb108),
    ];
    for i in 0..3 {
        flush.push(d(56, i + 2, 8, 0x52c + i * 8));
    }
    for i in 0..3 {
        flush.push(d(60, i + 2, 6, 0));
    }
    flush.extend([d(32, 7, 8, 0x528), d(36, 7, 6, 0), 0x4e80_0020]);
    assert_eq!(
        [
            set_matrix.len(),
            set_vector.len(),
            get_vector.len(),
            flush.len()
        ],
        [25, 19, 16, 17]
    );

    let fixture = DiscFixture::new();
    for (setter, input_mode, alias, watched) in [
        (SET, 0, false, false),
        (SET, 1, false, false),
        (SET_VECTOR, 0x8000_0000, false, false), // negative zero is perspective
        (SET_VECTOR, 0x7fc1_2345, false, true),  // unordered comparison is orthographic
        (SET_VECTOR, 0x3f80_0000, true, false),
    ] {
        let mut ppc = fixture.boot("gx-projection-ppc");
        let mut native = fixture.boot("gx-projection-native");
        let operation = if setter == SET {
            ProjectionState::SetMatrix
        } else {
            ProjectionState::SetVector
        };
        native.register_gx_projection_state(setter, operation);
        native.register_gx_projection_state(GET_VECTOR, ProjectionState::GetVector);
        native.register_gx_matrix_upload(FLUSH, MatrixUpload::Projection);
        native.set_native_accounted(true, 8);
        if watched {
            native.blocks.add_stops(&[FLUSH + 4]);
            native.gx_trace_sites = vec![FLUSH + 4];
        }
        let matrix = [
            1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ]
        .map(f32::to_bits);
        let vector = [
            input_mode,
            0x8000_0000,
            1,
            0x7fc0_0123,
            0x4080_0000,
            0xc0a0_0000,
            0x40c0_0000,
        ];
        let mode = if setter == SET {
            input_mode
        } else {
            u32::from(f32::from_bits(input_mode) != 0.0)
        };
        let marker = if mode == 0 { 0 } else { 0x4020_0000 }; // live 2.5 marker
        let staged = if setter == SET {
            let column = if mode == 1 { 3 } else { 2 };
            [
                mode,
                matrix[0],
                matrix[column],
                matrix[5],
                matrix[column + 4],
                matrix[10],
                matrix[11],
            ]
        } else {
            [
                mode, vector[1], vector[2], vector[3], vector[4], vector[5], vector[6],
            ]
        };
        let mut returned = staged;
        returned[0] = marker;
        if alias {
            returned[1] = marker;
        } // mode is written before the guest loads coefficient 0
        let after_get = if alias {
            std::array::from_fn(|i| if i == 0 { mode } else { returned[i - 1] })
        } else {
            staged
        };
        let readback = if alias {
            (PROJECTION + 4) | 0x4000_0000
        } else {
            READBACK
        };
        let mut expected_fifo = vec![0; 7];
        expected_fifo.push(0x10);
        expected_fifo.extend(0x0006_1020u32.to_be_bytes());
        for &word in after_get[1..].iter().chain(after_get[..1].iter()) {
            expected_fifo.extend(word.to_be_bytes());
        }
        let padding = 64 - expected_fifo.len();
        expected_fifo.resize(64, 0);
        let mut oracle = gx::thread::GpuPort::default();
        let before = gpu_state(&mut ppc.hw.borrow_mut().gpu);
        let mut restore = Snap::loader(before.clone());
        oracle.snap(&mut restore);
        restore.finish().unwrap();
        oracle.feed(&expected_fifo, &ppc.mem, &mut Vec::new());
        let expected_gpu = gpu_state(&mut oracle);

        for system in [&mut ppc, &mut native] {
            for (entry, code) in [
                (SET, &set_matrix),
                (SET_VECTOR, &set_vector),
                (GET_VECTOR, &get_vector),
                (FLUSH, &flush),
            ] {
                for (i, word) in code.iter().copied().enumerate() {
                    system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
                }
            }
            for (base, data) in [(MATRIX, &matrix[..]), (VECTOR, &vector)] {
                for (i, word) in data.iter().copied().enumerate() {
                    system.mem.write_u32(base + 4 * i as u32, word).unwrap();
                }
            }
            for (addr, value) in [
                (STATE_SLOT, GX_STATE | 0x4000_0000),
                (R2 - 0x4dd8, 0),
                (R2 - 0x4dd4, 0x4020_0000),
                (DIRTY, INITIAL_DIRTY),
                (DIRTY - 4, GUARD),
                (DIRTY + 4, GUARD),
                (PROJECTION - 4, GUARD),
                (PROJECTION + 28, GUARD),
                (READBACK - 4, GUARD),
                (READBACK + 28, GUARD),
            ] {
                system.mem.write_u32(addr, value).unwrap();
            }
            system.mem.ram_mut(RAM, 96).unwrap().fill(0xa5);
            system.mem.write_u16(0xcc00_0002, 0x10).unwrap();
            system.mem.write_u32(0xcc00_300c, RING).unwrap();
            system.mem.write_u32(0xcc00_3010, RING + 96).unwrap();
            system.mem.write_u32(PI_WP, RING).unwrap();
            for _ in 0..7 {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = R2;
            system.cpu.msr |= guest_cpu::MSR_FP;
            let call = |system: &mut System, pc, arg, mode| {
                system.cpu.gpr[3..5].copy_from_slice(&[arg, mode]);
                system.cpu.pc = pc;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
            };
            call(
                system,
                setter,
                if setter == SET { MATRIX } else { VECTOR },
                input_mode,
            );
            assert_eq!(read_words(system, PROJECTION), staged);
            assert_eq!(system.mem.read_u32(DIRTY), Ok(INITIAL_DIRTY | 0x0800_0000));
            assert_eq!(system.mem.read_u32(PROJECTION - 4), Ok(GUARD));
            assert_eq!(system.mem.read_u32(PROJECTION + 28), Ok(GUARD));
            call(system, GET_VECTOR, readback, 0);
            assert_eq!(read_words(system, readback), returned);
            assert_eq!(read_words(system, PROJECTION), after_get);
            assert_eq!(system.mem.read_u32(READBACK - 4), Ok(GUARD));
            assert_eq!(system.mem.read_u32(READBACK + 28), Ok(GUARD));
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), before);
            call(system, FLUSH, 0, 0);
            assert_eq!(system.mem.read_u32(PI_WP), Ok(RING + 32));
            assert_eq!(system.mem.ram(RAM, 32), Some(&expected_fifo[..32]));
            assert_eq!(system.mem.ram(RAM + 32, 32), Some([0xa5; 32].as_slice()));
            for _ in 0..padding {
                system.mem.write_u8(FIFO, 0).unwrap();
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.mem.ram(RAM, 64), Some(expected_fifo.as_slice()));
            assert_eq!(system.mem.ram(RAM + 64, 32), Some([0xa5; 32].as_slice()));
            assert_eq!(gpu_state(&mut system.hw.borrow_mut().gpu), expected_gpu);
            assert_eq!(system.mem.read_u32(DIRTY), Ok(INITIAL_DIRTY | 0x0800_0000));
            for address in [DIRTY - 4, DIRTY + 4, PROJECTION - 4] {
                assert_eq!(system.mem.read_u32(address), Ok(GUARD));
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(
            native.native_report(),
            (3 - u64::from(alias) - u64::from(watched), 0)
        );
    }
}

#[test]
fn accounted_axis_rotation_matches_paired_guest_stores_for_each_axis() {
    const CALL: u32 = ACTOR + 0x200;
    const CONSTANTS: u32 = LIBC_TEST_RAM;
    const DEST: u32 = (LIBC_TEST_RAM + 0x80) | 0x4000_0000;
    let mut code = vec![
        0xc062_b0b0, // lfs f3,-0x4f50(r2), one
        0xc082_b0b4, // lfs f4,-0x4f4c(r2), zero
        0x6080_0020, // ori r0,r4,0x20
        0x10a0_0850, // ps_neg f5,f1
        0x2c00_0078,
        0, // cmpwi r0,'x'; beq
        0x2c00_0079,
        0, // cmpwi r0,'y'; beq
        0x2c00_007a,
        0,           // cmpwi r0,'z'; beq
        0x4e80_0020, // blr
    ];
    // Encode each pair with the same paired-store ABI as the SDK source.
    for (branch, pairs) in [
        (5, [(3u32, 4), (4, 4), (4, 2), (5, 4), (4, 1), (2, 4)]),
        (7, [(2, 4), (1, 4), (4, 3), (4, 4), (5, 4), (2, 4)]),
        (9, [(2, 5), (4, 4), (1, 2), (4, 4), (4, 4), (3, 4)]),
    ] {
        code[branch] = 0x4182_0000 | (4 * (code.len() - branch) as u32);
        let mut merged = Vec::new();
        for (i, (left, right)) in pairs.into_iter().enumerate() {
            let fpr = if left == right {
                left
            } else if let Some(&(_, _, fpr)) =
                merged.iter().find(|&&(l, r, _)| (l, r) == (left, right))
            {
                fpr
            } else {
                let fpr = 6 + merged.len() as u32;
                code.push(0x1000_0420 | (fpr << 21) | (left << 16) | (right << 11));
                merged.push((left, right, fpr));
                fpr
            };
            code.push(0xf003_0000 | (fpr << 21) | (8 * i as u32));
        }
        code.push(0x4e80_0020);
    }
    assert_eq!(code.len(), 44);
    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("axis-rotation-ppc");
    let mut native = fixture.boot("axis-rotation-native");
    native.register_ram_rotation_trig(CALL);
    native.set_native_accounted(true, 6);
    for (axis, sine, gqr, one, pin) in [
        (
            b'X' as u32,
            -0.0,
            0,
            1.0f32,
            Some([1., 0., 0., 0., 0., 0.75, 0., 0., 0., -0., 0.75, 0.]),
        ),
        (
            b'y' as u32,
            0.5,
            0,
            1.0,
            Some([0.75, 0., 0.5, 0., 0., 1., 0., 0., -0.5, 0., 0.75, 0.]),
        ),
        (
            b'Z' as u32,
            0.5,
            0,
            1.0,
            Some([0.75, -0.5, 0., 0., 0.5, 0.75, 0., 0., 0., 0., 1., 0.]),
        ),
        (0x178, 0.5, 0, 1.0, Some([f32::from_bits(0x5a5a_5a5a); 12])),
        (b'x' as u32, 0.5, 4, 1.0, None),
        (b'y' as u32, 0.5, 0, 2.0, None),
        (b'z' as u32, 0.5 + f64::EPSILON, 0, 1.0, None),
    ] {
        for system in [&mut ppc, &mut native] {
            for (i, word) in code.iter().copied().enumerate() {
                system.mem.write_u32(CALL + 4 * i as u32, word).unwrap();
            }
            system.mem.write_u32(CONSTANTS, one.to_bits()).unwrap();
            system.mem.write_u32(CONSTANTS + 4, 0).unwrap();
            system.mem.ram_mut(DEST - 4, 56).unwrap().fill(0x5a);
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[2] = CONSTANTS + 0x4f50;
            system.cpu.gpr[3..5].copy_from_slice(&[DEST, axis]);
            system.cpu.fpr[1] = [sine, 9.0];
            system.cpu.fpr[2] = [0.75, 8.0];
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.spr[guest_cpu::SPR_GQR0] = gqr;
            system.cpu.pc = CALL;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(DEST - 4), Ok(0x5a5a_5a5a));
            assert_eq!(system.mem.read_u32(DEST + 48), Ok(0x5a5a_5a5a));
            if let Some(pin) = pin {
                let words =
                    std::array::from_fn(|i| system.mem.read_u32(DEST + 4 * i as u32).unwrap());
                assert_eq!(words, pin.map(f32::to_bits));
            }
        }
        assert_eq!(native.mem.ram(DEST, 48), ppc.mem.ram(DEST, 48));
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
    }
    assert_eq!(native.native_report(), (4, 0));
    assert_eq!(native.native_inconclusive(), 3);
}

#[test]
fn accounted_projection_builders_match_guest_rows_and_leave_degenerate_calls_in_ppc() {
    use ram_affine::RamProjection::{Frustum, Ortho};

    // Independently encode the scalar SDK arithmetic and its sixteen stores.
    let fp = |xo: u32, fd: u32, fa: u32, fb: u32, fc: u32| {
        0xec00_0000u32 | fd << 21 | fa << 16 | fb << 11 | fc << 6 | xo << 1
    };
    let mul = |fd, fa, fc| fp(25, fd, fa, 0, fc);
    let neg = |fd: u32, fb: u32| 0xfc00_0050u32 | fd << 21 | fb << 11;
    let build = |ortho| {
        let mut body = vec![
            0xc0e2_b0d0,         // lfs f7,-0x4f30(r2), 1
            0xc102_b0d4,         // lfs f8,-0x4f2c(r2), 2
            0xc122_b0d8,         // lfs f9,-0x4f28(r2), 0
            0xc142_b0dc,         // lfs f10,-0x4f24(r2), -1
            fp(20, 11, 4, 3, 0), // right - left
            fp(20, 12, 1, 2, 0), // top - bottom
            fp(20, 13, 6, 5, 0), // far - near
            fp(18, 11, 7, 11, 0),
            fp(18, 12, 7, 12, 0),
            fp(18, 13, 7, 13, 0),
            fp(21, 14, 4, 3, 0), // right + left
            fp(21, 15, 1, 2, 0), // top + bottom
        ];
        let rows: [u32; 16] = if ortho {
            body.extend([
                neg(14, 14),
                neg(15, 15),
                neg(16, 6),
                mul(17, 8, 11),
                mul(18, 11, 14),
                mul(19, 8, 12),
                mul(20, 12, 15),
                mul(21, 10, 13),
                mul(22, 16, 13),
            ]);
            [17, 9, 9, 18, 9, 19, 9, 20, 9, 9, 21, 22, 9, 9, 9, 7]
        } else {
            body.extend([
                mul(16, 8, 5),
                mul(17, 16, 11),
                mul(18, 11, 14),
                mul(19, 16, 12),
                mul(20, 12, 15),
                neg(21, 5),
                mul(21, 21, 13),
                mul(22, 6, 5),
                neg(22, 22),
                mul(22, 13, 22),
            ]);
            [17, 9, 18, 9, 9, 19, 20, 9, 9, 9, 21, 22, 9, 9, 10, 9]
        };
        body.extend(rows.into_iter().enumerate().map(|(i, f)| {
            0xd003_0000u32 | f << 21 | (4 * i as u32) // stfs f,offset(r3)
        }));
        body.push(0x4e80_0020); // blr
        body
    };

    const CALL: u32 = ACTOR + 0x200;
    const CONSTANTS: u32 = LIBC_TEST_RAM;
    const DEST: u32 = (LIBC_TEST_RAM + 0x80) | 0x4000_0000;
    let fixture = DiscFixture::new();
    for (op, expected) in [
        (
            Frustum,
            [
                0.5f32, 0.0, 0.25, 0.0, 0.0, 0.5, 0.5, 0.0, 0.0, 0.0, -0.125, -2.25, 0.0, 0.0,
                -1.0, 0.0,
            ],
        ),
        (
            Ortho,
            [
                0.25, 0.0, 0.0, -0.25, 0.0, 0.25, 0.0, -0.5, 0.0, 0.0, -0.0625, -1.125, 0.0, 0.0,
                0.0, 1.0,
            ],
        ),
    ] {
        let program = build(op == Ortho);
        assert_eq!(program.len(), if op == Ortho { 38 } else { 39 });
        let mut ppc = fixture.boot("projection-ppc");
        let mut native = fixture.boot("projection-native");
        native.register_ram_projection(CALL, op);
        native.set_native_accounted(true, 5);
        for (top, bottom, right, one, pin) in [
            (6.0f32, -2.0, 5.0, 1.0f32, true),
            (6.21, -4.13, 9.74, 1.0, false),
            (6.0, 6.0, 5.0, 1.0, false),
            (6.0, -2.0, 5.0, 0.5, false),
        ] {
            for system in [&mut ppc, &mut native] {
                for (i, word) in program.iter().copied().enumerate() {
                    system.mem.write_u32(CALL + 4 * i as u32, word).unwrap();
                }
                for (i, word) in [one, 2.0, 0.0, -1.0]
                    .map(f32::to_bits)
                    .into_iter()
                    .enumerate()
                {
                    system
                        .mem
                        .write_u32(CONSTANTS + 4 * i as u32, word)
                        .unwrap();
                }
                system.mem.ram_mut(DEST - 4, 72).unwrap().fill(0x5a);
                system.cpu.gpr[1] = STATE + 0x100;
                system.cpu.gpr[2] = CONSTANTS + 0x4f30;
                system.cpu.gpr[3] = DEST;
                for (i, value) in [top, bottom, -3.0, right, 2.0, 18.0]
                    .into_iter()
                    .enumerate()
                {
                    system.cpu.fpr[1 + i] = [f64::from(value), f64::from(value) + 1.0];
                }
                system.cpu.spr[guest_cpu::SPR_GQR0] = (4 << 16) | 5;
                system.cpu.msr |= guest_cpu::MSR_FP;
                system.cpu.pc = CALL;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(DEST - 4), Ok(0x5a5a_5a5a));
                assert_eq!(system.mem.read_u32(DEST + 64), Ok(0x5a5a_5a5a));
                if pin {
                    let actual =
                        std::array::from_fn(|i| system.mem.read_u32(DEST + 4 * i as u32).unwrap());
                    assert_eq!(actual, expected.map(f32::to_bits));
                }
            }
            assert_eq!(native.mem.ram(DEST, 64), ppc.mem.ram(DEST, 64));
            assert_eq!(native.steps, ppc.steps);
            let snapshot = |cpu: &mut Cpu| {
                let mut snap = Snap::saver();
                cpu.snap(&mut snap);
                snap.into_bytes()
            };
            assert_eq!(snapshot(&mut native.cpu), snapshot(&mut ppc.cpu));
        }
        assert_eq!(native.native_report(), (2, 0));
        assert_eq!(native.native_inconclusive(), 2);
    }
}

#[test]
fn accounted_light_projection_leaves_match_three_rows_at_the_ram_boundary() {
    use ram_affine::RamProjection::{LightFrustum, LightOrtho};

    const FRUSTUM: u32 = 0x801c_0f20;
    const ORTHO: u32 = 0x801c_10d0;
    const CONSTANTS: u32 = LIBC_TEST_RAM;
    const EDGE: u32 = 0xc17f_ffd0;
    const MIRROR: u32 = (LIBC_TEST_RAM + 0x80) | 0x4000_0000;
    let fp = |xo: u32, fd: u32, fa: u32, fb: u32, fc: u32| {
        0xec00_0000u32 | fd << 21 | fa << 16 | fb << 11 | fc << 6 | xo << 1
    };
    let mul = |fd, fa, fc| fp(25, fd, fa, 0, fc);
    let neg = |fd: u32, fb: u32| 0xfc00_0050 | fd << 21 | fb << 11;
    let fixture = DiscFixture::new();
    for (entry, operation, expected) in [
        (
            FRUSTUM,
            LightFrustum,
            [
                0.75f32, 0.0, 0.125, 0.0, 0.0, 0.375, 0.875, 0.0, 0.0, 0.0, -1.0, 0.0,
            ],
        ),
        (
            ORTHO,
            LightOrtho,
            [
                0.375, 0.0, 0.0, -0.125, 0.0, 0.1875, 0.0, -0.875, 0.0, 0.0, 0.0, 1.0,
            ],
        ),
    ] {
        let ortho = entry == ORTHO;
        let mut ppc = fixture.boot("light-projection-ppc");
        let mut native = fixture.boot("light-projection-native");
        native.register_ram_projection(entry, operation);
        native.set_native_accounted(true, 8);
        for (dest, fused, degenerate) in [
            (EDGE, true, false),
            (MIRROR, true, false),
            (MIRROR, false, false),
            (MIRROR, true, true),
        ] {
            let mut body = vec![
                0xc142_b0b0,         // lfs f10,-0x4f50(r2), 1
                0xc162_b0b4,         // lfs f11,-0x4f4c(r2), 0
                0xc182_b0c0,         // lfs f12,-0x4f40(r2), 2
                fp(20, 14, 4, 3, 0), // right - left
                fp(20, 15, 1, 2, 0), // top - bottom
                fp(18, 14, 10, 14, 0),
                fp(18, 15, 10, 15, 0),
                fp(21, 16, 4, 3, 0), // right + left
                fp(21, 17, 1, 2, 0), // top + bottom
            ];
            let (offset_s, offset_t, scale_s, scale_t, rows) = if ortho {
                body.extend([
                    neg(16, 16),
                    neg(17, 17),
                    mul(18, 14, 16),
                    mul(19, 15, 17),
                    mul(20, 12, 14),
                    mul(21, 12, 15),
                    mul(20, 20, 5),
                    mul(21, 21, 6),
                ]);
                (7, 8, 5, 6, [20, 11, 11, 22, 11, 21, 11, 23, 11, 11, 11, 10])
            } else {
                body.extend([
                    0xc1a2_b0c4, // lfs f13,-0x4f3c(r2), -1
                    mul(18, 14, 16),
                    mul(19, 15, 17),
                    mul(24, 12, 5),
                    mul(20, 24, 14),
                    mul(21, 24, 15),
                    mul(20, 6, 20),
                    mul(21, 7, 21),
                ]);
                (8, 9, 6, 7, [20, 11, 22, 11, 11, 21, 23, 11, 11, 11, 13, 11])
            };
            for (result, product, scale, offset) in
                [(22, 18, scale_s, offset_s), (23, 19, scale_t, offset_t)]
            {
                if fused {
                    body.push(fp(
                        if ortho { 29 } else { 28 },
                        result,
                        scale,
                        offset,
                        product,
                    ));
                } else {
                    body.push(mul(result, scale, product));
                    body.push(fp(if ortho { 21 } else { 20 }, result, result, offset, 0));
                }
            }
            body.extend(rows.into_iter().enumerate().map(|(i, f)| {
                0xd003_0000 | f << 21 | (4 * i as u32) // stfs f,offset(r3)
            }));
            body.resize(if ortho { 33 } else { 40 }, 0x6000_0000);
            body.push(0x4e80_0020); // blr

            let mut args = if ortho {
                [6.0f32, -2.0, -3.0, 5.0, 1.5, 0.75, 0.25, -0.5, f32::NAN]
            } else {
                [6.0f32, -2.0, -3.0, 5.0, 2.0, 1.5, 0.75, 0.25, -0.5]
            };
            if degenerate {
                args[0] = args[1];
            } else if dest == MIRROR {
                args[0] = 6.21;
                args[3] = 9.74;
                if ortho {
                    args[7] = 0.4123;
                } else {
                    args[6] = -0.284;
                }
            }
            for system in [&mut ppc, &mut native] {
                for (index, word) in body.iter().copied().enumerate() {
                    system
                        .mem
                        .write_u32(entry + 4 * index as u32, word)
                        .unwrap();
                }
                for (offset, value) in [(0, 1.0f32), (4, 0.0), (16, 2.0), (20, -1.0)] {
                    system
                        .mem
                        .write_u32(CONSTANTS + offset, value.to_bits())
                        .unwrap();
                }
                system.mem.write_u32(dest - 4, 0x1234_5678).unwrap();
                system.mem.ram_mut(dest, 48).unwrap().fill(0xaf);
                if dest == MIRROR {
                    system.mem.write_u32(dest + 48, 0xabcd_ef01).unwrap();
                }
                system.cpu.gpr[1] = STATE + 0x100;
                system.cpu.gpr[2] = CONSTANTS + 0x4f50;
                system.cpu.gpr[3] = dest;
                for (i, value) in args.into_iter().enumerate() {
                    system.cpu.fpr[i + 1] = [f64::from(value), -1.0];
                }
                system.cpu.msr |= guest_cpu::MSR_FP;
                system.cpu.pc = entry;
                system.cpu.lr = PARK;
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
                assert_eq!(system.mem.read_u32(dest - 4), Ok(0x1234_5678));
                if dest == MIRROR {
                    assert_eq!(system.mem.read_u32(dest + 48), Ok(0xabcd_ef01));
                    if !degenerate {
                        let (offset, expected_bits) = match (ortho, fused) {
                            (false, true) => (24, 0x3eb5_6fb3),
                            (false, false) => (24, 0x3eb5_6fb4),
                            (true, true) => (28, 0x3ce2_fbe8),
                            (true, false) => (28, 0x3ce2_fbe0),
                        };
                        assert_eq!(system.mem.read_u32(dest + offset), Ok(expected_bits));
                    }
                } else {
                    assert!(system.mem.ram(dest, 64).is_none());
                    let actual =
                        std::array::from_fn(|i| system.mem.read_u32(dest + 4 * i as u32).unwrap());
                    assert_eq!(actual, expected.map(f32::to_bits));
                }
            }
            assert_eq!(native.mem.ram(dest, 48), ppc.mem.ram(dest, 48));
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        assert_eq!(native.native_report(), (3, 0), "{operation:?}");
        assert_eq!(native.native_inconclusive(), 1, "{operation:?}");
    }
}

#[test]
fn accounted_perspective_keeps_guest_tangent_and_matches_the_post_call_tail() {
    const TAN: u32 = 0x802e_8590;
    const CONSTANTS: u32 = VECTOR_DEST + 0x100;
    const OBSERVED: u32 = VECTOR_DEST + 0x140;
    const DEST: u32 = (VECTOR_DEST + 0x80) | 0x4000_0000;
    const PAD: u32 = VECTOR_CALL + 0x1000;
    let x = |base: u32, d: u32, b: u32| base | (d << 21) | (b << 11);
    let div = |d: u32, a: u32, b: u32| x(0xec00_0024, d, b) | (a << 16);
    let mul = |d: u32, a: u32, c: u32| 0xec00_0032 | (d << 21) | (a << 16) | (c << 6);
    let mut entry = vec![
        0x9421_ffc0, // stwu r1,-64(r1)
        0x7c08_02a6, // mflr r0
        0x9001_0044, // stw r0,68(r1)
        0x93e1_0030, // stw r31,48(r1)
        0xdba1_0008, // stfd f29,8(r1)
        0xdbc1_0010,
        0xdbe1_0018,
        0x7c7f_1b78, // mr r31,r3
        x(0xfc00_0090, 29, 2),
        x(0xfc00_0090, 30, 3),
        x(0xfc00_0090, 31, 4),
        0xc002_b0e0, // lfs f0,-0x4f20(r2)
        0xc0c2_b0e4, // lfs f6,-0x4f1c(r2)
        mul(1, 1, 0),
        mul(1, 1, 6),
    ];
    let mut tail = vec![
        0xc002_b0d0,                        // one
        0xc0a2_b0d8,                        // zero
        0xc0c2_b0dc,                        // negative one
        x(0xfc00_0018, 1, 1),               // frsp f1,f1
        x(0xec00_0028, 7, 30) | (31 << 16), // far - near
        div(8, 0, 7),
        div(9, 0, 1),
        div(1, 9, 29),
        x(0xfc00_0050, 7, 30), // -near
        mul(10, 7, 8),
        mul(7, 7, 31),
        mul(11, 7, 8),
    ];
    for (offset, register) in [
        (56, 6),
        (4, 5),
        (8, 5),
        (12, 5),
        (16, 5),
        (24, 5),
        (28, 5),
        (32, 5),
        (36, 5),
        (48, 5),
        (52, 5),
        (60, 5),
        (20, 9),
        (0, 1),
        (40, 10),
        (44, 11),
    ] {
        tail.push(0xd01f_0000 | (register << 21) | offset);
    }
    tail.extend([
        0xcba1_0008,
        0xcbc1_0010,
        0xcbe1_0018, // restore nonvolatile FPRs
        0x83e1_0030,
        0x8001_0044,
        0x7c08_03a6,
        0x3821_0040,
        0x4e80_0020,
    ]);
    entry.resize(59 - tail.len() - 1, 0x6000_0000);
    let branch_pc = VECTOR_CALL + 4 * entry.len() as u32;
    entry.push(0x4800_0001 | (TAN.wrapping_sub(branch_pc) & 0x03ff_fffc));
    let resume = branch_pc + 4;
    let tangent = [
        0x3c60_0000 | (OBSERVED >> 16),    // lis r3,OBSERVED@h
        0x6063_0000 | (OBSERVED & 0xffff), // ori r3,r3,OBSERVED@l
        0xd023_0000,                       // record the actual guest argument
        0x7c8c_42e6,                       // mftb r4
        0x9083_0004,                       // record timing outside the matrix
        0xec21_082a,                       // authored tangent stand-in doubles f1
        0x4e80_0020,
    ];
    let mut code = entry;
    code.extend_from_slice(&tail);
    let mut changed = code.clone();
    changed[((resume - VECTOR_CALL) / 4) as usize + 7] = div(1, 9, 30);
    let fixture = DiscFixture::new();
    for (body, watch, poll, fast) in [
        (&code, false, false, true),
        (&changed, false, false, false),
        (&code, true, false, false),
        (&code, false, true, false),
    ] {
        let mut ppc = fixture.boot("perspective-ppc");
        let mut native = fixture.boot("perspective-accounted");
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, body, [DEST, 0, 0], 0);
            system.cpu.gpr[2] = CONSTANTS + 0x4f30;
            for (i, value) in [1.0f32, 2.0, 0.0, -1.0, 0.5, std::f32::consts::PI / 180.0]
                .into_iter()
                .enumerate()
            {
                system
                    .mem
                    .write_u32(CONSTANTS + 4 * i as u32, value.to_bits())
                    .unwrap();
            }
            for (i, value) in tangent.into_iter().enumerate() {
                system.mem.write_u32(TAN + 4 * i as u32, value).unwrap();
            }
            system.mem.ram_mut(DEST - 4, 72).unwrap().fill(0x5a);
            for (reg, value) in [90.0, 1.5, 2.0, 10.0].into_iter().enumerate() {
                system.cpu.fpr[reg + 1] = [value, -99.0];
            }
            if poll {
                let padding = SLICE as u32 - (body.len() + tangent.len()) as u32;
                for i in 0..padding - 1 {
                    system.mem.write_u32(PAD + 4 * i, 0x6000_0000).unwrap();
                }
                let branch = PAD + 4 * (padding - 1);
                let opcode = 0x4800_0000 | (VECTOR_CALL.wrapping_sub(branch) & 0x03ff_fffc);
                system.mem.write_u32(branch, opcode).unwrap();
                system.cpu.pc = PAD;
            }
        }
        native.register_ram_perspective(VECTOR_CALL);
        native.set_native_accounted(true, 5);
        native.set_sdk_accounted_budget([VECTOR_CALL].into_iter(), 1);
        if watch {
            native.gx_trace_sites = vec![resume + 8];
            native.blocks.add_stops(&native.gx_trace_sites);
        }
        for system in [&mut ppc, &mut native] {
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.tb_reads, 1);
            assert_eq!(
                system.mem.read_u32(OBSERVED),
                Ok(std::f32::consts::FRAC_PI_4.to_bits())
            );
            assert_eq!(system.mem.read_u32(DEST + 40), Ok((-0.25f32).to_bits()));
            assert_eq!(system.mem.read_u32(DEST + 44), Ok((-2.5f32).to_bits()));
            assert_eq!(system.mem.read_u32(DEST + 56), Ok((-1.0f32).to_bits()));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(DEST - 4, 72), ppc.mem.ram(DEST - 4, 72));
        assert_eq!(native.mem.ram(OBSERVED, 8), ppc.mem.ram(OBSERVED, 8));
        assert_eq!(native.native_report(), (u64::from(fast), 0));
        assert_eq!(native.accounted_budget(VECTOR_CALL), u32::from(!fast));
        assert!(native.native_shadow.is_none());
    }
}

#[test]
fn accounted_light_perspective_keeps_guest_tangent_and_writes_only_three_rows() {
    const TAN: u32 = 0x802e_8590;
    const CONSTANTS: u32 = VECTOR_DEST + 0x100;
    const OBSERVED: u32 = VECTOR_DEST + 0x140;
    const DEST: u32 = (VECTOR_DEST + 0x80) | 0x4000_0000;
    const EDGE: u32 = 0xc17f_ffd0;
    const PAD: u32 = VECTOR_CALL + 0x1000;
    let x = |base: u32, d: u32, b: u32| base | (d << 21) | (b << 11);
    let div = |d: u32, a: u32, b: u32| x(0xec00_0024, d, b) | (a << 16);
    let mul = |d: u32, a: u32, c: u32| 0xec00_0032 | (d << 21) | (a << 16) | (c << 6);
    let mut prefix = vec![
        0x9421_ffb0, // stwu r1,-80(r1)
        0x7c08_02a6, // mflr r0
        0x9001_0054, // stw r0,84(r1)
        0x93e1_0038, // stw r31,56(r1)
    ];
    for i in 0..5u32 {
        prefix.push(0xd801_0000 | ((27 + i) << 21) | (8 + 8 * i));
    }
    prefix.push(0x7c7f_1b78); // mr r31,r3
    for i in 0..5u32 {
        prefix.push(x(0xfc00_0090, 27 + i, 2 + i)); // fmr saved,incoming
    }
    prefix.extend([0xc002_b0b8, 0xc0c2_b0c8, mul(1, 1, 0), mul(1, 1, 6)]);
    let mut tail = vec![
        0xc002_b0b0,          // one
        0xc0a2_b0b4,          // zero
        0xc0c2_b0c4,          // negative one
        x(0xfc00_0018, 1, 1), // frsp f1,f1
        div(9, 0, 1),
        div(1, 9, 27),
        mul(1, 1, 28),
        mul(9, 9, 29),
        x(0xfc00_0050, 10, 30),
        x(0xfc00_0050, 11, 31),
    ];
    for (offset, register) in [
        (24, 11),
        (40, 6),
        (4, 5),
        (8, 10),
        (12, 5),
        (16, 5),
        (28, 5),
        (32, 5),
        (36, 5),
        (44, 5),
        (0, 1),
        (20, 9),
    ] {
        tail.push(0xd01f_0000 | (register << 21) | offset);
    }
    for i in 0..5u32 {
        tail.push(0xc801_0000 | ((27 + i) << 21) | (8 + 8 * i));
    }
    tail.extend([
        0x83e1_0038,
        0x8001_0054,
        0x7c08_03a6,
        0x3821_0050,
        0x4e80_0020,
    ]);
    prefix.resize(62 - tail.len() - 1, 0x6000_0000);
    let branch_pc = VECTOR_CALL + 4 * prefix.len() as u32;
    prefix.push(0x4800_0001 | (TAN.wrapping_sub(branch_pc) & 0x03ff_fffc));
    let resume_index = prefix.len();
    let tangent = [
        0x3c60_0000 | (OBSERVED >> 16),
        0x6063_0000 | (OBSERVED & 0xffff),
        0xd023_0000, // record the guest argument
        0x7c8c_42e6, // mftb r4
        0x9083_0004,
        0xec21_082a, // authored tangent stand-in
        0x4e80_0020,
    ];
    let mut code = prefix;
    code.extend_from_slice(&tail);
    let mut changed = code.clone();
    changed[resume_index + 6] = mul(1, 1, 29);
    let fixture = DiscFixture::new();
    for (body, dest, poll, fast) in [
        (&code, DEST, false, true),
        (&code, EDGE, false, true),
        (&changed, DEST, false, false),
        (&code, DEST, true, false),
    ] {
        let mut ppc = fixture.boot("light-perspective-ppc");
        let mut native = fixture.boot("light-perspective-accounted");
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, body, [dest, 0, 0], 0);
            system.cpu.gpr[2] = CONSTANTS + 0x4f50;
            for (offset, value) in [
                (0, 1.0f32),
                (4, -0.0),
                (8, 0.5),
                (20, -1.0),
                (24, std::f32::consts::PI / 180.0),
            ] {
                system
                    .mem
                    .write_u32(CONSTANTS + offset, value.to_bits())
                    .unwrap();
            }
            for (i, value) in tangent.into_iter().enumerate() {
                system.mem.write_u32(TAN + 4 * i as u32, value).unwrap();
            }
            system.mem.ram_mut(dest, 48).unwrap().fill(0x5a);
            if dest == EDGE {
                assert!(system.mem.ram(dest, 64).is_none());
            } else {
                system.mem.write_u32(dest + 48, 0x5a5a_5a5a).unwrap();
            }
            for (reg, value) in [90.0f32, 2.0, 1.5, -0.75, 0.125, -0.4]
                .into_iter()
                .enumerate()
            {
                system.cpu.fpr[reg + 1] = [f64::from(value), -99.0];
            }
            if poll {
                let padding = SLICE as u32 - (body.len() + tangent.len()) as u32;
                for i in 0..padding - 1 {
                    system.mem.write_u32(PAD + 4 * i, 0x6000_0000).unwrap();
                }
                let branch = PAD + 4 * (padding - 1);
                let opcode = 0x4800_0000 | (VECTOR_CALL.wrapping_sub(branch) & 0x03ff_fffc);
                system.mem.write_u32(branch, opcode).unwrap();
                system.cpu.pc = PAD;
            }
        }
        native.register_ram_light_perspective(VECTOR_CALL);
        native.set_native_accounted(true, 5);
        native.set_sdk_accounted_budget([VECTOR_CALL].into_iter(), 1);
        for system in [&mut ppc, &mut native] {
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.tb_reads, 1);
            assert_eq!(
                system.mem.read_u32(OBSERVED),
                Ok(std::f32::consts::FRAC_PI_4.to_bits())
            );
            assert_eq!(system.mem.read_u32(dest + 4), Ok((-0.0f32).to_bits()));
            assert_eq!(system.mem.read_u32(dest + 8), Ok((-0.125f32).to_bits()));
            assert_eq!(system.mem.read_u32(dest + 24), Ok(0.4f32.to_bits()));
            assert_eq!(system.mem.read_u32(dest + 40), Ok((-1.0f32).to_bits()));
            if dest != EDGE {
                assert_eq!(system.mem.read_u32(dest + 48), Ok(0x5a5a_5a5a));
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(dest, 48), ppc.mem.ram(dest, 48));
        assert_eq!(native.mem.ram(OBSERVED, 8), ppc.mem.ram(OBSERVED, 8));
        assert_eq!(native.native_report(), (u64::from(fast), 0));
        assert_eq!(native.accounted_budget(VECTOR_CALL), u32::from(!fast));
        assert!(native.native_shadow.is_none());
    }
}

#[test]
fn accounted_matrix_copy_and_identity_match_guest_registers_and_ram() {
    use crate::ram_affine::RamMatrix::{Copy, Identity};

    const SOURCE: u32 = VECTOR_LEFT;
    const DEST: u32 = VECTOR_DEST + 0x80;
    const CONSTANTS: u32 = VECTOR_DEST + 0x100;
    let copy = [
        0xe003_0000, // psq_l f0,0(r3),0,0
        0xf004_0000, // psq_st f0,0(r4),0,0
        0xe023_0008,
        0xf024_0008,
        0xe043_0010,
        0xf044_0010,
        0xe063_0018,
        0xf064_0018,
        0xe083_0020,
        0xf084_0020,
        0xe0a3_0028,
        0xf0a4_0028,
        0x4e80_0020,
    ];
    let identity = [
        0xc002_b0b4, // lfs f0, zero
        0xc022_b0b0, // lfs f1, one
        0xf003_0008, // psq_st f0,8(r3)
        0x1040_0c60, // ps_merge01 f2,f0,f1
        0xf003_0018,
        0x1061_04a0, // ps_merge10 f3,f1,f0
        0xf003_0020,
        0xf043_0010,
        0xf063_0000,
        0xf063_0028,
        0x4e80_0020,
    ];
    let mut reordered = identity;
    reordered.swap(8, 9);
    let input = [
        0x3f80_0000,
        0x8000_0000,
        0x7f80_4321,
        0x7fc0_1234,
        1,
        0x807f_ffff,
        0xff80_0000,
        0x7f80_0000,
        0x0080_0000,
        0x7f7f_ffff,
        7,
        0,
    ];
    let fixture = DiscFixture::new();
    for (operation, program, args, gqr, native_without_shadow) in [
        (Identity, identity.as_slice(), [DEST, 0, 0], 0, Some(true)),
        (Identity, reordered.as_slice(), [DEST, 0, 0], 0, Some(false)),
        (Copy, copy.as_slice(), [SOURCE, DEST, 0], 0, Some(true)),
        (
            Copy,
            copy.as_slice(),
            [SOURCE, SOURCE | 0x4000_0000, 0],
            0,
            Some(true),
        ),
        (
            Copy,
            copy.as_slice(),
            [SOURCE, (SOURCE + 8) | 0x4000_0000, 0],
            0,
            Some(true),
        ),
        (
            Copy,
            copy.as_slice(),
            [SOURCE, (SOURCE + 4) | 0x4000_0000, 0],
            0,
            Some(true),
        ),
        (
            Copy,
            copy.as_slice(),
            [SOURCE, (SOURCE - 4) | 0x4000_0000, 0],
            0,
            Some(true),
        ),
        (Copy, copy.as_slice(), [SOURCE, DEST, 0], 0x0004_0004, None),
    ] {
        let mut ppc = fixture.boot("matrix-pairs-ppc");
        let mut native = fixture.boot("matrix-pairs-native");
        native.register_ram_matrix(VECTOR_CALL, operation);
        native.set_native_accounted(true, 5);
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, program, args, gqr);
            system.cpu.gpr[2] = CONSTANTS + 0x4f50;
            system.mem.write_u32(CONSTANTS, 1.0f32.to_bits()).unwrap();
            system.mem.write_u32(CONSTANTS + 4, 0).unwrap();
            system.mem.ram_mut(DEST - 4, 56).unwrap().fill(0x5a);
            for (i, value) in input.into_iter().enumerate() {
                system.mem.write_u32(SOURCE + i as u32 * 4, value).unwrap();
            }
            if native_without_shadow == Some(true) {
                let target = if operation == Copy { args[1] } else { args[0] };
                let bytes = system.mem.ram(target, 48).unwrap().to_vec();
                let mut before = system.cpu.clone();
                let end = system.cpu.cycles + program.len() as u64;
                assert!(matches!(
                    operation.run_leaf(VECTOR_CALL, &mut system.cpu, &mut system.mem, end),
                    AccountedLeaf::Poll
                ));
                assert!(same_cpu_state(&mut system.cpu, &mut before));
                assert_eq!(system.mem.ram(target, 48), Some(bytes.as_slice()));
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(DEST - 4), Ok(0x5a5a_5a5a));
            assert_eq!(system.mem.read_u32(DEST + 48), Ok(0x5a5a_5a5a));
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(SOURCE, 56), ppc.mem.ram(SOURCE, 56));
        assert_eq!(native.mem.ram(DEST, 48), ppc.mem.ram(DEST, 48));
        if operation == Copy && gqr == 0 {
            let target = args[1] & !0x4000_0000;
            let expected = match target {
                address if address == SOURCE + 8 => std::array::from_fn(|i| input[i % 2]),
                address if address == SOURCE + 4 => {
                    [0, 1, 1, 3, 3, 5, 5, 7, 7, 9, 9, 11].map(|i| input[i])
                }
                _ => input,
            };
            let result = std::array::from_fn(|i| ppc.mem.read_u32(target + 4 * i as u32).unwrap());
            assert_eq!(result, expected);
            assert_eq!(native.mem.ram(target, 48), ppc.mem.ram(target, 48));
        }
        assert_eq!(
            native.native_report(),
            (u64::from(native_without_shadow.is_some()), 0)
        );
        if let Some(without_shadow) = native_without_shadow {
            assert_eq!(native.native_shadow.is_none(), without_shadow);
        }
    }
}

#[test]
fn accounted_matrix_translation_and_scale_match_scalar_store_bits() {
    use crate::ram_affine::RamMatrix::{Scale, Translation};

    const DEST: u32 = VECTOR_DEST + 0x80;
    const CONSTANTS: u32 = VECTOR_DEST + 0x100;
    let translation = [
        0xc082_b0b4, // lfs f4,zero(r2)
        0xc0a2_b0b0, // lfs f5,one(r2)
        0xd023_000c, // stfs f1,12(r3)
        0xd043_001c, // stfs f2,28(r3)
        0xf083_0004, // psq_st f4,4(r3),0,0
        0xf083_0020,
        0xd083_0010,
        0xd0a3_0014,
        0xd083_0018,
        0xd0a3_0028,
        0xd063_002c,
        0xd0a3_0000,
        0x4e80_0020,
    ];
    let scale = [
        0xc0c2_b0b4, // lfs f6,zero(r2)
        0xd023_0000, // stfs f1,0(r3)
        0xf0c3_0004, // psq_st f6,4(r3),0,0
        0xf0c3_000c,
        0xd043_0014,
        0xf0c3_0018,
        0xf0c3_0020,
        0xd063_0028,
        0xd0c3_002c,
        0x4e80_0020,
    ];
    let mut reordered = translation;
    reordered.swap(2, 3);
    let fixture = DiscFixture::new();
    for (operation, program, modified, without_shadow) in [
        (Translation, translation.as_slice(), false, true),
        (Translation, translation.as_slice(), true, true),
        (Scale, scale.as_slice(), false, true),
        (Scale, scale.as_slice(), true, true),
        (Translation, reordered.as_slice(), false, false),
    ] {
        let mut ppc = fixture.boot("matrix-constructor-ppc");
        let mut native = fixture.boot("matrix-constructor-native");
        native.register_ram_matrix(VECTOR_CALL, operation);
        native.set_native_accounted(true, 5);

        let (one, zero) = if modified {
            (0x4000_0000, 0x8000_0000)
        } else {
            (0x3f80_0000, 0)
        };
        let y_bits = if modified { 0x7f80_4321 } else { 0xc000_0000 };
        let args = [
            1.0 + 3.0 * 2f64.powi(-25), // stfs truncates this to exactly 1.0
            f64::from_bits(guest_cpu::fp::single_to_double(y_bits)),
            -0.0,
        ];
        let dest = if modified { DEST | 0x4000_0000 } else { DEST };
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, program, [dest, 0, 0], 0);
            system.cpu.gpr[2] = (CONSTANTS + 0x4f50) | 0x4000_0000;
            system.cpu.fpr[1..4].copy_from_slice(&args.map(|value| [value, 42.0]));
            system.mem.write_u32(CONSTANTS, one).unwrap();
            system.mem.write_u32(CONSTANTS + 4, zero).unwrap();
            system.mem.ram_mut(DEST - 4, 56).unwrap().fill(0x5a);
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.mem.read_u32(DEST - 4), Ok(0x5a5a_5a5a));
            assert_eq!(system.mem.read_u32(DEST + 48), Ok(0x5a5a_5a5a));
            let output = std::array::from_fn(|i| system.mem.read_u32(DEST + 4 * i as u32).unwrap());
            let x_bits = 0x3f80_0000;
            let z_bits = 0x8000_0000;
            let expected = if operation == Translation {
                [
                    one, zero, zero, x_bits, zero, one, zero, y_bits, zero, zero, one, z_bits,
                ]
            } else {
                [
                    x_bits, zero, zero, zero, zero, y_bits, zero, zero, zero, zero, z_bits, zero,
                ]
            };
            assert_eq!(output, expected);
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.native_report(), (1, 0));
        assert_eq!(native.native_shadow.is_none(), without_shadow);
    }
}

#[test]
fn accounted_matrix_inverse_matches_both_powerpc_returns() {
    let paired = |xo: u32, d: u32, a: u32, b: u32, c: u32| {
        (4 << 26) | (d << 21) | (a << 16) | (b << 11) | (c << 6) | (xo << 1)
    };
    let qload =
        |f: u32, offset: u32, one: bool| 0xe003_0000 | (f << 21) | (u32::from(one) << 15) | offset;
    let qstore =
        |f: u32, offset: u32, one: bool| 0xf004_0000 | (f << 21) | (u32::from(one) << 15) | offset;
    let merge = |xo, d, a, b| paired(xo, d, a, b, 0);
    let mul = |d, a, c| paired(25, d, a, 0, c);
    let fused = |xo, d, a, c, b| paired(xo, d, a, b, c);
    let program = [
        qload(0, 0, true),
        qload(1, 4, false),
        qload(2, 16, true),
        merge(592, 6, 1, 0),
        qload(3, 20, false),
        qload(4, 32, true),
        merge(592, 7, 3, 2),
        qload(5, 36, false),
        mul(11, 3, 6),
        mul(13, 5, 7),
        merge(592, 8, 5, 4),
        fused(28, 11, 1, 7, 11),
        mul(12, 1, 8),
        fused(28, 13, 3, 8, 13),
        mul(10, 3, 4),
        fused(28, 12, 5, 6, 12),
        mul(9, 0, 5),
        mul(8, 1, 2),
        merge(20, 6, 6, 6),
        fused(28, 10, 2, 5, 10),
        mul(7, 0, 13),
        fused(28, 9, 1, 4, 9),
        fused(29, 7, 2, 12, 7),
        fused(28, 8, 0, 3, 8),
        fused(29, 7, 4, 11, 7),
        merge(32, 0, 7, 6), // ps_cmpo0 cr0,f7,f6
        0x4082_000c,        // bne to reciprocal path
        0x3860_0000,        // li r3,0
        0x4e80_0020,        // blr
        0xec00_3830,        // fres f0,f7
        merge(21, 6, 0, 0),
        mul(5, 0, 0),
        fused(30, 0, 7, 5, 6),
        0xc023_000c, // lfs f1,12(r3)
        paired(12, 13, 13, 0, 0),
        0xc043_001c,
        paired(12, 12, 12, 0, 0),
        0xc063_002c,
        paired(12, 11, 11, 0, 0),
        merge(528, 5, 13, 12),
        paired(12, 10, 10, 0, 0),
        merge(624, 4, 13, 12),
        paired(12, 9, 9, 0, 0),
        qstore(5, 0, false),
        mul(6, 13, 1),
        qstore(4, 16, false),
        paired(12, 8, 8, 0, 0),
        fused(29, 6, 12, 2, 6),
        qstore(10, 32, true),
        fused(31, 6, 11, 3, 6),
        qstore(9, 36, true),
        mul(7, 10, 1),
        merge(528, 5, 11, 6),
        qstore(8, 40, true),
        merge(624, 4, 11, 6),
        qstore(5, 8, false),
        fused(29, 7, 9, 2, 7),
        qstore(4, 24, false),
        fused(31, 7, 8, 3, 7),
        0x3860_0001, // li r3,1
        qstore(7, 44, true),
        0x4e80_0020,
    ];
    assert_eq!(program.len(), 62);
    let mut reordered = program;
    reordered.swap(33, 35);
    const SRC: u32 = VECTOR_LEFT;
    const DST: u32 = VECTOR_DEST + 0x80;
    let diagonal = [
        2.0f32, 0.0, -0.0, 8.0, 0.0, 4.0, 0.0, -4.0, 0.0, 0.0, 8.0, 2.0,
    ];
    let shear = [
        1.3f32, 0.5, -0.75, 3.0, 0.3, -2.2, 0.125, -10.0, 0.2, 0.7, 1.9, 4.0,
    ];
    let near_singular = [
        1.0f32,
        1.0,
        0.0,
        3.0,
        1.0,
        f32::from_bits(0x3f80_0001),
        0.0,
        4.0,
        0.0,
        0.0,
        1.0,
        2.0,
    ];
    let singular = [
        1.0f32, 2.0, 3.0, -0.0, 1.0, 2.0, 3.0, 10.0, 0.0, 0.0, 0.0, 4.0,
    ];
    let fixture = DiscFixture::new();
    for (matrix, target, body, status, fast) in [
        (diagonal, DST, &program, 1, true),
        (shear, SRC | 0x4000_0000, &program, 1, true),
        (shear, (SRC + 4) | 0x4000_0000, &program, 1, true),
        (near_singular, DST, &program, 1, true),
        (singular, DST, &program, 0, true),
        (shear, DST, &reordered, 1, false),
    ] {
        let mut ppc = fixture.boot("matrix-inverse-ppc");
        let mut native = fixture.boot("matrix-inverse-native");
        native.register_ram_matrix_inverse(VECTOR_CALL);
        native.set_native_accounted(true, 5);
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, body, [SRC, target, 0], 0);
            system.mem.ram_mut(SRC, 56).unwrap().fill(0x77);
            system.mem.ram_mut(DST - 4, 56).unwrap().fill(0x5a);
            for (i, word) in matrix.map(f32::to_bits).into_iter().enumerate() {
                system.mem.write_u32(SRC + i as u32 * 4, word).unwrap();
            }
            system.cpu.cr = 0x1234_5678;
            system.cpu.fpscr = 0x000f_1001;
            if fast {
                let mut before = system.cpu.clone();
                let bytes = system.mem.ram(target, 48).unwrap().to_vec();
                let elapsed = if status == 0 { 29 } else { 60 };
                let end = before.cycles + elapsed;
                assert!(matches!(
                    ram_affine::run_inverse(
                        ram_affine::RamInverse::Affine,
                        VECTOR_CALL,
                        &mut system.cpu,
                        &mut system.mem,
                        end
                    ),
                    AccountedLeaf::Poll
                ));
                assert!(same_cpu_state(&mut system.cpu, &mut before));
                assert_eq!(system.mem.ram(target, 48), Some(bytes.as_slice()));
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.gpr[3], status);
            if status == 0 {
                assert_eq!(system.mem.ram(DST, 48), Some([0x5a; 48].as_slice()));
            }
            if matrix == diagonal {
                for (offset, value) in [
                    (0, 0.5f32),
                    (12, -4.0),
                    (20, 0.25),
                    (28, 1.0),
                    (40, 0.125),
                    (44, -0.25),
                ] {
                    assert_eq!(system.mem.read_u32(DST + offset), Ok(value.to_bits()));
                }
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(SRC, 56), ppc.mem.ram(SRC, 56));
        assert_eq!(native.mem.ram(DST - 4, 56), ppc.mem.ram(DST - 4, 56));
        assert_eq!(native.native_report(), (u64::from(fast), 0));
        assert!(native.native_shadow.is_none());
    }
}

#[test]
fn accounted_matrix_inverse_transpose_matches_guest_and_ignores_translation() {
    let paired = |xo: u32, d: u32, a: u32, b: u32, c: u32| {
        (4 << 26) | (d << 21) | (a << 16) | (b << 11) | (c << 6) | (xo << 1)
    };
    let load =
        |f: u32, offset: u32, one: bool| 0xe003_0000 | (f << 21) | (u32::from(one) << 15) | offset;
    let store =
        |f: u32, offset: u32, one: bool| 0xf004_0000 | (f << 21) | (u32::from(one) << 15) | offset;
    let merge = |xo, d, a, b| paired(xo, d, a, b, 0);
    let mul = |d, a, c| paired(25, d, a, 0, c);
    let fused = |xo, d, a, c, b| paired(xo, d, a, b, c);
    let scale = |f| paired(12, f, f, 0, 0);
    let program = [
        load(0, 0, true),
        load(1, 4, false),
        load(2, 16, true),
        merge(592, 6, 1, 0),
        load(3, 20, false),
        load(4, 32, true),
        merge(592, 7, 3, 2),
        load(5, 36, false),
        mul(11, 3, 6),
        merge(592, 8, 5, 4),
        mul(13, 5, 7),
        fused(28, 11, 1, 7, 11),
        mul(12, 1, 8),
        fused(28, 13, 3, 8, 13),
        fused(28, 12, 5, 6, 12),
        mul(10, 3, 4),
        mul(9, 0, 5),
        mul(8, 1, 2),
        fused(28, 10, 2, 5, 10),
        fused(28, 9, 1, 4, 9),
        fused(28, 8, 0, 3, 8),
        mul(7, 0, 13),
        merge(20, 1, 1, 1), // ps_sub f1,f1,f1
        fused(29, 7, 2, 12, 7),
        fused(29, 7, 4, 11, 7),
        merge(32, 0, 7, 1), // ps_cmpo0 cr0,f7,f1
        0x4082_000c,
        0x3860_0000,
        0x4e80_0020,
        0xec00_3830,
        store(1, 12, true),
        merge(21, 6, 0, 0),
        mul(5, 0, 0),
        store(1, 28, true),
        fused(30, 0, 7, 5, 6),
        store(1, 44, true),
        scale(13),
        scale(12),
        scale(11),
        store(13, 0, false),
        store(12, 16, false),
        scale(10),
        scale(9),
        store(11, 32, false),
        store(10, 8, true),
        scale(8),
        0x3860_0001,
        store(9, 24, true),
        store(8, 40, true),
        0x4e80_0020,
    ];
    assert_eq!(program.len(), 50);
    let mut reordered = program;
    reordered.swap(0, 1);
    const SRC: u32 = VECTOR_LEFT;
    const DST: u32 = VECTOR_DEST + 0x80;
    const EDGE: u32 = 0xc17f_ffd4;
    let shear = [
        2.0f32,
        1.0,
        0.0,
        f32::NAN,
        0.0,
        4.0,
        0.0,
        f32::INFINITY,
        0.0,
        0.0,
        8.0,
        -f32::INFINITY,
    ];
    let mut singular = shear;
    singular[5] = 0.0;
    let fixture = DiscFixture::new();
    for (source, target, matrix, body, status, fast) in [
        (SRC, DST, shear, &program, 1, true),
        (SRC, (SRC + 4) | 0x4000_0000, shear, &program, 1, true),
        (EDGE, DST, shear, &program, 1, true),
        (SRC, DST, singular, &program, 0, true),
        (SRC, DST, shear, &reordered, 1, false),
    ] {
        let mut ppc = fixture.boot("inverse-transpose-ppc");
        let mut native = fixture.boot("inverse-transpose-native");
        native.register_ram_matrix_inverse_transpose(VECTOR_CALL);
        native.set_native_accounted(true, 5);
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, body, [source, target, 0], 0);
            system.mem.ram_mut(DST, 48).unwrap().fill(0x5a);
            let input_words = if source == EDGE {
                assert!(system.mem.ram(source, 48).is_none());
                11
            } else {
                12
            };
            for (i, word) in matrix.into_iter().take(input_words).enumerate() {
                system
                    .mem
                    .write_u32(source + 4 * i as u32, word.to_bits())
                    .unwrap();
            }
            system.cpu.cr = 0x1234_5678;
            system.cpu.fpscr = 0x000f_1001;
            system.cpu.fpr[6] = [-42.0, 17.0];
            if fast {
                let mut before = system.cpu.clone();
                let output = system.mem.ram(target, 48).unwrap().to_vec();
                let end = before.cycles + if status == 0 { 29 } else { 48 };
                assert!(matches!(
                    ram_affine::run_inverse(
                        ram_affine::RamInverse::Transpose,
                        VECTOR_CALL,
                        &mut system.cpu,
                        &mut system.mem,
                        end
                    ),
                    AccountedLeaf::Poll
                ));
                assert!(same_cpu_state(&mut system.cpu, &mut before));
                assert_eq!(system.mem.ram(target, 48), Some(output.as_slice()));
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(system.cpu.gpr[3], status);
            if status == 0 {
                assert_eq!(system.mem.ram(target, 48), Some([0x5a; 48].as_slice()));
            } else {
                for (offset, value) in [(0, 0.5f32), (16, -0.125), (20, 0.25), (40, 0.125)] {
                    assert_eq!(system.mem.read_u32(target + offset), Ok(value.to_bits()));
                }
                for offset in [12, 28, 44] {
                    assert_eq!(system.mem.read_u32(target + offset), Ok(0));
                }
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(target, 48), ppc.mem.ram(target, 48));
        assert_eq!(native.native_report(), (u64::from(fast), 0));
        assert!(native.native_shadow.is_none());
    }
}

#[test]
fn accounted_quaternion_matches_powerpc_matrix_and_register_allocation() {
    // Logical scratch slots 0–9, followed by one, two, zero, and scale.
    let assemble = |registers: [u32; 14]| {
        let f = |slot: u32| registers[slot as usize];
        let x = |opcode: u32, xo: u32, d, a, b| {
            (opcode << 26) | (f(d) << 21) | (f(a) << 16) | (f(b) << 11) | (xo << 1)
        };
        let mul =
            |xo: u32, d, a, c| 0x1000_0000 | (f(d) << 21) | (f(a) << 16) | (f(c) << 6) | (xo << 1);
        let fused = |xo, d, a, c, b| mul(xo, d, a, c) | (f(b) << 11);
        let store = |r, offset, scalar: bool| {
            0xf003_0000 | (f(r) << 21) | (u32::from(scalar) << 15) | offset
        };
        [
            0xc002_b0b0 | (f(10) << 21), // lfs one,-0x4f50(r2)
            0xe004_0000 | (f(0) << 21),  // psq_l tmp0,0(r4)
            0xe004_0008 | (f(1) << 21),  // psq_l tmp1,8(r4)
            x(59, 20, 12, 10, 10),       // fsubs zero,one,one
            x(59, 21, 11, 10, 10),
            mul(25, 2, 0, 0),
            x(4, 592, 5, 0, 0),
            fused(29, 4, 1, 1, 2),
            mul(25, 3, 1, 1),
            fused(10, 13, 4, 4, 4),
            mul(13, 7, 5, 1),
            0xec00_0030 | (f(9) << 21) | (f(13) << 11), // fres tmp9,scale
            fused(11, 4, 3, 4, 2),
            fused(30, 13, 13, 9, 11),
            mul(13, 6, 1, 1),
            mul(25, 13, 9, 13),
            fused(10, 2, 2, 2, 2),
            0xec00_0032 | (f(13) << 21) | (f(13) << 16) | (f(11) << 6), // fmuls
            fused(29, 8, 0, 5, 6),
            fused(28, 6, 0, 5, 6),
            store(12, 12, true),
            fused(30, 2, 2, 13, 10),
            fused(30, 4, 4, 13, 10),
            store(12, 44, true),
            mul(25, 8, 8, 13),
            mul(25, 6, 6, 13),
            store(2, 40, true),
            fused(14, 5, 0, 1, 7),
            x(4, 528, 1, 8, 4),
            fused(30, 7, 7, 11, 5),
            x(4, 592, 0, 4, 6),
            store(1, 16, false),
            mul(25, 5, 5, 13),
            mul(25, 7, 7, 13),
            store(0, 0, false),
            store(5, 8, true),
            x(4, 592, 3, 7, 12),
            x(4, 560, 9, 7, 5),
            store(3, 24, false),
            store(9, 32, false),
            0x4e80_0020,
        ]
    };
    let code = assemble(std::array::from_fn(|i| i as u32));
    let permuted = assemble([4, 2, 8, 14, 11, 1, 7, 29, 0, 10, 6, 13, 5, 15]);
    let mut altered = code;
    altered.swap(1, 2);
    const SRC: u32 = VECTOR_LEFT;
    const DST: u32 = VECTOR_DEST + 0x80;
    const ONE: u32 = VECTOR_DEST + 0x100;
    let turn = [0.0f32, 0.0, 1.0, 1.0];
    let varied = [0.37f32, -0.21, 1.8, -0.13];
    let fixture = DiscFixture::new();
    for (body, input, dest, one, fast) in [
        (&code, turn, DST, 1.0f32, true),
        (&permuted, varied, (SRC + 4) | 0x4000_0000, 1.0, true),
        (&permuted, varied, DST, 0.75, true),
        (&altered, varied, DST, 1.0, false),
        (&code, [0.0; 4], DST, 1.0, false),
    ] {
        let mut ppc = fixture.boot("quaternion-ppc");
        let mut native = fixture.boot("quaternion-native");
        native.register_ram_quaternion(VECTOR_CALL);
        native.set_native_accounted(true, 5);
        for system in [&mut ppc, &mut native] {
            start_vector_call(system, body, [dest, SRC, 0], 0);
            system.cpu.gpr[2] = (ONE + 0x4f50) | 0x4000_0000;
            system.mem.write_u32(ONE, one.to_bits()).unwrap();
            system.mem.ram_mut(dest, 48).unwrap().fill(0x5a);
            for (i, value) in input.into_iter().enumerate() {
                system
                    .mem
                    .write_u32(SRC + 4 * i as u32, value.to_bits())
                    .unwrap();
            }
            for (i, slot) in system.cpu.fpr.iter_mut().enumerate() {
                *slot = [17.0 + i as f64, -5.0 - i as f64];
            }
            if fast {
                let mut before = system.cpu.clone();
                let output = system.mem.ram(dest, 48).unwrap().to_vec();
                let end = before.cycles + body.len() as u64;
                assert!(matches!(
                    ram_affine::run_quaternion(VECTOR_CALL, &mut system.cpu, &mut system.mem, end),
                    AccountedLeaf::Poll
                ));
                assert!(same_cpu_state(&mut system.cpu, &mut before));
                assert_eq!(system.mem.ram(dest, 48), Some(output.as_slice()));
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            if input == turn {
                let matrix: [f32; 12] = std::array::from_fn(|i| {
                    f32::from_bits(system.mem.read_u32(dest + i as u32 * 4).unwrap())
                });
                assert_eq!(
                    matrix,
                    [0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
                );
            }
        }
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        assert_eq!(native.mem.ram(dest, 48), ppc.mem.ram(dest, 48));
        assert_eq!(native.native_report(), (u64::from(fast), 0));
        assert!(native.native_shadow.is_none());
    }
}

#[test]
fn accounted_matrix_scale_apply_matches_interpreted_words_and_registers() {
    use crate::ram_affine::RamMatrix;

    const SOURCE: u32 = VECTOR_LEFT;
    const DEST: u32 = VECTOR_DEST + 0x40;
    let mut program = Vec::new();
    for row in 0..3u32 {
        let factor = row + 1;
        // frsp factor,factor; then psq_l, ps_muls0 and psq_st on each pair.
        program.push((63 << 26) | (factor << 21) | (factor << 11) | (12 << 1));
        for offset in [row * 16, row * 16 + 8] {
            program.extend([
                0xe083_0000 | offset,
                0x1084_0018 | (factor << 6),
                0xf084_0000 | offset,
            ]);
        }
    }
    program.push(0x4e80_0020);
    let factors = [1.0 + 3.0 * 2f64.powi(-25), -2.0, 0.5];
    let matrix = [
        1.0f32, -1.0, 0.0, 7.0, 2.0, -0.0, 4.0, 1.0, 8.0, 16.0, -32.0, 4.0,
    ];
    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("matrix-interpreted");
    let mut native = fixture.boot("matrix-accounted");
    native.register_ram_matrix(VECTOR_CALL, RamMatrix::ScaleApply);
    native.set_native_accounted(true, 8);

    for (gqr0, dest) in [
        (0x0303_0202, DEST),
        (0, SOURCE | 0x4000_0000),
        (0x0000_0004, DEST),
        (0x0004_0000, DEST),
        (0, (SOURCE + 4) | 0x4000_0000),
    ] {
        for system in [&mut interpreted, &mut native] {
            start_vector_call(system, &program, [SOURCE, dest, 0], gqr0);
            system.mem.ram_mut(SOURCE, 52).unwrap().fill(0x5a);
            system.mem.ram_mut(DEST, 48).unwrap().fill(0x5a);
            for (i, value) in matrix.into_iter().enumerate() {
                system
                    .mem
                    .write_u32(SOURCE + 4 * i as u32, value.to_bits())
                    .unwrap();
            }
            for (i, factor) in factors.into_iter().enumerate() {
                system.cpu.fpr[i + 1] = [factor, -37.0];
            }
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
        }
        for (addr, len) in [(SOURCE, 52), (DEST, 48)] {
            assert_eq!(native.mem.ram(addr, len), interpreted.mem.ram(addr, len));
        }
        assert_eq!(native.steps, interpreted.steps);
        let snapshot = |cpu: &mut Cpu| {
            let mut snap = Snap::saver();
            cpu.snap(&mut snap);
            snap.into_bytes()
        };
        assert_eq!(snapshot(&mut native.cpu), snapshot(&mut interpreted.cpu));
    }
    assert_eq!(native.native_report(), (2, 0));
    assert_eq!(native.native_inconclusive(), 3);
}

#[test]
fn accounted_matrix_apply_preserves_pipelined_loads_and_raw_bits() {
    use crate::ram_affine::RamMatrix;

    const SOURCE: u32 = VECTOR_LEFT;
    const DEST: u32 = VECTOR_DEST + 0x40;
    const MIRROR: u32 = 0x4000_0000;
    const ORIGINAL: [f32; 12] = [
        1.0, -1.0, 0.0, 7.0, 2.0, -0.0, 4.0, 1.0, 8.0, 16.0, -32.0, 4.0,
    ];
    let frsp = |f: u32| 0xfc00_0018 | (f << 21) | (f << 11);
    let load = |f: u32, offset: u32| 0xe003_0000 | (f << 21) | offset;
    let store = |f: u32, offset: u32| 0xf004_0000 | (f << 21) | offset;
    let scale = |f: u32, factor: u32| 0x1000_0018 | (f << 21) | (f << 16) | (factor << 6);
    let translate = |f: u32, factor: u32| {
        0x1000_0016 | (f << 21) | (factor << 16) | (f << 11) | (f << 6)
    };
    let scale_program = [
        frsp(1),
        load(4, 0),
        frsp(2),
        load(5, 8),
        frsp(3),
        scale(4, 1),
        load(6, 16),
        scale(5, 1),
        load(7, 24),
        scale(6, 2),
        load(8, 32),
        store(4, 0),
        scale(7, 2),
        load(2, 40),
        store(5, 8),
        scale(8, 3),
        store(6, 16),
        scale(2, 3),
        store(7, 24),
        store(8, 32),
        store(2, 40),
        0x4e80_0020,
    ];
    let translation_program = [
        load(4, 0),
        frsp(1),
        load(5, 8),
        frsp(2),
        load(7, 24),
        frsp(3),
        load(8, 40),
        translate(5, 1),
        load(6, 16),
        translate(7, 2),
        load(9, 32),
        translate(8, 3),
        store(4, 0),
        store(5, 8),
        store(6, 16),
        store(7, 24),
        store(9, 32),
        store(8, 40),
        0x4e80_0020,
    ];
    let fixture = DiscFixture::new();
    for (operation, program, expected) in [
        (
            RamMatrix::ScaleApply,
            scale_program.as_slice(),
            [2.0f32, -2.0, 0.0, 14.0, -4.0, 0.0, -8.0, -2.0, 4.0, 8.0, -16.0, 2.0],
        ),
        (
            RamMatrix::TranslationApply,
            translation_program.as_slice(),
            [1.0f32, -1.0, 0.0, 9.0, 2.0, -0.0, 4.0, -1.0, 8.0, 16.0, -32.0, 4.5],
        ),
    ] {
        let mut ppc = fixture.boot("matrix-apply-pipeline-ppc");
        let mut native = fixture.boot("matrix-apply-pipeline-native");
        native.register_ram_matrix(VECTOR_CALL, operation);
        native.set_native_accounted(true, 6);
        for (dest, nan) in [
            (DEST, false),
            (SOURCE | MIRROR, false),
            ((SOURCE + 36) | MIRROR, false),
            (DEST, true),
        ] {
            let mut input = ORIGINAL.map(f32::to_bits);
            if nan {
                input[0] = 0x7fc5_4321;
            }
            for system in [&mut ppc, &mut native] {
                start_vector_call(system, program, [SOURCE, dest, 0], 0);
                system.mem.ram_mut(SOURCE, 84).unwrap().fill(0xa5);
                system.mem.ram_mut(DEST, 48).unwrap().fill(0x5a);
                for (index, word) in input.iter().copied().enumerate() {
                    system.mem.write_u32(SOURCE + 4 * index as u32, word).unwrap();
                }
                for (index, factor) in [2.0 + 2f64.powi(-24), -2.0, 0.5].into_iter().enumerate() {
                    system.cpu.fpr[index + 1] = [factor, 789.0];
                }
                system.run_field(system.cpu.cycles + SLICE).unwrap();
                assert_eq!(system.cpu.pc, PARK);
            }
            if !nan {
                let mut expected = expected;
                if operation == RamMatrix::ScaleApply && dest == ((SOURCE + 36) | MIRROR) {
                    // The first store updates the coefficient at +40 before
                    // the last pair is loaded. Translation loads it earlier.
                    expected[10] = -1.0;
                }
                let result: [u32; 12] = std::array::from_fn(|index| {
                    ppc.mem.read_u32(dest + 4 * index as u32).unwrap()
                });
                assert_eq!(result, expected.map(f32::to_bits));
            } else if operation == RamMatrix::TranslationApply {
                assert_eq!(ppc.mem.read_u32(dest), Ok(input[0]));
            }
            assert_eq!(native.mem.hash(), ppc.mem.hash());
            assert_eq!(native.steps, ppc.steps);
            assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
        }
        assert_eq!(native.native_report(), (4, 0));
        assert!(native.native_shadow.is_none());

        native.cpu.pc = VECTOR_CALL;
        let mut before = native.cpu.clone();
        let memory = native.mem.hash();
        let limit = before.cycles + program.len() as u64;
        assert!(matches!(
            operation.run_leaf(VECTOR_CALL, &mut native.cpu, &mut native.mem, limit),
            AccountedLeaf::Poll
        ));
        assert_eq!(native.mem.hash(), memory);
        assert!(same_cpu_state(&mut native.cpu, &mut before));
    }
}

#[test]
fn accounted_paired_concat_matches_ppc_for_single_and_array_calls() {
    use crate::ram_affine::RamMatrix;

    const LEFT: u32 = VECTOR_LEFT;
    const RIGHT: u32 = LEFT + 0x200;
    const DEST: u32 = LEFT + 0x400;
    const UNIT_PAIR: u32 = LEFT + 0x600;
    let ps = |xo: u32, d: u32, a: u32, b: u32, c: u32| {
        (4 << 26) | (d << 21) | (a << 16) | (b << 11) | (c << 6) | (xo << 1)
    };
    let program = |array: bool| {
        let mut words = Vec::<u32>::new();
        if array {
            words.extend([0x2c06_0000, 0x4d82_0020, 0x7cc9_03a6]); // cmpwi, beqlr, mtctr r6
        }
        words.push(0xe187_0000); // psq_l f12,0(r7) loads [0, 1]
        let loop_start = words.len();
        for pair in 0..6 {
            words.push(0xe004_0000 | ((4 + pair) << 21) | (pair * 8));
        }
        for row in 0..3 {
            words.push(0xe143_0000 | (row * 16)); // first two left lanes in f10
            words.push(0xe163_0000 | (row * 16 + 8)); // last two left lanes in f11
            for pair in 0..2 {
                words.push(ps(12, 1, 4 + pair, 0, 10)); // ps_muls0
                words.push(ps(15, 1, 6 + pair, 1, 10)); // ps_madds1
                words.push(ps(14, 1, 8 + pair, 1, 11)); // ps_madds0
                if pair == 1 {
                    words.push(ps(if array { 29 } else { 15 }, 1, 12, 1, 11));
                }
                words.push(0xf025_0000 | (row * 16 + pair * 8));
            }
        }
        if array {
            words.extend([0x3884_0030, 0x38a5_0030]); // advance both matrix arrays
            let branch_bytes = 4 * (loop_start as i32 - words.len() as i32);
            words.push(0x4200_0000 | (branch_bytes as u32 & 0xfffc));
        }
        words.push(0x4e80_0020);
        words
    };
    let epsilon = f32::EPSILON;
    let left = [
        -1.0,
        1.0 + epsilon,
        0.0,
        0.0,
        -1.0,
        -1.0,
        -1.0,
        1.0,
        0.0,
        0.0,
        1.0,
        3.0,
    ];
    let right = [
        1.0,
        2.0,
        0.0,
        -1.0,
        1.0 - epsilon,
        3.0,
        0.0,
        2.0,
        4.0,
        5.0,
        0.0,
        3.0,
    ];
    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("concat-interpreted");
    let mut native = fixture.boot("concat-accounted");
    native.set_native_accounted(true, 8);

    for (op, dest, count) in [
        (RamMatrix::Concat, DEST, 1),
        (RamMatrix::Concat, RIGHT | 0x4000_0000, 1),
        (RamMatrix::ConcatArray, DEST, 2),
        (RamMatrix::ConcatArray, RIGHT | 0x4000_0000, 2),
    ] {
        let words = program(op == RamMatrix::ConcatArray);
        native.register_ram_matrix(VECTOR_CALL, op);
        for system in [&mut interpreted, &mut native] {
            start_vector_call(system, &words, [LEFT, RIGHT, dest], 0);
            system.cpu.gpr[6] = count;
            system.cpu.gpr[7] = UNIT_PAIR;
            system.mem.ram_mut(DEST, 96).unwrap().fill(0x5a);
            for (address, matrix) in [(LEFT, left), (RIGHT, right), (RIGHT + 48, left)] {
                for (i, word) in matrix.into_iter().enumerate() {
                    system
                        .mem
                        .write_u32(address + i as u32 * 4, word.to_bits())
                        .unwrap();
                }
            }
            system.mem.write_u32(UNIT_PAIR, 0).unwrap();
            system
                .mem
                .write_u32(UNIT_PAIR + 4, 1.0f32.to_bits())
                .unwrap();
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            assert_eq!(
                system.mem.read_u32(dest),
                Ok((-epsilon * epsilon).to_bits())
            );
        }
        for (addr, len) in [(LEFT, 48), (RIGHT, 96), (DEST, 96)] {
            assert_eq!(native.mem.ram(addr, len), interpreted.mem.ram(addr, len));
        }
        assert_eq!(native.steps, interpreted.steps);
        let snapshot = |cpu: &mut Cpu| {
            let mut snap = Snap::saver();
            cpu.snap(&mut snap);
            snap.into_bytes()
        };
        assert_eq!(snapshot(&mut native.cpu), snapshot(&mut interpreted.cpu));
    }
    assert_eq!(native.native_report(), (3, 0));
    assert_eq!(native.native_inconclusive(), 1);
}

#[test]
fn registered_ram_math_leaves_the_disabled_fpu_exception_to_guest() {
    use crate::ram_affine::RamAffine;
    use crate::ram_vector::RamVector;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("fp-disabled");
    for (body, words) in [
        (
            RegisteredBody::RamVector(RamVector::Add),
            VECTOR_ADD.as_slice(),
        ),
        (RegisteredBody::RamAffine(RamAffine::Point), &[0xc003_0000]), // lfs f0,0(r3)
    ] {
        match body {
            RegisteredBody::RamVector(op) => system.register_ram_vector(VECTOR_CALL, op),
            RegisteredBody::RamAffine(op) => system.register_ram_affine(VECTOR_CALL, op),
            _ => unreachable!(),
        }
        start_vector_call(&mut system, words, VECTOR_ARGS, 0);
        system.cpu.msr &= !(guest_cpu::MSR_FP | MSR_EE);
        let exceptions = system.cpu.exceptions;
        system.run_slice(1, |_, _, _| true).unwrap();
        assert_eq!(system.cpu.pc, 0x800);
        assert_eq!(system.cpu.exceptions, exceptions + 1);
        assert_eq!(system.cpu.spr[guest_cpu::SPR_SRR0], VECTOR_CALL);
        assert_eq!(system.mem.ram(VECTOR_DEST, 12).unwrap(), &[0x5a; 12]);
    }
}

#[test]
fn accounted_paired_point_preserves_row_order_through_output_aliases() {
    use crate::ram_affine::RamAffine;

    const CALL: u32 = ACTOR + 0x200;
    const MATRIX: u32 = LIBC_TEST_RAM;
    const VECTOR: u32 = MATRIX + 0x50;
    const DEST: u32 = VECTOR + 0x20;
    const MIRROR: u32 = 0x4000_0000;

    let matrix = [
        2.0f32, 1.0, -1.0, 4.0, 0.5, -1.0, 2.0, -8.0, -2.0, 3.0, 0.5, 9.0,
    ];
    let mut row_order = vec![
        0xe024_0000, // psq_l f1,0(r4),0,0
        0xe064_8008, // psq_l f3,8(r4),1,0
    ];
    for row in 0..3u32 {
        row_order.extend([
            0xe003_0000 | (row * 16), // psq_l f0,matrix xy
            0xe043_0008 | (row * 16), // psq_l f2,matrix zw
            0x1080_0072,             // ps_mul f4,f0,f1
            0x1082_20fa,             // ps_madd f4,f2,f3,f4
            0x1084_2114,             // ps_sum0 f4,f4,f4,f4
            0xf085_8000 | (row * 4),  // psq_st f4,result(r5),1,0
        ]);
    }
    row_order.push(0x4e80_0020);

    // The public paired-single implementation pipelines coefficient loads
    // across the first two stores. The same destination alias exercises a
    // different set of live coefficients depending on that schedule.
    let ps = |dst: u32, a: u32, b: u32, c: u32, op: u32| {
        0x1000_0000 | (dst << 21) | (a << 16) | (b << 11) | (c << 6) | (op << 1)
    };
    let load = |f: u32, r: u32, offset: u32| 0xe000_0000 | (f << 21) | (r << 16) | offset;
    let store = |f: u32, offset: u32| 0xf005_8000 | (f << 21) | offset;
    let pipelined = [
        load(0, 4, 0),
        load(2, 3, 0),
        load(1, 4, 0x8008),
        ps(4, 2, 0, 0, 25),
        load(3, 3, 8),
        ps(5, 3, 4, 1, 29),
        load(8, 3, 16),
        ps(6, 5, 5, 6, 10),
        load(9, 3, 24),
        ps(10, 8, 0, 0, 25),
        store(6, 0),
        ps(11, 9, 10, 1, 29),
        load(2, 3, 32),
        ps(12, 11, 11, 12, 10),
        load(3, 3, 40),
        ps(4, 2, 0, 0, 25),
        store(12, 4),
        ps(5, 3, 4, 1, 29),
        ps(6, 5, 5, 6, 10),
        store(6, 8),
        0x4e80_0020,
    ];

    let fixture = DiscFixture::new();
    let mut ppc = fixture.boot("paired-point-ppc");
    let mut native = fixture.boot("paired-point-native");
    native.register_ram_affine(CALL, RamAffine::PairedPoint);
    native.set_native_accounted(true, 7);
    for (code, dest, expected) in [
        (row_order.as_slice(), DEST, [-7.0f32, 20.0, 2.0]),
        (&row_order, (MATRIX + 16) | MIRROR, [-7.0, 5.0, 2.0]),
        (&row_order, (VECTOR + 4) | MIRROR, [-7.0, 20.0, 2.0]),
        (&pipelined, DEST, [-7.0, 20.0, 2.0]),
        (&pipelined, (MATRIX + 16) | MIRROR, [-7.0, 20.0, 2.0]),
        (&pipelined, (MATRIX + 32) | MIRROR, [-7.0, 20.0, -8.0]),
    ] {
        for system in [&mut ppc, &mut native] {
            for (address, data) in [
                (CALL, code),
                (MATRIX, &matrix.map(f32::to_bits)),
                (VECTOR, &[2.0f32, -3.0, 12.0].map(f32::to_bits)),
            ] {
                for (index, word) in data.iter().copied().enumerate() {
                    system
                        .mem
                        .write_u32(address + 4 * index as u32, word)
                        .unwrap();
                }
            }
            system.cpu.spr[guest_cpu::SPR_GQR0] = 0;
            system.cpu.msr |= guest_cpu::MSR_FP;
            system.cpu.gpr[1] = STATE + 0x100;
            system.cpu.gpr[3..6].copy_from_slice(&[MATRIX, VECTOR, dest]);
            system.cpu.pc = CALL;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!(system.cpu.pc, PARK);
            let result: [u32; 3] =
                std::array::from_fn(|index| system.mem.read_u32(dest + 4 * index as u32).unwrap());
            assert_eq!(result, expected.map(f32::to_bits));
        }
        assert_eq!(native.mem.hash(), ppc.mem.hash());
        assert_eq!(native.steps, ppc.steps);
        assert!(same_cpu_state(&mut native.cpu, &mut ppc.cpu));
    }
    assert_eq!(native.native_report(), (6, 0));
    assert!(native.native_shadow.is_none());
}

#[test]
fn accounted_affine_point_matches_an_interpreted_register_call() {
    use crate::ram_affine::RamAffine;

    const CALL: u32 = ACTOR + 0x200;
    const MATRIX: u32 = LIBC_TEST_RAM;
    const VECTOR: u32 = MATRIX + 0x40;
    const DEST: u32 = VECTOR + 0x20;

    // A synthetic affine transform using scalar guest multiplies and adds.
    let mut words = Vec::new();
    for row in 0..3u32 {
        words.extend([
            0xc003_0000 | (row * 16), // lfs f0, row first coefficient(r3)
            0xc024_0000,              // lfs f1, source x(r4)
            0xec40_0072,              // fmuls f2,f0,f1
        ]);
        for component in 1..3u32 {
            words.extend([
                0xc003_0000 | (row * 16 + component * 4), // lfs f0, coefficient(r3)
                0xc024_0000 | (component * 4),            // lfs f1, source component(r4)
                0xec60_0072,                              // fmuls f3,f0,f1
                0xec42_182a,                              // fadds f2,f2,f3
            ]);
        }
        words.extend([
            0xc063_000c | (row * 16), // lfs f3, translation(r3)
            0xec42_182a,              // fadds f2,f2,f3
            0xd045_0000 | (row * 4),  // stfs f2, destination(r5)
        ]);
    }
    words.push(0x4e80_0020); // blr
    let matrix = [
        2.0f32, 1.0, -1.0, 4.0, 0.5, -1.0, 2.0, -8.0, -2.0, 3.0, 0.5, 9.0,
    ];

    let fixture = DiscFixture::new();
    let mut interpreted = fixture.boot("affine-interpreted");
    let mut native = fixture.boot("affine-native");
    native.register_ram_affine(CALL, RamAffine::Point);
    native.set_native_accounted(true, 1);
    for system in [&mut interpreted, &mut native] {
        for (address, data) in [
            (CALL, words.as_slice()),
            (MATRIX, &matrix.map(f32::to_bits)),
            (VECTOR, &[2.0f32, -3.0, 12.0].map(f32::to_bits)),
        ] {
            for (i, &word) in data.iter().enumerate() {
                system.mem.write_u32(address + 4 * i as u32, word).unwrap();
            }
        }
        system.mem.ram_mut(DEST - 4, 20).unwrap().fill(0x5a);
        // These scalar instructions do not read GQR0.
        system.cpu.spr[guest_cpu::SPR_GQR0] = 0x0004_0004;
        system.cpu.msr |= guest_cpu::MSR_FP;
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[3..6].copy_from_slice(&[MATRIX, VECTOR, DEST]);
        system.cpu.pc = CALL;
        system.cpu.lr = PARK;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.cpu.pc, PARK);
        let result =
            std::array::from_fn::<_, 3, _>(|i| system.mem.read_u32(DEST + 4 * i as u32).unwrap());
        assert_eq!(result, [-7.0f32, 20.0, 2.0].map(f32::to_bits));
        assert_eq!(system.mem.ram(DEST - 4, 4).unwrap(), &[0x5a; 4]);
        assert_eq!(system.mem.ram(DEST + 12, 4).unwrap(), &[0x5a; 4]);
    }
    assert_eq!(native.native_report(), (1, 0));
    assert_eq!(native.steps, interpreted.steps);
    let snapshot = |cpu: &mut Cpu| {
        let mut snap = Snap::saver();
        cpu.snap(&mut snap);
        snap.into_bytes()
    };
    assert_eq!(snapshot(&mut native.cpu), snapshot(&mut interpreted.cpu));
}

#[test]
fn ram_affine_calls_guest_only_when_an_operand_declines() {
    use crate::ram_affine::RamAffine;

    const CALL: u32 = ACTOR + 0x200;
    const MATRIX: u32 = LIBC_TEST_RAM;
    const VECTOR: u32 = MATRIX + 0x40;
    const DEST: u32 = VECTOR + 0x20;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("affine-fallback");
    system.mem.write_u32(CALL, 0x9085_0000).unwrap(); // stw r4,0(r5)
    system.mem.write_u32(CALL + 4, 0x4e80_0020).unwrap(); // blr
    for offset in [0, 20, 40] {
        system
            .mem
            .write_u32(MATRIX + offset, 1.0f32.to_bits())
            .unwrap();
    }
    system.mem.write_u32(VECTOR, 9.0f32.to_bits()).unwrap();

    let before = system.cpu.cycles;
    RamAffine::Point
        .execute_or_call_guest(&mut system, CALL, [MATRIX, VECTOR, DEST])
        .unwrap();
    assert_eq!(system.mem.read_u32(DEST).unwrap(), 9.0f32.to_bits());
    assert_eq!(system.cpu.cycles, before);

    let mmio = 0xcc00_0000;
    RamAffine::Point
        .execute_or_call_guest(&mut system, CALL, [MATRIX, mmio, DEST])
        .unwrap();
    assert_eq!(system.mem.read_u32(DEST).unwrap(), mmio);
    assert_eq!(system.cpu.cycles, before + 2);
}

#[test]
fn cooperative_system_slices_deliver_interrupts_and_resume_tasks() {
    use crate::threads::{Dispatch, GuestThreads};
    use guest_cpu::{CYCLES_PER_TICK, SPR_SRR0};

    const FIRST: u32 = ACTOR + 0x300;
    const SECOND: u32 = FIRST + 0x40;
    const FIRST_STACK: u32 = STATE + 0x300;
    const SECOND_STACK: u32 = FIRST_STACK + 0x100;
    const IRQ_DATA: u32 = STATE + 0x20;
    const IDLE_DATA: u32 = IRQ_DATA + 4;
    const VI_LINE: u32 = 0xcc00_202c;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("cooperative-system");
    let start = hw::CYCLES_PER_LINE - 48;
    system.cpu.cycles = start;
    for (base, words) in [
        (
            FIRST,
            &[
                0x9421_fff0, // stwu r1,-16(r1)
                0x7c96_03a6, // mtdec r4
                0x9061_0008, // stw r3,8(r1)
                0x9061_000c, // stw r3,12(r1)
                0x4800_0000, // b .
            ][..],
        ),
        (SECOND, &[0x9421_fff0, 0x9061_0008, 0x4800_0000]),
        (0x900, &[0x9065_0000, 0x4c00_0064]), // stw r3,0(r5); rfi
        (PARK, &[0x9065_0000, 0x4800_0000]),
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(base + 4 * i as u32, word).unwrap();
        }
    }
    system.cpu.gpr[3] = 99;
    system.cpu.gpr[5] = IDLE_DATA;
    let mut threads = GuestThreads::new(&system.cpu);
    for (id, pc, sp, value) in [(1, FIRST, FIRST_STACK, 11), (2, SECOND, SECOND_STACK, 22)] {
        let mut task = system.cpu.clone();
        task.pc = pc;
        task.gpr[1] = sp;
        task.gpr[3..6].copy_from_slice(&[value, 1, IRQ_DATA]);
        task.msr |= MSR_EE;
        assert!(threads.register_ready(id, 5, task.capture_context()));
    }

    assert_eq!(
        system.run_thread_slice(&mut threads, 3),
        Ok(Dispatch::Running(1))
    );
    assert_eq!(system.cpu.pc, FIRST + 12);
    assert_eq!(system.mem.read_u32(FIRST_STACK - 8), Ok(11));
    assert_eq!(system.mem.read_u16(VI_LINE), Ok(1));
    assert_eq!(
        threads.park_current(&mut system.cpu),
        Some(Dispatch::Running(2))
    );
    assert_eq!(
        system.run_thread_slice(&mut threads, u64::MAX),
        Ok(Dispatch::Running(2))
    );
    assert_eq!(system.cpu.cycles, start + 3 + SLICE);
    assert_eq!(system.steps, 3 + SLICE);
    assert_eq!(system.mem.read_u16(VI_LINE), Ok(2));
    assert_eq!(system.decrementers(), 1);
    assert_eq!(system.cpu.pc, 0x900);
    assert_eq!(system.cpu.spr[SPR_SRR0], SECOND + 8);

    assert_eq!(
        system.run_thread_slice(&mut threads, 2),
        Ok(Dispatch::Running(2))
    );
    assert_eq!(system.cpu.pc, SECOND + 8);
    assert_eq!(system.mem.read_u32(IRQ_DATA), Ok(22));
    assert_eq!(system.mem.read_u32(SECOND_STACK - 8), Ok(22));
    assert_eq!(
        threads.sleep_current(&mut system.cpu, 1),
        Some(Dispatch::Idle)
    );
    let idle_at = system.cpu.cycles;
    assert_eq!(
        system.run_thread_slice(&mut threads, SLICE),
        Ok(Dispatch::Idle)
    );
    assert_eq!((system.cpu.pc, system.cpu.cycles), (PARK, idle_at));
    assert_eq!(system.mem.read_u32(IDLE_DATA), Ok(0));
    assert_eq!(system.mem.read_u32(FIRST_STACK - 4), Ok(0));

    system.run_slice(CYCLES_PER_TICK, |_, _, _| true).unwrap();
    assert_eq!(system.mem.read_u32(IDLE_DATA), Ok(99));
    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(2))
    );
    assert_eq!(
        (system.cpu.pc, system.cpu.gpr[1]),
        (SECOND + 8, SECOND_STACK - 16)
    );
    assert!(threads.wake(&1));
    assert_eq!(
        threads.exit_current(&mut system.cpu),
        Some(Dispatch::Running(1))
    );
    assert_eq!(
        (system.cpu.pc, system.cpu.gpr[1]),
        (FIRST + 12, FIRST_STACK - 16)
    );
    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(1))
    );
    assert_eq!(system.mem.read_u32(FIRST_STACK - 4), Ok(11));
    assert_eq!(system.cpu.cycles, idle_at + CYCLES_PER_TICK + 2);
    assert_eq!(system.decrementers(), 1);
}

#[test]
fn cooperative_system_slice_keeps_the_guest_stop_ahead_of_pending_irq() {
    use crate::threads::{Dispatch, GuestThreads, ThreadSliceError};
    use guest_cpu::{CYCLES_PER_TICK, SPR_SRR0};

    const ENTRY: u32 = ACTOR + 0x300;
    const VI_LINE: u32 = 0xcc00_202c;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("cooperative-stop");
    system.cpu.cycles = hw::CYCLES_PER_LINE - CYCLES_PER_TICK - 2;
    let mut task = system.cpu.clone();
    task.pc = ENTRY;
    task.gpr[4] = 0;
    task.msr |= MSR_EE;
    // A first instruction programs DEC; the valid instructions before the
    // trap cross a VI line and leave an interrupt pending.
    system.mem.write_u32(ENTRY, 0x7c96_03a6).unwrap(); // mtdec r4
    for i in 1..=16 {
        system.mem.write_u32(ENTRY + 4 * i, 0x6000_0000).unwrap(); // nop
    }
    let trap = ENTRY + 4 * 17;
    system.mem.write_u32(trap, 0x0fe0_0000).unwrap(); // twi 31,r0,0

    let mut future = system.cpu.clone();
    future.cycles += CYCLES_PER_TICK;
    let mut stale = GuestThreads::<u32>::new(&future);
    assert!(stale.register_ready(1, 5, task.capture_context()));
    assert_eq!(
        system.run_thread_slice(&mut stale, SLICE),
        Err(ThreadSliceError::ClockRejected)
    );
    assert_eq!((system.cpu.pc, system.steps), (PARK, 0));

    let mut threads = GuestThreads::new(&system.cpu);
    assert!(threads.register_ready(1, 5, task.capture_context()));
    assert_eq!(
        system.run_thread_slice(&mut threads, SLICE),
        Err(ThreadSliceError::Guest(Stop::Trap { pc: trap }))
    );
    assert_eq!((system.cpu.pc, system.steps), (trap, 17));
    assert_eq!(system.mem.read_u16(VI_LINE), Ok(2));
    assert!(system.cpu.decrementer_pending());
    assert_eq!(system.decrementers(), 0);

    assert_eq!(
        system.run_thread_slice(&mut threads, 0),
        Ok(Dispatch::Running(1))
    );
    assert_eq!(system.cpu.pc, 0x900);
    assert_eq!(system.cpu.spr[SPR_SRR0], trap);
    assert_eq!(system.decrementers(), 1);
}

#[test]
fn alarm_delivery_keeps_order_across_callback_cycles_and_partial_failure() {
    use crate::alarms::GuestAlarm;
    use crate::threads::{Dispatch, GuestThreads};
    use guest_cpu::{CYCLES_PER_TICK, SPR_SRR0};

    const TASK: u32 = ACTOR + 0x300;
    const CALLBACK: u32 = TASK + 0x20;
    const FAILING: u32 = CALLBACK + 0x20;
    const OUT: u32 = STATE + 0x300;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ordered-alarms");
    for (address, word) in [
        (TASK, 0x7cd6_03a6),         // mtdec r6
        (TASK + 4, 0x4800_0000),     // b .
        (0x900, 0x4c00_0064),        // rfi
        (CALLBACK, 0x9083_0000),     // stw r4,0(r3)
        (CALLBACK + 4, 0xd823_0008), // stfd f1,8(r3)
        (CALLBACK + 8, 0x4e80_0020), // blr
        (FAILING, 0x9083_0000),      // stw r4,0(r3)
        (FAILING + 4, 0x0fe0_0000),  // twi 31,r0,0
    ] {
        system.mem.write_u32(address, word).unwrap();
    }
    system.cpu.cycles = CYCLES_PER_TICK - 3;
    let mut threads = GuestThreads::new(&system.cpu);
    let mut task = system.cpu.clone();
    task.pc = TASK;
    task.gpr[1] = OUT + 0x100;
    task.gpr[3..5].copy_from_slice(&[0x1234, 0x5678]);
    task.fpr[1] = [7.0, -3.0];
    task.msr = (task.msr | MSR_EE) & !guest_cpu::MSR_FP;
    assert!(threads.register_ready(1u32, 2, task.capture_context()));
    assert_eq!(
        system.run_thread_slice(&mut threads, 1).unwrap(),
        Dispatch::Running(1)
    );
    let mut expected = system.cpu.clone();
    let now = system.cpu.timebase();
    assert_eq!(now, 0);
    let mut invalid = alarms::AlarmQueue::default();
    let invalid_id = invalid
        .schedule_after(
            now,
            1,
            GuestAlarm {
                entry: CALLBACK,
                gprs: [0; 9],
                fprs: [],
            },
        )
        .unwrap();
    assert!(invalid.deliver_due(now, &mut system).is_none());
    assert!(invalid.deliver_due(now + 1, &mut system).unwrap().is_err());
    assert!(invalid.cancel(invalid_id).is_some());
    assert_eq!(system.cpu.cycles, expected.cycles);

    let call = |entry, value, double| GuestAlarm {
        entry,
        gprs: [OUT, value],
        fprs: [double],
    };
    let mut queue = alarms::AlarmQueue::default();
    queue
        .schedule_after(now, 1, call(CALLBACK, 45, 4.5))
        .unwrap();
    queue
        .schedule_after(now, 0, call(CALLBACK, 12, 1.25))
        .unwrap();
    queue
        .schedule_after(now, 0, call(FAILING, 23, 2.5))
        .unwrap();
    queue
        .schedule_after(now, 0, call(CALLBACK, 34, 3.25))
        .unwrap();

    // The runtime can be supplied through the shared trait boundary.
    let deliver = |queue: &mut alarms::AlarmQueue<GuestAlarm<2, 1>>, system: &mut System, tick| {
        let runtime: &mut dyn GuestRuntime = system;
        queue.deliver_due(tick, runtime)
    };
    let first = deliver(&mut queue, &mut system, now).unwrap().unwrap();
    assert_eq!((first.r3, first.r4), (OUT, 12));
    assert_eq!(system.mem.read_u32(OUT), Ok(12));
    assert_eq!(system.mem.ram(OUT + 8, 8), Some(&1.25f64.to_be_bytes()[..]));
    assert_eq!(system.cpu.timebase(), now + 1);
    assert!(system.cpu.decrementer_pending());
    assert_eq!(system.decrementers(), 0);

    assert!(deliver(&mut queue, &mut system, now).unwrap().is_err());
    assert_eq!(system.mem.read_u32(OUT), Ok(23));
    assert_eq!(
        deliver(&mut queue, &mut system, now).unwrap().unwrap().r4,
        34
    );
    assert_eq!(system.mem.read_u32(OUT), Ok(34));
    assert!(deliver(&mut queue, &mut system, now).is_none());
    assert_eq!(queue.next_deadline(), Some(now + 1));
    assert_eq!(
        deliver(&mut queue, &mut system, now + 1)
            .unwrap()
            .unwrap()
            .r4,
        45
    );
    assert_eq!(system.mem.read_u32(OUT), Ok(45));
    assert!(deliver(&mut queue, &mut system, now + 1).is_none());
    assert_eq!(queue.next_deadline(), None);

    expected.cycles += 3 + 2 + 3 + 3;
    let snapshot = |cpu: &mut Cpu| {
        let mut snap = Snap::saver();
        cpu.snap(&mut snap);
        snap.into_bytes()
    };
    assert_eq!(snapshot(&mut system.cpu), snapshot(&mut expected));
    assert_eq!(
        system.run_thread_slice(&mut threads, 0).unwrap(),
        Dispatch::Running(1)
    );
    assert_eq!(system.cpu.pc, 0x900);
    assert_eq!(system.cpu.spr[SPR_SRR0], TASK + 4);
    assert_eq!(system.decrementers(), 1);
    assert_eq!(
        system.run_thread_slice(&mut threads, 1).unwrap(),
        Dispatch::Running(1)
    );
    assert_eq!(system.cpu.pc, TASK + 4);
    assert_eq!(threads.exit_current(&mut system.cpu), Some(Dispatch::Idle));
    assert_eq!(system.cpu.pc, PARK);
}

#[test]
fn system_checkpoint_resumes_a_named_queue_in_park_order() {
    use crate::threads::{Dispatch, GuestThreads, WaitQueueId};

    const WAIT: WaitQueueId = WaitQueueId(21);
    const OTHER: WaitQueueId = WaitQueueId(22);
    const PROGRAM: u32 = ACTOR + 0x500;
    const STACKS: u32 = STATE + 0x500;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("wait-queue-uninterrupted");
    for (i, word) in [0x9421_fff0, 0x9061_0008, 0x9061_000c, 0x4800_0000]
        .into_iter()
        .enumerate()
    {
        system.mem.write_u32(PROGRAM + i as u32 * 4, word).unwrap();
    }
    let mut threads = GuestThreads::new(&system.cpu);
    for (id, stack) in [(30u32, STACKS), (20, STACKS + 0x20), (10, STACKS + 0x40)] {
        let mut task = system.cpu.clone();
        task.pc = PROGRAM;
        task.gpr[1] = stack;
        task.gpr[3] = id;
        assert!(threads.register_ready(id, 3, task.capture_context()));
    }
    for (id, queue, next) in [
        (30, WAIT, Dispatch::Running(20)),
        (20, WAIT, Dispatch::Running(10)),
        (10, OTHER, Dispatch::Idle),
    ] {
        assert_eq!(
            system.run_thread_slice(&mut threads, 2),
            Ok(Dispatch::Running(id))
        );
        assert_eq!(threads.park_current_on(&mut system.cpu, queue), Some(next));
    }
    let checkpoint = threads.save();
    assert_eq!(&checkpoint[..4], b"THR3");
    let mut resumed = fixture.boot("wait-queue-restored");
    resumed.load_state(system.save_state()).unwrap();
    let mut resumed_threads =
        GuestThreads::<u32>::restore(checkpoint.clone(), &resumed.cpu).unwrap();
    assert_eq!(resumed_threads.save(), checkpoint);

    for (system, threads) in [
        (&mut system, &mut threads),
        (&mut resumed, &mut resumed_threads),
    ] {
        assert_eq!(threads.wake_all(WAIT), 2);
        assert_eq!(threads.wake_all(WAIT), 0);
        for (id, stack, next) in [
            (30, STACKS, Dispatch::Running(20)),
            (20, STACKS + 0x20, Dispatch::Idle),
        ] {
            assert_eq!(
                system.run_thread_slice(threads, 1),
                Ok(Dispatch::Running(id))
            );
            assert_eq!(
                (system.cpu.pc, system.cpu.gpr[1]),
                (PROGRAM + 12, stack - 16)
            );
            assert_eq!(system.mem.read_u32(stack - 4), Ok(id));
            assert_eq!(threads.exit_current(&mut system.cpu), Some(next));
        }
        assert_eq!(system.run_thread_slice(threads, 1), Ok(Dispatch::Idle));
        assert_eq!(system.mem.read_u32(STACKS + 0x40 - 4), Ok(0));
        assert!(threads.wake(&10));
        assert_eq!(threads.wake_all(OTHER), 0);
        assert_eq!(
            system.run_thread_slice(threads, 1),
            Ok(Dispatch::Running(10))
        );
        assert_eq!(system.mem.read_u32(STACKS + 0x40 - 4), Ok(10));
        assert_eq!(threads.exit_current(&mut system.cpu), Some(Dispatch::Idle));
        assert_eq!((system.cpu.pc, system.cpu.cycles), (PARK, 9));
    }
    assert_eq!(
        system.mem.ram(STACKS - 16, 0x50),
        resumed.mem.ram(STACKS - 16, 0x50)
    );
    assert_eq!(threads.save(), resumed_threads.save());
}

#[test]
fn explicit_reschedule_preempts_for_a_due_higher_priority_task() {
    use crate::threads::{Dispatch, GuestThreads};
    use guest_cpu::CYCLES_PER_TICK;

    const HIGH: u32 = ACTOR + 0x500;
    const FIRST: u32 = HIGH + 0x40;
    const PEER: u32 = FIRST + 0x40;
    const STACK: u32 = STATE + 0x500;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("explicit-reschedule");
    let mut threads = GuestThreads::new(&system.cpu);
    for (id, priority, pc, stack) in [
        (1u32, 1, HIGH, STACK),
        (2, 5, FIRST, STACK + 0x20),
        (3, 5, PEER, STACK + 0x40),
    ] {
        for (i, word) in [0x9421_fff0, 0x9061_0008, 0x9061_000c, 0x4800_0000]
            .into_iter()
            .enumerate()
        {
            system.mem.write_u32(pc + i as u32 * 4, word).unwrap();
        }
        let mut task = system.cpu.clone();
        task.pc = pc;
        task.gpr[1] = stack;
        task.gpr[3] = id;
        assert!(threads.register_ready(id, priority, task.capture_context()));
    }

    assert_eq!(
        system.run_thread_slice(&mut threads, 2),
        Ok(Dispatch::Running(1))
    );
    assert_eq!(
        threads.sleep_current(&mut system.cpu, 2),
        Some(Dispatch::Running(2))
    );
    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(2))
    );
    assert_eq!(system.cpu.pc, FIRST + 4);
    assert_eq!(
        threads.reschedule(&mut system.cpu, false),
        Some(Dispatch::Running(2))
    );
    assert_eq!(system.cpu.pc, FIRST + 4);
    assert_eq!(
        threads.reschedule(&mut system.cpu, true),
        Some(Dispatch::Running(3))
    );
    assert_eq!(
        system.run_thread_slice(&mut threads, 2),
        Ok(Dispatch::Running(3))
    );
    assert_eq!(system.cpu.pc, PEER + 8);
    assert_eq!(
        threads.reschedule(&mut system.cpu, false),
        Some(Dispatch::Running(3))
    );
    assert_eq!(
        threads.reschedule(&mut system.cpu, true),
        Some(Dispatch::Running(2))
    );
    assert_eq!(system.cpu.pc, FIRST + 4);

    let until_wake = 2 * CYCLES_PER_TICK - system.cpu.cycles;
    assert_eq!(
        system.run_thread_slice(&mut threads, until_wake),
        Ok(Dispatch::Running(2))
    );
    assert_eq!(system.mem.read_u32(STACK + 0x20 - 4), Ok(2));
    assert_eq!(system.cpu.timebase(), 2);
    assert_eq!(
        threads.reschedule(&mut system.cpu, false),
        Some(Dispatch::Running(1))
    );
    assert_eq!((system.cpu.pc, system.cpu.gpr[1]), (HIGH + 8, STACK - 16));
    assert_eq!(system.cpu.cycles, 2 * CYCLES_PER_TICK);
    assert_eq!(
        threads.reschedule(&mut system.cpu, true),
        Some(Dispatch::Running(1))
    );

    let saved = threads.save();
    let mut stale = system.cpu.clone();
    stale.cycles -= CYCLES_PER_TICK;
    let stale_state = (stale.pc, stale.gpr, stale.cycles);
    for force in [false, true] {
        assert_eq!(threads.reschedule(&mut stale, force), None);
        assert_eq!(threads.save(), saved);
        assert_eq!((stale.pc, stale.gpr, stale.cycles), stale_state);
    }

    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(1))
    );
    assert_eq!(system.mem.read_u32(STACK - 4), Ok(1));
    assert_eq!(
        threads.sleep_current(&mut system.cpu, 1),
        Some(Dispatch::Running(3))
    );
    let until_wake = 3 * CYCLES_PER_TICK - system.cpu.cycles;
    assert_eq!(
        system.run_thread_slice(&mut threads, until_wake),
        Ok(Dispatch::Running(3))
    );
    // The ordinary slice makes the timed task ready but keeps the current task.
    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(3))
    );
    assert_eq!(system.mem.read_u32(STACK + 0x40 - 4), Ok(3));
    assert_eq!(
        threads.reschedule(&mut system.cpu, false),
        Some(Dispatch::Running(1))
    );
    assert_eq!((system.cpu.pc, system.cpu.gpr[1]), (HIGH + 12, STACK - 16));
    assert_eq!(system.cpu.cycles, 3 * CYCLES_PER_TICK + 1);
}

#[test]
fn system_message_queue_checkpoint_resumes_a_blocked_sender() {
    use crate::message_queue::{MessageQueue, MessageResult};
    use crate::threads::{Dispatch, GuestThreads, WaitQueueId};

    const PROGRAM: u32 = ACTOR + 0x500;
    const STACK: u32 = STATE + 0x500;
    const FIRST_WORD: u32 = 0x1122_3344;
    const SECOND_WORD: u32 = 0x5566_7788;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("message-queue-uninterrupted");
    for (i, word) in [0x9421_fff0, 0x9061_0008, 0x4800_0000]
        .into_iter()
        .enumerate()
    {
        system.mem.write_u32(PROGRAM + i as u32 * 4, word).unwrap();
    }
    let mut queue = MessageQueue::new(1, WaitQueueId(1), WaitQueueId(2)).unwrap();
    let mut threads = GuestThreads::new(&system.cpu);
    for id in 1u32..=3 {
        let mut task = system.cpu.clone();
        task.pc = PROGRAM;
        task.gpr[1] = STACK + (id - 1) * 0x20;
        task.gpr[3] = SECOND_WORD;
        assert!(threads.register_ready(id, id, task.capture_context()));
    }
    for id in 1..=2 {
        assert_eq!(
            system.run_thread_slice(&mut threads, 1),
            Ok(Dispatch::Running(id))
        );
        assert_eq!(
            queue.receive(&mut threads, &mut system.cpu, false),
            Some(MessageResult::WouldBlock)
        );
        assert_eq!(
            queue.receive(&mut threads, &mut system.cpu, true),
            Some(MessageResult::Parked(Dispatch::Running(id + 1)))
        );
    }
    assert_eq!(
        system.run_thread_slice(&mut threads, 1),
        Ok(Dispatch::Running(3))
    );
    assert_eq!(
        queue.send(&mut threads, &mut system.cpu, FIRST_WORD, false),
        Some(MessageResult::Complete(()))
    );
    assert_eq!(
        queue.send(&mut threads, &mut system.cpu, SECOND_WORD, false),
        Some(MessageResult::WouldBlock)
    );
    assert_eq!(
        queue.send(&mut threads, &mut system.cpu, SECOND_WORD, true),
        Some(MessageResult::Parked(Dispatch::Running(1)))
    );

    let mut resumed = fixture.boot("message-queue-restored");
    resumed.load_state(system.save_state()).unwrap();
    let mut resumed_threads = GuestThreads::<u32>::restore(threads.save(), &resumed.cpu).unwrap();
    let mut resumed_queue = MessageQueue::restore(queue.save()).unwrap();
    assert_eq!(resumed_queue.save(), queue.save());

    for (system, threads, queue) in [
        (&mut system, &mut threads, &mut queue),
        (&mut resumed, &mut resumed_threads, &mut resumed_queue),
    ] {
        for (receiver, word) in [(1, FIRST_WORD), (2, SECOND_WORD)] {
            assert_eq!(
                queue.receive(threads, &mut system.cpu, true),
                Some(MessageResult::Complete(word))
            );
            assert_eq!(system.cpu.pc, PROGRAM + 4);
            system.cpu.gpr[3] = word;
            assert_eq!(
                system.run_thread_slice(threads, 1),
                Ok(Dispatch::Running(receiver))
            );
            let stack = STACK + (receiver - 1) * 0x20;
            assert_eq!(system.mem.read_u32(stack - 8), Ok(word));
            if receiver == 1 {
                // The second reader became ready on the same broadcast.
                // The first reader consumed the word, so it has to wait again.
                assert_eq!(
                    threads.exit_current(&mut system.cpu),
                    Some(Dispatch::Running(2))
                );
                assert_eq!(
                    queue.receive(threads, &mut system.cpu, true),
                    Some(MessageResult::Parked(Dispatch::Running(3)))
                );
                assert_eq!(system.cpu.pc, PROGRAM + 4);
                assert_eq!(system.cpu.gpr[1], STACK + 0x40 - 16);
                let pending = system.cpu.gpr[3];
                assert_eq!(pending, SECOND_WORD);
                assert_eq!(
                    queue.send(threads, &mut system.cpu, pending, true),
                    Some(MessageResult::Complete(()))
                );
                assert_eq!(
                    threads.reschedule(&mut system.cpu, false),
                    Some(Dispatch::Running(2))
                );
            }
        }
        assert_eq!(
            threads.exit_current(&mut system.cpu),
            Some(Dispatch::Running(3))
        );
        assert_eq!(threads.exit_current(&mut system.cpu), Some(Dispatch::Idle));
        assert_eq!(
            queue.receive(threads, &mut system.cpu, false),
            Some(MessageResult::WouldBlock)
        );
        assert_eq!((system.cpu.pc, system.cpu.cycles), (PARK, 5));
    }
    assert_eq!(queue.save(), resumed_queue.save());
    assert_eq!(threads.save(), resumed_threads.save());
}

#[test]
fn registered_ram_message_matches_interpreted_ring_calls_and_timing() {
    use crate::ram_message::RamMessage;

    const INIT: u32 = ACTOR + 0x500;
    const SEND: u32 = INIT + 0x40;
    const RECEIVE: u32 = SEND + 0x40;
    const QUEUE: u32 = STATE + 0x500;
    const RING: u32 = QUEUE + 0x40;
    const OUTPUT: u32 = RING + 12;
    const SCHEDULER_FLAG: u32 = OUTPUT + 4;
    const WORD: u32 = 0x2345_6789;
    let fixture = DiscFixture::new();
    let mut baseline = None;
    for mode in ["interpreted", "accounted", "lockstep", "direct"] {
        let mut system = fixture.boot(mode);
        if mode != "interpreted" {
            system.register_ram_message(INIT, RamMessage::Init);
            system.register_ram_message(SEND, RamMessage::Send);
            system.register_ram_message(RECEIVE, RamMessage::Receive);
        }
        match mode {
            "accounted" => system.set_native_accounted(true, 3),
            "lockstep" => system.set_native_lockstep(true, 3),
            _ => {}
        }
        for (entry, code) in [
            (
                INIT,
                &[
                    0x38c0_0000, // li r6,0
                    0x90c3_0000, // stw r6,0(r3)
                    0x90c3_0004, // stw r6,4(r3)
                    0x90c3_0008, // stw r6,8(r3)
                    0x90c3_000c, // stw r6,12(r3)
                    0x9083_0010, // stw r4,16(r3)
                    0x90a3_0014, // stw r5,20(r3)
                    0x90c3_0018, // stw r6,24(r3)
                    0x90c3_001c, // stw r6,28(r3)
                    0x3860_0049, // li r3,73 (volatile result of a void call)
                    0x4e80_0020, // blr
                ][..],
            ),
            (
                SEND,
                &[
                    0x80c3_0010, // lwz r6,16(r3)
                    0x9086_0000, // stw r4,0(r6)
                    0x38c0_0001, // li r6,1
                    0x90c3_001c, // stw r6,28(r3)
                    0x3860_0001, // li r3,1
                    0x4e80_0020, // blr
                ][..],
            ),
            (
                RECEIVE,
                &[
                    0x80c3_0010, // lwz r6,16(r3)
                    0x80c6_0000, // lwz r6,0(r6)
                    0x90c4_0000, // stw r6,0(r4)
                    0x38c0_0000, // li r6,0
                    0x90c3_001c, // stw r6,28(r3)
                    0x38c0_0001, // li r6,1
                    0x90c3_0018, // stw r6,24(r3)
                    0x3860_0001, // li r3,1
                    0x4e80_0020, // blr
                ][..],
            ),
        ] {
            for (i, &word) in code.iter().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
        assert!(system.mem.fill_ram(QUEUE - 4, 0xa5, 0x28));
        assert!(system.mem.fill_ram(RING, 0x5a, 12));
        system.mem.write_u32(SCHEDULER_FLAG, 1).unwrap();
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[13] = SCHEDULER_FLAG + 0x4f7c;
        system.cpu.gpr[3..6].copy_from_slice(&[QUEUE, RING, 3]);
        system.cpu.pc = INIT;
        system.cpu.lr = PARK;
        system.cpu.msr |= MSR_EE;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!((system.cpu.pc, system.cpu.gpr[3]), (PARK, 73));
        for (i, expected) in [0, 0, 0, 0, RING, 3, 0, 0].into_iter().enumerate() {
            assert_eq!(system.mem.read_u32(QUEUE + 4 * i as u32), Ok(expected));
        }
        assert_eq!(system.mem.ram(QUEUE - 4, 4), Some(&[0xa5; 4][..]));
        assert_eq!(system.mem.ram(QUEUE + 0x20, 4), Some(&[0xa5; 4][..]));
        assert_eq!(system.mem.ram(RING, 12), Some(&[0x5a; 12][..]));
        assert_eq!(system.mem.read_u32(SCHEDULER_FLAG), Ok(1));
        system.mem.write_u32(SCHEDULER_FLAG, 0).unwrap();
        system.cpu.msr &= !MSR_EE;
        for (entry, arg, count) in [(SEND, WORD, 1), (RECEIVE, OUTPUT, 0)] {
            system.cpu.gpr[3..6].copy_from_slice(&[QUEUE, arg, 0]);
            system.cpu.pc = entry;
            system.cpu.lr = PARK;
            system.run_field(system.cpu.cycles + SLICE).unwrap();
            assert_eq!((system.cpu.pc, system.cpu.gpr[3]), (PARK, 1));
            assert_eq!(system.mem.read_u32(QUEUE + 0x1c), Ok(count));
        }
        assert_eq!(system.mem.read_u32(RING), Ok(WORD));
        assert_eq!(system.mem.read_u32(QUEUE + 0x18), Ok(1));
        assert_eq!(system.mem.read_u32(OUTPUT), Ok(WORD));
        assert_eq!(
            system.native_report(),
            if matches!(mode, "accounted" | "lockstep") {
                (3, 0)
            } else {
                (0, 0)
            }
        );
        let mut snap = Snap::saver();
        system.cpu.snap(&mut snap);
        let result = (system.steps, snap.into_bytes());
        if let Some(expected) = &baseline {
            assert_eq!(&result, expected, "{mode}");
        } else {
            baseline = Some(result);
        }
    }
}

#[test]
fn registered_ram_message_defers_scheduler_cases_and_slice_boundaries() {
    use crate::ram_message::RamMessage;

    const CALL: u32 = ACTOR + 0x500;
    const QUEUE: u32 = STATE + 0x500;
    const RING: u32 = QUEUE + 0x20;
    const SCHEDULER_FLAG: u32 = RING + 0x20;
    const PREFIX: u32 = ACTOR - 0x1000;
    let fixture = DiscFixture::new();
    for case in [
        "waiter",
        "reschedule",
        "block",
        "interrupts",
        "late",
        "init-bad-ring",
        "init-late",
    ] {
        let init = case.starts_with("init-");
        let mut system = fixture.boot(case);
        let operation = if init {
            RamMessage::Init
        } else {
            RamMessage::Send
        };
        system.register_ram_message(CALL, operation);
        system.set_native_accounted(true, 1);
        system.mem.write_u32(CALL, 0x3860_004d).unwrap(); // li r3,77
        system.mem.write_u32(CALL + 4, 0x4e80_0020).unwrap(); // blr
        system.mem.write_u32(QUEUE + 0x10, RING).unwrap();
        system.mem.write_u32(QUEUE + 0x14, 1).unwrap();
        system.cpu.gpr[1] = STATE + 0x100;
        system.cpu.gpr[13] = SCHEDULER_FLAG + 0x4f7c;
        system.cpu.gpr[3..6].copy_from_slice(&[QUEUE, 19, 0]);
        if init {
            system.cpu.gpr[4..6].copy_from_slice(&[RING, 3]);
        }
        system.cpu.pc = CALL;
        system.cpu.lr = PARK;
        system.cpu.msr &= !MSR_EE;
        match case {
            "waiter" => system.mem.write_u32(QUEUE + 8, 1).unwrap(),
            "reschedule" => system.mem.write_u32(SCHEDULER_FLAG, 1).unwrap(),
            "block" => system.cpu.gpr[5] = 1,
            "interrupts" => system.cpu.msr |= MSR_EE,
            "init-bad-ring" => system.cpu.gpr[4] = QUEUE + 0x4000_0000,
            "late" | "init-late" => {
                if init {
                    system.cpu.msr |= MSR_EE;
                }
                let branch = PREFIX + 4 * (SLICE as u32 - 2);
                for addr in (PREFIX..branch).step_by(4) {
                    system.mem.write_u32(addr, 0x6000_0000).unwrap(); // nop
                }
                system
                    .mem
                    .write_u32(
                        branch,
                        0x4800_0000 | (CALL.wrapping_sub(branch) & 0x03ff_fffc),
                    )
                    .unwrap();
                system.cpu.pc = PREFIX;
            }
            _ => unreachable!(),
        }
        let ring_before = system.mem.ram(QUEUE, 0x24).unwrap().to_vec();
        system.run_field(SLICE).unwrap();
        assert_eq!((system.cpu.pc, system.cpu.gpr[3]), (PARK, 77), "{case}");
        assert_eq!(system.mem.ram(QUEUE, 0x24), Some(ring_before.as_slice()));
        assert_eq!(system.native_report(), (0, 0), "{case}");
    }
}

fn guest_ipc_request(system: &mut System, command: u32, fd: u32, args: &[u32]) -> u32 {
    const IPC: u32 = 0xcd00_0000;
    const REQ: u32 = 0x5000;
    const CODE: u32 = ACTOR + 0x300;
    system.mem.write_u32(CODE, 0x9064_0000).unwrap(); // stw r3,0(r4)
    system.mem.write_u32(CODE + 4, 0x90a4_0004).unwrap(); // stw r5,4(r4)

    let mut words = [command, 0, fd, 0, 0, 0, 0, 0];
    words[3..3 + args.len()].copy_from_slice(args);
    for (offset, word) in words.into_iter().enumerate() {
        system.mem.write_u32(REQ + 4 * offset as u32, word).unwrap();
    }
    for (signal, expected) in [(1, 2), (2, 4), (4, 0)] {
        system.cpu.pc = CODE;
        system.cpu.gpr[3..6].copy_from_slice(&[REQ, IPC, signal]);
        system.run_slice(2, |_, _, _| true).unwrap();
        assert_eq!(system.mem.read_u32(IPC + 4), Ok(expected));
        assert_eq!(system.mem.read_u32(IPC + 8), Ok(REQ));
    }
    assert_eq!(system.mem.read_u32(REQ), Ok(8));
    system.mem.read_u32(REQ + 4).unwrap()
}

#[test]
fn gx_trace_captures_ram_at_the_selected_guest_instruction() {
    const CODE: u32 = ACTOR + 0x340;
    const DATA: u32 = 0x8000_4000;
    let fixture = DiscFixture::new();
    let prepare = |name: &str| {
        let mut system = fixture.boot(name);
        system.mem.write_u32(CODE, 0x90a3_fffc).unwrap(); // stw r5,-4(r3)
        system.mem.write_u32(CODE + 4, 0x6000_0000).unwrap(); // nop
        system.mem.write_u32(DATA, 0x0123_4567).unwrap();
        system.mem.write_u32(DATA + 4, 0xaabb_ccdd).unwrap();
        system.cpu.pc = CODE;
        system.cpu.gpr[3] = 0xc000_4004;
        system.cpu.gpr[4] = 0xcc00_0000;
        system.cpu.gpr[5] = 0xdead_beef;
        system.cpu.gpr[9] = 0x817f_fffc;
        system
    };
    let mut baseline = prepare("trace-baseline");
    let mut candidate = prepare("trace-candidate");
    let path = fixture.0.join("ram.gxtrace");
    let watch = |pc, reg, offset, size| hw::GxRamWatch::new(pc, reg, offset, size).unwrap();
    candidate
        .start_gx_trace_with_ram(
            &path,
            vec![CODE, CODE + 4],
            vec![
                watch(CODE + 4, 3, -4, 8),
                watch(CODE, 3, -4, 8),
                watch(CODE, 4, 0, 4),
                watch(CODE, 9, 0, 8),
            ],
        )
        .unwrap();
    candidate
        .hw
        .borrow_mut()
        .begin_gx_trace_field(12, candidate.cpu.cycles);
    baseline.run_slice(2, |_, _, _| true).unwrap();
    candidate.run_slice(2, |_, _, _| true).unwrap();
    candidate
        .hw
        .borrow_mut()
        .finish_gx_trace_field(candidate.cpu.cycles, true)
        .unwrap();
    assert_eq!(candidate.cpu.pc, baseline.cpu.pc);
    assert_eq!(candidate.cpu.cycles, baseline.cpu.cycles);
    assert_eq!(candidate.steps, baseline.steps);
    assert_eq!(candidate.cpu.gpr, baseline.cpu.gpr);
    assert_eq!(candidate.mem.ram(DATA, 8), baseline.mem.ram(DATA, 8));

    let trace = fs::read_to_string(path).unwrap();
    let lines: Vec<_> = trace
        .lines()
        .filter(|line| line.contains(" ram ") || line.contains(" pc "))
        .collect();
    assert_eq!(lines.len(), 6, "{trace}");
    assert!(lines[0].contains(" at=817f0340 "), "{trace}");
    assert_eq!(lines[1], "12 ram at=817f0340 base=r3 offset=-4 addr=c0004000 size=8 state=read data=01234567aabbccdd");
    assert_eq!(
        lines[2],
        "12 ram at=817f0340 base=r4 offset=0 addr=cc000000 size=4 state=unavailable"
    );
    assert_eq!(
        lines[3],
        "12 ram at=817f0340 base=r9 offset=0 addr=817ffffc size=8 state=unavailable"
    );
    assert!(lines[4].contains(" at=817f0344 "), "{trace}");
    assert_eq!(lines[5], "12 ram at=817f0344 base=r3 offset=-4 addr=c0004000 size=8 state=read data=deadbeefaabbccdd");
}

#[test]
fn guest_ipc_resumes_a_staged_nand_save_through_a_machine_checkpoint() {
    let request = guest_ipc_request;
    const PATH: u32 = 0x5100;
    const FS_PATH: u32 = 0x5110;
    const DATA: u32 = 0x5200;
    const STATS: u32 = 0x5300;
    const RENAME_PATHS: u32 = 0x5400;
    const ATTRIBUTES: u32 = 0x5500;
    const SAVE: u32 = 0x8000;
    const SAVE_LEN: u32 = 0x4001;
    const OPEN: u32 = 1;
    const CLOSE: u32 = 2;
    const READ: u32 = 3;
    const WRITE: u32 = 4;
    const IOCTL: u32 = 6;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-nand");
    let file = fixture.0.join("guest-nand/tmp/sys/save");
    let moved = fixture.0.join("guest-nand/slot/save");
    fs::create_dir(moved.parent().unwrap()).unwrap();
    system
        .mem
        .ram_mut(FS_PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/fs\0");
    let fs = request(&mut system, OPEN, 0, &[FS_PATH, 0]);
    assert_eq!(fs, 0);
    let create = |system: &mut System, opcode, name: &[u8]| {
        let record = system.mem.ram_mut(ATTRIBUTES, 0x4c).unwrap();
        record.fill(0);
        record[6..6 + name.len()].copy_from_slice(name);
        record[0x46..0x49].fill(3);
        request(system, IOCTL, fs, &[opcode, ATTRIBUTES, 0x4c, 0, 0])
    };
    assert_eq!(create(&mut system, 3, b"/tmp/sys\0"), 0);
    assert_eq!(create(&mut system, 9, b"/tmp/sys/save\0"), 0);
    system
        .mem
        .ram_mut(PATH, 14)
        .unwrap()
        .copy_from_slice(b"/tmp/sys/save\0");
    let seed = request(&mut system, OPEN, 0, &[PATH, 2]);
    assert_eq!(seed, 1);
    system.mem.ram_mut(DATA, 3).unwrap().copy_from_slice(b"old");
    assert_eq!(request(&mut system, WRITE, seed, &[DATA, 3]), 3);
    assert_eq!(request(&mut system, CLOSE, seed, &[]), 0);

    system
        .mem
        .ram_mut(RENAME_PATHS, 14)
        .unwrap()
        .copy_from_slice(b"/tmp/sys/save\0");
    system
        .mem
        .ram_mut(RENAME_PATHS + 64, 11)
        .unwrap()
        .copy_from_slice(b"/slot/save\0");
    let mut save = vec![0x5a; SAVE_LEN as usize];
    save[..3].copy_from_slice(b"new");
    system
        .mem
        .ram_mut(SAVE, save.len())
        .unwrap()
        .copy_from_slice(&save);

    let read_only = request(&mut system, OPEN, 0, &[PATH, 1]);
    let writer = request(&mut system, OPEN, 0, &[PATH, 3]);
    assert_eq!((read_only, writer), (1, 2));
    let mut attributes = [0; 0x4c];
    attributes[..6].copy_from_slice(&[0, 0, 0x10, 0, 0, 7]);
    attributes[6..20].copy_from_slice(b"/tmp/sys/save\0");
    attributes[0x46..0x4a].copy_from_slice(&[3, 1, 0, 2]);
    system
        .mem
        .ram_mut(ATTRIBUTES, attributes.len())
        .unwrap()
        .copy_from_slice(&attributes);
    assert_eq!(
        request(&mut system, IOCTL, fs, &[5, ATTRIBUTES, 0x4c, 0, 0]),
        0
    );
    let stats = |system: &mut System| {
        assert_eq!(request(system, IOCTL, fs, &[2, 0, 0, STATS, 28]), 0);
        std::array::from_fn::<_, 7, _>(|i| system.mem.read_u32(STATS + 4 * i as u32).unwrap())
    };
    let [size, free, used, bad, reserved, free_inodes, used_inodes] = stats(&mut system);
    assert_eq!(size, 0x4000);
    assert_eq!(free + used + bad + reserved, 0x7ec0);
    assert_eq!(
        request(&mut system, WRITE, writer, &[SAVE, SAVE_LEN]),
        SAVE_LEN
    );
    assert_eq!(fs::read(&file).unwrap(), b"old");

    let mut resumed = fixture.boot("guest-nand");
    assert_eq!(fs::read(&file).unwrap(), b"old");
    resumed.load_state(system.save_state()).unwrap();
    assert_eq!(create(&mut resumed, 3, b"/tmp/sys\0") as i32, -105);
    let pending = [
        size,
        free - 1,
        used + 1,
        bad,
        reserved,
        free_inodes,
        used_inodes,
    ];
    assert_eq!(stats(&mut resumed), pending);
    let rename = [8, RENAME_PATHS, 128, 0, 0];
    assert_eq!(request(&mut resumed, IOCTL, fs, &rename) as i32, -111);
    assert_eq!(
        request(&mut resumed, WRITE, read_only, &[DATA, 1]) as i32,
        -102
    );
    assert_eq!(request(&mut resumed, READ, read_only, &[DATA + 8, 3]), 3);
    assert_eq!(resumed.mem.ram(DATA + 8, 3).unwrap(), b"new");
    assert_eq!(request(&mut resumed, CLOSE, writer, &[]), 0);
    assert_eq!(fs::read(&file).unwrap(), save);
    assert_eq!(stats(&mut resumed), pending);
    assert_eq!(request(&mut resumed, CLOSE, read_only, &[]), 0);
    assert_eq!(request(&mut resumed, IOCTL, fs, &rename), 0);
    assert!(!file.exists());
    let get = [6, RENAME_PATHS + 64, 64, ATTRIBUTES, 0x4c];
    assert_eq!(request(&mut resumed, IOCTL, fs, &get), 0);
    let attributes = resumed.mem.ram(ATTRIBUTES, 0x4a).unwrap();
    assert_eq!(&attributes[..6], &[0, 0, 0x10, 0, 0, 7]);
    assert_eq!(&attributes[6..17], b"/slot/save\0");
    assert_eq!(&attributes[0x46..0x4a], &[3, 1, 0, 2]);
    let moved_handle = request(&mut resumed, OPEN, 0, &[RENAME_PATHS + 64, 1]);
    assert_eq!(moved_handle, read_only);
    assert_eq!(
        request(&mut resumed, READ, moved_handle, &[SAVE, SAVE_LEN]),
        SAVE_LEN
    );
    assert_eq!(resumed.mem.ram(SAVE, save.len()).unwrap(), save);
    assert_eq!(request(&mut resumed, CLOSE, moved_handle, &[]), 0);
    assert_eq!(request(&mut resumed, CLOSE, fs, &[]), 0);
}

#[test]
fn guest_isfs_rejects_owner_changes_after_staged_and_committed_writes() {
    const FS_DEV: u32 = 0x5100;
    const PATH: u32 = 0x5200;
    const INPUT: u32 = 0x5300;
    const OUTPUT: u32 = 0x5400;
    const DATA: u32 = 0x5500;
    const OLD_OWNER: u32 = 0x1022;
    const NEW_OWNER: u32 = 0x1033;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-nand-attrs");
    let host_file = fixture.0.join("guest-nand-attrs/save");
    fs::write(&host_file, []).unwrap();
    for (address, bytes) in [
        (FS_DEV, b"/dev/fs\0".as_slice()),
        (PATH, b"/save\0".as_slice()),
        (INPUT + 6, b"/save\0".as_slice()),
        (DATA, b"payload".as_slice()),
    ] {
        system
            .mem
            .ram_mut(address, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    }
    let fs = guest_ipc_request(&mut system, 1, 0, &[FS_DEV, 0]);
    let file = guest_ipc_request(&mut system, 1, 0, &[PATH, 3]);
    assert_eq!((fs, file), (0, 1));
    let set = |system: &mut System, owner, group| {
        system.mem.write_u32(INPUT, owner).unwrap();
        system.mem.write_u16(INPUT + 4, group).unwrap();
        guest_ipc_request(system, 6, fs, &[5, INPUT, 0x4a, 0, 0]) as i32
    };
    let get = |system: &mut System| {
        assert_eq!(
            guest_ipc_request(system, 6, fs, &[6, PATH, 64, OUTPUT, 0x4a]),
            0
        );
        (
            system.mem.read_u32(OUTPUT).unwrap(),
            system.mem.read_u16(OUTPUT + 4).unwrap(),
        )
    };
    assert_eq!(set(&mut system, OLD_OWNER, 7), 0);
    assert_eq!(guest_ipc_request(&mut system, 4, file, &[DATA, 7]), 7);
    assert_eq!(fs::read(&host_file).unwrap(), b"");
    assert_eq!(set(&mut system, NEW_OWNER, 8), -115);
    assert_eq!(get(&mut system), (OLD_OWNER, 7));
    let checkpoint = system.save_state();

    let mut resumed = fixture.boot("guest-nand-attrs");
    resumed.load_state(checkpoint).unwrap();
    assert_eq!(set(&mut resumed, NEW_OWNER, 8), -115);
    assert_eq!(get(&mut resumed), (OLD_OWNER, 7));
    assert_eq!(set(&mut resumed, OLD_OWNER, 9), 0);
    assert_eq!(get(&mut resumed), (OLD_OWNER, 9));
    assert_eq!(guest_ipc_request(&mut resumed, 2, file, &[]), 0);
    assert_eq!(fs::read(&host_file).unwrap(), b"payload");
    assert_eq!(set(&mut resumed, NEW_OWNER, 8), -115);
    assert_eq!(get(&mut resumed), (OLD_OWNER, 9));
}

#[test]
fn guest_ios_limits_open_descriptors_and_reuses_the_first_free_slot() {
    const DEV: u32 = 0x5100;
    const SAVE: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATS: u32 = 0x5400;
    const MISSING: u32 = 0x5500;
    const FS: u32 = 0x5600;
    const MAX: u32 = -5i32 as u32;
    const FS_MAX: u32 = -109i32 as u32;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-ios-fds");
    let file = fixture.0.join("guest-ios-fds/tmp/sys/save");
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(&file, b"old").unwrap();
    for (addr, bytes) in [
        (DEV, b"/dev/di\0".as_slice()),
        (SAVE, b"/tmp/sys/save\0".as_slice()),
        (DATA, b"new!".as_slice()),
        (MISSING, b"/missing\0".as_slice()),
        (FS, b"/dev/fs\0".as_slice()),
    ] {
        system
            .mem
            .ram_mut(addr, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    }
    let open = |system: &mut System, path, mode| guest_ipc_request(system, 1, 0, &[path, mode]);
    let close = |system: &mut System, fd| guest_ipc_request(system, 2, fd, &[]);
    assert_eq!(open(&mut system, SAVE, 3), 0);
    assert_eq!(guest_ipc_request(&mut system, 4, 0, &[DATA, 4]), 4);
    for slot in 1..16 {
        let (path, mode) = if slot == 1 { (FS, 0) } else { (SAVE, 1) };
        assert_eq!(open(&mut system, path, mode), slot);
    }
    assert_eq!(open(&mut system, SAVE, 3), FS_MAX);
    assert_eq!(open(&mut system, FS, 0), FS_MAX);
    assert_eq!(open(&mut system, MISSING, 3), FS_MAX);
    for slot in 16..24 {
        assert_eq!(open(&mut system, DEV, 0), slot);
    }
    assert_eq!(open(&mut system, DEV, 0), MAX);
    assert_eq!(open(&mut system, SAVE, 3), MAX);
    assert_eq!(open(&mut system, MISSING, 3), MAX);
    assert_eq!(fs::read(&file).unwrap(), b"old");
    assert!(!fixture.0.join("guest-ios-fds/missing").exists());
    let checkpoint = system.save_state();

    let mut restored = fixture.boot("guest-ios-fds");
    restored.load_state(checkpoint).unwrap();
    assert_eq!(open(&mut restored, DEV, 0), MAX);
    assert_eq!(
        guest_ipc_request(&mut restored, 6, 0, &[11, 0, 0, STATS, 8]),
        0
    );
    assert_eq!(restored.mem.read_u32(STATS), Ok(4));
    assert_eq!(restored.mem.read_u32(STATS + 4), Ok(4));
    assert_eq!(close(&mut restored, 16), 0);
    assert_eq!(open(&mut restored, SAVE, 1), FS_MAX);
    assert_eq!(open(&mut restored, FS, 0), FS_MAX);
    assert_eq!(close(&mut restored, 3), 0);
    assert_eq!(open(&mut restored, MISSING, 3), -106i32 as u32);
    assert_eq!(open(&mut restored, SAVE, 1), 3);
    assert_eq!(open(&mut restored, DEV, 0), 16);
    assert_eq!(open(&mut restored, DEV, 0), MAX);
    assert_eq!(guest_ipc_request(&mut restored, 3, 3, &[DATA, 4]), 4);
    assert_eq!(restored.mem.ram(DATA, 4), Some(b"new!".as_slice()));
    assert_eq!(fs::read(&file).unwrap(), b"old");
    assert_eq!(close(&mut restored, 0), 0);
    assert_eq!(fs::read(&file).unwrap(), b"new!");
    assert_eq!(open(&mut restored, DEV, 0), 0);
}

#[test]
fn guest_isfs_open_distinguishes_directories_from_missing_paths_across_checkpoint() {
    const DIRECTORY: u32 = 0x5100;
    const MISSING: u32 = 0x5200;
    const FILE: u32 = 0x5300;
    const DATA: u32 = 0x5400;
    const CHILD_OF_FILE: u32 = 0x5500;
    const INVALID: i32 = -101;
    const NOT_FOUND: i32 = -106;

    let fixture = DiscFixture::new();
    let nand = fixture.0.join("guest-nand-open-type");
    let mut system = fixture.boot("guest-nand-open-type");
    fs::create_dir(nand.join("data")).unwrap();
    let save = nand.join("data/save");
    fs::write(&save, b"save").unwrap();
    for (address, path) in [
        (DIRECTORY, b"/data\0".as_slice()),
        (MISSING, b"/data/missing\0".as_slice()),
        (FILE, b"/data/save\0".as_slice()),
        (CHILD_OF_FILE, b"/data/save/child\0".as_slice()),
    ] {
        system
            .mem
            .ram_mut(address, path.len())
            .unwrap()
            .copy_from_slice(path);
    }
    let open = |system: &mut System, path| guest_ipc_request(system, 1, 0, &[path, 1]) as i32;
    let check_errors = |system: &mut System| {
        assert_eq!(open(system, DIRECTORY), INVALID);
        assert_eq!(open(system, MISSING), NOT_FOUND);
        assert_eq!(open(system, CHILD_OF_FILE), NOT_FOUND);
    };
    check_errors(&mut system);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;

        let held = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&save)
            .unwrap();
        assert!(save.is_file());
        assert_eq!(open(&mut system, FILE), -102);
        drop(held);
        assert_eq!(fs::read(&save).unwrap(), b"save");
    }
    assert_eq!(open(&mut system, FILE), 0);
    assert_eq!(guest_ipc_request(&mut system, 3, 0, &[DATA, 2]), 2);
    assert_eq!(system.mem.ram(DATA, 2), Some(b"sa".as_slice()));

    let mut restored = fixture.boot("guest-nand-open-type");
    restored.load_state(system.save_state()).unwrap();
    for candidate in [&mut system, &mut restored] {
        check_errors(candidate);
        assert_eq!(open(candidate, FILE), 1);
        assert_eq!(guest_ipc_request(candidate, 3, 0, &[DATA, 4]), 2);
        assert_eq!(candidate.mem.ram(DATA, 2), Some(b"ve".as_slice()));
        assert_eq!(guest_ipc_request(candidate, 3, 1, &[DATA, 4]), 4);
        assert_eq!(candidate.mem.ram(DATA, 4), Some(b"save".as_slice()));
    }
}

#[test]
fn guest_isfs_createdir_enforces_the_wii_directory_depth_limit() {
    const DEVICE: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const EIGHT: &[u8] = b"/a/b/c/d/e/f/g/h";
    const NINE: &[u8] = b"/a/b/c/d/e/f/g/h/i";
    const FILE: &[u8] = b"/a/b/c/d/e/f/g/h/save";
    const IMPORTED: &[u8] = b"/legacy/a/b/c/d/e/f/g/h/i/data";
    const DEPTH: u32 = -110i32 as u32;
    let fixture = DiscFixture::new();
    let nand = fixture.0.join("guest-nand-depth");
    fs::create_dir_all(nand.join("a/b/c/d/e/f/g")).unwrap();
    fs::create_dir_all(nand.join("legacy/a/b/c/d/e/f/g/h/i")).unwrap();
    fs::write(nand.join("legacy/a/b/c/d/e/f/g/h/i/data"), b"old").unwrap();
    let mut system = fixture.boot("guest-nand-depth");
    let put = |system: &mut System, address, bytes: &[u8]| {
        assert!(system.mem.fill_ram(address, 0, 64));
        system
            .mem
            .ram_mut(address, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    };
    put(&mut system, DEVICE, b"/dev/fs");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let create = |system: &mut System, opcode, path: &[u8]| {
        assert!(system.mem.fill_ram(INPUT, 0, 0x4c));
        put(system, INPUT + 6, path);
        system.mem.ram_mut(INPUT + 0x46, 3).unwrap().fill(3);
        guest_ipc_request(system, 6, fd, &[opcode, INPUT, 0x4c, 0, 0])
    };
    assert_eq!(create(&mut system, 3, EIGHT), 0);
    assert_eq!(create(&mut system, 9, FILE), 0);
    assert!(nand.join("a/b/c/d/e/f/g/h").is_dir());
    assert!(nand.join("a/b/c/d/e/f/g/h/save").is_file());
    let journal = fixture.0.join(".hle-ios-guest-nand-depth.attrs");
    let order_before = fs::read(&journal).unwrap();
    assert_eq!(create(&mut system, 3, NINE), DEPTH);
    assert!(!nand.join("a/b/c/d/e/f/g/h/i").exists());
    assert_eq!(fs::read(&journal).unwrap(), order_before);

    put(&mut system, INPUT, IMPORTED);
    let imported = guest_ipc_request(&mut system, 1, 0, &[INPUT, 1]);
    assert_eq!(imported, 1);
    let checkpoint = system.save_state();
    let mut restored = fixture.boot("guest-nand-depth");
    restored.load_state(checkpoint).unwrap();
    assert_eq!(create(&mut restored, 3, NINE), DEPTH);
    assert_eq!(fs::read(&journal).unwrap(), order_before);
    assert_eq!(guest_ipc_request(&mut restored, 3, imported, &[DATA, 3]), 3);
    assert_eq!(restored.mem.ram(DATA, 3), Some(b"old".as_slice()));
    assert_eq!(guest_ipc_request(&mut restored, 2, imported, &[]), 0);
}

#[test]
fn guest_isfs_create_rejects_trailing_slashes_without_publishing_nodes() {
    const DEVICE: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const IMPORTED: u32 = 0x5400;
    const LEGACY_NAME: &str = "old-imported-save";

    let fixture = DiscFixture::new();
    let nand = fixture.0.join("guest-nand-create-slash");
    let journal = fixture.0.join(".hle-ios-guest-nand-create-slash.attrs");
    let mut system = fixture.boot("guest-nand-create-slash");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/fs\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let create = |system: &mut System, opcode, path: &[u8]| {
        assert!(system.mem.fill_ram(INPUT, 0, 0x4c));
        system
            .mem
            .ram_mut(INPUT + 6, path.len())
            .unwrap()
            .copy_from_slice(path);
        system.mem.ram_mut(INPUT + 0x46, 3).unwrap().fill(3);
        guest_ipc_request(system, 6, fd, &[opcode, INPUT, 0x4c, 0, 0]) as i32
    };
    assert_eq!(create(&mut system, 3, b"/save"), 0);
    fs::write(nand.join("save").join(LEGACY_NAME), b"old").unwrap();
    let legacy_path = format!("/save/{LEGACY_NAME}\0");
    system
        .mem
        .ram_mut(IMPORTED, legacy_path.len())
        .unwrap()
        .copy_from_slice(legacy_path.as_bytes());
    let imported_fd = guest_ipc_request(&mut system, 1, 0, &[IMPORTED, 1]);
    assert_eq!(imported_fd, 1);

    let before = fs::read(&journal).unwrap();
    let check_rejected = |system: &mut System| {
        assert_eq!(create(system, 3, b"/save/dir/"), -101);
        assert_eq!(create(system, 9, b"/save/file/"), -101);
        assert!(!nand.join("save/dir").exists());
        assert!(!nand.join("save/file").exists());
        assert_eq!(fs::read(&journal).unwrap(), before);
    };
    check_rejected(&mut system);

    let mut restored = fixture.boot("guest-nand-create-slash");
    restored.load_state(system.save_state()).unwrap();
    check_rejected(&mut restored);
    assert_eq!(
        guest_ipc_request(&mut restored, 3, imported_fd, &[DATA, 3]),
        3
    );
    assert_eq!(restored.mem.ram(DATA, 3), Some(b"old".as_slice()));
    assert_eq!(guest_ipc_request(&mut restored, 2, imported_fd, &[]), 0);

    assert_eq!(create(&mut restored, 3, b"/save/dir"), 0);
    // An unused slash after the NUL is outside the SDK path.
    assert_eq!(create(&mut restored, 9, b"/save/file\0/"), 0);
    assert!(nand.join("save/dir").is_dir());
    assert!(nand.join("save/file").is_file());
    assert_ne!(fs::read(&journal).unwrap(), before);
}

#[test]
fn guest_isfs_mutations_reject_invalid_paths_before_changing_saves() {
    const DEVICE: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const ATTRS: u32 = 0x5300;
    const SOURCE: &[u8] = b"/tmp/sys/save";
    const DESTINATION: &[u8] = b"/dst/save";
    const OTHER_NAME: &[u8] = b"/dst/backup";
    const NAME: &str = "guest-nand-mutation-path";

    let fixture = DiscFixture::new();
    let mut system = fixture.boot(NAME);
    let nand = fixture.0.join(NAME);
    let source = nand.join("tmp/sys/save");
    let destination = nand.join("dst/save");
    let other_name = nand.join("dst/backup");
    let journal = fixture.0.join(format!(".hle-ios-{NAME}.attrs"));
    let put = |system: &mut System, address, bytes: &[u8]| {
        system
            .mem
            .ram_mut(address, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    };
    put(&mut system, DEVICE, b"/dev/fs\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    for (opcode, name, flag) in [
        (3, b"/tmp/sys".as_slice(), 0),
        (3, b"/dst".as_slice(), 0),
        (9, SOURCE, 1),
        (9, DESTINATION, 2),
        (9, OTHER_NAME, 3),
    ] {
        assert!(system.mem.fill_ram(INPUT, 0, 0x4c));
        put(&mut system, INPUT + 6, name);
        put(&mut system, INPUT + 0x46, &[3, 3, 3, flag]);
        assert_eq!(
            guest_ipc_request(&mut system, 6, fd, &[opcode, INPUT, 0x4c, 0, 0]),
            0
        );
    }
    fs::write(&source, b"new save").unwrap();
    fs::write(&destination, b"old save").unwrap();
    fs::write(&other_name, b"backup save").unwrap();
    let before = fs::read(&journal).unwrap();
    let mutate = |system: &mut System, first: &[u8], second: Option<&[u8]>| {
        assert!(system.mem.fill_ram(INPUT, 0, 0x80));
        put(system, INPUT, first);
        let (opcode, size) = if let Some(second) = second {
            put(system, INPUT + 0x40, second);
            (8, 0x80)
        } else {
            (7, 0x40)
        };
        guest_ipc_request(system, 6, fd, &[opcode, INPUT, size, 0, 0]) as i32
    };
    let verify_no_mutation = |system: &mut System| {
        for (first, second, result) in [
            (SOURCE, Some(b"/dst/save/".as_slice()), -101),
            (b"/tmp/sys/save/".as_slice(), Some(DESTINATION), -101),
            (b"/tmp/sys/save/".as_slice(), None, -101),
            (SOURCE, Some(OTHER_NAME), -101),
            (SOURCE, Some(b"/missing/backup".as_slice()), -106),
        ] {
            assert_eq!(mutate(system, first, second), result);
            assert_eq!(fs::read(&source).unwrap(), b"new save");
            assert_eq!(fs::read(&destination).unwrap(), b"old save");
            assert_eq!(fs::read(&other_name).unwrap(), b"backup save");
            assert_eq!(fs::read(&journal).unwrap(), before);
        }
    };
    verify_no_mutation(&mut system);
    let mut restored = fixture.boot(NAME);
    restored.load_state(system.save_state()).unwrap();
    verify_no_mutation(&mut restored);

    assert_eq!(mutate(&mut restored, SOURCE, Some(DESTINATION)), 0);
    assert!(!source.exists());
    assert_eq!(fs::read(&destination).unwrap(), b"new save");
    assert_eq!(
        guest_ipc_request(&mut restored, 6, fd, &[6, INPUT + 0x40, 0x40, ATTRS, 0x4c]),
        0
    );
    assert_eq!(restored.mem.ram(ATTRS + 0x46, 4), Some(&[3, 3, 3, 1][..]));
    assert_eq!(mutate(&mut restored, DESTINATION, None), 0);
    assert!(!destination.exists());
}

#[test]
fn guest_isfs_readdir_preserves_newest_first_order_through_reopen_and_move() {
    const DEVICE: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const VECTORS: u32 = 0x5300;
    const COUNT: u32 = 0x5400;
    const NAMES: u32 = 0x5500;
    let fixture = DiscFixture::new();
    let nand = fixture.0.join("guest-nand-order");
    fs::create_dir_all(nand.join("dst")).unwrap();
    fs::create_dir(nand.join("src")).unwrap();
    for name in ["import-z", "import-a"] {
        fs::write(nand.join("dst").join(name), []).unwrap();
    }
    // NA01 has attributes and a transaction marker, with no insertion order.
    fs::write(
        fixture.0.join(".hle-ios-guest-nand-order.attrs"),
        b"NA01\0\0\0\x01\0\x0cdst/import-a\0\0\x10\0\0\0\x03\x03\x03\x02\0",
    )
    .unwrap();
    let mut system = fixture.boot("guest-nand-order");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/fs\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let write_path = |system: &mut System, addr, path: &[u8]| {
        assert!(system.mem.fill_ram(addr, 0, 64));
        system
            .mem
            .ram_mut(addr, path.len())
            .unwrap()
            .copy_from_slice(path);
    };
    let list = |system: &mut System, dir: &[u8], cap, count, expected: &[u8]| {
        write_path(system, INPUT, dir);
        system.mem.write_u32(COUNT, cap).unwrap();
        for (i, (address, size)) in [(INPUT, 64), (COUNT, 4), (NAMES, cap * 13), (COUNT, 4)]
            .into_iter()
            .enumerate()
        {
            let slot = VECTORS + 8 * i as u32;
            system.mem.write_u32(slot, address).unwrap();
            system.mem.write_u32(slot + 4, size).unwrap();
        }
        assert_eq!(guest_ipc_request(system, 7, fd, &[4, 2, 2, VECTORS]), 0);
        assert_eq!(system.mem.read_u32(COUNT), Ok(count));
        assert_eq!(system.mem.ram(NAMES, expected.len()).unwrap(), expected);
    };
    let verify_imported_attributes = |system: &mut System| {
        write_path(system, INPUT, b"/dst/import-a");
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[6, INPUT, 64, NAMES, 0x4a]),
            0
        );
        assert_eq!(system.mem.read_u8(NAMES + 0x49), Ok(2));
    };
    list(&mut system, b"/dst", 2, 2, b"import-a\0import-z\0");
    verify_imported_attributes(&mut system);

    for path in [b"/dst/z-first".as_slice(), b"/dst/a-second", b"/src/moved"] {
        assert!(system.mem.fill_ram(INPUT, 0, 0x4a));
        write_path(&mut system, INPUT + 6, path);
        system.mem.ram_mut(INPUT + 0x46, 3).unwrap().fill(3);
        assert_eq!(
            guest_ipc_request(&mut system, 6, fd, &[9, INPUT, 0x4a, 0, 0]),
            0
        );
    }
    list(&mut system, b"/dst", 2, 2, b"a-second\0z-first\0");
    write_path(&mut system, INPUT, b"/src/moved");
    write_path(&mut system, INPUT + 64, b"/dst/moved");
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[8, INPUT, 128, 0, 0]),
        0
    );
    assert!(nand.join("dst/moved").is_file());

    let checkpoint = system.save_state();
    let mut restored = fixture.boot("guest-nand-order");
    restored.load_state(checkpoint).unwrap();
    list(&mut restored, b"/src", 2, 0, b"");
    list(&mut restored, b"/dst", 2, 2, b"moved\0a-second\0");
    list(
        &mut restored,
        b"/dst",
        5,
        5,
        b"moved\0a-second\0z-first\0import-a\0import-z\0",
    );
    verify_imported_attributes(&mut restored);
}

#[test]
fn guest_isfs_readdir_only_overwrites_returned_name_windows() {
    const DEVICE: u32 = 0x5100;
    const PATH: u32 = 0x5200;
    const VECTORS: u32 = 0x5300;
    const COUNT: u32 = 0x5400;
    const NAMES: u32 = 0x5500;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-isfs-readdir");
    let nand = fixture.0.join("guest-isfs-readdir");
    fs::create_dir(nand.join("saves")).unwrap();
    fs::create_dir(nand.join("empty")).unwrap();
    for name in ["z", "beta12345678", "alpha"] {
        fs::write(nand.join("saves").join(name), []).unwrap();
    }
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/fs\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let checkpoint = system.save_state();
    let mut restored = fixture.boot("guest-isfs-readdir");
    restored.load_state(checkpoint).unwrap();
    let vectors = |system: &mut System, descriptors: &[(u32, u32)]| {
        for (index, &(addr, len)) in descriptors.iter().enumerate() {
            let slot = VECTORS + 8 * index as u32;
            system.mem.write_u32(slot, addr).unwrap();
            system.mem.write_u32(slot + 4, len).unwrap();
        }
    };
    for candidate in [&mut system, &mut restored] {
        candidate
            .mem
            .ram_mut(PATH, 7)
            .unwrap()
            .copy_from_slice(b"/saves\0");
        vectors(candidate, &[(PATH, 64), (COUNT, 4)]);
        assert_eq!(guest_ipc_request(candidate, 7, fd, &[4, 1, 1, VECTORS]), 0);
        assert_eq!(candidate.mem.read_u32(COUNT), Ok(3));
        for (capacity, count, packed, touched) in [
            (2, 2, b"alpha\0beta12345678\0".as_slice(), 19),
            (4, 3, b"alpha\0beta12345678\0z\0".as_slice(), 32),
            (4, 0, b"".as_slice(), 0),
        ] {
            if count == 0 {
                candidate
                    .mem
                    .ram_mut(PATH, 7)
                    .unwrap()
                    .copy_from_slice(b"/empty\0");
            }
            candidate.mem.write_u32(COUNT, capacity).unwrap();
            assert!(candidate.mem.fill_ram(NAMES, 0xa5, 53));
            vectors(
                candidate,
                &[(PATH, 64), (COUNT, 4), (NAMES, 13 * capacity), (COUNT, 4)],
            );
            assert_eq!(guest_ipc_request(candidate, 7, fd, &[4, 2, 2, VECTORS]), 0);
            assert_eq!(candidate.mem.read_u32(COUNT), Ok(count));
            let mut expected = [0xa5; 53];
            expected[..touched].fill(0);
            expected[..packed.len()].copy_from_slice(packed);
            assert_eq!(candidate.mem.ram(NAMES, 53).unwrap(), &expected);
        }
    }
}

#[test]
fn guest_isfs_file_stats_preserve_the_reply_and_open_cursors() {
    const PATH: u32 = 0x5100;
    const DATA: u32 = 0x5200;
    const STATS: u32 = 0x5300;
    const REPLY_ALIAS: u32 = 0xc000_5000;
    let request = guest_ipc_request;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-file-stats");
    let file = fixture.0.join("guest-file-stats/save");
    fs::write(&file, b"old").unwrap();
    system
        .mem
        .ram_mut(PATH, 6)
        .unwrap()
        .copy_from_slice(b"/save\0");
    system
        .mem
        .ram_mut(DATA, 4)
        .unwrap()
        .copy_from_slice(b"-new");
    let reader = request(&mut system, 1, 0, &[PATH, 1]);
    let writer = request(&mut system, 1, 0, &[PATH, 2]);
    assert_eq!((reader, writer), (0, 1));
    assert_eq!(request(&mut system, 3, reader, &[DATA + 4, 1]), 1);
    assert_eq!(request(&mut system, 5, writer, &[0, 2]), 3);
    assert_eq!(request(&mut system, 4, writer, &[DATA, 4]), 4);
    assert_eq!(fs::read(&file).unwrap(), b"old");

    let mut restored = fixture.boot("guest-file-stats");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        let result = request(system, 6, reader, &[11, 0, 0, REPLY_ALIAS, 8]);
        assert_eq!(system.mem.read_u32(0x5008), Ok(6)); // Original IPC command in the reply.
        assert_eq!(result as i32, -101);

        for (fd, address, capacity, offset) in [
            (reader, STATS, 8, 1u32),
            (writer, 0x8000_0000 | STATS, 12, 7),
            (reader, 0xc000_0000 | STATS, 8, 1),
        ] {
            system.mem.ram_mut(STATS, 12).unwrap().fill(0x5a);
            assert_eq!(request(system, 6, fd, &[11, 0, 0, address, capacity]), 0);
            assert_eq!(system.mem.read_u32(STATS), Ok(7));
            assert_eq!(system.mem.read_u32(STATS + 4), Ok(offset));
            assert_eq!(system.mem.ram(STATS + 8, 4), Some(&[0x5a; 4][..]));
        }
    }
    assert_eq!(request(&mut restored, 3, reader, &[DATA, 8]), 6);
    assert_eq!(restored.mem.ram(DATA, 6), Some(b"ld-new".as_slice()));
    assert_eq!(request(&mut restored, 2, reader, &[]), 0);
    assert_eq!(request(&mut restored, 2, writer, &[]), 0);
    assert_eq!(fs::read(&file).unwrap(), b"old-new");
}

#[test]
fn guest_stm_release_replies_to_the_armed_hook_before_the_caller_after_restore() {
    const IPC: u32 = 0xcd00_0000;
    const PI_CAUSE: u32 = 0xcc00_3000;
    const RESET_RELEASED: u32 = 1 << 16;
    const CODE: u32 = ACTOR + 0x300;
    const IMMEDIATE: u32 = 0x5100;
    const EVENTHOOK: u32 = 0x5140;
    const INPUT: u32 = 0x5200;
    const EVENT: u32 = 0x5220;
    const OUTPUT: u32 = 0x5240;
    const ARM: u32 = 0x5300;
    const RELEASE: u32 = 0x5340;
    const OTHER: u32 = 0x5380;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("stm-eventhook");
    for (address, path) in [
        (IMMEDIATE, b"/dev/stm/immediate\0".as_slice()),
        (EVENTHOOK, b"/dev/stm/eventhook\0".as_slice()),
    ] {
        system
            .mem
            .ram_mut(address, path.len())
            .unwrap()
            .copy_from_slice(path);
    }
    let immediate = guest_ipc_request(&mut system, 1, 0, &[IMMEDIATE, 0]);
    let eventhook = guest_ipc_request(&mut system, 1, 0, &[EVENTHOOK, 0]);
    assert_eq!([immediate, eventhook], [0, 1]);
    assert!(system.mem.fill_ram(EVENT, 0xa5, 32));
    assert!(system.mem.fill_ram(OUTPUT, 0x5a, 32));

    let signal = |system: &mut System, req, control| {
        system.cpu.pc = CODE;
        system.cpu.gpr[3..6].copy_from_slice(&[req, IPC, control]);
        system.run_slice(2, |_, _, _| true).unwrap();
        (
            system.mem.read_u32(IPC + 4).unwrap(),
            system.mem.read_u32(IPC + 8).unwrap(),
        )
    };
    let submit = |system: &mut System, req, fd, opcode, out| {
        for (i, word) in [6, 0, fd, opcode, INPUT, 0x20, out, 0x20]
            .into_iter()
            .enumerate()
        {
            system.mem.write_u32(req + 4 * i as u32, word).unwrap();
        }
        assert_eq!(signal(system, req, 1), (2, req));
    };
    let finish = |system: &mut System, req, result| {
        assert_eq!(system.mem.read_u32(req), Ok(8));
        assert_eq!(system.mem.read_u32(req + 4), Ok(result));
    };
    let reset_released =
        |system: &mut System| system.mem.read_u32(PI_CAUSE).unwrap() & RESET_RELEASED != 0;
    let set_reset = |system: &mut System, pressed| {
        system
            .hw
            .borrow_mut()
            .set_reset_button(&mut system.mem, pressed)
    };

    submit(&mut system, ARM, eventhook, 0x1000, EVENT);
    assert_eq!(signal(&mut system, ARM, 2), (0, ARM));
    assert_eq!(system.mem.read_u32(ARM), Ok(6));
    let mut restored = fixture.boot("stm-eventhook-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        submit(system, RELEASE, immediate, 0x3002, OUTPUT);
        assert_eq!(system.mem.read_u32(RELEASE), Ok(6));
        assert!(!system.hw.borrow_mut().press_power_button(&mut system.mem));
        assert_eq!(signal(system, RELEASE, 2), (4, ARM));
        finish(system, ARM, 0);
        assert_eq!(system.mem.read_u32(EVENT), Ok(0));
        assert_eq!(system.mem.ram(EVENT + 4, 28), Some([0xa5; 28].as_slice()));
        assert_eq!(signal(system, RELEASE, 4), (4, RELEASE));
        finish(system, RELEASE, 0);
        assert_eq!(signal(system, RELEASE, 4), (0, RELEASE));
        assert_eq!(system.mem.ram(OUTPUT, 32), Some([0x5a; 32].as_slice()));

        submit(system, RELEASE, immediate, 0x3002, OUTPUT);
        assert_eq!(signal(system, RELEASE, 2), (4, RELEASE));
        finish(system, RELEASE, -6i32 as u32);
        assert_eq!(signal(system, RELEASE, 4), (0, RELEASE));
        submit(system, ARM, eventhook, 0x1000, EVENT);
        assert_eq!(signal(system, ARM, 2), (0, ARM));
        submit(system, OTHER, eventhook, 0x1000, OUTPUT);
        assert_eq!(signal(system, OTHER, 2), (4, OTHER));
        finish(system, OTHER, -2i32 as u32);
        assert_eq!(signal(system, OTHER, 4), (0, OTHER));
        assert_eq!(system.mem.read_u32(ARM), Ok(6));

        assert!(reset_released(system));
        assert!(set_reset(system, true));
        assert!(!reset_released(system));
        let mut held_reset = fixture.boot("stm-reset-held");
        held_reset.load_state(system.save_state()).unwrap();
        assert!(!reset_released(&mut held_reset));
        assert_eq!(signal(&mut held_reset, ARM, 0), (4, ARM));
        finish(&mut held_reset, ARM, 0);
        assert_eq!(held_reset.mem.read_u32(EVENT), Ok(0x0002_0000));
        assert!(!set_reset(&mut held_reset, false));
        assert!(reset_released(&mut held_reset));

        assert_eq!(signal(system, ARM, 0), (4, ARM));
        finish(system, ARM, 0);
        assert_eq!(system.mem.read_u32(EVENT), Ok(0x0002_0000));
        assert_eq!(system.mem.ram(EVENT + 4, 28), Some([0xa5; 28].as_slice()));
        assert_eq!(signal(system, ARM, 4), (0, ARM));

        submit(system, ARM, eventhook, 0x1000, EVENT);
        assert_eq!(signal(system, ARM, 2), (0, ARM));
        assert!(!set_reset(system, true));
        assert_eq!(system.mem.read_u32(ARM), Ok(6));
        assert!(!set_reset(system, false));
        assert!(reset_released(system));
        assert!(system.hw.borrow_mut().press_power_button(&mut system.mem));
        assert!(!system.hw.borrow_mut().press_power_button(&mut system.mem));
        assert_eq!(signal(system, ARM, 0), (4, ARM));
        finish(system, ARM, 0);
        assert_eq!(system.mem.read_u32(EVENT), Ok(0x800));
        assert_eq!(signal(system, ARM, 4), (0, ARM));

        submit(system, ARM, eventhook, 0x1000, EVENT);
        assert_eq!(signal(system, ARM, 2), (0, ARM));
        assert_eq!(guest_ipc_request(system, 2, eventhook, &[]), 0);
        assert!(!system.hw.borrow_mut().press_power_button(&mut system.mem));
        assert_eq!(system.mem.read_u32(ARM), Ok(6));
        assert_eq!(system.mem.read_u32(EVENT), Ok(0x800));
    }
}

#[test]
fn guest_stm_shutdown_stops_after_its_ipc_reply() {
    const IPC: u32 = 0xcd00_0000;
    const CODE: u32 = ACTOR + 0x300;
    const PATH: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const OUTPUT: u32 = 0x5220;
    const REQUEST: u32 = 0x5300;

    let fixture = DiscFixture::new();
    for (name, opcode) in [("stm-shutdown", 0x2003), ("stm-idle", 0x2004)] {
        let mut system = fixture.boot(name);
        system
            .mem
            .ram_mut(PATH, 19)
            .unwrap()
            .copy_from_slice(b"/dev/stm/immediate\0");
        let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
        assert_eq!(fd, 0);
        assert!(system.mem.fill_ram(OUTPUT, 0xa5, 32));
        let malformed = [opcode, INPUT, 31, OUTPUT, 32];
        assert_eq!(
            guest_ipc_request(&mut system, 6, fd, &malformed),
            -4i32 as u32
        );
        assert!(!system.shutdown_requested());
        assert_eq!(system.mem.ram(OUTPUT, 32), Some([0xa5; 32].as_slice()));
        let running = system.save_state();

        for (i, word) in [6, 0, fd, opcode, INPUT, 32, OUTPUT, 32]
            .into_iter()
            .enumerate()
        {
            system.mem.write_u32(REQUEST + 4 * i as u32, word).unwrap();
        }
        system.mem.write_u32(CODE + 8, 0x4800_0000).unwrap(); // b .
        system.cpu.pc = CODE;
        system.cpu.gpr[3..6].copy_from_slice(&[REQUEST, IPC, 1]);
        assert!(system.run_slice(2, |_, _, _| true).unwrap());
        assert_eq!(system.mem.read_u32(IPC + 4), Ok(2));
        assert_eq!(system.mem.read_u32(REQUEST), Ok(8));
        assert_eq!(system.mem.read_u32(REQUEST + 4), Ok(0));
        assert!(!system.shutdown_requested());

        let mut restored = fixture.boot(&format!("{name}-pending"));
        restored.load_state(system.save_state()).unwrap();
        for (system, run_field) in [(&mut system, false), (&mut restored, true)] {
            assert!(!system.shutdown_requested());
            system.cpu.pc = CODE;
            system.cpu.gpr[3..6].copy_from_slice(&[REQUEST, IPC, 2]);
            if run_field {
                let limit = system.cpu.cycles + 8 * SLICE;
                system.run_field(limit).unwrap();
                assert!(system.cpu.cycles < limit);
            } else {
                assert!(!system.run_slice(2, |_, _, _| true).unwrap());
            }
            assert!(system.shutdown_requested());
            assert_eq!(system.mem.read_u32(IPC + 4), Ok(4));
            assert_eq!(system.mem.read_u32(IPC + 8), Ok(REQUEST));
            assert_eq!(system.mem.ram(OUTPUT, 32), Some([0xa5; 32].as_slice()));

            let mut stopped = fixture.boot(&format!("{name}-stopped"));
            stopped.load_state(system.save_state()).unwrap();
            assert!(stopped.shutdown_requested());
            let retired = stopped.steps;
            stopped.run_field(stopped.cpu.cycles + SLICE).unwrap();
            assert!(!stopped.run_slice(1, |_, _, _| true).unwrap());
            assert_eq!(stopped.steps, retired);
        }

        restored.load_state(running).unwrap();
        assert!(!restored.shutdown_requested());
    }
}

#[test]
fn guest_isfs_shutdown_acknowledges_without_closing_a_staged_save() {
    const PATH: u32 = 0x5100;
    const DATA: u32 = 0x5200;
    const SHUTDOWN: [u32; 5] = [0x0d, 0, 0, 0, 0];
    let request = guest_ipc_request;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-fs-shutdown");
    let file = fixture.0.join("guest-fs-shutdown/save");
    fs::write(&file, b"old").unwrap();
    for (address, bytes) in [
        (PATH, b"/dev/fs\0".as_slice()),
        (PATH + 0x20, b"/save\0".as_slice()),
        (DATA, b"staged".as_slice()),
    ] {
        system
            .mem
            .ram_mut(address, bytes.len())
            .unwrap()
            .copy_from_slice(bytes);
    }
    let fs_dev = request(&mut system, 1, 0, &[PATH, 0]);
    let writer = request(&mut system, 1, 0, &[PATH + 0x20, 3]);
    assert_eq!((fs_dev, writer), (0, 1));
    assert_eq!(request(&mut system, 4, writer, &[DATA, 6]), 6);
    assert_eq!(request(&mut system, 6, fs_dev, &SHUTDOWN) as i32, 0);
    assert_eq!(fs::read(&file).unwrap(), b"old");

    let mut restored = fixture.boot("guest-fs-shutdown");
    restored.load_state(system.save_state()).unwrap();
    assert_eq!(request(&mut restored, 6, fs_dev, &SHUTDOWN), 0);
    assert_eq!(request(&mut restored, 5, writer, &[0, 1]), 6);
    assert_eq!(request(&mut restored, 5, writer, &[0, 0]), 0);
    assert_eq!(request(&mut restored, 3, writer, &[DATA + 0x20, 6]), 6);
    assert_eq!(restored.mem.ram(DATA + 0x20, 6), Some(b"staged".as_slice()));
    assert_eq!(fs::read(&file).unwrap(), b"old");
    assert_eq!(request(&mut restored, 2, writer, &[]), 0);
    assert_eq!(request(&mut restored, 2, fs_dev, &[]), 0);
    assert_eq!(fs::read(&file).unwrap(), b"staged");
}

#[test]
fn guest_di_reports_pending_file_error_after_a_machine_checkpoint() {
    const PATH: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;
    const REGISTER_CMD: u32 = 0x5500;
    const REGISTER_OUT: u32 = 0x5600;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-error");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    assert!(system.mem.fill_ram(DATA, 0xcc, 0x20));
    system.mem.write_u32(INPUT, 0x7100_0000).unwrap();
    system.mem.write_u32(INPUT + 4, 0x20).unwrap();
    system.mem.write_u32(INPUT + 8, 0x1000).unwrap();
    let dol = fixture.0.join("sys/main.dol");
    let original = fs::read(&dol).unwrap();
    fs::write(&dol, &original[..2]).unwrap();
    let read = [0x71, INPUT, 0x20, DATA, 0x20];
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &read), 2);
    assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xcc; 0x20]);
    fs::write(dol, original).unwrap();

    for opcode in [0xe0, 0x71, 0x8d] {
        system.mem.write_u32(REGISTER_CMD, opcode << 24).unwrap();
        system.mem.write_u32(REGISTER_CMD + 4, 0x20).unwrap();
        system.mem.write_u32(REGISTER_CMD + 8, 0x1000).unwrap();
        for (address, size) in [
            (REGISTER_CMD, 12),
            (REGISTER_CMD, 0x21),
            (0x817f_ffe8, 0x20),
        ] {
            let bad = [opcode, address, size, DATA, 0x20];
            assert_eq!(guest_ipc_request(&mut system, 6, fd, &bad), 32);
            assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xcc; 0x20]);
        }
    }
    let checkpoint = system.save_state();
    let mut resumed = fixture.boot("guest-di-error-resumed");
    resumed.load_state(checkpoint).unwrap();
    let length = [0x83, INPUT, 0x20, STATUS, 4];
    let read_error = [0xe0, INPUT, 0x20, STATUS, 4];
    let immediate = [0x84, INPUT, 0x20, STATUS, 4];
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &length), 1);
    assert_eq!(resumed.mem.read_u32(STATUS), Ok(0x1000));
    for (opcode, expected) in [(0x95, 0x0000_000au32), (0x96, 0)] {
        resumed.mem.write_u32(REGISTER_CMD, opcode << 24).unwrap();
        assert!(resumed.mem.fill_ram(REGISTER_OUT, 0xcc, 0x20));
        let mut registers = [opcode, REGISTER_CMD, 0x20, REGISTER_OUT, 0x20];
        assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &registers), 1);
        assert_eq!(resumed.mem.read_u32(REGISTER_OUT), Ok(expected));
        assert_eq!(
            resumed.mem.ram(REGISTER_OUT + 4, 0x1c).unwrap(),
            &[0xcc; 0x1c]
        );

        assert!(resumed.mem.fill_ram(REGISTER_OUT, 0x55, 4));
        registers[2] = 0x1f;
        assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &registers), 32);
        registers[2] = 0x20;
        registers[4] = 3;
        assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &registers), 32);
        assert_eq!(resumed.mem.read_u32(REGISTER_OUT), Ok(0x5555_5555));
        registers[4] = 4;
        assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &registers), 1);
        assert_eq!(resumed.mem.read_u32(REGISTER_OUT), Ok(expected));
    }
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &immediate), 1);
    assert_eq!(resumed.mem.read_u32(STATUS), Ok(0));
    resumed.mem.write_u32(INPUT, 0xe000_0000).unwrap();
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &read_error), 1);
    assert_eq!(resumed.mem.read_u32(STATUS), Ok(0x0003_1100));
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &immediate), 1);
    assert_eq!(resumed.mem.read_u32(STATUS), Ok(0x0003_1100));
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &read_error), 1);
    assert_eq!(resumed.mem.read_u32(STATUS), Ok(0));
    resumed.mem.write_u32(INPUT, 0x7100_0000).unwrap();
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &read), 1);
    assert_eq!(resumed.mem.ram(DATA, 0x20).unwrap(), &[0; 0x20]);
    resumed.mem.write_u32(INPUT, 0x8d00_0000).unwrap();
    resumed.mem.write_u32(INPUT + 8, 0).unwrap();
    let unencrypted = [0x8d, INPUT, 0x20, DATA, 0x20];
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &unencrypted), 1);
    assert_eq!(resumed.mem.ram(DATA, 6).unwrap(), b"TEST00");
}

#[test]
fn guest_di_seek_clears_the_previous_error_without_copying_or_repositioning_reads() {
    const PATH: u32 = 0x5100;
    const INPUT: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;
    const DOL_WORD: u32 = 0x1000;
    const SEEK_WORD: u32 = DOL_WORD + 0x38;
    const UNRECOVERED_READ: u32 = 0x0003_1100;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-seek");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    let ioctl = |system: &mut System, opcode: u32, words: [u32; 2], out, count| {
        system.mem.write_u32(INPUT, opcode << 24).unwrap();
        system.mem.write_u32(INPUT + 4, words[0]).unwrap();
        system.mem.write_u32(INPUT + 8, words[1]).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, INPUT, 0x20, out, count])
    };
    let query = |system: &mut System, opcode| {
        assert_eq!(ioctl(system, opcode, [0; 2], STATUS, 4), 1);
        system.mem.read_u32(STATUS).unwrap()
    };

    let dol = fixture.0.join("sys/main.dol");
    let original = fs::read(&dol).unwrap();
    fs::write(&dol, &original[..2]).unwrap();
    assert!(system.mem.fill_ram(DATA, 0xcc, 0x20));
    assert_eq!(ioctl(&mut system, 0x71, [0x20, DOL_WORD], DATA, 0x20), 2);
    // Set a prior immediate result, then latch another unread error.
    assert_eq!(query(&mut system, 0xe0), UNRECOVERED_READ);
    assert_eq!(ioctl(&mut system, 0x71, [0x20, DOL_WORD], DATA, 0x20), 2);
    system.mem.write_u32(INPUT, 0xab00_0000).unwrap();
    system.mem.write_u32(INPUT + 4, SEEK_WORD).unwrap();
    for (address, size) in [(INPUT, 0x1f), (INPUT, 0x21), (0, 0x20), (0xcc00_5000, 0x20)] {
        let bad = [0xab, address, size, DATA, 0x20];
        assert_eq!(guest_ipc_request(&mut system, 6, fd, &bad), 32);
        assert_eq!(system.mem.ram(DATA, 0x20), Some(&[0xcc; 0x20][..]));
    }
    assert_eq!(query(&mut system, 0xe0), UNRECOVERED_READ);
    assert_eq!(ioctl(&mut system, 0x71, [0x20, DOL_WORD], DATA, 0x20), 2);
    fs::write(dol, original).unwrap();
    let mut restored = fixture.boot("guest-di-seek-restored");
    restored.load_state(system.save_state()).unwrap();

    for candidate in [&mut system, &mut restored] {
        // The stock SDK supplies no output buffer. An extra buffer stays untouched too.
        assert_eq!(ioctl(candidate, 0xab, [SEEK_WORD, 0], 0, 0), 1);
        assert_eq!(ioctl(candidate, 0xab, [SEEK_WORD, 0], DATA, 0x20), 1);
    }
    let mut after_seek = fixture.boot("guest-di-seek-completed-restored");
    after_seek.load_state(system.save_state()).unwrap();
    for candidate in [&mut system, &mut restored, &mut after_seek] {
        assert_eq!(candidate.mem.ram(DATA, 0x20), Some(&[0xcc; 0x20][..]));
        assert_eq!(query(candidate, 0x83), DOL_WORD);
        assert_eq!(query(candidate, 0x84), UNRECOVERED_READ);
        assert_eq!(query(candidate, 0xe0), 0);
        assert_eq!(ioctl(candidate, 0x71, [0x20, DOL_WORD], DATA, 0x20), 1);
        assert_eq!(candidate.mem.ram(DATA, 0x20), Some(&[0; 0x20][..]));
    }
}

#[test]
fn guest_di_report_key_preserves_the_retail_drive_error_across_restore() {
    const PATH: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const RESULT: u32 = 0x5300;
    const STATUS_COMMAND: u32 = 0x5400;
    const STATUS: u32 = 0x5500;
    const INVALID_COMMAND: u32 = 0x0005_2000;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-report-key");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    system.mem.write_u32(COMMAND, 0xa400_0000).unwrap();
    system.mem.write_u32(COMMAND + 4, 4).unwrap();
    system.mem.write_u32(COMMAND + 8, 0).unwrap();
    assert!(system.mem.fill_ram(RESULT, 0x5a, 0x20));
    let report_key = [0xa4, COMMAND, 0x20, RESULT, 0x20];
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &report_key), 2);
    assert_eq!(system.mem.ram(RESULT, 0x20), Some(&[0x5a; 0x20][..]));

    let mut restored = fixture.boot("guest-report-key-restored");
    restored.load_state(system.save_state()).unwrap();
    let query = |system: &mut System, opcode| {
        system.mem.write_u32(STATUS_COMMAND, opcode << 24).unwrap();
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[opcode, STATUS_COMMAND, 0x20, STATUS, 0x20]),
            1
        );
        system.mem.read_u32(STATUS).unwrap()
    };
    for system in [&mut system, &mut restored] {
        assert_eq!(query(system, 0x83), 0x20);
        assert_eq!(query(system, 0x84), 0);
        assert_eq!(query(system, 0xe0), INVALID_COMMAND);
        assert_eq!(query(system, 0x84), INVALID_COMMAND);
        assert_eq!(query(system, 0xe0), 0);
        for (input_length, output, output_length, expected) in [
            (0x1f, RESULT, 0x20, 32),
            (0x20, RESULT, 0x1f, 16),
            (0x20, RESULT + 4, 0x20, 128),
        ] {
            let args = [0xa4, COMMAND, input_length, output, output_length];
            assert_eq!(guest_ipc_request(system, 6, fd, &args), expected);
        }
        assert_eq!(query(system, 0xe0), 0);
        assert_eq!(system.mem.ram(RESULT, 0x20), Some(&[0x5a; 0x20][..]));
    }
}

#[test]
fn guest_di_capacity_read_reports_the_retail_drive_error() {
    const PATH: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;
    let fixture = DiscFixture::new();
    let mut raw = vec![0; 0x50000];
    raw[..6].copy_from_slice(b"TEST00");
    raw[0x20..0x40].fill(0x6e);
    raw[0x4ffe0..].fill(0x81);
    raw[0x40000..0x40008].copy_from_slice(&[0, 0, 0, 1, 0, 1, 0, 8]);
    raw[0x40020..0x40028].copy_from_slice(&[0, 3, 0xe0, 0, 0, 0, 0, 0]);
    for mounted_raw in [false, true] {
        if mounted_raw {
            fs::write(fixture.0.join("disc-system.bin"), &raw).unwrap();
        }
        let mut system = fixture.boot("guest-di-capacity");
        system
            .mem
            .ram_mut(PATH, 8)
            .unwrap()
            .copy_from_slice(b"/dev/di\0");
        let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
        assert_eq!(fd, 0);
        let ioctl = |system: &mut System, opcode: u32, word1, word2, out, count| {
            system.mem.write_u32(COMMAND, opcode << 24).unwrap();
            system.mem.write_u32(COMMAND + 4, word1).unwrap();
            system.mem.write_u32(COMMAND + 8, word2).unwrap();
            guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, out, count])
        };
        let query = |system: &mut System, opcode| {
            assert_eq!(ioctl(system, opcode, 0, 0, STATUS, 0x20), 1);
            system.mem.read_u32(STATUS).unwrap()
        };
        let in_range = [if mounted_raw { 0x6e } else { 0 }; 0x20];
        let last_system_block = [if mounted_raw { 0x81 } else { 0 }; 0x20];
        for offset_words in [0x460a_0000, 0x7ed4_0000] {
            assert!(system.mem.fill_ram(DATA, 0x5a, 0x40));
            assert_eq!(ioctl(&mut system, 0x8d, 0x20, offset_words, DATA, 0x20), 2);
            assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0x5a; 0x20]);
            let checkpoint = system.save_state();
            let mut restored = fixture.boot("guest-di-capacity-restored");
            restored.load_state(checkpoint).unwrap();
            for candidate in [&mut system, &mut restored] {
                for read_at in [8, offset_words] {
                    for (count, address) in [
                        (0x1f, DATA),
                        (0x20, DATA + 2),
                        (0x20, 0xc000_0000 | (DATA + 2)),
                    ] {
                        assert_eq!(ioctl(candidate, 0x8d, count, read_at, address, 0x20), 128);
                        assert_eq!(candidate.mem.ram(DATA, 0x40).unwrap(), &[0x5a; 0x40]);
                    }
                }
                for invalid in [0x1_3ff8, 0x1_4000, offset_words + 8] {
                    assert_eq!(ioctl(candidate, 0x8d, 0x40, invalid, DATA, 0x40), 32);
                    assert_eq!(candidate.mem.ram(DATA, 0x40).unwrap(), &[0x5a; 0x40]);
                }
                assert_eq!(query(candidate, 0x83), 0x20);
                assert_eq!(query(candidate, 0xe0), 0x0005_2100);
                assert_eq!(query(candidate, 0x84), 0x0005_2100);
                assert_eq!(query(candidate, 0xe0), 0);
                assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &[0x5a; 0x20]);
                assert_eq!(ioctl(candidate, 0x8d, 0x20, 0x1_3ff8, DATA, 0x20), 1);
                assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &last_system_block);
                assert_eq!(ioctl(candidate, 0x8d, 0x20, 8, DATA, 0x20), 1);
                assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &in_range);
                assert_eq!(ioctl(candidate, 0x71, 4, 0, DATA + 2, 4), 1);
                assert_eq!(candidate.mem.ram(DATA + 2, 4), Some(b"TEST".as_slice()));
            }
        }
        let verify_blocked = |system: &mut System, expected| {
            for offset_words in [0x460a_0000, 0x7ed4_0000] {
                assert_eq!(ioctl(system, 0x8d, 0x20, offset_words, DATA, 0x20), 2);
                assert_eq!(query(system, 0xe0), expected);
                assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0x5a; 0x20]);
            }
        };
        assert!(system.mem.fill_ram(DATA, 0x5a, 0x20));
        assert_eq!(query(&mut system, 0xe3), 0);
        verify_blocked(&mut system, 0x0402_0400);
        assert_eq!(ioctl(&mut system, 0x8a, 1, 0, 0, 0), 1);
        verify_blocked(&mut system, 0x0502_0401);
        assert_eq!(ioctl(&mut system, 0x70, 0, 0, DATA, 0x20), 1);
        assert_eq!(system.mem.ram(DATA, 6), Some(b"TEST00".as_slice()));
        assert_eq!(ioctl(&mut system, 0x8d, 0x20, 8, DATA, 0x20), 1);
        assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &in_range);
    }
}

#[test]
fn guest_di_stop_motor_blocks_dma_until_spinup_and_disc_id() {
    const PATH: u32 = 0x5100;
    const CMD: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;
    const VECTORS: u32 = 0x5500;
    const TMD: u32 = 0x5600;
    const ES: u32 = 0x5800;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-stop");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);

    let control = |system: &mut System, opcode: u32, word1, out, len| {
        system.mem.write_u32(CMD, opcode << 24).unwrap();
        system.mem.write_u32(CMD + 4, word1).unwrap();
        system.mem.write_u32(CMD + 8, 0).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, CMD, 0x20, out, len])
    };
    let query = |system: &mut System, opcode| {
        assert_eq!(control(system, opcode, 0, STATUS, 0x20), 1);
        system.mem.read_u32(STATUS).unwrap()
    };
    let read = |system: &mut System, opcode: u32| {
        system.mem.write_u32(CMD, opcode << 24).unwrap();
        system.mem.write_u32(CMD + 4, 0x20).unwrap();
        system.mem.write_u32(CMD + 8, 0x1000).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, CMD, 0x20, DATA, 0x20])
    };

    assert_eq!(control(&mut system, 0xa4, 0, DATA, 0x20), 2);
    assert_eq!(query(&mut system, 0xe0), 0x0005_2000);
    let legacy = system.save_state();
    assert!(system.mem.fill_ram(STATUS, 0x55, 0x20));
    assert_eq!(read(&mut system, 0x71), 1);
    assert_eq!(query(&mut system, 0xe3), 0x0005_2000);
    assert_eq!(system.mem.ram(STATUS + 4, 0x1c).unwrap(), &[0x55; 0x1c]);
    assert_eq!(query(&mut system, 0x83), 0x1000);
    assert_eq!(query(&mut system, 0x88), 2);
    assert!(system.mem.fill_ram(DATA, 0xcc, 0x20));
    assert_eq!(read(&mut system, 0x71), 2);
    assert_eq!(system.mem.ram(DATA, 0x20).unwrap(), &[0xcc; 0x20]);

    let stopped = system.save_state();
    system.load_state(legacy).unwrap();
    assert!(system.mem.fill_ram(STATUS, 0x55, 0x20));
    assert_eq!(control(&mut system, 0xe3, 0, STATUS, 3), 128);
    assert_eq!(system.mem.read_u32(STATUS), Ok(0x5555_5555));
    assert_eq!(read(&mut system, 0x71), 1);
    let mut restored = fixture.boot("guest-di-stop-restored");
    for candidate in [&mut system, &mut restored] {
        candidate.load_state(stopped.clone()).unwrap();
        assert_eq!(query(candidate, 0xe0), 0x0402_0400);
        assert_eq!(query(candidate, 0x84), 0x0402_0400);
        assert_eq!(query(candidate, 0xe0), 0x0400_0000);
        for opcode in [0x70, 0x8d] {
            assert_eq!(control(candidate, opcode, 0x20, DATA, 0x20), 2);
            assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &[0xcc; 0x20]);
            assert_eq!(query(candidate, 0xe0), 0x0402_0400);
        }

        assert_eq!(control(candidate, 0x8a, 0, 0, 0), 1);
        assert_eq!(query(candidate, 0xe0), 0x0200_0000);
        assert_eq!(control(candidate, 0x70, 0, DATA, 0x20), 2);
        assert_eq!(query(candidate, 0xe0), 0x0206_2800);
        assert_eq!(control(candidate, 0x8a, 1, 0, 0), 1);
        assert_eq!(control(candidate, 0x8d, 0x20, DATA, 0x20), 2);
        assert_eq!(query(candidate, 0xe0), 0x0502_0401);
        assert_eq!(control(candidate, 0x70, 0, DATA, 0x20), 1);
        assert_eq!(candidate.mem.ram(DATA, 6), Some(b"TEST00".as_slice()));
        assert_eq!(query(candidate, 0xe0), 0);
        assert_eq!(read(candidate, 0x71), 32);

        candidate.mem.write_u32(CMD, 0x8b00_0000).unwrap();
        candidate.mem.write_u32(CMD + 4, 0).unwrap();
        for (index, (addr, size)) in [(CMD, 0x20), (0, 0), (0, 0), (TMD, 0x18c), (ES, 4)]
            .into_iter()
            .enumerate()
        {
            let entry = VECTORS + 8 * index as u32;
            candidate.mem.write_u32(entry, addr).unwrap();
            candidate.mem.write_u32(entry + 4, size).unwrap();
        }
        assert_eq!(
            guest_ipc_request(candidate, 7, fd, &[0x8b, 3, 2, VECTORS]),
            1
        );
        assert_eq!(read(candidate, 0x71), 1);
        assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &[0; 0x20]);
    }
}

#[test]
fn guest_di_audio_buffer_config_only_succeeds_before_the_next_disc_read() {
    const PATH: u32 = 0x5100;
    const CMD: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-audio-config");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    let control = |system: &mut System, opcode: u32, words: [u32; 2], out, len| {
        system.mem.write_u32(CMD, opcode << 24).unwrap();
        system.mem.write_u32(CMD + 4, words[0]).unwrap();
        system.mem.write_u32(CMD + 8, words[1]).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, CMD, 0x20, out, len])
    };
    let error = |system: &mut System| {
        assert_eq!(control(system, 0xe0, [0, 0], STATUS, 0x20), 1);
        system.mem.read_u32(STATUS).unwrap()
    };
    let configure = |system: &mut System, result, immediate| {
        assert!(system.mem.fill_ram(STATUS, 0x55, 0x20));
        assert_eq!(control(system, 0xe4, [1, 4], STATUS, 0x20), result);
        assert_eq!(system.mem.read_u32(STATUS).unwrap(), immediate);
        assert_eq!(system.mem.ram(STATUS + 4, 0x1c).unwrap(), &[0x55; 0x1c]);
    };

    // Mounted fast boot already models a drive that has read disc data.
    configure(&mut system, 2, 0);
    assert_eq!(error(&mut system), 0x0005_2402);
    assert_eq!(control(&mut system, 0xe3, [0, 0], STATUS, 0x20), 1);
    configure(&mut system, 2, 0x0005_2402);
    assert_eq!(error(&mut system), 0x0402_0400);
    assert_eq!(control(&mut system, 0x8a, [1, 0], 0, 0), 1);
    configure(&mut system, 2, 0x0402_0400);
    let no_disc_id = error(&mut system);
    assert_eq!(no_disc_id, 0x0502_0401);
    assert_eq!(control(&mut system, 0x70, [0, 0], DATA, 0x20), 1);
    assert_eq!(system.mem.ram(DATA, 6), Some(b"TEST00".as_slice()));

    let mut restored = fixture.boot("guest-di-audio-config-restored");
    restored.load_state(system.save_state()).unwrap();
    for (candidate, next_read, words) in [
        (&mut system, 0x70, [0, 0]),
        (&mut restored, 0x8d, [0x20, 0x1000]),
    ] {
        configure(candidate, 1, no_disc_id);
        configure(candidate, 1, no_disc_id);
        assert_eq!(error(candidate), 0);
        assert_eq!(control(candidate, next_read, words, DATA, 0x20), 1);
        configure(candidate, 2, 0);
        assert_eq!(error(candidate), 0x0005_2402);
        assert_eq!(error(candidate), 0);
    }

    // An explicit reset also restarts a drive that already read disc data.
    configure(&mut system, 2, 0);
    assert_eq!(control(&mut system, 0x8a, [1, 0], 0, 0), 1);
    restored.load_state(system.save_state()).unwrap();
    for candidate in [&mut system, &mut restored] {
        assert_eq!(error(candidate), 0x0500_0000);
        assert!(candidate.mem.fill_ram(DATA, 0x5a, 0x40));
        assert_eq!(control(candidate, 0x71, [0x20, 0], DATA, 0x20), 32);
        assert_eq!(control(candidate, 0x8d, [0x40, 0], DATA, 0x40), 2);
        assert_eq!(control(candidate, 0x70, [0, 0], DATA + 2, 0x1f), 16);
        for address in [DATA + 2, 0xc000_0000 | (DATA + 2)] {
            assert_eq!(control(candidate, 0x70, [0, 0], address, 0x20), 128);
            assert_eq!(candidate.mem.ram(DATA, 0x40).unwrap(), &[0x5a; 0x40]);
        }
        assert_eq!(control(candidate, 0x83, [0, 0], STATUS, 4), 1);
        assert_eq!(candidate.mem.read_u32(STATUS), Ok(0x40));
        assert_eq!(error(candidate), no_disc_id);

        assert_eq!(control(candidate, 0x70, [0, 0], DATA, 0x20), 1);
        let mut disc_id = [0; 0x20];
        disc_id[..6].copy_from_slice(b"TEST00");
        assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), disc_id);
        assert_eq!(candidate.mem.ram(DATA + 0x20, 0x20).unwrap(), &[0x5a; 0x20]);
        configure(candidate, 1, no_disc_id);
        assert_eq!(control(candidate, 0x8d, [0x20, 0x1000], DATA, 0x20), 1);
        assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &[0; 0x20]);
        configure(candidate, 2, no_disc_id);
        assert_eq!(error(candidate), 0x0005_2402);

        assert_eq!(control(candidate, 0x8a, [0, 0], 0, 0), 1);
        assert_eq!(error(candidate), 0x0200_0000);
        assert_eq!(control(candidate, 0x70, [0, 0], DATA, 0x20), 2);
        assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), &[0; 0x20]);
        assert_eq!(error(candidate), 0x0206_2800);
    }
}

#[test]
fn guest_es_enumerates_installed_ticket_views_after_checkpoint() {
    const DEVICE: u32 = 0x5100;
    const VECTORS: u32 = 0x5200;
    const TITLE: u32 = 0x5300;
    const LIMIT: u32 = 0x5320;
    const OUTPUT: u32 = 0x5400;
    const VIEW_SIZE: u32 = 0xd8;
    const INVALID: u32 = -1017i32 as u32;

    let fixture = DiscFixture::new();
    let ticket_dir = fixture.0.join("es-installed-views/ticket/00010000");
    fs::create_dir_all(&ticket_dir).unwrap();
    let title = Version::E1.title_id();
    let ticket_path = ticket_dir.join(format!("{:08x}.tik", title as u32));
    let tickets = [(0x13u8, 17u64), (0xc8, 42)].map(|(marker, ticket_id)| {
        let mut ticket = [0x71; 0x2a4];
        ticket[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
        ticket[0x1bc] = 0;
        ticket[0x1d0..].fill(marker);
        ticket[0x1d0..0x1d8].copy_from_slice(&ticket_id.to_be_bytes());
        ticket[0x1dc..0x1e4].copy_from_slice(&title.to_be_bytes());
        ticket
    });
    fs::write(&ticket_path, tickets.as_flattened()).unwrap();
    let mut system = fixture.boot("es-installed-views");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/es\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[DEVICE, 0]);
    assert_eq!(fd, 0);
    let ioctlv = |system: &mut System, opcode, inputs, vectors: &[(u32, u32)]| {
        for (index, &(addr, len)) in vectors.iter().enumerate() {
            let at = VECTORS + 8 * index as u32;
            system.mem.write_u32(at, addr).unwrap();
            system.mem.write_u32(at + 4, len).unwrap();
        }
        guest_ipc_request(system, 7, fd, &[opcode, inputs, 1, VECTORS])
    };
    let count = |system: &mut System, title| {
        system.mem.write_u64(TITLE, title).unwrap();
        assert_eq!(ioctlv(system, 0x12, 1, &[(TITLE, 8), (LIMIT, 4)]), 0);
        system.mem.read_u32(LIMIT).unwrap()
    };
    let read = |system: &mut System, size| {
        ioctlv(
            system,
            0x13,
            2,
            &[
                (0x8000_0000 | TITLE, 8),
                (LIMIT, 4),
                (0xc000_0000 | OUTPUT, size),
            ],
        )
    };
    // The mounted-disc view retains its legacy fallback when ticket.bin is absent.
    assert_eq!(
        ioctlv(&mut system, 0x1b, 1, &[(0, 0), (OUTPUT, VIEW_SIZE)]),
        0
    );
    assert_eq!(system.mem.read_u64(OUTPUT + 4), Ok(0));
    assert_eq!(count(&mut system, title), 2);
    let mut restored = fixture.boot("es-installed-views");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert!(system.mem.fill_ram(OUTPUT, 0xa5, 3 * VIEW_SIZE as usize));
        assert_eq!(read(system, 2 * VIEW_SIZE - 1), INVALID);
        assert_eq!(
            system.mem.ram(OUTPUT, 3 * VIEW_SIZE as usize),
            Some([0xa5; 648].as_slice())
        );
        system.mem.write_u32(LIMIT, 3).unwrap();
        assert_eq!(read(system, 3 * VIEW_SIZE), 0);
        for (i, ticket) in tickets.iter().enumerate() {
            let at = OUTPUT + VIEW_SIZE * i as u32;
            assert_eq!(system.mem.read_u32(at), Ok(0));
            assert_eq!(system.mem.ram(at + 4, 0xd4), Some(&ticket[0x1d0..]));
        }
        assert_eq!(
            system.mem.ram(OUTPUT + 2 * VIEW_SIZE, 0xd8),
            Some([0xa5; 216].as_slice())
        );
        system.mem.write_u32(LIMIT, 1).unwrap();
        assert!(system.mem.fill_ram(OUTPUT, 0xa5, 2 * VIEW_SIZE as usize));
        assert_eq!(read(system, VIEW_SIZE), 0);
        assert_eq!(system.mem.ram(OUTPUT + 4, 0xd4), Some(&tickets[0][0x1d0..]));
        assert_eq!(
            system.mem.ram(OUTPUT + VIEW_SIZE, 0xd8),
            Some([0xa5; 216].as_slice())
        );
        assert_eq!(count(system, title + 1), 0);
        system.mem.write_u32(LIMIT, 1).unwrap();
        assert!(system.mem.fill_ram(OUTPUT, 0xa5, 0xd8));
        assert_eq!(read(system, VIEW_SIZE), 0);
        assert_eq!(system.mem.ram(OUTPUT, 0xd8), Some([0xa5; 216].as_slice()));
    }
    let truncated = &tickets.as_flattened()[..2 * 0x2a4 - 1];
    fs::write(&ticket_path, truncated).unwrap();
    assert_eq!(count(&mut restored, title), 0);
    let mut mismatched = tickets;
    mismatched[1][0x1dc..0x1e4].copy_from_slice(&(title + 1).to_be_bytes());
    fs::write(&ticket_path, mismatched.as_flattened()).unwrap();
    restored.mem.write_u32(LIMIT, 1).unwrap();
    assert_eq!(read(&mut restored, VIEW_SIZE), 0);
    assert_eq!(restored.mem.ram(OUTPUT, 0xd8), Some([0xa5; 216].as_slice()));
    assert_eq!(count(&mut restored, title), 0);
}

#[test]
fn guest_es_home_query_checks_payloads_and_restores_three_open_contexts() {
    const DEVICE: u32 = 0x5100;
    const VECTORS: u32 = 0x5200;
    const TITLE: u32 = 0x5300;
    const HOME: u32 = 0x5320;
    const INVALID: u32 = -1017i32 as u32;
    const EXHAUSTED: u32 = -1016i32 as u32;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("es-title-home");
    system
        .mem
        .ram_mut(DEVICE, 8)
        .unwrap()
        .copy_from_slice(b"/dev/es\0");
    let open = |system: &mut System| guest_ipc_request(system, 1, 0, &[DEVICE, 0]);
    assert_eq!(
        [open(&mut system), open(&mut system), open(&mut system)],
        [0, 1, 2]
    );

    let vector = |system: &mut System, index: u32, address, length| {
        system.mem.write_u32(VECTORS + 8 * index, address).unwrap();
        system
            .mem
            .write_u32(VECTORS + 8 * index + 4, length)
            .unwrap();
    };
    let get_title = |system: &mut System, fd, size| {
        vector(system, 0, 0xc000_0000 | TITLE, size);
        guest_ipc_request(system, 7, fd, &[0x20, 0, 1, VECTORS])
    };
    assert!(system.mem.fill_ram(TITLE, 0xa5, 8));
    assert_eq!(get_title(&mut system, 1, 7), INVALID);
    assert_eq!(system.mem.ram(TITLE, 8), Some([0xa5; 8].as_slice()));
    assert_eq!(
        guest_ipc_request(&mut system, 7, 1, &[0x20, 1, 1, VECTORS]),
        INVALID
    );
    assert_eq!(get_title(&mut system, 1, 8), 0);
    assert_eq!(system.mem.read_u64(TITLE), Ok(Version::E1.title_id()));

    let get_home = |system: &mut System, fd, input, output, size| {
        vector(system, 0, 0x8000_0000 | TITLE, input);
        vector(system, 1, output, size);
        guest_ipc_request(system, 7, fd, &[0x1d, 1, 1, VECTORS])
    };
    let verify_home = |system: &mut System, fd, expected: &[u8]| {
        for size in [0x1e, 0x20] {
            assert!(system.mem.fill_ram(HOME, 0x5a, 32));
            assert_eq!(get_home(system, fd, 8, HOME, size), 0);
            assert_eq!(system.mem.ram(HOME, 30), Some(expected));
            assert_eq!(system.mem.ram(HOME + 30, 2), Some([0x5a; 2].as_slice()));
        }
    };
    assert!(system.mem.fill_ram(HOME, 0x5a, 32));
    assert_eq!(get_home(&mut system, 1, 7, HOME, 30), INVALID);
    assert_eq!(get_home(&mut system, 1, 8, HOME, 29), INVALID);
    assert_eq!(get_home(&mut system, 1, 8, 0xc000_5004, 30), INVALID);
    assert_eq!(system.mem.ram(HOME, 32), Some([0x5a; 32].as_slice()));
    verify_home(&mut system, 1, b"/title/00010000/534d4e45/data\0");
    assert_eq!(open(&mut system), EXHAUSTED);

    let mut restored = fixture.boot("es-title-home-restored");
    restored.load_state(system.save_state()).unwrap();
    assert_eq!(open(&mut restored), EXHAUSTED);
    assert_eq!(guest_ipc_request(&mut restored, 2, 1, &[]), 0);
    assert_eq!(get_title(&mut restored, 1, 8), -4i32 as u32);
    assert_eq!(open(&mut restored), 1);
    assert_eq!(get_title(&mut restored, 1, 8), 0);
    restored
        .mem
        .write_u64(TITLE, 0x0000_0001_0000_0002)
        .unwrap();
    verify_home(&mut restored, 1, b"/title/00000001/00000002/data\0");
    assert_eq!(open(&mut restored), EXHAUSTED);
}

#[test]
fn guest_ipc_reads_disc_partition_metadata_through_di_and_es() {
    const PATH: u32 = 0x5100;
    const DISC_ID: u32 = 0x5200;
    const COMMAND: u32 = 0x5300;
    const VECTORS: u32 = 0x5400;
    const TMD: u32 = 0x5500;
    const ES_STATUS: u32 = 0x5800;
    const VIEW_SIZE: u32 = 0x5810;
    const VIEW: u32 = 0x5900;
    const TMD_LEN: u32 = 0x208;

    let fixture = DiscFixture::new();
    let mut tmd = [0x5a; TMD_LEN as usize];
    tmd[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
    tmd[0x18c..0x194].copy_from_slice(&Version::E1.title_id().to_be_bytes());
    tmd[0x1dc..0x1e0].copy_from_slice(&[0x12, 0x34, 0, 1]);
    tmd[0x1e4..0x1f4].fill(0x6b);
    fs::write(fixture.0.join("tmd.bin"), tmd).unwrap();
    let mut ticket = [0x45; 0x2a4];
    ticket[..4].copy_from_slice(&0x0001_0001u32.to_be_bytes());
    ticket[0x1bc] = 0;
    ticket[0x1dc..0x1e4].copy_from_slice(&Version::E1.title_id().to_be_bytes());
    fs::write(fixture.0.join("ticket.bin"), ticket).unwrap();
    let mut system = fixture.boot("guest-di");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    system.mem.write_u32(COMMAND, 0x7000_0000).unwrap();
    assert!(system.mem.fill_ram(DISC_ID, 0x7e, 0x24));
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[0x70, COMMAND, 0x20, DISC_ID, 31]),
        16
    );
    assert_eq!(system.mem.ram(DISC_ID, 0x24).unwrap(), &[0x7e; 0x24]);
    assert_eq!(
        guest_ipc_request(&mut system, 6, fd, &[0x70, COMMAND, 0x20, DISC_ID, 0x24]),
        1
    );
    assert_eq!(system.mem.ram(DISC_ID, 6).unwrap(), b"TEST00");
    assert_eq!(system.mem.ram(DISC_ID + 32, 4).unwrap(), &[0x7e; 4]);

    let read = [0x71, COMMAND, 0x20, DISC_ID, 4];
    system.mem.write_u32(COMMAND + 4, 4).unwrap();
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &read), 1);
    assert_eq!(system.mem.ram(DISC_ID, 4).unwrap(), b"TEST");
    let close = [0x8c, COMMAND, 0x20, 0, 0];
    system.mem.write_u32(COMMAND, 0x8c00_0000).unwrap();
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &close), 1);
    let mut resumed = fixture.boot("guest-di-resumed");
    resumed.load_state(system.save_state()).unwrap();
    assert!(resumed.mem.fill_ram(DISC_ID, 0x7e, 4));
    assert_eq!(guest_ipc_request(&mut resumed, 6, fd, &read), 32);
    assert_eq!(resumed.mem.ram(DISC_ID, 4).unwrap(), &[0x7e; 4]);
    let mut system = resumed;

    system.mem.write_u32(COMMAND, 0x8b00_0000).unwrap();
    for (index, (address, length)) in [(COMMAND, 32), (0, 0), (0, 0), (TMD, 0x210), (ES_STATUS, 3)]
        .into_iter()
        .enumerate()
    {
        system
            .mem
            .write_u32(VECTORS + 8 * index as u32, address)
            .unwrap();
        system
            .mem
            .write_u32(VECTORS + 8 * index as u32 + 4, length)
            .unwrap();
    }
    assert!(system.mem.fill_ram(TMD, 0x7e, 0x210));
    assert!(system.mem.fill_ram(ES_STATUS, 0x7e, 4));
    let command = [0x8b, 3, 2, VECTORS];
    assert_eq!(guest_ipc_request(&mut system, 7, fd, &command), 128);
    assert_eq!(system.mem.ram(TMD, 0x210).unwrap(), &[0x7e; 0x210]);
    assert_eq!(system.mem.ram(ES_STATUS, 4).unwrap(), &[0x7e; 4]);
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &read), 32);
    system.mem.write_u32(VECTORS + 36, 4).unwrap();
    assert_eq!(guest_ipc_request(&mut system, 7, fd, &command), 1);
    assert_eq!(system.mem.ram(TMD, tmd.len()).unwrap(), &tmd);
    assert_eq!(system.mem.ram(TMD + TMD_LEN, 8).unwrap(), &[0x7e; 8]);
    assert_eq!(system.mem.read_u32(ES_STATUS), Ok(0));
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &read), 1);
    assert_eq!(system.mem.ram(DISC_ID, 4).unwrap(), b"TEST");
    assert_eq!(guest_ipc_request(&mut system, 2, fd, &[]), 0);

    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/es\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    let set_vectors = |system: &mut System, vectors: &[(u32, u32)]| {
        for (index, &(address, length)) in vectors.iter().enumerate() {
            let slot = VECTORS + index as u32 * 8;
            system.mem.write_u32(slot, address).unwrap();
            system.mem.write_u32(slot + 4, length).unwrap();
        }
    };
    set_vectors(&mut system, &[(0, 0), (VIEW_SIZE, 4)]);
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[0x19, 1, 1, VECTORS]),
        0
    );
    assert_eq!(system.mem.read_u32(VIEW_SIZE), Ok(0x6c));
    set_vectors(&mut system, &[(TMD, TMD_LEN), (VIEW_SIZE, 4), (VIEW, 0x6c)]);
    assert!(system.mem.fill_ram(VIEW, 0x7e, 0x70));
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[0x1a, 2, 1, VECTORS]),
        0
    );
    assert_eq!(system.mem.ram(VIEW, 0xc).unwrap(), &[0x5a; 0xc]);
    assert_eq!(system.mem.read_u64(VIEW + 0xc), Ok(Version::E1.title_id()));
    assert_eq!(system.mem.ram(VIEW + 0x14, 0x44).unwrap(), &[0x5a; 0x44]);
    assert_eq!(system.mem.ram(VIEW + 0x58, 4).unwrap(), &[0x12, 0x34, 0, 1]);
    assert_eq!(system.mem.ram(VIEW + 0x5c, 16).unwrap(), &[0x6b; 16]);
    assert_eq!(system.mem.ram(VIEW + 0x6c, 4).unwrap(), &[0x7e; 4]);
    set_vectors(&mut system, &[(0, 0), (VIEW, 0xd8)]);
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[0x1b, 1, 1, VECTORS]),
        0
    );
    assert_eq!(system.mem.ram(VIEW, 4).unwrap(), &[0; 4]);
    assert_eq!(system.mem.ram(VIEW + 4, 0xd4).unwrap(), &ticket[0x1d0..]);
    assert_eq!(guest_ipc_request(&mut system, 2, fd, &[]), 0);
}

#[test]
fn guest_di_inquiry_and_disc_id_reject_bad_command_records_before_dma() {
    const PATH: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const DATA: u32 = 0x5300;
    const STATUS: u32 = 0x5400;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-dma-command-record");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    let ioctl = |system: &mut System, opcode, word1, output, size| {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        system.mem.write_u32(COMMAND + 4, word1).unwrap();
        guest_ipc_request(system, 6, fd, &[opcode, COMMAND, 0x20, output, size])
    };
    let query = |system: &mut System, opcode| {
        assert_eq!(ioctl(system, opcode, 0, STATUS, 4), 1);
        system.mem.read_u32(STATUS).unwrap()
    };

    assert_eq!(ioctl(&mut system, 0xe3, 0, STATUS, 4), 1);
    assert_eq!(ioctl(&mut system, 0x8a, 1, 0, 0), 1);
    assert!(system.mem.fill_ram(DATA, 0xcc, 0x40));
    assert_eq!(ioctl(&mut system, 0x8d, 0x40, DATA, 0x40), 2);
    for opcode in [0x12, 0x70] {
        system.mem.write_u32(COMMAND, opcode << 24).unwrap();
        for (address, size) in [
            (COMMAND, 0x1f),
            (COMMAND, 0x21),
            (0, 0x20),
            (0xcc00_5200, 0x20),
        ] {
            let request = [opcode, address, size, DATA, 0x20];
            assert_eq!(guest_ipc_request(&mut system, 6, fd, &request), 32);
            assert_eq!(system.mem.ram(DATA, 0x40).unwrap(), &[0xcc; 0x40]);
        }
    }

    let mut restored = fixture.boot("guest-di-dma-command-record-restored");
    restored.load_state(system.save_state()).unwrap();
    for candidate in [&mut system, &mut restored] {
        assert_eq!(query(candidate, 0x83), 0x40);
        assert_eq!(query(candidate, 0xe0), 0x0502_0401);
        assert_eq!(ioctl(candidate, 0x12, 0, DATA, 0x20), 1);
        assert_eq!(candidate.mem.read_u32(DATA), Ok(2));
        assert_eq!(candidate.mem.read_u32(DATA + 4), Ok(0x2006_0526));
        assert_eq!(candidate.mem.read_u32(DATA + 8), Ok(0x4100_0000));
        assert_eq!(candidate.mem.ram(DATA + 12, 20).unwrap(), &[0; 20]);
        assert_eq!(query(candidate, 0x83), 0x20);
        assert_eq!(query(candidate, 0xe0), 0x0500_0000);
        assert_eq!(ioctl(candidate, 0x70, 0, DATA, 0x20), 1);
        let mut disc_id = [0; 0x20];
        disc_id[..6].copy_from_slice(b"TEST00");
        assert_eq!(candidate.mem.ram(DATA, 0x20).unwrap(), disc_id);
        assert_eq!(candidate.mem.ram(DATA + 0x20, 0x20).unwrap(), &[0xcc; 0x20]);
        assert_eq!(query(candidate, 0xe0), 0);
    }
}

#[test]
fn guest_di_cover_queries_require_complete_command_records() {
    const PATH: u32 = 0x5100;
    const COMMAND: u32 = 0x5200;
    const OUT: u32 = 0x5300;

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("guest-di-cover-record");
    system
        .mem
        .ram_mut(PATH, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[PATH, 0]);
    assert_eq!(fd, 0);
    let prepare_query = |system: &mut System, opcode| {
        let word = if opcode == 0x7a { 0x7a00_0000 } else { 0 };
        system.mem.write_u32(COMMAND, word).unwrap();
    };
    let query = |system: &mut System, opcode, expected| {
        prepare_query(system, opcode);
        assert!(system.mem.fill_ram(OUT, 0xcc, 0x20));
        let full = [opcode, COMMAND, 0x20, OUT, 0x20];
        assert_eq!(guest_ipc_request(system, 6, fd, &full), 1);
        assert_eq!(system.mem.read_u32(OUT), Ok(expected));
        assert_eq!(system.mem.ram(OUT + 4, 0x1c).unwrap(), &[0xcc; 0x1c]);
    };

    assert!(system.mem.fill_ram(OUT, 0xcc, 0x20));
    for opcode in [0x7a, 0x88] {
        prepare_query(&mut system, opcode);
        for (address, size) in [(COMMAND, 0x1f), (COMMAND, 0x21), (0, 0x20)] {
            let malformed = [opcode, address, size, OUT, 0x20];
            assert_eq!(guest_ipc_request(&mut system, 6, fd, &malformed), 32);
            assert_eq!(system.mem.ram(OUT, 0x20).unwrap(), &[0xcc; 0x20]);
        }
    }
    query(&mut system, 0x7a, 0);
    query(&mut system, 0x88, 2);

    system.mem.write_u32(COMMAND, 0x8900_0000).unwrap();
    let unmask = [0x89, COMMAND, 0x20, 0, 0];
    assert_eq!(guest_ipc_request(&mut system, 6, fd, &unmask), 1);
    let mut restored = fixture.boot("guest-di-cover-record-restored");
    restored.load_state(system.save_state()).unwrap();
    query(&mut restored, 0x7a, 2);
    query(&mut restored, 0x88, 2);
}

const AX_TEST_DSP: u32 = 0xCC00_5000;
const AX_TEST_LIST: u32 = 0x8000_1000;
const AX_TEST_PB: u32 = 0x8000_2000;
const AX_TEST_OUT: u32 = 0x8000_6000;
const AX_TEST_START: u64 = 128;
const AX_TEST_PERIOD: u64 = 2_187_000; // 96 stereo frames at 32 kHz.
const AX_TEST_MASKS: u32 = 0x110;
const AX_TEST_AI_IRQ: u32 = 8;
const AX_TEST_LWZ: u32 = 0x8083_0000; // lwz r4,0(r3)
const AX_TEST_LHZ: u32 = 0xA083_0000; // lhz r4,0(r3)
const AX_TEST_STW: u32 = 0x9083_0000; // stw r4,0(r3)
const AX_TEST_STH: u32 = 0xB083_0000; // sth r4,0(r3)

fn ax_test_ppc_access(system: &mut System, op: u32, address: u32, value: u32) -> u32 {
    let code = ACTOR + 0x800;
    system.mem.write_u32(code, op).unwrap();
    system.cpu.pc = code;
    system.cpu.gpr[3] = address;
    system.cpu.gpr[4] = value;
    system.cpu.step(&mut system.mem).unwrap();
    system.cpu.gpr[4]
}

fn advance_ax_test_clock(system: &mut System, cycle: u64) {
    system.cpu.cycles = cycle;
    system.hw.borrow_mut().advance(cycle, &mut system.mem);
}

fn start_ax_ppc_dma(system: &mut System) {
    start_ax_ppc_dma_at(system, AX_TEST_START);
}

fn start_ax_ppc_dma_at(system: &mut System, start: u64) {
    const AI: u32 = 0xCD00_6C00;
    let [dsp, pb, out] = [AX_TEST_DSP, AX_TEST_PB, AX_TEST_OUT];
    let [lwz, lhz, stw, sth] = [AX_TEST_LWZ, AX_TEST_LHZ, AX_TEST_STW, AX_TEST_STH];
    let masks = AX_TEST_MASKS;
    // Set up the buses, process one voice, output to AI, and end.
    let commands: [&[u16]; 4] = [
        &[0, 0, 0],
        &[4, (pb >> 16) as u16, pb as u16],
        &[0xB, 0x8000, 0, 0, (out >> 16) as u16, out as u16],
        &[0xE],
    ];
    for (i, &word) in commands.into_iter().flatten().enumerate() {
        system
            .mem
            .write_u16(AX_TEST_LIST + 2 * i as u32, word)
            .unwrap();
    }
    ax_test_ppc_access(system, sth, dsp + 0xA, masks);
    assert_eq!(ax_test_ppc_access(system, lwz, dsp + 4, 0), 0x8071_FEED);
    ax_test_ppc_access(system, stw, AI, 0x40);
    ax_test_ppc_access(system, stw, dsp + 0x30, out);
    ax_test_ppc_access(system, sth, dsp + 0x36, 0x8000 | (hw::ax::FRAME as u32 / 8));
    advance_ax_test_clock(system, start);
    assert_eq!(
        ax_test_ppc_access(system, lhz, dsp + 0xA, 0),
        masks | AX_TEST_AI_IRQ
    );
    ax_test_ppc_access(system, sth, dsp + 0xA, masks | AX_TEST_AI_IRQ);
}

fn play_ax_ppc_dma_block(system: &mut System, block: usize) -> Vec<i16> {
    play_ax_ppc_dma_block_at(system, AX_TEST_START + block as u64 * AX_TEST_PERIOD)
}

fn play_ax_ppc_dma_block_at(system: &mut System, start: u64) -> Vec<i16> {
    play_ax_ppc_dma_commands(system, start, 0x1A)
}

fn play_ax_ppc_dma_commands(system: &mut System, start: u64, command_bytes: u16) -> Vec<i16> {
    const DSP_IRQ: u32 = 0x80;
    let dsp = AX_TEST_DSP;
    let [lwz, lhz, stw, sth] = [AX_TEST_LWZ, AX_TEST_LHZ, AX_TEST_STW, AX_TEST_STH];
    let masks = AX_TEST_MASKS;
    ax_test_ppc_access(system, stw, dsp, 0xBABE_0000 | u32::from(command_bytes));
    ax_test_ppc_access(system, stw, dsp, AX_TEST_LIST);
    advance_ax_test_clock(system, start + 1);
    assert_eq!(
        ax_test_ppc_access(system, lhz, dsp + 0xA, 0),
        masks | DSP_IRQ
    );
    ax_test_ppc_access(system, sth, dsp + 0xA, masks | DSP_IRQ);
    assert_eq!(ax_test_ppc_access(system, lwz, dsp + 4, 0), 0xDCD1_0004);
    advance_ax_test_clock(system, start + 1999);
    assert_eq!(ax_test_ppc_access(system, lhz, dsp + 0xA, 0), masks);
    advance_ax_test_clock(system, start + 2000);
    assert_eq!(
        ax_test_ppc_access(system, lhz, dsp + 0xA, 0),
        masks | DSP_IRQ
    );
    assert_eq!(ax_test_ppc_access(system, lwz, dsp + 4, 0), 0xDCD1_0002);
    ax_test_ppc_access(system, sth, dsp + 0xA, masks | DSP_IRQ);
    advance_ax_test_clock(system, start + AX_TEST_PERIOD - 1);
    assert_eq!(ax_test_ppc_access(system, lhz, dsp + 0xA, 0), masks);
    assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
    advance_ax_test_clock(system, start + AX_TEST_PERIOD);
    assert_eq!(
        ax_test_ppc_access(system, lhz, dsp + 0xA, 0),
        masks | AX_TEST_AI_IRQ
    );
    ax_test_ppc_access(system, sth, dsp + 0xA, masks | AX_TEST_AI_IRQ);
    let mut hw = system.hw.borrow_mut();
    let mut batches = hw.dsp.drain_audio();
    let batch = batches.next().unwrap();
    assert_eq!(batch.rate, 32_000);
    assert_eq!(batch.samples.len(), hw::ax::FRAME * 2);
    assert!(batches.next().is_none());
    batch.samples
}

#[test]
fn guest_ax_output_keeps_the_full_signed_pcm_range_through_dma() {
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const OUTPUT_OPCODE: u32 = AX_TEST_LIST + 12;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-pcm-rails");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(OUTPUT_OPCODE + 4, SURROUND).unwrap();
    for (record, start, step) in [(0, -32767i32, -1i16), (1, 32765, 1), (2, 17, 0), (9, -7, 0)] {
        let address = STUDIO + 6 * record;
        system.mem.write_u32(address, start as u32).unwrap();
        system.mem.write_u16(address + 4, step as u16).unwrap();
    }
    let mut restored = fixture.boot("ax-pcm-rails-restored");
    restored.load_state(system.save_state()).unwrap();
    let mut expected = [i16::MIN, i16::MAX].repeat(hw::ax::FRAME);
    expected[..4].copy_from_slice(&[-32767, 32765, i16::MIN, 32766]);
    for system in [&mut system, &mut restored] {
        for (block, opcode) in [0x0b, 0x0c].into_iter().enumerate() {
            system.mem.write_u16(OUTPUT_OPCODE, opcode).unwrap();
            let pcm = play_ax_ppc_dma_block(system, block);
            assert_eq!(&pcm[..6], &expected[..6]);
            assert_eq!(pcm, expected);
            assert_eq!(
                ax_test_ppc_access(system, AX_TEST_LWZ, AX_TEST_OUT + 4, 0),
                0x7ffe_8000
            );
            assert_eq!(system.mem.read_u32(SURROUND), Ok(17));
            let fourth_plane = SURROUND + 4 * hw::ax::FRAME as u32;
            assert_eq!(
                system.mem.read_u32(fourth_plane),
                Ok(if opcode == 0x0c { (-7i32) as u32 } else { 0 })
            );
        }
    }
}

#[test]
fn guest_ax_aux_returns_keep_32_bit_bus_wrapping_through_dma_and_restore() {
    use hw::ax::FRAME;

    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const RETURNS: u32 = 0x8000_8000;
    const SENDS: u32 = 0x8000_9000;
    const PLANES: [(i32, [i32; 2], i32); 3] = [
        (1200, [i32::MAX, -1201], 11),
        (-1700, [i32::MIN, 1705], -22),
        (3, [i32::MAX, -4], 33),
    ];

    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-aux-wrap");
    system.hw.borrow_mut().dsp.ax.aux_return = true;
    start_ax_ppc_dma(&mut system);
    let halves = |address: u32| [(address >> 16) as u16, address as u16];
    let mut commands = vec![0];
    commands.extend(halves(STUDIO));
    commands.extend([5, 0x8000]);
    commands.extend(halves(SENDS));
    commands.extend(halves(RETURNS));
    commands.extend([0x0b, 0x8000]);
    commands.extend(halves(SURROUND));
    commands.extend(halves(AX_TEST_OUT));
    commands.push(0x0e);
    for (i, &word) in commands.iter().enumerate() {
        let slot = AX_TEST_LIST + 2 * i as u32;
        ax_test_ppc_access(&mut system, AX_TEST_STH, slot, u32::from(word));
    }
    for (channel, (dry, wet, send)) in PLANES.into_iter().enumerate() {
        let record = STUDIO + 6 * channel as u32;
        ax_test_ppc_access(&mut system, AX_TEST_STW, record, dry as u32);
        ax_test_ppc_access(&mut system, AX_TEST_STW, record + 18, send as u32);
        for i in 0..FRAME {
            let address = RETURNS + 4 * (channel * FRAME + i) as u32;
            ax_test_ppc_access(&mut system, AX_TEST_STW, address, wet[i % 2] as u32);
        }
    }

    // On even frames the L/R sums wrap in opposite directions, then clip
    // to PCM rails. On odd frames they are in range. Surround stays 32-bit.
    let expected = [i16::MIN, i16::MAX, -1, 5].repeat(FRAME / 2);
    let verify = |system: &mut System, block| {
        let start = AX_TEST_START + block * AX_TEST_PERIOD;
        assert_eq!(
            play_ax_ppc_dma_commands(system, start, commands.len() as u16),
            expected
        );
        for i in 0..FRAME {
            let address = SURROUND + 4 * i as u32;
            assert_eq!(
                system.mem.read_u32(address),
                Ok([0x8000_0002, 0xffff_ffff][i % 2])
            );
            for (channel, (_, _, send)) in PLANES.into_iter().enumerate() {
                let address = SENDS + 4 * (channel * FRAME + i) as u32;
                assert_eq!(system.mem.read_u32(address), Ok(send as u32));
            }
        }
    };
    verify(&mut system, 0);
    let mut restored = fixture.boot("ax-aux-wrap-restored");
    restored.hw.borrow_mut().dsp.ax.aux_return = true;
    restored.load_state(system.save_state()).unwrap();
    verify(&mut system, 1);
    verify(&mut restored, 1);
}

#[test]
fn guest_ax_master_and_aux_volume_transitions_resume_from_saved_targets() {
    use hw::ax::FRAME;

    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const RETURNS: u32 = 0x8000_8000;
    const SENDS: u32 = 0x8000_9000;
    const PLANE: u32 = (FRAME * 4) as u32;
    let set_aux_returns = |system: &System| system.hw.borrow_mut().dsp.ax.aux_return = true;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-command-volume-ramp");
    set_aux_returns(&system);
    start_ax_ppc_dma(&mut system);
    for (plane, sample) in [32768i32, -32768, 16384, 8192].into_iter().enumerate() {
        for word in system
            .mem
            .ram_mut(RETURNS + PLANE * plane as u32, PLANE as usize)
            .unwrap()
            .as_chunks_mut::<4>()
            .0
        {
            *word = sample.to_be_bytes();
        }
    }

    let play = |system: &mut System, block: u64, aux: u16, master: u16, dpl2| {
        let address = |value: u32| [(value >> 16) as u16, value as u16];
        let mut commands = vec![0];
        commands.extend(address(STUDIO));
        if dpl2 {
            commands.extend([0x08, aux]);
            commands.extend(address(SENDS));
            commands.extend(address(SENDS + 3 * PLANE));
            for plane in 0..4 {
                commands.extend(address(RETURNS + PLANE * plane));
            }
        } else {
            commands.extend([0x05, aux]);
            commands.extend(address(SENDS));
            commands.extend(address(RETURNS));
        }
        commands.extend([if dpl2 { 0x0C } else { 0x0B }, master]);
        commands.extend(address(SURROUND));
        commands.extend(address(AX_TEST_OUT));
        commands.push(0x0E);
        for (i, &word) in commands.iter().enumerate() {
            ax_test_ppc_access(
                system,
                AX_TEST_STH,
                AX_TEST_LIST + 2 * i as u32,
                u32::from(word),
            );
        }
        play_ax_ppc_dma_commands(
            system,
            AX_TEST_START + block * AX_TEST_PERIOD,
            (2 * commands.len()) as u16,
        )
    };
    let verify = |system: &mut System, played: &[i16], gain: &dyn Fn(i32) -> (i32, i32), dpl2| {
        for (i, &stereo) in played.as_chunks::<2>().0.iter().enumerate() {
            let (aux, master) = gain(i as i32 + 1);
            let scale =
                |sample: i32| (sample * master).div_euclid(32768).clamp(-32768, 32767) as i16;
            assert_eq!(stereo, [scale(aux), scale(-aux)], "sample {i}");
            assert_eq!(
                system.mem.read_u32(SURROUND + 4 * i as u32),
                Ok((aux / 2) as u32)
            );
            if dpl2 {
                assert_eq!(
                    system.mem.read_u32(SURROUND + PLANE + 4 * i as u32),
                    Ok((aux / 4) as u32)
                );
            }
        }
    };

    // The regular aux return falls one Q15 unit per sample, starting at 32767.
    let first = play(&mut system, 0, 32672, 32768, false);
    assert_eq!(&first[..2], &[32767, -32767]);
    verify(&mut system, &first, &|i| (32768 - i, 32768), false);

    let mut restored = fixture.boot("ax-command-volume-ramp-restored");
    set_aux_returns(&restored);
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        // DPL2 reuses the saved aux target. Master falls one unit every two samples.
        let second = play(system, 1, 32768, 32720, true);
        verify(system, &second, &|i| (32672 + i, 32768 - (i + 1) / 2), true);
        // The next stereo main ramp rises from the saved half-rate target.
        let third = play(system, 2, 32768, 32768, false);
        verify(system, &third, &|i| (32768, 32720 + i / 2), false);
    }
}

#[test]
fn guest_ax_remote_depop_preserves_speaker_identity_across_checkpoint() {
    use hw::ax::{pb, FMT_PCM16};

    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const DATA: u32 = 0x8000_4000;
    const SOURCE: u32 = 0x2000;
    const REMOTE_CONTROL: u32 = 0xD8;
    const REMOTE_MIXER: u32 = 0xDA;
    const REMOTE_DPOP: u32 = 0xFA;
    const REMOTES: [u32; 4] = [0x9000_6000, 0x9000_6040, 0x9000_6080, 0x9000_60C0];
    const EXPECTED_TAILS: [i16; 8] = [-144, -108, -72, -36, -18, -54, -90, -126];
    let image = [0, 0, 0, 0, 0, 0, 0x40, 0].repeat(512);
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-remote-depop");
    assert!(system
        .hw
        .borrow_mut()
        .dsp
        .ax
        .set_remote_dsp_coefficients(Some(&image)));
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u16(AX_TEST_LIST + 24, 0x0D).unwrap();
    for (speaker, address) in REMOTES.into_iter().enumerate() {
        system
            .mem
            .write_u32(AX_TEST_LIST + 26 + 4 * speaker as u32, address)
            .unwrap();
    }
    system.mem.write_u16(AX_TEST_LIST + 42, 0x0E).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
        (pb::REMOTE, 1),
        (REMOTE_CONTROL, 0x5555),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 3),
        (pb::CUR_ADDR, SOURCE),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for i in 0..4 {
        system.mem.write_u16(DATA + 2 * i, -288i16 as u16).unwrap();
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i, -288i16 as u16)
            .unwrap();
    }
    for (i, gain) in [
        0x8000, 0x1000, 0x6000, 0x3000, 0x4000, 0x5000, 0x2000, 0x7000,
    ]
    .into_iter()
    .enumerate()
    {
        system
            .mem
            .write_u16(AX_TEST_PB + REMOTE_MIXER + 4 * i as u32, gain)
            .unwrap();
    }

    let play = |system: &mut System, block| {
        play_ax_ppc_dma_commands(system, AX_TEST_START + block * AX_TEST_PERIOD, 44)
    };
    let read_remote = |system: &System, address| {
        system
            .mem
            .ram(address, 36)
            .unwrap()
            .as_chunks::<2>()
            .0
            .iter()
            .copied()
            .map(i16::from_be_bytes)
            .collect::<Vec<_>>()
    };
    assert_eq!(play(&mut system, 0), [-288, 0].repeat(hw::ax::FRAME));
    for (speaker, address) in REMOTES.into_iter().enumerate() {
        assert_eq!(read_remote(&system, address), [EXPECTED_TAILS[speaker]; 18]);
    }

    let mut restored = fixture.boot("ax-remote-depop-restored");
    assert!(restored
        .hw
        .borrow_mut()
        .dsp
        .ax
        .set_remote_dsp_coefficients(Some(&image)));
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        let tails: [i16; 8] = std::array::from_fn(|i| {
            ax_test_ppc_access(
                system,
                AX_TEST_LHZ,
                AX_TEST_PB + REMOTE_DPOP + 2 * i as u32,
                0,
            ) as i16
        });
        assert_eq!(tails, EXPECTED_TAILS);
        // __AXDepopVoice reads four main tails then four aux tails.
        // __AXPrintStudio publishes each main/aux pair beside one another.
        for (tail, record) in tails.into_iter().zip([12, 14, 16, 18, 13, 15, 17, 19]) {
            let address = STUDIO + 6 * record;
            let step = -(tail / 18).clamp(-20, 20);
            ax_test_ppc_access(system, AX_TEST_STW, address, i32::from(tail) as u32);
            ax_test_ppc_access(system, AX_TEST_STH, address + 4, u32::from(step as u16));
        }
        ax_test_ppc_access(system, AX_TEST_STH, AX_TEST_PB + pb::RUNNING, 0);
        assert_eq!(play(system, 1), [0; hw::ax::FRAME * 2]);
        for (speaker, address) in REMOTES.into_iter().enumerate() {
            let tail = EXPECTED_TAILS[speaker];
            let expected: [i16; 18] = std::array::from_fn(|i| tail * (18 - i as i16) / 18);
            assert_eq!(read_remote(system, address), expected);
        }
    }
}

#[test]
fn guest_ax_adpcm_latches_the_next_frame_header_before_the_next_block() {
    use hw::ax::{pb, FMT_ADPCM, FRAME};

    const DATA: u32 = 0x8000_4000;
    const HEADER: u32 = DATA + 56;
    const SURROUND: u32 = 0x8000_7000;
    const START: u32 = 0x8000;
    const STOP: u32 = 0x9000;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-adpcm-header");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    let mut packed = [0x22; 64];
    for header in packed.as_chunks_mut::<8>().0 {
        header[0] = 0;
    }
    packed[56..].copy_from_slice(&[1, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33]);
    system
        .mem
        .ram_mut(DATA, 64)
        .unwrap()
        .copy_from_slice(&packed);
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::FORMAT, FMT_ADPCM),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, STOP),
        (pb::END_ADDR, START + 127),
        (pb::CUR_ADDR, START + 4),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for i in 0..4 {
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i, 2)
            .unwrap();
    }
    assert_eq!(play_ax_ppc_dma_block(&mut system, 0), [2, 0].repeat(FRAME));
    let read = |system: &mut System, offset| {
        ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0)
    };
    assert_eq!(read(&mut system, pb::CUR_ADDR + 2), START + 114);
    assert_eq!(read(&mut system, pb::PRED_SCALE), 1);
    assert_eq!(read(&mut system, pb::YN1), 2);

    let saved = system.save_state();
    let mut native = fixture.boot("ax-adpcm-header-native");
    native.hw.borrow_mut().dsp.ax.set_native_linear_adpcm(true);
    native.load_state(saved.clone()).unwrap();
    let mut legacy = fixture.boot("ax-adpcm-header-legacy");
    legacy.load_state(saved).unwrap();
    // Older checkpoints can retain an unread header at the current address.
    legacy
        .mem
        .write_u32(AX_TEST_PB + pb::CUR_ADDR, START + 112)
        .unwrap();
    legacy
        .mem
        .write_u16(AX_TEST_PB + pb::PRED_SCALE, 0)
        .unwrap();
    for system in [&mut system, &mut native] {
        ax_test_ppc_access(system, AX_TEST_STH, HEADER, 0x0333);
        assert_eq!(read(system, pb::PRED_SCALE), 1);
    }
    let mut expected = [0; FRAME * 2];
    expected[..4].copy_from_slice(&[2, 0, 2, 0]);
    for frame in &mut expected.as_chunks_mut::<2>().0[2..16] {
        *frame = [6, 0];
    }
    for system in [&mut system, &mut native, &mut legacy] {
        assert_eq!(play_ax_ppc_dma_block(system, 1), expected);
        assert_eq!(read(system, pb::CUR_ADDR + 2), STOP);
        assert_eq!(read(system, pb::RUNNING), 0);
        assert_eq!(read(system, pb::PRED_SCALE), 1);
        assert_eq!(read(system, pb::YN1), 6);
    }
    assert_eq!(native.hw.borrow().dsp.ax.native_linear_adpcm_blocks(), 1);
}

#[test]
fn guest_ax_adpcm_header_end_wraps_without_a_voice_end_exception() {
    use hw::ax::{FMT_ADPCM, FRAME, pb};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const START: u32 = 0x800c;
    const DELTAS: [i16; 4] = [2, -2, 4, -4];
    let fixture = DiscFixture::new();
    for (header_lane, loop_start) in [(0, 1), (1, 0)] {
        let mut reference = fixture.boot(&format!("ax-adpcm-header-end-{header_lane}"));
        start_ax_ppc_dma(&mut reference);
        reference
            .mem
            .write_u32(AX_TEST_LIST + 16, SURROUND)
            .unwrap();
        // A different predictor in the following header makes an extra read observable.
        reference
            .mem
            .ram_mut(DATA + 6, 4)
            .unwrap()
            .copy_from_slice(&[0x1f, 0x2e, 0x70, 0x77]);
        for (offset, value) in [
            (pb::RUNNING, 1),
            (pb::SRC_TYPE, 2),
            (pb::FORMAT, u32::from(FMT_ADPCM)),
            (pb::LOOPING, 0),
            (pb::MIXER_CONTROL + 2, 1),
            (pb::MIXER, 0x8000),
            (pb::VOL_ENV, 0x8000),
            (pb::CUR_ADDR + 2, START),
            (pb::LOOP_ADDR + 2, START),
            (pb::END_ADDR + 2, START + 4 + header_lane),
            (pb::PRED_SCALE, 0x11),
            (pb::YN1, 100),
            (pb::YN2, 99),
            (pb::COEFS + 4, 2048),
            (pb::LOOP_PRED_SCALE, 0x35),
            (pb::LOOP_YN1, 300),
            (pb::LOOP_YN2, 301),
            (pb::LAST_SAMPLES + 4, 98),
            (pb::LAST_SAMPLES + 6, 99),
        ] {
            ax_test_ppc_access(&mut reference, AX_TEST_STH, AX_TEST_PB + offset, value);
        }
        // A unit Q11 predictor carries the preceding sample. The two header
        // lanes choose different starts for the repeated three or four nibbles.
        let mut recent = 100;
        let expected: Vec<_> = [98, 99]
            .into_iter()
            .chain(
                DELTAS
                    .into_iter()
                    .chain(DELTAS[loop_start..].iter().copied().cycle())
                    .map(|delta| {
                        recent += delta;
                        recent
                    })
                    .take(2 * FRAME),
            )
            .collect();
        let check = |system: &mut System, block| {
            let read = |system: &mut System, offset| {
                ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0)
            };
            let pcm = play_ax_ppc_dma_block(system, block);
            let [start, end] = [block * FRAME, (block + 1) * FRAME];
            assert!(
                pcm.as_chunks::<2>()
                    .0
                    .iter()
                    .zip(&expected[start..end])
                    .all(|(&frame, &left)| frame == [left, 0])
            );
            assert_eq!(read(system, pb::RUNNING), 1);
            assert_eq!(read(system, pb::PRED_SCALE), 0x11);
            assert_eq!(read(system, pb::YN1) as i16, expected[end + 1]);
            assert_eq!(read(system, pb::YN2) as i16, expected[end]);
            assert_eq!(
                read(system, pb::CUR_ADDR + 2),
                START + loop_start as u32 + ((end - 4) % (4 - loop_start)) as u32
            );
        };
        check(&mut reference, 0);
        let mut native = fixture.boot(&format!("ax-adpcm-header-end-{header_lane}-restored"));
        native.hw.borrow_mut().dsp.ax.set_native_linear_adpcm(true);
        native.load_state(reference.save_state()).unwrap();
        check(&mut reference, 1);
        check(&mut native, 1);
        assert_eq!(
            native.mem.ram(AX_TEST_PB, 0x140),
            reference.mem.ram(AX_TEST_PB, 0x140)
        );
        assert_eq!(native.hw.borrow().dsp.ax.native_linear_adpcm_blocks(), 1);
    }
}

#[test]
fn guest_ax_adpcm_preserves_the_negative_rail_in_predictor_history() {
    use hw::ax::{pb, FMT_ADPCM, FRAME};

    const SOURCE: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const START: u32 = 0x8000;
    const STOP: u32 = 0x9000;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-adpcm-negative-rail");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    let mut packed = [0; 8 * 8];
    // The first sample is -8 * 4096. With predictor 1.0, zero
    // residuals retain that value until decoded sample 96.
    packed[0] = 0x0c;
    packed[1] = 0x80;
    packed[6 * 8 + 7] = 0x11;
    system
        .mem
        .ram_mut(SOURCE, packed.len())
        .unwrap()
        .copy_from_slice(&packed);
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::FORMAT, FMT_ADPCM),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
        (pb::COEFS, 0x0800),
        (pb::FRAC, 0x1234),
    ] {
        ax_test_ppc_access(
            &mut system,
            AX_TEST_STH,
            AX_TEST_PB + offset,
            u32::from(value),
        );
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, STOP),
        (pb::END_ADDR, START + 127),
        (pb::CUR_ADDR, START),
    ] {
        ax_test_ppc_access(&mut system, AX_TEST_STH, AX_TEST_PB + offset, value >> 16);
        ax_test_ppc_access(
            &mut system,
            AX_TEST_STH,
            AX_TEST_PB + offset + 2,
            value & 0xffff,
        );
    }
    let read_pb_word = |system: &mut System, offset| {
        let high = ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0);
        let low = ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset + 2, 0);
        high << 16 | low
    };
    let first = play_ax_ppc_dma_block(&mut system, 0);
    assert_eq!(read_pb_word(&mut system, pb::YN1), 0x8000_8000);
    let mut expected = [i16::MIN, 0].repeat(FRAME);
    expected[..4].fill(0);
    assert_eq!(first, expected);
    assert_eq!(read_pb_word(&mut system, pb::CUR_ADDR), START + 110);

    let mut restored = fixture.boot("ax-adpcm-negative-rail-restored");
    restored
        .hw
        .borrow_mut()
        .dsp
        .ax
        .set_native_linear_adpcm(true);
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(read_pb_word(system, pb::YN1), 0x8000_8000);
        let second = play_ax_ppc_dma_block(system, 1);
        let mut expected = [0; FRAME * 2];
        for (i, frame) in expected.as_chunks_mut::<2>().0[..18].iter_mut().enumerate() {
            // The last two nibbles of frame 7 add one each. SRC history
            // puts two samples from the previous block ahead of them.
            *frame = [
                match i {
                    0..=1 => i16::MIN,
                    2 => -32767,
                    _ => -32766,
                },
                0,
            ];
        }
        assert_eq!(second, expected);
        assert_eq!(read_pb_word(system, pb::YN1), 0x8002_8002);
        assert_eq!(
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + pb::FRAC, 0),
            0x1234
        );
        assert_eq!(
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + pb::RUNNING, 0),
            0
        );
        assert_eq!(read_pb_word(system, pb::CUR_ADDR), STOP);
    }
    assert_eq!(restored.hw.borrow().dsp.ax.native_linear_adpcm_blocks(), 1);
}

#[test]
fn guest_ax_biquad_preserves_its_negative_rail_across_checkpoint() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const SOURCE: u32 = 0x2000;
    const BIQUAD: u32 = AX_TEST_PB + pb::BIQUAD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-main-biquad-rail");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 3),
        (pb::CUR_ADDR, SOURCE),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for i in 0..4 {
        system
            .mem
            .write_u16(DATA + 2 * i, -20000i16 as u16)
            .unwrap();
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i, -20000i16 as u16)
            .unwrap();
    }
    // y[n] = 3/2 x[n] + 3/4 y[n-1].
    for (offset, value) in [(0, 1), (10, 0x6000), (16, 0x3000)] {
        ax_test_ppc_access(&mut system, AX_TEST_STH, BIQUAD + offset, value);
    }
    let read = |system: &mut System, offset| {
        ax_test_ppc_access(system, AX_TEST_LHZ, BIQUAD + offset, 0) as i16
    };
    let first = play_ax_ppc_dma_block(&mut system, 0);
    let mut expected = [i16::MIN, 0].repeat(FRAME);
    expected[0] = -30000;
    assert_eq!(first, expected);
    assert_eq!([read(&mut system, 2), read(&mut system, 4)], [-20000; 2]);
    assert_eq!([read(&mut system, 6), read(&mut system, 8)], [i16::MIN; 2]);

    let mut restored = fixture.boot("ax-main-biquad-rail-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!([read(system, 6), read(system, 8)], [i16::MIN; 2]);
        for i in 0..4 {
            ax_test_ppc_access(system, AX_TEST_STH, DATA + 2 * i, 2);
        }
        let next = play_ax_ppc_dma_block(system, 1);
        assert_eq!(&next[..6], &[i16::MIN, 0, i16::MIN, 0, -24573, 0]);
        let mut latest = -32768i32;
        let mut previous = latest;
        for (i, &sample) in next.as_chunks::<2>().0.iter().enumerate().skip(2) {
            // Two samples from the preceding block reach the filter first
            // and keep it at the negative rail. Then round 3 + 3y/4 to even.
            let numerator = 12 + 3 * latest;
            let floor = numerator.div_euclid(4);
            let remainder = numerator.rem_euclid(4);
            previous = latest;
            latest = floor + i32::from(remainder > 2 || (remainder == 2 && floor & 1 != 0));
            assert_eq!(sample, [latest as i16, 0], "sample {i}");
        }
        assert_eq!([read(system, 2), read(system, 4)], [2; 2]);
        assert_eq!(
            [read(system, 6), read(system, 8)],
            [latest as i16, previous as i16]
        );
    }
}

#[test]
fn guest_ax_low_pass_uses_signed_feedback_and_resumes_its_history() {
    use hw::ax::{pb, FMT_PCM16};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const SOURCE: u32 = 0x2000;
    const LPF: u32 = AX_TEST_PB + pb::LPF;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-main-lpf");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
        (pb::LPF, 1),
        (pb::LPF + 2, -2000i16 as u16),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 3),
        (pb::CUR_ADDR, SOURCE),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for i in 0..4 {
        system.mem.write_u16(DATA + 2 * i, 12000).unwrap();
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i, 12000)
            .unwrap();
    }
    // Main low-pass coefficients are a quarter of the input and minus half the history.
    ax_test_ppc_access(&mut system, AX_TEST_STW, LPF + 4, 0x2000_c000);
    let first = play_ax_ppc_dma_block(&mut system, 0);
    assert_eq!(&first[..6], &[4000, 0, 1000, 0, 2500, 0]);
    let verify = |pcm: &[i16], start: i32, feedback: i32| {
        let mut last = start;
        for (i, sample) in pcm.as_chunks::<2>().0.iter().enumerate() {
            last = 3000 + (feedback * last).div_euclid(2);
            assert_eq!(*sample, [last as i16, 0], "sample {i}");
        }
        last as u32
    };
    assert_eq!(verify(&first, -2000, -1), 2000);
    assert_eq!(
        ax_test_ppc_access(&mut system, AX_TEST_LHZ, LPF + 2, 0),
        2000
    );

    let mut restored = fixture.boot("ax-main-lpf-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(ax_test_ppc_access(system, AX_TEST_LHZ, LPF + 2, 0), 2000);
        ax_test_ppc_access(system, AX_TEST_STW, LPF + 4, 0x2000_4000);
        let next = play_ax_ppc_dma_block(system, 1);
        assert_eq!(&next[..6], &[4000, 0, 5000, 0, 5500, 0]);
        assert_eq!(verify(&next, 2000, 1), 5999);
        assert_eq!(ax_test_ppc_access(system, AX_TEST_LHZ, LPF + 2, 0), 5999);
        assert_eq!(
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + pb::DPOP, 0),
            5999
        );
    }
}

#[test]
fn guest_ax_ai_dma_blocks_left_follow_latched_rate_and_deadline() {
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const CONTROL: u32 = AX_TEST_DSP + 0x36;
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const BURST_32K: u64 = 182_250; // Eight stereo frames.
    const BURST_48K: u64 = 121_500;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dma-countdown");
    let left = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, LEFT, 0);
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    assert_eq!(left(&mut system), 0);
    start_ax_ppc_dma(&mut system);

    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 1200).unwrap();
    system.mem.write_u32(STUDIO + 6, -3200i32 as u32).unwrap();
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, 0xBABE_000D);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, AX_TEST_LIST);
    assert_eq!(left(&mut system), 11);
    advance_ax_test_clock(&mut system, AX_TEST_START + 1);
    assert_eq!(status(&mut system), AX_TEST_MASKS | 0x80);
    ax_test_ppc_access(&mut system, AX_TEST_STH, CSR, AX_TEST_MASKS | 0x80);
    assert_eq!(
        ax_test_ppc_access(&mut system, AX_TEST_LWZ, AX_TEST_DSP + 4, 0),
        0xDCD1_0004
    );
    advance_ax_test_clock(&mut system, AX_TEST_START + 2000);
    assert_eq!(status(&mut system), AX_TEST_MASKS | 0x80);
    assert_eq!(
        ax_test_ppc_access(&mut system, AX_TEST_LWZ, AX_TEST_DSP + 4, 0),
        0xDCD1_0002
    );
    ax_test_ppc_access(&mut system, AX_TEST_STH, CSR, AX_TEST_MASKS | 0x80);

    advance_ax_test_clock(&mut system, AX_TEST_START + BURST_32K - 1);
    assert_eq!(left(&mut system), 11);
    advance_ax_test_clock(&mut system, AX_TEST_START + BURST_32K);
    assert_eq!(left(&mut system), 10);
    // Program the next 48 kHz transfer while the current 32 kHz one runs.
    ax_test_ppc_access(&mut system, AX_TEST_STW, 0xCD00_6C00, 0);
    ax_test_ppc_access(&mut system, AX_TEST_STH, CONTROL, 0x8003);
    assert_eq!(left(&mut system), 10);
    advance_ax_test_clock(&mut system, AX_TEST_START + 6 * BURST_32K);
    assert_eq!(left(&mut system), 5);
    assert_eq!(status(&mut system), AX_TEST_MASKS);

    let checkpoint = system.save_state();
    let mut restored = fixture.boot("ax-dma-countdown-restored");
    restored.load_state(checkpoint).unwrap();
    let boundary = AX_TEST_START + AX_TEST_PERIOD;
    for system in [&mut system, &mut restored] {
        assert_eq!(left(system), 5);
        for (cycle, count) in [
            (boundary - BURST_32K - 1, 1),
            (boundary - BURST_32K, 0),
            (boundary - 1, 0),
        ] {
            advance_ax_test_clock(system, cycle);
            assert_eq!(left(system), count);
            assert_eq!(status(system), AX_TEST_MASKS);
        }
        advance_ax_test_clock(system, boundary);
        assert_eq!(left(system), 2);
        assert_eq!(status(system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        ax_test_ppc_access(system, AX_TEST_STH, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        for (offset, count) in [(BURST_48K - 1, 2), (BURST_48K, 1), (2 * BURST_48K, 0)] {
            advance_ax_test_clock(system, boundary + offset);
            assert_eq!(left(system), count);
            assert_eq!(status(system), AX_TEST_MASKS);
        }
        advance_ax_test_clock(system, boundary + 3 * BURST_48K);
        assert_eq!(left(system), 2);
        assert_eq!(status(system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        {
            let mut hw = system.hw.borrow_mut();
            let mut played = hw.dsp.drain_audio();
            for (rate, frames) in [(32_000, 96), (48_000, 24)] {
                let batch = played.next().unwrap();
                assert_eq!((batch.rate, batch.samples.len()), (rate, frames * 2));
                assert!(batch
                    .samples
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .all(|&frame| frame == [1200, -3200]));
            }
            assert!(played.next().is_none());
        }
        ax_test_ppc_access(system, AX_TEST_STH, CONTROL, 3);
        assert_eq!(left(system), 2);
    }
}

#[test]
fn guest_ai_dma_preserves_sampled_bursts_after_late_ram_writes_and_restore() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const START: u64 = 3000;
    const BURST: u64 = 182_250;
    const PCM: u32 = AX_TEST_OUT;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ai-dma-bursts");
    let fill = |system: &mut System, index: u32, word| {
        for sample in (0..32).step_by(4) {
            ax_test_ppc_access(system, AX_TEST_STW, PCM + index * 32 + sample, word);
        }
    };
    let read = |system: &mut System, address| ax_test_ppc_access(system, AX_TEST_LHZ, address, 0);
    fill(&mut system, 0, 0xff9c_000a); // first output burst [10, -100]
    fill(&mut system, 1, 0xff38_0014);
    fill(&mut system, 2, 0xfed4_001e); // third output burst [30, -300]
    ax_test_ppc_access(&mut system, AX_TEST_STW, 0xcd00_6c00, 0x40);
    ax_test_ppc_access(&mut system, AX_TEST_STH, CSR, AX_TEST_MASKS);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP + 0x30, PCM);
    ax_test_ppc_access(&mut system, AX_TEST_STH, AX_TEST_DSP + 0x36, 0x8003);
    advance_ax_test_clock(&mut system, START);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
    ax_test_ppc_access(
        &mut system,
        AX_TEST_STH,
        CSR,
        AX_TEST_MASKS | AX_TEST_AI_IRQ,
    );
    advance_ax_test_clock(&mut system, START + BURST - 1);
    assert_eq!(read(&mut system, LEFT), 2);
    advance_ax_test_clock(&mut system, START + BURST);
    assert_eq!(read(&mut system, LEFT), 1);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS);
    fill(&mut system, 0, 0xff91_000b); // too late for the first burst
    fill(&mut system, 1, 0xff2e_0015); // second output burst [21, -210]
    let checkpoint = system.save_state();
    let mut restored = fixture.boot("ai-dma-bursts-restored");
    restored.load_state(checkpoint).unwrap();
    for candidate in [&mut system, &mut restored] {
        assert_eq!(read(candidate, LEFT), 1);
        assert_eq!(candidate.mem.read_u32(PCM), Ok(0xff91_000b));
        advance_ax_test_clock(candidate, START + 2 * BURST);
        assert_eq!(read(candidate, LEFT), 0);
        assert_eq!(read(candidate, CSR), AX_TEST_MASKS);
        fill(candidate, 1, 0xff24_0016); // too late for the second burst
        advance_ax_test_clock(candidate, START + 3 * BURST - 1);
        assert_eq!(read(candidate, CSR), AX_TEST_MASKS);
        assert!(candidate.hw.borrow_mut().dsp.drain_audio().next().is_none());

        advance_ax_test_clock(candidate, START + 3 * BURST);
        assert_eq!(read(candidate, LEFT), 2);
        assert_eq!(read(candidate, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        let mut hw = candidate.hw.borrow_mut();
        let mut played = hw.dsp.drain_audio();
        let batch = played.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert_eq!(batch.samples[..16], [10, -100].repeat(8));
        assert_eq!(batch.samples[16..32], [21, -210].repeat(8));
        assert_eq!(batch.samples[32..], [30, -300].repeat(8));
        assert!(played.next().is_none());
    }
}

#[test]
fn guest_ai_dma_stop_freezes_the_count_and_restart_latches_a_new_transfer() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const SOURCE: u32 = AX_TEST_DSP + 0x30;
    const CONTROL: u32 = AX_TEST_DSP + 0x36;
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const AI: u32 = 0xCD00_6C00;
    const NEW_OUT: u32 = 0x9000_6000;
    const STOP: u64 = AX_TEST_START + 182_250; // One 32 kHz burst.
    const RESTART: u64 = AX_TEST_START + 4 * 182_250 + 100;
    const NEW_BURST: u64 = 121_500; // One 48 kHz burst.
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ai-dma-stopped-count");
    for offset in (0..128).step_by(4) {
        let word = if offset < 32 {
            0xfffe_0001
        } else {
            0x1133_eedd
        };
        system.mem.write_u32(AX_TEST_OUT + offset, word).unwrap();
    }
    for offset in (0..64).step_by(4) {
        system.mem.write_u32(NEW_OUT + offset, 0xdcbb_1234).unwrap();
    }
    let read = |system: &mut System, addr| ax_test_ppc_access(system, AX_TEST_LHZ, addr, 0);
    let write = |system: &mut System, addr, value| {
        ax_test_ppc_access(system, AX_TEST_STH, addr, value);
    };
    ax_test_ppc_access(&mut system, AX_TEST_STW, AI, 0x40);
    write(&mut system, CSR, AX_TEST_MASKS);
    ax_test_ppc_access(&mut system, AX_TEST_STW, SOURCE, AX_TEST_OUT);
    write(&mut system, CONTROL, 0x8004);
    assert_eq!(read(&mut system, LEFT), 3);
    advance_ax_test_clock(&mut system, AX_TEST_START);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
    write(&mut system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
    advance_ax_test_clock(&mut system, STOP);
    assert_eq!(read(&mut system, LEFT), 2);
    let mut restored = fixture.boot("ai-dma-stopped-count-restored");
    // Rewrite the rate and sampled RAM before saving the active transfer.
    ax_test_ppc_access(&mut system, AX_TEST_STW, AI, 0);
    system.mem.write_u32(AX_TEST_OUT, 0x3344_5566).unwrap();
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        write(system, CONTROL, 4);
        assert_eq!(read(system, LEFT), 2);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        {
            let mut hw = system.hw.borrow_mut();
            let mut played = hw.dsp.drain_audio();
            let batch = played
                .next()
                .expect("the eight captured frames survive stop");
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples, [1, -2].repeat(8));
            assert!(played.next().is_none());
        }
        write(system, CONTROL, 6);
        write(system, LEFT, 0xffff);
        assert_eq!(read(system, CONTROL), 6);
        assert_eq!(read(system, LEFT), 2);
    }

    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, LEFT), 2);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());

        ax_test_ppc_access(system, AX_TEST_STW, SOURCE, NEW_OUT);
        write(system, CONTROL, 0x8002);
        assert_eq!(read(system, LEFT), 1);
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        write(system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        advance_ax_test_clock(system, RESTART + NEW_BURST);
        assert_eq!(read(system, LEFT), 0);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, RESTART + 2 * NEW_BURST - 1);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        advance_ax_test_clock(system, RESTART + 2 * NEW_BURST);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        let mut hw = system.hw.borrow_mut();
        let mut played = hw.dsp.drain_audio();
        let batch = played.next().unwrap();
        assert_eq!(batch.rate, 48_000);
        assert_eq!(batch.samples, [0x1234, -0x2345].repeat(16));
        assert!(played.next().is_none());
    }
}

#[test]
fn guest_ai_dma_latches_first_descriptor_at_play_before_the_next_hardware_slice() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const SOURCE: u32 = AX_TEST_DSP + 0x30;
    const CONTROL: u32 = AX_TEST_DSP + 0x36;
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const FIRST: u32 = AX_TEST_OUT;
    const SECOND: u32 = 0x9000_6400;
    const FIRST_END: u64 = AX_TEST_START + 364_500; // Sixteen 32 kHz frames.
    const SECOND_END: u64 = FIRST_END + 364_500; // Twenty-four 48 kHz frames.
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dma-play-latch");
    for (address, frames, left, right) in [(FIRST, 16, 100u16, -200i16), (SECOND, 24, 300, -400)] {
        for i in 0..frames {
            let word = (u32::from(right as u16) << 16) | u32::from(left);
            system.mem.write_u32(address + 4 * i, word).unwrap();
        }
    }
    let read = |system: &mut System, address| ax_test_ppc_access(system, AX_TEST_LHZ, address, 0);
    let write = |system: &mut System, address, value| {
        ax_test_ppc_access(system, AX_TEST_STH, address, value);
    };
    ax_test_ppc_access(&mut system, AX_TEST_STW, 0xCD00_6C00, 0x40);
    write(&mut system, CSR, AX_TEST_MASKS);
    write(&mut system, SOURCE, FIRST >> 16);
    write(&mut system, SOURCE + 2, FIRST & 0xffff);
    assert_eq!(read(&mut system, SOURCE), 0);
    assert_eq!(read(&mut system, SOURCE + 2), 0x6000);
    write(&mut system, CONTROL, 2);
    assert_eq!(read(&mut system, LEFT), 0);
    write(&mut system, CONTROL, 0x8002);
    assert_eq!(read(&mut system, LEFT), 1);

    // Neither write can replace the PLAY edge's descriptor. The MMIO
    // registers still expose the values the next reload will use.
    ax_test_ppc_access(&mut system, AX_TEST_STW, SOURCE, SECOND | 0x6000_001F);
    write(&mut system, CONTROL, 0x8003);
    assert_eq!(read(&mut system, SOURCE), 0x1000);
    assert_eq!(read(&mut system, SOURCE + 2), 0x6400);
    assert_eq!(read(&mut system, CONTROL), 0x8003);
    assert_eq!(read(&mut system, LEFT), 1);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS);

    let mut restored = fixture.boot("ax-dma-play-latch-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(
            ax_test_ppc_access(system, AX_TEST_LWZ, SOURCE, 0),
            0x1000_6400
        );
        assert_eq!(read(system, LEFT), 1);
        advance_ax_test_clock(system, AX_TEST_START);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        write(system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        assert_eq!(read(system, LEFT), 1);
        ax_test_ppc_access(system, AX_TEST_STW, 0xCD00_6C00, 0);

        for (deadline, frames, rate, stereo) in [
            (FIRST_END, 16, 32_000, [100, -200]),
            (SECOND_END, 24, 48_000, [300, -400]),
        ] {
            advance_ax_test_clock(system, deadline - 1);
            assert_eq!(read(system, CSR), AX_TEST_MASKS);
            assert_eq!(read(system, LEFT), 0);
            assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
            advance_ax_test_clock(system, deadline);
            assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
            assert_eq!(read(system, LEFT), 2);
            write(system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
            let mut hw = system.hw.borrow_mut();
            let mut played = hw.dsp.drain_audio();
            let batch = played.next().unwrap();
            assert_eq!((batch.rate, batch.samples.len()), (rate, frames * 2));
            assert!(batch
                .samples
                .as_chunks::<2>()
                .0
                .iter()
                .all(|&frame| frame == stereo));
            assert!(played.next().is_none());
        }
    }
}

#[test]
fn guest_ai_streaming_counter_switches_rate_without_changing_dma() {
    const AI: u32 = 0xCD00_6C00;
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const COMMON: u64 = 91_125; // Four streaming samples at 32 kHz, six at 48 kHz.
    const DEADLINE: u64 = AX_TEST_START + 182_250; // Eight DMA frames at 32 kHz.
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ai-streaming-counter");
    let control = |system: &mut System, value| {
        ax_test_ppc_access(system, AX_TEST_STW, AI, value);
    };
    let count = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, AI + 8, 0);
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    let tick = |system: &mut System, offset| advance_ax_test_clock(system, AX_TEST_START + offset);
    for frame in 0..8 {
        system
            .mem
            .write_u32(AX_TEST_OUT + 4 * frame, 0xfe70_012c)
            .unwrap();
    }
    control(&mut system, 0x60); // DMA at 32 kHz, reset the streaming counter.
    ax_test_ppc_access(&mut system, AX_TEST_STH, CSR, AX_TEST_MASKS);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP + 0x30, AX_TEST_OUT);
    ax_test_ppc_access(&mut system, AX_TEST_STH, AX_TEST_DSP + 0x36, 0x8001);
    tick(&mut system, 0);
    assert_eq!(status(&mut system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
    ax_test_ppc_access(
        &mut system,
        AX_TEST_STH,
        CSR,
        AX_TEST_MASKS | AX_TEST_AI_IRQ,
    );
    control(&mut system, 0x41);
    tick(&mut system, 22_781);
    assert_eq!(count(&mut system), 0);

    let mut restored = fixture.boot("ai-streaming-counter-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(count(system), 0);
        tick(system, 22_782);
        assert_eq!(count(system), 1);
        tick(system, COMMON);
        assert_eq!(count(system), 4);
        control(system, 0x43);
        assert_eq!(count(system), 4);
        tick(system, COMMON + 15_187);
        assert_eq!(count(system), 4);
        tick(system, COMMON + 15_188);
        assert_eq!(count(system), 5);
        tick(system, COMMON + 30_375);
        assert_eq!(count(system), 6);
        control(system, 0x41);
        tick(system, COMMON + 30_375 + 22_782);
        assert_eq!(count(system), 7);
        control(system, 0x40);
        tick(system, 150_000);
        assert_eq!(count(system), 7);
        control(system, 0x43);
        tick(system, 165_188);
        assert_eq!(count(system), 8);
        control(system, 0x63);
        assert_eq!(count(system), 0);
        assert_eq!(ax_test_ppc_access(system, AX_TEST_LWZ, AI, 0), 0x43);

        advance_ax_test_clock(system, DEADLINE - 1);
        assert_eq!(status(system), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, DEADLINE);
        assert_eq!(status(system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        assert_eq!(count(system), 1);
        let mut hw = system.hw.borrow_mut();
        let mut played = hw.dsp.drain_audio();
        let batch = played.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert_eq!(batch.samples, [300, -400].repeat(8));
        assert!(played.next().is_none());
    }
}

#[test]
fn guest_ai_sample_trigger_reaches_the_ppc_interrupt_vector() {
    const AI: u32 = 0xCD00_6C00;
    const PI: u32 = 0xCC00_3000;
    const TRACE: u32 = STATE + 0x80;
    const STREAM_32K: u32 = 0x41;
    const ENABLE: u32 = 0x04;
    const PENDING: u32 = 0x08;
    const HOLD: u32 = 0x10;
    const RESET: u32 = 0x20;
    const TWO_SAMPLES: u64 = 45_563;
    const MATCH: u64 = AX_TEST_START + TWO_SAMPLES;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ai-sample-interrupt");
    let write = |system: &mut System, address, value| {
        ax_test_ppc_access(system, AX_TEST_STW, address, value);
    };
    let read = |system: &mut System, address| ax_test_ppc_access(system, AX_TEST_LWZ, address, 0);
    for (i, word) in [
        0x8083_0000, // lwz r4,0(r3): PI cause
        0x9085_0000, // stw r4,0(r5)
        0x8086_0000, // lwz r4,0(r6): AICR
        0x9085_0004, // stw r4,4(r5)
        0x9086_0000, // stw r4,0(r6): acknowledge the latched interrupt
        0x4c00_0064, // rfi
    ]
    .into_iter()
    .enumerate()
    {
        system.mem.write_u32(0x500 + 4 * i as u32, word).unwrap();
    }
    advance_ax_test_clock(&mut system, AX_TEST_START);
    write(&mut system, PI + 4, 0);
    write(&mut system, AI + 0xc, 2);
    write(&mut system, AI, STREAM_32K | RESET);
    assert_eq!(read(&mut system, AI + 0xc), 2);
    advance_ax_test_clock(&mut system, MATCH - 1);
    assert_eq!(read(&mut system, AI + 8), 1);
    assert_eq!(read(&mut system, AI), STREAM_32K);
    let mut restored = fixture.boot("ai-sample-interrupt-restored");
    restored.load_state(system.save_state()).unwrap();

    for system in [&mut system, &mut restored] {
        advance_ax_test_clock(system, MATCH);
        assert_eq!(read(system, AI + 8), 2);
        assert_eq!(read(system, AI), STREAM_32K | PENDING);
        assert_eq!(read(system, PI) & 0x60, 0);
        write(system, AI, STREAM_32K | ENABLE);
        assert_eq!(read(system, PI) & 0x60, 0x20);
        system.cpu.pc = PARK;
        system.cpu.msr |= MSR_EE;
        system.run_field(system.cpu.cycles + SLICE).unwrap();
        assert_eq!(system.interrupts(), 0);
        assert_eq!(read(system, AI), STREAM_32K | ENABLE | PENDING);

        write(system, PI + 4, 0x20);
        system.cpu.pc = PARK;
        system.cpu.gpr[3] = PI;
        system.cpu.gpr[5] = TRACE;
        system.cpu.gpr[6] = AI;
        system.run_field(system.cpu.cycles + 2 * SLICE).unwrap();
        assert_eq!(system.interrupts(), 1);
        assert_eq!(system.cpu.pc, PARK);
        assert_eq!(system.mem.read_u32(TRACE), Ok(0x1_0020));
        assert_eq!(
            system.mem.read_u32(TRACE + 4),
            Ok(STREAM_32K | ENABLE | PENDING)
        );
        assert_eq!(read(system, PI) & 0x60, 0);
        assert_eq!(read(system, AI), STREAM_32K | ENABLE);

        let reset_at = system.cpu.cycles;
        advance_ax_test_clock(system, reset_at);
        write(system, AI, STREAM_32K | ENABLE | HOLD | RESET);
        advance_ax_test_clock(system, reset_at + TWO_SAMPLES);
        assert_eq!(read(system, AI + 8), 2);
        assert_eq!(read(system, AI), STREAM_32K | ENABLE | HOLD);
        write(system, AI, STREAM_32K | ENABLE);
        write(system, AI + 0xc, 3);
        advance_ax_test_clock(system, reset_at + 91_125); // A poll covering both samples 3 and 4.
        assert_eq!(read(system, AI + 8), 4);
        assert_eq!(read(system, AI), STREAM_32K | ENABLE | PENDING);
        write(system, AI, STREAM_32K | ENABLE | HOLD);
        assert_eq!(read(system, AI), STREAM_32K | ENABLE | HOLD | PENDING);
        write(system, AI, STREAM_32K | ENABLE | HOLD | PENDING);
        assert_eq!(read(system, PI) & 0x60, 0);
    }
}

#[test]
fn supplied_ax_polyphase_banks_match_ppc_mailbox_and_dma_after_restore() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const PCM: [i16; 5] = [12000, -16000, 4000, 20000, -24000];
    const HISTORY: [i16; 4] = [1000, 2000, 3000, 4000];
    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const SOURCE: u32 = 0x2000;
    const CURSOR: u32 = AX_TEST_PB + pb::CUR_ADDR;
    const SELECTOR: u32 = AX_TEST_PB + pb::SRC_COEF_SELECT;
    const ROWS: [[[i16; 4]; 2]; 3] = [
        [[0, 0, 0, 0x4000], [0x4000, 0, 0, 0]],
        [[0, 0, 0, -0x4000], [0, 0x2000, 0, 0x2000]],
        [[0x2000; 4], [0x4000, -0x4000, 0, 0]],
    ];
    let mut image = [0; 4096];
    for (bank, rows) in ROWS.into_iter().enumerate() {
        for (phase, row) in [96, 32].into_iter().zip(rows) {
            let start = (128 * bank + phase) * 8;
            for (tap, word) in row.into_iter().enumerate() {
                image[start + 2 * tap..start + 2 * tap + 2].copy_from_slice(&word.to_be_bytes());
            }
        }
    }
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-polyphase");
    let configure = |system: &mut System| {
        let mut hw = system.hw.borrow_mut();
        assert!(hw.dsp.ax.set_native_polyphase_src(Some(&image)));
        assert!(!hw.dsp.ax.set_native_polyphase_src(Some(&image[..4095])));
    };
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 0),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::VOL_ENV, 0x8000),
        (pb::FRAC, 0x4000),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 1),
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 4),
        (pb::CUR_ADDR, SOURCE),
        (pb::RATIO, 0x18000),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for (i, sample) in HISTORY.into_iter().enumerate() {
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i as u32, sample as u16)
            .unwrap();
    }
    for (i, sample) in PCM.into_iter().enumerate() {
        system
            .mem
            .write_u16(DATA + 2 * i as u32, sample as u16)
            .unwrap();
    }

    let blocks = |system: &System| system.hw.borrow().dsp.ax.native_polyphase_src_blocks();
    let input = |i: i32| {
        if i < 0 {
            HISTORY[(i + 4) as usize]
        } else {
            PCM[i as usize % PCM.len()]
        }
    };
    let verify = |system: &mut System, block| {
        system.mem.write_u16(SELECTOR, block as u16).unwrap();
        let before = blocks(system);
        let pcm = play_ax_ppc_dma_block(system, block);
        assert_eq!(blocks(system), before + 1);
        for (i, frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
            let n = block * FRAME + i;
            // At 1.5x from a quarter-sample phase, outputs alternate three-quarter
            // and quarter phases. Their newest decoded sample is indexed below.
            let newest = (3 * n).div_ceil(2) as i32;
            let [a, b, c, d] = std::array::from_fn(|tap| i32::from(input(newest - 3 + tap as i32)));
            let expected = match (block, i % 2) {
                (0, 0) => d >> 1,
                (0, _) => a >> 1,
                (1, 0) => -d >> 1,
                (1, _) => (b + d) >> 2,
                (2, 0) => (a + b + c + d) >> 2,
                _ => (a - b) >> 1,
            };
            assert_eq!(*frame, [expected as i16, 0], "bank {block}, frame {i}");
        }
        let consumed = (block + 1) * 144;
        assert_eq!(
            system.mem.read_u32(CURSOR),
            Ok(SOURCE + (consumed % 5) as u32)
        );
        assert_eq!(system.mem.read_u16(AX_TEST_PB + pb::FRAC), Ok(0x4000));
        for tap in 0..4 {
            assert_eq!(
                system.mem.read_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * tap),
                Ok(input(consumed as i32 - 4 + tap as i32) as u16)
            );
        }
    };
    // The original checkpoint format carries the PB and pending DMA. Selecting
    // main or remote coefficients for its playback remains a separate host choice.
    let mut without_main = fixture.boot("ax-polyphase-disabled");
    without_main.load_state(system.save_state()).unwrap();
    {
        let mut hw = without_main.hw.borrow_mut();
        assert!(hw.dsp.ax.set_remote_dsp_coefficients(Some(&image)));
    }
    assert_eq!(
        &play_ax_ppc_dma_block(&mut without_main, 0)[..2],
        &[2250, 0]
    );
    assert_eq!(blocks(&without_main), 0);

    configure(&mut system);
    verify(&mut system, 0);

    let mut restored = fixture.boot("ax-polyphase-restored");
    configure(&mut restored);
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        verify(system, 1);
        verify(system, 2);
    }
    {
        let mut hw = restored.hw.borrow_mut();
        assert!(hw.dsp.ax.set_native_polyphase_src(None));
    }
    for (block, selector, ratio) in [(3, 3, 0x18000), (4, 0, 0x4_0001)] {
        for system in [&mut system, &mut restored] {
            system.mem.write_u16(SELECTOR, selector).unwrap();
            system.mem.write_u32(AX_TEST_PB + pb::RATIO, ratio).unwrap();
        }
        assert_eq!(
            play_ax_ppc_dma_block(&mut system, block),
            play_ax_ppc_dma_block(&mut restored, block)
        );
        assert_eq!(
            system.mem.ram(AX_TEST_PB, pb::SIZE),
            restored.mem.ram(AX_TEST_PB, pb::SIZE)
        );
    }
    assert_eq!(blocks(&system), 3);
    assert_eq!(blocks(&restored), 2);
}

#[test]
fn supplied_ax_polyphase_filters_slow_and_held_phase_through_ppc_and_restore() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const SOURCE: u32 = 0x2000;
    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const STEP: u32 = 0x20;
    const HISTORY: [i16; 4] = [-1000, 2000, 3000, 4000];
    const INPUT: i16 = 12000;
    let mut image = [0; 4096];
    // Filter row 127 uses the oldest sample. Rows 0 through 11 use
    // the newest sample with a distinct coefficient at each phase.
    image[127 * 8..127 * 8 + 2].copy_from_slice(&0x4000i16.to_be_bytes());
    for row in 0..12 {
        let start = row * 8 + 6;
        let tap = 0x1000 + row as i16 * 0x100;
        image[start..start + 2].copy_from_slice(&tap.to_be_bytes());
    }
    let configure = |system: &mut System| {
        assert!(system
            .hw
            .borrow_mut()
            .dsp
            .ax
            .set_native_polyphase_src(Some(&image)));
    };
    let blocks = |system: &System| system.hw.borrow().dsp.ax.native_polyphase_src_blocks();
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-polyphase-slow");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 0),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::MIXER + 4, 0x4000),
        (pb::VOL_ENV, 0x8000),
        (pb::FRAC, 0xffc0),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 3),
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 1),
        (pb::CUR_ADDR, SOURCE),
        (pb::RATIO, STEP),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for (i, sample) in HISTORY.into_iter().enumerate() {
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i as u32, sample as u16)
            .unwrap();
    }
    system.mem.write_u16(DATA, INPUT as u16).unwrap();
    system.mem.write_u16(DATA + 2, -16000i16 as u16).unwrap();

    let mut legacy = fixture.boot("ax-polyphase-slow-default");
    legacy.load_state(system.save_state()).unwrap();
    assert_eq!(&play_ax_ppc_dma_block(&mut legacy, 0)[..2], &[2999, 1499]);
    assert_eq!(blocks(&legacy), 0);

    let verify = |system: &mut System, block: usize| {
        let before = blocks(system);
        let pcm = play_ax_ppc_dma_block(system, block);
        assert_eq!(blocks(system), before + 1);
        for (i, frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
            let n = block * FRAME + i;
            // The second output is the only source fetch. Afterward, each
            // 1/128 phase row lasts 16 frames, until the ratio is set to zero.
            let left = if n == 0 {
                -500
            } else {
                let row = (n.min(2 * FRAME - 1) as i32 - 1) / 16;
                (1500 + 12000 * row / 128) as i16
            };
            assert_eq!(*frame, [left, left >> 1], "block {block}, frame {i}");
        }
        assert_eq!(
            system.mem.read_u32(AX_TEST_PB + pb::CUR_ADDR),
            Ok(SOURCE + 1)
        );
        assert_eq!(
            system.mem.read_u16(AX_TEST_PB + pb::FRAC),
            Ok([0x0bc0, 0x17c0, 0x17c0][block])
        );
        for (i, sample) in [2000, 3000, 4000, INPUT].into_iter().enumerate() {
            assert_eq!(
                system
                    .mem
                    .read_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i as u32),
                Ok(sample as u16),
            );
        }
        pcm
    };
    configure(&mut system);
    verify(&mut system, 0);
    let mut restored = fixture.boot("ax-polyphase-slow-restored");
    configure(&mut restored);
    restored.load_state(system.save_state()).unwrap();
    for (block, step) in [(1, STEP), (2, 0)] {
        for system in [&mut system, &mut restored] {
            system.mem.write_u32(AX_TEST_PB + pb::RATIO, step).unwrap();
        }
        assert_eq!(verify(&mut system, block), verify(&mut restored, block));
        assert_eq!(
            system.mem.ram(AX_TEST_PB, pb::SIZE),
            restored.mem.ram(AX_TEST_PB, pb::SIZE)
        );
    }
}

#[test]
fn native_ax_pcm8_matches_powerpc_mailbox_and_ai_dma() {
    use hw::ax::{pb, FMT_PCM8, FRAME};

    const PB: u32 = AX_TEST_PB;
    const OUT: u32 = AX_TEST_OUT;
    const DATA: u32 = 0x9000_5000;
    const SOURCE: u32 = 0x1000_5000;
    const RATIO: u32 = 0x5_4000;
    const FRAC: u16 = 0x4000;
    const PCM: [i32; 10] = [
        -32768, 32512, -256, 8192, -24576, 256, -512, 4608, -16384, 14080,
    ];
    const LOOP_START: usize = 7;

    let fixture = DiscFixture::new();
    let mut reference = fixture.boot("pcm8-reference");
    let mut native = fixture.boot("pcm8-native");
    native.hw.borrow_mut().dsp.ax.set_native_linear_pcm8(true);
    for system in [&mut reference, &mut native] {
        system
            .mem
            .ram_mut(DATA - 1, PCM.len() + 1)
            .unwrap()
            .copy_from_slice(&[
                0x7F, // One-shot stop address, outside the source.
                0x80, 0x7F, 0xFF, 0x20, 0xA0, 1, 0xFE, 0x12, 0xC0, 0x37,
            ]);
        start_ax_ppc_dma(system);
    }
    for block in 0..5 {
        let looping = matches!(block, 0 | 1 | 4);
        let render = |system: &mut System| {
            if matches!(block, 0 | 2 | 4) {
                let mem = &mut system.mem;
                mem.ram_mut(PB, pb::SIZE).unwrap().fill(0);
                for (offset, word) in [
                    (pb::CUR_ADDR, SOURCE + 3),
                    (pb::END_ADDR, SOURCE + PCM.len() as u32 - 1),
                    (
                        pb::LOOP_ADDR,
                        if looping {
                            SOURCE + LOOP_START as u32
                        } else {
                            SOURCE - 1
                        },
                    ),
                    (pb::MIXER_CONTROL, 3),
                    (pb::RATIO, RATIO),
                ] {
                    mem.ram_mut(PB + offset, 4)
                        .unwrap()
                        .copy_from_slice(&word.to_be_bytes());
                }
                for (offset, word) in [
                    (pb::FORMAT, FMT_PCM8),
                    (pb::SRC_TYPE, 1),
                    (pb::RUNNING, 1),
                    (pb::LOOPING, u16::from(looping)),
                    (pb::IS_STREAM, u16::from(block == 4)),
                    (pb::VOL_ENV, 0x8000),
                    (pb::MIXER, 0x8000),
                    (pb::MIXER + 4, 0x4000),
                    (pb::FRAC, FRAC),
                    (pb::LAST_SAMPLES + 2, PCM[0] as u16),
                    (pb::LAST_SAMPLES + 4, PCM[1] as u16),
                    (pb::LAST_SAMPLES + 6, PCM[2] as u16),
                ] {
                    mem.write_u16(PB + offset, word).unwrap();
                }
            }
            if block == 1 {
                // Filter the continued loop with equal input and feedback weights.
                for (offset, word) in [(0, 1), (4, 0x4000), (6, 0x4000)] {
                    system.mem.write_u16(PB + pb::LPF + offset, word).unwrap();
                }
            }
            play_ax_ppc_dma_block(system, block)
        };
        let expected = render(&mut reference);
        let actual = render(&mut native);
        assert_eq!(actual, expected, "AI DMA block {block}");
        assert_eq!(
            native.mem.ram(PB, pb::SIZE),
            reference.mem.ram(PB, pb::SIZE)
        );
        assert_eq!(
            native.mem.ram(OUT, FRAME * 4),
            reference.mem.ram(OUT, FRAME * 4)
        );
        let sample = |i| {
            let index = if i < PCM.len() || !looping {
                i
            } else {
                LOOP_START + (i - PCM.len()) % (PCM.len() - LOOP_START)
            };
            PCM.get(index).copied().unwrap_or(0)
        };
        let mut filter_history = 0;
        for (i, frame) in actual.as_chunks::<2>().0.iter().enumerate() {
            let position = FRAC as usize + (i + usize::from(block == 1) * FRAME) * RATIO as usize;
            let index = position >> 16;
            let fraction = (position & 0xFFFF) as i32;
            let input = if block == 3 {
                0
            } else {
                let value =
                    (sample(index) * (65536 - fraction) + sample(index + 1) * fraction) / 65536;
                value.clamp(-32767, 32767)
            };
            let left = if block == 1 {
                filter_history = (input + filter_history) >> 1;
                filter_history as i16
            } else {
                input as i16
            };
            assert_eq!(*frame, [left, left >> 1], "block {block}, sample {i}");
        }
        if block == 1 {
            assert_eq!(
                native.mem.read_u16(PB + pb::LPF + 2),
                Ok(filter_history as u16)
            );
        }
        assert_eq!(
            native.mem.read_u16(PB + pb::RUNNING),
            Ok(u16::from(looping))
        );
        let cursor = u32::from_be_bytes(
            native
                .mem
                .ram(PB + pb::CUR_ADDR, 4)
                .unwrap()
                .try_into()
                .unwrap(),
        );
        assert_eq!(cursor, if looping { SOURCE + 9 } else { SOURCE - 1 });
        let hw = native.hw.borrow();
        assert_eq!(hw.dsp.ax.voices_ended, u64::from(block >= 2));
        assert_eq!(
            hw.dsp.ax.native_linear_pcm8_blocks(),
            [1, 2, 3, 3, 3][block]
        );
        assert_eq!(hw.dsp.ax.native_linear_pcm16_blocks(), 0);
        assert_eq!(hw.dsp.ax.native_linear_adpcm_blocks(), 0);
        assert_eq!(reference.hw.borrow().dsp.ax.native_linear_pcm8_blocks(), 0);
    }
}

#[test]
fn native_ax_adpcm_stream_keeps_history_across_a_powerpc_refill() {
    use hw::ax::{pb, FMT_ADPCM, FRAME};

    const PB: u32 = AX_TEST_PB;
    const DATA: u32 = 0x9000_7000;
    const NIBBLE: u32 = ((DATA & 0x1FFF_FFFF) << 1) + 2;
    const STB: u32 = 0x9883_0000; // stb r4,0(r3)
    const RATIO: u32 = 0x1_4000;
    const FRAC: u16 = 0x2000;
    const READS: usize = 5 * FRAME / 4;

    let fixture = DiscFixture::new();
    let mut reference = fixture.boot("stream-reference");
    let mut native = fixture.boot("stream-native");
    native.hw.borrow_mut().dsp.ax.set_native_linear_adpcm(true);
    for system in [&mut reference, &mut native] {
        for (offset, word) in [
            (pb::RATIO, RATIO),
            (pb::MIXER_CONTROL, 3),
            (pb::CUR_ADDR, NIBBLE),
            (pb::END_ADDR, NIBBLE + 1),
            (pb::LOOP_ADDR, NIBBLE),
        ] {
            system
                .mem
                .ram_mut(PB + offset, 4)
                .unwrap()
                .copy_from_slice(&word.to_be_bytes());
        }
        for (offset, word) in [
            (pb::FORMAT, FMT_ADPCM),
            (pb::SRC_TYPE, 1),
            (pb::RUNNING, 1),
            (pb::LOOPING, 1),
            (pb::IS_STREAM, 1),
            (pb::VOL_ENV, 0x8000),
            (pb::MIXER, 0x8000),
            (pb::MIXER + 4, 0x4000),
            (pb::FRAC, FRAC),
            (pb::LAST_SAMPLES + 2, 100),
            (pb::LAST_SAMPLES + 4, -200i16 as u16),
            (pb::LAST_SAMPLES + 6, 50),
            (pb::COEFS + 4, 1024), // Predictor 1: half recent and quarter previous.
            (pb::COEFS + 6, 512),
            (pb::PRED_SCALE, 0x11), // Start at scale 2, reload scale 1 at each wrap.
            (pb::LOOP_PRED_SCALE, 0x10),
            (pb::YN1, 13),
            (pb::YN2, -7i16 as u16),
            (pb::LOOP_YN1, 500), // A streamed wrap must ignore these reset values.
            (pb::LOOP_YN2, -500i16 as u16),
        ] {
            system.mem.write_u16(PB + offset, word).unwrap();
        }
        start_ax_ppc_dma(system);
    }

    // The predictor is floor((2 * recent + previous + 2) / 4). The first two
    // residuals (+3, -3) are doubled, then repeat at scale 1. After the guest
    // refills with (-3, +2), the first decoded value is -2 because YN is (-1, 4).
    let signal: Vec<i32> = [100, -200, 50, 11, 3, 7, 1, 5, 0]
        .into_iter()
        .chain([4, -1].into_iter().cycle().take(READS - 6))
        .chain([-2, 1])
        .chain([-3, 1].into_iter().cycle().take(READS - 2))
        .collect();
    for (block, byte) in [0x3D, 0xD2].into_iter().enumerate() {
        let render = |system: &mut System| {
            // Publish the refill through a guest store after the previous DMA
            // finishes. The PB and its predictor history stay in place.
            ax_test_ppc_access(system, STB, DATA + 1, byte);
            play_ax_ppc_dma_block(system, block)
        };
        let expected = render(&mut reference);
        let actual = render(&mut native);
        assert_eq!(actual, expected, "stream DMA block {block}");
        assert_eq!(
            native.mem.ram(PB, pb::SIZE),
            reference.mem.ram(PB, pb::SIZE)
        );
        assert_eq!(
            native.mem.ram(AX_TEST_OUT, FRAME * 4),
            reference.mem.ram(AX_TEST_OUT, FRAME * 4)
        );
        for (i, frame) in actual.as_chunks::<2>().0.iter().enumerate() {
            let n = block * FRAME + i;
            let index = 5 * n / 4;
            let eighths = (2 * (n % 4) + 1) as i32;
            let left = ((signal[index] * (8 - eighths) + signal[index + 1] * eighths) / 8) as i16;
            assert_eq!(
                *frame,
                [left, left >> 1],
                "stream block {block}, sample {i}"
            );
        }

        let history = if block == 0 {
            [4, -1, 4, -1]
        } else {
            [-3, 1, -3, 1]
        };
        for (off, expected) in [0, 2, 4, 6].into_iter().zip(history) {
            assert_eq!(
                native.mem.read_u16(PB + pb::LAST_SAMPLES + off),
                Ok(expected as u16)
            );
        }
        assert_eq!(
            native.mem.ram(PB + pb::CUR_ADDR, 4),
            Some(NIBBLE.to_be_bytes().as_slice())
        );
        assert_eq!(native.mem.read_u16(PB + pb::PRED_SCALE), Ok(0x10));
        assert_eq!(native.mem.read_u16(PB + pb::YN1), Ok(history[3] as u16));
        assert_eq!(native.mem.read_u16(PB + pb::YN2), Ok(history[2] as u16));
        assert_eq!(native.mem.read_u16(PB + pb::FRAC), Ok(FRAC));
        assert_eq!(native.mem.read_u16(PB + pb::RUNNING), Ok(1));
        assert_eq!(reference.hw.borrow().dsp.ax.native_linear_adpcm_blocks(), 0);
        assert_eq!(
            native.hw.borrow().dsp.ax.native_linear_adpcm_blocks(),
            block as u64 + 1
        );
    }

    let finish = |system: &mut System| {
        ax_test_ppc_access(system, AX_TEST_STH, PB + pb::LOOPING, 0);
        play_ax_ppc_dma_block(system, 2)
    };
    assert_eq!(finish(&mut native), finish(&mut reference));
    assert_eq!(
        native.mem.ram(PB, pb::SIZE),
        reference.mem.ram(PB, pb::SIZE)
    );
    assert_eq!(native.mem.read_u16(PB + pb::RUNNING), Ok(0));
    let hw = native.hw.borrow();
    assert_eq!(hw.dsp.ax.voices_ended, 1);
    assert_eq!(hw.dsp.ax.native_linear_adpcm_blocks(), 3);
    assert_eq!(reference.hw.borrow().dsp.ax.native_linear_adpcm_blocks(), 0);
}

#[test]
fn e1_brstm_binding_matches_a_real_guest_disc_read_ring_copy_and_ai() {
    let guest = run_e1_brstm_ring_copy(E1RingFixture::Guest);
    assert_eq!(guest, run_e1_brstm_ring_copy(E1RingFixture::Manual));
    assert_eq!(
        guest,
        run_e1_brstm_ring_copy(E1RingFixture::ManualOwnerChanged)
    );
    assert_eq!(
        run_e1_brstm_ring_copy(E1RingFixture::GuestRead),
        run_e1_brstm_ring_copy(E1RingFixture::QueuedRead)
    );
}

#[test]
fn e1_mono_brstm_read_accounts_one_copy_and_matches_guest_playback() {
    assert_eq!(
        run_e1_brstm_ring_copy(E1RingFixture::GuestMono),
        run_e1_brstm_ring_copy(E1RingFixture::QueuedMono)
    );
}

#[test]
fn e1_brstm_later_pair_accounts_only_its_own_ring_copies() {
    let guest = run_e1_brstm_ring_copy(E1RingFixture::GuestLaterPair);
    assert_eq!(
        guest,
        run_e1_brstm_ring_copy(E1RingFixture::QueuedLaterPair)
    );
}

#[test]
fn e1_brstm_odd_final_channel_accounts_one_copy() {
    let guest = run_e1_brstm_ring_copy(E1RingFixture::GuestLaterSingle);
    assert_eq!(
        guest,
        run_e1_brstm_ring_copy(E1RingFixture::QueuedLaterSingle)
    );
}

#[test]
fn e1_brstm_active_prefix_keeps_the_full_file_block_stride() {
    let guest = run_e1_brstm_ring_copy(E1RingFixture::GuestLimited);
    assert_eq!(guest, run_e1_brstm_ring_copy(E1RingFixture::QueuedLimited));
}

#[test]
fn e1_brstm_active_prefix_keeps_both_batches_through_ax_and_ai() {
    let guest = run_e1_brstm_ring_fixture(E1RingFixture::GuestActivePrefix, 1, false);
    assert_eq!(
        guest,
        run_e1_brstm_ring_fixture(E1RingFixture::QueuedActivePrefix, 1, false)
    );
}

#[test]
fn e1_brstm_rebound_file_stream_declines_the_queued_copy() {
    assert_eq!(
        run_e1_brstm_ring_copy(E1RingFixture::GuestRead),
        run_e1_brstm_ring_copy(E1RingFixture::QueuedRebound)
    );
}

#[test]
fn e1_brstm_stop_and_reprepare_retire_trials_for_reused_addresses() {
    run_e1_brstm_ring_copy(E1RingFixture::ReusedPlayer);
}

#[test]
fn e1_pcm_brstm_copy_binding_matches_guest_pcm_and_declines_an_occupied_ring() {
    for codec in [1, 0] {
        let guest = run_e1_brstm_ring_fixture(E1RingFixture::GuestRead, codec, false);
        assert_eq!(
            guest,
            run_e1_brstm_ring_fixture(E1RingFixture::QueuedRead, codec, false)
        );
        assert_eq!(
            guest,
            run_e1_brstm_ring_fixture(E1RingFixture::QueuedRead, codec, true)
        );
    }
}

#[test]
fn e1_pcm_ax_partial_address_publication_keeps_live_stereo_dsp_state() {
    for codec in [0, 1] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestPartialPcm, codec, false);
    }
}

#[test]
fn e1_pcm_ax_loop_update_keeps_history_and_wraps_into_the_verified_slot() {
    for codec in [0, 1] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestPcmLoopUpdate, codec, false);
    }
}

#[test]
fn e1_pcm_ax_preemptive_loop_update_uses_all_three_verified_slots() {
    for codec in [0, 1] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestPcmPreemptiveLoop, codec, false);
    }
}

#[test]
fn e1_pcm_ax_preemptive_loop_plays_forward_into_the_retained_successor() {
    for codec in [0, 1] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestPcmForwardLoop, codec, false);
    }
}

#[test]
fn e1_pcm_ax_preemptive_loop_covers_active_pair_and_singleton() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestActivePrefixPcmLoop, 1, false);
}

#[test]
fn e1_pcm16_ax_starts_with_a_nonzero_seek_across_the_prefilled_ring() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16Seek, 1, false);
}

#[test]
fn e1_pcm16_ax_pause_and_resume_preserve_live_src_and_depop() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16Pause, 1, false);
}

#[test]
fn e1_pcm16_ax_pitch_update_keeps_live_phase_and_taps() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16Pitch, 1, false);
}

#[test]
fn e1_pcm16_ax_envelope_update_ramps_signed_pcm_without_resetting_src() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16Envelope, 1, false);
}

#[test]
fn e1_pcm16_ax_main_mix_ramps_stereo_pan_without_resetting_src() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16MainMix, 1, false);
}

#[test]
fn e1_pcm16_ax_aux_a_feeds_stereo_sends_through_a_guest_effect() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestPcm16AuxA, 1, false);
}

#[test]
fn e1_adpcm_ax_starts_at_a_nonzero_adpc_row_across_the_prefilled_ring() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestAdpcmSeek, 2, false);
}

#[test]
fn e1_adpcm_ax_preemptive_loop_covers_active_pair_and_singleton() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestActivePrefixAdpcmLoop, 2, false);
}

#[test]
fn e1_adpcm_ax_active_prefix_rearms_at_the_physical_wrap() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestActivePrefixAdpcmResume, 2, false);
}

#[test]
fn e1_adpcm_ax_preemptive_loop_publication_reloads_mounted_head_history() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestAdpcmPreemptiveLoop, 2, false);
}

#[test]
fn e1_adpcm_ax_returns_to_streaming_at_the_physical_wrap() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestAdpcmResumeStream, 2, false);
}

#[test]
fn e1_mounted_terminal_stop_plays_the_tail_and_completes_the_voice() {
    for codec in [0, 1, 2] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestTerminalStop, codec, false);
    }
}

#[test]
fn e1_mounted_terminal_stop_direct_src2_plays_the_fetched_samples_and_completes() {
    for codec in [0, 1, 2] {
        run_e1_brstm_ring_fixture(E1RingFixture::GuestTerminalStopNative, codec, false);
    }
}

#[test]
fn e1_mounted_terminal_stop_completes_a_mono_voice() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestMonoTerminalStop, 1, false);
}

#[test]
fn e1_mounted_terminal_stop_completes_the_pair_and_singleton() {
    run_e1_brstm_ring_fixture(E1RingFixture::GuestActivePrefixTerminalStop, 1, false);
}

const E1_PCM_LOOP_HEAD: [[i16; 2]; 2] = [[1024, -2048], [-3072, 4096]];
const E1_PCM_PRE_LOOP: [[i16; 2]; 2] = [[512, 768], [-1792, -2560]];
const E1_ACTIVE_PCM_SUCCESSOR: [[i16; 2]; 4] =
    [[1010, -1020], [2010, -2020], [3010, -3020], [9910, 9920]];
const E1_ACTIVE_PCM_PRIOR: [[i16; 2]; 4] =
    [[1100, -1500], [1700, -1900], [2100, -2400], [9100, 9100]];
const E1_ACTIVE_PCM_TERMINAL: [[i16; 2]; 4] =
    [[1000, -1200], [2000, -2200], [3000, -3200], [9000, 9000]];
const E1_ACTIVE_ADPCM_HEAD: [[i16; 3]; 4] =
    [[0x11, 100, -20], [0x21, -150, 30], [0x31, 75, -125], [0x41, -400, 220]];
const E1_ACTIVE_ADPCM_RESIDUALS: [[i16; 4]; 3] =
    [[3, -2, 5, -6], [2, -3, -4, 7], [-1, 4, 2, -8]];
const E1_ADPCM_LOOP_HEAD: [[i16; 3]; 2] = [[0x11, 100, -20], [0x21, -150, 30]];

#[derive(Clone, Copy, PartialEq, Eq)]
enum E1RingFixture {
    Guest,
    Manual,
    ManualOwnerChanged,
    GuestRead,
    GuestPartialPcm,
    GuestPcmLoopUpdate,
    GuestPcmPreemptiveLoop,
    GuestPcmForwardLoop,
    GuestAdpcmPreemptiveLoop,
    GuestAdpcmResumeStream,
    GuestTerminalStop,
    GuestTerminalStopNative,
    GuestMonoTerminalStop,
    GuestActivePrefixTerminalStop,
    GuestActivePrefixPcmLoop,
    GuestPcm16Seek,
    GuestPcm16Pause,
    GuestPcm16Pitch,
    GuestPcm16Envelope,
    GuestPcm16MainMix,
    GuestPcm16AuxA,
    GuestAdpcmSeek,
    GuestActivePrefixAdpcmLoop,
    GuestActivePrefixAdpcmResume,
    QueuedRead,
    QueuedRebound,
    ReusedPlayer,
    GuestMono,
    QueuedMono,
    GuestLaterPair,
    QueuedLaterPair,
    GuestLaterSingle,
    QueuedLaterSingle,
    GuestLimited,
    QueuedLimited,
    GuestActivePrefix,
    QueuedActivePrefix,
}

fn run_e1_ring_copy_wait(
    system: &mut System,
    file: &[u8],
    observed: nw4r_stream::E1StereoRefill,
    queued: Option<([u32; 2], bool)>,
    buffers: [u32; 2],
    fd: u32,
    first_channel: u32,
) {
    const COPY: u32 = 0x8027_DA00;
    const READ_SETUP: u32 = COPY + 0x40;
    const SECOND_COPY: u32 = COPY + 0x90;
    const READER: u32 = 0x8022_A750;
    const FLUSH: u32 = 0x8001_8000;
    const STAGING: u32 = 0x8041_2FA0;
    const FILE_START: u32 = 0x8000;
    let mr = |dst: u32, src: u32| 0x7C00_0378 | (src << 21) | (dst << 16) | (src << 11);
    let mtctr = |src: u32| 0x7C09_03A6 | (src << 21);
    let branch = |from, to: u32| 0x4800_0000 | (to.wrapping_sub(from) & 0x03FF_FFFC);
    let mono = observed.bytes_read == 32;
    let prior_commits = system.e1_ring_copy_commits();
    let position = observed.offset + 0x20 + 32 * first_channel;
    system.mem.ram_mut(FLUSH, 12).unwrap().fill(0);

    // Reissue the prepared DI read from the authored virtual reader body.
    system.mem.write_u32(0x7024, observed.bytes_read).unwrap();
    system
        .mem
        .write_u32(0x7028, (FILE_START + position) / 4)
        .unwrap();
    for (i, word) in [6, 0, fd, 0x71, 0x7020, 0x20, STAGING, observed.bytes_read]
        .into_iter()
        .enumerate()
    {
        system.mem.write_u32(0x5000 + 4 * i as u32, word).unwrap();
    }
    let mut write = |addr, words: &[u32]| {
        for (i, &word) in words.iter().enumerate() {
            let address = addr + 4 * i as u32;
            if system.mem.read_u32(address) != Ok(word) {
                system.mem.write_u32(address, word).unwrap();
            }
        }
    };
    write(COPY + 8, &[mtctr(30), 0x4E80_0420]); // after the guest flush marker
    write(
        READ_SETUP,
        &[
            0x92F2_0018, // stw r23,0x18(r18), new file cursor
            mr(3, 18),
            mr(4, 16),
            mr(5, 26),
            mtctr(19),
            0x4E80_0421, // virtual bctrl
            mr(3, 14),
            mr(4, 16),
            mr(5, 17),
            mr(10, 24),
            mr(30, 25),
            branch(READ_SETUP + 44, COPY),
        ],
    );
    write(
        SECOND_COPY,
        &[
            mr(3, 15),
            0x3890_0020,
            mr(5, 17),
            0x3958_0004,
            mr(30, 21),
            branch(SECOND_COPY + 20, COPY),
        ],
    );
    write(
        READER,
        &[
            0x3CE0_CD00,
            0x3900_5000, // lis r7,0xcd00; li r8,0x5000
            0x3920_0001,
            0x9107_0000,
            0x9127_0004,
            0x8127_0004,
            0x7129_0002,
            0x4182_FFF8, // wait for request acknowledgment
            0x3920_0002,
            0x9107_0000,
            0x9127_0004,
            0x8127_0004,
            0x7129_0004,
            0x4182_FFF8, // wait for reply
            0x3920_0004,
            0x9107_0000,
            0x9127_0004,
            0x80E0_5004,
            0x2C07_0001,
            0x4082_0018, // verify IOS read succeeded
            0x80E3_0018,
            0x7CE7_2A14,
            0x90E3_0018,
            mr(3, 5),
            0x4E80_0020,
            0x3860_FFFF,
            0x4E80_0020,
        ],
    );
    system.cpu.gpr[14..26].copy_from_slice(&[
        buffers[0],
        buffers[1],
        STAGING,
        32,
        observed.file_stream,
        READER,
        0,
        PARK,
        0,
        position,
        FLUSH,
        if mono { PARK } else { SECOND_COPY },
    ]);
    system.cpu.gpr[26] = observed.bytes_read;
    // Run a copy with the same branch, arguments, descriptor cursor and
    // staged bytes as the later qualified first copy. Only the later copy
    // follows the observed successful virtual read.
    system.cpu.gpr[30] = if mono { PARK } else { READ_SETUP };
    system.cpu.gpr[10] = FLUSH + 8;
    system.cpu.gpr[3..6].copy_from_slice(&[buffers[0], STAGING, 32]);
    if let Some((vpbs, rebound)) = queued {
        let sources = &vpbs[..if mono { 1 } else { 2 }];
        let file_start = u64::from(FILE_START);
        assert!(system
            .queue_e1_mounted_ring_copy(file_start + 4, file, observed, sources)
            .is_err());
        let mut wrong_file = file.to_vec();
        wrong_file[0x64] ^= 1;
        assert!(system
            .queue_e1_mounted_ring_copy(file_start, &wrong_file, observed, sources)
            .is_err());
        let multi_channel = system.mem.read_u32(observed.player + 0xC8).unwrap() > 2;
        if first_channel == 0 && !multi_channel {
            system
                .queue_e1_mounted_ring_copy(file_start, file, observed, sources)
                .unwrap();
        } else {
            assert!(system
                .queue_e1_mounted_ring_copy(file_start, file, observed, sources)
                .is_err());
            let queue = |system: &mut System, first, sources: &[u32]| {
                system.queue_e1_mounted_channel_batch_ring_copy(
                    file_start, file, observed, first, sources,
                )
            };
            let first = first_channel as usize;
            assert!(queue(system, 1, sources).is_err());
            assert!(queue(system, first, &[]).is_err());
            if sources.len() == 2 {
                assert!(queue(system, first, &[sources[1], sources[0]]).is_err());
            }
            let peer = if first == 0 { 2 } else { 0 };
            let first_ring = observed.player + 0x818 + peer * 0x34;
            let previous = system.mem.read_u32(first_ring).unwrap();
            let alias = (buffers[0] - 32) ^ 0x4000_0000;
            system.mem.write_u32(first_ring, alias).unwrap();
            assert!(queue(system, first, sources).is_err());
            system.mem.write_u32(first_ring, previous).unwrap();
            queue(system, first, sources).unwrap();
        }
        if rebound {
            let replacement = observed.file_stream + 0x100;
            let descriptor = system.mem.ram(observed.file_stream, 0x60).unwrap().to_vec();
            system
                .mem
                .ram_mut(replacement, 0x60)
                .unwrap()
                .copy_from_slice(&descriptor);
            system
                .mem
                .write_u32(observed.player + 0x808, replacement)
                .unwrap();
        }
    }
    system.cpu.pc = COPY;
    if mono {
        system.run_field(system.cpu.cycles + 64).unwrap();
        assert_eq!(system.cpu.pc, PARK);
        assert_eq!(system.mem.read_u32(FLUSH + 8), Ok(buffers[0]));
        assert_eq!(system.e1_ring_copy_commits(), prior_commits);
        system.cpu.pc = READ_SETUP;
    }
    system.run_field(system.cpu.cycles + 1800).unwrap();
    assert_eq!(system.cpu.pc, PARK);
    for (offset, value) in [
        (0, buffers[0]),
        (4, if mono { 0 } else { buffers[1] }),
        (8, buffers[0]),
    ] {
        assert_eq!(system.mem.read_u32(FLUSH + offset), Ok(value));
    }
    assert_eq!(system.mem.read_u32(0x5000), Ok(8)); // guest IPC replied
    assert_eq!(system.mem.read_u32(0x5004), Ok(1));
    assert_eq!(
        system.mem.read_u32(observed.file_stream + 0x18),
        Ok(position + observed.bytes_read)
    );
    let read = observed.bytes_read as usize;
    for (i, buffer) in buffers.into_iter().take(read / 32).enumerate() {
        let begin = position as usize + 32 * i;
        assert_eq!(system.mem.ram(buffer, 32), Some(&file[begin..begin + 32]));
    }
    if mono {
        assert_eq!(system.mem.ram(buffers[1], 32), Some([0; 32].as_slice()));
    }
    if let Some((vpbs, true)) = queued {
        assert_eq!(system.e1_ring_copy_commits(), (0, 0));
        assert_eq!(system.verify_e1_stereo_refill(file, observed), None);
        assert!(
            system
                .queue_e1_mounted_ring_copy(u64::from(FILE_START), file, observed, &vpbs)
                .is_err()
        );
        system
            .mem
            .write_u32(observed.player + 0x808, observed.file_stream)
            .unwrap();
        system
            .queue_e1_mounted_ring_copy(u64::from(FILE_START), file, observed, &vpbs)
            .unwrap();
        system.cancel_e1_ring_copy();
    }
}

fn assert_e1_stream_copy_lifetimes(
    system: &mut System,
    file: &[u8],
    observed: nw4r_stream::E1StereoRefill,
    vpbs: [u32; 2],
    buffers: [u32; 2],
    fd: u32,
) {
    const STOP: u32 = 0x8027_D160;
    const PREPARE: u32 = 0x8027_CD20;
    const REACQUIRE: u32 = ACTOR + 0x2E00;
    const RELOCATED_PREPARE: u32 = ACTOR + 0x2E20;
    const OTHER_PLAYER: u32 = 0x80F8_0000;
    const COPY: u32 = 0x8027_DA00;
    const STAGING: u32 = 0x8041_2FA0;
    const DISC_EXTENT: u64 = 0x8000;
    const STOP_OPS: [u32; 10] = [
        0x3800_0000, // Discard the old file and release its ring and track.
        0x9003_0808,
        0x9003_0818,
        0x9003_084C,
        0x9003_0B5C,
        0x9803_0102,
        0x9803_0103,
        0x9803_0101,
        0x6000_0000,
        0x4E80_0020,
    ];
    const PREPARE_OPS: [u32; 10] = [
        0x9083_0808, // Republish the FileStream and caller position.
        0x90A3_014C,
        0x90C3_0150,
        0x3800_0000,
        0x9803_0104,
        0x9803_0105,
        0x9803_0106,
        0x3800_0001,
        0x9803_0101,
        0x4E80_0020,
    ];
    const REACQUIRE_OPS: [u32; 4] = [0x90E3_0B5C, 0x9103_0818, 0x9123_084C, 0x4E80_0020];
    system.mem.write_u32(STOP - 4, 0x6000_0000).unwrap();
    for (pc, body) in [
        (STOP, STOP_OPS.as_slice()),
        (PREPARE, &PREPARE_OPS),
        (RELOCATED_PREPARE, &PREPARE_OPS),
        (REACQUIRE, &REACQUIRE_OPS),
    ] {
        for (i, &word) in body.iter().enumerate() {
            system.mem.write_u32(pc + 4 * i as u32, word).unwrap();
        }
    }
    let player = observed.player;
    let snapshot = |system: &System| {
        let player = system.mem.ram(player, 0xB60).unwrap();
        let descriptor = system.mem.ram(observed.file_stream, 0x60).unwrap();
        let vpb = vpbs.map(|address| system.mem.ram(address, 0x168).unwrap().to_vec());
        let ports = [0x808, 0x818, 0x84C, 0xB5C]
            .map(|at| u32::from_be_bytes(player[at..at + 4].try_into().unwrap()));
        (ports, descriptor.to_vec(), vpb)
    };
    let call = |system: &mut System, pc, args: [u32; 7], steps| {
        let mut cpu = system.cpu.clone();
        system.cpu.pc = pc;
        system.cpu.lr = PARK;
        system.cpu.gpr[3..10].copy_from_slice(&args);
        if steps == 0 {
            system.run_field(system.cpu.cycles + 32).unwrap();
        } else {
            system.run_slice(steps, |_, _, _| true).unwrap();
        }
        assert_eq!(system.cpu.pc, PARK);
        cpu.cycles = system.cpu.cycles;
        system.cpu = cpu;
    };
    let stop =
        |system: &mut System, address| call(system, STOP - 4, [address, 0, 0, 0, 0, 0, 0], 0);
    let [file_stream, left, right, voice] = snapshot(system).0;
    assert_eq!(file_stream, observed.file_stream);
    let args = [
        player,
        file_stream,
        system.mem.read_u32(player + 0x14C).unwrap(),
        system.mem.read_u32(player + 0x150).unwrap(),
        voice,
        left,
        right,
    ];
    run_e1_ring_copy_wait(system, file, observed, None, buffers, fd, 0);
    // Cache a decoded fall-through block before any trial installs its stops.
    stop(system, OTHER_PLAYER);
    let initial = snapshot(system);
    system
        .queue_e1_mounted_ring_copy(DISC_EXTENT, file, observed, &vpbs)
        .unwrap();
    stop(system, OTHER_PLAYER);
    assert!(system.memcpy_uses_interpreter());
    stop(system, player);
    assert_eq!(system.mem.read_u32(player + 0x808), Ok(0));
    assert_eq!(system.mem.read_u32(player + 0xB5C), Ok(0));
    assert_eq!(system.mem.read_u8(player + 0x101), Ok(0));
    // Isolate Stop: run equivalent prepare stores away from its watched entry.
    call(system, RELOCATED_PREPARE, args, PREPARE_OPS.len() as u64);
    call(system, REACQUIRE, args, REACQUIRE_OPS.len() as u64);
    assert_eq!(snapshot(system), initial);
    run_e1_ring_copy_wait(system, file, observed, None, buffers, fd, 0);
    assert_eq!(
        system.e1_ring_copy_commits(),
        (0, 0),
        "the stopped player must not carry a queued trial"
    );

    // Arm directly at the real copy call after the preceding completed read.
    system.cpu.pc = COPY;
    system.cpu.gpr[3..6].copy_from_slice(&[buffers[0], STAGING, 32]);
    system.run_slice(1, |_, _, _| true).unwrap();
    assert!(system.arm_e1_stereo_ring_copy(file, observed, vpbs));
    let prepared = snapshot(system);
    let mut other_args = args;
    other_args[0] = OTHER_PLAYER;
    call(system, PREPARE, other_args, PREPARE_OPS.len() as u64);
    assert!(system.memcpy_uses_interpreter());
    call(system, PREPARE, args, PREPARE_OPS.len() as u64);
    assert_eq!(snapshot(system), prepared);
    run_e1_ring_copy_wait(system, file, observed, None, buffers, fd, 0);
    assert_eq!(
        system.e1_ring_copy_commits(),
        (0, 0),
        "the reprepared player must not carry an armed trial"
    );
    run_e1_ring_copy_wait(system, file, observed, Some((vpbs, false)), buffers, fd, 0);
    assert_eq!(system.e1_ring_copy_commits(), (2, 64));
}

fn run_e1_brstm_ring_copy(mode: E1RingFixture) -> (Vec<u8>, u64, Vec<i16>) {
    run_e1_brstm_ring_fixture(mode, 2, false)
}

fn assert_e1_completed_active_prefix(
    system: &mut System,
    file: &[u8],
    tail: nw4r_stream::E1StreamRefill,
    buffers: [u32; 4],
    fd: u32,
    mode: E1RingFixture,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FMT_ADPCM, FMT_PCM16, FRAME, pb};

    const VPB: u32 = 0x8001_2000;
    const TRACK_VOICE: u32 = 0x8001_3980;
    const AX_VOICE: u32 = 0x8001_4000;
    const GENERATION: u64 = 7;
    let queued = mode == E1RingFixture::QueuedActivePrefix;
    let resume = mode == E1RingFixture::GuestActivePrefixAdpcmResume;
    let adpcm_loop = mode == E1RingFixture::GuestActivePrefixAdpcmLoop || resume;
    let sources = [VPB + 0x168, VPB + 0x2D0, VPB];
    let pbs = [
        AX_TEST_PB + pb::SIZE as u32,
        AX_TEST_PB + 2 * pb::SIZE as u32,
        AX_TEST_PB,
    ];
    let track = tail.player + 0xB58 + 0x38;
    for (address, value) in [
        (0x8042_A614, 3),
        (tail.player + 0x80C, 2),
        (track + 4, TRACK_VOICE),
        (track + 0xC, 2),
        (TRACK_VOICE + 0x8C, 2),
        (TRACK_VOICE + 0x90, 1),
        (TRACK_VOICE + 0x94, 0x8027_EEF0),
        (TRACK_VOICE + 0x98, track),
        (sources[2] + 0x28 + pb::NEXT, pbs[0]),
        (sources[2] + 0x28 + pb::MIXER_CONTROL, 3),
    ] {
        system.mem.write_u32(address, value).unwrap();
    }
    system.mem.ram_mut(track, 1).unwrap()[0] = 1;
    system
        .mem
        .ram_mut(track + 0x10, 2)
        .unwrap()
        .copy_from_slice(&[0, 1]);
    system
        .mem
        .write_u16(sources[2] + 0x28 + pb::MIXER + 4, 0x8000)
        .unwrap();
    for i in 0..2 {
        let source = sources[i];
        let ax_voice = AX_VOICE + 0x80 * (i as u32 + 1);
        let image = source + 0x28;
        let physical = buffers[i] & 0x1FFF_FFFF;
        let start = if adpcm_loop { 2 * physical + 2 } else { physical / 2 };
        for (address, value) in [
            (source + 0x10, 0x8026_26F0),
            (source + 0x14, ax_voice),
            (source + 0x18, i as u32 + 1),
            (source + 0x1C, 0x8000_0000),
            (ax_voice, source),
            (ax_voice + 0x38, 0x8028_1EF0),
            (ax_voice + 0x3C, TRACK_VOICE),
            (TRACK_VOICE + 0x0C + 0x10 * i as u32, ax_voice),
            (image + pb::NEXT, if i == 0 { pbs[1] } else { 0 }),
            (image + 4, pbs[i]),
            (image + pb::MIXER_CONTROL, 1 << i),
            (image + pb::CUR_ADDR, start),
            (image + pb::END_ADDR, start + 9),
            (image + pb::LOOP_ADDR, start - 1),
        ] {
            system.mem.write_u32(address, value).unwrap();
        }
        for (offset, value) in [
            (pb::RUNNING, 1),
            (pb::SRC_TYPE, 2),
            (pb::FORMAT, if adpcm_loop { FMT_ADPCM } else { FMT_PCM16 }),
            (pb::ADPCM_GAIN, if adpcm_loop { 0 } else { 0x800 }),
            (pb::MIXER + 4 * i as u32, 0x8000),
            (pb::VOL_ENV, 0x8000),
        ] {
            system.mem.write_u16(image + offset, value).unwrap();
        }
    }
    if mode == E1RingFixture::GuestActivePrefixPcmLoop || adpcm_loop {
        return assert_e1_active_prefix_loop(system, file, tail, fd, sources, pbs, resume);
    }
    if mode == E1RingFixture::GuestActivePrefixTerminalStop {
        let played = assert_e1_mounted_terminal_stop(
            system,
            file,
            tail,
            fd,
            sources,
            [[4000, 5000], [-4400, -5400]],
            true,
        );
        assert_eq!(system.mem.read_u32(tail.file_stream + 0x18), Ok(0x2E0));
        assert_eq!(system.mem.ram(buffers[3] - 32, 32), Some(&[0xA6; 32][..]));
        assert_eq!(system.mem.ram(buffers[3], 32), Some(&[0x6C; 32][..]));
        return played;
    }

    let pair = nw4r_stream::E1StreamRefill {
        bytes_read: 64,
        ..tail
    };
    run_e1_ring_copy_wait(
        system,
        file,
        pair,
        queued.then_some(([sources[0], sources[1]], false)),
        [buffers[0], buffers[1]],
        fd,
        0,
    );
    let first = system
        .capture_e1_ax_ring_batch(file, pair, 0, GENERATION, &sources[..2])
        .unwrap();
    let code_epoch = system.mem.code_epoch();
    run_e1_ring_copy_wait(
        system,
        file,
        tail,
        queued.then_some(([sources[2], 0], false)),
        [buffers[2], 0x9000_6800],
        fd,
        2,
    );
    assert_eq!(
        system.e1_ring_copy_commits(),
        if queued { (3, 96) } else { (0, 0) }
    );
    assert_eq!(system.mem.code_epoch(), code_epoch);
    assert_eq!(system.mem.ram(buffers[3], 32).unwrap(), &[0x6C; 32]);
    assert_eq!(system.mem.read_u32(tail.file_stream + 0x18), Ok(0x2E0));
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    let steps = system.steps;

    assert!(system
        .capture_e1_ax_ring_batch(file, pair, 0, GENERATION, &sources[..2])
        .is_none());
    let last = system
        .capture_e1_ax_ring_batch(file, tail, 2, GENERATION, &sources[2..])
        .unwrap();
    let rebound = system
        .capture_e1_ax_ring_batch(file, tail, 2, GENERATION + 1, &sources[2..])
        .unwrap();
    let mixed = [first, rebound];
    assert!(system
        .capture_e1_active_ax_publication::<3>(file, &mixed, GENERATION)
        .is_none());
    let [first, _] = mixed;
    let batches = [first, last];
    let capture = |system: &System, batches, generation| {
        system.capture_e1_active_ax_publication::<3>(file, batches, generation)
    };
    assert!(capture(system, &batches[..1], GENERATION).is_none());
    assert!(capture(system, &batches, GENERATION + 1).is_none());
    for address in [
        buffers[0] + 28,
        sources[0] + 0x14,
        tail.player + 0x818,
        tail.player + 0x808,
        tail.file_stream + 0x58,
    ] {
        let old = system.mem.read_u32(address).unwrap();
        system.mem.write_u32(address, old ^ 8).unwrap();
        assert!(
            capture(system, &batches, GENERATION).is_none(),
            "{address:08x}"
        );
        system.mem.write_u32(address, old).unwrap();
    }
    let publication = system
        .capture_e1_active_ax_publication::<3>(file, &batches, GENERATION)
        .expect("active prefix retains the first pair after the singleton reuses staging");
    assert!(system
        .verify_e1_ax_published(&publication, GENERATION)
        .is_none());

    const CODE: u32 = ACTOR + 0x1000;
    const READBACK: u32 = ACTOR + 0x1300;
    let indexed_pb = [0x808D_AF88, 0x80A3_0018, 0x1CA5_0140, 0x7C84_2A14];
    let mut code = indexed_pb.to_vec();
    for offset in (0..pb::SIZE as u32).step_by(4) {
        code.extend([0x80C3_0000 | (0x28 + offset), 0x90C4_0000 | offset]);
    }
    code.push(0x9003_001C);
    for (i, word) in code.into_iter().enumerate() {
        system.mem.write_u32(CODE + 4 * i as u32, word).unwrap();
    }
    for (source, dsp) in sources.into_iter().zip(pbs) {
        system.cpu.pc = CODE;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = source;
        system.run_slice(165, |_, _, _| true).unwrap();
        assert_eq!(
            system.mem.ram(dsp, pb::SIZE),
            system.mem.ram(source + 0x28, pb::SIZE)
        );
    }
    let published = system
        .verify_e1_ax_published(&publication, GENERATION)
        .unwrap();
    assert_eq!(published.parameter_blocks(), pbs);

    system.hw.borrow_mut().dsp.ax.set_native_direct_src2(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let played = play_ax_ppc_dma_block_at(system, start);
    let frames = played.as_chunks::<2>().0;
    assert_eq!(&frames[..10], &[[4000, 5000], [-4400, -5400]].repeat(5));
    assert_eq!(frames[10..], [[0, 0]; FRAME - 10]);
    assert_eq!(system.hw.borrow().dsp.ax.voices_ended, 3);
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));

    for (i, word) in indexed_pb.into_iter().enumerate() {
        system.mem.write_u32(READBACK + 4 * i as u32, word).unwrap();
    }
    for (i, (src, dst)) in [(0x10, 0x38), (0x6A, 0x92), (0x7A, 0xA2), (0x7C, 0xA4)]
        .into_iter()
        .enumerate()
    {
        system
            .mem
            .write_u32(READBACK + 16 + 8 * i as u32, 0xA0C4_0000 | src)
            .unwrap();
        system
            .mem
            .write_u32(READBACK + 20 + 8 * i as u32, 0xB0C3_0000 | dst)
            .unwrap();
    }
    for (source, dsp) in sources.into_iter().zip(pbs) {
        system.cpu.pc = READBACK;
        system.cpu.gpr[3] = source;
        system.run_slice(12, |_, _, _| true).unwrap();
        assert_eq!(system.mem.read_u16(source + 0x38), Ok(0));
        assert_eq!(system.mem.read_u16(source + 0x92), Ok(0x8000));
        assert_eq!(
            system.mem.read_u32(source + 0xA2),
            system.mem.read_u32(dsp + pb::LOOP_ADDR)
        );
    }
    assert!(system.verify_e1_ax_readback(&published, GENERATION));
    assert!(!system.verify_e1_ax_readback(&published, GENERATION + 1));
    (cpu.into_bytes(), steps, played)
}

fn run_e1_brstm_ring_fixture(
    mode: E1RingFixture,
    codec: u32,
    occupied: bool,
) -> (Vec<u8>, u64, Vec<i16>) {
    use crate::nw4r_stream::{E1StereoRefill, VerifiedStereoRefill};
    use hw::ax::{FMT_ADPCM, FMT_PCM8, FMT_PCM16, FRAME, pb};

    const FILE_WORDS: u32 = 0x2000;
    const DATA: u32 = 0x200;
    const PLAYER: u32 = 0x8000_A000;
    const STREAM: u32 = 0x8000_C000;
    const STAGING: u32 = 0x8041_2FA0;
    let adpcm_loop = matches!(
        mode,
        E1RingFixture::GuestAdpcmPreemptiveLoop | E1RingFixture::GuestAdpcmResumeStream
    );
    let pcm_forward = mode == E1RingFixture::GuestPcmForwardLoop;
    let terminal_stop = matches!(
        mode,
        E1RingFixture::GuestTerminalStop
            | E1RingFixture::GuestTerminalStopNative
            | E1RingFixture::GuestMonoTerminalStop
    );
    let terminal_prefix = mode == E1RingFixture::GuestActivePrefixTerminalStop;
    let adpcm_seek = mode == E1RingFixture::GuestAdpcmSeek;
    let pause = mode == E1RingFixture::GuestPcm16Pause;
    let startup_seek = pause
        || adpcm_seek
        || matches!(
            mode,
            E1RingFixture::GuestPcm16Seek
                | E1RingFixture::GuestPcm16Pitch
                | E1RingFixture::GuestPcm16Envelope
                | E1RingFixture::GuestPcm16MainMix
                | E1RingFixture::GuestPcm16AuxA
        );
    let prefix_adpcm_loop = matches!(
        mode,
        E1RingFixture::GuestActivePrefixAdpcmLoop | E1RingFixture::GuestActivePrefixAdpcmResume
    );
    let prefix_loop = mode == E1RingFixture::GuestActivePrefixPcmLoop || prefix_adpcm_loop;
    let preemptive_loop =
        mode == E1RingFixture::GuestPcmPreemptiveLoop || pcm_forward || adpcm_loop || prefix_loop;
    let loop_update = mode == E1RingFixture::GuestPcmLoopUpdate || preemptive_loop;
    let bases = [
        0x9000_5000,
        if loop_update || terminal_stop || startup_seek {
            0x9000_5800
        } else {
            0xD000_5800
        },
    ];
    const EARLY_BASES: [u32; 2] = [0x9000_4800, 0xD000_4C00];
    const INACTIVE_BASE: u32 = 0x9000_6400;
    let early_bases = if terminal_prefix || prefix_loop {
        [0x9000_4800, 0x9000_4C00]
    } else {
        EARLY_BASES
    };
    let active_prefix = matches!(
        mode,
        E1RingFixture::GuestActivePrefix
            | E1RingFixture::QueuedActivePrefix
            | E1RingFixture::GuestActivePrefixTerminalStop
            | E1RingFixture::GuestActivePrefixPcmLoop
            | E1RingFixture::GuestActivePrefixAdpcmLoop
            | E1RingFixture::GuestActivePrefixAdpcmResume
    );
    let limited = matches!(
        mode,
        E1RingFixture::GuestLimited | E1RingFixture::QueuedLimited
    ) || active_prefix;
    let mono = matches!(
        mode,
        E1RingFixture::GuestMono
            | E1RingFixture::QueuedMono
            | E1RingFixture::GuestMonoTerminalStop
            | E1RingFixture::GuestLaterSingle
            | E1RingFixture::QueuedLaterSingle
            | E1RingFixture::GuestLimited
            | E1RingFixture::QueuedLimited
    ) || active_prefix;
    let later = matches!(
        mode,
        E1RingFixture::GuestLaterPair
            | E1RingFixture::QueuedLaterPair
            | E1RingFixture::GuestLaterSingle
            | E1RingFixture::QueuedLaterSingle
            | E1RingFixture::GuestLimited
            | E1RingFixture::QueuedLimited
    ) || active_prefix;
    let channels = if mono { 1u32 } else { 2 };
    let first_channel = if later { 2 } else { 0 };
    let active_channels = first_channel + channels;
    let file_channels = active_channels + u32::from(limited);
    let full_blocks = if startup_seek {
        6
    } else {
        u32::from(limited || loop_update || terminal_stop) + u32::from(preemptive_loop)
    };
    let bytes_read = 32 * channels;
    let payload_bytes = 32 * file_channels * (full_blocks + 1);
    let block_start = DATA + full_blocks * file_channels * 32;
    let first_read = if startup_seek { DATA + 64 } else { block_start };
    let read_start = first_read + 32 * first_channel;
    let slot = if startup_seek {
        0
    } else if preemptive_loop {
        2
    } else {
        1
    };
    let ring_buffers = bases.map(|base| base + 32 * slot);
    let (player_mode, ax_format, gain, full_samples, tail_bytes) = match codec {
        0 => (2, FMT_PCM8, 0x100, 32, 10),
        1 => (1, FMT_PCM16, 0x800, 16, 20),
        2 => (3, FMT_ADPCM, 0, 56, 6),
        _ => unreachable!(),
    };
    let pcm: [[i16; 2]; 2] = if codec == 0 {
        [[-32512, 1792], [2304, -28672]]
    } else {
        [[-32511, 1791], [2303, -28671]]
    };
    let payloads = [
        [0, 0x3E, 0x3E, 0x3E, 0x3E, 0x3E],
        [0, 0x14, 0x14, 0x14, 0x14, 0x14],
    ];
    let mut file = vec![0; (DATA + payload_bytes) as usize];
    file[..8].copy_from_slice(b"RSTM\xFE\xFF\x01\x00");
    for (offset, value) in [
        (0x08, DATA + payload_bytes),
        (0x0C, 0x0040_0002),
        (0x10, 0x40),
        (0x14, DATA - 0x60),
        (0x20, DATA - 0x20),
        (0x24, 0x20 + payload_bytes),
        (0x40, u32::from_be_bytes(*b"HEAD")),
        (0x44, DATA - 0x60),
        (0x48, 0x0100_0000),
        (0x4C, 0x18),
        (0x58, 0x0100_0000),
        (0x5C, 0x5C),
        (0x60, codec << 24 | (file_channels << 8)),
        (0x64, 32_000 << 16),
        (0x6C, 10 + full_samples * full_blocks),
        (0x70, DATA),
        (0x74, full_blocks + 1),
        (0x78, 32),
        (0x7C, full_samples),
        (0x80, tail_bytes),
        (0x84, 10),
        (0x88, 32),
        (0xA4, file_channels << 24),
        ((DATA - 0x20) as usize, u32::from_be_bytes(*b"DATA")),
        ((DATA - 0x1C) as usize, 0x20 + payload_bytes),
        ((DATA - 0x18) as usize, 0x18),
    ] {
        file[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
    }
    for ch in 0..file_channels as usize {
        let descriptor = 0xC8 + 0x38 * ch;
        let reference = 0xA8 + 8 * ch;
        for (offset, value) in [
            (reference, 0x0100_0000u32),
            (reference + 4, (descriptor - 0x48) as u32),
            (descriptor, 0x0100_0000),
            (descriptor + 4, (descriptor - 0x40) as u32),
        ] {
            file[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
        }
    }
    if later {
        for (channel, byte) in [0x56, 0x72].into_iter().enumerate() {
            let at = block_start as usize + 32 * channel;
            file[at + 1..at + 6].fill(byte);
            file[at + 6..at + 32].fill(byte ^ 0xFF);
        }
        assert_eq!(
            hw::brstm::BrstmRing::parse(&file).map(|stream| stream.channel_count()),
            Ok(file_channels as usize)
        );
    }
    for (i, payload) in payloads.iter().take(channels as usize).enumerate() {
        let at = read_start as usize + i * 32;
        if codec == 2 {
            file[at..at + 6].copy_from_slice(payload);
        } else {
            for sample in 0..10 {
                let bytes = pcm[sample % 2][i].to_be_bytes();
                if codec == 0 {
                    file[at + sample] = bytes[0];
                } else {
                    file[at + 2 * sample..at + 2 * sample + 2].copy_from_slice(&bytes);
                }
            }
        }
        file[at + tail_bytes as usize..at + 32].fill([0xBD, 0xF2][i]);
    }
    if limited {
        for (channel, byte) in [0x15, 0x26, 0x37, 0x48].into_iter().enumerate() {
            let at = DATA as usize + 32 * channel;
            for frame in file[at..at + 32].as_chunks_mut::<8>().0 {
                frame[1..].fill(byte);
            }
        }
        let inactive = (block_start + 3 * 32) as usize;
        file[inactive + 1..inactive + 6].fill(0x59);
        file[inactive + 6..inactive + 32].fill(0xF5);
    }
    if active_prefix && !prefix_adpcm_loop {
        for (channel, samples) in [[1000i16, -1200], [2000, -2200], [3000, -3200], [9000, 9000]]
            .into_iter()
            .enumerate()
        {
            let begin = block_start as usize + 32 * channel;
            for sample in 0..10 {
                file[begin + sample * 2..begin + sample * 2 + 2]
                    .copy_from_slice(&samples[sample % 2].to_be_bytes());
            }
            file[begin + 20..begin + 32].fill(0xD0 + channel as u8);
        }
        if terminal_prefix {
            for (channel, samples) in [[1100i16, -1500], [1700, -1900], [2100, -2400], [9100, 9100]]
                .into_iter()
                .enumerate()
            {
                let begin = DATA as usize + 32 * channel;
                for sample in 0..16 {
                    file[begin + sample * 2..begin + sample * 2 + 2]
                        .copy_from_slice(&samples[sample % 2].to_be_bytes());
                }
            }
        }
    }
    if adpcm_loop {
        file[0x61] = 1;
        for (channel, history) in E1_ADPCM_LOOP_HEAD.into_iter().enumerate() {
            let record = 0xD0 + channel * 0x38;
            let coefficient = record + 4 * (channel + 1) + 2;
            file[coefficient..coefficient + 2].copy_from_slice(&2048i16.to_be_bytes());
            for (i, value) in history.into_iter().enumerate() {
                let at = record + 0x28 + 2 * i;
                file[at..at + 2].copy_from_slice(&value.to_be_bytes());
            }
            for (block, packed) in [[0x33, 0xEE], [0x22, 0xDD], [0xFF, 0x44]]
                .into_iter()
                .enumerate()
            {
                let at = DATA as usize + 64 * block + 32 * channel;
                let playable = if block == 2 { 6 } else { 32 };
                for frame in file[at..at + playable].chunks_mut(8) {
                    frame[0] = history[0] as u8 - u8::from(block != 0);
                    frame[1..].fill(packed[channel]);
                }
            }
        }
    } else if terminal_stop && codec == 2 {
        for (channel, byte) in [0x17, 0xE4].into_iter().enumerate() {
            file[DATA as usize + 32 * channel + 31] = byte;
        }
    } else if prefix_adpcm_loop {
        file[0x61] = 1;
        for (channel, [predictor, recent, previous]) in E1_ACTIVE_ADPCM_HEAD.into_iter().enumerate()
        {
            let record = 0xD0 + channel * 0x38;
            let coefficient = record + 4 * (channel + 1) + 2;
            file[coefficient..coefficient + 2].copy_from_slice(&2048i16.to_be_bytes());
            for (i, value) in [predictor, recent, previous].into_iter().enumerate() {
                let address = record + 0x28 + 2 * i;
                file[address..address + 2].copy_from_slice(&value.to_be_bytes());
            }
            for (row, residuals) in E1_ACTIVE_ADPCM_RESIDUALS.into_iter().enumerate() {
                let at = DATA as usize + 32 * (4 * row + channel);
                let length = if row == 2 { 6 } else { 32 };
                let nibble = residuals[channel] as u8 & 15;
                for frame in file[at..at + length].chunks_mut(8) {
                    frame[0] = predictor as u8 - u8::from(row != 0);
                    frame[1..].fill(nibble << 4 | nibble);
                }
            }
        }
    } else if prefix_loop {
        file[0x61] = 1;
        for (row, samples) in [
            E1_ACTIVE_PCM_SUCCESSOR,
            E1_ACTIVE_PCM_PRIOR,
            E1_ACTIVE_PCM_TERMINAL,
        ]
        .into_iter()
        .enumerate()
        {
            for (channel, pcm) in samples.into_iter().enumerate() {
                let begin = DATA as usize + 32 * (4 * row + channel);
                let count = if row == 2 { 10 } else { 16 };
                for (sample, bytes) in file[begin..begin + 2 * count]
                    .as_chunks_mut::<2>()
                    .0
                    .iter_mut()
                    .enumerate()
                {
                    *bytes = pcm[sample % 2].to_be_bytes();
                }
            }
        }
    } else if adpcm_seek {
        const ADPC: usize = 0x180;
        for (at, word) in [
            (0x0C, 0x0040_0003),
            (0x14, ADPC as u32 - 0x40),
            (0x18, ADPC as u32),
            (0x1C, 0x40),
            (0x44, ADPC as u32 - 0x40),
            (0x8C, full_samples),
            (0x90, 4),
            (ADPC, u32::from_be_bytes(*b"ADPC")),
            (ADPC + 4, 0x40),
        ] {
            file[at..at + 4].copy_from_slice(&word.to_be_bytes());
        }
        for (channel, head) in E1_ADPCM_LOOP_HEAD.into_iter().enumerate() {
            let record = 0xD0 + channel * 0x38;
            let coefficient = record + 4 * (channel + 1) + 2;
            file[coefficient..coefficient + 2].copy_from_slice(&2048i16.to_be_bytes());
            let initial = if channel == 0 {
                [0x14i16, -8, 25]
            } else {
                [0x22i16, 31, -34]
            };
            for (i, value) in initial.into_iter().chain(head).enumerate() {
                let at = record + 0x22 + 2 * i;
                file[at..at + 2].copy_from_slice(&value.to_be_bytes());
            }
            for row in 0..=full_blocks as usize {
                let at = ADPC + 8 + row * 8 + 4 * channel;
                for (i, word) in e1_seek_adpcm_yn(row, channel).into_iter().enumerate() {
                    file[at + 2 * i..at + 2 * i + 2].copy_from_slice(&word.to_be_bytes());
                }
                let at = DATA as usize + 32 * (2 * row + channel);
                let len = if row == full_blocks as usize { 6 } else { 32 };
                let residual = e1_seek_adpcm_residual(row, channel) as u8 & 15;
                for frame in file[at..at + len].chunks_mut(8) {
                    frame[0] = e1_seek_adpcm_header(row, channel);
                    frame[1..].fill(residual << 4 | residual);
                }
            }
        }
    } else if startup_seek {
        for row in 0..=full_blocks as usize {
            let len = if row == full_blocks as usize { 10 } else { 16 };
            for channel in 0..2 {
                let begin = DATA as usize + 32 * (2 * row + channel);
                for (i, sample) in file[begin..begin + 2 * len]
                    .as_chunks_mut::<2>()
                    .0
                    .iter_mut()
                    .enumerate()
                {
                    let index = row * 16 + i;
                    let frame = if pause {
                        e1_pause_pcm_sample(index)
                    } else {
                        e1_seek_pcm_sample(index)
                    };
                    *sample = frame[channel].to_be_bytes();
                }
            }
        }
    } else if loop_update || terminal_stop {
        file[0x61] = u8::from(loop_update);
        let sample_bytes = if codec == 0 { 1 } else { 2 };
        for (block, pcm) in [E1_PCM_LOOP_HEAD, E1_PCM_PRE_LOOP]
            .into_iter()
            .take(full_blocks as usize)
            .enumerate()
        {
            let row_bytes = 32 * file_channels as usize;
            let offset = DATA as usize + block * row_bytes;
            let (buffers, _) = file[offset..offset + row_bytes].as_chunks_mut::<32>();
            for (channel, buffer) in buffers.iter_mut().enumerate() {
                for (i, dst) in buffer.chunks_exact_mut(sample_bytes).enumerate() {
                    dst.copy_from_slice(&pcm[i % 2][channel].to_be_bytes()[..sample_bytes]);
                }
            }
        }
    }

    let fixture = DiscFixture::new();
    let boot_path = fixture.0.join("sys/boot.bin");
    let mut boot = fs::read(&boot_path).unwrap();
    boot[..8].copy_from_slice(b"SMNE01\0\x01");
    boot[24..28].copy_from_slice(&0x5d1c_9ea3u32.to_be_bytes()); // Wii magic for full headers
    fs::write(boot_path, boot).unwrap();
    fs::create_dir(fixture.0.join("files")).unwrap();
    fs::write(fixture.0.join("files/probe.brstm"), &file).unwrap();
    let mut fst: Vec<u8> = [0x0100_0000u32, 0, 2, 0, FILE_WORDS, file.len() as u32]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect();
    fst.extend_from_slice(b"probe.brstm\0");
    fs::write(fixture.0.join("sys/fst.bin"), fst).unwrap();
    let mut system = fixture.boot("nw4r-stream");

    system
        .mem
        .ram_mut(0x7000, 8)
        .unwrap()
        .copy_from_slice(b"/dev/di\0");
    let fd = guest_ipc_request(&mut system, 1, 0, &[0x7000, 0]);
    assert!((fd as i32) >= 0);
    let vectors = [(0x7020, 0x20), (0, 0), (0, 0), (0x7100, 0x18C), (0x7300, 4)];
    system.mem.write_u32(0x7020, 0x8B00_0000).unwrap();
    system.mem.write_u32(0x7024, 0x8000).unwrap();
    for (i, (addr, size)) in vectors.into_iter().enumerate() {
        system.mem.write_u32(0x7400 + i as u32 * 8, addr).unwrap();
        system.mem.write_u32(0x7404 + i as u32 * 8, size).unwrap();
    }
    assert_eq!(
        guest_ipc_request(&mut system, 7, fd, &[0x8B, 3, 2, 0x7400]),
        1
    );
    for (offset, value) in [
        (0, 0x7100_0000),
        (4, bytes_read),
        (8, FILE_WORDS + read_start / 4),
    ] {
        system.mem.write_u32(0x7020 + offset, value).unwrap();
    }
    assert_eq!(
        guest_ipc_request(
            &mut system,
            6,
            fd,
            &[0x71, 0x7020, 0x20, STAGING, bytes_read]
        ),
        1
    );
    assert_eq!(
        system.mem.ram(STAGING, bytes_read as usize).unwrap(),
        &file[read_start as usize..(read_start + bytes_read) as usize]
    );

    for (address, word) in [
        (STREAM, 0x8034_CCA8),
        (STREAM + 0x18, read_start + bytes_read),
        (STREAM + 0x58, FILE_WORDS),
        (STREAM + 0x5C, file.len() as u32),
        (0x8034_CCBC, 0x8022_A750),
        (PLAYER + 0xC0, player_mode),
        (PLAYER + 0xC8, file_channels),
        (PLAYER + 0x11C, 32),
        (PLAYER + 0x120, 4 + u32::from(pcm_forward || prefix_loop || startup_seek)),
        (PLAYER + 0x808, STREAM),
        (PLAYER + 0x810, active_channels),
    ] {
        system.mem.write_u32(address, word).unwrap();
    }
    for (i, base) in bases.into_iter().enumerate() {
        let global = first_channel + i as u32;
        let base = if limited && i == 1 {
            INACTIVE_BASE
        } else if mono && i == 1 {
            0xCC00_1000
        } else {
            base
        };
        system
            .mem
            .write_u32(PLAYER + 0x818 + 0x34 * global, base)
            .unwrap();
    }
    if later {
        for (i, base) in early_bases.into_iter().enumerate() {
            system
                .mem
                .write_u32(PLAYER + 0x818 + 0x34 * i as u32, base)
                .unwrap();
        }
    }
    if limited {
        system
            .mem
            .ram_mut(INACTIVE_BASE + 32, 32)
            .unwrap()
            .fill(0x6C);
    }
    if terminal_prefix {
        system.mem.ram_mut(INACTIVE_BASE, 32).unwrap().fill(0xA6);
    }
    system.mem.write_u16(PLAYER + 0xD0, 0x20).unwrap();
    let observed = E1StereoRefill {
        player: PLAYER,
        file_stream: STREAM,
        offset: first_read - 0x20,
        bytes_per_channel: 32,
        slot,
        bytes_read,
    };
    assert_eq!(system.verify_e1_stereo_refill(&file, observed), None);
    const VPB: u32 = 0x8001_2000;
    const VOICE: u32 = 0x8001_3800;
    const AX_VOICE: u32 = 0x8001_4000;
    const GENERATION: u64 = 7;
    let pbs = [AX_TEST_PB, AX_TEST_PB + pb::SIZE as u32];
    let vpbs = [VPB, VPB + 0x168];
    let track = PLAYER + 0xB58;
    system.cpu.gpr[13] = 0x8042_F680;
    for (addr, value) in [
        (0x8042_A608, pbs[0]),
        (0x8042_A610, vpbs[0]),
        (0x8042_A614, channels),
        (PLAYER + 0x80C, 1),
        (track + 4, VOICE),
        (track + 0xC, channels),
        (VOICE + 0x8C, channels),
        (VOICE + 0x90, 1),
        (VOICE + 0x94, 0x8027_EEF0),
        (VOICE + 0x98, track),
    ] {
        system.mem.write_u32(addr, value).unwrap();
    }
    system.mem.ram_mut(track, 1).unwrap()[0] = 1;
    system
        .mem
        .ram_mut(track + 0x10, 2)
        .unwrap()
        .copy_from_slice(&[first_channel as u8, first_channel as u8 + 1]);
    for (channel, (vpb, buffer)) in vpbs
        .into_iter()
        .zip(ring_buffers)
        .take(channels as usize)
        .enumerate()
    {
        let ax_voice = AX_VOICE + channel as u32 * 0x80;
        for (address, word) in [
            (vpb + 0x10, 0x8026_26F0),
            (vpb + 0x14, ax_voice),
            (vpb + 0x18, channel as u32),
            (vpb + 0x1C, 0x8000_0000),
            (ax_voice, vpb),
            (ax_voice + 0x38, 0x8028_1EF0),
            (ax_voice + 0x3C, VOICE),
            (VOICE + 0x0C + 0x10 * channel as u32, ax_voice),
        ] {
            system.mem.write_u32(address, word).unwrap();
        }
        let p = vpb + 0x28;
        let address = buffer & 0x1FFF_FFFF;
        let start = match codec {
            0 => address,
            1 => address / 2,
            _ => address * 2,
        };
        for (offset, word) in [
            (pb::NEXT, if !mono && channel == 0 { pbs[1] } else { 0 }),
            (0x04, pbs[channel]),
            (pb::MIXER_CONTROL, 1 << channel),
            (pb::CUR_ADDR, start),
            (pb::END_ADDR, start + if codec == 2 { 11 } else { 9 }),
            (pb::LOOP_ADDR, start - 16),
        ] {
            system.mem.write_u32(p + offset, word).unwrap();
        }
        for (offset, half) in [
            (pb::RUNNING, 1),
            (pb::SRC_TYPE, 2),
            (pb::FORMAT, ax_format),
            (pb::ADPCM_GAIN, gain),
            (pb::MIXER + 4 * channel as u32, 0x8000),
            (pb::VOL_ENV, 0x8000),
        ] {
            system.mem.write_u16(p + offset, half).unwrap();
        }
        if codec != 2 {
            // SetVoiceAddr leaves the loop context untouched on PCM voices.
            for (offset, value) in [
                (pb::LOOP_PRED_SCALE, 0x20),
                (pb::LOOP_YN1, 0x1234),
                (pb::LOOP_YN2, 0xDCBA),
            ] {
                system.mem.write_u16(p + offset, value).unwrap();
            }
            // Both DSP PBs already run. Only the failure case points the right
            // voice into the padded part of the ring that will be overwritten.
            let cursor = if occupied && channel == 1 {
                start + if codec == 0 { 28 } else { 14 }
            } else {
                start - 1
            };
            system
                .mem
                .write_u32(pbs[channel] + pb::CUR_ADDR, cursor)
                .unwrap();
            system
                .mem
                .write_u16(pbs[channel] + pb::FORMAT, ax_format)
                .unwrap();
            system.mem.write_u16(pbs[channel] + pb::RUNNING, 1).unwrap();
        }
    }
    let thread = 0x8001_6000;
    system.mem.write_u32(CURRENT_THREAD, thread).unwrap();
    system.mem.write_u32(0x8041_6FA8, thread).unwrap();
    system.mem.write_u32(0x8041_6FAC, 1).unwrap();
    system.cpu.gpr[1] = 0x8001_7000;

    // Use a small authored memcpy body at the SDK entry and a single call
    // site followed by guest-visible stores standing in for its flush.
    const CALL: u32 = 0x8027_DA00;
    const FLUSH: u32 = 0x8001_8000;
    let entry = MEMCPY.0;
    system
        .mem
        .write_u32(CALL, 0x4800_0001 | (entry.wrapping_sub(CALL) & 0x03FF_FFFC))
        .unwrap();
    system.mem.write_u32(CALL + 4, 0x906A_0000).unwrap(); // stw r3,0(r10)
    system
        .mem
        .write_u32(
            CALL + 8,
            0x4800_0000 | (PARK.wrapping_sub(CALL + 8) & 0x03FF_FFFC),
        )
        .unwrap();
    for word in 0..8u32 {
        system
            .mem
            .write_u32(entry + word * 8, 0x80C4_0000 | (word * 4))
            .unwrap();
        system
            .mem
            .write_u32(entry + word * 8 + 4, 0x90C3_0000 | (word * 4))
            .unwrap();
    }
    system.mem.write_u32(entry + 64, 0x4E80_0020).unwrap();
    if startup_seek {
        return assert_e1_prefilled_seek(&mut system, &file, observed, fd, vpbs, pbs, mode);
    }
    if mode == E1RingFixture::GuestMonoTerminalStop {
        return assert_e1_mounted_terminal_stop(
            &mut system,
            &file,
            observed,
            fd,
            [vpbs[0]],
            pcm,
            true,
        );
    }
    if terminal_stop {
        return assert_e1_mounted_terminal_stop(
            &mut system,
            &file,
            observed,
            fd,
            vpbs,
            pcm,
            mode == E1RingFixture::GuestTerminalStopNative,
        );
    }
    if loop_update && !prefix_loop {
        return assert_e1_loop_update(&mut system, &file, observed, fd, vpbs, pcm, mode);
    }
    if active_prefix {
        return assert_e1_completed_active_prefix(
            &mut system,
            &file,
            observed,
            [
                early_bases[0] + 32,
                early_bases[1] + 32,
                ring_buffers[0],
                INACTIVE_BASE + 32,
            ],
            fd,
            mode,
        );
    }
    if later {
        let earlier = E1StereoRefill {
            bytes_read: 64,
            ..observed
        };
        let early_buffers = EARLY_BASES.map(|base| base + 32);
        run_e1_ring_copy_wait(&mut system, &file, earlier, None, early_buffers, fd, 0);
        assert_eq!(system.e1_ring_copy_commits(), (0, 0));
    }
    if mode == E1RingFixture::ReusedPlayer {
        assert_e1_stream_copy_lifetimes(&mut system, &file, observed, vpbs, ring_buffers, fd);
    } else if later
        || mono
        || matches!(
            mode,
            E1RingFixture::GuestRead
                | E1RingFixture::GuestPartialPcm
                | E1RingFixture::QueuedRead
                | E1RingFixture::QueuedRebound
        )
    {
        let queued = matches!(
            mode,
            E1RingFixture::QueuedRead
                | E1RingFixture::QueuedRebound
                | E1RingFixture::QueuedMono
                | E1RingFixture::QueuedLaterPair
                | E1RingFixture::QueuedLaterSingle
                | E1RingFixture::QueuedLimited
        )
        .then_some((vpbs, mode == E1RingFixture::QueuedRebound));
        run_e1_ring_copy_wait(
            &mut system,
            &file,
            observed,
            queued,
            ring_buffers,
            fd,
            first_channel,
        );
    } else {
        for (i, dst) in ring_buffers.into_iter().enumerate() {
            let (src, flag) = (STAGING + 32 * i as u32, FLUSH + 4 * i as u32);
            system.cpu.pc = CALL;
            system.cpu.gpr[3..6].copy_from_slice(&[dst, src, 32]);
            system.cpu.gpr[10] = flag;
            system.run_slice(1, |_, _, _| true).unwrap();
            assert_eq!(system.cpu.pc, entry);
            if i == 0 && mode != E1RingFixture::Guest {
                assert!(!system.arm_e1_stereo_ring_copy(&file, observed, [vpbs[1], vpbs[0]]));
                system.cpu.gpr[5] = 6;
                assert!(!system.arm_e1_stereo_ring_copy(&file, observed, vpbs));
                system.cpu.gpr[5] = 32;
                assert!(system.arm_e1_stereo_ring_copy(&file, observed, vpbs));
            }
            if i == 1 && mode == E1RingFixture::ManualOwnerChanged {
                system.mem.write_u32(0x8041_6FA8, thread + 0x400).unwrap();
            }
            system.run_field(system.cpu.cycles + 64).unwrap();
            system.mem.write_u32(0x8041_6FA8, thread).unwrap();
            assert_eq!(system.mem.read_u32(flag), Ok(dst));
            assert_eq!(
                system.mem.ram(dst, 32),
                Some(&file[DATA as usize + i * 32..DATA as usize + (i + 1) * 32])
            );
        }
    }
    let accounted_calls = if occupied {
        0
    } else {
        match mode {
            E1RingFixture::Guest
            | E1RingFixture::GuestRead
            | E1RingFixture::GuestPartialPcm
            | E1RingFixture::GuestPcmLoopUpdate
            | E1RingFixture::GuestPcmPreemptiveLoop
            | E1RingFixture::GuestPcmForwardLoop
            | E1RingFixture::GuestAdpcmPreemptiveLoop
            | E1RingFixture::GuestAdpcmResumeStream
            | E1RingFixture::GuestTerminalStop
            | E1RingFixture::GuestTerminalStopNative
            | E1RingFixture::GuestMonoTerminalStop
            | E1RingFixture::GuestActivePrefixTerminalStop
            | E1RingFixture::GuestActivePrefixPcmLoop
            | E1RingFixture::GuestPcm16Seek
            | E1RingFixture::GuestPcm16Pause
            | E1RingFixture::GuestPcm16Pitch
            | E1RingFixture::GuestPcm16Envelope
            | E1RingFixture::GuestPcm16MainMix
            | E1RingFixture::GuestPcm16AuxA
            | E1RingFixture::GuestAdpcmSeek
            | E1RingFixture::GuestActivePrefixAdpcmLoop
            | E1RingFixture::GuestActivePrefixAdpcmResume
            | E1RingFixture::QueuedRebound
            | E1RingFixture::GuestMono
            | E1RingFixture::GuestLaterPair
            | E1RingFixture::GuestLaterSingle
            | E1RingFixture::GuestActivePrefix
            | E1RingFixture::QueuedActivePrefix
            | E1RingFixture::GuestLimited => 0,
            E1RingFixture::ManualOwnerChanged
            | E1RingFixture::QueuedMono
            | E1RingFixture::QueuedLaterSingle
            | E1RingFixture::QueuedLimited => 1,
            E1RingFixture::Manual
            | E1RingFixture::QueuedRead
            | E1RingFixture::QueuedLaterPair
            | E1RingFixture::ReusedPlayer => 2,
        }
    };
    assert_eq!(
        system.e1_ring_copy_commits(),
        (accounted_calls, accounted_calls * 32)
    );
    if later {
        for (i, base) in EARLY_BASES.into_iter().enumerate() {
            let begin = block_start as usize + 32 * i;
            assert_eq!(
                system.mem.ram(base + 32, 32),
                Some(&file[begin..begin + 32])
            );
        }
    }
    if limited {
        let stream = hw::brstm::Brstm::parse(&file).unwrap();
        let selected = &file[(DATA + 192) as usize..(DATA + 224) as usize];
        assert_eq!(
            stream.match_active_ring_batch((DATA + 128) as usize, 32, selected, 2, 3),
            Some(1)
        );
        assert_eq!(
            stream.match_active_ring_batch((DATA + 96) as usize, 32, selected, 2, 3),
            None
        );
        assert_eq!(system.mem.read_u32(STREAM + 0x18), Ok(DATA + 224));
        assert_eq!(
            system.mem.ram(INACTIVE_BASE + 32, 32),
            Some([0x6C; 32].as_slice())
        );
    }
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    let cpu_copy = cpu.into_bytes();
    let copy_steps = system.steps;
    assert_eq!(
        system.verify_e1_stereo_refill(&file, observed),
        (!mono && !later).then_some(VerifiedStereoRefill {
            partition_file_start: u64::from(FILE_WORDS) * 4,
            block: 0,
            ring_buffers,
        })
    );
    assert_eq!(
        system.verify_e1_stereo_refill(
            &file,
            E1StereoRefill {
                bytes_read: 63,
                ..observed
            }
        ),
        None
    );
    assert_eq!(
        system.verify_e1_stereo_refill(
            &file,
            E1StereoRefill {
                slot: 0,
                ..observed
            }
        ),
        None
    );
    let mut other_file = file.clone();
    other_file[0x64] ^= 1;
    assert_eq!(system.verify_e1_stereo_refill(&other_file, observed), None);

    if mode == E1RingFixture::GuestPartialPcm {
        let played =
            assert_e1_pcm_partial_publication(&mut system, &file, observed, GENERATION, vpbs, pbs, pcm);
        return (cpu_copy, copy_steps, played);
    }

    assert!(system
        .capture_e1_stereo_ax_publication(&file, observed, GENERATION, [vpbs[1], vpbs[0]])
        .is_none());
    if codec != 2 {
        let image = vpbs[1] + 0x28;
        for (field, wrong) in [(pb::ADPCM_GAIN, 0), (pb::COEFS, 0x100)] {
            let original = system.mem.read_u16(image + field).unwrap();
            system.mem.write_u16(image + field, wrong).unwrap();
            assert!(
                system
                    .capture_e1_stereo_ax_publication(&file, observed, GENERATION, vpbs)
                    .is_none()
            );
            system.mem.write_u16(image + field, original).unwrap();
        }
    }
    let publication = (!mono && !later).then(|| {
        let publication = system
            .capture_e1_stereo_ax_publication(&file, observed, GENERATION, vpbs)
            .unwrap();
        assert!(system
            .verify_e1_stereo_ax_published(&publication, GENERATION)
            .is_none());
        publication
    });

    system.hw.borrow_mut().dsp.ax.set_native_linear_adpcm(true);
    run_e1_ax_full_service(&mut system, &vpbs[..channels as usize], &pbs[..channels as usize]);
    let published = publication.as_ref().map(|publication| {
        assert!(system
            .verify_e1_stereo_ax_published(publication, GENERATION + 1)
            .is_none());
        if codec != 2 {
            for (field, wrong) in [(0xC0, 3), (0xC8, 1), (0x810, 1)] {
                let original = system.mem.read_u32(PLAYER + field).unwrap();
                system.mem.write_u32(PLAYER + field, wrong).unwrap();
                assert!(
                    system
                        .verify_e1_stereo_ax_published(publication, GENERATION)
                        .is_none()
                );
                system.mem.write_u32(PLAYER + field, original).unwrap();
            }
        }
        if mode == E1RingFixture::QueuedRebound {
            for (field, wrong) in [
                (PLAYER + 0x808, STREAM + 0x100),
                (STREAM + 0x58, FILE_WORDS + 1),
            ] {
                let original = system.mem.read_u32(field).unwrap();
                system.mem.write_u32(field, wrong).unwrap();
                assert!(
                    system
                        .verify_e1_stereo_ax_published(publication, GENERATION)
                        .is_none()
                );
                system.mem.write_u32(field, original).unwrap();
            }
            let position = system.mem.read_u32(STREAM + 0x18).unwrap();
            system.mem.write_u32(STREAM + 0x18, read_start).unwrap();
            assert!(
                system
                    .verify_e1_stereo_ax_published(publication, GENERATION)
                    .is_some()
            );
            system.mem.write_u32(STREAM + 0x18, position).unwrap();
        }
        let published = system
            .verify_e1_stereo_ax_published(publication, GENERATION)
            .unwrap();
        assert_eq!(published.parameter_blocks(), pbs);
        published
    });
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(&mut system, start);
    let played = play_ax_ppc_dma_block_at(&mut system, start);
    let (frames, _) = played.as_chunks::<2>();
    assert_eq!(frames[..2], [[0, 0]; 2]);
    for (i, frame) in frames[2..12].iter().enumerate() {
        assert_eq!(
            *frame,
            (if codec != 2 {
                pcm
            } else if mono {
                [[3, 0], [-2, 0]]
            } else {
                [[3, 1], [-2, 4]]
            })[i % 2]
        );
    }
    assert_eq!(frames[12..], [[0, 0]; FRAME - 12]);
    assert_eq!(system.hw.borrow().dsp.ax.voices_ended, u64::from(channels));
    if let Some(published) = &published {
        assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
    }

    // Guest execution of the four halfword copies of the flags-zero branch.
    let readback = ACTOR + 0x1300;
    for (i, word) in E1_AX_INDEXED_PB.into_iter().enumerate() {
        system.mem.write_u32(readback + 4 * i as u32, word).unwrap();
    }
    for (i, (src, dst)) in [(0x10, 0x38), (0x6A, 0x92), (0x7A, 0xA2), (0x7C, 0xA4)]
        .into_iter()
        .enumerate()
    {
        system
            .mem
            .write_u32(readback + 16 + 8 * i as u32, 0xA0C4_0000 | src)
            .unwrap();
        system
            .mem
            .write_u32(readback + 20 + 8 * i as u32, 0xB0C3_0000 | dst)
            .unwrap();
    }
    for (vpb, dsp_pb) in vpbs.into_iter().zip(pbs).take(channels as usize) {
        system.cpu.pc = readback;
        system.cpu.gpr[3] = vpb;
        system.run_slice(12, |_, _, _| true).unwrap();
        assert_eq!(system.mem.read_u16(vpb + 0x38), Ok(0));
        assert_eq!(system.mem.read_u16(vpb + 0x92), Ok(0x8000));
        assert_eq!(
            system.mem.ram(vpb + 0xA2, 4),
            system.mem.ram(dsp_pb + pb::LOOP_ADDR, 4)
        );
    }
    if let Some(published) = &published {
        assert!(system.verify_e1_stereo_ax_readback(published, GENERATION));
        assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION + 1));
        if mode == E1RingFixture::QueuedRebound {
            system
                .mem
                .write_u32(PLAYER + 0x808, STREAM + 0x100)
                .unwrap();
            assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
            system.mem.write_u32(PLAYER + 0x808, STREAM).unwrap();
            system
                .mem
                .write_u32(STREAM + 0x5C, file.len() as u32 + 4)
                .unwrap();
            assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
            system
                .mem
                .write_u32(STREAM + 0x5C, file.len() as u32)
                .unwrap();
            system.mem.write_u32(STREAM + 0x18, read_start).unwrap();
            assert!(system.verify_e1_stereo_ax_readback(published, GENERATION));
            system
                .mem
                .write_u32(STREAM + 0x18, read_start + bytes_read)
                .unwrap();
        }
        if codec != 2 {
            for (channel, pb) in pbs.into_iter().enumerate() {
                assert_eq!(system.mem.read_u16(pb + pb::PRED_SCALE), Ok(0));
                assert_eq!(
                    system.mem.read_u16(pb + pb::YN1),
                    Ok(pcm[1][channel] as u16)
                );
                assert_eq!(
                    system.mem.read_u16(pb + pb::YN2),
                    Ok(pcm[0][channel] as u16)
                );
            }
            for field in [
                pb::IS_STREAM,
                pb::LOOP_PRED_SCALE,
                pb::LOOP_YN1,
                pb::LOOP_YN2,
            ] {
                let address = pbs[1] + field;
                let original = system.mem.read_u16(address).unwrap();
                system.mem.write_u16(address, original ^ 1).unwrap();
                assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
                system.mem.write_u16(address, original).unwrap();
            }
            system.mem.write_u32(PLAYER + 0xC0, 3).unwrap();
            assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
            system.mem.write_u32(PLAYER + 0xC0, player_mode).unwrap();
            assert!(system.verify_e1_stereo_ax_readback(published, GENERATION));
        }
        system.mem.write_u32(PLAYER + 0x84C, bases[1] + 8).unwrap();
        assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
        system.mem.write_u32(PLAYER + 0x84C, bases[1]).unwrap();
        system
            .mem
            .write_u32(AX_VOICE + 0x80 + 0x3C, VOICE + 0x104)
            .unwrap();
        assert!(!system.verify_e1_stereo_ax_readback(published, GENERATION));
    }
    (cpu_copy, copy_steps, played)
}

fn assert_e1_pcm_partial_publication(
    system: &mut System,
    file: &[u8],
    observed: crate::nw4r_stream::E1StereoRefill,
    generation: u64,
    vpbs: [u32; 2],
    pbs: [u32; 2],
    samples: [[i16; 2]; 2],
) -> Vec<i16> {
    use hw::ax::{pb, FRAME};

    const ARGS: u32 = 0x8001_5800;
    const CODE: u32 = ACTOR + 0x1000;
    let run = |system: &mut System, vpb: u32, args: [u32; 2], code: &[u32]| {
        for (i, &word) in code.iter().enumerate() {
            system.mem.write_u32(CODE + 4 * i as u32, word).unwrap();
        }
        system.cpu.pc = CODE;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3..6].copy_from_slice(&[vpb, args[0], args[1]]);
        system.run_slice(code.len() as u64, |_, _, _| true).unwrap();
    };

    let mut setter = Vec::new();
    for offset in (0..16).step_by(4) {
        setter.extend([0x80C4_0000 | offset, 0x90C3_0000 | (0x96 + offset)]);
    }
    for offset in (0xA6..0xCE).step_by(4) {
        // AXSetVoiceAddr writes zero taps and history, plus the PCM gain.
        setter.push(
            (if offset == 0xC6 {
                0x90A3_0000
            } else {
                0x9003_0000
            }) | offset,
        );
    }
    setter.extend([0x6006_8400, 0x90C3_001C]); // ori r6,r0,0x8400; stw r6,0x1c(r3)

    let fractions = [0x1357, 0x2468];
    let mut expected = [[0; pb::SIZE]; 2];
    for (channel, (vpb, dsp)) in vpbs.into_iter().zip(pbs).enumerate() {
        let p = vpb + 0x28;
        let initial: [u8; pb::SIZE] = system.mem.ram(p, pb::SIZE).unwrap().try_into().unwrap();
        system
            .mem
            .ram_mut(dsp, pb::SIZE)
            .unwrap()
            .copy_from_slice(&initial);
        let start = system.mem.read_u32(p + pb::CUR_ADDR).unwrap();
        system.mem.write_u32(dsp + pb::CUR_ADDR, start - 1).unwrap();
        system.mem.write_u16(dsp + pb::YN1, 7).unwrap();
        system
            .mem
            .write_u16(dsp + pb::FRAC, fractions[channel])
            .unwrap();
        system.mem.write_u16(dsp + pb::LOOP_YN1, 0x3456).unwrap();

        // The VPB is stale outside the dirty fields. Full copying it would
        // clear the live run state, envelope, and SRC fraction.
        system.mem.write_u32(vpb + 0x1C, 0).unwrap();
        system.mem.write_u16(p + pb::RUNNING, 0).unwrap();
        system.mem.write_u16(p + pb::VOL_ENV, 0).unwrap();
        system
            .mem
            .write_u16(p + pb::MIXER + 4 * channel as u32, 0)
            .unwrap();
        system.mem.write_u16(p + pb::YN1, 9).unwrap();
        let format = system.mem.read_u16(p + pb::FORMAT).unwrap();
        system.mem.write_u32(ARGS, u32::from(format)).unwrap();
        system.mem.write_u32(ARGS + 4, start - 16).unwrap();
        system.mem.write_u32(ARGS + 8, start + 9).unwrap();
        system.mem.write_u32(ARGS + 12, start + 1).unwrap();
        let gain = u32::from(system.mem.read_u16(p + pb::ADPCM_GAIN).unwrap()) << 16;
        run(system, vpb, [ARGS, gain], &setter);
        assert_eq!(system.mem.read_u32(vpb + 0x1C), Ok(0x8400));
        assert_eq!(system.mem.read_u32(p + pb::CUR_ADDR), Ok(start + 1));
        assert_eq!(system.mem.read_u16(p + pb::YN1), Ok(0));

        expected[channel].copy_from_slice(system.mem.ram(dsp, pb::SIZE).unwrap());
        let dirty = pb::LOOPING as usize..pb::RATIO as usize;
        expected[channel][dirty.clone()]
            .copy_from_slice(&system.mem.ram(p, pb::SIZE).unwrap()[dirty]);
    }
    for flags in [0x0400, 0x8500] {
        system.mem.write_u32(vpbs[1] + 0x1C, flags).unwrap();
        assert!(system
            .capture_e1_stereo_ax_publication(file, observed, generation, vpbs)
            .is_none());
    }
    system.mem.write_u32(vpbs[1] + 0x1C, 0x8400).unwrap();
    system.mem.write_u16(pbs[1] + pb::RUNNING, 0).unwrap();
    assert!(system
        .capture_e1_stereo_ax_publication(file, observed, generation, vpbs)
        .is_none());
    system.mem.write_u16(pbs[1] + pb::RUNNING, 1).unwrap();
    let publication = system
        .capture_e1_stereo_ax_publication(file, observed, generation, vpbs)
        .expect("AXSetVoiceAddr partial publication");
    assert!(system
        .verify_e1_stereo_ax_published(&publication, generation)
        .is_none());

    let indexed_pb = [0x808D_AF88, 0x80A3_0018, 0x1CA5_0140, 0x7C84_2A14];
    let mut service = indexed_pb.to_vec();
    service.extend([0xA0C4_0010, 0xB0C3_0038]); // Live RUNNING to VPB.
    for offset in (0x6E..0xA6).step_by(4) {
        service.extend([0x80C3_0000 | (offset + 0x28), 0x90C4_0000 | offset]);
    }
    service.push(0x9003_001C); // The enclosing service loop clears the flags.
    for (channel, (vpb, dsp)) in vpbs.into_iter().zip(pbs).enumerate() {
        run(system, vpb, [0; 2], &service);
        assert_eq!(
            system.mem.ram(dsp, pb::SIZE),
            Some(expected[channel].as_slice())
        );
        assert_eq!(system.mem.read_u16(vpb + 0x38), Ok(1));
    }

    system.mem.write_u16(pbs[1] + pb::FRAC, 0).unwrap();
    assert!(system
        .verify_e1_stereo_ax_published(&publication, generation)
        .is_none());
    system
        .mem
        .write_u16(pbs[1] + pb::FRAC, fractions[1])
        .unwrap();
    system.mem.write_u32(observed.player + 0x808, 0).unwrap();
    assert!(system
        .verify_e1_stereo_ax_published(&publication, generation)
        .is_none());
    system
        .mem
        .write_u32(observed.player + 0x808, observed.file_stream)
        .unwrap();
    let published = system
        .verify_e1_stereo_ax_published(&publication, generation)
        .unwrap();
    assert_eq!(published.parameter_blocks(), pbs);

    system.hw.borrow_mut().dsp.ax.set_native_direct_src2(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let played = play_ax_ppc_dma_block_at(system, start);
    let frames = played.as_chunks::<2>().0;
    let expected: Vec<_> = (1..10).map(|i| samples[i % 2]).collect();
    assert_eq!(&frames[..9], expected);
    assert_eq!(frames[9..], [[0, 0]; FRAME - 9]);
    assert!(!system.verify_e1_stereo_ax_readback(&published, generation));

    let mut readback = indexed_pb.to_vec();
    for (src, dst) in [(0x10, 0x38), (0x6A, 0x92), (0x7A, 0xA2), (0x7C, 0xA4)] {
        readback.extend([0xA0C4_0000 | src, 0xB0C3_0000 | dst]);
    }
    for (channel, (vpb, dsp)) in vpbs.into_iter().zip(pbs).enumerate() {
        run(system, vpb, [0; 2], &readback);
        assert_eq!(system.mem.read_u16(vpb + 0x38), Ok(0));
        assert_eq!(system.mem.read_u16(vpb + 0x92), Ok(0x8000));
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(fractions[channel]));
        assert_eq!(system.mem.read_u16(dsp + pb::LOOP_YN1), Ok(0x3456));
        assert_eq!(system.mem.read_u16(vpb + 0x28 + pb::LOOP_YN1), Ok(0x1234));
    }
    assert!(system.verify_e1_stereo_ax_readback(&published, generation));
    played
}

fn assert_e1_mounted_terminal_stop<const N: usize>(
    system: &mut System,
    file: &[u8],
    tail: nw4r_stream::E1StereoRefill,
    fd: u32,
    sources: [u32; N],
    tail_pcm: [[i16; 2]; 2],
    native_direct: bool,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FMT_ADPCM, FMT_PCM16, FRAME, pb};

    const MANAGER: u32 = 0x803F_C810;
    const ZERO: u32 = 0x803F_C500;
    const MANAGER_READY: u32 = 0x8042_ACEC;
    const INIT: u32 = ACTOR + 0x1000;
    const SETTER: u32 = ACTOR + 0x1100;
    const MARK_STOP: u32 = ACTOR + 0x1200;
    const SERVICE: u32 = ACTOR + 0x1300;
    const READBACK: u32 = ACTOR + 0x1400;
    const FINISH: u32 = ACTOR + 0x1500;
    const CALLBACK: u32 = 0x8027_EEF0;
    const EVENT: u32 = 0x8001_7900;
    const GENERATION: u64 = 10;
    const SEEDS: [[i16; 2]; 4] = [[12, -21], [100, -200], [-1300, 1420], [3210, -4110]];
    let pbs = sources.map(|source| system.mem.read_u32(source + 0x28 + 4).unwrap());
    let format = system.mem.read_u16(sources[0] + 0x28 + pb::FORMAT).unwrap();
    let adpcm = format == FMT_ADPCM;
    let width = if format == FMT_PCM16 { 2 } else { 1 };
    let stride = if adpcm { 56 } else { 32 / width };
    let starts: [u32; N] = std::array::from_fn(|i| {
        system
            .mem
            .read_u32(tail.player + 0x818 + 0x34 * i as u32)
            .unwrap()
    });
    let buffers = starts.map(|base| base + 32 * tail.slot);
    let address = |guest| {
        let physical = guest & 0x1FFF_FFFF;
        if adpcm {
            physical * 2
        } else {
            physical / width
        }
    };
    let stop = address(ZERO) + if adpcm { 2 } else { 0 };
    let end = buffers.map(|buffer| address(buffer) + if adpcm { 11 } else { 9 });
    let current = buffers.map(|buffer| address(buffer) - 2);
    for (offset, value) in [
        (0xE8, stride),
        (0xF0, 10),
        (0x128, 4),
        (0x134, 4),
        (0x138, 0),
        (0x13C, 0),
        (0x144, 1),
    ] {
        system.mem.write_u32(tail.player + offset, value).unwrap();
    }
    let write = |system: &mut System, addr, words: &[u32]| {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(addr + 4 * i as u32, word).unwrap();
        }
    };
    let run = |system: &mut System, pc, r3, count: usize| {
        system.cpu.pc = pc;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = r3;
        system.run_slice(count as u64, |_, _, _| true).unwrap();
    };
    let init = [
        0x38C4_FFFC,
        0x38E0_0040,
        0x7CE9_03A6, // r6 starts before zero buffer, CTR=64.
        0x9406_0004,
        0x4200_FFFC, // Clear the 0x100 bytes with stwu/bdnz.
        0x9083_0004,
        0x3900_0001,
        0x9903_0018,
        0x9905_0000,
    ];
    write(system, INIT, &init);
    system.mem.ram_mut(ZERO, 0x100).unwrap().fill(0xA7);
    system.cpu.gpr[4] = ZERO;
    system.cpu.gpr[5] = MANAGER_READY;
    run(system, INIT, MANAGER, init.len() + 2 * 63);
    assert_eq!(system.mem.ram(ZERO, 0x100), Some(&[0; 0x100][..]));
    assert_eq!(system.mem.read_u32(MANAGER + 4), Ok(ZERO));

    let mut setter = vec![
        0x3C84_8000,
        0x8126_0004,
        0x3D29_8000,
        0x38A5_FFFF, // Canonical bases, inclusive index.
    ];
    if adpcm {
        setter.extend([
            0x5484_083C,
            0x5529_083C,
            0x3929_0002, // Convert zero buffer to its first data nibble.
            0x3940_000E,
            0x7D05_5396,
            0x7D68_51D6,
            0x7D6B_2850, // Divide index by 14 and get remainder.
            0x5508_2036,
            0x7CA8_5A14,
            0x38A5_0002, // Inclusive data nibble.
        ]);
    } else if width == 2 {
        setter.extend([0x5484_F87E, 0x5529_F87E]); // PCM16 uses halfword addresses.
    }
    setter.extend([
        0x7CA4_2A14,
        0x5528_843E,
        0xB103_009A,
        0xB123_009C, // LOOP_ADDR.
        0x54A8_843E,
        0xB103_009E,
        0xB0A3_00A0,
        0xB003_0096, // END_ADDR and LOOPING=0.
        0x8103_001C,
        0x6108_3800,
        0x9103_001C,
    ]);
    write(system, SETTER, &setter);
    write(system, MARK_STOP, &[0x3900_0001, 0x9903_010D]);
    let indexed_pb = [0x808D_AF88, 0x80A3_0018, 0x1CA5_0140, 0x7C84_2A14];
    let mut service = indexed_pb.to_vec();
    service.extend([
        0xA0C4_0010,
        0xB0C3_0038, // RUNNING.
        0xA0C3_0096,
        0xB0C4_006E, // LOOPING.
        0x80C3_009A,
        0x90C4_0072, // LOOP_ADDR.
        0x80C3_009E,
        0x90C4_0076, // END_ADDR.
        0x80C4_007A,
        0x90C3_00A2, // CUR_ADDR readback.
        0x9003_001C, // Service loop clears dirty flags.
    ]);
    write(system, SERVICE, &service);
    let mut readback = indexed_pb.to_vec();
    for (from, to) in [(0x10, 0x38), (0x6A, 0x92), (0x7A, 0xA2), (0x7C, 0xA4)] {
        readback.extend([0xA0C4_0000 | from, 0xB0C3_0000 | to]);
    }
    write(system, READBACK, &readback);

    // Voice::StopFinished checks the first AxVoice's flags-zero cursor in
    // the mode's zero buffer range, then calls the current callback with status 0.
    let mut finish = Vec::new();
    let mut branches = Vec::new();
    let mut guard = |code: &mut Vec<u32>, words: &[u32], branch: u32| {
        code.extend_from_slice(words);
        branches.push((code.len(), branch));
        code.push(0);
    };
    guard(&mut finish, &[0x8903_009C, 0x2C08_0000], 0x4182_0000); // Allocated.
    guard(&mut finish, &[0x8903_009E, 0x2C08_0000], 0x4182_0000); // Playing.
    guard(&mut finish, &[0x80E3_000C, 0x2C07_0000], 0x4182_0000); // First AxVoice.
    guard(&mut finish, &[0x8167_0010, 0x2C0B_0000], 0x4182_0000); // Voice source ready.
    finish.extend([0x8107_0000, 0x8108_00A2, 0x8126_0004, 0x3D29_8000]); // CPU CUR and physical zero base.
    let zero_span = if adpcm {
        finish.extend([0x5529_083C, 0x3929_0002]);
        0x200
    } else if width == 2 {
        finish.push(0x5529_F87E);
        0x80
    } else {
        0x100
    };
    guard(&mut finish, &[0x7C08_4840], 0x4180_0000); // Before the zero region.
    guard(
        &mut finish,
        &[0x3929_0000 | zero_span, 0x7C08_4840],
        0x4080_0000,
    ); // At or past its end.
    finish.extend([
        0x8183_0094,
        0x3880_0000,
        0x80A3_0098,
        0x7D89_03A6,
        0x4E80_0421, // Callback(voice, 0, track).
        0x9803_009E,
        0x9803_009D, // Clear playing and pending voice flags.
    ]);
    for (index, branch) in branches {
        finish[index] = branch | ((finish.len() - index) as u32 * 4);
    }
    finish.push(0x4800_0000); // Park for the bounded fixture.
    write(system, FINISH, &finish);
    let callback = [
        0x906A_0000,
        0x908A_0004,
        0x90AA_0008,
        0x810A_000C,
        0x3908_0001,
        0x910A_000C, // Receipt.
        0x9005_0004,
        0x9803_009C,
        0x4E80_0020, // Visible track detach and voice release.
    ];
    write(system, CALLBACK, &callback);
    let mut groups = Vec::new();
    for (i, source) in sources.into_iter().enumerate() {
        let owner = system.mem.read_u32(source + 0x14).unwrap();
        let voice = system.mem.read_u32(owner + 0x3C).unwrap();
        if groups.iter().any(|&(recorded, _, _)| recorded == voice) {
            continue;
        }
        let track = system.mem.read_u32(voice + 0x98).unwrap();
        system.mem.write_u32(owner + 0x10, starts[i]).unwrap();
        for offset in [0x9C, 0x9D, 0x9E] {
            system.mem.write_u8(voice + offset, 1).unwrap();
        }
        groups.push((voice, track, EVENT + 16 * groups.len() as u32));
    }
    assert_eq!(groups.len(), N.div_ceil(2));
    let finish_voices = |system: &mut System| {
        for &(voice, _, event) in &groups {
            system.cpu.gpr[6] = MANAGER;
            system.cpu.gpr[10] = event;
            run(system, FINISH, voice, finish.len() + callback.len());
        }
    };

    let file_channels = system.mem.read_u32(tail.player + 0xC8).unwrap();
    let prior = nw4r_stream::E1StreamRefill {
        slot: 0,
        offset: tail.offset - 32 * file_channels,
        ..tail
    };
    let capture_row =
        |system: &mut System, observed: nw4r_stream::E1StreamRefill, buffers: [u32; N]| {
            sources
                .chunks(2)
                .enumerate()
                .map(|(batch, sources)| {
                    let first = 2 * batch;
                    let observed = nw4r_stream::E1StreamRefill {
                        bytes_read: 32 * sources.len() as u32,
                        ..observed
                    };
                    let pair = [
                        buffers[first],
                        buffers.get(first + 1).copied().unwrap_or(0x9000_6800),
                    ];
                    run_e1_ring_copy_wait(system, file, observed, None, pair, fd, first as u32);
                    system
                        .capture_e1_ax_ring_batch(file, observed, first, GENERATION, sources)
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
    let prior = capture_row(system, prior, starts);
    let mut terminal = capture_row(system, tail, buffers);
    let stale_batch = if N > 2 {
        let first = (N - 1) & !1;
        let observed = nw4r_stream::E1StreamRefill {
            bytes_read: 32 * (N - first) as u32,
            ..tail
        };
        system.capture_e1_ax_ring_batch(file, observed, first, GENERATION + 1, &sources[first..])
    } else {
        None
    };
    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        let p = source + 0x28;
        let image = system.mem.ram(p, pb::SIZE).unwrap().to_vec();
        system
            .mem
            .ram_mut(dsp, pb::SIZE)
            .unwrap()
            .copy_from_slice(&image);
        for (offset, word) in [
            (pb::CUR_ADDR, current[i]),
            (
                pb::END_ADDR,
                address(starts[i]) + (if adpcm { 64 } else { stride }) * 4 - 1,
            ),
        ] {
            system.mem.write_u32(dsp + offset, word).unwrap();
        }
        for (offset, half) in [
            (pb::IS_STREAM, 1),
            (pb::LOOPING, 1),
            (pb::FRAC, 0x4000),
            (pb::YN1, 0x2345),
            (pb::YN2, 0x6789),
        ] {
            system.mem.write_u16(dsp + offset, half).unwrap();
        }
        for (j, sample) in SEEDS.into_iter().enumerate() {
            system
                .mem
                .write_u16(
                    dsp + pb::LAST_SAMPLES + 2 * j as u32,
                    sample.get(i).copied().unwrap_or(0) as u16,
                )
                .unwrap();
        }
        system.mem.write_u16(p + pb::IS_STREAM, 1).unwrap();
        system.mem.write_u32(source + 0x1C, 0).unwrap();
        system.cpu.gpr[4..7].copy_from_slice(&[starts[i], stride * tail.slot + 10, MANAGER]);
        run(system, SETTER, source, setter.len());
        assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x3800));
        assert_eq!(system.mem.read_u16(p + pb::LOOPING), Ok(0));
        assert_eq!(system.mem.read_u32(p + pb::LOOP_ADDR), Ok(stop));
        assert_eq!(system.mem.read_u32(p + pb::END_ADDR), Ok(end[i]));
    }
    run(system, MARK_STOP, tail.player, 2);
    assert_eq!(system.mem.read_u8(tail.player + 0x10D), Ok(1));
    let capture = |system: &System, terminal: &[nw4r_stream::E1AxRingBatch], generation| {
        system.capture_e1_active_ax_terminal_stop::<N>(file, &prior, terminal, generation)
    };
    assert!(capture(system, &terminal, GENERATION + 1).is_none());
    if N > 2 {
        let last = terminal.len() - 1;
        assert!(capture(system, &terminal[..last], GENERATION).is_none());
        let matching = std::mem::replace(&mut terminal[last], stale_batch.unwrap());
        assert!(capture(system, &terminal, GENERATION).is_none());
        terminal[last] = matching;
    }
    let &(last_voice, last_track, _) = groups.last().unwrap();
    for (addr, wrong) in [
        (MANAGER + 4, ZERO + 0x20),
        (sources[N - 1] + 0x28 + pb::END_ADDR, end[N - 1] + 1),
        (tail.player + 0x13C, 1),
        (last_track + 4, last_voice + 0x10),
    ] {
        let original = system.mem.read_u32(addr).unwrap();
        system.mem.write_u32(addr, wrong).unwrap();
        assert!(capture(system, &terminal, GENERATION).is_none());
        assert_eq!(system.mem.read_u32(addr), Ok(wrong));
        system.mem.write_u32(addr, original).unwrap();
    }
    let stale_prior = starts[N - 1] + 5;
    let original = system.mem.read_u8(stale_prior).unwrap();
    system.mem.write_u8(stale_prior, original ^ 1).unwrap();
    assert!(capture(system, &terminal, GENERATION).is_none());
    system.mem.write_u8(stale_prior, original).unwrap();
    if N == 2 {
        assert!(
            system
                .capture_e1_stereo_ax_terminal_stop(file, &prior[0], &terminal[0], GENERATION)
                .is_some()
        );
    }
    let publication =
        capture(system, &terminal, GENERATION).expect("mounted terminal stop publication");
    for source in sources {
        run(system, SERVICE, source, service.len());
    }
    system.mem.write_u8(stale_prior, original ^ 1).unwrap();
    assert!(
        system
            .verify_e1_ax_published(&publication, GENERATION)
            .is_none()
    );
    system.mem.write_u8(stale_prior, original).unwrap();
    let published = system
        .verify_e1_ax_published(&publication, GENERATION)
        .unwrap();
    assert_eq!(published.parameter_blocks(), pbs);
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    finish_voices(system);
    for &(_, _, event) in &groups {
        assert_eq!(system.mem.read_u32(event + 12), Ok(0));
    }

    system
        .hw
        .borrow_mut()
        .dsp
        .ax
        .set_native_direct_src2(native_direct);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let mut played = play_ax_ppc_dma_block_at(system, start);
    // Direct SRC2 emits the sample just fetched. Legacy SRC2 first emits
    // the final two seeded taps before those same source samples.
    let mut expected = if native_direct {
        Vec::new()
    } else {
        SEEDS[2..].to_vec()
    };
    expected.extend(if N == 3 {
        [[3200, 3800], [-3900, -4300]]
    } else if adpcm {
        [[1, -2], [7, 4]]
    } else {
        E1_PCM_LOOP_HEAD
    });
    let terminal_pcm = if adpcm { [[3, 1], [-2, 4]] } else { tail_pcm };
    expected.extend(terminal_pcm.into_iter().cycle().take(10));
    expected.resize(FRAME, [0; 2]);
    if N == 1 {
        for sample in &mut expected {
            sample[1] = 0;
        }
    }
    assert_eq!(played.len(), 2 * FRAME);
    for (i, (actual, sample)) in played.as_chunks::<2>().0.iter().zip(expected).enumerate() {
        assert_eq!(*actual, sample, "terminal format {format}, frame {i}");
    }
    assert_eq!(system.hw.borrow().dsp.ax.voices_ended, N as u64);
    let native_blocks = if native_direct { N as u64 } else { 0 };
    assert_eq!(
        system.hw.borrow().dsp.ax.native_direct_src2_blocks(),
        native_blocks
    );
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    finish_voices(system);
    for &(voice, track, event) in &groups {
        assert_eq!(system.mem.read_u32(event + 12), Ok(0)); // CPU cursor is still the old position.
        assert_eq!(system.mem.read_u32(track + 4), Ok(voice));
    }

    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        run(system, READBACK, source, readback.len());
        assert_eq!(system.mem.read_u16(source + 0x38), Ok(0));
        assert_eq!(system.mem.read_u32(source + 0xA2), Ok(stop));
        assert_eq!(system.mem.read_u32(dsp + pb::CUR_ADDR), Ok(stop));
        assert_eq!(system.mem.read_u32(dsp + pb::END_ADDR), Ok(end[i]));
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0x4000));
        let (recent, previous) = if adpcm {
            (terminal_pcm[1][i] as u16, terminal_pcm[0][i] as u16)
        } else {
            (0x2345, 0x6789)
        };
        assert_eq!(system.mem.read_u16(dsp + pb::YN1), Ok(recent));
        assert_eq!(system.mem.read_u16(dsp + pb::YN2), Ok(previous));
    }
    assert!(system.verify_e1_ax_readback(&published, GENERATION));
    system.mem.write_u8(ZERO + 0xFF, 1).unwrap();
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    system.mem.write_u8(ZERO + 0xFF, 0).unwrap();
    assert!(system.verify_e1_ax_readback(&published, GENERATION));
    finish_voices(system);
    for &(voice, track, event) in &groups {
        for (offset, value) in [(0, voice), (4, 0), (8, track), (12, 1)] {
            assert_eq!(system.mem.read_u32(event + offset), Ok(value));
        }
        assert_eq!(system.mem.read_u32(track + 4), Ok(0));
        assert_eq!(system.mem.read_u16(voice + 0x9D), Ok(0));
    }
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    finish_voices(system);
    for &(_, _, event) in &groups {
        assert_eq!(system.mem.read_u32(event + 12), Ok(1));
    }

    advance_ax_test_clock(system, start + AX_TEST_PERIOD);
    let silence = play_ax_ppc_dma_block_at(system, start + AX_TEST_PERIOD);
    assert_eq!(silence, [0; 2 * FRAME]);
    assert_eq!(system.hw.borrow().dsp.ax.voices_ended, N as u64);
    assert_eq!(
        system.hw.borrow().dsp.ax.native_direct_src2_blocks(),
        native_blocks
    );
    played.extend(silence);
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    (cpu.into_bytes(), system.steps, played)
}

const E1_AX_INDEXED_PB: [u32; 4] = [
    0x808D_AF88, // lwz r4,-0x5078(r13)
    0x80A3_0018, // lwz r5,0x18(r3)
    0x1CA5_0140, // mulli r5,r5,0x140
    0x7C84_2A14, // add r4,r4,r5
];

fn run_e1_ax_full_service(system: &mut System, sources: &[u32], pbs: &[u32]) {
    use hw::ax::pb;

    // Guest execution of the full-copy branch of __AXServiceVPB, then the
    // service loop's dirty-bit clear. The target is selected through the SDA
    // table and VPB index, as in the checked-in PowerPC routine.
    let publish = ACTOR + 0x1000;
    for (i, word) in E1_AX_INDEXED_PB.into_iter().enumerate() {
        system.mem.write_u32(publish + 4 * i as u32, word).unwrap();
    }
    for word in 0..80u32 {
        system
            .mem
            .write_u32(publish + 16 + 8 * word, 0x80C3_0000 | (0x28 + word * 4))
            .unwrap();
        system
            .mem
            .write_u32(publish + 20 + 8 * word, 0x90C4_0000 | (word * 4))
            .unwrap();
    }
    system
        .mem
        .write_u32(publish + 16 + 8 * 80, 0x9003_001C)
        .unwrap(); // stw r0,0x1c(r3)
    for (&vpb, &dsp_pb) in sources.iter().zip(pbs) {
        system.cpu.pc = publish;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = vpb;
        system.run_slice(165, |_, _, _| true).unwrap();
        assert_eq!(
            system.mem.ram(dsp_pb, pb::SIZE),
            system.mem.ram(vpb + 0x28, pb::SIZE)
        );
    }
}

fn e1_seek_pcm_sample(sample: usize) -> [i16; 2] {
    let row = (sample / 16) as i16;
    let at = (sample % 16) as i16;
    [-1000 + 240 * row + 8 * at, 1600 - 144 * row - 12 * at]
}

fn e1_pause_pcm_sample(sample: usize) -> [i16; 2] {
    if (36..=37).contains(&sample) {
        [384, -480]
    } else {
        e1_seek_pcm_sample(sample)
    }
}

fn e1_seek_adpcm_yn(row: usize, channel: usize) -> [i16; 2] {
    let row = row as i16;
    if channel == 0 {
        [180 + row * 40, -95 - row * 13]
    } else {
        [-240 - row * 40, 160 + row * 13]
    }
}

fn e1_seek_adpcm_header(row: usize, channel: usize) -> u8 {
    (16 * (channel + 1) + (row + channel) % 2) as u8
}

fn e1_seek_adpcm_residual(row: usize, channel: usize) -> i16 {
    if channel == 0 {
        row as i16 + 1
    } else {
        -1 - row as i16
    }
}

fn assert_e1_prefilled_seek(
    system: &mut System,
    file: &[u8],
    first: nw4r_stream::E1StereoRefill,
    fd: u32,
    sources: [u32; 2],
    pbs: [u32; 2],
    mode: E1RingFixture,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FRAME, pb};

    const GENERATION: u64 = 13;
    const SEEK: u32 = ACTOR + 0x2000;
    const SETTER: u32 = ACTOR + 0x2100;
    const READBACK: u32 = ACTOR + 0x2200;
    const ADPC_READ: u32 = ACTOR + 0x2300;
    const COPY_YN: u32 = ACTOR + 0x2340;
    const DECODER: u32 = ACTOR + 0x2400;
    const IN_ROW: u32 = 0x8001_7900;
    const ADPC_BYTES: u32 = IN_ROW + 0x20;
    const HEAD_BYTES: u32 = IN_ROW + 0x40;
    let adpcm = mode == E1RingFixture::GuestAdpcmSeek;
    let pause = mode == E1RingFixture::GuestPcm16Pause;
    let live_update = matches!(
        mode,
        E1RingFixture::GuestPcm16Pitch | E1RingFixture::GuestPcm16Envelope
    );
    let stereo_mix = matches!(mode, E1RingFixture::GuestPcm16MainMix | E1RingFixture::GuestPcm16AuxA);
    let aux_a = mode == E1RingFixture::GuestPcm16AuxA;
    let sample = if adpcm { 56 } else { 27 };
    let full_samples = if adpcm { 56 } else { 16 };
    let in_row = if adpcm { 0 } else { 11 };
    let ratio: u32 = if adpcm {
        0xC000
    } else if pause || live_update || stereo_mix {
        0x2400
    } else {
        0x4000
    };
    let player = first.player;
    let starts = [0, 1].map(|i| system.mem.read_u32(player + 0x818 + 0x34 * i).unwrap());
    for start in starts {
        system.mem.ram_mut(start + 128, 32).unwrap().fill(0x70);
    }
    for (offset, value) in [
        (0xE8, full_samples),
        (0xD8, full_samples * 6 + 10),
        (0x124, 4),
        (0x128, 4),
        (0x134, 4),
        (0x14C, 0),
        (0x150, sample as u32),
    ] {
        system.mem.write_u32(player + offset, value).unwrap();
    }
    let seek = [
        0x8083_0150,
        0x80A3_00E8, // Requested sample and samples per row.
        0x7CC4_2B96,
        0x7CE6_29D6,
        0x7CE7_2050, // Quotient and remainder.
        0x90C3_013C,
        0x90C3_0130,
        0x90E8_0000,
        0x9003_0138,
        0x9003_012C, // Playing and read columns start at zero.
    ];
    let setter = [
        0x3C84_8000,
        0x5484_F87E, // Cached byte pointer to AX halfword address.
        0x80E6_011C,
        0x80C6_0134,
        0x7CE7_31D6,
        0x54E7_F87E, // Ring samples.
        0x7CC4_3A14,
        0x38C6_FFFF, // Inclusive end.
        0x80A5_0000,
        0x7CA4_2A14, // Cursor uses the in-row sample.
        0x5488_843E,
        0xB103_009A,
        0xB083_009C,
        0x54C8_843E,
        0xB103_009E,
        0xB0C3_00A0,
        0x54A8_843E,
        0xB103_00A2,
        0xB0A3_00A4,
        0x3900_0001,
        0xB103_0038,
        0xB103_003A,
        0xB103_0096, // Running, stream and loop.
        0xB103_0030, // Fixed SRC1 selector.
        0x3D00_8000,
        0x9103_001C, // Full service.
    ];
    let adpcm_setter = [
        0x3C84_8000,
        0x5484_083C, // Byte address to AX nibble address.
        0x80E6_011C,
        0x80C6_0134,
        0x7CE7_31D6,
        0x54E7_083C,
        0x7CC4_3A14,
        0x38C6_FFFF,
        0x3884_0002,
        0x80A5_0000,
        0x7CA4_2A14, // First data nibble.
    ];
    let adpcm_setter = [adpcm_setter.as_slice(), &setter[10..]].concat();
    let setter = if adpcm { &adpcm_setter[..] } else { &setter };
    let readback = [
        0x808D_AF88,
        0x80A3_0018,
        0x1CA5_0140,
        0x7C84_2A14,
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_006A,
        0xB0C3_0092,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
    ];
    for (entry, words) in [
        (SEEK, seek.as_slice()),
        (SETTER, setter),
        (READBACK, &readback),
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
        }
    }
    let run = |system: &mut System, entry, argument, count| {
        system.cpu.pc = entry;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = argument;
        system.run_slice(count, |_, _, _| true).unwrap();
    };
    system.cpu.gpr[8] = IN_ROW;
    run(system, SEEK, player, seek.len() as u64);
    assert_eq!(system.mem.read_u32(player + 0x130), Ok(1));
    assert_eq!(system.mem.read_u32(player + 0x13C), Ok(1));
    assert_eq!(system.mem.read_u32(IN_ROW), Ok(in_row));
    if adpcm {
        let read_row = [
            0x8123_013C,
            0x8143_00C8,
            0x7D29_51D6,
            0x5529_103A,
            0x3929_0008,
            0x7D29_2214,
            0x7D29_2A14,
            0x5529_F0BE,
            0x9126_0008,
            0x3D00_7100,
            0x9106_0000,
            0x3900_0020,
            0x9106_0004,
        ];
        let copy_yn = [0xA104_0000, 0xB103_0000, 0xA104_0002, 0xB103_0002];
        for (entry, words) in [(ADPC_READ, read_row.as_slice()), (COPY_YN, &copy_yn)] {
            for (i, &word) in words.iter().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
        system.cpu.gpr[4..7].copy_from_slice(&[0x180, 0x8000, 0x7020]);
        run(system, ADPC_READ, player, read_row.len() as u64);
        assert_eq!(system.mem.read_u32(0x7028), Ok((0x8000 + 0x190) / 4));
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[0x71, 0x7020, 0x20, ADPC_BYTES, 0x20]),
            1
        );
        assert_eq!(system.mem.ram(ADPC_BYTES, 0x20), Some(&file[0x190..0x1B0]));
        for lane in 0..2 {
            system.cpu.gpr[4] = ADPC_BYTES + 4 * lane as u32;
            let field = player + 0x840 + 0x34 * lane as u32;
            run(system, COPY_YN, field, copy_yn.len() as u64);
            for (word, expected) in e1_seek_adpcm_yn(1, lane).into_iter().enumerate() {
                assert_eq!(
                    system.mem.read_u16(field + 2 * word as u32),
                    Ok(expected as u16)
                );
            }
        }
        system.mem.write_u32(0x7024, 0x140).unwrap();
        system.mem.write_u32(0x7028, (0x8000 + 0x40) / 4).unwrap();
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[0x71, 0x7020, 0x20, HEAD_BYTES, 0x140]),
            1
        );
    }
    let mut prefilled = Vec::new();
    for slot in 0..4 {
        let observed = nw4r_stream::E1StereoRefill {
            slot,
            offset: first.offset + 64 * slot,
            ..first
        };
        let buffers = starts.map(|start| start + 32 * slot);
        run_e1_ring_copy_wait(system, file, observed, None, buffers, fd, 0);
        prefilled.push(
            system
                .capture_e1_ax_ring_batch(file, observed, 0, GENERATION, &sources)
                .unwrap(),
        );
    }
    assert_eq!(system.mem.read_u32(first.file_stream + 0x18), Ok(0x340));
    let last_read = nw4r_stream::E1StereoRefill {
        slot: 3,
        offset: first.offset + 192,
        ..first
    };
    let stale_generation = system
        .capture_e1_ax_ring_batch(file, last_read, 0, GENERATION + 1, &sources)
        .unwrap();
    system.mem.write_u16(player + 0x102, 0x0101).unwrap();
    let addresses = starts.map(|base| {
        let base = base & 0x1FFF_FFFF;
        if adpcm { 2 * base + 2 } else { base / 2 }
    });
    let end_offset = if adpcm { 253 } else { 63 };
    let mut decoder = Vec::new();
    if adpcm {
        for offset in (0..=0x20).step_by(2) {
            decoder.extend([0xA104_0000 | offset, 0xB103_00A6 + offset]);
        }
        for offset in [0, 2, 4] {
            decoder.extend([0xA104_0028 + offset, 0xB103_00DC + offset]);
        }
        decoder.extend([
            0x8905_0000,
            0xB103_00C8, // Slot-zero predictor.
            0xA106_0000,
            0xB103_00CA,
            0xA106_0002,
            0xB103_00CC, // Cached ADPC YNs.
        ]);
        for (i, &word) in decoder.iter().enumerate() {
            system.mem.write_u32(DECODER + 4 * i as u32, word).unwrap();
        }
    }
    for (lane, (source, (base, address))) in sources
        .into_iter()
        .zip(starts.into_iter().zip(addresses))
        .enumerate()
    {
        system.cpu.gpr[4..7].copy_from_slice(&[base, IN_ROW, player]);
        run(system, SETTER, source, setter.len() as u64);
        let image = source + 0x28;
        assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x8000_0000));
        assert_eq!(system.mem.read_u32(image + pb::LOOP_ADDR), Ok(address));
        assert_eq!(
            system.mem.read_u32(image + pb::CUR_ADDR),
            Ok(address + in_row)
        );
        assert_eq!(
            system.mem.read_u32(image + pb::END_ADDR),
            Ok(address + end_offset)
        );
        assert_eq!(system.mem.read_u16(image + pb::SRC_TYPE), Ok(1));
        system.mem.write_u32(image + pb::RATIO, ratio).unwrap();
        if pause || live_update || stereo_mix {
            system.mem.write_u16(image + pb::FRAC, 0x4000).unwrap();
        }
        if stereo_mix {
            let control = if aux_a { 0x0003_0003 } else { 3 };
            system.mem.write_u32(image + pb::MIXER_CONTROL, control).unwrap();
            let routes = if aux_a { 4 } else { 2 };
            for (channel, gain) in E1_MIX_INITIAL[lane].into_iter().take(routes).enumerate() {
                system.mem.write_u16(image + pb::MIXER + 4 * channel as u32, gain).unwrap();
            }
        }
        if adpcm {
            system.cpu.gpr[4..7].copy_from_slice(&[
                HEAD_BYTES + 0x90 + 0x38 * lane as u32,
                base,
                player + 0x840 + 0x34 * lane as u32,
            ]);
            run(system, DECODER, source, decoder.len() as u64);
            assert_eq!(
                system.mem.read_u16(image + pb::PRED_SCALE),
                Ok(e1_seek_adpcm_header(1, lane) as u16)
            );
            assert_eq!(
                system.mem.read_u16(image + pb::YN1),
                Ok(e1_seek_adpcm_yn(1, lane)[0] as u16)
            );
            assert_eq!(
                system.mem.read_u16(image + pb::YN2),
                Ok(e1_seek_adpcm_yn(1, lane)[1] as u16)
            );
        }
    }
    let capture = |system: &System, prefilled: &[nw4r_stream::E1AxRingBatch]| {
        if adpcm {
            system.capture_e1_stereo_adpcm_seek_publication(file, prefilled, GENERATION)
        } else {
            system.capture_e1_stereo_pcm16_seek_publication(file, prefilled, GENERATION)
        }
    };
    assert!(capture(system, &prefilled[..3]).is_none());
    prefilled.swap(1, 2);
    assert!(capture(system, &prefilled).is_none());
    prefilled.swap(1, 2);
    let matching = std::mem::replace(&mut prefilled[3], stale_generation);
    assert!(capture(system, &prefilled).is_none());
    prefilled[3] = matching;
    let right_image = sources[1] + 0x28;
    for (offset, wrong) in [
        (right_image + pb::CUR_ADDR, addresses[1] + in_row + 1),
        (right_image + pb::END_ADDR, addresses[1] + end_offset + 16),
        (right_image + pb::LOOP_ADDR, addresses[1] + 16),
        (player + 0x150, sample as u32 + 1),
    ] {
        let original = system.mem.read_u32(offset).unwrap();
        system.mem.write_u32(offset, wrong).unwrap();
        assert!(capture(system, &prefilled).is_none());
        assert_eq!(system.mem.read_u32(offset), Ok(wrong));
        system.mem.write_u32(offset, original).unwrap();
    }
    let stale = starts[1] + 127;
    let byte = system.mem.read_u8(stale).unwrap();
    system.mem.write_u8(stale, byte ^ 1).unwrap();
    assert!(capture(system, &prefilled).is_none());
    system.mem.write_u8(stale, byte).unwrap();
    if adpcm {
        let [recent, previous] = e1_seek_adpcm_yn(1, 1).map(|sample| sample as u16);
        let cached = player + 0x840 + 0x34;
        system
            .mem
            .write_u16(
                right_image + pb::PRED_SCALE,
                e1_seek_adpcm_header(2, 1) as u16,
            )
            .unwrap();
        assert!(capture(system, &prefilled).is_none());
        system
            .mem
            .write_u16(
                right_image + pb::PRED_SCALE,
                e1_seek_adpcm_header(1, 1) as u16,
            )
            .unwrap();
        system
            .mem
            .write_u16(right_image + pb::YN2, -34i16 as u16)
            .unwrap();
        assert!(capture(system, &prefilled).is_none());
        system
            .mem
            .write_u16(right_image + pb::YN2, previous)
            .unwrap();
        let wrong_row = e1_seek_adpcm_yn(2, 1)[0] as u16;
        system.mem.write_u16(cached, wrong_row).unwrap();
        system
            .mem
            .write_u16(right_image + pb::YN1, wrong_row)
            .unwrap();
        assert!(capture(system, &prefilled).is_none());
        system.mem.write_u16(cached, recent).unwrap();
        system.mem.write_u16(right_image + pb::YN1, recent).unwrap();
        system
            .mem
            .write_u32(player + 0x150, sample as u32 + 1)
            .unwrap();
        for (source, address) in sources.into_iter().zip(addresses) {
            system
                .mem
                .write_u32(source + 0x28 + pb::CUR_ADDR, address + 1)
                .unwrap();
        }
        assert!(capture(system, &prefilled).is_none());
        system.mem.write_u32(player + 0x150, sample as u32).unwrap();
        for (source, address) in sources.into_iter().zip(addresses) {
            system
                .mem
                .write_u32(source + 0x28 + pb::CUR_ADDR, address)
                .unwrap();
        }
    }
    let publication =
        capture(system, &prefilled).expect("seek publishes the complete prefetched ring");
    run_e1_ax_full_service(system, &sources, &pbs);
    let published = system
        .verify_e1_ax_published(&publication, GENERATION)
        .unwrap();
    assert_eq!(published.parameter_blocks(), pbs);
    if pause {
        return assert_e1_pcm16_pause_resume(system, &publication, player, sources, starts, GENERATION);
    }
    if live_update {
        return assert_e1_pcm16_live_update(
            system, &publication, player, sources, starts, GENERATION, mode,
        );
    }
    if stereo_mix {
        return assert_e1_pcm16_stereo_mix(
            system, &publication, player, sources, starts, GENERATION, aux_a,
        );
    }
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let mut played = Vec::new();
    let decoded: [[i16; 160]; 2] = std::array::from_fn(|lane| {
        let mut data = [0; 160];
        let [mut recent, mut previous] = e1_seek_adpcm_yn(1, lane);
        for (i, value) in data.iter_mut().enumerate() {
            let row = 1 + i / 56;
            let scale = 1i16 << (e1_seek_adpcm_header(row, lane) & 15);
            *value = previous + scale * e1_seek_adpcm_residual(row, lane);
            previous = recent;
            recent = *value;
        }
        data
    });
    let sample_at = |lane: usize, index: usize| {
        if adpcm {
            decoded[lane][index]
        } else {
            e1_seek_pcm_sample(sample + index)[lane]
        }
    };
    let fetched_per_period = FRAME * ratio as usize / 65536;
    for period in 0..2 {
        let deadline = start + period as u64 * AX_TEST_PERIOD;
        if period == 1 {
            advance_ax_test_clock(system, deadline);
        }
        played.extend(play_ax_ppc_dma_block_at(system, deadline));
        assert_eq!(
            system.hw.borrow().dsp.ax.native_fixed_src1_blocks(),
            2 * (period + 1) as u64
        );
        assert!(!system.verify_e1_ax_readback(&published, GENERATION));
        for (lane, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
            run(system, READBACK, source, readback.len() as u64);
            let fetched = fetched_per_period * (period + 1);
            let header_nibbles = if adpcm { 2 * (fetched / 14) } else { 0 };
            assert_eq!(
                system.mem.read_u32(source + 0xA2),
                Ok(addresses[lane] + in_row + (fetched + header_nibbles) as u32)
            );
            assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0));
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN1),
                Ok(sample_at(lane, fetched - 1) as u16)
            );
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN2),
                Ok(sample_at(lane, fetched - 2) as u16)
            );
            if adpcm {
                assert_eq!(
                    system.mem.read_u16(dsp + pb::PRED_SCALE),
                    Ok(e1_seek_adpcm_header(1 + fetched / 56, lane) as u16)
                );
            }
        }
        assert!(system.verify_e1_ax_readback(&published, GENERATION));
    }
    system.mem.write_u8(stale, byte ^ 1).unwrap();
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    system.mem.write_u8(stale, byte).unwrap();
    system.mem.write_u32(player + 0x134, 5).unwrap();
    assert!(!system.verify_e1_ax_readback(&published, GENERATION));
    system.mem.write_u32(player + 0x134, 4).unwrap();
    assert!(system.verify_e1_ax_readback(&published, GENERATION));
    assert_eq!(played.len(), 4 * FRAME);
    let input = |index: usize| {
        if index < 4 {
            [0; 2]
        } else {
            [sample_at(0, index - 4), sample_at(1, index - 4)]
        }
    };
    for (i, frame) in played.as_chunks::<2>().0.iter().enumerate() {
        let next = (i + 1) * (ratio >> 14) as usize;
        let fraction = (next % 4) as i32;
        let pair = [input(next / 4), input(next / 4 + 1)];
        let expected = std::array::from_fn(|lane| {
            (i32::from(pair[0][lane]) * (4 - fraction) + i32::from(pair[1][lane]) * fraction)
                .div_euclid(4) as i16
        });
        assert_eq!(*frame, expected, "frame {i}");
    }
    for start in starts {
        assert_eq!(system.mem.ram(start + 128, 32), Some(&[0x70; 32][..]));
    }
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    (cpu.into_bytes(), system.steps, played)
}

fn assert_e1_pcm16_pause_resume(
    system: &mut System,
    initial: &nw4r_stream::E1StereoAxPublication,
    player: u32,
    sources: [u32; 2],
    starts: [u32; 2],
    generation: u64,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FRAME, pb};

    const BROADCAST: u32 = ACTOR + 0x2600;
    const UPDATE: u32 = ACTOR + 0x2640;
    const SET_STATE: u32 = ACTOR + 0x2680;
    const SERVICE: u32 = ACTOR + 0x2700;
    const READBACK: u32 = ACTOR + 0x2780;
    const DEPOP: u32 = ACTOR + 0x2800;
    const CLEAR_STUDIO: u32 = ACTOR + 0x2840;
    const STUDIO: u32 = 0x8037_CDA0;
    const ACCUMULATOR: u32 = 0x8001_79E0;
    let published = system.verify_e1_ax_published(initial, generation).unwrap();
    let pbs = published.parameter_blocks();
    let track = player + 0xB58;
    let voice = system.mem.read_u32(track + 4).unwrap();
    let owners = sources.map(|source| system.mem.read_u32(source + 0x14).unwrap());
    for owner in owners {
        system.mem.write_u16(owner + 8, 0x8000).unwrap();
        system.mem.write_u16(owner + 0xE, 0x8000).unwrap();
    }
    system
        .mem
        .ram_mut(voice + 0x9C, 5)
        .unwrap()
        .copy_from_slice(&[1, 1, 1, 0, 0]);
    let broadcast = [
        0x88A3_0107,
        0x88C3_0109,
        0x7CA5_3378, // Pause reason bytes.
        0x88C3_0108,
        0x7C05_3000,
        0x4182_001C, // Only changed state.
        0x8083_0B5C,
        0x98A4_009F,
        0xA0C4_00A2,
        0x60C6_0002,
        0xB0C4_00A2,
        0x98A3_0108,
    ];
    let update = [
        0x8903_009F,
        0x9903_00A0,
        0xA123_00A2,
        0x7129_FFFD,
        0xB123_00A2,
    ];
    let setter = [
        0xA0C4_0008,
        0xB0C3_0092,
        0xB003_0094,
        0xB004_000A, // Steady Sync envelope.
        0x88A5_00A0,
        0x38C0_0001,
        0x7CC5_3050,
        0xB0C3_0038,
        0x80E3_001C,
        0x60E7_0104,
        0x90E3_001C,
        0x2C06_0000,
        0x4082_000C,
        0x38E0_0001,
        0x90E3_0020,
    ];
    let service = [
        0xA0C3_0038,
        0xB0C4_0010,
        0xA0C3_0092,
        0xB0C4_006A,
        0xA0C3_0094,
        0xB0C4_006C,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
        0x9003_001C,
        0x9003_0020,
    ];
    let readback = [
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_006A,
        0xB0C3_0092,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
    ];
    let depop = [
        0xA8C3_0000,
        0x80E4_0000,
        0x7CC6_3A14, // Sign-extended DPOP plus accumulator.
        0x3900_0060,
        0x7CE6_43D6,
        0x7D27_00D0, // Signed quotient and its negation.
        0x90C5_0000,
        0xB125_0004,
        0x7CE7_41D6,
        0x7CC7_3050,
        0x90C4_0000, // Keep the remainder.
    ];
    let clear = [0x9003_0000, 0xB003_0004, 0x9003_0006, 0xB003_000A];
    let indexed_service = [E1_AX_INDEXED_PB.as_slice(), &service].concat();
    let indexed_readback = [E1_AX_INDEXED_PB.as_slice(), &readback].concat();
    for (entry, words) in [
        (BROADCAST, broadcast.as_slice()),
        (UPDATE, &update),
        (SET_STATE, &setter),
        (SERVICE, &indexed_service),
        (READBACK, &indexed_readback),
        (DEPOP, &depop),
        (CLEAR_STUDIO, &clear),
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
        }
    }
    let run = |system: &mut System, pc, argument, count: usize| {
        system.cpu.pc = pc;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = argument;
        system.run_slice(count as u64, |_, _, _| true).unwrap();
    };
    let poll = |system: &mut System| {
        for source in sources {
            run(system, READBACK, source, indexed_readback.len());
        }
    };
    let request = |system: &mut System, pause: bool| {
        system
            .mem
            .write_u8(player + 0x109, u8::from(pause))
            .unwrap();
        run(system, BROADCAST, player, broadcast.len());
        assert_eq!(system.mem.read_u8(player + 0x108), Ok(u8::from(pause)));
        assert_eq!(system.mem.read_u16(voice + 0xA2), Ok(2));
        run(system, UPDATE, voice, update.len());
        for (source, owner) in sources.into_iter().zip(owners) {
            system.cpu.gpr[4..6].copy_from_slice(&[owner, voice]);
            let steps = if pause {
                setter.len()
            } else {
                setter.len() - 2
            };
            run(system, SET_STATE, source, steps);
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x104));
            assert_eq!(system.mem.read_u32(source + 0x20), Ok(u32::from(pause)));
        }
        assert_eq!(system.mem.read_u8(voice + 0xA0), Ok(u8::from(pause)));
        assert_eq!(system.mem.read_u16(voice + 0xA2), Ok(0));
    };
    let service = |system: &mut System| {
        for source in sources {
            run(system, SERVICE, source, indexed_service.len());
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0));
            assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
        }
    };
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let dma = |system: &mut System, period: u64| {
        let boundary = start + period * AX_TEST_PERIOD;
        if period != 0 {
            advance_ax_test_clock(system, boundary);
        }
        play_ax_ppc_dma_block_at(system, boundary)
    };
    let running = dma(system, 0);
    poll(system);
    assert!(system.verify_e1_ax_readback(&published, generation));
    assert_eq!(&running[running.len() - 2..], &[384, -480]);
    for (lane, (dsp, base)) in pbs.into_iter().zip(starts).enumerate() {
        assert_eq!(
            system.mem.read_u32(dsp + pb::CUR_ADDR),
            Ok((base & 0x1FFF_FFFF) / 2 + 24)
        );
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0xC000));
        assert_eq!(
            system.mem.read_u16(dsp + pb::DPOP + 8 * lane as u32),
            Ok([384i16, -480][lane] as u16)
        );
    }

    let expected_state = |system: &System, running: bool| {
        pbs.map(|dsp| {
            let mut image = system.mem.ram(dsp, pb::SIZE).unwrap().to_vec();
            image[pb::RUNNING as usize..pb::IS_STREAM as usize]
                .copy_from_slice(&u16::from(running).to_be_bytes());
            image[pb::VOL_ENV as usize..pb::LOOPING as usize].copy_from_slice(&[0x80, 0, 0, 0]);
            image
        })
    };
    let compare_dsp = |system: &System, expected: &[Vec<u8>; 2]| {
        for (dsp, expected) in pbs.into_iter().zip(expected) {
            assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(expected.as_slice()));
        }
    };
    let before = system
        .capture_e1_stereo_pcm16_run_state(&published, generation)
        .unwrap();
    let frozen = expected_state(system, false);
    request(system, true);
    let capture_pause =
        |system: &System| system.capture_e1_stereo_pcm16_run_publication(&before, true, generation);
    assert!(
        system
            .capture_e1_stereo_pcm16_run_publication(&before, true, generation + 1)
            .is_none()
    );
    for (address, wrong) in [
        (track + 4, 0),
        (sources[1] + 0x1C, 0x184),
        (sources[1] + 0x20, 0),
        (sources[1] + 0xA2, 0),
    ] {
        let original = system.mem.read_u32(address).unwrap();
        system.mem.write_u32(address, wrong).unwrap();
        assert!(capture_pause(system).is_none());
        assert_eq!(system.mem.read_u32(address), Ok(wrong));
        system.mem.write_u32(address, original).unwrap();
    }
    for address in [player + 0x108, voice + 0xA0, starts[1] + 127] {
        let original = system.mem.read_u8(address).unwrap();
        system.mem.write_u8(address, original ^ 1).unwrap();
        assert!(capture_pause(system).is_none());
        system.mem.write_u8(address, original).unwrap();
    }
    for (address, wrong) in [
        (sources[1] + 0x38, 1),
        (sources[1] + 0x92, 0x7000),
        (pbs[1] + pb::FRAC, 0x4000),
    ] {
        let original = system.mem.read_u16(address).unwrap();
        system.mem.write_u16(address, wrong).unwrap();
        assert!(capture_pause(system).is_none());
        system.mem.write_u16(address, original).unwrap();
    }
    let pause = capture_pause(system).expect("mounted PCM16 pause publication");
    for (lane, dsp) in pbs.into_iter().enumerate() {
        let lane = lane as u32;
        system.cpu.gpr[4..6].copy_from_slice(&[ACCUMULATOR + 4 * lane, STUDIO + 6 * lane]);
        run(system, DEPOP, dsp + pb::DPOP + 8 * lane, depop.len());
        assert_eq!(system.mem.read_u32(ACCUMULATOR + 4 * lane), Ok(0));
    }
    service(system);
    compare_dsp(system, &frozen);
    let paused = system.verify_e1_ax_published(&pause, generation).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    let tail = dma(system, 1);
    poll(system);
    assert!(system.verify_e1_ax_readback(&paused, generation));
    compare_dsp(system, &frozen);
    for (i, frame) in tail.as_chunks::<2>().0.iter().enumerate() {
        let i = i as i16;
        assert_eq!(*frame, [384 - 4 * i, -480 + 5 * i]);
    }
    run(system, CLEAR_STUDIO, STUDIO, clear.len());
    let silent = dma(system, 2);
    assert_eq!(silent, [0; 2 * FRAME]);
    poll(system);
    assert!(system.verify_e1_ax_readback(&paused, generation));
    compare_dsp(system, &frozen);
    system.mem.write_u16(pbs[1] + pb::FRAC, 0x4000).unwrap();
    assert!(!system.verify_e1_ax_readback(&paused, generation));
    system.mem.write_u16(pbs[1] + pb::FRAC, 0xC000).unwrap();
    let before = system
        .capture_e1_stereo_pcm16_run_state(&paused, generation)
        .unwrap();
    let resumed_image = expected_state(system, true);
    request(system, false);
    let capture_resume = |system: &System| {
        system.capture_e1_stereo_pcm16_run_publication(&before, false, generation)
    };
    system.mem.write_u32(sources[1] + 0x20, 1).unwrap();
    assert!(capture_resume(system).is_none());
    system.mem.write_u32(sources[1] + 0x20, 0).unwrap();
    let resume = capture_resume(system).expect("mounted PCM16 resume publication");
    service(system);
    compare_dsp(system, &resumed_image);
    let resumed_publication = system.verify_e1_ax_published(&resume, generation).unwrap();
    let resumed = dma(system, 3);
    poll(system);
    assert!(system.verify_e1_ax_readback(&resumed_publication, generation));
    let expected = |i| {
        let phase = 0x4000 + (i + 1) * 0x2400;
        let index = phase / 65536;
        let fraction = (phase % 65536) as i32;
        let raw = |index| {
            if index < 4 {
                [0; 2]
            } else {
                e1_pause_pcm_sample(27 + index - 4)
            }
        };
        let [a, b] = [raw(index), raw(index + 1)];
        std::array::from_fn(|lane| {
            (i32::from(a[lane])
                + ((i32::from(b[lane]) - i32::from(a[lane])) * fraction).div_euclid(65536))
                as i16
        })
    };
    for (i, frame) in running
        .as_chunks::<2>()
        .0
        .iter()
        .chain(resumed.as_chunks::<2>().0)
        .enumerate()
    {
        assert_eq!(*frame, expected(i), "running sample {i}");
    }
    for (dsp, base) in pbs.into_iter().zip(starts) {
        assert_eq!(
            system.mem.read_u32(dsp + pb::CUR_ADDR),
            Ok((base & 0x1FFF_FFFF) / 2 + 38)
        );
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0x4000));
    }
    assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 4);
    assert_eq!(system.hw.borrow().dsp.ax.voices_ended, 0);
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    (
        cpu.into_bytes(),
        system.steps,
        [running, tail, silent, resumed].concat(),
    )
}

fn assert_e1_pcm16_live_update(
    system: &mut System,
    initial: &nw4r_stream::E1StereoAxPublication,
    player: u32,
    sources: [u32; 2],
    starts: [u32; 2],
    generation: u64,
    mode: E1RingFixture,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FRAME, pb};

    const SET_PITCH: u32 = ACTOR + 0x2900;
    const APPLY_PITCH: u32 = ACTOR + 0x2940;
    const SET_SRC: u32 = ACTOR + 0x2980;
    const SYNC: u32 = ACTOR + 0x29C0;
    const SERVICE: u32 = ACTOR + 0x2A00;
    const READBACK: u32 = ACTOR + 0x2A80;
    const SET_ENV: u32 = ACTOR + 0x2B00;
    const OLD_RATIO: u32 = 0x2400;
    const RATIO: u32 = 0x4800;
    const GAIN: [i32; 2] = [0x4000, 0x6000];
    const TARGET: [i32; 2] = [0x4600, 0x5400];
    const DELTA: [i32; 2] = [16, -32];
    let envelope_only = mode == E1RingFixture::GuestPcm16Envelope;
    let next_ratio = if envelope_only { OLD_RATIO } else { RATIO };
    let gains = if envelope_only { GAIN } else { [0x8000; 2] };
    let deltas = if envelope_only { DELTA } else { [0; 2] };
    let published = system.verify_e1_ax_published(initial, generation).unwrap();
    let pbs = published.parameter_blocks();
    let voice = system.mem.read_u32(player + 0xB5C).unwrap();
    let owners = sources.map(|source| system.mem.read_u32(source + 0x14).unwrap());
    for (lane, owner) in owners.into_iter().enumerate() {
        let target = if envelope_only {
            TARGET[lane]
        } else {
            gains[lane]
        };
        system.mem.write_u16(owner + 8, gains[lane] as u16).unwrap();
        system.mem.write_u16(owner + 0xE, target as u16).unwrap();
    }
    system
        .mem
        .ram_mut(voice + 0x9C, 5)
        .unwrap()
        .copy_from_slice(&[1, 1, 1, 0, 0]);
    system
        .mem
        .write_u32(voice + 0xE4, 1.0f32.to_bits())
        .unwrap();
    let set_pitch = [
        0xC003_00E4,
        0xFC01_0000,
        0x4182_0014, // Changed float pitch only.
        0xD023_00E4,
        0xA0C3_00A2,
        0x60C6_0004,
        0xB0C3_00A2,
    ];
    let apply_pitch = [0xA0C3_00A2, 0x70C6_FFFB, 0xB0C3_00A2];
    let set_src = [
        0x5486_843E,
        0xB0C3_00CE,
        0xB083_00D0, // Authored converted Q16 word.
        0x80C5_0004,
        0x64C6_0002,
        0x90C5_0004, // Ratio-only dirty flag on AxVoice.
    ];
    let sync = [
        0xA0C4_0008,
        0xB0C3_0092,
        0xB003_0094,
        0xB004_000A,
        0x80C4_0004,
        0x60C6_0100,
        0x90C3_001C,
        0x9004_0004,
    ];
    // For these exact multiples of 96 the E1 rounding/clamp path selects
    // the signed quotient. PPC computes it from the authored owner fields.
    let set_envelope = [
        0xA0A4_0008, // lhz r5,8(r4)
        0xA0C4_000E, // lhz r6,0xe(r4)
        0x7CE5_3050, // subf r7,r5,r6
        0x3900_0060, // li r8,96
        0x7CE7_43D6, // divw r7,r7,r8
        0xB0A3_0092, // sth r5,0x92(r3)
        0xB0E3_0094, // sth r7,0x94(r3)
        0xB0A4_0008, // sth r5,8(r4)
        0xB0E4_000A, // sth r7,0xa(r4)
        0x80C4_0004, // lwz r6,4(r4)
        0x3900_0200, // li r8,0x200
        0x7CC6_4078, // andc r6,r6,r8
        0x60C6_0100, // ori r6,r6,0x100
        0x8103_001C, // lwz r8,0x1c(r3)
        0x7CC6_4378, // or r6,r6,r8
        0x90C3_001C, // stw r6,0x1c(r3)
        0x9004_0004, // stw r0,4(r4)
    ];
    let service = [
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C3_0092,
        0xB0C4_006A,
        0xA0C3_0094,
        0xB0C4_006C,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
        0xA0C3_00CE,
        0xB0C4_00A6,
        0xA0C3_00D0,
        0xB0C4_00A8,
        0x9003_001C, // No depop request or SRC reset.
    ];
    let readback = [
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_006A,
        0xB0C3_0092,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
    ];
    let indexed_service = [
        E1_AX_INDEXED_PB.as_slice(),
        &service[..if envelope_only { 10 } else { 14 }],
        &service[14..],
    ]
    .concat();
    let indexed_readback = [E1_AX_INDEXED_PB.as_slice(), &readback].concat();
    for (entry, words) in [
        (SET_PITCH, set_pitch.as_slice()),
        (APPLY_PITCH, &apply_pitch),
        (SET_SRC, &set_src),
        (SYNC, &sync),
        (SET_ENV, &set_envelope),
        (SERVICE, &indexed_service),
        (READBACK, &indexed_readback),
    ] {
        for (i, &word) in words.iter().enumerate() {
            system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
        }
    }
    let run = |system: &mut System, pc, argument, count: usize| {
        system.cpu.pc = pc;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = argument;
        system.run_slice(count as u64, |_, _, _| true).unwrap();
    };
    let poll = |system: &mut System| {
        for source in sources {
            run(system, READBACK, source, indexed_readback.len());
        }
    };
    let input = |lane: usize, index: usize| {
        if index < 4 {
            0
        } else {
            i32::from(e1_seek_pcm_sample(27 + index - 4)[lane])
        }
    };
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let first = play_ax_ppc_dma_block_at(system, start);
    poll(system);
    assert!(system.verify_e1_ax_readback(&published, generation));
    for (lane, (dsp, base)) in pbs.into_iter().zip(starts).enumerate() {
        assert_eq!(
            system.mem.read_u32(dsp + pb::CUR_ADDR),
            Ok((base & 0x1FFF_FFFF) / 2 + 24)
        );
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0xC000));
        for j in 0..4 {
            assert_eq!(
                system.mem.read_u16(dsp + pb::LAST_SAMPLES + 2 * j as u32),
                Ok(input(lane, 13 + j) as u16)
            );
        }
        assert_eq!(system.mem.read_u32(dsp + pb::RATIO), Ok(0x2400));
    }
    let before = system
        .capture_e1_stereo_pcm16_run_state(&published, generation)
        .unwrap();
    let publication = if envelope_only {
        for (lane, (source, owner)) in sources.into_iter().zip(owners).enumerate() {
            assert_eq!(system.mem.read_u32(owner + 4), Ok(0));
            assert_eq!(system.mem.read_u16(owner + 8), Ok(GAIN[lane] as u16));
            assert_eq!(system.mem.read_u16(owner + 0xE), Ok(TARGET[lane] as u16));
            system.mem.write_u32(owner + 4, 0x200).unwrap();
            system.cpu.gpr[4] = owner;
            run(system, SET_ENV, source, set_envelope.len());
            assert_eq!(system.mem.read_u32(owner + 4), Ok(0));
            assert_eq!(system.mem.read_u16(owner + 8), Ok(GAIN[lane] as u16));
            assert_eq!(system.mem.read_u16(owner + 0xA), Ok(DELTA[lane] as u16));
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x100));
            assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
            assert_eq!(
                system.mem.read_u32(source + 0x28 + pb::RATIO),
                Ok(OLD_RATIO)
            );
            assert_eq!(system.mem.read_u16(source + 0x92), Ok(GAIN[lane] as u16));
            assert_eq!(system.mem.read_u16(source + 0x94), Ok(DELTA[lane] as u16));
        }
        let capture = |system: &System| {
            system.capture_e1_stereo_pcm16_envelope_publication(&before, generation)
        };
        for (address, wrong) in [
            (sources[1] + 0x1C, 0x300),
            (sources[1] + 0x1C, 0x10100),
            (sources[1] + 0x20, 1),
            (owners[1] + 4, 0x100),
        ] {
            let original = system.mem.read_u32(address).unwrap();
            system.mem.write_u32(address, wrong).unwrap();
            assert!(
                capture(system).is_none(),
                "contradictory word at {address:#x}"
            );
            assert_eq!(system.mem.read_u32(address), Ok(wrong));
            system.mem.write_u32(address, original).unwrap();
        }
        for (address, wrong) in [
            (owners[0] + 8, 0x4001),
            (owners[1] + 0xA, 0xFFFF),
            (pbs[1] + pb::FRAC, 0),
            (pbs[1] + pb::LAST_SAMPLES, 0),
        ] {
            let original = system.mem.read_u16(address).unwrap();
            system.mem.write_u16(address, wrong).unwrap();
            assert!(
                capture(system).is_none(),
                "contradictory halfword at {address:#x}"
            );
            system.mem.write_u16(address, original).unwrap();
        }
        capture(system).expect("mounted PCM16 publishes the running envelope without resetting SRC")
    } else {
        system.cpu.msr |= guest_cpu::MSR_FP;
        system.cpu.fpr[1] = [2.0, 0.0];
        run(system, SET_PITCH, voice, set_pitch.len());
        assert_eq!(system.mem.read_u32(voice + 0xE4), Ok(2.0f32.to_bits()));
        assert_eq!(system.mem.read_u16(voice + 0xA2), Ok(4));
        for (source, owner) in sources.into_iter().zip(owners) {
            assert_eq!(system.mem.read_u32(owner + 4), Ok(0));
            system.cpu.gpr[4..6].copy_from_slice(&[RATIO, owner]);
            run(system, SET_SRC, source, set_src.len());
            assert_eq!(system.mem.read_u32(owner + 4), Ok(0x20000));
            system.cpu.gpr[4] = owner;
            run(system, SYNC, source, sync.len());
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x20100));
            assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
            assert_eq!(system.mem.read_u32(source + 0x28 + pb::RATIO), Ok(RATIO));
        }
        run(system, APPLY_PITCH, voice, apply_pitch.len());
        assert_eq!(system.mem.read_u16(voice + 0xA2), Ok(0));
        let capture = |system: &System| {
            system.capture_e1_stereo_pcm16_ratio_publication(&before, RATIO, generation)
        };
        assert!(
            system
                .capture_e1_stereo_pcm16_ratio_publication(&before, RATIO + 1, generation)
                .is_none()
        );
        for (address, wrong) in [
            (sources[1] + 0x1C, 0x10100),
            (sources[1] + 0x1C, 0x30100),
            (sources[1] + 0x20, 1),
            (sources[1] + 0x28 + pb::RATIO, RATIO + 1),
        ] {
            let original = system.mem.read_u32(address).unwrap();
            system.mem.write_u32(address, wrong).unwrap();
            assert!(capture(system).is_none());
            assert_eq!(system.mem.read_u32(address), Ok(wrong));
            system.mem.write_u32(address, original).unwrap();
        }
        for (address, wrong) in [
            (voice + 0xA2, 4),
            (pbs[1] + pb::RUNNING, 0),
            (pbs[1] + pb::FRAC, 0),
            (pbs[1] + pb::LAST_SAMPLES, 0),
        ] {
            let original = system.mem.read_u16(address).unwrap();
            system.mem.write_u16(address, wrong).unwrap();
            assert!(capture(system).is_none());
            system.mem.write_u16(address, original).unwrap();
        }
        system.mem.write_u8(voice + 0x9E, 0).unwrap();
        assert!(capture(system).is_none());
        system.mem.write_u8(voice + 0x9E, 1).unwrap();
        capture(system).expect("mounted PCM16 publishes the ratio without resetting SRC")
    };
    for (lane, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        let mut expected = system.mem.ram(dsp, pb::SIZE).unwrap().to_vec();
        if envelope_only {
            let env = pb::VOL_ENV as usize;
            expected[env..env + 2].copy_from_slice(&(GAIN[lane] as u16).to_be_bytes());
            expected[env + 2..env + 4].copy_from_slice(&(DELTA[lane] as u16).to_be_bytes());
        } else {
            expected[pb::RATIO as usize..pb::FRAC as usize].copy_from_slice(&RATIO.to_be_bytes());
        }
        run(system, SERVICE, source, indexed_service.len());
        assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(expected.as_slice()));
        assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0));
        assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
    }
    let updated = system
        .verify_e1_ax_published(&publication, generation)
        .unwrap();
    advance_ax_test_clock(system, start + AX_TEST_PERIOD);
    let next = play_ax_ppc_dma_block_at(system, start + AX_TEST_PERIOD);
    poll(system);
    assert!(system.verify_e1_ax_readback(&updated, generation));
    system
        .mem
        .write_u32(pbs[1] + pb::RATIO, next_ratio + 1)
        .unwrap();
    assert!(!system.verify_e1_ax_readback(&updated, generation));
    system
        .mem
        .write_u32(pbs[1] + pb::RATIO, next_ratio)
        .unwrap();
    if envelope_only {
        system.mem.write_u16(pbs[1] + pb::VOL_ENV + 2, 0).unwrap();
        assert!(!system.verify_e1_ax_readback(&updated, generation));
        system
            .mem
            .write_u16(pbs[1] + pb::VOL_ENV + 2, DELTA[1] as u16)
            .unwrap();
    }
    let final_phase = 0x4000 + FRAME * (OLD_RATIO + next_ratio) as usize;
    let fetched = final_phase / 65536;
    for (lane, (dsp, base)) in pbs.into_iter().zip(starts).enumerate() {
        assert_eq!(
            system.mem.read_u32(dsp + pb::CUR_ADDR),
            Ok((base & 0x1FFF_FFFF) / 2 + 11 + fetched as u32)
        );
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(final_phase as u16));
        assert_eq!(
            system.mem.read_u16(dsp + pb::YN1),
            Ok(input(lane, 3 + fetched) as u16)
        );
        assert_eq!(
            system.mem.read_u16(dsp + pb::YN2),
            Ok(input(lane, 2 + fetched) as u16)
        );
        assert_eq!(system.mem.read_u32(dsp + pb::RATIO), Ok(next_ratio));
        let gain = if envelope_only {
            TARGET[lane] as u16
        } else {
            0x8000
        };
        assert_eq!(system.mem.read_u16(dsp + pb::VOL_ENV), Ok(gain));
        assert_eq!(system.mem.read_u16(sources[lane] + 0x92), Ok(gain));
        assert_eq!(
            system.mem.read_u16(dsp + pb::VOL_ENV + 2),
            Ok(deltas[lane] as u16)
        );
    }
    for (i, frame) in first
        .as_chunks::<2>()
        .0
        .iter()
        .chain(next.as_chunks::<2>().0)
        .enumerate()
    {
        let phase = if i < FRAME {
            0x4000 + (i + 1) * 0x2400
        } else {
            0x4000 + FRAME * 0x2400 + (i - FRAME + 1) * next_ratio as usize
        };
        let index = phase / 65536;
        let fraction = (phase % 65536) as i32;
        let expected = std::array::from_fn(|lane| {
            let first = input(lane, index);
            let interpolated =
                first + ((input(lane, index + 1) - first) * fraction).div_euclid(65536);
            let gain = if i < FRAME {
                0x8000
            } else {
                gains[lane] + deltas[lane] * (i - FRAME) as i32
            };
            (interpolated * gain).div_euclid(32768)
        });
        assert_eq!(frame.map(i32::from), expected, "live update frame {i}");
    }
    assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 4);
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    (cpu.into_bytes(), system.steps, [first, next].concat())
}

const E1_MIX_INITIAL: [[u16; 4]; 2] = [
    [0x5000, 0x2000, 0x2800, 0x1400],
    [0x1000, 0x6800, 0x0800, 0x3000],
];

fn assert_e1_pcm16_stereo_mix(
    system: &mut System,
    initial: &nw4r_stream::E1StereoAxPublication,
    player: u32,
    sources: [u32; 2],
    starts: [u32; 2],
    generation: u64,
    aux_a: bool,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FRAME, pb};

    const SET_PAN: u32 = ACTOR + 0x2900;
    const SET_MIX: u32 = ACTOR + 0x2940;
    const SYNC: u32 = ACTOR + 0x2B00;
    const SERVICE: u32 = ACTOR + 0x2B40;
    const READBACK: u32 = ACTOR + 0x2C00;
    const INPUT: u32 = ACTOR + 0x2D00;
    const EFFECT: u32 = ACTOR + 0x2D40;
    // Leave the mounted player, VPBs, and ring outside every AUX plane.
    const SENDS: [u32; 2] = [0x80F8_1000, 0x80F8_2000];
    const RETURN: u32 = 0x80F8_3000;
    const GUARD: u32 = 0xAABB_CCDD;
    const PLANE_BYTES: u32 = FRAME as u32 * 4;
    const TARGET: [[u16; 4]; 2] = [
        [0x43F0, 0x261D, 0x2E10, 0x0DF0],
        [0x1600, 0x6200, 0x0E00, 0x3600],
    ];
    // E1 truncates each signed gain difference before multiplying by 96.
    const ENDPOINT: [[u16; 4]; 2] = [
        [0x4400, 0x2600, 0x2E00, 0x0E00],
        [0x1600, 0x6200, 0x0E00, 0x3600],
    ];
    const DELTA: [[i32; 4]; 2] = [[-32, 16, 16, -16], [16, -16, 16, 16]];
    const OWNER_GAINS: [u32; 4] = [0x1E, 0x20, 0x24, 0x26];
    let route_count = if aux_a { 4 } else { 2 };
    let control = if aux_a { 0x0007_0007u32 } else { 7 };
    let published = system.verify_e1_ax_published(initial, generation).unwrap();
    let pbs = published.parameter_blocks();
    let voice = system.mem.read_u32(player + 0xB5C).unwrap();
    let owners = sources.map(|source| system.mem.read_u32(source + 0x14).unwrap());
    system
        .mem
        .ram_mut(voice + 0x9C, 5)
        .unwrap()
        .copy_from_slice(&[1, 1, 1, 0, 0]);
    system.mem.write_u32(voice + 0xBC, 1).unwrap();
    for (lane, owner) in owners.into_iter().enumerate() {
        system.mem.write_u16(owner + 8, 0x8000).unwrap();
        for (channel, offset) in OWNER_GAINS[..route_count].iter().copied().enumerate() {
            system
                .mem
                .write_u16(owner + offset, E1_MIX_INITIAL[lane][channel])
                .unwrap();
            system
                .mem
                .write_u16(
                    INPUT + 8 * lane as u32 + 2 * channel as u32,
                    TARGET[lane][channel],
                )
                .unwrap();
        }
    }
    let setting = if aux_a { 0xC8 } else { 0xAC }; // FxSend(A) or Pan.
    let set_pan = [0xD023_0000 | setting, 0xA0C3_00A2, 0x60C6_0010, 0xB0C3_00A2];
    let mut set_mix = vec![0x38C0_0000, 0x3900_0060]; // Mixer control and divisor.
    for (channel, offset) in OWNER_GAINS[..route_count].iter().copied().enumerate() {
        let channel = channel as u32;
        let [enabled, ramping] = if channel & 1 == 0 { [1, 5] } else { [2, 6] };
        let or_bus = if channel < 2 {
            0x60C6_0000
        } else {
            0x64C6_0000
        };
        set_mix.extend([
            0xA124_0000 + offset,      // owner cached gain
            0xA145_0000 + 2 * channel, // authored post-pan target
            0x7CE9_5050,               // subf r7,r9,r10
            0x7CE7_43D6,               // divw r7,r7,r8
            0xB123_003C + 4 * channel,
            0xB0E3_003E + 4 * channel,
            0x2C09_0000,
            0x4182_0008,
            or_bus | enabled,
            0x2C07_0000,
            0x4182_0008,
            or_bus | ramping,
            0x7CE7_41D6,          // mullw r7,r7,r8
            0x7D29_3A14,          // add r9,r9,r7
            0xB124_0000 + offset, // owner endpoint
        ]);
    }
    set_mix.extend([0x90C3_0034, 0x38C0_0012, 0x90C4_0004]);
    let sync = [
        0xB003_00FE, // EnableRemote(false) still publishes this field.
        0x80C4_0004,
        0x64C6_0080,
        0x90C4_0004,
        0xA104_0008,
        0xB103_0092,
        0xB003_0094,
        0x60C6_0100,
        0x90C3_001C,
        0x9004_0004,
    ];
    let readback = [
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_006A,
        0xB0C3_0092,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
    ];
    let mut service = E1_AX_INDEXED_PB.to_vec();
    service.extend([0x80C3_0034, 0x90C4_000C]);
    for offset in (0..0x30).step_by(4) {
        service.extend([0x80C3_003C + offset, 0x90C4_0014 + offset]);
    }
    service.extend([
        0xA0C3_0092,
        0xB0C4_006A,
        0xA0C3_0094,
        0xB0C4_006C,
        0xA0C3_00FE,
        0xB0C4_00D6,
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
        0x9003_001C,
    ]);
    let readback = [E1_AX_INDEXED_PB.as_slice(), &readback].concat();
    let effect = [
        0x7CA9_03A6,               // mtctr r5
        0x80C3_0000,               // previous AUX A left
        0x80E3_0000 | PLANE_BYTES, // previous AUX A right
        0x7CC6_0E70,               // srawi r6,r6,1
        0x7CE7_0E70,               // srawi r7,r7,1
        0x90E4_0000,               // swapped and attenuated return L/R
        0x90C4_0000 | PLANE_BYTES,
        0x3863_0004,
        0x3884_0004,
        0x4200_FFE0, // bdnz to the reads
    ];
    for (entry, ops) in [
        (SET_PAN, set_pan.as_slice()),
        (SET_MIX, &set_mix),
        (SYNC, &sync),
        (SERVICE, &service),
        (READBACK, &readback),
        (EFFECT, &effect),
    ] {
        for (i, &op) in ops.iter().enumerate() {
            system.mem.write_u32(entry + 4 * i as u32, op).unwrap();
        }
    }
    let run = |system: &mut System, pc, argument, count: usize| {
        system.cpu.pc = pc;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = argument;
        system.run_slice(count as u64, |_, _, _| true).unwrap();
    };
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    if aux_a {
        system.hw.borrow_mut().dsp.ax.aux_return = true;
        for send in SENDS {
            system
                .mem
                .ram_mut(send, (3 * PLANE_BYTES) as usize)
                .unwrap()
                .fill(0xA5);
        }
        system
            .mem
            .ram_mut(RETURN, (3 * PLANE_BYTES) as usize)
            .unwrap()
            .fill(0);
        for base in [SENDS[0], SENDS[1], RETURN] {
            system.mem.write_u32(base - 4, GUARD).unwrap();
            system.mem.write_u32(base + 3 * PLANE_BYTES, GUARD).unwrap();
        }
    }
    let render = |system: &mut System, period: usize, at| {
        if aux_a {
            let send = SENDS[period];
            let words = [
                0,
                0,
                0,
                4,
                (AX_TEST_PB >> 16) as u16,
                AX_TEST_PB as u16,
                5,
                0x8000,
                (send >> 16) as u16,
                send as u16,
                (RETURN >> 16) as u16,
                RETURN as u16,
                0xB,
                0x8000,
                0,
                0,
                (AX_TEST_OUT >> 16) as u16,
                AX_TEST_OUT as u16,
                0xE,
            ];
            for (i, word) in words.into_iter().enumerate() {
                system
                    .mem
                    .write_u16(AX_TEST_LIST + 2 * i as u32, word)
                    .unwrap();
            }
            play_ax_ppc_dma_commands(system, at, words.len() as u16)
        } else {
            play_ax_ppc_dma_block_at(system, at)
        }
    };
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let first = render(system, 0, start);
    for (dsp, source) in pbs.into_iter().zip(sources) {
        run(system, READBACK, source, readback.len());
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0xC000));
        assert_ne!(system.mem.read_u32(dsp + pb::LAST_SAMPLES), Ok(0));
    }
    assert!(system.verify_e1_ax_readback(&published, generation));
    let before_dsp = pbs.map(|dsp| system.mem.ram(dsp, pb::SIZE).unwrap().to_vec());
    let before = system
        .capture_e1_stereo_pcm16_run_state(&published, generation)
        .unwrap();
    system.cpu.msr |= guest_cpu::MSR_FP;
    system.cpu.fpr[1] = [0.5, 0.0];
    run(system, SET_PAN, voice, set_pan.len());
    assert_eq!(system.mem.read_u32(voice + setting), Ok(0.5f32.to_bits()));
    assert_eq!(system.mem.read_u16(voice + 0xA2), Ok(0x10));
    for (lane, (source, owner)) in sources.into_iter().zip(owners).enumerate() {
        system.cpu.gpr[4..6].copy_from_slice(&[owner, INPUT + 8 * lane as u32]);
        run(system, SET_MIX, source, set_mix.len());
        assert_eq!(system.mem.read_u32(owner + 4), Ok(0x12));
        assert_eq!(system.mem.read_u32(source + 0x34), Ok(control));
        for (channel, offset) in OWNER_GAINS[..route_count].iter().copied().enumerate() {
            let gain = source + 0x3C + 4 * channel as u32;
            assert_eq!(system.mem.read_u16(gain), Ok(E1_MIX_INITIAL[lane][channel]));
            assert_eq!(
                system.mem.read_u16(gain + 2),
                Ok(DELTA[lane][channel] as u16)
            );
            assert_eq!(
                system.mem.read_u16(owner + offset),
                Ok(ENDPOINT[lane][channel])
            );
        }
        system.cpu.gpr[4] = owner;
        run(system, SYNC, source, sync.len());
        assert_eq!(system.mem.read_u32(owner + 4), Ok(0));
        assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x0080_0112));
        assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
        assert_eq!(system.mem.read_u16(source + 0xFE), Ok(0));
    }
    let check = |system: &System, targets: [[u16; 4]; 2], generation| {
        if aux_a {
            system.capture_e1_stereo_pcm16_aux_a_mix_publication(&before, targets, generation)
        } else {
            let main = targets.map(|[left, right, ..]| [left, right]);
            system.capture_e1_stereo_pcm16_main_mix_publication(&before, main, generation)
        }
    };
    let capture = |system: &System| check(system, TARGET, generation);
    let mut wrong_target = TARGET;
    wrong_target[1][route_count - 1] += FRAME as u16;
    assert!(check(system, wrong_target, generation).is_none());
    assert!(check(system, TARGET, generation + 1).is_none());
    if aux_a {
        let main = TARGET.map(|[left, right, ..]| [left, right]);
        assert!(
            system
                .capture_e1_stereo_pcm16_main_mix_publication(&before, main, generation)
                .is_none()
        );
        system.mem.write_u32(voice + 0xBC, 0).unwrap();
        assert!(capture(system).is_none());
        system.mem.write_u32(voice + 0xBC, 1).unwrap();
    }
    for (address, wrong) in [
        (sources[1] + 0x1C, 0x112),
        (sources[1] + 0x1C, 0x0080_0312),
        (sources[1] + 0x20, 1),
        (sources[1] + 0x34, 3),
        (sources[1] + 0x34, control | 0x0008_0000 | 0x0020_0000),
        (owners[1] + 4, 0x12),
        (voice + 0xBC, 2),
    ] {
        let original = system.mem.read_u32(address).unwrap();
        system.mem.write_u32(address, wrong).unwrap();
        assert!(
            capture(system).is_none(),
            "incompatible mix word at {address:#x}"
        );
        assert_eq!(system.mem.read_u32(address), Ok(wrong));
        system.mem.write_u32(address, original).unwrap();
    }
    for (address, wrong) in [
        (sources[1] + 0xFE, 1),
        (sources[1] + 0x4C, 1),
        (sources[1] + 0x3E, 0),
        (sources[1] + 0x5C, 1),
        (owners[1] + 0x28, 1),
        (
            owners[1] + OWNER_GAINS[route_count - 1],
            ENDPOINT[1][route_count - 1] + 1,
        ),
        (pbs[1] + pb::FRAC, 0),
    ] {
        let original = system.mem.read_u16(address).unwrap();
        system.mem.write_u16(address, wrong).unwrap();
        assert!(
            capture(system).is_none(),
            "incompatible mix halfword at {address:#x}"
        );
        system.mem.write_u16(address, original).unwrap();
    }
    let mix = capture(system).expect("mounted PCM16 observes the stereo mix publication");
    for (lane, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        let mut expected = before_dsp[lane].clone();
        expected[0xC..0x10].copy_from_slice(&control.to_be_bytes());
        for (channel, step) in DELTA[lane].into_iter().take(route_count).enumerate() {
            let delta = pb::MIXER as usize + 4 * channel + 2;
            expected[delta..delta + 2].copy_from_slice(&(step as u16).to_be_bytes());
        }
        run(system, SERVICE, source, service.len());
        assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(expected.as_slice()));
        assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0));
        assert_eq!(system.mem.read_u32(source + 0x20), Ok(0));
    }
    let mixed = system.verify_e1_ax_published(&mix, generation).unwrap();
    if aux_a {
        system.cpu.gpr[4..6].copy_from_slice(&[RETURN, FRAME as u32]);
        run(system, EFFECT, SENDS[0], 1 + 9 * FRAME);
    }
    advance_ax_test_clock(system, start + AX_TEST_PERIOD);
    let next = render(system, 1, start + AX_TEST_PERIOD);
    for (lane, ((dsp, source), base)) in pbs.into_iter().zip(sources).zip(starts).enumerate() {
        run(system, READBACK, source, readback.len());
        assert_eq!(
            system.mem.read_u32(dsp + pb::CUR_ADDR),
            Ok((base & 0x1FFF_FFFF) / 2 + 38)
        );
        assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(0x4000));
        assert_eq!(system.mem.read_u32(dsp + pb::RATIO), Ok(0x2400));
        for (channel, target) in ENDPOINT[lane].into_iter().take(route_count).enumerate() {
            let gain = pb::MIXER + 4 * channel as u32;
            assert_eq!(system.mem.read_u16(dsp + gain), Ok(target));
            assert_eq!(
                system.mem.read_u16(source + 0x28 + gain),
                Ok(E1_MIX_INITIAL[lane][channel])
            );
        }
    }
    let sample = |voice, index: usize| {
        if index < 4 {
            0
        } else {
            i32::from(e1_seek_pcm_sample(27 + index - 4)[voice])
        }
    };
    let mix_at = |frame: usize, channel: usize| {
        let phase = 0x4000 + (frame + 1) * 0x2400;
        let index = phase / 65536;
        let frac = (phase % 65536) as i32;
        (0..2)
            .map(|voice| {
                let a = sample(voice, index);
                let interpolated = a + ((sample(voice, index + 1) - a) * frac).div_euclid(65536);
                let gain = i32::from(E1_MIX_INITIAL[voice][channel])
                    + if frame < FRAME {
                        0
                    } else {
                        DELTA[voice][channel] * (frame - FRAME) as i32
                    };
                (interpolated * gain).div_euclid(32768)
            })
            .sum::<i32>()
    };
    if aux_a {
        for (period, send) in SENDS.into_iter().enumerate() {
            for frame in 0..FRAME {
                let i = frame as u32 * 4;
                for channel in 0..3 {
                    let want = if channel == 2 {
                        0
                    } else {
                        mix_at(period * FRAME + frame, 2 + channel)
                    };
                    assert_eq!(
                        system.mem.read_u32(send + channel as u32 * PLANE_BYTES + i),
                        Ok(want as u32)
                    );
                    if period == 0 {
                        let wet = if channel == 2 {
                            0
                        } else {
                            mix_at(frame, 3 - channel).div_euclid(2)
                        };
                        assert_eq!(
                            system
                                .mem
                                .read_u32(RETURN + channel as u32 * PLANE_BYTES + i),
                            Ok(wet as u32)
                        );
                    }
                }
            }
        }
        for base in [SENDS[0], SENDS[1], RETURN] {
            assert_eq!(system.mem.read_u32(base - 4), Ok(GUARD));
            assert_eq!(system.mem.read_u32(base + 3 * PLANE_BYTES), Ok(GUARD));
        }
    }
    for (frame, stereo) in first
        .as_chunks::<2>()
        .0
        .iter()
        .chain(next.as_chunks::<2>().0)
        .enumerate()
    {
        let expected = std::array::from_fn(|channel| {
            let wet = if aux_a && frame >= FRAME {
                mix_at(frame - FRAME, 3 - channel).div_euclid(2)
            } else {
                0
            };
            mix_at(frame, channel) + wet
        });
        assert_eq!(
            stereo.map(i32::from),
            expected,
            "main stereo mix frame {frame}"
        );
    }
    assert!(system.verify_e1_ax_readback(&mixed, generation));
    let delta = pbs[1] + pb::MIXER + 4 * (route_count as u32 - 1) + 2;
    system.mem.write_u16(delta, 0).unwrap();
    assert!(!system.verify_e1_ax_readback(&mixed, generation));
    system
        .mem
        .write_u16(delta, DELTA[1][route_count - 1] as u16)
        .unwrap();
    assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 4);
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    (cpu.into_bytes(), system.steps, [first, next].concat())
}

fn assert_e1_active_prefix_loop(
    system: &mut System,
    file: &[u8],
    tail: nw4r_stream::E1StreamRefill,
    fd: u32,
    sources: [u32; 3],
    pbs: [u32; 3],
    resume: bool,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FMT_ADPCM, FRAME, pb};

    const GENERATION: u64 = 11;
    const PHASE: u16 = 0x4000;
    let ratio = if resume { 0x4000 } else { 0x2400 };
    const SEEDS: [[i16; 4]; 3] = [
        [12, 100, -1300, 3210],
        [-21, -200, 1420, -4110],
        [38, 360, -1920, 2810],
    ];
    const SETTER: u32 = ACTOR + 0x1000;
    const SERVICE: u32 = ACTOR + 0x1100;
    const READBACK: u32 = ACTOR + 0x1200;
    const HEAD_COPY: u32 = ACTOR + 0x1300;
    const SAVE_PREDICTOR: u32 = ACTOR + 0x1400;
    const PUBLISH_PREDICTORS: u32 = ACTOR + 0x1440;
    const ADVANCE_PLAYER: u32 = ACTOR + 0x1500;
    const RESUME_SETTER: u32 = ACTOR + 0x1600;
    const CONSUME_PENDING: u32 = ACTOR + 0x1700;
    const HEAD_RAM: u32 = 0x8001_7800;
    const PREDICTORS: u32 = HEAD_RAM + 0x180;
    const ADPCM_LIVE_YN: [[i16; 2]; 3] = [[300, -120], [-500, 70], [210, -330]];
    let adpcm = system.mem.read_u16(sources[0] + 0x28 + pb::FORMAT) == Ok(FMT_ADPCM);
    let full_samples = if adpcm { 56 } else { 16 };
    let starts = [0, 1, 2].map(|i| system.mem.read_u32(tail.player + 0x818 + 0x34 * i).unwrap());
    let inactive = system.mem.read_u32(tail.player + 0x818 + 0x34 * 3).unwrap();
    system.mem.ram_mut(inactive + 32, 96).unwrap().fill(0x6A);
    for (offset, value) in [
        (0xE8, full_samples),
        (0xF0, 10),
        (0x128, 4),
        (0x134, 4),
        (0x138, 1),
        (0x13C, 1),
        (0x140, 0),
        (0x144, 2),
    ] {
        system.mem.write_u32(tail.player + offset, value).unwrap();
    }
    system.mem.write_u8(tail.player + 0xC4, 1).unwrap();
    let prior = nw4r_stream::E1StreamRefill {
        slot: 1,
        offset: tail.offset - 128,
        ..tail
    };
    let loop_row = nw4r_stream::E1StreamRefill {
        slot: 3,
        offset: tail.offset - 256,
        ..tail
    };
    let capture_batch = |system: &mut System, row: nw4r_stream::E1StreamRefill, first: usize| {
        let group = &sources[first..(first + 2).min(3)];
        let span = nw4r_stream::E1StreamRefill {
            bytes_read: 32 * group.len() as u32,
            ..row
        };
        let slot = |base| base + 32 * row.slot;
        let buffers = [
            slot(starts[first]),
            starts
                .get(first + 1)
                .copied()
                .map(slot)
                .unwrap_or(0x9000_6800),
        ];
        run_e1_ring_copy_wait(system, file, span, None, buffers, fd, first as u32);
        system
            .capture_e1_ax_ring_batch(file, span, first, GENERATION, group)
            .unwrap()
    };
    let capture_row = |system: &mut System, row: nw4r_stream::E1StreamRefill| {
        [0, 2].map(|first| capture_batch(system, row, first))
    };
    let playing = capture_row(system, prior);
    let terminal = capture_row(system, tail);
    let mut successor = capture_row(system, loop_row);
    let stale_singleton = system
        .capture_e1_ax_ring_batch(file, loop_row, 2, GENERATION + 1, &sources[2..])
        .unwrap();
    assert_eq!(system.mem.read_u32(tail.file_stream + 0x18), Ok(0x260));
    assert_eq!(system.mem.ram(inactive + 32, 96), Some(&[0x6A; 96][..]));
    let pcm_setter = [
        0x3C84_8000,
        0x5484_F87E, // Cached byte base to physical halfword address.
        0x7CA4_2A14,
        0x7CC4_3214,
        0x38C6_FFFF,
        0x54A8_843E,
        0xB103_009A,
        0xB0A3_009C, // LOOP_ADDR.
        0x54C8_843E,
        0xB103_009E,
        0xB0C3_00A0, // Inclusive END_ADDR.
        0x3900_0001,
        0xB103_0096,
        0x3900_3800,
        0x9103_001C,
    ];
    let mut adpcm_setter = vec![
        0x7D47_48AE, // lbzx r10,r7,r9: track channel ID.
        0x1D4A_0034,
        0x7CE8_5214,
        0x38E7_0844, // Player + file channel * 0x34 + HEAD triple.
        0x3C84_8000,
        0x5484_083C,
        0x38C6_FFFF,
        0x3940_000E,
    ];
    for reg in [5, 6] {
        adpcm_setter.extend([
            0x7D00_5396 | (reg << 16),
            0x7D28_51D6,
            0x7D29_0050 | (reg << 11),
            0x5508_2036,
            0x7C08_4A14 | (reg << 21),
            0x7C04_0214 | (reg << 21) | (reg << 11),
            0x3800_0002 | (reg << 21) | (reg << 16),
        ]);
    }
    adpcm_setter.extend_from_slice(&pcm_setter[5..]);
    let mut resume_setter = adpcm_setter.clone();
    resume_setter.extend([
        0x3900_0001,
        0xB103_003A, // Stream voice type.
        0xA147_0006,
        0xB143_00DC,
        0xB003_00DE,
        0xB003_00E0, // Refill predictor and zero loop YNs.
        0x3900_0000,
        0x6108_8000,
        0xB103_0092,
        0xB003_0094,
        0x3D00_0004,
        0x6108_3908,
        0x9103_001C,
    ]);
    adpcm_setter.extend([
        0xB003_003A, // Normal voice type. r0 holds zero.
        0xA147_0000,
        0xB143_00DC,
        0xA147_0002,
        0xB143_00DE,
        0xA147_0004,
        0xB143_00E0,
        0x3900_0000,
        0x6108_8000,
        0xB103_0092,
        0xB003_0094, // Envelope and delta.
        0x3D00_0004,
        0x6108_3908,
        0x9103_001C, // ADPCM loop dirty fields.
    ]);
    let setter = if adpcm {
        &adpcm_setter[..]
    } else {
        &pcm_setter
    };
    let indexed_pb = [0x808D_AF88, 0x80A3_0018, 0x1CA5_0140, 0x7C84_2A14];
    let mut service = vec![
        0xA0C4_0010,
        0xB0C3_0038, // DSP RUNNING readback.
        0xA0C3_0096,
        0xB0C4_006E,
        0x80C3_009A,
        0x90C4_0072,
        0x80C3_009E,
        0x90C4_0076,
        0x80C4_007A,
        0x90C3_00A2,
        0x9003_001C,
    ];
    if adpcm {
        service.pop();
        service.extend([
            0xA0C3_003A,
            0xB0C4_0012, // Publish voice type.
            0xA0C3_0092,
            0xB0C4_006A,
            0xA0C3_0094,
            0xB0C4_006C,
            0xA0C3_00DC,
            0xB0C4_00B4,
            0xA0C3_00DE,
            0xB0C4_00B6,
            0xA0C3_00E0,
            0xB0C4_00B8,
            0x9003_001C,
        ]);
    }
    let readback = [
        0xA0C4_0010,
        0xB0C3_0038,
        0xA0C4_006A,
        0xB0C3_0092,
        0xA0C4_007A,
        0xB0C3_00A2,
        0xA0C4_007C,
        0xB0C3_00A4,
    ];
    for (entry, words) in [
        (SETTER, setter.to_vec()),
        (SERVICE, [indexed_pb.as_slice(), &service].concat()),
        (READBACK, [indexed_pb.as_slice(), &readback].concat()),
        (RESUME_SETTER, resume_setter.clone()),
    ] {
        for (i, word) in words.into_iter().enumerate() {
            system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
        }
    }
    let run = |system: &mut System, entry, source, count| {
        system.cpu.pc = entry;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = source;
        system.run_slice(count, |_, _, _| true).unwrap();
    };
    if adpcm {
        for (address, word) in [
            (0x7020, 0x7100_0000),
            (0x7024, 0x180),
            (0x7028, (0x8000 + 0x40) / 4),
        ] {
            system.mem.write_u32(address, word).unwrap();
        }
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[0x71, 0x7020, 0x20, HEAD_RAM, 0x180]),
            1
        );
        let copy = [
            0xA0A4_0000,
            0xB0A3_0000,
            0xA0A4_0002,
            0xB0A3_0002,
            0xA0A4_0004,
            0xB0A3_0004,
        ];
        for (i, word) in copy.into_iter().enumerate() {
            system
                .mem
                .write_u32(HEAD_COPY + 4 * i as u32, word)
                .unwrap();
        }
        for (i, head) in E1_ACTIVE_ADPCM_HEAD[..3].iter().enumerate() {
            let cached = tail.player + 0x844 + 0x34 * i as u32;
            system.cpu.gpr[4] = HEAD_RAM + 0xB8 + 0x38 * i as u32;
            run(system, HEAD_COPY, cached, copy.len() as u64);
            for (j, value) in head.iter().enumerate() {
                assert_eq!(
                    system.mem.read_u16(cached + 2 * j as u32),
                    Ok(*value as u16)
                );
            }
        }
    }
    let current = starts.map(|start| {
        let physical = start & 0x1FFF_FFFF;
        if adpcm {
            2 * physical + 126
        } else {
            physical / 2 + 30
        }
    });
    let end = current.map(|cursor| cursor + if adpcm { 13 } else { 11 });
    let next = current.map(|cursor| cursor + if adpcm { 68 } else { 18 });
    let mut images = [[0; pb::SIZE]; 3];
    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        let image = system.mem.ram(source + 0x28, pb::SIZE).unwrap().to_vec();
        system
            .mem
            .ram_mut(dsp, pb::SIZE)
            .unwrap()
            .copy_from_slice(&image);
        for (field, value) in [
            (pb::CUR_ADDR, current[i]),
            (pb::END_ADDR, next[i] + if adpcm { 61 } else { 15 }),
            (pb::RATIO, ratio),
        ] {
            system.mem.write_u32(dsp + field, value).unwrap();
        }
        for (field, value) in [
            (pb::SRC_TYPE, 1),
            (pb::IS_STREAM, 1),
            (pb::FRAC, PHASE),
            (pb::PRED_SCALE, 0x31),
            (pb::LOOP_PRED_SCALE, 0x13),
            (pb::YN1, 0x2345),
            (pb::YN2, 0x6789),
        ] {
            system.mem.write_u16(dsp + field, value).unwrap();
        }
        for (j, sample) in SEEDS[i].into_iter().enumerate() {
            system
                .mem
                .write_u16(dsp + pb::LAST_SAMPLES + 2 * j as u32, sample as u16)
                .unwrap();
        }
        system.mem.write_u32(source + 0x1C, 0).unwrap();
        system
            .mem
            .write_u16(source + 0x28 + pb::RUNNING, 0)
            .unwrap();
        if adpcm {
            let owner = system.mem.read_u32(source + 0x14).unwrap();
            let voice = system.mem.read_u32(owner + 0x3C).unwrap();
            let track = system.mem.read_u32(voice + 0x98).unwrap();
            system.cpu.gpr[7] = track + 0x10;
            system.cpu.gpr[8] = tail.player;
            system.cpu.gpr[9] = (i % 2) as u32;
            for (field, value) in [
                (pb::PRED_SCALE, E1_ACTIVE_ADPCM_HEAD[i][0] as u16 - 1),
                (pb::COEFS + 4 * (i as u32 + 1) + 2, 2048),
                (pb::YN1, ADPCM_LIVE_YN[i][0] as u16),
                (pb::YN2, ADPCM_LIVE_YN[i][1] as u16),
                (pb::VOL_ENV, 0x4800),
            ] {
                system.mem.write_u16(dsp + field, value).unwrap();
            }
        }
        system.cpu.gpr[4..7].copy_from_slice(&[starts[i], 3 * full_samples, 2 * full_samples + 10]);
        run(system, SETTER, source, setter.len() as u64);
        assert_eq!(
            system.mem.read_u32(source + 0x1C),
            Ok(if adpcm { 0x43908 } else { 0x3800 })
        );
        assert_eq!(
            system.mem.read_u32(source + 0x28 + pb::LOOP_ADDR),
            Ok(next[i])
        );
        assert_eq!(
            system.mem.read_u32(source + 0x28 + pb::END_ADDR),
            Ok(end[i])
        );
        let image = &mut images[i];
        image.copy_from_slice(system.mem.ram(dsp, pb::SIZE).unwrap());
        image[pb::LOOPING as usize..pb::FORMAT as usize].copy_from_slice(&1u16.to_be_bytes());
        image[pb::LOOP_ADDR as usize..pb::END_ADDR as usize]
            .copy_from_slice(&next[i].to_be_bytes());
        image[pb::END_ADDR as usize..pb::CUR_ADDR as usize].copy_from_slice(&end[i].to_be_bytes());
        if adpcm {
            image[pb::IS_STREAM as usize..pb::IS_STREAM as usize + 2].fill(0);
            image[pb::VOL_ENV as usize..pb::LOOPING as usize].copy_from_slice(&[0x80, 0, 0, 0]);
            for (j, value) in E1_ACTIVE_ADPCM_HEAD[i].into_iter().enumerate() {
                let offset = pb::LOOP_PRED_SCALE + 2 * j as u32;
                assert_eq!(
                    system.mem.read_u16(source + 0x28 + offset),
                    Ok(value as u16)
                );
                let offset = offset as usize;
                image[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
            }
        }
    }
    let capture = |system: &System, successor: &[nw4r_stream::E1AxRingBatch]| {
        if adpcm {
            return system.capture_e1_active_adpcm_preemptive_loop_publication::<3>(
                file, &playing, &terminal, successor, GENERATION,
            );
        }
        system.capture_e1_active_pcm_preemptive_loop_publication::<3>(
            file, &playing, &terminal, successor, GENERATION,
        )
    };
    assert!(capture(system, &successor[..1]).is_none());
    successor.swap(0, 1);
    assert!(capture(system, &successor).is_none());
    successor.swap(0, 1);
    let matching = std::mem::replace(&mut successor[1], stale_singleton);
    assert!(capture(system, &successor).is_none());
    successor[1] = matching;
    let ax_voice = system.mem.read_u32(sources[2] + 0x14).unwrap();
    let track_voice = system.mem.read_u32(ax_voice + 0x3C).unwrap();
    let track = system.mem.read_u32(track_voice + 0x98).unwrap();
    system.mem.write_u32(track + 4, 0).unwrap();
    assert!(capture(system, &successor).is_none());
    assert_eq!(system.mem.read_u32(track + 4), Ok(0));
    system.mem.write_u32(track + 4, track_voice).unwrap();
    let last_head = tail.player + 0x844 + 2 * 0x34;
    if adpcm {
        let source_head = sources[2] + 0x28 + pb::LOOP_PRED_SCALE;
        let recent = E1_ACTIVE_ADPCM_HEAD[2][1] as u16;
        system.mem.write_u16(last_head + 2, recent ^ 1).unwrap();
        assert!(capture(system, &successor).is_none());
        system.mem.write_u16(source_head + 2, recent ^ 1).unwrap();
        assert!(capture(system, &successor).is_none());
        system.mem.write_u16(last_head + 2, recent).unwrap();
        assert!(capture(system, &successor).is_none());
        system.mem.write_u16(source_head + 2, recent).unwrap();
        let coefficient = pbs[2] + pb::COEFS + 14;
        system.mem.write_u16(coefficient, 2047).unwrap();
        assert!(capture(system, &successor).is_none());
        system.mem.write_u16(coefficient, 2048).unwrap();
    }
    let publication =
        capture(system, &successor).expect("preemptive loop for active pair and singleton");
    for ((source, dsp), image) in sources.into_iter().zip(pbs).zip(&images) {
        run(
            system,
            SERVICE,
            source,
            (indexed_pb.len() + service.len()) as u64,
        );
        assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(image.as_slice()));
    }
    let published = system
        .verify_e1_ax_published(&publication, GENERATION)
        .unwrap();
    assert_eq!(published.parameter_blocks(), pbs);
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    let steps = system.steps;
    let refill_receipts = resume.then(|| {
        let refill = nw4r_stream::E1StreamRefill {
            slot: 0,
            offset: prior.offset,
            ..tail
        };
        let save = [0x8904_0000, 0xB103_0000];
        let publish = [
            0xA104_0000,
            0xB103_084A,
            0xA104_0002,
            0xB103_087E,
            0xA104_0004,
            0xB103_08B2,
            0x3900_0001,
            0x9903_010C,
        ];
        for (entry, words) in [
            (SAVE_PREDICTOR, save.as_slice()),
            (PUBLISH_PREDICTORS, &publish),
        ] {
            for (i, &word) in words.iter().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
        let mut receipts = [0, 2].map(|first| {
            let batch = capture_batch(system, refill, first);
            let count = if first == 0 { 2 } else { 1 };
            for i in 0..count {
                system.cpu.gpr[4] = 0x8041_2FA0 + 32 * i;
                run(
                    system,
                    SAVE_PREDICTOR,
                    PREDICTORS + 2 * (first as u32 + i),
                    save.len() as u64,
                );
            }
            assert_eq!(system.mem.read_u16(tail.player + 0x10B), Ok(0));
            batch
        });
        let verify = |system: &System, receipts: &[nw4r_stream::E1AxRingBatch]| {
            system
                .verify_e1_active_adpcm_refill(file, receipts, GENERATION)
                .is_some()
        };
        assert!(!verify(system, &receipts));
        let rebound = system
            .capture_e1_ax_ring_batch(file, refill, 2, GENERATION + 1, &sources[2..])
            .unwrap();
        system.cpu.gpr[4] = PREDICTORS;
        run(
            system,
            PUBLISH_PREDICTORS,
            tail.player,
            publish.len() as u64,
        );
        assert_eq!(system.mem.read_u16(tail.player + 0x10B), Ok(1));
        for (i, head) in E1_ACTIVE_ADPCM_HEAD[..3].iter().enumerate() {
            assert_eq!(
                system.mem.read_u16(tail.player + 0x84A + 0x34 * i as u32),
                Ok(head[0] as u16 - 1)
            );
        }
        assert!(!verify(system, &receipts[..1]));
        receipts.swap(0, 1);
        assert!(!verify(system, &receipts));
        receipts.swap(0, 1);
        let late = system
            .capture_e1_ax_ring_batch(file, refill, 2, GENERATION, &sources[2..])
            .unwrap();
        let matching = std::mem::replace(&mut receipts[1], late);
        assert!(!verify(system, &receipts));
        receipts[1] = rebound;
        assert!(!verify(system, &receipts));
        receipts[1] = matching;
        let third = tail.player + 0x84A + 2 * 0x34;
        let predictor = E1_ACTIVE_ADPCM_HEAD[2][0] as u16 - 1;
        system.mem.write_u16(third, predictor ^ 1).unwrap();
        assert!(!verify(system, &receipts));
        system.mem.write_u16(third, predictor).unwrap();
        receipts
    });
    let refill = refill_receipts.as_ref().map(|receipts| {
        system
            .verify_e1_active_adpcm_refill(file, receipts, GENERATION)
            .expect("all slot-zero copy receipts precede the pending predictors")
    });
    // The authored predictor has only YN2 at unity. The first two old
    // samples and ten terminal samples use scale 1; the successor reloads
    // HEAD and doubles the residual using its scale-2 header.
    let decoded: [[i16; 76]; 3] = std::array::from_fn(|channel| {
        let mut samples = [0; 76];
        samples[..4].copy_from_slice(&SEEDS[channel]);
        let [mut recent, mut previous] = ADPCM_LIVE_YN[channel];
        for (i, sample) in samples.iter_mut().enumerate().skip(4) {
            let residual = match i {
                4..=5 => E1_ACTIVE_ADPCM_RESIDUALS[1][channel],
                6..=15 => E1_ACTIVE_ADPCM_RESIDUALS[2][channel],
                72.. if resume => E1_ACTIVE_ADPCM_RESIDUALS[1][channel],
                _ => {
                    if i == 16 {
                        [_, recent, previous] = E1_ACTIVE_ADPCM_HEAD[channel];
                    }
                    2 * E1_ACTIVE_ADPCM_RESIDUALS[0][channel]
                }
            };
            *sample = previous + residual;
            previous = recent;
            recent = *sample;
        }
        samples
    });
    let input = |channel: usize, i| match i {
        _ if adpcm => decoded[channel][i],
        0..=3 => SEEDS[channel][i],
        4..=5 => E1_ACTIVE_PCM_PRIOR[channel][i % 2],
        6..=15 => E1_ACTIVE_PCM_TERMINAL[channel][i % 2],
        _ => E1_ACTIVE_PCM_SUCCESSOR[channel][i % 2],
    };
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let mut played = Vec::new();
    let resume_base = starts.map(|start| 2 * (start & 0x1FFF_FFFF) + 2);
    let mut play_block =
        |system: &mut System, proof: &nw4r_stream::VerifiedE1AxPublication<'_, 3>, block: usize| {
            let deadline = start + block as u64 * AX_TEST_PERIOD;
            if block != 0 {
                advance_ax_test_clock(system, deadline);
            }
            played.extend(play_ax_ppc_dma_block_at(system, deadline));
            assert_eq!(
                system.hw.borrow().dsp.ax.native_fixed_src1_blocks(),
                3 * (block + 1) as u64
            );
            assert!(!system.verify_e1_ax_readback(proof, GENERATION));
            let (followed, phase) = if resume {
                ([12, 40, 4][block], PHASE)
            } else {
                [(1, 0xC000), (15, PHASE)][block]
            };
            for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
                run(
                    system,
                    READBACK,
                    source,
                    (indexed_pb.len() + readback.len()) as u64,
                );
                let cursor = if resume && block == 2 {
                    resume_base[i] + followed
                } else {
                    next[i] + followed + if !resume && adpcm && block == 1 { 2 } else { 0 }
                };
                assert_eq!(system.mem.read_u32(source + 0xA2), Ok(cursor));
                assert_eq!(
                    system.mem.read_u32(dsp + pb::END_ADDR),
                    Ok(if resume && block > 0 {
                        next[i] + 61
                    } else {
                        end[i]
                    })
                );
                assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(phase));
                let (predictor, recent, previous) = if adpcm {
                    let [predictor, head_recent, _] = E1_ACTIVE_ADPCM_HEAD[i];
                    if resume {
                        let sample = (block + 1) * 24 + 3;
                        (
                            predictor - i16::from(block == 2),
                            decoded[i][sample],
                            decoded[i][sample - 1],
                        )
                    } else if block == 0 {
                        (predictor, decoded[i][16], head_recent)
                    } else {
                        (predictor, decoded[i][30], decoded[i][29])
                    }
                } else {
                    let previous = if block == 0 {
                        E1_ACTIVE_PCM_TERMINAL[i][1]
                    } else {
                        E1_ACTIVE_PCM_SUCCESSOR[i][1]
                    };
                    (0x13, E1_ACTIVE_PCM_SUCCESSOR[i][0], previous)
                };
                assert_eq!(
                    system.mem.read_u16(dsp + pb::PRED_SCALE),
                    Ok(predictor as u16)
                );
                assert_eq!(system.mem.read_u16(dsp + pb::YN1), Ok(recent as u16));
                assert_eq!(system.mem.read_u16(dsp + pb::YN2), Ok(previous as u16));
            }
            assert!(system.verify_e1_ax_readback(proof, GENERATION));
        };
    play_block(system, &published, 0);
    if let Some(refill) = refill {
        let advance = [
            0x8103_0140,
            0x9103_013C, // File row wraps to the loop block.
            0x8103_0138,
            0x3908_0001,
            0x9103_0138, // Advance to last physical slot.
            0x8103_0110,
            0x3908_0001,
            0x9103_0110, // Loop count.
        ];
        let consume = [0x9803_010B, 0x9803_010C];
        for (entry, words) in [
            (ADVANCE_PLAYER, advance.as_slice()),
            (CONSUME_PENDING, &consume),
        ] {
            for (i, &word) in words.iter().enumerate() {
                system.mem.write_u32(entry + 4 * i as u32, word).unwrap();
            }
        }
        system
            .mem
            .write_u32(tail.player + 0x138, tail.slot)
            .unwrap();
        system
            .mem
            .write_u32(tail.player + 0x13C, tail.slot)
            .unwrap();
        run(system, ADVANCE_PLAYER, tail.player, advance.len() as u64);
        assert_eq!(system.mem.read_u32(tail.player + 0x138), Ok(3));
        assert_eq!(system.mem.read_u32(tail.player + 0x13C), Ok(0));
        assert_eq!(system.mem.read_u32(tail.player + 0x110), Ok(1));
        for (i, source) in sources.into_iter().enumerate() {
            let owner = system.mem.read_u32(source + 0x14).unwrap();
            let voice = system.mem.read_u32(owner + 0x3C).unwrap();
            let track = system.mem.read_u32(voice + 0x98).unwrap();
            system.cpu.gpr[4..7].copy_from_slice(&[starts[i], 0, 4 * full_samples]);
            system.cpu.gpr[7] = track + 0x10;
            system.cpu.gpr[8] = tail.player;
            system.cpu.gpr[9] = (i % 2) as u32;
            run(system, RESUME_SETTER, source, resume_setter.len() as u64);
            let pb = source + 0x28;
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x43908));
            assert_eq!(system.mem.read_u32(pb + pb::LOOP_ADDR), Ok(resume_base[i]));
            assert_eq!(system.mem.read_u32(pb + pb::END_ADDR), Ok(next[i] + 61));
            assert_eq!(system.mem.read_u16(pb + pb::IS_STREAM), Ok(1));
            assert_eq!(
                system.mem.read_u16(pb + pb::LOOP_PRED_SCALE),
                Ok(E1_ACTIVE_ADPCM_HEAD[i][0] as u16 - 1)
            );
            assert_eq!(system.mem.read_u32(pb + pb::LOOP_YN1), Ok(0));
        }
        run(system, CONSUME_PENDING, tail.player, consume.len() as u64);
        assert_eq!(system.mem.read_u16(tail.player + 0x10B), Ok(0));
        let capture = |system: &System, generation| {
            system.capture_e1_active_adpcm_stream_resume_publication(
                file, &published, &refill, generation,
            )
        };
        assert!(capture(system, GENERATION + 1).is_none());
        for (address, wrong) in [
            (tail.player + 0x10B, 1),
            (
                tail.player + 0x84A + 2 * 0x34,
                E1_ACTIVE_ADPCM_HEAD[2][0] as u16,
            ),
            (sources[2] + 0x28 + pb::LOOP_YN2, 1),
            (
                pbs[2] + pb::LOOP_PRED_SCALE,
                E1_ACTIVE_ADPCM_HEAD[2][0] as u16 - 1,
            ),
        ] {
            let original = system.mem.read_u16(address).unwrap();
            system.mem.write_u16(address, wrong).unwrap();
            assert!(capture(system, GENERATION).is_none());
            assert_eq!(system.mem.read_u16(address), Ok(wrong));
            system.mem.write_u16(address, original).unwrap();
        }
        let stale_last = starts[2] + 3 * 32 + 31;
        let last_byte = system.mem.read_u8(stale_last).unwrap();
        system.mem.write_u8(stale_last, last_byte ^ 1).unwrap();
        assert!(capture(system, GENERATION).is_none());
        system.mem.write_u8(stale_last, last_byte).unwrap();
        let resume_publication = capture(system, GENERATION)
            .expect("active ADPCM row resumes streaming after the file wrap");
        for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
            let mut expected = system.mem.ram(dsp, pb::SIZE).unwrap().to_vec();
            for (offset, value) in [
                (pb::IS_STREAM, 1),
                (pb::VOL_ENV, 0x8000),
                (pb::VOL_ENV + 2, 0),
                (pb::LOOP_PRED_SCALE, E1_ACTIVE_ADPCM_HEAD[i][0] as u16 - 1),
                (pb::LOOP_YN1, 0),
                (pb::LOOP_YN2, 0),
            ] {
                let offset = offset as usize;
                expected[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
            }
            for (offset, value) in [
                (pb::LOOP_ADDR, resume_base[i]),
                (pb::END_ADDR, next[i] + 61),
            ] {
                let offset = offset as usize;
                expected[offset..offset + 4].copy_from_slice(&value.to_be_bytes());
            }
            run(
                system,
                SERVICE,
                source,
                (indexed_pb.len() + service.len()) as u64,
            );
            assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(expected.as_slice()));
        }
        let resumed = system
            .verify_e1_ax_published(&resume_publication, GENERATION)
            .unwrap();
        assert_eq!(resumed.parameter_blocks(), pbs);
        play_block(system, &resumed, 1);
        play_block(system, &resumed, 2);
        for address in [stale_last, starts[2] + 31] {
            let byte = system.mem.read_u8(address).unwrap();
            system.mem.write_u8(address, byte ^ 1).unwrap();
            assert!(!system.verify_e1_ax_readback(&resumed, GENERATION));
            system.mem.write_u8(address, byte).unwrap();
        }
        assert!(system.verify_e1_ax_readback(&resumed, GENERATION));
    } else {
        play_block(system, &published, 1);
    }
    assert_eq!(played.len(), if resume { 6 * FRAME } else { 4 * FRAME });
    if !resume {
        for slot in 1..=3 {
            let at = starts[2] + 32 * slot + 31;
            let original = system.mem.read_u8(at).unwrap();
            system.mem.write_u8(at, original ^ 1).unwrap();
            assert!(!system.verify_e1_ax_readback(&published, GENERATION));
            system.mem.write_u8(at, original).unwrap();
        }
        assert!(system.verify_e1_ax_readback(&published, GENERATION));
    }
    if adpcm && !resume {
        let predictor = E1_ACTIVE_ADPCM_HEAD[2][0] as u16;
        system.mem.write_u16(last_head, predictor ^ 1).unwrap();
        assert!(!system.verify_e1_ax_readback(&published, GENERATION));
        system.mem.write_u16(last_head, predictor).unwrap();
        assert!(system.verify_e1_ax_readback(&published, GENERATION));
    }
    for (i, frame) in played.as_chunks::<2>().0.iter().enumerate() {
        let position = i32::from(PHASE) + (i + 1) as i32 * ratio as i32;
        let sample = (position >> 16) as usize;
        let frac = position & 0xFFFF;
        let mixed_lanes: [i16; 3] = std::array::from_fn(|channel| {
            let first = i32::from(input(channel, sample));
            let second = i32::from(input(channel, sample + 1));
            (first + ((second - first) * frac).div_euclid(65536)) as i16
        });
        assert_eq!(
            *frame,
            [
                mixed_lanes[0] + mixed_lanes[2],
                mixed_lanes[1] + mixed_lanes[2]
            ],
            "frame {i}"
        );
    }
    (cpu.into_bytes(), steps, played)
}

fn assert_e1_loop_update(
    system: &mut System,
    file: &[u8],
    tail: nw4r_stream::E1StreamRefill,
    fd: u32,
    sources: [u32; 2],
    tail_pcm: [[i16; 2]; 2],
    mode: E1RingFixture,
) -> (Vec<u8>, u64, Vec<i16>) {
    use hw::ax::{FMT_ADPCM, FMT_PCM16, FRAME, pb};

    const GENERATION: u64 = 9;
    const PHASE: u16 = 0x4000;
    const SEEDS: [[i16; 2]; 4] = [[12, -21], [100, -200], [-1300, 1420], [3210, -4110]];
    const SETTER: u32 = ACTOR + 0x1000;
    const SERVICE: u32 = ACTOR + 0x1100;
    const READBACK: u32 = ACTOR + 0x1200;
    const HEAD_COPY: u32 = ACTOR + 0x1300;
    const REFILL_PREDICTOR: u32 = ACTOR + 0x1400;
    const RESUME: u32 = ACTOR + 0x1500;
    const HEAD_RAM: u32 = 0x8001_7800;
    const ADPCM_LIVE_YN: [[i16; 2]; 2] = [[300, -500], [-120, 70]];

    let pbs = [AX_TEST_PB, AX_TEST_PB + pb::SIZE as u32];
    let preemptive = tail.slot == 2;
    let resume = mode == E1RingFixture::GuestAdpcmResumeStream;
    let pcm_forward = mode == E1RingFixture::GuestPcmForwardLoop;
    // For three file rows and five allocated slots, E1 chooses a period of
    // four because (5 - 3) is not a multiple of the loop's three rows.
    let period = tail.slot + 1 + u32::from(resume || pcm_forward);
    let successor_slot = (tail.slot + 1) % period;
    let ratio: u32 = if pcm_forward {
        0x2400
    } else if preemptive {
        0x4000
    } else {
        0x2000
    };
    let starts = [0, 1].map(|i| system.mem.read_u32(tail.player + 0x818 + 0x34 * i).unwrap());
    let tail_buffers = starts.map(|buffer| buffer + 32 * tail.slot);
    let loop_buffers = starts.map(|buffer| buffer + 32 * successor_slot);
    let format = system.mem.read_u16(sources[0] + 0x28 + pb::FORMAT).unwrap();
    let adpcm = format == FMT_ADPCM;
    let unit = if format == FMT_PCM16 { 2 } else { 1 };
    let stride = if adpcm { 56 } else { 32 / unit };
    for (offset, value) in [
        (0xE8, stride),
        (0xF0, 10),
        (0x134, period),
        (0x138, tail.slot - 1),
        (0x13C, tail.slot - 1),
        (0x140, 0),
        (0x144, tail.slot),
    ] {
        system.mem.write_u32(tail.player + offset, value).unwrap();
    }
    system.mem.write_u8(tail.player + 0xC4, 1).unwrap();
    if adpcm {
        for (addr, word) in [
            (0x7020, 0x7100_0000),
            (0x7024, 0x180),
            (0x7028, (0x8000 + 0x40) / 4),
        ] {
            system.mem.write_u32(addr, word).unwrap();
        }
        assert_eq!(
            guest_ipc_request(system, 6, fd, &[0x71, 0x7020, 0x20, HEAD_RAM, 0x180]),
            1
        );
        let code = [
            0xA0A4_0000,
            0xB0A3_0000,
            0xA0A4_0002,
            0xB0A3_0002,
            0xA0A4_0004,
            0xB0A3_0004,
        ];
        for (i, word) in code.into_iter().enumerate() {
            system
                .mem
                .write_u32(HEAD_COPY + 4 * i as u32, word)
                .unwrap();
        }
        for channel in 0..2 {
            system.cpu.pc = HEAD_COPY;
            system.cpu.gpr[3] = tail.player + 0x844 + 0x34 * channel;
            system.cpu.gpr[4] = HEAD_RAM + (0xD0 + 0x28 - 0x40) + 0x38 * channel;
            system.run_slice(code.len() as u64, |_, _, _| true).unwrap();
        }
    }
    let loop_slot = nw4r_stream::E1StreamRefill {
        slot: successor_slot,
        offset: tail.offset - 64 * tail.slot,
        ..tail
    };
    run_e1_ring_copy_wait(system, file, loop_slot, None, loop_buffers, fd, 0);
    let successor = system
        .capture_e1_ax_ring_batch(file, loop_slot, 0, GENERATION, &sources)
        .unwrap();
    let playing_buffers = tail_buffers.map(|buffer| buffer - 32);
    let playing = preemptive.then(|| {
        let playing = nw4r_stream::E1StreamRefill {
            slot: tail.slot - 1,
            offset: tail.offset - 64,
            ..tail
        };
        run_e1_ring_copy_wait(system, file, playing, None, playing_buffers, fd, 0);
        system
            .capture_e1_ax_ring_batch(file, playing, 0, GENERATION, &sources)
            .unwrap()
    });
    run_e1_ring_copy_wait(system, file, tail, None, tail_buffers, fd, 0);
    let terminal = system
        .capture_e1_ax_ring_batch(file, tail, 0, GENERATION, &sources)
        .unwrap();
    let mut cpu = Snap::saver();
    system.cpu.snap(&mut cpu);
    let steps = system.steps;

    let write_ppc = |system: &mut System, address, code: &[u32]| {
        for (i, &word) in code.iter().enumerate() {
            system.mem.write_u32(address + 4 * i as u32, word).unwrap();
        }
    };
    let mut setter = vec![0x3C84_8000]; // SDK normalizes the cached base.
    if adpcm {
        setter.extend([0x5484_083C, 0x38C6_FFFF, 0x3940_000E]); // nibble base, end - 1, 14.
        for reg in [5, 6] {
            setter.extend([
                0x7D00_5396 | (reg << 16),               // divwu r8,sample,14
                0x7D28_51D6,                             // mullw r9,r8,14
                0x7D29_0050 | (reg << 11),               // subf r9,r9,sample
                0x5508_2036,                             // slwi r8,r8,4
                0x7C08_4A14 | (reg << 21),               // add sample,r8,r9
                0x7C04_0214 | (reg << 21) | (reg << 11), // add sample,r4,sample
                0x3800_0002 | (reg << 21) | (reg << 16), // addi sample,sample,2
            ]);
        }
    } else {
        if unit == 2 {
            setter.push(0x5484_F87E); // PCM16 shifts to words.
        }
        setter.extend([0x7CA4_2A14, 0x7CC4_3214, 0x38C6_FFFF]);
    }
    setter.extend([
        0x54A8_843E,
        0xB103_009A,
        0xB0A3_009C,
        0x54C8_843E,
        0xB103_009E,
        0xB0C3_00A0,
        0x3900_0001,
        0xB103_0096, // SetLoopFlag.
        0x3900_3800,
        0x9103_001C, // The three setters' dirty bits.
    ]);
    if adpcm {
        setter.extend([
            0x8103_0014,
            0xB163_003A,
            0x8128_0004,
            0x6129_0008, // SetVoiceType.
            0xA147_0000,
            0xB143_00DC,
            0xA147_0002,
            0xB143_00DE,
            0xA147_0004,
            0xB143_00E0,
            0x6529_0004,
            0x9128_0004, // SetAdpcmLoop copies the cached HEAD triple.
            0xA148_0008,
            0xB143_0092,
            0xB003_0094, // Equal Sync envelope endpoints.
            0x5529_05EA,
            0x6129_0100,
            0x8143_001C,
            0x7D4A_4B78,
            0x9143_001C,
            0x9008_0004,
        ]);
    }
    write_ppc(system, SETTER, &setter);
    let indexed_pb = [0x808D_AF88, 0x80A3_0018, 0x1CA5_0140, 0x7C84_2A14];
    let mut service = indexed_pb.to_vec();
    service.extend([0xA0C4_0010, 0xB0C3_0038]); // DSP RUNNING readback.
    if adpcm {
        service.extend([
            0xA0C3_003A,
            0xB0C4_0012, // Stream to normal voice type.
            0xA0C3_0092,
            0xB0C4_006A,
            0xA0C3_0094,
            0xB0C4_006C, // Sync envelope.
        ]);
    }
    service.extend([
        0xA0C3_0096,
        0xB0C4_006E, // LOOPING.
        0x80C3_009A,
        0x90C4_0072, // LOOP_ADDR.
        0x80C3_009E,
        0x90C4_0076, // Inclusive END_ADDR.
        0x80C4_007A,
        0x90C3_00A2, // DSP live cursor readback.
    ]);
    if adpcm {
        service.extend([
            0xA0C3_00DC,
            0xB0C4_00B4,
            0xA0C3_00DE,
            0xB0C4_00B6,
            0xA0C3_00E0,
            0xB0C4_00B8,
        ]);
    }
    service.push(0x9003_001C); // Service loop clears the flags.
    write_ppc(system, SERVICE, &service);
    let mut readback = indexed_pb.to_vec();
    for (src, dst) in [(0x10, 0x38), (0x6A, 0x92), (0x7A, 0xA2), (0x7C, 0xA4)] {
        readback.extend([0xA0C4_0000 | src, 0xB0C3_0000 | dst]);
    }
    write_ppc(system, READBACK, &readback);
    let run = |system: &mut System, address, source, len: usize| {
        system.cpu.pc = address;
        system.cpu.gpr[0] = 0;
        system.cpu.gpr[3] = source;
        system.run_slice(len as u64, |_, _, _| true).unwrap();
    };
    let source_address = |buffer| {
        let physical = buffer & 0x1FFF_FFFF;
        if adpcm { physical * 2 } else { physical / unit }
    };
    let terminal_end =
        tail_buffers.map(|buffer| source_address(buffer) + if adpcm { 11 } else { 9 });
    let current = terminal_end.map(|end| {
        end - if adpcm {
            13
        } else if preemptive {
            11
        } else {
            1
        }
    });
    let next = loop_buffers.map(|buffer| source_address(buffer) + if adpcm { 2 } else { 0 });
    let mut expected = [[0; pb::SIZE]; 2];
    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        let p = source + 0x28;
        let live = &mut expected[i];
        live.copy_from_slice(system.mem.ram(p, pb::SIZE).unwrap());
        system
            .mem
            .ram_mut(dsp, pb::SIZE)
            .unwrap()
            .copy_from_slice(live);
        for (offset, value) in [
            (pb::CUR_ADDR, current[i]),
            (
                pb::END_ADDR,
                if adpcm {
                    source_address(starts[i]) + 64 * period - 1
                } else if pcm_forward {
                    source_address(starts[i]) + stride * period - 1
                } else {
                    terminal_end[i] + stride - 10
                },
            ),
            (pb::RATIO, ratio),
        ] {
            system.mem.write_u32(dsp + offset, value).unwrap();
        }
        for (offset, value) in [
            (pb::IS_STREAM, 1),
            (pb::SRC_TYPE, 1),
            (pb::FRAC, PHASE),
            (pb::PRED_SCALE, 0x31),
            (pb::LOOP_PRED_SCALE, 0x13),
            (pb::YN1, 0x2345),
            (pb::YN2, 0x6789),
        ] {
            system.mem.write_u16(dsp + offset, value).unwrap();
        }
        for (j, sample) in SEEDS.into_iter().enumerate() {
            system
                .mem
                .write_u16(dsp + pb::LAST_SAMPLES + 2 * j as u32, sample[i] as u16)
                .unwrap();
        }
        if adpcm {
            let owner = system.mem.read_u32(source + 0x14).unwrap();
            system.mem.write_u16(owner + 8, 0x8000).unwrap();
            system.mem.write_u16(owner + 0xE, 0x8000).unwrap();
            system.mem.write_u16(dsp + pb::VOL_ENV, 0x4800).unwrap();
            system
                .mem
                .write_u16(dsp + pb::PRED_SCALE, E1_ADPCM_LOOP_HEAD[i][0] as u16 - 1)
                .unwrap();
            system
                .mem
                .write_u16(dsp + pb::YN1, ADPCM_LIVE_YN[0][i] as u16)
                .unwrap();
            system
                .mem
                .write_u16(dsp + pb::YN2, ADPCM_LIVE_YN[1][i] as u16)
                .unwrap();
            system
                .mem
                .write_u16(dsp + pb::COEFS + 4 * (i as u32 + 1) + 2, 2048)
                .unwrap();
            system.cpu.gpr[7] = tail.player + 0x844 + 0x34 * i as u32;
        }
        system.mem.write_u32(source + 0x1C, 0).unwrap();
        system.mem.write_u16(p + pb::RUNNING, 0).unwrap();
        system.cpu.gpr[4..7].copy_from_slice(&[
            starts[i],
            successor_slot * stride,
            tail.slot * stride + 10,
        ]);
        system.cpu.gpr[11] = 0;
        run(system, SETTER, source, setter.len());
        assert_eq!(
            system.mem.read_u32(source + 0x1C),
            Ok(if adpcm { 0x43908 } else { 0x3800 })
        );
        assert_eq!(system.mem.read_u32(p + pb::LOOP_ADDR), Ok(next[i]));
        assert_eq!(system.mem.read_u32(p + pb::END_ADDR), Ok(terminal_end[i]));
        live.copy_from_slice(system.mem.ram(dsp, pb::SIZE).unwrap());
        live[pb::LOOPING as usize..pb::FORMAT as usize].copy_from_slice(&1u16.to_be_bytes());
        live[pb::LOOP_ADDR as usize..pb::END_ADDR as usize].copy_from_slice(&next[i].to_be_bytes());
        live[pb::END_ADDR as usize..pb::CUR_ADDR as usize]
            .copy_from_slice(&terminal_end[i].to_be_bytes());
        if adpcm {
            live[pb::IS_STREAM as usize..pb::IS_STREAM as usize + 2].fill(0);
            live[pb::VOL_ENV as usize..pb::LOOPING as usize].copy_from_slice(&[0x80, 0, 0, 0]);
            for (j, value) in E1_ADPCM_LOOP_HEAD[i].into_iter().enumerate() {
                let offset = pb::LOOP_PRED_SCALE as usize + 2 * j;
                live[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
            }
        }
    }
    let capture = |system: &System| {
        if adpcm {
            system.capture_e1_adpcm_preemptive_loop_publication(
                file,
                playing.as_ref().unwrap(),
                &terminal,
                &successor,
                GENERATION,
            )
        } else if let Some(playing) = &playing {
            system.capture_e1_pcm_preemptive_loop_publication(
                file, playing, &terminal, &successor, GENERATION,
            )
        } else {
            system.capture_e1_pcm_loop_publication(file, &terminal, &successor, GENERATION)
        }
    };
    for (address, wrong) in [
        (sources[1] + 0x1C, 0x3900),
        (pbs[0] + pb::CUR_ADDR, terminal_end[0] + 1),
        (tail.player + 0x134, period + 2),
    ] {
        let original = system.mem.read_u32(address).unwrap();
        system.mem.write_u32(address, wrong).unwrap();
        assert!(capture(system).is_none());
        assert_eq!(system.mem.read_u32(address), Ok(wrong));
        system.mem.write_u32(address, original).unwrap();
    }
    let changed = loop_buffers[0] + 31;
    let byte = system.mem.read_u8(changed).unwrap();
    system.mem.write_u8(changed, byte ^ 1).unwrap();
    assert!(capture(system).is_none());
    assert_eq!(system.mem.read_u8(changed), Ok(byte ^ 1));
    system.mem.write_u8(changed, byte).unwrap();
    if preemptive {
        assert!(
            system
                .capture_e1_pcm_loop_publication(file, &terminal, &successor, GENERATION)
                .is_none()
        );
        for (address, wrong) in [
            (tail.player + 0x138, 0),
            (tail.player + 0x13C, tail.slot),
            (pbs[0] + pb::CUR_ADDR, terminal_end[0]),
        ] {
            let original = system.mem.read_u32(address).unwrap();
            system.mem.write_u32(address, wrong).unwrap();
            assert!(capture(system).is_none());
            system.mem.write_u32(address, original).unwrap();
        }
        let stale = playing_buffers[0];
        let original = system.mem.read_u8(stale).unwrap();
        system.mem.write_u8(stale, original ^ 1).unwrap();
        assert!(capture(system).is_none());
        system.mem.write_u8(stale, original).unwrap();
    }
    let cached_head = tail.player + 0x844 + 0x34;
    if adpcm {
        let source_head = sources[1] + 0x28 + pb::LOOP_PRED_SCALE;
        let predictor = E1_ADPCM_LOOP_HEAD[1][0] as u16;
        let contradictory_predictor = predictor - 1;
        system
            .mem
            .write_u16(cached_head, contradictory_predictor)
            .unwrap();
        assert!(capture(system).is_none(), "the cached HEAD is stale");
        system
            .mem
            .write_u16(source_head, contradictory_predictor)
            .unwrap();
        assert!(
            capture(system).is_none(),
            "matching player and VPB still contradict the mounted HEAD"
        );
        assert_eq!(
            system.mem.read_u16(source_head),
            Ok(contradictory_predictor)
        );
        system.mem.write_u16(cached_head, predictor).unwrap();
        assert!(
            capture(system).is_none(),
            "the source VPB contradicts the mounted HEAD"
        );
        system.mem.write_u16(source_head, predictor).unwrap();
    }
    let publication =
        capture(system).expect("partial loop publication uses the completed successor slot");
    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        run(system, SERVICE, source, service.len());
        assert_eq!(system.mem.ram(dsp, pb::SIZE), Some(expected[i].as_slice()));
        assert_eq!(system.mem.read_u16(source + 0x38), Ok(1));
        assert_eq!(system.mem.read_u32(source + 0xA2), Ok(current[i]));
    }
    let published = system
        .verify_e1_stereo_ax_published(&publication, GENERATION)
        .unwrap();
    if adpcm {
        let history = system.mem.read_u16(cached_head + 4).unwrap();
        system.mem.write_u16(cached_head + 4, history ^ 1).unwrap();
        assert!(
            system
                .verify_e1_stereo_ax_published(&publication, GENERATION)
                .is_none()
        );
        system.mem.write_u16(cached_head + 4, history).unwrap();
    }
    if preemptive {
        let stale = playing_buffers[0];
        let original = system.mem.read_u8(stale).unwrap();
        system.mem.write_u8(stale, original ^ 1).unwrap();
        assert!(
            system
                .verify_e1_stereo_ax_published(&publication, GENERATION)
                .is_none()
        );
        system.mem.write_u8(stale, original).unwrap();
    }
    // Change an unconsumed byte in the successor. A declined witness leaves
    // ordinary guest mailbox playback in control.
    system.mem.write_u8(changed, byte ^ 1).unwrap();
    assert!(
        system
            .verify_e1_stereo_ax_published(&publication, GENERATION)
            .is_none()
    );

    let resumed_refill = resume.then(|| {
        let refill = nw4r_stream::E1StreamRefill {
            slot: 0,
            offset: loop_slot.offset + 64,
            ..loop_slot
        };
        run_e1_ring_copy_wait(system, file, refill, None, starts, fd, 0);
        let without_update = system
            .capture_e1_ax_ring_batch(file, refill, 0, GENERATION, &sources)
            .unwrap();
        let code = [
            0x2C09_0000,
            0x4182_001C, // Check the LoadStreamData r9 update flag.
            0x8904_0000,
            0x8924_0020, // Per-channel first bytes in staging.
            0xB103_084A,
            0xB123_087E, // Save both predictors before setting pending.
            0x3900_0001,
            0x9903_010C,
        ];
        write_ppc(system, REFILL_PREDICTOR, &code);
        system.cpu.gpr[4] = 0x8041_2FA0;
        system.cpu.gpr[9] = 1;
        run(system, REFILL_PREDICTOR, tail.player, code.len());
        assert_eq!(system.mem.read_u8(tail.player + 0x10B), Ok(0));
        assert_eq!(system.mem.read_u8(tail.player + 0x10C), Ok(1));
        assert_eq!(system.mem.read_u16(tail.player + 0x84A), Ok(0x10));
        assert_eq!(system.mem.read_u16(tail.player + 0x87E), Ok(0x20));
        let captured = system
            .capture_e1_ax_ring_batch(file, refill, 0, GENERATION, &sources)
            .unwrap();
        (captured, without_update)
    });
    system.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    let start = system.cpu.cycles + 32;
    start_ax_ppc_dma_at(system, start);
    let mut played = play_ax_ppc_dma_block_at(system, start);
    let mut input_pcm = SEEDS.to_vec();
    if adpcm {
        // Each sample adds the residual to YN2. The prior and terminal
        // slots use scale 1, then the wrapped HEAD histories use scale 2.
        input_pcm.extend([[-118, 67], [302, -503]]);
        for n in 1..=5 {
            input_pcm.extend([[-118 - n, 67 + 4 * n], [302 - n, -503 + 4 * n]]);
        }
        let head_pairs = if resume { 28 } else { 6 };
        for n in 1..=head_pairs {
            input_pcm.extend([[-20 + 6 * n, 30 - 4 * n], [100 + 6 * n, -150 - 4 * n]]);
        }
        if resume {
            // The slot-zero frame uses scale 1 and the previous slot's
            // final YNs (148, 268 on L and -82, -262 on R) at the wrap.
            input_pcm.extend([[150, -85], [270, -265], [152, -88], [272, -268]]);
        }
    } else if preemptive {
        input_pcm.extend(E1_PCM_PRE_LOOP);
    }
    if !adpcm {
        input_pcm.extend(
            tail_pcm
                .into_iter()
                .cycle()
                .take(if preemptive { 10 } else { 2 }),
        );
    }
    let sample = |i: usize, channel| {
        let frame = input_pcm.get(i).copied().unwrap_or_else(|| {
            assert!(!adpcm);
            E1_PCM_LOOP_HEAD[(i - input_pcm.len()) % 2]
        });
        i32::from(frame[channel])
    };
    let expected_sample = |i| {
        let position = usize::from(PHASE) + (i + 1) * ratio as usize;
        let input = position >> 16;
        let fraction = (position & 0xFFFF) as i32;
        std::array::from_fn(|channel| {
            let sum =
                sample(input, channel) * (65536 - fraction) + sample(input + 1, channel) * fraction;
            sum.div_euclid(65536) as i16
        })
    };
    for (i, frame) in played.as_chunks::<2>().0.iter().enumerate() {
        assert_eq!(*frame, expected_sample(i), "frame {i}");
    }
    assert_eq!(played.len(), 2 * FRAME);
    assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 2);
    assert!(!system.verify_e1_stereo_ax_readback(&published, GENERATION));
    for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
        run(system, READBACK, source, readback.len());
        let followed = if pcm_forward {
            1
        } else if preemptive {
            12
        } else {
            10
        };
        assert_eq!(system.mem.read_u32(source + 0xA2), Ok(next[i] + followed));
        assert_eq!(
            system.mem.read_u16(dsp + pb::FRAC),
            Ok(if pcm_forward { 0xC000 } else { PHASE })
        );
        let (predictor, recent, previous) = if adpcm {
            (E1_ADPCM_LOOP_HEAD[i][0] as u16, [136, -174][i], [16, 6][i])
        } else if pcm_forward {
            (0x13, E1_PCM_LOOP_HEAD[0][i], tail_pcm[1][i])
        } else {
            (0x13, E1_PCM_LOOP_HEAD[1][i], E1_PCM_LOOP_HEAD[0][i])
        };
        assert_eq!(system.mem.read_u16(dsp + pb::PRED_SCALE), Ok(predictor));
        assert_eq!(system.mem.read_u16(dsp + pb::YN1), Ok(recent as u16));
        assert_eq!(system.mem.read_u16(dsp + pb::YN2), Ok(previous as u16));
    }
    assert!(!system.verify_e1_stereo_ax_readback(&published, GENERATION));
    system.mem.write_u8(changed, byte).unwrap();
    assert!(system.verify_e1_stereo_ax_readback(&published, GENERATION));
    if preemptive {
        let stale = playing_buffers[0];
        let original = system.mem.read_u8(stale).unwrap();
        system.mem.write_u8(stale, original ^ 1).unwrap();
        assert!(!system.verify_e1_stereo_ax_readback(&published, GENERATION));
        system.mem.write_u8(stale, original).unwrap();
    }
    if pcm_forward {
        // Keep END at the prior terminal for one more period. The current
        // cursor is already in the forward successor and advances there.
        advance_ax_test_clock(system, start + AX_TEST_PERIOD);
        played.extend(play_ax_ppc_dma_block_at(system, start + AX_TEST_PERIOD));
        assert_eq!(played.len(), 4 * FRAME);
        assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 4);
        for (i, frame) in played.as_chunks::<2>().0.iter().enumerate().skip(FRAME) {
            assert_eq!(*frame, expected_sample(i), "forward PCM frame {i}");
        }
        assert!(!system.verify_e1_stereo_ax_readback(&published, GENERATION));
        for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
            run(system, READBACK, source, readback.len());
            assert_eq!(system.mem.read_u32(source + 0xA2), Ok(next[i] + 15));
            assert_eq!(system.mem.read_u32(dsp + pb::END_ADDR), Ok(terminal_end[i]));
            assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(PHASE));
            assert_eq!(system.mem.read_u16(dsp + pb::PRED_SCALE), Ok(0x13));
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN1),
                Ok(E1_PCM_LOOP_HEAD[0][i] as u16)
            );
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN2),
                Ok(E1_PCM_LOOP_HEAD[1][i] as u16)
            );
        }
        assert!(system.verify_e1_stereo_ax_readback(&published, GENERATION));
    }
    if let Some((refill, without_update)) = resumed_refill {
        let key = HEAD_RAM + 0x200;
        let advance = [
            0x8103_0140,
            0x9103_013C, // File row wraps to the HEAD loop block.
            0x8103_0138,
            0x3908_0001,
            0x9103_0138, // Column advances to the last slot.
            0x8103_0110,
            0x3908_0001,
            0x9103_0110, // File loop count.
            0xA103_084A,
            0xB104_0000,
            0xB004_0002,
            0xB004_0004,
            0xA103_087E,
            0xB104_0006,
            0xB004_0008,
            0xB004_000A,
            0x9803_010B,
            0x9803_010C, // Pending refill consumed.
        ];
        write_ppc(system, RESUME, &advance);
        system
            .mem
            .write_u32(tail.player + 0x138, tail.slot)
            .unwrap();
        system
            .mem
            .write_u32(tail.player + 0x13C, tail.slot)
            .unwrap();
        system.cpu.gpr[4] = key;
        run(system, RESUME, tail.player, advance.len());
        assert_eq!(system.mem.read_u32(tail.player + 0x138), Ok(3));
        assert_eq!(system.mem.read_u32(tail.player + 0x13C), Ok(0));
        assert_eq!(system.mem.read_u32(tail.player + 0x110), Ok(1));
        assert_eq!(system.mem.read_u16(tail.player + 0x10B), Ok(0));
        let resume_windows = starts.map(|buffer| source_address(buffer) + 2);
        for (i, source) in sources.into_iter().enumerate() {
            system.cpu.gpr[4..7].copy_from_slice(&[starts[i], 0, period * stride]);
            system.cpu.gpr[7] = key + 6 * i as u32;
            system.cpu.gpr[11] = 1;
            run(system, SETTER, source, setter.len());
            let p = source + 0x28;
            assert_eq!(system.mem.read_u32(source + 0x1C), Ok(0x43908));
            assert_eq!(
                system.mem.read_u32(p + pb::LOOP_ADDR),
                Ok(resume_windows[i])
            );
            assert_eq!(system.mem.read_u32(p + pb::END_ADDR), Ok(next[i] + 61));
            assert_eq!(system.mem.read_u16(p + pb::IS_STREAM), Ok(1));
            assert_eq!(
                system.mem.read_u16(p + pb::LOOP_PRED_SCALE),
                Ok([0x10, 0x20][i])
            );
            assert_eq!(system.mem.read_u32(p + pb::LOOP_YN1), Ok(0));
        }
        let capture = |system: &System, refill, generation| {
            system.capture_e1_adpcm_stream_resume_publication(file, &published, refill, generation)
        };
        assert!(capture(system, &without_update, GENERATION).is_none());
        assert!(capture(system, &refill, GENERATION + 1).is_none());
        for (addr, wrong) in [
            (tail.player + 0x87E, 0x21),
            (sources[1] + 0x28 + pb::LOOP_YN2, 1),
            (pbs[1] + pb::LOOP_PRED_SCALE, 0x20),
        ] {
            let original = system.mem.read_u16(addr).unwrap();
            system.mem.write_u16(addr, wrong).unwrap();
            assert!(capture(system, &refill, GENERATION).is_none());
            assert_eq!(system.mem.read_u16(addr), Ok(wrong));
            system.mem.write_u16(addr, original).unwrap();
        }
        let resume_publication = capture(system, &refill, GENERATION)
            .expect("ADPCM return to streaming after a verified file wrap");
        for (source, dsp) in sources.into_iter().zip(pbs) {
            let state = dsp + pb::PRED_SCALE;
            let len = (pb::LOOP_PRED_SCALE - pb::PRED_SCALE) as usize;
            let live = system.mem.ram(state, len).unwrap().to_vec();
            run(system, SERVICE, source, service.len());
            assert_eq!(system.mem.ram(state, len), Some(live.as_slice()));
        }
        let resumed = system
            .verify_e1_stereo_ax_published(&resume_publication, GENERATION)
            .unwrap();
        let stale = starts[1] + 31;
        let byte = system.mem.read_u8(stale).unwrap();
        system.mem.write_u8(stale, byte ^ 1).unwrap();
        assert!(!system.verify_e1_stereo_ax_readback(&resumed, GENERATION));
        assert!(
            system
                .verify_e1_stereo_ax_published(&resume_publication, GENERATION)
                .is_none()
        );
        system.mem.write_u8(stale, byte).unwrap();

        advance_ax_test_clock(system, start + AX_TEST_PERIOD);
        played.extend(play_ax_ppc_dma_block_at(system, start + AX_TEST_PERIOD));
        for (i, dsp) in pbs.into_iter().enumerate() {
            let address = next[i] + 36 + 2 * (36 / 14);
            assert_eq!(system.mem.read_u32(dsp + pb::CUR_ADDR), Ok(address));
        }
        played.extend(play_ax_ppc_dma_block_at(system, start + 2 * AX_TEST_PERIOD));
        assert_eq!(played.len(), 6 * FRAME);
        for (i, frame) in played.as_chunks::<2>().0.iter().enumerate().skip(FRAME) {
            assert_eq!(*frame, expected_sample(i), "frame {i}");
        }
        assert_eq!(system.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 6);
        for (i, (source, dsp)) in sources.into_iter().zip(pbs).enumerate() {
            run(system, READBACK, source, readback.len());
            assert_eq!(
                system.mem.read_u32(source + 0xA2),
                Ok(resume_windows[i] + 4)
            );
            assert_eq!(system.mem.read_u16(dsp + pb::FRAC), Ok(PHASE));
            assert_eq!(
                system.mem.read_u16(dsp + pb::PRED_SCALE),
                Ok([0x10, 0x20][i])
            );
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN1),
                Ok([272i16, -268][i] as u16)
            );
            assert_eq!(
                system.mem.read_u16(dsp + pb::YN2),
                Ok([152i16, -88][i] as u16)
            );
        }
        assert!(system.verify_e1_stereo_ax_readback(&resumed, GENERATION));
    }
    (cpu.into_bytes(), steps, played)
}

#[test]
fn native_ax_fixed_src1_advances_then_interpolates_across_checkpoint() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const DATA: u32 = 0x8000_4400;
    const SURROUND: u32 = 0x8000_7400;
    const START: u32 = (DATA & 0x1fff_ffff) / 2;
    const PHASE: usize = 0x4000;
    const RATIO: usize = 0x14001;
    const SEED: [i16; 4] = [-1300, 901, -502, 23];
    const PCM: [i16; 5] = [512, -3000, 4300, -9800, 32767];
    let fixture = DiscFixture::new();
    let mut legacy = fixture.boot("ax-src1-legacy");
    start_ax_ppc_dma(&mut legacy);
    legacy.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (i, sample) in PCM.into_iter().enumerate() {
        legacy
            .mem
            .write_u16(DATA + 2 * i as u32, sample as u16)
            .unwrap();
    }
    for (offset, word) in [
        (pb::MIXER_CONTROL, 3),
        (pb::CUR_ADDR, START),
        (pb::END_ADDR, START + PCM.len() as u32 - 1),
        (pb::LOOP_ADDR, START),
        (pb::RATIO, RATIO as u32),
    ] {
        legacy.mem.write_u32(AX_TEST_PB + offset, word).unwrap();
    }
    for (offset, word) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::LOOPING, 1),
        (pb::VOL_ENV, 0x8000),
        (pb::MIXER, 0x8000),
        (pb::MIXER + 4, 0x4000),
        (pb::ADPCM_GAIN, 0x0800),
        (pb::FRAC, PHASE as u16),
    ] {
        legacy.mem.write_u16(AX_TEST_PB + offset, word).unwrap();
    }
    for (i, sample) in SEED.into_iter().enumerate() {
        legacy
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i as u32, sample as u16)
            .unwrap();
    }

    let mut fixed = fixture.boot("ax-src1-fixed");
    fixed.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    fixed.load_state(legacy.save_state()).unwrap();
    legacy.hw.borrow_mut().dsp.ax.set_native_linear_pcm16(true);
    assert_eq!(&play_ax_ppc_dma_block(&mut legacy, 0)[..2], &[550, 275]);
    assert_eq!(legacy.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 0);

    // Index a closed-form position into the input stream to compute each
    // output independently of AX's stateful phase and history updates.
    let input = |index: usize| {
        SEED.get(index)
            .copied()
            .unwrap_or_else(|| PCM[(index - SEED.len()) % PCM.len()])
    };
    let check = |system: &mut System, block| {
        let pcm = play_ax_ppc_dma_block(system, block);
        if block == 0 {
            assert_eq!(&pcm[..4], &[199, 99, -109, -55]);
        }
        for (i, &frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
            let position = PHASE + (block * FRAME + i + 1) * RATIO;
            let (index, fraction) = (position >> 16, (position & 0xffff) as i32);
            let weighted = i32::from(input(index)) * (65536 - fraction)
                + i32::from(input(index + 1)) * fraction;
            let sample = weighted.div_euclid(65536) as i16;
            assert_eq!(frame, [sample, sample >> 1], "block {block}, frame {i}");
        }
        let end = PHASE + (block + 1) * FRAME * RATIO;
        let reads = end >> 16;
        let read = |system: &mut System, offset| {
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0)
        };
        assert_eq!(read(system, pb::FRAC), (end & 0xffff) as u32);
        assert_eq!(read(system, pb::CUR_ADDR), 0);
        assert_eq!(
            read(system, pb::CUR_ADDR + 2),
            START + (reads % PCM.len()) as u32
        );
        for i in 0..4 {
            assert_eq!(
                read(system, pb::LAST_SAMPLES + 2 * i as u32) as i16,
                input(reads + i)
            );
        }
        assert_eq!(read(system, pb::RUNNING), 1);
        assert_eq!(system.hw.borrow().dsp.ax.native_linear_pcm16_blocks(), 0);
    };
    check(&mut fixed, 0);
    let mut restored = fixture.boot("ax-src1-fixed-restored");
    restored.hw.borrow_mut().dsp.ax.set_native_fixed_src1(true);
    restored.load_state(fixed.save_state()).unwrap();
    check(&mut fixed, 1);
    check(&mut restored, 1);
    assert_eq!(
        fixed.mem.ram(AX_TEST_PB, pb::SIZE),
        restored.mem.ram(AX_TEST_PB, pb::SIZE)
    );
    assert_eq!(fixed.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 2);
    assert_eq!(restored.hw.borrow().dsp.ax.native_fixed_src1_blocks(), 1);
}

#[test]
fn native_ax_no_src_matches_powerpc_mailbox_and_ai_dma() {
    use hw::ax::{pb, FMT_ADPCM, FMT_PCM16, FMT_PCM8, FRAME};

    const PB: u32 = AX_TEST_PB;
    const DATA: u32 = 0x9000_5000;
    const PHYSICAL: u32 = DATA & 0x1FFF_FFFF;
    const SURROUND: u32 = 0x8000_7400;
    const FRAC: u16 = 0xE013;
    const SEED: [i16; 4] = [-1300, 900, -500, 23];
    let formats: [(u16, &[u8], [i16; 5], u32); 3] = [
        (
            FMT_PCM8,
            &[2, 0xFB, 0x10, 0x80, 0x7F],
            [512, -1280, 4096, -32768, 32512],
            PHYSICAL,
        ),
        (
            FMT_PCM16,
            &[0x02, 0x00, 0xF4, 0x48, 0x10, 0xCC, 0xD9, 0xB8, 0x7F, 0xFF],
            [512, -3000, 4300, -9800, 32767],
            PHYSICAL / 2,
        ),
        // Predictor 0 has zero taps. Scale 4 turns each signed nibble into PCM.
        (
            FMT_ADPCM,
            &[0x02, 0x1E, 0x3C, 0x50],
            [4, -8, 12, -16, 20],
            PHYSICAL * 2 + 2,
        ),
    ];
    let counts = |system: &System| {
        let ax = &system.hw.borrow().dsp.ax;
        [
            ax.native_linear_pcm8_blocks(),
            ax.native_linear_pcm16_blocks(),
            ax.native_linear_adpcm_blocks(),
        ]
    };
    for (lane, (format, packed, decoded, start)) in formats.into_iter().enumerate() {
        let fixture = DiscFixture::new();
        let mut reference = fixture.boot("no-src-reference");
        let mut native = fixture.boot("no-src-native");
        {
            let ax = &mut native.hw.borrow_mut().dsp.ax;
            match format {
                FMT_PCM8 => ax.set_native_linear_pcm8(true),
                FMT_PCM16 => ax.set_native_linear_pcm16(true),
                FMT_ADPCM => ax.set_native_linear_adpcm(true),
                _ => unreachable!(),
            }
        }
        for system in [&mut reference, &mut native] {
            let mem = &mut system.mem;
            mem.ram_mut(DATA, packed.len())
                .unwrap()
                .copy_from_slice(packed);
            for (offset, word) in [
                (pb::MIXER_CONTROL, 3),
                (pb::CUR_ADDR, start),
                (pb::END_ADDR, start + decoded.len() as u32 - 1),
                (pb::LOOP_ADDR, start),
            ] {
                mem.ram_mut(PB + offset, 4)
                    .unwrap()
                    .copy_from_slice(&word.to_be_bytes());
            }
            for (offset, word) in [
                (pb::FORMAT, format),
                (pb::RUNNING, 1),
                (pb::LOOPING, 1),
                (pb::IS_STREAM, u16::from(format == FMT_ADPCM)),
                (pb::VOL_ENV, 0x8000),
                (pb::MIXER, 0x8000),
                (pb::MIXER + 4, 0x4000),
                (pb::FRAC, FRAC),
                (pb::PRED_SCALE, 2),
                (pb::LOOP_PRED_SCALE, 2),
            ] {
                mem.write_u16(PB + offset, word).unwrap();
            }
            for (i, sample) in SEED.into_iter().enumerate() {
                mem.write_u16(PB + pb::LAST_SAMPLES + 2 * i as u32, sample as u16)
                    .unwrap();
            }
            start_ax_ppc_dma(system);
            system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
        }
        let mut direct = fixture.boot("no-src-direct");
        direct.hw.borrow_mut().dsp.ax.set_native_direct_src2(true);
        direct.load_state(reference.save_state()).unwrap();
        let mut restored_direct: Option<System> = None;
        for (block, (src, ratio)) in [(2, u32::MAX), (2, 0), (0, 0x1_0000), (3, u32::MAX)]
            .into_iter()
            .enumerate()
        {
            let render = |system: &mut System| {
                ax_test_ppc_access(system, AX_TEST_STH, PB + pb::SRC_TYPE, src);
                ax_test_ppc_access(system, AX_TEST_STH, PB + pb::RATIO, ratio >> 16);
                ax_test_ppc_access(system, AX_TEST_STH, PB + pb::RATIO + 2, ratio & 0xFFFF);
                play_ax_ppc_dma_block(system, block)
            };
            let expected = render(&mut reference);
            let actual = render(&mut native);
            assert_eq!(actual, expected, "format {format:#x}, SRC {src}");
            assert_eq!(
                native.mem.ram(PB, pb::SIZE),
                reference.mem.ram(PB, pb::SIZE)
            );
            assert_eq!(
                native.mem.ram(AX_TEST_OUT, FRAME * 4),
                reference.mem.ram(AX_TEST_OUT, FRAME * 4)
            );
            assert_eq!(native.mem.read_u16(PB + pb::FRAC), Ok(FRAC));
            assert_eq!(
                native.mem.ram(PB + pb::RATIO, 4),
                Some(ratio.to_be_bytes().as_slice())
            );
            assert_eq!(native.mem.read_u16(PB + pb::RUNNING), Ok(1));
            if src == 2 {
                // History slots 2 and 3 play before the first fetched loop sample.
                let signal = SEED[2..].iter().copied().chain(decoded.into_iter().cycle());
                for (frame, expected) in actual
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .zip(signal.skip(block * FRAME))
                {
                    assert_eq!(
                        *frame,
                        [expected, expected >> 1],
                        "format {format:#x}, block {block}"
                    );
                }
                let reads = (block + 1) * FRAME;
                let cursor = start + (reads % decoded.len()) as u32;
                assert_eq!(
                    native.mem.ram(PB + pb::CUR_ADDR, 4),
                    Some(cursor.to_be_bytes().as_slice())
                );
                let history = [0, 1, 2, 3].map(|i| decoded[(reads - 4 + i) % decoded.len()] as u16);
                for (off, expected) in [0, 2, 4, 6].into_iter().zip(history) {
                    assert_eq!(
                        native.mem.read_u16(PB + pb::LAST_SAMPLES + off),
                        Ok(expected)
                    );
                }
                if format == FMT_ADPCM {
                    assert_eq!(native.mem.read_u16(PB + pb::YN1), Ok(history[3]));
                    assert_eq!(native.mem.read_u16(PB + pb::YN2), Ok(history[2]));
                }

                let mut expected_pb = reference.mem.ram(PB, pb::SIZE).unwrap().to_vec();
                let last = decoded[(reads - 1) % decoded.len()];
                for (offset, sample) in [(pb::DPOP, last), (pb::DPOP + 8, last >> 1)] {
                    let offset = offset as usize;
                    expected_pb[offset..offset + 2].copy_from_slice(&sample.to_be_bytes());
                }
                let check_direct = |system: &mut System| {
                    let pcm = render(system);
                    for (i, &frame) in pcm.as_chunks::<2>().0.iter().enumerate() {
                        let sample = decoded[(block * FRAME + i) % decoded.len()];
                        assert_eq!(frame, [sample, sample >> 1]);
                    }
                    assert_eq!(system.mem.ram(PB, pb::SIZE), Some(expected_pb.as_slice()));
                    assert_eq!(counts(system), [0; 3]);
                };
                check_direct(&mut direct);
                assert_eq!(
                    direct.hw.borrow().dsp.ax.native_direct_src2_blocks(),
                    (block + 1) as u64
                );
                if let Some(restored) = &mut restored_direct {
                    check_direct(restored);
                    assert_eq!(restored.hw.borrow().dsp.ax.native_direct_src2_blocks(), 1);
                } else {
                    let mut restored = fixture.boot("no-src-direct-restored");
                    restored.hw.borrow_mut().dsp.ax.set_native_direct_src2(true);
                    restored.load_state(direct.save_state()).unwrap();
                    restored_direct = Some(restored);
                }
            } else {
                assert_eq!(render(&mut direct), expected);
                assert_eq!(
                    direct.mem.ram(PB, pb::SIZE),
                    reference.mem.ram(PB, pb::SIZE)
                );
                assert_eq!(direct.hw.borrow().dsp.ax.native_direct_src2_blocks(), 2);
            }
            let mut expected_counts = [0; 3];
            expected_counts[lane] = (block + 1).min(2) as u64;
            assert_eq!(counts(&reference), [0; 3]);
            assert_eq!(
                counts(&native),
                expected_counts,
                "format {format:#x}, SRC {src}"
            );
        }
    }
}

#[test]
fn guest_ax_volume_envelope_preserves_the_negative_rail_through_dma() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7000;
    const PCM_ADDR: u32 = 0x2000;
    const ENV: u32 = AX_TEST_PB + pb::VOL_ENV;
    const BIQUAD: u32 = AX_TEST_PB + pb::BIQUAD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-envelope-rail");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::MIXER + 4, 0x4000),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 3),
        (pb::LOOP_ADDR, PCM_ADDR),
        (pb::END_ADDR, PCM_ADDR + 3),
        (pb::CUR_ADDR, PCM_ADDR),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for i in 0..4 {
        system.mem.write_u16(DATA + 2 * i, 0x8000).unwrap();
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + 2 * i, 0x8000)
            .unwrap();
    }
    // The memoryless biquad turns the negative envelope rail into PCM.
    for (address, value) in [
        (ENV, 0x8060),
        (ENV + 2, 0xFFFF),
        (BIQUAD, 1),
        (BIQUAD + 10, 0xD000),
    ] {
        ax_test_ppc_access(&mut system, AX_TEST_STH, address, value);
    }
    let get = |system: &mut System, address| ax_test_ppc_access(system, AX_TEST_LHZ, address, 0);
    let first = play_ax_ppc_dma_block(&mut system, 0);
    for (frame, &sample) in first.as_chunks::<2>().0.iter().enumerate() {
        assert_eq!(sample, [24576, 12288], "first block frame {frame}");
    }
    assert_eq!(get(&mut system, ENV), 0x8000);
    assert_eq!(get(&mut system, BIQUAD + 2), 0x8000);

    let mut restored = fixture.boot("ax-envelope-rail-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        let next = play_ax_ppc_dma_block(system, 1);
        for (frame, &sample) in next.as_chunks::<2>().0.iter().enumerate() {
            // For full negative PCM, Q15 gain gives -gain below unity.
            // Apply the -3/4 tap, rounding a halfway result to even.
            let n = 3 * (32768 - frame as i32);
            let whole = n / 4;
            let tail = n % 4;
            let left = (whole + i32::from(tail == 3 || (tail == 2 && whole % 2 == 1))) as i16;
            assert_eq!(sample, [left, left / 2], "second block frame {frame}");
        }
        assert_eq!(get(system, ENV), 0x8000 - FRAME as u32);
        assert_eq!(get(system, ENV + 2), 0xFFFF);
        assert_eq!(get(system, BIQUAD + 2), 0x8000 + FRAME as u32 - 1);
    }
}

#[test]
fn guest_ax_voice_mix_keeps_signed_main_aux_and_depop_samples() {
    use hw::ax::{pb, FMT_PCM16, FRAME};

    const DATA: u32 = 0x8000_4000;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const AUX_SEND: u32 = 0x8000_9000;
    const SOURCE: u32 = 0x2000;
    const LHA: u32 = 0xA883_0000; // lha r4,0(r3)
    const MAIN_LEFT: u32 = AX_TEST_PB + pb::DPOP;
    const AUX_RIGHT: u32 = AX_TEST_PB + pb::DPOP + 10;
    const PCM: [i16; 4] = [i16::MIN, i16::MAX, -16384, i16::MIN];
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-voice-mix-rails");
    start_ax_ppc_dma(&mut system);

    let address = |a: u32| ((a >> 16) as u16, a as u16);
    let (studio_hi, studio_lo) = address(STUDIO);
    let (pb_hi, pb_lo) = address(AX_TEST_PB);
    let (send_hi, send_lo) = address(AUX_SEND);
    let (surround_hi, surround_lo) = address(SURROUND);
    let (out_hi, out_lo) = address(AX_TEST_OUT);
    let commands: [&[u16]; 5] = [
        &[0, studio_hi, studio_lo],
        &[4, pb_hi, pb_lo],
        &[5, 0x8000, send_hi, send_lo, 0, 0],
        &[0xB, 0x8000, surround_hi, surround_lo, out_hi, out_lo],
        &[0xE],
    ];
    let count = commands.iter().map(|words| words.len()).sum::<usize>() as u16;
    for (i, &word) in commands.into_iter().flatten().enumerate() {
        let slot = AX_TEST_LIST + 2 * i as u32;
        ax_test_ppc_access(&mut system, AX_TEST_STH, slot, word.into());
    }
    for (offset, value) in [
        (pb::RUNNING, 1),
        (pb::SRC_TYPE, 2),
        (pb::LOOPING, 1),
        (pb::FORMAT, FMT_PCM16),
        (pb::MIXER, 0x8000),
        (pb::MIXER + 12, 0xC000),
        (pb::VOL_ENV, 0x8000),
    ] {
        system.mem.write_u16(AX_TEST_PB + offset, value).unwrap();
    }
    for (offset, value) in [
        (pb::MIXER_CONTROL, 0x0002_0001), // main L and aux A R
        (pb::LOOP_ADDR, SOURCE),
        (pb::END_ADDR, SOURCE + 3),
        (pb::CUR_ADDR, SOURCE + 2),
    ] {
        system.mem.write_u32(AX_TEST_PB + offset, value).unwrap();
    }
    for (i, sample) in PCM.into_iter().enumerate() {
        let offset = 2 * i as u32;
        let history = PCM[(i + 2) % 4] as u16;
        system.mem.write_u16(DATA + offset, sample as u16).unwrap();
        system
            .mem
            .write_u16(AX_TEST_PB + pb::LAST_SAMPLES + offset, history)
            .unwrap();
    }
    let render = |system: &mut System, block| {
        play_ax_ppc_dma_commands(system, AX_TEST_START + block * AX_TEST_PERIOD, count)
    };
    let aux = |system: &mut System, frame| {
        let sample = AUX_SEND + 4 * (FRAME + frame) as u32;
        ax_test_ppc_access(system, AX_TEST_LWZ, sample, 0) as i32
    };
    for (frame, &stereo) in render(&mut system, 0).as_chunks::<2>().0.iter().enumerate() {
        assert_eq!(stereo, [PCM[frame % 4], 0], "main frame {frame}");
        assert_eq!(
            aux(&mut system, frame),
            [-32768, 32767, -24576, -32768][frame % 4],
            "aux frame {frame}"
        );
    }

    let mut restored = fixture.boot("ax-voice-mix-rails-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        ax_test_ppc_access(system, AX_TEST_STH, AX_TEST_PB + pb::RUNNING, 0);
        for (tail, record) in [(MAIN_LEFT, 0), (AUX_RIGHT, 4)] {
            let sample = ax_test_ppc_access(system, LHA, tail, 0);
            assert_eq!(sample as i32, -32768);
            // Publish the signed tail as in E1 __AXDepopVoice / __AXPrintStudio.
            ax_test_ppc_access(system, AX_TEST_STW, STUDIO + 6 * record, sample);
            ax_test_ppc_access(system, AX_TEST_STH, STUDIO + 6 * record + 4, 20);
        }
        for (frame, &stereo) in render(system, 1).as_chunks::<2>().0.iter().enumerate() {
            let decay = -32768 + 20 * frame as i32;
            assert_eq!(stereo, [decay as i16, 0], "depop main frame {frame}");
            assert_eq!(aux(system, frame), decay, "depop aux frame {frame}");
        }
    }
}

#[test]
fn guest_ax_pcm_publishes_accelerator_history_at_loop_and_stop() {
    use hw::ax::{pb, FMT_PCM16, FMT_PCM8};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7400;
    const PCM: [i16; 6] = [1280, -1536, 1792, -2048, 2304, -2560];
    const LOOP_HISTORY: [i16; 2] = [-271, 311];
    let fixture = DiscFixture::new();
    for (format, gain, width) in [(FMT_PCM8, 0x0100, 1), (FMT_PCM16, 0x0800, 2)] {
        let source = (DATA & 0x1FFF_FFFF) / width;
        let mut system = fixture.boot(&format!("ax-pcm-history-{format}"));
        start_ax_ppc_dma(&mut system);
        system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();

        let write = |system: &mut System, offset, value: u16| {
            ax_test_ppc_access(system, AX_TEST_STH, AX_TEST_PB + offset, value.into());
        };
        let read = |system: &mut System, offset| {
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0) as u16
        };
        let history =
            |system: &mut System| [read(system, pb::YN1) as i16, read(system, pb::YN2) as i16];
        for (offset, value) in [
            (pb::RUNNING, 1),
            (pb::SRC_TYPE, 2),
            (pb::LOOPING, 1),
            (pb::FORMAT, format),
            (pb::MIXER, 0x8000),
            (pb::VOL_ENV, 0x8000),
            (pb::YN1, 13),
            (pb::YN2, 29),
            (pb::LOOP_YN1, LOOP_HISTORY[0] as u16),
            (pb::LOOP_YN2, LOOP_HISTORY[1] as u16),
        ] {
            write(&mut system, offset, value);
        }
        for (offset, value) in [
            (pb::MIXER_CONTROL, 1),
            (pb::LOOP_ADDR, source),
            (pb::END_ADDR, source + 5),
            (pb::CUR_ADDR, source),
        ] {
            write(&mut system, offset, (value >> 16) as u16);
            write(&mut system, offset + 2, value as u16);
        }
        for (i, sample) in PCM.into_iter().enumerate() {
            let address = DATA + i as u32 * width;
            if width == 1 {
                system.mem.write_u8(address, (sample / 256) as u8).unwrap();
            } else {
                system.mem.write_u16(address, sample as u16).unwrap();
            }
        }
        for (i, &sample) in PCM[2..].iter().enumerate() {
            write(&mut system, pb::LAST_SAMPLES + 2 * i as u32, sample as u16);
        }
        let expect_loop_pcm = |pcm: Vec<i16>| {
            for (i, &stereo) in pcm.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(
                    stereo,
                    [PCM[(i + 4) % PCM.len()], 0],
                    "format {format:#x} loop sample {i}"
                );
            }
        };
        // Nonstandard gain retains the prior interpretation and frozen YN words.
        expect_loop_pcm(play_ax_ppc_dma_block(&mut system, 0));
        assert_eq!(history(&mut system), [13, 29]);

        // E1's PCM setup uses the conventional gain and cleared predictor taps.
        write(&mut system, pb::ADPCM_GAIN, gain);
        expect_loop_pcm(play_ax_ppc_dma_block(&mut system, 1));
        assert_eq!(read(&mut system, pb::CUR_ADDR + 2), source as u16);
        assert_eq!(
            history(&mut system),
            LOOP_HISTORY,
            "format {format:#x} loop reset"
        );

        let mut restored = fixture.boot(&format!("ax-pcm-history-{format}-restored"));
        {
            let mut hw = restored.hw.borrow_mut();
            hw.dsp.ax.set_native_linear_pcm8(format == FMT_PCM8);
            hw.dsp.ax.set_native_linear_pcm16(format == FMT_PCM16);
        }
        restored.load_state(system.save_state()).unwrap();
        for system in [&mut system, &mut restored] {
            assert_eq!(history(system), LOOP_HISTORY);
            // Six reads per output cross a wrap and fetch exactly one sample after it.
            write(system, pb::SRC_TYPE, 1);
            write(system, pb::RATIO, 6);
            write(system, pb::CUR_ADDR + 2, source as u16 + 1);
            let pcm = play_ax_ppc_dma_block(system, 2);
            for (i, &stereo) in pcm.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(stereo, [PCM[if i == 0 { 3 } else { 4 }], 0]);
            }
            assert_eq!(read(system, pb::CUR_ADDR + 2), source as u16 + 1);
            assert_eq!(history(system), [PCM[0], LOOP_HISTORY[0]]);

            write(system, pb::SRC_TYPE, 2);
            write(system, pb::LOOPING, 0);
            let pcm = play_ax_ppc_dma_block(system, 3);
            let expected = [PCM[5], PCM[0], PCM[1], PCM[2], PCM[3], PCM[4], PCM[5]];
            for (i, &stereo) in pcm.as_chunks::<2>().0.iter().enumerate() {
                assert_eq!(stereo, [expected.get(i).copied().unwrap_or(0), 0]);
            }
            assert_eq!(history(system), [PCM[5], PCM[4]]);
            assert_eq!(read(system, pb::RUNNING), 0);
        }
        let hw = restored.hw.borrow();
        let ax = &hw.dsp.ax;
        assert_eq!(
            (
                ax.native_linear_pcm8_blocks(),
                ax.native_linear_pcm16_blocks()
            ),
            if format == FMT_PCM8 { (2, 0) } else { (0, 2) }
        );
    }
}

#[test]
fn guest_ax_streamed_pcm_keeps_live_accelerator_history_across_wrap_and_restore() {
    use hw::ax::{FMT_PCM8, FMT_PCM16, pb};

    const DATA: u32 = 0x8000_4000;
    const SURROUND: u32 = 0x8000_7400;
    const PCM: [i16; 5] = [-1536, 1792, -2048, 2304, -2560];
    let fixture = DiscFixture::new();
    for (format, gain, width) in [(FMT_PCM8, 0x0100, 1), (FMT_PCM16, 0x0800, 2)] {
        let source = (DATA & 0x1FFF_FFFF) / width;
        let mut reference = fixture.boot(&format!("ax-pcm-stream-history-{format}"));
        start_ax_ppc_dma(&mut reference);
        reference
            .mem
            .write_u32(AX_TEST_LIST + 16, SURROUND)
            .unwrap();
        let write = |system: &mut System, offset, value: u16| {
            ax_test_ppc_access(system, AX_TEST_STH, AX_TEST_PB + offset, value.into());
        };
        let read = |system: &mut System, offset| {
            ax_test_ppc_access(system, AX_TEST_LHZ, AX_TEST_PB + offset, 0) as u16
        };
        for (offset, value) in [
            (pb::RUNNING, 1),
            (pb::IS_STREAM, 1),
            (pb::SRC_TYPE, 1),
            (pb::RATIO, 6),
            (pb::LOOPING, 1),
            (pb::FORMAT, format),
            (pb::ADPCM_GAIN, gain),
            (pb::MIXER_CONTROL + 2, 1),
            (pb::MIXER, 0x8000),
            (pb::VOL_ENV, 0x8000),
            (pb::LOOP_ADDR + 2, source as u16),
            (pb::END_ADDR + 2, source as u16 + 4),
            (pb::CUR_ADDR + 2, source as u16),
            (pb::YN1, 13),
            (pb::YN2, 29),
            (pb::PRED_SCALE, 0x34),
            (pb::LOOP_PRED_SCALE, 0x21),
            (pb::LOOP_YN1, (-271i16) as u16),
            (pb::LOOP_YN2, 311),
            (pb::LAST_SAMPLES + 2, PCM[2] as u16),
        ] {
            write(&mut reference, offset, value);
        }
        for (i, sample) in PCM.into_iter().enumerate() {
            let address = DATA + i as u32 * width;
            if width == 1 {
                reference
                    .mem
                    .write_u8(address, (sample / 256) as u8)
                    .unwrap();
            } else {
                reference.mem.write_u16(address, sample as u16).unwrap();
            }
        }

        let check = |system: &mut System, block| {
            let frames = play_ax_ppc_dma_block(system, block);
            for (i, &stereo) in frames.as_chunks::<2>().0.iter().enumerate() {
                // At FRAC zero, linear output uses the third-most recent input.
                let i = i + block * hw::ax::FRAME;
                let index = (6 * i + 2) % PCM.len();
                assert_eq!(stereo, [PCM[index], 0], "output {i}");
            }
            let reads = (block + 1) * 6 * hw::ax::FRAME;
            assert_eq!(
                read(system, pb::CUR_ADDR + 2),
                source as u16 + (reads % PCM.len()) as u16
            );
            assert_eq!(read(system, pb::YN1) as i16, PCM[(reads - 1) % PCM.len()]);
            assert_eq!(read(system, pb::YN2) as i16, PCM[(reads - 2) % PCM.len()]);
            assert_eq!(read(system, pb::PRED_SCALE), 0x21);
            assert_eq!(read(system, pb::FRAC), 0);
        };
        check(&mut reference, 0);
        let mut native = fixture.boot(&format!("ax-pcm-stream-history-{format}-restored"));
        native.load_state(reference.save_state()).unwrap();
        {
            let mut hw = native.hw.borrow_mut();
            hw.dsp.ax.set_native_linear_pcm8(format == FMT_PCM8);
            hw.dsp.ax.set_native_linear_pcm16(format == FMT_PCM16);
        }
        check(&mut reference, 1);
        check(&mut native, 1);
        assert_eq!(
            native.mem.ram(AX_TEST_PB, 0x140),
            reference.mem.ram(AX_TEST_PB, 0x140)
        );
        let hw = native.hw.borrow();
        assert_eq!(
            hw.dsp.ax.native_linear_pcm8_blocks(),
            u64::from(format == FMT_PCM8)
        );
        assert_eq!(
            hw.dsp.ax.native_linear_pcm16_blocks(),
            u64::from(format == FMT_PCM16)
        );
    }
}

#[test]
fn guest_dsp_mailbox_retains_payload_until_the_next_ready_message() {
    const MAIL: u32 = AX_TEST_DSP + 4;
    const CSR: u32 = AX_TEST_DSP + 0x0A;
    const PI: u32 = 0xCC00_3000;
    const DSP_IRQ: u32 = 0x80;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("dsp-mailbox-payload");
    start_ax_ppc_dma(&mut system);
    let read = |system: &mut System, addr| ax_test_ppc_access(system, AX_TEST_LHZ, addr, 0);
    let dsp_cause =
        |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, PI, 0) & hw::INT_DSP;
    let expect_payload = |system: &mut System, payload| {
        assert_eq!(ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0), payload);
        assert_eq!(read(system, MAIL), payload >> 16);
    };
    expect_payload(&mut system, 0x0071_FEED);

    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 0x1234).unwrap();
    system.mem.write_u32(STUDIO + 6, -0x2345i32 as u32).unwrap();
    // __AXOutNewFrame submits the standard 0x80-word list.
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, 0xBABE_0080);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, AX_TEST_LIST);
    expect_payload(&mut system, 0x0071_FEED);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS);
    advance_ax_test_clock(&mut system, AX_TEST_START + 1);
    assert_eq!(read(&mut system, CSR), AX_TEST_MASKS | DSP_IRQ);
    assert_eq!(
        ax_test_ppc_access(&mut system, AX_TEST_LWZ, AX_TEST_OUT, 0),
        0xdcbb_1234
    );
    let mut restored = fixture.boot("dsp-mailbox-payload-restored");
    restored.load_state(system.save_state()).unwrap();

    for system in [&mut system, &mut restored] {
        assert_eq!(read(system, CSR), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(dsp_cause(system), hw::INT_DSP);
        // The E1 interrupt handler acknowledges CSR before consuming mail.
        ax_test_ppc_access(system, AX_TEST_STH, CSR, AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(dsp_cause(system), 0);
        assert_eq!(read(system, MAIL), 0xDCD1);
        assert_eq!(read(system, MAIL), 0xDCD1);
        assert_eq!(read(system, MAIL + 2), 4);
        expect_payload(system, 0x5CD1_0004);
        advance_ax_test_clock(system, AX_TEST_START + 1999);
        expect_payload(system, 0x5CD1_0004);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);

        advance_ax_test_clock(system, AX_TEST_START + 2000);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(dsp_cause(system), hw::INT_DSP);
        assert_eq!(read(system, MAIL), 0xDCD1);
        assert_eq!(read(system, MAIL), 0xDCD1);
        assert_eq!(read(system, MAIL + 2), 2);
        expect_payload(system, 0x5CD1_0002);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | DSP_IRQ);
        ax_test_ppc_access(system, AX_TEST_STH, CSR, AX_TEST_MASKS | DSP_IRQ);

        advance_ax_test_clock(system, AX_TEST_START + AX_TEST_PERIOD - 1);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, AX_TEST_START + AX_TEST_PERIOD);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        expect_payload(system, 0x5CD1_0002);
        let mut hw = system.hw.borrow_mut();
        let mut batches = hw.dsp.drain_audio();
        let batch = batches.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert_eq!(batch.samples, [0x1234, -0x2345].repeat(hw::ax::FRAME));
        assert!(batches.next().is_none());
    }
}

#[test]
fn guest_dsp_same_task_continue_keeps_the_mix_and_closes_the_yield() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const VOLUME: u32 = AX_TEST_LIST + 14;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-continue");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 100_000).unwrap();
    system
        .mem
        .write_u32(STUDIO + 6, -100_000i32 as u32)
        .unwrap();
    ax_test_ppc_access(&mut system, AX_TEST_STH, VOLUME, 0x4000);
    assert_eq!(
        play_ax_ppc_dma_block(&mut system, 0),
        [i16::MAX, i16::MIN].repeat(hw::ax::FRAME)
    );

    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    let send = |system: &mut System, message| {
        ax_test_ppc_access(system, AX_TEST_STW, AX_TEST_DSP, message);
    };
    send(&mut system, 0xcdd1_0003);
    let mut restored = fixture.boot("ax-dsp-continue-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(mail(system), 0x5cd1_0002);
        for stale in [0xcdd1_0002, 0xcdd1_0001, 0xcdd1_0000] {
            send(system, stale);
            assert_eq!(mail(system), 0x5cd1_0002);
            assert_eq!(
                ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0),
                AX_TEST_MASKS
            );
        }
        system.mem.write_u32(STUDIO, 5000).unwrap();
        system.mem.write_u32(STUDIO + 6, -8000i32 as u32).unwrap();
        assert_eq!(
            play_ax_ppc_dma_block(system, 1),
            [2500, -4000].repeat(hw::ax::FRAME)
        );

        // The next frame's yield owns a new task decision.
        send(system, 0xcdd1_0002);
        assert_eq!(mail(system), 0x8071_feed);
    }
}

#[test]
fn guest_dsp_cold_queued_ax_task_starts_with_fresh_mix_after_checkpoint() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const DSP_IRQ: u32 = 0x80;
    const CODE: u32 = 0x8000_4000;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const VOLUME: u32 = AX_TEST_LIST + 14;
    const RESTART: u64 = AX_TEST_START + 2 * AX_TEST_PERIOD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-queued-cold");
    start_ax_ppc_dma(&mut system);
    assert!(system.mem.fill_ram(CODE, 0x3a, 0x20));
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 100_000).unwrap();
    system
        .mem
        .write_u32(STUDIO + 6, -100_000i32 as u32)
        .unwrap();
    let read = |system: &mut System, addr| ax_test_ppc_access(system, AX_TEST_LHZ, addr, 0);
    let write = |system: &mut System, addr, value| {
        ax_test_ppc_access(system, AX_TEST_STH, addr, value);
    };
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    let send = |system: &mut System, message| {
        ax_test_ppc_access(system, AX_TEST_STW, AX_TEST_DSP, message);
        assert_eq!(read(system, AX_TEST_DSP) & 0x8000, 0);
    };
    write(&mut system, VOLUME, 0x4000);
    let outgoing_pcm = [i16::MAX, i16::MIN].repeat(hw::ax::FRAME);
    assert_eq!(play_ax_ppc_dma_block(&mut system, 0), outgoing_pcm);

    // The retired task has no DRAM to save. The queued task's first-start
    // entry uses an IRAM descriptor followed by no incoming DRAM to restore.
    send(&mut system, 0xcdd1_0001);
    for word in [0, 0, 0, CODE, 0x20, 0] {
        send(&mut system, word);
        assert_eq!(mail(&mut system), 0x5cd1_0002);
    }
    let checkpoint = system.save_state();
    let mut restored = fixture.boot("ax-dsp-queued-cold-restored");
    restored.load_state(checkpoint.clone()).unwrap();
    let mut with_context = fixture.boot("ax-dsp-queued-dram-context");
    with_context.load_state(checkpoint).unwrap();

    for (system, context) in [
        (&mut system, [0; 3]),
        (&mut restored, [0; 3]),
        (&mut with_context, [0x8000_4400, 0x40, 0xcd2]),
    ] {
        advance_ax_test_clock(system, RESTART - 1);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert_eq!(mail(system), 0x5cd1_0002);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        write(system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        {
            let mut hw = system.hw.borrow_mut();
            let mut audio = hw.dsp.drain_audio();
            let batch = audio.next().unwrap();
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples, outgoing_pcm);
            assert!(audio.next().is_none());
        }

        for word in [0x10, context[0], context[1]] {
            send(system, word);
            assert_eq!(mail(system), 0x5cd1_0002);
            assert_eq!(read(system, CSR), AX_TEST_MASKS);
        }
        send(system, context[2]);
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(mail(system), 0xdcd1_0000);
        assert_eq!(mail(system), 0x5cd1_0000);
        write(system, CSR, AX_TEST_MASKS | DSP_IRQ);

        system.mem.write_u32(STUDIO, 5000).unwrap();
        system.mem.write_u32(STUDIO + 6, -8000i32 as u32).unwrap();
        write(system, VOLUME, 0x8000);
        let pcm = play_ax_ppc_dma_block(system, 2);
        if context == [0; 3] {
            assert_eq!(pcm, [5000, -8000].repeat(hw::ax::FRAME));
        } else {
            // The existing DRAM-restore fallback still ramps from half gain.
            assert_eq!(&pcm[..2], &[2525, -4042]);
        }
    }
}

#[test]
fn guest_dsp_retired_ax_task_returns_to_rom_without_stopping_ai_dma() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const DMA: u32 = AX_TEST_DSP + 0x36;
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const DSP_IRQ: u32 = 0x80;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const RETURN_VOLUME: u32 = AX_TEST_LIST + 14;
    const RESTART: u64 = AX_TEST_START + 2 * AX_TEST_PERIOD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-retire");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 100_000).unwrap();
    system
        .mem
        .write_u32(STUDIO + 6, -100_000i32 as u32)
        .unwrap();
    let read = |system: &mut System, addr| ax_test_ppc_access(system, AX_TEST_LHZ, addr, 0);
    let write = |system: &mut System, addr, value| {
        ax_test_ppc_access(system, AX_TEST_STH, addr, value);
    };
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    let send = |system: &mut System, message| {
        ax_test_ppc_access(system, AX_TEST_STW, AX_TEST_DSP, message);
        assert_eq!(read(system, AX_TEST_DSP) & 0x8000, 0);
    };
    send(&mut system, 0xcdd1_0002);
    assert_eq!(mail(&mut system), 0x0071_FEED);
    write(&mut system, RETURN_VOLUME, 0x4000);
    let pcm = [i16::MAX, i16::MIN].repeat(hw::ax::FRAME);
    assert_eq!(play_ax_ppc_dma_block(&mut system, 0), pcm);

    // The scheduler retires a canceled task in response to its yield.
    send(&mut system, 0xcdd1_0002);
    let mut restored = fixture.boot("ax-dsp-retire-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        assert_eq!(mail(system), 0x8071_FEED);
        assert_eq!(mail(system), 0x0071_FEED);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert_eq!(read(system, DMA), 0x800c);
        assert_eq!(read(system, LEFT), 11);
        advance_ax_test_clock(system, RESTART - 1);
        assert_eq!(read(system, CSR), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        write(system, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        {
            let mut hw = system.hw.borrow_mut();
            let mut audio = hw.dsp.drain_audio();
            let batch = audio.next().unwrap();
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples, pcm);
            assert!(audio.next().is_none());
        }

        for (command, parameter) in [
            (0x80f3_a001, 0x10),
            (0x80f3_c002, 0),
            (0x80f3_a002, 0x2000),
            (0x80f3_b002, 0),
            (0x80f3_d001, 0x10),
        ] {
            send(system, command);
            send(system, parameter);
        }
        advance_ax_test_clock(system, RESTART);
        assert_eq!(read(system, CSR), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(mail(system), 0xdcd1_0000);
        write(system, CSR, AX_TEST_MASKS | DSP_IRQ);
        system.mem.write_u32(STUDIO, 5000).unwrap();
        system.mem.write_u32(STUDIO + 6, -8000i32 as u32).unwrap();
        write(system, RETURN_VOLUME, 0x8000);
        assert_eq!(
            play_ax_ppc_dma_block(system, 2),
            [5000, -8000].repeat(hw::ax::FRAME)
        );
    }
}

#[test]
fn guest_dsp_halt_defers_a_pending_ax_frame_across_checkpoint() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const HALT: u32 = 4;
    const DSP_IRQ: u32 = 0x80;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const FIRST_END: u64 = AX_TEST_START + AX_TEST_PERIOD;
    const RESUME: u64 = FIRST_END + AX_TEST_PERIOD;
    const RESUMED_END: u64 = RESUME + AX_TEST_PERIOD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-pending-halt");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 0x1234).unwrap();
    system.mem.write_u32(STUDIO + 6, -0x2345i32 as u32).unwrap();
    let original = [0x1234, -0x2345].repeat(hw::ax::FRAME);
    assert_eq!(play_ax_ppc_dma_block(&mut system, 0), original);

    system.mem.write_u32(STUDIO, 0x3456).unwrap();
    system.mem.write_u32(STUDIO + 6, -0x1234i32 as u32).unwrap();
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, 0xbabe_000d);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, AX_TEST_LIST);
    let write = |system: &mut System, value| ax_test_ppc_access(system, AX_TEST_STH, CSR, value);
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    let pcm_word = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, AX_TEST_OUT, 0);
    write(&mut system, AX_TEST_MASKS | HALT);
    advance_ax_test_clock(&mut system, FIRST_END + 1000);
    assert_eq!(pcm_word(&mut system), 0xdcbb_1234);
    let mut restored = fixture.boot("ax-dsp-pending-halt-restored");
    restored.load_state(system.save_state()).unwrap();

    for system in [&mut system, &mut restored] {
        let completed_frames = system.hw.borrow().dsp.ax.frames;
        advance_ax_test_clock(system, RESUME - 1);
        assert_eq!(status(system), AX_TEST_MASKS | HALT);
        assert_eq!(mail(system), 0x5cd1_0002);
        assert_eq!(pcm_word(system), 0xdcbb_1234);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, RESUME);
        assert_eq!(status(system), AX_TEST_MASKS | HALT | AX_TEST_AI_IRQ);
        {
            let mut hw = system.hw.borrow_mut();
            assert_eq!(hw.dsp.ax.frames, completed_frames);
            let mut audio = hw.dsp.drain_audio();
            let batch = audio.next().unwrap();
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples, original);
            assert!(audio.next().is_none());
        }
        write(system, AX_TEST_MASKS | HALT | AX_TEST_AI_IRQ);
        write(system, AX_TEST_MASKS);
        advance_ax_test_clock(system, RESUME + 1);
        assert_eq!(status(system), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(pcm_word(system), 0xedcc_3456);
        write(system, AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(mail(system), 0xdcd1_0004);
        advance_ax_test_clock(system, RESUME + 1999);
        assert_eq!(status(system), AX_TEST_MASKS);
        assert_eq!(mail(system), 0x5cd1_0004);
        assert_eq!(pcm_word(system), 0xedcc_3456);
        advance_ax_test_clock(system, RESUME + 2000);
        assert_eq!(status(system), AX_TEST_MASKS | DSP_IRQ);
        assert_eq!(mail(system), 0xdcd1_0002);
        write(system, AX_TEST_MASKS | DSP_IRQ);

        advance_ax_test_clock(system, RESUMED_END - 1);
        assert_eq!(status(system), AX_TEST_MASKS);
        assert!(system.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(system, RESUMED_END);
        assert_eq!(status(system), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        let mut hw = system.hw.borrow_mut();
        assert_eq!(hw.dsp.ax.frames, completed_frames + 1);
        let mut audio = hw.dsp.drain_audio();
        let batch = audio.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert_eq!(batch.samples, [0x3456, -0x1234].repeat(hw::ax::FRAME));
        assert!(audio.next().is_none());
    }
}

#[test]
fn guest_dsp_halt_and_resume_preserve_ax_mailbox_and_independent_ai_dma() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const HALT: u32 = 4;
    const STUDIO: u32 = 0x8000_7200;
    const SURROUND: u32 = 0x8000_7400;
    const RESUME: u64 = AX_TEST_START + 2 * AX_TEST_PERIOD;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-halt");
    start_ax_ppc_dma(&mut system);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(AX_TEST_LIST + 16, SURROUND).unwrap();
    system.mem.write_u32(STUDIO, 0x1234).unwrap();
    system.mem.write_u32(STUDIO + 6, -0x2345i32 as u32).unwrap();
    let original_pcm = [0x1234, -0x2345].repeat(hw::ax::FRAME);
    assert_eq!(play_ax_ppc_dma_block(&mut system, 0), original_pcm);
    let write = |system: &mut System, value| ax_test_ppc_access(system, AX_TEST_STH, CSR, value);
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    write(&mut system, AX_TEST_MASKS | HALT);
    let mut restored = fixture.boot("ax-dsp-halt-restored");
    restored.load_state(system.save_state()).unwrap();

    for candidate in [&mut system, &mut restored] {
        assert_eq!(status(candidate), AX_TEST_MASKS | HALT);
        assert_eq!(mail(candidate), 0x5CD1_0002);
        advance_ax_test_clock(candidate, RESUME - 1);
        assert_eq!(status(candidate), AX_TEST_MASKS | HALT);
        assert!(candidate.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(candidate, RESUME);
        assert_eq!(status(candidate), AX_TEST_MASKS | HALT | AX_TEST_AI_IRQ);
        {
            let mut hw = candidate.hw.borrow_mut();
            let mut audio = hw.dsp.drain_audio();
            let batch = audio.next().unwrap();
            assert_eq!(batch.rate, 32_000);
            assert_eq!(batch.samples, original_pcm);
            assert!(audio.next().is_none());
        }
        write(candidate, AX_TEST_MASKS | HALT | AX_TEST_AI_IRQ);
        write(candidate, AX_TEST_MASKS);
        assert_eq!(status(candidate), AX_TEST_MASKS);
        assert_eq!(mail(candidate), 0x5CD1_0002);

        candidate.mem.write_u32(STUDIO, 7000).unwrap();
        candidate
            .mem
            .write_u32(STUDIO + 6, -9000i32 as u32)
            .unwrap();
        assert_eq!(
            play_ax_ppc_dma_block(candidate, 2),
            [7000, -9000].repeat(hw::ax::FRAME)
        );
        write(candidate, AX_TEST_MASKS | 1);
        assert_eq!(status(candidate), AX_TEST_MASKS);
        assert_eq!(mail(candidate), 0x8071_FEED);
        assert_eq!(mail(candidate), 0x0071_FEED);
    }
}

#[test]
fn guest_dsp_halted_bootstrap_publishes_initcode_and_tch_mail() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const HALT: u32 = 4;
    const RESET: u32 = 1;
    const INIT: u32 = 0x0800;
    const INITCODE: u32 = 0x0400;
    const DSP_MASK: u32 = 0x0100;
    const START: u64 = 1200;
    const MID: u64 = START + 600;
    const END: u64 = START + 130 * 12;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("dsp-halted-bootstrap");
    let read = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    let write = |system: &mut System, value| {
        ax_test_ppc_access(system, AX_TEST_STH, CSR, value);
    };
    let mail = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LWZ, MAIL, 0);
    let legacy = system.save_state();

    advance_ax_test_clock(&mut system, START);
    write(&mut system, INIT | RESET | HALT | DSP_MASK);
    assert_eq!(read(&mut system), INIT | HALT | DSP_MASK);
    write(&mut system, HALT | DSP_MASK);
    assert_eq!(read(&mut system), INITCODE | HALT | DSP_MASK);
    assert_eq!(mail(&mut system), 0);
    advance_ax_test_clock(&mut system, MID);
    let pending = system.save_state();

    let mut restored = fixture.boot("dsp-halted-bootstrap-restored");
    restored.load_state(pending.clone()).unwrap();
    for (candidate, early_release) in [(&mut system, false), (&mut restored, true)] {
        assert_eq!(read(candidate), INITCODE | HALT | DSP_MASK);
        if early_release {
            write(candidate, DSP_MASK);
        }
        let halt = if early_release { 0 } else { HALT };
        advance_ax_test_clock(candidate, END - 1);
        assert_eq!(read(candidate), INITCODE | halt | DSP_MASK);
        assert_eq!(mail(candidate), 0);
        advance_ax_test_clock(candidate, END);
        assert_eq!(read(candidate), halt | DSP_MASK);
        if !early_release {
            assert_eq!(mail(candidate), 0);
            write(candidate, DSP_MASK);
        }
        assert_eq!(mail(candidate), 0x8054_4348);
        assert_eq!(mail(candidate), 0x0054_4348);
        assert_eq!(read(candidate), DSP_MASK);
    }

    restored.load_state(pending.clone()).unwrap();
    let poll = ACTOR + 0x900;
    let branch = poll + 12;
    let park = 0x4800_0000 | (PARK.wrapping_sub(branch) & 0x03ff_fffc);
    for (i, instruction) in [AX_TEST_LHZ, 0x7084_0400, 0x4082_fff8, park]
        .into_iter()
        .enumerate()
    {
        restored
            .mem
            .write_u32(poll + 4 * i as u32, instruction)
            .unwrap();
    }
    restored.cpu.pc = poll;
    restored.cpu.gpr[3] = CSR;
    restored.run_field(END - 1).unwrap();
    assert!((poll..branch).contains(&restored.cpu.pc));
    restored.run_field(END + 600).unwrap();
    assert_eq!(restored.cpu.pc, PARK);
    assert_eq!(restored.cpu.gpr[4], 0);

    restored.load_state(pending).unwrap();
    restored.load_state(legacy).unwrap();
    assert_eq!(read(&mut restored), HALT);
    write(&mut restored, DSP_MASK);
    assert_eq!(mail(&mut restored), 0x8071_feed);
    assert_eq!(read(&mut restored), DSP_MASK);
}

#[test]
fn guest_dsp_reset_cancels_unprocessed_ax_and_ai_then_restarts() {
    const CSR: u32 = AX_TEST_DSP + 0x0a;
    const MAIL: u32 = AX_TEST_DSP + 4;
    const DMA: u32 = AX_TEST_DSP + 0x36;
    const LEFT: u32 = AX_TEST_DSP + 0x3a;
    const SOURCE: u32 = AX_TEST_DSP + 0x30;
    const AI: u32 = 0xCD00_6C00;
    const SCNT: u32 = AI + 8;
    const STUDIO: u32 = 0x8000_7200;
    const FRESH: u32 = AX_TEST_OUT + 0x400;
    const FIRST_END: u64 = AX_TEST_START + AX_TEST_PERIOD;
    const ABORTED_END: u64 = FIRST_END + AX_TEST_PERIOD;
    const RESTART: u64 = ABORTED_END + 100;
    const RESTART_END: u64 = RESTART + 182_250;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("ax-dsp-reset");
    start_ax_ppc_dma(&mut system);
    let old_pcm = [0xf2, 0x34, 0x12, 0x34].repeat(hw::ax::FRAME);
    system
        .mem
        .ram_mut(AX_TEST_OUT, old_pcm.len())
        .unwrap()
        .copy_from_slice(&old_pcm);
    for offset in (0..32).step_by(4) {
        system.mem.write_u32(FRESH + offset, 0xdef0_4321).unwrap();
    }
    advance_ax_test_clock(&mut system, FIRST_END);
    ax_test_ppc_access(
        &mut system,
        AX_TEST_STH,
        CSR,
        AX_TEST_MASKS | AX_TEST_AI_IRQ,
    );
    ax_test_ppc_access(&mut system, AX_TEST_STW, AI, 0x41);
    system.mem.write_u32(AX_TEST_LIST + 2, STUDIO).unwrap();
    system.mem.write_u32(STUDIO, 1200).unwrap();
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, 0xBABE_000D);
    ax_test_ppc_access(&mut system, AX_TEST_STW, AX_TEST_DSP, AX_TEST_LIST);
    let checkpoint = system.save_state();
    let mut restored = fixture.boot("ax-dsp-reset-restored");
    restored.load_state(checkpoint).unwrap();
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    for (candidate, has_completed_audio) in [(&mut system, true), (&mut restored, false)] {
        ax_test_ppc_access(candidate, AX_TEST_STH, CSR, AX_TEST_MASKS | 4 | 1);
        assert_eq!(status(candidate), AX_TEST_MASKS | 4);
        advance_ax_test_clock(candidate, FIRST_END + 2000);
        assert_eq!(
            candidate.mem.ram(AX_TEST_OUT, old_pcm.len()).unwrap(),
            &old_pcm
        );
        assert_eq!(ax_test_ppc_access(candidate, AX_TEST_LHZ, DMA, 0), 0);
        assert_eq!(ax_test_ppc_access(candidate, AX_TEST_LHZ, LEFT, 0), 0);
        assert_eq!(
            ax_test_ppc_access(candidate, AX_TEST_LWZ, SOURCE, 0),
            AX_TEST_OUT & 0x1FFF_FFE0
        );
        assert_eq!(
            ax_test_ppc_access(candidate, AX_TEST_LWZ, MAIL, 0),
            0x0071_FEED
        );
        advance_ax_test_clock(candidate, ABORTED_END);
        assert_eq!(status(candidate), AX_TEST_MASKS | 4);
        assert_eq!(ax_test_ppc_access(candidate, AX_TEST_LWZ, SCNT, 0), 96);
        assert_eq!(
            candidate.mem.ram(AX_TEST_OUT, old_pcm.len()).unwrap(),
            &old_pcm
        );
        {
            let mut hw = candidate.hw.borrow_mut();
            let mut played = hw.dsp.drain_audio();
            if has_completed_audio {
                let batch = played.next().unwrap();
                assert_eq!(batch.rate, 32_000);
                assert_eq!(batch.samples, [0x1234, -0x0dcc].repeat(hw::ax::FRAME));
            }
            assert!(played.next().is_none());
        }

        ax_test_ppc_access(candidate, AX_TEST_STH, CSR, AX_TEST_MASKS);
        assert_eq!(
            ax_test_ppc_access(candidate, AX_TEST_LWZ, MAIL, 0),
            0x8071_FEED
        );
        ax_test_ppc_access(candidate, AX_TEST_STW, SOURCE, FRESH);
        ax_test_ppc_access(candidate, AX_TEST_STH, DMA, 0x8001);
        advance_ax_test_clock(candidate, RESTART);
        assert_eq!(status(candidate), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        ax_test_ppc_access(candidate, AX_TEST_STH, CSR, AX_TEST_MASKS | AX_TEST_AI_IRQ);
        advance_ax_test_clock(candidate, RESTART_END - 1);
        assert_eq!(status(candidate), AX_TEST_MASKS);
        assert!(candidate.hw.borrow_mut().dsp.drain_audio().next().is_none());
        advance_ax_test_clock(candidate, RESTART_END);
        assert_eq!(status(candidate), AX_TEST_MASKS | AX_TEST_AI_IRQ);
        let mut hw = candidate.hw.borrow_mut();
        let mut played = hw.dsp.drain_audio();
        let batch = played.next().unwrap();
        assert_eq!(batch.rate, 32_000);
        assert_eq!(batch.samples, [0x4321, -0x2110].repeat(8));
        assert!(played.next().is_none());
    }
}

#[test]
fn guest_aram_dma_latches_descriptor_and_keeps_busy_until_completion() {
    const DSP: u32 = AX_TEST_DSP;
    const CSR: u32 = DSP + 0x0A;
    const ARAM_BUSY: u32 = 0x0200;
    const ARAM_IRQ: u32 = 0x20;
    const ARAM_IRQ_MASK: u32 = 0x40;
    const HALT: u32 = 4;
    const START: u64 = 1000;
    const END: u64 = START + 246;
    const INPUT: u32 = 0x8000_0100;
    const OUTPUT: u32 = 0x9000_0040;
    const OTHER: u32 = 0x9000_0080;
    let fixture = DiscFixture::new();
    let mut system = fixture.boot("aram-latched");
    system.mem.ram_mut(INPUT, 32).unwrap().fill(0x6A);
    system.mem.ram_mut(INPUT + 32, 32).unwrap().fill(0x55);
    let status = |system: &mut System| ax_test_ppc_access(system, AX_TEST_LHZ, CSR, 0);
    advance_ax_test_clock(&mut system, START);
    ax_test_ppc_access(&mut system, AX_TEST_STW, DSP + 0x20, 0x100);
    ax_test_ppc_access(&mut system, AX_TEST_STW, DSP + 0x24, 0x40);
    ax_test_ppc_access(&mut system, AX_TEST_STW, DSP + 0x28, 32);
    assert_eq!(status(&mut system), HALT | ARAM_BUSY);
    ax_test_ppc_access(&mut system, AX_TEST_STH, CSR, HALT | ARAM_IRQ_MASK);
    assert_eq!(status(&mut system), HALT | ARAM_IRQ_MASK | ARAM_BUSY);
    ax_test_ppc_access(&mut system, AX_TEST_STW, DSP + 0x20, 0x120);
    ax_test_ppc_access(&mut system, AX_TEST_STW, DSP + 0x24, 0x80);
    assert_eq!(system.mem.ram(OUTPUT, 32), Some([0; 32].as_slice()));

    let mut restored = fixture.boot("aram-latched-restored");
    restored.load_state(system.save_state()).unwrap();
    for system in [&mut system, &mut restored] {
        advance_ax_test_clock(system, END - 1);
        assert_eq!(system.mem.ram(OUTPUT, 32), Some([0x6A; 32].as_slice()));
        assert_eq!(system.mem.ram(OTHER, 32), Some([0; 32].as_slice()));
        assert_eq!(status(system), HALT | ARAM_IRQ_MASK | ARAM_BUSY);
    }
    advance_ax_test_clock(&mut system, END);
    assert_eq!(status(&mut system), HALT | ARAM_IRQ_MASK | ARAM_IRQ);

    // Exercise the regular guest branch-and-poll path on the restored machine.
    let poll = ACTOR + 0x900;
    for (i, op) in [AX_TEST_LHZ, 0x7084_0020, 0x4182_FFF8]
        .into_iter()
        .enumerate()
    {
        restored.mem.write_u32(poll + 4 * i as u32, op).unwrap();
    }
    let branch = poll + 12;
    let park = 0x4800_0000 | (PARK.wrapping_sub(branch) & 0x03FF_FFFC);
    restored.mem.write_u32(branch, park).unwrap();
    restored.cpu.pc = poll;
    restored.cpu.gpr[3] = CSR;
    restored.run_field(END + 1500).unwrap();
    assert_eq!(restored.cpu.pc, PARK);
    assert_eq!(restored.cpu.gpr[4], ARAM_IRQ);
    assert_eq!(status(&mut restored), HALT | ARAM_IRQ_MASK | ARAM_IRQ);

    for system in [&mut system, &mut restored] {
        ax_test_ppc_access(
            system,
            AX_TEST_STH,
            CSR,
            HALT | ARAM_IRQ_MASK | ARAM_IRQ | ARAM_BUSY,
        );
        assert_eq!(status(system), HALT | ARAM_IRQ_MASK);
    }
}
