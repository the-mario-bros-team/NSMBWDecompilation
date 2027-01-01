//! Checked E1 `OSLink` / `Link` / `__OSModuleInit` blocks (`0x801b_1c30..0x801b_2390`).

use super::*;

pub(super) fn enter_link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(32);
    let r3 = c.gpr[3];
    m.ram(sp, 40)?;
    m.ram(r3.wrapping_add(0x1c), 4)?;
    m.ram(r3.wrapping_add(0x33), 1)?;
    push::<32, 28>(c, m)?;
    let r6 = word(m, r3.wrapping_add(0x1c)).unwrap();
    m.write_u8(r3.wrapping_add(0x33), 0).unwrap();
    c.gpr[0] = 0;
    c.gpr[31] = c.gpr[5];
    c.gpr[30] = c.gpr[4];
    c.gpr[29] = r3;
    c.gpr[6] = r6;
    branch(c, r6.cmp(&3), r6 > 3, 0x801b_1cac, 60)
}

pub(super) fn check_ver_lt2(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let r6 = c.gpr[6];
    branch(c, r6.cmp(&2), r6 < 2, 0x801b_1cb4, 8)
}

pub(super) fn load_align<const OFF: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let r5 = word(m, c.gpr[3].wrapping_add(OFF))?;
    c.gpr[5] = r5;
    branch(c, (r5 as i32).cmp(&0), r5 == 0, TARGET, 12)
}

pub(super) fn check_align<const RA: usize, const EQ: bool, const TARGET: u32>(
    c: &mut Cpu,
    _: &mut Mem,
) -> Option<u32> {
    let a = c.gpr[RA];
    let b = c.gpr[5];
    let q = a.checked_div(b).unwrap_or(0);
    let r0 = a.wrapping_sub(q.wrapping_mul(b));
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), (r0 == 0) == EQ, TARGET, 16)
}

pub(super) fn load_tail(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r6 = word(m, 0x8000_30cc)?;
    c.gpr[5] = 0x8000_0000;
    c.gpr[6] = r6;
    branch(c, (r6 as i32).cmp(&0), r6 != 0, 0x801b_1ccc, 16)
}

pub(super) fn store_head(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    store(m, c.gpr[5].wrapping_add(0x30c8), c.gpr[3])?;
    Some(0x801b_1cd0)
}

pub(super) fn reloc_header(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r6_in = c.gpr[6];
    m.ram(r3.wrapping_add(4), 4)?;
    m.ram(r3.wrapping_add(8), 4)?;
    m.ram(0x8000_30cc, 4)?;
    m.ram(r3.wrapping_add(0x10), 4)?;
    m.ram(r3.wrapping_add(0x1c), 4)?;
    m.ram(r3.wrapping_add(0x24), 4)?;
    m.ram(r3.wrapping_add(0x28), 4)?;
    m.write_u32(r3.wrapping_add(8), r6_in).unwrap();
    m.write_u32(r3.wrapping_add(4), 0).unwrap();
    m.write_u32(0x8000_30cc, r3).unwrap();
    let ver = word(m, r3.wrapping_add(0x1c)).unwrap();
    let r6 = word(m, r3.wrapping_add(0x10)).unwrap().wrapping_add(r3);
    let r5 = word(m, r3.wrapping_add(0x24)).unwrap().wrapping_add(r3);
    let r0 = word(m, r3.wrapping_add(0x28)).unwrap().wrapping_add(r3);
    m.write_u32(r3.wrapping_add(0x10), r6).unwrap();
    m.write_u32(r3.wrapping_add(0x24), r5).unwrap();
    m.write_u32(r3.wrapping_add(0x28), r0).unwrap();
    c.gpr[6] = r6;
    c.gpr[5] = r5;
    c.gpr[0] = r0;
    branch(c, ver.cmp(&3), ver < 3, 0x801b_1d20, 68)
}

pub(super) fn reloc_v3_and_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x48);
    let r0 = word(m, addr)?.wrapping_add(c.gpr[3]);
    store(m, addr, r0)?;
    c.gpr[0] = r0;
    c.gpr[6] = 1;
    c.gpr[5] = 8;
    Some(0x801b_1d6c)
}

pub(super) fn section_check_offset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = word(m, c.gpr[3].wrapping_add(0x10))?;
    let r7 = base.wrapping_add(c.gpr[5]);
    let r0 = word(m, r7)?;
    c.gpr[7] = r7;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x801b_1d50, 20)
}

pub(super) fn section_add_base(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = c.gpr[0].wrapping_add(c.gpr[3]);
    store(m, c.gpr[7], r0)?;
    c.gpr[0] = r0;
    Some(0x801b_1d64)
}

pub(super) fn section_check_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, c.gpr[7].wrapping_add(4))?;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x801b_1d64, 12)
}

pub(super) fn section_next<const STORE_BSS: bool, const INC: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let r3 = c.gpr[3];
    if STORE_BSS {
        m.ram(r3.wrapping_add(0x33), 1)?;
        m.ram(c.gpr[7], 4)?;
    }
    m.ram(r3.wrapping_add(0xc), 4)?;
    if STORE_BSS {
        m.write_u8(r3.wrapping_add(0x33), c.gpr[6] as u8).unwrap();
        m.write_u32(c.gpr[7], c.gpr[4]).unwrap();
    }
    if INC {
        c.gpr[5] = c.gpr[5].wrapping_add(8);
        c.gpr[6] = c.gpr[6].wrapping_add(1);
    }
    let r0 = word(m, r3.wrapping_add(0xc)).unwrap();
    c.gpr[0] = r0;
    let next = if STORE_BSS {
        28
    } else if INC {
        20
    } else {
        12
    };
    branch(c, c.gpr[6].cmp(&r0), c.gpr[6] < r0, 0x801b_1d30, next)
}

pub(super) fn imp_loop_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = word(m, c.gpr[3].wrapping_add(0x28))?;
    Some(0x801b_1d90)
}

pub(super) fn imp_reloc<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let mut r5 = c.gpr[5];
    if STEP {
        m.ram(r5.wrapping_add(4), 4)?;
    }
    m.ram(r3.wrapping_add(0x28), 4)?;
    m.ram(r3.wrapping_add(0x2c), 4)?;
    if STEP {
        let v = word(m, r5.wrapping_add(4)).unwrap().wrapping_add(r3);
        m.write_u32(r5.wrapping_add(4), v).unwrap();
        r5 = r5.wrapping_add(8);
    }
    let r4 = word(m, r3.wrapping_add(0x28)).unwrap();
    let end = r4.wrapping_add(word(m, r3.wrapping_add(0x2c)).unwrap());
    c.gpr[5] = r5;
    c.gpr[4] = r4;
    c.gpr[0] = end;
    branch(
        c,
        r5.cmp(&end),
        r5 < end,
        0x801b_1d80,
        if STEP { 36 } else { 20 },
    )
}

pub(super) fn check_prolog(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = byte(m, c.gpr[3].wrapping_add(0x30))?;
    c.gpr[0] = r0;
    branch(c, (r0 as i32).cmp(&0), r0 == 0, 0x801b_1dcc, 12)
}

pub(super) fn reloc_entry_next<const OFF: u32, const NEXT_BYTE: u32, const TARGET: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = word(m, r3.wrapping_add(0x10))?;
    let idx = (c.gpr[0] & 0xff) << 3;
    let r5 = word(m, r3.wrapping_add(OFF))?;
    let sec = word(m, r4.wrapping_add(idx))? & !1;
    let val = r5.wrapping_add(sec);
    m.ram(r3.wrapping_add(OFF), 4)?;
    m.ram(r3.wrapping_add(NEXT_BYTE), 1)?;
    m.write_u32(r3.wrapping_add(OFF), val).unwrap();
    let next = byte(m, r3.wrapping_add(NEXT_BYTE)).unwrap();
    c.gpr[4] = r4;
    c.gpr[5] = r5;
    c.gpr[0] = next;
    branch(c, (next as i32).cmp(&0), next == 0, TARGET, 40)
}

pub(super) fn reloc_unresolved(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = c.gpr[3];
    let r4 = word(m, r3.wrapping_add(0x10))?;
    let idx = (c.gpr[0] & 0xff) << 3;
    let r5 = word(m, r3.wrapping_add(0x3c))?;
    let sec = word(m, r4.wrapping_add(idx))? & !1;
    let val = r5.wrapping_add(sec);
    m.ram(r3.wrapping_add(0x3c), 4)?;
    m.ram(0x8000_30d0, 4)?;
    m.write_u32(r3.wrapping_add(0x3c), val).unwrap();
    let strtab = word(m, 0x8000_30d0).unwrap();
    c.gpr[5] = r5;
    c.gpr[0] = val;
    c.gpr[4] = strtab;
    branch(c, (strtab as i32).cmp(&0), strtab == 0, 0x801b_1e38, 44)
}

pub(super) fn reloc_name_and_self(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[3].wrapping_add(0x14);
    let r0 = word(m, addr)?.wrapping_add(c.gpr[4]);
    store(m, addr, r0)?;
    c.gpr[0] = r0;
    c.gpr[4] = c.gpr[29];
    c.gpr[3] = 0;
    call(c, 0x801b_1960, c.pc + 24)
}

pub(super) fn load_head_iter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let head = word(m, 0x8000_30c8)?;
    c.gpr[3] = 0x8000_0000;
    c.gpr[28] = head;
    Some(0x801b_1e74)
}

pub(super) fn reloc_other(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    c.gpr[4] = c.gpr[28];
    call(c, 0x801b_1960, c.pc + 12)
}

pub(super) fn check_self_iter(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let (a, b) = (c.gpr[28], c.gpr[29]);
    branch(c, a.cmp(&b), a == b, 0x801b_1e70, 8)
}

pub(super) fn reloc_iter<const STEP: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r28 = if STEP {
        word(m, c.gpr[28].wrapping_add(4))?
    } else {
        c.gpr[28]
    };
    c.gpr[28] = r28;
    branch(
        c,
        (r28 as i32).cmp(&0),
        r28 != 0,
        0x801b_1e50,
        if STEP { 12 } else { 8 },
    )
}

pub(super) fn imp_trim_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r29 = c.gpr[29];
    let r4 = word(m, r29.wrapping_add(0x28))?;
    let size = word(m, r29.wrapping_add(0x2c))?;
    let r3 = r4.wrapping_add(size);
    let r0 = r3.wrapping_add(7).wrapping_sub(r4) >> 3;
    c.gpr[4] = r4;
    c.gpr[5] = r4;
    c.gpr[3] = r3;
    c.gpr[0] = r0;
    c.ctr = r0;
    branch(c, r4.cmp(&r3), r4 >= r3, 0x801b_1edc, 40)
}

pub(super) fn imp_scan_id<const NEXT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r3 = word(m, c.gpr[5])?;
    c.gpr[3] = r3;
    branch(c, (r3 as i32).cmp(&0), r3 == 0, 0x801b_1ec8, NEXT)
}

pub(super) fn imp_match_id(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, c.gpr[29])?;
    c.gpr[0] = r0;
    let r3 = c.gpr[3];
    branch(c, r3.cmp(&r0), r3 != r0, 0x801b_1ed4, 12)
}

pub(super) fn imp_store_size(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = c.gpr[5].wrapping_sub(c.gpr[4]);
    store(m, c.gpr[29].wrapping_add(0x2c), r0)?;
    c.gpr[0] = r0;
    Some(0x801b_1edc)
}

pub(super) fn imp_scan_next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = c.gpr[5].wrapping_add(8);
    c.ctr = c.ctr.wrapping_sub(1);
    Some(if c.ctr != 0 { 0x801b_1eb0 } else { c.pc + 8 })
}

pub(super) fn zero_bss(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[5] = word(m, c.gpr[29].wrapping_add(0x20))?;
    c.gpr[3] = c.gpr[30];
    c.gpr[4] = 0;
    call(c, 0x8000_46b4, c.pc + 16)
}

pub(super) fn os_link_check_ver(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r0 = word(m, c.gpr[3].wrapping_add(0x1c))?;
    c.gpr[0] = r0;
    branch(c, r0.cmp(&3), r0 != 3, 0x801b_1f44, 12)
}

pub(super) fn os_link_tail(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[5] = 1;
    Some(0x801b_1c30)
}

pub(super) fn module_init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(0x8000_30c8, 12)?;
    m.write_u32(0x8000_30cc, 0).unwrap();
    m.write_u32(0x8000_30c8, 0).unwrap();
    m.write_u32(0x8000_30d0, 0).unwrap();
    c.gpr[3] = 0x8000_0000;
    c.gpr[0] = 0;
    Some(c.lr & !3)
}
