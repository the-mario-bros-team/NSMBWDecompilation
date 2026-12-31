//! E1 controller manager, following wpad_manage_handler and dvd_wpad_drain
//! in src/runtime/dvd.rs. Every nested call returns to the dispatcher.
//! A controller slot may change while interrupts are disabled or restored.
use super::wpad::{call, channel, difference, CURSORS_160, CURSORS_5EC, TABLE};
use super::{compare, word, Cpu, Mem, Native};
use guest_cpu::XER_CA;

#[cfg(test)]
mod tests;

const EXIT: u32 = 0x801d_f534;
const CHANNELS: u32 = 0x801d_ed3c;
const DISABLE: u32 = 0x801b_1140;
const RESTORE: u32 = 0x801b_1180;
const CONSUME: u32 = 0x801d_dd20;
const SIZE: u32 = 48;

pub(super) fn select(pc: u32, words: &[u32]) -> Option<Native> {
    let (expected, run): (u64, Native) = match (pc, words.len()) {
        (0x801d_eb70, 5) => (0xd072_f3e8_74b2_8e86, enter),
        (0x801d_eb84, 3) => (0x84f1_a757_5c64_b23c, state),
        (0x801d_eb90, 2) => (0xe030_7a25_2d6a_12d2, state_three),
        (0x801d_eb98, 2) => (0x5367_bcd7_d7bc_9111, state_two),
        (0x801d_eba0, 3) => (0xb61b_594a_74e1_3519, latch),
        (0x801d_ebac, 7) => (0xb08c_02f5_e1ca_28a3, register_connect),
        (0x801d_ebc8, 3) => (0xf3e6_b0cc_1c4c_5f01, register_disconnect),
        (0x801d_ebd8, 3) => (0xe286_d590_f99c_4dbf, link),
        (0x801d_ec28, 3) => (0x9c08_ac36_4252_449e, periodic),
        (0x801d_ec34, 3) => (0x3822_5d2a_82c7_c213, due),
        (0x801d_ec40, 4) => (0x479c_3560_4fa2_607b, invalidate),
        (0x801d_ec50, 2) => (0x44fe_8c2e_6fe5_8fdb, report::<false>),
        (0x801d_ec5c, 3) => (0x28b7_f34c_c88e_16ef, report::<true>),
        (0x801d_ec6c, 5) => (0xf845_2cec_0a7b_01ee, wifi_changed),
        (0x801d_ec84, 3) => (0xe0e9_2ef5_49e5_8125, set_wifi),
        (0x801d_ec90, 3) => (0x1e1b_5dd4_cce8_d9de, disable_wifi),
        (0x801d_eca0, 2) => (0xb0a2_a0a9_23b1_6f66, ready),
        (0x801d_ecac, 3) => (0xd281_b300_cd6d_1b57, pending),
        (0x801d_ecbc, 3) => (0xa858_6cce_70e1_cae6, level),
        (0x801d_eccc, 2) => (0xe096_e071_9a96_7041, clamp),
        (0x801d_ecd8, 2) => (0x831f_158e_a0d8_21e9, set_level),
        (0x801d_ece0, 6) => (0xaa36_36b3_7ef6_5871, boolean::<true>),
        (0x801d_ecf8, 6) => (0x1d10_b448_2195_ea87, boolean::<false>),
        (0x801d_ed10, 3) => (0xedf3_fefe_f636_3b07, volume),
        (0x801d_ed20, 3) => (0x5a5a_61fa_70fd_4435, cap),
        (0x801d_ed30, 16) => (0xf640_bd5d_cf0f_3411, configured),
        (0x801d_edbc, 9) => (0x30f2_1ef1_7d81_06ed, fetch::<true>),
        (0x801d_ede0, 2) => (0xbf45_7e1e_f9b7_d4b5, restore),
        (0x801d_ede8, 3) => (0x1989_ad24_86fb_1c4f, copied),
        (0x801d_edf4, 3) => (0x0ca1_64b9_fb59_492e, kind),
        (0x801d_ee0c, 26) => (0x0889_2bd0_ad3b_8736, stage::<true>),
        (0x801d_ee74, 4) => (0xd4aa_cd94_9a12_cec3, busy),
        (0x801d_ee8c, 2) => (0x4291_4a8c_e8e0_e2ff, lock_link),
        (0x801d_ee94, 2) => (0xa50b_f4ca_361b_05b5, unlock_link::<25>),
        (0x801d_ee9c, 2) => (0xbf49_361e_f9bb_4334, restore),
        (0x801d_eea4, 2) => (0x45e0_2be5_277a_8640, status::<25, 0x801d_ef18>),
        (0x801d_eeac, 27) => (0xefaf_fdb2_e511_68b4, submit::<true>),
        (0x801d_ef18, 2) => (0x02e5_c2a4_7f37_f1e1, retry::<25, 0x801d_efc8>),
        (0x801d_efc8, 2) => (0x45df_7fe5_2779_61fc, status::<25, 0x801d_f070>),
        (0x801d_efd4, 2) => (0x1c7a_6222_1cc0_1ff1, lock_count),
        (0x801d_efdc, 5) => (0xbb50_f0ec_968b_6b5d, difference::<24, CURSORS_5EC>),
        (0x801d_f000, 2) => (0x6dc9_ec62_d0f7_2f38, pending_clear),
        (0x801d_f014, 8) => (0x0e89_7b6c_e0b4_6875, clear::<true>),
        (0x801d_f034, 13) => (0xb342_a1fc_5f66_6aa1, advance::<true>),
        (0x801d_f068, 6) => (0xb4ef_d24b_018d_14e8, drained),
        (0x801d_f094, 2) => (0xa312_1292_2f0c_9ae0, done),
        (0x801d_f0b4, 4) => (0x1044_507d_5530_03b5, wrapped),
        (0x801d_f0d8, 9) => (0x7fa0_7d7d_f5c5_cb93, fetch::<false>),
        (0x801d_f0fc, 2) => (0xbf41_0a1e_f9b3_26c2, restore),
        (0x801d_f104, 3) => (0x1988_d524_86f9_ad47, copied),
        (0x801d_f110, 26) => (0xb495_ba4e_1d4a_55ab, stage::<false>),
        (0x801d_f178, 4) => (0xd4aa_cd94_9a12_cec3, busy),
        (0x801d_f188, 2) => (0x9189_c44e_e53e_7243, unavailable),
        (0x801d_f190, 2) => (0x41c7_e28c_e835_01ba, lock_link),
        (0x801d_f198, 2) => (0xa2a6_c24e_1821_4670, unlock_link::<24>),
        (0x801d_f1a0, 2) => (0xbee4_fe1e_f964_b3b1, restore),
        (0x801d_f1a8, 2) => (0xb4ad_4774_614c_60fb, status::<24, 0x801d_f21c>),
        (0x801d_f1b0, 27) => (0x40b1_6ee1_6ac5_6ea0, submit::<false>),
        (0x801d_f21c, 2) => (0x6eae_b644_382e_8f06, retry::<24, 0x801d_f2cc>),
        (0x801d_f228, 8) => (0x3509_c7bc_9db5_c3d1, elapsed),
        (0x801d_f248, 2) => (0xaa07_bb4b_c645_511d, expired),
        (0x801d_f2cc, 2) => (0xb4ac_fb74_614b_dfd7, status::<24, 0x801d_f374>),
        (0x801d_f2d8, 2) => (0x1cba_6e22_1cf6_184a, lock_count),
        (0x801d_f2e0, 5) => (0xdc85_ca30_9079_1481, difference::<25, CURSORS_160>),
        (0x801d_f2f4, 4) => (0x0fc1_ec7d_54c0_2bdf, wrapped),
        (0x801d_f304, 2) => (0x6dc9_ec62_d0f7_2f38, pending_clear),
        (0x801d_f318, 8) => (0x69bc_988a_4f0b_ebd4, clear::<false>),
        (0x801d_f338, 13) => (0xfe57_de8a_4868_be19, advance::<false>),
        (0x801d_f36c, 2) => (0xa318_8692_2f11_cbaa, done),
        (0x801d_f378, 3) => (0x3b20_c268_4f8a_b451, any_drained),
        (0x801d_f3b8, 3) => (0x22da_035b_466c_24ba, reset),
        (0x801d_f3d0, 31) => (0x9813_d4f0_d6bd_af44, idle),
        (0x801d_f45c, 3) => (0x7237_77f4_8dd8_bc20, next_tick),
        (0x801d_f46c, 3) => (0x3fa7_90e2_fa9d_5b7a, sample),
        (0x801d_f534, 2) => (0x42a1_189a_416f_1af4, leave),
        (0x801d_f53c, 4) => (0x8c2e_ee65_8368_5142, finish),
        _ => return None,
    };
    (super::fingerprint(words) == expected).then_some(run)
}

fn enter(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let sp = c.gpr[1].wrapping_sub(0x1e0);
    m.ram(sp, 0x1e8)?;
    m.write_u32(sp, c.gpr[1]).unwrap();
    m.write_u32(sp + 0x1e4, c.lr).unwrap();
    c.gpr[11] = c.gpr[1];
    c.gpr[1] = sp;
    c.gpr[0] = c.lr;
    call(c, 0x802d_cd4c, 0x801d_eb84)
}

fn state(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[18] = 0x8034_3a68;
    call(c, 0x801f_3530, 0x801d_eb90)
}

fn state_three(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let state = c.gpr[3] as i32;
    compare(c, state.cmp(&3));
    Some(if state == 3 { 0x801d_ebd8 } else { 0x801d_eb98 })
}

fn state_two(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let state = c.gpr[3] as i32;
    compare(c, state.cmp(&2));
    Some(if state == 2 { 0x801d_eba0 } else { EXIT })
}

fn latch(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[13].wrapping_sub(0x4bd4))?;
    c.gpr[0] = value;
    compare(c, (value as i32).cmp(&0));
    Some(if value == 0 { 0x801d_ebac } else { EXIT })
}

fn register_connect(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let latch = c.gpr[13].wrapping_sub(0x4bd4);
    let delay = c.gpr[13].wrapping_sub(0x4bfc);
    m.ram(latch, 4)?;
    m.ram(delay, 4)?;
    m.write_u32(latch, 1).unwrap();
    m.write_u32(delay, 50).unwrap();
    c.gpr[0] = 50;
    c.gpr[3] = 0x801e_0820;
    c.gpr[4] = 1;
    call(c, 0x801f_3bf0, 0x801d_ebc8)
}

fn register_disconnect(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = 0x801e_0ce0;
    call(c, 0x801f_3b90, 0x801d_ebd4)
}

fn link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let state = word(m, c.gpr[13].wrapping_sub(0x5e8c))? as i32;
    c.gpr[17] = state as u32;
    compare(c, state.cmp(&0));
    Some(if state < 0 { 0x801d_ec28 } else { 0x801d_ebe4 })
}

fn periodic(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 0;
    compare(c, std::cmp::Ordering::Equal);
    Some(0x801d_ec34)
}

fn due(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let field = m.ram(c.gpr[13].wrapping_sub(0x4c0a), 2)?;
    let ticks = u16::from_be_bytes([field[0], field[1]]);
    c.gpr[0] = ticks.into();
    compare(c, ticks.cmp(&60000));
    Some(if ticks == 60000 {
        0x801d_ec40
    } else {
        0x801d_ec9c
    })
}

fn invalidate(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[17] = 0x8000_0000;
    c.gpr[3] = 0x8000_31a2;
    c.gpr[4] = 1;
    call(c, 0x801a_c440, 0x801d_ec50)
}

fn wifi(c: &Cpu, m: &Mem) -> Option<u8> {
    Some(m.ram(c.gpr[17].wrapping_add(0x31a2), 1)?[0])
}

fn report<const VALUE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    if VALUE {
        c.gpr[4] = wifi(c, m)?.into();
    }
    c.gpr[3] = c.gpr[18].wrapping_add(if VALUE { 0x150 } else { 0x128 });
    // Variadic reporting clears CR bit 6 before the separate call.
    c.cr &= !(1 << 25);
    Some(if VALUE { 0x801d_ec68 } else { 0x801d_ec58 })
}

fn wifi_changed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let prior = m.ram(c.gpr[13].wrapping_sub(0x4bcc), 1)?[0] as i8 as i32;
    let current = i32::from(wifi(c, m)?);
    c.gpr[0] = current as u32;
    c.gpr[3] = prior as u32;
    compare(c, prior.cmp(&current));
    Some(if prior == current {
        0x801d_ec9c
    } else {
        0x801d_ec80
    })
}

fn set_wifi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = wifi(c, m)?;
    let addr = c.gpr[13].wrapping_sub(0x4bcc);
    m.ram(addr, 1)?;
    m.write_u8(addr, value).unwrap();
    c.gpr[0] = value.into();
    call(c, RESTORE, 0x801d_ec90)
}

fn disable_wifi(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = m.ram(c.gpr[13].wrapping_sub(0x4bcc), 1)?[0];
    c.gpr[0] = value.into();
    c.gpr[3] = value as i8 as u32;
    call(c, 0x801f_3aa0, 0x801d_ec9c)
}

fn ready(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let result = c.gpr[3] as i32;
    compare(c, result.cmp(&0));
    Some(if result == 0 { 0x801d_eca8 } else { CHANNELS })
}

fn pending(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = m.ram(c.gpr[13].wrapping_sub(0x4bca), 1)?[0];
    c.gpr[0] = value.into();
    compare(c, value.cmp(&0));
    Some(if value == 0 { CHANNELS } else { 0x801d_ecb8 })
}

fn level(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    c.gpr[0] = value;
    compare(c, value.cmp(&1));
    Some(if value < 1 { 0x801d_ecc8 } else { 0x801d_eccc })
}

fn clamp(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[0];
    compare(c, value.cmp(&5));
    Some(if value > 5 { 0x801d_ecd4 } else { 0x801d_ecd8 })
}

fn set_level(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[13].wrapping_sub(0x4bc3);
    m.ram(addr, 1)?;
    m.write_u8(addr, c.gpr[0] as u8).unwrap();
    call(c, 0x801d_d610, 0x801d_ece0)
}

fn boolean<const BYTE: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let input = c.gpr[3] & 255;
    let flag = u32::from(input == 1);
    if BYTE {
        let addr = c.gpr[13].wrapping_sub(0x4bc4);
        m.ram(addr, 1)?;
        m.write_u8(addr, flag as u8).unwrap();
    } else {
        super::store(m, c.gpr[13].wrapping_sub(0x4bc8), flag)?;
    }
    c.gpr[3] = input;
    c.gpr[0] = flag;
    if BYTE {
        call(c, 0x801d_d5a0, 0x801d_ecf8)
    } else {
        call(c, 0x801d_d670, 0x801d_ed10)
    }
}

fn volume(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    c.gpr[4] = c.gpr[3];
    c.gpr[0] = value;
    compare(c, value.cmp(&0));
    Some(if value == 0 { 0x801d_ed1c } else { 0x801d_ed20 })
}

fn cap(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[3] & 255;
    c.gpr[0] = value;
    compare(c, value.cmp(&127));
    Some(if value < 127 {
        0x801d_ed30
    } else {
        0x801d_ed2c
    })
}

fn configured(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let pending = c.gpr[13].wrapping_sub(0x4bca);
    let fields = m.ram(pending, 2)?.as_ptr().addr();
    let table = m.ram(TABLE, 4)?.as_ptr().addr();
    // Either byte could redirect the subsequent slot load through a mirror.
    if fields < table + 4 && table < fields + 2 {
        return None;
    }
    let ctrl = word(m, TABLE)?;
    m.ram(ctrl.wrapping_add(0x8d8), 4)?;
    m.write_u8(pending + 1, c.gpr[4] as u8).unwrap();
    m.write_u8(pending, 0).unwrap();
    // The controller field itself can alias the two stores.
    channel::<true>(c, m)
}

// Keep the signed cursor and payload base together only for the current
// operation. A nested consumer may replace either before the clear.
struct RingEntry {
    cursor: i8,
    base: u32,
}

impl RingEntry {
    fn read(m: &Mem, ring: u32) -> Option<Self> {
        Some(Self {
            cursor: m.ram(ring, 1)?[0] as i8,
            base: word(m, ring.wrapping_add(4))?,
        })
    }
    fn offset(&self) -> u32 {
        (self.cursor as u32).wrapping_mul(SIZE)
    }
    fn address(&self) -> u32 {
        self.base.wrapping_add(self.offset())
    }
}

fn ring<const A: bool>(c: &Cpu) -> u32 {
    if A {
        c.gpr[24].wrapping_add(CURSORS_5EC)
    } else {
        c.gpr[25].wrapping_add(CURSORS_160)
    }
}

fn fetch<const A: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = RingEntry::read(m, ring::<A>(c))?;
    c.gpr[0] = entry.offset();
    c.gpr[17] = c.gpr[3];
    c.gpr[3] = c.gpr[1].wrapping_add(if A { 0x108 } else { 0x78 });
    c.gpr[4] = entry.address();
    c.gpr[5] = SIZE;
    call(c, 0x8000_4364, c.pc + 36)
}

fn restore(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[3] = c.gpr[17];
    call(c, RESTORE, c.pc + 8)
}

fn copied(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    compare(c, std::cmp::Ordering::Greater);
    Some(c.pc + 12)
}

fn kind(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let value = word(m, c.gpr[1].wrapping_add(0x108))?;
    c.gpr[0] = value;
    compare(c, value.cmp(&18));
    Some(if value == 18 {
        0x801d_ee0c
    } else {
        0x801d_ee00
    })
}

// Preserve all 48 bytes, including stack residue outside the active
// fields. No borrowed guest slice survives the first destination write.
struct Message([u32; 12]);

impl Message {
    fn read(m: &Mem, addr: u32) -> Option<Self> {
        let bytes = m.ram(addr, SIZE as usize)?;
        Some(Self(std::array::from_fn(|i| {
            u32::from_be_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap())
        })))
    }
    fn write_from(&self, m: &mut Mem, dest: u32, start: usize) {
        for (index, &v) in self.0.iter().enumerate().skip(start) {
            m.write_u32(dest + index as u32 * 4, v).unwrap();
        }
    }
    fn tail(&self, c: &mut Cpu) {
        for i in 3..11 {
            c.gpr[15 - i] = self.0[i];
        }
        c.gpr[0] = self.0[11];
    }
}

fn stage<const A: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(if A { 0x108 } else { 0x78 });
    let dest = src.wrapping_add(SIZE);
    let msg = Message::read(m, src)?;
    m.ram(dest, SIZE as usize)?;
    m.ram(c.gpr[23], 4)?;
    // The current channel slot is read between the first two stores.
    m.write_u32(dest, msg.0[0]).unwrap();
    c.gpr[27] = word(m, c.gpr[23]).unwrap();
    msg.write_from(m, dest, 1);
    c.gpr[17] = msg.0[0];
    for i in 1..11 {
        c.gpr[13 - i] = msg.0[i];
    }
    c.gpr[0] = msg.0[11];
    call(c, DISABLE, c.pc + 104)
}

fn busy(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = m.ram(c.gpr[27].wrapping_add(0x8c0), 1)?[0];
    c.gpr[17] = c.gpr[3];
    c.gpr[0] = flag.into();
    compare(c, flag.cmp(&0));
    Some(c.pc + if flag == 0 { 24 } else { 16 })
}

fn lock_link(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[18] = word(m, c.gpr[23])?;
    call(c, DISABLE, c.pc + 8)
}

fn unlock_link<const R: usize>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    c.gpr[R] = word(m, c.gpr[18].wrapping_add(0x8bc))?;
    call(c, RESTORE, c.pc + 8)
}

fn status<const R: usize, const FAIL: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[R] as i32;
    compare(c, value.cmp(&0));
    Some(if value == 0 { c.pc + 8 } else { FAIL })
}

fn submit<const A: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let src = c.gpr[1].wrapping_add(if A { 0x138 } else { 0xa8 });
    let dest = src.wrapping_add(SIZE);
    let msg = Message::read(m, src)?;
    m.ram(dest, SIZE as usize)?;
    msg.write_from(m, dest, 0);
    // The two queue paths use opposite scratch registers for the header.
    c.gpr[17] = msg.0[if A { 2 } else { 0 }];
    c.gpr[18] = msg.0[1];
    c.gpr[19] = msg.0[if A { 0 } else { 2 }];
    msg.tail(c);
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = dest;
    call(c, CONSUME, c.pc + 108)
}

fn retry<const R: usize, const SKIP: u32>(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let value = c.gpr[R] as i32;
    compare(c, value.cmp(&-2));
    Some(if value == -2 { c.pc + 8 } else { SKIP })
}

fn lock_count(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[27] = c.gpr[3];
    call(c, DISABLE, c.pc + 8)
}

fn pending_clear(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let count = c.gpr[17] as i32;
    compare(c, count.cmp(&0));
    Some(c.pc + if count == 0 { 8 } else { 20 })
}

fn clear<const A: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let entry = RingEntry::read(m, ring::<A>(c))?;
    c.gpr[0] = entry.offset();
    c.gpr[3] = entry.address();
    c.gpr[4] = 0;
    c.gpr[5] = SIZE;
    call(c, 0x8000_46b4, c.pc + 32)
}

fn advance<const A: bool>(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let base = ring::<A>(c);
    let cursor = m.ram(base, 1)?[0] as i8 as u32;
    let last = word(m, base.wrapping_add(8))?.wrapping_sub(1);
    let delta = cursor.wrapping_sub(last);
    // Retain the full signed mask and the discarded low bits for XER.
    let bits = !(delta | last.wrapping_sub(cursor));
    let mask = ((bits as i32) >> 31) as u32;
    let next = cursor.wrapping_add(1) & !mask;
    m.write_u8(base, next as u8).unwrap();
    c.xer = (c.xer & !XER_CA)
        | if mask != 0 && bits & 0x7fff_ffff != 0 {
            XER_CA
        } else {
            0
        };
    c.gpr[0] = next;
    c.gpr[3] = c.gpr[27];
    c.gpr[4] = mask;
    c.gpr[5] = delta;
    c.gpr[6] = cursor;
    call(c, RESTORE, c.pc + 52)
}

fn drained(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let addr = c.gpr[22];
    m.ram(addr, 1)?;
    m.write_u8(addr, c.gpr[29] as u8).unwrap();
    c.gpr[26] = 1;
    super::wpad::increment_tick(c, m)
}

fn done(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[0] = 1;
    Some(0x801d_f378)
}

fn wrapped(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let capacity = word(m, ring::<false>(c).wrapping_add(8))?;
    let count = capacity.wrapping_add(c.gpr[17]);
    c.gpr[0] = count;
    c.gpr[17] = count as i8 as u32;
    call(c, RESTORE, c.pc + 16)
}

fn unavailable(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[24] = (-2i32) as u32;
    Some(0x801d_f1a0)
}

fn elapsed(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let stamp = m.ram(c.gpr[27].wrapping_add(0x908), 8)?;
    let last = u64::from_be_bytes(stamp.try_into().unwrap());
    let bus = word(m, c.gpr[28].wrapping_add(0xf8))?;
    let now = (u64::from(c.gpr[3]) << 32) | u64::from(c.gpr[4]);
    let delta = now.wrapping_sub(last);
    c.xer = (c.xer & !XER_CA) | if now >= last { XER_CA } else { 0 };
    c.gpr[0] = bus;
    c.gpr[3] = (delta >> 32) as u32;
    c.gpr[4] = delta as u32;
    c.gpr[5] = 0;
    c.gpr[6] = bus >> 2;
    c.gpr[7] = (last >> 32) as u32;
    call(c, 0x802d_cec4, 0x801d_f248)
}

fn expired(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let elapsed = c.gpr[4] as i32;
    compare(c, elapsed.cmp(&1));
    Some(if elapsed > 1 {
        0x801d_f250
    } else {
        0x801d_f2cc
    })
}

fn any_drained(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    let flag = c.gpr[26] | c.gpr[0];
    c.gpr[0] = flag;
    compare(c, (flag as i32).cmp(&1));
    Some(if flag == 1 { 0x801d_f3b8 } else { 0x801d_f384 })
}

fn reset(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let ctrl = word(m, c.gpr[23])?;
    super::store(m, ctrl.wrapping_add(0x8d0), c.gpr[29])?;
    c.gpr[3] = ctrl;
    Some(0x801d_f44c)
}

fn idle(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let flag = word(m, c.gpr[23])?.wrapping_add(0x8d0);
    let src = c.gpr[1].wrapping_add(0x18);
    m.ram(src, 96)?;
    m.ram(flag, 4)?;
    // The first payload word after the header is read before the flag
    // store, which can alias the template. The remaining reads follow it.
    m.write_u16(src + 0x1a, c.gpr[31] as u16).unwrap();
    let saved = word(m, src + 8).unwrap();
    m.write_u32(flag, c.gpr[29]).unwrap();
    m.write_u8(src + 4, c.gpr[29] as u8).unwrap();
    m.write_u32(src, c.gpr[30]).unwrap();
    m.write_u32(src + 44, c.gpr[29]).unwrap();
    let mut msg = Message::read(m, src).unwrap();
    msg.0[2] = saved;
    let dest = src + SIZE;
    msg.write_from(m, dest, 0);
    c.gpr[24] = msg.0[1];
    for i in 2..=9 {
        c.gpr[14 - i] = msg.0[i];
    }
    c.gpr[0] = msg.0[10];
    c.gpr[3] = c.gpr[20];
    c.gpr[4] = dest;
    call(c, CONSUME, 0x801d_f44c)
}

fn next_tick(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tick = u32::from(m.ram(c.gpr[21], 1)?[0]);
    c.gpr[0] = tick + 1;
    c.gpr[3] = tick;
    Some(0x801d_f46c)
}

fn sample(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let tick = c.gpr[21];
    m.ram(tick, 1)?;
    m.write_u8(tick, c.gpr[0] as u8).unwrap();
    c.gpr[3] = c.gpr[20];
    call(c, 0x801d_e9d0, 0x801d_f478)
}

fn leave(c: &mut Cpu, _: &mut Mem) -> Option<u32> {
    c.gpr[11] = c.gpr[1].wrapping_add(0x1e0);
    call(c, 0x802d_cd98, 0x801d_f53c)
}

fn finish(c: &mut Cpu, m: &mut Mem) -> Option<u32> {
    let link = word(m, c.gpr[1].wrapping_add(0x1e4))?;
    c.gpr[0] = link;
    c.lr = link;
    c.gpr[1] = c.gpr[1].wrapping_add(0x1e0);
    Some(link & !3)
}
