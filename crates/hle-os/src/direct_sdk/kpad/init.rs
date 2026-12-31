//! KPAD initialization. Keep the floating-point calls and per-channel
//! callback boundaries separate, including reloading the external bank.
use super::{
    available, byte, call, compare, fp, put, save, single, word, Cpu, Mem, CHANNELS, INLINE,
    SAVE_OFFSET, SLOT, STRIDE,
};
use guest_cpu::{fp::round_single as round, XER_CA};

pub(super) fn frame(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let top = c.gpr[1];
    let sp = top.wrapping_sub(0xb0);
    available(c)?;
    if c.gqr(0) & 7 >= 4 {
        return None;
    }
    m.ram(sp, 0xb8)?;
    m.write_u32(sp, top).unwrap();
    m.write_u32(top + 4, c.lr).unwrap();
    let start = sp + SAVE_OFFSET;
    save(c, m, start, 5).unwrap();
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    c.gpr[11] = start;
    call(c, 0x802d_cd40, c.pc + 60)
}

pub(super) fn ready(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = byte(m, c.gpr[13].wrapping_sub(0x4b84))?;
    c.gpr[0] = flag;
    c.gpr[20] = CHANNELS;
    c.gpr[15] = c.gpr[3];
    c.gpr[16] = c.gpr[4];
    compare(c, flag.cmp(&0));
    Some(if flag != 0 { 0x801e_def4 } else { c.pc + 28 })
}

pub(super) fn clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = 0;
    c.gpr[5] = STRIDE * 4;
    call(c, 0x8000_46b4, c.pc + 16)
}

// Keep the first NaN payload if the host would exchange operands.
fn mul(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a * fp::force25(b) })
}
fn add(a: f64, b: f64) -> f64 {
    round(if a.is_nan() { a } else { a + b })
}

pub(super) fn period(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let tmp = c.gpr[1].wrapping_add(8);
    let constants = c.gpr[2].wrapping_sub(0x4d38);
    let dst = c.gpr[13].wrapping_sub(0x5e30);
    m.ram(tmp, 8)?;
    m.ram(constants, 0x50)?;
    m.ram(dst, 4)?;
    let double = |m: &Mem, a| f64::from_be_bytes(m.ram(a, 8).unwrap().try_into().unwrap());
    m.write_u32(tmp + 4, c.gpr[3] & 255).unwrap();
    let bias = double(m, constants + 0x48);
    m.write_u32(tmp, 0x4330_0000).unwrap();
    let one = single(m, constants + 12).unwrap();
    let value = double(m, tmp);
    let filter = double(m, constants + 0x38);
    let zero = single(m, constants).unwrap();
    let ticks = add(one, round(value - bias));
    put(m, dst, ticks);
    c.fpr[0] = [ticks; 2];
    c.fpr[1][0] = bias;
    c.fpr[29] = [one; 2];
    c.fpr[30][0] = filter;
    c.fpr[31] = [zero; 2];
    c.gpr[0] = 0x4330_0000;
    c.gpr[14] = 0x801f_0000;
    c.gpr[17] = 0;
    c.gpr[18] = c.gpr[16] >> 2;
    c.gpr[19] = c.gpr[20];
    c.gpr[21] = 0x801f_0000;
    c.gpr[22] = 0;
    c.gpr[23] = c.gpr[20].wrapping_add(0x1610);
    c.gpr[24] = c.gpr[20].wrapping_add(0x1630);
    c.gpr[25..].copy_from_slice(&[1, 0, 0, 40000, 0, u32::MAX, 0]);
    connect(c, m)
}

pub(super) fn connect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[17];
    c.gpr[4] = c.gpr[21].wrapping_sub(0x20c0);
    call(c, 0x801e_1060, 0x801e_dbdc)
}

pub(super) fn sample(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    super::super::store(m, c.gpr[19].wrapping_add(0x550), c.gpr[3])?;
    c.gpr[3] = c.gpr[17];
    c.gpr[4] = c.gpr[14].wrapping_sub(0x1dd0);
    call(c, 0x801e_0fd0, c.pc + 16)
}

pub(super) fn filters(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let callback = c.gpr[19].wrapping_add(0x54c);
    let flags = c.gpr[13].wrapping_sub(0x4b70);
    let first = c.gpr[20].wrapping_add(0x1610);
    let second = c.gpr[20].wrapping_add(0x1630);
    let tails = [c.gpr[23].wrapping_add(8), c.gpr[24].wrapping_add(8)];
    m.ram(callback, 12)?;
    m.ram(flags, 7)?;
    for addr in [first, second] {
        m.ram(addr, 8)?;
    }
    for addr in tails {
        m.ram(addr, 24)?;
    }
    let empty = c.gpr[22];
    m.write_u32(callback, c.gpr[3]).unwrap();
    m.write_u8(callback + 11, empty as u8).unwrap();
    for i in [6, 5, 4, 2] {
        m.write_u8(flags + i, empty as u8).unwrap();
    }
    m.write_u16(flags, empty as u16).unwrap();
    m.write_u8(flags + 3, empty as u8).unwrap();
    let value = c.fpr[30][0].to_bits();
    for a in [first, second] {
        m.write_u64(a, value).unwrap();
    }
    for i in [0, 8, 16] {
        for a in tails {
            m.write_u64(a + i, value).unwrap();
        }
    }
    m.write_u8(callback + 10, c.gpr[25] as u8).unwrap();
    c.gpr[3] = c.gpr[17];
    call(c, 0x801e_3920, c.pc + 76)
}

pub(super) fn geometry(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let channel = c.gpr[19];
    let base = c.gpr[2].wrapping_sub(0x4d2c);
    let params = c.gpr[13].wrapping_sub(0x5e5c);
    let offsets = c.gpr[13].wrapping_sub(0x4b98);
    m.ram(channel, 0x55a)?;
    m.ram(base, 12)?;
    m.ram(params, 20)?;
    m.ram(offsets, 8)?;
    m.write_u8(channel + 0x559, c.gpr[3] as u8).unwrap();
    let one = single(m, base).unwrap();
    m.write_u8(channel + 92, 0xfd).unwrap();
    let diagonal = single(m, base + 8).unwrap();
    m.write_u8(channel + 95, c.gpr[26] as u8).unwrap();
    let gain = single(m, params).unwrap();
    put(m, channel + 0xd0, gain);
    for (i, src) in [
        params + 4,
        params + 8,
        params + 12,
        params + 16,
        offsets,
        offsets + 4,
    ]
    .into_iter()
    .enumerate()
    {
        let bits = word(m, src).unwrap();
        m.write_u32(channel + 0xd4 + 4 * i as u32, bits).unwrap();
        c.gpr[0] = bits;
    }
    let square = mul(diagonal, diagonal);
    c.fpr[27] = [one; 2];
    c.fpr[28] = [diagonal; 2];
    c.fpr[0] = [square; 2];
    c.fpr[1] = [add(mul(one, one), square); 2];
    c.fpr[2] = [gain; 2];
    call(c, 0x802e_8868, c.pc + 96)
}

fn less(c: &mut Cpu, x: f64, y: f64) -> bool {
    let code = fp::compare(x, y);
    c.cr = (c.cr & 0x0fff_ffff) | (code << 28);
    c.fpscr = (c.fpscr & !0xf000) | (code << 12);
    code == 8
}

pub(super) fn horizontal(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let x = single(m, c.gpr[19].wrapping_add(0xe4))?;
    c.fpr[0] = [x; 2];
    c.fpr[1] = [round(c.fpr[1][0]); 2];
    Some(if less(c, x, c.fpr[31][0]) {
        c.pc + 16
    } else {
        0x801e_dcb0
    })
}

pub(super) fn vertical(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let y = single(m, c.gpr[19].wrapping_add(0xe8))?;
    c.fpr[27] = [round(c.fpr[27][0] - c.fpr[0][0]); 2];
    c.fpr[0] = [y; 2];
    Some(if less(c, y, c.fpr[31][0]) {
        c.pc + 16
    } else {
        0x801e_dcc8
    })
}

pub(super) fn minimum(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    available(c)?;
    let y = round(c.fpr[28][0] - c.fpr[0][0]);
    c.fpr[28] = [y; 2];
    Some(if less(c, c.fpr[27][0], y) {
        c.pc + 12
    } else {
        0x801e_dcd8
    })
}

pub(super) fn defaults(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let base = c.gpr[19];
    m.ram(base, 0x575)?;
    c.fpr[27][0] = c.fpr[28][0];
    let ratio = round(c.fpr[1][0] / c.fpr[27][0]);
    c.fpr[0] = [ratio; 2];
    put(m, base + 0xec, ratio);
    for i in [0xc8, 0xc0, 0xb8, 0xb0] {
        put(m, base + i, c.fpr[31][0]);
    }
    for i in [0xcc, 0xc4, 0xbc, 0xb4] {
        put(m, base + i, c.fpr[29][0]);
    }
    let zero = c.gpr[27];
    let unit = c.gpr[28] as u16;
    for i in [0x56c, 0x568, 0x564, 0x560] {
        m.write_u32(base + i, zero).unwrap();
    }
    for (i, v) in [
        (4, unit),
        (6, zero as u16),
        (0, zero as u16),
        (2, unit),
        (8, zero as u16),
        (10, unit),
    ] {
        m.write_u16(base + 0x500 + i, v).unwrap();
    }
    m.write_u8(base + 0x55f, zero as u8).unwrap();
    for i in [0x55c, 0x55d, 0x574] {
        m.write_u8(base + i, c.gpr[25] as u8).unwrap();
    }
    m.write_u8(base + 0x55e, zero as u8).unwrap();
    compare(c, (c.gpr[16] as i32).cmp(&0));
    Some(if c.gpr[16] == 0 {
        0x801e_dd64
    } else {
        c.pc + 112
    })
}

pub(super) fn bank(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[15] as i32).cmp(&0));
    Some(if c.gpr[15] == 0 {
        0x801e_dd64
    } else {
        c.pc + 8
    })
}

struct StatusBank {
    slots: u32,
    count: u32,
}

pub(super) fn allocate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[19].wrapping_add(0x4bc);
    m.ram(addr, 8)?;
    let bank = StatusBank {
        slots: c.gpr[15].wrapping_add(c.gpr[18].wrapping_mul(c.gpr[31])),
        count: c.gpr[18],
    };
    m.write_u32(addr + 4, bank.count).unwrap();
    m.write_u32(addr, bank.slots).unwrap();
    c.gpr[0] = bank.slots;
    Some(0x801e_dd6c)
}

pub(super) fn slots(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let start = c.gpr[19].wrapping_add(0x165);
    m.ram(start, (SLOT * (INLINE - 1) + 1) as usize)?;
    for i in 0..INLINE {
        m.write_u8(start + i * SLOT, c.gpr[30] as u8).unwrap();
    }
    c.gpr[4] = 0;
    c.gpr[5] = 0;
    Some(0x801e_ddcc)
}

pub(super) fn invalidate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let bank = c.gpr[19].wrapping_add(0x4bc);
    m.ram(bank, 8)?;
    let slot = word(m, bank).unwrap().wrapping_add(c.gpr[4]);
    let flag = slot.wrapping_add(41);
    m.ram(flag, 1)?;
    m.write_u8(flag, c.gpr[30] as u8).unwrap();
    c.gpr[3] = slot;
    c.gpr[4] = c.gpr[4].wrapping_add(SLOT);
    c.gpr[5] = c.gpr[5].wrapping_add(1);
    check_count(c, word(m, bank + 4).unwrap())
}

pub(super) fn capacity(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let count = word(m, c.gpr[19].wrapping_add(0x4c0))?;
    check_count(c, count)
}

fn check_count(c: &mut Cpu, count: u32) -> Option<u32> {
    c.gpr[0] = count;
    compare(c, c.gpr[5].cmp(&count));
    Some(if c.gpr[5] < count {
        0x801e_ddb8
    } else {
        0x801e_ddd8
    })
}

pub(super) fn advance(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[17] = c.gpr[17].wrapping_add(1);
    c.gpr[31] = c.gpr[31].wrapping_add(SLOT);
    c.gpr[19] = c.gpr[19].wrapping_add(STRIDE);
    let next = c.gpr[17] as i32;
    compare(c, next.cmp(&4));
    Some(if next < 4 { 0x801e_dbd0 } else { c.pc + 20 })
}

pub(super) fn enable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 1;
    call(c, 0x801e_5450, c.pc + 8)
}

pub(super) fn lock(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    c.fpr[28] = [single(m, c.gpr[13].wrapping_sub(0x5e48))?; 2];
    call(c, 0x801b_1140, c.pc + 8)
}

pub(super) fn rate(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let factor = single(m, c.gpr[2].wrapping_sub(0x4ce8))?;
    let dst = c.gpr[13].wrapping_sub(0x5e48);
    let pair = c.gpr[13].wrapping_sub(0x4b68);
    m.ram(dst, 4)?;
    m.ram(pair, 8)?;
    let rate = round(c.fpr[28][0] / factor);
    put(m, dst, c.fpr[28][0]);
    put(m, pair + 4, rate);
    put(m, pair, rate);
    c.fpr[0] = [rate; 2];
    call(c, 0x801b_1180, c.pc + 24)
}

pub(super) fn start(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[20];
    c.gpr[15] = 3;
    c.gpr[16] = c.gpr[20].wrapping_add(STRIDE * 3);
    c.gpr[14] = 1;
    call(c, 0x801d_fb30, c.pc + 20)
}

pub(super) fn mode(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    compare(c, (c.gpr[3] as i32).cmp(&3));
    Some(if c.gpr[3] != 3 { 0x801e_de3c } else { c.pc + 8 })
}

pub(super) fn mark(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = c.gpr[16].wrapping_add(0x554);
    m.ram(flag, 1)?;
    m.write_u8(flag, c.gpr[14] as u8).unwrap();
    let (next, carry) = c.gpr[15].overflowing_add(u32::MAX);
    c.xer = (c.xer & !XER_CA) | if carry { XER_CA } else { 0 };
    c.gpr[15] = next;
    c.gpr[16] = c.gpr[16].wrapping_sub(STRIDE);
    compare(c, (next as i32).cmp(&0));
    Some(if next as i32 >= 0 {
        0x801e_de24
    } else {
        c.pc + 16
    })
}

const COS: u32 = 0x802e_7fbc;
const SIN: u32 = 0x802e_84c4;

struct Rotation {
    radians: f64,
    angle: f64,
}
impl Rotation {
    fn read(c: &Cpu, m: &Mem) -> Option<Self> {
        available(c)?;
        Some(Self {
            radians: single(m, c.gpr[2].wrapping_sub(0x4ce4))?,
            angle: single(m, c.gpr[13].wrapping_sub(0x5de4))?,
        })
    }
    fn apply(self, c: &mut Cpu) {
        c.fpr[1] = [mul(self.radians, self.angle); 2];
        c.fpr[0] = [self.angle; 2];
    }
}

pub(super) fn matrix(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r = Rotation::read(c, m)?;
    let zero = single(m, c.gpr[2].wrapping_sub(0x4d38))?;
    let one = single(m, c.gpr[2].wrapping_sub(0x4d2c))?;
    let dst = c.gpr[20].wrapping_add(0x15e0);
    m.ram(dst, 20)?;
    put(m, dst, one);
    for offset in [4, 8, 12, 16] {
        put(m, dst + offset, zero);
    }
    c.gpr[14] = dst;
    c.fpr[2] = [zero; 2];
    c.fpr[3] = [one; 2];
    r.apply(c);
    call(c, COS, c.pc + 48)
}

pub(super) fn cosine<const FIRST: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r = Rotation::read(c, m)?;
    let dst = c.gpr[14].wrapping_add(if FIRST { 20 } else { 36 });
    m.ram(dst, 4)?;
    put(m, dst, round(c.fpr[1][0]));
    c.fpr[2] = [r.radians; 2];
    r.apply(c);
    call(c, if FIRST { SIN } else { COS }, c.pc + 24)
}

pub(super) fn sine(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let r = Rotation::read(c, m)?;
    let zero = single(m, c.gpr[2].wrapping_sub(0x4d38))?;
    let dst = c.gpr[14].wrapping_add(24);
    m.ram(dst, 12)?;
    let neg = round(-c.fpr[1][0]);
    put(m, dst + 4, zero);
    put(m, dst, neg);
    put(m, dst + 8, zero);
    c.fpr[3] = [neg; 2];
    c.fpr[2] = [zero; 2];
    r.apply(c);
    call(c, SIN, c.pc + 40)
}

pub(super) fn register(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    available(c)?;
    let zero = single(m, c.gpr[2].wrapping_sub(0x4d38))?;
    let dst = c.gpr[14].wrapping_add(40);
    let callback = c.gpr[13].wrapping_sub(0x5e60);
    let flag = c.gpr[13].wrapping_sub(0x4b84);
    m.ram(dst, 8)?;
    m.ram(callback, 4)?;
    m.ram(flag, 1)?;
    let result = round(c.fpr[1][0]);
    put(m, dst + 4, zero);
    c.gpr[3] = word(m, callback).unwrap();
    put(m, dst, result);
    m.write_u8(flag, 1).unwrap();
    c.gpr[0] = 1;
    c.fpr[0] = [zero; 2];
    c.fpr[1] = [result; 2];
    call(c, 0x801a_b1c0, c.pc + 32)
}
