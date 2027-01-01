//! MSL stdio buffer preparation, flushing and `fwrite` (`0x802d_e534..0x802d_e91c`).

use super::{branch, call, compare, store, word, Cpu, Mem};
use std::cmp::Ordering;

pub(super) fn prep_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = c.gpr[3];
    let r4 = word(m, f.wrapping_add(0x18))?;
    let mask = word(m, f.wrapping_add(0x2c))?;
    let r6 = word(m, f.wrapping_add(0x1c))?;
    let r5 = word(m, f.wrapping_add(0x20))?;
    let a24 = f.wrapping_add(0x24);
    let a28 = f.wrapping_add(0x28);
    let a34 = f.wrapping_add(0x34);
    m.ram(a24, 4)?;
    m.ram(a28, 4)?;
    m.ram(a34, 4)?;
    let r0 = r5.wrapping_sub(r4 & mask);
    m.write_u32(a24, r6).unwrap();
    m.write_u32(a28, r0).unwrap();
    m.write_u32(a34, r4).unwrap();
    c.gpr[4] = r4;
    c.gpr[6] = r6;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    Some(c.lr & !3)
}

pub(super) fn flush_buffer_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x10);
    let f = c.gpr[3];
    let a1c = f.wrapping_add(0x1c);
    let a24 = f.wrapping_add(0x24);
    m.ram(sp, 0x18)?;
    m.ram(a1c, 4)?;
    m.ram(a24, 4)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x14), c.lr).unwrap();
    m.write_u32(sp.wrapping_add(0xc), c.gpr[31]).unwrap();
    m.write_u32(sp.wrapping_add(0x8), c.gpr[30]).unwrap();
    let r5 = word(m, a1c).unwrap();
    let diff = word(m, a24).unwrap().wrapping_sub(r5);
    c.gpr[1] = sp;
    c.gpr[31] = c.gpr[4];
    c.gpr[30] = f;
    c.gpr[5] = r5;
    c.gpr[0] = diff;
    branch(c, (diff as i32).cmp(&0), diff == 0, 0x802d_e5d4, 44)
}

pub(super) fn flush_buffer_call(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = c.gpr[30];
    let r3 = c.gpr[3];
    let target = word(m, f.wrapping_add(0x40))?;
    let a28 = r3.wrapping_add(0x28);
    let a48 = f.wrapping_add(0x48);
    m.ram(a28, 4)?;
    m.ram(r3, 4)?;
    m.ram(a48, 4)?;
    m.write_u32(a28, c.gpr[0]).unwrap();
    let handle = word(m, r3).unwrap();
    let refcon = word(m, a48).unwrap();
    c.gpr[12] = target;
    c.gpr[4] = c.gpr[5];
    c.gpr[5] = f.wrapping_add(40);
    c.gpr[3] = handle;
    c.gpr[6] = refcon;
    c.ctr = target;
    call(c, target & !3, 0x802d_e5a8)
}

pub(super) fn fwrite_entry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0x30);
    m.ram(sp, 0x38)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(sp.wrapping_add(0x34), c.lr).unwrap();
    for r in 25..32 {
        m.write_u32(sp.wrapping_add(0x14 + 4 * (r - 25) as u32), c.gpr[r])
            .unwrap();
    }
    let (r3, r4, r5, r6) = (c.gpr[3], c.gpr[4], c.gpr[5], c.gpr[6]);
    c.gpr[0] = c.lr;
    c.gpr[1] = sp;
    c.gpr[27] = r4;
    c.gpr[28] = r6;
    c.gpr[26] = r3;
    c.gpr[25] = r5;
    c.gpr[4] = 0;
    c.gpr[3] = r6;
    call(c, 0x802e_44f8, 0x802d_e640)
}

pub(super) fn fwrite_total_bytes(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let total = c.gpr[27].wrapping_mul(c.gpr[25]);
    c.gpr[30] = total;
    branch(c, (total as i32).cmp(&0), total == 0, 0x802d_e674, 8)
}

pub(super) fn test_file_bits<const OFF: u32, const ROT: u32, const MASK: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let v = word(m, c.gpr[28].wrapping_add(OFF))?.rotate_left(ROT) & MASK;
    c.gpr[0] = v;
    branch(c, (v as i32).cmp(&0), v != 0, TARGET, 12)
}

pub(super) fn fwrite_zero_exit(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x802d_e908)
}

pub(super) fn fwrite_check_unbuffered(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[28].wrapping_add(4))?;
    let bit = mode.rotate_left(13) & 1;
    c.gpr[3] = mode;
    c.gpr[31] = 1;
    c.gpr[4] = 0;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x802d_e6a8, 20)
}

pub(super) fn fwrite_set_always_buffer(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = 1;
    compare(c, Ordering::Greater);
    Some(0x802d_e6c8)
}

pub(super) fn fwrite_check_writable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[28].wrapping_add(4))?;
    let rot = mode.rotate_left(5);
    let bit = rot & 2;
    c.gpr[3] = mode;
    c.gpr[0] = rot & 7;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x802d_e724, 16)
}

pub(super) fn fwrite_check_append(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let bit = c.gpr[0] & 4;
    c.gpr[0] = bit;
    branch(c, (bit as i32).cmp(&0), bit == 0, 0x802d_e70c, 8)
}

pub(super) fn fwrite_enter_write_state(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[28].wrapping_add(8);
    let state = (word(m, addr)? & !0xe000_0000) | 0x2000_0000;
    m.write_u32(addr, state).unwrap();
    c.gpr[0] = state;
    c.gpr[3] = c.gpr[28];
    call(c, 0x802d_e534, 0x802d_e724)
}

pub(super) fn fwrite_is_writing(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, c.gpr[28].wrapping_add(8))?.rotate_left(3) & 7;
    c.gpr[0] = state;
    branch(c, state.cmp(&1), state == 1, 0x802d_e74c, 16)
}

pub(super) fn fwrite_loop_init(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let remain = c.gpr[30] as i32;
    c.gpr[29] = 0;
    branch(c, remain.cmp(&0), remain == 0, 0x802d_e87c, 12)
}

pub(super) fn fwrite_buf_empty_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = c.gpr[28];
    let buf = word(m, f.wrapping_add(0x1c))?;
    let ptr = word(m, f.wrapping_add(0x24))?;
    c.gpr[3] = buf;
    c.gpr[4] = ptr;
    branch(c, ptr.cmp(&buf), ptr != buf, 0x802d_e770, 16)
}

pub(super) fn fwrite_chunk_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = c.gpr[28];
    let size = word(m, f.wrapping_add(0x20))?;
    let a28 = f.wrapping_add(0x28);
    let slot = c.gpr[1].wrapping_add(8);
    m.ram(a28, 4)?;
    m.ram(slot, 4)?;
    let used = c.gpr[4].wrapping_sub(c.gpr[3]);
    let room = size.wrapping_sub(used);
    m.write_u32(a28, room).unwrap();
    m.write_u32(slot, room).unwrap();
    c.gpr[3] = used;
    c.gpr[0] = room;
    c.gpr[5] = room;
    c.gpr[25] = 0;
    let ord = room.cmp(&c.gpr[30]);
    branch(c, ord, !ord.is_gt(), 0x802d_e79c, 36)
}

pub(super) fn fwrite_clamp_and_mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    let a4 = c.gpr[28].wrapping_add(4);
    m.ram(slot, 4)?;
    m.ram(a4, 4)?;
    m.write_u32(slot, c.gpr[30]).unwrap();
    let mode = word(m, a4).unwrap().rotate_left(7) & 3;
    c.gpr[5] = c.gpr[30];
    c.gpr[0] = mode;
    branch(c, mode.cmp(&1), mode != 1, 0x802d_e7d8, 24)
}

pub(super) fn fwrite_check_newline(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let found = c.gpr[3];
    c.gpr[25] = found;
    branch(c, (found as i32).cmp(&0), found == 0, 0x802d_e7d8, 12)
}

pub(super) fn fwrite_newline_chunk(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let end = c.gpr[3].wrapping_add(1);
    let len = end.wrapping_sub(c.gpr[26]);
    store(m, c.gpr[1].wrapping_add(8), len)?;
    c.gpr[0] = end;
    c.gpr[5] = len;
    branch(c, (len as i32).cmp(&0), len == 0, 0x802d_e818, 24)
}

pub(super) fn fwrite_reload_chunk(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let len = word(m, c.gpr[1].wrapping_add(8))?;
    c.gpr[5] = len;
    branch(c, (len as i32).cmp(&0), len == 0, 0x802d_e818, 12)
}

pub(super) fn fwrite_call_memcpy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[3] = word(m, c.gpr[28].wrapping_add(0x24))?;
    c.gpr[4] = c.gpr[26];
    call(c, 0x8000_4364, 0x802d_e7f0)
}

pub(super) fn fwrite_advance_buffer(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let slot = c.gpr[1].wrapping_add(8);
    let a24 = c.gpr[28].wrapping_add(0x24);
    let a28 = c.gpr[28].wrapping_add(0x28);
    let n = word(m, slot)?;
    let ptr = word(m, a24)?;
    let room = word(m, a28)?;
    let new_ptr = ptr.wrapping_add(n);
    m.write_u32(a24, new_ptr).unwrap();
    let n2 = word(m, slot).unwrap();
    let new_room = room.wrapping_sub(n2);
    m.write_u32(a28, new_room).unwrap();
    c.gpr[4] = n;
    c.gpr[26] = c.gpr[26].wrapping_add(n);
    c.gpr[30] = c.gpr[30].wrapping_sub(n);
    c.gpr[3] = n2;
    c.gpr[0] = new_room;
    branch(c, (new_room as i32).cmp(&0), new_room == 0, 0x802d_e838, 52)
}

pub(super) fn fwrite_mark_error(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let f = c.gpr[28];
    let a0a = f.wrapping_add(0xa);
    let a28 = f.wrapping_add(0x28);
    m.ram(a0a, 1)?;
    m.ram(a28, 4)?;
    m.write_u8(a0a, 1).unwrap();
    m.write_u32(a28, 0).unwrap();
    c.gpr[3] = 1;
    c.gpr[0] = 0;
    c.gpr[30] = 0;
    Some(0x802d_e87c)
}

pub(super) fn fwrite_accum_written(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let n = word(m, c.gpr[1].wrapping_add(8))?;
    let remain = c.gpr[30] as i32;
    c.gpr[0] = n;
    c.gpr[29] = c.gpr[29].wrapping_add(n);
    branch(c, remain.cmp(&0), remain == 0, 0x802d_e87c, 16)
}

pub(super) fn fwrite_check_full_buf(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[28].wrapping_add(4))?.rotate_left(7) & 3;
    c.gpr[0] = mode;
    branch(c, mode.cmp(&2), mode == 2, 0x802d_e904, 16)
}

pub(super) fn fwrite_clear_and_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a28 = c.gpr[28].wrapping_add(0x28);
    let sp = c.gpr[1];
    m.ram(a28, 4)?;
    m.ram(sp.wrapping_add(0x14), 36)?;
    m.write_u32(a28, 0).unwrap();
    c.gpr[3] = c.gpr[29].checked_div(c.gpr[27]).unwrap_or(0);
    for r in 25..32 {
        c.gpr[r] = word(m, sp.wrapping_add(0x14 + 4 * (r - 25) as u32)).unwrap();
    }
    let lr = word(m, sp.wrapping_add(0x34)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(48);
    Some(lr & !3)
}

pub(super) fn fwrite_leave(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1];
    m.ram(sp.wrapping_add(0x14), 36)?;
    for r in 25..32 {
        c.gpr[r] = word(m, sp.wrapping_add(0x14 + 4 * (r - 25) as u32)).unwrap();
    }
    let lr = word(m, sp.wrapping_add(0x34)).unwrap();
    c.gpr[0] = lr;
    c.lr = lr;
    c.gpr[1] = sp.wrapping_add(48);
    Some(lr & !3)
}
