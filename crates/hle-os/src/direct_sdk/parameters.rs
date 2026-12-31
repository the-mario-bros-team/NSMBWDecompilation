//! Per-voice work and table transfers in src/audio/ax.rs::ax_sync_p_bs.
//! Cache operations, pool lookup and service routines execute separately.
//! Pool zero's link and parameter stores remain in voice.rs.

use super::{compare, store, word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

const ENTER: u32 = 0x801a_2b10;
const INVALIDATE: u32 = 0x801a_2b24;
const AUX: u32 = 0x801a_2b40;
const COST: u32 = 0x801a_2b54;
const CLASS: u32 = 0x801a_2b7c;
const HEAD: u32 = 0x801a_2b84;
const MIX: u32 = 0x801a_2b8c;
const DEPOP: u32 = 0x801a_2b9c;
const STATE: u32 = 0x801a_2bbc;
const FILTER: u32 = 0x801a_2bc8;
const SECOND: u32 = 0x801a_2bdc;
const REMOTE: u32 = 0x801a_2bec;
const RATE: u32 = 0x801a_2bfc;
const SAMPLE: u32 = 0x801a_2c14;
const CHANNELS: u32 = 0x801a_2c4c;
const LIMIT: u32 = 0x801a_2d18;
const SERVICE: u32 = 0x801a_2d24;
const QUIET: u32 = 0x801a_2d68;
const NEXT: u32 = 0x801a_2d70;
const MORE: u32 = 0x801a_2d7c;
const COUNT: u32 = 0x801a_2d84;
const ZERO: u32 = 0x801a_2d8c;
const POOL: u32 = 0x801a_2d98;
const DRAIN: u32 = 0x801a_2db0;
const FREE: u32 = 0x801a_2de0;
const FLUSH: u32 = 0x801a_2de8;
const FLUSH_AUX: u32 = 0x801a_2df8;
const RESTORE: u32 = 0x801a_2e08;
const FINISH: u32 = 0x801a_2e10;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTER, 5) => (0xd9bf_be06_ed5c_25ec, enter),
        (INVALIDATE, 7) => (0x3383_be2d_08fa_7dde, table::<false, false>),
        (AUX, 4) => (0xea8e_c8c0_3cc5_7780, table::<true, false>),
        (COST, 12) => (0xa799_835c_97b7_82b3, cost),
        (CLASS, 2) => (0x4219_8a4c_86d6_a908, class),
        (HEAD, 2) => (0x7fd6_ce97_2107_4a4d, head),
        (MIX, 3) => (0xa8ec_a4fc_ecd9_43d6, field::<0x6c, 1, 0x801a_2b98, DEPOP>),
        (DEPOP, 3) => (0xaf4d_3c99_287d_45cc, depop),
        (STATE, 3) => (0x62fd_5a56_b345_f12f, field::<0x38, 1, FILTER, QUIET>),
        (FILTER, 4) => (0x73d9_32ca_e22c_3c89, filter),
        (SECOND, 3) => (0xffda_1592_1939_7796, field::<0xea, 0, REMOTE, 0x801a_2be8>),
        (REMOTE, 3) => (0xa8ec_a4fc_ecd9_43d6, field::<0x6c, 1, 0x801a_2bf8, RATE>),
        (RATE, 6) => (0x7dab_73a1_920e_da88, rate),
        (SAMPLE, 6) => (0x8e85_ddba_a60c_a9cc, sample),
        (CHANNELS, 17) => (0x3cc4_4931_47ad_4242, channels),
        (LIMIT, 3) => (0x025e_aa90_2181_8242, limit),
        (SERVICE, 2) => (0x6277_9d85_eb0d_ead1, service::<0x801a_2d2c>),
        (QUIET, 2) => (0x6277_d985_eb0e_50c5, service::<NEXT>),
        (NEXT, 5) => (0xfd9b_9b86_62a4_28d6, next),
        (MORE, 2) => (0xa0b9_2886_044d_4e6b, more),
        (COUNT, 2) => (0x4be7_5c77_9c55_7eee, count),
        (ZERO, 3) => (0xab74_b845_4d18_b4f4, zero),
        (POOL, 3) => (0x7e89_ddf0_62e8_00de, pool),
        (DRAIN, 5) => (0x6f49_f287_9aa0_289b, drain),
        (FREE, 2) => (0x456f_b5e5_271a_b607, free),
        (FLUSH, 4) => (0x8442_8a09_dede_e219, table::<false, true>),
        (FLUSH_AUX, 4) => (0xea95_64c0_3cca_ec42, table::<true, true>),
        (RESTORE, 2) => (0x8899_b2aa_dbc8_4f56, restore),
        (FINISH, 4) => (0xc36b_dfc5_aa92_96ba, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

struct VoiceTables {
    parameters: u32,
    auxiliary: u32,
    count: u32,
    counter: u32,
    cost: u32,
    limit: u32,
}

impl VoiceTables {
    fn at(cpu: &Cpu) -> Self {
        let sda = cpu.gpr[13];
        Self {
            parameters: sda.wrapping_sub(0x5078),
            auxiliary: sda.wrapping_sub(0x5074),
            count: sda.wrapping_sub(0x506c),
            counter: sda.wrapping_sub(0x5068),
            cost: sda.wrapping_sub(0x5064),
            limit: sda.wrapping_sub(0x5060),
        }
    }
}

fn call(cpu: &mut Cpu, target: u32, link: u32) -> Option<u32> {
    cpu.lr = link;
    cpu.calls += 1;
    Some(target)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = cpu.gpr[1];
    let sp = frame.wrapping_sub(48);
    let return_slot = frame.wrapping_add(4);
    mem.ram(return_slot, 4)?;
    store(mem, sp, frame)?;
    mem.write_u32(return_slot, cpu.lr).unwrap();
    cpu.gpr[0] = cpu.lr;
    cpu.gpr[1] = sp;
    cpu.gpr[11] = frame;
    call(cpu, 0x802d_cd6c, INVALIDATE)
}

// Calls can change either table or the voice count. Reread both at
// each transfer and keep the guest's wrapping byte counts.
fn table<const AUXILIARY: bool, const WRITE: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let t = VoiceTables::at(cpu);
    let count = word(mem, t.count)?;
    let base = word(mem, if AUXILIARY { t.auxiliary } else { t.parameters })?;
    if !WRITE && !AUXILIARY {
        store(mem, t.counter, 0)?;
        cpu.gpr[25] = cpu.gpr[3];
        cpu.gpr[29] = 0;
    }
    let link = match (WRITE, AUXILIARY) {
        (false, false) => AUX,
        (false, true) => 0x801a_2b50,
        (true, false) => FLUSH_AUX,
        (true, true) => RESTORE,
    };
    cpu.gpr[0] = count;
    cpu.gpr[3] = base;
    cpu.gpr[4] = count.wrapping_mul(if AUXILIARY { 0x40 } else { 0x140 });
    call(cpu, if WRITE { 0x801a_c470 } else { 0x801a_c440 }, link)
}

fn cost(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let count = word(mem, VoiceTables::at(cpu).count)?;
    let total = cpu.gpr[3].wrapping_add(count.wrapping_mul(600));
    cpu.gpr[0] = total;
    cpu.gpr[27] = 31;
    cpu.gpr[28] = total.wrapping_add(cpu.gpr[25]).wrapping_add(32);
    cpu.gpr[30] = 0x8032_e398;
    cpu.gpr[31] = 0x8032_e418;
    class(cpu, mem)
}

fn class(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[27];
    call(cpu, 0x801a_00c0, HEAD)
}

fn head(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[26] = cpu.gpr[3];
    Some(MORE)
}

fn half(cpu: &Cpu, mem: &Mem, offset: u32) -> Option<u32> {
    let addr = cpu.gpr[26].wrapping_add(offset);
    Some(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?) as u32)
}

// All tested values are zero-extended halfwords, so signed and unsigned
// comparisons give the same ordering against zero or one.
fn field<const OFFSET: u32, const EXPECTED: u32, const YES: u32, const NO: u32>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let value = half(cpu, mem, OFFSET)?;
    cpu.gpr[0] = value;
    compare(cpu, value.cmp(&EXPECTED));
    Some(if value == EXPECTED { YES } else { NO })
}

fn depop(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pending = word(mem, cpu.gpr[26].wrapping_add(32))?;
    cpu.gpr[0] = pending;
    compare(cpu, (pending as i32).cmp(&0));
    Some(if pending == 0 { STATE } else { 0x801a_2ba8 })
}

fn filter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pc = field::<0xe2, 0, SECOND, 0x801a_2bd8>(cpu, mem)?;
    cpu.gpr[28] = cpu.gpr[28].wrapping_add(387);
    Some(pc)
}

fn rate(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let kind = half(cpu, mem, 0x30)?;
    let high = half(cpu, mem, 0xce)?;
    let low = half(cpu, mem, 0xd0)?;
    cpu.gpr[0] = high;
    cpu.gpr[3] = kind;
    cpu.gpr[4] = (high << 16) | low;
    compare(cpu, kind.cmp(&0));
    Some(if kind == 0 { SAMPLE } else { 0x801a_2c2c })
}

fn sample(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let rate = (cpu.gpr[4] << 9).wrapping_add(0x8000) >> 16;
    cpu.gpr[0] = rate + 0x619;
    cpu.gpr[3] = rate;
    Some(CHANNELS)
}

struct ChannelCosts {
    main: u32,
    aux_a: u32,
    aux_b: u32,
    aux_c: u32,
}

impl ChannelCosts {
    fn read(cpu: &Cpu, mem: &Mem) -> Option<Self> {
        let bits = word(mem, cpu.gpr[26].wrapping_add(0x34))?;
        let base = cpu.gpr[30];
        let table = mem.ram(base, 128)?;
        let lookup = |index: u32| {
            let offset = (index & 0x7c) as usize;
            u32::from_be_bytes(table[offset..offset + 4].try_into().unwrap())
        };
        Some(Self {
            main: lookup(bits >> 24),
            aux_a: lookup(bits >> 14),
            aux_b: lookup(bits >> 19),
            aux_c: lookup(bits << 2),
        })
    }
}

fn channels(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let costs = ChannelCosts::read(cpu, mem)?;
    let remote = half(cpu, mem, 0xfe)?;
    let base = cpu.gpr[28]
        .wrapping_add(cpu.gpr[0])
        .wrapping_add(costs.main);
    let aux = costs
        .aux_a
        .wrapping_add(costs.aux_b)
        .wrapping_add(costs.aux_c);
    cpu.gpr[0] = aux;
    cpu.gpr[3] = base;
    cpu.gpr[4] = costs.aux_a;
    cpu.gpr[5] = costs.aux_b;
    cpu.gpr[6] = costs.main;
    cpu.gpr[28] = base.wrapping_add(aux);
    compare(cpu, remote.cmp(&1));
    Some(if remote == 1 { 0x801a_2c90 } else { LIMIT })
}

fn limit(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let max = word(mem, VoiceTables::at(cpu).limit)?;
    cpu.gpr[0] = max;
    compare(cpu, max.cmp(&cpu.gpr[28]));
    Some(if max > cpu.gpr[28] {
        SERVICE
    } else {
        0x801a_2d30
    })
}

fn service<const LINK: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[26];
    call(cpu, 0x801a_25c0, LINK)
}

fn next(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let node = cpu.gpr[26];
    let link = word(mem, node)?;
    let depop = node.wrapping_add(32);
    mem.ram(depop, 4)?;
    store(mem, node.wrapping_add(28), cpu.gpr[29])?;
    mem.write_u32(depop, cpu.gpr[29]).unwrap();
    cpu.gpr[26] = link;
    more(cpu, mem)
}

fn more(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let node = cpu.gpr[26] as i32;
    compare(cpu, node.cmp(&0));
    Some(if node == 0 { COUNT } else { MIX })
}

fn count(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let class = cpu.gpr[27];
    let left = class.wrapping_sub(1);
    cpu.xer = (cpu.xer & !XER_CA) | if class != 0 { XER_CA } else { 0 };
    cpu.gpr[27] = left;
    compare(cpu, (left as i32).cmp(&0));
    Some(if left == 0 { ZERO } else { CLASS })
}

fn zero(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    store(mem, VoiceTables::at(cpu).cost, cpu.gpr[28])?;
    cpu.gpr[3] = 0;
    call(cpu, 0x801a_00c0, POOL)
}

fn pool(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[25] = cpu.gpr[3];
    cpu.gpr[26] = 0;
    Some(FREE)
}

fn drain(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let index = word(mem, cpu.gpr[25].wrapping_add(24))?;
    let table = word(mem, VoiceTables::at(cpu).parameters)?;
    let offset = index.wrapping_mul(0x140);
    cpu.gpr[0] = offset;
    cpu.gpr[3] = table.wrapping_add(offset);
    call(cpu, 0x801a_2450, 0x801a_2dc4)
}

fn free(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let node = cpu.gpr[25] as i32;
    compare(cpu, node.cmp(&0));
    Some(if node == 0 { FLUSH } else { 0x801a_2da4 })
}

fn restore(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[11] = cpu.gpr[1].wrapping_add(48);
    call(cpu, 0x802d_cdb8, FINISH)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let link = word(mem, sp.wrapping_add(52))?;
    cpu.gpr[0] = link;
    cpu.gpr[1] = sp.wrapping_add(48);
    cpu.lr = link;
    Some(link & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_SO};

    const NODE: u32 = 0x9001_8001;
    const SP: u32 = 0x8000_7000;
    const GLOBALS: u32 = 0x8000_e080;
    const TABLE: u32 = 0x8002_0000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut mem = Mem::new(Box::new(NoIo));
        mem.track_writes();
        for addr in [NODE, SP - 48, GLOBALS - 0x5080, TABLE, END - 1024] {
            mem.mark_code(addr, 1024).unwrap();
        }
        mem.clear_dirty();
        mem
    }

    fn registers(pc: u32) -> Cpu {
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.gpr.fill(0x8162_0345);
        cpu.gpr[1] = SP;
        cpu.gpr[13] = GLOBALS;
        cpu.gpr[25] = NODE;
        cpu.gpr[26] = NODE;
        cpu.gpr[30] = TABLE;
        cpu.lr = 0x8123_4567;
        cpu.cr = 0xf765_4321;
        cpu.xer = XER_CA | XER_SO;
        cpu.calls = 12;
        cpu.cycles = 23;
        cpu
    }

    #[test]
    fn cache_calls_reload_live_tables_and_wrapping_sizes() {
        let mut cpu = registers(INVALIDATE);
        let mut mem = memory();
        let t = VoiceTables::at(&cpu);
        mem.write_u32(t.parameters, TABLE).unwrap();
        mem.write_u32(t.counter, 22).unwrap();
        mem.write_u32(t.count, u32::MAX).unwrap();
        assert_eq!(table::<false, false>(&mut cpu, &mut mem), Some(0x801a_c440));
        assert_eq!(word(&mem, t.counter), Some(0));
        assert_eq!(
            (cpu.gpr[3], cpu.gpr[4], cpu.lr),
            (TABLE, 0u32.wrapping_sub(320), AUX)
        );
        mem.write_u32(t.auxiliary, NODE).unwrap();
        mem.write_u32(t.count, 7).unwrap();
        assert_eq!(table::<true, false>(&mut cpu, &mut mem), Some(0x801a_c440));
        assert_eq!((cpu.gpr[3], cpu.gpr[4], cpu.lr), (NODE, 448, 0x801a_2b50));
        mem.write_u32(t.auxiliary, TABLE + 4).unwrap();
        mem.write_u32(t.count, 2).unwrap();
        assert_eq!(table::<true, true>(&mut cpu, &mut mem), Some(0x801a_c470));
        assert_eq!((cpu.gpr[3], cpu.gpr[4], cpu.lr), (TABLE + 4, 128, RESTORE));
        assert_eq!((cpu.pc, cpu.cycles, cpu.calls), (INVALIDATE, 23, 15));
    }

    #[test]
    fn channel_costs_read_each_lane_and_wrap() {
        let mut cpu = registers(CHANNELS);
        let mut mem = memory();
        mem.write_u32(NODE + 0x34, (4 << 24) | (8 << 14) | (12 << 19) | 4)
            .unwrap();
        for i in 1..=4 {
            mem.write_u32(TABLE + 4 * i, i).unwrap();
        }
        cpu.gpr[28] = u32::MAX;
        cpu.gpr[0] = 2;
        assert_eq!(channels(&mut cpu, &mut mem), Some(LIMIT));
        assert_eq!(&cpu.gpr[3..=6], &[2, 2, 3, 1]);
        assert_eq!((cpu.gpr[0], cpu.gpr[28]), (9, 11));
    }

    #[test]
    fn late_device_access_leaves_cpu_and_watched_stores_untouched() {
        let mut cpu = registers(NEXT);
        let mut mem = memory();
        cpu.gpr[26] = END - 32;
        mem.write_u32(END - 4, 0xfeed_1234).unwrap();
        decline(next, &mut cpu, &mut mem);
        assert_eq!(word(&mem, END - 4), Some(0xfeed_1234));
        cpu.gpr[26] = NODE;
        cpu.gpr[30] = 0xcc00_0000;
        decline(channels, &mut cpu, &mut mem);
        cpu.gpr[13] = 0xcc00_5078;
        decline(table::<false, false>, &mut cpu, &mut mem);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |cpu: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| cpu.step(m));
        let limits = [
            0,
            1,
            2,
            0x1234_5678,
            0x7fff_ffff,
            0x8000_0000,
            0xfefe_4210,
            u32::MAX,
        ];
        for i in 0..64 {
            let mut cpu = registers(pc);
            let (a, b) = (limits[i / 8], limits[i % 8]);
            let t = VoiceTables::at(&cpu);
            cpu.gpr[0] = a;
            cpu.gpr[3] = b;
            cpu.gpr[4] = a ^ b;
            cpu.gpr[27] = a;
            cpu.gpr[28] = b;
            cpu.gpr[29] = !b;
            cpu.xer = [0, XER_SO, XER_CA, XER_SO | XER_CA][i % 4];
            if pc == FREE {
                cpu.gpr[25] = a;
            }
            if pc == MORE {
                cpu.gpr[26] = a;
            }
            if pc == CHANNELS && i % 2 == 1 {
                cpu.gpr[30] = TABLE | 0x4000_0000;
            }
            for m in [&mut *mem, &mut *oracle] {
                m.write_u32(t.count, a).unwrap();
                m.write_u32(t.parameters, b).unwrap();
                m.write_u32(t.auxiliary, !a).unwrap();
                m.write_u32(t.counter, a).unwrap();
                m.write_u32(t.limit, a).unwrap();
                m.write_u32(NODE, b).unwrap();
                m.write_u32(NODE + 0x18, a).unwrap();
                m.write_u32(NODE + 0x20, a).unwrap();
                m.write_u32(NODE + 0x34, (a ^ b).wrapping_mul(0x1537_a68b))
                    .unwrap();
                m.write_u32(NODE + 0xce, b).unwrap();
                for off in [0x30, 0x38, 0x6c, 0xe2, 0xea, 0xfe] {
                    m.write_u16(NODE + off, a as u16).unwrap();
                }
                for j in 0..32u32 {
                    m.write_u32(TABLE + 4 * j, b.wrapping_add(37 * j)).unwrap();
                }
                m.write_u32(SP + 52, a).unwrap();
                m.clear_dirty();
            }
            let mut expected = cpu.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(
                run(&mut cpu, mem),
                Some(expected.pc),
                "block {pc:x} case {i}"
            );
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&cpu, &expected, mem, oracle);
        }
        let mut cpu = registers(pc);
        match pc {
            ENTER => cpu.gpr[1] = END - 4,
            INVALIDATE => cpu.gpr[13] = END + 0x5068,
            RATE => cpu.gpr[26] = END - 0xd0,
            CHANNELS => cpu.gpr[26] = END - 0xfe,
            NEXT => cpu.gpr[26] = END - 32,
            DRAIN => cpu.gpr[13] = END + 0x5078,
            FINISH => cpu.gpr[1] = END - 52,
            _ => return,
        }
        let mut expected = cpu.clone();
        for m in [&mut *mem, &mut *oracle] {
            m.clear_dirty();
        }
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })), "block {pc:x}");
        decline(run, &mut cpu, mem);
        assert!(step(&mut cpu, mem) == fault);
        check(&cpu, &expected, mem, oracle);
    }

    #[test]
    fn recorded_parameter_operations_match_steps_and_reject_patches() {
        recorded(ENTER..0x801a_2e20, 29, memory, select, differential);
    }
}
