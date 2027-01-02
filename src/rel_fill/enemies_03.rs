//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6F200` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80a6f3b0_80a6f200(arg3: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80A6_F3B0usize), arg3);
    let chosen: u32;
    if result != 0 {
        call2(0x8016_F130, arg3.wrapping_add(0x5EC), (stack + 8) as u32);
        let field_104 = read_u16(result.wrapping_add(0x104) as usize) as i16 as u32;
        let field_102 = read_u16(result.wrapping_add(0x102) as usize) as i16 as u32;
        let result_3 = call1(platform::rel(0x80A6_F2A0usize), arg3);
        let local_10 = read_f32(stack + 8);
        write_f32(result.wrapping_add(0xAC) as usize, local_10);
        let local_14 = read_f32(stack + 0xC);
        write_f32(result.wrapping_add(0xB0) as usize, local_14);
        let local_18 = read_f32(stack + 0x10);
        write_f32(result.wrapping_add(0xB4) as usize, local_18);
        write_u16(result.wrapping_add(0x100) as usize, result_3 as u16);
        write_u16(result.wrapping_add(0x102) as usize, field_102 as u16);
        write_u16(stack, result_3 as u16);
        write_u16(stack + 2, field_102 as u16);
        write_u16(stack + 4, field_104 as u16);
        write_u16(result.wrapping_add(0x104) as usize, field_104 as u16);
        chosen = result_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6F310` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80097c40_80a6f310(this: usize) -> u32 {
    call1(0x8009_7C40, this as u32);
    let result_2 = call1(platform::rel(0x80A6_F3B0usize), this as u32);
    let chosen: u32;
    if result_2 != 0 {
        let result_3 = call1(0x8016_2510, result_2);
        write_u32(this + 0x718, 0);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x80A6F3B0`.
///
/// # Original (untabled)
/// - Address: `0x80A6F360` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_80a6f3b0_80a6f360(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A6_F3B0usize), this as u32);
    if result != 0 {
        write_u32(result.wrapping_add(0x420) as usize, 1);
        write_u32(this + 0x718, 0);
    }
    result
}

/// Calls `0x80A6F720`.
///
/// # Original (untabled)
/// - Address: `0x80A6F400` (`d_enemiesNP`), 80 bytes.
pub unsafe fn call_80a6f720_80a6f400(this: usize) -> u32 {
    let result = call1(platform::rel(0x80A6_F720usize), this as u32);
    if result != 0 {
        let field_0 = read_u32(result as usize);
        write_u32(this + 0x718, field_0);
        let field_0_2 = read_u32(this);
        let field_450 = read_u32(result.wrapping_add(0x450) as usize);
        if field_450 == 0 {
            write_u32(result.wrapping_add(0x450) as usize, field_0_2);
        }
    }
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A6F6E0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_d4_80a6f6e0(this: usize) -> u32 {
    let field_854 = read_u32(this + 0x854);
    let field_7f4d25c8 = read_u32(((field_854.wrapping_add(1).rotate_left(2) & 0x1C).wrapping_add(platform::rel(0x80B2_DA38u32))) as usize);
    write_u32(this + 0x854, field_854.wrapping_add(1) & 7);
    write_u32(this + 0x6F0, field_7f4d25c8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call4(method, this as u32, 0x8035_2BF4, field_854.wrapping_add(1) & 7, field_854.wrapping_add(1));
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A6F890` (`d_enemiesNP`), 48 bytes.
pub unsafe fn get_0_80a6f890() -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 4, 1u32 ^ 0x8000_0000);
    write_u32(stack, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_DAC0usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_DAC0usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    fsubs(local_8, global)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A6F950` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a6f950() {
}

/// Calls the virtual method in slot `+0x30C`.
///
/// # Original (untabled)
/// - Address: `0x80A6FB60` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_slot_30c_80a6fb60(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x30C) as usize;
    call1(method, this as u32);
    write_u16(this + 0x704, 0);
    write_u16(this + 0x706, 0);
    write_u32(this + 0x360, 1);
    0
}

/// Writes fixed values, starting at `+0x704`.
///
/// # Original (untabled)
/// - Address: `0x80A6FBB0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn reset_704_80a6fbb0(this: usize) {
    write_u16(this + 0x704, 0);
    write_u16(this + 0x706, 0);
}

/// Stores to `+0x858`.
///
/// # Original (untabled)
/// - Address: `0x80A6FE30` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_858_80a6fe30(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x858, field_4 & 3);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A6FE40` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a6fe40(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_2964u32));
    result
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A6FE60` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_0_80a6fe60(this: usize) {
    let global = read_f32(platform::rel(0x80B2_DA80usize));
    write_f32(this, global);
    write_f32(this + 4, global);
    write_f32(this + 8, global);
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A6FE80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a6fe80() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6FE90` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80a6fe90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x724) as u32) != 0 {
                write_u32(this + 0x724, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x724) as u32, 0x8032_9958);
                if ((this + 0x724) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x724) as u32, 0);
                }
            }
            call2(0x8016_6A70, (this + 0x5C0) as u32, 0xFFFF_FFFF);
            if ((this + 0x584) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x584) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
            call2(0x8009_5130, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A6FF60` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80a70210_80a6ff60() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_AEF8usize));
    let global_2 = read_u32(platform::rel(0x80B4_AEFCusize));
    let global_3 = read_u32(platform::rel(0x80B4_AF00usize));
    let global_4 = read_u32(platform::rel(0x80B4_AF04usize));
    let global_5 = read_u32(platform::rel(0x80B4_AF08usize));
    let global_6 = read_u32(platform::rel(0x80B4_AF0Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_AF10usize));
    let global_8 = read_u32(platform::rel(0x80B4_AF14usize));
    let global_9 = read_u32(platform::rel(0x80B4_AF18usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_0210usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B4_AF10u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_2964u32), platform::rel(0x80B4_AF40u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_2970usize), local_44);
    write_u32(platform::rel(0x80B7_2974usize), local_48);
    write_u32(platform::rel(0x80B7_2978usize), local_4c);
    write_u32(platform::rel(0x80B7_297Cusize), local_38);
    write_u32(platform::rel(0x80B7_2980usize), local_3c);
    write_u32(platform::rel(0x80B7_2984usize), local_40);
    write_u32(platform::rel(0x80B7_2988usize), local_2c);
    write_u32(platform::rel(0x80B7_298Cusize), local_30);
    write_u32(platform::rel(0x80B7_2990usize), local_34);
    write_u32(platform::rel(0x80B7_2964usize), platform::rel(0x80B4_AF88u32));
    write_u32(platform::rel(0x80B7_2994usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2964u32), platform::rel(0x80A7_01A0u32), platform::rel(0x80B7_2958u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B4_AF1Cusize));
    let global_11 = read_u32(platform::rel(0x80B4_AF20usize));
    let global_12 = read_u32(platform::rel(0x80B4_AF24usize));
    let global_13 = read_u32(platform::rel(0x80B4_AF28usize));
    let global_14 = read_u32(platform::rel(0x80B4_AF2Cusize));
    let global_15 = read_u32(platform::rel(0x80B4_AF30usize));
    let global_16 = read_u32(platform::rel(0x80B4_AF34usize));
    let global_17 = read_u32(platform::rel(0x80B4_AF38usize));
    let global_18 = read_u32(platform::rel(0x80B4_AF3Cusize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_0200usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B4_AF34u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_29A4u32), platform::rel(0x80B4_AF64u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_29B0usize), local_20);
    write_u32(platform::rel(0x80B7_29B4usize), local_24);
    write_u32(platform::rel(0x80B7_29B8usize), local_28);
    write_u32(platform::rel(0x80B7_29BCusize), local_14);
    write_u32(platform::rel(0x80B7_29C0usize), local_18);
    write_u32(platform::rel(0x80B7_29C4usize), local_1c);
    write_u32(platform::rel(0x80B7_29C8usize), local_8);
    write_u32(platform::rel(0x80B7_29CCusize), local_c);
    write_u32(platform::rel(0x80B7_29D0usize), local_10);
    write_u32(platform::rel(0x80B7_29A4usize), platform::rel(0x80B4_AF88u32));
    write_u32(platform::rel(0x80B7_29D4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_29A4u32), platform::rel(0x80A7_01A0u32), platform::rel(0x80B7_2998u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A70220` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a70300_80a70220(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A7_0300usize), field_30);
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
/// - Address: `0x80A70470` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a70470(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A706D0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80096240_80a706d0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_DB68usize));
    let global_2 = read_f32(platform::rel(0x80B2_DAD8usize));
    let global_3 = read_f32(platform::rel(0x80B2_DB6Cusize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call(this as u32, (this + 0xAC) as u32, platform::rel(0x80B2_DAD8u32), global_2, global);
    write_u8(this + 0x348, result as u8);
    write_u32(this + 0x540, 4);
    call1(platform::rel(0x80A7_0770usize), this as u32);
    call1(platform::rel(0x80A7_1820usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_29E8u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A70B70` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80a71910_80a70b70(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_390 = u32::from(read_u8(this + 0x390));
    if field_390 == 0 {
        call1(platform::rel(0x80A7_1910usize), this as u32);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A70CD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a70cd0() {
}

/// Stores 4 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80A71100` (`d_enemiesNP`), 100 bytes.
pub unsafe fn copy_into_348_80a71100(this: usize, arg4: usize, value1: f32) -> f32 {
    if (arg4 as u32) != (this + 0x608) as u32 {
        return value1;
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_5c = read_f32(arg4 + 0x5C);
    if field_348 == 0 {
        let global = read_f32(platform::rel(0x80B2_DAD8usize));
        if field_5c < global {
            let field_924 = read_u32(this + 0x924);
            let field_348_2 = u32::from(read_u8(this + 0x348));
            write_u8(this + 0x348, (field_348_2 ^ 1) as u8);
            write_u32(this + 0x924, field_924.wrapping_sub(field_924 << 1));
            return field_5c;
        }
    }
    if field_348 != 1 {
        return field_5c;
    }
    let global_2 = read_f32(platform::rel(0x80B2_DAD8usize));
    if !(field_5c > global_2) {
        return field_5c;
    }
    let field_924_2 = read_u32(this + 0x924);
    let field_348_3 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x348, (field_348_3 ^ 1) as u8);
    write_u32(this + 0x924, field_924_2.wrapping_sub(field_924_2 << 1));
    field_5c
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A71170` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80095c20_80a71170(this: usize, arg4: usize, arg5: usize, arg6: u32, value1: f32, value2: f32) -> u32 {
    let field_18 = read_u32(arg4 + 0x18);
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: f32;
    let chosen_4: f32;
    if field_18 == 1 {
        let field_20 = read_f32(arg4 + 0x20);
        let field_b0 = read_f32(this + 0xB0);
        let global = read_f32(platform::rel(0x80B2_DB68usize));
        let field_b0_2 = read_f32(object_4 + 0xB0);
        let chosen_5: u32;
        if field_b0_2 >= fsubs(f64::from(fadds(f64::from(field_b0), f64::from(field_20))), f64::from(global)) {
            chosen_5 = 1;
        } else {
            chosen_5 = 0;
        }
        chosen = chosen_5;
        chosen_2 = platform::rel(0x80B3_0000u32);
        chosen_3 = fsubs(f64::from(fadds(f64::from(field_b0), f64::from(field_20))), f64::from(global));
        chosen_4 = fadds(f64::from(field_b0), f64::from(field_20));
    } else {
        chosen = 0;
        chosen_2 = arg6;
        chosen_3 = value1;
        chosen_4 = value2;
    }
    let chosen_6: u32;
    if chosen != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x224) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(this as u32, arg4 as u32, arg5 as u32, chosen_2, chosen_3, chosen_4);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x24C) as usize;
        call2(method_2, this as u32, object_4 as u32);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x260) as usize;
        call2(method_3, this as u32, object_4 as u32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394 + 0x28) as usize;
        let result_4 = call1(method_4, (this + 0x394) as u32);
        let vtable = read_u32(result_4 as usize) as usize;
        let method_5 = read_u32(vtable + 0x14) as usize;
        let result_5 = call2(method_5, result_4, platform::rel(0x80B7_29E8u32));
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
            return result_5;
        }
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_4 + 0xD4) as usize;
        let result_6 = call2(method_6, this as u32, platform::rel(0x80B7_2A28u32));
        chosen_6 = result_6;
    } else {
        let method_call = platform::guest_fn!(0x8009_5C20, fn(u32, u32, u32, u32, f32, f32) -> u32);
        let result_7 = method_call(this as u32, arg4 as u32, arg5 as u32, chosen_2, chosen_3, chosen_4);
        chosen_6 = result_7;
    }
    chosen_6
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A71510` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_8006ced0_80a71510(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_29E8u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        call2(0x8006_CED0, (stack + 0x1C) as u32, this as u32);
        let global = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, (stack + 8) as u32, (stack + 0x1C) as u32);
        let result_5 = call4(0x8019_7F00, global, 0x1E0, (stack + 8) as u32, 0);
        chosen = result_5;
    } else {
        call2(0x8006_CED0, (stack + 0x10) as u32, this as u32);
        let global_2 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (stack + 0x10) as u32);
        let result_8 = call4(0x8019_7F00, global_2, 0x15F, stack as u32, 0);
        chosen = result_8;
    }
    chosen
}

/// Calls `0x80A715E0`.
///
/// # Original (untabled)
/// - Address: `0x80A71A80` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80a715e0_80a71a80(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_DBA4usize));
    write_f32(this + 0x10C, global);
    let result = call1(platform::rel(0x80A7_15E0usize), this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A71A90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a71a90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A71D50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a71d50() {
}

/// Stores 2 fields, starting at `+0x10C`.
///
/// # Original (untabled)
/// - Address: `0x80A71F10` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_10c_80a71f10(this: usize) {
    let global = read_f32(platform::rel(0x80B2_DB68usize));
    write_f32(this + 0x10C, global);
    write_u32(this + 0x944, 0x4B);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A71F30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a71f30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A721E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a721e0() {
}

/// Writes fixed values, starting at `+0x940`.
///
/// # Original (untabled)
/// - Address: `0x80A723C0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_940_80a723c0(this: usize) {
    write_u32(this + 0x940, 0);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A723E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a723e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A725F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a725f0() {
}

/// Calls `0x80A70DA0`.
///
/// # Original (untabled)
/// - Address: `0x80A727C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a70da0_80a727c0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A7_0DA0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x260`.
///
/// # Original (untabled)
/// - Address: `0x80A727D0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_260_80a727d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x260) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls the virtual method in slot `+0x260`.
///
/// # Original (untabled)
/// - Address: `0x80A727E0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_260_80a727e0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x260) as usize;
    let result = call1(method, this as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A727F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a727f0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A72800` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80097ea0_80a72800(this: usize, arg4: u32, arg5: u32) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x224) as usize;
    call1(method, this as u32);
    call3(0x8009_7EA0, this as u32, arg4, arg5);
    0
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80A72870` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80a72870(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    0
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A728A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80a728a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A728B0` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_802dca98_80a728b0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call4(0x802D_CA98, (this + 0x948) as u32, platform::rel(0x80A0_0200u32), 0xC, 5);
        if ((this + 0x544) as u32) != 0 {
            if ((this + 0x7F4) as u32) != 0 {
                write_u32(this + 0x7F4, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x7F4) as u32, 0x8032_9958);
                if ((this + 0x7F4) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x7F4) as u32, 0);
                }
            }
            if ((this + 0x7BC) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x7BC) as u32, 0);
            }
            if ((this + 0x544) as u32) != 0 {
                write_u32(this + 0x544, 0x8031_58D8);
                call2(0x8008_C380, (this + 0x608) as u32, 0x8031_58D8);
                call1(0x8008_C380, (this + 0x6AC) as u32);
                call2(0x8008_C260, (this + 0x6AC) as u32, 0xFFFF_FFFF);
                call2(0x8008_C260, (this + 0x608) as u32, 0xFFFF_FFFF);
                if ((this + 0x58C) as u32) != 0 {
                    call2(0x8016_8D80, (this + 0x58C) as u32, 0);
                }
                call2(0x8016_9D20, (this + 0x54C) as u32, 0xFFFF_FFFF);
            }
        }
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A72F80` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a73060_80a72f80(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A7_3060usize), field_30);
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
/// - Address: `0x80A731D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a731d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A732B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a732b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A732C0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80064da0_80a732c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_DBC0usize));
    let field_320 = read_f32(this + 0x320);
    write_f32(stack, field_320);
    let field_324 = read_f32(this + 0x324);
    write_f32(stack + 4, field_324);
    let field_318 = read_f32(this + 0x318);
    write_f32(stack + 8, (f64::from(global) * f64::from(field_318)) as f32);
    let field_31c = read_f32(this + 0x31C);
    write_f32(stack + 0xC, (f64::from(global) * f64::from(field_31c)) as f32);
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x8006_4DA0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call(this as u32, (this + 0xAC) as u32, stack as u32, field_349, global);
    if result != 0 {
        call1(0x8016_2510, this as u32);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73340` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80a73340(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A733A0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn create_80a733a0() -> u32 {
    let result = call1(0x8016_28C0, 0x748);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_B878u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_B878u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        call2(0x8008_C200, result.wrapping_add(0x5D8), platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x68C) as usize, 0);
        write_u32(result.wrapping_add(0x690) as usize, 0xFFFF_FFFF);
        write_u32(result.wrapping_add(0x740) as usize, 0);
    }
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73450` (`d_enemiesNP`), 376 bytes.
pub unsafe fn step_through_80a735d0_80a73450(this: usize) -> u32 {
    call1(platform::rel(0x80A7_35D0usize), this as u32);
    write_u32(this + 0x5BC, 1);
    write_u32(this + 0x5C0, 0xFFFF_8000);
    write_u32(this + 0x5C4, 0x8000);
    write_u32(this + 0x5C8, 0);
    write_u32(this + 0x5CC, 0);
    write_u32(this + 0x5D0, 0x0001_0000);
    write_u32(this + 0x5D4, 0x0001_0000);
    call6(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0x5BC) as u32, 0, (this + 0x5CC) as u32, 0x0001_0000);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_DBE4u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x5D8) as u32, this as u32, platform::rel(0x80B2_DC08u32));
    call1(0x8008_C330, (this + 0x5D8) as u32);
    write_u32(this + 0x4FC, 2);
    write_u8(this + 0x36D, 0);
    let result_7 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x80B2_DC44usize));
    let global_2 = read_f32(platform::rel(0x80B2_DC48usize));
    let global_3 = read_f32(platform::rel(0x80B2_DC4Cusize));
    let field_7fbd3e5c = read_u16(((result_7.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u8(this + 0x348, result_7 as u8);
    write_u8(this + 0x688, result_7 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_u32(this + 0x510, 2);
    write_f32(this + 0x6D4, field_ac);
    write_f32(this + 0x6D8, field_b0);
    write_f32(this + 0x6DC, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    let method_call = platform::guest_fn!(0x800B_2EE0, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_8 = method_call(2, 0x8042_C1A4, global_2, global, field_b4, field_b0, field_ac);
    write_u32(this + 0x680, result_8.wrapping_add(1));
    call1(platform::rel(0x80A7_39C0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_2D28u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A736C0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80a74140_80a736c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_6c0 = read_f32(this + 0x6C0);
    let field_b0 = read_f32(this + 0xB0);
    let field_690 = read_u32(this + 0x690);
    let global = read_f32(platform::rel(0x80B2_DC50usize));
    let field_6bc = read_f32(this + 0x6BC);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fadds(f64::from(global), f64::from(fsubs(f64::from(field_6c0), f64::from(field_b0)))));
    write_f32(this + 0x164, fsubs(f64::from(field_6bc), f64::from(field_ac)));
    if (field_690 as i32) > 0 {
        write_u32(this + 0x690, field_690.wrapping_sub(1));
        if field_690.wrapping_sub(1) == 0 {
            let method_call = platform::guest_fn!(platform::rel(0x80A7_4140usize), fn(u32, f32, f32, f32) -> u32);
            method_call(this as u32, field_6bc, fadds(f64::from(global), f64::from(fsubs(f64::from(field_6c0), f64::from(field_b0)))), fsubs(f64::from(field_6c0), f64::from(field_b0)));
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73760` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8008c2c0_80a73760(arg3: u32, arg4: u32) -> u32 {
    if arg4 == 2 {
        call1(0x8008_C2C0, arg3.wrapping_add(0x5D8));
    }
    let result_2 = call2(0x8009_5480, arg3, arg4);
    result_2
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A738F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a738f0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A73920` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a73920() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73930` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a74140_80a73930(this: usize) -> u32 {
    let field_690 = read_u32(this + 0x690);
    if (field_690 as i32) > 0 {
        call1(platform::rel(0x80A7_4140usize), this as u32);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    call1(method, this as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73AA0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800964a0_80a73aa0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(arg5 + 4);
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result == 0 {
        let result_2 = call3(0x8009_5C20, arg3, arg4, arg5 as u32);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if result == 1 {
            let global = read_f32(platform::rel(0x80B2_DC48usize));
            write_f32(stack, global);
            write_f32(stack + 4, global);
            let result_3 = call5(0x800A_0EA0, arg3, field_4, stack as u32, 0x8035_7BB4, 1);
            chosen_2 = result_3;
        } else {
            let chosen_3: u32;
            if result == 3 {
                let result_4 = call3(0x800A_1190, arg3, field_4, 1);
                chosen_3 = result_4;
            } else {
                chosen_3 = result;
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
/// - Address: `0x80A73BF0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80064a30_80a73bf0(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, arg4 as u32, this as u32, 0);
    let chosen: u32;
    if result != 0 {
        let field_ac = read_f32(this + 0xAC);
        let field_d0 = read_f32(this + 0xD0);
        let field_ac_2 = read_f32(arg4 + 0xAC);
        let field_d0_2 = read_f32(arg4 + 0xD0);
        let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
        let result_2 = method_call(result, fadds(f64::from(field_ac_2), f64::from(field_d0_2)), fadds(f64::from(field_ac), f64::from(field_d0)), field_ac);
        write_u8(this + 0x348, result_2 as u8);
        let field_7fbd3e5c = read_u16(((result_2.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7fbd3e5c as u16);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A73C90` (`d_enemiesNP`), 388 bytes.
pub unsafe fn step_through_80064a30_80a73c90(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x20C) as usize;
    call2(method, this as u32, (object_4 + 0xAC) as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x158) as usize;
    call1(method_2, this as u32);
    let global = read_u32(platform::rel(0x80B2_DC58usize));
    let global_2 = read_u32(platform::rel(0x80B2_DC5Cusize));
    let global_3 = read_u32(platform::rel(0x80B2_DC60usize));
    let global_4 = read_u32(platform::rel(0x80B2_DC64usize));
    let global_5 = read_u32(platform::rel(0x80B2_DC68usize));
    let global_6 = read_u32(platform::rel(0x80B2_DC6Cusize));
    let global_7 = read_u32(platform::rel(0x80B2_DC70usize));
    let global_8 = read_u32(platform::rel(0x80B2_DC74usize));
    write_u32(stack, global);
    let field_7fbd3e50 = read_f32(((((result & 0xFF).rotate_left(2)) & 0x3FC).wrapping_sub(0x7FBD_3E50)) as usize);
    write_u32(stack + 4, global_2);
    let global_9 = read_f32(0x8042_C2D4);
    write_u32(stack + 8, global_3);
    let global_10 = read_f32(0x8042_C2D8);
    write_u32(stack + 0xC, global_4);
    let global_11 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_f32(stack, field_7fbd3e50);
    write_f32(stack + 4, global_9);
    write_f32(stack + 8, global_10);
    write_f32(stack + 0xC, global_11);
    let method_call = platform::guest_fn!(0x8009_F5F0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result_4 = method_call(object_4 as u32, 0x8043_0000, 0x8043_0000, 0x8043_0000, 0x8042_C1B0, global_8, global_7, global_6, global_10, global_9, field_7fbd3e50);
    let result_5 = call2(0x8009_F710, (this + 0x510) as u32, result_4);
    let object_60_3 = read_u32(object_4 + 0x60) as usize;
    write_u32(stack + 0x14, result_5);
    let method_3 = read_u32(object_60_3 + 0x6C) as usize;
    write_u8(stack + 0x1C, (result & 0xFF) as u8);
    let result_6 = call1(method_3, object_4 as u32);
    let field_0 = u32::from(read_u8(result_6 as usize));
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let local_10 = read_f32(stack + 8);
    let local_14 = read_f32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_8);
    write_f32(this + 0x418, local_c);
    write_f32(this + 0x41C, local_10);
    write_f32(this + 0x420, local_14);
    write_u32(this + 0x424, local_18);
    write_u32(this + 0x428, local_1c);
    write_u32(this + 0x42C, local_20);
    write_u8(this + 0x430, ((result & 0xFF) & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u8(stack + 0x1D, field_0 as u8);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A741B0` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_800b8700_80a741b0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_DC8Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_DC88usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_7f4d2380 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_DC80u32))) as usize);
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B2_DC90usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_DC94usize));
    write_u32(stack + 0x24, 0);
    let global_5 = read_f32(platform::rel(0x80B2_DC48usize));
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack + 0xC, fadds(f64::from(field_ac), f64::from(field_7f4d2380)));
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 0x1001);
    write_f32(stack + 0x1C, fadds(f64::from(field_ac), f64::from(field_7f4d2380)));
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global_3);
    write_f32(stack + 0x30, global_4);
    write_f32(stack + 0x34, global_5);
    write_f32(stack + 0x38, global_5);
    write_f32(stack + 0x3C, global_5);
    write_f32(stack + 0x40, global_5);
    write_f32(stack + 0x44, global_5);
    write_f32(stack + 0x48, global_5);
    write_f32(stack + 0x4C, global_5);
    write_f32(stack + 0x50, global_5);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_DBC8u32), global_4, global_3, global, fadds(f64::from(field_ac), f64::from(field_7f4d2380)), fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80A74570`.
///
/// # Original (untabled)
/// - Address: `0x80A742E0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_80a74570_80a742e0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_DC48usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A7_4570usize), fn(u32, u32, u32, f32) -> u32);
    let result = method_call(arg3, platform::rel(0x80B4_B7D8u32), 0, global);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A74300` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_virtual_80a74300(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        let object_4 = read_u32(arg5 + 4) as usize;
        let global = read_f32(platform::rel(0x80B2_DC48usize));
        let field_e8 = read_f32(object_4 + 0xE8);
        if field_e8 >= global {
            write_u8(this + 0x480, 0);
        } else {
            write_u8(this + 0x480, 1);
        }
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x6C) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
        let result = method_call(object_4 as u32, platform::rel(0x80B3_0000u32), object_4 as u32, field_e8);
        let field_0 = u32::from(read_u8(result as usize));
        write_u32(this + 0x4B4, field_0 as i8 as u32);
        write_u32(this + 0x740, 0);
        write_u32(this + 0x68C, 0);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call3(method_2, this as u32, 0x8035_8004, field_0 as i8 as u32);
    }
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A743B0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a743b0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_2D28u32));
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A743D0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn step_through_80097c40_80a743d0(arg3: u32) -> u32 {
    call1(0x8009_7C40, arg3);
    let result_2 = call1(platform::rel(0x80A7_3ED0usize), arg3);
    let chosen: u32;
    if result_2 != 0 {
        let result_3 = call1(0x8016_2510, result_2);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Writes fixed values, starting at `+0x688`.
///
/// # Original (untabled)
/// - Address: `0x80A746B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_688_80a746b0(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80B2_DC48usize));
    if field_e8 >= global {
        write_u8(this + 0x688, 0);
        return field_e8;
    }
    write_u8(this + 0x688, 1);
    field_e8
}

/// Stores 3 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80A74880` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_348_80a74880(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_DC48usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A748B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a748b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A74AB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a74ab0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A74C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a74c90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A74CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a74ca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A74E10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a74e10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A74FB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a74fb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A75200` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a75200() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A75350` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a75350() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A75510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a75510() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A75590` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a74570_80a75590(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_DC48usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A7_4570usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B4_B870u32), 0, global);
    write_u16(this + 0x100, 0x31C7);
    let result_2 = call1(0x800A_1470, this as u32);
    result_2
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80A755E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80a755e0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A755F0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80a755f0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A75640` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80a74570_80a75640(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_DC48usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A7_4570usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B4_B870u32), 0, global);
    let result_2 = call1(0x800A_16A0, arg3);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A75690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a75690(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A756A0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80a756a0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A756F0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn step_through_80a737b0_80a756f0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A7_37B0usize), arg3);
    call1(platform::rel(0x80A7_39C0usize), arg3);
    let result_3 = call1(platform::rel(0x80A7_3A50usize), arg3);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A75730` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c330_80a75730(arg3: u32) -> u32 {
    call1(0x8008_C330, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x5D8));
    result_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A75770` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_8008c260_80a75770(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x5D8), 0xFFFF_FFFF);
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

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A76170` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a76250_80a76170(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A7_6250usize), field_30);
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
/// - Address: `0x80A763C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a763c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A76560` (`d_enemiesNP`), 92 bytes.
pub unsafe fn destroy_80a76560(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x802D_7B20, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A765C0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn create_80a765c0() -> u32 {
    let result = call1(0x8016_28C0, 0x8B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_C090u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_C090u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F4));
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x614) as usize, platform::rel(0x80B4_C310u32));
        call2(0x8007_F7A0, result.wrapping_add(0x754), platform::rel(0x80B4_C310u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A766D0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn create_80a766d0() -> u32 {
    let result = call1(0x8016_28C0, 0x8B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_C090u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_C090u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F4));
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x614) as usize, platform::rel(0x80B4_C310u32));
        call2(0x8007_F7A0, result.wrapping_add(0x754), platform::rel(0x80B4_C310u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A767E0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn create_80a767e0() -> u32 {
    let result = call1(0x8016_28C0, 0x8B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_C090u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_C090u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F4));
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x614) as usize, platform::rel(0x80B4_C310u32));
        call2(0x8007_F7A0, result.wrapping_add(0x754), platform::rel(0x80B4_C310u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A768F0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn create_80a768f0() -> u32 {
    let result = call1(0x8016_28C0, 0x8B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_C090u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_C090u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F4));
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x614) as usize, platform::rel(0x80B4_C310u32));
        call2(0x8007_F7A0, result.wrapping_add(0x754), platform::rel(0x80B4_C310u32));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A76A00` (`d_enemiesNP`), 260 bytes.
pub unsafe fn create_80a76a00() -> u32 {
    let result = call1(0x8016_28C0, 0x8B0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_C090u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_C090u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5EC) as usize, 0);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F4));
        write_u32(result.wrapping_add(0x5E8) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x610) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x614));
        write_u32(result.wrapping_add(0x614) as usize, platform::rel(0x80B4_C310u32));
        call2(0x8007_F7A0, result.wrapping_add(0x754), platform::rel(0x80B4_C310u32));
    }
    result
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80A77190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80a77190(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80A771A0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80a771a0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x754));
    1
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A778D0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn set_ec_80a778d0(this: usize) {
    let field_888 = read_u32(this + 0x888);
    if field_888 == 0 {
        return;
    }
    let global = read_f32(platform::rel(0x80B2_DDA4usize));
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A77F40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a77f40() {
}

/// Writes fixed values, starting at `+0x868`.
///
/// # Original (untabled)
/// - Address: `0x80A781C0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_868_80a781c0(this: usize) {
    write_u32(this + 0x868, 2);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A781D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a781d0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A781E0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_slot_d4_80a781e0(this: usize) -> u32 {
    let field_868 = read_u32(this + 0x868);
    if field_868 != 0 {
        write_u32(this + 0x868, field_868.wrapping_sub(1));
    }
    let field_868_2 = read_u32(this + 0x868);
    if field_868_2 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_2EA8u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A78340` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a78340() {
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80A785C0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_500_80a785c0(this: usize) {
    write_u16(this + 0x500, 8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A785D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a785d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A786E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a786e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A786F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a786f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A78740` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a78740() {
}

/// Calls `0x80064D10`.
///
/// # Original (untabled)
/// - Address: `0x80A78750` (`d_enemiesNP`), 52 bytes.
pub unsafe fn call_80064d10_80a78750(this: usize) -> u32 {
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_35c & field_4) | (field_358 & field_0) != 0 {
        return this as u32;
    }
    let result = call4(0x8006_4D10, this as u32, 1, field_358, field_35c);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80A78790` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_8006d090_80a78790(this: usize) -> u32 {
    let field_888 = read_u32(this + 0x888);
    if field_888 == 0 {
        return this as u32;
    }
    let result = call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_DD40u32), 0, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A787C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a787c0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A78BE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a78be0() -> u32 {
    0
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A78BF0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8007f810_80a78bf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x754), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x614) != 0 {
            if arg3.wrapping_add(0x614) != 0 {
                call2(0x802D_7B20, arg3.wrapping_add(0x614), 0);
            }
        }
        call2(0x8016_5E70, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A78CB0` (`d_enemiesNP`), 1576 bytes.
pub unsafe fn step_through_8015f7c0_80a78cb0() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_C3E0usize));
    let global_2 = read_u32(platform::rel(0x80B4_C3E4usize));
    let global_3 = read_u32(platform::rel(0x80B4_C3E8usize));
    let global_4 = read_u32(platform::rel(0x80B4_C3ECusize));
    let global_5 = read_u32(platform::rel(0x80B4_C3F0usize));
    let global_6 = read_u32(platform::rel(0x80B4_C3F4usize));
    let global_7 = read_u32(platform::rel(0x80B4_C3F8usize));
    let global_8 = read_u32(platform::rel(0x80B4_C3FCusize));
    let global_9 = read_u32(platform::rel(0x80B4_C400usize));
    write_u32(stack + 0xFC, global);
    write_u32(stack + 0x100, global_2);
    write_u32(stack + 0x104, global_3);
    write_u32(stack + 0x108, global_4);
    write_u32(stack + 0x10C, global_5);
    write_u32(stack + 0x110, global_6);
    write_u32(stack + 0x114, global_7);
    write_u32(stack + 0x118, global_8);
    write_u32(stack + 0x11C, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2E28u32), platform::rel(0x80B4_C500u32), platform::rel(0x80B4_C3F8u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_2E28usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2E34usize), local_11c);
    write_u32(platform::rel(0x80B7_2E38usize), local_120);
    write_u32(platform::rel(0x80B7_2E3Cusize), local_124);
    write_u32(platform::rel(0x80B7_2E40usize), local_110);
    write_u32(platform::rel(0x80B7_2E44usize), local_114);
    write_u32(platform::rel(0x80B7_2E48usize), local_118);
    write_u32(platform::rel(0x80B7_2E4Cusize), local_104);
    write_u32(platform::rel(0x80B7_2E50usize), local_108);
    write_u32(platform::rel(0x80B7_2E54usize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2E28u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2E18u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B4_C404usize));
    let global_11 = read_u32(platform::rel(0x80B4_C408usize));
    let global_12 = read_u32(platform::rel(0x80B4_C40Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_C410usize));
    let global_14 = read_u32(platform::rel(0x80B4_C414usize));
    let global_15 = read_u32(platform::rel(0x80B4_C418usize));
    let global_16 = read_u32(platform::rel(0x80B4_C41Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_C420usize));
    let global_18 = read_u32(platform::rel(0x80B4_C424usize));
    write_u32(stack + 0xD8, global_10);
    write_u32(stack + 0xDC, global_11);
    write_u32(stack + 0xE0, global_12);
    write_u32(stack + 0xE4, global_13);
    write_u32(stack + 0xE8, global_14);
    write_u32(stack + 0xEC, global_15);
    write_u32(stack + 0xF0, global_16);
    write_u32(stack + 0xF4, global_17);
    write_u32(stack + 0xF8, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2E68u32), platform::rel(0x80B4_C51Cu32), platform::rel(0x80B4_C41Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_2E68usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2E74usize), local_f8);
    write_u32(platform::rel(0x80B7_2E78usize), local_fc);
    write_u32(platform::rel(0x80B7_2E7Cusize), local_100);
    write_u32(platform::rel(0x80B7_2E80usize), local_ec);
    write_u32(platform::rel(0x80B7_2E84usize), local_f0);
    write_u32(platform::rel(0x80B7_2E88usize), local_f4);
    write_u32(platform::rel(0x80B7_2E8Cusize), local_e0);
    write_u32(platform::rel(0x80B7_2E90usize), local_e4);
    write_u32(platform::rel(0x80B7_2E94usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2E68u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2E58u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B4_C428usize));
    let global_20 = read_u32(platform::rel(0x80B4_C42Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_C430usize));
    let global_22 = read_u32(platform::rel(0x80B4_C434usize));
    let global_23 = read_u32(platform::rel(0x80B4_C438usize));
    let global_24 = read_u32(platform::rel(0x80B4_C43Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_C440usize));
    let global_26 = read_u32(platform::rel(0x80B4_C444usize));
    let global_27 = read_u32(platform::rel(0x80B4_C448usize));
    write_u32(stack + 0xB4, global_19);
    write_u32(stack + 0xB8, global_20);
    write_u32(stack + 0xBC, global_21);
    write_u32(stack + 0xC0, global_22);
    write_u32(stack + 0xC4, global_23);
    write_u32(stack + 0xC8, global_24);
    write_u32(stack + 0xCC, global_25);
    write_u32(stack + 0xD0, global_26);
    write_u32(stack + 0xD4, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2EA8u32), platform::rel(0x80B4_C540u32), platform::rel(0x80B4_C440u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_2EA8usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2EB4usize), local_d4);
    write_u32(platform::rel(0x80B7_2EB8usize), local_d8);
    write_u32(platform::rel(0x80B7_2EBCusize), local_dc);
    write_u32(platform::rel(0x80B7_2EC0usize), local_c8);
    write_u32(platform::rel(0x80B7_2EC4usize), local_cc);
    write_u32(platform::rel(0x80B7_2EC8usize), local_d0);
    write_u32(platform::rel(0x80B7_2ECCusize), local_bc);
    write_u32(platform::rel(0x80B7_2ED0usize), local_c0);
    write_u32(platform::rel(0x80B7_2ED4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2EA8u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2E98u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B4_C44Cusize));
    let global_29 = read_u32(platform::rel(0x80B4_C450usize));
    let global_30 = read_u32(platform::rel(0x80B4_C454usize));
    let global_31 = read_u32(platform::rel(0x80B4_C458usize));
    let global_32 = read_u32(platform::rel(0x80B4_C45Cusize));
    let global_33 = read_u32(platform::rel(0x80B4_C460usize));
    let global_34 = read_u32(platform::rel(0x80B4_C464usize));
    let global_35 = read_u32(platform::rel(0x80B4_C468usize));
    let global_36 = read_u32(platform::rel(0x80B4_C46Cusize));
    write_u32(stack + 0x90, global_28);
    write_u32(stack + 0x94, global_29);
    write_u32(stack + 0x98, global_30);
    write_u32(stack + 0x9C, global_31);
    write_u32(stack + 0xA0, global_32);
    write_u32(stack + 0xA4, global_33);
    write_u32(stack + 0xA8, global_34);
    write_u32(stack + 0xAC, global_35);
    write_u32(stack + 0xB0, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2EE8u32), platform::rel(0x80B4_C560u32), platform::rel(0x80B4_C464u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_2EE8usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2EF4usize), local_b0);
    write_u32(platform::rel(0x80B7_2EF8usize), local_b4);
    write_u32(platform::rel(0x80B7_2EFCusize), local_b8);
    write_u32(platform::rel(0x80B7_2F00usize), local_a4);
    write_u32(platform::rel(0x80B7_2F04usize), local_a8);
    write_u32(platform::rel(0x80B7_2F08usize), local_ac);
    write_u32(platform::rel(0x80B7_2F0Cusize), local_98);
    write_u32(platform::rel(0x80B7_2F10usize), local_9c);
    write_u32(platform::rel(0x80B7_2F14usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2EE8u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2ED8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B4_C470usize));
    let global_38 = read_u32(platform::rel(0x80B4_C474usize));
    let global_39 = read_u32(platform::rel(0x80B4_C478usize));
    let global_40 = read_u32(platform::rel(0x80B4_C47Cusize));
    let global_41 = read_u32(platform::rel(0x80B4_C480usize));
    let global_42 = read_u32(platform::rel(0x80B4_C484usize));
    let global_43 = read_u32(platform::rel(0x80B4_C488usize));
    let global_44 = read_u32(platform::rel(0x80B4_C48Cusize));
    let global_45 = read_u32(platform::rel(0x80B4_C490usize));
    write_u32(stack + 0x6C, global_37);
    write_u32(stack + 0x70, global_38);
    write_u32(stack + 0x74, global_39);
    write_u32(stack + 0x78, global_40);
    write_u32(stack + 0x7C, global_41);
    write_u32(stack + 0x80, global_42);
    write_u32(stack + 0x84, global_43);
    write_u32(stack + 0x88, global_44);
    write_u32(stack + 0x8C, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2F28u32), platform::rel(0x80B4_C580u32), platform::rel(0x80B4_C488u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_2F28usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2F34usize), local_8c);
    write_u32(platform::rel(0x80B7_2F38usize), local_90);
    write_u32(platform::rel(0x80B7_2F3Cusize), local_94);
    write_u32(platform::rel(0x80B7_2F40usize), local_80);
    write_u32(platform::rel(0x80B7_2F44usize), local_84);
    write_u32(platform::rel(0x80B7_2F48usize), local_88);
    write_u32(platform::rel(0x80B7_2F4Cusize), local_74);
    write_u32(platform::rel(0x80B7_2F50usize), local_78);
    write_u32(platform::rel(0x80B7_2F54usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2F28u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2F18u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B4_C494usize));
    let global_47 = read_u32(platform::rel(0x80B4_C498usize));
    let global_48 = read_u32(platform::rel(0x80B4_C49Cusize));
    let global_49 = read_u32(platform::rel(0x80B4_C4A0usize));
    let global_50 = read_u32(platform::rel(0x80B4_C4A4usize));
    let global_51 = read_u32(platform::rel(0x80B4_C4A8usize));
    let global_52 = read_u32(platform::rel(0x80B4_C4ACusize));
    let global_53 = read_u32(platform::rel(0x80B4_C4B0usize));
    let global_54 = read_u32(platform::rel(0x80B4_C4B4usize));
    write_u32(stack + 0x48, global_46);
    write_u32(stack + 0x4C, global_47);
    write_u32(stack + 0x50, global_48);
    write_u32(stack + 0x54, global_49);
    write_u32(stack + 0x58, global_50);
    write_u32(stack + 0x5C, global_51);
    write_u32(stack + 0x60, global_52);
    write_u32(stack + 0x64, global_53);
    write_u32(stack + 0x68, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2F68u32), platform::rel(0x80B4_C5A0u32), platform::rel(0x80B4_C4ACu32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_2F68usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2F74usize), local_68);
    write_u32(platform::rel(0x80B7_2F78usize), local_6c);
    write_u32(platform::rel(0x80B7_2F7Cusize), local_70);
    write_u32(platform::rel(0x80B7_2F80usize), local_5c);
    write_u32(platform::rel(0x80B7_2F84usize), local_60);
    write_u32(platform::rel(0x80B7_2F88usize), local_64);
    write_u32(platform::rel(0x80B7_2F8Cusize), local_50);
    write_u32(platform::rel(0x80B7_2F90usize), local_54);
    write_u32(platform::rel(0x80B7_2F94usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2F68u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2F58u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B4_C4B8usize));
    let global_56 = read_u32(platform::rel(0x80B4_C4BCusize));
    let global_57 = read_u32(platform::rel(0x80B4_C4C0usize));
    let global_58 = read_u32(platform::rel(0x80B4_C4C4usize));
    let global_59 = read_u32(platform::rel(0x80B4_C4C8usize));
    let global_60 = read_u32(platform::rel(0x80B4_C4CCusize));
    let global_61 = read_u32(platform::rel(0x80B4_C4D0usize));
    let global_62 = read_u32(platform::rel(0x80B4_C4D4usize));
    let global_63 = read_u32(platform::rel(0x80B4_C4D8usize));
    write_u32(stack + 0x24, global_55);
    write_u32(stack + 0x28, global_56);
    write_u32(stack + 0x2C, global_57);
    write_u32(stack + 0x30, global_58);
    write_u32(stack + 0x34, global_59);
    write_u32(stack + 0x38, global_60);
    write_u32(stack + 0x3C, global_61);
    write_u32(stack + 0x40, global_62);
    write_u32(stack + 0x44, global_63);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2FA8u32), platform::rel(0x80B4_C5C0u32), platform::rel(0x80B4_C4D0u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_2FA8usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2FB4usize), local_44);
    write_u32(platform::rel(0x80B7_2FB8usize), local_48);
    write_u32(platform::rel(0x80B7_2FBCusize), local_4c);
    write_u32(platform::rel(0x80B7_2FC0usize), local_38);
    write_u32(platform::rel(0x80B7_2FC4usize), local_3c);
    write_u32(platform::rel(0x80B7_2FC8usize), local_40);
    write_u32(platform::rel(0x80B7_2FCCusize), local_2c);
    write_u32(platform::rel(0x80B7_2FD0usize), local_30);
    write_u32(platform::rel(0x80B7_2FD4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2FA8u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2F98u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B4_C4DCusize));
    let global_65 = read_u32(platform::rel(0x80B4_C4E0usize));
    let global_66 = read_u32(platform::rel(0x80B4_C4E4usize));
    let global_67 = read_u32(platform::rel(0x80B4_C4E8usize));
    let global_68 = read_u32(platform::rel(0x80B4_C4ECusize));
    let global_69 = read_u32(platform::rel(0x80B4_C4F0usize));
    let global_70 = read_u32(platform::rel(0x80B4_C4F4usize));
    let global_71 = read_u32(platform::rel(0x80B4_C4F8usize));
    let global_72 = read_u32(platform::rel(0x80B4_C4FCusize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_2FE8u32), platform::rel(0x80B4_C5E0u32), platform::rel(0x80B4_C4F4u32), global_71, global_70, global_69, global_68, global_67);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_2FE8usize), platform::rel(0x80B4_C5FCu32));
    write_u32(platform::rel(0x80B7_2FF4usize), local_20);
    write_u32(platform::rel(0x80B7_2FF8usize), local_24);
    write_u32(platform::rel(0x80B7_2FFCusize), local_28);
    write_u32(platform::rel(0x80B7_3000usize), local_14);
    write_u32(platform::rel(0x80B7_3004usize), local_18);
    write_u32(platform::rel(0x80B7_3008usize), local_1c);
    write_u32(platform::rel(0x80B7_300Cusize), global_64);
    write_u32(platform::rel(0x80B7_3010usize), local_c);
    write_u32(platform::rel(0x80B7_3014usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B7_2FE8u32), platform::rel(0x80A7_92E0u32), platform::rel(0x80B7_2FD8u32), local_c, global_64, local_1c, local_18, local_14);
    result_16
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A79340` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a79340(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A793D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a793d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A795D0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a795d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A79980` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80096300_80a79980(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let field_432 = u32::from(read_u8(object_4 + 0x432));
    let chosen: u32;
    if field_432 != 0 {
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        chosen = this as u32;
    } else {
        let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
        let chosen_2: u32;
        if field_38c == 3 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0xE4) as usize;
            let result = call3(method, object_4 as u32, this as u32, arg4 as u32);
            if result != 0 {
                let field_a1_2 = u32::from(read_u8(this + 0xA1));
                write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
                return result;
            }
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xF4) as usize;
            let result_2 = call3(method_2, object_4 as u32, this as u32, arg4 as u32);
            chosen_2 = result_2;
        } else {
            let chosen_3: u32;
            if field_38c == 1 {
                let field_b0 = read_f32(object_4 + 0xB0);
                let method_call = platform::guest_fn!(0x8009_6300, fn(u32, f32) -> u32);
                let result_3 = method_call(this as u32, field_b0);
                if result_3 != 0 {
                    return result_3;
                }
                let object_60_3 = read_u32(object_4 + 0x60) as usize;
                let method_3 = read_u32(object_60_3 + 0xE8) as usize;
                let result_4 = call3(method_3, object_4 as u32, this as u32, arg4 as u32);
                if result_4 != 0 {
                    let field_18 = read_u32(this + 0x18);
                    write_u32(object_4 + 0x434, field_18);
                    let field_a1_3 = u32::from(read_u8(this + 0xA1));
                    write_u8(this + 0xA1, (field_a1_3 | 2) as u8);
                    return result_4;
                }
                let field_70 = read_f32(this + 0x70);
                let method_call = platform::guest_fn!(platform::rel(0x80A7_9810usize), fn(u32, u32, f32) -> u32);
                let result_5 = method_call(this as u32, arg4 as u32, field_70);
                if result_5 != 0 {
                    let field_a1_4 = u32::from(read_u8(this + 0xA1));
                    write_u8(this + 0xA1, (field_a1_4 | 2) as u8);
                    return result_5;
                }
                let object_60_4 = read_u32(object_4_2 + 0x60) as usize;
                let method_4 = read_u32(object_60_4 + 0x6C) as usize;
                let result_6 = call1(method_4, object_4_2 as u32);
                let field_0 = u32::from(read_u8(result_6 as usize));
                if field_0 >= 4 {
                    return result_6;
                }
                let field_504 = u32::from(read_u16((((object_4 as u32).wrapping_add(field_0 << 1)).wrapping_add(0x504)) as usize));
                if field_504 != 0 {
                    return (object_4 as u32).wrapping_add(field_0 << 1);
                }
                write_u16((((object_4 as u32).wrapping_add(field_0 << 1)).wrapping_add(0x504)) as usize, 5);
                let object_60_5 = read_u32(object_4 + 0x60) as usize;
                let method_5 = read_u32(object_60_5 + 0xF8) as usize;
                let result_7 = call3(method_5, object_4 as u32, this as u32, arg4 as u32);
                chosen_3 = result_7;
            } else {
                let chosen_4: u32;
                if field_38c != 2 {
                    let object_60_6 = read_u32(object_4 + 0x60) as usize;
                    let method_6 = read_u32(object_60_6 + 0xF0) as usize;
                    let result_8 = call3(method_6, object_4 as u32, this as u32, arg4 as u32);
                    if result_8 != 0 {
                        let field_18_2 = read_u32(this + 0x18);
                        write_u32(object_4 + 0x434, field_18_2);
                        let field_a1_5 = u32::from(read_u8(this + 0xA1));
                        write_u8(this + 0xA1, (field_a1_5 | 2) as u8);
                    }
                    chosen_4 = result_8;
                } else {
                    chosen_4 = this as u32;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7AFC0` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_8006a4b0_80a7afc0(arg3: u32, arg4: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call1(0x8006_A4B0, stack as u32);
    call4(0x8019_8C30, global, 0x283, stack as u32, 0);
    let field_0 = read_f32(arg4);
    write_f32(stack + 8, field_0);
    let global_2 = read_f32(platform::rel(0x80B2_E118usize));
    let field_4 = read_f32(arg4 + 4);
    write_f32(stack + 0xC, field_4);
    write_f32(stack + 0x10, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_AEF0usize), fn(u32, f32) -> u32);
    let result_3 = method_call(arg3, field_4);
    let chosen: u32;
    if result_3 != 0 {
        call5(0x8016_C890, platform::rel(0x80B4_C87Cu32), 0, (stack + 8) as u32, 0, 0);
        let field_0_2 = read_f32(arg4);
        let global_3 = read_u32(0x8042_9DD0);
        let field_4_2 = read_f32(arg4 + 4);
        let method_call = platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32) -> u32);
        let result_5 = method_call(global_3, 0x15, field_0_2, field_4_2);
        chosen = result_5;
    } else {
        call5(0x8016_C890, platform::rel(0x80B4_C890u32), 0, (stack + 8) as u32, 0, 0);
        let field_0_3 = read_f32(arg4);
        let global_4 = read_u32(0x8042_9DD0);
        let field_4_3 = read_f32(arg4 + 4);
        let method_call = platform::guest_fn!(0x8007_8410, fn(u32, u32, f32, f32) -> u32);
        let result_7 = method_call(global_4, 0x17, field_0_3, field_4_3);
        chosen = result_7;
    }
    chosen
}

/// Stores 8 fields, starting at `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80A7B340` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_1c_80a7b340(this: usize) {
    let global = read_f32(platform::rel(0x80B2_DE20usize));
    write_f32(this + 0x1C, global);
    write_f32(this + 0x20, global);
    write_f32(this + 0x24, global);
    write_f32(this + 0x28, global);
    write_f32(this + 0x2C, global);
    write_f32(this + 0x30, global);
    write_f32(this + 0x34, global);
    write_f32(this + 0x38, global);
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7B3F0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_800b86f0_80a7b3f0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E148usize));
    write_f32(this + 0xB4, global);
    call4(0x800B_86F0, (this + 0x484) as u32, 0, 1, 1);
    call1(platform::rel(0x80A7_9B60usize), this as u32);
    let global_2 = read_f32(platform::rel(0x80B2_DE20usize));
    let global_3 = read_f32(platform::rel(0x80B2_DDF4usize));
    let global_4 = read_f32(platform::rel(0x80B2_DDF0usize));
    let global_5 = read_f32(platform::rel(0x80B2_DE28usize));
    let global_6 = read_f32(platform::rel(0x80B2_E14Cusize));
    let global_7 = read_f32(platform::rel(0x80B2_E0B4usize));
    let global_8 = read_f32(platform::rel(0x80B2_E150usize));
    let global_9 = read_f32(platform::rel(0x80B2_E144usize));
    write_f32(this + 0xDC, global_4);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_5);
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_6);
    write_f32(this + 0xFC, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_9);
    write_u8(this + 0x36D, 0);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_ADA0usize), fn(u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, global_8, global_7, global_6, global_2, global_5, global_4, global_3);
    call2(0x8016_A000, (this + 0x544) as u32, (this + 0xE74) as u32);
    let global_10 = read_f32(platform::rel(0x80B2_DE20usize));
    let global_11 = read_f32(platform::rel(0x80B2_DE28usize));
    write_f32(this + 0x6A0, global_10);
    write_f32(this + 0x6A4, global_10);
    write_f32(this + 0x6A8, global_10);
    write_f32(this + 0x6AC, global_11);
    write_f32(this + 0x6B0, global_11);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_9EC0usize), fn(u32, f32) -> u32);
    method_call(this as u32, global_10);
    call1(platform::rel(0x80A7_9FC0usize), this as u32);
    call1(platform::rel(0x80A7_9610usize), (this + 0xE64) as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0xE9A, 0);
    write_u8(this + 0xEA9, 0xA);
    write_u8(this + 0xEAA, 0xA);
    write_u8(this + 0xEA5, (((field_4 >> 4) & 1).wrapping_add(1)) as u8);
    write_u8(this + 0xEA6, (((field_4 >> 4) & 1).wrapping_add(1)) as u8);
    call3(platform::rel(0x80A7_9DF0usize), this as u32, 0xA, (field_4 >> 4) & 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_3028u32));
    call1(platform::rel(0x80A7_A600usize), this as u32);
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7B550` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80064f50_80a7b550(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result != 0 {
        call1(platform::rel(0x80A7_A7A0usize), this as u32);
        call1(platform::rel(0x80A7_A810usize), this as u32);
    } else {
        let global = read_f32(platform::rel(0x80B2_DDF0usize));
        let global_2 = read_f32(platform::rel(0x80B2_DDF4usize));
        let global_3 = read_f32(platform::rel(0x80B2_DE28usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global_2);
        write_f32(this + 0xE4, global_3);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, global, global_2);
        let field_ea0 = u32::from(read_u8(this + 0xEA0));
        if field_ea0 != 0 {
            if field_ea0.wrapping_sub(1) == 0 {
                write_u16(this + 0xE90, 0);
            } else {
                let field_e90 = read_u16(this + 0xE90) as i16 as u32;
                let field_e92 = read_u16(this + 0xE92) as i16 as u32;
                write_u16(this + 0xE90, field_e90.wrapping_add(field_e92) as u16);
            }
            write_u8(this + 0xEA0, field_ea0.wrapping_sub(1) as u8);
            call2(platform::rel(0x80A7_ADA0usize), this as u32, field_ea0.wrapping_sub(1));
        }
        let field_e9f = u32::from(read_u8(this + 0xE9F));
        if field_e9f != 0 {
            write_u8(this + 0xE9F, field_e9f.wrapping_sub(1) as u8);
        }
        call1(platform::rel(0x80A7_A600usize), this as u32);
        write_u8(this + 0xE9A, 0);
        call1(platform::rel(0x80A7_A7A0usize), this as u32);
        call1(platform::rel(0x80A7_A810usize), this as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A7B650` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a7b650(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Calls `0x80A7A030`.
///
/// # Original (untabled)
/// - Address: `0x80A7B6B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a7a030_80a7b6b0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A7_A030usize), arg3);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7B6C0` (`d_enemiesNP`), 256 bytes.
pub unsafe fn step_through_800964a0_80a7b6c0(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if ((this + 0x148) as u32) == arg4 {
        let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        if result == 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0xE0) as usize;
            let result_2 = call1(method, object_4 as u32);
            if result_2 != 0 {
                let result_3 = call2(platform::rel(0x80A7_9750usize), arg4, arg5 as u32);
                return result_3;
            }
            let result_4 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
            return result_4;
        }
        if result == 1 {
            let field_ec = read_f32(this + 0xEC);
            let field_e8 = read_f32(this + 0xE8);
            write_f32(stack, field_e8);
            write_f32(stack + 4, field_ec);
            let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
            let result_5 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8);
            return result_5;
        }
        if result != 3 {
            return result;
        }
        let result_6 = call3(0x800A_1190, this as u32, object_4 as u32, 1);
        chosen = result_6;
    } else {
        let result_7 = call1(0x8009_5C20, this as u32);
        chosen = result_7;
    }
    chosen
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A7B880` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a7b880() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A7B890` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a7b890() -> u32 {
    0
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A7B8A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_118_80a7b8a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    let result = call1(method, this as u32);
    result
}

/// Calls `0x800A0150`.
///
/// # Original (untabled)
/// - Address: `0x80A7B8B0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_800a0150_80a7b8b0(arg3: u32, arg4: u32) -> u32 {
    if arg3.wrapping_add(0x148) == arg4 {
        let result = call1(0x800A_0150, arg3);
        return result;
    }
    0
}

/// Calls `0x8009FCC0`.
///
/// # Original (untabled)
/// - Address: `0x80A7B8D0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_8009fcc0_80a7b8d0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg3.wrapping_add(0x148) == arg4 {
        call4(0x8009_FCC0, arg3, arg4, arg5, 0);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7BA10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ba10() {
}

/// Calls `0x800A0700`.
///
/// # Original (untabled)
/// - Address: `0x80A7BA20` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800a0700_80a7ba20(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let chosen: u32;
    if arg3.wrapping_add(0x148) == arg4 {
        call4(0x800A_0700, arg3, arg4, arg5, 0);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7BA60` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_800a08d0_80a7ba60(arg3: u32, arg4: u32) -> u32 {
    if arg3.wrapping_add(0x148) == arg4 {
        call1(0x800A_08D0, arg3);
    } else {
        call1(0x8009_7E50, arg3);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7BAA0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_virtual_80a7baa0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_8004);
    (((0u32.wrapping_sub(result_2) | result_2) >> 31).leading_zeros()) >> 5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7BBE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7bbe0() {
}

/// Stores to `+0xEA6`.
///
/// # Original (untabled)
/// - Address: `0x80A7BEB0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn set_ea6_80a7beb0(this: usize) {
    let field_ea5 = u32::from(read_u8(this + 0xEA5));
    write_u8(this + 0xEA6, field_ea5 as u8);
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7C480` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80a7b370_80a7c480(this: usize) -> u32 {
    call1(platform::rel(0x80A7_B370usize), this as u32);
    call2(platform::rel(0x80A7_9720usize), (this + 0xE64) as u32, 1);
    call3(platform::rel(0x80A7_9CC0usize), this as u32, 1, 0);
    let result_4 = call1(0x800A_1470, this as u32);
    write_u16(this + 0x102, 0);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7C4E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7c4e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7C5E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7c5e0() {
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80A7C5F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80a7c5f0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7C6C0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80a7b370_80a7c6c0(this: usize) -> u32 {
    call1(platform::rel(0x80A7_B370usize), this as u32);
    call2(platform::rel(0x80A7_9720usize), (this + 0xE64) as u32, 0);
    write_u8(this + 0xE9D, 1);
    call3(platform::rel(0x80A7_9CC0usize), this as u32, 1, 0);
    let result_4 = call1(0x800A_16A0, this as u32);
    write_u16(this + 0x102, 0);
    result_4
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A7C720` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a7c720(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7CA50` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_802dca98_80a7ca50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xD1C), 0x8008_C260, 0xA4, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x6B4), 0x8008_C260, 0xA4, 0xA);
        call4(0x802D_CA98, arg3.wrapping_add(0x688), platform::rel(0x80A0_0200u32), 0xC, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x628), platform::rel(0x80A0_0200u32), 0xC, 8);
        call2(0x8016_76A0, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7CB50` (`d_enemiesNP`), 1056 bytes.
pub unsafe fn step_through_8015f7c0_80a7cb50() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_CB80usize));
    let global_2 = read_u32(platform::rel(0x80B4_CB84usize));
    let global_3 = read_u32(platform::rel(0x80B4_CB88usize));
    let global_4 = read_u32(platform::rel(0x80B4_CB8Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_CB90usize));
    let global_6 = read_u32(platform::rel(0x80B4_CB94usize));
    let global_7 = read_u32(platform::rel(0x80B4_CB98usize));
    let global_8 = read_u32(platform::rel(0x80B4_CB9Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_CBA0usize));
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
    method_call(platform::rel(0x80B7_3028u32), platform::rel(0x80B4_CC34u32), platform::rel(0x80B4_CB98u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_3028usize), platform::rel(0x80B4_CD18u32));
    write_u32(platform::rel(0x80B7_3034usize), local_b0);
    write_u32(platform::rel(0x80B7_3038usize), local_b4);
    write_u32(platform::rel(0x80B7_303Cusize), local_b8);
    write_u32(platform::rel(0x80B7_3040usize), local_a4);
    write_u32(platform::rel(0x80B7_3044usize), local_a8);
    write_u32(platform::rel(0x80B7_3048usize), local_ac);
    write_u32(platform::rel(0x80B7_304Cusize), local_98);
    write_u32(platform::rel(0x80B7_3050usize), local_9c);
    write_u32(platform::rel(0x80B7_3054usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3028u32), platform::rel(0x80A7_CF70u32), platform::rel(0x80B7_3018u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80B4_CBA4usize));
    let global_11 = read_u32(platform::rel(0x80B4_CBA8usize));
    let global_12 = read_u32(platform::rel(0x80B4_CBACusize));
    let global_13 = read_u32(platform::rel(0x80B4_CBB0usize));
    let global_14 = read_u32(platform::rel(0x80B4_CBB4usize));
    let global_15 = read_u32(platform::rel(0x80B4_CBB8usize));
    let global_16 = read_u32(platform::rel(0x80B4_CBBCusize));
    let global_17 = read_u32(platform::rel(0x80B4_CBC0usize));
    let global_18 = read_u32(platform::rel(0x80B4_CBC4usize));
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
    method_call(platform::rel(0x80B7_3068u32), platform::rel(0x80B4_CC54u32), platform::rel(0x80B4_CBBCu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_3068usize), platform::rel(0x80B4_CD18u32));
    write_u32(platform::rel(0x80B7_3074usize), local_8c);
    write_u32(platform::rel(0x80B7_3078usize), local_90);
    write_u32(platform::rel(0x80B7_307Cusize), local_94);
    write_u32(platform::rel(0x80B7_3080usize), local_80);
    write_u32(platform::rel(0x80B7_3084usize), local_84);
    write_u32(platform::rel(0x80B7_3088usize), local_88);
    write_u32(platform::rel(0x80B7_308Cusize), local_74);
    write_u32(platform::rel(0x80B7_3090usize), local_78);
    write_u32(platform::rel(0x80B7_3094usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3068u32), platform::rel(0x80A7_CF70u32), platform::rel(0x80B7_3058u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80B4_CBC8usize));
    let global_20 = read_u32(platform::rel(0x80B4_CBCCusize));
    let global_21 = read_u32(platform::rel(0x80B4_CBD0usize));
    let global_22 = read_u32(platform::rel(0x80B4_CBD4usize));
    let global_23 = read_u32(platform::rel(0x80B4_CBD8usize));
    let global_24 = read_u32(platform::rel(0x80B4_CBDCusize));
    let global_25 = read_u32(platform::rel(0x80B4_CBE0usize));
    let global_26 = read_u32(platform::rel(0x80B4_CBE4usize));
    let global_27 = read_u32(platform::rel(0x80B4_CBE8usize));
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_D040usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B4_CBE0u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_30A4u32), platform::rel(0x80B4_CC74u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_30B0usize), local_68);
    write_u32(platform::rel(0x80B7_30B4usize), local_6c);
    write_u32(platform::rel(0x80B7_30B8usize), local_70);
    write_u32(platform::rel(0x80B7_30BCusize), local_5c);
    write_u32(platform::rel(0x80B7_30C0usize), local_60);
    write_u32(platform::rel(0x80B7_30C4usize), local_64);
    write_u32(platform::rel(0x80B7_30C8usize), local_50);
    write_u32(platform::rel(0x80B7_30CCusize), local_54);
    write_u32(platform::rel(0x80B7_30D0usize), local_58);
    write_u32(platform::rel(0x80B7_30A4usize), platform::rel(0x80B4_CCE4u32));
    write_u32(platform::rel(0x80B7_30D4usize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_30A4u32), platform::rel(0x80A7_CFD0u32), platform::rel(0x80B7_3098u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80B4_CBECusize));
    let global_29 = read_u32(platform::rel(0x80B4_CBF0usize));
    let global_30 = read_u32(platform::rel(0x80B4_CBF4usize));
    let global_31 = read_u32(platform::rel(0x80B4_CBF8usize));
    let global_32 = read_u32(platform::rel(0x80B4_CBFCusize));
    let global_33 = read_u32(platform::rel(0x80B4_CC00usize));
    let global_34 = read_u32(platform::rel(0x80B4_CC04usize));
    let global_35 = read_u32(platform::rel(0x80B4_CC08usize));
    let global_36 = read_u32(platform::rel(0x80B4_CC0Cusize));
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
    method_call(platform::rel(0x80B7_30E8u32), platform::rel(0x80B4_CC98u32), platform::rel(0x80B4_CC04u32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_30E8usize), platform::rel(0x80B4_CD18u32));
    write_u32(platform::rel(0x80B7_30F4usize), local_44);
    write_u32(platform::rel(0x80B7_30F8usize), local_48);
    write_u32(platform::rel(0x80B7_30FCusize), local_4c);
    write_u32(platform::rel(0x80B7_3100usize), local_38);
    write_u32(platform::rel(0x80B7_3104usize), local_3c);
    write_u32(platform::rel(0x80B7_3108usize), local_40);
    write_u32(platform::rel(0x80B7_310Cusize), local_2c);
    write_u32(platform::rel(0x80B7_3110usize), local_30);
    write_u32(platform::rel(0x80B7_3114usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_30E8u32), platform::rel(0x80A7_CF70u32), platform::rel(0x80B7_30D8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80B4_CC10usize));
    let global_38 = read_u32(platform::rel(0x80B4_CC14usize));
    let global_39 = read_u32(platform::rel(0x80B4_CC18usize));
    let global_40 = read_u32(platform::rel(0x80B4_CC1Cusize));
    let global_41 = read_u32(platform::rel(0x80B4_CC20usize));
    let global_42 = read_u32(platform::rel(0x80B4_CC24usize));
    let global_43 = read_u32(platform::rel(0x80B4_CC28usize));
    let global_44 = read_u32(platform::rel(0x80B4_CC2Cusize));
    let global_45 = read_u32(platform::rel(0x80B4_CC30usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80A7_D030usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B4_CC28u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_3124u32), platform::rel(0x80B4_CCC0u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3130usize), local_20);
    write_u32(platform::rel(0x80B7_3134usize), local_24);
    write_u32(platform::rel(0x80B7_3138usize), local_28);
    write_u32(platform::rel(0x80B7_313Cusize), local_14);
    write_u32(platform::rel(0x80B7_3140usize), local_18);
    write_u32(platform::rel(0x80B7_3144usize), local_1c);
    write_u32(platform::rel(0x80B7_3148usize), local_8);
    write_u32(platform::rel(0x80B7_314Cusize), local_c);
    write_u32(platform::rel(0x80B7_3150usize), local_10);
    write_u32(platform::rel(0x80B7_3124usize), platform::rel(0x80B4_CCE4u32));
    write_u32(platform::rel(0x80B7_3154usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_3124u32), platform::rel(0x80A7_CFD0u32), platform::rel(0x80B7_3118u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7D050` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a7d130_80a7d050(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A7_D130usize), field_30);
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
/// - Address: `0x80A7D2A0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a7d2a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A7D450` (`d_enemiesNP`), 160 bytes.
pub unsafe fn test_state_80a7d450(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_E18Cusize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let global_2 = read_f32(platform::rel(0x80B2_E188usize));
    let field_31c = read_f32(this + 0x31C);
    let field_318 = read_f32(this + 0x318);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    if (fadds(f64::from(field_b0), f64::from((f64::from(global_2) * f64::from(field_31c)) as f32))) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)) {
        return 0;
    }
    let field_ac = read_f32(this + 0xAC);
    if fadds(f64::from(field_ac), f64::from(field_318)) < field_38 {
        return 0;
    }
    ((u32::from(fsubs(f64::from(field_ac), f64::from(field_318)) > fadds(f64::from(field_38), f64::from(field_40)))).leading_zeros()) >> 5
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A7D4F0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80a7d4f0(this: usize) -> f32 {
    let field_714 = u32::from(read_u8(this + 0x714));
    let global = read_f32(platform::rel(0x80B2_E198usize));
    let field_7f4d1e70 = read_f32(((field_714 << 2).wrapping_add(platform::rel(0x80B2_E190u32))) as usize);
    write_f32(this + 0xE8, field_7f4d1e70);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4d1e70
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80A7D520` (`d_enemiesNP`), 68 bytes.
pub unsafe fn call_800b2ee0_80a7d520(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 8);
    let field_7f4d1e60 = read_u32(((result << 2).wrapping_add(platform::rel(0x80B2_E1A0u32))) as usize);
    write_u32(this + 0x6E0, field_7f4d1e60);
    result
}

/// Calls `0x800A0A30`.
///
/// # Original (untabled)
/// - Address: `0x80A7D570` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_800a0a30_80a7d570(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x76 {
        let field_3dc = read_u32(object_4 + 0x3DC);
        let field_0 = read_u32(this);
        if field_3dc == field_0 {
            return 1;
        }
        chosen = field_3dc;
    } else {
        chosen = object_4 as u32;
    }
    let result = call4(0x800A_0A30, this as u32, arg4, arg5 as u32, chosen);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7D610` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80070cb0_80a7d610(this: usize) -> u32 {
    let field_84c = read_u32(this + 0x84C);
    write_u32(this + 0x84C, field_84c.wrapping_sub(1));
    let chosen: u32;
    if (field_84c.wrapping_sub(1) as i32) > 0 {
        write_u32(this + 0x6F0, 2);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, 0x8035_2BF4);
        chosen = result;
    } else {
        let result_2 = call2(0x8007_0CB0, (this + 0x1EC) as u32, field_84c);
        let chosen_2: u32;
        if result_2 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            call2(method_2, this as u32, platform::rel(0x80B7_3178u32));
            let result_4 = call1(0x800B_2EE0, 3);
            write_u32(this + 0x84C, result_4.wrapping_add(2));
            chosen_2 = result_4;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7D750` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7d750() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A7D8F0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn get_0_80a7d8f0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_E1D0usize));
    global
}

/// Calls `0x80A7D5A0`.
///
/// # Original (untabled)
/// - Address: `0x80A7D900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a7d5a0_80a7d900(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A7_D5A0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7D910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7d910() {
}

/// Writes fixed values, starting at `+0x6E4`.
///
/// # Original (untabled)
/// - Address: `0x80A7D920` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_6e4_80a7d920(this: usize) {
    write_u32(this + 0x6E4, 0x28);
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80A7D930` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_800b2ee0_80a7d930(this: usize) -> u32 {
    let result = call1(0x800B_2EE0, 0x32);
    write_u32(this + 0x6DC, result.wrapping_add(0x32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7D970` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7d970() {
}

/// Returns 3.
///
/// # Original (untabled)
/// - Address: `0x80A7D980` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_3_80a7d980() -> u32 {
    3
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7D990` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80a7d990(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x724) as u32) != 0 {
                write_u32(this + 0x724, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x724) as u32, 0x8032_9958);
                if ((this + 0x724) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x724) as u32, 0);
                }
            }
            call2(0x8016_6A70, (this + 0x5C0) as u32, 0xFFFF_FFFF);
            if ((this + 0x584) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x584) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
            call2(0x8009_5130, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7DA60` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80a7da60() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_D0B8usize));
    let global_2 = read_u32(platform::rel(0x80B4_D0C4usize));
    let global_3 = read_u32(platform::rel(0x80B4_D0BCusize));
    let global_4 = read_u32(platform::rel(0x80B4_D0C0usize));
    let global_5 = read_u32(platform::rel(0x80B4_D0C8usize));
    let global_6 = read_u32(platform::rel(0x80B4_D0CCusize));
    let global_7 = read_u32(platform::rel(0x80B4_D0D0usize));
    let global_8 = read_u32(platform::rel(0x80B4_D0D4usize));
    let global_9 = read_u32(platform::rel(0x80B4_D0D8usize));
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
    method_call(platform::rel(0x80B7_3178u32), platform::rel(0x80B4_D0DCu32), platform::rel(0x80B4_D0D0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3178usize), platform::rel(0x80B4_D100u32));
    write_u32(platform::rel(0x80B7_3184usize), local_20);
    write_u32(platform::rel(0x80B7_3188usize), local_24);
    write_u32(platform::rel(0x80B7_318Cusize), local_28);
    write_u32(platform::rel(0x80B7_3190usize), local_14);
    write_u32(platform::rel(0x80B7_3194usize), local_18);
    write_u32(platform::rel(0x80B7_3198usize), local_1c);
    write_u32(platform::rel(0x80B7_319Cusize), local_8);
    write_u32(platform::rel(0x80B7_31A0usize), local_c);
    write_u32(platform::rel(0x80B7_31A4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_3178u32), platform::rel(0x80A7_DB70u32), platform::rel(0x80B7_3168u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7DBD0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a7dbd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A7DC60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a7dc60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7DDB0` (`d_enemiesNP`), 456 bytes.
pub unsafe fn step_through_80a7e720_80a7ddb0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x5EC, 0);
    write_u32(this + 0x610, field_4 & 0xF);
    write_u32(this + 0x614, field_4 >> 28);
    if field_4 >> 28 == 0 {
        write_u32(this + 0x618, 0);
        call3(platform::rel(0x80A7_E720usize), this as u32, 0, field_4);
        write_u16(this + 0x500, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_31B8u32));
    } else {
        write_u32(this + 0x618, (field_4 >> 24) & 0xF);
        call3(platform::rel(0x80A7_E3B0usize), this as u32, field_4 & 0xF, field_4);
        let field_618 = read_u32(this + 0x618);
        if field_618 == 0 {
            let global = read_f32(platform::rel(0x80B2_E248usize));
            write_f32(this + 0xDC, global);
            write_f32(this + 0xE0, global);
            write_f32(this + 0xE4, global);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            call2(method_2, this as u32, platform::rel(0x80B7_32F8u32));
        } else {
            let global_2 = read_f32(platform::rel(0x80B2_E24Cusize));
            write_f32(this + 0xDC, global_2);
            write_f32(this + 0xE0, global_2);
            write_f32(this + 0xE4, global_2);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0xD4) as usize;
            call2(method_3, this as u32, platform::rel(0x80B7_32B8u32));
        }
        let field_610 = read_u32(this + 0x610);
        let global_3 = read_f32(platform::rel(0x80B2_E250usize));
        write_f32(this + 0x318, global_3);
        write_f32(this + 0x31C, global_3);
        if field_610 == 0 {
            call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_E200u32));
            let global_4 = read_f32(platform::rel(0x80B2_E254usize));
            let global_5 = read_f32(platform::rel(0x80B2_E258usize));
            let global_6 = read_f32(platform::rel(0x80B2_E25Cusize));
            let global_7 = read_f32(platform::rel(0x80B2_E248usize));
            write_u8(this + 0x1E6, 3);
            write_f32(this + 0x188, global_4);
            write_f32(this + 0x18C, global_5);
            write_f32(this + 0x190, global_6);
            write_f32(this + 0x194, global_7);
            let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E1E8u32), 0, 0, global_6, global_5, global_4);
        } else {
            call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_E224u32));
            let global_8 = read_f32(platform::rel(0x80B2_E254usize));
            let global_9 = read_f32(platform::rel(0x80B2_E258usize));
            let global_10 = read_f32(platform::rel(0x80B2_E25Cusize));
            let global_11 = read_f32(platform::rel(0x80B2_E248usize));
            write_u8(this + 0x1E6, 3);
            write_f32(this + 0x188, global_8);
            write_f32(this + 0x18C, global_9);
            write_f32(this + 0x190, global_10);
            write_f32(this + 0x194, global_11);
            let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E1F4u32), 0, 0, global_10, global_9, global_8);
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7DF80` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_80064f50_80a7df80(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_614 = read_u32(this + 0x614);
    if field_614 != 0 {
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0 + 0x14) as usize;
        call1(method_2, (this + 0x5C0) as u32);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7DFF0` (`d_enemiesNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80a7dff0(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_614 = read_u32(this + 0x614);
    if field_614 != 0 {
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
        let field_608 = read_f32(this + 0x608);
        write_f32(stack + 0x14, fadds(f64::from(field_ac), f64::from(field_608)));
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
        call2(0x8016_A170, (this + 0x548) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x548) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x548) as u32, 0);
        call3(0x8016_8180, (this + 0x548) as u32, 1, (stack + 0x20) as u32);
        let local_54 = read_f32(stack + 0x4C);
        let local_44 = read_f32(stack + 0x3C);
        let local_34 = read_f32(stack + 0x2C);
        write_f32(this + 0x5FC, local_34);
        write_f32(this + 0x600, local_44);
        write_f32(this + 0x604, local_54);
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x14) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
        method_call((this + 0x548) as u32, local_44, local_54);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A7E130` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a7e130() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7E140` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_virtual_80a7e140(this: usize, arg4: u32) -> u32 {
    if arg4 != 1 {
        return this as u32;
    }
    let field_614 = read_u32(this + 0x614);
    if field_614 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method, this as u32, platform::rel(0x80B7_3278u32));
        return result;
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, platform::rel(0x80B7_3378u32));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7E210` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_virtual_80a7e210(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let chosen: u32;
    if (object_4 as u32) != 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, object_4 as u32);
        let chosen_2: u32;
        if result == 0 {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x3F4) as usize;
            let result_2 = call3(method_2, object_4 as u32, arg3, 0);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = arg3;
    }
    chosen
}

/// Calls `0x80A7E190`.
///
/// # Original (untabled)
/// - Address: `0x80A7E290` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80a7e190_80a7e290(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A7_E190usize), arg3, arg5);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7E2C0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn step_through_80a7e780_80a7e2c0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_8 = u32::from(read_u16(object_4 + 8));
    let chosen: u32;
    if field_8 == 0x1A2 {
        call4(platform::rel(0x80A7_E780usize), arg3, arg4, arg5 as u32, object_4 as u32);
        chosen = 1;
    } else {
        let result_2 = call4(0x800A_0700, arg3, arg4, arg5 as u32, object_4 as u32);
        chosen = result_2;
    }
    chosen
}

/// Calls `0x80A7E190`.
///
/// # Original (untabled)
/// - Address: `0x80A7E300` (`d_enemiesNP`), 40 bytes.
pub unsafe fn forward_to_80a7e190_80a7e300(arg3: u32, _arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A7_E190usize), arg3, arg5);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7E330` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80a7e330(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    if (object_4 as u32) != 0 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, object_4 as u32);
        if result != 0 {
            return 1;
        }
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x3F4) as usize;
        call3(method_2, object_4 as u32, arg3, 0);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7E8C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7e8c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7E8D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7e8d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7E9A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7e9a0() {
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80A7EA20` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_500_80a7ea20(this: usize) {
    write_u16(this + 0x500, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EA30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ea30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EAB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7eab0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EAC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7eac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EAD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ead0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EAE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7eae0() {
}

/// Stores 7 fields, starting at `+0x16C`.
///
/// # Original (untabled)
/// - Address: `0x80A7EAF0` (`d_enemiesNP`), 104 bytes.
pub unsafe fn copy_into_16c_80a7eaf0(this: usize) -> f32 {
    let field_610 = read_u32(this + 0x610);
    let chosen: f32;
    let chosen_2: f32;
    let chosen_3: f32;
    if field_610 == 0 {
        let global = read_f32(platform::rel(0x80B2_E208usize));
        let global_2 = read_f32(platform::rel(0x80B2_E20Cusize));
        let global_3 = read_f32(platform::rel(0x80B2_E204usize));
        chosen = global;
        chosen_2 = global_2;
        chosen_3 = global_3;
    } else {
        let global_4 = read_f32(platform::rel(0x80B2_E22Cusize));
        let global_5 = read_f32(platform::rel(0x80B2_E230usize));
        let global_6 = read_f32(platform::rel(0x80B2_E228usize));
        chosen = global_4;
        chosen_2 = global_5;
        chosen_3 = global_6;
    }
    let global_7 = read_f32(platform::rel(0x80B2_E254usize));
    let global_8 = read_f32(platform::rel(0x80B2_E258usize));
    let global_9 = read_f32(platform::rel(0x80B2_E25Cusize));
    let global_10 = read_f32(platform::rel(0x80B2_E248usize));
    write_f32(this + 0x16C, chosen);
    write_f32(this + 0x170, chosen_2);
    write_f32(this + 0x168, chosen_3);
    write_f32(this + 0x188, global_7);
    write_f32(this + 0x18C, global_8);
    write_f32(this + 0x190, global_9);
    write_f32(this + 0x194, global_10);
    global_9
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80A7EC80` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_80a7ec80(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EC90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ec90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7ED00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ed00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7ED10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ed10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7EE10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7ee10() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A7EEA0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a7eea0() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7EEB0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_801676a0_80a7eeb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x588) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7F5D0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a7f5d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A7F660` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a7f660(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7F830` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80a7f930_80a7f830(this: usize) -> u32 {
    call1(platform::rel(0x80A7_F930usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_E2F0usize));
    let global_2 = read_f32(platform::rel(0x80B2_E2F4usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x118, global_2);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_2 = method_call(this as u32, (this + 0xAC) as u32, global);
    write_u8(this + 0x348, result_2 as u8);
    let field_7fbd3e60 = u32::from(read_u8(((result_2 & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32) << 12) as u16);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_E2A0u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E2C8u32), 0, platform::rel(0x80B2_E2D8u32));
    let global_3 = read_f32(platform::rel(0x80B2_E2F8usize));
    let global_4 = read_f32(platform::rel(0x80B2_E2FCusize));
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_4);
    write_f32(this + 0xD8, global_3);
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_4);
    write_u8(this + 0x36D, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_3438u32), global_3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7FAB0` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80a7fab0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A7FB00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a7fb00(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A7FB30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a7fb30() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A7FB40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a7fb40() -> u32 {
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7FD30` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_virtual_80a7fd30(this: usize, arg4: usize) {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_34B8u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_5c = read_f32(arg4 + 0x5C);
        if field_348 == 1 {
            let global = read_f32(platform::rel(0x80B2_E2F8usize));
            if field_5c > global {
                let object_60 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
                method_call(this as u32, platform::rel(0x80B7_34F8u32), field_5c);
                return;
            }
        }
        if field_348 == 0 {
            let global_2 = read_f32(platform::rel(0x80B2_E2F8usize));
            if field_5c < global_2 {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_4 = read_u32(object_60_2 + 0xD4) as usize;
                let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32) -> u32);
                method_call(this as u32, platform::rel(0x80B7_34F8u32), field_5c);
            }
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A7FE00` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_80095c20_80a7fe00(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_650 = read_u32(this + 0x650);
    let chosen: u32;
    if field_650 != 0 {
        let result = call1(0x8009_5C20, this as u32);
        chosen = result;
    } else {
        let field_4 = read_u32(arg5 + 4);
        let result_2 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        let chosen_2: u32;
        if result_2 == 0 {
            let result_3 = call3(0x8009_5C20, this as u32, arg4, arg5 as u32);
            chosen_2 = result_3;
        } else {
            let chosen_3: u32;
            if result_2 == 1 {
                let field_ec = read_f32(this + 0xEC);
                let field_e8 = read_f32(this + 0xE8);
                write_f32(stack, field_e8);
                write_f32(stack + 4, field_ec);
                let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
                let result_4 = method_call(this as u32, field_4, stack as u32, 0x8035_7BB4, 1, field_e8);
                chosen_3 = result_4;
            } else {
                let chosen_4: u32;
                if result_2 == 3 {
                    let result_5 = call3(0x800A_1190, this as u32, field_4, 1);
                    chosen_4 = result_5;
                } else {
                    chosen_4 = result_2;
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
/// - Address: `0x80A7FEE0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80095c80_80a7fee0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let field_650 = read_u32(this + 0x650);
    let chosen: u32;
    if field_650 != 0 {
        let result = call1(0x8009_5C80, this as u32);
        chosen = result;
    } else {
        let field_4 = read_u32(arg5 + 4);
        let result_2 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        let chosen_2: u32;
        if result_2 == 0 {
            let result_3 = call3(0x8009_5C80, this as u32, arg4, arg5 as u32);
            chosen_2 = result_3;
        } else {
            let chosen_3: u32;
            if result_2 == 1 {
                let result_4 = call2(0x800A_0FB0, this as u32, field_4);
                chosen_3 = result_4;
            } else {
                chosen_3 = result_2;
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
/// - Address: `0x80A7FF80` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_80096060_80a7ff80(this: usize, arg4: u32, arg5: usize) -> u32 {
    let result = call1(0x8009_6060, this as u32);
    let chosen: u32;
    if result != 0 {
        chosen = 1;
    } else {
        let field_650 = read_u32(this + 0x650);
        let chosen_2: u32;
        if field_650 == 0 {
            chosen_2 = 0;
        } else {
            let object_4 = read_u32(arg5 + 4) as usize;
            let field_8 = u32::from(read_u16(object_4 + 8));
            let chosen_3: u32;
            if field_8.wrapping_sub(0x6A) <= 1 {
                write_u32(this + 0x650, 0);
                call3(0x8009_7E50, this as u32, arg4, arg5 as u32);
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                call2(method, this as u32, platform::rel(0x80B7_3478u32));
                let field_a1 = u32::from(read_u8(arg5 + 0xA1));
                write_u8(arg5 + 0xA1, (field_a1 | 2) as u8);
                call1(0x8004_0EC0, object_4 as u32);
                chosen_3 = 1;
            } else {
                chosen_3 = 0;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A80060` (`d_enemiesNP`), 484 bytes.
pub unsafe fn step_through_80064a30_80a80060(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_E2E4usize));
    let object_60 = read_u32(arg4 + 0x60) as usize;
    write_f32(stack, global);
    let method = read_u32(object_60 + 0x3F4) as usize;
    write_f32(stack + 4, -global);
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
    let result = method_call(arg4 as u32, this as u32, 0, global);
    let chosen: u32;
    if result != 0 {
        let field_650 = read_u32(this + 0x650);
        let chosen_2: u32;
        let chosen_3: u32;
        if field_650 != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394 + 0x28) as usize;
            let result_2 = call1(method_2, (this + 0x394) as u32);
            let vtable = read_u32(result_2 as usize) as usize;
            let method_3 = read_u32(vtable + 0x14) as usize;
            let result_3 = call2(method_3, result_2, platform::rel(0x80B7_33F8u32));
            let chosen_4: u32;
            if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
                chosen_4 = 0;
            } else {
                chosen_4 = 1;
            }
            chosen_2 = result_3;
            chosen_3 = chosen_4;
        } else {
            chosen_2 = result;
            chosen_3 = 1;
        }
        if chosen_3 != 0 {
            let field_ac = read_f32(this + 0xAC);
            let field_d0 = read_f32(this + 0xD0);
            let field_ac_2 = read_f32(arg4 + 0xAC);
            let field_d0_2 = read_f32(arg4 + 0xD0);
            let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
            let result_4 = method_call(chosen_2, fadds(f64::from(field_ac_2), f64::from(field_d0_2)), fadds(f64::from(field_ac), f64::from(field_d0)), field_ac);
            let field_650_2 = read_u32(this + 0x650);
            write_u8(this + 0x348, result_4 as u8);
            if field_650_2 != 0 {
                let field_7fbd3e60 = u32::from(read_u8(((result_4 & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
                write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32) << 12) as u16);
            } else {
                let field_7fbd3e5c = read_u16(((result_4.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7fbd3e5c as u16);
            }
        }
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_5 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_5 as usize) as usize;
        let method_5 = read_u32(vtable_2 + 0x14) as usize;
        let result_6 = call2(method_5, result_5, platform::rel(0x80B7_34F8u32));
        if (0u32.wrapping_sub(result_6) | result_6) >> 31 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_2 + 0xD4) as usize;
            call2(method_6, this as u32, platform::rel(0x80B7_34B8u32));
        } else {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_3 + 0x28) as usize;
            let result_8 = call1(method_7, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_8 as usize) as usize;
            let method_8 = read_u32(vtable_3 + 0x14) as usize;
            let result_9 = call2(method_8, result_8, platform::rel(0x80B7_34B8u32));
            if (0u32.wrapping_sub(result_9) | result_9) >> 31 != 0 {
                let field_348 = u32::from(read_u8(this + 0x348));
                let local_8 = read_f32(((stack as u32).wrapping_add(field_348 << 2)) as usize);
                write_f32(this + 0xE8, local_8);
            }
        }
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Calls `0x800A0150`.
///
/// # Original (untabled)
/// - Address: `0x80A80250` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_800a0150_80a80250(this: usize) -> u32 {
    let field_650 = read_u32(this + 0x650);
    if field_650 != 0 {
        return 0;
    }
    let result = call1(0x800A_0150, this as u32);
    result
}

/// Calls `0x8009FFD0`.
///
/// # Original (untabled)
/// - Address: `0x80A80270` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_8009ffd0_80a80270(this: usize) -> u32 {
    let field_650 = read_u32(this + 0x650);
    if field_650 != 0 {
        return 0;
    }
    let result = call1(0x8009_FFD0, this as u32);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A80290` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8009f5f0_80a80290(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_u32(0x8042_A050);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let result_2 = call1(0x8009_F5F0, object_4 as u32);
    let global_2 = read_f32(0x8042_CC88);
    let global_3 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global, arg3, result_2, field_0 as i8 as u32, global_2, global_3);
    let global_4 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC));
    call4(0x8019_7F00, global_4, 0x194, stack as u32, 0);
    call2(0x800A_0DC0, arg3, object_4 as u32);
    1
}

/// Calls `0x8009FB50`.
///
/// # Original (untabled)
/// - Address: `0x80A80360` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_8009fb50_80a80360(this: usize) -> u32 {
    let field_650 = read_u32(this + 0x650);
    if field_650 != 0 {
        return 0;
    }
    let result = call1(0x8009_FB50, this as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A80380` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_80097e50_80a80380(this: usize) -> u32 {
    let field_650 = read_u32(this + 0x650);
    if field_650 != 0 {
        write_u32(this + 0x650, 0);
        call1(0x8009_7E50, this as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_3478u32));
    } else {
        call1(0x800A_08D0, this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A80950` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a80950() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A80960` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_80169020_80a80960(this: usize) -> u32 {
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method = read_u32(object_5bc + 0x14) as usize;
    call1(method, (this + 0x5BC) as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x1C) as usize;
    call1(method_2, (this + 0x544) as u32);
    let result_3 = call1(0x8016_9020, (this + 0x584) as u32);
    let chosen: u32;
    if result_3 != 0 {
        let result_4 = call2(0x8006_4D10, this as u32, 1);
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A809D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a809d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A809E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a809e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A80B00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a80b00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A80C50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a80c50() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A80D30` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80a80d30(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_E2F8usize));
    write_f32(this + 0xE8, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A80D50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a80d50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A80F30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a80f30() {
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x80A81140` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_100_80a81140(this: usize) {
    write_u16(this + 0x100, 0);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A81320` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_80a7fb50_80a81320(arg3: u32) -> u32 {
    call1(platform::rel(0x80A7_FB50usize), arg3);
    let result_2 = call1(platform::rel(0x80A7_FCE0usize), arg3);
    result_2
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A81360` (`d_enemiesNP`), 228 bytes.
pub unsafe fn step_through_8016d4b0_80a81360(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x66C) as u32) != 0 {
            write_u32(this + 0x66C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x66C) as u32, 0x8032_9958);
            if ((this + 0x66C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x66C) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x624) as u32, 0xFFFF_FFFF);
        call2(0x8016_5E70, (this + 0x5F4) as u32, 0xFFFF_FFFF);
        if ((this + 0x5BC) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x5BC) as u32, 0);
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

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A81450` (`d_enemiesNP`), 1416 bytes.
pub unsafe fn step_through_8015f7c0_80a81450() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_DA58usize));
    let global_2 = read_u32(platform::rel(0x80B4_DA5Cusize));
    let global_3 = read_u32(platform::rel(0x80B4_DA60usize));
    let global_4 = read_u32(platform::rel(0x80B4_DA64usize));
    let global_5 = read_u32(platform::rel(0x80B4_DA68usize));
    let global_6 = read_u32(platform::rel(0x80B4_DA6Cusize));
    let global_7 = read_u32(platform::rel(0x80B4_DA70usize));
    let global_8 = read_u32(platform::rel(0x80B4_DA74usize));
    let global_9 = read_u32(platform::rel(0x80B4_DA78usize));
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
    method_call(platform::rel(0x80B7_33B8u32), platform::rel(0x80B4_DB54u32), platform::rel(0x80B4_DA70u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_33B8usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_33C4usize), local_f8);
    write_u32(platform::rel(0x80B7_33C8usize), local_fc);
    write_u32(platform::rel(0x80B7_33CCusize), local_100);
    write_u32(platform::rel(0x80B7_33D0usize), local_ec);
    write_u32(platform::rel(0x80B7_33D4usize), local_f0);
    write_u32(platform::rel(0x80B7_33D8usize), local_f4);
    write_u32(platform::rel(0x80B7_33DCusize), local_e0);
    write_u32(platform::rel(0x80B7_33E0usize), local_e4);
    write_u32(platform::rel(0x80B7_33E4usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_33B8u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_33A8u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x80B4_DA7Cusize));
    let global_11 = read_u32(platform::rel(0x80B4_DA80usize));
    let global_12 = read_u32(platform::rel(0x80B4_DA84usize));
    let global_13 = read_u32(platform::rel(0x80B4_DA88usize));
    let global_14 = read_u32(platform::rel(0x80B4_DA8Cusize));
    let global_15 = read_u32(platform::rel(0x80B4_DA90usize));
    let global_16 = read_u32(platform::rel(0x80B4_DA94usize));
    let global_17 = read_u32(platform::rel(0x80B4_DA98usize));
    let global_18 = read_u32(platform::rel(0x80B4_DA9Cusize));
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
    method_call(platform::rel(0x80B7_33F8u32), platform::rel(0x80B4_DB78u32), platform::rel(0x80B4_DA94u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_33F8usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_3404usize), local_d4);
    write_u32(platform::rel(0x80B7_3408usize), local_d8);
    write_u32(platform::rel(0x80B7_340Cusize), local_dc);
    write_u32(platform::rel(0x80B7_3410usize), local_c8);
    write_u32(platform::rel(0x80B7_3414usize), local_cc);
    write_u32(platform::rel(0x80B7_3418usize), local_d0);
    write_u32(platform::rel(0x80B7_341Cusize), local_bc);
    write_u32(platform::rel(0x80B7_3420usize), local_c0);
    write_u32(platform::rel(0x80B7_3424usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_33F8u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_33E8u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x80B4_DAA0usize));
    let global_20 = read_u32(platform::rel(0x80B4_DAA4usize));
    let global_21 = read_u32(platform::rel(0x80B4_DAA8usize));
    let global_22 = read_u32(platform::rel(0x80B4_DAACusize));
    let global_23 = read_u32(platform::rel(0x80B4_DAB0usize));
    let global_24 = read_u32(platform::rel(0x80B4_DAB4usize));
    let global_25 = read_u32(platform::rel(0x80B4_DAB8usize));
    let global_26 = read_u32(platform::rel(0x80B4_DABCusize));
    let global_27 = read_u32(platform::rel(0x80B4_DAC0usize));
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
    method_call(platform::rel(0x80B7_3438u32), platform::rel(0x80B4_DB98u32), platform::rel(0x80B4_DAB8u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_3438usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_3444usize), local_b0);
    write_u32(platform::rel(0x80B7_3448usize), local_b4);
    write_u32(platform::rel(0x80B7_344Cusize), local_b8);
    write_u32(platform::rel(0x80B7_3450usize), local_a4);
    write_u32(platform::rel(0x80B7_3454usize), local_a8);
    write_u32(platform::rel(0x80B7_3458usize), local_ac);
    write_u32(platform::rel(0x80B7_345Cusize), local_98);
    write_u32(platform::rel(0x80B7_3460usize), local_9c);
    write_u32(platform::rel(0x80B7_3464usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3438u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_3428u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x80B4_DAC4usize));
    let global_29 = read_u32(platform::rel(0x80B4_DAC8usize));
    let global_30 = read_u32(platform::rel(0x80B4_DACCusize));
    let global_31 = read_u32(platform::rel(0x80B4_DAD0usize));
    let global_32 = read_u32(platform::rel(0x80B4_DAD4usize));
    let global_33 = read_u32(platform::rel(0x80B4_DAD8usize));
    let global_34 = read_u32(platform::rel(0x80B4_DADCusize));
    let global_35 = read_u32(platform::rel(0x80B4_DAE0usize));
    let global_36 = read_u32(platform::rel(0x80B4_DAE4usize));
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
    method_call(platform::rel(0x80B7_3478u32), platform::rel(0x80B4_DBB8u32), platform::rel(0x80B4_DADCu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_3478usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_3484usize), local_8c);
    write_u32(platform::rel(0x80B7_3488usize), local_90);
    write_u32(platform::rel(0x80B7_348Cusize), local_94);
    write_u32(platform::rel(0x80B7_3490usize), local_80);
    write_u32(platform::rel(0x80B7_3494usize), local_84);
    write_u32(platform::rel(0x80B7_3498usize), local_88);
    write_u32(platform::rel(0x80B7_349Cusize), local_74);
    write_u32(platform::rel(0x80B7_34A0usize), local_78);
    write_u32(platform::rel(0x80B7_34A4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3478u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_3468u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x80B4_DAE8usize));
    let global_38 = read_u32(platform::rel(0x80B4_DAECusize));
    let global_39 = read_u32(platform::rel(0x80B4_DAF0usize));
    let global_40 = read_u32(platform::rel(0x80B4_DAF4usize));
    let global_41 = read_u32(platform::rel(0x80B4_DAF8usize));
    let global_42 = read_u32(platform::rel(0x80B4_DAFCusize));
    let global_43 = read_u32(platform::rel(0x80B4_DB00usize));
    let global_44 = read_u32(platform::rel(0x80B4_DB04usize));
    let global_45 = read_u32(platform::rel(0x80B4_DB08usize));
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
    method_call(platform::rel(0x80B7_34B8u32), platform::rel(0x80B4_DBD8u32), platform::rel(0x80B4_DB00u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_34B8usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_34C4usize), local_68);
    write_u32(platform::rel(0x80B7_34C8usize), local_6c);
    write_u32(platform::rel(0x80B7_34CCusize), local_70);
    write_u32(platform::rel(0x80B7_34D0usize), local_5c);
    write_u32(platform::rel(0x80B7_34D4usize), local_60);
    write_u32(platform::rel(0x80B7_34D8usize), local_64);
    write_u32(platform::rel(0x80B7_34DCusize), local_50);
    write_u32(platform::rel(0x80B7_34E0usize), local_54);
    write_u32(platform::rel(0x80B7_34E4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_34B8u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_34A8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x80B4_DB0Cusize));
    let global_47 = read_u32(platform::rel(0x80B4_DB10usize));
    let global_48 = read_u32(platform::rel(0x80B4_DB14usize));
    let global_49 = read_u32(platform::rel(0x80B4_DB18usize));
    let global_50 = read_u32(platform::rel(0x80B4_DB1Cusize));
    let global_51 = read_u32(platform::rel(0x80B4_DB20usize));
    let global_52 = read_u32(platform::rel(0x80B4_DB24usize));
    let global_53 = read_u32(platform::rel(0x80B4_DB28usize));
    let global_54 = read_u32(platform::rel(0x80B4_DB2Cusize));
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
    method_call(platform::rel(0x80B7_34F8u32), platform::rel(0x80B4_DBFCu32), platform::rel(0x80B4_DB24u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_34F8usize), platform::rel(0x80B4_DC78u32));
    write_u32(platform::rel(0x80B7_3504usize), local_44);
    write_u32(platform::rel(0x80B7_3508usize), local_48);
    write_u32(platform::rel(0x80B7_350Cusize), local_4c);
    write_u32(platform::rel(0x80B7_3510usize), local_38);
    write_u32(platform::rel(0x80B7_3514usize), local_3c);
    write_u32(platform::rel(0x80B7_3518usize), local_40);
    write_u32(platform::rel(0x80B7_351Cusize), local_2c);
    write_u32(platform::rel(0x80B7_3520usize), local_30);
    write_u32(platform::rel(0x80B7_3524usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_34F8u32), platform::rel(0x80A8_19E0u32), platform::rel(0x80B7_34E8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x80B4_DB30usize));
    let global_56 = read_u32(platform::rel(0x80B4_DB34usize));
    let global_57 = read_u32(platform::rel(0x80B4_DB38usize));
    let global_58 = read_u32(platform::rel(0x80B4_DB3Cusize));
    let global_59 = read_u32(platform::rel(0x80B4_DB40usize));
    let global_60 = read_u32(platform::rel(0x80B4_DB44usize));
    let global_61 = read_u32(platform::rel(0x80B4_DB48usize));
    let global_62 = read_u32(platform::rel(0x80B4_DB4Cusize));
    let global_63 = read_u32(platform::rel(0x80B4_DB50usize));
    write_u32(stack, global_55);
    write_u32(stack + 4, global_56);
    write_u32(stack + 8, global_57);
    write_u32(stack + 0xC, global_58);
    write_u32(stack + 0x10, global_59);
    write_u32(stack + 0x14, global_60);
    write_u32(stack + 0x18, global_61);
    write_u32(stack + 0x1C, global_62);
    write_u32(stack + 0x20, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80A8_1AA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80B4_DB48u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80B7_3534u32), platform::rel(0x80B4_DC20u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3540usize), local_20);
    write_u32(platform::rel(0x80B7_3544usize), local_24);
    write_u32(platform::rel(0x80B7_3548usize), local_28);
    write_u32(platform::rel(0x80B7_354Cusize), local_14);
    write_u32(platform::rel(0x80B7_3550usize), local_18);
    write_u32(platform::rel(0x80B7_3554usize), local_1c);
    write_u32(platform::rel(0x80B7_3558usize), local_8);
    write_u32(platform::rel(0x80B7_355Cusize), local_c);
    write_u32(platform::rel(0x80B7_3560usize), local_10);
    write_u32(platform::rel(0x80B7_3534usize), platform::rel(0x80B4_DC44u32));
    write_u32(platform::rel(0x80B7_3564usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B7_3534u32), platform::rel(0x80A8_1A40u32), platform::rel(0x80B7_3528u32), platform::rel(0x80B4_DC44u32), local_c, local_8, local_1c, local_18);
    result_15
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A81AB0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a81b90_80a81ab0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A8_1B90usize), field_30);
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
/// - Address: `0x80A81D00` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a81d00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A82220` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a82220(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A82250` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a82250() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A82260` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a82260() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A82270` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80056cf0_80a82270(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let method = read_u32(object_60 + 0x220) as usize;
    call2(method, this as u32, object_4 as u32);
    let result_2 = call2(0x8005_6CF0, object_4 as u32, 0x3F);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x6C) as usize;
        let result_3 = call1(method_2, object_4 as u32);
        let field_0 = u32::from(read_u8(result_3 as usize));
        let chosen_2: u32;
        if (field_0 as i8 as u32) <= 3 {
            write_u16((((this as u32).wrapping_add((field_0 as i8 as u32) << 1)).wrapping_add(0x504)) as usize, 0x20);
            chosen_2 = (this as u32).wrapping_add((field_0 as i8 as u32) << 1);
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800967A0`.
///
/// # Original (untabled)
/// - Address: `0x80A82360` (`d_enemiesNP`), 268 bytes.
pub unsafe fn call_800967a0_80a82360(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E3A0usize));
    let method_call = platform::guest_fn!(0x8009_67A0, fn(u32, f32) -> u32);
    let result = method_call(arg3, global);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A82370` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80064af0_80a82370(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0xC, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0xE, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, (stack + 0xC) as u32, 1, field_b0, field_ac);
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x14, field_464);
    write_f32(stack + 0x18, field_468);
    write_f32(stack + 0x1C, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, (stack + 0x14) as u32, field_468, field_46c);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let result_9 = call1(platform::rel(0x80A8_2470usize), this as u32);
    result_9
}

/// Stores 6 fields, starting at `+0x11C`.
///
/// # Original (untabled)
/// - Address: `0x80A82CB0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn copy_into_11c_80a82cb0(this: usize) -> f32 {
    let field_5d4 = u32::from(read_u8(this + 0x5D4));
    if field_5d4 != 0 {
        let global = read_f32(platform::rel(0x80B2_E388usize));
        write_f32(this + 0x11C, global);
    } else {
        let global_2 = read_f32(platform::rel(0x80B2_E384usize));
        write_f32(this + 0x11C, global_2);
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_5d5 = u32::from(read_u8(this + 0x5D5));
    let field_7f4d1c88 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_E378u32))) as usize);
    write_f32(this + 0xF4, field_7f4d1c88);
    if field_5d5 == 1 {
        let global_3 = read_f32(platform::rel(0x80B2_E3CCusize));
        write_f32(this + 0xF4, (f64::from(field_7f4d1c88) * f64::from(global_3)) as f32);
    }
    let global_4 = read_f32(platform::rel(0x80B2_E394usize));
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0x5D8, global_4);
    field_7f4d1c88
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A82D20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a82d20() {
}

/// Stores 3 fields, starting at `+0x5D5`.
///
/// # Original (untabled)
/// - Address: `0x80A82EE0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_5d5_80a82ee0(this: usize) {
    let field_f4 = read_f32(this + 0xF4);
    let field_5d5 = u32::from(read_u8(this + 0x5D5));
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x5D5, field_5d5.wrapping_sub(1) as u8);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xF4, -field_f4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A82F10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a82f10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A83070` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a83070() {
}

/// Stores 6 fields, starting at `+0x5C0`.
///
/// # Original (untabled)
/// - Address: `0x80A83160` (`d_enemiesNP`), 120 bytes.
pub unsafe fn copy_into_5c0_80a83160(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(this + 0xE8);
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let global = read_f32(platform::rel(0x80B2_E3ECusize));
    let global_2 = read_f32(platform::rel(0x80B2_E3F4usize));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_E3D8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_E3D8usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x80B2_E3F0usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0x5C0, field_e8);
    let global_5 = read_f32(platform::rel(0x80B2_E3F8usize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0x118, global_2);
    write_f32(this + 0xE8, (f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32);
    write_f32(this + 0x114, global_5);
    write_u32(this + 0x360, 1);
    global_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A831E0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80a831e0(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let global = read_f32(platform::rel(0x80B2_E394usize));
    write_f32(this + 0xE8, field_5c0);
    write_f32(this + 0x118, global);
    write_f32(this + 0x114, global);
    field_5c0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A83350` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80a82bb0_80a83350(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E3E0usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A8_2BB0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B4_DD04u32), 0, global);
    let result_2 = call1(0x800A_16A0, arg3);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A833A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a833a0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A833B0` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_8006cde0_80a833b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    let chosen_2: u32;
    if field_348 == field_459 {
        let field_7f4d1bf4 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_E40Cu32))) as usize) as i16 as u32;
        let global = read_u16(0x8042_C2DC) as i16 as u32;
        chosen = global;
        chosen_2 = 0u32.wrapping_sub(field_7f4d1bf4) as i16 as u32;
    } else {
        let global_2 = read_u16(0x8042_C2DC) as i16 as u32;
        let field_7f4d1bf4_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_E40Cu32))) as usize) as i16 as u32;
        chosen = 0u32.wrapping_sub(global_2) as i16 as u32;
        chosen_2 = field_7f4d1bf4_2;
    }
    let field_45d = u32::from(read_u8(this + 0x45D));
    let chosen_3: u32;
    if field_45d != 0 {
        write_u32(stack + 4, chosen ^ 0x8000_0000);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_E3D8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_E3D8usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_4 = read_f32(0x8042_C1C4);
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_3)) * f64::from(global_4)) as f32));
        let local_14 = read_u32(stack + 0xC);
        chosen_3 = local_14;
    } else {
        chosen_3 = chosen;
    }
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(chosen_3) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(chosen_2) as u16);
    call4(0x8006_CDE0, this as u32, field_100.wrapping_add(chosen_3), chosen_3, chosen_2);
    let result_3 = call1(0x8009_55F0, this as u32);
    result_3
}

/// Calls `0x80A82BB0`.
///
/// # Original (untabled)
/// - Address: `0x80A834B0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn call_80a82bb0_80a834b0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E394usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A8_2BB0usize), fn(u32, u32, u32, f32) -> u32);
    let result = method_call(arg3, platform::rel(0x80B4_E15Cu32), 0, global);
    result
}

/// Calls `0x80A82370`.
///
/// # Original (untabled)
/// - Address: `0x80A834D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a82370_80a834d0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A8_2370usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A834E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a834e0() {
}

/// Calls `0x800A0150`.
///
/// # Original (untabled)
/// - Address: `0x80A834F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a0150_80a834f0(arg3: u32) -> u32 {
    let result = call1(0x800A_0150, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A83500` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a83500() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A83510` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a83510() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A83520` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a83520() -> u32 {
    0
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A83530` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_8016d4b0_80a83530(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x718) as u32) != 0 {
            write_u32(this + 0x718, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x718) as u32, 0x8032_9958);
            if ((this + 0x718) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x718) as u32, 0);
            }
        }
        if ((this + 0x5F0) as u32) != 0 {
            write_u32(this + 0x5F0, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5F0) as u32, 0x8032_9958);
            if ((this + 0x5F0) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5F0) as u32, 0);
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

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A83620` (`d_enemiesNP`), 1040 bytes.
pub unsafe fn step_through_8015f7c0_80a83620() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_DFA8usize));
    let global_2 = read_u32(platform::rel(0x80B4_DFACusize));
    let global_3 = read_u32(platform::rel(0x80B4_DFB0usize));
    let global_4 = read_u32(platform::rel(0x80B4_DFB4usize));
    let global_5 = read_u32(platform::rel(0x80B4_DFB8usize));
    let global_6 = read_u32(platform::rel(0x80B4_DFBCusize));
    let global_7 = read_u32(platform::rel(0x80B4_DFC0usize));
    let global_8 = read_u32(platform::rel(0x80B4_DFC4usize));
    let global_9 = read_u32(platform::rel(0x80B4_DFC8usize));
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
    method_call(platform::rel(0x80B7_3578u32), platform::rel(0x80B4_E05Cu32), platform::rel(0x80B4_DFC0u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_3578usize), platform::rel(0x80B4_E128u32));
    write_u32(platform::rel(0x80B7_3584usize), local_b0);
    write_u32(platform::rel(0x80B7_3588usize), local_b4);
    write_u32(platform::rel(0x80B7_358Cusize), local_b8);
    write_u32(platform::rel(0x80B7_3590usize), local_a4);
    write_u32(platform::rel(0x80B7_3594usize), local_a8);
    write_u32(platform::rel(0x80B7_3598usize), local_ac);
    write_u32(platform::rel(0x80B7_359Cusize), local_98);
    write_u32(platform::rel(0x80B7_35A0usize), local_9c);
    write_u32(platform::rel(0x80B7_35A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3578u32), platform::rel(0x80A8_3A30u32), platform::rel(0x80B7_3568u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80B4_DFCCusize));
    let global_11 = read_u32(platform::rel(0x80B4_DFD0usize));
    let global_12 = read_u32(platform::rel(0x80B4_DFD4usize));
    let global_13 = read_u32(platform::rel(0x80B4_DFD8usize));
    let global_14 = read_u32(platform::rel(0x80B4_DFDCusize));
    let global_15 = read_u32(platform::rel(0x80B4_DFE0usize));
    let global_16 = read_u32(platform::rel(0x80B4_DFE4usize));
    let global_17 = read_u32(platform::rel(0x80B4_DFE8usize));
    let global_18 = read_u32(platform::rel(0x80B4_DFECusize));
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
    method_call(platform::rel(0x80B7_35B8u32), platform::rel(0x80B4_E078u32), platform::rel(0x80B4_DFE4u32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_35B8usize), platform::rel(0x80B4_E128u32));
    write_u32(platform::rel(0x80B7_35C4usize), local_8c);
    write_u32(platform::rel(0x80B7_35C8usize), local_90);
    write_u32(platform::rel(0x80B7_35CCusize), local_94);
    write_u32(platform::rel(0x80B7_35D0usize), local_80);
    write_u32(platform::rel(0x80B7_35D4usize), local_84);
    write_u32(platform::rel(0x80B7_35D8usize), local_88);
    write_u32(platform::rel(0x80B7_35DCusize), local_74);
    write_u32(platform::rel(0x80B7_35E0usize), local_78);
    write_u32(platform::rel(0x80B7_35E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_35B8u32), platform::rel(0x80A8_3A30u32), platform::rel(0x80B7_35A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80B4_DFF0usize));
    let global_20 = read_u32(platform::rel(0x80B4_DFF4usize));
    let global_21 = read_u32(platform::rel(0x80B4_DFF8usize));
    let global_22 = read_u32(platform::rel(0x80B4_DFFCusize));
    let global_23 = read_u32(platform::rel(0x80B4_E000usize));
    let global_24 = read_u32(platform::rel(0x80B4_E004usize));
    let global_25 = read_u32(platform::rel(0x80B4_E008usize));
    let global_26 = read_u32(platform::rel(0x80B4_E00Cusize));
    let global_27 = read_u32(platform::rel(0x80B4_E010usize));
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
    method_call(platform::rel(0x80B7_35F8u32), platform::rel(0x80B4_E094u32), platform::rel(0x80B4_E008u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_35F8usize), platform::rel(0x80B4_E128u32));
    write_u32(platform::rel(0x80B7_3604usize), local_68);
    write_u32(platform::rel(0x80B7_3608usize), local_6c);
    write_u32(platform::rel(0x80B7_360Cusize), local_70);
    write_u32(platform::rel(0x80B7_3610usize), local_5c);
    write_u32(platform::rel(0x80B7_3614usize), local_60);
    write_u32(platform::rel(0x80B7_3618usize), local_64);
    write_u32(platform::rel(0x80B7_361Cusize), local_50);
    write_u32(platform::rel(0x80B7_3620usize), local_54);
    write_u32(platform::rel(0x80B7_3624usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_35F8u32), platform::rel(0x80A8_3A30u32), platform::rel(0x80B7_35E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80B4_E014usize));
    let global_29 = read_u32(platform::rel(0x80B4_E018usize));
    let global_30 = read_u32(platform::rel(0x80B4_E01Cusize));
    let global_31 = read_u32(platform::rel(0x80B4_E020usize));
    let global_32 = read_u32(platform::rel(0x80B4_E024usize));
    let global_33 = read_u32(platform::rel(0x80B4_E028usize));
    let global_34 = read_u32(platform::rel(0x80B4_E02Cusize));
    let global_35 = read_u32(platform::rel(0x80B4_E030usize));
    let global_36 = read_u32(platform::rel(0x80B4_E034usize));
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
    method_call(platform::rel(0x80B7_3638u32), platform::rel(0x80B4_E0B8u32), platform::rel(0x80B4_E02Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_3638usize), platform::rel(0x80B4_E128u32));
    write_u32(platform::rel(0x80B7_3644usize), local_44);
    write_u32(platform::rel(0x80B7_3648usize), local_48);
    write_u32(platform::rel(0x80B7_364Cusize), local_4c);
    write_u32(platform::rel(0x80B7_3650usize), local_38);
    write_u32(platform::rel(0x80B7_3654usize), local_3c);
    write_u32(platform::rel(0x80B7_3658usize), local_40);
    write_u32(platform::rel(0x80B7_365Cusize), local_2c);
    write_u32(platform::rel(0x80B7_3660usize), local_30);
    write_u32(platform::rel(0x80B7_3664usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3638u32), platform::rel(0x80A8_3A30u32), platform::rel(0x80B7_3628u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80B4_E038usize));
    let global_38 = read_u32(platform::rel(0x80B4_E03Cusize));
    let global_39 = read_u32(platform::rel(0x80B4_E040usize));
    let global_40 = read_u32(platform::rel(0x80B4_E044usize));
    let global_41 = read_u32(platform::rel(0x80B4_E048usize));
    let global_42 = read_u32(platform::rel(0x80B4_E04Cusize));
    let global_43 = read_u32(platform::rel(0x80B4_E050usize));
    let global_44 = read_u32(platform::rel(0x80B4_E054usize));
    let global_45 = read_u32(platform::rel(0x80B4_E058usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80A8_3AF0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B4_E050u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_3674u32), platform::rel(0x80B4_E0D4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3680usize), local_20);
    write_u32(platform::rel(0x80B7_3684usize), local_24);
    write_u32(platform::rel(0x80B7_3688usize), local_28);
    write_u32(platform::rel(0x80B7_368Cusize), local_14);
    write_u32(platform::rel(0x80B7_3690usize), local_18);
    write_u32(platform::rel(0x80B7_3694usize), local_1c);
    write_u32(platform::rel(0x80B7_3698usize), local_8);
    write_u32(platform::rel(0x80B7_369Cusize), local_c);
    write_u32(platform::rel(0x80B7_36A0usize), local_10);
    write_u32(platform::rel(0x80B7_3674usize), platform::rel(0x80B4_E0F4u32));
    write_u32(platform::rel(0x80B7_36A4usize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_11 = method_call(platform::rel(0x80B7_3674u32), platform::rel(0x80A8_3A90u32), platform::rel(0x80B7_3668u32), platform::rel(0x80B4_E0F4u32), local_c, local_8, local_1c, local_18);
    result_11
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A83B00` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a83be0_80a83b00(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A8_3BE0usize), field_30);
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
/// - Address: `0x80A83D50` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a83d50(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 23 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A83F90` (`d_enemiesNP`), 2040 bytes.
pub unsafe fn step_through_8008c440_80a83f90(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    call4(0x8008_C440, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_E550u32), 3);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u16(this + 0x364, 8);
    write_u8(this + 0xDFB, 0);
    if field_38f == 1 {
        let global = read_f32(platform::rel(0x80B2_E580usize));
        write_f32(this + 0xB4, global);
    } else {
        if (field_4 >> 11) & 1 != 0 {
            let global_2 = read_f32(platform::rel(0x80B2_E584usize));
            write_f32(this + 0xB4, global_2);
        } else {
            let global_3 = read_f32(platform::rel(0x80B2_E588usize));
            write_f32(this + 0xB4, global_3);
        }
    }
    let global_4 = read_f32(platform::rel(0x80B2_E594usize));
    let global_5 = read_f32(platform::rel(0x80B2_E598usize));
    let global_6 = read_f32(platform::rel(0x80B2_E590usize));
    let global_7 = read_f32(platform::rel(0x80B2_E4B4usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let global_8 = read_f32(platform::rel(0x80B2_E58Cusize));
    let global_9 = read_f32(platform::rel(0x80B2_E4CCusize));
    let global_10 = read_f32(platform::rel(0x80B2_E4C8usize));
    let global_11 = read_f32(platform::rel(0x80B2_E4D4usize));
    let global_12 = read_f32(platform::rel(0x80B2_E4D0usize));
    write_f32(this + 0xC00, field_ac);
    write_f32(this + 0xC04, field_b0);
    write_f32(this + 0xC08, field_b4);
    write_f32(this + 0xD0, global_7);
    write_f32(this + 0xD4, global_8);
    write_f32(this + 0xD8, global_7);
    write_f32(this + 0xDC, global_6);
    write_f32(this + 0xE0, global_6);
    write_f32(this + 0xE4, global_6);
    write_f32(this + 0x320, global_10);
    write_f32(this + 0x324, global_9);
    write_f32(this + 0x318, global_12);
    write_f32(this + 0x31C, global_11);
    write_f32(stack, global_4);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_5);
    write_f32(stack + 0xC, global_5);
    write_f32(this + 0x338, global_4);
    write_f32(this + 0x33C, global_4);
    write_f32(this + 0x340, global_5);
    write_f32(this + 0x344, global_5);
    write_u8(this + 0x36D, 1);
    write_u32(this + 0xD8C, field_4 & 0x1F);
    write_u8(this + 0x348, (field_4 >> 31) as u8);
    write_u32(this + 0xD9C, (field_4 >> 9) & 1);
    write_u32(this + 0xD94, (field_4 >> 24) & 0x7F);
    write_u32(this + 0xD90, (field_4 >> 16) & 3);
    write_u32(this + 0xD98, (field_4 >> 18) & 3);
    write_u32(this + 0xD68, (field_4 >> 12) & 1);
    write_u32(this + 0xDA0, (field_4 >> 14) & 1);
    write_u32(this + 0xDB0, (field_4 >> 13) & 1);
    write_u32(this + 0xDA4, (field_4 >> 20) & 3);
    write_u32(this + 0xDA8, (field_4 >> 22) & 3);
    write_u32(this + 0xD78, 2);
    write_u16(this + 0xDCE, ((field_4 >> 5) & 3) as u16);
    write_u32(this + 0xBEC, 0);
    write_u8(this + 0xDFF, 0xFF);
    write_u8(this + 0xDF5, 1);
    write_u16(this + 0xDC4, 0x64);
    write_u8(this + 0xDF8, 0);
    if ((field_4 >> 24) & 0x7F).wrapping_sub(0xB) <= 1 {
        let method_call = platform::guest_fn!(platform::rel(0x80A8_9390usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, 0xFFFF_FFFF, 0, 2, (field_4 >> 22) & 3, (field_4 >> 20) & 3, (field_4 >> 13) & 1, (field_4 >> 14) & 1, global_4, global_6, global_8, global_7, field_b4, field_b0, field_ac, global_11);
    } else {
        let method_call = platform::guest_fn!(platform::rel(0x80A8_9240usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, (field_4 >> 7) & 1, 0, 2, (field_4 >> 22) & 3, (field_4 >> 20) & 3, (field_4 >> 13) & 1, (field_4 >> 14) & 1, global_4, global_6, global_8, global_7, field_b4, field_b0, field_ac, global_11);
    }
    call1(platform::rel(0x80A8_9460usize), this as u32);
    let field_dca = u32::from(read_u16(this + 0xDCA));
    if field_dca == 0xE {
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E508u32), platform::rel(0x80B2_E524u32), platform::rel(0x80B2_E540u32));
    } else {
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E4F8u32), platform::rel(0x80B2_E524u32), platform::rel(0x80B2_E530u32));
    }
    let field_dca_2 = u32::from(read_u16(this + 0xDCA));
    let field_ac_2 = read_f32(this + 0xAC);
    write_f32(this + 0x238, field_ac_2);
    if field_dca_2 == 0xD {
        let global_13 = read_f32(platform::rel(0x80B2_E59Cusize));
        let global_14 = read_f32(platform::rel(0x80B2_E5A0usize));
        let global_15 = read_f32(platform::rel(0x80B2_E590usize));
        let global_16 = read_f32(platform::rel(0x80B2_E4B4usize));
        let global_17 = read_f32(platform::rel(0x80B2_E5A4usize));
        write_f32(this + 0xDC, global_13);
        write_f32(this + 0xE0, global_13);
        write_f32(this + 0xE4, global_13);
        write_f32(this + 0xD0, global_15);
        write_f32(this + 0xD4, global_14);
        write_f32(this + 0xD8, global_16);
        write_f32(this + 0x164, global_15);
        write_f32(this + 0x168, global_14);
        write_f32(this + 0x16C, global_17);
        write_f32(this + 0x170, global_14);
    } else {
        if field_dca_2 == 0x10 {
            let global_18 = read_f32(platform::rel(0x80B2_E5A8usize));
            write_f32(this + 0xDC, global_18);
            write_f32(this + 0xE0, global_18);
            write_f32(this + 0xE4, global_18);
            call2(platform::rel(0x80A8_4F10usize), this as u32, field_dca_2);
            let global_19 = read_f32(platform::rel(0x80B2_E5ACusize));
            let field_b0_2 = read_f32(this + 0xB0);
            write_f32(this + 0xD50, fadds(f64::from(global_19), f64::from(field_b0_2)));
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B7_3AB8u32), global_19);
            return 1;
        }
        if field_dca_2 == 3 {
            call2(platform::rel(0x80A8_4F10usize), this as u32, field_dca_2);
            let field_b0_3 = read_f32(this + 0xB0);
            let global_20 = read_f32(platform::rel(0x80B2_E5ACusize));
            write_f32(this + 0xB0, fadds(f64::from(field_b0_3), f64::from(global_20)));
            write_f32(this + 0xD50, fadds(f64::from(global_20), f64::from(fadds(f64::from(field_b0_3), f64::from(global_20)))));
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B7_3938u32), global_20);
            return 1;
        }
    }
    let field_dca_3 = u32::from(read_u16(this + 0xDCA));
    call2(platform::rel(0x80A8_4F10usize), this as u32, field_dca_3);
    let field_dca_4 = u32::from(read_u16(this + 0xDCA));
    if field_dca_4 == 2 {
        let object_e48 = read_u32(this + 0xE48) as usize;
        let method_3 = read_u32(object_e48 + 8) as usize;
        call3(method_3, (this + 0xE48) as u32, (this + 0xE2C) as u32, 2);
    }
    let result_13 = call1(platform::rel(0x80A8_9430usize), this as u32);
    if result_13 != 0 {
        write_u8(this + 0xDFC, 0);
    }
    let field_da0 = read_u32(this + 0xDA0);
    if field_da0 != 0 {
        let global_21 = read_f32(platform::rel(0x80B2_E590usize));
        let global_22 = read_f32(platform::rel(0x80B2_E5B0usize));
        let global_23 = read_f32(platform::rel(0x80B2_E4B4usize));
        let global_24 = read_f32(platform::rel(0x80B2_E5B4usize));
        write_f32(this + 0xF4, global_21);
        write_f32(this + 0xF8, global_22);
        write_f32(this + 0xFC, global_23);
        write_f32(this + 0x114, global_24);
        let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x148) as u32, global_23, global_22, global_21);
        let global_25 = read_f32(platform::rel(0x80B2_E4B4usize));
        let global_26 = read_f32(platform::rel(0x80B2_E5B8usize));
        write_f32(this + 0xEC, global_25);
        write_f32(this + 0xB4, global_26);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_3778u32), global_25);
    } else {
        if (field_4 >> 10) & 1 != 0 {
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_4 + 0xD4) as usize;
            call2(method_5, this as u32, platform::rel(0x80B7_38F8u32));
            let global_27 = read_f32(platform::rel(0x80B2_E5B8usize));
            write_f32(this + 0xB4, global_27);
        } else {
            let field_db0 = read_u32(this + 0xDB0);
            if field_db0 != 0 {
                let object_60_5 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_5 + 0xD4) as usize;
                call2(method_6, this as u32, platform::rel(0x80B7_3B78u32));
                let global_28 = read_f32(platform::rel(0x80B2_E5BCusize));
                write_f32(this + 0xB4, global_28);
            } else {
                if (field_4 >> 7) & 1 != 0 {
                    let object_60_6 = read_u32(this + 0x60) as usize;
                    let method_7 = read_u32(object_60_6 + 0xD4) as usize;
                    call2(method_7, this as u32, platform::rel(0x80B7_3738u32));
                    let global_29 = read_f32(platform::rel(0x80B2_E5B8usize));
                    write_f32(this + 0xB4, global_29);
                } else {
                    let field_d94 = read_u32(this + 0xD94);
                    // The table at 0x80B4E174 branches within this frame. Its
                    // destinations share r26 (actor), r27 (mode) and the epilogue.
                    let switch_state = |state: u32| {
                        let vtable = read_u32(this + 0x60) as usize;
                        call2(read_u32(vtable + 0xD4) as usize, this as u32, platform::rel(state));
                    };
                    match field_d94 {
                        1 | 3 => {
                            call1(platform::rel(0x80A8_5E10usize), this as u32);
                            if field_d94 == 1 {
                                call1(platform::rel(0x80A8_5EF0usize), this as u32);
                            }
                            if field_d94 == 3 && read_u32(this + 0xD9C) != 0 {
                                let zero = read_f32(platform::rel(0x80B2_E4B4usize));
                                write_f32(this + 0xEC, zero);
                                write_f32(this + 0xE8, zero);
                                write_u16(this + 0xDCC, 9);
                            } else {
                                let side = read_u8(this + 0x348) as usize;
                                let y = if field_d94 == 1 { 0x80B2_E5A8usize } else { 0x80B2_E5C0usize };
                                write_f32(this + 0xEC, read_f32(platform::rel(y)));
                                write_f32(this + 0xE8, read_f32(platform::rel(0x80B2_E4B8usize) + side * 4));
                            }
                            return 1;
                        }
                        2 => {
                            write_f32(this + 0xB4, read_f32(platform::rel(0x80B2_E588usize)));
                            if read_u16(this + 0xDCA) == 0xD {
                                let y = read_f32(this + 0xB0) + read_f32(platform::rel(0x80B2_E5C0usize));
                                write_f32(this + 0xB0, y);
                            }
                            if (field_4 >> 5) & 3 == 3 {
                                write_u8(this + 0xDFB, 1);
                            }
                            switch_state(0x80B7_3978);
                            return 1;
                        }
                        4 | 7 => {
                            switch_state(0x80B7_3878);
                            return 1;
                        }
                        5 | 6 => {
                            switch_state(0x80B7_38B8);
                            return 1;
                        }
                        8 => {
                            let facing = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
                            write_u8(this + 0x348, (facing ^ 1) as u8);
                            switch_state(0x80B7_39B8);
                            call1(platform::rel(0x80A8_5EF0usize), this as u32);
                            return 1;
                        }
                        10 => {
                            let mut y = read_f32(platform::rel(0x80B2_E5C0usize));
                            if read_u16(this + 0xDCA) == 0xB {
                                write_f32(this + 0xB4, read_f32(platform::rel(0x80B2_E5C8usize)));
                                y = read_f32(platform::rel(0x80B2_E5C4usize));
                            }
                            let table = if read_u32(this + 0xDA8) != 0 { 0x80B2_E578usize } else { 0x80B2_E4B8usize };
                            let side = read_u8(this + 0x348) as usize;
                            write_f32(this + 0xEC, y);
                            write_f32(this + 0xE8, read_f32(platform::rel(table) + side * 4));
                            write_f32(this + 0xF0, read_f32(platform::rel(0x80B2_E4B4usize)));
                            switch_state(0x80B7_39F8);
                            return 1;
                        }
                        11 | 13 => {
                            switch_state(0x80B7_3A38);
                            return 1;
                        }
                        12 | 14 => {
                            switch_state(0x80B7_3A78);
                            return 1;
                        }
                        15 => {
                            let stage = read_u32(0x8042_A1C8) as usize;
                            let probe = platform::guest_fn!(0x800B_0FD0usize, fn(u32, u32, f32, f32) -> u32);
                            let result = probe(
                                read_u32(0x8042_9F30),
                                read_u8(stage + 0x120E) as u32,
                                read_f32(this + 0xC00),
                                read_f32(this + 0xC04),
                            );
                            if result as u16 != 0 {
                                return 2;
                            }
                            call1(platform::rel(0x80A8_5EF0usize), this as u32);
                            switch_state(0x80B7_3B38);
                            return 1;
                        }
                        _ => {}
                    }
                    let field_d8c = read_u32(this + 0xD8C);
                    let result_20 = call1(platform::rel(0x80A1_C790usize), field_d8c);
                    let chosen: u32;
                    if result_20 & 0xFF != 0 {
                        let field_d98 = read_u32(this + 0xD98);
                        let chosen_2: u32;
                        if field_d98 == 3 {
                            chosen_2 = 3;
                        } else {
                            chosen_2 = (field_4 >> 5) & 3;
                        }
                        chosen = chosen_2;
                    } else {
                        chosen = (field_4 >> 5) & 3;
                    }
                    let field_dca_5 = u32::from(read_u16(this + 0xDCA));
                    if field_dca_5 == 0xB {
                        let global_30 = read_f32(platform::rel(0x80B2_E5C8usize));
                        write_f32(this + 0xB4, global_30);
                        write_u32(this + 0xDAC, chosen);
                        write_u32(this + 0xDC0, 0);
                        let object_60_7 = read_u32(this + 0x60) as usize;
                        let method_9 = read_u32(object_60_7 + 0xD4) as usize;
                        call2(method_9, this as u32, platform::rel(0x80B7_3838u32));
                    } else {
                        if chosen == 3 {
                            let field_b0_4 = read_f32(this + 0xB0);
                            let global_31 = read_f32(platform::rel(0x80B2_E5ACusize));
                            let global_32 = read_f32(platform::rel(0x80B2_E5CCusize));
                            write_f32(this + 0xEC, global_32);
                            write_f32(this + 0xD50, fsubs(f64::from(field_b0_4), f64::from(global_31)));
                            write_u8(this + 0xDFB, 1);
                            if field_dca_5 == 0xD {
                                let global_33 = read_f32(platform::rel(0x80B2_E5D0usize));
                                write_f32(this + 0xD50, fsubs(f64::from(field_b0_4), f64::from(global_33)));
                            }
                            let object_60_8 = read_u32(this + 0x60) as usize;
                            let method_10 = read_u32(object_60_8 + 0xD4) as usize;
                            let method_call = platform::guest_fn!(method_10, fn(u32, u32, f32, f32) -> u32);
                            method_call(this as u32, platform::rel(0x80B7_36F8u32), fsubs(f64::from(field_b0_4), f64::from(global_31)), field_b0_4);
                        } else {
                            let global_34 = read_f32(platform::rel(0x80B2_E5ACusize));
                            let field_b0_5 = read_f32(this + 0xB0);
                            write_f32(this + 0xD50, fadds(f64::from(global_34), f64::from(field_b0_5)));
                            let object_60_9 = read_u32(this + 0x60) as usize;
                            let method_11 = read_u32(object_60_9 + 0xD4) as usize;
                            let method_call = platform::guest_fn!(method_11, fn(u32, u32, f32) -> u32);
                            method_call(this as u32, platform::rel(0x80B7_36B8u32), global_34);
                        }
                    }
                }
            }
        }
    }
    1
}

/// Calls `0x800951D0`.
///
/// # Original (untabled)
/// - Address: `0x80A84790` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_800951d0_80a84790(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xE20, field_ac);
    write_f32(this + 0xE24, field_b0);
    write_f32(this + 0xE28, field_b4);
    let method_call = platform::guest_fn!(0x8009_51D0, fn(u32, f32, f32) -> u32);
    let result = method_call(this as u32, field_b0, field_ac);
    result
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A847B0` (`d_enemiesNP`), 592 bytes.
pub unsafe fn step_through_80064f50_80a847b0(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    let field_dfd = u32::from(read_u8(this + 0xDFD));
    if field_dfd != 0 {
        write_u8(this + 0xDFD, field_dfd.wrapping_sub(1) as u8);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_dfd);
    let field_d8c = read_u32(this + 0xD8C);
    if field_d8c != 0xA {
        if field_d8c != 0x12 {
            let field_e01 = u32::from(read_u8(this + 0xE01));
            if field_e01 == 0 {
                call2(0x8006_4F50, this as u32, 0);
            }
        }
    }
    let field_df7 = u32::from(read_u8(this + 0xDF7));
    if field_df7 == 0 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 0x1C, field_ac);
        write_f32(stack + 0x20, field_b0);
        write_f32(stack + 0x24, field_b4);
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(stack + 8, field_100 as u16);
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        write_u16(stack + 0xA, field_102 as u16);
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(stack + 0xC, field_104 as u16);
        let field_dca = u32::from(read_u16(this + 0xDCA));
        if field_dca == 3 {
            let global = read_f32(platform::rel(0x80B2_E58Cusize));
            write_f32(stack + 0x20, fadds(f64::from(field_b0), f64::from(global)));
        } else {
            if field_dca == 0x10 {
                let global_2 = read_f32(platform::rel(0x80B2_E5D4usize));
                write_f32(stack + 0x20, fadds(f64::from(field_b0), f64::from(global_2)));
            }
        }
        let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
        method_call((stack + 0x1C) as u32, (stack + 8) as u32, 1, field_b0, field_ac);
        let local_2c = read_f32(stack + 0x24);
        let local_28 = read_f32(stack + 0x20);
        let local_24 = read_f32(stack + 0x1C);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, local_24, local_28, local_2c);
        let local_12 = u32::from(read_u16(stack + 0xA));
        write_u16(stack, local_12 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x544) as u32, 0);
        let field_dca_2 = u32::from(read_u16(this + 0xDCA));
        if field_dca_2 == 2 {
            let result_9 = call1(0x8016_8400, (this + 0x544) as u32);
            write_u32(stack + 4, result_9);
            call2(0x8023_B2A0, (stack + 4) as u32, 0);
            call3(0x8016_8180, (this + 0x544) as u32, 0, (stack + 0x58) as u32);
            let field_b0_2 = read_f32(this + 0xB0);
            let global_3 = read_f32(platform::rel(0x80B2_E58Cusize));
            let local_8c = read_f32(stack + 0x84);
            let field_b4_2 = read_f32(this + 0xB4);
            let field_ac_2 = read_f32(this + 0xAC);
            let local_7c = read_f32(stack + 0x74);
            let local_6c = read_f32(stack + 0x64);
            let global_4 = read_f32(platform::rel(0x80B2_E5D8usize));
            write_f32(this + 0xC0C, local_6c);
            write_f32(this + 0xC10, local_7c);
            write_f32(this + 0xC14, local_8c);
            write_f32(this + 0xE4C, field_ac_2);
            write_f32(this + 0xE50, fadds(f64::from(field_b0_2), f64::from(global_3)));
            write_f32(this + 0xE54, field_b4_2);
            write_f32(this + 0xE58, global_4);
            let object_e48 = read_u32(this + 0xE48) as usize;
            write_f32(stack + 0x10, field_ac_2);
            let method_2 = read_u32(object_e48 + 0xC) as usize;
            write_f32(stack + 0x18, field_b4_2);
            write_f32(stack + 0x14, fadds(f64::from(field_b0_2), f64::from(global_3)));
            let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32, f32, f32, f32, f32) -> u32);
            method_call((this + 0xE48) as u32, fadds(f64::from(field_b0_2), f64::from(global_3)), local_6c, local_7c, local_8c, field_b4_2, field_ac_2);
        }
        let field_dca_3 = u32::from(read_u16(this + 0xDCA));
        if field_dca_3 == 0xB {
            call3(0x8016_8180, (this + 0x544) as u32, 0, (stack + 0x28) as u32);
            let local_5c = read_f32(stack + 0x54);
            let local_4c = read_f32(stack + 0x44);
            let local_3c = read_f32(stack + 0x34);
            write_f32(this + 0xC18, local_3c);
            write_f32(this + 0xC1C, local_4c);
            write_f32(this + 0xC20, local_5c);
        }
    }
    call1(platform::rel(0x80A8_61E0usize), this as u32);
    call1(platform::rel(0x80A8_6280usize), this as u32);
    let field_ac_3 = read_f32(this + 0xAC);
    let field_b0_3 = read_f32(this + 0xB0);
    let field_b4_3 = read_f32(this + 0xB4);
    write_u8(this + 0xDF9, 0);
    write_u32(this + 0xBEC, 0);
    write_f32(this + 0xE20, field_ac_3);
    write_f32(this + 0xE24, field_b0_3);
    write_f32(this + 0xE28, field_b4_3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A84B90` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a84b90() -> u32 {
    1
}

/// Stores 2 fields, starting at `+0x432`.
///
/// # Original (untabled)
/// - Address: `0x80A84CF0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_432_80a84cf0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_E5E4usize));
    write_u8(this + 0x432, 0);
    write_f32(this + 0xEC, global);
}

/// Calls `0x80A89430`.
///
/// # Original (untabled)
/// - Address: `0x80A84D10` (`d_enemiesNP`), 160 bytes.
pub unsafe fn call_80a89430_80a84d10(this: usize) -> u32 {
    let field_dd6 = u32::from(read_u16(this + 0xDD6));
    if field_dd6 == 0 {
        let global = read_f32(platform::rel(0x80B2_E5E4usize));
        write_f32(this + 0xEC, global);
        let result = call1(platform::rel(0x80A8_9430usize), this as u32);
        if result == 0 {
            let field_dca = u32::from(read_u16(this + 0xDCA));
            if field_dca != 2 {
                let chosen: u32;
                if field_dca == 0xE {
                    let field_458 = u32::from(read_u8(this + 0x458));
                    write_u8(this + 0x348, field_458 as u8);
                    let field_7f4d1b40 = read_f32(((field_458 << 2).wrapping_add(platform::rel(0x80B2_E4C0u32))) as usize);
                    write_f32(this + 0xE8, field_7f4d1b40);
                    chosen = platform::rel(0x80B2_E4C0u32);
                } else {
                    chosen = result;
                }
                return chosen;
            }
        }
        let field_458_2 = u32::from(read_u8(this + 0x458));
        write_u8(this + 0x348, field_458_2 as u8);
        let field_7f4d1b48 = read_f32(((field_458_2 << 2).wrapping_add(platform::rel(0x80B2_E4B8u32))) as usize);
        write_f32(this + 0xE8, field_7f4d1b48);
        return platform::rel(0x80B2_E4B8u32);
    }
    this as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A84E80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a84e80() {
}

/// Stores 3 fields, starting at `+0xBF8`.
///
/// # Original (untabled)
/// - Address: `0x80A84E90` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_bf8_80a84e90(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80B2_E4B4usize));
    write_f32(this + 0xBF8, field_e8);
    write_f32(this + 0xBFC, field_ec);
    write_f32(this + 0xE8, global);
    field_ec
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A84EB0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_e8_80a84eb0(this: usize) -> f32 {
    let field_bf8 = read_f32(this + 0xBF8);
    let field_bfc = read_f32(this + 0xBFC);
    write_f32(this + 0xE8, field_bf8);
    write_f32(this + 0xEC, field_bfc);
    field_bf8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A86A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a86a40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A86B50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a86b50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A86D60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a86d60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A86EC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a86ec0() {
}

/// Calls `0x80A86420`.
///
/// # Original (untabled)
/// - Address: `0x80A86FF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_80a86420_80a86ff0(this: usize) -> u32 {
    let field_dca = u32::from(read_u16(this + 0xDCA));
    write_u16(this + 0xDF0, 0);
    write_u8(this + 0xDF3, 0);
    write_u32(this + 0xE04, 1);
    write_u8(this + 0xDF4, 1);
    if field_dca == 0xE {
        write_u32(this + 0xD6C, 0x3C);
    }
    let result = call3(platform::rel(0x80A8_6420usize), this as u32, 1, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87020` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A873B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a873b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87630` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87630() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A878D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a878d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87A80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87a80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87C30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87c30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87d40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A87F10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a87f10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88020` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88030` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88030() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88140` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A882F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a882f0() {
}

/// Calls `0x80A882F0`.
///
/// # Original (untabled)
/// - Address: `0x80A885F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a882f0_80a885f0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A8_82F0usize), arg3);
    result
}

/// Calls `0x80A88300`.
///
/// # Original (untabled)
/// - Address: `0x80A88600` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a88300_80a88600(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A8_8300usize), arg3);
    result
}

/// Calls `0x80A882F0`.
///
/// # Original (untabled)
/// - Address: `0x80A88800` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a882f0_80a88800(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A8_82F0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88A10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88a10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88bb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88D30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88d30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A88D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a88d40() {
}

/// Writes fixed values, starting at `+0x36C`.
///
/// # Original (untabled)
/// - Address: `0x80A88FF0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_36c_80a88ff0(this: usize) {
    write_u8(this + 0x36C, 0);
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A89000` (`d_enemiesNP`), 440 bytes.
pub unsafe fn step_through_80a85610_80a89000(this: usize) -> u32 {
    let field_d70 = read_u32(this + 0xD70);
    if field_d70 != 0 {
        write_u32(this + 0xD70, field_d70.wrapping_sub(1));
    }
    let result = call2(platform::rel(0x80A8_5610usize), this as u32, field_d70);
    if result != 0 {
        call1(platform::rel(0x80A8_5650usize), this as u32);
    } else {
        let field_d70_2 = read_u32(this + 0xD70);
        if field_d70_2 == 0 {
            call1(platform::rel(0x80A8_5650usize), this as u32);
        } else {
            write_u32(this + 0xBEC, 0);
            write_u8(this + 0xDFF, 0xFF);
        }
    }
    let field_dca = u32::from(read_u16(this + 0xDCA));
    let chosen: u32;
    if field_dca == 0xB {
        call1(0x8006_CD90, this as u32);
        call1(0x8009_55F0, this as u32);
        let field_e8 = read_f32(this + 0xE8);
        let global = read_f32(platform::rel(0x80B2_E4B4usize));
        if field_e8 == global {
            let field_348 = u32::from(read_u8(this + 0x348));
            write_u32(this + 0xDC0, field_348.wrapping_add(1));
            let method_call = platform::guest_fn!(platform::rel(0x80A8_4DB0usize), fn(u32, u32, f32) -> u32);
            method_call(this as u32, field_348, field_e8);
        }
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x1C) as usize;
        let result_7 = call1(method, (this + 0x544) as u32);
        chosen = result_7;
    } else {
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let result_10 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        let chosen_2: u32;
        if result_10 != 0 {
            let field_df4 = u32::from(read_u8(this + 0xDF4));
            if field_df4 == 0 {
                call1(platform::rel(0x80A8_6070usize), this as u32);
            }
            let field_460 = read_u16(this + 0x460) as i16 as u32;
            write_u16(this + 0x460, field_460.wrapping_sub(1) as u16);
            if ((field_460.wrapping_sub(1) as i16 as u32) as i32) > 0 {
                let field_e8_2 = read_f32(this + 0xE8);
                let global_2 = read_f32(platform::rel(0x80B2_E704usize));
                let global_3 = read_f32(platform::rel(0x80B2_E700usize));
                write_f32(this + 0xEC, global_3);
                write_f32(this + 0xE8, (f64::from(field_e8_2) * f64::from(global_2)) as f32);
            } else {
                let global_4 = read_f32(platform::rel(0x80B2_E4B4usize));
                write_f32(this + 0xEC, global_4);
                write_f32(this + 0xE8, global_4);
                call1(platform::rel(0x80A8_65E0usize), this as u32);
                call1(platform::rel(0x80A8_4DB0usize), this as u32);
            }
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        let result_14 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
        if result_14 != 0 {
            let field_e8_3 = read_f32(this + 0xE8);
            let field_348_2 = u32::from(read_u8(this + 0x348));
            write_u8(this + 0x348, (field_348_2 ^ 1) as u8);
            write_f32(this + 0xE8, -field_e8_3);
        }
        call1(platform::rel(0x80A8_6160usize), this as u32);
        write_u8(this + 0xDF4, chosen_2 as u8);
        let result_16 = call1(platform::rel(0x80A8_5590usize), this as u32);
        chosen = result_16;
    }
    chosen
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A89490` (`d_enemiesNP`), 348 bytes.
pub unsafe fn step_through_8016a780_80a89490(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8016_A780, (this + 0xE2C) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0xC9C) as u32, platform::rel(0x80A0_0200u32), 0xC, 0xA);
        call4(0x802D_CA98, (this + 0xC24) as u32, platform::rel(0x80A0_0200u32), 0xC, 0xA);
        if ((this + 0xABC) as u32) != 0 {
            if ((this + 0xABC) as u32) != 0 {
                call2(0x802D_7B20, (this + 0xABC) as u32, 0);
            }
        }
        if ((this + 0x994) as u32) != 0 {
            write_u32(this + 0x994, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x994) as u32, 0x8032_9958);
            if ((this + 0x994) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x994) as u32, 0);
            }
        }
        if ((this + 0x86C) as u32) != 0 {
            write_u32(this + 0x86C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x86C) as u32, 0x8032_9958);
            if ((this + 0x86C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x86C) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x840) as u32, 0xFFFF_FFFF);
        if ((this + 0x804) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x804) as u32, 0);
        }
        call4(0x802D_CA98, (this + 0x584) as u32, 0x8016_9D20, 0x40, 0xA);
        call2(0x8016_9D20, (this + 0x544) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x524) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8A690` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a8a770_80a8a690(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A8_A770usize), field_30);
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
/// - Address: `0x80A8A8E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a8a8e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A8AA50` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a8aa50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8AC30` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80a8acf0_80a8ac30(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80A8_ACF0usize), this as u32);
    call1(platform::rel(0x80A8_B0C0usize), this as u32);
    call1(0x8007_FDA0, (this + 0x5F4) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A8AC90` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a8ac90(this: usize) -> u32 {
    let object_54c = read_u32(this + 0x54C) as usize;
    let method = read_u32(object_54c + 0x14) as usize;
    call1(method, (this + 0x54C) as u32);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8B030` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_8023b300_80a8b030(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_B300, arg6, _arg4);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x80B4_EF08u32));
    let chosen_2: u32;
    if result_2 == 0 {
        let object_4 = read_u32(this + 4) as usize;
        let field_6e4 = read_f32(object_4 + 0x6E4);
        write_f32(stack, field_6e4);
        write_f32(stack + 4, field_6e4);
        write_f32(stack + 8, field_6e4);
        let result_3 = call3(0x8024_1A00, arg5, stack as u32, object_4 as u32);
        chosen_2 = result_3;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8B3E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8b3e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8B4B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8b4b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8B4C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8b4c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8B540` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8b540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8B550` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8b550() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8B650` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80a8b650() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_F1E0usize));
    let global_2 = read_u32(platform::rel(0x80B4_F1E4usize));
    let global_3 = read_u32(platform::rel(0x80B4_F1E8usize));
    let global_4 = read_u32(platform::rel(0x80B4_F1ECusize));
    let global_5 = read_u32(platform::rel(0x80B4_F1F0usize));
    let global_6 = read_u32(platform::rel(0x80B4_F1F4usize));
    let global_7 = read_u32(platform::rel(0x80B4_F1F8usize));
    let global_8 = read_u32(platform::rel(0x80B4_F1FCusize));
    let global_9 = read_u32(platform::rel(0x80B4_F200usize));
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
    method_call(platform::rel(0x80B7_3BF8u32), platform::rel(0x80B4_F24Cu32), platform::rel(0x80B4_F1F8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_3BF8usize), platform::rel(0x80B4_F2A8u32));
    write_u32(platform::rel(0x80B7_3C04usize), local_68);
    write_u32(platform::rel(0x80B7_3C08usize), local_6c);
    write_u32(platform::rel(0x80B7_3C0Cusize), local_70);
    write_u32(platform::rel(0x80B7_3C10usize), local_5c);
    write_u32(platform::rel(0x80B7_3C14usize), local_60);
    write_u32(platform::rel(0x80B7_3C18usize), local_64);
    write_u32(platform::rel(0x80B7_3C1Cusize), local_50);
    write_u32(platform::rel(0x80B7_3C20usize), local_54);
    write_u32(platform::rel(0x80B7_3C24usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3BF8u32), platform::rel(0x80A8_B8D0u32), platform::rel(0x80B7_3BE8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B4_F204usize));
    let global_11 = read_u32(platform::rel(0x80B4_F208usize));
    let global_12 = read_u32(platform::rel(0x80B4_F20Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_F210usize));
    let global_14 = read_u32(platform::rel(0x80B4_F214usize));
    let global_15 = read_u32(platform::rel(0x80B4_F218usize));
    let global_16 = read_u32(platform::rel(0x80B4_F21Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_F220usize));
    let global_18 = read_u32(platform::rel(0x80B4_F224usize));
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
    method_call(platform::rel(0x80B7_3C38u32), platform::rel(0x80B4_F268u32), platform::rel(0x80B4_F21Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_3C38usize), platform::rel(0x80B4_F2A8u32));
    write_u32(platform::rel(0x80B7_3C44usize), local_44);
    write_u32(platform::rel(0x80B7_3C48usize), local_48);
    write_u32(platform::rel(0x80B7_3C4Cusize), local_4c);
    write_u32(platform::rel(0x80B7_3C50usize), local_38);
    write_u32(platform::rel(0x80B7_3C54usize), local_3c);
    write_u32(platform::rel(0x80B7_3C58usize), local_40);
    write_u32(platform::rel(0x80B7_3C5Cusize), local_2c);
    write_u32(platform::rel(0x80B7_3C60usize), local_30);
    write_u32(platform::rel(0x80B7_3C64usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3C38u32), platform::rel(0x80A8_B8D0u32), platform::rel(0x80B7_3C28u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B4_F228usize));
    let global_20 = read_u32(platform::rel(0x80B4_F22Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_F230usize));
    let global_22 = read_u32(platform::rel(0x80B4_F234usize));
    let global_23 = read_u32(platform::rel(0x80B4_F238usize));
    let global_24 = read_u32(platform::rel(0x80B4_F23Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_F240usize));
    let global_26 = read_u32(platform::rel(0x80B4_F244usize));
    let global_27 = read_u32(platform::rel(0x80B4_F248usize));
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
    method_call(platform::rel(0x80B7_3C78u32), platform::rel(0x80B4_F288u32), platform::rel(0x80B4_F240u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3C78usize), platform::rel(0x80B4_F2A8u32));
    write_u32(platform::rel(0x80B7_3C84usize), local_20);
    write_u32(platform::rel(0x80B7_3C88usize), local_24);
    write_u32(platform::rel(0x80B7_3C8Cusize), local_28);
    write_u32(platform::rel(0x80B7_3C90usize), local_14);
    write_u32(platform::rel(0x80B7_3C94usize), local_18);
    write_u32(platform::rel(0x80B7_3C98usize), local_1c);
    write_u32(platform::rel(0x80B7_3C9Cusize), global_19);
    write_u32(platform::rel(0x80B7_3CA0usize), local_c);
    write_u32(platform::rel(0x80B7_3CA4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_3C78u32), platform::rel(0x80A8_B8D0u32), platform::rel(0x80B7_3C68u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8B930` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a8b930(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A8B9C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a8b9c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80A8BAA0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80a8baa0(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A8BAD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a8bad0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A8BAE0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a8bae0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8BAF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8baf0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A8BB00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a8bb00() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8BB10` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80095130_80a8bb10(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A8BB70` (`d_enemiesNP`), 432 bytes.
pub unsafe fn create_80a8bb70() -> u32 {
    let result = call1(0x8016_28C0, 0x8D0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B4_F690u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B4_F690u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5BC) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x5E4) as usize, 0);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
        write_u32(result.wrapping_add(0x5EC) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5F0) as usize, 0);
        write_u32(result.wrapping_add(0x5F4) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x5F8));
        write_u32(result.wrapping_add(0x5EC) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x614) as usize, 0);
        write_u32(result.wrapping_add(0x61C) as usize, 0);
        write_u32(result.wrapping_add(0x620) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x624) as usize, 0);
        write_u32(result.wrapping_add(0x628) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x62C));
        write_u32(result.wrapping_add(0x620) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x648) as usize, 0);
        write_u32(result.wrapping_add(0x64C) as usize, 0);
        write_u32(result.wrapping_add(0x680) as usize, 0);
        call1(0x8006_9020, result.wrapping_add(0x6A8));
        write_u32(result.wrapping_add(0x6C4) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x6C8));
        call1(0x8016_9CD0, result.wrapping_add(0x708));
        call1(0x8016_9CD0, result.wrapping_add(0x748));
        write_u32(result.wrapping_add(0x788) as usize, 0);
        write_u32(result.wrapping_add(0x78C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x790) as usize, 0);
        write_u32(result.wrapping_add(0x794) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x798));
        write_u32(result.wrapping_add(0x78C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x7B4) as usize, 0);
        write_u32(result.wrapping_add(0x7B8) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x7BC) as usize, 0);
        write_u32(result.wrapping_add(0x7C0) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x7C4));
        write_u32(result.wrapping_add(0x7B8) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x7E0) as usize, 0);
        write_u32(result.wrapping_add(0x7E4) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x7E8) as usize, 0);
        write_u32(result.wrapping_add(0x7EC) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x7F0));
        write_u32(result.wrapping_add(0x7E4) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x80C) as usize, 0);
        call1(0x8016_A740, result.wrapping_add(0x840));
        write_u32(result.wrapping_add(0x85C) as usize, 0x8031_7860);
        let global = read_f32(platform::rel(0x80B2_E768usize));
        write_f32(result.wrapping_add(0x86C) as usize, global);
        write_u32(result.wrapping_add(0x870) as usize, 0);
        write_u32(result.wrapping_add(0x874) as usize, 0);
    }
    result
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8C7E0` (`d_enemiesNP`), 624 bytes.
pub unsafe fn step_through_80a8e190_80a8c7e0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x80B2_E770usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_8c4 = read_f32(this + 0x8C4);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4_2 = read_f32(this + 0xB4);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_878 = read_f32(this + 0x878);
    write_f32(this + 0x81C, field_ac);
    write_f32(this + 0x820, field_b0_2);
    write_f32(this + 0x824, field_b4);
    write_f32(this + 0x810, field_ac_2);
    write_f32(this + 0x814, fadds(f64::from(field_8c4), f64::from(fadds(f64::from(field_b0), f64::from(global)))));
    write_f32(this + 0x818, field_b4_2);
    write_f32(this + 0x860, field_ac);
    write_f32(this + 0x864, field_b0_2);
    write_f32(this + 0x868, field_b4);
    write_f32(this + 0x86C, field_878);
    let object_85c = read_u32(this + 0x85C) as usize;
    write_f32(stack + 4, field_ac);
    let method_2 = read_u32(object_85c + 0xC) as usize;
    write_f32(stack + 8, field_b0_2);
    write_f32(stack + 0xC, field_b4);
    let method_call = platform::guest_fn!(method_2, fn(u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x85C) as u32, fadds(f64::from(field_8c4), f64::from(fadds(f64::from(field_b0), f64::from(global)))), field_b4, field_b0_2, field_ac, field_b4_2, field_878);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394_2 + 0x28) as usize;
    let result_3 = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result_3 as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_4 = call2(method_4, result_3, platform::rel(0x80B7_3DB4u32));
    if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
        call1(platform::rel(0x80A8_E190usize), this as u32);
        let result_6 = call1(platform::rel(0x80A8_DEF0usize), this as u32);
        let result_7 = call1(0x8006_A1F0, result_6);
        if result_7 & 0xFF != 0 {
            let field_89e = u32::from(read_u8(this + 0x89E));
            if field_89e == 0 {
                write_u8(this + 0x89E, 1);
                let result_8 = call2(0x8023_A190, (this + 0x540) as u32, platform::rel(0x80B4_F624u32));
                write_u32(stack, result_8);
                call5(0x8016_5FD0, (this + 0x5BC) as u32, (this + 0x544) as u32, stack as u32, 0, 1);
                let global_2 = read_f32(platform::rel(0x80B2_E780usize));
                let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
                method_call((this + 0x5BC) as u32, 0, global_2);
                let object_544 = read_u32(this + 0x544) as usize;
                let method_5 = read_u32(object_544 + 0x18) as usize;
                call2(method_5, (this + 0x544) as u32, (this + 0x5BC) as u32);
                write_u8(this + 0x87C, 1);
            }
        }
        let field_8c0 = u32::from(read_u8(this + 0x8C0));
        if field_8c0 != 0 {
            call1(platform::rel(0x80A8_E240usize), this as u32);
        }
        let field_8bc = read_u32(this + 0x8BC);
        if (field_8bc as i32) > 0 {
            write_u32(this + 0x8BC, field_8bc.wrapping_sub(1));
        }
        let field_8bc_2 = read_u32(this + 0x8BC);
        if (field_8bc_2 as i32) <= 0 {
            let field_b0_3 = read_f32(this + 0xB0);
            let global_3 = read_f32(platform::rel(0x80B2_E7C0usize));
            let field_ac_3 = read_f32(this + 0xAC);
            let global_4 = read_f32(platform::rel(0x80B2_E7E8usize));
            let field_b4_3 = read_f32(this + 0xB4);
            write_f32(stack + 0x18, field_b4_3);
            let global_5 = read_u32(0x8042_9DD0);
            write_f32(stack + 0x10, fadds(f64::from(field_ac_3), f64::from(global_4)));
            write_f32(stack + 0x14, fadds(f64::from(field_b0_3), f64::from(global_3)));
            let method_call = platform::guest_fn!(0x8007_8470, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
            method_call(global_5, 2, 4, fadds(f64::from(field_ac_3), f64::from(global_4)), fadds(f64::from(field_b0_3), f64::from(global_3)), field_b4_3, field_ac_3);
            let result_14 = call1(0x800B_2ED0, 0xC8);
            write_u32(this + 0x8BC, result_14);
        }
    }
    call1(platform::rel(0x80A8_BFA0usize), (this + 0x6A8) as u32);
    let object_620 = read_u32(this + 0x620) as usize;
    let method_6 = read_u32(object_620 + 0x14) as usize;
    call1(method_6, (this + 0x620) as u32);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_7 = read_u32(object_544_2 + 0x1C) as usize;
    call1(method_7, (this + 0x544) as u32);
    let object_5ec = read_u32(this + 0x5EC) as usize;
    let method_8 = read_u32(object_5ec + 0x14) as usize;
    call1(method_8, (this + 0x5EC) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_9 = read_u32(object_5bc + 0x14) as usize;
    call1(method_9, (this + 0x5BC) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8CBB0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_8016a5d0_80a8cbb0(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_584 = read_u32(this + 0x584) as usize;
        let method = read_u32(object_584 + 0x10) as usize;
        call1(method, (this + 0x584) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x10) as usize;
        call1(method_2, (this + 0x544) as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8CCC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8ccc0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8D360` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8d360() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8D420` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8d420() {
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A8D670` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a8d670(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8D680` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8015f200_80a8d680(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let field_459 = u32::from(read_u8(this + 0x459));
    let chosen: u32;
    if field_459 == 1 {
        chosen = 0x7FFF;
    } else {
        chosen = 0xFFFF_8001;
    }
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack, field_104 as u16);
    call5(0x8015_F200, stack as u32, chosen, 8, 0x200, 8);
    let local_8 = read_u16(stack) as i16 as u32;
    write_u16(this + 0x104, local_8 as u16);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_459_2 = u32::from(read_u8(this + 0x459));
    if field_459_2 == 0 {
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        write_u16(this + 0x102, field_102.wrapping_add(0x2D8) as u16);
    } else {
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        write_u16(this + 0x102, field_102_2.wrapping_sub(0x2D8) as u16);
    }
    let result_5 = call1(platform::rel(0x80A8_C210usize), (this + 0x6A8) as u32);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8D740` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_800b8700_80a8d740(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_E854usize));
    let global_2 = read_f32(platform::rel(0x80B2_E858usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_E850usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_E7FCusize));
    write_u32(stack + 0x20, 0);
    let global_5 = read_f32(platform::rel(0x80B2_E768usize));
    write_u32(stack + 0x24, 0);
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_3)));
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global_4);
    write_u32(stack + 0x18, 2);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_3)));
    write_f32(stack + 0x24, field_b4);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global_2);
    write_f32(stack + 0x30, global_4);
    write_f32(stack + 0x34, global_5);
    write_f32(stack + 0x38, global_5);
    write_f32(stack + 0x3C, global_5);
    write_f32(stack + 0x40, global_5);
    write_f32(stack + 0x44, global_5);
    write_f32(stack + 0x48, global_5);
    write_f32(stack + 0x4C, global_5);
    write_f32(stack + 0x50, global_5);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_E768u32), global_4, global_2, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_3)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8D860` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80166f10_80a8d860(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E768usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x5EC), 0, global);
    let global_2 = read_f32(platform::rel(0x80B2_E768usize));
    let method_call = platform::guest_fn!(0x8016_7B40, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x620), 0, global_2);
    let global_3 = read_f32(platform::rel(0x80B2_E768usize));
    let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x5BC), 0, global_3);
    let global_4 = read_f32(platform::rel(0x80B2_E768usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x584), global_4);
    let result_5 = call1(0x800A_7E90, arg3);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8D8E0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80a8c290_80a8d8e0(this: usize, arg4: u32, arg5: u32, value1: f32, value2: f32) -> u32 {
    let field_89e = u32::from(read_u8(this + 0x89E));
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: f32;
    let chosen_4: f32;
    if field_89e != 0 {
        let field_878 = read_f32(this + 0x878);
        let global = read_f32(platform::rel(0x80B2_E7FCusize));
        let global_2 = read_f32(platform::rel(0x80B2_E7D4usize));
        write_f32(this + 0x878, fsubs(f64::from(field_878), f64::from(global)));
        if fsubs(f64::from(field_878), f64::from(global)) <= global_2 {
            write_f32(this + 0x878, global_2);
            write_u8(this + 0x89E, 0);
        }
        chosen = platform::rel(0x80B3_0000u32);
        chosen_2 = platform::rel(0x80B3_0000u32);
        chosen_3 = fsubs(f64::from(field_878), f64::from(global));
        chosen_4 = field_878;
    } else {
        chosen = arg4;
        chosen_2 = arg5;
        chosen_3 = value1;
        chosen_4 = value2;
    }
    let method_call = platform::guest_fn!(platform::rel(0x80A8_C290usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x6A8) as u32, chosen, chosen_2, chosen_3, chosen_4);
    let result_2 = call1(0x800A_7F40, this as u32);
    result_2
}

/// Calls `0x800A7F30`.
///
/// # Original (untabled)
/// - Address: `0x80A8D960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a7f30_80a8d960(arg3: u32) -> u32 {
    let result = call1(0x800A_7F30, arg3);
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8E2D0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_8016a780_80a8e2d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x840), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x6A8) != 0 {
            call2(0x8016_5E70, arg3.wrapping_add(0x7E4), 0xFFFF_FFFF);
            call2(0x8016_76A0, arg3.wrapping_add(0x7B8), 0xFFFF_FFFF);
            call2(0x8016_76A0, arg3.wrapping_add(0x78C), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x748), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x708), 0xFFFF_FFFF);
            call2(0x8016_9D20, arg3.wrapping_add(0x6C8), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x6A8), 0xFFFF_FFFF);
        }
        call2(0x8016_76A0, arg3.wrapping_add(0x620), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x5EC), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8E3F0` (`d_enemiesNP`), 1056 bytes.
pub unsafe fn step_through_8015f7c0_80a8e3f0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B4_F940usize));
    let global_2 = read_u32(platform::rel(0x80B4_F944usize));
    let global_3 = read_u32(platform::rel(0x80B4_F948usize));
    let global_4 = read_u32(platform::rel(0x80B4_F94Cusize));
    let global_5 = read_u32(platform::rel(0x80B4_F950usize));
    let global_6 = read_u32(platform::rel(0x80B4_F954usize));
    let global_7 = read_u32(platform::rel(0x80B4_F958usize));
    let global_8 = read_u32(platform::rel(0x80B4_F95Cusize));
    let global_9 = read_u32(platform::rel(0x80B4_F960usize));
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
    method_call(platform::rel(0x80B7_3CB8u32), platform::rel(0x80B4_F9F4u32), platform::rel(0x80B4_F958u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_3CB8usize), platform::rel(0x80B4_FAD4u32));
    write_u32(platform::rel(0x80B7_3CC4usize), local_b0);
    write_u32(platform::rel(0x80B7_3CC8usize), local_b4);
    write_u32(platform::rel(0x80B7_3CCCusize), local_b8);
    write_u32(platform::rel(0x80B7_3CD0usize), local_a4);
    write_u32(platform::rel(0x80B7_3CD4usize), local_a8);
    write_u32(platform::rel(0x80B7_3CD8usize), local_ac);
    write_u32(platform::rel(0x80B7_3CDCusize), local_98);
    write_u32(platform::rel(0x80B7_3CE0usize), local_9c);
    write_u32(platform::rel(0x80B7_3CE4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3CB8u32), platform::rel(0x80A8_E810u32), platform::rel(0x80B7_3CA8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80B4_F964usize));
    let global_11 = read_u32(platform::rel(0x80B4_F968usize));
    let global_12 = read_u32(platform::rel(0x80B4_F96Cusize));
    let global_13 = read_u32(platform::rel(0x80B4_F970usize));
    let global_14 = read_u32(platform::rel(0x80B4_F974usize));
    let global_15 = read_u32(platform::rel(0x80B4_F978usize));
    let global_16 = read_u32(platform::rel(0x80B4_F97Cusize));
    let global_17 = read_u32(platform::rel(0x80B4_F980usize));
    let global_18 = read_u32(platform::rel(0x80B4_F984usize));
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
    method_call(platform::rel(0x80B7_3CF8u32), platform::rel(0x80B4_FA18u32), platform::rel(0x80B4_F97Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_3CF8usize), platform::rel(0x80B4_FAD4u32));
    write_u32(platform::rel(0x80B7_3D04usize), local_8c);
    write_u32(platform::rel(0x80B7_3D08usize), local_90);
    write_u32(platform::rel(0x80B7_3D0Cusize), local_94);
    write_u32(platform::rel(0x80B7_3D10usize), local_80);
    write_u32(platform::rel(0x80B7_3D14usize), local_84);
    write_u32(platform::rel(0x80B7_3D18usize), local_88);
    write_u32(platform::rel(0x80B7_3D1Cusize), local_74);
    write_u32(platform::rel(0x80B7_3D20usize), local_78);
    write_u32(platform::rel(0x80B7_3D24usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3CF8u32), platform::rel(0x80A8_E810u32), platform::rel(0x80B7_3CE8u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80B4_F988usize));
    let global_20 = read_u32(platform::rel(0x80B4_F98Cusize));
    let global_21 = read_u32(platform::rel(0x80B4_F990usize));
    let global_22 = read_u32(platform::rel(0x80B4_F994usize));
    let global_23 = read_u32(platform::rel(0x80B4_F998usize));
    let global_24 = read_u32(platform::rel(0x80B4_F99Cusize));
    let global_25 = read_u32(platform::rel(0x80B4_F9A0usize));
    let global_26 = read_u32(platform::rel(0x80B4_F9A4usize));
    let global_27 = read_u32(platform::rel(0x80B4_F9A8usize));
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
    method_call(platform::rel(0x80B7_3D38u32), platform::rel(0x80B4_FA38u32), platform::rel(0x80B4_F9A0u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_3D38usize), platform::rel(0x80B4_FAD4u32));
    write_u32(platform::rel(0x80B7_3D44usize), local_68);
    write_u32(platform::rel(0x80B7_3D48usize), local_6c);
    write_u32(platform::rel(0x80B7_3D4Cusize), local_70);
    write_u32(platform::rel(0x80B7_3D50usize), local_5c);
    write_u32(platform::rel(0x80B7_3D54usize), local_60);
    write_u32(platform::rel(0x80B7_3D58usize), local_64);
    write_u32(platform::rel(0x80B7_3D5Cusize), local_50);
    write_u32(platform::rel(0x80B7_3D60usize), local_54);
    write_u32(platform::rel(0x80B7_3D64usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3D38u32), platform::rel(0x80A8_E810u32), platform::rel(0x80B7_3D28u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80B4_F9ACusize));
    let global_29 = read_u32(platform::rel(0x80B4_F9B0usize));
    let global_30 = read_u32(platform::rel(0x80B4_F9B4usize));
    let global_31 = read_u32(platform::rel(0x80B4_F9B8usize));
    let global_32 = read_u32(platform::rel(0x80B4_F9BCusize));
    let global_33 = read_u32(platform::rel(0x80B4_F9C0usize));
    let global_34 = read_u32(platform::rel(0x80B4_F9C4usize));
    let global_35 = read_u32(platform::rel(0x80B4_F9C8usize));
    let global_36 = read_u32(platform::rel(0x80B4_F9CCusize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A8_E8E0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B4_F9C4u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B7_3D74u32), platform::rel(0x80B4_FA5Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_3D80usize), local_44);
    write_u32(platform::rel(0x80B7_3D84usize), local_48);
    write_u32(platform::rel(0x80B7_3D88usize), local_4c);
    write_u32(platform::rel(0x80B7_3D8Cusize), local_38);
    write_u32(platform::rel(0x80B7_3D90usize), local_3c);
    write_u32(platform::rel(0x80B7_3D94usize), local_40);
    write_u32(platform::rel(0x80B7_3D98usize), local_2c);
    write_u32(platform::rel(0x80B7_3D9Cusize), local_30);
    write_u32(platform::rel(0x80B7_3DA0usize), local_34);
    write_u32(platform::rel(0x80B7_3D74usize), platform::rel(0x80B4_FAA0u32));
    write_u32(platform::rel(0x80B7_3DA4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3D74u32), platform::rel(0x80A8_E870u32), platform::rel(0x80B7_3D68u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80B4_F9D0usize));
    let global_38 = read_u32(platform::rel(0x80B4_F9D4usize));
    let global_39 = read_u32(platform::rel(0x80B4_F9D8usize));
    let global_40 = read_u32(platform::rel(0x80B4_F9DCusize));
    let global_41 = read_u32(platform::rel(0x80B4_F9E0usize));
    let global_42 = read_u32(platform::rel(0x80B4_F9E4usize));
    let global_43 = read_u32(platform::rel(0x80B4_F9E8usize));
    let global_44 = read_u32(platform::rel(0x80B4_F9ECusize));
    let global_45 = read_u32(platform::rel(0x80B4_F9F0usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80A8_E8D0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B4_F9E8u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_3DB4u32), platform::rel(0x80B4_FA80u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3DC0usize), local_20);
    write_u32(platform::rel(0x80B7_3DC4usize), local_24);
    write_u32(platform::rel(0x80B7_3DC8usize), local_28);
    write_u32(platform::rel(0x80B7_3DCCusize), local_14);
    write_u32(platform::rel(0x80B7_3DD0usize), local_18);
    write_u32(platform::rel(0x80B7_3DD4usize), local_1c);
    write_u32(platform::rel(0x80B7_3DD8usize), local_8);
    write_u32(platform::rel(0x80B7_3DDCusize), local_c);
    write_u32(platform::rel(0x80B7_3DE0usize), local_10);
    write_u32(platform::rel(0x80B7_3DB4usize), platform::rel(0x80B4_FAA0u32));
    write_u32(platform::rel(0x80B7_3DE4usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_3DB4u32), platform::rel(0x80A8_E870u32), platform::rel(0x80B7_3DA8u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8E8F0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a8e9d0_80a8e8f0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A8_E9D0usize), field_30);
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
/// - Address: `0x80A8EB40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a8eb40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8ECB0` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_8008c260_80a8ecb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8008_C260, arg3.wrapping_add(0x68C), 0xFFFF_FFFF);
            call2(0x8008_C260, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
            call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x584) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x800B86F0`.
///
/// # Original (untabled)
/// - Address: `0x80A8ED60` (`d_enemiesNP`), 260 bytes.
pub unsafe fn call_800b86f0_80a8ed60(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E89Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_E898usize));
    let global_3 = read_f32(platform::rel(0x80B2_E8A0usize));
    let global_4 = read_f32(platform::rel(0x80B2_E8A4usize));
    let global_5 = read_f32(platform::rel(0x80B2_E8A8usize));
    let global_6 = read_f32(platform::rel(0x80B2_E8ACusize));
    let global_7 = read_f32(platform::rel(0x80B2_E8B0usize));
    write_u8(this + 0x36D, 0);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_4);
    write_f32(this + 0x604, global);
    write_f32(this + 0x608, global_5);
    write_f32(this + 0x60C, global_6);
    write_f32(this + 0x610, global_5);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x768, global_7);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, 1, 0, 6, global_6, global_5, global_4, global_3, global, global_2);
    let field_764 = read_u32(this + 0x764);
    if field_764 == 0 {
        let global_8 = read_f32(platform::rel(0x80B2_E89Cusize));
        let global_9 = read_f32(platform::rel(0x80B2_E8B4usize));
        let global_10 = read_f32(platform::rel(0x80B2_E8B8usize));
        write_f32(this + 0x114, global_9);
        write_f32(this + 0xE8, global_8);
        write_f32(this + 0xEC, global_8);
        write_f32(this + 0xF0, global_8);
        write_f32(this + 0xF4, global_8);
        write_f32(this + 0xF8, global_10);
        write_f32(this + 0xFC, global_8);
    } else {
        let global_11 = read_f32(platform::rel(0x80B2_E89Cusize));
        write_f32(this + 0x114, global_11);
        write_f32(this + 0xE8, global_11);
        write_f32(this + 0xEC, global_11);
        write_f32(this + 0xF0, global_11);
        write_f32(this + 0xF4, global_11);
        write_f32(this + 0xF8, global_11);
        write_f32(this + 0xFC, global_11);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8EE70` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_800b8700_80a8ee70(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_E898usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_764 = read_u32(this + 0x764);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(stack + 0x14, field_b4);
    if field_764 == 1 {
        let global_2 = read_f32(platform::rel(0x80B2_E8BCusize));
        write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    }
    write_u32(stack + 0x1C, 0);
    let local_14 = read_f32(stack + 0xC);
    let global_3 = read_f32(platform::rel(0x80B2_E8C0usize));
    write_u32(stack + 0x28, 0);
    let global_4 = read_f32(platform::rel(0x80B2_E8C4usize));
    write_u32(stack + 0x2C, 0);
    let global_5 = read_f32(platform::rel(0x80B2_E8C8usize));
    write_u32(stack + 0x30, 0);
    let local_1c = read_f32(stack + 0x14);
    write_u32(stack + 0x24, 0);
    let local_18 = read_f32(stack + 0x10);
    write_u32(stack + 0x20, 0);
    let global_6 = read_f32(platform::rel(0x80B2_E89Cusize));
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0x14);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_5);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_4);
    write_f32(stack + 0x30, global_5);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_E898u32), global_5, global_4, global_3, local_1c, local_18, local_14);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A8EFB0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn test_state_80a8efb0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_E8A0usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    let global_2 = read_f32(platform::rel(0x80B2_E8CCusize));
    let global_3 = read_f32(platform::rel(0x80B2_E8D0usize));
    if fadds(f64::from(global_2), f64::from(field_b0)) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global_3)) {
        return 0;
    }
    let global_4 = read_f32(platform::rel(0x80B2_E8D8usize));
    let global_5 = read_f32(platform::rel(0x80B2_E8D4usize));
    let field_ac = read_f32(this + 0xAC);
    if fadds(f64::from(global_5), f64::from(field_ac)) < fsubs(f64::from(field_38), f64::from(global_4)) {
        return 0;
    }
    ((u32::from(fsubs(f64::from(field_ac), f64::from(global_5)) > fadds(f64::from(global_4), f64::from(fadds(f64::from(field_38), f64::from(field_40)))))).leading_zeros()) >> 5
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F060` (`d_enemiesNP`), 504 bytes.
pub unsafe fn step_through_801662f0_80a8f060(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_760 = read_u32(this + 0x760);
    let chosen: u32;
    if field_760 != 0 {
        chosen = 1;
    } else {
        write_u16(this + 0x500, 0x10);
        let object_4 = read_u32(arg5 + 4) as usize;
        let global = read_f32(platform::rel(0x80B2_E89Cusize));
        let field_e8 = read_f32(object_4 + 0xE8);
        let field_77a = u32::from(read_u16(this + 0x77A));
        write_u16(this + 0x77A, field_77a.wrapping_sub(1) as u16);
        let chosen_2: u32;
        if field_77a.wrapping_sub(1) & 0xFFFF != 0 {
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x5BC) as u32, 0, (u32::from(field_e8 >= global)).leading_zeros(), global);
            let global_2 = read_f32(platform::rel(0x80B2_E8DCusize));
            let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
            method_call((this + 0x5BC) as u32, 0, global_2);
            call3(0x8009_7E50, this as u32, arg4, arg5 as u32);
            let field_77a_2 = u32::from(read_u16(this + 0x77A));
            if field_77a_2 == 2 {
                let global_3 = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32);
                call4(0x8019_7F00, global_3, 0x1AD, (stack + 0x10) as u32, 0);
            } else {
                let global_4 = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
                call4(0x8019_7F00, global_4, 0x1AE, (stack + 8) as u32, 0);
            }
            chosen_2 = 0;
        } else {
            let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, u32, f32) -> u32);
            method_call((stack + 0x18) as u32, this as u32, (u32::from(field_e8 >= global)).leading_zeros(), global);
            let global_5 = read_u32(0x8042_9D40);
            call5(0x8006_6630, global_5, (stack + 0x18) as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 3, 0);
            let global_6 = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            call4(0x8019_7F00, global_6, 0x17B, stack as u32, 0);
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_12 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_12 as usize));
            if (field_0 as i8 as u32) <= 3 {
                let global_7 = read_u32(0x8042_A050);
                let result_13 = call1(0x8009_F6D0, (this + 0x510) as u32);
                let global_8 = read_f32(0x8042_CC88);
                let global_9 = read_f32(0x8042_CC8C);
                let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
                method_call(global_7, this as u32, result_13, field_0 as i8 as u32, global_8, global_9);
            }
            write_u32(this + 0x760, 1);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let field_4 = read_u32(arg5 + 4);
            let method_2 = read_u32(object_60_2 + 0x140) as usize;
            call2(method_2, this as u32, field_4);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0x3FC`.
///
/// # Original (untabled)
/// - Address: `0x80A8F260` (`d_enemiesNP`), 76 bytes.
pub unsafe fn call_slot_3fc_80a8f260(_arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_E8E0usize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let method = read_u32(object_60 + 0x3FC) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(object_4 as u32, 1, 0, 0, global, field_e8);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F2B0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn step_through_8008c330_80a8f2b0(arg3: u32) -> u32 {
    call1(0x8008_C330, arg3.wrapping_add(0x148));
    call1(0x8008_C330, arg3.wrapping_add(0x5E8));
    let result_3 = call1(0x8008_C330, arg3.wrapping_add(0x68C));
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F370` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_virtual_80a8f370(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_8004);
    (((0u32.wrapping_sub(result_2) | result_2) >> 31).leading_zeros()) >> 5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8F3D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8f3d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8F3E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8f3e0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A8F3F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a8f3f0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A8F400` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a8f400() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A8F410` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a8f410() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F420` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a8f420(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1B0, stack as u32, 0);
    result_2
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A8F4C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a8f4c0() -> u32 {
    1
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A8F4D0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a8f4d0() -> f32 {
    let global = read_f32(platform::rel(0x80B2_E8E4usize));
    global
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F4E0` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8008c260_80a8f4e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x68C), 0xFFFF_FFFF);
                call2(0x8008_C260, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
                call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x584) != 0 {
                    call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
                }
                call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F670` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_8008c260_80a8f670(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8008_C260, arg3.wrapping_add(0x68C), 0xFFFF_FFFF);
            call2(0x8008_C260, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
            call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x584) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls `0x800B86F0`.
///
/// # Original (untabled)
/// - Address: `0x80A8F720` (`d_enemiesNP`), 124 bytes.
pub unsafe fn call_800b86f0_80a8f720(this: usize) -> u32 {
    write_u8(this + 0x36D, 0);
    let global = read_f32(platform::rel(0x80B2_E904usize));
    let global_2 = read_f32(platform::rel(0x80B2_E900usize));
    let global_3 = read_f32(platform::rel(0x80B2_E908usize));
    let global_4 = read_f32(platform::rel(0x80B2_E90Cusize));
    let global_5 = read_f32(platform::rel(0x80B2_E910usize));
    let global_6 = read_f32(platform::rel(0x80B2_E914usize));
    let global_7 = read_f32(platform::rel(0x80B2_E918usize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_4);
    write_f32(this + 0x604, global);
    write_f32(this + 0x608, global_5);
    write_f32(this + 0x60C, global_6);
    write_f32(this + 0x610, global_5);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x768, global_7);
    let method_call = platform::guest_fn!(0x800B_86F0, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, 1, 0, 6, platform::rel(0x80B2_E900u32), global_6, global_5, global_4, global_3, global, global_2);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F7A0` (`d_enemiesNP`), 312 bytes.
pub unsafe fn step_through_800b8700_80a8f7a0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_E900usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_764 = read_u32(this + 0x764);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(stack + 0x14, field_b4);
    if field_764 == 1 {
        let global_2 = read_f32(platform::rel(0x80B2_E91Cusize));
        write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    }
    write_u32(stack + 0x1C, 0);
    let local_14 = read_f32(stack + 0xC);
    let global_3 = read_f32(platform::rel(0x80B2_E920usize));
    write_u32(stack + 0x28, 0);
    let global_4 = read_f32(platform::rel(0x80B2_E924usize));
    write_u32(stack + 0x2C, 0);
    let global_5 = read_f32(platform::rel(0x80B2_E928usize));
    write_u32(stack + 0x30, 0);
    let local_1c = read_f32(stack + 0x14);
    write_u32(stack + 0x24, 0);
    let local_18 = read_f32(stack + 0x10);
    write_u32(stack + 0x20, 0);
    let global_6 = read_f32(platform::rel(0x80B2_E904usize));
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0x14);
    write_f32(stack + 0x1C, local_14);
    write_f32(stack + 0x20, local_18);
    write_f32(stack + 0x24, local_1c);
    write_f32(stack, global_3);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_5);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_4);
    write_f32(stack + 0x30, global_5);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_E900u32), global_5, global_4, global_3, local_1c, local_18, local_14);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8F8E0` (`d_enemiesNP`), 504 bytes.
pub unsafe fn step_through_801662f0_80a8f8e0(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_760 = read_u32(this + 0x760);
    let chosen: u32;
    if field_760 != 0 {
        chosen = 1;
    } else {
        write_u16(this + 0x500, 0x10);
        let object_4 = read_u32(arg5 + 4) as usize;
        let global = read_f32(platform::rel(0x80B2_E904usize));
        let field_e8 = read_f32(object_4 + 0xE8);
        let field_778 = u32::from(read_u16(this + 0x778));
        write_u16(this + 0x778, field_778.wrapping_sub(1) as u16);
        let chosen_2: u32;
        if field_778.wrapping_sub(1) & 0xFFFF != 0 {
            let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, u32, f32) -> u32);
            method_call((this + 0x5BC) as u32, 0, (u32::from(field_e8 >= global)).leading_zeros(), global);
            let global_2 = read_f32(platform::rel(0x80B2_E92Cusize));
            let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
            method_call((this + 0x5BC) as u32, 0, global_2);
            call3(0x8009_7E50, this as u32, arg4, arg5 as u32);
            let field_778_2 = u32::from(read_u16(this + 0x778));
            if field_778_2 == 2 {
                let global_3 = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32);
                call4(0x8019_7F00, global_3, 0x1AD, (stack + 0x10) as u32, 0);
            } else {
                let global_4 = read_u32(0x8042_9D5C);
                call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
                call4(0x8019_7F00, global_4, 0x1AE, (stack + 8) as u32, 0);
            }
            chosen_2 = 0;
        } else {
            let method_call = platform::guest_fn!(0x8006_CED0, fn(u32, u32, u32, f32) -> u32);
            method_call((stack + 0x18) as u32, this as u32, (u32::from(field_e8 >= global)).leading_zeros(), global);
            let global_5 = read_u32(0x8042_9D40);
            call5(0x8006_6630, global_5, (stack + 0x18) as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 3, 0);
            let global_6 = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            call4(0x8019_7F00, global_6, 0x17B, stack as u32, 0);
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_12 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_12 as usize));
            if (field_0 as i8 as u32) <= 3 {
                let global_7 = read_u32(0x8042_A050);
                let result_13 = call1(0x8009_F6D0, (this + 0x510) as u32);
                let global_8 = read_f32(0x8042_CC88);
                let global_9 = read_f32(0x8042_CC8C);
                let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
                method_call(global_7, this as u32, result_13, field_0 as i8 as u32, global_8, global_9);
            }
            write_u32(this + 0x760, 1);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let field_4 = read_u32(arg5 + 4);
            let method_2 = read_u32(object_60_2 + 0x140) as usize;
            call2(method_2, this as u32, field_4);
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8FAE0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_80096ca0_80a8fae0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_f32(platform::rel(0x80B2_E930usize));
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let method = read_u32(object_60 + 0x3FC) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(object_4 as u32, 1, 0, 0, global, field_e8);
    call2(0x8009_6CA0, arg3, object_4 as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8FB50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8fb50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A8FB60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a8fb60() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8FB70` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a8fb70(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1AB, stack as u32, 0);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A8FC10` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a8fc10() -> f32 {
    let global = read_f32(platform::rel(0x80B2_E934usize));
    global
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A8FC20` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8008c260_80a8fc20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call2(0x8008_C260, arg3.wrapping_add(0x68C), 0xFFFF_FFFF);
                call2(0x8008_C260, arg3.wrapping_add(0x5E8), 0xFFFF_FFFF);
                call2(0x8016_5E70, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x584) != 0 {
                    call2(0x8016_8D80, arg3.wrapping_add(0x584), 0);
                }
                call2(0x8016_9D20, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80A8FDB0` (`d_enemiesNP`), 152 bytes.
pub unsafe fn test_state_80a8fdb0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B2_E964usize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_44 = read_f32(pointer + 0x44);
    let field_b0 = read_f32(this + 0xB0);
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    if field_b0 > fsubs(f64::from(field_3c), f64::from(global)) {
        return 0;
    }
    let global_2 = read_f32(platform::rel(0x80B2_E968usize));
    if fadds(f64::from(global_2), f64::from(field_b0)) < fsubs(f64::from(fsubs(f64::from(field_3c), f64::from(field_44))), f64::from(global)) {
        return 0;
    }
    let global_3 = read_f32(platform::rel(0x80B2_E96Cusize));
    let field_ac = read_f32(this + 0xAC);
    if fadds(f64::from(global_3), f64::from(field_ac)) < field_38 {
        return 0;
    }
    ((u32::from(fsubs(f64::from(field_ac), f64::from(global_3)) > fadds(f64::from(field_38), f64::from(field_40)))).leading_zeros()) >> 5
}

/// Stores 25 fields, starting at `+0xDC`.
///
/// # Original (untabled)
/// - Address: `0x80A8FE50` (`d_enemiesNP`), 156 bytes.
pub unsafe fn copy_into_dc_80a8fe50(this: usize) -> f32 {
    let field_764 = read_u32(this + 0x764);
    let global = read_f32(platform::rel(0x80B2_E970usize));
    let global_2 = read_f32(platform::rel(0x80B2_E974usize));
    let global_3 = read_f32(platform::rel(0x80B2_E964usize));
    let global_4 = read_f32(platform::rel(0x80B2_E978usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_4);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_u8(this + 0x36D, 4);
    if field_764 == 0 {
        let global_5 = read_f32(platform::rel(0x80B2_E97Cusize));
        let global_6 = read_f32(platform::rel(0x80B2_E980usize));
        write_f32(this + 0x114, global_5);
        write_f32(this + 0xE8, global_2);
        write_f32(this + 0xEC, global_2);
        write_f32(this + 0xF0, global_2);
        write_f32(this + 0xF4, global_2);
        write_f32(this + 0xF8, global_6);
        write_f32(this + 0xFC, global_2);
        return global_5;
    }
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global_2);
    global_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80A90000` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_0_80a90000() -> f32 {
    let global = read_f32(platform::rel(0x80B2_E984usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90010() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90020` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90020() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90230` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90230() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90240` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90240() {
}

/// Writes fixed values, starting at `+0x5B8`.
///
/// # Original (untabled)
/// - Address: `0x80A90310` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_5b8_80a90310(this: usize) {
    write_u8(this + 0x5B8, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90470` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90470() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90480` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90480() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90690` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a90690(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1AF, stack as u32, 0);
    result_2
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A906E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a906e0() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A906F0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a906f0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1A8, stack as u32, 0);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90A20` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a90a20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A90AB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a90ab0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90CF0` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80030140_80a90cf0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_EA20usize));
    let method_call = platform::guest_fn!(0x8003_0140, fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B5_04ECu32), 0, global);
    let result_2 = call1(0x800B_2EE0, 0xA);
    write_u32(this + 0x770, result_2.wrapping_add(0xA));
    let result_3 = call1(0x800B_2EE0, 0x64);
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x774, result_3 & 7);
    let chosen: u32;
    if (field_4 >> 4) & 1 != 0 {
        let result_4 = call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_E9A8u32), 0, platform::rel(0x80B2_E9B4u32));
        chosen = result_4;
    } else {
        chosen = result_3 & 7;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90D80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90d80() {
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90D90` (`d_enemiesNP`), 404 bytes.
pub unsafe fn step_through_8006cde0_80a90d90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 1 != 0 {
        let global = read_f32(platform::rel(0x80B2_EA20usize));
        write_f32(stack, global);
        call2(0x8006_FA40, (this + 0x1EC) as u32, stack as u32);
    }
    let result_4 = call1(0x8009_6F60, this as u32);
    if result_4 != 0 {
        let global_2 = read_f32(platform::rel(0x80B2_EA24usize));
        write_f32(this + 0xEC, global_2);
    }
    let result_5 = call2(0x8006_4740, this as u32, (stack + 8) as u32);
    if result_5 != 0 {
        let local_14 = read_f32(stack + 0xC);
        let local_10 = read_f32(stack + 8);
        let method_call = platform::guest_fn!(0x8016_11C0, fn(u32, f32, f32) -> u32);
        let result_6 = method_call(result_5, local_10, local_14.abs());
        call3(0x8015_F4F0, (this + 0x102) as u32, result_6 as i16 as u32, 0x600);
    }
    let global_3 = read_f32(platform::rel(0x80B2_EA28usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_5270, fn(u32, u32, f32, f32) -> u32);
    let result_8 = method_call(field_38f, 0, field_ac, fadds(f64::from(global_3), f64::from(field_b0)));
    if result_8 == 1 {
        let field_770 = read_u32(this + 0x770);
        if (field_770 as i32) > 0 {
            write_u32(this + 0x770, field_770.wrapping_sub(1));
            if field_770.wrapping_sub(1) == 0 {
                call1(platform::rel(0x80A9_0C20usize), this as u32);
                let field_774 = read_u32(this + 0x774);
                write_u32(this + 0x774, field_774.wrapping_add(1) & 7);
                let result_10 = call2(0x800B_2EE0, 0x28, field_774);
                write_u32(this + 0x770, result_10.wrapping_add(0x1E));
            }
        }
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let global_4 = read_f32(platform::rel(0x80B2_EA2Cusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_12 = method_call((this + 0x584) as u32, global_4);
    if result_12 == 0 {
        let global_5 = read_f32(platform::rel(0x80B2_EA30usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_13 = method_call((this + 0x584) as u32, global_5);
        if result_13 == 0 {
            let global_6 = read_f32(platform::rel(0x80B2_EA34usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_14 = method_call((this + 0x584) as u32, global_6);
            if result_14 == 0 {
                let global_7 = read_f32(platform::rel(0x80B2_EA38usize));
                let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                let result_15 = method_call((this + 0x584) as u32, global_7);
                if result_15 == 0 {
                    return result_15;
                }
            }
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2BC) as usize;
    let result_16 = call1(method_2, this as u32);
    result_16
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90F30` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80a90f30(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1A7, stack as u32, 0);
    result_2
}

/// Calls `0x80030140`.
///
/// # Original (untabled)
/// - Address: `0x80A90F80` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_80030140_80a90f80(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_EA20usize));
    let method_call = platform::guest_fn!(0x8003_0140, fn(u32, u32, u32, f32) -> u32);
    let result = method_call(arg3, platform::rel(0x80B5_04ECu32), 0, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A90FA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a90fa0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A90FB0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_80064740_80a90fb0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4740, this as u32, stack as u32);
    if result != 0 {
        let local_c = read_f32(stack + 4);
        let local_8 = read_f32(stack);
        let method_call = platform::guest_fn!(0x8016_11C0, fn(u32, f32, f32) -> u32);
        let result_2 = method_call(result, local_8, local_c.abs());
        call3(0x8015_F4F0, (this + 0x102) as u32, 0u32.wrapping_sub(result_2) as i16 as u32, 0x600);
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let global = read_f32(platform::rel(0x80B2_EA2Cusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x584) as u32, global);
    if result_5 == 0 {
        let global_2 = read_f32(platform::rel(0x80B2_EA30usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_6 = method_call((this + 0x584) as u32, global_2);
        if result_6 == 0 {
            let global_3 = read_f32(platform::rel(0x80B2_EA34usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_7 = method_call((this + 0x584) as u32, global_3);
            if result_7 == 0 {
                let global_4 = read_f32(platform::rel(0x80B2_EA38usize));
                let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                let result_8 = method_call((this + 0x584) as u32, global_4);
                if result_8 == 0 {
                    return result_8;
                }
            }
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2BC) as usize;
    let result_9 = call1(method_2, this as u32);
    result_9
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A910A0` (`d_enemiesNP`), 480 bytes.
pub unsafe fn step_through_80a91350_80a910a0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_07D0usize));
    let global_2 = read_u32(platform::rel(0x80B5_07D4usize));
    let global_3 = read_u32(platform::rel(0x80B5_07D8usize));
    let global_4 = read_u32(platform::rel(0x80B5_07DCusize));
    let global_5 = read_u32(platform::rel(0x80B5_07E0usize));
    let global_6 = read_u32(platform::rel(0x80B5_07E4usize));
    let global_7 = read_u32(platform::rel(0x80B5_07E8usize));
    let global_8 = read_u32(platform::rel(0x80B5_07ECusize));
    let global_9 = read_u32(platform::rel(0x80B5_07F0usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_1350usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80B5_07E8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80B7_3EB4u32), platform::rel(0x80B5_0818u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_3EC0usize), local_44);
    write_u32(platform::rel(0x80B7_3EC4usize), local_48);
    write_u32(platform::rel(0x80B7_3EC8usize), local_4c);
    write_u32(platform::rel(0x80B7_3ECCusize), local_38);
    write_u32(platform::rel(0x80B7_3ED0usize), local_3c);
    write_u32(platform::rel(0x80B7_3ED4usize), local_40);
    write_u32(platform::rel(0x80B7_3ED8usize), local_2c);
    write_u32(platform::rel(0x80B7_3EDCusize), local_30);
    write_u32(platform::rel(0x80B7_3EE0usize), local_34);
    write_u32(platform::rel(0x80B7_3EB4usize), platform::rel(0x80B5_0868u32));
    write_u32(platform::rel(0x80B7_3EE4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3EB4u32), platform::rel(0x80A9_12E0u32), platform::rel(0x80B7_3EA8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x80B5_07F4usize));
    let global_11 = read_u32(platform::rel(0x80B5_07F8usize));
    let global_12 = read_u32(platform::rel(0x80B5_07FCusize));
    let global_13 = read_u32(platform::rel(0x80B5_0800usize));
    let global_14 = read_u32(platform::rel(0x80B5_0804usize));
    let global_15 = read_u32(platform::rel(0x80B5_0808usize));
    let global_16 = read_u32(platform::rel(0x80B5_080Cusize));
    let global_17 = read_u32(platform::rel(0x80B5_0810usize));
    let global_18 = read_u32(platform::rel(0x80B5_0814usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_1340usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B5_080Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80B7_3EF4u32), platform::rel(0x80B5_0840u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_3F00usize), local_20);
    write_u32(platform::rel(0x80B7_3F04usize), local_24);
    write_u32(platform::rel(0x80B7_3F08usize), local_28);
    write_u32(platform::rel(0x80B7_3F0Cusize), local_14);
    write_u32(platform::rel(0x80B7_3F10usize), local_18);
    write_u32(platform::rel(0x80B7_3F14usize), local_1c);
    write_u32(platform::rel(0x80B7_3F18usize), local_8);
    write_u32(platform::rel(0x80B7_3F1Cusize), local_c);
    write_u32(platform::rel(0x80B7_3F20usize), local_10);
    write_u32(platform::rel(0x80B7_3EF4usize), platform::rel(0x80B5_0868u32));
    write_u32(platform::rel(0x80B7_3F24usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_3EF4u32), platform::rel(0x80A9_12E0u32), platform::rel(0x80B7_3EE8u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A91360` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a91440_80a91360(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A9_1440usize), field_30);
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
/// - Address: `0x80A915B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a915b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A91710` (`d_enemiesNP`), 196 bytes.
pub unsafe fn create_80a91710() -> u32 {
    let result = call1(0x8016_28C0, 0x728);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_0938u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B5_0938u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_8D10, result.wrapping_add(0x588));
        write_u32(result.wrapping_add(0x588) as usize, platform::rel(0x80B3_30E0u32));
        call1(0x802D_7AA0, result.wrapping_add(0x5C0));
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x6D4) as usize, 0);
        write_u32(result.wrapping_add(0x6D8) as usize, 0);
        write_u8(result.wrapping_add(0x6DC) as usize, 0);
        write_u8(result.wrapping_add(0x6DD) as usize, 0);
        write_u32(result.wrapping_add(0x6E0) as usize, 0);
        write_u32(result.wrapping_add(0x6E4) as usize, 0);
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A917E0` (`d_enemiesNP`), 540 bytes.
pub unsafe fn step_through_80a920d0_80a917e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8 = u32::from(read_u16(this + 8));
    write_u32(this + 0x704, 0);
    if field_8 == 0x54 {
        write_u32(this + 0x704, 1);
    }
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x6FC, field_b4);
    call2(platform::rel(0x80A9_20D0usize), this as u32, 0);
    call3(platform::rel(0x80A9_2320usize), this as u32, stack as u32, 0);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_EAD0usize));
    let field_704 = read_u32(this + 0x704);
    let global_2 = read_f32(platform::rel(0x80B2_EAD4usize));
    let global_3 = read_f32(platform::rel(0x80B2_EAC4usize));
    let global_4 = read_f32(platform::rel(0x80B2_EAC0usize));
    let global_5 = read_f32(platform::rel(0x80B2_EACCusize));
    let global_6 = read_f32(platform::rel(0x80B2_EAC8usize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u32(this + 0x708, 0x258);
    write_u32(this + 0x714, ((field_4 >> 16) & 0xF).wrapping_mul(0x258));
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_5);
    if field_704 == 1 {
        let global_7 = read_f32(platform::rel(0x80B2_EAD8usize));
        write_f32(this + 0xDC, global_7);
        write_f32(this + 0xE0, global_7);
        write_f32(this + 0xE4, global_7);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_3F38u32), field_4, 0x258, global, global_5, global_6, global_3, global_4);
    } else {
        if (field_4 >> 8) & 1 != 0 {
            let pointer = read_u32(0x8042_9DD0) as usize;
            let pointer_2 = read_u32(0x8042_9E00) as usize;
            let global_8 = read_f32(platform::rel(0x80B2_EADCusize));
            let field_9000c = read_f32(pointer + 0x0009_000C);
            let field_38 = read_f32(pointer_2 + 0x38);
            let global_9 = read_f32(platform::rel(0x80B2_EAD8usize));
            write_u8(this + 0x348, 0);
            write_f32(this + 0xDC, global_9);
            write_f32(this + 0xAC, fadds(f64::from(field_38), f64::from((f64::from(global_8) * f64::from(field_9000c)) as f32)));
            write_f32(this + 0xE0, global_9);
            write_f32(this + 0xE4, global_9);
            write_u16(this + 0x102, 0);
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B7_3F78u32), pointer_2 as u32, 0x258, fadds(f64::from(field_38), f64::from((f64::from(global_8) * f64::from(field_9000c)) as f32)), field_38, global_6, global_3, global_4);
        } else {
            let local_8 = read_f32(stack);
            if local_8 < global {
                write_u8(this + 0x348, 1);
            } else {
                write_u8(this + 0x348, 0);
            }
            let field_348 = u32::from(read_u8(this + 0x348));
            let global_10 = read_f32(platform::rel(0x80B2_EA7Cusize));
            write_f32(this + 0xDC, global_10);
            let field_7f4d1548 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B2_EAB8u32))) as usize) as i16 as u32;
            write_f32(this + 0xE0, global_10);
            write_f32(this + 0xE4, global_10);
            write_u16(this + 0x102, field_7f4d1548 as u16);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
            method_call(this as u32, platform::rel(0x80B7_3FB8u32), field_4, 0x258, global, global_5, global_6, global_3, global_4);
        }
    }
    let field_704_2 = read_u32(this + 0x704);
    let chosen: u32;
    if field_704_2 == 1 {
        chosen = 2;
    } else {
        chosen = 0;
    }
    let field_4_2 = read_u32(this + 4);
    call6(0x8006_4680, 0x56, this as u32, chosen | field_4_2, (this + 0xAC) as u32, 0, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A91A00` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80095240_80a91a00(this: usize) -> u32 {
    let result = call1(0x8009_5240, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_70c = read_u32(this + 0x70C);
        let chosen_2: u32;
        if field_70c == 1 {
            let field_726 = u32::from(read_u8(this + 0x726));
            let result_2 = call1(0x8005_FA60, field_726 as i8 as u32);
            if result_2 == 0 {
                return 1;
            }
            let field_1548 = read_u32(result_2.wrapping_add(0x1548) as usize);
            if field_1548 == 0 {
                return 1;
            }
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A91A80` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80a91bb0_80a91a80(this: usize, arg4: u32) -> u32 {
    let field_704 = read_u32(this + 0x704);
    let chosen: u32;
    if field_704 == 1 {
        let field_714 = read_u32(this + 0x714);
        if field_714 != 0 {
            write_u32(this + 0x714, field_714.wrapping_sub(1));
        }
        let field_714_2 = read_u32(this + 0x714);
        if field_714_2 == 1 {
            write_u16(this + 0x438, 1);
        }
        chosen = field_714;
    } else {
        chosen = arg4;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, chosen);
    call1(platform::rel(0x80A9_1BB0usize), this as u32);
    call1(platform::rel(0x80A9_1D30usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A91B10` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a91b10(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x14) as usize;
    call1(method, (this + 0x548) as u32);
    1
}

/// Calls `0x80A91EA0`.
///
/// # Original (untabled)
/// - Address: `0x80A91EE0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a91ea0_80a91ee0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A9_1EA0usize), arg3);
    1
}

/// Calls `0x80A91EC0`.
///
/// # Original (untabled)
/// - Address: `0x80A91F10` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a91ec0_80a91f10(arg3: u32) -> u32 {
    call1(platform::rel(0x80A9_1EC0usize), arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A925B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a925b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A927F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a927f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A92A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a92a40() {
}

/// Stores 2 fields, starting at `+0x11C`.
///
/// # Original (untabled)
/// - Address: `0x80A92B90` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_11c_80a92b90(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_EB18usize));
    let global_2 = read_f32(platform::rel(0x80B2_EAF0usize));
    write_f32(this + 0x11C, global);
    write_f32(this + 0xF4, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A92BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a92bb0() {
}

/// Writes fixed values, starting at `+0x726`.
///
/// # Original (untabled)
/// - Address: `0x80A92C70` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_726_80a92c70(this: usize) {
    write_u8(this + 0x726, 0xFF);
    write_u16(this + 0x720, 0x60);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A92C90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a92c90() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80A93410` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80a93410() -> u32 {
    0
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A93420` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8016d4b0_80a93420(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x5C0) as u32) != 0 {
            write_u32(this + 0x5C0, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x5C0) as u32, 0x8032_9958);
            if ((this + 0x5C0) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x5C0) as u32, 0);
            }
        }
        if ((this + 0x588) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x588) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x548) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x528) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A934E0` (`d_enemiesNP`), 1200 bytes.
pub unsafe fn step_through_8015f7c0_80a934e0() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_0BD0usize));
    let global_2 = read_u32(platform::rel(0x80B5_0BD4usize));
    let global_3 = read_u32(platform::rel(0x80B5_0BD8usize));
    let global_4 = read_u32(platform::rel(0x80B5_0BDCusize));
    let global_5 = read_u32(platform::rel(0x80B5_0BE0usize));
    let global_6 = read_u32(platform::rel(0x80B5_0BE4usize));
    let global_7 = read_u32(platform::rel(0x80B5_0BE8usize));
    let global_8 = read_u32(platform::rel(0x80B5_0BECusize));
    let global_9 = read_u32(platform::rel(0x80B5_0BF0usize));
    write_u32(stack + 0xB4, global);
    write_u32(stack + 0xB8, global_2);
    write_u32(stack + 0xBC, global_3);
    write_u32(stack + 0xC0, global_4);
    write_u32(stack + 0xC4, global_5);
    write_u32(stack + 0xC8, global_6);
    write_u32(stack + 0xCC, global_7);
    write_u32(stack + 0xD0, global_8);
    write_u32(stack + 0xD4, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3F38u32), platform::rel(0x80B5_0CA8u32), platform::rel(0x80B5_0BE8u32), global_8, global_7, global_6, global_5, global_4);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_3F38usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_3F44usize), local_d4);
    write_u32(platform::rel(0x80B7_3F48usize), local_d8);
    write_u32(platform::rel(0x80B7_3F4Cusize), local_dc);
    write_u32(platform::rel(0x80B7_3F50usize), local_c8);
    write_u32(platform::rel(0x80B7_3F54usize), local_cc);
    write_u32(platform::rel(0x80B7_3F58usize), local_d0);
    write_u32(platform::rel(0x80B7_3F5Cusize), local_bc);
    write_u32(platform::rel(0x80B7_3F60usize), local_c0);
    write_u32(platform::rel(0x80B7_3F64usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3F38u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_3F28u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_10 = read_u32(platform::rel(0x80B5_0BF4usize));
    let global_11 = read_u32(platform::rel(0x80B5_0BF8usize));
    let global_12 = read_u32(platform::rel(0x80B5_0BFCusize));
    let global_13 = read_u32(platform::rel(0x80B5_0C00usize));
    let global_14 = read_u32(platform::rel(0x80B5_0C04usize));
    let global_15 = read_u32(platform::rel(0x80B5_0C08usize));
    let global_16 = read_u32(platform::rel(0x80B5_0C0Cusize));
    let global_17 = read_u32(platform::rel(0x80B5_0C10usize));
    let global_18 = read_u32(platform::rel(0x80B5_0C14usize));
    write_u32(stack + 0x90, global_10);
    write_u32(stack + 0x94, global_11);
    write_u32(stack + 0x98, global_12);
    write_u32(stack + 0x9C, global_13);
    write_u32(stack + 0xA0, global_14);
    write_u32(stack + 0xA4, global_15);
    write_u32(stack + 0xA8, global_16);
    write_u32(stack + 0xAC, global_17);
    write_u32(stack + 0xB0, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3F78u32), platform::rel(0x80B5_0CC8u32), platform::rel(0x80B5_0C0Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_3F78usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_3F84usize), local_b0);
    write_u32(platform::rel(0x80B7_3F88usize), local_b4);
    write_u32(platform::rel(0x80B7_3F8Cusize), local_b8);
    write_u32(platform::rel(0x80B7_3F90usize), local_a4);
    write_u32(platform::rel(0x80B7_3F94usize), local_a8);
    write_u32(platform::rel(0x80B7_3F98usize), local_ac);
    write_u32(platform::rel(0x80B7_3F9Cusize), local_98);
    write_u32(platform::rel(0x80B7_3FA0usize), local_9c);
    write_u32(platform::rel(0x80B7_3FA4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3F78u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_3F68u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_19 = read_u32(platform::rel(0x80B5_0C18usize));
    let global_20 = read_u32(platform::rel(0x80B5_0C1Cusize));
    let global_21 = read_u32(platform::rel(0x80B5_0C20usize));
    let global_22 = read_u32(platform::rel(0x80B5_0C24usize));
    let global_23 = read_u32(platform::rel(0x80B5_0C28usize));
    let global_24 = read_u32(platform::rel(0x80B5_0C2Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_0C30usize));
    let global_26 = read_u32(platform::rel(0x80B5_0C34usize));
    let global_27 = read_u32(platform::rel(0x80B5_0C38usize));
    write_u32(stack + 0x6C, global_19);
    write_u32(stack + 0x70, global_20);
    write_u32(stack + 0x74, global_21);
    write_u32(stack + 0x78, global_22);
    write_u32(stack + 0x7C, global_23);
    write_u32(stack + 0x80, global_24);
    write_u32(stack + 0x84, global_25);
    write_u32(stack + 0x88, global_26);
    write_u32(stack + 0x8C, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3FB8u32), platform::rel(0x80B5_0CE8u32), platform::rel(0x80B5_0C30u32), global_26, global_25, global_24, global_23, global_22);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_3FB8usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_3FC4usize), local_8c);
    write_u32(platform::rel(0x80B7_3FC8usize), local_90);
    write_u32(platform::rel(0x80B7_3FCCusize), local_94);
    write_u32(platform::rel(0x80B7_3FD0usize), local_80);
    write_u32(platform::rel(0x80B7_3FD4usize), local_84);
    write_u32(platform::rel(0x80B7_3FD8usize), local_88);
    write_u32(platform::rel(0x80B7_3FDCusize), local_74);
    write_u32(platform::rel(0x80B7_3FE0usize), local_78);
    write_u32(platform::rel(0x80B7_3FE4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3FB8u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_3FA8u32), local_78, local_74, local_88, local_84, local_80);
    let global_28 = read_u32(platform::rel(0x80B5_0C3Cusize));
    let global_29 = read_u32(platform::rel(0x80B5_0C40usize));
    let global_30 = read_u32(platform::rel(0x80B5_0C44usize));
    let global_31 = read_u32(platform::rel(0x80B5_0C48usize));
    let global_32 = read_u32(platform::rel(0x80B5_0C4Cusize));
    let global_33 = read_u32(platform::rel(0x80B5_0C50usize));
    let global_34 = read_u32(platform::rel(0x80B5_0C54usize));
    let global_35 = read_u32(platform::rel(0x80B5_0C58usize));
    let global_36 = read_u32(platform::rel(0x80B5_0C5Cusize));
    write_u32(stack + 0x48, global_28);
    write_u32(stack + 0x4C, global_29);
    write_u32(stack + 0x50, global_30);
    write_u32(stack + 0x54, global_31);
    write_u32(stack + 0x58, global_32);
    write_u32(stack + 0x5C, global_33);
    write_u32(stack + 0x60, global_34);
    write_u32(stack + 0x64, global_35);
    write_u32(stack + 0x68, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3FF8u32), platform::rel(0x80B5_0D04u32), platform::rel(0x80B5_0C54u32), global_35, global_34, global_33, global_32, global_31);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_3FF8usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_4004usize), local_68);
    write_u32(platform::rel(0x80B7_4008usize), local_6c);
    write_u32(platform::rel(0x80B7_400Cusize), local_70);
    write_u32(platform::rel(0x80B7_4010usize), local_5c);
    write_u32(platform::rel(0x80B7_4014usize), local_60);
    write_u32(platform::rel(0x80B7_4018usize), local_64);
    write_u32(platform::rel(0x80B7_401Cusize), local_50);
    write_u32(platform::rel(0x80B7_4020usize), local_54);
    write_u32(platform::rel(0x80B7_4024usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_3FF8u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_3FE8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_37 = read_u32(platform::rel(0x80B5_0C60usize));
    let global_38 = read_u32(platform::rel(0x80B5_0C64usize));
    let global_39 = read_u32(platform::rel(0x80B5_0C68usize));
    let global_40 = read_u32(platform::rel(0x80B5_0C6Cusize));
    let global_41 = read_u32(platform::rel(0x80B5_0C70usize));
    let global_42 = read_u32(platform::rel(0x80B5_0C74usize));
    let global_43 = read_u32(platform::rel(0x80B5_0C78usize));
    let global_44 = read_u32(platform::rel(0x80B5_0C7Cusize));
    let global_45 = read_u32(platform::rel(0x80B5_0C80usize));
    write_u32(stack + 0x24, global_37);
    write_u32(stack + 0x28, global_38);
    write_u32(stack + 0x2C, global_39);
    write_u32(stack + 0x30, global_40);
    write_u32(stack + 0x34, global_41);
    write_u32(stack + 0x38, global_42);
    write_u32(stack + 0x3C, global_43);
    write_u32(stack + 0x40, global_44);
    write_u32(stack + 0x44, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4038u32), platform::rel(0x80B5_0D20u32), platform::rel(0x80B5_0C78u32), global_44, global_43, global_42, global_41, global_40);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4038usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_4044usize), local_44);
    write_u32(platform::rel(0x80B7_4048usize), local_48);
    write_u32(platform::rel(0x80B7_404Cusize), local_4c);
    write_u32(platform::rel(0x80B7_4050usize), local_38);
    write_u32(platform::rel(0x80B7_4054usize), local_3c);
    write_u32(platform::rel(0x80B7_4058usize), local_40);
    write_u32(platform::rel(0x80B7_405Cusize), local_2c);
    write_u32(platform::rel(0x80B7_4060usize), local_30);
    write_u32(platform::rel(0x80B7_4064usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4038u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_4028u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_46 = read_u32(platform::rel(0x80B5_0C84usize));
    let global_47 = read_u32(platform::rel(0x80B5_0C88usize));
    let global_48 = read_u32(platform::rel(0x80B5_0C8Cusize));
    let global_49 = read_u32(platform::rel(0x80B5_0C90usize));
    let global_50 = read_u32(platform::rel(0x80B5_0C94usize));
    let global_51 = read_u32(platform::rel(0x80B5_0C98usize));
    let global_52 = read_u32(platform::rel(0x80B5_0C9Cusize));
    let global_53 = read_u32(platform::rel(0x80B5_0CA0usize));
    let global_54 = read_u32(platform::rel(0x80B5_0CA4usize));
    write_u32(stack, global_46);
    write_u32(stack + 4, global_47);
    write_u32(stack + 8, global_48);
    write_u32(stack + 0xC, global_49);
    write_u32(stack + 0x10, global_50);
    write_u32(stack + 0x14, global_51);
    write_u32(stack + 0x18, global_52);
    write_u32(stack + 0x1C, global_53);
    write_u32(stack + 0x20, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4078u32), platform::rel(0x80B5_0D40u32), platform::rel(0x80B5_0C9Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4078usize), platform::rel(0x80B5_0D60u32));
    write_u32(platform::rel(0x80B7_4084usize), local_20);
    write_u32(platform::rel(0x80B7_4088usize), local_24);
    write_u32(platform::rel(0x80B7_408Cusize), local_28);
    write_u32(platform::rel(0x80B7_4090usize), local_14);
    write_u32(platform::rel(0x80B7_4094usize), local_18);
    write_u32(platform::rel(0x80B7_4098usize), local_1c);
    write_u32(platform::rel(0x80B7_409Cusize), global_46);
    write_u32(platform::rel(0x80B7_40A0usize), local_c);
    write_u32(platform::rel(0x80B7_40A4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B7_4078u32), platform::rel(0x80A9_3990u32), platform::rel(0x80B7_4068u32), local_c, global_46, local_1c, local_18, local_14);
    result_12
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A939F0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80a939f0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80A93A80` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a93a80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A93C00` (`d_enemiesNP`), 276 bytes.
pub unsafe fn step_through_80a949b0_80a93c00(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x81C, 0);
    if field_4 & 2 != 0 {
        write_u32(this + 0x81C, 1);
    }
    call2(platform::rel(0x80A9_49B0usize), this as u32, field_4);
    let global = read_f32(platform::rel(0x80B2_EB98usize));
    let global_2 = read_f32(platform::rel(0x80B2_EB9Cusize));
    let global_3 = read_f32(platform::rel(0x80B2_EBA4usize));
    let global_4 = read_f32(platform::rel(0x80B2_EBA0usize));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_EB70u32), global_4, global_2, global);
    call4(0x800B_86F0, (this + 0x484) as u32, 3, 0, 4);
    let field_81c = read_u32(this + 0x81C);
    let field_4fc = read_u32(this + 0x4FC);
    write_u32(this + 0x4FC, field_4fc | 0x0002_0000);
    if field_81c == 1 {
        let global_5 = read_f32(platform::rel(0x80B2_EBA8usize));
        write_f32(this + 0x810, global_5);
    }
    let global_6 = read_f32(platform::rel(0x80B2_EBACusize));
    let global_7 = read_f32(platform::rel(0x80B2_EBB0usize));
    write_f32(this + 0xD0, global_6);
    write_f32(this + 0xD4, global_7);
    write_f32(this + 0xD8, global_6);
    write_f32(this + 0xE8, global_6);
    write_f32(this + 0xEC, global_6);
    write_f32(this + 0xF0, global_6);
    write_u32(this + 0x510, 2);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_47F0usize), fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_40B8u32));
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A93D20` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_80064f50_80a93d20(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x28) as usize;
    let result_2 = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result_2 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method_3, result_2, platform::rel(0x80B7_4174u32));
    if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_3 + 0x28) as usize;
        let result_4 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_5 = read_u32(vtable_2 + 0x14) as usize;
        let result_5 = call2(method_5, result_4, platform::rel(0x80B7_4134u32));
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
            return 1;
        }
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A93DF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a93df0(this: usize) -> u32 {
    let object_74c = read_u32(this + 0x74C) as usize;
    let method = read_u32(object_74c + 0x14) as usize;
    call1(method, (this + 0x74C) as u32);
    1
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A93E60` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_80162590_80a93e60(this: usize, arg4: usize, arg5: usize) {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_2590, this as u32);
    let object_394 = read_u32(result.wrapping_add(0x394) as usize) as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result_2 = call1(method, result.wrapping_add(0x394));
    let vtable = read_u32(result_2 as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_3 = call2(method_2, result_2, platform::rel(0x80B7_3F78u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_3) | result_3) >> 31 != 0 {
        let field_10d4 = read_u32(object_4 + 0x10D4);
        if field_10d4 & 1 != 0 {
            if 0 != 0 {
                let result_4 = call4(0x8009_64A0, this as u32, arg4 as u32, arg5 as u32, 0);
                if result_4 != 0 {
                    if result_4 != 1 {
                        if result_4 != 3 {
                            return;
                        }
                    }
                    let object_60 = read_u32(object_4 + 0x60) as usize;
                    let field_94 = read_f32(arg4 + 0x94);
                    let method_3 = read_u32(object_60 + 0x6C) as usize;
                    let field_90 = read_f32(arg4 + 0x90);
                    write_f32(stack + 8, field_90);
                    write_f32(stack + 4, field_94);
                    let method_call = platform::guest_fn!(method_3, fn(u32, f32) -> u32);
                    let result_5 = method_call(object_4 as u32, field_90);
                    let field_0 = u32::from(read_u8(result_5 as usize));
                    write_u8(this + 0x38D, field_0 as u8);
                    call1(platform::rel(0x80A9_3FB0usize), this as u32);
                } else {
                    if 0 == 2 {
                        let object_60_2 = read_u32(object_4 + 0x60) as usize;
                        let method_4 = read_u32(object_60_2 + 0x3F4) as usize;
                        call3(method_4, object_4 as u32, this as u32, 0);
                    }
                }
            }
            return;
        }
        let field_dc = read_f32(this + 0xDC);
        let global = read_f32(platform::rel(0x80B2_EBB4usize));
        if !(field_dc > global) {
            if 0 != 0 {
                let method_call = platform::guest_fn!(0x8009_64A0, fn(u32, u32, u32, u32, f32) -> u32);
                let result_8 = method_call(this as u32, arg4 as u32, arg5 as u32, 0, field_dc);
                if result_8 != 0 {
                    if result_8 != 1 {
                        if result_8 != 3 {
                            return;
                        }
                    }
                    let object_60_3 = read_u32(object_4 + 0x60) as usize;
                    let field_94_2 = read_f32(arg4 + 0x94);
                    let method_5 = read_u32(object_60_3 + 0x6C) as usize;
                    let field_90_2 = read_f32(arg4 + 0x90);
                    write_f32(stack + 8, field_90_2);
                    write_f32(stack + 4, field_94_2);
                    let method_call = platform::guest_fn!(method_5, fn(u32, f32) -> u32);
                    let result_9 = method_call(object_4 as u32, field_90_2);
                    let field_0_2 = u32::from(read_u8(result_9 as usize));
                    write_u8(this + 0x38D, field_0_2 as u8);
                    call1(platform::rel(0x80A9_3FB0usize), this as u32);
                } else {
                    if 0 == 2 {
                        let object_60_4 = read_u32(object_4 + 0x60) as usize;
                        let method_6 = read_u32(object_60_4 + 0x3F4) as usize;
                        call3(method_6, object_4 as u32, this as u32, 0);
                    }
                }
            }
            return;
        }
        chosen = 1;
    } else {
        chosen = 2;
    }
    if chosen != 0 {
        let result_12 = call4(0x8009_64A0, this as u32, arg4 as u32, arg5 as u32, 0);
        if result_12 != 0 {
            if result_12 != 1 {
                if result_12 != 3 {
                    return;
                }
            }
            let object_60_5 = read_u32(object_4 + 0x60) as usize;
            let field_94_3 = read_f32(arg4 + 0x94);
            let method_7 = read_u32(object_60_5 + 0x6C) as usize;
            let field_90_3 = read_f32(arg4 + 0x90);
            write_f32(stack + 8, field_90_3);
            write_f32(stack + 4, field_94_3);
            let method_call = platform::guest_fn!(method_7, fn(u32, f32) -> u32);
            let result_13 = method_call(object_4 as u32, field_90_3);
            let field_0_3 = u32::from(read_u8(result_13 as usize));
            write_u8(this + 0x38D, field_0_3 as u8);
            call1(platform::rel(0x80A9_3FB0usize), this as u32);
        } else {
            if chosen == 2 {
                let object_60_6 = read_u32(object_4 + 0x60) as usize;
                let method_8 = read_u32(object_60_6 + 0x3F4) as usize;
                call3(method_8, object_4 as u32, this as u32, 0);
            }
        }
    }
}

/// Calls `0x80A93E60`.
///
/// # Original (untabled)
/// - Address: `0x80A93FA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a93e60_80a93fa0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A9_3E60usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A94040` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80a94ad0_80a94040(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    call2(platform::rel(0x80A9_4AD0usize), arg3, 4);
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    let result_3 = call3(0x800A_0150, arg3, arg4, arg5);
    result_3
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A942A0` (`d_enemiesNP`), 392 bytes.
pub unsafe fn step_through_800e20a0_80a942a0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_f32(platform::rel(0x80B2_EBACusize));
    let field_e8 = read_f32(object_4 + 0xE8);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
    let result = method_call(object_4 as u32, platform::rel(0x80B3_0000u32), object_4 as u32, field_e8);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let field_0 = u32::from(read_u8(result as usize));
    let method_2 = read_u32(object_60_2 + 0x15C) as usize;
    call1(method_2, this as u32);
    let global_2 = read_f32(0x8042_CC88);
    let global_3 = read_f32(0x8042_CC8C);
    let global_4 = read_u32(0x8042_A050);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_4, this as u32, 4, field_0 as i8 as u32, global_2, global_3);
    call2(0x8006_CED0, stack as u32, this as u32);
    let global_5 = read_u32(0x8042_9D40);
    call5(0x8006_6630, global_5, stack as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0);
    let global_6 = read_u32(platform::rel(0x80B2_EBE0usize));
    let global_7 = read_u32(platform::rel(0x80B2_EBF0usize));
    let global_8 = read_u32(platform::rel(0x80B2_EBF4usize));
    let global_9 = read_u32(platform::rel(0x80B2_EBF8usize));
    let global_10 = read_u32(platform::rel(0x80B2_EBE4usize));
    let global_11 = read_u32(platform::rel(0x80B2_EBE8usize));
    let global_12 = read_u32(platform::rel(0x80B2_EBECusize));
    let global_13 = read_u32(platform::rel(0x80B2_EBFCusize));
    write_u32(stack + 0x2C, global_13);
    let field_7fbd3e50 = read_f32((((((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF).rotate_left(2)) & 0x3FC).wrapping_sub(0x7FBD_3E50)) as usize);
    let global_14 = read_f32(0x8042_C2D4);
    let global_15 = read_f32(0x8042_C2D8);
    let global_16 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x10, global_6);
    write_u32(stack + 0x14, global_10);
    write_u32(stack + 0x18, global_11);
    write_u32(stack + 0x1C, global_12);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, field_7fbd3e50);
    write_f32(this + 0x418, global_14);
    write_f32(this + 0x41C, global_15);
    write_f32(this + 0x420, global_16);
    write_u32(this + 0x424, global_7);
    write_u32(this + 0x428, global_8);
    write_u32(stack + 0x24, global_8);
    write_u32(this + 0x42C, global_9);
    write_u8(this + 0x430, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u32(stack + 0x20, global_7);
    write_u32(stack + 0x28, global_9);
    write_f32(stack + 0x10, field_7fbd3e50);
    write_f32(stack + 0x14, global_14);
    write_f32(stack + 0x18, global_15);
    write_f32(stack + 0x1C, global_16);
    write_u8(stack + 0x2C, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(stack + 0x2D, field_0 as u8);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A94430` (`d_enemiesNP`), 428 bytes.
pub unsafe fn step_through_80064a30_80a94430(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global = read_f32(platform::rel(0x80B2_EBD8usize));
    write_f32(stack, field_90);
    write_f32(stack + 4, field_94);
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, global);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 8) as u32, field_94, field_90);
    let object_60_2 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x3E8) as usize;
    let result_4 = call1(method_2, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result_4 as i8 as u32, 0);
    let global_2 = read_u32(0x8042_A050);
    let result_6 = call1(0x8009_F630, object_4 as u32);
    let global_3 = read_f32(0x8042_CC88);
    let global_4 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_22F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global_2, this as u32, result_6, field_0, global_3, global_4);
    let global_5 = read_u32(platform::rel(0x80B2_EC00usize));
    let global_6 = read_u32(platform::rel(0x80B2_EC10usize));
    let global_7 = read_u32(platform::rel(0x80B2_EC14usize));
    let global_8 = read_u32(platform::rel(0x80B2_EC18usize));
    let global_9 = read_u32(platform::rel(0x80B2_EC04usize));
    let global_10 = read_u32(platform::rel(0x80B2_EC08usize));
    let global_11 = read_u32(platform::rel(0x80B2_EC0Cusize));
    let global_12 = read_u32(platform::rel(0x80B2_EC1Cusize));
    write_u32(stack + 0x34, global_12);
    let field_7fbd3e50 = read_f32(((((result & 0xFF).rotate_left(2)) & 0x3FC).wrapping_sub(0x7FBD_3E50)) as usize);
    let global_13 = read_f32(0x8042_C2D4);
    let global_14 = read_f32(0x8042_C2D8);
    let global_15 = read_f32(0x8042_C2D0);
    write_u32(stack + 0x18, global_5);
    write_u32(stack + 0x1C, global_9);
    write_u32(stack + 0x20, global_10);
    write_u32(stack + 0x24, global_11);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, field_7fbd3e50);
    write_f32(this + 0x418, global_13);
    write_f32(this + 0x41C, global_14);
    write_f32(this + 0x420, global_15);
    write_u32(this + 0x424, global_6);
    write_u32(this + 0x428, global_7);
    write_u32(stack + 0x2C, global_7);
    write_u32(this + 0x42C, global_8);
    write_u8(this + 0x430, (result & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u32(stack + 0x28, global_6);
    write_u32(stack + 0x30, global_8);
    write_f32(stack + 0x18, field_7fbd3e50);
    write_f32(stack + 0x1C, global_13);
    write_f32(stack + 0x20, global_14);
    write_f32(stack + 0x24, global_15);
    write_u8(stack + 0x34, (result & 0xFF) as u8);
    write_u8(stack + 0x35, field_0 as u8);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A945E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a945e0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A945F0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_8008c380_80a945f0(this: usize, arg4: u32) -> u32 {
    call1(0x8008_C380, (this + 0x148) as u32);
    write_u32(this + 0x37C, 1);
    call1(platform::rel(0x80A9_4B70usize), this as u32);
    let result_3 = call2(0x8009_7C40, this as u32, arg4);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A94650` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_80a94ad0_80a94650(this: usize) -> u32 {
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    if (field_102 as i32) < 0 {
        write_u16(this + 0x102, 0xF1C8);
    } else {
        write_u16(this + 0x102, 0xE38);
    }
    let field_818 = read_u32(this + 0x818);
    write_u32(this + 0x814, 1);
    if field_818 != 0 {
        call2(platform::rel(0x80A9_4AD0usize), this as u32, 0);
    }
    let global = read_f32(platform::rel(0x80B2_EBACusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x78C) as u32, global);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A946D0` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_800b8700_80a946d0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_EC20usize));
    let global_2 = read_f32(platform::rel(0x80B2_EC24usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_f32(platform::rel(0x80B2_EC28usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B2_EC2Cusize));
    write_u32(stack + 0x20, 0);
    let global_5 = read_f32(platform::rel(0x80B2_EC30usize));
    write_u32(stack + 0x24, 0);
    let global_6 = read_f32(platform::rel(0x80B2_EBACusize));
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, fadds(f64::from(global), f64::from(field_b4)));
    write_u32(stack + 0x18, 1);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x24, fadds(f64::from(global), f64::from(field_b4)));
    write_f32(stack, global_3);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_5);
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_4);
    write_f32(stack + 0x30, global_5);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    write_f32(stack + 0x48, global_6);
    write_f32(stack + 0x4C, global_6);
    write_f32(stack + 0x50, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B2_EB60u32), global_5, global_4, global_3, field_ac, fsubs(f64::from(field_b0), f64::from(global_2)), fadds(f64::from(global), f64::from(field_b4)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Calls `0x80A94AD0`.
///
/// # Original (untabled)
/// - Address: `0x80A95130` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_80a94ad0_80a95130(arg3: u32) -> u32 {
    let result = call2(platform::rel(0x80A9_4AD0usize), arg3, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A95140` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a95140() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A952C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a952c0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95320` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80a94ad0_80a95320(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_EC78usize));
    write_f32(this + 0xB4, global);
    call2(platform::rel(0x80A9_4AD0usize), this as u32, 4);
    let result_2 = call1(0x8008_C380, (this + 0x148) as u32);
    let global_2 = read_f32(platform::rel(0x80B2_EBACusize));
    let global_3 = read_f32(platform::rel(0x80B2_EC34usize));
    let global_4 = read_f32(platform::rel(0x80B2_EC7Cusize));
    let global_5 = read_f32(platform::rel(0x80B2_EC80usize));
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global_2);
    write_f32(this + 0x114, global_5);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A953A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a953a0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A953B0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80a95120_80a953b0(this: usize) -> u32 {
    call1(platform::rel(0x80A9_5120usize), this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_74c = read_u32(this + 0x74C) as usize;
    let method = read_u32(object_74c + 0x1C) as usize;
    call1(method, (this + 0x74C) as u32);
    let global = read_f32(platform::rel(0x80B2_EC34usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, global);
    result_5
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95420` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80a94ad0_80a95420(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_EC78usize));
    write_f32(this + 0xB4, global);
    call2(platform::rel(0x80A9_4AD0usize), this as u32, 4);
    call1(0x8008_C380, (this + 0x148) as u32);
    let result_3 = call1(0x800A_16A0, this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A95470` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a95470() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95480` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80a95120_80a95480(this: usize) -> u32 {
    call1(platform::rel(0x80A9_5120usize), this as u32);
    let field_459 = u32::from(read_u8(this + 0x459));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    if field_348 == field_459 {
        let field_7f4d137c = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_EC84u32))) as usize) as i16 as u32;
        chosen = 0u32.wrapping_sub(field_7f4d137c) as i16 as u32;
    } else {
        let field_7f4d137c_2 = read_u16(((field_459.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B2_EC84u32))) as usize) as i16 as u32;
        chosen = field_7f4d137c_2;
    }
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(chosen) as u16);
    call2(0x8006_CDE0, this as u32, chosen);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80B2_EC34usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    method_call(this as u32, (this + 0xAC) as u32, global);
    let object_74c = read_u32(this + 0x74C) as usize;
    let method = read_u32(object_74c + 0x1C) as usize;
    let result_5 = call1(method, (this + 0x74C) as u32);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A95530` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a95530() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95540` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_80168d80_80a95540(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x78C) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x78C) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x74C) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x72C) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if ((this + 0x5C0) as u32) != 0 {
                write_u32(this + 0x5C0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5C0) as u32, 0x8032_9958);
                if ((this + 0x5C0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5C0) as u32, 0);
                }
            }
            if ((this + 0x588) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x588) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x548) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x528) as u32, 0xFFFF_FFFF);
            call2(0x8009_5130, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95630` (`d_enemiesNP`), 868 bytes.
pub unsafe fn step_through_8015f7c0_80a95630() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_10A8usize));
    let global_2 = read_u32(platform::rel(0x80B5_10ACusize));
    let global_3 = read_u32(platform::rel(0x80B5_10B0usize));
    let global_4 = read_u32(platform::rel(0x80B5_10B4usize));
    let global_5 = read_u32(platform::rel(0x80B5_10B8usize));
    let global_6 = read_u32(platform::rel(0x80B5_10BCusize));
    let global_7 = read_u32(platform::rel(0x80B5_10C0usize));
    let global_8 = read_u32(platform::rel(0x80B5_10C4usize));
    let global_9 = read_u32(platform::rel(0x80B5_10C8usize));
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
    method_call(platform::rel(0x80B7_40B8u32), platform::rel(0x80B5_1138u32), platform::rel(0x80B5_10C0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_40B8usize), platform::rel(0x80B5_11F8u32));
    write_u32(platform::rel(0x80B7_40C4usize), local_8c);
    write_u32(platform::rel(0x80B7_40C8usize), local_90);
    write_u32(platform::rel(0x80B7_40CCusize), local_94);
    write_u32(platform::rel(0x80B7_40D0usize), local_80);
    write_u32(platform::rel(0x80B7_40D4usize), local_84);
    write_u32(platform::rel(0x80B7_40D8usize), local_88);
    write_u32(platform::rel(0x80B7_40DCusize), local_74);
    write_u32(platform::rel(0x80B7_40E0usize), local_78);
    write_u32(platform::rel(0x80B7_40E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_40B8u32), platform::rel(0x80A9_59A0u32), platform::rel(0x80B7_40A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_10CCusize));
    let global_11 = read_u32(platform::rel(0x80B5_10D0usize));
    let global_12 = read_u32(platform::rel(0x80B5_10D4usize));
    let global_13 = read_u32(platform::rel(0x80B5_10D8usize));
    let global_14 = read_u32(platform::rel(0x80B5_10DCusize));
    let global_15 = read_u32(platform::rel(0x80B5_10E0usize));
    let global_16 = read_u32(platform::rel(0x80B5_10E4usize));
    let global_17 = read_u32(platform::rel(0x80B5_10E8usize));
    let global_18 = read_u32(platform::rel(0x80B5_10ECusize));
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
    method_call(platform::rel(0x80B7_40F8u32), platform::rel(0x80B5_1158u32), platform::rel(0x80B5_10E4u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_40F8usize), platform::rel(0x80B5_11F8u32));
    write_u32(platform::rel(0x80B7_4104usize), local_68);
    write_u32(platform::rel(0x80B7_4108usize), local_6c);
    write_u32(platform::rel(0x80B7_410Cusize), local_70);
    write_u32(platform::rel(0x80B7_4110usize), local_5c);
    write_u32(platform::rel(0x80B7_4114usize), local_60);
    write_u32(platform::rel(0x80B7_4118usize), local_64);
    write_u32(platform::rel(0x80B7_411Cusize), local_50);
    write_u32(platform::rel(0x80B7_4120usize), local_54);
    write_u32(platform::rel(0x80B7_4124usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_40F8u32), platform::rel(0x80A9_59A0u32), platform::rel(0x80B7_40E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_10F0usize));
    let global_20 = read_u32(platform::rel(0x80B5_10F4usize));
    let global_21 = read_u32(platform::rel(0x80B5_10F8usize));
    let global_22 = read_u32(platform::rel(0x80B5_10FCusize));
    let global_23 = read_u32(platform::rel(0x80B5_1100usize));
    let global_24 = read_u32(platform::rel(0x80B5_1104usize));
    let global_25 = read_u32(platform::rel(0x80B5_1108usize));
    let global_26 = read_u32(platform::rel(0x80B5_110Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_1110usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_5A70usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x80B5_1108u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80B7_4134u32), platform::rel(0x80B5_117Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4140usize), local_44);
    write_u32(platform::rel(0x80B7_4144usize), local_48);
    write_u32(platform::rel(0x80B7_4148usize), local_4c);
    write_u32(platform::rel(0x80B7_414Cusize), local_38);
    write_u32(platform::rel(0x80B7_4150usize), local_3c);
    write_u32(platform::rel(0x80B7_4154usize), local_40);
    write_u32(platform::rel(0x80B7_4158usize), local_2c);
    write_u32(platform::rel(0x80B7_415Cusize), local_30);
    write_u32(platform::rel(0x80B7_4160usize), local_34);
    write_u32(platform::rel(0x80B7_4134usize), platform::rel(0x80B5_11C4u32));
    write_u32(platform::rel(0x80B7_4164usize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4134u32), platform::rel(0x80A9_5A00u32), platform::rel(0x80B7_4128u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_1114usize));
    let global_29 = read_u32(platform::rel(0x80B5_1118usize));
    let global_30 = read_u32(platform::rel(0x80B5_111Cusize));
    let global_31 = read_u32(platform::rel(0x80B5_1120usize));
    let global_32 = read_u32(platform::rel(0x80B5_1124usize));
    let global_33 = read_u32(platform::rel(0x80B5_1128usize));
    let global_34 = read_u32(platform::rel(0x80B5_112Cusize));
    let global_35 = read_u32(platform::rel(0x80B5_1130usize));
    let global_36 = read_u32(platform::rel(0x80B5_1134usize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_5A60usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B5_112Cu32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B7_4174u32), platform::rel(0x80B5_11A0u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4180usize), local_20);
    write_u32(platform::rel(0x80B7_4184usize), local_24);
    write_u32(platform::rel(0x80B7_4188usize), local_28);
    write_u32(platform::rel(0x80B7_418Cusize), local_14);
    write_u32(platform::rel(0x80B7_4190usize), local_18);
    write_u32(platform::rel(0x80B7_4194usize), local_1c);
    write_u32(platform::rel(0x80B7_4198usize), local_8);
    write_u32(platform::rel(0x80B7_419Cusize), local_c);
    write_u32(platform::rel(0x80B7_41A0usize), local_10);
    write_u32(platform::rel(0x80B7_4174usize), platform::rel(0x80B5_11C4u32));
    write_u32(platform::rel(0x80B7_41A4usize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80B7_4174u32), platform::rel(0x80A9_5A00u32), platform::rel(0x80B7_4168u32), local_c, local_8, local_1c, local_18, local_14);
    result_10
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A95A80` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a95b60_80a95a80(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A9_5B60usize), field_30);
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
/// - Address: `0x80A95CD0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a95cd0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80A95E30` (`d_enemiesNP`), 64 bytes.
pub unsafe fn destroy_80a95e30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A961B0` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_80a96230_80a961b0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A9_6230usize), arg3);
    let result_2 = call1(0x8006_4540, arg3);
    result_2
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A961F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a961f0(this: usize) -> u32 {
    let object_550 = read_u32(this + 0x550) as usize;
    let method = read_u32(object_550 + 0x14) as usize;
    call1(method, (this + 0x550) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A96220` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a96220() -> u32 {
    1
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A967A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_ec_80a967a0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_ED44usize));
    write_f32(this + 0xEC, global);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A967E0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_virtual_80a967e0(this: usize) -> u32 {
    let field_62c = u32::from(read_u16(this + 0x62C));
    let chosen: u32;
    if field_62c == 0 {
        let field_632 = u32::from(read_u8(this + 0x632));
        if field_632 != 0 {
            return 0;
        }
        let field_631 = u32::from(read_u8(this + 0x631));
        if field_631 != 0 {
            return 0;
        }
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_2, result, platform::rel(0x80B7_41B8u32));
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
            return 0;
        }
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A96870` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_virtual_80a96870(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, arg4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    write_u8(this + 0x38D, field_0 as u8);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, platform::rel(0x80B7_41F8u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A97360` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a97360() {
}

/// Writes fixed values, starting at `+0x184`.
///
/// # Original (untabled)
/// - Address: `0x80A97640` (`d_enemiesNP`), 16 bytes.
pub unsafe fn reset_184_80a97640(this: usize) {
    write_u32(this + 0x184, platform::rel(0x80A9_65D0u32));
}

/// Stores to `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x80A977A0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn set_114_80a977a0(this: usize) {
    let global = read_f32(platform::rel(0x80B2_ED3Cusize));
    write_f32(this + 0x114, global);
}

/// Calls `0x80A96D10`.
///
/// # Original (untabled)
/// - Address: `0x80A977B0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80a96d10_80a977b0(this: usize) -> u32 {
    let field_38d = u32::from(read_u8(this + 0x38D));
    let result = call3(platform::rel(0x80A9_6D10usize), this as u32, 0x12, field_38d as i8 as u32);
    result
}

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x80A97900` (`d_enemiesNP`), 152 bytes.
pub unsafe fn call_80162d00_80a97900(this: usize) -> u32 {
    let field_368 = read_u32(this + 0x368);
    let result = call1(0x8016_2D00, field_368);
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(result.wrapping_add(0xE8) as usize);
    let global = read_f32(platform::rel(0x80B2_ED38usize));
    let field_7f4d11f0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_EE10u32))) as usize);
    let global_2 = read_f32(platform::rel(0x80B2_ECD4usize));
    write_f32(this + 0xEC, global);
    let global_3 = read_f32(platform::rel(0x80B2_EE10usize));
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xE8, fadds(f64::from(field_7f4d11f0), f64::from(field_e8)));
    if (fadds(f64::from(field_7f4d11f0), f64::from(field_e8))).abs() < global_3 {
        write_f32(this + 0xE8, field_7f4d11f0);
    }
    write_u16(this + 0x460, 3);
    write_u8(this + 0x462, 0);
    write_u32(this + 0x184, 0);
    3
}

/// Writes fixed values, starting at `+0x36C`.
///
/// # Original (untabled)
/// - Address: `0x80A979A0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn reset_36c_80a979a0(this: usize) {
    write_u8(this + 0x36C, 0);
    write_u32(this + 0x184, platform::rel(0x80A9_65D0u32));
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A979C0` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80a979c0(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_3 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_3 != 0 {
        let field_460 = read_u16(this + 0x460) as i16 as u32;
        write_u16(this + 0x460, field_460.wrapping_sub(1) as u16);
        if ((field_460.wrapping_sub(1) as i16 as u32) as i32) > 0 {
            let field_e8 = read_f32(this + 0xE8);
            let global = read_f32(platform::rel(0x80B2_EE20usize));
            let global_2 = read_f32(platform::rel(0x80B2_EE1Cusize));
            write_f32(this + 0xEC, global_2);
            write_f32(this + 0xE8, (f64::from(field_e8) * f64::from(global)) as f32);
        } else {
            let global_3 = read_f32(platform::rel(0x80B2_ECD4usize));
            write_f32(this + 0xEC, global_3);
            write_f32(this + 0xE8, global_3);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            call2(method, this as u32, platform::rel(0x80B7_41B8u32));
        }
    }
    let result_5 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_5 != 0 {
        let field_e8_2 = read_f32(this + 0xE8);
        write_f32(this + 0xE8, -field_e8_2);
    }
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A97A90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a97a90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A97AA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a97aa0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A97AB0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_8016a780_80a97ab0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A780, arg3.wrapping_add(0x638), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x550), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x530), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A97B40` (`d_enemiesNP`), 852 bytes.
pub unsafe fn step_through_8015f7c0_80a97b40() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_1560usize));
    let global_2 = read_u32(platform::rel(0x80B5_1564usize));
    let global_3 = read_u32(platform::rel(0x80B5_1568usize));
    let global_4 = read_u32(platform::rel(0x80B5_156Cusize));
    let global_5 = read_u32(platform::rel(0x80B5_1570usize));
    let global_6 = read_u32(platform::rel(0x80B5_1574usize));
    let global_7 = read_u32(platform::rel(0x80B5_1578usize));
    let global_8 = read_u32(platform::rel(0x80B5_157Cusize));
    let global_9 = read_u32(platform::rel(0x80B5_1580usize));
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
    method_call(platform::rel(0x80B7_41B8u32), platform::rel(0x80B5_15F0u32), platform::rel(0x80B5_1578u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_41B8usize), platform::rel(0x80B5_16A4u32));
    write_u32(platform::rel(0x80B7_41C4usize), local_8c);
    write_u32(platform::rel(0x80B7_41C8usize), local_90);
    write_u32(platform::rel(0x80B7_41CCusize), local_94);
    write_u32(platform::rel(0x80B7_41D0usize), local_80);
    write_u32(platform::rel(0x80B7_41D4usize), local_84);
    write_u32(platform::rel(0x80B7_41D8usize), local_88);
    write_u32(platform::rel(0x80B7_41DCusize), local_74);
    write_u32(platform::rel(0x80B7_41E0usize), local_78);
    write_u32(platform::rel(0x80B7_41E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_41B8u32), platform::rel(0x80A9_7EA0u32), platform::rel(0x80B7_41A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_1584usize));
    let global_11 = read_u32(platform::rel(0x80B5_1588usize));
    let global_12 = read_u32(platform::rel(0x80B5_158Cusize));
    let global_13 = read_u32(platform::rel(0x80B5_1590usize));
    let global_14 = read_u32(platform::rel(0x80B5_1594usize));
    let global_15 = read_u32(platform::rel(0x80B5_1598usize));
    let global_16 = read_u32(platform::rel(0x80B5_159Cusize));
    let global_17 = read_u32(platform::rel(0x80B5_15A0usize));
    let global_18 = read_u32(platform::rel(0x80B5_15A4usize));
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
    method_call(platform::rel(0x80B7_41F8u32), platform::rel(0x80B5_160Cu32), platform::rel(0x80B5_159Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_41F8usize), platform::rel(0x80B5_16A4u32));
    write_u32(platform::rel(0x80B7_4204usize), local_68);
    write_u32(platform::rel(0x80B7_4208usize), local_6c);
    write_u32(platform::rel(0x80B7_420Cusize), local_70);
    write_u32(platform::rel(0x80B7_4210usize), local_5c);
    write_u32(platform::rel(0x80B7_4214usize), local_60);
    write_u32(platform::rel(0x80B7_4218usize), local_64);
    write_u32(platform::rel(0x80B7_421Cusize), local_50);
    write_u32(platform::rel(0x80B7_4220usize), local_54);
    write_u32(platform::rel(0x80B7_4224usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_41F8u32), platform::rel(0x80A9_7EA0u32), platform::rel(0x80B7_41E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_15A8usize));
    let global_20 = read_u32(platform::rel(0x80B5_15ACusize));
    let global_21 = read_u32(platform::rel(0x80B5_15B0usize));
    let global_22 = read_u32(platform::rel(0x80B5_15B4usize));
    let global_23 = read_u32(platform::rel(0x80B5_15B8usize));
    let global_24 = read_u32(platform::rel(0x80B5_15BCusize));
    let global_25 = read_u32(platform::rel(0x80B5_15C0usize));
    let global_26 = read_u32(platform::rel(0x80B5_15C4usize));
    let global_27 = read_u32(platform::rel(0x80B5_15C8usize));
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
    method_call(platform::rel(0x80B7_4238u32), platform::rel(0x80B5_162Cu32), platform::rel(0x80B5_15C0u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_4238usize), platform::rel(0x80B5_16A4u32));
    write_u32(platform::rel(0x80B7_4244usize), local_44);
    write_u32(platform::rel(0x80B7_4248usize), local_48);
    write_u32(platform::rel(0x80B7_424Cusize), local_4c);
    write_u32(platform::rel(0x80B7_4250usize), local_38);
    write_u32(platform::rel(0x80B7_4254usize), local_3c);
    write_u32(platform::rel(0x80B7_4258usize), local_40);
    write_u32(platform::rel(0x80B7_425Cusize), local_2c);
    write_u32(platform::rel(0x80B7_4260usize), local_30);
    write_u32(platform::rel(0x80B7_4264usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_4238u32), platform::rel(0x80A9_7EA0u32), platform::rel(0x80B7_4228u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_15CCusize));
    let global_29 = read_u32(platform::rel(0x80B5_15D0usize));
    let global_30 = read_u32(platform::rel(0x80B5_15D4usize));
    let global_31 = read_u32(platform::rel(0x80B5_15D8usize));
    let global_32 = read_u32(platform::rel(0x80B5_15DCusize));
    let global_33 = read_u32(platform::rel(0x80B5_15E0usize));
    let global_34 = read_u32(platform::rel(0x80B5_15E4usize));
    let global_35 = read_u32(platform::rel(0x80B5_15E8usize));
    let global_36 = read_u32(platform::rel(0x80B5_15ECusize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_7F60usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B5_15E4u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80B7_4274u32), platform::rel(0x80B5_1650u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_4280usize), local_20);
    write_u32(platform::rel(0x80B7_4284usize), local_24);
    write_u32(platform::rel(0x80B7_4288usize), local_28);
    write_u32(platform::rel(0x80B7_428Cusize), local_14);
    write_u32(platform::rel(0x80B7_4290usize), local_18);
    write_u32(platform::rel(0x80B7_4294usize), local_1c);
    write_u32(platform::rel(0x80B7_4298usize), local_8);
    write_u32(platform::rel(0x80B7_429Cusize), local_c);
    write_u32(platform::rel(0x80B7_42A0usize), local_10);
    write_u32(platform::rel(0x80B7_4274usize), platform::rel(0x80B5_1670u32));
    write_u32(platform::rel(0x80B7_42A4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B7_4274u32), platform::rel(0x80A9_7F00u32), platform::rel(0x80B7_4268u32), platform::rel(0x80B5_1670u32), local_c, local_8, local_1c, local_18);
    result_9
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A97F70` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a98050_80a97f70(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A9_8050usize), field_30);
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
/// - Address: `0x80A981C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a981c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A98310` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_80a98c10_80a98310(this: usize) -> u32 {
    call1(platform::rel(0x80A9_8C10usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_EEB0usize));
    write_f32(this + 0xDC, global);
    write_u32(this + 0x5F0, field_4 & 0xF);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    if field_4 & 0xF != 0 {
        write_u8(this + 0x348, 1);
    } else {
        let result_2 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
        write_u8(this + 0x348, result_2 as u8);
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_2 = read_f32(platform::rel(0x80B2_EEB4usize));
    write_f32(this + 0xD0, global_2);
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B2_EE50u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_EE74u32), 0, platform::rel(0x80B2_EE80u32));
    let field_348_2 = u32::from(read_u8(this + 0x348));
    let field_7f4d1158 = read_f32(((field_348_2 << 2).wrapping_add(platform::rel(0x80B2_EEA8u32))) as usize);
    write_f32(this + 0xE8, field_7f4d1158);
    write_f32(this + 0xF4, field_7f4d1158);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call3(method, this as u32, platform::rel(0x80B7_42C8u32), platform::rel(0x80B2_EEA8u32));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A98470` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_80064af0_80a98470(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(stack + 0xC, field_100 as u16);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(stack + 0xE, field_102 as u16);
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(stack + 0x10, field_104 as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, (stack + 0xC) as u32, 1, field_b0, field_ac);
    let local_30 = read_f32(stack + 0x28);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_28, local_2c, local_30);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x14, field_464);
    write_f32(stack + 0x18, field_468);
    write_f32(stack + 0x1C, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, (stack + 0x14) as u32, field_468, field_46c);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A986B0` (`d_enemiesNP`), 200 bytes.
pub unsafe fn step_through_800964a0_80a986b0(this: usize, arg4: u32, arg5: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x80B7_4388u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let result_3 = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
        chosen = result_3;
    } else {
        chosen = 0;
    }
    let chosen_2: u32;
    if chosen == 1 {
        let result_4 = call2(0x800A_0FB0, this as u32, object_4 as u32);
        chosen_2 = result_4;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0x3F4) as usize;
        let result_5 = call3(method_3, object_4 as u32, this as u32, 0);
        chosen_2 = result_5;
    }
    chosen_2
}

/// Calls the virtual method in slot `+0x130`.
///
/// # Original (untabled)
/// - Address: `0x80A98880` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_130_80a98880(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x130) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A98890` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800e20a0_80a98890(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_u32(0x8042_A050);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let global_2 = read_f32(0x8042_CC88);
    let global_3 = read_f32(0x8042_CC8C);
    let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(global, this as u32, 1, field_0 as i8 as u32, global_2, global_3);
    let global_4 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_4, 0x17B, stack as u32, 0);
    write_u8(this + 0x600, 1);
    call2(platform::rel(0x80A9_8780usize), this as u32, object_4 as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A98A70` (`d_enemiesNP`), 412 bytes.
pub unsafe fn step_through_80064a30_80a98a70(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method, object_4 as u32);
    write_u32(stack + 0x50, 0x4330_0000);
    let field_7fbd3e60 = u32::from(read_u8(((result & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    let field_e8 = read_f32(object_4 + 0xE8);
    let field_e8_2 = read_f32(this + 0xE8);
    write_u32(stack + 0x54, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80B2_EF10usize))) << 32) | u64::from(read_u32(platform::rel(0x80B2_EF10usize) + 4)));
    let local_58 = f64::from_bits((u64::from(read_u32(stack + 0x50)) << 32) | u64::from(read_u32(stack + 0x50 + 4)));
    let global_2 = read_f32(platform::rel(0x80B2_EF08usize));
    let field_0 = u32::from(read_u8(result_2 as usize));
    let chosen: f32;
    if fadds(f64::from(fsubs(local_58, global)), f64::from(fsubs(f64::from(field_e8), f64::from(field_e8_2)))) > global_2 {
        chosen = global_2;
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_EF0Cusize));
        let chosen_2: f32;
        if fadds(f64::from(fsubs(local_58, global)), f64::from(fsubs(f64::from(field_e8), f64::from(field_e8_2)))) < global_3 {
            chosen_2 = global_3;
        } else {
            chosen_2 = fadds(f64::from(fsubs(local_58, global)), f64::from(fsubs(f64::from(field_e8), f64::from(field_e8_2))));
        }
        chosen = chosen_2;
    }
    let global_4 = read_u32(platform::rel(0x80B2_EEECusize));
    let global_5 = read_u32(platform::rel(0x80B2_EEF0usize));
    let global_6 = read_u32(platform::rel(0x80B2_EEF4usize));
    let global_7 = read_u32(platform::rel(0x80B2_EEF8usize));
    let global_8 = read_u32(platform::rel(0x80B2_EEFCusize));
    let global_9 = read_u32(platform::rel(0x80B2_EF00usize));
    write_u32(stack + 0x34, global_4);
    let global_10 = read_u32(platform::rel(0x80B2_EF04usize));
    write_u32(stack + 0x4C, global_10);
    let local_3c = read_f32(stack + 0x34);
    write_u32(stack + 0x38, global_5);
    let global_11 = read_u32(platform::rel(0x80B2_EEE8usize));
    write_u32(stack + 0x3C, global_6);
    let local_40 = read_f32(stack + 0x38);
    let local_44 = read_f32(stack + 0x3C);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac_3 = read_f32(this + 0xAC);
    write_u32(stack + 0x30, global_11);
    let global_12 = read_f32(platform::rel(0x80B2_EEE0usize));
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, chosen);
    write_f32(this + 0x418, local_3c);
    write_f32(this + 0x41C, local_40);
    write_f32(this + 0x420, local_44);
    write_u32(this + 0x424, global_7);
    write_u32(this + 0x428, global_8);
    write_u32(this + 0x42C, global_9);
    write_u8(this + 0x430, (result & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u8(this + 0x600, 2);
    write_u8(stack + 0x4C, (result & 0xFF) as u8);
    write_u8(stack + 0x4D, field_0 as u8);
    write_f32(stack + 0x24, field_ac_3);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 0x14, field_b4);
    write_f32(stack + 0x20, global_12);
    write_u32(stack + 0x40, global_7);
    write_u32(stack + 0x44, global_8);
    write_u32(stack + 0x48, global_9);
    write_f32(stack + 0x30, chosen);
    1
}

/// Stores 5 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A98FE0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_ec_80a98fe0(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80B2_EEB4usize));
    write_f32(this + 0xEC, global);
    if field_e8 < global {
        let global_2 = read_f32(platform::rel(0x80B2_EF48usize));
        write_f32(this + 0xE8, global_2);
    } else {
        let global_3 = read_f32(platform::rel(0x80B2_EF4Cusize));
        write_f32(this + 0xE8, global_3);
    }
    let global_4 = read_f32(platform::rel(0x80B2_EEB4usize));
    let global_5 = read_f32(platform::rel(0x80B2_EF50usize));
    write_f32(this + 0xF4, global_4);
    write_f32(this + 0x11C, global_5);
    global_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A99030` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a99030() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A99040` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_8006cd90_80a99040(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80B2_EEB4usize));
    if field_e8 == global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_42C8u32), field_e8);
    }
}

/// Stores 4 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A990B0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80a990b0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80B2_EEB4usize));
    let global_2 = read_f32(platform::rel(0x80B2_EF4Cusize));
    let global_3 = read_f32(platform::rel(0x80B2_EF54usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x114, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A990E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a990e0() {
}

/// Stores 8 fields, starting at `+0x11C`.
///
/// # Original (untabled)
/// - Address: `0x80A99130` (`d_enemiesNP`), 172 bytes.
pub unsafe fn copy_into_11c_80a99130(this: usize, value1: f32) -> f32 {
    let field_5fc = u32::from(read_u16(this + 0x5FC));
    let field_5f0 = read_u32(this + 0x5F0);
    let field_7f4d10a8 = read_f32(((field_5fc << 2).wrapping_add(platform::rel(0x80B2_EF58u32))) as usize);
    write_f32(this + 0x11C, field_7f4d10a8);
    let chosen: f32;
    if field_5f0 != 0 {
        let pointer = read_u32(0x8042_A100) as usize;
        let field_8c0 = read_f32(pointer + 0x8C0);
        write_f32(this + 0xE8, field_8c0);
        chosen = value1;
    } else {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_5fe = u32::from(read_u16(this + 0x5FE));
        let field_7f4d1158 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_EEA8u32))) as usize);
        write_f32(this + 0xE8, field_7f4d1158);
        if field_5fe != 0 {
            let global = read_f32(platform::rel(0x80B2_EF64usize));
            write_f32(this + 0xE8, (f64::from(field_7f4d1158) * f64::from(global)) as f32);
        }
        chosen = field_7f4d1158;
    }
    let field_348_2 = u32::from(read_u8(this + 0x348));
    let field_5fe_2 = u32::from(read_u16(this + 0x5FE));
    let field_e8 = read_f32(this + 0xE8);
    let field_7fbd3e5c = read_u16(((field_348_2 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_f32(this + 0xF4, field_e8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    if field_5fe_2 != 0 {
        write_u32(this + 0x5F8, 0x2D);
        return chosen;
    }
    write_u32(this + 0x5F8, 0xA);
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A991E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a991e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A99450` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a99450() {
}

/// Stores 2 fields, starting at `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80A99550` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_ec_80a99550(this: usize) {
    let global = read_f32(platform::rel(0x80B2_EF88usize));
    write_f32(this + 0xEC, global);
    write_u32(this + 0x5F8, 0xA);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A99570` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a99570() {
}

/// Stores 6 fields, starting at `+0x5EC`.
///
/// # Original (untabled)
/// - Address: `0x80A99660` (`d_enemiesNP`), 72 bytes.
pub unsafe fn copy_into_5ec_80a99660(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x80B2_EF8Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_EF94usize));
    let field_7f4d1070 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B2_EF90u32))) as usize) as i16 as u32;
    let global_3 = read_f32(platform::rel(0x80B2_EF54usize));
    write_f32(this + 0x5EC, field_e8);
    write_u16(this + 0x102, field_7f4d1070 as u16);
    write_f32(this + 0xEC, global);
    write_f32(this + 0x118, global_2);
    write_f32(this + 0x114, global_3);
    write_u8(this + 0x601, 0);
    global_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A996B0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80a996b0(this: usize) -> f32 {
    let field_5ec = read_f32(this + 0x5EC);
    let global = read_f32(platform::rel(0x80B2_EEB4usize));
    write_f32(this + 0xE8, field_5ec);
    write_f32(this + 0x118, global);
    write_f32(this + 0x114, global);
    field_5ec
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A998D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a998d0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A998E0` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_8006cd90_80a998e0(this: usize) -> u32 {
    let field_600 = u32::from(read_u8(this + 0x600));
    if field_600 == 2 {
        call1(0x8006_CD90, this as u32);
    }
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_600_2 = u32::from(read_u8(this + 0x600));
    if field_600_2 != 0 {
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(0x1000) as u16);
    } else {
        let field_104 = u32::from(read_u16(this + 0x104));
        if field_104 != 0x8000 {
            let field_104_2 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, field_104_2.wrapping_add(0x1000) as u16);
        }
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        if field_100_2 != 0 {
            if (field_100_2 as i32) < 0 {
                write_u16(this + 0x100, field_100_2.wrapping_add(0x1000) as u16);
                if ((field_100_2.wrapping_add(0x1000) as i16 as u32) as i32) < 0 {
                    let pointer = read_u32(0x8042_9DD0) as usize;
                    let global = read_f32(platform::rel(0x80B2_EFA0usize));
                    let field_b0 = read_f32(this + 0xB0);
                    let field_8fec4 = read_f32(pointer + 0x0008_FEC4);
                    if fadds(f64::from(global), f64::from(field_b0)) < field_8fec4 {
                        let field_5fe = u32::from(read_u16(this + 0x5FE));
                        if field_5fe == 0 {
                            write_u16(this + 0x5FE, 1);
                        }
                    }
                    let pointer_2 = read_u32(0x8042_9DD0) as usize;
                    let global_2 = read_f32(platform::rel(0x80B2_EFA4usize));
                    let field_b0_2 = read_f32(this + 0xB0);
                    let field_8fec4_2 = read_f32(pointer_2 + 0x0008_FEC4);
                    let chosen: u32;
                    if field_b0_2 < fsubs(f64::from(field_8fec4_2), f64::from(global_2)) {
                        let method_call = platform::guest_fn!(0x8006_4D10, fn(u32, u32, f32, f32) -> u32);
                        let result_4 = method_call(this as u32, 1, field_b0_2, field_8fec4_2);
                        chosen = result_4;
                    } else {
                        chosen = (pointer_2 + 0x0009_0000) as u32;
                    }
                    return chosen;
                }
                write_u16(this + 0x100, 0);
            } else {
                write_u16(this + 0x100, field_100_2.wrapping_sub(0x1000) as u16);
                if ((field_100_2.wrapping_sub(0x1000) as i16 as u32) as i32) <= 0 {
                    write_u16(this + 0x100, 0);
                }
            }
        }
    }
    let pointer_3 = read_u32(0x8042_9DD0) as usize;
    let global_3 = read_f32(platform::rel(0x80B2_EFA0usize));
    let field_b0_3 = read_f32(this + 0xB0);
    let field_8fec4_3 = read_f32(pointer_3 + 0x0008_FEC4);
    if fadds(f64::from(global_3), f64::from(field_b0_3)) < field_8fec4_3 {
        let field_5fe_2 = u32::from(read_u16(this + 0x5FE));
        if field_5fe_2 == 0 {
            write_u16(this + 0x5FE, 1);
        }
    }
    let pointer_4 = read_u32(0x8042_9DD0) as usize;
    let global_4 = read_f32(platform::rel(0x80B2_EFA4usize));
    let field_b0_4 = read_f32(this + 0xB0);
    let field_8fec4_4 = read_f32(pointer_4 + 0x0008_FEC4);
    let chosen_2: u32;
    if field_b0_4 < fsubs(f64::from(field_8fec4_4), f64::from(global_4)) {
        let method_call = platform::guest_fn!(0x8006_4D10, fn(u32, u32, f32, f32) -> u32);
        let result_5 = method_call(this as u32, 1, field_b0_4, field_8fec4_4);
        chosen_2 = result_5;
    } else {
        chosen_2 = (pointer_4 + 0x0009_0000) as u32;
    }
    chosen_2
}

/// Writes fixed values, starting at `+0x36C`.
///
/// # Original (untabled)
/// - Address: `0x80A99B60` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_36c_80a99b60(this: usize) {
    write_u8(this + 0x36C, 0);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A99B70` (`d_enemiesNP`), 448 bytes.
pub unsafe fn step_through_8006cde0_80a99b70(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_EF40usize));
    let pointer = read_u32(0x8042_9DD0) as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_8fec4 = read_f32(pointer + 0x0008_FEC4);
    let chosen: u32;
    if fadds(f64::from(global), f64::from(field_b0)) < field_8fec4 {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let field_5f4 = read_u32(this + 0x5F4);
    if field_5f4 != 0 {
        write_u32(this + 0x5F4, field_5f4.wrapping_sub(1));
    }
    let chosen_2: u32;
    if chosen == 0 {
        let method_call = platform::guest_fn!(0x8006_CDE0, fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, field_5f4, global, field_8fec4);
        let field_462 = u32::from(read_u8(this + 0x462));
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        let field_7f4d1048 = read_u16(((field_462 << 1).wrapping_add(platform::rel(0x80B2_EFB8u32))) as usize) as i16 as u32;
        write_u16(this + 0x100, field_100.wrapping_add(field_7f4d1048) as u16);
        chosen_2 = field_100;
    } else {
        let field_462_2 = u32::from(read_u8(this + 0x462));
        let field_100_2 = read_u16(this + 0x100) as i16 as u32;
        let field_7f4d1044 = read_u16(((field_462_2 << 1).wrapping_add(platform::rel(0x80B2_EFBCu32))) as usize) as i16 as u32;
        write_u16(this + 0x100, field_100_2.wrapping_add(field_7f4d1044) as u16);
        chosen_2 = platform::rel(0x80B2_EFBCu32);
    }
    let result_2 = call2(0x8009_55F0, this as u32, chosen_2);
    let chosen_3: u32;
    if chosen == 0 {
        let result_3 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
        let chosen_4: u32;
        if result_3 != 0 {
            chosen_4 = 1;
        } else {
            chosen_4 = 0;
        }
        let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        let chosen_5: u32;
        let chosen_6: u32;
        if result_4 != 0 {
            let chosen_7: u32;
            let chosen_8: u32;
            if chosen_4 == 0 {
                let field_460 = read_u16(this + 0x460) as i16 as u32;
                write_u16(this + 0x460, field_460.wrapping_sub(1) as u16);
                let chosen_9: u32;
                if ((field_460.wrapping_sub(1) as i16 as u32) as i32) > 0 {
                    let field_e8 = read_f32(this + 0xE8);
                    let global_2 = read_f32(platform::rel(0x80B2_EFC0usize));
                    let global_3 = read_f32(platform::rel(0x80B2_EF78usize));
                    write_f32(this + 0xEC, global_3);
                    write_f32(this + 0xE8, (f64::from(field_e8) * f64::from(global_2)) as f32);
                    chosen_9 = chosen_4;
                } else {
                    chosen_9 = 1;
                }
                chosen_7 = field_460;
                chosen_8 = chosen_9;
            } else {
                chosen_7 = result_4;
                chosen_8 = chosen_4;
            }
            chosen_5 = chosen_7;
            chosen_6 = chosen_8;
        } else {
            chosen_5 = result_4;
            chosen_6 = chosen_4;
        }
        if chosen_6 == 0 {
            return chosen_5;
        }
        let field_348 = u32::from(read_u8(this + 0x348));
        let global_4 = read_f32(platform::rel(0x80B2_EEB4usize));
        let field_7fbd3e50 = read_f32(((field_348 << 2).wrapping_sub(0x7FBD_3E50)) as usize);
        write_f32(this + 0xEC, global_4);
        let global_5 = read_f32(platform::rel(0x80B2_EFC4usize));
        write_f32(this + 0xE8, global_4);
        let global_6 = read_f32(platform::rel(0x80B2_EF4Cusize));
        write_u16(this + 0x100, 0);
        let global_7 = read_f32(platform::rel(0x80B2_EF54usize));
        let field_38d = u32::from(read_u8(this + 0x38D));
        let method_call = platform::guest_fn!(platform::rel(0x80A9_8DF0usize), fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
        let result_5 = method_call(this as u32, field_38d, 0, field_7fbd3e50, global_5, global_6, global_7);
        chosen_3 = result_5;
    } else {
        let field_5f4_2 = read_u32(this + 0x5F4);
        let chosen_10: u32;
        if field_5f4_2 == 0 {
            write_u16(this + 0x100, 0);
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0xD4) as usize;
            let result_6 = call2(method, this as u32, platform::rel(0x80B7_42C8u32));
            chosen_10 = result_6;
        } else {
            chosen_10 = result_2;
        }
        chosen_3 = chosen_10;
    }
    chosen_3
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9A520` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a9a600_80a9a520(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A9_A600usize), field_30);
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
/// - Address: `0x80A9A770` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a9a770(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80065080`.
///
/// # Original (untabled)
/// - Address: `0x80A9AF30` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80065080_80a9af30(this: usize) -> u32 {
    let field_c24 = read_u32(this + 0xC24);
    if field_c24 != 0 {
        return 0;
    }
    let result = call1(0x8006_5080, this as u32);
    result
}

/// Writes fixed values, starting at `+0xC84`.
///
/// # Original (untabled)
/// - Address: `0x80A9B2B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_c84_80a9b2b0(this: usize, arg4: usize) {
    let global = u32::from(read_u8(0x8042_9CFA));
    if global & 8 != 0 {
        return;
    }
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return;
        }
    }
    write_u8(this + 0xC84, 1);
}

/// Writes fixed values, starting at `+0xC84`.
///
/// # Original (untabled)
/// - Address: `0x80A9B2E0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn reset_c84_80a9b2e0(this: usize, arg4: usize) {
    let global = u32::from(read_u8(0x8042_9CFA));
    if global & 8 != 0 {
        return;
    }
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return;
        }
    }
    write_u8(this + 0xC84, 1);
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9B980` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_802dca98_80a9b980(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0xBC4), platform::rel(0x80A0_0200u32), 0xC, 8);
        call4(0x802D_CA98, arg3.wrapping_add(0xB64), platform::rel(0x80A0_0200u32), 0xC, 8);
        call2(0x8007_F810, arg3.wrapping_add(0x904), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x744), platform::rel(0x80A0_0360u32), 0x38, 8);
        call4(0x802D_CA98, arg3.wrapping_add(0x544), 0x8016_9D20, 0x40, 8);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80A9BA60` (`d_enemiesNP`), 140 bytes.
pub unsafe fn create_80a9ba60() -> u32 {
    let result = call1(0x8016_28C0, 0x660);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_2080u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B5_2080u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_9CD0, result.wrapping_add(0x588));
        call1(0x8016_8D10, result.wrapping_add(0x5C8));
        write_u32(result.wrapping_add(0x5C8) as usize, platform::rel(0x80B3_30E0u32));
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BAF0` (`d_enemiesNP`), 340 bytes.
pub unsafe fn step_through_80a9c320_80a9baf0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, ((field_4 & 0xF) ^ 1) as u8);
    write_u8(this + 0x658, ((field_4 & 0xF) ^ 1) as u8);
    call1(platform::rel(0x80A9_C320usize), this as u32);
    let global = read_f32(platform::rel(0x80B2_F12Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_F134usize));
    let global_3 = read_f32(platform::rel(0x80B2_F130usize));
    let global_4 = read_f32(platform::rel(0x80B2_F138usize));
    let global_5 = read_f32(platform::rel(0x80B2_F0D0usize));
    let global_6 = read_f32(platform::rel(0x80B2_F0CCusize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x114, global_5);
    write_f32(this + 0x11C, global_6);
    write_f32(this + 0x628, global_3);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_F0F0u32), platform::rel(0x80B2_F0C0u32), global_2, global_3, global, global_5, global_6);
    let global_7 = read_f32(platform::rel(0x80B2_F130usize));
    write_f32(this + 0x604, global_7);
    write_f32(this + 0x60C, global_7);
    call2(platform::rel(0x80A9_C080usize), this as u32, 1);
    let field_600 = read_f32(this + 0x600);
    let field_604 = read_f32(this + 0x604);
    let field_608 = read_f32(this + 0x608);
    let field_60c = read_f32(this + 0x60C);
    write_f32(this + 0x164, field_600);
    write_f32(this + 0x168, field_604);
    write_f32(this + 0x16C, field_608);
    write_f32(this + 0x170, field_60c);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, field_608, field_604, field_600);
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x1E8, global_8 as u8);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F114u32), 0, platform::rel(0x80B2_F120u32));
    let global_9 = read_f32(platform::rel(0x80B2_F0E0usize));
    let global_10 = read_f32(platform::rel(0x80B2_F0E4usize));
    let global_11 = read_f32(platform::rel(0x80B2_F0ECusize));
    let global_12 = read_f32(platform::rel(0x80B2_F0E8usize));
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_10);
    write_f32(this + 0x318, global_12);
    write_f32(this + 0x31C, global_11);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B7_44C8u32), platform::rel(0x80B2_F0E0u32), global_12, global_10, global_9);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BC50` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_80a9c770_80a9bc50(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_620 = read_f32(this + 0x620);
    let field_b0 = read_f32(this + 0xB0);
    let field_600 = read_f32(this + 0x600);
    let field_608 = read_f32(this + 0x608);
    let field_60c = read_f32(this + 0x60C);
    write_f32(this + 0x604, fsubs(f64::from(field_620), f64::from(field_b0)));
    write_f32(this + 0x164, field_600);
    write_f32(this + 0x168, fsubs(f64::from(field_620), f64::from(field_b0)));
    write_f32(this + 0x16C, field_608);
    write_f32(this + 0x170, field_60c);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_C770usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, 0, field_608, field_600, fsubs(f64::from(field_620), f64::from(field_b0)));
    call2(0x8006_4F50, this as u32, 0);
    let global = read_f32(platform::rel(0x80B2_F0C0usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BCF0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_virtual_80a9bcf0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x14) as usize;
    call1(method, (this + 0x548) as u32);
    let field_638 = read_u32(this + 0x638);
    if field_638 == 1 {
        let object_588 = read_u32(this + 0x588) as usize;
        let method_2 = read_u32(object_588 + 0x14) as usize;
        call1(method_2, (this + 0x588) as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A9BD50` (`d_enemiesNP`), 20 bytes.
pub unsafe fn return_1_80a9bd50() -> u32 {
    1
}

/// Calls `0x80A9C0D0`.
///
/// # Original (untabled)
/// - Address: `0x80A9BD60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a9c0d0_80a9bd60(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A9_C0D0usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BD70` (`d_enemiesNP`), 152 bytes.
pub unsafe fn step_through_800964a0_80a9bd70(this: usize, arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, this as u32, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result == 2 {
            return result;
        }
        let field_ec = read_f32(this + 0xEC);
        let field_e8 = read_f32(this + 0xE8);
        write_f32(stack, field_e8);
        write_f32(stack + 4, field_ec);
        let method_call = platform::guest_fn!(0x800A_0EA0, fn(u32, u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(this as u32, object_4 as u32, stack as u32, 0x8035_7BB4, 1, field_e8);
        chosen = result_2;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result_3 = call3(method, object_4 as u32, this as u32, 0);
        chosen = result_3;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BE10` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_800964a0_80a9be10(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result == 1 {
        let result_2 = call2(0x800A_0FB0, arg3, object_4 as u32);
        chosen = result_2;
    } else {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result_3 = call3(method, object_4 as u32, arg3, 0);
        chosen = result_3;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BEB0` (`d_enemiesNP`), 280 bytes.
pub unsafe fn step_through_800b8700_80a9beb0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B2_F13Cusize));
    let global_2 = read_f32(platform::rel(0x80B2_F144usize));
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x18, global);
    let global_3 = read_f32(platform::rel(0x80B2_F140usize));
    write_u32(stack + 0x28, 0);
    let global_4 = read_f32(platform::rel(0x80B2_F12Cusize));
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x54, 0);
    write_u32(stack + 0x58, 0);
    write_u32(stack + 0x5C, 0);
    write_f32(stack + 0x1C, global);
    write_f32(stack + 0x20, global_3);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x24, 0);
    write_f32(stack + 0x28, field_ac);
    write_f32(stack + 0x2C, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x30, field_b4);
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_3);
    write_f32(stack + 0x34, global);
    write_f32(stack + 0x38, global);
    write_f32(stack + 0x3C, global_3);
    write_f32(stack + 0x40, global_4);
    write_f32(stack + 0x44, global_4);
    write_f32(stack + 0x48, global_4);
    write_f32(stack + 0x4C, global_4);
    write_f32(stack + 0x50, global_4);
    write_f32(stack + 0x54, global_4);
    write_f32(stack + 0x58, global_4);
    write_f32(stack + 0x5C, global_4);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x24) as u32, 1, platform::rel(0x80B2_F098u32), global_3, global, field_ac, fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x24) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9BFD0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn step_through_80a9c770_80a9bfd0(this: usize) -> u32 {
    let field_638 = read_u32(this + 0x638);
    if field_638 == 1 {
        write_u32(this + 0x634, 1);
        call2(platform::rel(0x80A9_C770usize), this as u32, 1);
        write_u32(this + 0x638, 0);
    }
    let global = read_f32(platform::rel(0x80B2_F134usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A9_C690usize), fn(u32, u32, f32) -> u32);
    method_call(this as u32, 4, global);
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    let result_3 = call1(method, (this + 0x548) as u32);
    result_3
}

/// Calls `0x80A9C690`.
///
/// # Original (untabled)
/// - Address: `0x80A9C050` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80a9c690_80a9c050(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B2_F134usize));
    let method_call = platform::guest_fn!(platform::rel(0x80A9_C690usize), fn(u32, u32, f32) -> u32);
    let result = method_call(arg3, 0, global);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80A9C060` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80a9c060(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_44C8u32));
    result
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A9C830` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e8_80a9c830(this: usize) {
    let global = read_f32(platform::rel(0x80B2_F12Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9C850` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9c850() {
}

/// Calls `0x80A9C080`.
///
/// # Original (untabled)
/// - Address: `0x80A9C970` (`d_enemiesNP`), 20 bytes.
pub unsafe fn call_80a9c080_80a9c970(this: usize) -> u32 {
    write_u32(this + 0x638, 0);
    write_u32(this + 0x634, 0);
    let result = call2(platform::rel(0x80A9_C080usize), this as u32, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9C990` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9c990() {
}

/// Stores 8 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80A9CA70` (`d_enemiesNP`), 92 bytes.
pub unsafe fn copy_into_e8_80a9ca70(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_F12Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_7f4d0e78 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F188u32))) as usize);
    let global_2 = read_f32(platform::rel(0x80B2_F0C4usize));
    let global_3 = read_f32(platform::rel(0x80B2_F0D0usize));
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x62C, fadds(f64::from(field_ac), f64::from(field_7f4d0e78)));
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0x114, global_3);
    write_f32(this + 0x630, field_b0);
    write_u32(this + 0x648, 0);
    write_u8(this + 0x45D, 0);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9CAD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9cad0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80A9CCD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80a9ccd0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9CE10` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_80a9c690_80a9ce10(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_F134usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_658 = u32::from(read_u8(this + 0x658));
    write_u8(this + 0x348, field_658 as u8);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_C690usize), fn(u32, u32, f32) -> u32);
    method_call(this as u32, 3, global);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd3e5c = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u8(this + 0x348, field_348 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let result_2 = call1(0x800A_1470, this as u32);
    let field_638 = read_u32(this + 0x638);
    write_u16(this + 0x102, field_102 as u16);
    let chosen: u32;
    if field_638 == 1 {
        write_u32(this + 0x634, 1);
        let result_3 = call2(platform::rel(0x80A9_C770usize), this as u32, 1);
        write_u32(this + 0x638, 0);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80A9CEC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80a9cec0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9CED0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80a9ced0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9CF20` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_80a9c690_80a9cf20(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B2_F134usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_658 = u32::from(read_u8(this + 0x658));
    write_u8(this + 0x348, field_658 as u8);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_C690usize), fn(u32, u32, f32) -> u32);
    method_call(this as u32, 3, global);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd3e5c = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u8(this + 0x348, field_348 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let result_2 = call1(0x800A_16A0, this as u32);
    let field_638 = read_u32(this + 0x638);
    write_u16(this + 0x102, field_102 as u16);
    let chosen: u32;
    if field_638 == 1 {
        write_u32(this + 0x634, 1);
        let result_3 = call2(platform::rel(0x80A9_C770usize), this as u32, 1);
        write_u32(this + 0x638, 0);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80A9CFD0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80a9cfd0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9CFE0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80a9cfe0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Calls the virtual method in slot `+0x3FC`.
///
/// # Original (untabled)
/// - Address: `0x80A9D030` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_3fc_80a9d030(_arg3: u32, arg4: usize) -> u32 {
    let field_10c = read_f32(arg4 + 0x10C);
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let global = read_f32(platform::rel(0x80B2_F194usize));
    let method = read_u32(object_60 + 0x3FC) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(arg4 as u32, 1, 0, 0, global, field_10c);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9D060` (`d_enemiesNP`), 144 bytes.
pub unsafe fn step_through_80168d80_80a9d060(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x5C8) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5C8), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x588), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9D6B0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80a9d790_80a9d6b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80A9_D790usize), field_30);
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
/// - Address: `0x80A9D900` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80a9d900(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9DA00` (`d_enemiesNP`), 388 bytes.
pub unsafe fn step_through_80a9de90_80a9da00(this: usize) -> u32 {
    call1(platform::rel(0x80A9_DE90usize), this as u32);
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x80B2_F200usize));
    write_u8(this + 0x348, (field_4 & 0xF) as u8);
    write_u32(this + 0x5AC, (field_4 >> 4) & 0xF);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    if (field_4 >> 4) & 0xF == 1 {
        let global_2 = read_f32(platform::rel(0x80B2_F204usize));
        let global_3 = read_f32(platform::rel(0x80B2_F208usize));
        write_f32(this + 0x114, global_2);
        write_f32(this + 0x118, global_3);
        write_u32(this + 0x5A8, 2);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F1D8u32), 0, 0, global_2);
    } else {
        let field_7f4d0e18 = read_f32((((field_4 & 0xF) << 2).wrapping_add(platform::rel(0x80B2_F1E8u32))) as usize);
        let global_4 = read_f32(platform::rel(0x80B2_F20Cusize));
        write_u32(this + 0x5A8, 0);
        write_f32(this + 0xE8, field_7f4d0e18);
        write_f32(this + 0xEC, global_4);
        write_f32(this + 0xF0, global_4);
        write_u32(this + 0x588, 0);
        write_u32(this + 0x598, 4);
        write_u32(this + 0x58C, 0);
        write_u32(this + 0x59C, 4);
        write_u32(this + 0x590, 0);
        write_u32(this + 0x5A0, 4);
        write_u32(this + 0x594, 0);
        write_u32(this + 0x5A4, 4);
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B2_F1A4u32), 0, field_7f4d0e18);
        call1(0x8008_C330, (this + 0x148) as u32);
        let global_5 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x1E8, global_5 as u8);
        call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B2_F1D8u32), 0, platform::rel(0x80B2_F1C8u32));
    }
    let pointer = read_u32(0x8042_A1C8) as usize;
    let global_6 = read_u32(0x8042_9E98);
    let field_120e = u32::from(read_u8(pointer + 0x120E));
    let field_2c = read_u32(global_6.wrapping_add(field_120e.wrapping_mul(0x3B0)).wrapping_add(0x2C) as usize);
    let chosen: u32;
    if field_2c != 0 {
        chosen = global_6.wrapping_add(field_120e.wrapping_mul(0x3B0));
    } else {
        chosen = 0;
    }
    let result_6 = call2(0x8008_E770, chosen, (this + 0xAC) as u32);
    let global_7 = read_f32(platform::rel(0x80B2_F1F0usize));
    let global_8 = read_f32(platform::rel(0x80B2_F1F4usize));
    let global_9 = read_f32(platform::rel(0x80B2_F1FCusize));
    let global_10 = read_f32(platform::rel(0x80B2_F1F8usize));
    write_u8(this + 0x349, result_6 as u8);
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_10);
    write_f32(this + 0x31C, global_9);
    1
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9DB90` (`d_enemiesNP`), 472 bytes.
pub unsafe fn step_through_8008c380_80a9db90(this: usize) -> u32 {
    let field_588 = read_u32(this + 0x588);
    if field_588 != 0 {
        write_u32(this + 0x588, field_588.wrapping_sub(1));
    }
    let field_598 = read_u32(this + 0x598);
    if field_598 != 0 {
        write_u32(this + 0x598, field_598.wrapping_sub(1));
    }
    let field_58c = read_u32(this + 0x58C);
    if field_58c != 0 {
        write_u32(this + 0x58C, field_58c.wrapping_sub(1));
    }
    let field_59c = read_u32(this + 0x59C);
    if field_59c != 0 {
        write_u32(this + 0x59C, field_59c.wrapping_sub(1));
    }
    let field_590 = read_u32(this + 0x590);
    if field_590 != 0 {
        write_u32(this + 0x590, field_590.wrapping_sub(1));
    }
    let field_5a0 = read_u32(this + 0x5A0);
    if field_5a0 != 0 {
        write_u32(this + 0x5A0, field_5a0.wrapping_sub(1));
    }
    let field_594 = read_u32(this + 0x594);
    if field_594 != 0 {
        write_u32(this + 0x594, field_594.wrapping_sub(1));
    }
    let field_5a4 = read_u32(this + 0x5A4);
    if field_5a4 != 0 {
        write_u32(this + 0x5A4, field_5a4.wrapping_sub(1));
    }
    let field_5a8 = read_u32(this + 0x5A8);
    if field_5a8 == 1 {
        call3(0x8008_C380, (this + 0x148) as u32, field_5a4, (this + 8) as u32);
        write_u32(this + 0x5A8, 2);
    }
    let field_5a8_2 = read_u32(this + 0x5A8);
    if field_5a8_2 != 0 {
        call1(0x8006_CDE0, this as u32);
    }
    call1(0x8009_55F0, this as u32);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_sub(0x800) as u16);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result_4 = call2(method, (this + 0x394) as u32, field_100);
    let vtable = read_u32(result_4 as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_5 = call2(method_2, result_4, 0x8035_8084);
    if (0u32.wrapping_sub(result_5) | result_5) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_6 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_6 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_7 = call2(method_4, result_6, 0x8035_80C4);
        if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
            call1(platform::rel(0x80A9_DDB0usize), this as u32);
            let result_9 = call2(0x8006_4F50, this as u32, 2);
            if result_9 != 0 {
                call1(0x8016_2510, this as u32);
            }
            return 1;
        }
        let result_11 = call1(0x8009_6E60, this as u32);
        if result_11 & 4 == 0 {
            if result_11 & 1 == 0 {
                call1(platform::rel(0x80A9_DDB0usize), this as u32);
                let result_13 = call2(0x8006_4F50, this as u32, 2);
                if result_13 != 0 {
                    call1(0x8016_2510, this as u32);
                }
                return 1;
            }
        }
        call1(platform::rel(0x80A9_DF40usize), this as u32);
    } else {
        call1(platform::rel(0x80A9_DDB0usize), this as u32);
        let result_17 = call2(0x8006_4F50, this as u32, 2);
        if result_17 != 0 {
            call1(0x8016_2510, this as u32);
        }
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80A9DD70` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80a9dd70(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80A9DDA0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80a9dda0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E030` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80097d30_80a9e030(this: usize) -> u32 {
    call1(0x8009_7D30, this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B2_F20Cusize));
    let field_7f4d0de8 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B2_F218u32))) as usize);
    write_f32(this + 0xE8, field_7f4d0de8);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    let method_call = platform::guest_fn!(platform::rel(0x80A9_E0D0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B3_0000u32), platform::rel(0x80B2_F218u32), field_7f4d0de8);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E0F0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_800964a0_80a9e0f0(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result != 0 {
        if result == 2 {
            return result;
        }
        let result_2 = call1(platform::rel(0x80A9_DF40usize), arg3);
        chosen = result_2;
    } else {
        call1(platform::rel(0x80A9_DF40usize), arg3);
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result_4 = call3(method, object_4 as u32, arg3, 0);
        chosen = result_4;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E170` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_800964a0_80a9e170(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    if result != 1 {
        let object_60 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 0);
    }
    let result_3 = call1(platform::rel(0x80A9_DF40usize), arg3);
    result_3
}

/// Calls `0x80A9DF40`.
///
/// # Original (untabled)
/// - Address: `0x80A9E1E0` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a9df40_80a9e1e0(arg3: u32) -> u32 {
    call1(platform::rel(0x80A9_DF40usize), arg3);
    1
}

/// Calls `0x80A9DF40`.
///
/// # Original (untabled)
/// - Address: `0x80A9E210` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80a9df40_80a9e210(arg3: u32) -> u32 {
    call1(platform::rel(0x80A9_DF40usize), arg3);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80A9E240` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80056bd0_80a9e240(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c == 1 {
        let result = call1(0x8005_6BD0, object_4 as u32);
        if result == 0 {
            call1(platform::rel(0x80A9_DF40usize), arg3);
            return 1;
        }
        call2(0x8009_6710, arg3, object_4 as u32);
        call2(0x8009_6700, arg3, object_4 as u32);
    } else {
        call1(platform::rel(0x80A9_DF40usize), arg3);
    }
    1
}

/// Calls the virtual method in slot `+0x118`.
///
/// # Original (untabled)
/// - Address: `0x80A9E2C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_118_80a9e2c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x118) as usize;
    call1(method, this as u32);
    1
}
