//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad20() {
}

/// Calls `0x8009EA50`.
///
/// # Original (untabled)
/// - Address: `0x8064AD30` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8009ea50_8064ad30(arg3: u32) -> u32 {
    let result = call1(0x8009_EA50, arg3.wrapping_add(0x464));
    result
}

/// Reads the field at `+0x274`.
///
/// # Original (untabled)
/// - Address: `0x8064AD40` (`d_basesNP`), 12 bytes.
pub unsafe fn get_274_8064ad40(this: usize) -> u32 {
    let field_274 = read_u32(this + 0x274);
    field_274 & 0x001F_E000
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AD90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ad90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064ADA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ada0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064ADB0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80166a70_8064adb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x704), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x6C0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x6A0), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x534), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AE50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ae50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AE60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ae60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064AE70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064ae70() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064AE80` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8064ae80() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_3CC8usize));
    let global_2 = read_u32(platform::rel(0x807E_3CCCusize));
    let global_3 = read_u32(platform::rel(0x807E_3CD0usize));
    let global_4 = read_u32(platform::rel(0x807E_3CD4usize));
    let global_5 = read_u32(platform::rel(0x807E_3CD8usize));
    let global_6 = read_u32(platform::rel(0x807E_3CDCusize));
    let global_7 = read_u32(platform::rel(0x807E_3CE0usize));
    let global_8 = read_u32(platform::rel(0x807E_3CE4usize));
    let global_9 = read_u32(platform::rel(0x807E_3CE8usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7F90u32), platform::rel(0x807E_3D10u32), platform::rel(0x807E_3CE0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_7F90usize), platform::rel(0x807E_3D5Cu32));
    write_u32(platform::rel(0x8082_7F9Cusize), local_44);
    write_u32(platform::rel(0x8082_7FA0usize), local_48);
    write_u32(platform::rel(0x8082_7FA4usize), local_4c);
    write_u32(platform::rel(0x8082_7FA8usize), local_38);
    write_u32(platform::rel(0x8082_7FACusize), local_3c);
    write_u32(platform::rel(0x8082_7FB0usize), local_40);
    write_u32(platform::rel(0x8082_7FB4usize), local_2c);
    write_u32(platform::rel(0x8082_7FB8usize), local_30);
    write_u32(platform::rel(0x8082_7FBCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7F90u32), platform::rel(0x8064_B040u32), platform::rel(0x8082_7F80u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_3CECusize));
    let global_11 = read_u32(platform::rel(0x807E_3CF0usize));
    let global_12 = read_u32(platform::rel(0x807E_3CF4usize));
    let global_13 = read_u32(platform::rel(0x807E_3CF8usize));
    let global_14 = read_u32(platform::rel(0x807E_3CFCusize));
    let global_15 = read_u32(platform::rel(0x807E_3D00usize));
    let global_16 = read_u32(platform::rel(0x807E_3D04usize));
    let global_17 = read_u32(platform::rel(0x807E_3D08usize));
    let global_18 = read_u32(platform::rel(0x807E_3D0Cusize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_7FD0u32), platform::rel(0x807E_3D34u32), platform::rel(0x807E_3D04u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_7FD0usize), platform::rel(0x807E_3D5Cu32));
    write_u32(platform::rel(0x8082_7FDCusize), local_20);
    write_u32(platform::rel(0x8082_7FE0usize), local_24);
    write_u32(platform::rel(0x8082_7FE4usize), local_28);
    write_u32(platform::rel(0x8082_7FE8usize), local_14);
    write_u32(platform::rel(0x8082_7FECusize), local_18);
    write_u32(platform::rel(0x8082_7FF0usize), local_1c);
    write_u32(platform::rel(0x8082_7FF4usize), global_10);
    write_u32(platform::rel(0x8082_7FF8usize), local_c);
    write_u32(platform::rel(0x8082_7FFCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_7FD0u32), platform::rel(0x8064_B040u32), platform::rel(0x8082_7FC0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B0A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8064b0a0(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8064B130` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8064b130(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B2D0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8064b370_8064b2d0(this: usize) -> u32 {
    call1(platform::rel(0x8064_B370usize), this as u32);
    call1(platform::rel(0x8064_B5E0usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_85D0usize));
    let global_2 = read_f32(platform::rel(0x807C_85D4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    let field_7f837a60 = read_u32((((field_4 & 3).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807C_85A0u32))) as usize);
    let field_7f837a5c = read_u32((((field_4 & 3).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807C_85A4u32))) as usize);
    let field_7f837a58 = read_u32((((field_4 & 3).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807C_85A8u32))) as usize);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u32(this + 0x42C, field_7f837a60);
    write_u32(this + 0x430, field_7f837a5c);
    write_u32(this + 0x434, field_7f837a58);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B460` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8064b660_8064b460(this: usize, arg4: u32, value1: f32) -> u32 {
    let field_438 = read_u32(this + 0x438);
    write_u32(this + 0x438, field_438.wrapping_sub(1));
    let chosen: u32;
    let chosen_2: f32;
    if field_438.wrapping_sub(1) != 0 {
        let field_b0 = read_f32(this + 0xB0);
        let pointer = read_u32(0x8042_9DD0) as usize;
        let field_8fec4 = read_f32(pointer + 0x0008_FEC4);
        if !(field_b0 >= field_8fec4) {
            let method_call = platform::guest_fn!(platform::rel(0x8064_B660usize), fn(u32, u32, f32) -> u32);
            method_call(this as u32, (pointer + 0x0009_0000) as u32, field_8fec4);
            return 1;
        }
        chosen = (pointer + 0x0009_0000) as u32;
        chosen_2 = field_8fec4;
    } else {
        chosen = arg4;
        chosen_2 = value1;
    }
    let method_call = platform::guest_fn!(0x8016_2510, fn(u32, u32, f32) -> u32);
    method_call(this as u32, chosen, chosen_2);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B4C0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_80064af0_8064b4c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(stack as u32, 0, 1, field_b0, field_ac);
    let local_10 = read_f32(stack + 8);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_8, local_c, local_10);
    call2(0x8016_A170, (this + 0x3B4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3B4) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3B4) as u32, 0);
    let object_3b4 = read_u32(this + 0x3B4) as usize;
    let method = read_u32(object_3b4 + 0x14) as usize;
    call1(method, (this + 0x3B4) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064B560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064b560() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B570` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_8064b570(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_3a8 = read_u32(this + 0x3A8);
    if field_3a8 != result {
        let object_3f4 = read_u32(this + 0x3F4) as usize;
        let method = read_u32(object_3f4 + 0x10) as usize;
        call1(method, (this + 0x3F4) as u32);
        let object_3b4 = read_u32(this + 0x3B4) as usize;
        let method_2 = read_u32(object_3b4 + 0x10) as usize;
        call1(method_2, (this + 0x3B4) as u32);
    }
    1
}

/// Stores 2 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x8064B6C0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_ec_8064b6c0(this: usize) -> f32 {
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x807C_85D8usize));
    let global_2 = read_f32(platform::rel(0x807C_85DCusize));
    write_f32(this + 0xEC, fadds(f64::from(field_ec), f64::from(global)));
    if !(fadds(f64::from(field_ec), f64::from(global)) > global_2) {
        return fadds(f64::from(field_ec), f64::from(global));
    }
    write_f32(this + 0xEC, global_2);
    fadds(f64::from(field_ec), f64::from(global))
}

/// Stores 2 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x8064B6F0` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_ec_8064b6f0(this: usize) -> f32 {
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x807C_85D8usize));
    let global_2 = read_f32(platform::rel(0x807C_85E0usize));
    write_f32(this + 0xEC, fsubs(f64::from(field_ec), f64::from(global)));
    if !(fsubs(f64::from(field_ec), f64::from(global)) < global_2) {
        return fsubs(f64::from(field_ec), f64::from(global));
    }
    write_f32(this + 0xEC, global_2);
    fsubs(f64::from(field_ec), f64::from(global))
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8064B720` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_e8_8064b720(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_85D8usize));
    let global_2 = read_f32(platform::rel(0x807C_85DCusize));
    write_f32(this + 0xE8, fadds(f64::from(field_e8), f64::from(global)));
    if !(fadds(f64::from(field_e8), f64::from(global)) > global_2) {
        return fadds(f64::from(field_e8), f64::from(global));
    }
    write_f32(this + 0xE8, global_2);
    fadds(f64::from(field_e8), f64::from(global))
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8064B750` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_e8_8064b750(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_85D8usize));
    let global_2 = read_f32(platform::rel(0x807C_85E0usize));
    write_f32(this + 0xE8, fsubs(f64::from(field_e8), f64::from(global)));
    if !(fsubs(f64::from(field_e8), f64::from(global)) > global_2) {
        return fsubs(f64::from(field_e8), f64::from(global));
    }
    write_f32(this + 0xE8, global_2);
    fsubs(f64::from(field_e8), f64::from(global))
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B780` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_8064b780(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8064B810` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8064b810() -> u32 {
    0
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8064B820` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8064b820() -> u32 {
    let result = call1(0x8016_28C0, 0x3A8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_3EBCu32));
    }
    result
}

/// Stores 5 fields, starting at `+0x394`.
///
/// # Original (untabled)
/// - Address: `0x8064B870` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_394_8064b870(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x394, 0);
    write_u32(this + 0x398, field_4 & 0xF);
    write_u32(this + 0x39C, ((field_4 >> 4) & 7).wrapping_add(3));
    write_u32(this + 0x3A0, (field_4 >> 8) & 0xFF);
    write_u32(this + 0x3A4, (field_4 >> 16) & 0xFF);
    1
}

/// Stores to `+0x394`.
///
/// # Original (untabled)
/// - Address: `0x8064B8B0` (`d_basesNP`), 20 bytes.
pub unsafe fn set_394_8064b8b0(this: usize) -> u32 {
    let field_394 = read_u32(this + 0x394);
    write_u32(this + 0x394, field_394.wrapping_add(1));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064B8D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064b8d0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064B8E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064b8e0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064B8F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064b8f0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064B900` (`d_basesNP`), 16 bytes.
pub unsafe fn step_through_8064b9e0_8064b900(arg3: u32, _arg4: u32, _arg5: u32, arg6: u32) -> u32 {
    if arg6 != 0 {
        let result = call1(platform::rel(0x8064_B9E0usize), arg3);
        return result;
    }
    let result_2 = call1(platform::rel(0x8064_B910usize), arg3);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064BAD0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8064bad0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8064BB30` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8064bb30() -> u32 {
    let result = call1(0x8016_28C0, 0x3E0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_3FA0u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064BB80` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_8005c930_8064bb80(this: usize) -> u32 {
    let global = read_u32(0x8042_9C94);
    call1(0x8005_C930, global);
    let global_2 = u32::from(read_u8(0x8042_9CF8));
    write_u8(0x8042_9CF8, (global_2 | 9) as u8);
    let field_38e = u32::from(read_u8(this + 0x38E));
    write_u8(this + 0x38E, (field_38e & 0xFE) as u8);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_8010u32));
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x3C, 1);
    let pointer_2 = read_u32(0x8042_9D40) as usize;
    write_u32(pointer_2 + 0x38, 1);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8064BC10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_8064bc10(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064BC40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064bc40() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064BC50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064bc50() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BCB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064bcb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BCC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064bcc0() {
}

/// Writes fixed values, starting at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x8064BD50` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_3d4_8064bd50(this: usize) {
    write_u32(this + 0x3D4, 0x87);
    write_u32(this + 0x3D8, 0x46);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BD70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064bd70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064BE70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064be70() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064BE80` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8064be80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064BEE0` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_8064bee0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_4080usize));
    let global_2 = read_u32(platform::rel(0x807E_4084usize));
    let global_3 = read_u32(platform::rel(0x807E_4088usize));
    let global_4 = read_u32(platform::rel(0x807E_408Cusize));
    let global_5 = read_u32(platform::rel(0x807E_4090usize));
    let global_6 = read_u32(platform::rel(0x807E_4094usize));
    let global_7 = read_u32(platform::rel(0x807E_4098usize));
    let global_8 = read_u32(platform::rel(0x807E_409Cusize));
    let global_9 = read_u32(platform::rel(0x807E_40A0usize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8010u32), platform::rel(0x807E_4110u32), platform::rel(0x807E_4098u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_8010usize), platform::rel(0x807E_41C4u32));
    write_u32(platform::rel(0x8082_801Cusize), local_8c);
    write_u32(platform::rel(0x8082_8020usize), local_90);
    write_u32(platform::rel(0x8082_8024usize), local_94);
    write_u32(platform::rel(0x8082_8028usize), local_80);
    write_u32(platform::rel(0x8082_802Cusize), local_84);
    write_u32(platform::rel(0x8082_8030usize), local_88);
    write_u32(platform::rel(0x8082_8034usize), local_74);
    write_u32(platform::rel(0x8082_8038usize), local_78);
    write_u32(platform::rel(0x8082_803Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8010u32), platform::rel(0x8064_C220u32), platform::rel(0x8082_8000u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807E_40A4usize));
    let global_11 = read_u32(platform::rel(0x807E_40A8usize));
    let global_12 = read_u32(platform::rel(0x807E_40ACusize));
    let global_13 = read_u32(platform::rel(0x807E_40B0usize));
    let global_14 = read_u32(platform::rel(0x807E_40B4usize));
    let global_15 = read_u32(platform::rel(0x807E_40B8usize));
    let global_16 = read_u32(platform::rel(0x807E_40BCusize));
    let global_17 = read_u32(platform::rel(0x807E_40C0usize));
    let global_18 = read_u32(platform::rel(0x807E_40C4usize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8050u32), platform::rel(0x807E_4138u32), platform::rel(0x807E_40BCu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_8050usize), platform::rel(0x807E_41C4u32));
    write_u32(platform::rel(0x8082_805Cusize), local_68);
    write_u32(platform::rel(0x8082_8060usize), local_6c);
    write_u32(platform::rel(0x8082_8064usize), local_70);
    write_u32(platform::rel(0x8082_8068usize), local_5c);
    write_u32(platform::rel(0x8082_806Cusize), local_60);
    write_u32(platform::rel(0x8082_8070usize), local_64);
    write_u32(platform::rel(0x8082_8074usize), local_50);
    write_u32(platform::rel(0x8082_8078usize), local_54);
    write_u32(platform::rel(0x8082_807Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8050u32), platform::rel(0x8064_C220u32), platform::rel(0x8082_8040u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807E_40C8usize));
    let global_20 = read_u32(platform::rel(0x807E_40CCusize));
    let global_21 = read_u32(platform::rel(0x807E_40D0usize));
    let global_22 = read_u32(platform::rel(0x807E_40D4usize));
    let global_23 = read_u32(platform::rel(0x807E_40D8usize));
    let global_24 = read_u32(platform::rel(0x807E_40DCusize));
    let global_25 = read_u32(platform::rel(0x807E_40E0usize));
    let global_26 = read_u32(platform::rel(0x807E_40E4usize));
    let global_27 = read_u32(platform::rel(0x807E_40E8usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8090u32), platform::rel(0x807E_416Cu32), platform::rel(0x807E_40E0u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8090usize), platform::rel(0x807E_41C4u32));
    write_u32(platform::rel(0x8082_809Cusize), local_44);
    write_u32(platform::rel(0x8082_80A0usize), local_48);
    write_u32(platform::rel(0x8082_80A4usize), local_4c);
    write_u32(platform::rel(0x8082_80A8usize), local_38);
    write_u32(platform::rel(0x8082_80ACusize), local_3c);
    write_u32(platform::rel(0x8082_80B0usize), local_40);
    write_u32(platform::rel(0x8082_80B4usize), local_2c);
    write_u32(platform::rel(0x8082_80B8usize), local_30);
    write_u32(platform::rel(0x8082_80BCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8090u32), platform::rel(0x8064_C220u32), platform::rel(0x8082_8080u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807E_40ECusize));
    let global_29 = read_u32(platform::rel(0x807E_40F0usize));
    let global_30 = read_u32(platform::rel(0x807E_40F4usize));
    let global_31 = read_u32(platform::rel(0x807E_40F8usize));
    let global_32 = read_u32(platform::rel(0x807E_40FCusize));
    let global_33 = read_u32(platform::rel(0x807E_4100usize));
    let global_34 = read_u32(platform::rel(0x807E_4104usize));
    let global_35 = read_u32(platform::rel(0x807E_4108usize));
    let global_36 = read_u32(platform::rel(0x807E_410Cusize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_80D0u32), platform::rel(0x807E_419Cu32), platform::rel(0x807E_4104u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_80D0usize), platform::rel(0x807E_41C4u32));
    write_u32(platform::rel(0x8082_80DCusize), local_20);
    write_u32(platform::rel(0x8082_80E0usize), local_24);
    write_u32(platform::rel(0x8082_80E4usize), local_28);
    write_u32(platform::rel(0x8082_80E8usize), local_14);
    write_u32(platform::rel(0x8082_80ECusize), local_18);
    write_u32(platform::rel(0x8082_80F0usize), local_1c);
    write_u32(platform::rel(0x8082_80F4usize), global_28);
    write_u32(platform::rel(0x8082_80F8usize), local_c);
    write_u32(platform::rel(0x8082_80FCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_80D0u32), platform::rel(0x8064_C220u32), platform::rel(0x8082_80C0u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064C280` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8064c280(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8064C310` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8064c310(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8064C460`.
///
/// # Original (untabled)
/// - Address: `0x8064C7E0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_8064c460_8064c7e0(this: usize) -> u32 {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x380, 0);
    write_u32(this + 0x120, field_120 | 8);
    call2(platform::rel(0x8064_C460usize), this as u32, 0);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064C820` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8064c700_8064c820(this: usize) -> u32 {
    let object_3f4 = read_u32(this + 0x3F4) as usize;
    let method = read_u32(object_3f4 + 0x1C) as usize;
    call1(method, (this + 0x3F4) as u32);
    let object_46c = read_u32(this + 0x46C) as usize;
    let method_2 = read_u32(object_46c + 0x14) as usize;
    call1(method_2, (this + 0x46C) as u32);
    let field_498 = read_u32(this + 0x498);
    if field_498 == 0 {
        call2(platform::rel(0x8064_C700usize), this as u32, 0);
        write_u32(this + 0x498, 1);
        call1(platform::rel(0x8064_C620usize), this as u32);
        return 1;
    }
    if field_498 == 1 {
        let result_5 = call1(0x8016_9020, (this + 0x434) as u32);
        if result_5 != 0 {
            call2(platform::rel(0x8064_C700usize), this as u32, 1);
            write_u32(this + 0x498, 2);
        }
        call1(platform::rel(0x8064_C620usize), this as u32);
        return 1;
    }
    call1(platform::rel(0x8064_C620usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064C930` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064c930() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064C940` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_80168400_8064c940(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, arg4.wrapping_add(0x3F4));
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x807E_424Cu32));
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8180, arg4.wrapping_add(0x3F4), chosen, (stack + 0x38) as u32);
    let global = read_f32(platform::rel(0x807C_8600usize));
    let global_2 = read_f32(platform::rel(0x807C_8604usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 8) as u32, global, global_2, global);
    let result_5 = call3(0x801C_0540, (stack + 0x38) as u32, (stack + 8) as u32, (stack + 0x38) as u32);
    let local_5c = read_f32(stack + 0x54);
    let local_4c = read_f32(stack + 0x44);
    write_f32(this, local_4c);
    write_f32(this + 4, local_5c);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064C9F0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_80166a70_8064c9f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x46C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x434) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x434), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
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
/// - Address: `0x8064CA90` (`d_basesNP`), 264 bytes.
pub unsafe fn create_8064ca90() -> u32 {
    let result = call1(0x8016_28C0, 0x6F0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_44E0u32));
        call2(0x8016_A740, result.wrapping_add(0x3D0), platform::rel(0x807E_44E0u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_8D10, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x430) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x468) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x46C) as usize, 0);
        write_u32(result.wrapping_add(0x470) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x474), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x468) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x490) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x494));
        write_u32(result.wrapping_add(0x494) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x5A8) as usize, 0);
        write_u32(result.wrapping_add(0x5AC) as usize, 0);
        write_u8(result.wrapping_add(0x5B0) as usize, 0);
        write_u8(result.wrapping_add(0x5B1) as usize, 0);
        write_u32(result.wrapping_add(0x5B4) as usize, 0);
        write_u32(result.wrapping_add(0x5B8) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x5BC));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x6D0) as usize, 0);
        write_u32(result.wrapping_add(0x6D4) as usize, 0);
        write_u8(result.wrapping_add(0x6D8) as usize, 0);
        write_u8(result.wrapping_add(0x6D9) as usize, 0);
        write_u32(result.wrapping_add(0x6DC) as usize, 0);
        write_u32(result.wrapping_add(0x6E0) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064CBA0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8064cd60_8064cba0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x6E4, field_4 & 0xF);
    write_u32(this + 0x6E8, (field_4 >> 4) & 0xF);
    call2(platform::rel(0x8064_CD60usize), this as u32, field_4 & 0xF);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_8110u32));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8064CD50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8064cd50() -> u32 {
    1
}

/// Stores 7 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8064D030` (`d_basesNP`), 92 bytes.
pub unsafe fn copy_into_e8_8064d030(this: usize) -> f32 {
    let field_6e8 = read_u32(this + 0x6E8);
    let global = read_f32(platform::rel(0x807C_8630usize));
    let global_2 = read_f32(platform::rel(0x807C_8634usize));
    let field_7f8379ac = read_f32(((field_6e8 << 2).wrapping_add(platform::rel(0x807C_8654u32))) as usize);
    let field_7f8379c0 = read_f32(((field_6e8 << 2).wrapping_add(platform::rel(0x807C_8640u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_8668usize));
    let global_4 = read_f32(platform::rel(0x807C_866Cusize));
    let global_5 = read_f32(platform::rel(0x807C_8670usize));
    write_f32(this + 0xE8, field_7f8379c0);
    write_f32(this + 0xEC, fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(field_7f8379ac)) as f32)));
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global);
    global_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064D090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064d090() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064D130` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064d130() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064D140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064d140() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064D1A0` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_8016d4b0_8064d1a0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x5BC) as u32) != 0 {
            write_u32(this + 0x5BC, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5BC) as u32, 0x8032_9958);
            if ((this + 0x5BC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5BC) as u32, 0);
            }
        }
        if ((this + 0x494) as u32) != 0 {
            write_u32(this + 0x494, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x494) as u32, 0x8032_9958);
            if ((this + 0x494) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x494) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x468) as u32, 0xFFFF_FFFF);
        if ((this + 0x430) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x430) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8016_A780, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064D2A0` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8064d2a0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_45D8usize));
    let global_2 = read_u32(platform::rel(0x807E_45DCusize));
    let global_3 = read_u32(platform::rel(0x807E_45E0usize));
    let global_4 = read_u32(platform::rel(0x807E_45E4usize));
    let global_5 = read_u32(platform::rel(0x807E_45E8usize));
    let global_6 = read_u32(platform::rel(0x807E_45ECusize));
    let global_7 = read_u32(platform::rel(0x807E_45F0usize));
    let global_8 = read_u32(platform::rel(0x807E_45F4usize));
    let global_9 = read_u32(platform::rel(0x807E_45F8usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8110u32), platform::rel(0x807E_4620u32), platform::rel(0x807E_45F0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8110usize), platform::rel(0x807E_4660u32));
    write_u32(platform::rel(0x8082_811Cusize), local_44);
    write_u32(platform::rel(0x8082_8120usize), local_48);
    write_u32(platform::rel(0x8082_8124usize), local_4c);
    write_u32(platform::rel(0x8082_8128usize), local_38);
    write_u32(platform::rel(0x8082_812Cusize), local_3c);
    write_u32(platform::rel(0x8082_8130usize), local_40);
    write_u32(platform::rel(0x8082_8134usize), local_2c);
    write_u32(platform::rel(0x8082_8138usize), local_30);
    write_u32(platform::rel(0x8082_813Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8110u32), platform::rel(0x8064_D460u32), platform::rel(0x8082_8100u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_45FCusize));
    let global_11 = read_u32(platform::rel(0x807E_4600usize));
    let global_12 = read_u32(platform::rel(0x807E_4604usize));
    let global_13 = read_u32(platform::rel(0x807E_4608usize));
    let global_14 = read_u32(platform::rel(0x807E_460Cusize));
    let global_15 = read_u32(platform::rel(0x807E_4610usize));
    let global_16 = read_u32(platform::rel(0x807E_4614usize));
    let global_17 = read_u32(platform::rel(0x807E_4618usize));
    let global_18 = read_u32(platform::rel(0x807E_461Cusize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8150u32), platform::rel(0x807E_4640u32), platform::rel(0x807E_4614u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8150usize), platform::rel(0x807E_4660u32));
    write_u32(platform::rel(0x8082_815Cusize), local_20);
    write_u32(platform::rel(0x8082_8160usize), local_24);
    write_u32(platform::rel(0x8082_8164usize), local_28);
    write_u32(platform::rel(0x8082_8168usize), local_14);
    write_u32(platform::rel(0x8082_816Cusize), local_18);
    write_u32(platform::rel(0x8082_8170usize), local_1c);
    write_u32(platform::rel(0x8082_8174usize), global_10);
    write_u32(platform::rel(0x8082_8178usize), local_c);
    write_u32(platform::rel(0x8082_817Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_8150u32), platform::rel(0x8064_D460u32), platform::rel(0x8082_8140u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064D4C0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8064d4c0(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8064D550` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8064d550(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064D780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064d780() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064D840` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8064da10_8064d840(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8064_DA10usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064D8A0` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_8064d8a0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x14, field_ac);
    write_f32(stack + 0x18, field_b0);
    write_f32(stack + 0x1C, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0xC, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0xE, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x14) as u32, (stack + 0xC) as u32, 1, field_b0, field_ac);
    let local_24 = read_f32(stack + 0x1C);
    let local_20 = read_f32(stack + 0x18);
    let local_1c = read_f32(stack + 0x14);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_1c, local_20, local_24);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064D9A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064d9a0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064DAD0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8006a4b0_8064dad0(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c.wrapping_add(0xFF) & 0xFF <= 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result = call4(method, object_4 as u32, field_4, 0, object_4 as u32);
        chosen = result;
    } else {
        let field_2d = u32::from(read_u8(arg4 + 0x2D));
        let chosen_2: u32;
        if field_2d == 1 {
            let global = read_u32(0x8042_9D60);
            call4(0x8006_A4B0, stack as u32, field_4.wrapping_add(0xAC), field_4, object_4 as u32);
            let result_3 = call4(0x8019_8C30, global, 0x266, stack as u32, 0);
            chosen_2 = result_3;
        } else {
            chosen_2 = field_38c;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064E1C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064e1c0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064E2E0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_8064e2e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064E360` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_8064e360() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_47B0usize));
    let global_2 = read_u32(platform::rel(0x807E_47BCusize));
    let global_3 = read_u32(platform::rel(0x807E_47B4usize));
    let global_4 = read_u32(platform::rel(0x807E_47B8usize));
    let global_5 = read_u32(platform::rel(0x807E_47C0usize));
    let global_6 = read_u32(platform::rel(0x807E_47C4usize));
    let global_7 = read_u32(platform::rel(0x807E_47C8usize));
    let global_8 = read_u32(platform::rel(0x807E_47CCusize));
    let global_9 = read_u32(platform::rel(0x807E_47D0usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_3);
    write_u32(stack + 8, global_4);
    write_u32(stack + 0xC, global_2);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8190u32), platform::rel(0x807E_47D4u32), platform::rel(0x807E_47C8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8190usize), platform::rel(0x807E_47F8u32));
    write_u32(platform::rel(0x8082_819Cusize), local_20);
    write_u32(platform::rel(0x8082_81A0usize), local_24);
    write_u32(platform::rel(0x8082_81A4usize), local_28);
    write_u32(platform::rel(0x8082_81A8usize), local_14);
    write_u32(platform::rel(0x8082_81ACusize), local_18);
    write_u32(platform::rel(0x8082_81B0usize), local_1c);
    write_u32(platform::rel(0x8082_81B4usize), local_8);
    write_u32(platform::rel(0x8082_81B8usize), local_c);
    write_u32(platform::rel(0x8082_81BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_8190u32), platform::rel(0x8064_E470u32), platform::rel(0x8082_8180u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064E4D0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8064e4d0(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8064E560` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8064e560(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8008E770`.
///
/// # Original (untabled)
/// - Address: `0x8064E640` (`d_basesNP`), 128 bytes.
pub unsafe fn call_8008e770_8064e640(this: usize) -> u32 {
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global = read_u32(0x8042_9E98);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let field_2c = read_u32(global.wrapping_add(field_120e.wrapping_mul(0x3B0)).wrapping_add(0x2C) as usize);
    let chosen: u32;
    if field_2c != 0 {
        chosen = global.wrapping_add(field_120e.wrapping_mul(0x3B0));
    } else {
        chosen = 0;
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let result = call4(0x8008_E770, chosen, (this + 0xAC) as u32, global, this as u32);
    let chosen_2: u32;
    if result & 0xFF == field_349 {
        chosen_2 = 1;
    } else {
        chosen_2 = 2;
    }
    chosen_2
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8064E720` (`d_basesNP`), 164 bytes.
pub unsafe fn create_8064e720() -> u32 {
    let result = call1(0x8016_28C0, 0x610);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_4980u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x807E_4980u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x807E_3E98u32));
        call1(0x8016_8D10, result.wrapping_add(0x5BC));
        write_u32(result.wrapping_add(0x5BC) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x5F4) as usize, 0);
        write_u32(result.wrapping_add(0x5F8) as usize, 0);
        write_u32(result.wrapping_add(0x604) as usize, 0);
        write_u32(result.wrapping_add(0x608) as usize, 0);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064E800` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_8064e870_8064e800(this: usize) -> u32 {
    call1(platform::rel(0x8064_E870usize), this as u32);
    call1(platform::rel(0x8064_E7D0usize), this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call1(platform::rel(0x8064_EB50usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    call2(method_2, this as u32, platform::rel(0x8082_8378u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064EA60` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8064eb50_8064ea60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    call1(method_2, (this + 0x544) as u32);
    call1(platform::rel(0x8064_EB50usize), this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064EAC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064eac0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064EAD0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_8016a5d0_8064ead0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_584 = read_u32(this + 0x584) as usize;
        let method = read_u32(object_584 + 0x10) as usize;
        call1(method, (this + 0x584) as u32);
        let object_5bc = read_u32(this + 0x5BC) as usize;
        let method_2 = read_u32(object_5bc + 0x10) as usize;
        call1(method_2, (this + 0x5BC) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544 + 0x10) as usize;
        call1(method_3, (this + 0x544) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8064EC30` (`d_basesNP`), 64 bytes.
pub unsafe fn call_slot_14_8064ec30(this: usize) -> u32 {
    let global = u32::from(read_u8(platform::rel(0x807C_8700usize)));
    if global != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x14) as usize;
        call1(method, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064EEA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064eea0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f000() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f010() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064F020` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_8064f020(this: usize) -> u32 {
    let global = read_u32(platform::rel(0x8082_83E8usize));
    if global == 0 {
        return this as u32;
    }
    let field_600 = read_u32(this + 0x600);
    if field_600.wrapping_sub(2) <= 1 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, platform::rel(0x8082_81F8u32));
        return result;
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, platform::rel(0x8082_8238u32));
    result_2
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x8064F080` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_360_8064f080(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f090() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F370` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f370() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F380` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F4F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f4f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F500` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f500() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f690() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F800` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f800() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8064F810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8064f810() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064F990` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80168400_8064f990(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, arg4.wrapping_add(0x544));
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x807E_4968u32));
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8180, arg4.wrapping_add(0x544), chosen, (stack + 8) as u32);
    let result_4 = call2(0x8016_F130, (stack + 8) as u32, arg3);
    result_4
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064FA10` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_80168d80_8064fa10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5BC) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5BC), 0);
        }
        if arg3.wrapping_add(0x584) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8064FAB0` (`d_basesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_8064fab0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_4C18usize));
    let global_2 = read_u32(platform::rel(0x807E_4C1Cusize));
    let global_3 = read_u32(platform::rel(0x807E_4C20usize));
    let global_4 = read_u32(platform::rel(0x807E_4C24usize));
    let global_5 = read_u32(platform::rel(0x807E_4C28usize));
    let global_6 = read_u32(platform::rel(0x807E_4C2Cusize));
    let global_7 = read_u32(platform::rel(0x807E_4C30usize));
    let global_8 = read_u32(platform::rel(0x807E_4C34usize));
    let global_9 = read_u32(platform::rel(0x807E_4C38usize));
    write_u32(stack + 0xD8, global);
    write_u32(stack + 0xDC, global_2);
    write_u32(stack + 0xE0, global_3);
    write_u32(stack + 0xE4, global_4);
    write_u32(stack + 0xE8, global_5);
    write_u32(stack + 0xEC, global_6);
    write_u32(stack + 0xF0, global_7);
    write_u32(stack + 0xF4, global_8);
    write_u32(stack + 0xF8, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_81F8u32), platform::rel(0x807E_4D14u32), platform::rel(0x807E_4C30u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_81F8usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8204usize), local_f8);
    write_u32(platform::rel(0x8082_8208usize), local_fc);
    write_u32(platform::rel(0x8082_820Cusize), local_100);
    write_u32(platform::rel(0x8082_8210usize), local_ec);
    write_u32(platform::rel(0x8082_8214usize), local_f0);
    write_u32(platform::rel(0x8082_8218usize), local_f4);
    write_u32(platform::rel(0x8082_821Cusize), local_e0);
    write_u32(platform::rel(0x8082_8220usize), local_e4);
    write_u32(platform::rel(0x8082_8224usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_81F8u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_81E8u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807E_4C3Cusize));
    let global_11 = read_u32(platform::rel(0x807E_4C40usize));
    let global_12 = read_u32(platform::rel(0x807E_4C44usize));
    let global_13 = read_u32(platform::rel(0x807E_4C48usize));
    let global_14 = read_u32(platform::rel(0x807E_4C4Cusize));
    let global_15 = read_u32(platform::rel(0x807E_4C50usize));
    let global_16 = read_u32(platform::rel(0x807E_4C54usize));
    let global_17 = read_u32(platform::rel(0x807E_4C58usize));
    let global_18 = read_u32(platform::rel(0x807E_4C5Cusize));
    write_u32(stack + 0xB4, global_10);
    write_u32(stack + 0xB8, global_11);
    write_u32(stack + 0xBC, global_12);
    write_u32(stack + 0xC0, global_13);
    write_u32(stack + 0xC4, global_14);
    write_u32(stack + 0xC8, global_15);
    write_u32(stack + 0xCC, global_16);
    write_u32(stack + 0xD0, global_17);
    write_u32(stack + 0xD4, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8238u32), platform::rel(0x807E_4D4Cu32), platform::rel(0x807E_4C54u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_8238usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8244usize), local_d4);
    write_u32(platform::rel(0x8082_8248usize), local_d8);
    write_u32(platform::rel(0x8082_824Cusize), local_dc);
    write_u32(platform::rel(0x8082_8250usize), local_c8);
    write_u32(platform::rel(0x8082_8254usize), local_cc);
    write_u32(platform::rel(0x8082_8258usize), local_d0);
    write_u32(platform::rel(0x8082_825Cusize), local_bc);
    write_u32(platform::rel(0x8082_8260usize), local_c0);
    write_u32(platform::rel(0x8082_8264usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8238u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_8228u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807E_4C60usize));
    let global_20 = read_u32(platform::rel(0x807E_4C64usize));
    let global_21 = read_u32(platform::rel(0x807E_4C68usize));
    let global_22 = read_u32(platform::rel(0x807E_4C6Cusize));
    let global_23 = read_u32(platform::rel(0x807E_4C70usize));
    let global_24 = read_u32(platform::rel(0x807E_4C74usize));
    let global_25 = read_u32(platform::rel(0x807E_4C78usize));
    let global_26 = read_u32(platform::rel(0x807E_4C7Cusize));
    let global_27 = read_u32(platform::rel(0x807E_4C80usize));
    write_u32(stack + 0x90, global_19);
    write_u32(stack + 0x94, global_20);
    write_u32(stack + 0x98, global_21);
    write_u32(stack + 0x9C, global_22);
    write_u32(stack + 0xA0, global_23);
    write_u32(stack + 0xA4, global_24);
    write_u32(stack + 0xA8, global_25);
    write_u32(stack + 0xAC, global_26);
    write_u32(stack + 0xB0, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8278u32), platform::rel(0x807E_4D84u32), platform::rel(0x807E_4C78u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_8278usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8284usize), local_b0);
    write_u32(platform::rel(0x8082_8288usize), local_b4);
    write_u32(platform::rel(0x8082_828Cusize), local_b8);
    write_u32(platform::rel(0x8082_8290usize), local_a4);
    write_u32(platform::rel(0x8082_8294usize), local_a8);
    write_u32(platform::rel(0x8082_8298usize), local_ac);
    write_u32(platform::rel(0x8082_829Cusize), local_98);
    write_u32(platform::rel(0x8082_82A0usize), local_9c);
    write_u32(platform::rel(0x8082_82A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8278u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_8268u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807E_4C84usize));
    let global_29 = read_u32(platform::rel(0x807E_4C88usize));
    let global_30 = read_u32(platform::rel(0x807E_4C8Cusize));
    let global_31 = read_u32(platform::rel(0x807E_4C90usize));
    let global_32 = read_u32(platform::rel(0x807E_4C94usize));
    let global_33 = read_u32(platform::rel(0x807E_4C98usize));
    let global_34 = read_u32(platform::rel(0x807E_4C9Cusize));
    let global_35 = read_u32(platform::rel(0x807E_4CA0usize));
    let global_36 = read_u32(platform::rel(0x807E_4CA4usize));
    write_u32(stack + 0x6C, global_28);
    write_u32(stack + 0x70, global_29);
    write_u32(stack + 0x74, global_30);
    write_u32(stack + 0x78, global_31);
    write_u32(stack + 0x7C, global_32);
    write_u32(stack + 0x80, global_33);
    write_u32(stack + 0x84, global_34);
    write_u32(stack + 0x88, global_35);
    write_u32(stack + 0x8C, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_82B8u32), platform::rel(0x807E_4DBCu32), platform::rel(0x807E_4C9Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_82B8usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_82C4usize), local_8c);
    write_u32(platform::rel(0x8082_82C8usize), local_90);
    write_u32(platform::rel(0x8082_82CCusize), local_94);
    write_u32(platform::rel(0x8082_82D0usize), local_80);
    write_u32(platform::rel(0x8082_82D4usize), local_84);
    write_u32(platform::rel(0x8082_82D8usize), local_88);
    write_u32(platform::rel(0x8082_82DCusize), local_74);
    write_u32(platform::rel(0x8082_82E0usize), local_78);
    write_u32(platform::rel(0x8082_82E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_82B8u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_82A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807E_4CA8usize));
    let global_38 = read_u32(platform::rel(0x807E_4CACusize));
    let global_39 = read_u32(platform::rel(0x807E_4CB0usize));
    let global_40 = read_u32(platform::rel(0x807E_4CB4usize));
    let global_41 = read_u32(platform::rel(0x807E_4CB8usize));
    let global_42 = read_u32(platform::rel(0x807E_4CBCusize));
    let global_43 = read_u32(platform::rel(0x807E_4CC0usize));
    let global_44 = read_u32(platform::rel(0x807E_4CC4usize));
    let global_45 = read_u32(platform::rel(0x807E_4CC8usize));
    write_u32(stack + 0x48, global_37);
    write_u32(stack + 0x4C, global_38);
    write_u32(stack + 0x50, global_39);
    write_u32(stack + 0x54, global_40);
    write_u32(stack + 0x58, global_41);
    write_u32(stack + 0x5C, global_42);
    write_u32(stack + 0x60, global_43);
    write_u32(stack + 0x64, global_44);
    write_u32(stack + 0x68, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_82F8u32), platform::rel(0x807E_4DF4u32), platform::rel(0x807E_4CC0u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_82F8usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8304usize), local_68);
    write_u32(platform::rel(0x8082_8308usize), local_6c);
    write_u32(platform::rel(0x8082_830Cusize), local_70);
    write_u32(platform::rel(0x8082_8310usize), local_5c);
    write_u32(platform::rel(0x8082_8314usize), local_60);
    write_u32(platform::rel(0x8082_8318usize), local_64);
    write_u32(platform::rel(0x8082_831Cusize), local_50);
    write_u32(platform::rel(0x8082_8320usize), local_54);
    write_u32(platform::rel(0x8082_8324usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_82F8u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_82E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807E_4CCCusize));
    let global_47 = read_u32(platform::rel(0x807E_4CD0usize));
    let global_48 = read_u32(platform::rel(0x807E_4CD4usize));
    let global_49 = read_u32(platform::rel(0x807E_4CD8usize));
    let global_50 = read_u32(platform::rel(0x807E_4CDCusize));
    let global_51 = read_u32(platform::rel(0x807E_4CE0usize));
    let global_52 = read_u32(platform::rel(0x807E_4CE4usize));
    let global_53 = read_u32(platform::rel(0x807E_4CE8usize));
    let global_54 = read_u32(platform::rel(0x807E_4CECusize));
    write_u32(stack + 0x24, global_46);
    write_u32(stack + 0x28, global_47);
    write_u32(stack + 0x2C, global_48);
    write_u32(stack + 0x30, global_49);
    write_u32(stack + 0x34, global_50);
    write_u32(stack + 0x38, global_51);
    write_u32(stack + 0x3C, global_52);
    write_u32(stack + 0x40, global_53);
    write_u32(stack + 0x44, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8338u32), platform::rel(0x807E_4E2Cu32), platform::rel(0x807E_4CE4u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8338usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8344usize), local_44);
    write_u32(platform::rel(0x8082_8348usize), local_48);
    write_u32(platform::rel(0x8082_834Cusize), local_4c);
    write_u32(platform::rel(0x8082_8350usize), local_38);
    write_u32(platform::rel(0x8082_8354usize), local_3c);
    write_u32(platform::rel(0x8082_8358usize), local_40);
    write_u32(platform::rel(0x8082_835Cusize), local_2c);
    write_u32(platform::rel(0x8082_8360usize), local_30);
    write_u32(platform::rel(0x8082_8364usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8338u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_8328u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807E_4CF0usize));
    let global_56 = read_u32(platform::rel(0x807E_4CF4usize));
    let global_57 = read_u32(platform::rel(0x807E_4CF8usize));
    let global_58 = read_u32(platform::rel(0x807E_4CFCusize));
    let global_59 = read_u32(platform::rel(0x807E_4D00usize));
    let global_60 = read_u32(platform::rel(0x807E_4D04usize));
    let global_61 = read_u32(platform::rel(0x807E_4D08usize));
    let global_62 = read_u32(platform::rel(0x807E_4D0Cusize));
    let global_63 = read_u32(platform::rel(0x807E_4D10usize));
    write_u32(stack, global_55);
    write_u32(stack + 4, global_56);
    write_u32(stack + 8, global_57);
    write_u32(stack + 0xC, global_58);
    write_u32(stack + 0x10, global_59);
    write_u32(stack + 0x14, global_60);
    write_u32(stack + 0x18, global_61);
    write_u32(stack + 0x1C, global_62);
    write_u32(stack + 0x20, global_63);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8378u32), platform::rel(0x807E_4E64u32), platform::rel(0x807E_4D08u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8378usize), platform::rel(0x807E_4E98u32));
    write_u32(platform::rel(0x8082_8384usize), local_20);
    write_u32(platform::rel(0x8082_8388usize), local_24);
    write_u32(platform::rel(0x8082_838Cusize), local_28);
    write_u32(platform::rel(0x8082_8390usize), local_14);
    write_u32(platform::rel(0x8082_8394usize), local_18);
    write_u32(platform::rel(0x8082_8398usize), local_1c);
    write_u32(platform::rel(0x8082_839Cusize), global_55);
    write_u32(platform::rel(0x8082_83A0usize), local_c);
    write_u32(platform::rel(0x8082_83A4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8082_8378u32), platform::rel(0x8065_0020u32), platform::rel(0x8082_8368u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80650080` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80650080(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80650110` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80650110(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80650280` (`d_basesNP`), 100 bytes.
pub unsafe fn destroy_80650280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x18) != 0 {
                call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806502F0` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_806502f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x18) != 0 {
            call2(0x8015_F9F0, arg3.wrapping_add(0x18), 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80650480` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8006a1c0_80650480(this: usize) -> u32 {
    write_u8(this + 0x3DC, 0);
    let result = call1(0x8006_A1C0, this as u32);
    if result & 0xFF != 0 {
        let field_3e0 = read_u32(this + 0x3E0);
        if (field_3e0 as i32) > 0 {
            write_u32(this + 0x3E0, field_3e0.wrapping_sub(1));
        }
        let field_3e0_2 = read_u32(this + 0x3E0);
        if field_3e0_2 == 0 {
            let field_3d8 = read_u32(this + 0x3D8);
            write_u32(this + 0x3D8, field_3d8.wrapping_add(1));
        }
    }
    let field_3d8_2 = read_u32(this + 0x3D8);
    if field_3d8_2 == 1 {
        write_u8(this + 0x3DC, 1);
        write_u32(this + 0x3D8, 0);
    }
    call2(0x8006_4F50, this as u32, 2);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80650520` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80650520() -> u32 {
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80650530` (`d_basesNP`), 68 bytes.
pub unsafe fn call_80162510_80650530(arg3: u32) -> u32 {
    let global = read_u32(platform::rel(0x8082_83E8usize));
    if global != 0 {
        call1(0x8016_2510, arg3);
        write_u32(platform::rel(0x8082_83E8usize), 0);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80650580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80650580() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80650590` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80650590() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806505A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806505a0() {
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80650680` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_80650680(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80650690` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_80650690(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x806506A0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_806506a0(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x80650700` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_80650700(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80650710` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_80650710(this: usize) -> u32 {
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
/// - Address: `0x80650730` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_80650730(this: usize) -> u32 {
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
/// - Address: `0x80650750` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_80650750(this: usize) -> u32 {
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
/// - Address: `0x80650770` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_80650770(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80650780` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_80650780(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80650790` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80650790(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x806507A0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_806507a0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x806507B0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_806507b0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806507C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_806507c0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x806507D0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_806507d0(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806507E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806507e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806509E0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806509e0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80650A70` (`d_basesNP`), 132 bytes.
pub unsafe fn create_80650a70() -> u32 {
    let result = call1(0x8016_28C0, 0x5E0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_51C0u32));
        call2(0x8006_9020, result.wrapping_add(0x3D4), platform::rel(0x807E_51C0u32));
        write_u32(result.wrapping_add(0x3F0) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x3F4), 0x8016_9CD0, 0x8016_9D20, 0x40, 5);
        call1(0x800D_B6F0, result.wrapping_add(0x534));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80650B60` (`d_basesNP`), 228 bytes.
pub unsafe fn step_through_80650e60_80650b60(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_8740usize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807C_8744usize));
    let global_3 = read_f32(platform::rel(0x807C_8748usize));
    let global_4 = read_f32(platform::rel(0x807C_874Cusize));
    write_u32(this + 0x5DC, field_4 & 0xF);
    write_f32(this + 0x5A8, field_ac);
    write_f32(this + 0x5AC, field_b0);
    write_f32(this + 0x5BC, field_ac);
    write_f32(this + 0x5C0, field_b0);
    write_f32(this + 0x5D0, field_ac);
    write_f32(this + 0x5D4, field_b0);
    write_f32(this + 0x5D8, global);
    write_f32(this + 0x5B0, global_2);
    write_f32(this + 0x5C4, global_3);
    write_f32(this + 0xB4, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x8065_0E60usize), fn(u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_3, global_2, global, field_b0, field_ac);
    let global_5 = read_f32(platform::rel(0x807C_8750usize));
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0xC000);
    write_u16(this + 0x104, 0);
    write_u16(this + 0x5B4, 0);
    write_u16(this + 0x5B6, 0xC000);
    write_u16(this + 0x5B8, 0);
    write_u16(this + 0x5C8, 0);
    write_u16(this + 0x5CA, 0xC000);
    write_u16(this + 0x5CC, 0);
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call3(method, (this + 0x394) as u32, platform::rel(0x8082_8400u32), 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80650C50` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80650c50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80650CA0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_80650d40_80650ca0(arg3: u32) -> u32 {
    call4(platform::rel(0x8065_0D40usize), arg3, arg3.wrapping_add(0xAC), arg3.wrapping_add(0x100), 0);
    call4(platform::rel(0x8065_0D40usize), arg3, arg3.wrapping_add(0xAC), arg3.wrapping_add(0x100), 3);
    call4(platform::rel(0x8065_0D40usize), arg3, arg3.wrapping_add(0x5A8), arg3.wrapping_add(0x5B4), 1);
    call4(platform::rel(0x8065_0D40usize), arg3, arg3.wrapping_add(0x5D0), arg3.wrapping_add(0x5B4), 4);
    call4(platform::rel(0x8065_0D40usize), arg3, arg3.wrapping_add(0x5BC), arg3.wrapping_add(0x5C8), 2);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80650D30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80650d30() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651000() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651010() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651020() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80651030` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_800dae00_80651030(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x534) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x534), 0);
        }
        call4(0x802D_CA98, arg3.wrapping_add(0x3F4), 0x8016_9D20, 0x40, 5);
        call2(0x8006_9060, arg3.wrapping_add(0x3D4), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80651230` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80651230(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806512C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806512c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806514A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806514a0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806514B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806514b0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806514C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806514c0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806518F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806518f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651900` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651960` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651960() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651970` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651980` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651980() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80651A50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80651a50() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80651C30` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80651c30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80651C90` (`d_basesNP`), 680 bytes.
pub unsafe fn step_through_802dc9a0_80651c90() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(platform::rel(0x8082_8430usize), 0);
    call5(0x802D_C9A0, platform::rel(0x8082_8434u32), platform::rel(0x8065_1F40u32), platform::rel(0x8065_1350u32), 0xC, 0x28);
    let global = read_u32(platform::rel(0x807E_5414usize));
    let global_2 = read_u32(platform::rel(0x807E_5418usize));
    let global_3 = read_u32(platform::rel(0x807E_541Cusize));
    let global_4 = read_u32(platform::rel(0x807E_5420usize));
    let global_5 = read_u32(platform::rel(0x807E_5424usize));
    let global_6 = read_u32(platform::rel(0x807E_5428usize));
    let global_7 = read_u32(platform::rel(0x807E_542Cusize));
    let global_8 = read_u32(platform::rel(0x807E_5430usize));
    let global_9 = read_u32(platform::rel(0x807E_5434usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8620u32), platform::rel(0x807E_5480u32), platform::rel(0x807E_542Cu32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_8620usize), platform::rel(0x807E_54E0u32));
    write_u32(platform::rel(0x8082_862Cusize), local_68);
    write_u32(platform::rel(0x8082_8630usize), local_6c);
    write_u32(platform::rel(0x8082_8634usize), local_70);
    write_u32(platform::rel(0x8082_8638usize), local_5c);
    write_u32(platform::rel(0x8082_863Cusize), local_60);
    write_u32(platform::rel(0x8082_8640usize), local_64);
    write_u32(platform::rel(0x8082_8644usize), local_50);
    write_u32(platform::rel(0x8082_8648usize), local_54);
    write_u32(platform::rel(0x8082_864Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8620u32), platform::rel(0x8065_1F60u32), platform::rel(0x8082_8614u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_5438usize));
    let global_11 = read_u32(platform::rel(0x807E_543Cusize));
    let global_12 = read_u32(platform::rel(0x807E_5440usize));
    let global_13 = read_u32(platform::rel(0x807E_5444usize));
    let global_14 = read_u32(platform::rel(0x807E_5448usize));
    let global_15 = read_u32(platform::rel(0x807E_544Cusize));
    let global_16 = read_u32(platform::rel(0x807E_5450usize));
    let global_17 = read_u32(platform::rel(0x807E_5454usize));
    let global_18 = read_u32(platform::rel(0x807E_5458usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8660u32), platform::rel(0x807E_54A0u32), platform::rel(0x807E_5450u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8660usize), platform::rel(0x807E_54E0u32));
    write_u32(platform::rel(0x8082_866Cusize), local_44);
    write_u32(platform::rel(0x8082_8670usize), local_48);
    write_u32(platform::rel(0x8082_8674usize), local_4c);
    write_u32(platform::rel(0x8082_8678usize), local_38);
    write_u32(platform::rel(0x8082_867Cusize), local_3c);
    write_u32(platform::rel(0x8082_8680usize), local_40);
    write_u32(platform::rel(0x8082_8684usize), local_2c);
    write_u32(platform::rel(0x8082_8688usize), local_30);
    write_u32(platform::rel(0x8082_868Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8660u32), platform::rel(0x8065_1F60u32), platform::rel(0x8082_8650u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_545Cusize));
    let global_20 = read_u32(platform::rel(0x807E_5460usize));
    let global_21 = read_u32(platform::rel(0x807E_5464usize));
    let global_22 = read_u32(platform::rel(0x807E_5468usize));
    let global_23 = read_u32(platform::rel(0x807E_546Cusize));
    let global_24 = read_u32(platform::rel(0x807E_5470usize));
    let global_25 = read_u32(platform::rel(0x807E_5474usize));
    let global_26 = read_u32(platform::rel(0x807E_5478usize));
    let global_27 = read_u32(platform::rel(0x807E_547Cusize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_86A0u32), platform::rel(0x807E_54C0u32), platform::rel(0x807E_5474u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_86A0usize), platform::rel(0x807E_54E0u32));
    write_u32(platform::rel(0x8082_86ACusize), local_20);
    write_u32(platform::rel(0x8082_86B0usize), local_24);
    write_u32(platform::rel(0x8082_86B4usize), local_28);
    write_u32(platform::rel(0x8082_86B8usize), local_14);
    write_u32(platform::rel(0x8082_86BCusize), local_18);
    write_u32(platform::rel(0x8082_86C0usize), local_1c);
    write_u32(platform::rel(0x8082_86C4usize), global_19);
    write_u32(platform::rel(0x8082_86C8usize), local_c);
    write_u32(platform::rel(0x8082_86CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x8082_86A0u32), platform::rel(0x8065_1F60u32), platform::rel(0x8082_8690u32), local_c, global_19, local_1c, local_18, local_14);
    result_7
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80651F40` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_0_80651f40(this: usize) {
    write_u32(this, platform::rel(0x807E_5408u32));
    write_u32(this + 4, 0xFFFF_FFFF);
    write_u32(this + 8, 0xFFFF_FFFF);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80651FC0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80651fc0(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80652050` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80652050(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652150` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80652340_80652150(this: usize) -> u32 {
    call1(platform::rel(0x8065_2340usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_86E0u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806521A0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_80652230_806521a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8065_2230usize), this as u32);
    call1(platform::rel(0x8065_2310usize), this as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80652220` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80652220() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806523F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806523f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80652400` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80652400() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652450` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80652450(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8016_A780, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806524D0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806524d0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_5638usize));
    let global_2 = read_u32(platform::rel(0x807E_5644usize));
    let global_3 = read_u32(platform::rel(0x807E_563Cusize));
    let global_4 = read_u32(platform::rel(0x807E_5640usize));
    let global_5 = read_u32(platform::rel(0x807E_5648usize));
    let global_6 = read_u32(platform::rel(0x807E_564Cusize));
    let global_7 = read_u32(platform::rel(0x807E_5650usize));
    let global_8 = read_u32(platform::rel(0x807E_5654usize));
    let global_9 = read_u32(platform::rel(0x807E_5658usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_3);
    write_u32(stack + 8, global_4);
    write_u32(stack + 0xC, global_2);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_86E0u32), platform::rel(0x807E_565Cu32), platform::rel(0x807E_5650u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_86E0usize), platform::rel(0x807E_5678u32));
    write_u32(platform::rel(0x8082_86ECusize), local_20);
    write_u32(platform::rel(0x8082_86F0usize), local_24);
    write_u32(platform::rel(0x8082_86F4usize), local_28);
    write_u32(platform::rel(0x8082_86F8usize), local_14);
    write_u32(platform::rel(0x8082_86FCusize), local_18);
    write_u32(platform::rel(0x8082_8700usize), local_1c);
    write_u32(platform::rel(0x8082_8704usize), local_8);
    write_u32(platform::rel(0x8082_8708usize), local_c);
    write_u32(platform::rel(0x8082_870Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_86E0u32), platform::rel(0x8065_25E0u32), platform::rel(0x8082_86D0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652640` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80652640(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806526D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806526d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806527B0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_80077810_806527b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global = u32::from(read_u8(0x8042_9D28));
    let global_2 = read_u32(0x8042_9DD0);
    write_u32(stack + 4, fctiwz(field_ac));
    write_u32(stack + 0xC, fctiwz(-field_b0));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    let result = call4(0x8007_7810, global_2, local_c & 0xFFFF, local_14 & 0xFFFF, global);
    let chosen: u32;
    if result != 0 {
        let pointer = read_u32(0x8042_9D14) as usize;
        let field_0 = u32::from(read_u8(pointer));
        write_u8(pointer, (field_0 | 1) as u8);
        chosen = 2;
    } else {
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_8780u32));
        let field_38f = u32::from(read_u8(this + 0x38F));
        write_u8(this + 0x1E8, field_38f as u8);
        call1(0x8008_C330, (this + 0x148) as u32);
        write_u8(this + 0x392, 0xFF);
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652870` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_80066740_80652870(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_392 = u32::from(read_u8(this + 0x392));
    if (field_392 as i8 as u32) != 0xFFFF_FFFF {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack, field_ac);
        let global = read_u32(0x8042_9D40);
        write_f32(stack + 4, field_b0);
        write_f32(stack + 8, field_b4);
        let field_38f = u32::from(read_u8(this + 0x38F));
        let method_call = platform::guest_fn!(0x8006_6740, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(global, stack as u32, 1, field_38f, field_b0, field_ac);
        let field_b0_2 = read_f32(this + 0xB0);
        let field_ac_2 = read_f32(this + 0xAC);
        let global_2 = read_u32(0x8042_9DD0);
        let field_38f_2 = u32::from(read_u8(this + 0x38F));
        write_u32(stack + 0x14, fctiwz(field_ac_2));
        write_u32(stack + 0x1C, fctiwz(-field_b0_2));
        let local_1c = read_u32(stack + 0x14);
        let local_24 = read_u32(stack + 0x1C);
        call4(0x8007_77B0, global_2, local_1c & 0xFFFF, local_24 & 0xFFFF, field_38f_2);
        call2(0x8006_4D10, this as u32, 1);
    } else {
        call2(0x8006_4F50, this as u32, 0);
        write_u8(this + 0x392, 0xFF);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80652940` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80652940() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652950` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80056cf0_80652950(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call2(0x8005_6CF0, object_4 as u32, 0x2B);
        let chosen_2: u32;
        if result != 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_2 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_2 as usize));
            write_u8(object_4_2 + 0x392, field_0 as u8);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80652A20` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80652a20() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_579Cu32));
    }
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80652A70` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80652a70() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80652A80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80652a80() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80652A90` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80652a90() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652AA0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80652aa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80652B00` (`d_basesNP`), 244 bytes.
pub unsafe fn create_80652b00() -> u32 {
    let result = call1(0x8016_28C0, 0x598);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_B0F4u32));
        call2(0x8016_A740, result.wrapping_add(0x3E8), platform::rel(0x807E_B0F4u32));
        write_u32(result.wrapping_add(0x404) as usize, 0x8031_7860);
        let global = read_f32(platform::rel(0x807C_87A8usize));
        write_f32(result.wrapping_add(0x414) as usize, global);
        write_u32(result.wrapping_add(0x418) as usize, 0);
        write_u32(result.wrapping_add(0x41C) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_58A0u32));
        call2(0x8006_9020, result.wrapping_add(0x420), platform::rel(0x807E_58A0u32));
        write_u32(result.wrapping_add(0x43C) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x440));
        call1(0x8016_8D10, result.wrapping_add(0x44C));
        write_u32(result.wrapping_add(0x44C) as usize, platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x484) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x488) as usize, 0);
        write_u32(result.wrapping_add(0x48C) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x490), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x484) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x4AC) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x4B0));
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652C00` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_8016a780_80652c00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x3E8), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652E20` (`d_basesNP`), 432 bytes.
pub unsafe fn step_through_80061820_80652e20(this: usize) -> u32 {
    let result = call1(0x8006_1820, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global = read_f32(platform::rel(0x807C_87B0usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        write_u16(this + 0x104, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xF0) as usize;
        let method_call = platform::guest_fn!(method, fn(u32) -> f32);
        let result_2 = method_call(this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x807C_87B4usize));
        let method_2 = read_u32(object_60_2 + 0xF0) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
        let result_3 = method_call(this as u32);
        let global_3 = read_f32(platform::rel(0x807C_87B4usize));
        let global_4 = read_f32(platform::rel(0x807C_87A8usize));
        write_f32(this + 0x320, global_4);
        write_f32(this + 0x324, global_4);
        write_f32(this + 0x318, (f64::from(global_3) * f64::from(result_3)) as f32);
        write_f32(this + 0x31C, (f64::from(global_2) * f64::from(result_2)) as f32);
        write_f32(this + 0xD0, global_4);
        write_f32(this + 0xD4, global_4);
        write_f32(this + 0xD8, global_4);
        let object_404 = read_u32(this + 0x404) as usize;
        let method_3 = read_u32(object_404 + 8) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x404) as u32, (this + 0x3E8) as u32, 2, (f64::from(global_3) * f64::from(result_3)) as f32, global_3);
        call1(platform::rel(0x8065_2C70usize), this as u32);
        let global_5 = read_f32(platform::rel(0x807C_87B8usize));
        let global_6 = read_f32(platform::rel(0x807C_87BCusize));
        let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x4B0) as u32, this as u32, 0, 0, 0, 3, 0, 0, global_5, global_6, global_6, global_5);
        let result_7 = call1(0x8006_1950, this as u32);
        if result_7 == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394 + 0x18) as usize;
            call2(method_4, (this + 0x394) as u32, 0x8035_5CD0);
        } else {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_5, (this + 0x394) as u32, platform::rel(0x8082_871Cu32));
        }
        let field_3e2 = u32::from(read_u8(this + 0x3E2));
        let chosen_2: f32;
        if field_3e2 != 0 {
            let global_7 = read_f32(platform::rel(0x807C_87B0usize));
            chosen_2 = global_7;
        } else {
            let global_8 = read_f32(platform::rel(0x807C_87A8usize));
            chosen_2 = global_8;
        }
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x44C) as u32, chosen_2);
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x484) as u32, 0, chosen_2);
        call1(platform::rel(0x8067_62A0usize), this as u32);
        chosen = 1;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80652FD0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80652fd0() -> f32 {
    let global = read_f32(platform::rel(0x807C_87ACusize));
    global
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80652FE0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_800618f0_80652fe0(this: usize) -> u32 {
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 != 0 {
        let result = call1(0x8006_18F0, this as u32);
        if result != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x10) as usize;
            call1(method, (this + 0x394) as u32);
            let field_3e2 = u32::from(read_u8(this + 0x3E2));
            let chosen: f32;
            if field_3e2 != 0 {
                let global = read_f32(platform::rel(0x807C_87B0usize));
                chosen = global;
            } else {
                let global_2 = read_f32(platform::rel(0x807C_87A8usize));
                chosen = global_2;
            }
            let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
            method_call((this + 0x44C) as u32, chosen);
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
            method_call((this + 0x484) as u32, 0, chosen);
            call1(0x8007_FDA0, (this + 0x4B0) as u32);
            call1(platform::rel(0x8067_62A0usize), this as u32);
            return 1;
        }
        call2(0x8006_4D10, this as u32, 1);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        let field_3e2_2 = u32::from(read_u8(this + 0x3E2));
        let chosen_2: f32;
        if field_3e2_2 != 0 {
            let global_3 = read_f32(platform::rel(0x807C_87B0usize));
            chosen_2 = global_3;
        } else {
            let global_4 = read_f32(platform::rel(0x807C_87A8usize));
            chosen_2 = global_4;
        }
        let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
        method_call((this + 0x44C) as u32, chosen_2);
        let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
        method_call((this + 0x484) as u32, 0, chosen_2);
        call1(0x8007_FDA0, (this + 0x4B0) as u32);
        call1(platform::rel(0x8067_62A0usize), this as u32);
    }
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806530B0` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8006ced0_806530b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_3d0 = read_u32(this + 0x3D0);
    let chosen: u32;
    if field_3d0 == 0 {
        chosen = 1;
    } else {
        call2(0x8006_CED0, (stack + 4) as u32, this as u32);
        let local_c = read_f32(stack + 4);
        let local_10 = read_f32(stack + 8);
        let local_14 = read_f32(stack + 0xC);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, local_c, local_10, local_14);
        let field_104 = u32::from(read_u16(this + 0x104));
        write_u16(stack, field_104 as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x440) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x440) as u32, (this + 0xDC) as u32);
        let object_440 = read_u32(this + 0x440) as usize;
        let method = read_u32(object_440 + 0x14) as usize;
        call1(method, (this + 0x440) as u32);
        let result_7 = call1(0x8006_18B0, this as u32);
        chosen = result_7;
    }
    chosen
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80653160` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80653160(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x4B0));
    1
}

/// Calls `0x8007F900`.
///
/// # Original (untabled)
/// - Address: `0x80653190` (`d_basesNP`), 52 bytes.
pub unsafe fn call_8007f900_80653190(this: usize) -> u32 {
    let field_3e4 = u32::from(read_u8(this + 0x3E4));
    if field_3e4.wrapping_sub(2) <= 1 {
        let field_3e0 = read_u16(this + 0x3E0) as i16 as u32;
        write_u16(this + 0x104, 0u32.wrapping_sub(0u32.wrapping_sub(field_3e0)) as u16);
    } else {
        write_u16(this + 0x104, 0);
    }
    let result = call2(0x8007_F900, (this + 0x4B0) as u32, field_3e4);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806531D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806531d0() {
}

/// Calls `0x800619C0`.
///
/// # Original (untabled)
/// - Address: `0x806531E0` (`d_basesNP`), 88 bytes.
pub unsafe fn call_800619c0_806531e0(this: usize) -> u32 {
    call1(0x8006_19C0, this as u32);
    let field_3e4 = u32::from(read_u8(this + 0x3E4));
    if field_3e4.wrapping_sub(2) <= 1 {
        let field_3e0 = read_u16(this + 0x3E0) as i16 as u32;
        write_u16(this + 0x104, 0u32.wrapping_sub(0u32.wrapping_sub(field_3e0)) as u16);
    } else {
        write_u16(this + 0x104, 0);
    }
    field_3e4
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80653240` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_8007f810_80653240(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x4B0), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x484), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x44C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x44C), 0);
        }
        call2(0x8016_A340, arg3.wrapping_add(0x440), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x420), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8016_A780, arg3.wrapping_add(0x3E8), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80653300` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_806534f0_80653300() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_59C0usize));
    let global_2 = read_u32(platform::rel(0x807E_59C4usize));
    let global_3 = read_u32(platform::rel(0x807E_59C8usize));
    let global_4 = read_u32(platform::rel(0x807E_59CCusize));
    let global_5 = read_u32(platform::rel(0x807E_59D0usize));
    let global_6 = read_u32(platform::rel(0x807E_59D4usize));
    let global_7 = read_u32(platform::rel(0x807E_59D8usize));
    let global_8 = read_u32(platform::rel(0x807E_59DCusize));
    let global_9 = read_u32(platform::rel(0x807E_59E0usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8065_34F0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_59D8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_871Cu32), platform::rel(0x807E_59E4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8728usize), local_20);
    write_u32(platform::rel(0x8082_872Cusize), local_24);
    write_u32(platform::rel(0x8082_8730usize), local_28);
    write_u32(platform::rel(0x8082_8734usize), local_14);
    write_u32(platform::rel(0x8082_8738usize), local_18);
    write_u32(platform::rel(0x8082_873Cusize), local_1c);
    write_u32(platform::rel(0x8082_8740usize), local_8);
    write_u32(platform::rel(0x8082_8744usize), local_c);
    write_u32(platform::rel(0x8082_8748usize), local_10);
    write_u32(platform::rel(0x8082_871Cusize), platform::rel(0x807E_5A04u32));
    write_u32(platform::rel(0x8082_874Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_871Cu32), platform::rel(0x8065_3490u32), platform::rel(0x8082_8710u32), platform::rel(0x807E_5A04u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80653430` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80653430(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80653500` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806535e0_80653500(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8065_35E0usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80653750` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80653750(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80653830` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_80077810_80653830(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global = u32::from(read_u8(0x8042_9D28));
    let global_2 = read_u32(0x8042_9DD0);
    write_u32(stack + 4, fctiwz(field_ac));
    write_u32(stack + 0xC, fctiwz(-field_b0));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    let result = call4(0x8007_7810, global_2, local_c & 0xFFFF, local_14 & 0xFFFF, global);
    let chosen: u32;
    if result != 0 {
        let pointer = read_u32(0x8042_9D14) as usize;
        let field_0 = u32::from(read_u8(pointer));
        write_u8(pointer, (field_0 | 1) as u8);
        chosen = 2;
    } else {
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_87C0u32));
        let field_38f = u32::from(read_u8(this + 0x38F));
        write_u8(this + 0x1E8, field_38f as u8);
        call1(0x8008_C330, (this + 0x148) as u32);
        write_u8(this + 0x392, 0xFF);
        chosen = 1;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806538F0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_800777b0_806538f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_392 = u32::from(read_u8(this + 0x392));
    if (field_392 as i8 as u32) != 0xFFFF_FFFF {
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        let global = read_u32(0x8042_9DD0);
        let field_38f = u32::from(read_u8(this + 0x38F));
        write_u32(stack + 4, fctiwz(field_ac));
        write_u32(stack + 0xC, fctiwz(-field_b0));
        let local_c = read_u32(stack + 4);
        let local_14 = read_u32(stack + 0xC);
        call4(0x8007_77B0, global, local_c & 0xFFFF, local_14 & 0xFFFF, field_38f);
        let field_392_2 = u32::from(read_u8(this + 0x392));
        let global_2 = read_u32(0x8042_A050);
        call4(0x800E_24B0, global_2, 8, field_392_2 as i8 as u32, 1);
        call2(0x8006_4D10, this as u32, 1);
    } else {
        call2(0x8006_4F50, this as u32, 0);
        write_u8(this + 0x392, 0xFF);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806539B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806539b0() -> u32 {
    1
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x806539C0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_6c_806539c0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let field_1090 = read_u32(object_4 + 0x1090);
        let chosen_2: u32;
        if field_1090 == 3 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result = call2(method, object_4 as u32, object_4 as u32);
            let field_0 = u32::from(read_u8(result as usize));
            write_u8(object_4_2 + 0x392, field_0 as u8);
            chosen_2 = result;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80653A80` (`d_basesNP`), 224 bytes.
pub unsafe fn create_80653a80() -> u32 {
    let result = call1(0x8016_28C0, 0x6B0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_5C48u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x807E_5C48u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_8D10, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x430) as usize, platform::rel(0x807E_3E98u32));
        call1(0x802D_7AA0, result.wrapping_add(0x468));
        write_u32(result.wrapping_add(0x57C) as usize, 0);
        write_u32(result.wrapping_add(0x580) as usize, 0);
        write_u8(result.wrapping_add(0x584) as usize, 0);
        write_u8(result.wrapping_add(0x585) as usize, 0);
        write_u32(result.wrapping_add(0x588) as usize, 0);
        write_u32(result.wrapping_add(0x58C) as usize, 0);
        write_u32(result.wrapping_add(0x468) as usize, 0x8032_989C);
        let object_468 = read_u32(result.wrapping_add(0x468) as usize) as usize;
        let method = read_u32(object_468 + 0x98) as usize;
        call2(method, result.wrapping_add(0x468), 0x8032_989C);
        call1(0x8007_F7A0, result.wrapping_add(0x5A0));
    }
    result
}

/// Calls `0x80654700`.
///
/// # Original (untabled)
/// - Address: `0x80653D60` (`d_basesNP`), 44 bytes.
pub unsafe fn call_80654700_80653d60(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_8 = u32::from(read_u16(object_4 + 8));
    if field_8 != 0x176 {
        return field_4;
    }
    let field_4_2 = read_u32(object_4 + 4);
    if field_4_2 & 1 != 1 {
        return field_4;
    }
    let result = call2(platform::rel(0x8065_4700usize), field_4, object_4 as u32);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80653D90` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_80654700_80653d90(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 != 0x153 {
        let chosen_2: u32;
        if field_8 == 0x176 {
            let field_4_2 = read_u32(object_4 + 4);
            if field_4_2 & 1 != 1 {
                let field_38c = u32::from(read_u8(object_4 + 0x38C));
                let chosen_3: u32;
                if field_38c == 3 {
                    let result = call1(platform::rel(0x8065_4700usize), field_4);
                    chosen_3 = result;
                } else {
                    chosen_3 = this as u32;
                }
                return chosen_3;
            }
            let result_2 = call1(platform::rel(0x8065_4700usize), field_4);
            chosen_2 = result_2;
        } else {
            let chosen_4: u32;
            if field_8 == 0x1A2 {
                let object_394 = read_u32(object_4 + 0x394) as usize;
                let method = read_u32(object_394 + 0x28) as usize;
                let result_3 = call1(method, (object_4 + 0x394) as u32);
                let vtable = read_u32(result_3 as usize) as usize;
                let method_2 = read_u32(vtable + 0x14) as usize;
                let result_4 = call2(method_2, result_3, platform::rel(0x8082_8780u32));
                if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
                    return result_4;
                }
                let object_394_2 = read_u32(object_4 + 0x394) as usize;
                let method_3 = read_u32(object_394_2 + 0x28) as usize;
                let result_5 = call1(method_3, (object_4 + 0x394) as u32);
                let vtable_2 = read_u32(result_5 as usize) as usize;
                let method_4 = read_u32(vtable_2 + 0x14) as usize;
                let result_6 = call2(method_4, result_5, platform::rel(0x8082_87C0u32));
                if (0u32.wrapping_sub(result_6) | result_6) >> 31 != 0 {
                    return result_6;
                }
                let result_7 = call1(platform::rel(0x8065_4700usize), field_4);
                chosen_4 = result_7;
            } else {
                let field_38c_2 = u32::from(read_u8(object_4 + 0x38C));
                let chosen_5: u32;
                if field_38c_2 == 3 {
                    let result_8 = call1(platform::rel(0x8065_4700usize), field_4);
                    chosen_5 = result_8;
                } else {
                    chosen_5 = this as u32;
                }
                chosen_4 = chosen_5;
            }
            chosen_2 = chosen_4;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80655030` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80655030(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806550B0` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_virtual_806550b0(this: usize, arg4: u32) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_8780u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_7f8377f0 = read_f32(((arg4 << 2).wrapping_add(platform::rel(0x807C_8810u32))) as usize);
        let global = read_f32(platform::rel(0x807C_88A0usize));
        let global_2 = read_f32(platform::rel(0x807C_8850usize));
        write_u8(this + 0x38D, 0xFF);
        write_u8(this + 0x348, arg4 as u8);
        write_f32(this + 0xE8, field_7f8377f0);
        write_f32(this + 0xEC, global);
        write_f32(this + 0xF0, global_2);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x18) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8082_8800u32), global, field_7f8377f0);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Stores 5 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80655190` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80655190(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_8850usize));
    let global_2 = read_f32(platform::rel(0x807C_88A4usize));
    let global_3 = read_f32(platform::rel(0x807C_88A8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x114, global_3);
    global_2
}

/// Calls `0x80065480`.
///
/// # Original (untabled)
/// - Address: `0x806551C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_80065480_806551c0(this: usize) -> u32 {
    let field_38d = u32::from(read_u8(this + 0x38D));
    let result = call3(0x8006_5480, this as u32, 6, field_38d as i8 as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806556A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806556a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80655870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80655870() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80655880` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_80655880() {
}

/// Calls `0x80653C70`.
///
/// # Original (untabled)
/// - Address: `0x80655890` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80653c70_80655890(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8065_3C70usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806558A0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_806558a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_8780u32));
    ((0u32.wrapping_sub((0u32.wrapping_sub(result_2) | result_2) >> 31)) | ((0u32.wrapping_sub(result_2) | result_2) >> 31)) >> 31
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80655900` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_8007f810_80655900(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8007_F810, (this + 0x5A0) as u32, 0xFFFF_FFFF);
        if ((this + 0x468) as u32) != 0 {
            if ((this + 0x468) as u32) != 0 {
                write_u32(this + 0x468, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x468) as u32, 0x8032_9958);
                if ((this + 0x468) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x468) as u32, 0);
                }
            }
        }
        if ((this + 0x430) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x430) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806559D0` (`d_basesNP`), 972 bytes.
pub unsafe fn step_through_8015f7c0_806559d0() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_88C0usize));
    let global_2 = read_f32(platform::rel(0x807C_8890usize));
    let global_3 = read_f32(platform::rel(0x807C_88C4usize));
    let global_4 = read_f32(platform::rel(0x807C_88C8usize));
    let global_5 = read_f32(platform::rel(0x807C_8854usize));
    let global_6 = read_u32(platform::rel(0x807E_5D40usize));
    let global_7 = read_u32(platform::rel(0x807E_5D44usize));
    let global_8 = read_u32(platform::rel(0x807E_5D48usize));
    let global_9 = read_u32(platform::rel(0x807E_5D4Cusize));
    let global_10 = read_u32(platform::rel(0x807E_5D50usize));
    let global_11 = read_u32(platform::rel(0x807E_5D54usize));
    let global_12 = read_u32(platform::rel(0x807E_5D58usize));
    let global_13 = read_u32(platform::rel(0x807E_5D5Cusize));
    let global_14 = read_u32(platform::rel(0x807E_5D60usize));
    write_f32(platform::rel(0x8082_8750usize), global);
    write_f32(platform::rel(0x8082_8754usize), global);
    write_f32(platform::rel(0x8082_8758usize), (f64::from(global) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x8082_875Cusize), (f64::from(global) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x8082_8760usize), global_3);
    write_f32(platform::rel(0x8082_8764usize), global_4);
    write_f32(platform::rel(0x8082_8768usize), (f64::from(global_3) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x8082_876Cusize), (f64::from(global_4) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x807E_5B60usize), (f64::from(global) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x807E_5B64usize), fadds(f64::from(global_5), f64::from((f64::from(global) * f64::from(global_2)) as f32)));
    write_f32(platform::rel(0x807E_5B68usize), fadds(f64::from(global_5), f64::from((f64::from(global) * f64::from(global_2)) as f32)));
    write_f32(platform::rel(0x807E_5B84usize), (f64::from(global_4) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x807E_5B88usize), fadds(f64::from(global_5), f64::from((f64::from(global_3) * f64::from(global_2)) as f32)));
    write_f32(platform::rel(0x807E_5B8Cusize), fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from(global_2)) as f32)));
    write_f32(platform::rel(0x807E_5BA8usize), (f64::from(global_4) * f64::from(global_2)) as f32);
    write_f32(platform::rel(0x807E_5BACusize), fadds(f64::from(global_5), f64::from((f64::from(global_3) * f64::from(global_2)) as f32)));
    write_f32(platform::rel(0x807E_5BB0usize), fadds(f64::from(global_5), f64::from((f64::from(global_4) * f64::from(global_2)) as f32)));
    write_u32(stack + 0x6C, global_6);
    write_u32(stack + 0x70, global_7);
    write_u32(stack + 0x74, global_8);
    write_u32(stack + 0x78, global_9);
    write_u32(stack + 0x7C, global_10);
    write_u32(stack + 0x80, global_11);
    write_u32(stack + 0x84, global_12);
    write_u32(stack + 0x88, global_13);
    write_u32(stack + 0x8C, global_14);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x8082_8780u32), platform::rel(0x807E_5DD0u32), platform::rel(0x807E_5D58u32), global_13, global_12, global_11, global_10, global_9, fadds(f64::from(global_5), f64::from((f64::from(global_3) * f64::from(global_2)) as f32)), fadds(f64::from(global_5), f64::from((f64::from(global) * f64::from(global_2)) as f32)), global_4, global_3, global, (f64::from(global) * f64::from(global_2)) as f32, (f64::from(global_4) * f64::from(global_2)) as f32, (f64::from(global_3) * f64::from(global_2)) as f32);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_8780usize), platform::rel(0x807E_5E48u32));
    write_u32(platform::rel(0x8082_878Cusize), local_8c);
    write_u32(platform::rel(0x8082_8790usize), local_90);
    write_u32(platform::rel(0x8082_8794usize), local_94);
    write_u32(platform::rel(0x8082_8798usize), local_80);
    write_u32(platform::rel(0x8082_879Cusize), local_84);
    write_u32(platform::rel(0x8082_87A0usize), local_88);
    write_u32(platform::rel(0x8082_87A4usize), local_74);
    write_u32(platform::rel(0x8082_87A8usize), local_78);
    write_u32(platform::rel(0x8082_87ACusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8780u32), platform::rel(0x8065_5DA0u32), platform::rel(0x8082_8770u32), local_78, local_74, local_88, local_84, local_80);
    let global_15 = read_u32(platform::rel(0x807E_5D64usize));
    let global_16 = read_u32(platform::rel(0x807E_5D68usize));
    let global_17 = read_u32(platform::rel(0x807E_5D6Cusize));
    let global_18 = read_u32(platform::rel(0x807E_5D70usize));
    let global_19 = read_u32(platform::rel(0x807E_5D74usize));
    let global_20 = read_u32(platform::rel(0x807E_5D78usize));
    let global_21 = read_u32(platform::rel(0x807E_5D7Cusize));
    let global_22 = read_u32(platform::rel(0x807E_5D80usize));
    let global_23 = read_u32(platform::rel(0x807E_5D84usize));
    write_u32(stack + 0x48, global_15);
    write_u32(stack + 0x4C, global_16);
    write_u32(stack + 0x50, global_17);
    write_u32(stack + 0x54, global_18);
    write_u32(stack + 0x58, global_19);
    write_u32(stack + 0x5C, global_20);
    write_u32(stack + 0x60, global_21);
    write_u32(stack + 0x64, global_22);
    write_u32(stack + 0x68, global_23);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_87C0u32), platform::rel(0x807E_5DECu32), platform::rel(0x807E_5D7Cu32), global_22, global_21, global_20, global_19, global_18);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_87C0usize), platform::rel(0x807E_5E48u32));
    write_u32(platform::rel(0x8082_87CCusize), local_68);
    write_u32(platform::rel(0x8082_87D0usize), local_6c);
    write_u32(platform::rel(0x8082_87D4usize), local_70);
    write_u32(platform::rel(0x8082_87D8usize), local_5c);
    write_u32(platform::rel(0x8082_87DCusize), local_60);
    write_u32(platform::rel(0x8082_87E0usize), local_64);
    write_u32(platform::rel(0x8082_87E4usize), local_50);
    write_u32(platform::rel(0x8082_87E8usize), local_54);
    write_u32(platform::rel(0x8082_87ECusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_87C0u32), platform::rel(0x8065_5DA0u32), platform::rel(0x8082_87B0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_24 = read_u32(platform::rel(0x807E_5D88usize));
    let global_25 = read_u32(platform::rel(0x807E_5D8Cusize));
    let global_26 = read_u32(platform::rel(0x807E_5D90usize));
    let global_27 = read_u32(platform::rel(0x807E_5D94usize));
    let global_28 = read_u32(platform::rel(0x807E_5D98usize));
    let global_29 = read_u32(platform::rel(0x807E_5D9Cusize));
    let global_30 = read_u32(platform::rel(0x807E_5DA0usize));
    let global_31 = read_u32(platform::rel(0x807E_5DA4usize));
    let global_32 = read_u32(platform::rel(0x807E_5DA8usize));
    write_u32(stack + 0x24, global_24);
    write_u32(stack + 0x28, global_25);
    write_u32(stack + 0x2C, global_26);
    write_u32(stack + 0x30, global_27);
    write_u32(stack + 0x34, global_28);
    write_u32(stack + 0x38, global_29);
    write_u32(stack + 0x3C, global_30);
    write_u32(stack + 0x40, global_31);
    write_u32(stack + 0x44, global_32);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8800u32), platform::rel(0x807E_5E0Cu32), platform::rel(0x807E_5DA0u32), global_31, global_30, global_29, global_28, global_27);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8800usize), platform::rel(0x807E_5E48u32));
    write_u32(platform::rel(0x8082_880Cusize), local_44);
    write_u32(platform::rel(0x8082_8810usize), local_48);
    write_u32(platform::rel(0x8082_8814usize), local_4c);
    write_u32(platform::rel(0x8082_8818usize), local_38);
    write_u32(platform::rel(0x8082_881Cusize), local_3c);
    write_u32(platform::rel(0x8082_8820usize), local_40);
    write_u32(platform::rel(0x8082_8824usize), local_2c);
    write_u32(platform::rel(0x8082_8828usize), local_30);
    write_u32(platform::rel(0x8082_882Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8800u32), platform::rel(0x8065_5DA0u32), platform::rel(0x8082_87F0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_33 = read_u32(platform::rel(0x807E_5DACusize));
    let global_34 = read_u32(platform::rel(0x807E_5DB0usize));
    let global_35 = read_u32(platform::rel(0x807E_5DB4usize));
    let global_36 = read_u32(platform::rel(0x807E_5DB8usize));
    let global_37 = read_u32(platform::rel(0x807E_5DBCusize));
    let global_38 = read_u32(platform::rel(0x807E_5DC0usize));
    let global_39 = read_u32(platform::rel(0x807E_5DC4usize));
    let global_40 = read_u32(platform::rel(0x807E_5DC8usize));
    let global_41 = read_u32(platform::rel(0x807E_5DCCusize));
    write_u32(stack, global_33);
    write_u32(stack + 4, global_34);
    write_u32(stack + 8, global_35);
    write_u32(stack + 0xC, global_36);
    write_u32(stack + 0x10, global_37);
    write_u32(stack + 0x14, global_38);
    write_u32(stack + 0x18, global_39);
    write_u32(stack + 0x1C, global_40);
    write_u32(stack + 0x20, global_41);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8840u32), platform::rel(0x807E_5E2Cu32), platform::rel(0x807E_5DC4u32), global_40, global_39, global_38, global_37, global_36);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8840usize), platform::rel(0x807E_5E48u32));
    write_u32(platform::rel(0x8082_884Cusize), local_20);
    write_u32(platform::rel(0x8082_8850usize), local_24);
    write_u32(platform::rel(0x8082_8854usize), local_28);
    write_u32(platform::rel(0x8082_8858usize), local_14);
    write_u32(platform::rel(0x8082_885Cusize), local_18);
    write_u32(platform::rel(0x8082_8860usize), local_1c);
    write_u32(platform::rel(0x8082_8864usize), global_33);
    write_u32(platform::rel(0x8082_8868usize), local_c);
    write_u32(platform::rel(0x8082_886Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_8840u32), platform::rel(0x8065_5DA0u32), platform::rel(0x8082_8830u32), local_c, global_33, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80655E00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80655e00(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80655E90` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80655e90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80655F70` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_80656500_80655f70(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D4, field_4 & 0xFF);
    write_u32(this + 0x3D8, (field_4 >> 8) & 0xFF);
    write_u32(this + 0x3DC, (field_4 >> 16) & 0xF);
    write_u32(this + 0x3E8, (field_4 >> 20) & 0xF);
    if (field_4 >> 20) & 0xF == 1 {
        write_u32(this + 0x3D4, 0);
        write_u32(this + 0x3D8, 0);
        write_u32(this + 0x3D0, 0);
        let result = call4(platform::rel(0x8065_6500usize), this as u32, (field_4 >> 16) & 0xF, (field_4 >> 8) & 0xFF, field_4 & 0xFF);
        if result == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method = read_u32(object_394 + 0x18) as usize;
            call2(method, (this + 0x394) as u32, platform::rel(0x8082_88A0u32));
            return 1;
        }
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_8920u32));
    } else {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_3 + 0x18) as usize;
        call4(method_3, (this + 0x394) as u32, platform::rel(0x8082_88E0u32), (field_4 >> 8) & 0xFF, field_4 & 0xFF);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80656070` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80656070() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80656550` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80656550() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80656560` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80656560() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806565F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806565f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80656600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80656600() {
}

/// Writes fixed values, starting at `+0x3FC`.
///
/// # Original (untabled)
/// - Address: `0x806566C0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_3fc_806566c0(this: usize) {
    write_u32(this + 0x3FC, 1);
    write_u32(this + 0x400, 0x96);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806566E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806566e0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80656890` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80656890(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806568F0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_806568f0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_5F70usize));
    let global_2 = read_u32(platform::rel(0x807E_5F74usize));
    let global_3 = read_u32(platform::rel(0x807E_5F78usize));
    let global_4 = read_u32(platform::rel(0x807E_5F7Cusize));
    let global_5 = read_u32(platform::rel(0x807E_5F80usize));
    let global_6 = read_u32(platform::rel(0x807E_5F84usize));
    let global_7 = read_u32(platform::rel(0x807E_5F88usize));
    let global_8 = read_u32(platform::rel(0x807E_5F8Cusize));
    let global_9 = read_u32(platform::rel(0x807E_5F90usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_88A0u32), platform::rel(0x807E_5FDCu32), platform::rel(0x807E_5F88u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_88A0usize), platform::rel(0x807E_6048u32));
    write_u32(platform::rel(0x8082_88ACusize), local_68);
    write_u32(platform::rel(0x8082_88B0usize), local_6c);
    write_u32(platform::rel(0x8082_88B4usize), local_70);
    write_u32(platform::rel(0x8082_88B8usize), local_5c);
    write_u32(platform::rel(0x8082_88BCusize), local_60);
    write_u32(platform::rel(0x8082_88C0usize), local_64);
    write_u32(platform::rel(0x8082_88C4usize), local_50);
    write_u32(platform::rel(0x8082_88C8usize), local_54);
    write_u32(platform::rel(0x8082_88CCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_88A0u32), platform::rel(0x8065_6B70u32), platform::rel(0x8082_8890u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_5F94usize));
    let global_11 = read_u32(platform::rel(0x807E_5F98usize));
    let global_12 = read_u32(platform::rel(0x807E_5F9Cusize));
    let global_13 = read_u32(platform::rel(0x807E_5FA0usize));
    let global_14 = read_u32(platform::rel(0x807E_5FA4usize));
    let global_15 = read_u32(platform::rel(0x807E_5FA8usize));
    let global_16 = read_u32(platform::rel(0x807E_5FACusize));
    let global_17 = read_u32(platform::rel(0x807E_5FB0usize));
    let global_18 = read_u32(platform::rel(0x807E_5FB4usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_88E0u32), platform::rel(0x807E_6000u32), platform::rel(0x807E_5FACu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_88E0usize), platform::rel(0x807E_6048u32));
    write_u32(platform::rel(0x8082_88ECusize), local_44);
    write_u32(platform::rel(0x8082_88F0usize), local_48);
    write_u32(platform::rel(0x8082_88F4usize), local_4c);
    write_u32(platform::rel(0x8082_88F8usize), local_38);
    write_u32(platform::rel(0x8082_88FCusize), local_3c);
    write_u32(platform::rel(0x8082_8900usize), local_40);
    write_u32(platform::rel(0x8082_8904usize), local_2c);
    write_u32(platform::rel(0x8082_8908usize), local_30);
    write_u32(platform::rel(0x8082_890Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_88E0u32), platform::rel(0x8065_6B70u32), platform::rel(0x8082_88D0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_5FB8usize));
    let global_20 = read_u32(platform::rel(0x807E_5FBCusize));
    let global_21 = read_u32(platform::rel(0x807E_5FC0usize));
    let global_22 = read_u32(platform::rel(0x807E_5FC4usize));
    let global_23 = read_u32(platform::rel(0x807E_5FC8usize));
    let global_24 = read_u32(platform::rel(0x807E_5FCCusize));
    let global_25 = read_u32(platform::rel(0x807E_5FD0usize));
    let global_26 = read_u32(platform::rel(0x807E_5FD4usize));
    let global_27 = read_u32(platform::rel(0x807E_5FD8usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8920u32), platform::rel(0x807E_6020u32), platform::rel(0x807E_5FD0u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8920usize), platform::rel(0x807E_6048u32));
    write_u32(platform::rel(0x8082_892Cusize), local_20);
    write_u32(platform::rel(0x8082_8930usize), local_24);
    write_u32(platform::rel(0x8082_8934usize), local_28);
    write_u32(platform::rel(0x8082_8938usize), local_14);
    write_u32(platform::rel(0x8082_893Cusize), local_18);
    write_u32(platform::rel(0x8082_8940usize), local_1c);
    write_u32(platform::rel(0x8082_8944usize), global_19);
    write_u32(platform::rel(0x8082_8948usize), local_c);
    write_u32(platform::rel(0x8082_894Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_8920u32), platform::rel(0x8065_6B70u32), platform::rel(0x8082_8910u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80656BD0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80656bd0(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80656C60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80656c60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80657070` (`d_basesNP`), 104 bytes.
pub unsafe fn destroy_80657070(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
        call2(0x802B_E7C0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806570E0` (`d_basesNP`), 108 bytes.
pub unsafe fn destroy_806570e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x802B_E7C0, arg3.wrapping_add(0xC), 0xFFFF_FFFF);
            call2(0x802B_E7C0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80657280` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_8016d4b0_80657280(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x684) as u32) != 0 {
            if ((this + 0x684) as u32) != 0 {
                write_u32(this + 0x684, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x684) as u32, 0x8032_9958);
                if ((this + 0x684) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x684) as u32, 0);
                }
            }
        }
        call2(0x800E_8160, (this + 0x664) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0x634) as u32, platform::rel(0x8065_71A0u32), 0x18, 2);
        if ((this + 0x618) as u32) != 0 {
            if ((this + 0x618) as u32) != 0 {
                call2(0x802B_E7C0, (this + 0x624) as u32, 0xFFFF_FFFF);
                call2(0x802B_E7C0, (this + 0x618) as u32, 0);
            }
        }
        if ((this + 0x584) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x584) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80657480` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80657480(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x290) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x294) as usize;
    call1(method_2, this as u32);
    1
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806575C0` (`d_basesNP`), 752 bytes.
pub unsafe fn step_through_80657fe0_806575c0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8924usize));
    let field_4 = read_u32(this + 4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x5E8, field_ac);
    write_f32(this + 0x5EC, field_b0);
    write_f32(this + 0x5F0, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    if field_4 & 2 != 0 {
        let global_2 = read_f32(platform::rel(0x807C_8980usize));
        write_f32(this + 0xDC, (f64::from(global) * f64::from(global_2)) as f32);
        write_f32(this + 0xE0, (f64::from(global) * f64::from(global_2)) as f32);
        write_f32(this + 0xE4, (f64::from(global) * f64::from(global_2)) as f32);
    }
    write_u8(this + 0x5F8, 0);
    write_u32(this + 0x5BC, 0);
    write_u32(this + 0x5C0, 0);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32, u32, f32, f32, f32) -> f32);
    let result = method_call(this as u32, platform::rel(0x807C_8920u32), field_b0, field_ac, global);
    write_u32(this + 0x5C8, 1);
    write_u32(stack + 4, fctiwz(result));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0x5C4, local_c << 12);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    let global_3 = read_f32(platform::rel(0x807C_8984usize));
    write_u32(stack + 0xC, fctiwz((f64::from(global_3) * f64::from(result_2)) as f32));
    let local_14 = read_u32(stack + 0xC);
    write_u32(this + 0x5CC, 0u32.wrapping_sub(local_14) << 12);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_3 = method_call(this as u32);
    let global_4 = read_f32(platform::rel(0x807C_8984usize));
    write_u32(stack + 0x14, fctiwz((f64::from(global_4) * f64::from(result_3)) as f32));
    let local_1c = read_u32(stack + 0x14);
    write_u32(this + 0x5D0, local_1c << 12);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_4 = method_call(this as u32);
    write_u32(this + 0x5D8, 0);
    write_u32(stack + 0x1C, fctiwz(result_4));
    let local_24 = read_u32(stack + 0x1C);
    write_u32(this + 0x5D4, 0u32.wrapping_sub(local_24) << 12);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    write_u32(this + 0x5E4, 0);
    write_u32(stack + 0x24, fctiwz(result_5));
    let local_2c = read_u32(stack + 0x24);
    write_u32(this + 0x5DC, local_2c << 12);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0x5C8) as u32, (this + 0x5BC) as u32, (this + 0x5D8) as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807E_608Cu32));
    write_u8(this + 0x1E6, 1);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_8 = method_call(this as u32);
    let method_call = platform::guest_fn!(platform::rel(0x8065_7FE0usize), fn(u32) -> f32);
    let result_9 = method_call(this as u32);
    write_f32(this + 0x16C, result_9);
    write_f32(this + 0x170, result_8);
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u8(this + 0x5FA, 0);
    let global_5 = read_f32(platform::rel(0x807C_8988usize));
    write_u8(this + 0x608, 0);
    let global_6 = read_f32(platform::rel(0x807C_898Cusize));
    write_u8(this + 0x5FB, 0);
    write_u8(this + 0x609, 0);
    write_u8(this + 0x5FC, 0);
    write_u8(this + 0x60A, 0);
    write_u8(this + 0x5FD, 0);
    write_u8(this + 0x60B, 0);
    write_u8(this + 0x5FE, 0);
    write_u8(this + 0x60C, 0);
    write_u8(this + 0x5FF, 0);
    write_u8(this + 0x60D, 0);
    write_u8(this + 0x600, 0);
    write_u8(this + 0x60E, 0);
    write_u8(this + 0x601, 0);
    write_u8(this + 0x60F, 0);
    write_u8(this + 0x602, 0);
    write_u8(this + 0x610, 0);
    write_u8(this + 0x603, 0);
    write_u8(this + 0x611, 0);
    write_u8(this + 0x604, 0);
    write_u8(this + 0x612, 0);
    write_u8(this + 0x605, 0);
    write_u8(this + 0x613, 0);
    write_u8(this + 0x606, 0);
    write_u8(this + 0x614, 0);
    write_u8(this + 0x607, 0);
    write_u8(this + 0x615, 0);
    write_f32(this + 0x648, global_5);
    write_u32(this + 0x640, 0);
    write_f32(this + 0x660, global_6);
    write_u32(this + 0x658, 0xFF);
    let method_call = platform::guest_fn!(0x802B_E800, fn(u32, u32, f32) -> u32);
    method_call((this + 0x624) as u32, (this + 0x634) as u32, global_5);
    let field_630 = read_u32(this + 0x630);
    write_u32(this + 0x630, field_630.wrapping_add(1));
    call3(0x802B_E800, (this + 0x624) as u32, (this + 0x64C) as u32, field_630);
    let field_630_2 = read_u32(this + 0x630);
    let field_648 = read_f32(this + 0x648);
    write_u32(this + 0x630, field_630_2.wrapping_add(1));
    let field_660 = read_f32(this + 0x660);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, u32, f32, f32) -> u32);
    let result_13 = method_call((this + 0x664) as u32, field_630_2, field_648, field_660);
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32) -> f32);
    let result_14 = method_call(result_13);
    let global_7 = read_f32(platform::rel(0x807C_8990usize));
    let global_8 = read_f32(platform::rel(0x807C_892Cusize));
    write_u16(this + 0x5F4, 0);
    write_f32(this + 0x680, fsubs(f64::from(result_14), f64::from(global_7)));
    write_f32(this + 0x67C, fadds(f64::from(global_7), f64::from(result_14)));
    write_u16(this + 0x5F6, 0);
    write_u8(this + 0x5F8, 0);
    write_u8(this + 0x5F9, 1);
    write_f32(this + 0xF8, global_8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8082_89A0u32), fadds(f64::from(global_7), f64::from(result_14)), fsubs(f64::from(result_14), f64::from(global_7)), global_7);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x1C) as usize;
    call1(method_2, (this + 0x394) as u32);
    1
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x806578B0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_1c_806578b0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x1C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806578D0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80064f50_806578d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x29C) as usize;
    call1(method, this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80657930` (`d_basesNP`), 372 bytes.
pub unsafe fn step_through_800e81c0_80657930(this: usize, _value1: f32, _value2: f32, _value3: f32, _value4: f32, value5: f32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_89A0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_89A0usize) + 4)));
    let global_2 = read_f32(platform::rel(0x807C_8998usize));
    let global_3 = read_f32(platform::rel(0x807C_8994usize));
    let field_500 = u32::from(read_u16(this + 0x500));
    write_u32(stack + 8, 0x4330_0000);
    write_u32(stack + 0xC, field_500 ^ 0x8000_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    write_u32(stack + 0x14, 0x12Cu32 ^ 0x8000_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let chosen: u32;
    if field_500 == 0x12C {
        let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x664) as u32, 2, 0x4330_0000, platform::rel(0x807C_8920u32), field_500, global_2, global_3, fsubs(local_10, global), global as f32, value5, fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32)));
        chosen = 0;
    } else {
        let chosen_2: u32;
        if (field_500 as i32) < (0x12Cu32 as i32) {
            write_u32(stack + 0xC, 0x20u32 ^ 0x8000_0000);
            let field_670 = read_f32(this + 0x670);
            write_u32(stack + 0x14, 0xF5u32 ^ 0x8000_0000);
            let local_10_2 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
            let local_18_2 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
            let global_4 = read_f32(platform::rel(0x807C_8988usize));
            write_u32(stack + 0x1C, fctiwz((f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32))) * f64::from(fsubs(local_10_2, global))) as f32));
            write_u32(stack + 0x24, fctiwz((f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32))) * f64::from(fsubs(local_18_2, global))) as f32));
            let local_24 = read_u32(stack + 0x1C);
            let local_2c = read_u32(stack + 0x24);
            write_u32(this + 0x640, local_24);
            write_u32(this + 0x658, local_2c);
            let chosen_3: f32;
            if field_670 > global_4 {
                chosen_3 = global_2;
            } else {
                let global_5 = read_f32(platform::rel(0x807C_899Cusize));
                chosen_3 = global_5;
            }
            let global_6 = read_f32(platform::rel(0x807C_8944usize));
            write_f32(this + 0x670, (f64::from(chosen_3) * f64::from((f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32))) * f64::from(global_6)) as f32)) as f32);
            let method_call = platform::guest_fn!(0x800E_81E0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x664) as u32, platform::rel(0x807C_8920u32), 0x4330_0000, platform::rel(0x807C_8920u32), field_500, chosen_3, 0.0, (f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32))) * f64::from(fsubs(local_10_2, global))) as f32, global as f32, field_670, fadds(f64::from(global_3), f64::from((f64::from(global_3) * f64::from(fsubs(f64::from(global_2), f64::from((f64::from(fsubs(local_10, global)) / f64::from(fsubs(local_18, global))) as f32)))) as f32)));
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    }
    let field_0 = read_u32(this);
    let global_7 = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    let result_4 = call6(0x8019_95A0, global_7, 0x5C0, field_0, stack as u32, chosen, 0);
    result_4
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80657AB0` (`d_basesNP`), 60 bytes.
pub unsafe fn test_state_80657ab0(arg3: u32, arg4: u32) -> u32 {
    let object_244 = read_u32(((arg3.wrapping_add(arg4 << 2)).wrapping_add(0x244)) as usize) as usize;
    if (object_244 as u32) != 0 {
        let vtable = read_u32(object_244) as usize;
        if (vtable as u32) != 0 {
            let field_8 = u32::from(read_u16(vtable + 8));
            if field_8 == 0x12E {
                return 1;
            }
        }
    }
    0
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80657AF0` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_e8_80657af0(this: usize, arg4: usize) -> f32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x807C_8988usize));
    let field_4 = read_f32(arg4 + 4);
    write_f32(this + 0xE8, field_0);
    write_f32(this + 0xEC, field_4);
    let chosen: u32;
    if field_0 > global {
        chosen = 0;
    } else {
        chosen = 1;
    }
    write_u8(this + 0x348, chosen as u8);
    field_4
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80657D20` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_801c0bd0_80657d20(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack + 8, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let global = read_f32(platform::rel(0x807C_8988usize));
    let global_2 = read_f32(platform::rel(0x807C_89A8usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x40) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x40) as u32, (this + 0x7C) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x807C_8988usize));
    let global_4 = read_f32(platform::rel(0x807C_89ACusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x10) as u32, (this + 0x7C) as u32);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let result_10 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80657E10` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8000d5b0_80657e10(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    call4(0x8000_D5B0, (stack + 4) as u32, (this + 0x544) as u32, 0, 3);
    let field_664 = read_f32(this + 0x664);
    let method_call = platform::guest_fn!(0x800E_8370, fn(u32, f32) -> u32);
    let result_3 = method_call((this + 0x618) as u32, field_664);
    write_u8(stack + 4, result_3 as u8);
    let local_c = read_u32(stack + 4);
    write_u32(stack, local_c);
    call5(0x8016_8880, (this + 0x544) as u32, 0, 3, stack as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80658000` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80658000() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80658010() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658020` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80658020() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80658030` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006cde0_80658030(this: usize) {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_3 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_3 != 0 {
        let global = read_f32(platform::rel(0x807C_8988usize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658130` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80658130() {
}

/// Writes fixed values, starting at `+0x360`.
///
/// # Original (untabled)
/// - Address: `0x80658260` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_360_80658260(this: usize) {
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80658270() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806584A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806584a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80658680() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80658990` (`d_basesNP`), 228 bytes.
pub unsafe fn do_nothing_80658990() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806589A0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_80162510_806589a0(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let result = call1(0x8016_2510, this as u32);
    result
}

/// Calls `0x80658990`.
///
/// # Original (untabled)
/// - Address: `0x80658A60` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80658990_80658a60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8065_8990usize), arg3);
    result
}

/// Calls `0x806589A0`.
///
/// # Original (untabled)
/// - Address: `0x80658A70` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806589a0_80658a70(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8065_89A0usize), arg3);
    result
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80658A80` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80658a80(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80658AB0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80658ab0(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80658AE0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80658ae0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80658AF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80658af0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80658B00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80658b00() -> u32 {
    0
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80658B10` (`d_basesNP`), 1432 bytes.
pub unsafe fn step_through_80656f50_80658b10() -> u32 {
    // The original's frame of 0x130 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 74]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_6424usize));
    let global_2 = read_u32(platform::rel(0x807E_6428usize));
    let global_3 = read_u32(platform::rel(0x807E_642Cusize));
    let global_4 = read_u32(platform::rel(0x807E_6430usize));
    let global_5 = read_u32(platform::rel(0x807E_6434usize));
    let global_6 = read_u32(platform::rel(0x807E_6438usize));
    let global_7 = read_u32(platform::rel(0x807E_643Cusize));
    let global_8 = read_u32(platform::rel(0x807E_6440usize));
    let global_9 = read_u32(platform::rel(0x807E_6444usize));
    write_u32(stack + 0xD8, global);
    write_u32(stack + 0xDC, global_2);
    write_u32(stack + 0xE0, global_3);
    write_u32(stack + 0xE4, global_4);
    write_u32(stack + 0xE8, global_5);
    write_u32(stack + 0xEC, global_6);
    write_u32(stack + 0xF0, global_7);
    write_u32(stack + 0xF4, global_8);
    write_u32(stack + 0xF8, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8065_6F50usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_643Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_895Cu32), platform::rel(0x807E_6520u32));
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_8968usize), local_f8);
    write_u32(platform::rel(0x8082_896Cusize), local_fc);
    write_u32(platform::rel(0x8082_8970usize), local_100);
    write_u32(platform::rel(0x8082_8974usize), local_ec);
    write_u32(platform::rel(0x8082_8978usize), local_f0);
    write_u32(platform::rel(0x8082_897Cusize), local_f4);
    write_u32(platform::rel(0x8082_8980usize), local_e0);
    write_u32(platform::rel(0x8082_8984usize), local_e4);
    write_u32(platform::rel(0x8082_8988usize), local_e8);
    write_u32(platform::rel(0x8082_895Cusize), platform::rel(0x807E_65F4u32));
    write_u32(platform::rel(0x8082_898Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_895Cu32), platform::rel(0x8065_9110u32), platform::rel(0x8082_8950u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x807E_6448usize));
    let global_11 = read_u32(platform::rel(0x807E_644Cusize));
    let global_12 = read_u32(platform::rel(0x807E_6450usize));
    let global_13 = read_u32(platform::rel(0x807E_6454usize));
    let global_14 = read_u32(platform::rel(0x807E_6458usize));
    let global_15 = read_u32(platform::rel(0x807E_645Cusize));
    let global_16 = read_u32(platform::rel(0x807E_6460usize));
    let global_17 = read_u32(platform::rel(0x807E_6464usize));
    let global_18 = read_u32(platform::rel(0x807E_6468usize));
    write_u32(stack + 0xB4, global_10);
    write_u32(stack + 0xB8, global_11);
    write_u32(stack + 0xBC, global_12);
    write_u32(stack + 0xC0, global_13);
    write_u32(stack + 0xC4, global_14);
    write_u32(stack + 0xC8, global_15);
    write_u32(stack + 0xCC, global_16);
    write_u32(stack + 0xD0, global_17);
    write_u32(stack + 0xD4, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_89A0u32), platform::rel(0x807E_6540u32), platform::rel(0x807E_6460u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_89A0usize), platform::rel(0x807E_6628u32));
    write_u32(platform::rel(0x8082_89ACusize), local_d4);
    write_u32(platform::rel(0x8082_89B0usize), local_d8);
    write_u32(platform::rel(0x8082_89B4usize), local_dc);
    write_u32(platform::rel(0x8082_89B8usize), local_c8);
    write_u32(platform::rel(0x8082_89BCusize), local_cc);
    write_u32(platform::rel(0x8082_89C0usize), local_d0);
    write_u32(platform::rel(0x8082_89C4usize), local_bc);
    write_u32(platform::rel(0x8082_89C8usize), local_c0);
    write_u32(platform::rel(0x8082_89CCusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_89A0u32), platform::rel(0x8065_90B0u32), platform::rel(0x8082_8990u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x807E_646Cusize));
    let global_20 = read_u32(platform::rel(0x807E_6470usize));
    let global_21 = read_u32(platform::rel(0x807E_6474usize));
    let global_22 = read_u32(platform::rel(0x807E_6478usize));
    let global_23 = read_u32(platform::rel(0x807E_647Cusize));
    let global_24 = read_u32(platform::rel(0x807E_6480usize));
    let global_25 = read_u32(platform::rel(0x807E_6484usize));
    let global_26 = read_u32(platform::rel(0x807E_6488usize));
    let global_27 = read_u32(platform::rel(0x807E_648Cusize));
    write_u32(stack + 0x90, global_19);
    write_u32(stack + 0x94, global_20);
    write_u32(stack + 0x98, global_21);
    write_u32(stack + 0x9C, global_22);
    write_u32(stack + 0xA0, global_23);
    write_u32(stack + 0xA4, global_24);
    write_u32(stack + 0xA8, global_25);
    write_u32(stack + 0xAC, global_26);
    write_u32(stack + 0xB0, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_89E0u32), platform::rel(0x807E_655Cu32), platform::rel(0x807E_6484u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_89E0usize), platform::rel(0x807E_6628u32));
    write_u32(platform::rel(0x8082_89ECusize), local_b0);
    write_u32(platform::rel(0x8082_89F0usize), local_b4);
    write_u32(platform::rel(0x8082_89F4usize), local_b8);
    write_u32(platform::rel(0x8082_89F8usize), local_a4);
    write_u32(platform::rel(0x8082_89FCusize), local_a8);
    write_u32(platform::rel(0x8082_8A00usize), local_ac);
    write_u32(platform::rel(0x8082_8A04usize), local_98);
    write_u32(platform::rel(0x8082_8A08usize), local_9c);
    write_u32(platform::rel(0x8082_8A0Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_89E0u32), platform::rel(0x8065_90B0u32), platform::rel(0x8082_89D0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x807E_6490usize));
    let global_29 = read_u32(platform::rel(0x807E_6494usize));
    let global_30 = read_u32(platform::rel(0x807E_6498usize));
    let global_31 = read_u32(platform::rel(0x807E_649Cusize));
    let global_32 = read_u32(platform::rel(0x807E_64A0usize));
    let global_33 = read_u32(platform::rel(0x807E_64A4usize));
    let global_34 = read_u32(platform::rel(0x807E_64A8usize));
    let global_35 = read_u32(platform::rel(0x807E_64ACusize));
    let global_36 = read_u32(platform::rel(0x807E_64B0usize));
    write_u32(stack + 0x6C, global_28);
    write_u32(stack + 0x70, global_29);
    write_u32(stack + 0x74, global_30);
    write_u32(stack + 0x78, global_31);
    write_u32(stack + 0x7C, global_32);
    write_u32(stack + 0x80, global_33);
    write_u32(stack + 0x84, global_34);
    write_u32(stack + 0x88, global_35);
    write_u32(stack + 0x8C, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8A20u32), platform::rel(0x807E_6578u32), platform::rel(0x807E_64A8u32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_8A20usize), platform::rel(0x807E_6628u32));
    write_u32(platform::rel(0x8082_8A2Cusize), local_8c);
    write_u32(platform::rel(0x8082_8A30usize), local_90);
    write_u32(platform::rel(0x8082_8A34usize), local_94);
    write_u32(platform::rel(0x8082_8A38usize), local_80);
    write_u32(platform::rel(0x8082_8A3Cusize), local_84);
    write_u32(platform::rel(0x8082_8A40usize), local_88);
    write_u32(platform::rel(0x8082_8A44usize), local_74);
    write_u32(platform::rel(0x8082_8A48usize), local_78);
    write_u32(platform::rel(0x8082_8A4Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8A20u32), platform::rel(0x8065_90B0u32), platform::rel(0x8082_8A10u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x807E_64B4usize));
    let global_38 = read_u32(platform::rel(0x807E_64B8usize));
    let global_39 = read_u32(platform::rel(0x807E_64BCusize));
    let global_40 = read_u32(platform::rel(0x807E_64C0usize));
    let global_41 = read_u32(platform::rel(0x807E_64C4usize));
    let global_42 = read_u32(platform::rel(0x807E_64C8usize));
    let global_43 = read_u32(platform::rel(0x807E_64CCusize));
    let global_44 = read_u32(platform::rel(0x807E_64D0usize));
    let global_45 = read_u32(platform::rel(0x807E_64D4usize));
    write_u32(stack + 0x48, global_37);
    write_u32(stack + 0x4C, global_38);
    write_u32(stack + 0x50, global_39);
    write_u32(stack + 0x54, global_40);
    write_u32(stack + 0x58, global_41);
    write_u32(stack + 0x5C, global_42);
    write_u32(stack + 0x60, global_43);
    write_u32(stack + 0x64, global_44);
    write_u32(stack + 0x68, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8A60u32), platform::rel(0x807E_6598u32), platform::rel(0x807E_64CCu32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_8A60usize), platform::rel(0x807E_6628u32));
    write_u32(platform::rel(0x8082_8A6Cusize), local_68);
    write_u32(platform::rel(0x8082_8A70usize), local_6c);
    write_u32(platform::rel(0x8082_8A74usize), local_70);
    write_u32(platform::rel(0x8082_8A78usize), local_5c);
    write_u32(platform::rel(0x8082_8A7Cusize), local_60);
    write_u32(platform::rel(0x8082_8A80usize), local_64);
    write_u32(platform::rel(0x8082_8A84usize), local_50);
    write_u32(platform::rel(0x8082_8A88usize), local_54);
    write_u32(platform::rel(0x8082_8A8Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8A60u32), platform::rel(0x8065_90B0u32), platform::rel(0x8082_8A50u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x807E_64D8usize));
    let global_47 = read_u32(platform::rel(0x807E_64DCusize));
    let global_48 = read_u32(platform::rel(0x807E_64E0usize));
    let global_49 = read_u32(platform::rel(0x807E_64E4usize));
    let global_50 = read_u32(platform::rel(0x807E_64E8usize));
    let global_51 = read_u32(platform::rel(0x807E_64ECusize));
    let global_52 = read_u32(platform::rel(0x807E_64F0usize));
    let global_53 = read_u32(platform::rel(0x807E_64F4usize));
    let global_54 = read_u32(platform::rel(0x807E_64F8usize));
    write_u32(stack + 0x24, global_46);
    write_u32(stack + 0x28, global_47);
    write_u32(stack + 0x2C, global_48);
    write_u32(stack + 0x30, global_49);
    write_u32(stack + 0x34, global_50);
    write_u32(stack + 0x38, global_51);
    write_u32(stack + 0x3C, global_52);
    write_u32(stack + 0x40, global_53);
    write_u32(stack + 0x44, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8AA0u32), platform::rel(0x807E_65B4u32), platform::rel(0x807E_64F0u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8AA0usize), platform::rel(0x807E_6628u32));
    write_u32(platform::rel(0x8082_8AACusize), local_44);
    write_u32(platform::rel(0x8082_8AB0usize), local_48);
    write_u32(platform::rel(0x8082_8AB4usize), local_4c);
    write_u32(platform::rel(0x8082_8AB8usize), local_38);
    write_u32(platform::rel(0x8082_8ABCusize), local_3c);
    write_u32(platform::rel(0x8082_8AC0usize), local_40);
    write_u32(platform::rel(0x8082_8AC4usize), local_2c);
    write_u32(platform::rel(0x8082_8AC8usize), local_30);
    write_u32(platform::rel(0x8082_8ACCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8AA0u32), platform::rel(0x8065_90B0u32), platform::rel(0x8082_8A90u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x807E_64FCusize));
    let global_56 = read_u32(platform::rel(0x807E_6500usize));
    let global_57 = read_u32(platform::rel(0x807E_6504usize));
    let global_58 = read_u32(platform::rel(0x807E_6508usize));
    let global_59 = read_u32(platform::rel(0x807E_650Cusize));
    let global_60 = read_u32(platform::rel(0x807E_6510usize));
    let global_61 = read_u32(platform::rel(0x807E_6514usize));
    let global_62 = read_u32(platform::rel(0x807E_6518usize));
    let global_63 = read_u32(platform::rel(0x807E_651Cusize));
    write_u32(stack, global_55);
    write_u32(stack + 4, global_56);
    write_u32(stack + 8, global_57);
    write_u32(stack + 0xC, global_58);
    write_u32(stack + 0x10, global_59);
    write_u32(stack + 0x14, global_60);
    write_u32(stack + 0x18, global_61);
    write_u32(stack + 0x1C, global_62);
    write_u32(stack + 0x20, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x8065_9170usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x807E_6514u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x8082_8ADCu32), platform::rel(0x807E_65D4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8AE8usize), local_20);
    write_u32(platform::rel(0x8082_8AECusize), local_24);
    write_u32(platform::rel(0x8082_8AF0usize), local_28);
    write_u32(platform::rel(0x8082_8AF4usize), local_14);
    write_u32(platform::rel(0x8082_8AF8usize), local_18);
    write_u32(platform::rel(0x8082_8AFCusize), local_1c);
    write_u32(platform::rel(0x8082_8B00usize), local_8);
    write_u32(platform::rel(0x8082_8B04usize), local_c);
    write_u32(platform::rel(0x8082_8B08usize), local_10);
    write_u32(platform::rel(0x8082_8ADCusize), platform::rel(0x807E_65F4u32));
    write_u32(platform::rel(0x8082_8B0Cusize), result_14);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x8082_8ADCu32), platform::rel(0x8065_9110u32), platform::rel(0x8082_8AD0u32), local_c, local_8, local_1c, local_18, local_14);
    result_16
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80659180` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80659260_80659180(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8065_9260usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806593D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806593d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806594F0` (`d_basesNP`), 372 bytes.
pub unsafe fn step_through_8008c3e0_806594f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack + 4, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8A40usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8A40usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    let global_2 = read_f32(platform::rel(0x807C_8A30usize));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_8A2Cusize));
    write_u32(stack + 0x14, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x807C_8A34usize));
    let global_5 = read_f32(platform::rel(0x807C_8A3Cusize));
    let field_7f8375dc = read_u16(((field_4.rotate_left(1) & 2).wrapping_add(platform::rel(0x807C_8A24u32))) as usize) as i16 as u32;
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_6 = read_f32(platform::rel(0x807C_8A38usize));
    let global_7 = read_f32(platform::rel(0x807C_89F8usize));
    let global_8 = read_f32(platform::rel(0x807C_8A00usize));
    let global_9 = read_u32(platform::rel(0x807C_8A18usize));
    let global_10 = read_f32(platform::rel(0x807C_89FCusize));
    write_u8(this + 0x348, (field_4 & 1) as u8);
    let global_11 = read_f32(platform::rel(0x807C_8A04usize));
    write_u16(this + 0x100, 0xE000);
    write_u16(this + 0x102, field_7f8375dc as u16);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_u32(this + 0x434, (field_4 >> 16) & 0xFF);
    write_f32(this + 0x428, (f64::from(global_2) / f64::from(fsubs(local_8, global))) as f32);
    write_f32(this + 0x42C, (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32);
    write_f32(this + 0x430, (f64::from(global_2) / f64::from(fsubs(local_18, global))) as f32);
    write_u8(this + 0x36D, 1);
    write_f32(this + 0xD0, global_4);
    write_f32(this + 0xD4, global_6);
    write_f32(this + 0xD8, global_4);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_5);
    write_f32(this + 0x44C, global_7);
    write_f32(this + 0x450, global_10);
    write_f32(this + 0x454, global_8);
    write_f32(this + 0x458, global_11);
    write_u8(this + 0x45C, 3);
    write_u8(this + 0x45D, 0);
    write_u32(this + 0x460, 0x4F);
    write_u32(this + 0x464, 0x0008_8200);
    write_u16(this + 0x468, 0);
    write_u32(this + 0x46C, global_9);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, (this + 0x44C) as u32, 0x0008_8200, 0x4F, 0, 3, platform::rel(0x807C_89F8u32), global_8, global_10, global_7, global_5, global_6, global_4, (f64::from(global_2) / f64::from(fsubs(local_18, global))) as f32, (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result_2 = call2(method, (this + 0x394) as u32, platform::rel(0x8082_8B20u32));
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80659670` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_800df180_80659670(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x807E_667Cu32), platform::rel(0x807E_666Cu32), global);
    write_u32(this + 0x400, result);
    let result_2 = call2(0x8023_9E30, (this + 0x400) as u32, platform::rel(0x807E_6684u32));
    write_u32(stack, result_2);
    call6(0x8016_A3A0, (this + 0x404) as u32, stack as u32, (this + 0x3D0) as u32, 0x20, 1, 0);
    let result_4 = call1(0x8006_4BD0, (this + 0x404) as u32);
    result_4
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80659700` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80659700(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x14) as usize;
    call1(method, (this + 0x404) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80659870` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_806598c0_80659870(this: usize) -> u32 {
    let field_410 = read_u32(this + 0x410);
    let chosen: u32;
    if field_410 != 0 {
        let result = call1(platform::rel(0x8065_98C0usize), this as u32);
        let chosen_2: u32;
        if result != 0 {
            let result_2 = call1(0x8016_2510, this as u32);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Stores 9 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80659920` (`d_basesNP`), 120 bytes.
pub unsafe fn copy_into_e8_80659920(this: usize, arg4: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(arg4 + 0xE8);
    let global = read_f32(platform::rel(0x807C_8A80usize));
    let global_2 = read_f32(platform::rel(0x807C_8A8Cusize));
    let field_7f837590 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_8A70u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_8A84usize));
    let global_4 = read_f32(platform::rel(0x807C_8A34usize));
    let global_5 = read_f32(platform::rel(0x807C_8A88usize));
    let field_7f837588 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_8A78u32))) as usize);
    let global_6 = read_f32(platform::rel(0x807C_8A90usize));
    let field_7f8375dc = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x807C_8A24u32))) as usize) as i16 as u32;
    write_f32(this + 0xE8, fadds(f64::from((f64::from(global) * f64::from(field_e8)) as f32), f64::from(field_7f837590)));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    write_f32(this + 0x114, global_5);
    write_f32(this + 0xF4, field_7f837588);
    write_f32(this + 0x118, global_2);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x11C, global_6);
    write_u16(this + 0x102, field_7f8375dc as u16);
    global_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806599A0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_806599a0(this: usize) {
    let global = read_f32(platform::rel(0x807C_8A34usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806599C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806599c0() {
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80659AF0` (`d_basesNP`), 96 bytes.
pub unsafe fn call_8008c330_80659af0(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807C_8A98usize));
    let global_2 = read_f32(platform::rel(0x807C_8A94usize));
    let field_7f837618 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_89E8u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_8A34usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xE8, field_7f837618);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0xB4, global);
    write_f32(this + 0x414, field_ac);
    write_f32(this + 0x418, field_b0);
    write_f32(this + 0x41C, global);
    write_u32(this + 0x420, 0x50);
    write_u32(this + 0x424, 0x1E);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x148) as u32, 0x50, platform::rel(0x807C_89E8u32), field_ac, global, global_3, global_2, field_7f837618);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80659B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80659b50() {
}

/// Stores 5 fields, starting at `+0x434`.
///
/// # Original (untabled)
/// - Address: `0x80659C90` (`d_basesNP`), 132 bytes.
pub unsafe fn copy_into_434_80659c90(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 4, 8u32 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8A40usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8A40usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x807C_8A28usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0x14, 8u32 ^ 0x8000_0000);
    let field_e8 = read_f32(this + 0xE8);
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u32(stack + 0xC, 8u32 ^ 0x8000_0000);
    write_u32(stack + 8, 0x4330_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(this + 0x434, 8);
    write_f32(this + 0x428, (f64::from(global_2) / f64::from(fsubs(local_8, global))) as f32);
    write_f32(this + 0x430, (f64::from(global_2) / f64::from(fsubs(local_18, global))) as f32);
    write_f32(this + 0x42C, (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32);
    write_f32(this + 0x10C, field_e8.abs());
    (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80659D20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80659d20() {
}

/// Stores 3 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80659E70` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_ec_80659e70(this: usize) {
    let global = read_f32(platform::rel(0x807C_8A34usize));
    write_f32(this + 0xEC, global);
    write_u32(this + 0x438, 0xF0);
    write_u16(this + 0x43C, 0x800);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80659E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80659e90() {
}

/// Stores 5 fields, starting at `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x8065A070` (`d_basesNP`), 84 bytes.
pub unsafe fn copy_into_f4_8065a070(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_8A34usize));
    let global_2 = read_f32(platform::rel(0x807C_8AB8usize));
    let global_3 = read_f32(platform::rel(0x807C_8ABCusize));
    let global_4 = read_f32(platform::rel(0x807C_8AC0usize));
    let field_7f837550 = read_f32((((((u32::from(field_e8 >= global)).leading_zeros()).rotate_left(29)) & 0x1FFF_FFFC).wrapping_add(platform::rel(0x807C_8AB0u32))) as usize);
    write_f32(this + 0xF4, field_7f837550);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x11C, global_3);
    write_f32(this + 0x114, global_4);
    global_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065A0D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065a0d0() {
}

/// Stores 3 fields, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x8065A190` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_100_8065a190(this: usize) {
    let field_3f8 = u32::from(read_u16(this + 0x3F8));
    let field_3fc = u32::from(read_u16(this + 0x3FC));
    let field_3fa = u32::from(read_u16(this + 0x3FA));
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x100, (field_100.wrapping_add(field_3f8 as i16 as u32)) as u16);
    write_u16(this + 0x102, (field_102.wrapping_add(field_3fa as i16 as u32)) as u16);
    write_u16(this + 0x104, (field_104.wrapping_add(field_3fc as i16 as u32)) as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065A1D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065a1d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065A1E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065a1e0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065A1F0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_8065a1f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
    let result_2 = call5(0x8019_8660, global, 0x1EC, field_0, stack as u32, 0);
    result_2
}

/// Stores to `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x8065A250` (`d_basesNP`), 20 bytes.
pub unsafe fn set_100_8065a250(this: usize) {
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x1400) as u16);
}

/// Calls `0x80659730`.
///
/// # Original (untabled)
/// - Address: `0x8065A260` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80659730_8065a260(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8065_9730usize), arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065A270` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_8065a270(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x404), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065A2F0` (`d_basesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_8065a2f0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_6810usize));
    let global_2 = read_u32(platform::rel(0x807E_6814usize));
    let global_3 = read_u32(platform::rel(0x807E_6818usize));
    let global_4 = read_u32(platform::rel(0x807E_681Cusize));
    let global_5 = read_u32(platform::rel(0x807E_6820usize));
    let global_6 = read_u32(platform::rel(0x807E_6824usize));
    let global_7 = read_u32(platform::rel(0x807E_6828usize));
    let global_8 = read_u32(platform::rel(0x807E_682Cusize));
    let global_9 = read_u32(platform::rel(0x807E_6830usize));
    write_u32(stack + 0x90, global);
    write_u32(stack + 0x94, global_2);
    write_u32(stack + 0x98, global_3);
    write_u32(stack + 0x9C, global_4);
    write_u32(stack + 0xA0, global_5);
    write_u32(stack + 0xA4, global_6);
    write_u32(stack + 0xA8, global_7);
    write_u32(stack + 0xAC, global_8);
    write_u32(stack + 0xB0, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8B20u32), platform::rel(0x807E_68C4u32), platform::rel(0x807E_6828u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_8B20usize), platform::rel(0x807E_6958u32));
    write_u32(platform::rel(0x8082_8B2Cusize), local_b0);
    write_u32(platform::rel(0x8082_8B30usize), local_b4);
    write_u32(platform::rel(0x8082_8B34usize), local_b8);
    write_u32(platform::rel(0x8082_8B38usize), local_a4);
    write_u32(platform::rel(0x8082_8B3Cusize), local_a8);
    write_u32(platform::rel(0x8082_8B40usize), local_ac);
    write_u32(platform::rel(0x8082_8B44usize), local_98);
    write_u32(platform::rel(0x8082_8B48usize), local_9c);
    write_u32(platform::rel(0x8082_8B4Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8B20u32), platform::rel(0x8065_A6F0u32), platform::rel(0x8082_8B10u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x807E_6834usize));
    let global_11 = read_u32(platform::rel(0x807E_6838usize));
    let global_12 = read_u32(platform::rel(0x807E_683Cusize));
    let global_13 = read_u32(platform::rel(0x807E_6840usize));
    let global_14 = read_u32(platform::rel(0x807E_6844usize));
    let global_15 = read_u32(platform::rel(0x807E_6848usize));
    let global_16 = read_u32(platform::rel(0x807E_684Cusize));
    let global_17 = read_u32(platform::rel(0x807E_6850usize));
    let global_18 = read_u32(platform::rel(0x807E_6854usize));
    write_u32(stack + 0x6C, global_10);
    write_u32(stack + 0x70, global_11);
    write_u32(stack + 0x74, global_12);
    write_u32(stack + 0x78, global_13);
    write_u32(stack + 0x7C, global_14);
    write_u32(stack + 0x80, global_15);
    write_u32(stack + 0x84, global_16);
    write_u32(stack + 0x88, global_17);
    write_u32(stack + 0x8C, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8B60u32), platform::rel(0x807E_68E0u32), platform::rel(0x807E_684Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_8B60usize), platform::rel(0x807E_6958u32));
    write_u32(platform::rel(0x8082_8B6Cusize), local_8c);
    write_u32(platform::rel(0x8082_8B70usize), local_90);
    write_u32(platform::rel(0x8082_8B74usize), local_94);
    write_u32(platform::rel(0x8082_8B78usize), local_80);
    write_u32(platform::rel(0x8082_8B7Cusize), local_84);
    write_u32(platform::rel(0x8082_8B80usize), local_88);
    write_u32(platform::rel(0x8082_8B84usize), local_74);
    write_u32(platform::rel(0x8082_8B88usize), local_78);
    write_u32(platform::rel(0x8082_8B8Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8B60u32), platform::rel(0x8065_A6F0u32), platform::rel(0x8082_8B50u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x807E_6858usize));
    let global_20 = read_u32(platform::rel(0x807E_685Cusize));
    let global_21 = read_u32(platform::rel(0x807E_6860usize));
    let global_22 = read_u32(platform::rel(0x807E_6864usize));
    let global_23 = read_u32(platform::rel(0x807E_6868usize));
    let global_24 = read_u32(platform::rel(0x807E_686Cusize));
    let global_25 = read_u32(platform::rel(0x807E_6870usize));
    let global_26 = read_u32(platform::rel(0x807E_6874usize));
    let global_27 = read_u32(platform::rel(0x807E_6878usize));
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8BA0u32), platform::rel(0x807E_68FCu32), platform::rel(0x807E_6870u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_8BA0usize), platform::rel(0x807E_6958u32));
    write_u32(platform::rel(0x8082_8BACusize), local_68);
    write_u32(platform::rel(0x8082_8BB0usize), local_6c);
    write_u32(platform::rel(0x8082_8BB4usize), local_70);
    write_u32(platform::rel(0x8082_8BB8usize), local_5c);
    write_u32(platform::rel(0x8082_8BBCusize), local_60);
    write_u32(platform::rel(0x8082_8BC0usize), local_64);
    write_u32(platform::rel(0x8082_8BC4usize), local_50);
    write_u32(platform::rel(0x8082_8BC8usize), local_54);
    write_u32(platform::rel(0x8082_8BCCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8BA0u32), platform::rel(0x8065_A6F0u32), platform::rel(0x8082_8B90u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x807E_687Cusize));
    let global_29 = read_u32(platform::rel(0x807E_6880usize));
    let global_30 = read_u32(platform::rel(0x807E_6884usize));
    let global_31 = read_u32(platform::rel(0x807E_6888usize));
    let global_32 = read_u32(platform::rel(0x807E_688Cusize));
    let global_33 = read_u32(platform::rel(0x807E_6890usize));
    let global_34 = read_u32(platform::rel(0x807E_6894usize));
    let global_35 = read_u32(platform::rel(0x807E_6898usize));
    let global_36 = read_u32(platform::rel(0x807E_689Cusize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8BE0u32), platform::rel(0x807E_691Cu32), platform::rel(0x807E_6894u32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8BE0usize), platform::rel(0x807E_6958u32));
    write_u32(platform::rel(0x8082_8BECusize), local_44);
    write_u32(platform::rel(0x8082_8BF0usize), local_48);
    write_u32(platform::rel(0x8082_8BF4usize), local_4c);
    write_u32(platform::rel(0x8082_8BF8usize), local_38);
    write_u32(platform::rel(0x8082_8BFCusize), local_3c);
    write_u32(platform::rel(0x8082_8C00usize), local_40);
    write_u32(platform::rel(0x8082_8C04usize), local_2c);
    write_u32(platform::rel(0x8082_8C08usize), local_30);
    write_u32(platform::rel(0x8082_8C0Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8BE0u32), platform::rel(0x8065_A6F0u32), platform::rel(0x8082_8BD0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x807E_68A0usize));
    let global_38 = read_u32(platform::rel(0x807E_68A4usize));
    let global_39 = read_u32(platform::rel(0x807E_68A8usize));
    let global_40 = read_u32(platform::rel(0x807E_68ACusize));
    let global_41 = read_u32(platform::rel(0x807E_68B0usize));
    let global_42 = read_u32(platform::rel(0x807E_68B4usize));
    let global_43 = read_u32(platform::rel(0x807E_68B8usize));
    let global_44 = read_u32(platform::rel(0x807E_68BCusize));
    let global_45 = read_u32(platform::rel(0x807E_68C0usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8C20u32), platform::rel(0x807E_6938u32), platform::rel(0x807E_68B8u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8C20usize), platform::rel(0x807E_6958u32));
    write_u32(platform::rel(0x8082_8C2Cusize), local_20);
    write_u32(platform::rel(0x8082_8C30usize), local_24);
    write_u32(platform::rel(0x8082_8C34usize), local_28);
    write_u32(platform::rel(0x8082_8C38usize), local_14);
    write_u32(platform::rel(0x8082_8C3Cusize), local_18);
    write_u32(platform::rel(0x8082_8C40usize), local_1c);
    write_u32(platform::rel(0x8082_8C44usize), global_37);
    write_u32(platform::rel(0x8082_8C48usize), local_c);
    write_u32(platform::rel(0x8082_8C4Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8082_8C20u32), platform::rel(0x8065_A6F0u32), platform::rel(0x8082_8C10u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065A750` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8065a750(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8065A7E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8065a7e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x8005C930`.
///
/// # Original (untabled)
/// - Address: `0x8065A8D0` (`d_basesNP`), 12 bytes.
pub unsafe fn call_8005c930_8065a8d0() -> u32 {
    let global = read_u32(0x8042_9C94);
    let result = call1(0x8005_C930, global);
    result
}

/// Calls `0x80064490`.
///
/// # Original (untabled)
/// - Address: `0x8065A8E0` (`d_basesNP`), 24 bytes.
pub unsafe fn call_80064490_8065a8e0(this: usize, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg4 == 2 {
        let field_3d0 = read_u32(this + 0x3D0);
        write_u32(this + 0x3D0, field_3d0.wrapping_add(1));
        chosen = field_3d0;
    } else {
        chosen = arg5;
    }
    let result = call3(0x8006_4490, this as u32, arg4, chosen);
    result
}

/// Calls `0x8001CCF0`.
///
/// # Original (untabled)
/// - Address: `0x8065A900` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8001ccf0_8065a900(arg3: u32) -> u32 {
    let result = call1(0x8001_CCF0, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065A930` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_8001cd10_8065a930(arg3: u32) -> u32 {
    call1(0x8001_CD10, arg3);
    let global = read_u32(0x8042_9C94);
    call2(0x8005_CA50, global, 1);
    1
}

/// Calls `0x80162D50`.
///
/// # Original (untabled)
/// - Address: `0x8065A970` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_80162d50_8065a970() -> u32 {
    let result = call2(0x8016_2D50, 0xC3, 0);
    result
}

/// Calls `0x8019BC50`.
///
/// # Original (untabled)
/// - Address: `0x8065A980` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bc50_8065a980() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BC50, global, 1);
    result
}

/// Calls `0x8019BD20`.
///
/// # Original (untabled)
/// - Address: `0x8065A990` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bd20_8065a990() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BD20, global, 1);
    result
}

/// Writes fixed values, starting at `+0x15C`.
///
/// # Original (untabled)
/// - Address: `0x8065A9A0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_15c_8065a9a0(this: usize) {
    let pointer = read_u32(0x8042_9F10) as usize;
    write_u32(pointer + 0x15C, 1);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065AC60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065ac60() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065AC70` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8005c930_8065ac70(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D48) as usize;
    write_u8(pointer + 0xBCA, 1);
    let pointer_2 = read_u32(0x8042_9F10) as usize;
    write_u32(pointer_2 + 0x15C, 1);
    let global = read_u32(0x8042_9C94);
    call4(0x8005_C930, global, 0x8043_0000, 0x8043_0000, pointer as u32);
    let result_2 = call1(0x8001_CD20, this as u32);
    write_u32(this + 0x360, 1);
    result_2
}

/// Calls the virtual method in slot `+0x807E699C`.
///
/// # Original (untabled)
/// - Address: `0x8065ACE0` (`d_basesNP`), 480 bytes.
pub unsafe fn call_slot_807e699c_8065ace0(this: usize) {
    // A `switch` on the step word at `+0x360` (jump table `0x807E699C`).
    let actor = this as u32;
    let step = read_u32(this + 0x360);
    let advance = || write_u32(this + 0x360, read_u32(this + 0x360).wrapping_add(1));
    let message_done = |wanted| call2(0x8005_CCD0, read_u32(0x8042_9C94), wanted) != 0;
    match step {
        1 => {
            if message_done(2) {
                advance();
            }
        }
        2 => {
            let flags = read_u32(this + 0x3E0);
            if flags & 1 != 0 {
                write_u32(this + 0x360, step + 1);
                write_u32(this + 0x3E0, flags & !1);
            }
        }
        3 => {
            if message_done(3) {
                call2(0x8019_C250, read_u32(0x8042_A4A8), 0);
                write_u32(this + 0x3D0, u32::MAX);
                advance();
            }
        }
        4 => {
            if (read_u32(this + 0x3D0) as i32) >= 260 {
                write_u8(read_u32(0x8042_A328) as usize + 0x44C, 1);
                call1(0x8001_CDB0, actor);
                advance();
            }
        }
        5 => {
            if read_u32(read_u32(0x8042_A328) as usize + 0x444) == 0 {
                write_u32(this + 0x3D0, u32::MAX);
                write_u32(this + 0x360, step + 1);
            }
        }
        6 => {
            if (read_u32(this + 0x3D0) as i32) >= 1 {
                let found = call1(0x8016_2D00, read_u32(this + 0x3D8));
                write_u32(found as usize + 0x380, 3);
                let method = read_u32(read_u32(found as usize + 0x60) as usize + 0xD4);
                call2(method as usize, found, 0x8035_8804);
                advance();
            }
        }
        7 => {
            if message_done(4) {
                write_u32(this + 0x3D0, u32::MAX);
                advance();
            }
        }
        8 => {
            if (read_u32(this + 0x3D0) as i32) >= 200 {
                if call2(0x8001_CE60, actor, 0) == 0 {
                    call4(0x8010_2260, 3, 0, 0, 5);
                }
                advance();
            }
        }
        _ => {}
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065AEC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065aec0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8065AED0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8065aed0() -> u32 {
    1
}

/// Reads the field at `+0x3D4`.
///
/// # Original (untabled)
/// - Address: `0x8065AEE0` (`d_basesNP`), 8 bytes.
pub unsafe fn get_3d4_8065aee0(this: usize) -> u32 {
    let field_3d4 = read_u32(this + 0x3D4);
    field_3d4
}

/// Stores to `+0x3D8`.
///
/// # Original (untabled)
/// - Address: `0x8065AEF0` (`d_basesNP`), 8 bytes.
pub unsafe fn set_3d8_8065aef0(this: usize, arg4: u32) {
    write_u32(this + 0x3D8, arg4);
}

/// Reads the field at `+0x3D8`.
///
/// # Original (untabled)
/// - Address: `0x8065AF00` (`d_basesNP`), 8 bytes.
pub unsafe fn get_3d8_8065af00(this: usize) -> u32 {
    let field_3d8 = read_u32(this + 0x3D8);
    field_3d8
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8065AF10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8065af10() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065AF20` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8065af20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065AF80` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_8065b230_8065af80() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_6AFCusize));
    let global_2 = read_u32(platform::rel(0x807E_6B00usize));
    let global_3 = read_u32(platform::rel(0x807E_6B04usize));
    let global_4 = read_u32(platform::rel(0x807E_6B08usize));
    let global_5 = read_u32(platform::rel(0x807E_6B0Cusize));
    let global_6 = read_u32(platform::rel(0x807E_6B10usize));
    let global_7 = read_u32(platform::rel(0x807E_6B14usize));
    let global_8 = read_u32(platform::rel(0x807E_6B18usize));
    let global_9 = read_u32(platform::rel(0x807E_6B1Cusize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8065_B230usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_6B14u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_8C5Cu32), platform::rel(0x807E_6B44u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_8C68usize), local_44);
    write_u32(platform::rel(0x8082_8C6Cusize), local_48);
    write_u32(platform::rel(0x8082_8C70usize), local_4c);
    write_u32(platform::rel(0x8082_8C74usize), local_38);
    write_u32(platform::rel(0x8082_8C78usize), local_3c);
    write_u32(platform::rel(0x8082_8C7Cusize), local_40);
    write_u32(platform::rel(0x8082_8C80usize), local_2c);
    write_u32(platform::rel(0x8082_8C84usize), local_30);
    write_u32(platform::rel(0x8082_8C88usize), local_34);
    write_u32(platform::rel(0x8082_8C5Cusize), platform::rel(0x807E_6B9Cu32));
    write_u32(platform::rel(0x8082_8C8Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8C5Cu32), platform::rel(0x8065_B1C0u32), platform::rel(0x8082_8C50u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_6B20usize));
    let global_11 = read_u32(platform::rel(0x807E_6B24usize));
    let global_12 = read_u32(platform::rel(0x807E_6B28usize));
    let global_13 = read_u32(platform::rel(0x807E_6B2Cusize));
    let global_14 = read_u32(platform::rel(0x807E_6B30usize));
    let global_15 = read_u32(platform::rel(0x807E_6B34usize));
    let global_16 = read_u32(platform::rel(0x807E_6B38usize));
    let global_17 = read_u32(platform::rel(0x807E_6B3Cusize));
    let global_18 = read_u32(platform::rel(0x807E_6B40usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8065_B220usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807E_6B38u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_8C9Cu32), platform::rel(0x807E_6B70u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8CA8usize), local_20);
    write_u32(platform::rel(0x8082_8CACusize), local_24);
    write_u32(platform::rel(0x8082_8CB0usize), local_28);
    write_u32(platform::rel(0x8082_8CB4usize), local_14);
    write_u32(platform::rel(0x8082_8CB8usize), local_18);
    write_u32(platform::rel(0x8082_8CBCusize), local_1c);
    write_u32(platform::rel(0x8082_8CC0usize), local_8);
    write_u32(platform::rel(0x8082_8CC4usize), local_c);
    write_u32(platform::rel(0x8082_8CC8usize), local_10);
    write_u32(platform::rel(0x8082_8C9Cusize), platform::rel(0x807E_6B9Cu32));
    write_u32(platform::rel(0x8082_8CCCusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_8C9Cu32), platform::rel(0x8065_B1C0u32), platform::rel(0x8082_8C90u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065B240` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8065b320_8065b240(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8065_B320usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8065B490` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8065b490(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065B5A0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_8065b660_8065b5a0(this: usize) -> u32 {
    call1(platform::rel(0x8065_B660usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_8AD0usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    let chosen: f32;
    if field_4 & 0xF == 0 {
        let global_2 = read_f32(platform::rel(0x807C_8AD4usize));
        chosen = global_2;
    } else {
        let chosen_2: f32;
        if field_4 & 0xF == 1 {
            let global_3 = read_f32(platform::rel(0x807C_8AD4usize));
            chosen_2 = global_3;
        } else {
            let chosen_3: f32;
            if field_4 & 0xF == 2 {
                let global_4 = read_f32(platform::rel(0x807C_8AD8usize));
                chosen_3 = global_4;
            } else {
                let global_5 = read_f32(platform::rel(0x807C_8ADCusize));
                chosen_3 = global_5;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    write_f32(this + 0xB4, chosen);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_8CDCu32));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8065B8F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8065b8f0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065B900` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065b900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065B910` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065b910() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065B920` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065b920() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065B930` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_8016a340_8065b930(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065B9B0` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_8065b590_8065b9b0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_6D74usize));
    let global_2 = read_u32(platform::rel(0x807E_6D78usize));
    let global_3 = read_u32(platform::rel(0x807E_6D7Cusize));
    let global_4 = read_u32(platform::rel(0x807E_6D80usize));
    let global_5 = read_u32(platform::rel(0x807E_6D84usize));
    let global_6 = read_u32(platform::rel(0x807E_6D88usize));
    let global_7 = read_u32(platform::rel(0x807E_6D8Cusize));
    let global_8 = read_u32(platform::rel(0x807E_6D90usize));
    let global_9 = read_u32(platform::rel(0x807E_6D94usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8065_B590usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_6D8Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_8CDCu32), platform::rel(0x807E_6D98u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_8CE8usize), local_20);
    write_u32(platform::rel(0x8082_8CECusize), local_24);
    write_u32(platform::rel(0x8082_8CF0usize), local_28);
    write_u32(platform::rel(0x8082_8CF4usize), local_14);
    write_u32(platform::rel(0x8082_8CF8usize), local_18);
    write_u32(platform::rel(0x8082_8CFCusize), local_1c);
    write_u32(platform::rel(0x8082_8D00usize), local_8);
    write_u32(platform::rel(0x8082_8D04usize), local_c);
    write_u32(platform::rel(0x8082_8D08usize), local_10);
    write_u32(platform::rel(0x8082_8CDCusize), platform::rel(0x807E_6DBCu32));
    write_u32(platform::rel(0x8082_8D0Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8082_8CDCu32), platform::rel(0x8065_BB40u32), platform::rel(0x8082_8CD0u32), platform::rel(0x807E_6DBCu32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8065BAE0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_8065bae0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065BBA0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8065bc80_8065bba0(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8065_BC80usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8065BDF0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8065bdf0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065C010` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_80064610_8065c010(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807E_6ECCusize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807E_6EC8usize));
    let field_ac = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807E_6EC4usize));
    write_f32(stack + 0x14, fadds(f64::from(field_b4), f64::from(global)));
    write_f32(stack + 0x10, fadds(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0xC, fadds(f64::from(field_ac), f64::from(global_3)));
    let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(0x21, 1, (stack + 0xC) as u32, 0, 0, field_ac, fadds(f64::from(field_b0), f64::from(global_2)), field_b0, fadds(f64::from(field_b4), f64::from(global)));
    let field_b0_2 = read_f32(result.wrapping_add(0xB0) as usize);
    let global_4 = read_f32(platform::rel(0x807E_6ED0usize));
    let global_5 = read_f32(platform::rel(0x807C_8AE8usize));
    write_f32(result.wrapping_add(0xB0) as usize, fadds(f64::from(field_b0_2), f64::from(global_4)));
    write_f32(stack, global_5);
    write_f32(stack + 4, global_5);
    write_f32(stack + 8, global_5);
    let object_99e4 = read_u32(this + 0x99E4) as usize;
    let method = read_u32(object_99e4 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x99E4) as u32, platform::rel(0x807E_6E34u32), 0, stack as u32, 0, 0, fadds(f64::from(field_b0_2), f64::from(global_4)), field_b0_2);
    call1(platform::rel(0x8065_C370usize), this as u32);
    let global_6 = read_f32(platform::rel(0x807C_8AE8usize));
    write_f32(this + 0x9CC4, global_6);
    (this + 0x0001_0000) as u32
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065C880` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8065c740_8065c880(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8065_C740usize), this as u32);
    let field_3d0 = read_u32(this + 0x3D0);
    write_u32(this + 0x3D0, field_3d0.wrapping_add(1));
    1
}

/// Calls `0x8001CCF0`.
///
/// # Original (untabled)
/// - Address: `0x8065C8E0` (`d_basesNP`), 44 bytes.
pub unsafe fn forward_to_8001ccf0_8065c8e0(arg3: u32) -> u32 {
    let result = call1(0x8001_CCF0, arg3);
    (0u32.wrapping_sub(result) | result) >> 31
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065C910` (`d_basesNP`), 52 bytes.
pub unsafe fn step_through_8001cd10_8065c910(arg3: u32) -> u32 {
    call1(0x8001_CD10, arg3);
    let global = read_u32(0x8042_9C94);
    call2(0x8005_CA50, global, 1);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8065C950` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8065c950() -> u32 {
    1
}

/// Calls `0x80102260`.
///
/// # Original (untabled)
/// - Address: `0x8065C960` (`d_basesNP`), 20 bytes.
pub unsafe fn forward_to_80102260_8065c960() -> u32 {
    let result = call4(0x8010_2260, 3, 0, 2, 5);
    result
}

/// Calls `0x8019BC50`.
///
/// # Original (untabled)
/// - Address: `0x8065C980` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bc50_8065c980() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BC50, global, 1);
    result
}

/// Calls `0x8019BD20`.
///
/// # Original (untabled)
/// - Address: `0x8065C990` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bd20_8065c990() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BD20, global, 1);
    result
}

/// Stores to `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8065DCB0` (`d_basesNP`), 20 bytes.
pub unsafe fn set_0_8065dcb0() {
    let global = u32::from(read_u8(0x8042_A178));
    write_u8(0x8042_A178, (global | 0x80) as u8);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8065DCD0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_800e7de0_8065dcd0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_8AE8usize));
    write_f32(this + 0x9CC4, global);
    let global_2 = read_f32(platform::rel(0x807E_72A8usize));
    let method_call = platform::guest_fn!(0x800E_7DE0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x9C20) as u32, (this + 0x0001_0000) as u32, global_2);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x807E_72ACusize));
    let method_call = platform::guest_fn!(0x800E_80C0, fn(u32, f32) -> u32);
    method_call((this + 0x9C20) as u32, fadds(f64::from(field_b0), f64::from(global_3)));
    write_u32(this + 0x3D0, 0xFFFF_FFFF);
    write_u32(this + 0x3E0, 0);
    0xFFFF_FFFF
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065E5A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065e5a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065E8B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065e8b0() {
}

/// Calls `0x8005B5D0`.
///
/// # Original (untabled)
/// - Address: `0x8065E8C0` (`d_basesNP`), 92 bytes.
pub unsafe fn call_8005b5d0_8065e8c0(this: usize) -> u32 {
    let global = read_u32(0x8042_9C94);
    call2(0x8005_B5D0, global, 1);
    let pointer = read_u32(0x8042_A070) as usize;
    write_u8(pointer + 0xC, 0);
    let pointer_2 = read_u32(0x8042_9F10) as usize;
    write_u32(pointer_2 + 0x15C, 0);
    write_u32(this + 0x3E0, 1);
    pointer_2 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065ED50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065ed50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8065F780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8065f780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806602C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806602c0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806602D0` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_80162d50_806602d0(this: usize) -> u32 {
    let result = call2(0x8016_2D50, 0x101, 0);
    let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0x2C8) as usize;
    call1(method, result);
    let pointer = read_u32(0x8042_9F10) as usize;
    write_u32(pointer + 0x15C, 0);
    let global = read_u32(0x8042_9C94);
    let result_3 = call3(0x8005_B5D0, global, 1, pointer as u32);
    write_u32(this + 0x3D0, 0xFFFF_FFFF);
    write_u32(this + 0x3E0, 0);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80660EA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80660ea0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80661DE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80661de0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80661DF0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80661df0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80661E00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80661e00() -> u32 {
    0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80661E10` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_802dca98_80661e10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x9C54), platform::rel(0x8064_6C90u32), 4, 8);
        call2(0x800E_7C70, arg3.wrapping_add(0x9C20), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x9AF8), platform::rel(0x8065_7200u32), 0x128, 1);
        call4(0x802D_CA98, arg3.wrapping_add(0x99E4), platform::rel(0x8064_1E50u32), 0x114, 1);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 21 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80661EE0` (`d_basesNP`), 1876 bytes.
pub unsafe fn step_through_80662700_80661ee0() -> u32 {
    // The original's frame of 0x180 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 94]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_7650usize));
    let global_2 = read_u32(platform::rel(0x807E_7654usize));
    let global_3 = read_u32(platform::rel(0x807E_7658usize));
    let global_4 = read_u32(platform::rel(0x807E_765Cusize));
    let global_5 = read_u32(platform::rel(0x807E_7660usize));
    let global_6 = read_u32(platform::rel(0x807E_7664usize));
    let global_7 = read_u32(platform::rel(0x807E_7668usize));
    let global_8 = read_u32(platform::rel(0x807E_766Cusize));
    let global_9 = read_u32(platform::rel(0x807E_7670usize));
    write_u32(stack + 0x134, global);
    write_u32(stack + 0x138, global_2);
    write_u32(stack + 0x13C, global_3);
    write_u32(stack + 0x140, global_4);
    write_u32(stack + 0x144, global_5);
    write_u32(stack + 0x148, global_6);
    write_u32(stack + 0x14C, global_7);
    write_u32(stack + 0x150, global_8);
    write_u32(stack + 0x154, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8066_2700usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_7668u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_8D1Cu32), platform::rel(0x807E_774Cu32));
    let local_154 = read_u32(stack + 0x14C);
    let local_158 = read_u32(stack + 0x150);
    let local_15c = read_u32(stack + 0x154);
    let local_148 = read_u32(stack + 0x140);
    let local_14c = read_u32(stack + 0x144);
    let local_150 = read_u32(stack + 0x148);
    let local_13c = read_u32(stack + 0x134);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    write_u32(platform::rel(0x8082_8D28usize), local_154);
    write_u32(platform::rel(0x8082_8D2Cusize), local_158);
    write_u32(platform::rel(0x8082_8D30usize), local_15c);
    write_u32(platform::rel(0x8082_8D34usize), local_148);
    write_u32(platform::rel(0x8082_8D38usize), local_14c);
    write_u32(platform::rel(0x8082_8D3Cusize), local_150);
    write_u32(platform::rel(0x8082_8D40usize), local_13c);
    write_u32(platform::rel(0x8082_8D44usize), local_140);
    write_u32(platform::rel(0x8082_8D48usize), local_144);
    write_u32(platform::rel(0x8082_8D1Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8D4Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8D1Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8D10u32), local_140, local_13c, local_150, local_14c, local_148);
    let global_10 = read_u32(platform::rel(0x807E_7674usize));
    let global_11 = read_u32(platform::rel(0x807E_7678usize));
    let global_12 = read_u32(platform::rel(0x807E_767Cusize));
    let global_13 = read_u32(platform::rel(0x807E_7680usize));
    let global_14 = read_u32(platform::rel(0x807E_7684usize));
    let global_15 = read_u32(platform::rel(0x807E_7688usize));
    let global_16 = read_u32(platform::rel(0x807E_768Cusize));
    let global_17 = read_u32(platform::rel(0x807E_7690usize));
    let global_18 = read_u32(platform::rel(0x807E_7694usize));
    write_u32(stack + 0x110, global_10);
    write_u32(stack + 0x114, global_11);
    write_u32(stack + 0x118, global_12);
    write_u32(stack + 0x11C, global_13);
    write_u32(stack + 0x120, global_14);
    write_u32(stack + 0x124, global_15);
    write_u32(stack + 0x128, global_16);
    write_u32(stack + 0x12C, global_17);
    write_u32(stack + 0x130, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8065_BFB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807E_768Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_8D5Cu32), platform::rel(0x807E_7770u32));
    let local_130 = read_u32(stack + 0x128);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_124 = read_u32(stack + 0x11C);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_118 = read_u32(stack + 0x110);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    write_u32(platform::rel(0x8082_8D68usize), local_130);
    write_u32(platform::rel(0x8082_8D6Cusize), local_134);
    write_u32(platform::rel(0x8082_8D70usize), local_138);
    write_u32(platform::rel(0x8082_8D74usize), local_124);
    write_u32(platform::rel(0x8082_8D78usize), local_128);
    write_u32(platform::rel(0x8082_8D7Cusize), local_12c);
    write_u32(platform::rel(0x8082_8D80usize), local_118);
    write_u32(platform::rel(0x8082_8D84usize), local_11c);
    write_u32(platform::rel(0x8082_8D88usize), local_120);
    write_u32(platform::rel(0x8082_8D5Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8D8Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8D5Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8D50u32), local_11c, local_118, local_12c, local_128, local_124);
    let global_19 = read_u32(platform::rel(0x807E_7698usize));
    let global_20 = read_u32(platform::rel(0x807E_769Cusize));
    let global_21 = read_u32(platform::rel(0x807E_76A0usize));
    let global_22 = read_u32(platform::rel(0x807E_76A4usize));
    let global_23 = read_u32(platform::rel(0x807E_76A8usize));
    let global_24 = read_u32(platform::rel(0x807E_76ACusize));
    let global_25 = read_u32(platform::rel(0x807E_76B0usize));
    let global_26 = read_u32(platform::rel(0x807E_76B4usize));
    let global_27 = read_u32(platform::rel(0x807E_76B8usize));
    write_u32(stack + 0xEC, global_19);
    write_u32(stack + 0xF0, global_20);
    write_u32(stack + 0xF4, global_21);
    write_u32(stack + 0xF8, global_22);
    write_u32(stack + 0xFC, global_23);
    write_u32(stack + 0x100, global_24);
    write_u32(stack + 0x104, global_25);
    write_u32(stack + 0x108, global_26);
    write_u32(stack + 0x10C, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x8065_BFC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807E_76B0u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_8D9Cu32), platform::rel(0x807E_7794u32));
    let local_10c = read_u32(stack + 0x104);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_100 = read_u32(stack + 0xF8);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_f4 = read_u32(stack + 0xEC);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    write_u32(platform::rel(0x8082_8DA8usize), local_10c);
    write_u32(platform::rel(0x8082_8DACusize), local_110);
    write_u32(platform::rel(0x8082_8DB0usize), local_114);
    write_u32(platform::rel(0x8082_8DB4usize), local_100);
    write_u32(platform::rel(0x8082_8DB8usize), local_104);
    write_u32(platform::rel(0x8082_8DBCusize), local_108);
    write_u32(platform::rel(0x8082_8DC0usize), local_f4);
    write_u32(platform::rel(0x8082_8DC4usize), local_f8);
    write_u32(platform::rel(0x8082_8DC8usize), local_fc);
    write_u32(platform::rel(0x8082_8D9Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8DCCusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8D9Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8D90u32), local_f8, local_f4, local_108, local_104, local_100);
    let global_28 = read_u32(platform::rel(0x807E_76BCusize));
    let global_29 = read_u32(platform::rel(0x807E_76C0usize));
    let global_30 = read_u32(platform::rel(0x807E_76C4usize));
    let global_31 = read_u32(platform::rel(0x807E_76C8usize));
    let global_32 = read_u32(platform::rel(0x807E_76CCusize));
    let global_33 = read_u32(platform::rel(0x807E_76D0usize));
    let global_34 = read_u32(platform::rel(0x807E_76D4usize));
    let global_35 = read_u32(platform::rel(0x807E_76D8usize));
    let global_36 = read_u32(platform::rel(0x807E_76DCusize));
    write_u32(stack + 0xC8, global_28);
    write_u32(stack + 0xCC, global_29);
    write_u32(stack + 0xD0, global_30);
    write_u32(stack + 0xD4, global_31);
    write_u32(stack + 0xD8, global_32);
    write_u32(stack + 0xDC, global_33);
    write_u32(stack + 0xE0, global_34);
    write_u32(stack + 0xE4, global_35);
    write_u32(stack + 0xE8, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x8065_BFD0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x807E_76D4u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_8DDCu32), platform::rel(0x807E_77B8u32));
    let local_e8 = read_u32(stack + 0xE0);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_dc = read_u32(stack + 0xD4);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_d0 = read_u32(stack + 0xC8);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    write_u32(platform::rel(0x8082_8DE8usize), local_e8);
    write_u32(platform::rel(0x8082_8DECusize), local_ec);
    write_u32(platform::rel(0x8082_8DF0usize), local_f0);
    write_u32(platform::rel(0x8082_8DF4usize), local_dc);
    write_u32(platform::rel(0x8082_8DF8usize), local_e0);
    write_u32(platform::rel(0x8082_8DFCusize), local_e4);
    write_u32(platform::rel(0x8082_8E00usize), local_d0);
    write_u32(platform::rel(0x8082_8E04usize), local_d4);
    write_u32(platform::rel(0x8082_8E08usize), local_d8);
    write_u32(platform::rel(0x8082_8DDCusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8E0Cusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8DDCu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8DD0u32), local_d4, local_d0, local_e4, local_e0, local_dc);
    let global_37 = read_u32(platform::rel(0x807E_76E0usize));
    let global_38 = read_u32(platform::rel(0x807E_76E4usize));
    let global_39 = read_u32(platform::rel(0x807E_76E8usize));
    let global_40 = read_u32(platform::rel(0x807E_76ECusize));
    let global_41 = read_u32(platform::rel(0x807E_76F0usize));
    let global_42 = read_u32(platform::rel(0x807E_76F4usize));
    let global_43 = read_u32(platform::rel(0x807E_76F8usize));
    let global_44 = read_u32(platform::rel(0x807E_76FCusize));
    let global_45 = read_u32(platform::rel(0x807E_7700usize));
    write_u32(stack + 0xA4, global_37);
    write_u32(stack + 0xA8, global_38);
    write_u32(stack + 0xAC, global_39);
    write_u32(stack + 0xB0, global_40);
    write_u32(stack + 0xB4, global_41);
    write_u32(stack + 0xB8, global_42);
    write_u32(stack + 0xBC, global_43);
    write_u32(stack + 0xC0, global_44);
    write_u32(stack + 0xC4, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x8065_BFE0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x807E_76F8u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x8082_8E1Cu32), platform::rel(0x807E_77D8u32));
    let local_c4 = read_u32(stack + 0xBC);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_b8 = read_u32(stack + 0xB0);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_ac = read_u32(stack + 0xA4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    write_u32(platform::rel(0x8082_8E28usize), local_c4);
    write_u32(platform::rel(0x8082_8E2Cusize), local_c8);
    write_u32(platform::rel(0x8082_8E30usize), local_cc);
    write_u32(platform::rel(0x8082_8E34usize), local_b8);
    write_u32(platform::rel(0x8082_8E38usize), local_bc);
    write_u32(platform::rel(0x8082_8E3Cusize), local_c0);
    write_u32(platform::rel(0x8082_8E40usize), local_ac);
    write_u32(platform::rel(0x8082_8E44usize), local_b0);
    write_u32(platform::rel(0x8082_8E48usize), local_b4);
    write_u32(platform::rel(0x8082_8E1Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8E4Cusize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8E1Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8E10u32), local_b0, local_ac, local_c0, local_bc, local_b8);
    let global_46 = read_u32(platform::rel(0x807E_7704usize));
    let global_47 = read_u32(platform::rel(0x807E_7708usize));
    let global_48 = read_u32(platform::rel(0x807E_770Cusize));
    let global_49 = read_u32(platform::rel(0x807E_7710usize));
    let global_50 = read_u32(platform::rel(0x807E_7714usize));
    let global_51 = read_u32(platform::rel(0x807E_7718usize));
    let global_52 = read_u32(platform::rel(0x807E_771Cusize));
    let global_53 = read_u32(platform::rel(0x807E_7720usize));
    let global_54 = read_u32(platform::rel(0x807E_7724usize));
    write_u32(stack + 0x80, global_46);
    write_u32(stack + 0x84, global_47);
    write_u32(stack + 0x88, global_48);
    write_u32(stack + 0x8C, global_49);
    write_u32(stack + 0x90, global_50);
    write_u32(stack + 0x94, global_51);
    write_u32(stack + 0x98, global_52);
    write_u32(stack + 0x9C, global_53);
    write_u32(stack + 0xA0, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x8065_BFF0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x807E_771Cu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x8082_8E5Cu32), platform::rel(0x807E_77FCu32));
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    write_u32(platform::rel(0x8082_8E68usize), local_a0);
    write_u32(platform::rel(0x8082_8E6Cusize), local_a4);
    write_u32(platform::rel(0x8082_8E70usize), local_a8);
    write_u32(platform::rel(0x8082_8E74usize), local_94);
    write_u32(platform::rel(0x8082_8E78usize), local_98);
    write_u32(platform::rel(0x8082_8E7Cusize), local_9c);
    write_u32(platform::rel(0x8082_8E80usize), local_88);
    write_u32(platform::rel(0x8082_8E84usize), local_8c);
    write_u32(platform::rel(0x8082_8E88usize), local_90);
    write_u32(platform::rel(0x8082_8E5Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8E8Cusize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_8E5Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8E50u32), local_8c, local_88, local_9c, local_98, local_94);
    let global_55 = read_u32(platform::rel(0x807E_7728usize));
    let global_56 = read_u32(platform::rel(0x807E_772Cusize));
    let global_57 = read_u32(platform::rel(0x807E_7730usize));
    let global_58 = read_u32(platform::rel(0x807E_7734usize));
    let global_59 = read_u32(platform::rel(0x807E_7738usize));
    let global_60 = read_u32(platform::rel(0x807E_773Cusize));
    let global_61 = read_u32(platform::rel(0x807E_7740usize));
    let global_62 = read_u32(platform::rel(0x807E_7744usize));
    let global_63 = read_u32(platform::rel(0x807E_7748usize));
    write_u32(stack + 0x5C, global_55);
    write_u32(stack + 0x60, global_56);
    write_u32(stack + 0x64, global_57);
    write_u32(stack + 0x68, global_58);
    write_u32(stack + 0x6C, global_59);
    write_u32(stack + 0x70, global_60);
    write_u32(stack + 0x74, global_61);
    write_u32(stack + 0x78, global_62);
    write_u32(stack + 0x7C, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x8065_C000usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_19 = method_call(platform::rel(0x807E_7740u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x8082_8E9Cu32), platform::rel(0x807E_7820u32));
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    write_u32(platform::rel(0x8082_8EA8usize), local_7c);
    write_u32(platform::rel(0x8082_8EACusize), local_80);
    write_u32(platform::rel(0x8082_8EB0usize), local_84);
    write_u32(platform::rel(0x8082_8EB4usize), local_70);
    write_u32(platform::rel(0x8082_8EB8usize), local_74);
    write_u32(platform::rel(0x8082_8EBCusize), local_78);
    write_u32(platform::rel(0x8082_8EC0usize), local_64);
    write_u32(platform::rel(0x8082_8EC4usize), local_68);
    write_u32(platform::rel(0x8082_8EC8usize), local_6c);
    write_u32(platform::rel(0x8082_8E9Cusize), platform::rel(0x807E_7840u32));
    write_u32(platform::rel(0x8082_8ECCusize), result_19);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_21 = method_call(platform::rel(0x8082_8E9Cu32), platform::rel(0x8066_26A0u32), platform::rel(0x8082_8E90u32), local_68, local_64, local_78, local_74, local_70);
    let global_64 = u32::from(read_u8(platform::rel(0x8082_8ED0usize)));
    let chosen: u32;
    if (global_64 as i8 as u32) == 0 {
        let global_65 = read_f32(platform::rel(0x807C_8AE8usize));
        let global_66 = read_f32(platform::rel(0x807C_8B48usize));
        let global_67 = read_f32(platform::rel(0x807C_8AF4usize));
        let global_68 = read_f32(platform::rel(0x807C_8B3Cusize));
        let global_69 = read_f32(platform::rel(0x807C_8B2Cusize));
        let global_70 = read_f32(platform::rel(0x807C_8B40usize));
        let global_71 = read_f32(platform::rel(0x807C_8B44usize));
        let global_72 = read_f32(platform::rel(0x807C_8B4Cusize));
        let global_73 = read_f32(platform::rel(0x807C_8B50usize));
        let global_74 = read_f32(platform::rel(0x807C_8B54usize));
        let global_75 = read_f32(platform::rel(0x807C_8B58usize));
        let global_76 = read_f32(platform::rel(0x807C_8B5Cusize));
        let global_77 = read_f32(platform::rel(0x807C_8B60usize));
        let global_78 = read_f32(platform::rel(0x807C_8B64usize));
        write_u8(stack + 0x10, 0x4F);
        write_u8(stack + 0x11, 0x4F);
        write_u8(stack + 0x12, 0x4F);
        write_u8(stack + 0x13, 0);
        let local_18 = read_u32(stack + 0x10);
        write_u8(stack + 0xC, 0x4F);
        write_u8(stack + 0xD, 0x4F);
        write_u8(stack + 0xE, 0x4F);
        write_u8(stack + 0xF, 0);
        let local_14 = read_u32(stack + 0xC);
        write_u8(stack + 8, 0x4F);
        write_u8(stack + 9, 0x4F);
        write_u8(stack + 0xA, 0x4F);
        write_u8(stack + 0xB, 0);
        let local_10 = read_u32(stack + 8);
        write_u8(stack + 4, 0x3F);
        write_u8(stack + 5, 0x3F);
        write_u8(stack + 6, 0x64);
        write_u8(stack + 7, 0);
        let local_c = read_u32(stack + 4);
        write_u8(stack, 0x64);
        write_u8(stack + 1, 0x64);
        write_u8(stack + 2, 0x64);
        write_u8(stack + 3, 0);
        let local_8 = read_u32(stack);
        write_f32(stack + 0x50, global_68);
        write_f32(stack + 0x54, global_69);
        write_f32(stack + 0x58, global_70);
        write_f32(platform::rel(0x807E_6EC4usize), global_68);
        write_f32(platform::rel(0x807E_6EC8usize), global_69);
        write_f32(platform::rel(0x807E_6ECCusize), global_70);
        write_f32(stack + 0x44, global_71);
        write_f32(stack + 0x48, global_65);
        write_f32(stack + 0x4C, global_66);
        write_f32(platform::rel(0x807E_6ED4usize), global_71);
        write_f32(platform::rel(0x807E_6ED8usize), global_65);
        write_f32(platform::rel(0x807E_6EDCusize), global_66);
        write_f32(stack + 0x38, global_72);
        write_f32(stack + 0x3C, global_73);
        write_f32(stack + 0x40, global_66);
        write_f32(platform::rel(0x807E_6EE0usize), global_72);
        write_f32(platform::rel(0x807E_6EE4usize), global_73);
        write_f32(platform::rel(0x807E_6EE8usize), global_66);
        write_u32(platform::rel(0x807E_6F00usize), local_18);
        write_u32(platform::rel(0x807E_6F08usize), local_14);
        write_u32(platform::rel(0x807E_6F10usize), local_10);
        write_u32(platform::rel(0x807E_6F18usize), local_c);
        write_u32(platform::rel(0x807E_6F20usize), local_8);
        write_u32(platform::rel(0x807E_6F28usize), 0xFFFF_FFFF);
        write_u32(platform::rel(0x807E_6F30usize), 0xFFFF_FFFF);
        write_u32(platform::rel(0x807E_6F38usize), 0xFFFF_FFFF);
        write_f32(stack + 0x18, global_74);
        write_f32(stack + 0x1C, global_75);
        write_f32(platform::rel(0x807E_7324usize), global_74);
        write_f32(platform::rel(0x807E_7328usize), global_75);
        write_f32(stack + 0x2C, global_76);
        write_f32(stack + 0x30, global_77);
        write_f32(stack + 0x34, global_65);
        write_f32(platform::rel(0x807E_732Cusize), global_76);
        write_f32(platform::rel(0x807E_7330usize), global_77);
        write_f32(platform::rel(0x807E_7334usize), global_65);
        write_f32(stack + 0x20, global_78);
        write_f32(stack + 0x24, global_67);
        write_f32(stack + 0x28, global_67);
        write_f32(platform::rel(0x807E_7338usize), global_78);
        write_f32(platform::rel(0x807E_733Cusize), global_67);
        write_f32(platform::rel(0x807E_7340usize), global_67);
        write_u8(platform::rel(0x8082_8ED0usize), 1);
        chosen = 0xFFFF_FFFF;
    } else {
        chosen = result_21;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80662640` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80662640(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80662710` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806627f0_80662710(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8066_27F0usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80662960` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80662960(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806631B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806631b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806631C0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80663210_806631c0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8066_3210usize), arg3);
    let chosen: u32;
    if result != 0 {
        call4(0x8010_2260, 3, 0, 0, 4);
        chosen = 0;
    } else {
        chosen = 1;
    }
    chosen
}

/// Calls `0x8019BD20`.
///
/// # Original (untabled)
/// - Address: `0x806632C0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bd20_806632c0() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BD20, global, 1);
    result
}

/// Calls `0x80162D50`.
///
/// # Original (untabled)
/// - Address: `0x80663310` (`d_basesNP`), 28 bytes.
pub unsafe fn call_80162d50_80663310(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    let field_7f8373f4 = u32::from(read_u16(((field_3e0 << 1).wrapping_add(platform::rel(0x807C_8C0Cu32))) as usize));
    let result = call2(0x8016_2D50, field_7f8373f4, 0);
    result
}

/// Calls `0x8001CCB0`.
///
/// # Original (untabled)
/// - Address: `0x80663330` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_8001ccb0_80663330(arg3: u32) -> u32 {
    call1(0x8001_CCB0, arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80663360` (`d_basesNP`), 800 bytes.
pub unsafe fn step_through_8001cd10_80663360(arg3: u32) -> u32 {
    call1(0x8001_CD10, arg3);
    let global = read_u32(0x8042_9C94);
    call2(0x8005_CA50, global, 1);
    let pointer = read_u32(0x8042_9D48) as usize;
    write_u8(pointer + 0xBCA, 0);
    1
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x80663680` (`d_basesNP`), 800 bytes.
pub unsafe fn get_7a8_80663680(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80663EA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80663ea0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80663EB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80663eb0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80663EC0` (`d_basesNP`), 40 bytes.
pub unsafe fn step_through_8001cf70_80663ec0(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    if field_3e0 == 3 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_8FF8u32));
        return result;
    }
    let result_2 = call1(0x8001_CF70, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80664010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80664010() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80664020` (`d_basesNP`), 48 bytes.
pub unsafe fn step_through_80663690_80664020(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    if field_3e0 != 0 {
        if field_3e0 == 1 {
            let result = call1(platform::rel(0x8066_3690usize), this as u32);
            return result;
        }
        if field_3e0 == 2 {
            let result_2 = call1(platform::rel(0x8066_39A0usize), this as u32);
            return result_2;
        }
        return this as u32;
    }
    let result_3 = call1(platform::rel(0x8066_33B0usize), this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80664080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80664080() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80664090` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80664090(this: usize) -> u32 {
    let field_3d4 = read_u32(this + 0x3D4);
    if field_3d4 == 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_8FB4u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80664190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80664190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80664600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80664600() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80664B20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80664b20() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80664B30` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_800e7c70_80664b30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800E_7C70, arg3.wrapping_add(0x43C), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80665040` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80665040() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807E_78B8u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80665160` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80665240_80665160(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8066_5240usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806653B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806653b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80665530` (`d_basesNP`), 232 bytes.
pub unsafe fn step_through_80665620_80665530(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8066_5620usize), this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let global = read_f32(platform::rel(0x807C_8C50usize));
    let chosen: f32;
    if field_b4 < global {
        let global_2 = read_f32(platform::rel(0x807E_7D60usize));
        chosen = global_2;
    } else {
        let chosen_2: f32;
        if field_b4 > global {
            let global_3 = read_f32(platform::rel(0x807E_7D64usize));
            chosen_2 = global_3;
        } else {
            let global_4 = read_f32(platform::rel(0x807C_8C54usize));
            chosen_2 = global_4;
        }
        chosen = chosen_2;
    }
    write_f32(this + 0xDC, chosen);
    write_f32(this + 0xE0, chosen);
    write_f32(this + 0xE4, chosen);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    let global_5 = read_f32(platform::rel(0x807E_7D3Cusize));
    write_f32(this + 0xD0, global_5);
    let global_6 = read_f32(platform::rel(0x807E_7D40usize));
    write_f32(this + 0xD4, global_6);
    let global_7 = read_f32(platform::rel(0x807E_7D44usize));
    write_f32(this + 0xD8, global_7);
    let global_8 = read_f32(platform::rel(0x807E_7D4Cusize));
    let global_9 = read_f32(platform::rel(0x807E_7D48usize));
    write_f32(this + 0x318, global_9);
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x31C, global_8);
    let object_394 = read_u32(this + 0x394) as usize;
    write_f32(stack, global_9);
    let method = read_u32(object_394 + 0x18) as usize;
    write_f32(stack + 4, global_8);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_9034u32), platform::rel(0x807E_7D38u32), global_6, global_5, global_9);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806656F0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80665750_806656f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8066_5750usize), this as u32);
    let field_400 = read_u32(this + 0x400);
    write_u32(this + 0x400, field_400.wrapping_add(1));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80665820` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80665820(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80665850` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80665850(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80665860` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80665860() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80665870` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80665870() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80665880` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80665880() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80665890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80665890() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806658A0` (`d_basesNP`), 460 bytes.
pub unsafe fn step_through_800b2ed0_806658a0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u16(platform::rel(0x807E_7D8Cusize)) as i16 as u32;
    let global_2 = read_u16(platform::rel(0x807E_7D8Eusize)) as i16 as u32;
    let global_3 = read_u16(platform::rel(0x807E_7D90usize)) as i16 as u32;
    write_u32(stack + 0x18, 0x4330_0000);
    write_u32(stack + 0x20, 0x4330_0000);
    write_u16(stack, global as u16);
    write_u16(stack + 2, global_2 as u16);
    write_u16(stack + 4, global_3 as u16);
    let result = call5(0x800B_2ED0, 3, global_2, global, platform::rel(0x807E_7D38u32), 0x4330_0000);
    let chosen: u32;
    if result != 0 {
        let method_call = platform::guest_fn!(0x800B_2F50, fn(u32) -> f32);
        let result_2 = method_call(result);
        let local_8 = read_u16(stack) as i16 as u32;
        let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8C60usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8C60usize) + 4)));
        write_u32(stack + 0x1C, local_8 ^ 0x8000_0000);
        let local_20 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        write_u32(stack + 0x2C, fctiwz((f64::from(result_2) * f64::from(fsubs(local_20, global_4))) as f32));
        let local_34 = read_u32(stack + 0x2C);
        write_u16(this + 0x106, local_34 as u16);
        chosen = platform::rel(0x807D_0000u32);
    } else {
        chosen = result;
    }
    let chosen_2: u32;
    if result != 1 {
        let method_call = platform::guest_fn!(0x800B_2F50, fn(u32) -> f32);
        let result_3 = method_call(chosen);
        let local_a = read_u16(stack + 2) as i16 as u32;
        let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8C60usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8C60usize) + 4)));
        write_u32(stack + 0x24, local_a ^ 0x8000_0000);
        let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
        write_u32(stack + 0x2C, fctiwz((f64::from(result_3) * f64::from(fsubs(local_28, global_5))) as f32));
        let local_34_2 = read_u32(stack + 0x2C);
        write_u16(this + 0x108, local_34_2 as u16);
        chosen_2 = platform::rel(0x807D_0000u32);
    } else {
        chosen_2 = chosen;
    }
    if result != 2 {
        let method_call = platform::guest_fn!(0x800B_2F50, fn(u32) -> f32);
        let result_4 = method_call(chosen_2);
        let local_c = read_u16(stack + 4) as i16 as u32;
        let global_6 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8C60usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8C60usize) + 4)));
        write_u32(stack + 0x1C, local_c ^ 0x8000_0000);
        let local_20_2 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
        write_u32(stack + 0x2C, fctiwz((f64::from(result_4) * f64::from(fsubs(local_20_2, global_6))) as f32));
        let local_34_3 = read_u32(stack + 0x2C);
        write_u16(this + 0x10A, local_34_3 as u16);
    }
    let field_4 = read_u32(this + 4);
    let global_7 = read_f32(platform::rel(0x807C_8C58usize));
    write_u32(stack + 0x24, (((field_4 >> 8) & 0xFF) as i8 as u32) ^ 0x8000_0000);
    let global_8 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_8C60usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_8C60usize) + 4)));
    write_u32(stack + 0x1C, (((field_4 >> 16) & 0xFF) as i8 as u32) ^ 0x8000_0000);
    let local_28_2 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
    let local_20_3 = f64::from_bits((u64::from(read_u32(stack + 0x18)) << 32) | u64::from(read_u32(stack + 0x18 + 4)));
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xE8, fsubs(local_20_3, global_8));
    write_f32(this + 0xEC, fsubs(local_28_2, global_8));
    write_f32(this + 0xF0, global_7);
    let global_9 = read_f32(platform::rel(0x807E_7D9Cusize));
    let global_10 = read_f32(platform::rel(0x807E_7D98usize));
    let global_11 = read_f32(platform::rel(0x807E_7D94usize));
    write_f32(stack + 8, global_11);
    write_f32(stack + 0xC, global_10);
    write_f32(stack + 0x10, global_9);
    let chosen_3: f32;
    if fsubs(local_20_3, global_8) >= global_7 {
        chosen_3 = global_11;
    } else {
        chosen_3 = -global_11;
    }
    write_f32(this + 0xF4, chosen_3);
    write_f32(this + 0xF8, global_10);
    write_f32(this + 0xFC, global_9);
    let global_12 = read_f32(platform::rel(0x807E_7DA0usize));
    write_f32(this + 0x114, global_12);
    platform::rel(0x807E_7D38u32)
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80665A70` (`d_basesNP`), 288 bytes.
pub unsafe fn step_through_8006cd90_80665a70(this: usize) {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_106 = read_u16(this + 0x106) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_108 = read_u16(this + 0x108) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_10a = read_u16(this + 0x10A) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(field_106) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(field_108) as u16);
    write_u16(this + 0x104, field_104.wrapping_add(field_10a) as u16);
    call5(0x8006_CD90, this as u32, field_104, field_102.wrapping_add(field_108), field_102, field_100.wrapping_add(field_106));
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807E_7DA4usize));
    if field_4 & 0xF == 1 {
        let field_ec = read_f32(this + 0xEC);
        if field_ec >= global {
            let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, f32) -> u32);
            method_call(stack as u32, this as u32, global);
            let object_404 = read_u32(this + 0x404) as usize;
            let method = read_u32(object_404 + 0xA0) as usize;
            call6(method, (this + 0x404) as u32, platform::rel(0x807E_7D24u32), 0, stack as u32, 0, 0);
        }
    }
    let field_31c = read_f32(this + 0x31C);
    let pointer = read_u32(0x8042_9E00) as usize;
    let global_2 = read_f32(platform::rel(0x807C_8C68usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    if (fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(field_31c)) as f32))) < fsubs(f64::from(field_3c), f64::from(field_44)) {
        let field_ec_2 = read_f32(this + 0xEC);
        let global_3 = read_f32(platform::rel(0x807C_8C58usize));
        if field_ec_2 < global_3 {
            let method_call = platform::guest_fn!(0x8016_2510, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call(this as u32, pointer as u32, field_ec_2, (f64::from(global_2) * f64::from(field_31c)) as f32, field_3c, field_44);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80665B90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80665b90() {
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80665D30` (`d_basesNP`), 484 bytes.
pub unsafe fn step_through_8006cde0_80665d30(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_106 = read_u16(this + 0x106) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_108 = read_u16(this + 0x108) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let field_10a = read_u16(this + 0x10A) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(field_106) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(field_108) as u16);
    write_u16(this + 0x104, field_104.wrapping_add(field_10a) as u16);
    call5(0x8006_CDE0, this as u32, field_104, field_102.wrapping_add(field_108), field_102, field_100.wrapping_add(field_106));
    call1(0x8006_CD40, this as u32);
    let field_400 = read_u32(this + 0x400);
    let global = read_u32(platform::rel(0x807E_7D88usize));
    if (field_400 as i32) >= (global as i32) {
        let result_3 = call2(0x8016_2D50, 0x17, 0);
        let field_4 = read_u32(this + 4);
        let global_2 = read_f32(platform::rel(0x807C_8C68usize));
        let global_3 = read_f32(platform::rel(0x807C_8C6Cusize));
        let field_dc = read_f32(this + 0xDC);
        let field_ac = read_f32(this + 0xAC);
        let field_b0 = read_f32(this + 0xB0);
        let field_7f81828c = read_f32((((field_4 & 0xF).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807E_7D74u32))) as usize);
        let field_7f818290 = read_f32((((field_4 & 0xF).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807E_7D70u32))) as usize);
        let field_7f818288 = read_f32((((field_4 & 0xF).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807E_7D78u32))) as usize);
        write_f32(stack + 0x34, field_7f818290);
        write_f32(stack + 0x38, field_7f81828c);
        write_f32(stack + 0x3C, field_7f818288);
        let method_call = platform::guest_fn!(platform::rel(0x8065_C9A0usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(result_3, 0, 0, ((field_4 & 0xF).wrapping_mul(0xC)).wrapping_add(platform::rel(0x807E_7D38u32)), field_ac, field_b0, (f64::from((f64::from(global_3) * f64::from((f64::from(global_2) * f64::from(fadds(f64::from(field_7f818290), f64::from(field_7f81828c)))) as f32)) as f32) * f64::from(field_dc)) as f32, (f64::from(global_2) * f64::from(fadds(f64::from(field_7f818290), f64::from(field_7f81828c)))) as f32, fadds(f64::from(field_7f818290), f64::from(field_7f81828c)), field_7f818288, field_7f81828c, field_7f818290);
        write_u32(this + 0x400, 0);
    }
    let global_4 = read_f32(platform::rel(0x807C_8C58usize));
    write_f32(stack, global_4);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let result_5 = method_call(field_38f, stack as u32, field_ac_2, field_b0_2);
    if result_5 == 3 {
        let field_ac_3 = read_f32(this + 0xAC);
        let local_8 = read_f32(stack);
        let global_5 = read_f32(platform::rel(0x807C_8C70usize));
        write_f32(stack + 0x28, field_ac_3);
        let global_6 = read_f32(platform::rel(0x807C_8C54usize));
        write_f32(stack + 0x2C, local_8);
        let global_7 = read_u32(0x8042_9EE8);
        write_f32(stack + 0x30, global_5);
        let field_38f_2 = u32::from(read_u8(this + 0x38F));
        write_f32(stack + 0x1C, global_6);
        write_f32(stack + 0x20, global_6);
        write_f32(stack + 0x24, global_6);
        let method_call = platform::guest_fn!(0x8009_29F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call(global_7, (stack + 0x28) as u32, (field_38f_2 << 16) | 4, 0xFFFF_FFFF, (stack + 0x1C) as u32, global_5, local_8);
        call2(0x8006_CED0, (stack + 0x10) as u32, this as u32);
        let global_8 = read_u32(0x8042_9D60);
        call2(0x8006_A4B0, (stack + 8) as u32, (stack + 0x10) as u32);
        call4(0x8019_8C30, global_8, 0x5D9, (stack + 8) as u32, 0);
        call1(0x8016_2510, this as u32);
    }
    let field_31c = read_f32(this + 0x31C);
    let pointer = read_u32(0x8042_9E00) as usize;
    let global_9 = read_f32(platform::rel(0x807C_8C68usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0_3 = read_f32(this + 0xB0);
    let chosen: u32;
    if (fadds(f64::from(field_b0_3), f64::from((f64::from(global_9) * f64::from(field_31c)) as f32))) < fsubs(f64::from(field_3c), f64::from(field_44)) {
        let method_call = platform::guest_fn!(0x8016_2510, fn(u32, f32, f32, f32, f32) -> u32);
        let result_11 = method_call(this as u32, fadds(f64::from(field_b0_3), f64::from((f64::from(global_9) * f64::from(field_31c)) as f32)), (f64::from(global_9) * f64::from(field_31c)) as f32, field_3c, field_44);
        chosen = result_11;
    } else {
        chosen = pointer as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80665F20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80665f20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80666190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80666190() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806661A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806661a0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806661B0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8016d4b0_806661b0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x404) as u32) != 0 {
            if ((this + 0x404) as u32) != 0 {
                write_u32(this + 0x404, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x404) as u32, 0x8032_9958);
                if ((this + 0x404) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x404) as u32, 0);
                }
            }
        }
        call2(0x8016_A340, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806666C0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806666c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80666780` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80666860_80666780(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8066_6860usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806669D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806669d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80666AF0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_80666bc0_80666af0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8066_6BC0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_8C98usize));
    let global_2 = read_f32(platform::rel(0x807C_8C9Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xB4, global_2);
    let global_3 = read_f32(platform::rel(0x807E_80CCusize));
    write_f32(this + 0xD0, global_3);
    let global_4 = read_f32(platform::rel(0x807E_80D0usize));
    write_f32(this + 0xD4, global_4);
    let global_5 = read_f32(platform::rel(0x807E_80D4usize));
    write_f32(this + 0xD8, global_5);
    let global_6 = read_f32(platform::rel(0x807E_80F0usize));
    let global_7 = read_f32(platform::rel(0x807E_80ECusize));
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x31C, global_6);
    write_u8(this + 0x390, 1);
    let object_394 = read_u32(this + 0x394) as usize;
    write_f32(stack, global_7);
    let method = read_u32(object_394 + 0x18) as usize;
    write_f32(stack + 4, global_6);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_913Cu32), platform::rel(0x807E_80C8u32), 0, global_2, global_7);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80666CA0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_80666ca0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x430) as u32);
    call1(platform::rel(0x8066_6D00usize), this as u32);
    let field_518 = read_u32(this + 0x518);
    write_u32(this + 0x518, field_518.wrapping_add(1));
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80666E10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80666e10(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80666E70` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8007fa40_80666e70(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8C9Cusize));
    let global_2 = read_f32(platform::rel(0x807E_80E8usize));
    let global_3 = read_f32(platform::rel(0x807E_80E4usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(stack, global_3);
    write_f32(stack + 4, global_2);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x430) as u32, this as u32, 0, 0, 0, 3, field_38f, 0, global, global, global_3, -global_2);
    let result_2 = call1(0x8007_F900, (this + 0x430) as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80666EF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80666ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80666F00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80666f00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80666F10` (`d_basesNP`), 396 bytes.
pub unsafe fn step_through_800b2ed0_80666f10(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u16(platform::rel(0x807E_80F8usize)) as i16 as u32;
    let global_2 = read_u16(platform::rel(0x807E_80FAusize)) as i16 as u32;
    let result = call2(0x800B_2ED0, global_2, platform::rel(0x807E_80C8u32));
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    if field_4 & 0xF == 1 {
        chosen = 0xFFFF_FFFF;
    } else {
        let chosen_2: u32;
        if field_4 & 0xF == 2 {
            chosen_2 = 1;
        } else {
            let result_2 = call1(0x800B_2ED0, 2);
            let chosen_3: u32;
            if result_2 != 0 {
                chosen_3 = 1;
            } else {
                chosen_3 = 0xFFFF_FFFF;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    write_u16(this + 0x514, 0);
    let global_3 = read_f32(platform::rel(0x807C_8C9Cusize));
    write_u16(this + 0x516, ((global.wrapping_add(result as i16 as u32)).wrapping_mul(chosen as i16 as u32)) as u16);
    let field_4_2 = read_u32(this + 4);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    let global_4 = read_f32(platform::rel(0x807E_80FCusize));
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xFC, global_3);
    let global_5 = read_f32(platform::rel(0x807E_8100usize));
    write_f32(this + 0x114, global_5);
    let chosen_4: u32;
    if field_4_2 & 0xF == 0 {
        chosen_4 = platform::rel(0x807E_8068u32);
    } else {
        let chosen_5: u32;
        if field_4_2 & 0xF == 1 {
            chosen_5 = platform::rel(0x807E_807Cu32);
        } else {
            let chosen_6: u32;
            if field_4_2 & 0xF == 2 {
                chosen_6 = platform::rel(0x807E_8090u32);
            } else {
                chosen_6 = platform::rel(0x807E_80A4u32);
            }
            chosen_5 = chosen_6;
        }
        chosen_4 = chosen_5;
    }
    let method_call = platform::guest_fn!(0x800E_78E0, fn(u32, u32, u32, u32, f32) -> u32);
    method_call((stack + 0xC) as u32, (this + 0x3F0) as u32, chosen_4, 0x8037_7DC8, global_4);
    let local_18 = read_f32(stack + 0x10);
    let global_6 = read_f32(platform::rel(0x807C_8CA0usize));
    let local_14 = read_f32(stack + 0xC);
    write_f32(stack, local_14);
    write_f32(stack + 4, local_18);
    write_f32(stack + 8, global_6);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807E_80A8u32), 0, stack as u32, 0, 0, local_14, local_18);
    let result_5 = call5(0x8016_C890, platform::rel(0x807E_80B8u32), 0, stack as u32, 0, 0);
    write_u32(this + 0x518, 0);
    write_u32(this + 0x51C, 0);
    result_5
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806670A0` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_806670a0(this: usize) -> u32 {
    let field_51c = read_u32(this + 0x51C);
    let chosen: u32;
    if field_51c == 0 {
        let field_518 = read_u32(this + 0x518);
        let global = read_u32(platform::rel(0x807E_80F4usize));
        if (field_518 as i32) < (global as i32) {
            return this as u32;
        }
        write_u32(this + 0x518, 0);
        write_u32(this + 0x51C, 1);
        chosen = this as u32;
    } else {
        let chosen_2: u32;
        if field_51c == 1 {
            let field_514 = read_u16(this + 0x514) as i16 as u32;
            let field_516 = read_u16(this + 0x516) as i16 as u32;
            write_u16(this + 0x514, field_514.wrapping_add(field_516) as u16);
            write_u16(this + 0x104, field_514.wrapping_add(field_516) as u16);
            call2(0x8006_CDE0, this as u32, field_514);
            call1(0x8006_CD40, this as u32);
            let result_3 = call2(0x8006_4F50, this as u32, 0);
            chosen_2 = result_3;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667140` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667140() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667150` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80667150(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x430), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80667440` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80667440(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667500` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806675e0_80667500(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8066_75E0usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80667750` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80667750(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80667830` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_80667830() -> u32 {
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667840` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80667840(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806678A0` (`d_basesNP`), 88 bytes.
pub unsafe fn create_806678a0() -> u32 {
    let result = call1(0x8016_28C0, 0x3E8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_83E8u32));
        write_u32(result.wrapping_add(0x3DC) as usize, 0);
        write_u32(result.wrapping_add(0x3E0) as usize, 0);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667900` (`d_basesNP`), 348 bytes.
pub unsafe fn step_through_8008e770_80667900(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8D10usize));
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(platform::rel(0x807C_8D14usize));
    let global_3 = read_f32(platform::rel(0x807C_8D18usize));
    let global_4 = read_f32(platform::rel(0x807C_8D0Cusize));
    write_u8(this + 0x348, ((field_4 >> 4) & 1) as u8);
    write_f32(this + 0x114, global_4);
    write_f32(this + 0xF8, global);
    write_f32(this + 0x118, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    write_u8(this + 0x38F, (field_4 & 3) as u8);
    write_u8(this + 0x1E8, (field_4 & 3) as u8);
    write_u8(this + 0x2D8, (field_4 & 3) as u8);
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_5 = read_u32(0x8042_9E98);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let field_2c = read_u32(global_5.wrapping_add(field_120e.wrapping_mul(0x3B0)).wrapping_add(0x2C) as usize);
    let chosen: u32;
    if field_2c != 0 {
        chosen = global_5.wrapping_add(field_120e.wrapping_mul(0x3B0));
    } else {
        chosen = 0;
    }
    let method_call = platform::guest_fn!(0x8008_E770, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(chosen, (this + 0xAC) as u32, 0x8043_0000, (field_4 >> 4) & 1, global_2, global, global_4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u8(this + 0x349, result as u8);
    write_f32(this + 0x3D0, field_ac);
    write_f32(this + 0x3D4, field_b0);
    write_f32(this + 0x3D8, field_b4);
    write_u8(this + 0x36D, 5);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x807C_8CDCu32), field_b0, field_ac);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u8(this + 0x1E8, field_38f as u8);
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_8CB8u32), platform::rel(0x807C_8CC4u32), platform::rel(0x807C_8CD0u32));
    let global_6 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_6, 0x1EB, stack as u32, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_91C8u32));
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667A60` (`d_basesNP`), 180 bytes.
pub unsafe fn step_through_80162510_80667a60(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    if field_3e0 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x98) as usize;
        call1(method, this as u32);
        call1(0x8016_2510, this as u32);
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_4 = call1(method_3, (this + 0x394) as u32);
        let vtable = read_u32(result_4 as usize) as usize;
        let method_4 = read_u32(vtable + 0x14) as usize;
        let result_5 = call2(method_4, result_4, platform::rel(0x8082_9248u32));
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
            call1(platform::rel(0x8066_7CF0usize), this as u32);
        }
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80667B20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80667b20() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667B30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667b30() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80667B40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80667b40() -> u32 {
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80667B50` (`d_basesNP`), 408 bytes.
pub unsafe fn step_through_80162d00_80667b50(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let field_3dc = read_u32(object_4 + 0x3DC);
    let result = call1(0x8016_2D00, field_3dc);
    let chosen: u32;
    if result != object_4_2 as u32 {
        let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
        let chosen_2: u32;
        if field_38c == 1 {
            let object_60 = read_u32(object_4_2 + 0x60) as usize;
            let method = read_u32(object_60 + 0x3F4) as usize;
            call3(method, object_4_2 as u32, object_4 as u32, 0xF);
            write_u32(object_4 + 0x3E0, 1);
            let object_60_2 = read_u32(object_4_2 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x3D4) as usize;
            let result_3 = call1(method_2, object_4_2 as u32);
            let chosen_3: u32;
            if result_3 != 0 {
                let global = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, (stack + 8) as u32, (object_4 + 0xAC) as u32);
                call4(0x8019_7F00, global, 0x271, (stack + 8) as u32, 0);
                let result_6 = call1(platform::rel(0x8066_7DE0usize), object_4 as u32);
                chosen_3 = result_6;
            } else {
                chosen_3 = result_3;
            }
            let field_a1 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1 | 2) as u8);
            chosen_2 = chosen_3;
        } else {
            let chosen_4: u32;
            if field_38c == 2 {
                let field_2d = u32::from(read_u8(arg4 + 0x2D));
                if field_2d == 0xF {
                    return result;
                }
                let object_60_3 = read_u32(object_4_2 + 0x60) as usize;
                let method_3 = read_u32(object_60_3 + 0x3F4) as usize;
                call3(method_3, object_4_2 as u32, object_4 as u32, 0xF);
                write_u32(object_4 + 0x3E0, 1);
                let object_60_4 = read_u32(object_4_2 + 0x60) as usize;
                let method_4 = read_u32(object_60_4 + 0x3D4) as usize;
                let result_8 = call1(method_4, object_4_2 as u32);
                let chosen_5: u32;
                if result_8 != 0 {
                    let global_2 = read_u32(0x8042_9D5C);
                    call2(0x8006_A4B0, stack as u32, (object_4 + 0xAC) as u32);
                    call4(0x8019_7F00, global_2, 0x271, stack as u32, 0);
                    let result_11 = call1(platform::rel(0x8066_7DE0usize), object_4 as u32);
                    chosen_5 = result_11;
                } else {
                    chosen_5 = result_8;
                }
                let field_a1_2 = u32::from(read_u8(this + 0xA1));
                write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
                chosen_4 = chosen_5;
            } else {
                if field_38c == 3 {
                    write_u32(object_4 + 0x3E0, 1);
                    let field_a1_3 = u32::from(read_u8(this + 0xA1));
                    write_u8(this + 0xA1, (field_a1_3 | 2) as u8);
                }
                chosen_4 = result;
            }
            chosen_2 = chosen_4;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667e90() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80667EA0` (`d_basesNP`), 40 bytes.
pub unsafe fn call_slot_18_80667ea0(this: usize) -> u32 {
    let field_36c = u32::from(read_u8(this + 0x36C));
    if field_36c != 2 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_9248u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667ED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667ed0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667EE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667ee0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667EF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667ef0() {
}

/// Stores 5 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80667F00` (`d_basesNP`), 68 bytes.
pub unsafe fn copy_into_e8_80667f00(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x807C_8D30usize));
    let field_7f8372e0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_8D20u32))) as usize);
    let global_2 = read_f32(platform::rel(0x807C_8D14usize));
    let field_7f8372d8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_8D28u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_8D34usize));
    write_f32(this + 0xE8, field_7f8372e0);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xF4, field_7f8372d8);
    write_f32(this + 0x11C, global_3);
    field_7f8372d8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80667F50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80667f50() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80668020` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80668020(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80668080` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80668080() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_84C8usize));
    let global_2 = read_u32(platform::rel(0x807E_84CCusize));
    let global_3 = read_u32(platform::rel(0x807E_84D0usize));
    let global_4 = read_u32(platform::rel(0x807E_84D4usize));
    let global_5 = read_u32(platform::rel(0x807E_84D8usize));
    let global_6 = read_u32(platform::rel(0x807E_84DCusize));
    let global_7 = read_u32(platform::rel(0x807E_84E0usize));
    let global_8 = read_u32(platform::rel(0x807E_84E4usize));
    let global_9 = read_u32(platform::rel(0x807E_84E8usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_91C8u32), platform::rel(0x807E_8534u32), platform::rel(0x807E_84E0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_91C8usize), platform::rel(0x807E_8598u32));
    write_u32(platform::rel(0x8082_91D4usize), local_68);
    write_u32(platform::rel(0x8082_91D8usize), local_6c);
    write_u32(platform::rel(0x8082_91DCusize), local_70);
    write_u32(platform::rel(0x8082_91E0usize), local_5c);
    write_u32(platform::rel(0x8082_91E4usize), local_60);
    write_u32(platform::rel(0x8082_91E8usize), local_64);
    write_u32(platform::rel(0x8082_91ECusize), local_50);
    write_u32(platform::rel(0x8082_91F0usize), local_54);
    write_u32(platform::rel(0x8082_91F4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_91C8u32), platform::rel(0x8066_8300u32), platform::rel(0x8082_91B8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_84ECusize));
    let global_11 = read_u32(platform::rel(0x807E_84F0usize));
    let global_12 = read_u32(platform::rel(0x807E_84F4usize));
    let global_13 = read_u32(platform::rel(0x807E_84F8usize));
    let global_14 = read_u32(platform::rel(0x807E_84FCusize));
    let global_15 = read_u32(platform::rel(0x807E_8500usize));
    let global_16 = read_u32(platform::rel(0x807E_8504usize));
    let global_17 = read_u32(platform::rel(0x807E_8508usize));
    let global_18 = read_u32(platform::rel(0x807E_850Cusize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9208u32), platform::rel(0x807E_8554u32), platform::rel(0x807E_8504u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_9208usize), platform::rel(0x807E_8598u32));
    write_u32(platform::rel(0x8082_9214usize), local_44);
    write_u32(platform::rel(0x8082_9218usize), local_48);
    write_u32(platform::rel(0x8082_921Cusize), local_4c);
    write_u32(platform::rel(0x8082_9220usize), local_38);
    write_u32(platform::rel(0x8082_9224usize), local_3c);
    write_u32(platform::rel(0x8082_9228usize), local_40);
    write_u32(platform::rel(0x8082_922Cusize), local_2c);
    write_u32(platform::rel(0x8082_9230usize), local_30);
    write_u32(platform::rel(0x8082_9234usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9208u32), platform::rel(0x8066_8300u32), platform::rel(0x8082_91F8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_8510usize));
    let global_20 = read_u32(platform::rel(0x807E_8514usize));
    let global_21 = read_u32(platform::rel(0x807E_8518usize));
    let global_22 = read_u32(platform::rel(0x807E_851Cusize));
    let global_23 = read_u32(platform::rel(0x807E_8520usize));
    let global_24 = read_u32(platform::rel(0x807E_8524usize));
    let global_25 = read_u32(platform::rel(0x807E_8528usize));
    let global_26 = read_u32(platform::rel(0x807E_852Cusize));
    let global_27 = read_u32(platform::rel(0x807E_8530usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9248u32), platform::rel(0x807E_8578u32), platform::rel(0x807E_8528u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_9248usize), platform::rel(0x807E_8598u32));
    write_u32(platform::rel(0x8082_9254usize), local_20);
    write_u32(platform::rel(0x8082_9258usize), local_24);
    write_u32(platform::rel(0x8082_925Cusize), local_28);
    write_u32(platform::rel(0x8082_9260usize), local_14);
    write_u32(platform::rel(0x8082_9264usize), local_18);
    write_u32(platform::rel(0x8082_9268usize), local_1c);
    write_u32(platform::rel(0x8082_926Cusize), global_19);
    write_u32(platform::rel(0x8082_9270usize), local_c);
    write_u32(platform::rel(0x8082_9274usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_9248u32), platform::rel(0x8066_8300u32), platform::rel(0x8082_9238u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80668360` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80668360(this: usize, arg4: u32) -> u32 {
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

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806683F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806683f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores to `+0x3D0`.
///
/// # Original (untabled)
/// - Address: `0x806684D0` (`d_basesNP`), 20 bytes.
pub unsafe fn set_3d0_806684d0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D0, field_4 & 0xF);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806684F0` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80064f50_806684f0(this: usize) -> u32 {
    call2(0x8006_4F50, this as u32, 0);
    let global = read_u32(0x8042_A200);
    if global & 0x7F == 0 {
        let field_3d0 = read_u32(this + 0x3D0);
        let global_2 = read_u32(0x8042_9DD0);
        let field_ac = read_f32(this + 0xAC);
        let field_b0 = read_f32(this + 0xB0);
        let method_call = platform::guest_fn!(0x8007_8470, fn(u32, u32, u32, f32, f32) -> u32);
        method_call(global_2, field_3d0.wrapping_add(1) & 0xFF, 1, field_ac, field_b0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80668560` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80668560() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80668570` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80668570() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80668580` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80668580(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806685E0` (`d_basesNP`), 132 bytes.
pub unsafe fn create_806685e0() -> u32 {
    let result = call1(0x8016_28C0, 0x970);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_8760u32));
        call2(0x8006_9020, result.wrapping_add(0x3EC), platform::rel(0x807E_8760u32));
        write_u32(result.wrapping_add(0x408) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x40C));
        call5(0x802D_C9A0, result.wrapping_add(0x418), 0x8007_F7A0, 0x8007_F810, 0xE4, 6);
    }
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806688E0` (`d_basesNP`), 916 bytes.
pub unsafe fn step_through_80600160_806688e0() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8D88usize));
    let global_2 = read_f32(platform::rel(0x807C_8D84usize));
    let global_3 = read_f32(platform::rel(0x807C_8D8Cusize));
    let global_4 = read_f32(platform::rel(0x807C_8D90usize));
    write_f32(stack + 0x128, global_2);
    write_f32(stack + 0x12C, global);
    write_f32(platform::rel(0x8082_9288usize), global_2);
    write_f32(platform::rel(0x8082_928Cusize), global);
    write_f32(stack + 0x120, global);
    write_f32(stack + 0x124, global_3);
    write_f32(platform::rel(0x8082_9290usize), global);
    write_f32(platform::rel(0x8082_9294usize), global_3);
    write_f32(stack + 0x118, global_3);
    write_f32(stack + 0x11C, global);
    write_f32(platform::rel(0x8082_9298usize), global_3);
    write_f32(platform::rel(0x8082_929Cusize), global);
    write_f32(stack + 0x110, global);
    write_f32(stack + 0x114, global_2);
    write_f32(platform::rel(0x8082_92A0usize), global);
    write_f32(platform::rel(0x8082_92A4usize), global_2);
    write_f32(stack + 0x108, global_2);
    write_f32(stack + 0x10C, global_4);
    write_f32(platform::rel(0x8082_92A8usize), global_2);
    write_f32(platform::rel(0x8082_92ACusize), global_4);
    write_f32(stack + 0x100, global);
    write_f32(stack + 0x104, global_2);
    write_f32(platform::rel(0x8082_92B0usize), global);
    write_f32(platform::rel(0x8082_92B4usize), global_2);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8066_8C80u32), platform::rel(0x8082_9278u32), platform::rel(0x8082_9288u32), global_3, global, global_2);
    let global_5 = read_f32(platform::rel(0x807C_8D84usize));
    let global_6 = read_f32(platform::rel(0x807C_8D88usize));
    let global_7 = read_f32(platform::rel(0x807C_8D90usize));
    let global_8 = read_f32(platform::rel(0x807C_8D8Cusize));
    let global_9 = read_f32(platform::rel(0x807C_8D94usize));
    let global_10 = read_f32(platform::rel(0x807C_8D98usize));
    write_f32(stack + 0xF8, global_5);
    write_f32(stack + 0xFC, global_6);
    write_f32(platform::rel(0x8082_92C8usize), global_5);
    write_f32(platform::rel(0x8082_92CCusize), global_6);
    write_f32(stack + 0xF0, global_6);
    write_f32(stack + 0xF4, global_8);
    write_f32(platform::rel(0x8082_92D0usize), global_6);
    write_f32(platform::rel(0x8082_92D4usize), global_8);
    write_f32(stack + 0xE8, global_5);
    write_f32(stack + 0xEC, global_6);
    write_f32(platform::rel(0x8082_92D8usize), global_5);
    write_f32(platform::rel(0x8082_92DCusize), global_6);
    write_f32(stack + 0xE0, global_7);
    write_f32(stack + 0xE4, global_5);
    write_f32(platform::rel(0x8082_92E0usize), global_7);
    write_f32(platform::rel(0x8082_92E4usize), global_5);
    write_f32(stack + 0xD8, global_9);
    write_f32(stack + 0xDC, global_6);
    write_f32(platform::rel(0x8082_92E8usize), global_9);
    write_f32(platform::rel(0x8082_92ECusize), global_6);
    write_f32(stack + 0xD0, global_6);
    write_f32(stack + 0xD4, global_10);
    write_f32(platform::rel(0x8082_92F0usize), global_6);
    write_f32(platform::rel(0x8082_92F4usize), global_10);
    write_f32(stack + 0xC8, global_5);
    write_f32(stack + 0xCC, global_7);
    write_f32(platform::rel(0x8082_92F8usize), global_5);
    write_f32(platform::rel(0x8082_92FCusize), global_7);
    write_f32(stack + 0xC0, global_6);
    write_f32(stack + 0xC4, global_5);
    write_f32(platform::rel(0x8082_9300usize), global_6);
    write_f32(platform::rel(0x8082_9304usize), global_5);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8066_8CE0u32), platform::rel(0x8082_92B8u32), platform::rel(0x8082_92C8u32), global_9, global_7, global_8, global_6, global_5);
    let global_11 = read_f32(platform::rel(0x807C_8D9Cusize));
    let global_12 = read_f32(platform::rel(0x807C_8DA0usize));
    let global_13 = read_f32(platform::rel(0x807C_8D94usize));
    let global_14 = read_f32(platform::rel(0x807C_8DACusize));
    let global_15 = read_f32(platform::rel(0x807C_8DA4usize));
    let global_16 = read_f32(platform::rel(0x807C_8DA8usize));
    let global_17 = read_f32(platform::rel(0x807C_8DB0usize));
    let global_18 = read_f32(platform::rel(0x807C_8DB4usize));
    write_f32(stack + 0xB8, global_11);
    write_f32(stack + 0xBC, global_12);
    write_f32(platform::rel(0x8082_9318usize), global_11);
    write_f32(platform::rel(0x8082_931Cusize), global_12);
    write_f32(stack + 0xB0, global_15);
    write_f32(stack + 0xB4, global_16);
    write_f32(platform::rel(0x8082_9320usize), global_15);
    write_f32(platform::rel(0x8082_9324usize), global_16);
    write_f32(stack + 0xA8, global_11);
    write_f32(stack + 0xAC, global_12);
    write_f32(platform::rel(0x8082_9328usize), global_11);
    write_f32(platform::rel(0x8082_932Cusize), global_12);
    write_f32(stack + 0xA0, global_13);
    write_f32(stack + 0xA4, global_14);
    write_f32(platform::rel(0x8082_9330usize), global_13);
    write_f32(platform::rel(0x8082_9334usize), global_14);
    write_f32(stack + 0x98, global_17);
    write_f32(stack + 0x9C, global_18);
    write_f32(platform::rel(0x8082_9338usize), global_17);
    write_f32(platform::rel(0x8082_933Cusize), global_18);
    write_f32(stack + 0x90, global_13);
    write_f32(stack + 0x94, global_14);
    write_f32(platform::rel(0x8082_9340usize), global_13);
    write_f32(platform::rel(0x8082_9344usize), global_14);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8066_8D00u32), platform::rel(0x8082_9308u32), platform::rel(0x8082_9318u32), global_17, global_14, global_13, global_16, global_15, global_12, global_11);
    let global_19 = read_f32(platform::rel(0x807C_8DA8usize));
    let global_20 = read_f32(platform::rel(0x807C_8DA0usize));
    let global_21 = read_f32(platform::rel(0x807C_8D9Cusize));
    let global_22 = read_f32(platform::rel(0x807C_8DACusize));
    let global_23 = read_f32(platform::rel(0x807C_8D94usize));
    let global_24 = read_f32(platform::rel(0x807C_8DA4usize));
    let global_25 = read_f32(platform::rel(0x807C_8DB4usize));
    let global_26 = read_f32(platform::rel(0x807C_8DB0usize));
    write_f32(stack + 0x88, global_19);
    write_f32(stack + 0x8C, global_24);
    write_f32(platform::rel(0x8082_9358usize), global_19);
    write_f32(platform::rel(0x8082_935Cusize), global_24);
    write_f32(stack + 0x80, global_20);
    write_f32(stack + 0x84, global_21);
    write_f32(platform::rel(0x8082_9360usize), global_20);
    write_f32(platform::rel(0x8082_9364usize), global_21);
    write_f32(stack + 0x78, global_22);
    write_f32(stack + 0x7C, global_23);
    write_f32(platform::rel(0x8082_9368usize), global_22);
    write_f32(platform::rel(0x8082_936Cusize), global_23);
    write_f32(stack + 0x70, global_20);
    write_f32(stack + 0x74, global_21);
    write_f32(platform::rel(0x8082_9370usize), global_20);
    write_f32(platform::rel(0x8082_9374usize), global_21);
    write_f32(stack + 0x68, global_22);
    write_f32(stack + 0x6C, global_23);
    write_f32(platform::rel(0x8082_9378usize), global_22);
    write_f32(platform::rel(0x8082_937Cusize), global_23);
    write_f32(stack + 0x60, global_25);
    write_f32(stack + 0x64, global_26);
    write_f32(platform::rel(0x8082_9380usize), global_25);
    write_f32(platform::rel(0x8082_9384usize), global_26);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8066_8D20u32), platform::rel(0x8082_9348u32), platform::rel(0x8082_9358u32), global_25, global_23, global_22, global_21, global_20, global_24, global_19);
    let global_27 = read_f32(platform::rel(0x807C_8D84usize));
    let global_28 = read_f32(platform::rel(0x807C_8D88usize));
    let global_29 = read_f32(platform::rel(0x807C_8DA8usize));
    let global_30 = read_f32(platform::rel(0x807C_8DB4usize));
    let global_31 = read_f32(platform::rel(0x807C_8DB8usize));
    let global_32 = read_f32(platform::rel(0x807C_8DBCusize));
    write_f32(stack + 0x58, global_27);
    write_f32(stack + 0x5C, global_28);
    write_f32(platform::rel(0x8082_9398usize), global_27);
    write_f32(platform::rel(0x8082_939Cusize), global_28);
    write_f32(stack + 0x50, global_29);
    write_f32(stack + 0x54, global_31);
    write_f32(platform::rel(0x8082_93A0usize), global_29);
    write_f32(platform::rel(0x8082_93A4usize), global_31);
    write_f32(stack + 0x48, global_27);
    write_f32(stack + 0x4C, global_28);
    write_f32(platform::rel(0x8082_93A8usize), global_27);
    write_f32(platform::rel(0x8082_93ACusize), global_28);
    write_f32(stack + 0x40, global_28);
    write_f32(stack + 0x44, global_30);
    write_f32(platform::rel(0x8082_93B0usize), global_28);
    write_f32(platform::rel(0x8082_93B4usize), global_30);
    write_f32(stack + 0x38, global_30);
    write_f32(stack + 0x3C, global_28);
    write_f32(platform::rel(0x8082_93B8usize), global_30);
    write_f32(platform::rel(0x8082_93BCusize), global_28);
    write_f32(stack + 0x30, global_28);
    write_f32(stack + 0x34, global_31);
    write_f32(platform::rel(0x8082_93C0usize), global_28);
    write_f32(platform::rel(0x8082_93C4usize), global_31);
    write_f32(stack + 0x28, global_27);
    write_f32(stack + 0x2C, global_32);
    write_f32(platform::rel(0x8082_93C8usize), global_27);
    write_f32(platform::rel(0x8082_93CCusize), global_32);
    write_f32(stack + 0x20, global_29);
    write_f32(stack + 0x24, global_27);
    write_f32(platform::rel(0x8082_93D0usize), global_29);
    write_f32(platform::rel(0x8082_93D4usize), global_27);
    write_f32(stack + 0x18, global_27);
    write_f32(stack + 0x1C, global_29);
    write_f32(platform::rel(0x8082_93D8usize), global_27);
    write_f32(platform::rel(0x8082_93DCusize), global_29);
    write_f32(stack + 0x10, global_28);
    write_f32(stack + 0x14, global_27);
    write_f32(platform::rel(0x8082_93E0usize), global_28);
    write_f32(platform::rel(0x8082_93E4usize), global_27);
    write_f32(stack + 8, global_30);
    write_f32(stack + 0xC, global_32);
    write_f32(platform::rel(0x8082_93E8usize), global_30);
    write_f32(platform::rel(0x8082_93ECusize), global_32);
    write_f32(stack, global_28);
    write_f32(stack + 4, global_27);
    write_f32(platform::rel(0x8082_93F0usize), global_28);
    write_f32(platform::rel(0x8082_93F4usize), global_27);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_5 = method_call(0, platform::rel(0x8066_8D40u32), platform::rel(0x8082_9388u32), platform::rel(0x8082_9398u32), global_30, global_31, global_29, global_28, global_27);
    result_5
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80668C80` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80668c80() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9288u32), platform::rel(0x8066_8CA0u32), 0x10, 3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80668CE0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80668ce0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_92C8u32), platform::rel(0x8066_8CA0u32), 0x10, 4);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80668D00` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80668d00() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9318u32), platform::rel(0x8066_8CA0u32), 0x10, 3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80668D20` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80668d20() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9358u32), platform::rel(0x8066_8CA0u32), 0x10, 3);
    result
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x80668D40` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_80668d40() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x8082_9398u32), platform::rel(0x8066_8CA0u32), 0x10, 6);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80668D60` (`d_basesNP`), 404 bytes.
pub unsafe fn create_80668d60() -> u32 {
    let result = call1(0x8016_28C0, 0x770);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_74A8);
        call2(0x8006_9020, result.wrapping_add(0x3A8), 0x8030_74A8);
        write_u32(result.wrapping_add(0x3C4) as usize, 0);
        call1(0x8016_A010, result.wrapping_add(0x3C8));
        write_u32(result.wrapping_add(0x3C8) as usize, platform::rel(0x807E_8A98u32));
        write_u32(result.wrapping_add(0x3F0) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x3F4) as usize, 0xFF);
        write_u8(result.wrapping_add(0x400) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_88B0u32));
        write_u32(result.wrapping_add(0x454) as usize, platform::rel(0x807E_89C8u32));
        write_u32(result.wrapping_add(0x458) as usize, platform::rel(0x807E_8A38u32));
        write_u32(result.wrapping_add(0x45C) as usize, platform::rel(0x807D_1018u32));
        write_u32(result.wrapping_add(0x460) as usize, platform::rel(0x807E_8A68u32));
        write_u32(result.wrapping_add(0x464) as usize, platform::rel(0x807E_8A80u32));
        write_u32(result.wrapping_add(0x468) as usize, result);
        write_u32(result.wrapping_add(0x46C) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x470), result.wrapping_add(0x45C), result.wrapping_add(0x460), 0x8037_7A04);
        write_u32(result.wrapping_add(0x458) as usize, platform::rel(0x807E_8A08u32));
        write_u32(result.wrapping_add(0x494) as usize, platform::rel(0x807E_8A38u32));
        write_u32(result.wrapping_add(0x498) as usize, platform::rel(0x807D_1018u32));
        write_u32(result.wrapping_add(0x49C) as usize, platform::rel(0x807E_8A68u32));
        write_u32(result.wrapping_add(0x4A0) as usize, platform::rel(0x807E_8A80u32));
        write_u32(result.wrapping_add(0x4A4) as usize, result);
        write_u32(result.wrapping_add(0x4A8) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x4AC), result.wrapping_add(0x498), result.wrapping_add(0x49C), 0x8037_7A04);
        write_u32(result.wrapping_add(0x494) as usize, platform::rel(0x807E_8A08u32));
        write_u32(result.wrapping_add(0x4D0) as usize, result.wrapping_add(0x458));
        write_u32(result.wrapping_add(0x454) as usize, platform::rel(0x807E_8988u32));
        call5(0x802D_C9A0, result.wrapping_add(0x4D4), 0x8007_F7A0, 0x8007_F810, 0xE4, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x69C), 0x800D_B130, platform::rel(0x8066_91D0u32), 0x60, 2);
        write_u8(result.wrapping_add(0x764) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80668F00` (`d_basesNP`), 96 bytes.
pub unsafe fn destroy_80668f00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8016_A030, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806690B0` (`d_basesNP`), 136 bytes.
pub unsafe fn destroy_806690b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x40) != 0 {
            if arg3.wrapping_add(0x40) != 0 {
                if arg3.wrapping_add(0x58) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x58), 0);
                }
            }
        }
        if arg3.wrapping_add(4) != 0 {
            if arg3.wrapping_add(4) != 0 {
                if arg3.wrapping_add(0x1C) != 0 {
                    call2(0x8015_F9F0, arg3.wrapping_add(0x1C), 0);
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80669140` (`d_basesNP`), 140 bytes.
pub unsafe fn destroy_80669140(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x40) != 0 {
                if arg3.wrapping_add(0x40) != 0 {
                    if arg3.wrapping_add(0x58) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x58), 0);
                    }
                }
            }
            if arg3.wrapping_add(4) != 0 {
                if arg3.wrapping_add(4) != 0 {
                    if arg3.wrapping_add(0x1C) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x1C), 0);
                    }
                }
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x806693B0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_28_806693b0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x28) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80669B00` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_80044760_80669b00(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x764, 0);
    write_u8(this + 0x765, (((0u32.wrapping_sub((field_4 >> 4) & 1)) | ((field_4 >> 4) & 1)) >> 31) as u8);
    let result = call3(0x8004_4760, this as u32, (field_4 >> 4) & 1, 0);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global = read_f32(platform::rel(0x807C_8E28usize));
        let global_2 = read_f32(platform::rel(0x807C_8E24usize));
        let global_3 = read_f32(platform::rel(0x807C_8E3Cusize));
        let global_4 = read_f32(platform::rel(0x807C_8E40usize));
        write_f32(this + 0x324, global_2);
        let global_5 = read_f32(platform::rel(0x807C_8E2Cusize));
        write_f32(this + 0x318, global_3);
        let global_6 = read_f32(platform::rel(0x8082_95F8usize));
        write_f32(this + 0x320, global);
        let global_7 = read_f32(platform::rel(0x807C_8E20usize));
        write_f32(this + 0x31C, global_4);
        let global_8 = read_f32(platform::rel(0x8082_95FCusize));
        write_f32(this + 0x75C, global);
        let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x4D4) as u32, this as u32, platform::rel(0x8066_9DC0u32), 0, 0, 3, 0, 0, global_5, global_6, global_7, global_8, global);
        let global_9 = read_f32(platform::rel(0x807C_8E2Cusize));
        let global_10 = read_f32(platform::rel(0x8082_9600usize));
        let global_11 = read_f32(platform::rel(0x807C_8E20usize));
        let global_12 = read_f32(platform::rel(0x807C_8E28usize));
        let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x5B8) as u32, this as u32, 0, 0, 0, 3, 0, 0, global_9, global_10, global_11, global_12);
        call1(0x8007_F900, (this + 0x4D4) as u32);
        call1(0x8007_F900, (this + 0x5B8) as u32);
        let object_454 = read_u32(this + 0x454) as usize;
        let method = read_u32(object_454 + 0x18) as usize;
        call2(method, (this + 0x454) as u32, platform::rel(0x8082_9408u32));
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80669C40` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_18_80669c40(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x18) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80669C60` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8007fda0_80669c60(this: usize) -> u32 {
    let object_454 = read_u32(this + 0x454) as usize;
    let method = read_u32(object_454 + 0x28) as usize;
    let result = call1(method, (this + 0x454) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_9408u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_454_2 = read_u32(this + 0x454) as usize;
        let method_3 = read_u32(object_454_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x454) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x8082_95C8u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_454_3 = read_u32(this + 0x454) as usize;
            let method_5 = read_u32(object_454_3 + 0x10) as usize;
            call1(method_5, (this + 0x454) as u32);
            call1(0x8007_FDA0, (this + 0x4D4) as u32);
            call1(0x8007_FDA0, (this + 0x5B8) as u32);
            call1(platform::rel(0x8066_9460usize), this as u32);
            return 1;
        }
    }
    let result_9 = call2(0x8006_4F50, this as u32, 0);
    if result_9 == 0 {
        let object_454_4 = read_u32(this + 0x454) as usize;
        let method_6 = read_u32(object_454_4 + 0x10) as usize;
        call1(method_6, (this + 0x454) as u32);
        call1(0x8007_FDA0, (this + 0x4D4) as u32);
        call1(0x8007_FDA0, (this + 0x5B8) as u32);
        call1(platform::rel(0x8066_9460usize), this as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80669D50` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_10_80669d50(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x10) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80669D70` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_8007f950_80669d70(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x4D4));
    call1(0x8007_F950, arg3.wrapping_add(0x5B8));
    call1(platform::rel(0x8066_94C0usize), arg3);
    let result_4 = call1(0x8004_4850, arg3);
    result_4
}

/// Stores 3 fields, starting at `+0x75C`.
///
/// # Original (untabled)
/// - Address: `0x80669ED0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_75c_80669ed0(this: usize) {
    let global = read_f32(platform::rel(0x807C_8E28usize));
    write_f32(this + 0x75C, global);
    write_f32(this + 0x3FC, global);
    write_u8(this + 0x766, 0xFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80669EF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80669ef0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80669F00` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_80669f00(this: usize) -> u32 {
    let field_766 = u32::from(read_u8(this + 0x766));
    if (field_766 as i8 as u32) == 0xFFFF_FFFF {
        return this as u32;
    }
    let object_454 = read_u32(this + 0x454) as usize;
    let method = read_u32(object_454 + 0x18) as usize;
    let result = call2(method, (this + 0x454) as u32, platform::rel(0x8082_9448u32));
    result
}

/// Writes fixed values, starting at `+0x900FC`.
///
/// # Original (untabled)
/// - Address: `0x80669F30` (`d_basesNP`), 36 bytes.
pub unsafe fn reset_900fc_80669f30(this: usize) -> u32 {
    let field_765 = u32::from(read_u8(this + 0x765));
    if field_765 == 0 {
        return this as u32;
    }
    let pointer = read_u32(0x8042_9DD0) as usize;
    write_u8(pointer + 0x0009_00FC, 1);
    (pointer + 0x0009_0000) as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80669F60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80669f60() {
}

/// Writes fixed values, starting at `+0x767`.
///
/// # Original (untabled)
/// - Address: `0x80669FF0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_767_80669ff0(this: usize) {
    write_u8(this + 0x767, 0x10);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066A000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066a000() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8066A010` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8066a010(this: usize) -> u32 {
    let field_767 = u32::from(read_u8(this + 0x767));
    write_u8(this + 0x767, field_767.wrapping_sub(1) as u8);
    if field_767.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_454 = read_u32(this + 0x454) as usize;
    let method = read_u32(object_454 + 0x18) as usize;
    let result = call2(method, (this + 0x454) as u32, platform::rel(0x8082_94C8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066A0A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066a0a0() {
}

/// Writes fixed values, starting at `+0x767`.
///
/// # Original (untabled)
/// - Address: `0x8066A170` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_767_8066a170(this: usize) {
    write_u8(this + 0x767, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066A180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066a180() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8066A190` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_18_8066a190(this: usize) -> u32 {
    let field_767 = u32::from(read_u8(this + 0x767));
    write_u8(this + 0x767, field_767.wrapping_sub(1) as u8);
    if field_767.wrapping_sub(1) & 0xFF != 0 {
        return this as u32;
    }
    let object_454 = read_u32(this + 0x454) as usize;
    let method = read_u32(object_454 + 0x18) as usize;
    let result = call2(method, (this + 0x454) as u32, platform::rel(0x8082_9548u32));
    result
}

/// Writes fixed values, starting at `+0x767`.
///
/// # Original (untabled)
/// - Address: `0x8066A1C0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_767_8066a1c0(this: usize) {
    write_u8(this + 0x767, 8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066A1D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066a1d0() {
}

/// Calls `0x80669900`.
///
/// # Original (untabled)
/// - Address: `0x8066A230` (`d_basesNP`), 12 bytes.
pub unsafe fn call_80669900_8066a230(this: usize) -> u32 {
    write_u8(this + 0x767, 8);
    let result = call1(platform::rel(0x8066_9900usize), this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066A240` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066a240() {
}

/// Writes fixed values, starting at `+0x44C`.
///
/// # Original (untabled)
/// - Address: `0x8066A2A0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_44c_8066a2a0(this: usize) {
    write_u16(this + 0x44C, 0x4000);
}

/// Calls `0x806694C0`.
///
/// # Original (untabled)
/// - Address: `0x8066A2B0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806694c0_8066a2b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8066_94C0usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066A340` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_802dca98_8066a340(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x69C), platform::rel(0x8066_91D0u32), 0x60, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x4D4), 0x8007_F810, 0xE4, 2);
        if arg3.wrapping_add(0x454) != 0 {
            if arg3.wrapping_add(0x454) != 0 {
                if arg3.wrapping_add(0x494) != 0 {
                    if arg3.wrapping_add(0x494) != 0 {
                        if arg3.wrapping_add(0x4AC) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x4AC), 0);
                        }
                    }
                }
                if arg3.wrapping_add(0x458) != 0 {
                    if arg3.wrapping_add(0x458) != 0 {
                        if arg3.wrapping_add(0x470) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x470), 0);
                        }
                    }
                }
            }
        }
        if arg3 != 0 {
            if arg3.wrapping_add(0x3C8) != 0 {
                if arg3.wrapping_add(0x3C8) != 0 {
                    if arg3.wrapping_add(0x3C8) != 0 {
                        call2(0x8016_A030, arg3.wrapping_add(0x3C8), 0);
                    }
                }
            }
            call2(0x8006_9060, arg3.wrapping_add(0x3A8), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x8000E060`.
///
/// # Original (untabled)
/// - Address: `0x8066A450` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000e060_8066a450(arg3: u32) -> u32 {
    let result = call1(0x8000_E060, arg3);
    result
}

/// Calls `0x8000E060`.
///
/// # Original (untabled)
/// - Address: `0x8066A460` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8000e060_8066a460(arg3: u32) -> u32 {
    let result = call1(0x8000_E060, arg3);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8066A470` (`d_basesNP`), 96 bytes.
pub unsafe fn call_slot_c_8066a470(this: usize, arg4: usize) -> u32 {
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
/// - Address: `0x8066A4D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_0_8066a4d0(_arg3: u32, arg4: usize) {
    write_u32(arg4, 0);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8066A4E0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_28_8066a4e0(this: usize) -> u32 {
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
/// - Address: `0x8066A500` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_2c_8066a500(this: usize) -> u32 {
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
/// - Address: `0x8066A520` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_30_8066a520(this: usize) -> u32 {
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
/// - Address: `0x8066A540` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_c_8066a540(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066A560` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_virtual_8066a560(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x38) as usize;
    let result = call1(method, this as u32);
    let chosen: u32;
    if result != 0 {
        let vtable_2 = read_u32(this) as usize;
        let method_2 = read_u32(vtable_2 + 0x34) as usize;
        let result_2 = call1(method_2, this as u32);
        chosen = result_2;
    } else {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_3 = read_u32(object_7c) as usize;
        let method_3 = read_u32(vtable_3 + 0x14) as usize;
        let result_3 = call1(method_3, object_7c as u32);
        chosen = result_3;
    }
    chosen
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8066A5D0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_1c_8066a5d0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x1C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8066A5F0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_slot_18_8066a5f0(this: usize) -> u32 {
    write_u32(this + 0x7C, (this + 0x40) as u32);
    let object_40 = read_u32(this + 0x40) as usize;
    let method = read_u32(object_40 + 0x18) as usize;
    let result = call1(method, (this + 0x40) as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066A610` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_8066a610(this: usize) -> u32 {
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x38) as usize;
    let result = call1(method, this as u32);
    let chosen: u32;
    if result != 0 {
        let object_7c = read_u32(this + 0x7C) as usize;
        let vtable_2 = read_u32(object_7c) as usize;
        let method_2 = read_u32(vtable_2 + 0x14) as usize;
        let result_2 = call1(method_2, object_7c as u32);
        write_u32(this + 0x7C, (this + 4) as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Reads the field at `+0x7C`.
///
/// # Original (untabled)
/// - Address: `0x8066A670` (`d_basesNP`), 24 bytes.
pub unsafe fn get_7c_8066a670(this: usize) -> u32 {
    let field_7c = read_u32(this + 0x7C);
    ((((this + 0x40) as u32).wrapping_sub(field_7c)).leading_zeros()) >> 5
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8066A690` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_20_8066a690(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8066A6B0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_24_8066a6b0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x24) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8066A6D0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_slot_2c_8066a6d0(this: usize) -> u32 {
    let object_7c = read_u32(this + 0x7C) as usize;
    let vtable = read_u32(object_7c) as usize;
    let method = read_u32(vtable + 0x2C) as usize;
    let result = call1(method, object_7c as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8066A6F0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8066a6f0(this: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let method = read_u32(object_4 + 0x28) as usize;
    let result = call1(method, (this + 4) as u32);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x8066A700` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_c_8066a700(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0xC) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x8066A710` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_8066a710(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x10) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8066A720` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8066a720(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x14) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8066A730` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_18_8066a730(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x18) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x8066A740` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_1c_8066a740(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x1C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x20`.
///
/// # Original (untabled)
/// - Address: `0x8066A750` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_20_8066a750(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x20) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x8066A760` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_24_8066a760(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x24) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x8066A770` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_28_8066a770(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x28) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x2C`.
///
/// # Original (untabled)
/// - Address: `0x8066A780` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2c_8066a780(this: usize) -> u32 {
    let object_18 = read_u32(this + 0x18) as usize;
    let method = read_u32(object_18 + 0x2C) as usize;
    let result = call1(method, (this + 0x18) as u32);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8066A790` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8066a790(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0x24) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066AF20` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8066af20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8066AFB0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_8066afb0() -> u32 {
    let result = call1(0x8016_28C0, 0x680);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8066_B010usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B070` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_8066b070(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x594), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B250` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_8007fb10_8066b250(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8E6Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x584, field_ac);
    write_f32(this + 0x588, field_b0);
    write_f32(this + 0x58C, field_b4);
    write_u16(this + 0x590, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    let field_4 = read_u32(this + 4);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    if field_4 & 0xF == 0 {
        let global_2 = read_f32(platform::rel(0x807C_8E70usize));
        let global_3 = read_f32(platform::rel(0x807C_8E74usize));
        let global_4 = read_f32(platform::rel(0x807C_8E78usize));
        let global_5 = read_f32(platform::rel(0x807C_8E7Cusize));
        write_f32(stack + 0xC, global_2);
        write_f32(stack + 0x10, global_3);
        write_f32(stack + 0x14, global_4);
        write_f32(stack + 0x18, global_5);
        chosen = global_4;
        chosen_2 = global_3;
        chosen_3 = global_2;
    } else {
        let global_6 = read_f32(platform::rel(0x807C_8E70usize));
        let global_7 = read_f32(platform::rel(0x807C_8E80usize));
        let global_8 = read_f32(platform::rel(0x807C_8E78usize));
        let global_9 = read_f32(platform::rel(0x807C_8E84usize));
        write_f32(stack + 0xC, global_6);
        write_f32(stack + 0x10, global_7);
        write_f32(stack + 0x14, global_8);
        write_f32(stack + 0x18, global_9);
        chosen = global_8;
        chosen_2 = global_7;
        chosen_3 = global_6;
    }
    write_u32(stack + 0x1C, 0);
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x24, 0);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x594) as u32, this as u32, (stack + 0xC) as u32, 3, field_38f, stack as u32, chosen, chosen_2, chosen_3);
    call1(0x8007_F900, (this + 0x594) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B350` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_8066b350(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2AC) as usize;
    call1(method_2, this as u32);
    call1(0x8007_FDA0, (this + 0x594) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B3B0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_801c0bd0_8066b3b0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let result_3 = call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    result_3
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8066B410` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8066b410(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066B480` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066b480() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066B490` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066b490() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066B4A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066b4a0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B4B0` (`d_basesNP`), 200 bytes.
pub unsafe fn step_through_8006a4b0_8066b4b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8E88usize));
    let global_2 = read_f32(platform::rel(0x807C_8E5Cusize));
    let field_4 = read_u32(this + 4);
    let global_3 = read_f32(platform::rel(0x807C_8E8Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, -global_2);
    write_f32(this + 0xF8, global_3);
    write_u16(this + 0x590, 0);
    let chosen: u32;
    if field_4 & 0xF == 0 {
        let global_4 = read_u32(0x8042_9D60);
        let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call((stack + 8) as u32, (this + 0xAC) as u32, this as u32, platform::rel(0x807C_8E58u32), -global_2, global);
        let result_2 = call4(0x8019_8C30, global_4, 0x2FA, (stack + 8) as u32, 0);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if field_4 & 0xF == 1 {
            let global_5 = read_u32(0x8042_9D60);
            let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, u32, u32, f32, f32) -> u32);
            method_call(stack as u32, (this + 0xAC) as u32, this as u32, platform::rel(0x807C_8E58u32), -global_2, global);
            let result_4 = call4(0x8019_8C30, global_5, 0x2FD, stack as u32, 0);
            chosen_2 = result_4;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066B580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066b580() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B590` (`d_basesNP`), 348 bytes.
pub unsafe fn step_through_8006cde0_8066b590(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CDE0, this as u32);
    let result_2 = call1(0x8009_55F0, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_588 = read_f32(this + 0x588);
    let chosen: u32;
    if field_b0 < field_588 {
        let field_590 = read_u16(this + 0x590) as i16 as u32;
        let chosen_2: u32;
        if (field_590 as i32) < (1u32 as i32) {
            let field_b4 = read_f32(this + 0xB4);
            let field_b0_2 = read_f32(this + 0xB0);
            let field_ac = read_f32(this + 0xAC);
            write_f32(stack + 0xC, field_ac);
            write_f32(stack + 0x10, field_b0_2);
            write_f32(stack + 0x14, field_b4);
            let field_4 = read_u32(this + 4);
            if field_4 & 0xF == 0 {
                let global = read_f32(platform::rel(0x807C_8E74usize));
                write_f32(stack + 0x10, fsubs(f64::from(field_b0_2), f64::from(global)));
            } else {
                if field_4 & 0xF == 1 {
                    let global_2 = read_f32(platform::rel(0x807C_8E80usize));
                    write_f32(stack + 0x10, fsubs(f64::from(field_b0_2), f64::from(global_2)));
                }
            }
            let global_3 = read_f32(platform::rel(0x807C_8E94usize));
            let global_4 = read_f32(platform::rel(0x807C_8E90usize));
            write_f32(stack + 0x14, global_4);
            write_f32(stack, global_3);
            write_f32(stack + 4, global_3);
            write_f32(stack + 8, global_3);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call(platform::rel(0x807E_8E50u32), 0, (stack + 0xC) as u32, 0, stack as u32, global_4, field_ac);
            let field_4_2 = read_u32(this + 4);
            if field_4_2 & 0xF == 1 {
                let global_5 = read_u32(0x8042_A008);
                call5(0x800D_8C60, global_5, 0x17, 1, 0, 0);
            }
            let field_590_2 = read_u16(this + 0x590) as i16 as u32;
            let field_588_2 = read_f32(this + 0x588);
            let global_6 = read_f32(platform::rel(0x807C_8E64usize));
            write_f32(this + 0xB0, field_588_2);
            write_f32(this + 0xEC, global_6);
            write_u16(this + 0x590, field_590_2.wrapping_add(1) as u16);
            chosen_2 = field_590_2;
        } else {
            let field_ec = read_f32(this + 0xEC);
            let global_7 = read_f32(platform::rel(0x807C_8E88usize));
            let chosen_3: u32;
            if field_ec < global_7 {
                write_f32(this + 0xB0, field_588);
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
                let result_5 = method_call(this as u32, platform::rel(0x8082_9644u32), field_ec, field_588);
                chosen_3 = result_5;
            } else {
                chosen_3 = result_2;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B6F0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_8006a4b0_8066b6f0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_8E88usize));
    let global_2 = read_f32(platform::rel(0x807C_8E68usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global);
    let global_3 = read_u32(0x8042_9D60);
    let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32) -> u32);
    method_call(stack as u32, (this + 0xAC) as u32, global_2);
    let result_2 = call4(0x8019_8C30, global_3, 0x2FC, stack as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8066B760` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8066b760() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B770` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_800955f0_8066b770(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_8E98usize));
    let field_588 = read_f32(this + 0x588);
    let method_call = platform::guest_fn!(0x8009_55F0, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807C_8E88usize));
    let chosen: f32;
    if fsubs(f64::from(fadds(f64::from(global), f64::from(field_588))), f64::from(field_b0)) > global_2 {
        chosen = fsubs(f64::from(fadds(f64::from(global), f64::from(field_588))), f64::from(field_b0));
    } else {
        chosen = -(fsubs(f64::from(fadds(f64::from(global), f64::from(field_588))), f64::from(field_b0)));
    }
    let global_3 = read_f32(platform::rel(0x807C_8E6Cusize));
    let chosen_2: u32;
    if chosen < global_3 {
        let global_4 = read_f32(platform::rel(0x807C_8E98usize));
        let field_588_2 = read_f32(this + 0x588);
        write_f32(this + 0xB0, fadds(f64::from(global_4), f64::from(field_588_2)));
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        let result_2 = method_call(this as u32, platform::rel(0x8082_9644u32), global_4);
        chosen_2 = result_2;
    } else {
        chosen_2 = result;
    }
    chosen_2
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066B820` (`d_basesNP`), 684 bytes.
pub unsafe fn step_through_8066afe0_8066b820() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_9110usize));
    let global_2 = read_u32(platform::rel(0x807E_9114usize));
    let global_3 = read_u32(platform::rel(0x807E_9118usize));
    let global_4 = read_u32(platform::rel(0x807E_911Cusize));
    let global_5 = read_u32(platform::rel(0x807E_9120usize));
    let global_6 = read_u32(platform::rel(0x807E_9124usize));
    let global_7 = read_u32(platform::rel(0x807E_9128usize));
    let global_8 = read_u32(platform::rel(0x807E_912Cusize));
    let global_9 = read_u32(platform::rel(0x807E_9130usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8066_AFE0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807E_9128u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_9644u32), platform::rel(0x807E_917Cu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_9650usize), local_68);
    write_u32(platform::rel(0x8082_9654usize), local_6c);
    write_u32(platform::rel(0x8082_9658usize), local_70);
    write_u32(platform::rel(0x8082_965Cusize), local_5c);
    write_u32(platform::rel(0x8082_9660usize), local_60);
    write_u32(platform::rel(0x8082_9664usize), local_64);
    write_u32(platform::rel(0x8082_9668usize), local_50);
    write_u32(platform::rel(0x8082_966Cusize), local_54);
    write_u32(platform::rel(0x8082_9670usize), local_58);
    write_u32(platform::rel(0x8082_9644usize), platform::rel(0x807E_91F0u32));
    write_u32(platform::rel(0x8082_9674usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9644u32), platform::rel(0x8066_BB30u32), platform::rel(0x8082_9638u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807E_9134usize));
    let global_11 = read_u32(platform::rel(0x807E_9138usize));
    let global_12 = read_u32(platform::rel(0x807E_913Cusize));
    let global_13 = read_u32(platform::rel(0x807E_9140usize));
    let global_14 = read_u32(platform::rel(0x807E_9144usize));
    let global_15 = read_u32(platform::rel(0x807E_9148usize));
    let global_16 = read_u32(platform::rel(0x807E_914Cusize));
    let global_17 = read_u32(platform::rel(0x807E_9150usize));
    let global_18 = read_u32(platform::rel(0x807E_9154usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8066_AFF0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807E_914Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_9684u32), platform::rel(0x807E_91A4u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_9690usize), local_44);
    write_u32(platform::rel(0x8082_9694usize), local_48);
    write_u32(platform::rel(0x8082_9698usize), local_4c);
    write_u32(platform::rel(0x8082_969Cusize), local_38);
    write_u32(platform::rel(0x8082_96A0usize), local_3c);
    write_u32(platform::rel(0x8082_96A4usize), local_40);
    write_u32(platform::rel(0x8082_96A8usize), local_2c);
    write_u32(platform::rel(0x8082_96ACusize), local_30);
    write_u32(platform::rel(0x8082_96B0usize), local_34);
    write_u32(platform::rel(0x8082_9684usize), platform::rel(0x807E_91F0u32));
    write_u32(platform::rel(0x8082_96B4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_9684u32), platform::rel(0x8066_BB30u32), platform::rel(0x8082_9678u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807E_9158usize));
    let global_20 = read_u32(platform::rel(0x807E_915Cusize));
    let global_21 = read_u32(platform::rel(0x807E_9160usize));
    let global_22 = read_u32(platform::rel(0x807E_9164usize));
    let global_23 = read_u32(platform::rel(0x807E_9168usize));
    let global_24 = read_u32(platform::rel(0x807E_916Cusize));
    let global_25 = read_u32(platform::rel(0x807E_9170usize));
    let global_26 = read_u32(platform::rel(0x807E_9174usize));
    let global_27 = read_u32(platform::rel(0x807E_9178usize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x8066_B000usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807E_9170u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_96C4u32), platform::rel(0x807E_91CCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_96D0usize), local_20);
    write_u32(platform::rel(0x8082_96D4usize), local_24);
    write_u32(platform::rel(0x8082_96D8usize), local_28);
    write_u32(platform::rel(0x8082_96DCusize), local_14);
    write_u32(platform::rel(0x8082_96E0usize), local_18);
    write_u32(platform::rel(0x8082_96E4usize), local_1c);
    write_u32(platform::rel(0x8082_96E8usize), local_8);
    write_u32(platform::rel(0x8082_96ECusize), local_c);
    write_u32(platform::rel(0x8082_96F0usize), local_10);
    write_u32(platform::rel(0x8082_96C4usize), platform::rel(0x807E_91F0u32));
    write_u32(platform::rel(0x8082_96F4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x8082_96C4u32), platform::rel(0x8066_BB30u32), platform::rel(0x8082_96B8u32), local_c, local_8, local_1c, local_18, local_14);
    result_9
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8066BAD0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_8066bad0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8015_F800, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066BB90` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8066bc70_8066bb90(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_2 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_2, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_3 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_3, object_30_5 as u32);
            let chosen_3: u32;
            if result_3 == 0 {
                let object_30_6 = read_u32(object_30_4 + 0x30) as usize;
                let object_30_7 = read_u32(object_30_6 + 0x30) as usize;
                let vtable_4 = read_u32(object_30_7) as usize;
                let method_4 = read_u32(vtable_4 + 0xC) as usize;
                let result_4 = call1(method_4, object_30_7 as u32);
                let chosen_4: u32;
                if result_4 == 0 {
                    let object_30_8 = read_u32(object_30_6 + 0x30) as usize;
                    let object_30_9 = read_u32(object_30_8 + 0x30) as usize;
                    let vtable_5 = read_u32(object_30_9) as usize;
                    let method_5 = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method_5, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x8066_BC70usize), field_30);
                        chosen_5 = result_6;
                    }
                    chosen_4 = chosen_5;
                } else {
                    chosen_4 = object_30_6 as u32;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = object_30_4 as u32;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = object_30_2 as u32;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    let result_7 = call1(0x8015_F930, chosen);
    result_7
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8066BDE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8066bde0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066C000` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_802dca98_8066c000(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x5F4), platform::rel(0x8065_7200u32), 0x128, 3);
        call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8066C0B0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_8066c0b0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x280) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x284) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_9708u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}
