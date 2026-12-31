//! WPAD report comparisons and decay counters. Field widths and limits
//! follow wpad_is_controller_data_changed in src/runtime/dvd.rs.
//! The preceding delta may have been negated in a separate block.

use super::{compare, word, Cpu, Mem, Native, XER_CA};

const ENTER: u32 = 0x801d_e010;
const POSITION: u32 = 0x801d_e05c;
const EXTRA: u32 = 0x801d_e16c;
const STATUS: u32 = 0x801d_e360;
const RETURN: u32 = 0x801d_e8ec;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTER, 9) => (0xff92_091f_84a0_92f3, enter),
        (0x801d_e034, 3) => (0x08ca_df8a_e773_7949, status::<4, 0x801d_e048, 0x801d_e040>),
        (0x801d_e040, 2) => (0xb829_ff7f_4779_e62c, accept::<0x801d_e048>),
        (0x801d_e048, 3) => (0x69d7_f249_987c_cb62, status::<5, POSITION, 0x801d_e054>),
        (0x801d_e054, 2) => (0xb82a_0b7f_4779_fa90, accept::<POSITION>),
        (POSITION, 10) => (0xd821_29c7_0465_044b, position),
        (0x801d_e088, 9) => (0x0ea9_9877_19a1_a4e0, next_position::<true>),
        (0x801d_e0b0, 9) => (0xded8_6aee_702b_465c, next_position::<false>),
        (0x801d_e0d8, 8) => (0xd518_3abd_5e0e_e3ff, position_flags),
        (0x801d_e128, 12) => (0x6915_740b_c45e_deeb, decay::<false>),
        (0x801d_e158, 3) => (0xbe06_6508_57f7_8885, check_count::<0x8f8, EXTRA>),
        (EXTRA, 7) => (0x1e86_a8f3_acb4_2c04, extra),
        (0x801d_e18c, 9) => (0xa75c_bd17_3453_406f, component::<8, 9, 0, 6, 7, 8, 11>),
        (0x801d_e1b4, 9) => (0x78ad_95a8_ebcf_094a, component::<16, 11, 6, 7, 8, 9, 12>),
        (0x801d_e1dc, 9) => (0x5428_93d4_59da_79cf, component::<18, 12, 7, 8, 9, 11, 29>),
        (0x801d_e204, 9) => (0x1ecc_70d8_0e32_20e3, component::<24, 29, 8, 9, 11, 12, 29>),
        (0x801d_e22c, 9) => (
            0x3900_c8e2_4b70_1c15,
            component::<26, 29, 9, 11, 12, 30, 29>,
        ),
        (0x801d_e254, 9) => (0x7ea4_fdfa_a1d4_96c3, last_pair::<false>),
        (0x801d_e27c, 9) => (0x6a81_f15f_2422_1337, last_pair::<true>),
        (0x801d_e2a4, 13) => (0x6f04_e9b8_da8e_6388, extra_flags),
        (0x801d_e30c, 13) => (0x7bd4_927c_b9cb_3bbb, decay::<true>),
        (0x801d_e340, 3) => (0xccf5_b364_87b9_64b3, check_count::<0x8fa, 0x801d_e354>),
        (0x801d_e354, 6) => (0xf641_aff7_2c45_a4a9, finish_extra),
        (STATUS, 3) => (0x463b_cd82_7dad_18f1, status::<4, 0x801d_e36c, RETURN>),
        (0x801d_e36c, 3) => (0x3dbb_f04c_f31c_a026, status::<5, 0x801d_e378, RETURN>),
        (0x801d_e378, 4) => (0x3e5e_96de_6b01_fab9, format),
        (RETURN, 7) => (0x3250_ca43_f346_d6d0, finish),
        _ => return None,
    };
    (super::super::fingerprint(words) == expected).then_some(run)
}

fn half(mem: &Mem, addr: u32) -> Option<u32> {
    Some(u16::from_be_bytes(mem.ram(addr, 2)?.try_into().ok()?) as u32)
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_sub(32);
    let format = cpu.gpr[3].wrapping_add(0x8b8);
    mem.ram(sp, 32)?;
    mem.ram(format, 4)?;
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    for i in (28..=31).rev() {
        mem.write_u32(sp + 16 + 4 * (i - 28) as u32, cpu.gpr[i])
            .unwrap();
    }
    let mode = word(mem, format).unwrap();
    cpu.gpr[0] = mode;
    cpu.gpr[1] = sp;
    cpu.gpr[10] = 0;
    compare(cpu, mode.cmp(&14));
    Some(if mode == 14 { STATUS } else { 0x801d_e034 })
}

fn status<const REG: usize, const OK: u32, const ERROR: u32>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let state = mem.ram(cpu.gpr[REG].wrapping_add(41), 1)?[0] as i8;
    cpu.gpr[0] = state as u32;
    compare(cpu, state.cmp(&0));
    Some(if state == 0 { OK } else { ERROR })
}

fn accept<const NEXT: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let state = cpu.gpr[0] as i32;
    compare(cpu, state.cmp(&-7));
    Some(if state == -7 { NEXT } else { STATUS })
}

// Capture only the pair sampled at this boundary. Neither pointer
// nor the bytes are retained after returning to the dispatcher.
struct SamplePair {
    first: i16,
    second: i16,
}

impl SamplePair {
    fn read(cpu: &Cpu, mem: &Mem, offset: u32) -> Option<Self> {
        Some(Self {
            first: half(mem, cpu.gpr[4].wrapping_add(offset))? as i16,
            second: half(mem, cpu.gpr[5].wrapping_add(offset))? as i16,
        })
    }

    fn publish(
        self,
        cpu: &mut Cpu,
        first: usize,
        second: usize,
        diff: usize,
        next: u32,
    ) -> Option<u32> {
        let delta = i32::from(self.first) - i32::from(self.second);
        cpu.gpr[first] = self.first as u32;
        cpu.gpr[second] = self.second as u32;
        cpu.gpr[diff] = delta as u32;
        compare(cpu, delta.cmp(&0));
        Some(if delta < 0 { next - 4 } else { next })
    }
}

// Keep the intermediate registers from the signed threshold test.
// The shift copies a discarded one into CA only for negative inputs.
struct Threshold {
    shifted: u32,
    difference: u32,
    exceeded: u32,
}
fn threshold(cpu: &mut Cpu, value: u32, limit: u32) -> Threshold {
    let bits = value ^ limit;
    let shifted = ((bits as i32) >> 1) as u32;
    let difference = shifted.wrapping_sub(bits & value);
    cpu.xer = (cpu.xer & !XER_CA)
        | if bits & 0x8000_0001 == 0x8000_0001 {
            XER_CA
        } else {
            0
        };
    Threshold {
        shifted,
        difference,
        exceeded: difference >> 31,
    }
}

fn position(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let first = half(mem, cpu.gpr[4])?;
    let second = half(mem, cpu.gpr[5])?;
    let pair = SamplePair::read(cpu, mem, 4)?;
    cpu.gpr[0] = u32::from(first != second);
    cpu.gpr[6] = second.wrapping_sub(first);
    cpu.gpr[7] = first;
    pair.publish(cpu, 8, 9, 10, 0x801d_e088)
}

fn next_position<const Y: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pair = SamplePair::read(cpu, mem, if Y { 2 } else { 6 })?;
    let t = threshold(cpu, cpu.gpr[if Y { 10 } else { 11 }], 12);
    cpu.gpr[7] = t.shifted;
    if Y {
        cpu.gpr[6] = t.difference;
        cpu.gpr[10] = t.exceeded;
    } else {
        cpu.gpr[6] = t.exceeded;
    }
    pair.publish(cpu, 8, 9, 11, if Y { 0x801d_e0b0 } else { 0x801d_e0d8 })
}

fn position_flags(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let t = threshold(cpu, cpu.gpr[11], 12);
    let flags = t.exceeded | cpu.gpr[6] | cpu.gpr[10];
    cpu.gpr[6] = flags;
    cpu.gpr[7] = t.exceeded;
    cpu.gpr[8] = t.shifted;
    compare(cpu, (flags as i32).cmp(&0));
    Some(if flags == 0 { 0x801d_e128 } else { 0x801d_e0f8 })
}

fn extra(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pair = SamplePair::read(cpu, mem, 10)?;
    cpu.gpr[7] = 0;
    cpu.gpr[10] = cpu.gpr[0] & 255;
    pair.publish(cpu, 6, 8, 9, 0x801d_e18c)
}

fn component<
    const OFFSET: u32,
    const PREV: usize,
    const FLAG: usize,
    const SHIFT: usize,
    const FIRST: usize,
    const SECOND: usize,
    const DIFF: usize,
>(
    cpu: &mut Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let pair = SamplePair::read(cpu, mem, OFFSET)?;
    let t = threshold(cpu, cpu.gpr[PREV], 2);
    cpu.gpr[FLAG] = t.exceeded;
    cpu.gpr[SHIFT] = t.shifted;
    pair.publish(cpu, FIRST, SECOND, DIFF, cpu.pc + 40)
}

fn last_pair<const LAST: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pair = SamplePair::read(cpu, mem, if LAST { 34 } else { 32 })?;
    let t = threshold(cpu, cpu.gpr[if LAST { 28 } else { 29 }], 2);
    cpu.gpr[11] = t.difference;
    if LAST {
        cpu.gpr[12] = t.exceeded;
        pair.publish(cpu, 31, 30, 28, 0x801d_e2a4)
    } else {
        cpu.gpr[12] = t.shifted;
        cpu.gpr[29] = t.exceeded;
        pair.publish(cpu, 30, 31, 28, 0x801d_e27c)
    }
}

fn extra_flags(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let t = threshold(cpu, cpu.gpr[28], 2);
    let upper = cpu.gpr[12] | cpu.gpr[29] | cpu.gpr[7] | cpu.gpr[6];
    let flags = upper | cpu.gpr[9] | cpu.gpr[8] | cpu.gpr[0] | t.exceeded;
    cpu.gpr[0] = flags;
    cpu.gpr[6] = upper;
    cpu.gpr[7] = t.exceeded;
    cpu.gpr[8] = t.shifted;
    cpu.gpr[11] = cpu.gpr[28] ^ 2;
    compare(cpu, (flags as i32).cmp(&0));
    Some(if flags == 0 { 0x801d_e30c } else { 0x801d_e2d8 })
}

fn decay<const EXTRA_GROUP: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let base = cpu.gpr[13].wrapping_sub(0x5e80);
    let period_addr = base.wrapping_add(if EXTRA_GROUP { 2 } else { 0 });
    let tick = cpu.gpr[3].wrapping_add(if EXTRA_GROUP { 0x900 } else { 0x8fe });
    let period = half(mem, period_addr)?;
    let next = half(mem, tick)? + 1;
    let remainder = next.checked_rem(period).unwrap_or(next) & 0xffff;
    mem.write_u16(tick, remainder as u16).unwrap();
    let reloaded = half(mem, period_addr).unwrap();
    let end = reloaded.wrapping_sub(1);
    cpu.gpr[7] = remainder;
    if EXTRA_GROUP {
        cpu.gpr[0] = end;
        cpu.gpr[6] = reloaded;
        cpu.gpr[8] = base;
    } else {
        cpu.gpr[6] = end;
        cpu.gpr[8] = next;
    }
    compare(cpu, (remainder as i32).cmp(&(end as i32)));
    Some(match (EXTRA_GROUP, remainder == end) {
        (false, false) => EXTRA,
        (false, true) => 0x801d_e158,
        (true, false) => 0x801d_e354,
        (true, true) => 0x801d_e340,
    })
}

fn check_count<const OFFSET: u32, const SKIP: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let value = half(mem, cpu.gpr[3].wrapping_add(OFFSET))?;
    cpu.gpr[6] = value;
    compare(cpu, value.cmp(&0));
    Some(if value == 0 { SKIP } else { cpu.pc + 12 })
}

fn finish_extra(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let pc = status::<4, 0x801d_e36c, RETURN>(cpu, mem)?;
    cpu.gpr[6] = 0;
    cpu.gpr[10] &= 255;
    Some(pc)
}

fn format(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let mode = word(mem, cpu.gpr[3].wrapping_add(0x8b8))?;
    let index = mode.wrapping_sub(3);
    cpu.gpr[6] = mode;
    cpu.gpr[0] = index;
    compare(cpu, index.cmp(&12));
    Some(if index > 12 { RETURN } else { 0x801d_e388 })
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let frame = mem.ram(cpu.gpr[1].wrapping_add(16), 16)?.as_chunks::<4>().0;
    for (reg, bytes) in cpu.gpr[28..].iter_mut().zip(frame) {
        *reg = u32::from_be_bytes(*bytes);
    }
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(32);
    cpu.gpr[3] = cpu.gpr[10] & 255;
    Some(cpu.lr & !3)
}
#[cfg(test)]
mod tests {
    use super::super::super::checks::{decline, NoIo};
    use super::*;

    #[test]
    fn owned_signed_delta_survives_both_frames_and_preserves_the_full_range() {
        let mut c = Cpu::new();
        c.gpr[4] = 0x8001_0031;
        c.gpr[5] = 0xc001_0040;
        let pair = {
            let mut m = Mem::new(Box::new(NoIo));
            m.write_u16(c.gpr[4] + 4, 0x8000).unwrap();
            m.write_u16(c.gpr[5] + 4, 0x7fff).unwrap();
            SamplePair::read(&c, &m, 4).unwrap()
        };
        assert_eq!(pair.publish(&mut c, 8, 9, 10, POSITION), Some(POSITION - 4));
        assert_eq!(&c.gpr[8..11], &[0xffff_8000, 0x7fff, (-65535i32) as u32]);
        assert_eq!(c.cr_field(0), 8);
    }

    #[test]
    fn thresholds_use_strict_limits_and_preserve_unrelated_flags() {
        let mut c = Cpu::new();
        for limit in [2, 12] {
            for n in [0, limit - 1, limit, limit + 1, 65535] {
                c.xer = u32::MAX;
                let t = threshold(&mut c, n, limit);
                assert_eq!(t.exceeded, u32::from(n > limit));
                assert_eq!(c.xer, !XER_CA);
            }
        }
        threshold(&mut c, u32::MAX, 2);
        assert_eq!(c.xer, u32::MAX);
    }

    #[test]
    fn period_store_reloads_aliased_limit_and_rejects_devices() {
        let mut m = Mem::new(Box::new(NoIo));
        let mut c = Cpu::new();
        c.gpr[3] = 0x8002_0000;
        let address = c.gpr[3] + 0x900;
        c.gpr[13] = (address | 0x4000_0000) + 0x5e7e;
        m.write_u16(address, 16).unwrap();
        assert_eq!(decay::<true>(&mut c, &mut m), Some(0x801d_e354));
        assert_eq!(m.read_u16(address), Ok(1));
        assert_eq!((c.gpr[0], c.gpr[6], c.gpr[7]), (0, 1, 1));
        c.gpr[13] = 0xcc00_0000 + 0x5e80;
        decline(decay::<false>, &mut c, &mut m);
        c.gpr[5] = 0xcc00_0000;
        decline(position, &mut c, &mut m);
    }
}
