//! E1 streaming LZ loop in src/runtime/dvd.rs::cx_read_uncomp_lz.
//! Offsets follow layouts/sdk/CxUncompContext801d6850.json. Each block
//! reads its own live arguments, even the register-supplied reset values.

use super::{word, Native};
use guest_cpu::{Cpu, XER_CA};
use guest_mem::Mem;

const TOKEN: u32 = 0x801d_6cc8;
const TEST_FLAG: u32 = 0x801d_6cd8;
const LITERAL: u32 = 0x801d_6ce4;
const NEXT_STEP: u32 = 0x801d_6d18;
const CONSUME: u32 = 0x801d_6dec;
const TEST_STEP: u32 = 0x801d_6dfc;
const DISTANCE: u32 = 0x801d_6e08;
const COPY: u32 = 0x801d_6e54;
const TEST_RUN: u32 = 0x801d_6e88;
const TEST_OUTPUT: u32 = 0x801d_6e94;
const SHIFT_FLAGS: u32 = 0x801d_6ea0;
const TEST_BITS: u32 = 0x801d_6eb8;
const NEED_FLAGS: u32 = 0x801d_6ec4;
const FINISH: u32 = 0x801d_6ef4;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (TOKEN | NEED_FLAGS, 2) => (0x2dec_25e6_fb09_53c0, check_input),
        (0x801d_6cd0, 2) => (0xfaaf_35cc_3b74_1d92, partial),
        (TEST_FLAG, 3) => (0x2ed8_9a8d_d8ad_bef0, test_flag),
        (LITERAL, 11) => (0x45fe_766e_aab8_6e36, literal),
        (NEXT_STEP, 6) => (0xe4b8_1683_93dc_1bc3, next_step),
        (0x801d_6d48, 3) => (0x4769_5d8e_ba68_ff1c, check_first),
        (0x801d_6d54, 2) => (0x12a5_51c9_639c_f82c, check_middle),
        (0x801d_6d5c, 2) => (0x45ec_5aaf_92ba_0267, check_last),
        (0x801d_6d68, 6) => (0xdbbc_f82e_1e20_aaec, first_byte),
        (0x801d_6d80, 4) => (0x3ba6_5880_5a0d_5768, long_code),
        (0x801d_6d90, 2) => (0x9789_7f70_0d1a_59a8, check_short),
        (0x801d_6d98, 5) => (0x9372_cf07_e361_2d9f, medium_code),
        (0x801d_6dac, 4) => (0xbefd_eb06_e20c_7ba8, short_code),
        (0x801d_6dbc, 7) => (0x24a8_70cc_d28a_2031, extend_code::<8>),
        (0x801d_6dd8, 7) => (0x4ea2_2c09_5051_9431, extend_code::<0>),
        (CONSUME, 2) => (0xfd1a_efdd_b64f_6e02, consume),
        (0x801d_6df4, 2) => (0xfaac_0bcc_3b71_a05d, partial),
        (TEST_STEP, 3) => (0xe2fc_ba79_1649_fc0c, test_step),
        (DISTANCE, 12) => (0xcfa9_70fd_5530_5b21, distance),
        (COPY, 16) => (0xd2cd_ca1e_c8b9_649c, copy),
        (TEST_RUN, 3) => (0x4e27_5299_1ef3_2c30, test_run),
        (TEST_OUTPUT, 3) => (0xc15e_fc0c_b89d_e186, test_output),
        (SHIFT_FLAGS, 9) => (0x3e59_c28b_03e2_fc4c, shift_flags),
        (TEST_BITS, 3) => (0xb9a0_1026_cae0_fb43, test_bits),
        (0x801d_6ecc, 2) => (0xfaa8_edcc_3b6f_378c, partial),
        (0x801d_6ed4, 8) => (0xb671_641e_2296_07ca, refill),
        (0x801d_6ee8, 3) => (0xbaf4_670c_b59e_cd9c, check_remaining),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn compare(cpu: &mut Cpu, lhs: u32, rhs: u32) {
    super::compare(cpu, (lhs as i32).cmp(&(rhs as i32)));
}

fn check_input(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(cpu, cpu.gpr[5], 0);
    Some(cpu.pc + if cpu.gpr[5] == 0 { 8 } else { 16 })
}

fn partial(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[3] = word(mem, cpu.gpr[3].wrapping_add(4))?;
    Some(0x801d_6f14)
}

fn test_flag(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let flag = mem.ram(cpu.gpr[3].wrapping_add(0x11), 1)?[0] & 0x80;
    cpu.gpr[7] = u32::from(flag);
    compare(cpu, cpu.gpr[7], 0);
    Some(if flag == 0 { LITERAL } else { TEST_STEP })
}

fn literal(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = cpu.gpr[3];
    let out = u32::from_be_bytes(*mem.ram(state, 8)?.first_chunk()?);
    let byte = mem.ram(cpu.gpr[4], 1)?[0];
    mem.ram(out, 1)?;

    // A literal advances the original cursor, even if the byte hit it.
    // The remaining size, however, is loaded after that store.
    mem.write_u8(out, byte).unwrap();
    let left = mem.read_u32(state + 4).unwrap().wrapping_sub(1);
    let next = out.wrapping_add(1);
    mem.write_u32(state, next).unwrap();
    mem.write_u32(state + 4, left).unwrap();
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[5] = cpu.gpr[5].wrapping_sub(1);
    cpu.gpr[7] = left;
    cpu.gpr[9] = next;
    Some(TEST_OUTPUT)
}

fn next_step(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[3].wrapping_add(0x10);
    let fields = mem.ram(addr, 5)?;
    let step = u32::from(fields[0]);
    let kind = u32::from(fields[4]);
    let next = step.wrapping_sub(1);
    mem.write_u8(addr, next as u8).unwrap();
    cpu.gpr[7] = next;
    cpu.gpr[9] = step;
    compare(cpu, kind, 0);
    Some(if kind == 0 { 0x801d_6d30 } else { 0x801d_6d48 })
}

fn check_first(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    cpu.gpr[7] &= 0xff;
    compare(cpu, cpu.gpr[7], 2);
    Some(if cpu.gpr[7] == 2 {
        0x801d_6d68
    } else {
        0x801d_6d54
    })
}

fn check_middle(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(cpu, cpu.gpr[7], 1);
    Some(if cpu.gpr[7] == 1 {
        0x801d_6dbc
    } else {
        0x801d_6d5c
    })
}

fn check_last(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(cpu, cpu.gpr[7], 0);
    Some(if cpu.gpr[7] == 0 {
        0x801d_6dd8
    } else {
        0x801d_6d64
    })
}

fn first_byte(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let byte = u32::from(mem.ram(cpu.gpr[4], 1)?[0]);
    let code = cpu.gpr[3].wrapping_add(0xc);
    mem.ram(code, 4)?;
    mem.write_u32(code, byte).unwrap();
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[7] = byte;
    cpu.gpr[9] = byte >> 4;
    cpu.xer &= !XER_CA; // Arithmetic shift of a zero-extended byte.
    compare(cpu, cpu.gpr[9], 1);
    Some(if cpu.gpr[9] == 1 {
        0x801d_6d80
    } else {
        0x801d_6d90
    })
}

fn long_code(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let code = cpu.gpr[3].wrapping_add(0xc);
    let value = ((cpu.gpr[7] & 0xf) << 16) + 0x1110;
    mem.ram(code, 4)?;
    mem.write_u32(code, value).unwrap();
    cpu.gpr[7] = value;
    Some(CONSUME)
}

fn check_short(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(cpu, cpu.gpr[9], 0);
    Some(if cpu.gpr[9] == 0 {
        0x801d_6d98
    } else {
        0x801d_6dac
    })
}

fn medium_code(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let code = cpu.gpr[3].wrapping_add(0xc);
    let value = ((cpu.gpr[7] & 0xf) << 8) + 0x110;
    mem.ram(code, 5)?;
    mem.write_u8(code + 4, cpu.gpr[6] as u8).unwrap();
    mem.write_u32(code, value).unwrap();
    cpu.gpr[7] = value;
    Some(CONSUME)
}

fn short_code(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let code = cpu.gpr[3].wrapping_add(0xc);
    let value = cpu.gpr[7].wrapping_add(0x10);
    mem.ram(code, 5)?;
    mem.write_u32(code, value).unwrap();
    mem.write_u8(code + 4, cpu.gpr[0] as u8).unwrap();
    cpu.gpr[7] = value;
    Some(CONSUME)
}

// Only the low byte's block extends through the input-budget branch.
fn extend_code<const SHIFT: u32>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let code = cpu.gpr[3].wrapping_add(0xc);
    let previous = word(mem, code)?;
    let byte = mem.ram(cpu.gpr[4], 1)?[0];
    let value = previous.wrapping_add(u32::from(byte) << SHIFT);
    mem.write_u32(code, value).unwrap();
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[7] = value;
    cpu.gpr[9] = previous;
    if SHIFT == 0 {
        consume(cpu, mem)
    } else {
        Some(CONSUME)
    }
}

fn consume(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let budget = cpu.gpr[5];
    cpu.gpr[5] = budget.wrapping_sub(1);
    cpu.xer = (cpu.xer & !XER_CA) | if budget != 0 { XER_CA } else { 0 };
    compare(cpu, cpu.gpr[5], 0);
    Some(if cpu.gpr[5] == 0 {
        0x801d_6df4
    } else {
        TEST_STEP
    })
}

fn test_step(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let step = mem.ram(cpu.gpr[3].wrapping_add(0x10), 1)?[0];
    cpu.gpr[7] = u32::from(step);
    compare(cpu, cpu.gpr[7], 0);
    Some(if step == 0 { DISTANCE } else { NEXT_STEP })
}

fn distance(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let left = cpu.gpr[3].wrapping_add(4);
    let fields = mem.ram(left, 13)?;
    let remaining = u32::from_be_bytes(*fields.first_chunk()?);
    let code = u32::from_be_bytes(fields[8..12].try_into().ok()?);
    let low = mem.ram(cpu.gpr[4], 1)?[0];
    let offset = ((code & 0xf) << 8) | u32::from(low);
    let count = ((code as i32) >> 4) as u32;
    let carry = (code as i32) < 0 && code & 0xf != 0;

    mem.write_u32(left + 8, count).unwrap();
    mem.write_u8(left + 12, cpu.gpr[11] as u8).unwrap();
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[5] = cpu.gpr[5].wrapping_sub(1);
    cpu.gpr[7] = offset;
    cpu.gpr[9] = count;
    cpu.gpr[10] = code;
    cpu.gpr[12] = remaining;
    cpu.gpr[31] = offset + 1;
    cpu.xer = (cpu.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    compare(cpu, count, remaining);
    Some(if (count as i32) > (remaining as i32) {
        0x801d_6e38
    } else {
        TEST_RUN
    })
}

// The copy loop uses only these three fields of CxUncompContext801d6850.
// The word at +0xc now holds a signed length, no longer the packed code.
struct LzCopy {
    output: u32,
    remaining: i32,
    count: i32,
}

fn copy(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let state = cpu.gpr[3];
    let out = u32::from_be_bytes(*mem.ram(state, 16)?.first_chunk()?);
    let src = out.wrapping_sub(cpu.gpr[31]);
    let byte = mem.ram(src, 1)?[0];
    mem.ram(out, 1)?;

    // Exactly one byte per block. Subsequent iterations can read it back.
    // Even the cursor is reloaded here since the byte may alias any field
    // through a different RAM mirror. All remaining accesses are in state.
    mem.write_u8(out, byte).unwrap();
    let next = LzCopy {
        output: mem.read_u32(state).unwrap().wrapping_add(1),
        remaining: (mem.read_u32(state + 4).unwrap() as i32).wrapping_sub(1),
        count: (mem.read_u32(state + 12).unwrap() as i32).wrapping_sub(1),
    };
    mem.write_u32(state, next.output).unwrap();
    mem.write_u32(state + 4, next.remaining as u32).unwrap();
    mem.write_u32(state + 12, next.count as u32).unwrap();
    cpu.gpr[10] = next.output;
    cpu.gpr[9] = next.remaining as u32;
    Some(run_branch(cpu, next.count))
}

fn run_branch(cpu: &mut Cpu, count: i32) -> u32 {
    cpu.gpr[7] = count as u32;
    compare(cpu, cpu.gpr[7], 0);
    if count > 0 {
        COPY
    } else {
        TEST_OUTPUT
    }
}

fn test_run(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let count = word(mem, cpu.gpr[3].wrapping_add(0xc))?;
    Some(run_branch(cpu, count as i32))
}

fn test_output(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let left = word(mem, cpu.gpr[3].wrapping_add(4))?;
    cpu.gpr[7] = left;
    compare(cpu, left, 0);
    Some(if left == 0 { FINISH } else { SHIFT_FLAGS })
}

fn bits_branch(cpu: &mut Cpu, bits: u8) -> u32 {
    cpu.gpr[7] = u32::from(bits);
    compare(cpu, cpu.gpr[7], 0);
    if bits == 0 {
        NEED_FLAGS
    } else {
        TOKEN
    }
}

fn shift_flags(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[3].wrapping_add(0x11);
    let fields = mem.ram(addr, 2)?;
    let flags = fields[0] << 1;
    let bits = fields[1].wrapping_sub(1);
    mem.write_u8(addr, flags).unwrap();
    mem.write_u8(addr + 1, bits).unwrap();
    cpu.gpr[9] = u32::from(flags);
    Some(bits_branch(cpu, bits))
}

fn test_bits(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let bits = mem.ram(cpu.gpr[3].wrapping_add(0x12), 1)?[0];
    Some(bits_branch(cpu, bits))
}

fn remaining_branch(cpu: &mut Cpu, left: u32) -> u32 {
    cpu.gpr[7] = left;
    compare(cpu, left, 0);
    if (left as i32) > 0 {
        TEST_BITS
    } else {
        FINISH
    }
}

fn refill(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let addr = cpu.gpr[3].wrapping_add(4);
    mem.ram(addr, 15)?;
    let flags = mem.ram(cpu.gpr[4], 1)?[0];
    mem.write_u8(addr + 13, flags).unwrap();
    mem.write_u8(addr + 14, cpu.gpr[8] as u8).unwrap();
    cpu.gpr[4] = cpu.gpr[4].wrapping_add(1);
    cpu.gpr[5] = cpu.gpr[5].wrapping_sub(1);
    Some(remaining_branch(cpu, mem.read_u32(addr).unwrap()))
}

fn check_remaining(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let left = word(mem, cpu.gpr[3].wrapping_add(4))?;
    Some(remaining_branch(cpu, left))
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_cpu::XER_SO;
    use guest_mem::{
        snap::{Snap, Snapshot},
        Mmio, CHUNK, CODE_PAGE_SHIFT,
    };

    const STATE: u32 = 0x8001_2000;
    const INPUT: u32 = 0x8002_0000;
    const OUT: u32 = 0x9002_0000;
    const DEVICE: u32 = 0xcc00_0000;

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
        mem
    }

    fn snapshot(cpu: &Cpu) -> Vec<u8> {
        let mut data = Snap::saver();
        cpu.clone().snap(&mut data);
        data.into_bytes()
    }

    #[test]
    fn overlapping_run_returns_and_notifies_after_every_byte() {
        let mut mem = memory();
        let mut cpu = Cpu::new();
        cpu.pc = COPY;
        cpu.gpr[3] = STATE;
        cpu.gpr[31] = 1;
        cpu.cr = 0xf123_4567;
        cpu.xer = XER_CA | XER_SO;
        mem.write_u32(STATE, OUT).unwrap();
        mem.write_u32(STATE + 4, 3).unwrap();
        mem.write_u32(STATE + 12, 3).unwrap();
        mem.write_u8(OUT - 1, 0xa5).unwrap();
        mem.mark_code(STATE, 16).unwrap();
        mem.mark_code(OUT, 3).unwrap();
        let view = mem.view();
        let chunk = view.offset(STATE, 16).unwrap() / CHUNK;
        view.watch(chunk);
        for i in 0..3 {
            mem.clear_dirty();
            let epoch = mem.code_epoch();
            let generation = view.chunk_gen(chunk);
            let next = if i == 2 { TEST_OUTPUT } else { COPY };
            assert_eq!(copy(&mut cpu, &mut mem), Some(next));
            assert_eq!(mem.read_u8(OUT + i), Ok(0xa5));
            assert_eq!(mem.read_u8(OUT + i + 1), Ok(0));
            assert_eq!(mem.read_u32(STATE), Ok(OUT + i + 1));
            assert_eq!(mem.read_u32(STATE + 4), Ok(2 - i));
            assert_eq!(mem.read_u32(STATE + 12), Ok(2 - i));
            assert!(mem.is_dirty(STATE) && mem.is_dirty(OUT));
            assert_eq!(view.chunk_gen(chunk), generation + 3);
            assert_eq!(mem.code_epoch(), epoch + 4);
        }
        assert_eq!(cpu.cr, 0x3123_4567);
        assert_eq!(cpu.xer, XER_CA | XER_SO);
    }

    #[test]
    fn literal_keeps_original_cursor_but_copy_reloads_an_aliased_cursor() {
        let mut mem = memory();
        let mut cpu = Cpu::new();
        let out = (STATE | 0x4000_0000) + 3;
        cpu.gpr[3] = STATE;
        cpu.gpr[4] = INPUT;
        cpu.gpr[31] = out.wrapping_sub(INPUT);
        mem.write_u8(INPUT, 0x7f).unwrap();
        mem.write_u32(STATE, out).unwrap();
        assert_eq!(literal(&mut cpu, &mut mem), Some(TEST_OUTPUT));
        assert_eq!(mem.read_u32(STATE), Ok(out + 1));
        mem.write_u32(STATE, out).unwrap();
        assert_eq!(copy(&mut cpu, &mut mem), Some(TEST_OUTPUT));
        assert_eq!(mem.read_u32(STATE), Ok((out & !0xff) + 0x80));
        assert_eq!(cpu.gpr[7], u32::MAX);
    }

    #[test]
    fn wrapped_fields_preserve_a_partial_code_and_signed_shift_carry() {
        let mut mem = memory();
        let mut cpu = Cpu::new();
        cpu.gpr[3] = 0xffff_fffc;
        cpu.gpr[4] = INPUT;
        cpu.gpr[5] = 1;
        cpu.gpr[11] = 3;
        mem.write_u32(0, 9).unwrap();
        mem.write_u32(8, 0xffff_fff0).unwrap();
        mem.write_u8(INPUT, 0xf).unwrap();
        assert_eq!(extend_code::<0>(&mut cpu, &mut mem), Some(0x801d_6df4));
        assert_eq!(mem.read_u32(8), Ok(u32::MAX));
        assert_eq!(cpu.gpr[5], 0);
        assert_eq!(partial(&mut cpu, &mut mem), Some(0x801d_6f14));
        assert_eq!(cpu.gpr[3], 9);

        cpu.gpr[3] = 0xffff_fffc;
        cpu.gpr[5] = 1;
        cpu.xer = XER_SO;
        mem.write_u8(INPUT + 1, 0xff).unwrap();
        assert_eq!(distance(&mut cpu, &mut mem), Some(TEST_RUN));
        assert_eq!(cpu.gpr[31], 4096);
        assert_eq!(cpu.gpr[9] as i32, -1);
        assert_eq!(cpu.cr_field(0), 9);
        assert_eq!(cpu.xer, XER_SO | XER_CA);
        assert_eq!(mem.read_u8(12), Ok(3));
        assert_eq!(test_run(&mut cpu, &mut mem), Some(TEST_OUTPUT));
    }

    fn decline(run: Native, cpu: &Cpu, mem: &mut Mem) {
        mem.clear_dirty();
        let epoch = mem.code_epoch();
        let mut actual = cpu.clone();
        assert_eq!(run(&mut actual, mem), None);
        assert!(snapshot(&actual) == snapshot(cpu));
        assert_eq!(mem.code_epoch(), epoch);
        assert!(mem.dirty_pages().next().is_none());
    }

    #[test]
    fn partial_ranges_and_device_accesses_decline_without_writes() {
        let mut mem = memory();
        let mut cpu = Cpu::new();
        cpu.gpr[3] = STATE;
        cpu.gpr[4] = INPUT;
        mem.mark_code(STATE, 21).unwrap();
        mem.write_u32(STATE, DEVICE).unwrap();
        cpu.gpr[31] = DEVICE.wrapping_sub(INPUT);
        decline(copy, &cpu, &mut mem);
        decline(literal, &cpu, &mut mem);
        mem.write_u32(STATE, OUT).unwrap();
        cpu.gpr[31] = OUT.wrapping_sub(DEVICE);
        cpu.gpr[4] = DEVICE;
        for run in [
            copy as Native,
            literal,
            first_byte,
            distance,
            refill,
            extend_code::<0>,
            extend_code::<8>,
        ] {
            decline(run, &cpu, &mut mem);
        }
        cpu.gpr[4] = INPUT;
        for (run, last) in [
            (literal as Native, 7),
            (copy, 15),
            (distance, 16),
            (next_step, 20),
            (short_code, 16),
            (medium_code, 16),
            (shift_flags, 18),
            (refill, 18),
        ] {
            cpu.gpr[3] = 0x8180_0000 - last;
            mem.write_u32(cpu.gpr[3], OUT).unwrap();
            cpu.gpr[31] = 1;
            decline(run, &cpu, &mut mem);
        }
    }

    // Independent entry states. Sweep a mirrored destination through every
    // context byte, including unaligned words straddling the page boundary.
    fn fixture(mem: &mut Mem, pc: u32, case: u32) -> Cpu {
        let values = [
            0,
            1,
            2,
            0x8000_0000,
            0x7fff_ffff,
            u32::MAX,
            0x8000_0001,
            0x1234_5602,
        ];
        let value = |n: u32| values[((case + n) % 8) as usize];
        let seed = case.wrapping_mul(0x9e37_79b9);
        let state = STATE - (case & 7);
        let mirror = state | 0x4000_0000;
        let out = match case {
            0..=20 => mirror + case,
            21 => 0,
            22 => INPUT | 0x4000_0000,
            23 => 0x93ff_ffff,
            _ => OUT,
        };
        let mut cpu = Cpu::new();
        cpu.pc = pc;
        cpu.cycles = 73;
        cpu.lr = 0x8000_0080;
        cpu.ctr = seed;
        cpu.cr = seed.rotate_left(7);
        cpu.xer = seed;
        cpu.gpr = std::array::from_fn(|i| seed.rotate_left(i as u32));
        cpu.gpr[3] = state;
        cpu.gpr[4] = if case >= 24 {
            mirror + case - 12
        } else {
            INPUT
        };
        cpu.gpr[5] = value(0);
        cpu.gpr[7] = value(2);
        cpu.gpr[9] = value(4);
        cpu.gpr[31] = out.wrapping_sub(cpu.gpr[4]);
        mem.write_u8(INPUT, [0xff, 0x10, 0, 0x81][case as usize % 4])
            .unwrap();
        mem.write_u32(state, out).unwrap();
        mem.write_u32(state + 4, value(1)).unwrap();
        mem.write_u32(state + 12, value(3)).unwrap();
        mem.write_u8(state + 16, value(5) as u8).unwrap();
        mem.write_u8(state + 17, seed as u8).unwrap();
        mem.write_u8(state + 18, value(6) as u8).unwrap();
        mem.write_u8(state + 20, (case & 1) as u8).unwrap();
        mem.mark_code(state, 21).unwrap();
        mem.mark_code(out, 1).unwrap();
        mem.clear_dirty();
        cpu
    }

    #[test]
    fn recorded_blocks_match_single_steps_and_reject_patches() {
        let Some(path) = std::env::var_os("NSMBW_TEST_DIRECT_PROFILE") else {
            return;
        };
        let profile = std::fs::read_to_string(path).unwrap();
        let mut lines = profile.lines();
        assert!(lines.next() == Some("ppc-direct-v1\tE1"));
        let mut native = memory();
        let mut oracle = memory();
        let mut seen = std::collections::BTreeSet::new();
        for line in lines {
            let mut fields = line.split('\t');
            let pc = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
            if !(TOKEN..FINISH).contains(&pc) {
                continue;
            }
            let mut words: Vec<_> = fields
                .skip(1)
                .take(33)
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            let Some(run) = select(pc, &words) else {
                continue;
            };
            assert!(seen.insert(pc));
            assert!(select(pc + 4, &words).is_none());
            assert!(select(pc, &words[..words.len() - 1]).is_none());
            for i in 0..words.len() {
                oracle.write_u32(pc + 4 * i as u32, words[i]).unwrap();
                for bit in 0..32 {
                    words[i] ^= 1 << bit;
                    assert!(select(pc, &words).is_none());
                    words[i] ^= 1 << bit;
                }
            }
            for case in 0..32 {
                let mut cpu = fixture(&mut native, pc, case);
                let mut expected = fixture(&mut oracle, pc, case);
                for _ in &words {
                    assert!(expected.step(&mut oracle).is_ok());
                }
                assert_eq!(
                    run(&mut cpu, &mut native),
                    Some(expected.pc),
                    "{pc:#x} case {case}"
                );
                // Undo only the retirement the dispatcher will perform.
                expected.finish_native_leaf(0);
                expected.pc = pc;
                expected.cycles -= words.len() as u64;
                assert_eq!(cpu.gpr, expected.gpr, "{pc:#x} case {case}");
                assert_eq!(cpu.hook_entry_regs(), expected.hook_entry_regs());
                assert_eq!(
                    (cpu.calls, cpu.exceptions),
                    (expected.calls, expected.exceptions)
                );
                assert!(snapshot(&cpu) == snapshot(&expected), "{pc:#x} case {case}");
                assert_eq!(native.code_epoch(), oracle.code_epoch());
                assert!(native.dirty_pages().eq(oracle.dirty_pages()));
                for page in oracle.dirty_pages() {
                    let size = 1 << CODE_PAGE_SHIFT;
                    assert!(native.ram(page, size) == oracle.ram(page, size));
                }
            }
        }
        assert_eq!(seen.len(), 28);
    }
}
