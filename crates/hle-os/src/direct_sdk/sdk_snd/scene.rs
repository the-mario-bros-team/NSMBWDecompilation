//! Scene sound singletons, start/stop dispatch and fade update blocks.
use super::super::gx_transform::{available, emit, single};
use super::super::transport::finish;
use super::super::wpad::call;
use super::super::{branch, byte, push, store, word, Cpu, Mem};
use super::word_after;
use guest_cpu::XER_CA;

pub(super) fn ctor_a_vtbl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[31], 0x8032_e0c8)?;
    c.gpr[3] = 0x8032_e0c8;
    call(c, 0x802d_6c30, 0x8019_b208)
}

pub(super) fn ctor_b_vtbl(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[31], 0x8032_e27c)?;
    c.gpr[4] = 0x8032_e27c;
    c.gpr[3] = c.gpr[31];
    call(c, 0x8019_b4f0, 0x8019_b4cc)
}

pub(super) fn ctor_b_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[3];
    const ZERO_WORDS: [u32; 8] = [0x10, 0x14, 0x18, 0x24, 0x28, 0x2c, 0x34, 0x40];
    const ZERO_BYTES: [u32; 12] = [
        0x1f, 0x20, 0x30, 0x38, 0x39, 0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x3f, 0x44,
    ];
    for off in ZERO_WORDS {
        m.ram(base.wrapping_add(off), 4)?;
    }
    m.ram(base.wrapping_add(0x1c), 2)?;
    m.ram(base.wrapping_add(0x1e), 1)?;
    for off in ZERO_BYTES {
        m.ram(base.wrapping_add(off), 1)?;
    }
    for off in ZERO_WORDS {
        m.write_u32(base.wrapping_add(off), 0).unwrap();
    }
    m.write_u16(base.wrapping_add(0x1c), 0).unwrap();
    m.write_u8(base.wrapping_add(0x1e), 0xff).unwrap();
    for off in ZERO_BYTES {
        m.write_u8(base.wrapping_add(off), 0).unwrap();
    }
    c.gpr[5] = 0;
    c.gpr[0] = u32::MAX;
    c.gpr[4] = 4;
    c.gpr[3] = base.wrapping_add(72);
    Some(0x8022_8dd0)
}

pub(super) fn start_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = c.gpr[3];
    m.ram(obj.wrapping_add(0x30), 1)?;
    m.ram(obj.wrapping_add(0x34), 4)?;
    m.ram(obj.wrapping_add(0x3d), 1)?;
    m.ram(obj.wrapping_add(0x3f), 1)?;
    m.ram(obj.wrapping_add(0x40), 4)?;
    m.ram(obj.wrapping_add(0x44), 1)?;
    push::<32, 29>(c, m)?;
    m.write_u8(obj.wrapping_add(0x30), 0).unwrap();
    m.write_u8(obj.wrapping_add(0x3d), 1).unwrap();
    m.write_u8(obj.wrapping_add(0x3f), 0).unwrap();
    m.write_u32(obj.wrapping_add(0x40), 0).unwrap();
    m.write_u8(obj.wrapping_add(0x44), 0).unwrap();
    m.write_u32(obj.wrapping_add(0x34), 0).unwrap();
    let v = c.gpr[4] as i32;
    c.gpr[5] = 0;
    c.gpr[0] = 1;
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = obj;
    branch(c, v.cmp(&0), v != 0, 0x8019_b6fc, 72)
}

pub(super) fn start_vcall(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = word(m, c.gpr[13].wrapping_sub(0x51f8))?;
    let vtbl = word(m, obj)?;
    let target = word(m, vtbl.wrapping_add(0xa4))?;
    c.gpr[3] = obj;
    c.gpr[4] = 0x8032_e12c;
    c.gpr[5] = 0;
    c.gpr[6] = 1;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, 0x8019_b6d0)
}

pub(super) fn start_player(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = word(m, c.gpr[13].wrapping_sub(0x51f8))?;
    c.gpr[3] = word(m, obj.wrapping_add(0x5bc))?;
    call(c, 0x8027_7a90, 0x8019_b6ec)
}

pub(super) fn guard_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    push::<16, 32>(c, m)?;
    let v = c.gpr[4] as i32;
    branch(c, v.cmp(&1), v != 1, 0x8019_b9d8, 20)
}

pub(super) fn guard_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let next = finish::<16>(c, m)?;
    c.gpr[3] = 1;
    Some(next)
}

pub(super) fn stop_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(16);
    m.ram(sp, 24)?;
    let t = top.to_be_bytes();
    let lr = c.lr.to_be_bytes();
    let r31 = c.gpr[31].to_be_bytes();
    let writes = [
        (sp, &t[..]),
        (top.wrapping_add(4), &lr[..]),
        (top.wrapping_sub(4), &r31[..]),
    ];
    let r5 = word_after(m, c.gpr[13].wrapping_sub(0x51f8), &writes)?;
    m.ram(r5.wrapping_add(0x5bc), 4)?;
    push::<16, 31>(c, m)?;
    let r3 = word(m, r5.wrapping_add(0x5bc)).unwrap();
    c.gpr[31] = c.gpr[3];
    c.gpr[4] = 0;
    c.gpr[5] = r5;
    c.gpr[3] = r3;
    call(c, 0x8027_9d50, 0x8019_bbc4)
}

pub(super) fn stop_vcall(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[31].wrapping_add(0x3a);
    m.ram(dst, 1)?;
    let one = [1u8];
    let writes = [(dst, &one[..])];
    let r3 = word_after(m, c.gpr[13].wrapping_sub(0x51f8), &writes)?;
    let vtbl = word_after(m, r3, &writes)?;
    let target = word_after(m, vtbl.wrapping_add(0x94), &writes)?;
    m.write_u8(dst, 1).unwrap();
    c.gpr[0] = 1;
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    c.gpr[3] = r3;
    c.gpr[12] = target;
    c.ctr = target;
    call(c, target & !3, 0x8019_bbf4)
}

pub(super) fn stop_notify(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let obj = word(m, c.gpr[13].wrapping_sub(0x51f8))?;
    c.gpr[3] = obj.wrapping_add(12);
    call(c, 0x8027_a410, 0x8019_bc00)
}

pub(super) fn stop_exit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[13].wrapping_sub(0x61e8);
    let sp = c.gpr[1];
    m.ram(dst, 4)?;
    m.ram(sp.wrapping_add(12), 4)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(dst, c.gpr[3]).unwrap();
    let saved = word(m, sp.wrapping_add(20)).unwrap();
    c.gpr[31] = word(m, sp.wrapping_add(12)).unwrap();
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn clear_scene_flag(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[3].wrapping_add(0x3f);
    let manager = word_after(m, c.gpr[13].wrapping_sub(0x51f8), &[(flag, &[0])])?;
    m.write_u8(flag, 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[4] = 0;
    c.gpr[3] = manager;
    Some(0x8019_5f10)
}

pub(super) fn ctor_c_fields(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[2].wrapping_sub(0x51a8))?);
    let base = c.gpr[31];
    let sp = c.gpr[1];
    m.ram(base, 4)?;
    for off in (0x10..=0x44).step_by(4) {
        m.ram(base.wrapping_add(off), 4)?;
    }
    m.ram(base.wrapping_add(0x48), 1)?;
    m.ram(sp.wrapping_add(12), 4)?;
    m.ram(sp.wrapping_add(20), 4)?;
    m.write_u32(base, 0x8032_e288).unwrap();
    m.write_u32(base.wrapping_add(0x10), u32::MAX).unwrap();
    for off in [0x14, 0x18, 0x38, 0x3c] {
        m.write_u32(base.wrapping_add(off), 118).unwrap();
    }
    for off in [0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34] {
        m.write_u32(base.wrapping_add(off), 0).unwrap();
    }
    emit(m, base.wrapping_add(0x40), f);
    emit(m, base.wrapping_add(0x44), f);
    m.write_u8(base.wrapping_add(0x48), 1).unwrap();
    let new_r31 = word(m, sp.wrapping_add(12)).unwrap();
    let saved = word(m, sp.wrapping_add(20)).unwrap();
    c.fpr[0] = [f, f];
    c.gpr[3] = base;
    c.gpr[4] = 0;
    c.gpr[5] = 118;
    c.gpr[6] = u32::MAX;
    c.gpr[31] = new_r31;
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = sp.wrapping_add(16);
    Some(saved & !3)
}

pub(super) fn fade_enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x60);
    m.ram(addr, 4)?;
    push::<32, 30>(c, m)?;
    let obj = c.gpr[3];
    let v = word(m, addr).unwrap();
    c.gpr[30] = obj;
    c.gpr[4] = v;
    branch(c, (v as i32).cmp(&0), (v as i32) < 0, 0x8019_e8c0, 36)
}

pub(super) fn fade_decrement(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let (v, carry) = c.gpr[4].overflowing_add(u32::MAX);
    store(m, c.gpr[3].wrapping_add(0x60), v)?;
    c.gpr[0] = v;
    c.xer = (c.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    branch(c, (v as i32).cmp(&0), (v as i32) >= 0, 0x8019_e8c0, 12)
}

pub(super) fn lock_handle<const SP_OFF: u32, const OBJ_OFF: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let base = word(m, c.gpr[13].wrapping_sub(0x51f8))?;
    c.gpr[3] = c.gpr[1].wrapping_add(SP_OFF);
    c.gpr[4] = base.wrapping_add(OBJ_OFF);
    call(c, 0x8027_fc50, c.pc + 16)
}

pub(super) fn fade_select(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[0] = v;
    c.gpr[31] = c.gpr[1].wrapping_add(12);
    branch(c, (v as i32).cmp(&0), v == 0, 0x8019_e864, 16)
}

pub(super) fn fade_first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = word(m, c.gpr[31])?;
    let r5 = word(m, c.gpr[30].wrapping_add(0x68))?;
    let r4 = byte(m, c.gpr[30].wrapping_add(0x64))?;
    c.gpr[3] = r3;
    c.gpr[5] = r5;
    c.gpr[4] = r4;
    branch(c, (r3 as i32).cmp(&0), r3 == 0, 0x8019_e880, 20)
}

pub(super) fn fade_call<const OFF: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let f = single(word(m, c.gpr[2].wrapping_sub(OFF))?);
    c.fpr[1] = [f, f];
    call(c, 0x8027_f890, c.pc + 8)
}

pub(super) fn fade_second(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = word(m, c.gpr[31])?;
    let r0 = byte(m, c.gpr[30].wrapping_add(0x64))?;
    let r5 = word(m, c.gpr[30].wrapping_add(0x68))?;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    c.gpr[5] = r5;
    c.gpr[4] = !r0;
    branch(c, (r3 as i32).cmp(&0), r3 == 0, 0x8019_e8a0, 24)
}

pub(super) fn fade_commit(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[30];
    let flag = byte(m, base.wrapping_add(0x64))?;
    m.ram(base.wrapping_add(0x48), 1)?;
    m.ram(base.wrapping_add(0x60), 4)?;
    m.write_u8(base.wrapping_add(0x48), flag as u8).unwrap();
    m.write_u32(base.wrapping_add(0x60), u32::MAX).unwrap();
    c.gpr[0] = u32::MAX;
    c.gpr[3] = c.gpr[1].wrapping_add(8);
    call(c, 0x8027_fd50, 0x8019_e8b8)
}
