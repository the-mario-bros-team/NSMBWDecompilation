//! OS exception vector installation, handler table, Hollywood rev and game name blocks.
use super::*;

const CR6_BIT: u32 = 1 << (31 - 6);
const EXC_TABLE: u32 = 0x8000_3000;
const EXC_DEFAULT: u32 = 0x801a_b0f0;
const MEMCPY: u32 = 0x8000_4364;
const DC_FLUSH: u32 = 0x801a_c4d0;
const IC_INVAL: u32 = 0x801a_c560;

pub(super) fn exc_check_syscall(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, 0x8000_0060)?;
    let r27 = word(m, 0x801a_b0b8)?;
    c.gpr[0] = r0;
    c.gpr[3] = 0x801a_b0e8;
    c.gpr[22] = 0x8000_0000;
    c.gpr[25] = 0x98;
    c.gpr[26] = 0x801a_b050;
    c.gpr[27] = r27;
    c.gpr[28] = 0x801a_b0b8;
    c.gpr[30] = 0x8033_22b8;
    branch(c, (r0 as i32).cmp(&0), r0 != 0, 0x801a_adf0, 52)
}

pub(super) fn exc_copy_syscall(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22].wrapping_add(96);
    c.gpr[4] = 0x801a_afe0;
    c.gpr[5] = 0x24;
    c.gpr[21] = 0x24;
    call(c, MEMCPY, c.pc + 32)
}

pub(super) fn exc_flush_syscall(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22].wrapping_add(96);
    c.gpr[4] = c.gpr[21];
    call(c, DC_FLUSH, c.pc + 12)
}

pub(super) fn exc_icache_syscall(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22].wrapping_add(96);
    c.gpr[4] = c.gpr[21];
    call(c, IC_INVAL, c.pc + 16)
}

pub(super) fn exc_loop_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hook = word(m, c.gpr[13].wrapping_sub(0x5014))?;
    c.gpr[0] = 0x801a_b010;
    c.gpr[3] = hook;
    c.gpr[21] = 4;
    c.gpr[22] = 0x801b_0000;
    c.gpr[23] = 0x6000_0000;
    c.gpr[24] = c.gpr[30].wrapping_add(976);
    c.gpr[29] = 0;
    c.gpr[31] = 0x801b_0000;
    branch(c, (hook as i32).cmp(&0), hook == 0, 0x801a_ae50, 48)
}

pub(super) fn exc_check_hook(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let hook = word(m, c.gpr[13].wrapping_sub(0x5014))?;
    c.gpr[3] = hook;
    branch(c, (hook as i32).cmp(&0), hook == 0, 0x801a_ae50, 12)
}

pub(super) fn exc_patch_num(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[29] & 0xff;
    let r0 = c.gpr[27] | r3;
    store(m, c.gpr[28], r0)?;
    c.gpr[0] = r0;
    c.gpr[3] = r3;
    call(c, 0x801b_b9c0, c.pc + 16)
}

pub(super) fn exc_nop_setup(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[21];
    let ord = n.cmp(&0);
    c.gpr[3] = n.wrapping_add(3) >> 2;
    c.gpr[4] = c.gpr[22].wrapping_sub(20312);
    branch(c, ord, !ord.is_gt(), 0x801a_aeec, 20)
}

pub(super) fn exc_nop_unroll(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let q = c.gpr[3] >> 3;
    c.gpr[0] = q;
    c.ctr = q;
    branch(c, (q as i32).cmp(&0), q == 0, 0x801a_aedc, 12)
}

pub(super) fn exc_nop_step(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let dst = c.gpr[4];
    store(m, dst, c.gpr[23])?;
    let ctr = c.gpr[3].wrapping_sub(1);
    c.ctr = ctr;
    c.gpr[4] = dst.wrapping_add(4);
    Some(if ctr != 0 { 0x801a_aee0 } else { c.pc + 16 })
}

pub(super) fn exc_copy_vec(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let off = (c.gpr[29] & 0xff) << 2;
    let vec = word(m, c.gpr[24].wrapping_add(off))?;
    let dst = vec.wrapping_add(0x8000_0000);
    c.gpr[0] = off;
    c.gpr[3] = dst;
    c.gpr[4] = c.gpr[26];
    c.gpr[5] = c.gpr[25];
    c.gpr[20] = dst;
    call(c, MEMCPY, c.pc + 28)
}

pub(super) fn exc_flush_vec(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[25];
    call(c, DC_FLUSH, c.pc + 12)
}

pub(super) fn exc_icache_vec(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[25];
    call(c, IC_INVAL, c.pc + 16)
}

pub(super) fn exc_loop_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let next = c.gpr[29].wrapping_add(1);
    c.gpr[29] = next;
    branch(c, next.cmp(&15), next < 15, 0x801a_ae14, 12)
}

pub(super) fn exc_fill_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sda = c.gpr[13].wrapping_sub(0x5038);
    let sda_ptr = m.ram(sda, 4)?.as_ptr() as usize;
    let tbl_ptr = m.ram(EXC_TABLE, 0x34)?.as_ptr() as usize;
    // Decline if the SDA pointer itself physically overlaps the exception table.
    if sda_ptr < tbl_ptr + 0x34 && tbl_ptr < sda_ptr + 4 {
        return None;
    }

    m.write_u32(sda, EXC_TABLE).unwrap();
    for off in (0..=0x30).step_by(4) {
        m.write_u32(EXC_TABLE + off, EXC_DEFAULT).unwrap();
    }
    c.gpr[3] = c.gpr[30].wrapping_add(1160);
    c.gpr[4] = EXC_TABLE;
    c.gpr[5] = EXC_DEFAULT;
    Some(c.pc + 128)
}

pub(super) fn exc_finish_table(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let a0 = c.gpr[4].wrapping_add(0x34);
    let sda = c.gpr[13].wrapping_sub(0x5038);
    let r5 = c.gpr[5];
    let r4_next = after_store(m, sda, a0, r5)?;
    let a1 = r4_next.wrapping_add(0x38);
    let stub = c.gpr[28];
    m.ram(a1, 4)?;
    m.ram(stub, 4)?;

    m.write_u32(a0, r5).unwrap();
    m.write_u32(a1, r5).unwrap();
    m.write_u32(stub, c.gpr[27]).unwrap();
    c.gpr[4] = r4_next;
    c.cr &= !CR6_BIT;
    Some(c.pc + 20)
}

pub(super) fn set_exc_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tbl = word(m, c.gpr[13].wrapping_sub(0x5038))?;
    let off = (c.gpr[3] & 0xff) << 2;
    let slot = tbl.wrapping_add(off);
    let prev = word(m, slot)?;
    m.write_u32(slot, c.gpr[4]).unwrap();
    c.gpr[0] = off;
    c.gpr[3] = prev;
    c.gpr[5] = tbl;
    Some(c.lr & !3)
}

pub(super) fn get_exc_handler(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tbl = word(m, c.gpr[13].wrapping_sub(0x5038))?;
    let off = (c.gpr[3] & 0xff) << 2;
    let val = word(m, tbl.wrapping_add(off))?;
    c.gpr[0] = off;
    c.gpr[3] = val;
    c.gpr[4] = tbl;
    Some(c.lr & !3)
}

pub(super) fn hollywood_rev(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = m.read_u32(0xcd00_6024).unwrap();
    c.gpr[0] = v;
    c.gpr[3] = v & 0xff;
    Some(c.lr & !3)
}

pub(super) fn register_version(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[3];
    c.gpr[3] = c.gpr[13].wrapping_sub(24996);
    c.cr &= !CR6_BIT;
    Some(c.pc + 12)
}

pub(super) fn gamename_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let v = word(m, c.gpr[13].wrapping_sub(0x5048))?;
    c.gpr[0] = v;
    c.gpr[3] = 0x8000_0000;
    c.gpr[6] = 0x8000_3194;
    branch(c, (v as i32).cmp(&0), v == 0, 0x801a_b1ec, 20)
}

pub(super) fn gamename_check(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let b = byte(m, c.gpr[3].wrapping_add(0x3194))?;
    let s = b as i8 as i32;
    c.gpr[0] = s as u32;
    c.gpr[3] = b;
    branch(c, s.cmp(&48), s < 48, 0x801a_b218, 16)
}

pub(super) fn gamename_copy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    const SRC: u32 = 0x8000_3180;
    let dst = c.gpr[13].wrapping_sub(0x5020);
    m.ram(SRC, 4)?;
    m.ram(dst, 5)?;

    let b0 = byte(m, SRC).unwrap();
    m.write_u8(dst, b0 as u8).unwrap();
    let b1 = byte(m, SRC + 1).unwrap();
    m.write_u8(dst.wrapping_add(1), b1 as u8).unwrap();
    let b2 = byte(m, SRC + 2).unwrap();
    m.write_u8(dst.wrapping_add(2), b2 as u8).unwrap();
    let b3 = byte(m, SRC + 3).unwrap();
    m.write_u8(dst.wrapping_add(3), b3 as u8).unwrap();
    m.write_u8(dst.wrapping_add(4), 0).unwrap();

    c.gpr[0] = 0;
    c.gpr[3] = dst;
    c.gpr[4] = b3;
    c.gpr[5] = dst;
    c.gpr[6] = SRC;
    Some(c.lr & !3)
}
