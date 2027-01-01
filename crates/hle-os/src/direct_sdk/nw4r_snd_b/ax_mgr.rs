//! NW4R AxManager fade updates, callback traversal and aux mixer processing
//! (`0x8026_0f18..0x8026_1b1c`).

use super::super::gx_transform::{available, single};
use super::super::wpad::call;
use super::super::{branch, byte, store, word, Cpu, Mem};
use guest_cpu::fp;

const AX_MGR: u32 = 0x803f_c810;
const SDA_FLAG_OFF: u32 = 0x4994;

pub(super) fn mode_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[3])?;
    let r4 = c.gpr[4];
    c.gpr[0] = v;
    c.gpr[25] = c.gpr[3];
    c.gpr[26] = r4;
    branch(c, (v as i32).cmp(&(r4 as i32)), v == r4, 0x8026_108c, 20)
}

pub(super) fn load_r3_ret(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[3])?;
    Some(c.lr & !3)
}

pub(super) fn fade_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let lr_slot = top.wrapping_add(4);
    let f0_addr = c.gpr[2].wrapping_sub(0x48a8);
    m.ram(sp, 4)?;
    m.ram(lr_slot, 4)?;
    m.ram(f0_addr, 4)?;
    m.write_u32(sp, top).unwrap();
    let f0 = single(word(m, f0_addr).unwrap());
    m.write_u32(lr_slot, c.lr).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.fpr[0] = [f0, f0];
    let cc = fp::compare(c.fpr[1][0], f0);
    c.cr = (c.cr & 0x0fff_ffff) | (cc << 28);
    c.fpscr = (c.fpscr & !0xf000) | (cc << 12);
    Some(if cc & 8 == 0 {
        0x8026_10dc
    } else {
        0x8026_10d8
    })
}

pub(super) fn fade_frame_cmp(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    let r6 = word(m, base.wrapping_add(0x24))?;
    let r0 = word(m, base.wrapping_add(0x28))?;
    c.gpr[6] = r6;
    c.gpr[0] = r0;
    branch(
        c,
        (r0 as i32).cmp(&(r6 as i32)),
        (r0 as i32) < (r6 as i32),
        0x8026_10f4,
        16,
    )
}

pub(super) fn fade_load_target(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f0 = single(word(m, c.gpr[3].wrapping_add(0x20))?);
    c.fpr[0] = [f0, f0];
    Some(0x8026_113c)
}

pub(super) fn fade_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[3];
    let a1c = base.wrapping_add(0x1c);
    let a20 = base.wrapping_add(0x20);
    let a24 = base.wrapping_add(0x24);
    let a28 = base.wrapping_add(0x28);
    m.ram(a1c, 4)?;
    m.ram(a20, 4)?;
    m.ram(a24, 4)?;
    m.ram(a28, 4)?;
    let frames = c.gpr[4];
    let r6 = frames.wrapping_add(2);
    let q = ((0x5555_5556i64 * i64::from(r6 as i32)) >> 32) as u32;
    let steps = q.wrapping_add(q >> 31);
    m.write_u32(a28, 0).unwrap();
    m.write_u32(a1c, fp::double_to_single(c.fpr[0][0].to_bits()))
        .unwrap();
    m.write_u32(a20, fp::double_to_single(c.fpr[1][0].to_bits()))
        .unwrap();
    m.write_u32(a24, steps).unwrap();
    c.gpr[5] = 0x5555_0000;
    c.gpr[6] = r6;
    c.gpr[4] = q;
    c.gpr[0] = steps;
    branch(c, (frames as i32).cmp(&0), frames != 0, 0x8026_117c, 52)
}

pub(super) fn fade_notify(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 8;
    call(c, 0x8028_3530, 0x8026_117c)
}

pub(super) fn sda_flag_check<const DELTA: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[13].wrapping_sub(SDA_FLAG_OFF))? as u8 as i8 as i32;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, c.pc + 8 + DELTA, 12)
}

pub(super) fn callback_list_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head_addr = AX_MGR + 0xc;
    let first = word(m, head_addr)?;
    c.gpr[25] = 0x8040_0000;
    c.gpr[26] = AX_MGR;
    c.gpr[27] = 0x8026_0000;
    c.gpr[28] = 0x8040_0000;
    c.gpr[29] = 1;
    c.gpr[30] = head_addr;
    c.gpr[31] = first;
    Some(0x8026_1210)
}

pub(super) fn callback_invoke(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let node = c.gpr[31];
    let next = word(m, node)?;
    let func = word(m, node.wrapping_add(8))?;
    c.gpr[3] = node;
    c.gpr[31] = next;
    c.gpr[12] = func;
    c.ctr = func;
    call(c, func & !3, 0x8026_1210)
}

pub(super) fn next_callback_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, AX_MGR + 0x14)?;
    c.gpr[31] = AX_MGR;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8026_12d0, 20)
}

pub(super) fn aux_enter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = c.gpr[3];
    c.gpr[29] = c.gpr[4];
    call(c, 0x801b_5fa0, 0x8026_1760)
}

pub(super) fn aux_save_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = byte(m, c.gpr[13].wrapping_sub(SDA_FLAG_OFF))? as u8 as i8 as i32;
    c.gpr[0] = v as u32;
    c.gpr[31] = c.gpr[3];
    branch(c, v.cmp(&0), v != 0, 0x8026_179c, 16)
}

pub(super) fn aux_mode_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, AX_MGR)?;
    c.gpr[3] = 0x8040_0000;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&2), v != 2, 0x8026_17d4, 16)
}

pub(super) fn aux_copy_ptrs(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[24];
    let dst = c.gpr[1].wrapping_add(8);
    let flag = c.gpr[13].wrapping_sub(SDA_FLAG_OFF);
    for off in [0, 4, 8] {
        m.ram(src.wrapping_add(off), 4)?;
        m.ram(dst.wrapping_add(off), 4)?;
    }
    m.ram(flag, 1)?;
    for off in [0, 4, 8] {
        let w = word(m, src.wrapping_add(off)).unwrap();
        m.write_u32(dst.wrapping_add(off), w).unwrap();
    }
    let v = byte(m, flag).unwrap() as u8 as i8 as i32;
    c.gpr[30] = 3;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8026_1828, 40)
}

pub(super) fn aux_zero_count_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r23 = AX_MGR.wrapping_add(c.gpr[29]);
    let v = byte(m, r23.wrapping_add(0xf0))?;
    c.gpr[24] = AX_MGR;
    c.gpr[23] = r23;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v == 0, 0x8026_1904, 24)
}

pub(super) fn aux_zero_begin(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[23].wrapping_add(0xf0);
    let v = byte(m, addr)?;
    let dec = v.wrapping_sub(1);
    m.write_u8(addr, dec as u8).unwrap();
    c.gpr[3] = v;
    c.gpr[24] = c.gpr[1].wrapping_add(8);
    c.gpr[25] = 0;
    c.gpr[0] = dec;
    Some(0x8026_18a4)
}

pub(super) fn aux_zero_clear(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[24])?;
    c.gpr[4] = 0;
    c.gpr[5] = 384;
    call(c, 0x8000_46b4, 0x8026_189c)
}

pub(super) fn aux_zero_step<const ADVANCE: bool>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    if ADVANCE {
        c.gpr[24] = c.gpr[24].wrapping_add(4);
        c.gpr[25] = c.gpr[25].wrapping_add(1);
    }
    let (a, b) = (c.gpr[25] as i32, c.gpr[30] as i32);
    branch(
        c,
        a.cmp(&b),
        a < b,
        0x8026_188c,
        if ADVANCE { 16 } else { 8 },
    )
}

pub(super) fn aux_store_elapsed<const TAIL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = c.gpr[29] << 2;
    let r3 = AX_MGR.wrapping_add(off);
    let elapsed = c.gpr[3].wrapping_sub(c.gpr[31]);
    store(m, r3.wrapping_add(0xf4), elapsed)?;
    c.gpr[0] = off;
    c.gpr[3] = r3;
    c.gpr[4] = AX_MGR;
    c.gpr[5] = elapsed;
    if TAIL {
        c.gpr[11] = c.gpr[1].wrapping_add(64);
        call(c, 0x802d_cdb0, 0x8026_1b0c)
    } else {
        Some(0x8026_1b04)
    }
}

pub(super) fn aux_bus_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = (c.gpr[29] as i32).wrapping_mul(12) as u32;
    let r23 = AX_MGR.wrapping_add(off);
    let v = word(m, r23.wrapping_add(0xb4))?;
    c.gpr[24] = AX_MGR;
    c.gpr[23] = r23;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, 0x8026_19d8, 28)
}

pub(super) fn aux_list_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = c.gpr[23].wrapping_add(0xb8);
    c.gpr[28] = word(m, head)?;
    c.gpr[27] = head;
    c.gpr[23] = 0x8040_0000;
    c.gpr[24] = 0x8026_0000;
    c.gpr[25] = 0x8040_0000;
    c.gpr[26] = 1;
    Some(0x8026_1a80)
}

pub(super) fn aux_invoke<const FULL: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let (obj, func) = if FULL {
        let obj = c.gpr[28].wrapping_sub(4);
        let vtbl = word(m, obj)?;
        (obj, word(m, vtbl.wrapping_add(0x14))?)
    } else {
        (0, c.gpr[12])
    };
    let f1 = single(word(m, c.gpr[2].wrapping_sub(0x4894))?);
    let r8 = word(m, c.gpr[23].wrapping_sub(0x37f0))?;
    if FULL {
        c.gpr[3] = obj;
        c.gpr[4] = c.gpr[30];
        c.gpr[5] = c.gpr[1].wrapping_add(8);
        c.gpr[6] = 384;
        c.gpr[12] = func;
    }
    c.fpr[1] = [f1, f1];
    c.gpr[7] = 0;
    c.gpr[8] = r8;
    c.ctr = func;
    call(c, func & !3, 0x8026_1a7c)
}

pub(super) fn aux_advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = word(m, c.gpr[28])?;
    let v = byte(m, c.gpr[13].wrapping_sub(SDA_FLAG_OFF))? as u8 as i8 as i32;
    c.gpr[28] = next;
    c.gpr[0] = v as u32;
    branch(c, v.cmp(&0), v != 0, 0x8026_1aa8, 16)
}
