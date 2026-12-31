//! Checked E1 WPADControlSpeaker blocks. Keep each lock, copy and callback
//! boundary visible to the dispatcher, including both locks around a push.
use super::wpad::{call, TABLE};
use super::{compare, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

mod command;
pub(super) use command::Command;
use command::{completion, copy, prepare, simple, stage};
#[cfg(test)]
mod tests;

const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const COPY: u32 = 0x8000_4364;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801e_1e20, 5) => (0x647e_0069_7e05_3220, enter),
        (0x801e_1e34, 14) => (0x831f_5c28_9638_1b67, template),
        (0x801e_1e6c, 4) => (0xa545_cf24_e695_6d28, connection),
        (0x801e_1e7c, 2) => (0xcb82_5fd3_2da5_7f47, link),
        (0x801e_1e84, 2) => (0x61f8_6e89_1894_74e9, connected),
        (0x801e_1e94, 2) => (0x45f7_dde5_278e_9397, enabled),
        (0x801e_25b0, 2) => (0xa2ce_ceb6_7391_45da, mode::<1, 0x801e_25dc>),
        (0x801e_25b8, 2) => (0x72bd_35e1_6375_4636, mode::<5, 0x801e_25dc>),
        (0x801e_25c0, 2) => (0xf357_5b17_91a4_1b92, mode::<2, 0x801e_2fa0>),
        (0x801e_25c8, 2) => (0xbd75_7e5c_7d73_8e2b, mode::<3, 0x801e_30f4>),
        (0x801e_25d0, 2) => (0xf9b5_daed_c54e_3825, mode::<4, 0x801e_3248>),
        (0x801e_25e0, 2) => (0x0d49_ab40_a3f0_ca06, lock::<29>),
        (0x801e_25e8, 5) => (0x6532_7421_2065_4ba4, count::<30>),
        (0x801e_260c, 5) => (0x6829_0cb8_99dc_64de, reserve),
        (0x801e_2620, 31) => (0x80e4_5cf0_d85c_5670, simple::<0x398, 0x14, 4>),
        (0x801e_269c, 2) => (0x9a85_cb9d_ddd2_3436, lock::<30>),
        (0x801e_26a4, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_26c8, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_26e4, 8) => (0x273a_5363_aa2a_548b, transfer::<0>),
        (0x801e_2704, 8) => (0x6569_9e5b_dd0e_20fc, transfer::<0x3c8>),
        (0x801e_2724, 13) => (0xbee0_65ca_7993_9770, advance),
        (0x801e_2758, 31) => (0xaa58_3910_d2a6_b784, simple::<0x338, 0x19, 4>),
        (0x801e_27d4, 2) => (0x9a88_fb9d_ddd4_bb9d, lock::<30>),
        (0x801e_27dc, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2800, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_281c, 8) => (0x273d_8f63_aa2c_f056, transfer::<0>),
        (0x801e_283c, 8) => (0xf37a_a70b_7854_0bab, transfer::<0x368>),
        (0x801e_285c, 13) => (0xbed9_91ca_798d_c386, advance),
        (0x801e_2890, 16) => (0x32cf_ff92_e192_9d59, prepare::<0x308>),
        (0x801e_28d0, 4) => (0x4d0f_2d02_d96c_17ce, copy::<0x310, 0xd, 1>),
        (0x801e_28e0, 4) => (0xa98b_1780_c7a1_255c, copy::<0x311, 0xe, 1>),
        (0x801e_28f0, 25) => (0x4b44_a40f_ea54_0ef6, stage::<0x308, 0x2d8, 27>),
        (0x801e_2954, 2) => (0x9aab_779d_ddf2_74b7, lock::<30>),
        (0x801e_295c, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2980, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_299c, 8) => (0x2744_0b63_aa32_2eb8, transfer::<0>),
        (0x801e_29bc, 8) => (0x15f9_ea99_d915_6bc4, transfer::<0x2d8>),
        (0x801e_29dc, 13) => (0xbeb4_11ca_796d_cdc9, advance),
        (0x801e_2a10, 17) => (0xc6da_88e4_e263_db57, prepare::<0x2a8>),
        (0x801e_2a54, 4) => (0xe54d_b839_04e6_a81e, copy::<0x2b0, 0xb, 1>),
        (0x801e_2a64, 4) => (0x8b62_ffb1_0f1d_4be9, copy::<0x2b1, 0xc, 1>),
        (0x801e_2a74, 25) => (0x6fc4_437c_0e25_683b, stage::<0x2a8, 0x278, 27>),
        (0x801e_2ad8, 2) => (0x9aae_0f9d_ddf3_f9d6, lock::<30>),
        (0x801e_2ae0, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2b04, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_2b20, 8) => (0x272c_8763_aa1e_6f8b, transfer::<0>),
        (0x801e_2b40, 8) => (0x9014_d436_12d9_9b65, transfer::<0x278>),
        (0x801e_2b60, 13) => (0xbead_89ca_7968_7b03, advance),
        (0x801e_2b94, 17) => (0xa03f_6fe9_8831_c3d2, prepare::<0x218>),
        (0x801e_2bd8, 4) => (0x018f_7066_b84b_ca4b, copy::<0x220, 0xa, 1>),
        (0x801e_2be8, 4) => (0x7942_cc8c_80ca_3e70, copy::<0x221, 0x2c, 7>),
        (0x801e_2bf8, 25) => (0x67e8_6538_1702_c8c9, stage::<0x218, 0x248, 27>),
        (0x801e_2c5c, 2) => (0x9ab5_9f9d_ddfb_0d34, lock::<30>),
        (0x801e_2c64, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2c88, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_2ca4, 8) => (0x2734_0763_aa25_67b9, transfer::<0>),
        (0x801e_2cc4, 8) => (0x8b3d_11dc_46e7_5beb, transfer::<0x248>),
        (0x801e_2ce4, 13) => (0xbeb1_29ca_796b_c0ba, advance),
        (0x801e_2d18, 30) => (0xb43e_911d_f91a_fc43, simple::<0x1b8, 0x19, 0>),
        (0x801e_2d90, 2) => (0x9a9d_539d_dde5_fa2f, lock::<30>),
        (0x801e_2d98, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2dbc, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_2dd8, 8) => (0x2735_df63_aa25_a698, transfer::<0>),
        (0x801e_2df8, 8) => (0xcbec_6d04_8bde_6a73, transfer::<0x1e8>),
        (0x801e_2e18, 13) => (0xbec1_d5ca_7979_a531, advance),
        (0x801e_2e4c, 30) => (0xf2c4_8e04_ab66_82bc, completion),
        (0x801e_2ec4, 2) => (0x9aa0_039d_dde7_a816, lock::<30>),
        (0x801e_2ecc, 5) => (0x182a_dc38_c0de_2d93, count::<27>),
        (0x801e_2ef0, 4) => (0xc1d0_fae8_702a_9714, room::<27>),
        (0x801e_2f0c, 8) => (0x2755_bb63_aa41_ccfb, transfer::<0>),
        (0x801e_2f2c, 8) => (0x3d52_4c24_1513_1bda, transfer::<0x188>),
        (0x801e_2f4c, 13) => (0xbec5_5dca_797c_c220, advance),
        (0x801e_2f80, 2) => (0x7167_0442_6fe6_5771, unlock),
        (0x801e_2f88, 2) => (0x056a_4072_71db_17a9, success),
        (0x801e_3248, 15) => (0xdee4_1132_8b91_8214, prepare::<0x68>),
        (0x801e_3284, 4) => (0x8162_b3b4_5906_02ac, copy::<0x70, 8, 1>),
        (0x801e_3294, 4) => (0x4b2e_c6a8_d474_a7fc, copy::<0x71, 9, 1>),
        (0x801e_32a4, 25) => (0xc5dd_965f_01f5_ac03, stage::<0x68, 0x38, 29>),
        (0x801e_3308, 2) => (0x9a5c_4f9d_ddae_5c6e, lock::<30>),
        (0x801e_3310, 5) => (0xc382_6610_8832_1811, count::<29>),
        (0x801e_3334, 4) => (0x72cb_39de_d012_fe98, room::<29>),
        (0x801e_3354, 8) => (0x2747_6363_aa34_fa17, transfer::<0>),
        (0x801e_3374, 8) => (0x9d6d_3707_d6b4_f510, transfer::<0x38>),
        (0x801e_3394, 13) => (0xbf6b_55ca_7a09_4baf, advance),
        (0x801e_33c8, 3) => (0x005c_d521_051d_84a4, queued),
        (0x801e_33dc, 2) => (0x0578_0c72_71e6_fca9, success),
        (0x801e_3404, 2) => (0xea8d_d970_4e59_332a, leave),
        (0x801e_340c, 4) => (0x3d04_de44_5a86_049e, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(0x600);
    m.ram(sp, 0x608)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 0x604, c.lr).unwrap();
    c.gpr[0] = c.lr;
    c.gpr[11] = c.gpr[1];
    c.gpr[1] = sp;
    call(c, 0x802d_cd6c, c.pc + 20)
}

fn template(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[2].wrapping_sub(0x4da0);
    let dst = c.gpr[1].wrapping_add(0x2c);
    let offset = c.gpr[3] << 2;
    let slot = TABLE.wrapping_add(offset);
    let bytes: [u8; 7] = m.ram(src, 7)?.try_into().ok()?;
    let first = u32::from_be_bytes(bytes[..4].try_into().unwrap());
    let next = u16::from_be_bytes([bytes[4], bytes[5]]);
    m.ram(slot, 4)?;
    m.ram(dst, 7)?;
    m.write_u32(dst, first).unwrap();
    // The controller table may alias the first template word.
    c.gpr[31] = word(m, slot).unwrap();
    m.write_u16(dst + 4, next).unwrap();
    m.write_u8(dst + 6, bytes[6]).unwrap();
    c.gpr[0] = offset;
    c.gpr[6..10].copy_from_slice(&[TABLE, bytes[6] as u32, next as u32, first]);
    c.gpr[27] = c.gpr[3];
    c.gpr[25] = c.gpr[4];
    c.gpr[28] = c.gpr[5];
    call(c, DISABLE, c.pc + 56)
}

struct Connection {
    state: u32,
    link: u32,
    connected: u32,
}

impl Connection {
    fn read(m: &Mem, control: u32) -> Option<Self> {
        Some(Self {
            state: word(m, control.wrapping_add(0x83c))?,
            link: word(m, control.wrapping_add(0x8bc))?,
            connected: word(m, control.wrapping_add(0x8dc))?,
        })
    }
}

fn connection(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let current = Connection::read(m, c.gpr[31])?;
    c.gpr[29] = current.state;
    c.gpr[26] = current.link;
    c.gpr[30] = current.connected;
    call(c, RESTORE, c.pc + 16)
}

fn link(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[26] as i32;
    compare(c, value.cmp(&-1));
    Some(if value == -1 { 0x801e_33e4 } else { c.pc + 8 })
}

fn connected(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[30] as i32;
    compare(c, value.cmp(&0));
    Some(if value != 0 { 0x801e_1e94 } else { c.pc + 8 })
}

fn enabled(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[25] as i32;
    compare(c, value.cmp(&0));
    Some(if value != 0 { 0x801e_25b0 } else { c.pc + 8 })
}

fn mode<const MODE: u32, const TARGET: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[25];
    compare(c, value.cmp(&MODE));
    Some(if value == MODE { TARGET } else { c.pc + 8 })
}

pub(super) fn lock<const TOKEN: usize>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[TOKEN] = c.gpr[3];
    call(c, DISABLE, c.pc + 8)
}

fn count<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    queue_count::<31, REG>(c, m)
}

// Speaker commands keep the controller in r31, connection setup in r29.
pub(super) fn queue_count<const CTRL: usize, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let pair = m.ram(c.gpr[CTRL].wrapping_add(0x160), 2)?;
    let tail = u32::from(pair[0]);
    let delta = u32::from(pair[1]).wrapping_sub(tail);
    let signed = delta as i8 as i32;
    c.gpr[0] = delta;
    c.gpr[4] = tail;
    c.gpr[REG] = signed as u32;
    compare(c, signed.cmp(&0));
    Some(c.pc + if signed < 0 { 20 } else { 32 })
}

fn reserve(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let capacity = word(m, c.gpr[31].wrapping_add(0x168))?;
    let required = c.gpr[30].wrapping_add(7);
    let limit = capacity.wrapping_sub(1);
    c.gpr[3] = capacity;
    c.gpr[4] = required;
    c.gpr[0] = limit;
    compare(c, required.cmp(&limit));
    Some(if required > limit {
        0x801e_2f90
    } else {
        c.pc + 20
    })
}

fn room<const REG: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    queue_room::<31, REG>(c, m)
}

pub(super) fn queue_room<const CTRL: usize, const REG: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let capacity = word(m, c.gpr[CTRL].wrapping_add(0x168))?;
    let limit = capacity.wrapping_sub(1);
    let used = c.gpr[REG];
    c.gpr[3] = capacity;
    c.gpr[0] = limit;
    compare(c, limit.cmp(&used));
    Some(
        c.pc + if used == limit {
            16
        } else if REG == 29 {
            32
        } else {
            28
        },
    )
}

// Reload both fields after memset. A nested call can redirect the copy.
struct QueueSlot {
    offset: u32,
    destination: u32,
}

impl QueueSlot {
    fn read(m: &Mem, control: u32) -> Option<Self> {
        let head = m.ram(control.wrapping_add(0x161), 1)?[0] as i8;
        let offset = (i32::from(head) * 48) as u32;
        let base = word(m, control.wrapping_add(0x164))?;
        Some(Self {
            offset,
            destination: base.wrapping_add(offset),
        })
    }
}

fn transfer<const SOURCE: u32>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    queue_transfer::<31, SOURCE>(c, m)
}

pub(super) fn queue_transfer<const CTRL: usize, const SOURCE: u32>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let slot = QueueSlot::read(m, c.gpr[CTRL])?;
    c.gpr[0] = slot.offset;
    c.gpr[3] = slot.destination;
    c.gpr[4] = if SOURCE == 0 {
        0
    } else {
        c.gpr[1].wrapping_add(SOURCE)
    };
    c.gpr[5] = 48;
    call(c, if SOURCE == 0 { 0x8000_46b4 } else { COPY }, c.pc + 32)
}

fn advance(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    queue_advance::<31, 30>(c, m)
}

pub(super) fn queue_advance<const CTRL: usize, const TOKEN: usize>(
    c: &mut Cpu,
    m: &mut Mem,
) -> Option<u32> {
    let control = c.gpr[CTRL];
    let address = control.wrapping_add(0x161);
    let head = m.ram(address, 1)?[0] as i8 as i32 as u32;
    let limit = word(m, control.wrapping_add(0x168))?.wrapping_sub(1);
    // Keep both the subtraction and the carry of the arithmetic shift.
    let delta = head.wrapping_sub(limit);
    let equal = !(delta | delta.wrapping_neg());
    let mask = ((equal as i32) >> 31) as u32;
    let next = head.wrapping_add(1) & !mask;
    m.write_u8(address, next as u8).unwrap();
    c.gpr[0] = next;
    c.gpr[3] = c.gpr[TOKEN];
    c.gpr[4..7].copy_from_slice(&[mask, delta, head]);
    c.xer = (c.xer & !XER_CA) | (mask & XER_CA);
    call(c, RESTORE, c.pc + 52)
}

fn unlock(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[29];
    call(c, RESTORE, c.pc + 8)
}

fn success(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0;
    Some(0x801e_3404)
}

fn queued(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    compare(c, 1.cmp(&0));
    Some(0x801e_33dc)
}

fn leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(0x600);
    call(c, 0x802d_cdb8, c.pc + 8)
}

fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let saved = word(m, c.gpr[1].wrapping_add(0x604))?;
    c.gpr[0] = saved;
    c.lr = saved;
    c.gpr[1] = c.gpr[1].wrapping_add(0x600);
    Some(saved & !3)
}
