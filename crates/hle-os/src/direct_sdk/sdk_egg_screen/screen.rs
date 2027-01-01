//! Checked E1 EGG::Screen initialization, TV mode and static table blocks.
use super::super::gx_transform::{available, double, emit, single};
use super::super::transport::half;
use super::super::wpad::call;
use super::super::{branch, byte, compare, pop, push, word, Cpu, Mem};
use super::{double_after, half_after, word_after};
use guest_cpu::fp;

const SCREEN_TABLE: u32 = 0x8035_04e0;
const ROOT_SCREEN: u32 = 0x8042_4710;

pub(super) fn init_part1(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(48);
    let (r2, r3_in, r4_in, r5_in, r13) = (c.gpr[2], c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[13]);
    m.ram(sp, 56)?;
    m.ram(r3_in, 4)?;
    m.ram(r4_in, 4)?;
    m.ram(r2.wrapping_sub(0x3b10), 4)?;
    m.ram(r2.wrapping_sub(0x3b08), 8)?;
    m.ram(r13.wrapping_sub(0x4758), 1)?;
    m.ram(r13.wrapping_sub(0x4748), 4)?;

    m.write_u32(sp, top).unwrap();
    let r9 = u32::from(half(m, r3_in).unwrap());
    m.write_u32(sp.wrapping_add(0x34), c.lr).unwrap();
    let f8 = double(m, r2.wrapping_sub(0x3b08)).unwrap();
    m.write_u32(sp.wrapping_add(0x2c), c.gpr[31]).unwrap();
    let r5 = u32::from(half(m, r3_in.wrapping_add(2)).unwrap());
    let r10 = u32::from(half(m, r13.wrapping_sub(0x4748)).unwrap());
    m.write_u32(sp.wrapping_add(0x10), 0x4330_0000).unwrap();
    let f0 = single(word(m, r2.wrapping_sub(0x3b10)).unwrap());
    m.write_u32(sp.wrapping_add(0x14), r10).unwrap();
    let r7 = u32::from(half(m, r4_in).unwrap());
    let f2a = double(m, sp.wrapping_add(0x10)).unwrap();
    let r11 = u32::from(half(m, r13.wrapping_sub(0x4746)).unwrap());
    m.write_u32(sp.wrapping_add(0x18), 0x4330_0000).unwrap();
    let f3 = fp::round_single(f2a - f8);
    let r3 = u32::from(half(m, r4_in.wrapping_add(2)).unwrap());
    m.write_u32(sp.wrapping_add(0x1c), r9).unwrap();
    let flag_raw = byte(m, r13.wrapping_sub(0x4758)).unwrap();
    let f2b = double(m, sp.wrapping_add(0x18)).unwrap();
    m.write_u32(sp.wrapping_add(0x14), r11).unwrap();
    let r0 = flag_raw as i8 as i32 as u32;
    compare(c, (r0 as i32).cmp(&0));
    let f2 = fp::round_single(f2b - f8);
    let f1 = double(m, sp.wrapping_add(0x10)).unwrap();
    m.write_u32(sp.wrapping_add(0x1c), r7).unwrap();
    let f7 = fp::round_single(f3 / f2);
    let f4 = double(m, sp.wrapping_add(0x18)).unwrap();
    m.write_u32(sp.wrapping_add(0x14), r10).unwrap();

    c.gpr[0] = r0;
    c.gpr[1] = sp;
    c.gpr[3] = r3;
    c.gpr[5] = r5;
    c.gpr[6] = SCREEN_TABLE;
    c.gpr[7] = r7;
    c.gpr[8] = 0x8035_0000;
    c.gpr[9] = r9;
    c.gpr[10] = r10;
    c.gpr[11] = r11;
    c.gpr[31] = r5_in;
    c.fpr[0] = [f0, f0];
    c.fpr[1][0] = f1;
    c.fpr[2] = [f2, f2];
    c.fpr[3] = [f3, f3];
    c.fpr[4][0] = f4;
    c.fpr[7] = [f7, f7];
    c.fpr[8][0] = f8;
    Some(c.pc + 128)
}

pub(super) fn init_part2(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (sp, r6, r8) = (c.gpr[1], c.gpr[6], c.gpr[8]);
    m.ram(sp.wrapping_add(0x10), 16)?;
    m.ram(r6.wrapping_add(2), 34)?;
    m.ram(r8.wrapping_add(0x4e0), 2)?;

    let (f0_in, f1_in, f4_in, f7_in, f8) = (
        c.fpr[0][0],
        c.fpr[1][0],
        c.fpr[4][0],
        c.fpr[7][0],
        c.fpr[8][0],
    );
    m.write_u32(sp.wrapping_add(0x1c), c.gpr[5]).unwrap();
    let f3_a = double(m, sp.wrapping_add(0x18)).unwrap();
    emit(m, r6.wrapping_add(0x1c), f0_in);
    let f6 = fp::round_single(f1_in - f8);
    let f1_a = double(m, sp.wrapping_add(0x10)).unwrap();
    let f5_a = fp::round_single(f4_in - f8);
    m.write_u32(sp.wrapping_add(0x1c), c.gpr[3]).unwrap();
    let f4 = fp::round_single(f1_a - f8);
    m.write_u32(sp.wrapping_add(0x14), c.gpr[11]).unwrap();
    let f3_b = fp::round_single(f3_a - f8);
    let f1_b = double(m, sp.wrapping_add(0x18)).unwrap();
    let f2_a = double(m, sp.wrapping_add(0x10)).unwrap();
    let f5 = fp::round_single(f6 / f5_a);
    emit(m, r6.wrapping_add(0x20), f0_in);
    m.write_u16(r8.wrapping_add(0x4e0), c.gpr[9] as u16)
        .unwrap();
    m.write_u16(r6.wrapping_add(0x2), c.gpr[7] as u16).unwrap();
    emit(m, r6.wrapping_add(0x4), f7_in);
    m.write_u16(r6.wrapping_add(0xc), c.gpr[5] as u16).unwrap();
    let f3 = fp::round_single(f4 / f3_b);
    m.write_u16(r6.wrapping_add(0xe), c.gpr[3] as u16).unwrap();
    emit(m, r6.wrapping_add(0x8), f5);
    m.write_u16(r6.wrapping_add(0x18), c.gpr[10] as u16)
        .unwrap();
    m.write_u16(r6.wrapping_add(0x1a), c.gpr[11] as u16)
        .unwrap();
    emit(m, r6.wrapping_add(0x10), f3);
    let f2 = fp::round_single(f2_a - f8);
    let f0_a = fp::round_single(f1_b - f8);
    let f0 = fp::round_single(f2 / f0_a);
    emit(m, r6.wrapping_add(0x14), f0);

    c.fpr[0] = [f0, f0];
    c.fpr[1][0] = f1_b;
    c.fpr[2] = [f2, f2];
    c.fpr[3] = [f3, f3];
    c.fpr[4] = [f4, f4];
    c.fpr[5] = [f5, f5];
    c.fpr[6] = [f6, f6];
    Some(if c.cr & (1 << 29) == 0 {
        0x802d_0be8
    } else {
        c.pc + 116
    })
}

pub(super) fn init_root_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(ROOT_SCREEN, 8)?;
    m.write_u32(ROOT_SCREEN, 0).unwrap();
    let v = word(m, ROOT_SCREEN + 4).unwrap();
    c.gpr[3] = 0x8042_0000;
    c.gpr[4] = ROOT_SCREEN;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&1), v == 1, 0x802d_0c18, 28)
}

pub(super) fn init_root_dims(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (sp, r2, r13) = (c.gpr[1], c.gpr[2], c.gpr[13]);
    let idx = word(m, r13.wrapping_sub(0x4778))?;
    let r6 = idx.wrapping_mul(12);
    let entry = SCREEN_TABLE.wrapping_add(r6);
    m.ram(r2.wrapping_sub(0x3b10), 16)?;
    m.ram(entry, 4)?;
    m.ram(ROOT_SCREEN + 0x08, 8)?;
    m.ram(ROOT_SCREEN + 0x18, 8)?;
    m.ram(ROOT_SCREEN + 0x34, 2)?;
    m.ram(sp.wrapping_add(8), 24)?;

    let f2 = double(m, r2.wrapping_sub(0x3b08)).unwrap();
    let f4 = single(word(m, r2.wrapping_sub(0x3b0c)).unwrap());
    let flags = u32::from(half(m, ROOT_SCREEN + 0x34).unwrap()) | 1;
    let r3 = u32::from(half(m, entry).unwrap());
    let r4 = u32::from(half(m, entry.wrapping_add(2)).unwrap());
    m.write_u32(sp.wrapping_add(0x14), r4).unwrap();
    let f3 = single(word(m, r2.wrapping_sub(0x3b10)).unwrap());
    m.write_u32(sp.wrapping_add(0x1c), r3).unwrap();
    let f1 = fp::round_single(double(m, sp.wrapping_add(0x10)).unwrap() - f2);
    let f0 = fp::round_single(double(m, sp.wrapping_add(0x18)).unwrap() - f2);
    emit(m, ROOT_SCREEN + 0x18, f4);
    emit(m, ROOT_SCREEN + 0x1c, f3);
    emit(m, sp.wrapping_add(0x8), f0);
    emit(m, sp.wrapping_add(0xc), f1);
    emit(m, ROOT_SCREEN + 0x8, f0);
    m.write_u16(ROOT_SCREEN + 0x34, flags as u16).unwrap();
    emit(m, ROOT_SCREEN + 0xc, f1);

    c.gpr[0] = flags;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = ROOT_SCREEN;
    c.gpr[6] = r6;
    c.fpr[0] = [f0, f0];
    c.fpr[1] = [f1, f1];
    c.fpr[2][0] = f2;
    c.fpr[3] = [f3, f3];
    c.fpr[4] = [f4, f4];
    let r31 = c.gpr[31] as i32;
    branch(c, r31.cmp(&0), r31 != 0, 0x802d_0c90, 116)
}

pub(super) fn init_root_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a_root = c.gpr[13].wrapping_sub(0x4774);
    let a_parent = c.gpr[5].wrapping_add(0x3c);
    let a_mode = c.gpr[13].wrapping_sub(0x4778);
    m.ram(a_root, 4)?;
    m.ram(a_parent, 4)?;
    m.ram(a_mode, 4)?;
    m.write_u32(a_root, c.gpr[5]).unwrap();
    m.write_u32(a_parent, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[3] = word(m, a_mode).unwrap();
    call(c, 0x802d_1aa0, c.pc + 20)
}

pub(super) fn ctor_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(48);
    let (r2, r13) = (c.gpr[2], c.gpr[13]);
    let a_mode = r13.wrapping_sub(0x4778);
    m.ram(sp, 56)?;
    m.ram(r2.wrapping_sub(0x3b08), 16)?;
    let w_sp = top.to_be_bytes();
    let w_lr = c.lr.to_be_bytes();
    let w_r31 = c.gpr[31].to_be_bytes();
    let idx = word_after(
        m,
        a_mode,
        &[
            (sp, &w_sp),
            (sp.wrapping_add(0x34), &w_lr),
            (sp.wrapping_add(0x2c), &w_r31),
        ],
    )?;
    let entry = SCREEN_TABLE.wrapping_add(idx.wrapping_mul(12));
    m.ram(entry, 4)?;

    m.write_u32(sp, top).unwrap();
    let f4 = double(m, r2.wrapping_sub(0x3b08)).unwrap();
    m.write_u32(sp.wrapping_add(0x34), c.lr).unwrap();
    let f1 = single(word(m, r2.wrapping_sub(0x3b00)).unwrap());
    m.write_u32(sp.wrapping_add(0x2c), c.gpr[31]).unwrap();
    let f2 = single(word(m, r2.wrapping_sub(0x3afc)).unwrap());
    let mode = word(m, a_mode).unwrap();
    m.write_u32(sp.wrapping_add(0x10), 0x4330_0000).unwrap();
    let r6 = mode.wrapping_mul(12);
    m.write_u32(sp.wrapping_add(0x18), 0x4330_0000).unwrap();
    let addr = SCREEN_TABLE.wrapping_add(r6);
    let w_val = u32::from(half(m, addr).unwrap());
    let h_val = u32::from(half(m, addr.wrapping_add(2)).unwrap());
    m.write_u32(sp.wrapping_add(0x14), h_val).unwrap();
    m.write_u32(sp.wrapping_add(0x1c), w_val).unwrap();
    let f3 = fp::round_single(double(m, sp.wrapping_add(0x10)).unwrap() - f4);
    let f0 = fp::round_single(double(m, sp.wrapping_add(0x18)).unwrap() - f4);
    emit(m, sp.wrapping_add(0xc), f3);
    emit(m, sp.wrapping_add(0x8), f0);

    c.gpr[0] = w_val;
    c.gpr[1] = sp;
    c.gpr[4] = 1;
    c.gpr[5] = sp.wrapping_add(8);
    c.gpr[6] = 1;
    c.gpr[31] = c.gpr[3];
    c.fpr[0] = [f0, f0];
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    c.fpr[3] = [f3, f3];
    c.fpr[4][0] = f4;
    call(c, 0x802c_6a30, c.pc + 120)
}

pub(super) fn ctor_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f0 = single(word(m, c.gpr[2].wrapping_sub(0x3b0c))?);
    let base = c.gpr[31];
    m.ram(base.wrapping_add(0x38), 32)?;
    m.write_u32(base.wrapping_add(0x38), 0x8035_0504).unwrap();
    m.write_u32(base.wrapping_add(0x3c), 0).unwrap();
    for off in [0x40u32, 0x44, 0x48, 0x4c, 0x50, 0x54] {
        emit(m, base.wrapping_add(off), f0);
    }
    c.fpr[0] = [f0, f0];
    c.gpr[0] = 0;
    c.gpr[3] = base;
    c.gpr[4] = 0;
    call(c, 0x802d_1250, c.pc + 60)
}

pub(super) fn ctor_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = c.gpr[31];
    let next = pop::<48, 31>(c, m)?;
    c.gpr[3] = v;
    Some(next)
}

pub(super) fn set_parent_null(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&0), v == 0, 0x802d_125c, 8)
}

pub(super) fn set_parent_same(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r4 = word(m, c.gpr[13].wrapping_sub(0x4774))?;
    let r0 = word(m, c.gpr[3].wrapping_add(0x3c))?;
    c.gpr[4] = r4;
    c.gpr[0] = r0;
    branch(c, r0.cmp(&r4), r0 == r4, c.lr & !3, 16)
}

pub(super) fn set_tv_mode_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let a_root = c.gpr[13].wrapping_sub(0x4774);
    let a_mode = c.gpr[13].wrapping_sub(0x4778);
    m.ram(sp, 40)?;
    m.ram(a_root, 4)?;
    m.ram(a_mode, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x24), c.lr).unwrap();
    let r6 = word(m, a_root).unwrap();
    m.write_u32(a_mode, c.gpr[3]).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[6] = r6;
    branch(c, (r6 as i32).cmp(&0), r6 == 0, 0x802d_1b28, 28)
}

pub(super) fn set_tv_mode_apply(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (sp, r2, r6, r13) = (c.gpr[1], c.gpr[2], c.gpr[6], c.gpr[13]);
    let entry1 = SCREEN_TABLE.wrapping_add(c.gpr[3].wrapping_mul(12));
    let a_mode = r13.wrapping_sub(0x4778);
    let a_root = r13.wrapping_sub(0x4774);
    let a_cb = r13.wrapping_sub(0x4770);
    m.ram(r6.wrapping_add(0x34), 2)?;
    m.ram(r6.wrapping_add(0x8), 4)?;
    m.ram(sp.wrapping_add(8), 16)?;
    m.ram(entry1, 2)?;
    m.ram(r2.wrapping_sub(0x3b08), 8)?;
    m.ram(a_mode, 12)?;

    // Predict the five stores in the first half so second-half pointer reloads
    // are fully validated before mutating any state.
    let flags1 = half(m, r6.wrapping_add(0x34))? | 1;
    let w1 = 0x4330_0000u32.to_be_bytes();
    let h1 = half_after(m, entry1, &[(sp.wrapping_add(8), &w1)])?;
    let w2 = u32::from(h1).to_be_bytes();
    let pre2 = [
        (sp.wrapping_add(8), &w1[..]),
        (sp.wrapping_add(0xc), &w2[..]),
    ];
    let f1_pred = double_after(m, r2.wrapping_sub(0x3b08), &pre2)?;
    let f0_pred = fp::round_single(double_after(m, sp.wrapping_add(8), &pre2)? - f1_pred);
    let w3 = flags1.to_be_bytes();
    let w4 = 0x4330_0000u32.to_be_bytes();
    let w5 = fp::double_to_single(f0_pred.to_bits()).to_be_bytes();
    let writes = [
        (sp.wrapping_add(8), &w1[..]),
        (sp.wrapping_add(0xc), &w2[..]),
        (r6.wrapping_add(0x34), &w3[..]),
        (sp.wrapping_add(0x10), &w4[..]),
        (r6.wrapping_add(0x8), &w5[..]),
    ];
    let mode2 = word_after(m, a_mode, &writes)?;
    let root2 = word_after(m, a_root, &writes)?;
    let entry2 = SCREEN_TABLE.wrapping_add(mode2.wrapping_mul(12));
    m.ram(entry2.wrapping_add(2), 2)?;
    m.ram(root2.wrapping_add(0x34), 2)?;
    m.ram(root2.wrapping_add(0xc), 4)?;

    let f1_flags = u32::from(half(m, r6.wrapping_add(0x34)).unwrap()) | 1;
    m.write_u32(sp.wrapping_add(8), 0x4330_0000).unwrap();
    let r4_1 = u32::from(half(m, entry1).unwrap());
    m.write_u32(sp.wrapping_add(0xc), r4_1).unwrap();
    let f1 = double(m, r2.wrapping_sub(0x3b08)).unwrap();
    let f0_a = double(m, sp.wrapping_add(8)).unwrap();
    m.write_u16(r6.wrapping_add(0x34), f1_flags as u16).unwrap();
    let f0_1 = fp::round_single(f0_a - f1);
    m.write_u32(sp.wrapping_add(0x10), 0x4330_0000).unwrap();
    emit(m, r6.wrapping_add(0x8), f0_1);

    let m2 = word(m, a_mode).unwrap();
    let r4 = word(m, a_root).unwrap();
    let e2 = SCREEN_TABLE.wrapping_add(m2.wrapping_mul(12));
    let f2_flags = u32::from(half(m, r4.wrapping_add(0x34)).unwrap()) | 1;
    let r3 = u32::from(half(m, e2.wrapping_add(2)).unwrap());
    m.write_u32(sp.wrapping_add(0x14), r3).unwrap();
    let f0_b = double(m, sp.wrapping_add(0x10)).unwrap();
    m.write_u16(r4.wrapping_add(0x34), f2_flags as u16).unwrap();
    let f0 = fp::round_single(f0_b - f1);
    emit(m, r4.wrapping_add(0xc), f0);
    let r12 = word(m, a_cb).unwrap();

    c.gpr[0] = f2_flags;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = SCREEN_TABLE;
    c.gpr[12] = r12;
    c.fpr[0] = [f0, f0];
    c.fpr[1][0] = f1;
    branch(c, (r12 as i32).cmp(&0), r12 == 0, 0x802d_1b40, 120)
}

pub(super) fn set_tv_mode_default_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    call(c, 0x801d_d1d0, c.pc + 16)
}

pub(super) fn set_tv_mode_default_call(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let b = c.gpr[3] & 0xff;
    let r0 = b.wrapping_neg() | b;
    c.gpr[0] = r0;
    c.gpr[3] = (r0 >> 31) & 1;
    call(c, 0x802d_1aa0, c.pc + 20)
}

pub(super) fn sinit_tables(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let (r2, r13) = (c.gpr[2], c.gpr[13]);
    let r4 = r13.wrapping_sub(0x4768);
    let r3 = r13.wrapping_sub(0x4760);
    m.ram(sp, 32)?;
    m.ram(r2.wrapping_sub(0x3b10), 8)?;
    m.ram(r2.wrapping_sub(0x3af0), 8)?;
    m.ram(SCREEN_TABLE + 4, 32)?;
    m.ram(r4, 16)?;

    m.write_u32(sp, top).unwrap();
    let f2 = single(word(m, r2.wrapping_sub(0x3b10)).unwrap());
    let f0a = single(word(m, r2.wrapping_sub(0x3af0)).unwrap());
    emit(m, sp.wrapping_add(0x18), f0a);
    let f0 = single(word(m, r2.wrapping_sub(0x3b0c)).unwrap());
    let f1 = single(word(m, r2.wrapping_sub(0x3aec)).unwrap());
    emit(m, sp.wrapping_add(0x1c), f2);
    let r9 = word(m, sp.wrapping_add(0x18)).unwrap();
    emit(m, sp.wrapping_add(0x10), f1);
    let r8 = word(m, sp.wrapping_add(0x1c)).unwrap();
    emit(m, sp.wrapping_add(0x14), f2);
    let r7 = word(m, sp.wrapping_add(0x10)).unwrap();
    emit(m, sp.wrapping_add(0x8), f2);
    let r6 = word(m, sp.wrapping_add(0x14)).unwrap();
    emit(m, sp.wrapping_add(0xc), f2);
    let r5 = word(m, sp.wrapping_add(0x8)).unwrap();
    let r0 = word(m, sp.wrapping_add(0xc)).unwrap();

    for (off, val) in [
        (0x04u32, r9),
        (0x08, r8),
        (0x10, r7),
        (0x14, r6),
        (0x1c, r5),
        (0x20, r0),
    ] {
        m.write_u32(SCREEN_TABLE + off, val).unwrap();
    }
    emit(m, r4, f2);
    emit(m, r4.wrapping_add(4), f2);
    emit(m, r3, f0);
    emit(m, r3.wrapping_add(4), f0);

    c.gpr[0] = r0;
    c.gpr[3] = r3;
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[6] = r6;
    c.gpr[7] = r7;
    c.gpr[8] = r8;
    c.gpr[9] = r9;
    c.gpr[10] = SCREEN_TABLE;
    c.fpr[0] = [f0, f0];
    c.fpr[1] = [f1, f1];
    c.fpr[2] = [f2, f2];
    Some(c.pc + 128)
}

pub(super) fn sinit_root(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x8042_4798;
    Some(0x802d_0cc0)
}
