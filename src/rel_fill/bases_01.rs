//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call7, read_f32, read_u32, read_u8, write_f32, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Writes fixed values, starting at `+0x2DD`.
///
/// # Original (untabled)
/// - Address: `0x80616570` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_2dd_80616570(this: usize) {
    write_u8(this + 0x2DD, 0);
    write_u32(this + 0x25C, 2);
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x80616900` (`d_basesNP`), 44 bytes.
pub unsafe fn call_8010c780_80616900(this: usize) -> u32 {
    let field_2a4 = read_u32(this + 0x2A4);
    if (field_2a4 as i32) < (3u32 as i32) {
        let field_2a8 = read_u32(this + 0x2A8);
        if (field_2a8 as i32) < (3u32 as i32) {
            return this as u32;
        }
    }
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616A30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616a30() {
}

/// Writes fixed values, starting at `+0xE50`.
///
/// # Original (untabled)
/// - Address: `0x80616A40` (`d_basesNP`), 44 bytes.
pub unsafe fn reset_e50_80616a40(this: usize) {
    let object_24c = read_u32(this + 0x24C) as usize;
    write_u8(object_24c + 0xE50, 0);
    let object_250 = read_u32(this + 0x250) as usize;
    write_u8(object_250 + 0xE50, 0);
    let object_254 = read_u32(this + 0x254) as usize;
    write_u8(object_254 + 0xE50, 0);
    write_u8(this + 0x2DB, 1);
    write_u8(this + 0x2DC, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616A70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616a70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616A80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616a80() {
}

/// Stores 3 fields, starting at `+0x2DD`.
///
/// # Original (untabled)
/// - Address: `0x80616A90` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_2dd_80616a90(this: usize) {
    let field_2a4 = read_u32(this + 0x2A4);
    if (field_2a4 as i32) >= (3u32 as i32) {
        write_u8(this + 0x2DD, 0);
    } else {
        let object_24c = read_u32((((this as u32).wrapping_add(field_2a4 << 2)).wrapping_add(0x24C)) as usize) as usize;
        let field_e4b = u32::from(read_u8(object_24c + 0xE4B));
        write_u8(this + 0x2DD, field_e4b as u8);
    }
    write_u8(this + 0x2DB, 1);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80616AD0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80616ad0(this: usize) -> u32 {
    let field_2db = u32::from(read_u8(this + 0x2DB));
    if field_2db != 0 {
        return this as u32;
    }
    write_u8(this + 0x2D9, 0);
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4030u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616B00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616b00() {
}

/// Writes fixed values, starting at `+0xDD8`.
///
/// # Original (untabled)
/// - Address: `0x80616B10` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_dd8_80616b10(this: usize) -> u32 {
    let field_2a4 = read_u32(this + 0x2A4);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2a4 << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c + 0xDD8, 4);
    object_24c as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80616B30` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80616b30(this: usize) -> u32 {
    let field_2a4 = read_u32(this + 0x2A4);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2a4 << 2)).wrapping_add(0x24C)) as usize) as usize;
    let field_e4d = u32::from(read_u8(object_24c + 0xE4D));
    if field_e4d != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4270u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616B70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616b70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616C30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616c30() {
}

/// Stores 7 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80616D00` (`d_basesNP`), 180 bytes.
pub unsafe fn copy_into_bb_80616d00(this: usize) {
    let object_24c = read_u32(this + 0x24C) as usize;
    let field_e4a = u32::from(read_u8(object_24c + 0xE4A));
    if field_e4a != 0 {
        let object_df4 = read_u32(object_24c + 0xDF4) as usize;
        let field_bb = u32::from(read_u8(object_df4 + 0xBB));
        write_u8(object_df4 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    } else {
        let object_df4_2 = read_u32(object_24c + 0xDF4) as usize;
        let field_bb_2 = u32::from(read_u8(object_df4_2 + 0xBB));
        write_u8(object_df4_2 + 0xBB, (field_bb_2 & 0xFE) as u8);
    }
    let object_250 = read_u32(this + 0x250) as usize;
    let field_e4a_2 = u32::from(read_u8(object_250 + 0xE4A));
    if field_e4a_2 != 0 {
        let object_df4_3 = read_u32(object_250 + 0xDF4) as usize;
        let field_bb_3 = u32::from(read_u8(object_df4_3 + 0xBB));
        write_u8(object_df4_3 + 0xBB, ((field_bb_3 & 0xFE) | 1) as u8);
    } else {
        let object_df4_4 = read_u32(object_250 + 0xDF4) as usize;
        let field_bb_4 = u32::from(read_u8(object_df4_4 + 0xBB));
        write_u8(object_df4_4 + 0xBB, (field_bb_4 & 0xFE) as u8);
    }
    let object_254 = read_u32(this + 0x254) as usize;
    let field_e4a_3 = u32::from(read_u8(object_254 + 0xE4A));
    if field_e4a_3 != 0 {
        let object_df4_5 = read_u32(object_254 + 0xDF4) as usize;
        let field_bb_5 = u32::from(read_u8(object_df4_5 + 0xBB));
        write_u8(object_df4_5 + 0xBB, ((field_bb_5 & 0xFE) | 1) as u8);
    } else {
        let object_df4_6 = read_u32(object_254 + 0xDF4) as usize;
        let field_bb_6 = u32::from(read_u8(object_df4_6 + 0xBB));
        write_u8(object_df4_6 + 0xBB, (field_bb_6 & 0xFE) as u8);
    }
    write_u32(this + 0x2B0, 0xFFFF_FFFF);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80616E40` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80616e40(this: usize) -> u32 {
    let field_2ac = read_u32(this + 0x2AC);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2ac << 2)).wrapping_add(0x24C)) as usize) as usize;
    let field_e4d = u32::from(read_u8(object_24c + 0xE4D));
    if field_e4d != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4330u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80616E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80616e90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617080() {
}

/// Writes fixed values, starting at `+0xDD8`.
///
/// # Original (untabled)
/// - Address: `0x80617090` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_dd8_80617090(this: usize) -> u32 {
    let field_2ac = read_u32(this + 0x2AC);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2ac << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c + 0xDD8, 4);
    object_24c as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806170B0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_806170b0(this: usize) -> u32 {
    let field_2ac = read_u32(this + 0x2AC);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2ac << 2)).wrapping_add(0x24C)) as usize) as usize;
    let field_e4d = u32::from(read_u8(object_24c + 0xE4D));
    if field_e4d != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_43B0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806170F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806170f0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80617100` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80617100(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 0x2C, 0);
    result
}

/// Stores 3 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80617170` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_bb_80617170(this: usize) -> u32 {
    let object_24c = read_u32(this + 0x24C) as usize;
    let object_df4 = read_u32(object_24c + 0xDF4) as usize;
    let field_bb = u32::from(read_u8(object_df4 + 0xBB));
    write_u8(object_df4 + 0xBB, (field_bb & 0xFE) as u8);
    let object_250 = read_u32(this + 0x250) as usize;
    let object_df4_2 = read_u32(object_250 + 0xDF4) as usize;
    let field_bb_2 = u32::from(read_u8(object_df4_2 + 0xBB));
    write_u8(object_df4_2 + 0xBB, (field_bb_2 & 0xFE) as u8);
    let object_254 = read_u32(this + 0x254) as usize;
    let object_df4_3 = read_u32(object_254 + 0xDF4) as usize;
    let field_bb_3 = u32::from(read_u8(object_df4_3 + 0xBB));
    write_u8(object_df4_3 + 0xBB, (field_bb_3 & 0xFE) as u8);
    object_df4_3 as u32
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x806171B0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_806171b0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 0x2C, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617220() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806173E0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_806173e0(this: usize) -> u32 {
    let field_2b8 = read_u32(this + 0x2B8);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2b8 << 2)).wrapping_add(0x24C)) as usize) as usize;
    let field_e4d = u32::from(read_u8(object_24c + 0xE4D));
    if field_e4d != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_44B0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617420` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617420() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617430` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806175C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806175c0() {
}

/// Writes fixed values, starting at `+0xDD8`.
///
/// # Original (untabled)
/// - Address: `0x806175D0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_dd8_806175d0(this: usize) -> u32 {
    let field_2b8 = read_u32(this + 0x2B8);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2b8 << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c + 0xDD8, 4);
    object_24c as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806175F0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_806175f0(this: usize) -> u32 {
    let field_2b8 = read_u32(this + 0x2B8);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2b8 << 2)).wrapping_add(0x24C)) as usize) as usize;
    let field_e4d = u32::from(read_u8(object_24c + 0xE4D));
    if field_e4d != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4530u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617630() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80617640` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80617640(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 0x2C, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806176B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806176b0() {
}

/// Stores 8 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80617760` (`d_basesNP`), 204 bytes.
pub unsafe fn copy_into_bb_80617760(this: usize) -> u32 {
    let object_24c = read_u32(this + 0x24C) as usize;
    let field_e4a = u32::from(read_u8(object_24c + 0xE4A));
    if field_e4a != 0 {
        let object_df4 = read_u32(object_24c + 0xDF4) as usize;
        let field_bb = u32::from(read_u8(object_df4 + 0xBB));
        write_u8(object_df4 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    } else {
        let object_df4_2 = read_u32(object_24c + 0xDF4) as usize;
        let field_bb_2 = u32::from(read_u8(object_df4_2 + 0xBB));
        write_u8(object_df4_2 + 0xBB, (field_bb_2 & 0xFE) as u8);
    }
    let object_250 = read_u32(this + 0x250) as usize;
    let field_e4a_2 = u32::from(read_u8(object_250 + 0xE4A));
    if field_e4a_2 != 0 {
        let object_df4_3 = read_u32(object_250 + 0xDF4) as usize;
        let field_bb_3 = u32::from(read_u8(object_df4_3 + 0xBB));
        write_u8(object_df4_3 + 0xBB, ((field_bb_3 & 0xFE) | 1) as u8);
    } else {
        let object_df4_4 = read_u32(object_250 + 0xDF4) as usize;
        let field_bb_4 = u32::from(read_u8(object_df4_4 + 0xBB));
        write_u8(object_df4_4 + 0xBB, (field_bb_4 & 0xFE) as u8);
    }
    let object_254 = read_u32(this + 0x254) as usize;
    let field_e4a_3 = u32::from(read_u8(object_254 + 0xE4A));
    if field_e4a_3 != 0 {
        let object_df4_5 = read_u32(object_254 + 0xDF4) as usize;
        let field_bb_5 = u32::from(read_u8(object_df4_5 + 0xBB));
        write_u8(object_df4_5 + 0xBB, ((field_bb_5 & 0xFE) | 1) as u8);
    } else {
        let object_df4_6 = read_u32(object_254 + 0xDF4) as usize;
        let field_bb_6 = u32::from(read_u8(object_df4_6 + 0xBB));
        write_u8(object_df4_6 + 0xBB, (field_bb_6 & 0xFE) as u8);
    }
    let field_2ac = read_u32(this + 0x2AC);
    write_u32(this + 0x2B0, 0xFFFF_FFFF);
    let object_24c_2 = read_u32((((this as u32).wrapping_add(field_2ac << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c_2 + 0xDD8, 6);
    object_24c_2 as u32
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80617830` (`d_basesNP`), 40 bytes.
pub unsafe fn call_800c92f0_80617830(this: usize) -> u32 {
    let field_2b8 = read_u32(this + 0x2B8);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2b8 << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c + 0xDD8, 2);
    let result = call5(0x800C_92F0, (this + 0x74) as u32, 0x2C, 0, object_24c as u32, 2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806178C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806178c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617AF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617af0() {
}

/// Writes fixed values, starting at `+0x264`.
///
/// # Original (untabled)
/// - Address: `0x80617BD0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_264_80617bd0(this: usize) {
    write_u32(this + 0x264, 0);
    write_u32(this + 0x260, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80617D30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80617d30() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80617D40` (`d_basesNP`), 44 bytes.
pub unsafe fn step_through_800b44d0_80617d40(this: usize) -> u32 {
    let field_260 = read_u32(this + 0x260);
    if field_260 == 1 {
        let field_28c = read_u32(this + 0x28C);
        let result = call3(0x800B_44D0, field_28c, 1, 0);
        return result;
    }
    let field_290 = read_u32(this + 0x290);
    let result_2 = call3(0x800B_44D0, field_290, 1, 0);
    result_2
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x80617F00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_80617f00() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618000() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806180E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806180e0() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x806180F0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_806180f0(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 0x2C, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806181A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806181a0() {
}

/// Writes fixed values, starting at `+0xDD8`.
///
/// # Original (untabled)
/// - Address: `0x80618250` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_dd8_80618250(this: usize) -> u32 {
    let field_2b8 = read_u32(this + 0x2B8);
    let object_24c = read_u32((((this as u32).wrapping_add(field_2b8 << 2)).wrapping_add(0x24C)) as usize) as usize;
    write_u32(object_24c + 0xDD8, 4);
    object_24c as u32
}

/// Calls `0x80615D90`.
///
/// # Original (untabled)
/// - Address: `0x80618270` (`d_basesNP`), 12 bytes.
pub unsafe fn call_80615d90_80618270(this: usize) -> u32 {
    let field_2c0 = read_u32(this + 0x2C0);
    let result = call3(platform::rel(0x8061_5D90usize), this as u32, field_2c0, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806184E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806184e0() {
}

/// Calls `0x80195380`.
///
/// # Original (untabled)
/// - Address: `0x806184F0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_80195380_806184f0(this: usize) -> u32 {
    let object_258 = read_u32(this + 0x258) as usize;
    write_u8(object_258 + 0x221, 1);
    write_u32(object_258 + 0x218, 2);
    let global = read_u32(0x8042_A488);
    let result = call4(0x8019_5380, global, 0xA3, 1, object_258 as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80618520` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_80618520(this: usize) -> u32 {
    let object_258 = read_u32(this + 0x258) as usize;
    let field_222 = u32::from(read_u8(object_258 + 0x222));
    if field_222 != 0 {
        return this as u32;
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_4930u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618550() {
}

/// Calls `0x8019CC70`.
///
/// # Original (untabled)
/// - Address: `0x806186A0` (`d_basesNP`), 12 bytes.
pub unsafe fn call_8019cc70_806186a0() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call1(0x8019_CC70, global);
    result
}

/// Writes fixed values, starting at `+0x221`.
///
/// # Original (untabled)
/// - Address: `0x806186B0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_221_806186b0(this: usize) -> u32 {
    let object_258 = read_u32(this + 0x258) as usize;
    write_u8(object_258 + 0x221, 1);
    write_u32(object_258 + 0x218, 2);
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806186D0` (`d_basesNP`), 76 bytes.
pub unsafe fn call_slot_18_806186d0(this: usize) -> u32 {
    let object_258 = read_u32(this + 0x258) as usize;
    let field_222 = u32::from(read_u8(object_258 + 0x222));
    if field_222 != 0 {
        return this as u32;
    }
    let field_25c = read_u32(this + 0x25C);
    if field_25c == 1 {
        write_u32(this + 0x2A4, 0);
    } else {
        write_u8(this + 0x2DA, 1);
    }
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_47B0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618720` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618720() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80618730` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80618730(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 0x2C, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806187A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806187a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618870() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80618880` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c92f0_80618880(this: usize) -> u32 {
    let field_2c8 = read_u32(this + 0x2C8);
    let result = call3(0x800C_92F0, (this + 0x74) as u32, field_2c8.wrapping_add(0x1F), 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618900` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806189C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806189c0() {
}

/// Calls `0x800C93D0`.
///
/// # Original (untabled)
/// - Address: `0x806189D0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c93d0_806189d0(this: usize) -> u32 {
    let field_2c8 = read_u32(this + 0x2C8);
    let result = call3(0x800C_93D0, (this + 0x74) as u32, field_2c8.wrapping_add(0x1F), 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618A50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618a50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80618B20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80618b20() {
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80618B30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80618b30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80618B40` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80618b40(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80618BA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80618ba0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80618BB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80618bb0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80618BD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80618bd0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80618BF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80618bf0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80618C10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80618c10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80618C20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80618c20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80618C30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80618c30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80618C40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80618c40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80618C50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80618c50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80618C60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80618c60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80618C70` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80618c70(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061AE00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8061ae00(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8061AE90` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8061ae90() -> u32 {
    let result = call1(0x8016_28C0, 0x37C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_AEC0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8061AFB0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8061afb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061B100` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_8015f9f0_8061b100(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x330) as u32) != 0 {
            if ((this + 0x330) as u32) != 0 {
                if ((this + 0x348) as u32) != 0 {
                    call2(0x8015_F9F0, (this + 0x348) as u32, 0);
                }
            }
        }
        if ((this + 0x208) as u32) != 0 {
            write_u32(this + 0x208, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x208) as u32, 0x8032_9958);
            if ((this + 0x208) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x208) as u32, 0);
            }
        }
        call2(0x800C_89A0, (this + 0x70) as u32, 0xFFFF_FFFF);
        call2(0x8006_C490, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061B1C0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8061b260_8061b1c0(this: usize) -> u32 {
    let field_374 = u32::from(read_u8(this + 0x374));
    let chosen: u32;
    if field_374 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_B260usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x7C, 0x90);
            call1(0x800C_9500, (this + 0x70) as u32);
            call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
            let object_36c = read_u32(this + 0x36C) as usize;
            let field_bb = u32::from(read_u8(object_36c + 0xBB));
            write_u8(object_36c + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x374, 1);
            write_u8(this + 0x375, 0);
            write_u8(this + 0x376, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8061B4D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8061b4d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8061B4E0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8061b4e0(this: usize) -> u32 {
    let field_374 = u32::from(read_u8(this + 0x374));
    if field_374 != 0 {
        let field_376 = u32::from(read_u8(this + 0x376));
        if field_376 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8061B520` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8061b520(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061B620` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061b620() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061B6A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8061b6a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80195380`.
///
/// # Original (untabled)
/// - Address: `0x8061B6B0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_80195380_8061b6b0() -> u32 {
    let global = read_u32(0x8042_A488);
    let result = call3(0x8019_5380, global, 0x330, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061B780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061b780() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061B7D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8061b7d0(this: usize) -> u32 {
    let field_378 = read_u32(this + 0x378);
    write_u32(this + 0x378, field_378.wrapping_add(1));
    if (field_378.wrapping_add(1) as i32) < (0x3Cu32 as i32) {
        return this as u32;
    }
    let object_330 = read_u32(this + 0x330) as usize;
    let method = read_u32(object_330 + 0x18) as usize;
    let result = call2(method, (this + 0x330) as u32, platform::rel(0x8082_4C00u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x8061B800` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_8061b800(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 1);
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8061B810` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8061b810(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 2, 0);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061BB10` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8061bb10(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061BB70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8061bb70(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061BB80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8061bb80(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061BBA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8061bba0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x8061BBC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8061bbc0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061BBE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8061bbe0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8061BBF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8061bbf0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8061BC00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8061bc00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8061BC10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8061bc10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8061BC20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8061bc20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061BC30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8061bc30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061BC40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8061bc40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061BC50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8061bc50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8061C080` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8061c080() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_77C8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C100` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8061c100(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8061C190` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8061c190() -> u32 {
    let result = call1(0x8016_28C0, 0x224);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_C1C0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C210` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_8061c210(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x8061C310`.
///
/// # Original (untabled)
/// - Address: `0x8061C280` (`d_basesNP`), 136 bytes.
pub unsafe fn call_8061c310_8061c280(this: usize) -> u32 {
    let field_220 = u32::from(read_u8(this + 0x220));
    let chosen: u32;
    if field_220 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_C310usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            let object_208 = read_u32(this + 0x208) as usize;
            let field_bb = u32::from(read_u8(object_208 + 0xBB));
            write_u8(object_208 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x7C, 0x89);
            write_u32(this + 0x218, 4);
            write_u8(this + 0x220, 1);
            write_u8(this + 0x221, 0);
            write_u8(this + 0x222, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C3F0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_800c92f0_8061c3f0(this: usize) -> u32 {
    let field_220 = u32::from(read_u8(this + 0x220));
    if field_220 != 0 {
        let field_221 = u32::from(read_u8(this + 0x221));
        if field_221 != 0 {
            let field_218 = read_u32(this + 0x218);
            if field_218 != 4 {
                let object_208 = read_u32(this + 0x208) as usize;
                let field_bb = u32::from(read_u8(object_208 + 0xBB));
                write_u8(object_208 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
                let field_218_2 = read_u32(this + 0x218);
                call3(0x800C_92F0, (this + 0x70) as u32, field_218_2, 0);
                let field_218_3 = read_u32(this + 0x218);
                call3(0x800C_92F0, (this + 0x70) as u32, field_218_3.wrapping_add(1), 0);
                let field_218_4 = read_u32(this + 0x218);
                write_u32(this + 0x21C, field_218_4);
                write_u32(this + 0x218, 4);
            }
            let result_3 = call1(0x800C_9640, (this + 0x70) as u32);
            if result_3 == 0 {
                let field_21c = read_u32(this + 0x21C);
                if field_21c == 2 {
                    write_u8(this + 0x221, 0);
                }
                write_u8(this + 0x222, 0);
            } else {
                write_u8(this + 0x222, 1);
            }
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8061C4E0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8061c4e0(this: usize) -> u32 {
    let field_220 = u32::from(read_u8(this + 0x220));
    if field_220 != 0 {
        let field_221 = u32::from(read_u8(this + 0x221));
        if field_221 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8061C520` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8061c520(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8061C530` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8061c530() -> u32 {
    let result = call1(0x8016_28C0, 0x258);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_C560usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8061C620` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8061c620(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C770` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_8061c770(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C800` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8061c8a0_8061c800(this: usize) -> u32 {
    let field_250 = u32::from(read_u8(this + 0x250));
    let chosen: u32;
    if field_250 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_C8A0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x250, 1);
            call3(0x800C_93D0, (this + 0xAC) as u32, 0, 0);
            write_u8(this + 0xB8, 0x88);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            let object_24c = read_u32(this + 0x24C) as usize;
            let field_bb_2 = u32::from(read_u8(object_24c + 0xBB));
            write_u8(object_24c + 0xBB, (field_bb_2 & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C980` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_8061c980(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061C9C0` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_8061c9c0(this: usize) -> u32 {
    let field_250 = u32::from(read_u8(this + 0x250));
    if field_250 != 0 {
        let field_251 = u32::from(read_u8(this + 0x251));
        if field_251 != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8061CA30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8061ca30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8061CA40` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8061ca40(this: usize) -> u32 {
    let field_250 = u32::from(read_u8(this + 0x250));
    if field_250 != 0 {
        let field_251 = u32::from(read_u8(this + 0x251));
        if field_251 != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8061CA80` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8061ca80(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Writes fixed values, starting at `+0x252`.
///
/// # Original (untabled)
/// - Address: `0x8061CA90` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_252_8061ca90(this: usize) {
    write_u8(this + 0x252, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061CAA0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_8061caa0(this: usize) -> u32 {
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_4C80u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061CAC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8061cac0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061CAD0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061cad0() {
}

/// Writes fixed values, starting at `+0x252`.
///
/// # Original (untabled)
/// - Address: `0x8061CC30` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_252_8061cc30(this: usize) {
    write_u8(this + 0x252, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061CD20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061cd20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061CDA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061cda0() {
}

/// Writes fixed values, starting at `+0x252`.
///
/// # Original (untabled)
/// - Address: `0x8061CE70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_252_8061ce70(this: usize) {
    write_u8(this + 0x252, 0);
}

/// Stores 3 fields, starting at `+0x252`.
///
/// # Original (untabled)
/// - Address: `0x8061CF20` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_252_8061cf20(this: usize) {
    write_u8(this + 0x252, 0);
    let object_244 = read_u32(this + 0x244) as usize;
    write_u8(this + 0x251, 0);
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061CFA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8061cfa0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061CFB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8061cfb0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061CFD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8061cfd0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x8061CFF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8061cff0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061D010` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8061d010(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8061D020` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8061d020(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8061D030` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8061d030(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8061D040` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8061d040(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8061D050` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8061d050(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061D060` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8061d060(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061D070` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8061d070(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061D080` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8061d080(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061D620` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8061d620(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8061D6B0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8061d6b0() -> u32 {
    let result = call1(0x8016_28C0, 0x260);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_D6E0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061D8E0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_8061d8e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061D970` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_8061da20_8061d970(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_254 = u32::from(read_u8(this + 0x254));
    let chosen: u32;
    if field_254 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_DA20usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x254, 1);
            write_u8(this + 0x255, 0);
            write_u8(this + 0x257, 0);
            call1(0x800B_50F0, stack as u32);
            let object_250 = read_u32(this + 0x250) as usize;
            let local_8 = read_f32(stack);
            write_f32(object_250 + 0x44, local_8);
            let local_c = read_f32(stack + 4);
            write_f32(object_250 + 0x48, local_c);
            call4(0x800C_93D0, (this + 0xAC) as u32, 0, 0, object_250 as u32);
            write_u8(this + 0xB8, 0x13);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061DB00` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_8061db00(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061DB40` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_8061db40(this: usize) -> u32 {
    let field_254 = u32::from(read_u8(this + 0x254));
    if field_254 != 0 {
        let field_255 = u32::from(read_u8(this + 0x255));
        if field_255 != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8061DBB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8061dbb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8061DBC0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8061dbc0(this: usize) -> u32 {
    let field_254 = u32::from(read_u8(this + 0x254));
    if field_254 != 0 {
        let field_255 = u32::from(read_u8(this + 0x255));
        if field_255 != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8061DC00` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8061dc00(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Writes fixed values, starting at `+0x257`.
///
/// # Original (untabled)
/// - Address: `0x8061DC10` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_257_8061dc10(this: usize) {
    write_u8(this + 0x257, 0);
    write_u8(this + 0x258, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061DC20` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8061dc20(this: usize) -> u32 {
    let field_256 = u32::from(read_u8(this + 0x256));
    if field_256 == 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_4E00u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061DC50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8061dc50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x256`.
///
/// # Original (untabled)
/// - Address: `0x8061DC60` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_256_8061dc60(this: usize) {
    write_u8(this + 0x256, 0);
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x8061DEA0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c9380_8061dea0(this: usize) -> u32 {
    write_u8(this + 0x258, 0);
    let result = call2(0x800C_9380, (this + 0xAC) as u32, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061DEC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061dec0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061DED0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8061ded0(this: usize) -> u32 {
    let field_257 = u32::from(read_u8(this + 0x257));
    if field_257 == 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_4E80u32));
    result
}

/// Writes fixed values, starting at `+0x257`.
///
/// # Original (untabled)
/// - Address: `0x8061DF00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_257_8061df00(this: usize) {
    write_u8(this + 0x257, 0);
}

/// Stores 3 fields, starting at `+0x258`.
///
/// # Original (untabled)
/// - Address: `0x8061DFC0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_258_8061dfc0(this: usize) {
    write_u8(this + 0x258, 0);
    let object_244 = read_u32(this + 0x244) as usize;
    write_u8(this + 0x255, 0);
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061E040` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8061e040(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061E050` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8061e050(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061E070` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8061e070(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x8061E090` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8061e090(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061E0B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8061e0b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8061E0C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8061e0c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8061E0D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8061e0d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8061E0E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8061e0e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8061E0F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8061e0f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061E100` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8061e100(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061E110` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8061e110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061E120` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8061e120(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061E550` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8061e550(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8061E5E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8061e5e0() -> u32 {
    let result = call1(0x8016_28C0, 0x2E8);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8061_E610usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8061E6D0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8061e6d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061E820` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_8061e820(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x208) != 0 {
            if arg3.wrapping_add(0x208) != 0 {
                if arg3.wrapping_add(0x220) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x220), 0);
                }
            }
        }
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061E8B0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8061e980_8061e8b0(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    let chosen: u32;
    if field_2d8 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8061_E980usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            call1(0x800C_9500, (this + 0x70) as u32);
            call3(0x800C_93D0, (this + 0x70) as u32, 0, 0);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            write_u8(this + 0x2D8, 1);
            write_u32(this + 0x2C0, 0);
            write_u32(this + 0x2C4, 0);
            write_u8(this + 0x2DB, 0);
            write_u32(this + 0x2C8, 0);
            write_u8(this + 0x2DC, 0);
            write_u32(this + 0x2CC, 0);
            write_u8(this + 0x2DD, 0);
            write_u32(this + 0x2D0, 0);
            write_u8(this + 0x2DE, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061EAC0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_8061eac0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8061EB00` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_8061eb00(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    if field_2d8 != 0 {
        let field_2d9 = u32::from(read_u8(this + 0x2D9));
        if field_2d9 != 0 {
            let object_208 = read_u32(this + 0x208) as usize;
            let method_2 = read_u32(object_208 + 0x10) as usize;
            call1(method_2, (this + 0x208) as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8061EB70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8061eb70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8061EB80` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_8061eb80(this: usize) -> u32 {
    let field_2d8 = u32::from(read_u8(this + 0x2D8));
    if field_2d8 != 0 {
        let field_2d9 = u32::from(read_u8(this + 0x2D9));
        if field_2d9 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x8061EBC0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_8061ebc0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Stores 3 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x8061EEB0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_bb_8061eeb0(this: usize) {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    write_u8(this + 0x2E1, 0);
    write_u8(this + 0x2E2, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061EED0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8061eed0(this: usize) -> u32 {
    let field_2e0 = u32::from(read_u8(this + 0x2E0));
    if field_2e0 == 0 {
        return this as u32;
    }
    write_u8(this + 0x2E0, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_4F00u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061EF00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8061ef00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061EF10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061ef10() {
}

/// Writes fixed values, starting at `+0x2E1`.
///
/// # Original (untabled)
/// - Address: `0x8061F090` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2e1_8061f090(this: usize) {
    write_u8(this + 0x2E1, 0);
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x8061F0A0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9380_8061f0a0(arg3: u32) -> u32 {
    let result = call2(0x800C_9380, arg3.wrapping_add(0x70), 0xC);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061F0B0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8061f0b0(this: usize) -> u32 {
    let field_2e2 = u32::from(read_u8(this + 0x2E2));
    if field_2e2 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_4F80u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x8061F0E0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_8061f0e0(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 0xC);
    result
}

/// Stores 10 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x8061F190` (`d_basesNP`), 136 bytes.
pub unsafe fn copy_into_bb_8061f190(this: usize) {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    let object_2b4 = read_u32(this + 0x2B4) as usize;
    let field_bb_2 = u32::from(read_u8(object_2b4 + 0xBB));
    write_u8(object_2b4 + 0xBB, ((field_bb_2 & 0xFE) | 1) as u8);
    let object_270 = read_u32(this + 0x270) as usize;
    let field_bb_3 = u32::from(read_u8(object_270 + 0xBB));
    write_u8(object_270 + 0xBB, ((field_bb_3 & 0xFE) | 1) as u8);
    let object_274 = read_u32(this + 0x274) as usize;
    let field_bb_4 = u32::from(read_u8(object_274 + 0xBB));
    write_u8(object_274 + 0xBB, ((field_bb_4 & 0xFE) | 1) as u8);
    let object_2bc = read_u32(this + 0x2BC) as usize;
    let field_bb_5 = u32::from(read_u8(object_2bc + 0xBB));
    write_u8(object_2bc + 0xBB, ((field_bb_5 & 0xFE) | 1) as u8);
    let object_2b8 = read_u32(this + 0x2B8) as usize;
    let field_bb_6 = u32::from(read_u8(object_2b8 + 0xBB));
    write_u8(object_2b8 + 0xBB, (field_bb_6 & 0xFE) as u8);
    write_u8(this + 0x2E1, 0);
    write_u8(this + 0x2DF, 0);
    write_u8(this + 0x2E3, 0);
    write_u8(this + 0x2E4, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8061F220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8061f220() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061F230` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8061f230(this: usize) -> u32 {
    let field_2da = u32::from(read_u8(this + 0x2DA));
    if field_2da == 0 {
        return this as u32;
    }
    write_u8(this + 0x2DA, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5000u32));
    result
}

/// Writes fixed values, starting at `+0x2E1`.
///
/// # Original (untabled)
/// - Address: `0x8061F5C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2e1_8061f5c0(this: usize) {
    write_u8(this + 0x2E1, 0);
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x8061F5D0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9380_8061f5d0(arg3: u32) -> u32 {
    let result = call2(0x800C_9380, arg3.wrapping_add(0x70), 2);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061F5E0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8061f5e0(this: usize) -> u32 {
    let field_2e3 = u32::from(read_u8(this + 0x2E3));
    if field_2e3 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5100u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x8061F610` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_8061f610(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 2);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8061F810` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_8061f810(this: usize) -> u32 {
    let field_2e4 = u32::from(read_u8(this + 0x2E4));
    if field_2e4 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5100u32));
    result
}

/// Writes fixed values, starting at `+0x2E1`.
///
/// # Original (untabled)
/// - Address: `0x8061F930` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_2e1_8061f930(this: usize) {
    write_u8(this + 0x2E1, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061F940` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8061f940(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061F9A0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8061f9a0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061F9B0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8061f9b0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061F9D0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8061f9d0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x8061F9F0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8061f9f0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8061FA10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8061fa10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8061FA20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8061fa20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8061FA30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8061fa30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8061FA40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8061fa40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8061FA50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8061fa50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8061FA60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8061fa60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8061FA70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8061fa70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8061FA80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8061fa80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80620310` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80620310(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806203A0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806203a0() -> u32 {
    let result = call1(0x8016_28C0, 0x384);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_03D0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80620490` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80620490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806205E0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_806205e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x208) != 0 {
            if arg3.wrapping_add(0x208) != 0 {
                if arg3.wrapping_add(0x220) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x220), 0);
                }
            }
        }
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806208C0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806208c0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80620900` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_80620900(this: usize) -> u32 {
    let field_378 = u32::from(read_u8(this + 0x378));
    if field_378 != 0 {
        let field_379 = u32::from(read_u8(this + 0x379));
        if field_379 != 0 {
            let object_208 = read_u32(this + 0x208) as usize;
            let method_2 = read_u32(object_208 + 0x10) as usize;
            call1(method_2, (this + 0x208) as u32);
            call1(0x800C_9560, (this + 0x70) as u32);
            let object_78 = read_u32(this + 0x78) as usize;
            let method = read_u32(object_78 + 0x10) as usize;
            call1(method, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80620970` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80620970(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80620980` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80620980(this: usize) -> u32 {
    let field_378 = u32::from(read_u8(this + 0x378));
    if field_378 != 0 {
        let field_379 = u32::from(read_u8(this + 0x379));
        if field_379 != 0 {
            call1(0x8000_6EA0, (this + 0x70) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806209C0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806209c0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Stores 2 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80620D00` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_bb_80620d00(this: usize) {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    write_u8(this + 0x37D, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80620D20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_80620d20(this: usize) -> u32 {
    let field_37c = u32::from(read_u8(this + 0x37C));
    if field_37c == 0 {
        return this as u32;
    }
    write_u8(this + 0x37C, 0);
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5180u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80620D50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80620d50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80620D60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80620d60() {
}

/// Writes fixed values, starting at `+0x37D`.
///
/// # Original (untabled)
/// - Address: `0x80620F20` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_37d_80620f20(this: usize) {
    write_u8(this + 0x37D, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80620F70` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80620f70(this: usize) -> u32 {
    let field_37f = u32::from(read_u8(this + 0x37F));
    if field_37f == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5200u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x80620FA0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_80620fa0(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 0x12);
    result
}

/// Stores 6 fields, starting at `+0xBB`.
///
/// # Original (untabled)
/// - Address: `0x80621050` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_bb_80621050(this: usize) {
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
    write_u8(this + 0x37D, 0);
    write_u8(this + 0x37B, 0);
    write_u8(this + 0x380, 0);
    write_u8(this + 0x381, 0);
    write_u8(this + 0x382, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80621080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80621080() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80621090` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_80621090(this: usize) -> u32 {
    let field_37a = u32::from(read_u8(this + 0x37A));
    if field_37a == 0 {
        return this as u32;
    }
    let field_354 = read_u32(this + 0x354);
    write_u8(this + 0x37A, 0);
    if field_354 == 4 {
        let object_208 = read_u32(this + 0x208) as usize;
        let method_2 = read_u32(object_208 + 0x18) as usize;
        let result = call2(method_2, (this + 0x208) as u32, platform::rel(0x8082_53C0u32));
        return result;
    }
    let object_208_2 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208_2 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5280u32));
    result_2
}

/// Stores 10 fields, starting at `+0x374`.
///
/// # Original (untabled)
/// - Address: `0x806210F0` (`d_basesNP`), 232 bytes.
pub unsafe fn copy_into_374_806210f0(this: usize) -> u32 {
    let field_354 = read_u32(this + 0x354);
    if field_354 == 2 {
        write_u32(this + 0x374, 0);
        let field_358 = read_u32(this + 0x358);
        if field_358 != 0 {
            write_u32(this + 0x374, 1);
        }
        let field_35c = read_u32(this + 0x35C);
        if field_35c != 0 {
            let field_374 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374.wrapping_add(1));
        }
        let field_360 = read_u32(this + 0x360);
        if field_360 != 0 {
            let field_374_2 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374_2.wrapping_add(1));
        }
        let field_364 = read_u32(this + 0x364);
        if field_364 != 0 {
            let field_374_3 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374_3.wrapping_add(1));
        }
        let field_368 = read_u32(this + 0x368);
        if field_368 != 0 {
            let field_374_4 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374_4.wrapping_add(1));
        }
        let field_36c = read_u32(this + 0x36C);
        if field_36c != 0 {
            let field_374_5 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374_5.wrapping_add(1));
        }
        let field_370 = read_u32(this + 0x370);
        if field_370 != 0 {
            let field_374_6 = read_u32(this + 0x374);
            write_u32(this + 0x374, field_374_6.wrapping_add(1));
        }
        let field_374_7 = read_u32(this + 0x374);
        if field_374_7 == 0 {
            write_u32(this + 0x354, 3);
        }
    }
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    object_244 as u32
}

/// Writes fixed values, starting at `+0x37D`.
///
/// # Original (untabled)
/// - Address: `0x806215D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_37d_806215d0(this: usize) {
    write_u8(this + 0x37D, 0);
}

/// Calls `0x800C9380`.
///
/// # Original (untabled)
/// - Address: `0x806215E0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9380_806215e0(arg3: u32) -> u32 {
    let result = call2(0x800C_9380, arg3.wrapping_add(0x70), 2);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806215F0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806215f0(this: usize) -> u32 {
    let field_380 = u32::from(read_u8(this + 0x380));
    if field_380 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5540u32));
    result
}

/// Calls `0x800C9490`.
///
/// # Original (untabled)
/// - Address: `0x80621620` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_800c9490_80621620(arg3: u32) -> u32 {
    let result = call2(0x800C_9490, arg3.wrapping_add(0x70), 2);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806217E0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806217e0(this: usize) -> u32 {
    let field_382 = u32::from(read_u8(this + 0x382));
    if field_382 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5540u32));
    result
}

/// Calls `0x800C9500`.
///
/// # Original (untabled)
/// - Address: `0x80621810` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9500_80621810(arg3: u32) -> u32 {
    let result = call1(0x800C_9500, arg3.wrapping_add(0x70));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80621820` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80621820() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80621830` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80621830(this: usize) -> u32 {
    let field_382 = u32::from(read_u8(this + 0x382));
    if field_382 == 0 {
        return this as u32;
    }
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5540u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80621860` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80621860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806219A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806219a0() {
}

/// Writes fixed values, starting at `+0x37D`.
///
/// # Original (untabled)
/// - Address: `0x80621A50` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_37d_80621a50(this: usize) {
    write_u8(this + 0x37D, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80621B30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80621b30() {
}

/// Writes fixed values, starting at `+0x37E`.
///
/// # Original (untabled)
/// - Address: `0x80621B40` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_37e_80621b40(this: usize) {
    write_u8(this + 0x37E, 0);
    write_u8(this + 0x37D, 1);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80621B60` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_80621b60(this: usize) -> u32 {
    let object_208 = read_u32(this + 0x208) as usize;
    let method = read_u32(object_208 + 0x18) as usize;
    let result = call2(method, (this + 0x208) as u32, platform::rel(0x8082_5440u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80621C60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80621c60() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80621C70` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80621c70(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 0x19, 0);
    result
}

/// Writes fixed values, starting at `+0x37D`.
///
/// # Original (untabled)
/// - Address: `0x80621D10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_37d_80621d10(this: usize) {
    write_u8(this + 0x37D, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80621E40` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80621e40(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80621EA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80621ea0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80621EB0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80621eb0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80621ED0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80621ed0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80621EF0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80621ef0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80621F10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80621f10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80621F20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80621f20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80621F30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80621f30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80621F40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80621f40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80621F50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80621f50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80621F60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80621f60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80621F70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80621f70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80621F80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80621f80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80622D40` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80622d40(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80622DD0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80622dd0() -> u32 {
    let result = call1(0x8016_28C0, 0x274);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_2E00usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80623000` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8015f9f0_80623000(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x20C) != 0 {
            if arg3.wrapping_add(0x20C) != 0 {
                if arg3.wrapping_add(0x224) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x224), 0);
                }
            }
        }
        call2(0x800C_89A0, arg3.wrapping_add(0x74), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80623090` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_80623170_80623090(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_26c = u32::from(read_u8(this + 0x26C));
    let chosen: u32;
    if field_26c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8062_3170usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x80, 0x8C);
            call1(0x800C_9500, (this + 0x74) as u32);
            call3(0x800C_93D0, (this + 0x74) as u32, 0, 0);
            call1(0x800C_9560, (this + 0x74) as u32);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method = read_u32(object_7c + 0x10) as usize;
            call1(method, (this + 0x74) as u32);
            write_u8(this + 0x26D, 0);
            let object_254 = read_u32(this + 0x254) as usize;
            write_u8(this + 0x26C, 1);
            let global = read_f32(platform::rel(0x807C_6EF4usize));
            let field_4c = read_f32(object_254 + 0x4C);
            let field_50 = read_f32(object_254 + 0x50);
            let global_2 = read_f32(platform::rel(0x807C_6EF8usize));
            write_f32(stack, field_4c);
            write_f32(stack + 4, field_50);
            write_f32(this + 0x258, field_4c);
            write_f32(this + 0x25C, (f64::from(global) * f64::from(field_4c)) as f32);
            write_f32(this + 0x260, global_2);
            write_u8(this + 0x270, 0);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806232C0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_806233a0_806232c0(this: usize) -> u32 {
    let field_26c = u32::from(read_u8(this + 0x26C));
    if field_26c != 0 {
        let field_26d = u32::from(read_u8(this + 0x26D));
        if field_26d != 0 {
            let object_20c = read_u32(this + 0x20C) as usize;
            let method_2 = read_u32(object_20c + 0x10) as usize;
            call1(method_2, (this + 0x20C) as u32);
            call1(platform::rel(0x8062_33A0usize), this as u32);
            call1(0x800C_9560, (this + 0x74) as u32);
            let object_7c = read_u32(this + 0x7C) as usize;
            let method = read_u32(object_7c + 0x10) as usize;
            call1(method, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80623340` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80623340(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80623350` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80623350(this: usize) -> u32 {
    let field_26c = u32::from(read_u8(this + 0x26C));
    if field_26c != 0 {
        let field_26d = u32::from(read_u8(this + 0x26D));
        if field_26d != 0 {
            call1(0x8000_6EA0, (this + 0x74) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80623390` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80623390(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x74));
    result
}

/// Stores 4 fields, starting at `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80623420` (`d_basesNP`), 76 bytes.
pub unsafe fn copy_into_2c_80623420(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_254 = read_u32(this + 0x254) as usize;
    let field_258 = read_f32(this + 0x258);
    let field_2c = read_u32(object_254 + 0x2C);
    let field_30 = read_u32(object_254 + 0x30);
    let field_34 = read_u32(object_254 + 0x34);
    write_u32(stack + 4, field_30);
    write_u32(stack + 8, field_34);
    let local_c = read_f32(stack + 4);
    write_f32(object_254 + 0x2C, field_258);
    let local_10 = read_f32(stack + 8);
    write_f32(object_254 + 0x30, local_c);
    write_u32(stack, field_2c);
    write_f32(object_254 + 0x34, local_10);
    write_f32(stack, field_258);
    write_u8(this + 0x270, 0);
    local_c
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80623470` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80623470(this: usize) -> u32 {
    let field_26e = u32::from(read_u8(this + 0x26E));
    if field_26e == 0 {
        return this as u32;
    }
    write_u8(this + 0x26E, 0);
    write_u8(this + 0x26F, 0);
    let object_20c = read_u32(this + 0x20C) as usize;
    let method = read_u32(object_20c + 0x18) as usize;
    let result = call2(method, (this + 0x20C) as u32, platform::rel(0x8082_55C0u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806234B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806234b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806234C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806234c0() {
}

/// Writes fixed values, starting at `+0x264`.
///
/// # Original (untabled)
/// - Address: `0x80623590` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_264_80623590(this: usize) {
    write_u32(this + 0x264, 0);
    write_u32(this + 0x268, 0xFFFF_FFFF);
    write_u8(this + 0x270, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80623680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80623680() {
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x80623690` (`d_basesNP`), 28 bytes.
pub unsafe fn call_800b44d0_80623690(this: usize) -> u32 {
    let field_264 = read_u32(this + 0x264);
    let field_24c = read_u32((((this as u32).wrapping_add(field_264 << 2)).wrapping_add(0x24C)) as usize);
    let result = call3(0x800B_44D0, field_24c, 0, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x806237B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_806237b0() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 0);
    result
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x806237C0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_800c92f0_806237c0(this: usize) -> u32 {
    let field_264 = read_u32(this + 0x264);
    let result = call3(0x800C_92F0, (this + 0x74) as u32, field_264.wrapping_add(3), 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80623840` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80623840() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x80623850` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_80623850(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x74), 7, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806238D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806238d0() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806238E0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806238e0(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80623940` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80623940(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80623950` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80623950(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80623970` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80623970(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80623990` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80623990(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806239B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_806239b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806239C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806239c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806239D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_806239d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806239E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806239e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806239F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806239f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80623A00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80623a00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80623A10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80623a10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80623A20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80623a20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80623FE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80623fe0(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80624070` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80624070() -> u32 {
    let result = call1(0x8016_28C0, 0x260);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_40A0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806242A0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_806242a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80624330` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_80624400_80624330(this: usize) -> u32 {
    let field_254 = u32::from(read_u8(this + 0x254));
    let chosen: u32;
    if field_254 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8062_4400usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x254, 1);
            write_u8(this + 0x255, 0);
            write_u8(this + 0x256, 0);
            write_u8(this + 0x257, 0);
            write_u8(this + 0x258, 1);
            write_u8(this + 0x259, 0);
            write_u8(this + 0x25A, 1);
            write_u32(this + 0x25C, 0);
            write_u8(this + 0xB8, 0x16);
            call5(0x800C_93D0, (this + 0xAC) as u32, 0, 0, 0, 1);
            call3(0x800C_93D0, (this + 0xAC) as u32, 1, 0);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806244E0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_806244e0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80624520` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800c9560_80624520(this: usize) -> u32 {
    let field_254 = u32::from(read_u8(this + 0x254));
    if field_254 != 0 {
        let field_255 = u32::from(read_u8(this + 0x255));
        if field_255 != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80624590` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80624590(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x806245A0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_806245a0(this: usize) -> u32 {
    let field_254 = u32::from(read_u8(this + 0x254));
    if field_254 != 0 {
        let field_255 = u32::from(read_u8(this + 0x255));
        if field_255 != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x806245E0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_806245e0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80624680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80624680() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80624690` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_80624690(this: usize) -> u32 {
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_5748u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806246B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806246b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 2 fields, starting at `+0x256`.
///
/// # Original (untabled)
/// - Address: `0x806246C0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_256_806246c0(this: usize) -> u32 {
    write_u8(this + 0x256, 1);
    let object_244 = read_u32(this + 0x244) as usize;
    let field_bb = u32::from(read_u8(object_244 + 0xBB));
    write_u8(object_244 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
    object_244 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806246E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806246e0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806246F0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_virtual_806246f0(this: usize) -> u32 {
    let field_25c = read_u32(this + 0x25C);
    if field_25c.wrapping_sub(2) > 1 {
        if field_25c.wrapping_sub(4) <= 1 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_4 = read_u32(object_70 + 0x18) as usize;
            let result = call3(method_4, (this + 0x70) as u32, platform::rel(0x8082_5808u32), field_25c);
            return result;
        }
        if field_25c != 1 {
            if field_25c == 6 {
                let object_70_2 = read_u32(this + 0x70) as usize;
                let method_2 = read_u32(object_70_2 + 0x18) as usize;
                let result_2 = call3(method_2, (this + 0x70) as u32, platform::rel(0x8082_5848u32), field_25c);
                return result_2;
            }
            return this as u32;
        }
        let object_70_3 = read_u32(this + 0x70) as usize;
        let method_3 = read_u32(object_70_3 + 0x18) as usize;
        let result_3 = call3(method_3, (this + 0x70) as u32, platform::rel(0x8082_5788u32), field_25c);
        return result_3;
    }
    let object_70_4 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70_4 + 0x18) as usize;
    let result_4 = call3(method, (this + 0x70) as u32, platform::rel(0x8082_57C8u32), field_25c);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80624780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80624780() {
}

/// Writes fixed values, starting at `+0x25C`.
///
/// # Original (untabled)
/// - Address: `0x80624BD0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_25c_80624bd0(this: usize) {
    write_u32(this + 0x25C, 0);
    write_u8(this + 0x256, 0);
}

/// Writes fixed values, starting at `+0x25C`.
///
/// # Original (untabled)
/// - Address: `0x80624CF0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_25c_80624cf0(this: usize) {
    write_u32(this + 0x25C, 0);
    write_u8(this + 0x255, 0);
    write_u8(this + 0x256, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80624D10` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80624d10(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80624D70` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80624d70(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80624D80` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80624d80(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80624DA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80624da0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80624DC0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80624dc0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80624DE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80624de0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80624DF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80624df0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80624E00` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80624e00(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80624E10` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80624e10(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80624E20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80624e20(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80624E30` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80624e30(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80624E40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_80624e40(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80624E50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80624e50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806253F0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806253f0(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80625480` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80625480() -> u32 {
    let result = call1(0x8016_28C0, 0x28C);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_54B0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806256B0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_806256b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80625740` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_806257e0_80625740(this: usize) -> u32 {
    let field_27c = u32::from(read_u8(this + 0x27C));
    let chosen: u32;
    if field_27c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8062_57E0usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x27C, 1);
            write_u8(this + 0x27D, 0);
            write_u8(this + 0x27E, 0);
            write_u8(this + 0x27F, 0);
            write_u8(this + 0x280, 0);
            call1(platform::rel(0x8062_58D0usize), this as u32);
            call1(platform::rel(0x8062_5970usize), this as u32);
            write_u8(this + 0xB8, 0x14);
            let object_244 = read_u32(this + 0x244) as usize;
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_u8(object_244 + 0xBB, (field_bb & 0xFE) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80625990` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80625990(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806259D0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_80625970_806259d0(this: usize) -> u32 {
    let field_280 = u32::from(read_u8(this + 0x280));
    if field_280 != 0 {
        write_u8(this + 0x280, 0);
        call1(platform::rel(0x8062_5970usize), this as u32);
    }
    let field_27c = u32::from(read_u8(this + 0x27C));
    if field_27c != 0 {
        let field_27d = u32::from(read_u8(this + 0x27D));
        if field_27d != 0 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80625A60` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80625a60(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80625A70` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80625a70(this: usize) -> u32 {
    let field_27c = u32::from(read_u8(this + 0x27C));
    if field_27c != 0 {
        let field_27d = u32::from(read_u8(this + 0x27D));
        if field_27d != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80625AB0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80625ab0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Calls `0x800C93D0`.
///
/// # Original (untabled)
/// - Address: `0x80625BA0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c93d0_80625ba0(arg3: u32) -> u32 {
    let result = call3(0x800C_93D0, arg3.wrapping_add(0xAC), 0, 0);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80625BB0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_slot_18_80625bb0(this: usize) -> u32 {
    write_u8(this + 0x27E, 0);
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_58C8u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80625BD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80625bd0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80625BE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80625be0() {
}

/// Writes fixed values, starting at `+0x27F`.
///
/// # Original (untabled)
/// - Address: `0x80625CD0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_27f_80625cd0(this: usize) {
    write_u8(this + 0x27F, 0);
}

/// Writes fixed values, starting at `+0x284`.
///
/// # Original (untabled)
/// - Address: `0x80625CE0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_284_80625ce0(this: usize) {
    write_u32(this + 0x284, 0);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80625CF0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_virtual_80625cf0(this: usize) -> u32 {
    let field_284 = read_u32(this + 0x284);
    if field_284 != 1 {
        if field_284 == 2 {
            let object_70 = read_u32(this + 0x70) as usize;
            let method_4 = read_u32(object_70 + 0x18) as usize;
            let result = call2(method_4, (this + 0x70) as u32, platform::rel(0x8082_5948u32));
            return result;
        }
        if field_284 == 3 {
            let object_70_2 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70_2 + 0x18) as usize;
            let result_2 = call2(method_2, (this + 0x70) as u32, platform::rel(0x8082_5988u32));
            return result_2;
        }
        if field_284 == 4 {
            let object_70_3 = read_u32(this + 0x70) as usize;
            let method_3 = read_u32(object_70_3 + 0x18) as usize;
            let result_3 = call2(method_3, (this + 0x70) as u32, platform::rel(0x8082_59C8u32));
            return result_3;
        }
        return this as u32;
    }
    let object_70_4 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70_4 + 0x18) as usize;
    let result_4 = call2(method, (this + 0x70) as u32, platform::rel(0x8082_5948u32));
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80625D80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80625d80() {
}

/// Writes fixed values, starting at `+0x27F`.
///
/// # Original (untabled)
/// - Address: `0x80625FA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_27f_80625fa0(this: usize) {
    write_u8(this + 0x27F, 0);
}

/// Writes fixed values, starting at `+0x27E`.
///
/// # Original (untabled)
/// - Address: `0x80626050` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_27e_80626050(this: usize) {
    write_u8(this + 0x27E, 1);
    write_u8(this + 0x27D, 0);
    write_u8(this + 0x27F, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80626070` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80626070(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806260D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806260d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806260E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_806260e0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80626100` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80626100(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80626120` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80626120(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80626140` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80626140(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80626150` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80626150(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80626160` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80626160(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80626170` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80626170(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80626180` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_80626180(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80626190` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_80626190(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806261A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806261a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806261B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806261b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80626750` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80626750(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806267E0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806267e0() -> u32 {
    let result = call1(0x8016_28C0, 0x2A0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_6810usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80626A10` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800c89a0_80626a10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0xAC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x70) != 0 {
            if arg3.wrapping_add(0x70) != 0 {
                if arg3.wrapping_add(0x88) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x88), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80626AA0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80626b80_80626aa0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_278 = u32::from(read_u8(this + 0x278));
    let chosen: u32;
    if field_278 != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8062_6B80usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x278, 1);
            write_u8(this + 0x279, 0);
            write_u8(this + 0x27A, 0);
            write_u8(this + 0x27B, 0);
            write_u32(this + 0x27C, 8);
            write_u32(this + 0x280, 8);
            write_u32(this + 0x284, 0);
            write_u32(this + 0x290, 0);
            call4(0x800C_93D0, (this + 0xAC) as u32, 0, 0, 0);
            write_u8(this + 0xB8, 0x15);
            let object_244 = read_u32(this + 0x244) as usize;
            let global = read_f32(platform::rel(0x807C_6F88usize));
            let field_bb = u32::from(read_u8(object_244 + 0xBB));
            write_f32(stack, global);
            write_u8(object_244 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            let object_244_2 = read_u32(this + 0x244) as usize;
            write_f32(stack + 4, global);
            write_f32(object_244_2 + 0x44, global);
            write_f32(object_244_2 + 0x48, global);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call2(method, (this + 0xAC) as u32, object_244_2 as u32);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80626C90` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80626c90(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80626CD0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_80626db0_80626cd0(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    if field_278 != 0 {
        let field_279 = u32::from(read_u8(this + 0x279));
        if field_279 != 0 {
            call1(platform::rel(0x8062_6DB0usize), this as u32);
            let object_70 = read_u32(this + 0x70) as usize;
            let method_2 = read_u32(object_70 + 0x10) as usize;
            call1(method_2, (this + 0x70) as u32);
            call1(0x800C_9560, (this + 0xAC) as u32);
            let object_b4 = read_u32(this + 0xB4) as usize;
            let method = read_u32(object_b4 + 0x10) as usize;
            call1(method, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80626D50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80626d50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x80626D60` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80006ea0_80626d60(this: usize) -> u32 {
    let field_278 = u32::from(read_u8(this + 0x278));
    if field_278 != 0 {
        let field_279 = u32::from(read_u8(this + 0x279));
        if field_279 != 0 {
            call1(0x8000_6EA0, (this + 0xAC) as u32);
        }
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80626DA0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80626da0(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0xAC));
    result
}

/// Writes fixed values, starting at `+0x27C`.
///
/// # Original (untabled)
/// - Address: `0x806272D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_27c_806272d0(this: usize) {
    write_u32(this + 0x27C, 8);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806272E0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_806272e0(this: usize) -> u32 {
    let field_280 = read_u32(this + 0x280);
    if field_280 == 8 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8082_5A48u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80627310` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80627310(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Stores 3 fields, starting at `+0x27C`.
///
/// # Original (untabled)
/// - Address: `0x80627320` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_27c_80627320(this: usize) {
    let field_294 = read_u32(this + 0x294);
    let field_280 = read_u32(this + 0x280);
    let field_290 = read_u32(this + 0x290);
    write_u32(this + 0x27C, field_280);
    write_u32(this + 0x280, 8);
    if field_290 == field_294 {
        return;
    }
    write_u32(this + 0x290, field_294);
}

/// Writes fixed values, starting at `+0x27B`.
///
/// # Original (untabled)
/// - Address: `0x80627480` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_27b_80627480(this: usize) {
    write_u8(this + 0x27B, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80627490` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_80627490(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806274F0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_806274f0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80627500` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80627500(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x80627520` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80627520(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x80627540` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80627540(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80627560` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80627560(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80627570` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80627570(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80627580` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80627580(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x80627590` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_80627590(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806275A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806275a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806275B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806275b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806275C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806275c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806275D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806275d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80627880` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80627880(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80627910` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80627910() -> u32 {
    let result = call1(0x8016_28C0, 0x210);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_7940usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80627990` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_800c89a0_80627990(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x80627A80`.
///
/// # Original (untabled)
/// - Address: `0x80627A00` (`d_basesNP`), 120 bytes.
pub unsafe fn call_80627a80_80627a00(this: usize) -> u32 {
    let field_20c = u32::from(read_u8(this + 0x20C));
    let chosen: u32;
    if field_20c != 0 {
        chosen = 1;
    } else {
        let result = call1(platform::rel(0x8062_7A80usize), this as u32);
        let chosen_2: u32;
        if result == 0 {
            chosen_2 = 0;
        } else {
            write_u8(this + 0x20C, 1);
            let object_208 = read_u32(this + 0x208) as usize;
            write_u8(this + 0x7C, 0x8B);
            let field_bb = u32::from(read_u8(object_208 + 0xBB));
            write_u8(object_208 + 0xBB, ((field_bb & 0xFE) | 1) as u8);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80627B40` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_80627b40(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80627B80` (`d_basesNP`), 64 bytes.
pub unsafe fn call_slot_10_80627b80(this: usize) -> u32 {
    let field_20c = u32::from(read_u8(this + 0x20C));
    if field_20c != 0 {
        let object_78 = read_u32(this + 0x78) as usize;
        let method = read_u32(object_78 + 0x10) as usize;
        call1(method, (this + 0x70) as u32);
    }
    1
}

/// Calls `0x800C9930`.
///
/// # Original (untabled)
/// - Address: `0x80627C00` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c9930_80627c00(arg3: u32) -> u32 {
    let result = call1(0x800C_9930, arg3.wrapping_add(0x70));
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80627C10` (`d_basesNP`), 48 bytes.
pub unsafe fn create_80627c10() -> u32 {
    let result = call1(0x8016_28C0, 0xAC0);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_7C40usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80627D30` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80627d30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80627E80` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80006af0_80627e80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8000_6AF0, arg3.wrapping_add(0xE4), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x74) != 0 {
            if arg3.wrapping_add(0x74) != 0 {
                if arg3.wrapping_add(0x8C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x8C), 0);
                }
            }
        }
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80627F10` (`d_basesNP`), 980 bytes.
pub unsafe fn step_through_80006be0_80627f10(this: usize, arg4: u32, arg5: u32, arg6: u32, arg7: u32, arg8: u32, arg9: u32) -> u32 {
    let field_a7c = u32::from(read_u8(this + 0xA7C));
    let chosen: u32;
    if field_a7c != 0 {
        chosen = 1;
    } else {
        let field_b0 = read_u32(this + 0xB0);
        let chosen_2: u32;
        if field_b0 == 0 {
            chosen_2 = 0;
        } else {
            let field_b4 = read_u32(this + 0xB4);
            let chosen_3: u32;
            if field_b4 == 0 {
                chosen_3 = 0;
            } else {
                let field_b8 = read_u32(this + 0xB8);
                let chosen_4: u32;
                if field_b8 == 0 {
                    chosen_4 = 0;
                } else {
                    let field_bc = read_u32(this + 0xBC);
                    let chosen_5: u32;
                    if field_bc == 0 {
                        chosen_5 = 0;
                    } else {
                        let field_c0 = read_u32(this + 0xC0);
                        let chosen_6: u32;
                        if field_c0 == 0 {
                            chosen_6 = 0;
                        } else {
                            let field_c4 = read_u32(this + 0xC4);
                            let chosen_7: u32;
                            if field_c4 == 0 {
                                chosen_7 = 0;
                            } else {
                                let field_c8 = read_u32(this + 0xC8);
                                let chosen_8: u32;
                                if field_c8 == 0 {
                                    chosen_8 = 0;
                                } else {
                                    let field_cc = read_u32(this + 0xCC);
                                    let chosen_9: u32;
                                    if field_cc == 0 {
                                        chosen_9 = 0;
                                    } else {
                                        let field_d0 = read_u32(this + 0xD0);
                                        let chosen_10: u32;
                                        if field_d0 == 0 {
                                            chosen_10 = 0;
                                        } else {
                                            let field_d4 = read_u32(this + 0xD4);
                                            let chosen_11: u32;
                                            if field_d4 == 0 {
                                                chosen_11 = 0;
                                            } else {
                                                let field_d8 = read_u32(this + 0xD8);
                                                let chosen_12: u32;
                                                if field_d8 == 0 {
                                                    chosen_12 = 0;
                                                } else {
                                                    let field_dc = read_u32(this + 0xDC);
                                                    let chosen_13: u32;
                                                    if field_dc == 0 {
                                                        chosen_13 = 0;
                                                    } else {
                                                        let field_e0 = read_u32(this + 0xE0);
                                                        let chosen_14: u32;
                                                        if field_e0 == 0 {
                                                            chosen_14 = 0;
                                                        } else {
                                                            let field_a80 = u32::from(read_u8(this + 0xA80));
                                                            let chosen_15: u32;
                                                            let chosen_16: u32;
                                                            let chosen_17: u32;
                                                            let chosen_18: u32;
                                                            let chosen_19: u32;
                                                            if field_a80 == 0 {
                                                                let result = call2(0x8000_6BE0, (this + 0xE4) as u32, platform::rel(0x807D_B580u32));
                                                                if result == 0 {
                                                                    return 0;
                                                                }
                                                                let object_b4 = read_u32(this + 0xB4) as usize;
                                                                write_u32(object_b4 + 0x130, (this + 0xE4) as u32);
                                                                let object_b4_2 = read_u32(this + 0xB4) as usize;
                                                                write_u32(object_b4_2 + 0x29C, 0);
                                                                let object_b8 = read_u32(this + 0xB8) as usize;
                                                                write_u32(object_b8 + 0x130, (this + 0xE4) as u32);
                                                                let object_b8_2 = read_u32(this + 0xB8) as usize;
                                                                write_u32(object_b8_2 + 0x29C, 1);
                                                                let object_bc = read_u32(this + 0xBC) as usize;
                                                                write_u32(object_bc + 0x130, (this + 0xE4) as u32);
                                                                let object_bc_2 = read_u32(this + 0xBC) as usize;
                                                                write_u32(object_bc_2 + 0x29C, 2);
                                                                let object_c0 = read_u32(this + 0xC0) as usize;
                                                                write_u32(object_c0 + 0x130, (this + 0xE4) as u32);
                                                                let object_c0_2 = read_u32(this + 0xC0) as usize;
                                                                write_u32(object_c0_2 + 0x29C, 3);
                                                                let object_c4 = read_u32(this + 0xC4) as usize;
                                                                write_u32(object_c4 + 0x130, (this + 0xE4) as u32);
                                                                let object_c4_2 = read_u32(this + 0xC4) as usize;
                                                                write_u32(object_c4_2 + 0x29C, 4);
                                                                let object_c8 = read_u32(this + 0xC8) as usize;
                                                                write_u32(object_c8 + 0x130, (this + 0xE4) as u32);
                                                                let object_c8_2 = read_u32(this + 0xC8) as usize;
                                                                write_u32(object_c8_2 + 0x29C, 5);
                                                                let object_cc = read_u32(this + 0xCC) as usize;
                                                                write_u32(object_cc + 0x130, (this + 0xE4) as u32);
                                                                let object_cc_2 = read_u32(this + 0xCC) as usize;
                                                                write_u32(object_cc_2 + 0x29C, 6);
                                                                let object_d0 = read_u32(this + 0xD0) as usize;
                                                                write_u32(object_d0 + 0x130, (this + 0xE4) as u32);
                                                                let object_d0_2 = read_u32(this + 0xD0) as usize;
                                                                write_u32(object_d0_2 + 0x29C, 7);
                                                                let object_d4 = read_u32(this + 0xD4) as usize;
                                                                write_u32(object_d4 + 0x130, (this + 0xE4) as u32);
                                                                let object_d4_2 = read_u32(this + 0xD4) as usize;
                                                                write_u32(object_d4_2 + 0x29C, 8);
                                                                let object_d8 = read_u32(this + 0xD8) as usize;
                                                                write_u32(object_d8 + 0x130, (this + 0xE4) as u32);
                                                                let object_d8_2 = read_u32(this + 0xD8) as usize;
                                                                write_u32(object_d8_2 + 0x29C, 9);
                                                                write_u8(this + 0xA80, 1);
                                                                chosen_15 = 8;
                                                                chosen_16 = 7;
                                                                chosen_17 = 6;
                                                                chosen_18 = (this + 0xE4) as u32;
                                                                chosen_19 = 5;
                                                            } else {
                                                                chosen_15 = arg5;
                                                                chosen_16 = arg6;
                                                                chosen_17 = arg7;
                                                                chosen_18 = arg8;
                                                                chosen_19 = arg9;
                                                            }
                                                            let object_b0 = read_u32(this + 0xB0) as usize;
                                                            let field_27c = u32::from(read_u8(object_b0 + 0x27C));
                                                            let chosen_20: u32;
                                                            if field_27c == 0 {
                                                                chosen_20 = 0;
                                                            } else {
                                                                let object_b4_3 = read_u32(this + 0xB4) as usize;
                                                                let field_278 = u32::from(read_u8(object_b4_3 + 0x278));
                                                                let chosen_21: u32;
                                                                if field_278 == 0 {
                                                                    chosen_21 = 0;
                                                                } else {
                                                                    let object_b8_3 = read_u32(this + 0xB8) as usize;
                                                                    let field_278_2 = u32::from(read_u8(object_b8_3 + 0x278));
                                                                    let chosen_22: u32;
                                                                    if field_278_2 == 0 {
                                                                        chosen_22 = 0;
                                                                    } else {
                                                                        let object_bc_3 = read_u32(this + 0xBC) as usize;
                                                                        let field_278_3 = u32::from(read_u8(object_bc_3 + 0x278));
                                                                        let chosen_23: u32;
                                                                        if field_278_3 == 0 {
                                                                            chosen_23 = 0;
                                                                        } else {
                                                                            let object_c0_3 = read_u32(this + 0xC0) as usize;
                                                                            let field_278_4 = u32::from(read_u8(object_c0_3 + 0x278));
                                                                            let chosen_24: u32;
                                                                            if field_278_4 == 0 {
                                                                                chosen_24 = 0;
                                                                            } else {
                                                                                let object_c4_3 = read_u32(this + 0xC4) as usize;
                                                                                let field_278_5 = u32::from(read_u8(object_c4_3 + 0x278));
                                                                                let chosen_25: u32;
                                                                                if field_278_5 == 0 {
                                                                                    chosen_25 = 0;
                                                                                } else {
                                                                                    let object_c8_3 = read_u32(this + 0xC8) as usize;
                                                                                    let field_278_6 = u32::from(read_u8(object_c8_3 + 0x278));
                                                                                    let chosen_26: u32;
                                                                                    if field_278_6 == 0 {
                                                                                        chosen_26 = 0;
                                                                                    } else {
                                                                                        let object_cc_3 = read_u32(this + 0xCC) as usize;
                                                                                        let field_278_7 = u32::from(read_u8(object_cc_3 + 0x278));
                                                                                        let chosen_27: u32;
                                                                                        if field_278_7 == 0 {
                                                                                            chosen_27 = 0;
                                                                                        } else {
                                                                                            let object_d0_3 = read_u32(this + 0xD0) as usize;
                                                                                            let field_278_8 = u32::from(read_u8(object_d0_3 + 0x278));
                                                                                            let chosen_28: u32;
                                                                                            if field_278_8 == 0 {
                                                                                                chosen_28 = 0;
                                                                                            } else {
                                                                                                let object_d4_3 = read_u32(this + 0xD4) as usize;
                                                                                                let field_278_9 = u32::from(read_u8(object_d4_3 + 0x278));
                                                                                                let chosen_29: u32;
                                                                                                if field_278_9 == 0 {
                                                                                                    chosen_29 = 0;
                                                                                                } else {
                                                                                                    let object_d8_3 = read_u32(this + 0xD8) as usize;
                                                                                                    let field_278_10 = u32::from(read_u8(object_d8_3 + 0x278));
                                                                                                    let chosen_30: u32;
                                                                                                    if field_278_10 == 0 {
                                                                                                        chosen_30 = 0;
                                                                                                    } else {
                                                                                                        let object_dc = read_u32(this + 0xDC) as usize;
                                                                                                        let field_254 = u32::from(read_u8(object_dc + 0x254));
                                                                                                        let chosen_31: u32;
                                                                                                        if field_254 == 0 {
                                                                                                            chosen_31 = 0;
                                                                                                        } else {
                                                                                                            let object_e0 = read_u32(this + 0xE0) as usize;
                                                                                                            let field_294 = u32::from(read_u8(object_e0 + 0x294));
                                                                                                            let chosen_32: u32;
                                                                                                            if field_294 == 0 {
                                                                                                                chosen_32 = 0;
                                                                                                            } else {
                                                                                                                let pointer = read_u32(0x8042_9F7C) as usize;
                                                                                                                write_u8(this + 0xA7C, 1);
                                                                                                                write_u8(this + 0xA7D, 0);
                                                                                                                write_u8(this + 0xA7E, 0);
                                                                                                                write_u32(this + 0xA78, 0);
                                                                                                                let field_aec = read_u32(pointer + 0xAEC);
                                                                                                                write_u32(this + 0xA88, field_aec);
                                                                                                                write_u32(this + 0xA8C, 0);
                                                                                                                let field_af0 = read_u32(pointer + 0xAF0);
                                                                                                                write_u32(this + 0xA90, field_af0);
                                                                                                                call7(platform::rel(0x8062_8790usize), this as u32, pointer as u32, chosen_15, chosen_16, chosen_17, chosen_18, chosen_19);
                                                                                                                call1(platform::rel(0x8062_8810usize), this as u32);
                                                                                                                call1(platform::rel(0x8062_88B0usize), this as u32);
                                                                                                                write_u8(this + 0xABC, 0);
                                                                                                                chosen_32 = 1;
                                                                                                            }
                                                                                                            chosen_31 = chosen_32;
                                                                                                        }
                                                                                                        chosen_30 = chosen_31;
                                                                                                    }
                                                                                                    chosen_29 = chosen_30;
                                                                                                }
                                                                                                chosen_28 = chosen_29;
                                                                                            }
                                                                                            chosen_27 = chosen_28;
                                                                                        }
                                                                                        chosen_26 = chosen_27;
                                                                                    }
                                                                                    chosen_25 = chosen_26;
                                                                                }
                                                                                chosen_24 = chosen_25;
                                                                            }
                                                                            chosen_23 = chosen_24;
                                                                        }
                                                                        chosen_22 = chosen_23;
                                                                    }
                                                                    chosen_21 = chosen_22;
                                                                }
                                                                chosen_20 = chosen_21;
                                                            }
                                                            chosen_14 = chosen_20;
                                                        }
                                                        chosen_13 = chosen_14;
                                                    }
                                                    chosen_12 = chosen_13;
                                                }
                                                chosen_11 = chosen_12;
                                            }
                                            chosen_10 = chosen_11;
                                        }
                                        chosen_9 = chosen_10;
                                    }
                                    chosen_8 = chosen_9;
                                }
                                chosen_7 = chosen_8;
                            }
                            chosen_6 = chosen_7;
                        }
                        chosen_5 = chosen_6;
                    }
                    chosen_4 = chosen_5;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806282F0` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_8006c5c0_806282f0(this: usize) -> u32 {
    let result = call1(0x8006_C5C0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        let chosen_2: u32;
        if result_2 != 0 {
            chosen_2 = 0;
        } else {
            let result_3 = call1(0x800B_3B50, 0xFFFF_FFFF);
            let chosen_3: u32;
            if result_3 != 0 {
                write_u8(this + 0xA82, 1);
                chosen_3 = 0;
            } else {
                let field_a81 = u32::from(read_u8(this + 0xA81));
                if field_a81 != 0 {
                    let field_a82 = u32::from(read_u8(this + 0xA82));
                    if field_a82 != 0 {
                        let field_a90 = read_u32(this + 0xA90);
                        write_u8(this + 0xA82, 0);
                        let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
                        let field_25c = read_u32(object_b4 + 0x25C);
                        call3(0x800B_44D0, field_25c, 0, 0);
                    }
                }
                chosen_3 = 1;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806283B0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_80628450_806283b0(this: usize) -> u32 {
    let field_a7c = u32::from(read_u8(this + 0xA7C));
    if field_a7c != 0 {
        call1(platform::rel(0x8062_8450usize), this as u32);
        let object_74 = read_u32(this + 0x74) as usize;
        let method = read_u32(object_74 + 0x10) as usize;
        call1(method, (this + 0x74) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80628400` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80628400(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80628410` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80628410() -> u32 {
    1
}

/// Calls `0x80006BF0`.
///
/// # Original (untabled)
/// - Address: `0x80628420` (`d_basesNP`), 48 bytes.
pub unsafe fn forward_to_80006bf0_80628420(arg3: u32) -> u32 {
    let result = call1(0x8000_6BF0, arg3.wrapping_add(0xE4));
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Stores 2 fields, starting at `+0xA90`.
///
/// # Original (untabled)
/// - Address: `0x806289A0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_a90_806289a0(this: usize) {
    let pointer = read_u32(0x8042_9F7C) as usize;
    let field_af0 = read_u32(pointer + 0xAF0);
    write_u32(this + 0xA90, field_af0);
    write_u32(this + 0xA94, 0xFFFF_FFFF);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806289C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_806289c0(this: usize) -> u32 {
    let field_a7e = u32::from(read_u8(this + 0xA7E));
    if field_a7e == 0 {
        return this as u32;
    }
    write_u8(this + 0xA7E, 0);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5AE0u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806289F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_806289f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0xA81`.
///
/// # Original (untabled)
/// - Address: `0x80628F10` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_a81_80628f10(this: usize) {
    write_u8(this + 0xA81, 0);
    write_u8(this + 0xA82, 0);
}

/// Stores to `+0xAB4`.
///
/// # Original (untabled)
/// - Address: `0x806293E0` (`d_basesNP`), 16 bytes.
pub unsafe fn set_ab4_806293e0(this: usize) {
    let global = read_u32(platform::rel(0x807C_7A14usize));
    write_u32(this + 0xAB4, global);
}

/// Writes fixed values, starting at `+0x280`.
///
/// # Original (untabled)
/// - Address: `0x806293F0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_280_806293f0(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    write_u32(object_b4 + 0x280, 2);
    object_b4 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629410` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80629410(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    let field_27b = u32::from(read_u8(object_b4 + 0x27B));
    if field_27b != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5BE0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629450` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629450() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806294E0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_806294e0(this: usize) -> u32 {
    let object_e0 = read_u32(this + 0xE0) as usize;
    let field_297 = u32::from(read_u8(object_e0 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5C20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629510` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629510() {
}

/// Writes fixed values, starting at `+0xA9C`.
///
/// # Original (untabled)
/// - Address: `0x80629520` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_a9c_80629520(this: usize) {
    write_u32(this + 0xA9C, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629690() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629760` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629760() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806297F0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80628740_806297f0(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    let field_27f = u32::from(read_u8(object_b0 + 0x27F));
    if field_27f != 0 {
        return this as u32;
    }
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    let field_27b = u32::from(read_u8(object_b4 + 0x27B));
    if field_27b != 0 {
        return this as u32;
    }
    let field_aa0 = read_u32(this + 0xAA0);
    if field_aa0 != 0 {
        write_u32(this + 0xAA0, field_aa0.wrapping_sub(1));
        return this as u32;
    }
    let field_a98 = read_u32(this + 0xA98);
    write_u32(this + 0xAA0, 5);
    if field_a98 != 0 {
        let result = call2(platform::rel(0x8062_8740usize), this as u32, 5);
        return result;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5CE0u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629870() {
}

/// Writes fixed values, starting at `+0xAA4`.
///
/// # Original (untabled)
/// - Address: `0x80629880` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_aa4_80629880(this: usize) {
    write_u32(this + 0xAA4, 0x1E);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629890` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80629890(this: usize) -> u32 {
    let field_aa4 = read_u32(this + 0xAA4);
    if field_aa4 != 0 {
        write_u32(this + 0xAA4, field_aa4.wrapping_sub(1));
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5D20u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806298D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806298d0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629940` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80629940(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    let field_27b = u32::from(read_u8(object_b4 + 0x27B));
    if field_27b != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5D60u32));
    result
}

/// Writes fixed values, starting at `+0xAA8`.
///
/// # Original (untabled)
/// - Address: `0x806299C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_aa8_806299c0(this: usize) {
    write_u32(this + 0xAA8, 0xF);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806299D0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_806299d0(this: usize) -> u32 {
    let field_aa8 = read_u32(this + 0xAA8);
    if field_aa8 != 0 {
        write_u32(this + 0xAA8, field_aa8.wrapping_sub(1));
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5DA0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629A10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629a10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629A20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629a20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629B30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629b30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629B40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629b40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629b50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629B60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629b60() {
}

/// Writes fixed values, starting at `+0xA94`.
///
/// # Original (untabled)
/// - Address: `0x80629B70` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_a94_80629b70(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    write_u32(this + 0xA94, 0xFFFF_FFFF);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    write_u32(object_b4 + 0x280, 5);
    object_b4 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629BA0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80629ba0(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    let field_27b = u32::from(read_u8(object_b4 + 0x27B));
    if field_27b != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5E60u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629BE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629be0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629D80` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_18_80629d80(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    let field_27f = u32::from(read_u8(object_b0 + 0x27F));
    if field_27f != 0 {
        return this as u32;
    }
    let object_dc = read_u32(this + 0xDC) as usize;
    let field_256 = u32::from(read_u8(object_dc + 0x256));
    if field_256 != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5EA0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629F30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629f30() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80629F40` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_18_80629f40(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    let field_27f = u32::from(read_u8(object_b0 + 0x27F));
    if field_27f != 0 {
        return this as u32;
    }
    let field_a90 = read_u32(this + 0xA90);
    write_u32(this + 0xA94, field_a90);
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5B60u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80629F80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80629f80() {
}

/// Writes fixed values, starting at `+0x280`.
///
/// # Original (untabled)
/// - Address: `0x80629F90` (`d_basesNP`), 60 bytes.
pub unsafe fn reset_280_80629f90(this: usize) -> u32 {
    let field_a94 = read_u32(this + 0xA94);
    if (field_a94 as i32) >= 0 {
        let object_b4 = read_u32((((this as u32).wrapping_add(field_a94 << 2)).wrapping_add(0xB4)) as usize) as usize;
        write_u32(object_b4 + 0x280, 5);
    }
    let field_a90 = read_u32(this + 0xA90);
    let object_b4_2 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    write_u32(object_b4_2 + 0x280, 0);
    object_b4_2 as u32
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80629FD0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_virtual_80629fd0(this: usize) -> u32 {
    let field_a90 = read_u32(this + 0xA90);
    let object_b4 = read_u32((((this as u32).wrapping_add(field_a90 << 2)).wrapping_add(0xB4)) as usize) as usize;
    let field_27b = u32::from(read_u8(object_b4 + 0x27B));
    if field_27b != 0 {
        return this as u32;
    }
    let field_ab8 = read_u32(this + 0xAB8);
    write_u32(this + 0xA94, field_a90);
    if field_ab8 != 0 {
        let object_74 = read_u32(this + 0x74) as usize;
        let method = read_u32(object_74 + 0x18) as usize;
        let result = call3(method, (this + 0x74) as u32, platform::rel(0x8082_5B60u32), field_a90);
        return result;
    }
    let object_74_2 = read_u32(this + 0x74) as usize;
    let method_2 = read_u32(object_74_2 + 0x18) as usize;
    let result_2 = call3(method_2, (this + 0x74) as u32, platform::rel(0x8082_5B20u32), field_a90);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062A030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062a030() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8062A0B0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_18_8062a0b0(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    let field_27d = u32::from(read_u8(object_b0 + 0x27D));
    if field_27d != 0 {
        return this as u32;
    }
    let object_74 = read_u32(this + 0x74) as usize;
    let method = read_u32(object_74 + 0x18) as usize;
    let result = call2(method, (this + 0x74) as u32, platform::rel(0x8082_5AA0u32));
    result
}

/// Calls `0x80720A10`.
///
/// # Original (untabled)
/// - Address: `0x8062A0E0` (`d_basesNP`), 12 bytes.
pub unsafe fn call_80720a10_8062a0e0() -> u32 {
    let global = read_u32(platform::rel(0x8083_01F8usize));
    let result = call1(platform::rel(0x8072_0A10usize), global);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8062A0F0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8062a0f0(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8062A150` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8062a150(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8062A160` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8062a160(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8062A180` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8062a180(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x8062A1A0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8062a1a0(this: usize) -> u32 {
    let object_8 = read_u32(this + 8) as usize;
    let field_4 = read_u32(this + 4);
    let vtable = read_u32(object_8) as usize;
    let method = read_u32(vtable + 0x30) as usize;
    let result = call2(method, object_8 as u32, field_4);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8062A1C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8062a1c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8062A1D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8062a1d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8062A1E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8062a1e0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8062A1F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8062a1f0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8062A200` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8062a200(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8062A210` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8062a210(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8062A220` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8062a220(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8062A230` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8062a230(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8062B190` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8062b190() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807D_B550u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062B210` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8062b210(this: usize, arg4: u32) -> u32 {
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result_2 = call1(method, this as u32);
    let result_3 = call2(0x802E_1C40, result_2, 0x3A);
    let result_4 = call2(0x802E_1AB4, result_3.wrapping_add(1), chosen);
    let chosen_2: u32;
    if result_4 == 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8062B2A0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8062b2a0() -> u32 {
    let result = call1(0x8016_28C0, 0x524);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8062_B2D0usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8062B3E0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8062b3e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062B530` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8015f9f0_8062b530(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x32C) != 0 {
            if arg3.wrapping_add(0x32C) != 0 {
                if arg3.wrapping_add(0x344) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x344), 0);
                }
            }
        }
        call2(0x8000_6AF0, arg3.wrapping_add(0x208), 0xFFFF_FFFF);
        call2(0x800C_89A0, arg3.wrapping_add(0x70), 0xFFFF_FFFF);
        call2(0x8006_C490, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062BBA0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8006c5c0_8062bba0(arg3: u32) -> u32 {
    let result = call1(0x8006_C5C0, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(platform::rel(0x8060_0510usize), result);
        chosen = result_2.leading_zeros() >> 5;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062BBE0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_800c9560_8062bbe0(this: usize) -> u32 {
    let object_32c = read_u32(this + 0x32C) as usize;
    let method_2 = read_u32(object_32c + 0x10) as usize;
    call1(method_2, (this + 0x32C) as u32);
    call1(0x800C_9560, (this + 0x70) as u32);
    let object_78 = read_u32(this + 0x78) as usize;
    let method = read_u32(object_78 + 0x10) as usize;
    call1(method, (this + 0x70) as u32);
    call1(platform::rel(0x8062_C270usize), this as u32);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8062BC50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8062bc50(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls `0x80006EA0`.
///
/// # Original (untabled)
/// - Address: `0x8062BC60` (`d_basesNP`), 52 bytes.
pub unsafe fn call_80006ea0_8062bc60(this: usize) -> u32 {
    let field_50c = u32::from(read_u8(this + 0x50C));
    if field_50c != 0 {
        call1(0x8000_6EA0, (this + 0x70) as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062BCA0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80006bf0_8062bca0(arg3: u32) -> u32 {
    let result = call1(0x8000_6BF0, arg3.wrapping_add(0x208));
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let result_2 = call1(0x800C_9930, arg3.wrapping_add(0x70));
        chosen = result_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8062D110` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8062d110(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Writes fixed values, starting at `+0x513`.
///
/// # Original (untabled)
/// - Address: `0x8062D2E0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_513_8062d2e0(this: usize) {
    write_u8(this + 0x513, 0);
    write_u8(this + 0x514, 0);
    write_u8(this + 0x520, 0);
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x8062D300` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_28c_8062d300(this: usize) -> u32 {
    let field_4f4 = read_u32(this + 0x4F4);
    let object_2dc = read_u32((((this as u32).wrapping_add(field_4f4 << 2)).wrapping_add(0x2DC)) as usize) as usize;
    write_u32(object_2dc + 0x28C, 6);
    object_2dc as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8062D320` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_8062d320(this: usize) -> u32 {
    let field_4f4 = read_u32(this + 0x4F4);
    let object_2dc = read_u32((((this as u32).wrapping_add(field_4f4 << 2)).wrapping_add(0x2DC)) as usize) as usize;
    let field_293 = u32::from(read_u8(object_2dc + 0x293));
    if field_293 != 0 {
        return this as u32;
    }
    let object_32c = read_u32(this + 0x32C) as usize;
    let method = read_u32(object_32c + 0x18) as usize;
    let result = call2(method, (this + 0x32C) as u32, platform::rel(0x8082_6048u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062D360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062d360() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062D860` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_virtual_8062d860(this: usize) -> u32 {
    let field_4f4 = read_u32(this + 0x4F4);
    let object_2dc = read_u32((((this as u32).wrapping_add(field_4f4 << 2)).wrapping_add(0x2DC)) as usize) as usize;
    let field_293 = u32::from(read_u8(object_2dc + 0x293));
    if field_293 != 0 {
        return this as u32;
    }
    let field_50e = u32::from(read_u8(this + 0x50E));
    write_u32(this + 0x4F8, field_4f4);
    if field_50e != 0 {
        let object_32c = read_u32(this + 0x32C) as usize;
        let method = read_u32(object_32c + 0x18) as usize;
        let result = call3(method, (this + 0x32C) as u32, platform::rel(0x8082_6108u32), field_4f4);
        return result;
    }
    let object_32c_2 = read_u32(this + 0x32C) as usize;
    let method_2 = read_u32(object_32c_2 + 0x18) as usize;
    let result_2 = call3(method_2, (this + 0x32C) as u32, platform::rel(0x8082_60C8u32), field_4f4);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062D8C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062d8c0() {
}

/// Writes fixed values, starting at `+0x50E`.
///
/// # Original (untabled)
/// - Address: `0x8062D8D0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_50e_8062d8d0(this: usize) {
    write_u8(this + 0x50E, 0);
    write_u8(this + 0x520, 0);
    write_u32(this + 0x43C, 0);
}

/// Writes fixed values, starting at `+0x4FC`.
///
/// # Original (untabled)
/// - Address: `0x8062DB10` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_4fc_8062db10(this: usize) {
    write_u32(this + 0x4FC, 0x28);
    write_u8(this + 0x50E, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062DB30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062db30() {
}

/// Writes fixed values, starting at `+0x4FC`.
///
/// # Original (untabled)
/// - Address: `0x8062DCA0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_4fc_8062dca0(this: usize) {
    write_u32(this + 0x4FC, 5);
    write_u8(this + 0x50E, 1);
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x8062DF40` (`d_basesNP`), 16 bytes.
pub unsafe fn call_800b44d0_8062df40(this: usize) -> u32 {
    let field_408 = read_u32(this + 0x408);
    let result = call3(0x800B_44D0, field_408, 2, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8062E0B0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_8010c780_8062e0b0(this: usize) -> u32 {
    write_u32(this + 0x4FC, 0x28);
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 2);
    result
}

/// Calls `0x800B44D0`.
///
/// # Original (untabled)
/// - Address: `0x8062E0D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_800b44d0_8062e0d0(this: usize) -> u32 {
    let field_408 = read_u32(this + 0x408);
    let result = call3(0x800B_44D0, field_408, 2, 0);
    result
}

/// Calls `0x8010C780`.
///
/// # Original (untabled)
/// - Address: `0x8062E2A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8010c780_8062e2a0() -> u32 {
    let global = read_u32(0x8042_A2C8);
    let result = call2(0x8010_C780, global, 2);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062E4D0` (`d_basesNP`), 44 bytes.
pub unsafe fn step_through_800c92f0_8062e4d0(this: usize) -> u32 {
    let field_43c = read_u32(this + 0x43C);
    if field_43c == 1 {
        let result = call3(0x800C_92F0, (this + 0x70) as u32, 0x16, 0);
        return result;
    }
    let result_2 = call3(0x800C_92F0, (this + 0x70) as u32, 0x15, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062E570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062e570() {
}

/// Writes fixed values, starting at `+0x4F8`.
///
/// # Original (untabled)
/// - Address: `0x8062E690` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_4f8_8062e690(this: usize) {
    write_u32(this + 0x4F8, 0xFFFF_FFFF);
}

/// Writes fixed values, starting at `+0x50E`.
///
/// # Original (untabled)
/// - Address: `0x8062E900` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_50e_8062e900(this: usize) -> u32 {
    let field_4f4 = read_u32(this + 0x4F4);
    write_u8(this + 0x50E, 0);
    let object_2dc = read_u32((((this as u32).wrapping_add(field_4f4 << 2)).wrapping_add(0x2DC)) as usize) as usize;
    write_u32(object_2dc + 0x28C, 2);
    object_2dc as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8062E930` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_8062e930(this: usize) -> u32 {
    let field_4f4 = read_u32(this + 0x4F4);
    let object_2dc = read_u32((((this as u32).wrapping_add(field_4f4 << 2)).wrapping_add(0x2DC)) as usize) as usize;
    let field_293 = u32::from(read_u8(object_2dc + 0x293));
    if field_293 != 0 {
        return this as u32;
    }
    let object_32c = read_u32(this + 0x32C) as usize;
    let method = read_u32(object_32c + 0x18) as usize;
    let result = call2(method, (this + 0x32C) as u32, platform::rel(0x8082_6388u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062E970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062e970() {
}

/// Calls `0x800C92F0`.
///
/// # Original (untabled)
/// - Address: `0x8062E980` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_800c92f0_8062e980(arg3: u32) -> u32 {
    let result = call3(0x800C_92F0, arg3.wrapping_add(0x70), 0x1D, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062EA80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062ea80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062EB60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062eb60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062EB70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062eb70() {
}

/// Writes fixed values, starting at `+0x510`.
///
/// # Original (untabled)
/// - Address: `0x8062EB80` (`d_basesNP`), 176 bytes.
pub unsafe fn reset_510_8062eb80(this: usize) {
    write_u8(this + 0x510, 1);
    let object_2dc = read_u32(this + 0x2DC) as usize;
    write_u32(object_2dc + 0x28C, 4);
    let object_2e0 = read_u32(this + 0x2E0) as usize;
    write_u32(object_2e0 + 0x28C, 4);
    let object_2e4 = read_u32(this + 0x2E4) as usize;
    write_u32(object_2e4 + 0x28C, 4);
    let object_2e8 = read_u32(this + 0x2E8) as usize;
    write_u32(object_2e8 + 0x28C, 4);
    let object_2ec = read_u32(this + 0x2EC) as usize;
    write_u32(object_2ec + 0x28C, 4);
    let object_2f0 = read_u32(this + 0x2F0) as usize;
    write_u32(object_2f0 + 0x28C, 4);
    let object_2f4 = read_u32(this + 0x2F4) as usize;
    write_u32(object_2f4 + 0x28C, 4);
    let object_2f8 = read_u32(this + 0x2F8) as usize;
    write_u32(object_2f8 + 0x28C, 4);
    let object_2fc = read_u32(this + 0x2FC) as usize;
    write_u32(object_2fc + 0x28C, 4);
    let object_300 = read_u32(this + 0x300) as usize;
    write_u32(object_300 + 0x28C, 4);
    let object_304 = read_u32(this + 0x304) as usize;
    write_u32(object_304 + 0x28C, 4);
    let object_308 = read_u32(this + 0x308) as usize;
    write_u32(object_308 + 0x28C, 4);
    let object_30c = read_u32(this + 0x30C) as usize;
    write_u32(object_30c + 0x28C, 4);
    let object_310 = read_u32(this + 0x310) as usize;
    write_u32(object_310 + 0x28C, 4);
    let object_314 = read_u32(this + 0x314) as usize;
    write_u32(object_314 + 0x28C, 4);
    let object_318 = read_u32(this + 0x318) as usize;
    write_u32(object_318 + 0x28C, 4);
    let object_31c = read_u32(this + 0x31C) as usize;
    write_u32(object_31c + 0x28C, 4);
    let object_320 = read_u32(this + 0x320) as usize;
    write_u32(object_320 + 0x28C, 4);
    let object_324 = read_u32(this + 0x324) as usize;
    write_u32(object_324 + 0x28C, 4);
    let object_328 = read_u32(this + 0x328) as usize;
    write_u32(object_328 + 0x28C, 4);
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8062EC30` (`d_basesNP`), 280 bytes.
pub unsafe fn step_through_virtual_8062ec30(this: usize) -> u32 {
    let field_511 = u32::from(read_u8(this + 0x511));
    if field_511 != 0 {
        let object_32c = read_u32(this + 0x32C) as usize;
        let method_3 = read_u32(object_32c + 0x18) as usize;
        let result = call3(method_3, (this + 0x32C) as u32, platform::rel(0x8082_6348u32), platform::rel(0x8082_5F58u32));
        return result;
    }
    let field_510 = u32::from(read_u8(this + 0x510));
    if field_510 != 0 {
        return this as u32;
    }
    write_u32(this + 0x4F8, 0xFFFF_FFFF);
    let object_2dc = read_u32(this + 0x2DC) as usize;
    write_u32(object_2dc + 0x28C, 5);
    let object_2e0 = read_u32(this + 0x2E0) as usize;
    write_u32(object_2e0 + 0x28C, 5);
    let object_2e4 = read_u32(this + 0x2E4) as usize;
    write_u32(object_2e4 + 0x28C, 5);
    let object_2e8 = read_u32(this + 0x2E8) as usize;
    write_u32(object_2e8 + 0x28C, 5);
    let object_2ec = read_u32(this + 0x2EC) as usize;
    write_u32(object_2ec + 0x28C, 5);
    let object_2f0 = read_u32(this + 0x2F0) as usize;
    write_u32(object_2f0 + 0x28C, 5);
    let object_2f4 = read_u32(this + 0x2F4) as usize;
    write_u32(object_2f4 + 0x28C, 5);
    let object_2f8 = read_u32(this + 0x2F8) as usize;
    write_u32(object_2f8 + 0x28C, 5);
    let object_2fc = read_u32(this + 0x2FC) as usize;
    write_u32(object_2fc + 0x28C, 5);
    let object_300 = read_u32(this + 0x300) as usize;
    write_u32(object_300 + 0x28C, 5);
    let object_304 = read_u32(this + 0x304) as usize;
    write_u32(object_304 + 0x28C, 5);
    let object_308 = read_u32(this + 0x308) as usize;
    write_u32(object_308 + 0x28C, 5);
    let object_30c = read_u32(this + 0x30C) as usize;
    write_u32(object_30c + 0x28C, 5);
    let object_310 = read_u32(this + 0x310) as usize;
    write_u32(object_310 + 0x28C, 5);
    let object_314 = read_u32(this + 0x314) as usize;
    write_u32(object_314 + 0x28C, 5);
    let object_318 = read_u32(this + 0x318) as usize;
    write_u32(object_318 + 0x28C, 5);
    let object_31c = read_u32(this + 0x31C) as usize;
    write_u32(object_31c + 0x28C, 5);
    let object_320 = read_u32(this + 0x320) as usize;
    write_u32(object_320 + 0x28C, 5);
    let object_324 = read_u32(this + 0x324) as usize;
    write_u32(object_324 + 0x28C, 5);
    let object_328 = read_u32(this + 0x328) as usize;
    write_u32(object_328 + 0x28C, 5);
    let field_520 = u32::from(read_u8(this + 0x520));
    if field_520 != 0 {
        let object_32c_2 = read_u32(this + 0x32C) as usize;
        let method = read_u32(object_32c_2 + 0x18) as usize;
        let result_2 = call3(method, (this + 0x32C) as u32, platform::rel(0x8082_6188u32), platform::rel(0x8082_5F58u32));
        return result_2;
    }
    let object_32c_3 = read_u32(this + 0x32C) as usize;
    let method_2 = read_u32(object_32c_3 + 0x18) as usize;
    let result_3 = call3(method_2, (this + 0x32C) as u32, platform::rel(0x8082_60C8u32), platform::rel(0x8082_5F58u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8062ED50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8062ed50() {
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8062EE80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8062ee80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8062EE90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8062ee90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8062EEA0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8062eea0(this: usize, arg4: usize) -> u32 {
    let vtable = read_u32(arg4) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, arg4 as u32);
    let chosen: u32;
    if result == 0 {
        write_u32(this + 0xC, arg4 as u32);
        chosen = (this + 4) as u32;
    } else {
        chosen = 0;
    }
    chosen
}
