//! E1 WPAD recalibration and sampling, following wpad_calc_recalibration
//! and wpad_calc_controller_data in src/runtime/input.rs. Each call leaves
//! the live controller and report to the next dispatch.

use super::{call, compare, word, Cpu, Mem, Native, TABLE, XER_CA};

const RECALIBRATE: u32 = 0x801d_e910;
const TICK: u32 = 0x801d_e988;
const START: u32 = 0x801d_e9d0;
const TIME: u32 = 0x801d_ea50;
const IDLE: u32 = 0x801d_ea74;
const MARKER: u32 = 0x801d_eb1c;
const CHECK: u32 = 0x801d_eb40;
const LEAVE: u32 = 0x801d_eb4c;
const COPY: u32 = 0x8000_4364;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (RECALIBRATE, 13) => (0x79e7_1c65_dbe9_a6b4, recalibrate),
        (0x801d_e954, 3) => (0xc032_8d80_45ab_4b41, second_family),
        (TICK, 6) => (0xf0e2_7f69_e578_df94, tick),
        (0x801d_e9b8, 5) => (0x9c74_ea87_8186_0f2a, finish_tick),
        (START, 5) => (0x3ffa_6e07_26c6_769d, enter),
        (0x801d_e9e4, 9) => (0x23c3_5e7c_2731_968e, channel),
        (0x801d_ea0c, 7) => (0xa4a5_2425_15d4_63c8, choose_report),
        (0x801d_ea28, 4) => (0xf4bb_52a3_fe1c_ba5f, inspect),
        (0x801d_ea38, 4) => (0xe9bb_3d82_3346_a14e, update),
        (0x801d_ea48, 2) => (0xdde9_107d_9a4f_4cec, changed),
        (TIME, 2) => (0x3d63_4156_f462_304b, time),
        (0x801d_ea58, 6) => (0x372b_6584_0c85_ba78, accept),
        (IDLE, 3) => (0xe58c_12e7_935a_9e17, mode),
        (0x801d_ea84, 9) => (0xdc5d_756e_a198_eaa2, elapsed),
        (0x801d_eaa8, 4) => (0xc2a5_510e_0d20_cb8b, expired),
        (MARKER, 3) => (0xac28_7a39_89de_8f0a, marker),
        (0x801d_eb28, 2) => (0x9164_9972_1cee_66ba, unavailable),
        (0x801d_eb30, 4) => (0x8279_33e9_6333_9db4, repeat),
        (CHECK, 2) => (0x49f8_d1c0_80e4_c88a, check),
        (LEAVE, 2) => (0x9431_56aa_50d1_cdff, leave),
        (0x801d_eb54, 4) => (0xc36b_dfc5_aa92_96ba, finish),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn recalibrate(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_sub(16);
    let offset = cpu.gpr[3] << 2;
    let slot = TABLE.wrapping_add(offset);
    let frame = mem.ram(sp, 24)?.as_ptr().addr();
    let table = mem.ram(slot, 4)?.as_ptr().addr();
    // A redirected slot could fault after the first store. In that case
    // leave all writes and fault handling to the compiled block.
    if table < frame + 24 && frame < table + 4 {
        return None;
    }
    let ctrl = word(mem, slot)?;
    let format = ctrl.wrapping_add(0x8b8);
    mem.ram(format, 4)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 20, cpu.lr).unwrap();
    mem.write_u32(sp + 12, cpu.gpr[31]).unwrap();
    let state = word(mem, format).unwrap();
    let family = state.wrapping_sub(3);
    cpu.gpr[0] = family;
    cpu.gpr[1] = sp;
    cpu.gpr[3] = state;
    cpu.gpr[5] = TABLE;
    cpu.gpr[6] = offset;
    cpu.gpr[7] = ctrl;
    cpu.gpr[8] = 0;
    compare(cpu, family.cmp(&2));
    Some(if family > 2 { 0x801d_e954 } else { 0x801d_e944 })
}

fn second_family(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let family = cpu.gpr[3].wrapping_sub(6);
    cpu.gpr[0] = family;
    compare(cpu, family.cmp(&2));
    Some(if family > 2 { TICK } else { 0x801d_e960 })
}

fn tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let field = cpu.gpr[7].wrapping_add(0x912);
    let current = u16::from_be_bytes(mem.ram(field, 2)?.try_into().ok()?);
    let next = current.wrapping_add(cpu.gpr[8] as u16);
    mem.write_u16(field, next).unwrap();
    cpu.gpr[0] = next.into();
    compare(cpu, next.cmp(&600));
    Some(if next > 600 { 0x801d_e9a0 } else { 0x801d_e9b8 })
}

fn finish_tick(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1];
    let link = word(mem, sp.wrapping_add(20))?;
    let saved = word(mem, sp.wrapping_add(12))?;
    cpu.gpr[31] = saved;
    cpu.gpr[0] = link;
    cpu.lr = link;
    cpu.gpr[1] = sp.wrapping_add(16);
    Some(link & !3)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_sub(48);
    mem.ram(sp, 56)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 52, cpu.lr).unwrap();
    cpu.gpr[11] = cpu.gpr[1];
    cpu.gpr[1] = sp;
    cpu.gpr[0] = cpu.lr;
    call(cpu, 0x802d_cd6c, 0x801d_e9e4)
}

fn channel(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let offset = cpu.gpr[3] << 2;
    let ctrl = word(mem, TABLE.wrapping_add(offset))?;
    let status = mem.ram(cpu.gpr[13].wrapping_sub(0x4c0c), 1)?[0];
    cpu.gpr[0] = status.into();
    cpu.gpr[25] = cpu.gpr[3];
    cpu.gpr[28] = 0;
    cpu.gpr[29] = ctrl;
    cpu.gpr[30] = offset;
    cpu.gpr[31] = TABLE;
    compare(cpu, status.cmp(&5));
    Some(if status == 5 { 0x801d_ea08 } else { LEAVE })
}

fn choose_report(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let ctrl = cpu.gpr[29];
    let selector = mem.ram(ctrl.wrapping_add(0x8c8), 1)?[0];
    let offset = if selector == 0 { 96 } else { 0 };
    cpu.gpr[0] = offset;
    cpu.gpr[4] = ctrl.wrapping_add(offset);
    cpu.gpr[27] = cpu.gpr[4].wrapping_add(160);
    call(cpu, 0x801b_1180, 0x801d_ea28)
}

fn inspect(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[29];
    cpu.gpr[4] = cpu.gpr[27];
    cpu.gpr[5] = cpu.gpr[29].wrapping_add(64);
    call(cpu, 0x801d_e010, 0x801d_ea38)
}

fn update(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[26] = cpu.gpr[3];
    cpu.gpr[3] = cpu.gpr[25];
    cpu.gpr[4] = cpu.gpr[27];
    call(cpu, RECALIBRATE, 0x801d_ea48)
}

fn changed(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = cpu.gpr[26] as i32;
    compare(cpu, flag.cmp(&0));
    Some(if flag == 0 { IDLE } else { TIME })
}

fn time(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[28] = 1;
    call(cpu, 0x801b_5fb0, 0x801d_ea58)
}

fn transfer(cpu: &mut Cpu, resume: u32) -> Option<u32> {
    cpu.gpr[3] = cpu.gpr[29].wrapping_add(64);
    cpu.gpr[4] = cpu.gpr[27];
    cpu.gpr[5] = 96;
    call(cpu, COPY, resume)
}

fn accept(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let field = cpu.gpr[29].wrapping_add(0x8f0);
    mem.ram(field, 8)?;
    mem.write_u32(field, cpu.gpr[3]).unwrap();
    mem.write_u32(field + 4, cpu.gpr[4]).unwrap();
    transfer(cpu, 0x801d_ea70)
}

fn mode(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mode = mem.ram(cpu.gpr[13].wrapping_sub(0x4bc2), 1)?[0];
    cpu.gpr[0] = mode.into();
    compare(cpu, mode.cmp(&0));
    Some(if mode == 0 { MARKER } else { 0x801d_ea80 })
}

struct SampleClock {
    last: u64,
    bus: u32,
}

impl SampleClock {
    fn read(mem: &Mem, ctrl: u32) -> Option<Self> {
        let last = u64::from_be_bytes(mem.ram(ctrl.wrapping_add(0x8f0), 8)?.try_into().ok()?);
        Some(Self {
            last,
            bus: word(mem, 0x8000_00f8)?,
        })
    }
}

fn elapsed(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let clock = SampleClock::read(mem, cpu.gpr[29])?;
    let now = (u64::from(cpu.gpr[3]) << 32) | u64::from(cpu.gpr[4]);
    let delta = now.wrapping_sub(clock.last);
    cpu.xer = (cpu.xer & !XER_CA) | if now >= clock.last { XER_CA } else { 0 };
    cpu.gpr[0] = clock.bus;
    cpu.gpr[3] = (delta >> 32) as u32;
    cpu.gpr[4] = delta as u32;
    cpu.gpr[5] = 0;
    cpu.gpr[6] = clock.bus >> 2;
    cpu.gpr[7] = (clock.last >> 32) as u32;
    call(cpu, 0x802d_cec4, 0x801d_eaa8)
}

fn expired(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mode = mem.ram(cpu.gpr[13].wrapping_sub(0x4bc2), 1)?[0];
    let limit = i32::from(mode) * 60;
    let elapsed = cpu.gpr[4] as i32;
    cpu.gpr[0] = limit as u32;
    compare(cpu, elapsed.cmp(&limit));
    Some(if elapsed > limit { 0x801d_eab8 } else { MARKER })
}

fn marker(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let status = mem.ram(cpu.gpr[29].wrapping_add(0x69), 1)?[0] as i8;
    cpu.gpr[0] = status as u32;
    compare(cpu, status.cmp(&0));
    Some(if status == 0 { CHECK } else { 0x801d_eb28 })
}

fn unavailable(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let status = cpu.gpr[0] as i32;
    compare(cpu, status.cmp(&-7));
    Some(if status == -7 { CHECK } else { 0x801d_eb30 })
}

fn repeat(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    transfer(cpu, CHECK)
}

fn check(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let accepted = cpu.gpr[28] as i32;
    compare(cpu, accepted.cmp(&0));
    Some(if accepted == 0 { LEAVE } else { 0x801d_eb48 })
}

fn leave(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[11] = cpu.gpr[1].wrapping_add(48);
    call(cpu, 0x802d_cdb8, 0x801d_eb54)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let link = word(mem, cpu.gpr[1].wrapping_add(52))?;
    cpu.gpr[0] = link;
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(48);
    cpu.lr = link;
    Some(link & !3)
}
#[cfg(test)]
mod tests {
    use super::super::super::checks::{decline, NoIo};
    use super::*;
    use guest_mem::CHUNK;

    #[test]
    fn clock_remains_owned_after_ram_is_dropped() {
        let clock = {
            let mut m = Mem::new(Box::new(NoIo));
            m.write_u64(0x8001_08f0, 0x0102_0304_aabb_ccdd).unwrap();
            m.write_u32(0x8000_00f8, 44).unwrap();
            SampleClock::read(&m, 0xc001_0000).unwrap()
        };
        assert_eq!(clock.last, 0x0102_0304_aabb_ccdd);
        assert_eq!(clock.bus, 44);
    }

    #[test]
    fn selection_and_acceptance_stop_at_calls_and_recheck_the_clock() {
        let mut m = Mem::new(Box::new(NoIo));
        let ctrl = 0x8002_0000;
        let mut c = Cpu::new();
        c.gpr[29] = ctrl;
        c.gpr[3] = 77;
        for selector in [0, 1, 255] {
            m.write_u8(ctrl + 0x8c8, selector).unwrap();
            assert_eq!(choose_report(&mut c, &mut m), Some(0x801b_1180));
            assert_eq!(c.gpr[27], ctrl + if selector == 0 { 0x100 } else { 0xa0 });
            assert_eq!(c.lr, 0x801d_ea28);
            assert_eq!(c.gpr[3], 77);
        }
        let view = m.view();
        let chunk = view.offset(ctrl + 0x8f0, 8).unwrap() / CHUNK;
        view.watch(chunk);
        let before = view.chunk_gen(chunk);
        c.gpr[3] = u32::MAX;
        c.gpr[4] = 7;
        assert_eq!(accept(&mut c, &mut m), Some(COPY));
        assert_eq!(view.chunk_gen(chunk), before + 2);
        assert_eq!(&c.gpr[3..6], &[ctrl + 64, ctrl + 160, 96]);
        assert_eq!(c.calls, 4);
        m.write_u64(ctrl + 0x8f0, 4).unwrap();
        c.gpr[3] = 0;
        c.gpr[4] = 3;
        assert_eq!(elapsed(&mut c, &mut m), Some(0x802d_cec4));
        assert_eq!(&c.gpr[3..5], &[u32::MAX; 2]);
        assert_eq!(c.xer & XER_CA, 0);
    }

    #[test]
    fn calibration_declines_redirected_table_and_clock_store_is_atomic_on_fault() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[1] = (TABLE | 0x4000_0000) + 16;
        c.gpr[3] = 0;
        decline(recalibrate, &mut c, &mut m);
        c.gpr[29] = 0x8180_0000 - 0x8f4;
        decline(accept, &mut c, &mut m);
        c.gpr[7] = 0xcc00_0000;
        decline(tick, &mut c, &mut m);
    }
}
