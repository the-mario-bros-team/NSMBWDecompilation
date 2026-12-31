//! Import the persistent device tables and step the initialization alarm.
use super::*;

const PRIMARY: u32 = 0x8b8;
const SECONDARY: u32 = 0x1f60;

pub(super) fn begin(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[25] = STATE;
    c.gpr[24] = STRINGS;
    zero(c, STATE + PRIMARY, 0x461, 32)
}
pub(super) fn table<const OFFSET: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[25].wrapping_add(OFFSET);
    call(c, TARGET, c.pc + 8)
}

struct DeviceTable {
    base: u32,
    count: u32,
}
impl DeviceTable {
    fn read(m: &Mem, base: u32) -> Option<Self> {
        Some(Self {
            base,
            count: byte(m, base)?,
        })
    }
    fn field(&self, offset: u32) -> u32 {
        self.base.wrapping_add(offset)
    }
}

pub(super) fn load(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[25];
    let table = DeviceTable::read(m, base.wrapping_add(PRIMARY))?;
    put(m, base.wrapping_add(0x6e9), 0)?;
    c.gpr[28] = table.base;
    c.gpr[27] = base;
    c.gpr[18] = table.field(1);
    c.gpr[26] = 0;
    c.gpr[19] = table.field(1);
    c.gpr[16] = table.count;
    c.gpr[20] = table.field(7);
    c.gpr[17] = 0;
    c.gpr[15] = 0;
    c.gpr[29] = 1;
    c.gpr[30] = 2;
    c.gpr[31] = 0x10000;
    c.gpr[14] = 3;
    branch(c, table.count.cmp(&0), table.count == 0, 0x801f_21d8, 64)
}
pub(super) fn remaining(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let n = c.gpr[16] as i32;
    branch(c, n.cmp(&0), n == 0, 0x801f_21d8, 8)
}
pub(super) fn name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = c.gpr[24].wrapping_add(0x268);
    c.gpr[5] = 16;
    call(c, 0x802d_f098, c.pc + 16)
}
pub(super) fn address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[19];
    c.gpr[4] = c.gpr[1].wrapping_add(8);
    c.gpr[5] = 6;
    call(c, 0x802d_f098, c.pc + 16)
}
pub(super) fn mode(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = byte(m, c.gpr[27].wrapping_add(0x6e9))?;
    c.gpr[0] = mode;
    c.gpr[22] = c.gpr[3];
    branch(c, mode.cmp(&0), mode != 0, 0x801f_2134, 16)
}
pub(super) fn first(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, c.gpr[27].wrapping_add(MAIN + 89))?;
    c.gpr[0] = used;
    c.gpr[3] = c.gpr[27];
    c.gpr[21] = 0;
    c.gpr[23] = 0;
    c.ctr = 10;
    branch(c, used.cmp(&0), used != 0, 0x801f_2124, 36)
}
pub(super) fn probe(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let used = byte(m, c.gpr[3].wrapping_add(MAIN + 89))?;
    c.gpr[0] = used;
    branch(c, used.cmp(&0), used != 0, 0x801f_2124, 12)
}
pub(super) fn index(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[23];
    trace(c, c.gpr[24].wrapping_add(0x2cc), 12)
}
pub(super) fn select_slot(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = c.gpr[23].wrapping_mul(STRIDE);
    c.gpr[3] = c.gpr[27].wrapping_add(c.gpr[0]);
    c.gpr[21] = c.gpr[3].wrapping_add(MAIN);
    Some(0x801f_213c)
}
pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[3].wrapping_add(STRIDE);
    c.gpr[23] = c.gpr[23].wrapping_add(1);
    repeat(c, 0x801f_20f8, 12)
}
pub(super) fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[22];
    call(c, RESTORE, c.pc + 8)
}
pub(super) fn missing(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let ptr = c.gpr[21] as i32;
    branch(c, ptr.cmp(&0), ptr == 0, 0x801f_21c4, 8)
}
pub(super) fn copy_address(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[19];
    c.gpr[3] = c.gpr[21].wrapping_add(64);
    c.gpr[5] = 6;
    call(c, 0x8000_4364, c.pc + 16)
}
pub(super) fn copy_name(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[21];
    c.gpr[4] = c.gpr[20];
    c.gpr[5] = 64;
    call(c, 0x8000_4364, c.pc + 16)
}

struct DeviceInfo {
    address: [u8; 6],
    occupied: u8,
    flags: u8,
    status: u8,
    kind: u8,
    attribute: u32,
}
impl DeviceInfo {
    fn capture(c: &Cpu, m: &Mem) -> Option<Self> {
        let base = c.gpr[21];
        m.ram(base.wrapping_add(87), 9)?;
        Some(Self {
            address: m.ram(base.wrapping_add(64), 6)?.try_into().ok()?,
            occupied: c.gpr[29] as u8,
            flags: c.gpr[26] as u8,
            status: c.gpr[30] as u8,
            kind: c.gpr[14] as u8,
            attribute: c.gpr[31].wrapping_sub(0x7f8c),
        })
    }
    fn publish(&self, m: &mut Mem, base: u32) {
        let a = base.wrapping_add(87);
        m.write_u8(a + 2, self.occupied).unwrap();
        m.write_u8(a + 4, self.flags).unwrap();
        m.write_u8(a + 5, self.status).unwrap();
        m.write_u8(a, self.status).unwrap();
        m.write_u16(a + 7, self.attribute as u16).unwrap();
        m.write_u8(a + 1, self.kind).unwrap();
    }
}
pub(super) fn publish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let info = DeviceInfo::capture(c, m)?;
    info.publish(m, c.gpr[21]);
    c.gpr[0] = info.attribute;
    for (reg, b) in c.gpr[4..10].iter_mut().zip(info.address) {
        *reg = b.into();
    }
    trace(c, c.gpr[24].wrapping_add(0x378), 60)
}
pub(super) fn report(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[4] = c.gpr[21];
    trace(c, c.gpr[24].wrapping_add(0x5f0), 12)
}
pub(super) fn next(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[15] = c.gpr[15].wrapping_add(1);
    c.gpr[16] = c.gpr[16].wrapping_sub(1);
    c.gpr[17] = c.gpr[17].wrapping_add(1);
    c.gpr[19] = c.gpr[19].wrapping_add(70);
    c.gpr[20] = c.gpr[20].wrapping_add(70);
    let index = c.gpr[17] as i32;
    branch(c, index.cmp(&10), index < 10, 0x801f_200c, 28)
}
pub(super) fn fallback(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[13].wrapping_sub(0x4b38))? as i32;
    c.gpr[0] = mode as u32;
    branch(c, mode.cmp(&0), mode == 0, 0x801f_2378, 12)
}
pub(super) fn secondary(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[25];
    let table = DeviceTable::read(m, base.wrapping_add(SECONDARY))?;
    m.ram(base.wrapping_add(0x6e9), 1)?;
    put(m, base.wrapping_add(PRIMARY), c.gpr[15])?;
    put(m, base.wrapping_add(0x6e9), 1).unwrap();
    c.gpr[16] = base;
    c.gpr[3] = table.base;
    c.gpr[17] = 1;
    c.gpr[28] = table.count;
    c.gpr[22] = table.field(0x1af);
    c.gpr[23] = table.field(0x1b5);
    c.gpr[26] = table.field(0x1f5);
    c.gpr[27] = 5;
    c.gpr[15] = 3;
    c.gpr[14] = 2;
    c.gpr[30] = 0x10000;
    c.gpr[29] = 10;
    branch(c, table.count.cmp(&0), table.count == 0, 0x801f_254c, 64)
}
pub(super) fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = c.gpr[25];
    m.ram(base.wrapping_add(16), 1)?;
    put(m, base.wrapping_add(0x6e9), 0)?;
    put(m, base.wrapping_add(16), 4).unwrap();
    c.gpr[0] = 4;
    zero(c, base.wrapping_add(SECONDARY), 0x205, 36)
}
pub(super) fn save(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801f_1f20;
    call(c, 0x801d_cc70, c.pc + 12)
}
pub(super) fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(96);
    c.gpr[3] = 5;
    call(c, 0x802d_cd8c, c.pc + 12)
}
pub(super) fn init(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    m.ram(STATE + 16, 1)?;
    push::<16, 30>(c, m)?;
    c.gpr[31] = STATE;
    let mode = byte(m, STATE + 16).unwrap();
    c.gpr[0] = mode;
    branch(c, mode.cmp(&1), mode == 1, 0x801f_2bc4, 40)
}
pub(super) fn time(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[30] = 1;
    call(c, 0x801b_5fb0, c.pc + 8)
}
pub(super) fn timeout(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ticks = ticks_per_ms(m)?;
    let start = word(m, c.gpr[13].wrapping_sub(0x5004))?;
    let elapsed = c.gpr[4].wrapping_sub(start);
    let millis = elapsed.checked_div(ticks).unwrap_or(0);
    let left = 500u32.wrapping_sub(millis);
    c.gpr[5] = start;
    c.gpr[3] = elapsed;
    c.gpr[0] = left;
    carry(c, millis <= 500);
    branch(c, (left as i32).cmp(&0), left as i32 >= 0, 0x801f_2c3c, 52)
}
pub(super) fn waiting(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let state = c.gpr[3];
    branch(c, state.cmp(&1), state == 1, 0x801f_2c3c, 8)
}
pub(super) fn configured(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let mode = word(m, c.gpr[13].wrapping_sub(0x4b38))? as i32;
    c.gpr[0] = mode as u32;
    c.gpr[30] = 3;
    branch(c, mode.cmp(&0), mode == 0, 0x801f_2c3c, 16)
}
pub(super) fn update(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(16), c.gpr[30])?;
    Some(0x801f_2c7c)
}
pub(super) fn stop(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[31].wrapping_add(0x710);
    call(c, 0x801a_b640, c.pc + 8)
}
pub(super) fn install(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(0x708), 1)?;
    c.gpr[0] = 1;
    c.gpr[3] = 0x801f_5260;
    call(c, 0x801f_ce70, c.pc + 20)
}
pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    put(m, c.gpr[31].wrapping_add(16), 6)?;
    c.gpr[0] = 6;
    Some(0x801f_2c7c)
}
pub(super) fn alarm(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[8] = 0x803a_5080;
    c.gpr[7] = 0x801f_2b80;
    c.gpr[5] = 0;
    c.gpr[6] = 0;
    Some(0x801a_cf50)
}
