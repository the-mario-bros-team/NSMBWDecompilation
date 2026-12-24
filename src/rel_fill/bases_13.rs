//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2510` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2510() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C2520` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_807c1fe0_807c2520(this: usize) -> u32 {
    let field_558 = read_u32(this + 0x558);
    if field_558 != 0 {
        write_u32(this + 0x558, field_558.wrapping_sub(1));
        let pointer = read_u32(0x8042_A2D8) as usize;
        write_u8(pointer + 0xB8D, 0);
    }
    let object_ac = read_u32(this + 0xAC) as usize;
    let field_271 = u32::from(read_u8(object_ac + 0x271));
    if field_271 != 0 {
        return this as u32;
    }
    let field_272 = u32::from(read_u8(object_ac + 0x272));
    if field_272 != 0 {
        let field_268 = read_u32(object_ac + 0x268);
        write_u32(this + 0x550, field_268);
        let object_70 = read_u32(this + 0x70) as usize;
        let method = read_u32(object_70 + 0x18) as usize;
        let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_45C0u32));
        return result;
    }
    let result_2 = call2(platform::rel(0x807C_1FE0usize), this as u32, object_ac as u32);
    result_2
}

/// Writes fixed values, starting at `+0x509`.
///
/// # Original (untabled)
/// - Address: `0x807C2590` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_509_807c2590(this: usize) {
    write_u8(this + 0x509, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C25A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c25a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2700` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2700() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C2770` (`d_basesNP`), 148 bytes.
pub unsafe fn call_slot_18_807c2770(this: usize) -> u32 {
    let object_b4 = read_u32(this + 0xB4) as usize;
    let field_8dd = u32::from(read_u8(object_b4 + 0x8DD));
    if field_8dd != 0 {
        return this as u32;
    }
    let global = read_u32(0x8035_4E60);
    let object_518 = read_u32((((this as u32).wrapping_add(global << 2)).wrapping_add(0x518)) as usize) as usize;
    write_u8(object_518 + 0x269, 1);
    let global_2 = read_u32(0x8035_4E64);
    let object_518_2 = read_u32((((this as u32).wrapping_add(global_2 << 2)).wrapping_add(0x518)) as usize) as usize;
    write_u8(object_518_2 + 0x269, 1);
    let global_3 = read_u32(0x8035_4E68);
    let object_518_3 = read_u32((((this as u32).wrapping_add(global_3 << 2)).wrapping_add(0x518)) as usize) as usize;
    write_u8(object_518_3 + 0x269, 1);
    let global_4 = read_u32(0x8035_4E6C);
    let object_518_4 = read_u32((((this as u32).wrapping_add(global_4 << 2)).wrapping_add(0x518)) as usize) as usize;
    write_u8(object_518_4 + 0x269, 1);
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u8(object_ac + 0x273, 0);
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call5(method, (this + 0x70) as u32, platform::rel(0x8083_4540u32), object_ac as u32, 0x8035_4E60, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2850` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2850() {
}

/// Calls `0x807C1FE0`.
///
/// # Original (untabled)
/// - Address: `0x807C2860` (`d_basesNP`), 24 bytes.
pub unsafe fn call_807c1fe0_807c2860(this: usize) -> u32 {
    let object_bc = read_u32(this + 0xBC) as usize;
    let field_b4d = u32::from(read_u8(object_bc + 0xB4D));
    if field_b4d != 0 {
        return this as u32;
    }
    let result = call2(platform::rel(0x807C_1FE0usize), this as u32, object_bc as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2880` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2880() {
}

/// Calls `0x8016F640`.
///
/// # Original (untabled)
/// - Address: `0x807C2890` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8016f640_807c2890() -> u32 {
    let result = call1(0x8016_F640, 0xA);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2960` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2960() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C29B0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c29b0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4700u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C29E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c29e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C29F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c29f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2b50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2B60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2b60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2BE0` (`d_basesNP`), 24 bytes.
pub unsafe fn do_nothing_807c2be0() {
}

/// Calls `0x807C1F70`.
///
/// # Original (untabled)
/// - Address: `0x807C2BF0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_807c1f70_807c2bf0(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x807C_1F70usize), arg3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2C90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2c90() {
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807C2CA0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_28c_807c2ca0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u32(object_530 + 0x28C, 2);
    let object_530_2 = read_u32(this + 0x530) as usize;
    write_u8(object_530_2 + 0x295, 1);
    object_530_2 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2D60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2d60() {
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x807C2D70` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_296_807c2d70(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u8(object_530 + 0x296, 1);
    object_530 as u32
}

/// Calls `0x807C1FE0`.
///
/// # Original (untabled)
/// - Address: `0x807C2D80` (`d_basesNP`), 24 bytes.
pub unsafe fn call_807c1fe0_807c2d80(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let result = call2(platform::rel(0x807C_1FE0usize), this as u32, object_530 as u32);
    result
}

/// Writes fixed values, starting at `+0x542`.
///
/// # Original (untabled)
/// - Address: `0x807C2DA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_542_807c2da0(this: usize) {
    write_u8(this + 0x542, 0);
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C2E00` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c2e00(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4880u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2E30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2e30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2E40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2e40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2fa0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C2FB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c2fb0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C2FC0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_807c1fe0_807c2fc0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_295 = u32::from(read_u8(object_530 + 0x295));
    if field_295 != 0 {
        return this as u32;
    }
    let field_284 = read_u32(object_530 + 0x284);
    if field_284 == 1 {
        let result = call2(platform::rel(0x807C_1FE0usize), this as u32, object_530 as u32);
        return result;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4900u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3000` (`d_basesNP`), 24 bytes.
pub unsafe fn do_nothing_807c3000() {
}

/// Calls `0x807C1F70`.
///
/// # Original (untabled)
/// - Address: `0x807C3010` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_807c1f70_807c3010(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x807C_1F70usize), arg3, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C30B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c30b0() {
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807C30C0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_28c_807c30c0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u32(object_530 + 0x28C, 0x10);
    let object_530_2 = read_u32(this + 0x530) as usize;
    write_u8(object_530_2 + 0x295, 1);
    object_530_2 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3180() {
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x807C3190` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_296_807c3190(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u8(object_530 + 0x296, 1);
    let object_530_2 = read_u32(this + 0x530) as usize;
    write_u8(object_530_2 + 0x298, 1);
    object_530_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C31B0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c31b0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4B40u32));
    result
}

/// Writes fixed values, starting at `+0x273`.
///
/// # Original (untabled)
/// - Address: `0x807C31E0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_273_807c31e0(this: usize) -> u32 {
    let object_ac = read_u32(this + 0xAC) as usize;
    write_u8(object_ac + 0x273, 0);
    object_ac as u32
}

/// Writes fixed values, starting at `+0x509`.
///
/// # Original (untabled)
/// - Address: `0x807C32D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_509_807c32d0(this: usize) {
    write_u8(this + 0x509, 1);
}

/// Writes fixed values, starting at `+0x67F`.
///
/// # Original (untabled)
/// - Address: `0x807C32E0` (`d_basesNP`), 120 bytes.
pub unsafe fn reset_67f_807c32e0(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    write_u8(object_b0 + 0x67F, 1);
    let object_74 = read_u32(object_b0 + 0x74) as usize;
    write_u8(object_74 + 0x29C, 1);
    let object_84 = read_u32(object_b0 + 0x84) as usize;
    write_u8(object_84 + 0x2A1, 1);
    let object_78 = read_u32(object_b0 + 0x78) as usize;
    write_u8(object_78 + 0x29C, 1);
    let object_88 = read_u32(object_b0 + 0x88) as usize;
    write_u8(object_88 + 0x2A1, 1);
    let object_7c = read_u32(object_b0 + 0x7C) as usize;
    write_u8(object_7c + 0x29C, 1);
    let object_8c = read_u32(object_b0 + 0x8C) as usize;
    write_u8(object_8c + 0x2A1, 1);
    let object_80 = read_u32(object_b0 + 0x80) as usize;
    write_u8(object_80 + 0x29C, 1);
    let object_90 = read_u32(object_b0 + 0x90) as usize;
    write_u8(object_90 + 0x2A1, 1);
    let object_518 = read_u32(this + 0x518) as usize;
    write_u8(object_518 + 0x264, 1);
    let object_51c = read_u32(this + 0x51C) as usize;
    write_u8(object_51c + 0x264, 1);
    let object_520 = read_u32(this + 0x520) as usize;
    write_u8(object_520 + 0x264, 1);
    let object_524 = read_u32(this + 0x524) as usize;
    write_u8(object_524 + 0x264, 1);
    let object_528 = read_u32(this + 0x528) as usize;
    write_u8(object_528 + 0x279, 1);
    object_528 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3360` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c3360(this: usize) -> u32 {
    let object_528 = read_u32(this + 0x528) as usize;
    let field_279 = u32::from(read_u8(object_528 + 0x279));
    if field_279 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4680u32));
    result
}

/// Writes fixed values, starting at `+0x67F`.
///
/// # Original (untabled)
/// - Address: `0x807C3390` (`d_basesNP`), 112 bytes.
pub unsafe fn reset_67f_807c3390(this: usize) -> u32 {
    let object_b0 = read_u32(this + 0xB0) as usize;
    write_u8(object_b0 + 0x67F, 0);
    let object_74 = read_u32(object_b0 + 0x74) as usize;
    write_u8(object_74 + 0x29C, 0);
    let object_84 = read_u32(object_b0 + 0x84) as usize;
    write_u8(object_84 + 0x2A1, 0);
    let object_78 = read_u32(object_b0 + 0x78) as usize;
    write_u8(object_78 + 0x29C, 0);
    let object_88 = read_u32(object_b0 + 0x88) as usize;
    write_u8(object_88 + 0x2A1, 0);
    let object_7c = read_u32(object_b0 + 0x7C) as usize;
    write_u8(object_7c + 0x29C, 0);
    let object_8c = read_u32(object_b0 + 0x8C) as usize;
    write_u8(object_8c + 0x2A1, 0);
    let object_80 = read_u32(object_b0 + 0x80) as usize;
    write_u8(object_80 + 0x29C, 0);
    let object_90 = read_u32(object_b0 + 0x90) as usize;
    write_u8(object_90 + 0x2A1, 0);
    let object_518 = read_u32(this + 0x518) as usize;
    write_u8(object_518 + 0x264, 0);
    let object_51c = read_u32(this + 0x51C) as usize;
    write_u8(object_51c + 0x264, 0);
    let object_520 = read_u32(this + 0x520) as usize;
    write_u8(object_520 + 0x264, 0);
    let object_524 = read_u32(this + 0x524) as usize;
    write_u8(object_524 + 0x264, 0);
    object_524 as u32
}

/// Stores 2 fields, starting at `+0xB8F`.
///
/// # Original (untabled)
/// - Address: `0x807C3400` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_b8f_807c3400() -> u32 {
    let pointer = read_u32(0x8042_9FB8) as usize;
    let pointer_2 = read_u32(0x8042_A2D8) as usize;
    let field_78 = read_u32(pointer + 0x78);
    write_u8(pointer_2 + 0xB8F, 1);
    write_u32(pointer_2 + 0xB50, field_78);
    field_78
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C3430` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_virtual_807c3430(this: usize) -> u32 {
    let global = u32::from(read_u8(0x8042_A2DD));
    let pointer = read_u32(0x8042_A2D8) as usize;
    let chosen: u32;
    if global != 0 {
        let global_2 = u32::from(read_u8(0x8042_A2DC));
        let chosen_2: u32;
        if global_2 != 0 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    if chosen != 0 {
        return this as u32;
    }
    let field_b00 = read_u32(pointer + 0xB00);
    if (field_b00 as i32) >= (1u32 as i32) {
        return this as u32;
    }
    let field_542 = u32::from(read_u8(this + 0x542));
    if field_542 != 0 {
        let object_70 = read_u32(this + 0x70) as usize;
        let method = read_u32(object_70 + 0x18) as usize;
        let result = call4(method, (this + 0x70) as u32, platform::rel(0x8083_4580u32), chosen, pointer as u32);
        return result;
    }
    let object_70_2 = read_u32(this + 0x70) as usize;
    let method_2 = read_u32(object_70_2 + 0x18) as usize;
    let result_2 = call4(method_2, (this + 0x70) as u32, platform::rel(0x8083_4540u32), chosen, pointer as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C34C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c34c0() {
}

/// Writes fixed values, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807C34D0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_28c_807c34d0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u32(object_530 + 0x28C, 0xA);
    let object_530_2 = read_u32(this + 0x530) as usize;
    write_u8(object_530_2 + 0x295, 1);
    object_530_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C34F0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c34f0(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4AC0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3520` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3520() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3670` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3670() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3680() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C3690` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_807c1fe0_807c3690(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let field_284 = read_u32(object_530 + 0x284);
    if field_284 == 1 {
        let result = call2(platform::rel(0x807C_1FE0usize), this as u32, object_530 as u32);
        return result;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4B40u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C36D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c36d0() {
}

/// Calls `0x801017D0`.
///
/// # Original (untabled)
/// - Address: `0x807C36E0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_801017d0_807c36e0() -> u32 {
    let result = call2(0x8010_17D0, 0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C36F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c36f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3700` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3700() {
}

/// Stores 4 fields, starting at `+0x544`.
///
/// # Original (untabled)
/// - Address: `0x807C3710` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_544_807c3710(this: usize) -> u32 {
    write_u8(this + 0x544, 0);
    let field_55c = read_u32(this + 0x55C);
    let object_534 = read_u32(this + 0x534) as usize;
    write_u8(object_534 + 0x255, 1);
    write_u8(object_534 + 0x256, 1);
    write_u32(object_534 + 0x25C, field_55c);
    object_534 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3740` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c3740(this: usize) -> u32 {
    let object_534 = read_u32(this + 0x534) as usize;
    let field_258 = u32::from(read_u8(object_534 + 0x258));
    if field_258 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4BC0u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3770` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3770() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3780() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3790` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_807c3790(this: usize) -> u32 {
    let field_545 = u32::from(read_u8(this + 0x545));
    if field_545 == 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4C00u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C37C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c37c0() {
}

/// Writes fixed values, starting at `+0x545`.
///
/// # Original (untabled)
/// - Address: `0x807C37D0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_545_807c37d0(this: usize) -> u32 {
    write_u8(this + 0x545, 0);
    let object_534 = read_u32(this + 0x534) as usize;
    write_u8(object_534 + 0x257, 1);
    object_534 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C37F0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c37f0(this: usize) -> u32 {
    let object_534 = read_u32(this + 0x534) as usize;
    let field_258 = u32::from(read_u8(object_534 + 0x258));
    if field_258 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4540u32));
    result
}

/// Writes fixed values, starting at `+0x546`.
///
/// # Original (untabled)
/// - Address: `0x807C3820` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_546_807c3820(this: usize) {
    write_u8(this + 0x546, 0);
}

/// Stores 2 fields, starting at `+0x28C`.
///
/// # Original (untabled)
/// - Address: `0x807C3830` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_28c_807c3830(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_55c = read_u32(this + 0x55C);
    write_u32(object_530 + 0x28C, field_55c);
    let object_530_2 = read_u32(this + 0x530) as usize;
    write_u8(object_530_2 + 0x295, 1);
    object_530_2 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3850` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c3850(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4C80u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3880` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3880() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807C3910` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807c3910() {
}

/// Writes fixed values, starting at `+0x296`.
///
/// # Original (untabled)
/// - Address: `0x807C3920` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_296_807c3920(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    write_u8(object_530 + 0x296, 1);
    object_530 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3930` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c3930(this: usize) -> u32 {
    let object_530 = read_u32(this + 0x530) as usize;
    let field_297 = u32::from(read_u8(object_530 + 0x297));
    if field_297 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4540u32));
    result
}

/// Writes fixed values, starting at `+0x547`.
///
/// # Original (untabled)
/// - Address: `0x807C3960` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_547_807c3960(this: usize) {
    write_u8(this + 0x547, 0);
}

/// Writes fixed values, starting at `+0x251`.
///
/// # Original (untabled)
/// - Address: `0x807C3970` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_251_807c3970(this: usize) -> u32 {
    let object_538 = read_u32(this + 0x538) as usize;
    write_u8(object_538 + 0x251, 1);
    write_u32(object_538 + 0x254, 1);
    object_538 as u32
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807C3990` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_807c3990(this: usize) -> u32 {
    let object_538 = read_u32(this + 0x538) as usize;
    let field_251 = u32::from(read_u8(object_538 + 0x251));
    if field_251 != 0 {
        return this as u32;
    }
    let object_70 = read_u32(this + 0x70) as usize;
    let method = read_u32(object_70 + 0x18) as usize;
    let result = call2(method, (this + 0x70) as u32, platform::rel(0x8083_4540u32));
    result
}

/// Writes fixed values, starting at `+0x54D`.
///
/// # Original (untabled)
/// - Address: `0x807C39C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_54d_807c39c0(this: usize) {
    write_u8(this + 0x54D, 0);
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x807C3BA0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_807c3ba0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x807C3C00` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_807c3c00(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807C3C10` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_807c3c10(this: usize) -> u32 {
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
/// - Address: `0x807C3C30` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_807c3c30(this: usize) -> u32 {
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
/// - Address: `0x807C3C50` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_807c3c50(this: usize) -> u32 {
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
/// - Address: `0x807C3C70` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_807c3c70(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x807C3C80` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_807c3c80(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x807C3C90` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_807c3c90(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x807C3CA0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_807c3ca0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x807C3CB0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_807c3cb0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x807C3CC0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_807c3cc0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x807C3CD0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_807c3cd0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x807C3CE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807c3ce0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x807C57D0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_807c57d0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_1958u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C5850` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807c5850(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807C58E0` (`d_basesNP`), 236 bytes.
pub unsafe fn create_807c58e0() -> u32 {
    let result = call1(0x8016_28C0, 0x4C8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8082_276Cu32));
        call2(0x8006_9020, result.wrapping_add(0x394), platform::rel(0x8082_276Cu32));
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3B4));
        call1(0x8016_8D10, result.wrapping_add(0x3F4));
        write_u32(result.wrapping_add(0x3F4) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x42C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x430) as usize, 0);
        write_u32(result.wrapping_add(0x434) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x438));
        write_u32(result.wrapping_add(0x42C) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x454) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x458));
        write_u32(result.wrapping_add(0x498) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x49C) as usize, 0);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x4A4));
        write_u32(result.wrapping_add(0x498) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x4C0) as usize, 0);
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C59D0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8016a960_807c59d0(arg3: u32) -> u32 {
    let global = read_u32(0x8042_9E24);
    let chosen: u32;
    if global == 0 {
        chosen = 0;
    } else {
        let global_2 = read_u32(0x8042_AE10);
        call6(0x8016_A960, arg3.wrapping_add(0x394), 0x0001_0000, global_2, platform::rel(0x8082_2754u32), 0x20, 0);
        call1(platform::rel(0x807C_5B00usize), arg3);
        call1(0x8016_A9B0, arg3.wrapping_add(0x394));
        chosen = 1;
    }
    chosen
}

/// Calls `0x807C5B10`.
///
/// # Original (untabled)
/// - Address: `0x807C5A50` (`d_basesNP`), 76 bytes.
pub unsafe fn call_807c5b10_807c5a50(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x8083_4D3Cusize));
    let global_2 = read_f32(platform::rel(0x8083_4D38usize));
    let global_3 = read_f32(platform::rel(0x8083_4D34usize));
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global);
    let global_4 = read_u16(platform::rel(0x8083_4D4Cusize)) as i16 as u32;
    write_u16(this + 0x102, global_4 as u16);
    let method_call = platform::guest_fn!(platform::rel(0x807C_5B10usize), fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8083_4D30u32), global_2, global);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807C5AA0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807c5aa0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C5AB0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8016a5d0_807c5ab0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_3a8 = read_u32(this + 0x3A8);
    if field_3a8 != result {
        call1(0x8016_A880, (this + 0x394) as u32);
    }
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C5C10` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_801676a0_807c5c10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x498), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x458), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x42C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x3F4) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x3F4), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807C5DA0` (`d_basesNP`), 96 bytes.
pub unsafe fn create_807c5da0() -> u32 {
    let result = call1(0x8016_28C0, 0x160);
    if result != 0 {
        call1(0x800F_2710, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8082_2858u32));
        call2(0x8006_9020, result.wrapping_add(0x138), platform::rel(0x8082_2858u32));
        call2(0x800D_6CC0, result.wrapping_add(0x154), 0);
    }
    result
}

/// Calls `0x800D6E90`.
///
/// # Original (untabled)
/// - Address: `0x807C5F30` (`d_basesNP`), 164 bytes.
pub unsafe fn call_800d6e90_807c5f30(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807D_0BD8usize));
    let global_2 = read_f32(platform::rel(0x807D_0BE4usize));
    let global_3 = read_f32(platform::rel(0x807D_0BE8usize));
    let global_4 = read_f32(platform::rel(0x807D_0BECusize));
    let field_8 = u32::from(read_u16(this + 8));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(0x200) as u16);
    write_f32(this + 0xB0, global);
    write_f32(this + 0xB4, global);
    write_f32(this + 0xDC, global_4);
    write_f32(this + 0xAC, fsubs(f64::from(global_2), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from(global)))) as f32)));
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0xE4, global_4);
    let chosen: f32;
    let chosen_2: f32;
    if field_8 == 0x10 {
        let global_5 = read_f32(platform::rel(0x807D_0BF0usize));
        let global_6 = read_f32(platform::rel(0x807D_0BF8usize));
        let global_7 = read_f32(platform::rel(0x807D_0BF4usize));
        write_f32(this + 0xAC, fsubs(f64::from(global_2), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from(global)))) as f32)));
        write_f32(this + 0xB0, fsubs(f64::from(global), f64::from(global_5)));
        write_f32(this + 0xB4, global_7);
        write_f32(this + 0xDC, global_6);
        write_f32(this + 0xE0, global_6);
        write_f32(this + 0xE4, global_6);
        chosen = global_7;
        chosen_2 = fsubs(f64::from(global), f64::from(global_5));
    } else {
        chosen = (f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from(global)))) as f32;
        chosen_2 = fsubs(f64::from(global_2), f64::from(global));
    }
    let method_call = platform::guest_fn!(0x800D_6E90, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x154) as u32, field_102, platform::rel(0x807D_0BD8u32), chosen, chosen_2, fsubs(f64::from(global_2), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from(global)))) as f32)), global);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C5FE0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_800d6f40_807c5fe0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x18, field_b0);
    write_f32(stack + 0x1C, field_b4);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack + 8, field_dc);
    write_f32(stack + 0xC, field_e0);
    write_f32(stack + 0x10, field_e4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 2, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 4, field_104 as u16);
    let method_call = platform::guest_fn!(0x800D_6F40, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x154) as u32, (stack + 0x14) as u32, stack as u32, (stack + 8) as u32, field_e0, field_dc);
    let result_2 = call1(0x800D_7020, (this + 0x154) as u32);
    result_2
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807C6070` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807c6070() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807C6080` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_800d6e00_807c6080(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800D_6E00, arg3.wrapping_add(0x154), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x138), 0xFFFF_FFFF);
        call2(0x800F_2770, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}
