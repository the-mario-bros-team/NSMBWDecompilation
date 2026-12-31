//! Paired texture stage routing, enable bits and deferred state updates.
use super::*;

struct Route {
    map: u32,
    reject: u32,
    pair: u32,
}
impl Route {
    fn new(stage: u32, texture: u32) -> Self {
        let map = texture & !0x100;
        let reject = if map >= 8 { u32::MAX } else { 0 };
        let pair = (stage.wrapping_add(stage >> 31) << 1) & !3;
        Self { map, reject, pair }
    }
}
pub(super) fn start(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let route = Route::new(c.gpr[3], c.gpr[5]);
    store(
        m,
        gx.wrapping_add(0x5a4).wrapping_add(c.gpr[3] << 2),
        c.gpr[5],
    )?;
    c.gpr[0] = route.reject;
    c.gpr[7] = gx.wrapping_add(route.pair);
    c.gpr[8] = route.pair;
    c.gpr[9] = route.map & !route.reject;
    c.gpr[10] = gx;
    c.gpr[11] = route.map;
    c.xer = (c.xer & !XER_CA) | if route.reject == 0 { XER_CA } else { 0 };
    let coord = c.gpr[4] as i32;
    branch(c, coord.cmp(&8), coord < 8, 0x801c_87ec, 64)
}
fn set_enabled(c: &mut Cpu, m: &mut Mem, enabled: bool) -> Option<()> {
    let addr = c.gpr[10].wrapping_add(0x5e8);
    let old = word(m, addr)?;
    let bit = 1u32.checked_shl(c.gpr[3] & 63).unwrap_or(0);
    let value = if enabled { old | bit } else { old & !bit };
    m.write_u32(addr, value).unwrap();
    c.gpr[8] = old;
    c.gpr[0] = value;
    Some(())
}
pub(super) fn disable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    set_enabled(c, m, false)?;
    c.gpr[4] = 0;
    Some(0x801c_8800)
}
pub(super) fn enable(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    set_enabled(c, m, true)?;
    parity(c, m)
}
pub(super) fn parity(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let odd = c.gpr[3] & 1;
    c.gpr[0] = odd;
    compare(c, odd.cmp(&0));
    Some(if odd == 0 { 0x801c_8864 } else { 0x801c_8808 })
}
pub(super) fn input<const SHIFT: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[7].wrapping_add(0x150);
    let route = (c.gpr[9] & 7) | ((c.gpr[4] & 7) << 3);
    let value = replace(word(m, addr)?, 63 << SHIFT, route << SHIFT);
    m.write_u32(addr, value).unwrap();
    c.gpr[8] = value;
    let channel = c.gpr[6] as i32;
    branch(c, channel.cmp(&255), channel != 255, c.pc + 32, 24)
}
pub(super) fn no_channel(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 7;
    Some(c.pc + 24)
}
pub(super) fn channel<const SHIFT: u32, const LOOKUP: bool>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let id = if LOOKUP {
        word(m, 0x8034_1450u32.wrapping_add(c.gpr[6] << 2))?
    } else {
        c.gpr[0]
    };
    let value = replace(c.gpr[8], 7 << SHIFT, id << SHIFT);
    store(m, c.gpr[7].wrapping_add(0x150), value)?;
    c.gpr[8] = value;
    c.gpr[3] = 0;
    c.gpr[0] = id;
    let tex = c.gpr[5] as i32;
    branch(
        c,
        tex.cmp(&255),
        tex == 255,
        if SHIFT == 19 {
            0x801c_8858
        } else {
            0x801c_88b4
        },
        if LOOKUP { 36 } else { 20 },
    )
}
pub(super) fn disabled(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[5] & 256;
    c.gpr[0] = flag;
    branch(c, flag.cmp(&0), flag != 0, c.pc + 12, 8)
}
pub(super) fn odd<const ON: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bit = if ON { 1 } else { c.gpr[3] };
    let value = replace(c.gpr[8], 1 << 18, bit << 18);
    store(m, c.gpr[7].wrapping_add(0x150), value)?;
    c.gpr[8] = value;
    c.gpr[3] = bit;
    Some(0x801c_88bc)
}
// Three entry points share the tail. The first two write the enable bit
// before loading the state pointer, even when the addresses alias.
pub(super) fn publish<const ENTRY: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[7].wrapping_add(0x150);
    let bit = if ENTRY == 2 { 1 } else { c.gpr[3] };
    let value = if ENTRY == 0 {
        word(m, addr)?
    } else {
        replace(c.gpr[8], 64, bit << 6)
    };
    let gx = if ENTRY == 0 {
        state(c, m)?
    } else {
        after_store(m, slot(c), addr, value)?
    };
    let marker = Marker::checked(m, gx)?;
    let dirty = gx.wrapping_add(DIRTY);
    m.ram(dirty, 4)?;
    if ENTRY != 0 {
        m.write_u32(addr, value).unwrap();
        c.gpr[8] = value;
    }
    bp(m, value);
    marker.clear(m);
    let flags = word(m, dirty).unwrap() | 1;
    m.write_u32(dirty, flags).unwrap();
    c.gpr[0] = flags;
    c.gpr[3] = value;
    c.gpr[4] = DEVICE;
    c.gpr[5] = gx;
    Some(c.lr & !3)
}
pub(super) fn count(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let gx = state(c, m)?;
    let addr = gx.wrapping_add(0x254);
    let dirty = gx.wrapping_add(DIRTY);
    let value = replace(word(m, addr)?, 0x3c00, c.gpr[3].wrapping_sub(1) << 10);
    let flags = word(m, dirty)? | 4;
    m.write_u32(addr, value).unwrap();
    m.write_u32(dirty, flags).unwrap();
    c.gpr[0] = flags;
    c.gpr[3] = value;
    c.gpr[4] = gx;
    Some(c.lr & !3)
}
