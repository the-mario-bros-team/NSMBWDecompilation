//! E1 voice synchronization. The flag groups and field sizes follow
//! src/audio/ax.rs::ax_service_vpb. Each copy call returns to dispatch.

use super::{compare, edits::Edits, word, Native};
use guest_cpu::Cpu;
use guest_mem::Mem;

const ENTER: u32 = 0x801a_25c0;
const CLEAR: u32 = 0x801a_26dc;
const LAST: u32 = 0x801a_2aa0;
const FINISH: u32 = 0x801a_2af0;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (ENTER, 19) => (0x6162_a4be_d70e_1239, enter),
        (0x801a_2630, 2) => (0x7ac2_3286_6529_7072, test_flag::<0x80000000, 0x801a_264c>),
        (0x801a_264c, 2) => (0x55f7_10b6_a6cf_5ab7, test_flag::<0x1, 0x801a_2664>),
        (0x801a_2654, 6) => (0x0d4e_2246_f628_ac89, |cpu, mem| {
            send::<0x8, 2, false>(cpu, mem)?;
            flag(cpu, 0x2, 0x801a_2674, 0x801a_266c)
        }),
        (0x801a_2664, 2) => (0x1266_f446_2e53_f3e9, test_flag::<0x2, 0x801a_2674>),
        (0x801a_266c, 4) => (0x8059_6018_8bbd_c1d0, |cpu, mem| {
            send::<0xc, 1, true>(cpu, mem)?;
            flag(cpu, 0x4, 0x801a_2688, 0x801a_267c)
        }),
        (0x801a_2674, 2) => (0x8c49_2a79_10e2_9177, test_flag::<0x4, 0x801a_2688>),
        (0x801a_267c, 3) => (0x639d_16f5_f259_546e, state),
        (0x801a_2688, 4) => (0xc0f2_06eb_390a_2ade, |cpu, mem| {
            receive::<0x10, 1, false>(cpu, mem)?;
            flag(cpu, 0x8, 0x801a_26a0, 0x801a_2698)
        }),
        (0x801a_2690, 2) => (0x99ea_3259_e625_403d, test_flag::<0x8, 0x801a_26a0>),
        (0x801a_2698, 4) => (0x7486_cf6c_6bed_e92d, |cpu, mem| {
            send::<0x12, 1, false>(cpu, mem)?;
            flag(cpu, 0x10, 0x801a_26b8, 0x801a_26a8)
        }),
        (0x801a_26a0, 2) => (0x22fd_ae0c_8de9_2112, test_flag::<0x10, 0x801a_26b8>),
        (0x801a_26a8, 4) => (0xf446_b449_454d_d480, transfer::<0x14, 48>),
        (0x801a_26b8, 2) => (0xaa80_d820_45ba_4b6a, test_flag::<0x40, 0x801a_26d4>),
        (0x801a_26d4, 2) => (0xb983_5286_d661_11f8, test_flag::<0x20, 0x801a_275c>),
        (CLEAR, 32) => (0x9a6a_4653_645a_d30a, clear),
        (0x801a_275c, 2) => (0x43b0_ec6f_7354_b8ec, test_flag::<0x80, 0x801a_2774>),
        (0x801a_2774, 2) => (0x4432_8474_07f0_c73b, test_flag::<0x200, 0x801a_2790>),
        (0x801a_2790, 2) => (0xa944_f993_84e8_6389, test_flag::<0x100, 0x801a_27a8>),
        (0x801a_2798, 6) => (0xb807_f5e5_6f2e_353a, |cpu, mem| {
            send::<0x6a, 2, false>(cpu, mem)?;
            flag(cpu, 0x7800, 0x801a_2800, 0x801a_27b0)
        }),
        (0x801a_27a8, 2) => (0xbcb6_4356_5d7e_37b2, test_flag::<0x7800, 0x801a_2800>),
        (0x801a_27b0, 2) => (0x1f7c_67df_5579_1d4b, test_flag::<0x800, 0x801a_27c0>),
        (0x801a_27b8, 4) => (0xf186_4221_117a_6803, |cpu, mem| {
            send::<0x6e, 1, false>(cpu, mem)?;
            flag(cpu, 0x1000, 0x801a_27d0, 0x801a_27c8)
        }),
        (0x801a_27c8, 4) => (0xac66_e7b6_cdb0_9a0d, |cpu, mem| {
            send::<0x72, 1, true>(cpu, mem)?;
            flag(cpu, 0x2000, 0x801a_27e0, 0x801a_27d8)
        }),
        (0x801a_27d8, 4) => (0xc875_bc34_4087_0d1b, |cpu, mem| {
            send::<0x76, 1, true>(cpu, mem)?;
            flag(cpu, 0x4000, 0x801a_27f4, 0x801a_27e8)
        }),
        (0x801a_27f4, 3) => (0x2298_9604_c721_f232, address::<true>),
        (0x801a_2800, 2) => (0x8738_f8d3_b792_a779, test_flag::<0x400, 0x801a_282c>),
        (0x801a_2808, 9) => (0xdbf0_3368_dfae_6e21, address::<false>),
        (0x801a_282c, 6) => (0xc804_d83d_6ee2_43da, |cpu, mem| {
            receive::<0x7a, 2, false>(cpu, mem)?;
            flag(cpu, 0x8000, 0x801a_2894, 0x801a_2844)
        }),
        (0x801a_283c, 2) => (0xd97d_949c_dedf_e23a, test_flag::<0x8000, 0x801a_2894>),
        (0x801a_2844, 22) => (0x6ff1_ef4a_cd61_8259, |cpu, mem| {
            send::<0x7e, 10, true>(cpu, mem)?;
            flag(cpu, 0x20000, 0x801a_28b0, 0x801a_289c)
        }),
        (0x801a_2894, 2) => (0x8e71_624c_bef1_4769, test_flag::<0x20000, 0x801a_28b0>),
        (0x801a_289c, 5) => (0x33ed_63bd_a0cd_3301, ratio),
        (0x801a_28b0, 2) => (0x295e_cd2d_41f9_74bb, test_flag::<0x10000, 0x801a_28f0>),
        (0x801a_28b8, 16) => (0xac34_76ff_71cc_0400, |cpu, mem| {
            send::<0xa6, 7, false>(cpu, mem)?;
            flag(cpu, 0x40000, 0x801a_2910, 0x801a_28f8)
        }),
        (0x801a_28f0, 2) => (0xf4e6_01f1_f74e_3427, test_flag::<0x40000, 0x801a_2910>),
        (0x801a_28f8, 8) => (0x4257_c835_f479_e0e5, |cpu, mem| {
            send::<0xb4, 3, false>(cpu, mem)?;
            flag(cpu, 0x100000, 0x801a_292c, 0x801a_2918)
        }),
        (0x801a_2910, 2) => (0xafa2_73cb_7c88_a6a2, test_flag::<0x100000, 0x801a_292c>),
        (0x801a_292c, 2) => (0xb327_3ee1_7168_8499, test_flag::<0x80000, 0x801a_2954>),
        (0x801a_2934, 10) => (0xcca0_1813_6a33_905e, |cpu, mem| {
            send::<0xba, 4, false>(cpu, mem)?;
            flag(cpu, 0x400000, 0x801a_2988, 0x801a_295c)
        }),
        (0x801a_2954, 2) => (0x281f_75b7_c4b7_c70e, test_flag::<0x400000, 0x801a_2988>),
        (0x801a_2988, 2) => (0xf160_c2dc_026d_9114, test_flag::<0x200000, 0x801a_29e0>),
        (0x801a_2990, 22) => (0x4b23_0402_df84_c1f8, |cpu, mem| {
            send::<0xc2, 10, false>(cpu, mem)?;
            flag(cpu, 0x800000, 0x801a_29f0, 0x801a_29e8)
        }),
        (0x801a_29e0, 2) => (0x69dd_ccc8_4a9c_bf18, test_flag::<0x800000, 0x801a_29f0>),
        (0x801a_29e8, 4) => (0x4f16_ee26_902f_bde2, |cpu, mem| {
            send::<0xd6, 1, false>(cpu, mem)?;
            flag(cpu, 0x1000000, 0x801a_2a00, 0x801a_29f8)
        }),
        (0x801a_29f0, 2) => (0x3b97_ea24_38b8_ab2d, test_flag::<0x1000000, 0x801a_2a00>),
        (0x801a_2a00, 2) => (0xd685_6904_bbc0_fa7b, test_flag::<0x2000000, 0x801a_2a18>),
        (0x801a_2a18, 2) => (0xb16a_c83b_9bc5_d021, test_flag::<0x4000000, 0x801a_2a30>),
        (0x801a_2a30, 2) => (0xf329_534c_21ab_2087, test_flag::<0x8000000, 0x801a_2a48>),
        (0x801a_2a38, 4) => (0xd922_a9b4_1057_d1bb, transfer::<0x10a, 10>),
        (0x801a_2a48, 2) => (0x4470_14c3_fb16_32e6, test_flag::<0x20000000, 0x801a_2a64>),
        (0x801a_2a64, 2) => (0xbe52_76f6_dda5_1b38, test_flag::<0x40000000, 0x801a_2a98>),
        (0x801a_2a98, 2) => (0x36cf_6ce3_25d4_2740, test_flag::<0x10000000, 0x801a_2af0>),
        (LAST, 28) => (0x37cc_80dc_331a_5156, last),
        (FINISH, 8) => (0xf7c3_b1d8_64bf_511a, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

// Both addresses are live guest pointers. The CPU-side fields begin
// 40 bytes into AXVPB and use the same relative offsets as AXPB.
struct Voice {
    cpu: u32,
    dsp: u32,
}

impl Voice {
    fn at(cpu: &Cpu) -> Self {
        Self {
            cpu: cpu.gpr[30],
            dsp: cpu.gpr[31],
        }
    }
}

fn enter(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let sp = cpu.gpr[1].wrapping_sub(32);
    let voice = cpu.gpr[3];
    let counter = cpu.gpr[13].wrapping_sub(0x5068);
    let table = cpu.gpr[13].wrapping_sub(0x5078);
    let index = voice.wrapping_add(24);
    let flags = voice.wrapping_add(28);
    mem.ram(sp, 40)?;
    for field in [counter, table, index, flags] {
        mem.ram(field, 4)?;
    }
    mem.write_u32(sp, cpu.gpr[1]).unwrap();
    mem.write_u32(sp + 36, cpu.lr).unwrap();
    for r in (28..=31).rev() {
        mem.write_u32(sp + 16 + (r - 28) * 4, cpu.gpr[r as usize])
            .unwrap();
    }
    // The frame can alias the global counter, and the counter can
    // in turn alias the voice. Preserve the two read boundaries.
    let count = word(mem, counter).unwrap();
    let base = word(mem, table).unwrap();
    mem.write_u32(counter, count.wrapping_add(1)).unwrap();
    let offset = word(mem, index).unwrap().wrapping_mul(320);
    let sync = word(mem, flags).unwrap();
    cpu.gpr[0] = offset;
    cpu.gpr[1] = sp;
    cpu.gpr[4] = base;
    cpu.gpr[5] = count;
    cpu.gpr[28] = voice;
    cpu.gpr[29] = sync;
    cpu.gpr[30] = voice.wrapping_add(40);
    cpu.gpr[31] = base.wrapping_add(offset);
    compare(cpu, (sync as i32).cmp(&0));
    Some(if sync == 0 { 0x801a_260c } else { 0x801a_2630 })
}

fn flag(cpu: &mut Cpu, mask: u32, clear: u32, set: u32) -> Option<u32> {
    let bits = cpu.gpr[29] & mask;
    cpu.gpr[0] = bits;
    compare(cpu, (bits as i32).cmp(&0));
    Some(if bits == 0 { clear } else { set })
}

fn test_flag<const MASK: u32, const CLEAR_PC: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    flag(cpu, MASK, CLEAR_PC, cpu.pc.wrapping_add(8))
}

// Validate both runs first, then read and write one field at a time.
// A store can change the next source through either RAM mirror.
fn fields<const COUNT: usize, const WORDS: bool>(mem: &mut Mem, src: u32, dst: u32) -> Option<u32> {
    let width = if WORDS { 4 } else { 2 };
    mem.ram(src, COUNT * width)?;
    mem.ram(dst, COUNT * width)?;
    let mut value = 0;
    for i in 0..COUNT {
        let off = (i * width) as u32;
        if WORDS {
            value = mem.read_u32(src + off).unwrap();
            mem.write_u32(dst + off, value).unwrap();
        } else {
            value = mem.read_u16(src + off).unwrap() as u32;
            mem.write_u16(dst + off, value as u16).unwrap();
        }
    }
    Some(value)
}

fn send<const AT: u32, const COUNT: usize, const WORDS: bool>(
    cpu: &Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let v = Voice::at(cpu);
    fields::<COUNT, WORDS>(mem, v.cpu.wrapping_add(AT), v.dsp.wrapping_add(AT))
}

fn receive<const AT: u32, const COUNT: usize, const WORDS: bool>(
    cpu: &Cpu,
    mem: &mut Mem,
) -> Option<u32> {
    let v = Voice::at(cpu);
    fields::<COUNT, WORDS>(mem, v.dsp.wrapping_add(AT), v.cpu.wrapping_add(AT))
}

fn state(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = send::<0x10, 1, false>(cpu, mem)?;
    Some(0x801a_2690)
}

fn address<const READ: bool>(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = if READ {
        receive::<0x7a, 1, true>(cpu, mem)?
    } else {
        send::<0x6e, 4, true>(cpu, mem)?
    };
    Some(0x801a_283c)
}

fn ratio(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    cpu.gpr[0] = send::<0xa6, 2, false>(cpu, mem)?;
    Some(0x801a_28f0)
}

fn transfer<const AT: u32, const LEN: u32>(cpu: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = Voice::at(cpu);
    cpu.gpr[3] = v.dsp.wrapping_add(AT);
    cpu.gpr[4] = v.cpu.wrapping_add(AT);
    cpu.gpr[5] = LEN;
    cpu.calls += 1;
    cpu.lr = cpu.pc.wrapping_add(16);
    Some(0x8000_4364)
}

fn clear(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    // The seven halfword stores can redirect both later inputs and the
    // clear pointer. Resolve them in order before publishing any writes.
    let voice = Voice::at(cpu);
    let mut params = Edits::<7>::new();
    for offset in (0x44..=0x50).step_by(2) {
        let value = u16::from_be_bytes(params.read(mem, voice.cpu.wrapping_add(offset))?);
        params.stage(mem, voice.dsp.wrapping_add(offset), 2, value)?;
    }
    let pointer = cpu.gpr[28].wrapping_add(36);
    let out = u32::from_be_bytes(params.read(mem, pointer)?);
    mem.ram(out, 64)?;
    params.commit(mem);
    for i in 0..16 {
        mem.write_u32(out + i * 4, 0).unwrap();
    }
    cpu.gpr[0] = 0;
    cpu.gpr[3] = out;
    Some(0x801a_275c)
}

fn last(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    mem.ram(cpu.gpr[1].wrapping_add(16), 24)?;
    send::<0x114, 10, false>(cpu, mem)?;
    // The destination can overlap the return address. Reload after copying.
    finish(cpu, mem)
}

fn finish(cpu: &mut Cpu, mem: &mut Mem) -> Option<u32> {
    let area = mem.ram(cpu.gpr[1].wrapping_add(16), 24)?;
    let get = |offset: usize| u32::from_be_bytes(area[offset..offset + 4].try_into().unwrap());
    let lr = get(20);
    for i in 0..4 {
        cpu.gpr[28 + i] = get(4 * i);
    }
    cpu.gpr[0] = lr;
    cpu.gpr[1] = cpu.gpr[1].wrapping_add(32);
    cpu.lr = lr;
    Some(lr & !3)
}

#[cfg(test)]
mod tests {
    use super::super::checks::{check, decline, recorded, NoIo};
    use super::*;
    use guest_cpu::{Stop, XER_CA, XER_SO};

    const NODE: u32 = 0x9000_6001;
    const HOST: u32 = NODE + 40;
    const DSP: u32 = 0x8000_7002;
    const CLEAR_AREA: u32 = 0x9001_0800;
    const SP: u32 = 0x8002_0000;
    const TABLE: u32 = 0x8002_8000;
    const END: u32 = 0x8180_0000;

    fn memory() -> Mem {
        let mut m = Mem::new(Box::new(NoIo));
        m.track_writes();
        for a in [NODE, DSP, CLEAR_AREA, SP, TABLE] {
            m.mark_code(a - 64, 512).unwrap();
        }
        m.mark_code(END - 512, 512).unwrap();
        m.clear_dirty();
        m
    }
    fn registers(pc: u32) -> Cpu {
        let mut c = Cpu::new();
        c.pc = pc;
        c.gpr = std::array::from_fn(|i| 0x8123_4000 + i as u32);
        c.gpr[1] = SP;
        c.gpr[3] = NODE;
        c.gpr[13] = TABLE + 0x5078;
        c.gpr[28] = NODE;
        c.gpr[30] = HOST;
        c.gpr[31] = DSP;
        c.cr = 0x7a34_5678;
        c.lr = 0x8123_4567;
        c.xer = XER_SO | XER_CA;
        c.cycles = 41;
        c.calls = 12;
        c
    }
    #[test]
    fn service_entry_wraps_slot_and_preserves_link() {
        let mut m = memory();
        let mut c = registers(ENTER);
        m.write_u32(TABLE, 0x100).unwrap();
        m.write_u32(TABLE + 16, u32::MAX).unwrap();
        m.write_u32(NODE + 24, u32::MAX).unwrap();
        m.write_u32(NODE + 28, 0).unwrap();
        let saved = c.gpr;
        assert_eq!(enter(&mut c, &mut m), Some(0x801a_260c));
        assert_eq!(c.gpr[31], 0xffff_ffc0);
        assert_eq!(word(&m, TABLE + 16), Some(0));
        assert_eq!(finish(&mut c, &mut m), Some(0x8123_4564));
        assert_eq!(c.gpr[1], SP);
        assert_eq!(c.gpr[28..], saved[28..]);
    }
    #[test]
    fn mirrored_fields_forward_stores_and_clear_rejects_redirects() {
        let mut m = memory();
        let mut c = registers(CLEAR);
        c.gpr[31] = (HOST + 2) | 0x4000_0000;
        m.write_u16(HOST + 0x44, 0x8abc).unwrap();
        m.write_u32(NODE + 36, CLEAR_AREA).unwrap();
        m.write_u32(CLEAR_AREA + 60, u32::MAX).unwrap();
        assert_eq!(clear(&mut c, &mut m), Some(0x801a_275c));
        assert_eq!(m.read_u16(HOST + 0x52).unwrap(), 0x8abc);
        assert_eq!(word(&m, CLEAR_AREA + 60), Some(0));
        c.gpr[31] = ((NODE + 36) - 0x44) | 0x4000_0000;
        decline(clear, &mut c, &mut m);
        c.gpr[31] = DSP;
        m.write_u32(NODE + 36, 0xcc00_0000).unwrap();
        decline(clear, &mut c, &mut m);
    }
    #[test]
    fn clear_uses_the_pointer_after_mirrored_parameter_stores() {
        let mut m = memory();
        let mut c = registers(CLEAR);
        let slot = NODE + 36;
        // The first store changes just the last byte of the pointer.
        c.gpr[31] = (slot + 3 - 0x44) | 0x4000_0000;
        m.write_u32(slot, CLEAR_AREA + 128).unwrap();
        m.write_u16(HOST + 0x44, 0x00ab).unwrap();
        m.fill_ram(CLEAR_AREA, 0x55, 192);
        m.clear_dirty();
        let epoch = m.code_epoch();
        assert_eq!(clear(&mut c, &mut m), Some(0x801a_275c));
        assert_eq!((c.gpr[0], c.gpr[3]), (0, CLEAR_AREA));
        assert_eq!(word(&m, slot), Some(CLEAR_AREA));
        assert_eq!(m.read_u8(slot + 4).unwrap(), 0xab);
        assert_eq!(m.ram(CLEAR_AREA, 64).unwrap(), &[0; 64]);
        assert_eq!(m.ram(CLEAR_AREA + 64, 128).unwrap(), &[0x55; 128]);
        assert_eq!(m.code_epoch(), epoch + 7 + 16);
    }

    #[test]
    fn clear_rechecks_a_redirect_before_publishing_any_fields() {
        let mut m = memory();
        let mut c = registers(CLEAR);
        let slot = NODE + 36;
        // The final two halfwords replace the entire address.
        c.gpr[31] = (slot - 0x4e) | 0x4000_0000;
        m.write_u32(slot, CLEAR_AREA).unwrap();
        for invalid in [END - 63, 0xcc00_0000] {
            m.write_u32(HOST + 0x4e, invalid).unwrap();
            decline(clear, &mut c, &mut m);
            assert_eq!(word(&m, slot), Some(CLEAR_AREA));
        }
        m.write_u32(HOST + 0x4e, END - 64).unwrap();
        m.fill_ram(END - 64, 0xff, 64);
        assert_eq!(clear(&mut c, &mut m), Some(0x801a_275c));
        assert_eq!(c.gpr[3], END - 64);
        assert_eq!(m.ram(END - 64, 64).unwrap(), &[0; 64]);
    }

    #[test]
    fn service_copy_only_sets_up_the_call() {
        let mut c = registers(0x801a_26a8);
        let mut m = memory();
        assert_eq!(transfer::<0x14, 48>(&mut c, &mut m), Some(0x8000_4364));
        assert_eq!(&c.gpr[3..=5], &[DSP + 20, HOST + 20, 48]);
        assert_eq!(
            (c.lr, c.calls, c.pc, c.cycles),
            (0x801a_26b8, 13, 0x801a_26a8, 41)
        );
        assert_eq!(m.dirty_pages().next(), None);
    }

    fn differential(pc: u32, len: usize, run: Native, mem: &mut Mem, oracle: &mut Mem) {
        let step = |c: &mut Cpu, m: &mut Mem| (0..len).try_for_each(|_| c.step(m));
        for i in 0..64u32 {
            let mut c = registers(pc);
            let sync = if i < 32 {
                1u32 << i
            } else {
                !(1u32 << (i - 32))
            };
            c.gpr[29] = sync;
            c.xer = if i & 1 == 0 { 0 } else { XER_SO | XER_CA };
            c.gpr[31] = [DSP, (HOST + 2) | 0x4000_0000, HOST - 2, HOST][i as usize % 4];
            if pc == LAST && i % 4 == 3 {
                c.gpr[31] = (SP + 18 - 0x114) | 0x4000_0000;
            }
            if pc == ENTER && i % 4 == 2 {
                c.gpr[13] = (SP - 4 + 0x5068) | 0x4000_0000;
            }
            if pc == ENTER && i % 4 == 1 {
                c.gpr[13] = (NODE + 24 + 0x5068) | 0x4000_0000;
            }
            let flags = if i == 0 { 0 } else { sync };
            for m in [&mut *mem, &mut *oracle] {
                for off in (0..320).step_by(4) {
                    let value = sync.wrapping_add(off * 37);
                    m.write_u32(HOST + off, value).unwrap();
                    m.write_u32(DSP + off, !value).unwrap();
                }
                m.write_u32(TABLE, DSP).unwrap();
                m.write_u32(TABLE + 16, !sync).unwrap();
                m.write_u32(NODE + 24, !i).unwrap();
                m.write_u32(NODE + 28, flags).unwrap();
                m.write_u32(NODE + 36, CLEAR_AREA).unwrap();
                m.write_u32(CLEAR_AREA + 60, !i).unwrap();
                m.write_u32(SP + 36, sync).unwrap();
                m.clear_dirty();
            }
            let mut expected = c.clone();
            assert!(step(&mut expected, oracle).is_ok());
            assert_eq!(run(&mut c, mem), Some(expected.pc), "block {pc:x} case {i}");
            expected.finish_native_leaf(0);
            expected.pc = pc;
            expected.cycles -= len as u64;
            check(&c, &expected, mem, oracle);
        }
        let mut c = registers(pc);
        match pc {
            ENTER => c.gpr[3] = END - 28,
            CLEAR => {
                for m in [&mut *mem, &mut *oracle] {
                    m.write_u32(NODE + 36, END - 60).unwrap();
                }
            }
            LAST | FINISH => c.gpr[1] = END - 36,
            0x801a_2844 => c.gpr[31] = END - 162,
            0x801a_2934 => c.gpr[30] = END - 192,
            0x801a_282c => c.gpr[30] = END - 124,
            _ => return,
        }
        mem.clear_dirty();
        oracle.clear_dirty();
        let mut expected = c.clone();
        let fault = step(&mut expected, oracle);
        assert!(matches!(fault, Err(Stop::Fault { .. })), "block {pc:x}");
        decline(run, &mut c, mem);
        assert!(step(&mut c, mem) == fault);
        check(&c, &expected, mem, oracle);
    }
    #[test]
    fn recorded_service_blocks_match_steps_and_reject_patches() {
        recorded(ENTER..0x801a_2b10, 55, memory, select, differential);
    }
}
