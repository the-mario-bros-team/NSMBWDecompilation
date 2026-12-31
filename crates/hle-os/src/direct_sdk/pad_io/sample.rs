//! KPAD scale values, read arguments and status publication.
use super::*;

const SIZE: u32 = 0x578;
const BASE: u32 = 0x803a_1ac8;

pub(super) fn frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(112);
    store(m, sp, c.gpr[1])?;
    c.gpr[1] = sp;
    Some(if c.cr & (1 << 25) == 0 {
        0x801e_a918
    } else {
        c.pc + 8
    })
}
pub(super) fn save(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[1].wrapping_add(8);
    m.ram(dst, 32)?;
    for (i, &arg) in c.gpr[3..=10].iter().enumerate() {
        m.write_u32(dst + 4 * i as u32, arg).unwrap();
    }
    c.gpr[1] = c.gpr[1].wrapping_add(112);
    Some(c.lr & !3)
}
pub(super) fn scale(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    super::super::gx_transform::available(c)?;
    let off = c.gpr[3].wrapping_mul(SIZE);
    let base = BASE.wrapping_add(off);
    let dest = base.wrapping_add(0xb0);
    m.ram(dest, 8)?;
    for i in 0..2 {
        super::super::gx_transform::emit(m, dest + i * 4, c.fpr[1 + i as usize][0]);
    }
    c.gpr[0] = off;
    c.gpr[3] = base;
    Some(c.lr & !3)
}
pub(super) fn extended(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[7] = 1;
    Some(0x801e_d3c0)
}
struct Request {
    channel: u32,
    buffer: u32,
    length: u32,
    status: u32,
    extended: u32,
}
pub(super) fn read(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ready = byte(m, c.gpr[13].wrapping_sub(0x4b84))?;
    let args = Request {
        channel: c.gpr[3],
        buffer: c.gpr[4],
        length: c.gpr[5],
        status: c.gpr[6],
        extended: c.gpr[7],
    };
    c.gpr[0] = ready;
    c.gpr[8] = BASE;
    c.gpr[9] = args.channel.wrapping_mul(SIZE);
    c.gpr[25] = args.channel;
    c.gpr[29] = args.buffer;
    c.gpr[24] = args.length;
    c.gpr[30] = args.status;
    c.gpr[31] = args.extended;
    c.gpr[26] = BASE.wrapping_add(c.gpr[9]);
    c.gpr[23] = 0;
    c.gpr[22] = 0;
    branch(c, ready.cmp(&0), ready != 0, 0x801e_d414, 56)
}
pub(super) fn error(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[23] = (-3i32) as u32;
    Some(0x801e_da54)
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[30], c.gpr[23])?;
    c.gpr[11] = c.gpr[1].wrapping_add(240);
    c.gpr[3] = c.gpr[22];
    call(c, 0x802d_cda4, c.pc + 16)
}
