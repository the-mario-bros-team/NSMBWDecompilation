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
/// - Address: `0x80723240` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80723240() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723250` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_80162d50_80723250(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_2 = call2(0x8016_2D50, 0x1B, 0);
            let chosen_2: u32;
            if result_2 != 0 {
                let object_394 = read_u32(result_2.wrapping_add(0x394) as usize) as usize;
                let method_2 = read_u32(object_394 + 0x28) as usize;
                let result_3 = call1(method_2, result_2.wrapping_add(0x394));
                let vtable = read_u32(result_3 as usize) as usize;
                let method_3 = read_u32(vtable + 0x14) as usize;
                let result_4 = call2(method_3, result_3, platform::rel(0x8082_CAC4u32));
                let chosen_3: u32;
                if result_4 != 0 {
                    let field_360_2 = read_u32(this + 0x360);
                    write_u32(this + 0x360, field_360_2.wrapping_add(1));
                    chosen_3 = field_360_2;
                } else {
                    chosen_3 = result_4;
                }
                chosen_2 = chosen_3;
            } else {
                chosen_2 = result_2;
            }
            return chosen_2;
        }
        chosen = result;
    } else {
        let result_5 = call1(0x8016_9020, (this + 0x584) as u32);
        if result_5 != 0 {
            let result_6 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A6F8u32));
            write_u32(stack, result_6);
            call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
            let global = read_f32(platform::rel(0x807C_D174usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
            let global_2 = read_f32(platform::rel(0x807C_D16Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x584) as u32, global_2);
            let field_360_3 = read_u32(this + 0x360);
            write_u32(this + 0x360, field_360_3.wrapping_add(1));
            return field_360_3;
        }
        chosen = result_5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807233F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807233f0() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723400` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_801690e0_80723400(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    let result = call1(method, (this + 0x544) as u32);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 == 1 {
        let global = read_f32(platform::rel(0x807C_D17Cusize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x584) as u32, global);
        if result_2 != 0 {
            let global_2 = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
            call4(0x8019_8C30, global_2, 0x441, (stack + 8) as u32, 0);
        }
        let result_5 = call1(0x8016_9020, (this + 0x584) as u32);
        let chosen_2: u32;
        if result_5 != 0 {
            let result_6 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x8080_A6F8u32));
            write_u32(stack, result_6);
            call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 0);
            let global_3 = read_f32(platform::rel(0x807C_D174usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x544) as u32, (this + 0x584) as u32, global_3);
            let global_4 = read_f32(platform::rel(0x807C_D16Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x584) as u32, global_4);
            let field_360_2 = read_u32(this + 0x360);
            write_u32(this + 0x360, field_360_2.wrapping_add(1));
            chosen_2 = field_360_2;
        } else {
            chosen_2 = result_5;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x80723500` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_80723500() -> u32 {
    0x800
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723510` (`d_basesNP`), 888 bytes.
pub unsafe fn step_through_80722930_80723510() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_AA00usize));
    let global_2 = read_u32(platform::rel(0x8080_AA04usize));
    let global_3 = read_u32(platform::rel(0x8080_AA08usize));
    let global_4 = read_u32(platform::rel(0x8080_AA0Cusize));
    let global_5 = read_u32(platform::rel(0x8080_AA10usize));
    let global_6 = read_u32(platform::rel(0x8080_AA14usize));
    let global_7 = read_u32(platform::rel(0x8080_AA18usize));
    let global_8 = read_u32(platform::rel(0x8080_AA1Cusize));
    let global_9 = read_u32(platform::rel(0x8080_AA20usize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8072_2930usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8080_AA18u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8083_02CCu32), platform::rel(0x8080_AA90u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_02D8usize), local_8c);
    write_u32(platform::rel(0x8083_02DCusize), local_90);
    write_u32(platform::rel(0x8083_02E0usize), local_94);
    write_u32(platform::rel(0x8083_02E4usize), local_80);
    write_u32(platform::rel(0x8083_02E8usize), local_84);
    write_u32(platform::rel(0x8083_02ECusize), local_88);
    write_u32(platform::rel(0x8083_02F0usize), local_74);
    write_u32(platform::rel(0x8083_02F4usize), local_78);
    write_u32(platform::rel(0x8083_02F8usize), local_7c);
    write_u32(platform::rel(0x8083_02CCusize), platform::rel(0x8080_AB3Cu32));
    write_u32(platform::rel(0x8083_02FCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_02CCu32), platform::rel(0x8072_38F0u32), platform::rel(0x8083_02C0u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_AA24usize));
    let global_11 = read_u32(platform::rel(0x8080_AA28usize));
    let global_12 = read_u32(platform::rel(0x8080_AA2Cusize));
    let global_13 = read_u32(platform::rel(0x8080_AA30usize));
    let global_14 = read_u32(platform::rel(0x8080_AA34usize));
    let global_15 = read_u32(platform::rel(0x8080_AA38usize));
    let global_16 = read_u32(platform::rel(0x8080_AA3Cusize));
    let global_17 = read_u32(platform::rel(0x8080_AA40usize));
    let global_18 = read_u32(platform::rel(0x8080_AA44usize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8072_2940usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8080_AA3Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8083_030Cu32), platform::rel(0x8080_AABCu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0318usize), local_68);
    write_u32(platform::rel(0x8083_031Cusize), local_6c);
    write_u32(platform::rel(0x8083_0320usize), local_70);
    write_u32(platform::rel(0x8083_0324usize), local_5c);
    write_u32(platform::rel(0x8083_0328usize), local_60);
    write_u32(platform::rel(0x8083_032Cusize), local_64);
    write_u32(platform::rel(0x8083_0330usize), local_50);
    write_u32(platform::rel(0x8083_0334usize), local_54);
    write_u32(platform::rel(0x8083_0338usize), local_58);
    write_u32(platform::rel(0x8083_030Cusize), platform::rel(0x8080_AB3Cu32));
    write_u32(platform::rel(0x8083_033Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_030Cu32), platform::rel(0x8072_38F0u32), platform::rel(0x8083_0300u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_AA48usize));
    let global_20 = read_u32(platform::rel(0x8080_AA4Cusize));
    let global_21 = read_u32(platform::rel(0x8080_AA50usize));
    let global_22 = read_u32(platform::rel(0x8080_AA54usize));
    let global_23 = read_u32(platform::rel(0x8080_AA58usize));
    let global_24 = read_u32(platform::rel(0x8080_AA5Cusize));
    let global_25 = read_u32(platform::rel(0x8080_AA60usize));
    let global_26 = read_u32(platform::rel(0x8080_AA64usize));
    let global_27 = read_u32(platform::rel(0x8080_AA68usize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x8072_2950usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x8080_AA60u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8083_034Cu32), platform::rel(0x8080_AAE8u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0358usize), local_44);
    write_u32(platform::rel(0x8083_035Cusize), local_48);
    write_u32(platform::rel(0x8083_0360usize), local_4c);
    write_u32(platform::rel(0x8083_0364usize), local_38);
    write_u32(platform::rel(0x8083_0368usize), local_3c);
    write_u32(platform::rel(0x8083_036Cusize), local_40);
    write_u32(platform::rel(0x8083_0370usize), local_2c);
    write_u32(platform::rel(0x8083_0374usize), local_30);
    write_u32(platform::rel(0x8083_0378usize), local_34);
    write_u32(platform::rel(0x8083_034Cusize), platform::rel(0x8080_AB3Cu32));
    write_u32(platform::rel(0x8083_037Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_034Cu32), platform::rel(0x8072_38F0u32), platform::rel(0x8083_0340u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_AA6Cusize));
    let global_29 = read_u32(platform::rel(0x8080_AA70usize));
    let global_30 = read_u32(platform::rel(0x8080_AA74usize));
    let global_31 = read_u32(platform::rel(0x8080_AA78usize));
    let global_32 = read_u32(platform::rel(0x8080_AA7Cusize));
    let global_33 = read_u32(platform::rel(0x8080_AA80usize));
    let global_34 = read_u32(platform::rel(0x8080_AA84usize));
    let global_35 = read_u32(platform::rel(0x8080_AA88usize));
    let global_36 = read_u32(platform::rel(0x8080_AA8Cusize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x8072_2960usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8080_AA84u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8083_038Cu32), platform::rel(0x8080_AB10u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0398usize), local_20);
    write_u32(platform::rel(0x8083_039Cusize), local_24);
    write_u32(platform::rel(0x8083_03A0usize), local_28);
    write_u32(platform::rel(0x8083_03A4usize), local_14);
    write_u32(platform::rel(0x8083_03A8usize), local_18);
    write_u32(platform::rel(0x8083_03ACusize), local_1c);
    write_u32(platform::rel(0x8083_03B0usize), local_8);
    write_u32(platform::rel(0x8083_03B4usize), local_c);
    write_u32(platform::rel(0x8083_03B8usize), local_10);
    write_u32(platform::rel(0x8083_038Cusize), platform::rel(0x8080_AB3Cu32));
    write_u32(platform::rel(0x8083_03BCusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8083_038Cu32), platform::rel(0x8072_38F0u32), platform::rel(0x8083_0380u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80723890` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80723890(arg3: u32, arg4: u32) {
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
/// - Address: `0x80723950` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80723a30_80723950(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8072_3A30usize), field_30);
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
/// - Address: `0x80723BA0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80723ba0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723CC0` (`d_basesNP`), 308 bytes.
pub unsafe fn step_through_80077810_80723cc0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x468, field_ac);
    write_u32(stack + 4, fctiwz(field_ac));
    write_u32(stack + 0xC, fctiwz(-field_b0));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    write_f32(this + 0x46C, field_b0);
    write_f32(this + 0x470, field_b4);
    let global = read_u32(0x8042_9DD0);
    let global_2 = u32::from(read_u8(0x8042_9D28));
    let method_call = platform::guest_fn!(0x8007_7810, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(global, local_c & 0xFFFF, local_14 & 0xFFFF, global_2, 0.0, field_b4, field_b0, field_ac);
    let chosen: u32;
    if result != 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        call1(platform::rel(0x8072_3E00usize), this as u32);
        let global_3 = read_f32(platform::rel(0x807C_D1B0usize));
        let global_4 = read_f32(platform::rel(0x807C_D1B8usize));
        let global_5 = read_f32(platform::rel(0x807C_D1B4usize));
        let global_6 = read_f32(platform::rel(0x807C_D1BCusize));
        write_f32(this + 0x474, global_3);
        write_f32(this + 0x478, global_3);
        write_f32(this + 0xDC, global_5);
        write_f32(this + 0xE0, global_5);
        write_f32(this + 0xE4, global_5);
        write_f32(this + 0xD0, global_6);
        write_f32(this + 0xD4, (f64::from(global_4) * f64::from(global_3)) as f32);
        write_f32(this + 0xD8, global_6);
        let method_call = platform::guest_fn!(platform::rel(0x8072_41C0usize), fn(u32, f32, f32, f32) -> u32);
        method_call(this as u32, (f64::from(global_4) * f64::from(global_3)) as f32, global_5, global_3);
        let global_7 = read_f32(platform::rel(0x807C_D1BCusize));
        let global_8 = read_f32(platform::rel(0x807C_D1B0usize));
        let global_9 = read_f32(0x8042_BB08);
        let global_10 = read_f32(0x8042_BB0C);
        write_f32(this + 0x320, global_7);
        write_f32(this + 0x324, global_8);
        write_f32(this + 0x318, global_7);
        write_f32(this + 0x31C, global_7);
        write_f32(this + 0x328, global_9);
        write_f32(this + 0x32C, global_10);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8083_03D8u32), global_9, global_8, global_7);
        chosen = 1;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80723EF0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8007fda0_80723ef0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x4CC) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80723F50` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80723f50(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80723F80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80723f80() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80724A20` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_virtual_80724a20(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let field_ac = read_f32(object_4 + 0xAC);
    let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
    if field_38c != 3 {
        if field_38c != 0 {
            return field_38c;
        }
    }
    let object_394 = read_u32(object_4 + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (object_4 + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_0418u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_34 = read_u32(arg4 + 0x34);
        let chosen_2: u32;
        if field_34 & 0x200 != 0 {
            write_u8(object_4 + 0x348, ((((u32::from(field_ac <= field_ac)).leading_zeros()) >> 5) ^ 1) as u8);
            let object_394_2 = read_u32(object_4 + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x18) as usize;
            let result_3 = call2(method_3, (object_4 + 0x394) as u32, platform::rel(0x8083_0498u32));
            let field_a1 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1 | 2) as u8);
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Stores 5 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80724B20` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80724b20(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_D1BCusize));
    let global_2 = read_f32(platform::rel(0x807C_D1C8usize));
    let global_3 = read_f32(platform::rel(0x807C_D1CCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF8, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80724B50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80724b50() {
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80724F30` (`d_basesNP`), 72 bytes.
pub unsafe fn call_8008c380_80724f30(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_59c = read_u32(this + 0x59C);
    let global = read_f32(platform::rel(0x807C_D1E8usize));
    let global_2 = read_f32(platform::rel(0x807C_D1ECusize));
    let field_7f832e20 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_D1E0u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_D1BCusize));
    write_f32(this + 0x114, global);
    write_f32(this + 0xE8, field_7f832e20);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_3);
    write_u32(this + 0x59C, field_59c | 0x1000);
    let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x148) as u32, platform::rel(0x807C_D1E0u32), field_348 << 2, platform::rel(0x807C_D188u32), global_2, global, field_7f832e20);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80724F80` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_80724f80(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80725050` (`d_basesNP`), 68 bytes.
pub unsafe fn call_8008c380_80725050(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_59c = read_u32(this + 0x59C);
    let global = read_f32(platform::rel(0x807C_D1BCusize));
    let global_2 = read_f32(platform::rel(0x807C_D200usize));
    let field_7f832e08 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_D1F8u32))) as usize);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xE8, field_7f832e08);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u32(this + 0x59C, field_59c | 0x1000);
    let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x148) as u32, platform::rel(0x807C_D1F8u32), field_348 << 2, platform::rel(0x807C_D188u32), global_2, field_7f832e08);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x807250A0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_807250a0(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Stores 3 fields, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80725240` (`d_basesNP`), 44 bytes.
pub unsafe fn copy_into_102_80725240(this: usize) {
    let field_488 = read_u32(this + 0x488);
    let field_494 = read_u32(this + 0x494);
    write_u16(this + 0x102, 0);
    write_u32(this + 0x488, field_488 & 0xFF6F_FFFF);
    write_u32(this + 0x494, field_494 & 0xFF6F_FFFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80725780` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80725780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807259D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807259d0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80725A80` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_80724020_80725a80(arg3: u32) -> u32 {
    call1(platform::rel(0x8072_4020usize), arg3);
    let result_2 = call1(platform::rel(0x8072_4170usize), arg3);
    result_2
}

/// Calls `0x80724380`.
///
/// # Original (untabled)
/// - Address: `0x80725AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80724380_80725ac0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8072_4380usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80725AD0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80725ad0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_03D8u32));
    ((0u32.wrapping_sub((0u32.wrapping_sub(result_2) | result_2) >> 31)) | ((0u32.wrapping_sub(result_2) | result_2) >> 31)) >> 31
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80725B30` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_8007f810_80725b30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x4CC), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x430) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x430), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807261A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807261a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80726230` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80726230(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80726390` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80726390(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80726510` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_800d82a0_80726510(this: usize) -> u32 {
    let field_860 = read_u32(this + 0x860);
    if field_860 != 0 {
        write_u32(this + 0x860, field_860.wrapping_sub(1));
    }
    let field_86c = read_u32(this + 0x86C);
    if field_86c == 0 {
        call2(0x800D_82A0, (this + 0x5C4) as u32, (this + 0x704) as u32);
        let field_854 = read_u16(this + 0x854) as i16 as u32;
        let field_5d0 = read_u16(this + 0x5D0) as i16 as u32;
        let field_5d4 = read_f32(this + 0x5D4);
        write_u16(this + 0x854, field_854.wrapping_add(field_5d0) as u16);
        write_f32(this + 0x84C, field_5d4);
    }
    write_u32(this + 0x86C, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    write_u32(this + 0x87C, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807265C0` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80064540_807265c0(arg3: u32) -> u32 {
    let result = call1(0x8006_4540, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        call1(platform::rel(0x8072_6750usize), arg3);
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80726610` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80726610(this: usize) -> u32 {
    let object_54c = read_u32(this + 0x54C) as usize;
    let method = read_u32(object_54c + 0x14) as usize;
    call1(method, (this + 0x54C) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807269C0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_virtual_807269c0(this: usize) {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_0598u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_D270usize));
        if field_ec <= global {
            let global_2 = read_f32(platform::rel(0x807C_D288usize));
            write_f32(this + 0xEC, global_2);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80726A50` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_virtual_80726a50(this: usize) {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_0598u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_D270usize));
        if field_ec <= global {
            let field_860 = read_u32(this + 0x860);
            if field_860 == 0 {
                let global_2 = read_f32(platform::rel(0x807C_D288usize));
                write_f32(this + 0xEC, global_2);
                write_u32(this + 0x860, 0x46);
            }
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80726BB0` (`d_basesNP`), 224 bytes.
pub unsafe fn step_through_800542c0_80726bb0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            let chosen: u32;
            if field_38c == 3 {
                let field_8 = u32::from(read_u16(arg4 + 8));
                if field_8.wrapping_add(0xFFB8) & 0xFFFF > 2 {
                    if field_8 != 0x1F1 {
                        return this as u32;
                    }
                }
                let object_394 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394 + 0x28) as usize;
                let result = call3(method, (this + 0x394) as u32, field_8.wrapping_add(0x0001_0000), field_8);
                let vtable = read_u32(result as usize) as usize;
                let method_2 = read_u32(vtable + 0x14) as usize;
                let result_2 = call2(method_2, result, platform::rel(0x8083_05D8u32));
                let chosen_2: u32;
                if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60 + 0xD4) as usize;
                    let result_3 = call2(method_3, this as u32, platform::rel(0x8083_0658u32));
                    chosen_2 = result_3;
                } else {
                    chosen_2 = result_2;
                }
                chosen = chosen_2;
            } else {
                chosen = this as u32;
            }
            return chosen;
        }
    }
    if (arg4 as u32) != 0 {
        let field_274 = read_u32(arg4 + 0x274);
        if field_274 & 0x3C00_0000 != 0 {
            let result_4 = call3(0x8005_42C0, arg4 as u32, this as u32, 0x1E);
            return result_4;
        }
    }
    this as u32
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80726DC0` (`d_basesNP`), 36 bytes.
pub unsafe fn set_e8_80726dc0(this: usize, arg4: usize) {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return;
        }
    }
    let field_e8 = read_f32(this + 0xE8);
    write_f32(this + 0xE8, -field_e8);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80726F70` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80726f70(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_0598u32));
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Stores 7 fields, starting at `+0x114`.
///
/// # Original (untabled)
/// - Address: `0x807270A0` (`d_basesNP`), 212 bytes.
pub unsafe fn copy_into_114_807270a0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_D29Cusize));
    let global_2 = read_f32(0x8042_C1C0);
    let global_3 = read_f32(0x8042_C1B8);
    let field_f8 = read_f32(this + 0xF8);
    write_f32(this + 0x114, (f64::from(global) * f64::from(global_3)) as f32);
    if field_f8 < (f64::from(global) * f64::from(global_2)) as f32 {
        write_f32(this + 0xF8, (f64::from(global) * f64::from(global_2)) as f32);
    } else {
        let global_4 = read_f32(0x8042_C1BC);
        if field_f8 > (f64::from(global) * f64::from(global_4)) as f32 {
            write_f32(this + 0xF8, (f64::from(global) * f64::from(global_4)) as f32);
        }
    }
    let global_5 = read_f32(platform::rel(0x807C_D29Cusize));
    let global_6 = read_f32(0x8042_C1C0);
    let field_118 = read_f32(this + 0x118);
    if field_118 < (f64::from(global_5) * f64::from(global_6)) as f32 {
        write_f32(this + 0x118, (f64::from(global_5) * f64::from(global_6)) as f32);
    } else {
        let global_7 = read_f32(0x8042_C1BC);
        if field_118 > (f64::from(global_5) * f64::from(global_7)) as f32 {
            write_f32(this + 0x118, (f64::from(global_5) * f64::from(global_7)) as f32);
        }
    }
    let global_8 = read_f32(platform::rel(0x807C_D29Cusize));
    let global_9 = read_f32(0x8042_C1C0);
    let field_ec = read_f32(this + 0xEC);
    if field_ec < (f64::from(global_8) * f64::from(global_9)) as f32 {
        write_f32(this + 0xEC, (f64::from(global_8) * f64::from(global_9)) as f32);
        return global_8;
    }
    let global_10 = read_f32(0x8042_C1BC);
    if !(field_ec > (f64::from(global_8) * f64::from(global_10)) as f32) {
        return global_8;
    }
    write_f32(this + 0xEC, (f64::from(global_8) * f64::from(global_10)) as f32);
    global_8
}

/// Stores 6 fields, starting at `+0x868`.
///
/// # Original (untabled)
/// - Address: `0x80727480` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_868_80727480(this: usize) -> f32 {
    write_u32(this + 0x868, 1);
    let global = read_f32(platform::rel(0x807C_D270usize));
    let global_2 = read_f32(platform::rel(0x807C_D2A8usize));
    let global_3 = read_f32(platform::rel(0x807C_D2ACusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF8, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807274C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807274c0() {
}

/// Calls `0x80065CB0`.
///
/// # Original (untabled)
/// - Address: `0x807279F0` (`d_basesNP`), 64 bytes.
pub unsafe fn call_80065cb0_807279f0(this: usize) -> u32 {
    let field_804 = read_u32(this + 0x804);
    let field_824 = read_u32(this + 0x824);
    let field_834 = read_u32(this + 0x834);
    write_u32(this + 0x824, field_824 & 0xFF6F_FFFF);
    write_u32(this + 0x834, field_834 & 0xFF6F_FFFF);
    write_u8(this + 0x284, 0xFF);
    write_u32(this + 0x804, field_804 & 0xFFFF_EFFF);
    write_u8(this + 0x175, 0);
    let result = call6(0x8006_5CB0, this as u32, field_804 & 0xFFFF_EFFF, 0xFFFF_FFFF, field_834 & 0xFF6F_FFFF, field_824 & 0xFF6F_FFFF, 0xFF6F_FFFF);
    result
}

/// Calls `0x807279F0`.
///
/// # Original (untabled)
/// - Address: `0x80727C70` (`d_basesNP`), 20 bytes.
pub unsafe fn forward_to_807279f0_80727c70(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8072_79F0usize), arg3);
    result
}

/// Calls `0x80727A30`.
///
/// # Original (untabled)
/// - Address: `0x80727C80` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80727a30_80727c80(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8072_7A30usize), arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80727C90` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_8007f810_80727c90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8007_F810, (this + 0x734) as u32, 0xFFFF_FFFF);
        if ((this + 0x5C4) as u32) != 0 {
            if ((this + 0x5D8) as u32) != 0 {
                write_u32(this + 0x5D8, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5D8) as u32, 0x8032_9958);
                if ((this + 0x5D8) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5D8) as u32, 0);
                }
            }
        }
        if ((this + 0x58C) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x58C) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x54C) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x52C) as u32, 0xFFFF_FFFF);
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728140` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80728140(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807281D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807281d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728380` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_807282d0_80728380(this: usize) -> u32 {
    call1(platform::rel(0x8072_82D0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_D2D0usize));
    let global_2 = read_f32(platform::rel(0x807C_D2D4usize));
    let global_3 = read_f32(platform::rel(0x807C_D2D8usize));
    let global_4 = read_f32(platform::rel(0x807C_D2DCusize));
    let global_5 = read_f32(platform::rel(0x807C_D2E0usize));
    let global_6 = read_f32(platform::rel(0x807C_D2E4usize));
    let global_7 = read_f32(platform::rel(0x807C_D2E8usize));
    let global_8 = read_f32(platform::rel(0x807C_D2ECusize));
    write_f32(this + 0xE4, global);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xB4, global_4);
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_6);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_8);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8083_0698u32), global_7, global_6, global_5, global_4, global_3, global_2, global);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728420` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80064f50_80728420(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
    }
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728480` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_801c0bd0_80728480(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    let global = read_f32(platform::rel(0x807C_D2E0usize));
    let global_2 = read_f32(platform::rel(0x807C_D2F0usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 8) as u32, global_2, global, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 8) as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80728530` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80728530() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80728540` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80728540() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80728620` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80728620() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807286D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807286d0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80728730` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_18_80728730(this: usize) -> u32 {
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let chosen: u32;
    if ((field_102.wrapping_sub(0x400) as i16 as u32) as i32) < 0 {
        chosen = 0;
    } else {
        chosen = field_102.wrapping_sub(0x400);
    }
    write_u16(this + 0x102, chosen as u16);
    if (chosen as i16 as u32) != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_0698u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728770` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80728770(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807287F0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_807287f0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_B460usize));
    let global_2 = read_u32(platform::rel(0x8080_B464usize));
    let global_3 = read_u32(platform::rel(0x8080_B468usize));
    let global_4 = read_u32(platform::rel(0x8080_B46Cusize));
    let global_5 = read_u32(platform::rel(0x8080_B470usize));
    let global_6 = read_u32(platform::rel(0x8080_B474usize));
    let global_7 = read_u32(platform::rel(0x8080_B478usize));
    let global_8 = read_u32(platform::rel(0x8080_B47Cusize));
    let global_9 = read_u32(platform::rel(0x8080_B480usize));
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
    method_call(platform::rel(0x8083_0698u32), platform::rel(0x8080_B4D0u32), platform::rel(0x8080_B478u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0698usize), platform::rel(0x8080_B528u32));
    write_u32(platform::rel(0x8083_06A4usize), local_68);
    write_u32(platform::rel(0x8083_06A8usize), local_6c);
    write_u32(platform::rel(0x8083_06ACusize), local_70);
    write_u32(platform::rel(0x8083_06B0usize), local_5c);
    write_u32(platform::rel(0x8083_06B4usize), local_60);
    write_u32(platform::rel(0x8083_06B8usize), local_64);
    write_u32(platform::rel(0x8083_06BCusize), local_50);
    write_u32(platform::rel(0x8083_06C0usize), local_54);
    write_u32(platform::rel(0x8083_06C4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0698u32), platform::rel(0x8072_8A70u32), platform::rel(0x8083_0688u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8080_B484usize));
    let global_11 = read_u32(platform::rel(0x8080_B488usize));
    let global_12 = read_u32(platform::rel(0x8080_B48Cusize));
    let global_13 = read_u32(platform::rel(0x8080_B490usize));
    let global_14 = read_u32(platform::rel(0x8080_B494usize));
    let global_15 = read_u32(platform::rel(0x8080_B498usize));
    let global_16 = read_u32(platform::rel(0x8080_B49Cusize));
    let global_17 = read_u32(platform::rel(0x8080_B4A0usize));
    let global_18 = read_u32(platform::rel(0x8080_B4A4usize));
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
    method_call(platform::rel(0x8083_06D8u32), platform::rel(0x8080_B4F0u32), platform::rel(0x8080_B49Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_06D8usize), platform::rel(0x8080_B528u32));
    write_u32(platform::rel(0x8083_06E4usize), local_44);
    write_u32(platform::rel(0x8083_06E8usize), local_48);
    write_u32(platform::rel(0x8083_06ECusize), local_4c);
    write_u32(platform::rel(0x8083_06F0usize), local_38);
    write_u32(platform::rel(0x8083_06F4usize), local_3c);
    write_u32(platform::rel(0x8083_06F8usize), local_40);
    write_u32(platform::rel(0x8083_06FCusize), local_2c);
    write_u32(platform::rel(0x8083_0700usize), local_30);
    write_u32(platform::rel(0x8083_0704usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_06D8u32), platform::rel(0x8072_8A70u32), platform::rel(0x8083_06C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_B4A8usize));
    let global_20 = read_u32(platform::rel(0x8080_B4ACusize));
    let global_21 = read_u32(platform::rel(0x8080_B4B0usize));
    let global_22 = read_u32(platform::rel(0x8080_B4B4usize));
    let global_23 = read_u32(platform::rel(0x8080_B4B8usize));
    let global_24 = read_u32(platform::rel(0x8080_B4BCusize));
    let global_25 = read_u32(platform::rel(0x8080_B4C0usize));
    let global_26 = read_u32(platform::rel(0x8080_B4C4usize));
    let global_27 = read_u32(platform::rel(0x8080_B4C8usize));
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
    method_call(platform::rel(0x8083_0718u32), platform::rel(0x8080_B50Cu32), platform::rel(0x8080_B4C0u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0718usize), platform::rel(0x8080_B528u32));
    write_u32(platform::rel(0x8083_0724usize), local_20);
    write_u32(platform::rel(0x8083_0728usize), local_24);
    write_u32(platform::rel(0x8083_072Cusize), local_28);
    write_u32(platform::rel(0x8083_0730usize), local_14);
    write_u32(platform::rel(0x8083_0734usize), local_18);
    write_u32(platform::rel(0x8083_0738usize), local_1c);
    write_u32(platform::rel(0x8083_073Cusize), global_19);
    write_u32(platform::rel(0x8083_0740usize), local_c);
    write_u32(platform::rel(0x8083_0744usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_0718u32), platform::rel(0x8072_8A70u32), platform::rel(0x8083_0708u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80728AD0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80728ad0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80728B60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80728b60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80729120` (`d_basesNP`), 324 bytes.
pub unsafe fn step_through_80728cc0_80729120(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D338usize));
    let global_2 = read_f32(platform::rel(0x807C_D344usize));
    let global_3 = read_f32(platform::rel(0x807C_D348usize));
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_2);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8072_8CC0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, global, global_2);
    let global_4 = read_f32(platform::rel(0x807C_D34Cusize));
    let global_5 = read_f32(platform::rel(0x807C_D338usize));
    let global_6 = u32::from(read_u8(0x8042_9D28));
    let global_7 = read_f32(platform::rel(0x807C_D350usize));
    write_u8(this + 0x4DE, global_6 as u8);
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x494) as u32, this as u32, 0, 1, 0, global_5, global_5, global_7, global_4, -global_4);
    write_u32(this + 0x4D0, 4);
    call1(0x800D_AE80, (this + 0x494) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x10, field_ac);
    let global_8 = read_f32(platform::rel(0x807C_D338usize));
    write_f32(stack + 0x14, field_b0);
    let method_call = platform::guest_fn!(0x800C_10F0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x4F4) as u32, (stack + 0x10) as u32, 1, 0, global_8, field_b0);
    let global_9 = read_f32(platform::rel(0x807C_D354usize));
    let global_10 = read_f32(platform::rel(0x807C_D338usize));
    write_f32(stack + 8, global_9);
    write_f32(stack + 0xC, global_10);
    let method_call = platform::guest_fn!(0x800C_1560, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x4F4) as u32, (stack + 8) as u32, 1, global_9);
    let global_11 = read_f32(platform::rel(0x807C_D358usize));
    let global_12 = read_f32(platform::rel(0x807C_D338usize));
    write_f32(stack, global_11);
    write_f32(stack + 4, global_12);
    let method_call = platform::guest_fn!(0x800C_1560, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x4F4) as u32, stack as u32, 2, global_11);
    write_u8(this + 0x5EC, 0);
    write_u8(this + 0x5EE, 0);
    write_u8(this + 0x5EF, 0xFF);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call3(method, (this + 0x394) as u32, platform::rel(0x8083_0758u32), 0);
    call1(platform::rel(0x8072_8E70usize), this as u32);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80729270` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_80064f50_80729270(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_5ec = u32::from(read_u8(this + 0x5EC));
        if field_5ec != 0 {
            let object_3f0 = read_u32(this + 0x3F0) as usize;
            let method = read_u32(object_3f0 + 0x1C) as usize;
            call1(method, (this + 0x3F0) as u32);
        }
        let result_3 = call1(platform::rel(0x8072_90D0usize), this as u32);
        write_u8(this + 0x5F2, result_3 as u8);
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x10) as usize;
        call1(method_2, (this + 0x394) as u32);
        call1(platform::rel(0x8072_8E70usize), this as u32);
        let field_5ed = u32::from(read_u8(this + 0x5ED));
        if field_5ed != 0 {
            call3(0x8016_8180, (this + 0x3F0) as u32, 1, (stack + 0x10) as u32);
            call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
            let global = read_f32(platform::rel(0x807C_D35Cusize));
            write_f32(stack + 8, global);
            call5(0x8016_C890, platform::rel(0x8080_B5B8u32), 0, stack as u32, 0, 0);
            write_u8(this + 0x5ED, 0);
        }
        let object_494 = read_u32(this + 0x494) as usize;
        let method_3 = read_u32(object_494 + 0xC) as usize;
        call1(method_3, (this + 0x494) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80729370` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80729370(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x800C1580`.
///
/// # Original (untabled)
/// - Address: `0x807293D0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800c1580_807293d0(arg3: u32) -> u32 {
    let result = call1(0x800C_1580, arg3.wrapping_add(0x4F4));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807293E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807293e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807295B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807295b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80729630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80729630() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80729640` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80729640() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80729810` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80729810() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807299D0` (`d_basesNP`), 276 bytes.
pub unsafe fn step_through_8015f9f0_807299d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4F4) != 0 {
            if arg3.wrapping_add(0x560) != 0 {
                if arg3.wrapping_add(0x560) != 0 {
                    if arg3.wrapping_add(0x5A0) != 0 {
                        if arg3.wrapping_add(0x5A0) != 0 {
                            if arg3.wrapping_add(0x5B8) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x5B8), 0);
                            }
                        }
                    }
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, arg3.wrapping_add(0x4F4), platform::rel(0x8060_1D10u32), 8, 7);
        }
        if arg3.wrapping_add(0x494) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x494), 0);
        }
        call2(0x8016_6A70, arg3.wrapping_add(0x468), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x430) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x430), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80729AF0` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80729af0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_B6C0usize));
    let global_2 = read_u32(platform::rel(0x8080_B6C4usize));
    let global_3 = read_u32(platform::rel(0x8080_B6C8usize));
    let global_4 = read_u32(platform::rel(0x8080_B6CCusize));
    let global_5 = read_u32(platform::rel(0x8080_B6D0usize));
    let global_6 = read_u32(platform::rel(0x8080_B6D4usize));
    let global_7 = read_u32(platform::rel(0x8080_B6D8usize));
    let global_8 = read_u32(platform::rel(0x8080_B6DCusize));
    let global_9 = read_u32(platform::rel(0x8080_B6E0usize));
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
    method_call(platform::rel(0x8083_0758u32), platform::rel(0x8080_B750u32), platform::rel(0x8080_B6D8u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_0758usize), platform::rel(0x8080_B7D8u32));
    write_u32(platform::rel(0x8083_0764usize), local_8c);
    write_u32(platform::rel(0x8083_0768usize), local_90);
    write_u32(platform::rel(0x8083_076Cusize), local_94);
    write_u32(platform::rel(0x8083_0770usize), local_80);
    write_u32(platform::rel(0x8083_0774usize), local_84);
    write_u32(platform::rel(0x8083_0778usize), local_88);
    write_u32(platform::rel(0x8083_077Cusize), local_74);
    write_u32(platform::rel(0x8083_0780usize), local_78);
    write_u32(platform::rel(0x8083_0784usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0758u32), platform::rel(0x8072_9E30u32), platform::rel(0x8083_0748u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_B6E4usize));
    let global_11 = read_u32(platform::rel(0x8080_B6E8usize));
    let global_12 = read_u32(platform::rel(0x8080_B6ECusize));
    let global_13 = read_u32(platform::rel(0x8080_B6F0usize));
    let global_14 = read_u32(platform::rel(0x8080_B6F4usize));
    let global_15 = read_u32(platform::rel(0x8080_B6F8usize));
    let global_16 = read_u32(platform::rel(0x8080_B6FCusize));
    let global_17 = read_u32(platform::rel(0x8080_B700usize));
    let global_18 = read_u32(platform::rel(0x8080_B704usize));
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
    method_call(platform::rel(0x8083_0798u32), platform::rel(0x8080_B770u32), platform::rel(0x8080_B6FCu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0798usize), platform::rel(0x8080_B7D8u32));
    write_u32(platform::rel(0x8083_07A4usize), local_68);
    write_u32(platform::rel(0x8083_07A8usize), local_6c);
    write_u32(platform::rel(0x8083_07ACusize), local_70);
    write_u32(platform::rel(0x8083_07B0usize), local_5c);
    write_u32(platform::rel(0x8083_07B4usize), local_60);
    write_u32(platform::rel(0x8083_07B8usize), local_64);
    write_u32(platform::rel(0x8083_07BCusize), local_50);
    write_u32(platform::rel(0x8083_07C0usize), local_54);
    write_u32(platform::rel(0x8083_07C4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0798u32), platform::rel(0x8072_9E30u32), platform::rel(0x8083_0788u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_B708usize));
    let global_20 = read_u32(platform::rel(0x8080_B70Cusize));
    let global_21 = read_u32(platform::rel(0x8080_B710usize));
    let global_22 = read_u32(platform::rel(0x8080_B714usize));
    let global_23 = read_u32(platform::rel(0x8080_B718usize));
    let global_24 = read_u32(platform::rel(0x8080_B71Cusize));
    let global_25 = read_u32(platform::rel(0x8080_B720usize));
    let global_26 = read_u32(platform::rel(0x8080_B724usize));
    let global_27 = read_u32(platform::rel(0x8080_B728usize));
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
    method_call(platform::rel(0x8083_07D8u32), platform::rel(0x8080_B798u32), platform::rel(0x8080_B720u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_07D8usize), platform::rel(0x8080_B7D8u32));
    write_u32(platform::rel(0x8083_07E4usize), local_44);
    write_u32(platform::rel(0x8083_07E8usize), local_48);
    write_u32(platform::rel(0x8083_07ECusize), local_4c);
    write_u32(platform::rel(0x8083_07F0usize), local_38);
    write_u32(platform::rel(0x8083_07F4usize), local_3c);
    write_u32(platform::rel(0x8083_07F8usize), local_40);
    write_u32(platform::rel(0x8083_07FCusize), local_2c);
    write_u32(platform::rel(0x8083_0800usize), local_30);
    write_u32(platform::rel(0x8083_0804usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_07D8u32), platform::rel(0x8072_9E30u32), platform::rel(0x8083_07C8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_B72Cusize));
    let global_29 = read_u32(platform::rel(0x8080_B730usize));
    let global_30 = read_u32(platform::rel(0x8080_B734usize));
    let global_31 = read_u32(platform::rel(0x8080_B738usize));
    let global_32 = read_u32(platform::rel(0x8080_B73Cusize));
    let global_33 = read_u32(platform::rel(0x8080_B740usize));
    let global_34 = read_u32(platform::rel(0x8080_B744usize));
    let global_35 = read_u32(platform::rel(0x8080_B748usize));
    let global_36 = read_u32(platform::rel(0x8080_B74Cusize));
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
    method_call(platform::rel(0x8083_0818u32), platform::rel(0x8080_B7B8u32), platform::rel(0x8080_B744u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0818usize), platform::rel(0x8080_B7D8u32));
    write_u32(platform::rel(0x8083_0824usize), local_20);
    write_u32(platform::rel(0x8083_0828usize), local_24);
    write_u32(platform::rel(0x8083_082Cusize), local_28);
    write_u32(platform::rel(0x8083_0830usize), local_14);
    write_u32(platform::rel(0x8083_0834usize), local_18);
    write_u32(platform::rel(0x8083_0838usize), local_1c);
    write_u32(platform::rel(0x8083_083Cusize), global_28);
    write_u32(platform::rel(0x8083_0840usize), local_c);
    write_u32(platform::rel(0x8083_0844usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8083_0818u32), platform::rel(0x8072_9E30u32), platform::rel(0x8083_0808u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80729E90` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80729e90(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80729F20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80729f20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A0D0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8072a020_8072a0d0(this: usize) -> u32 {
    call1(platform::rel(0x8072_A020usize), this as u32);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807C_D3B0usize));
    let global_2 = read_f32(platform::rel(0x807C_D3A0usize));
    let global_3 = read_f32(platform::rel(0x807C_D3A4usize));
    let global_4 = read_f32(platform::rel(0x807C_D3A8usize));
    let global_5 = read_f32(platform::rel(0x807C_D3ACusize));
    let global_6 = read_f32(platform::rel(0x807C_D3B4usize));
    let global_7 = read_f32(platform::rel(0x807C_D3B8usize));
    let global_8 = read_f32(platform::rel(0x807C_D3BCusize));
    let global_9 = read_f32(platform::rel(0x807C_D3C0usize));
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0xB4, global_5);
    write_f32(this + 0x430, field_ac);
    write_f32(this + 0x434, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(this + 0x320, global_6);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_9);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8083_0858u32), global_8, global_7, global_6, fadds(f64::from(global), f64::from(field_ac)), global_5, global_4, global_3, global_2);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A1E0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_801c0bd0_8072a1e0(this: usize) -> u32 {
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A250` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a250() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A260` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a260() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A2F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a2f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a300() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A3C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a3c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072A3D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072a3d0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A460` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_8072a460(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A4E0` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_8072a4e0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_B928usize));
    let global_2 = read_u32(platform::rel(0x8080_B92Cusize));
    let global_3 = read_u32(platform::rel(0x8080_B930usize));
    let global_4 = read_u32(platform::rel(0x8080_B934usize));
    let global_5 = read_u32(platform::rel(0x8080_B938usize));
    let global_6 = read_u32(platform::rel(0x8080_B93Cusize));
    let global_7 = read_u32(platform::rel(0x8080_B940usize));
    let global_8 = read_u32(platform::rel(0x8080_B944usize));
    let global_9 = read_u32(platform::rel(0x8080_B948usize));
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
    method_call(platform::rel(0x8083_0858u32), platform::rel(0x8080_B994u32), platform::rel(0x8080_B940u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0858usize), platform::rel(0x8080_BA04u32));
    write_u32(platform::rel(0x8083_0864usize), local_68);
    write_u32(platform::rel(0x8083_0868usize), local_6c);
    write_u32(platform::rel(0x8083_086Cusize), local_70);
    write_u32(platform::rel(0x8083_0870usize), local_5c);
    write_u32(platform::rel(0x8083_0874usize), local_60);
    write_u32(platform::rel(0x8083_0878usize), local_64);
    write_u32(platform::rel(0x8083_087Cusize), local_50);
    write_u32(platform::rel(0x8083_0880usize), local_54);
    write_u32(platform::rel(0x8083_0884usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0858u32), platform::rel(0x8072_A760u32), platform::rel(0x8083_0848u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8080_B94Cusize));
    let global_11 = read_u32(platform::rel(0x8080_B950usize));
    let global_12 = read_u32(platform::rel(0x8080_B954usize));
    let global_13 = read_u32(platform::rel(0x8080_B958usize));
    let global_14 = read_u32(platform::rel(0x8080_B95Cusize));
    let global_15 = read_u32(platform::rel(0x8080_B960usize));
    let global_16 = read_u32(platform::rel(0x8080_B964usize));
    let global_17 = read_u32(platform::rel(0x8080_B968usize));
    let global_18 = read_u32(platform::rel(0x8080_B96Cusize));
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
    method_call(platform::rel(0x8083_0898u32), platform::rel(0x8080_B9C0u32), platform::rel(0x8080_B964u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0898usize), platform::rel(0x8080_BA04u32));
    write_u32(platform::rel(0x8083_08A4usize), local_44);
    write_u32(platform::rel(0x8083_08A8usize), local_48);
    write_u32(platform::rel(0x8083_08ACusize), local_4c);
    write_u32(platform::rel(0x8083_08B0usize), local_38);
    write_u32(platform::rel(0x8083_08B4usize), local_3c);
    write_u32(platform::rel(0x8083_08B8usize), local_40);
    write_u32(platform::rel(0x8083_08BCusize), local_2c);
    write_u32(platform::rel(0x8083_08C0usize), local_30);
    write_u32(platform::rel(0x8083_08C4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0898u32), platform::rel(0x8072_A760u32), platform::rel(0x8083_0888u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_B970usize));
    let global_20 = read_u32(platform::rel(0x8080_B974usize));
    let global_21 = read_u32(platform::rel(0x8080_B978usize));
    let global_22 = read_u32(platform::rel(0x8080_B97Cusize));
    let global_23 = read_u32(platform::rel(0x8080_B980usize));
    let global_24 = read_u32(platform::rel(0x8080_B984usize));
    let global_25 = read_u32(platform::rel(0x8080_B988usize));
    let global_26 = read_u32(platform::rel(0x8080_B98Cusize));
    let global_27 = read_u32(platform::rel(0x8080_B990usize));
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
    method_call(platform::rel(0x8083_08D8u32), platform::rel(0x8080_B9E0u32), platform::rel(0x8080_B988u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_08D8usize), platform::rel(0x8080_BA04u32));
    write_u32(platform::rel(0x8083_08E4usize), local_20);
    write_u32(platform::rel(0x8083_08E8usize), local_24);
    write_u32(platform::rel(0x8083_08ECusize), local_28);
    write_u32(platform::rel(0x8083_08F0usize), local_14);
    write_u32(platform::rel(0x8083_08F4usize), local_18);
    write_u32(platform::rel(0x8083_08F8usize), local_1c);
    write_u32(platform::rel(0x8083_08FCusize), global_19);
    write_u32(platform::rel(0x8083_0900usize), local_c);
    write_u32(platform::rel(0x8083_0904usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_08D8u32), platform::rel(0x8072_A760u32), platform::rel(0x8083_08C8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A7C0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8072a7c0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8072A850` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8072a850(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072A950` (`d_basesNP`), 436 bytes.
pub unsafe fn step_through_8008c3e0_8072a950(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D428usize));
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x580, field_4 & 0xF);
    let chosen: f32;
    if field_4 & 0xF == 1 {
        let global_2 = read_f32(platform::rel(0x807C_D42Cusize));
        chosen = global_2;
    } else {
        chosen = global;
    }
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_D3E0u32));
    let global_3 = read_f32(platform::rel(0x807C_D430usize));
    let global_4 = read_f32(platform::rel(0x807C_D42Cusize));
    let global_5 = read_f32(platform::rel(0x807C_D434usize));
    write_f32(stack + 4, global_3);
    write_f32(stack + 8, global_4);
    write_f32(stack + 0xC, global_5);
    write_f32(this + 0x164, chosen);
    write_f32(this + 0x168, global_3);
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_5);
    write_u8(this + 0x1E8, 0);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, global_5, global_4, global_3);
    call3(0x8008_C3E0, (this + 0x394) as u32, this as u32, platform::rel(0x807C_D3E0u32));
    let global_6 = read_f32(platform::rel(0x807C_D430usize));
    let global_7 = read_f32(platform::rel(0x807C_D42Cusize));
    let global_8 = read_f32(platform::rel(0x807C_D434usize));
    write_f32(stack, chosen);
    write_f32(stack + 4, global_6);
    write_f32(stack + 8, global_7);
    write_f32(stack + 0xC, global_8);
    write_f32(this + 0x3B0, chosen);
    write_f32(this + 0x3B4, global_6);
    write_f32(this + 0x3B8, global_7);
    write_f32(this + 0x3BC, global_8);
    write_u8(this + 0x434, 1);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, global_8, global_7, global_6);
    let field_580 = read_u32(this + 0x580);
    let global_9 = read_f32(platform::rel(0x807C_D438usize));
    let chosen_2: f32;
    if field_580 == 1 {
        let global_10 = read_f32(platform::rel(0x807C_D43Cusize));
        chosen_2 = global_10;
    } else {
        chosen_2 = global_9;
    }
    call3(0x8008_C3E0, (this + 0x438) as u32, this as u32, platform::rel(0x807C_D404u32));
    let global_11 = read_f32(platform::rel(0x807C_D430usize));
    let global_12 = read_f32(platform::rel(0x807C_D43Cusize));
    let global_13 = read_f32(platform::rel(0x807C_D440usize));
    write_f32(stack + 4, global_11);
    write_f32(stack + 8, global_12);
    write_f32(stack + 0xC, global_13);
    write_f32(this + 0x454, chosen_2);
    write_f32(this + 0x458, global_11);
    write_f32(this + 0x45C, global_12);
    write_f32(this + 0x460, global_13);
    write_u8(this + 0x4D8, 0);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x438) as u32, global_13, global_12, global_11);
    call3(0x8008_C3E0, (this + 0x4DC) as u32, this as u32, platform::rel(0x807C_D404u32));
    let global_14 = read_f32(platform::rel(0x807C_D430usize));
    let global_15 = read_f32(platform::rel(0x807C_D43Cusize));
    let global_16 = read_f32(platform::rel(0x807C_D440usize));
    write_f32(stack, chosen_2);
    write_f32(stack + 4, global_14);
    write_f32(stack + 8, global_15);
    write_f32(stack + 0xC, global_16);
    write_f32(this + 0x4F8, chosen_2);
    write_f32(this + 0x4FC, global_14);
    write_f32(this + 0x500, global_15);
    write_f32(this + 0x504, global_16);
    write_u8(this + 0x57C, 1);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x4DC) as u32, global_16, global_15, global_14);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8072ABA0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8072aba0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072ABB0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8008c380_8072abb0(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x394));
    call1(0x8008_C380, arg3.wrapping_add(0x438));
    call1(0x8008_C380, arg3.wrapping_add(0x4DC));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072AC30` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_80056bd0_8072ac30(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call1(0x8005_6BD0, object_4 as u32);
        let chosen_2: u32;
        if result != 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_2 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_2 as usize));
            write_u32(((field_4.wrapping_add((field_0 as i8 as u32) << 3)).wrapping_add(0x584)) as usize, 1);
            chosen_2 = field_4.wrapping_add((field_0 as i8 as u32) << 3);
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072ACB0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_80056bd0_8072acb0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_4 = read_u32(this + 4);
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call1(0x8005_6BD0, object_4 as u32);
        let chosen_2: u32;
        if result != 0 {
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_2 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_2 as usize));
            write_u32(((field_4.wrapping_add((field_0 as i8 as u32) << 3)).wrapping_add(0x588)) as usize, 1);
            chosen_2 = field_4.wrapping_add((field_0 as i8 as u32) << 3);
        } else {
            let object_60_2 = read_u32(object_4 + 0x60) as usize;
            let method_2 = read_u32(object_60_2 + 0x6C) as usize;
            let result_3 = call1(method_2, object_4 as u32);
            let field_0_2 = u32::from(read_u8(result_3 as usize));
            write_u32(((field_4.wrapping_add((field_0_2 as i8 as u32) << 3)).wrapping_add(0x584)) as usize, 1);
            chosen_2 = field_4.wrapping_add((field_0_2 as i8 as u32) << 3);
        }
        chosen = chosen_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072ADD0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8008c260_8072add0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x4DC), 0xFFFF_FFFF);
        call2(0x8008_C260, arg3.wrapping_add(0x438), 0xFFFF_FFFF);
        call2(0x8008_C260, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072AEA0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072aea0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072AF00` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072af00() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_BC18u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072AF50` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072af50(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072AFB0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072afb0() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_BD08u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B000` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b000(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B060` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b060() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_BDF8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B0B0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b0b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B110` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b110() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_BEE8u32));
    }
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x8072B160` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_8072b160(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8072B190` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8072b190() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8072B1A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8072b1a0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072B1B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072b1b0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8072B1C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8072b1c0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B1D0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_8072b1d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8072B230` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b230() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_BFD8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B280` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b280(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B2E0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b2e0() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_C0C8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B330` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b330(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B390` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b390() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_C1B8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B3E0` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b3e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B440` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8072b440() -> u32 {
    let result = call1(0x8016_28C0, 0x3D0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_C2A8u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072B490` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_8072b490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072B4F0` (`d_basesNP`), 316 bytes.
pub unsafe fn create_8072b4f0() -> u32 {
    let result = call1(0x8016_28C0, 0x15C8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_C430u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8080_C430u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8016_9CD0, result.wrapping_add(0x430));
        write_u32(result.wrapping_add(0x470) as usize, 0);
        write_u32(result.wrapping_add(0x474) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x478) as usize, 0);
        write_u32(result.wrapping_add(0x47C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x480));
        write_u32(result.wrapping_add(0x474) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x49C) as usize, 0);
        call5(0x802D_C9A0, result.wrapping_add(0x4D4), 0x8008_C200, 0x8008_C260, 0xA4, 0x14);
        call1(0x8007_F7A0, result.wrapping_add(0x11A4));
        call1(0x8007_F7A0, result.wrapping_add(0x1288));
        write_u32(result.wrapping_add(0x136C) as usize, platform::rel(0x8080_C510u32));
        write_u32(result.wrapping_add(0x1370) as usize, result);
        call1(0x802D_7AA0, result.wrapping_add(0x1374));
        write_u32(result.wrapping_add(0x1374) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x1488) as usize, 0);
        write_u32(result.wrapping_add(0x148C) as usize, 0);
        write_u8(result.wrapping_add(0x1490) as usize, 0);
        write_u8(result.wrapping_add(0x1491) as usize, 0);
        write_u32(result.wrapping_add(0x1494) as usize, 0);
        write_u32(result.wrapping_add(0x1498) as usize, 0);
        call1(0x802D_7AA0, result.wrapping_add(0x149C));
        write_u32(result.wrapping_add(0x149C) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x15B0) as usize, 0);
        write_u32(result.wrapping_add(0x15B4) as usize, 0);
        write_u8(result.wrapping_add(0x15B8) as usize, 0);
        write_u8(result.wrapping_add(0x15B9) as usize, 0);
        write_u32(result.wrapping_add(0x15BC) as usize, 0);
        write_u32(result.wrapping_add(0x15C0) as usize, 0);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8072B630` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8072b630(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072BBB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072bbb0() {
}

/// Calls the virtual method in slot `+0x3F4`.
///
/// # Original (untabled)
/// - Address: `0x8072BEF0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_slot_3f4_8072bef0(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c.wrapping_add(0xFF) & 0xFF > 1 {
        return field_38c;
    }
    let field_4 = read_u32(this + 4);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, object_4 as u32, field_4, 0);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8072BF30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8072bf30() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8072BF40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8072bf40() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x8072BF50` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_8072bf50() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072C310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072c310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072C320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072c320() {
}

/// Writes fixed values, starting at `+0x4A4`.
///
/// # Original (untabled)
/// - Address: `0x8072C3D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_4a4_8072c3d0(this: usize) {
    write_u32(this + 0x4A4, 0x5A);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072C3E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072c3e0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8072C3F0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_8072c3f0(this: usize) -> u32 {
    let field_4a4 = read_u32(this + 0x4A4);
    write_u32(this + 0x4A4, field_4a4.wrapping_sub(1));
    if (field_4a4.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8083_0918u32));
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072C540` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_8016d4b0_8072c540(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x149C) as u32) != 0 {
            write_u32(this + 0x149C, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x149C) as u32, 0x8032_9958);
            if ((this + 0x149C) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x149C) as u32, 0);
            }
        }
        if ((this + 0x1374) as u32) != 0 {
            write_u32(this + 0x1374, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x1374) as u32, 0x8032_9958);
            if ((this + 0x1374) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x1374) as u32, 0);
            }
        }
        call2(0x8007_F810, (this + 0x1288) as u32, 0xFFFF_FFFF);
        call2(0x8007_F810, (this + 0x11A4) as u32, 0xFFFF_FFFF);
        call4(0x802D_CA98, (this + 0x4D4) as u32, 0x8008_C260, 0xA4, 0x14);
        call2(0x8016_76A0, (this + 0x474) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x430) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072C670` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8072c670() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_C540usize));
    let global_2 = read_u32(platform::rel(0x8080_C544usize));
    let global_3 = read_u32(platform::rel(0x8080_C548usize));
    let global_4 = read_u32(platform::rel(0x8080_C54Cusize));
    let global_5 = read_u32(platform::rel(0x8080_C550usize));
    let global_6 = read_u32(platform::rel(0x8080_C554usize));
    let global_7 = read_u32(platform::rel(0x8080_C558usize));
    let global_8 = read_u32(platform::rel(0x8080_C55Cusize));
    let global_9 = read_u32(platform::rel(0x8080_C560usize));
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
    method_call(platform::rel(0x8083_0918u32), platform::rel(0x8080_C588u32), platform::rel(0x8080_C558u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0918usize), platform::rel(0x8080_C5C0u32));
    write_u32(platform::rel(0x8083_0924usize), local_44);
    write_u32(platform::rel(0x8083_0928usize), local_48);
    write_u32(platform::rel(0x8083_092Cusize), local_4c);
    write_u32(platform::rel(0x8083_0930usize), local_38);
    write_u32(platform::rel(0x8083_0934usize), local_3c);
    write_u32(platform::rel(0x8083_0938usize), local_40);
    write_u32(platform::rel(0x8083_093Cusize), local_2c);
    write_u32(platform::rel(0x8083_0940usize), local_30);
    write_u32(platform::rel(0x8083_0944usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0918u32), platform::rel(0x8072_C830u32), platform::rel(0x8083_0908u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_C564usize));
    let global_11 = read_u32(platform::rel(0x8080_C568usize));
    let global_12 = read_u32(platform::rel(0x8080_C56Cusize));
    let global_13 = read_u32(platform::rel(0x8080_C570usize));
    let global_14 = read_u32(platform::rel(0x8080_C574usize));
    let global_15 = read_u32(platform::rel(0x8080_C578usize));
    let global_16 = read_u32(platform::rel(0x8080_C57Cusize));
    let global_17 = read_u32(platform::rel(0x8080_C580usize));
    let global_18 = read_u32(platform::rel(0x8080_C584usize));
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
    method_call(platform::rel(0x8083_0958u32), platform::rel(0x8080_C5A4u32), platform::rel(0x8080_C57Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0958usize), platform::rel(0x8080_C5C0u32));
    write_u32(platform::rel(0x8083_0964usize), local_20);
    write_u32(platform::rel(0x8083_0968usize), local_24);
    write_u32(platform::rel(0x8083_096Cusize), local_28);
    write_u32(platform::rel(0x8083_0970usize), local_14);
    write_u32(platform::rel(0x8083_0974usize), local_18);
    write_u32(platform::rel(0x8083_0978usize), local_1c);
    write_u32(platform::rel(0x8083_097Cusize), global_10);
    write_u32(platform::rel(0x8083_0980usize), local_c);
    write_u32(platform::rel(0x8083_0984usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8083_0958u32), platform::rel(0x8072_C830u32), platform::rel(0x8083_0948u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072C890` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8072c890(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8072C920` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8072c920(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072CAA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072caa0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072CBE0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_8072cbe0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x500) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x500) as u32, (this + 0xDC) as u32);
    let object_500 = read_u32(this + 0x500) as usize;
    let method = read_u32(object_500 + 0x14) as usize;
    call1(method, (this + 0x500) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8072CCE0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8072cce0(this: usize) -> u32 {
    let object_540 = read_u32(this + 0x540) as usize;
    let method = read_u32(object_540 + 0x14) as usize;
    let result = call1(method, (this + 0x540) as u32);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072CCF0` (`d_basesNP`), 192 bytes.
pub unsafe fn step_through_801676a0_8072ccf0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_76A0, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x500), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x4E0), 0xFFFF_FFFF);
        if arg3 != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4D0), platform::rel(0x8066_8CA0u32), 0x10, 1);
            call4(0x802D_CA98, arg3.wrapping_add(0x3EC), 0x8007_F810, 0xE4, 1);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072CFB0` (`d_basesNP`), 304 bytes.
pub unsafe fn step_through_80068d70_8072cfb0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 8, 0x4330_0000);
    if field_38f != 0 {
        let global = read_u32(0x8042_9D48);
        let method_call = platform::guest_fn!(0x8006_8D70, fn(u32, u32) -> f32);
        let result = method_call(global, 0x4330_0000);
        write_f32(this + 0xB4, result);
    } else {
        let global_2 = read_u32(0x8042_9D48);
        let method_call = platform::guest_fn!(0x8006_8CE0, fn(u32, u32) -> f32);
        let result_2 = method_call(global_2, 0x4330_0000);
        write_f32(this + 0xB4, result_2);
    }
    let field_4 = read_u32(this + 4);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_D548usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_D548usize) + 4)));
    write_u32(stack + 4, (field_4 >> 20) & 3);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let method_call = platform::guest_fn!(0x800B_FC60, fn(u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x4E0) as u32, ((field_4 >> 12) & 0xF).wrapping_add(3), ((field_4 >> 8) & 0xF).wrapping_add(3), 0, 2, fsubs(local_8, global_3));
    write_u32(stack + 0xC, ((field_4 >> 12) & 0xF).wrapping_add(3));
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_D548usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_D548usize) + 4)));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack + 4, ((field_4 >> 8) & 0xF).wrapping_add(3));
    let global_5 = read_f32(platform::rel(0x807C_D538usize));
    let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, ((field_4 >> 12) & 0xF).wrapping_add(3));
    let global_6 = read_f32(platform::rel(0x807C_D53Cusize));
    write_u32(stack + 4, ((field_4 >> 8) & 0xF).wrapping_add(3));
    let local_10_2 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let local_8_3 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_7 = read_f32(platform::rel(0x807C_D540usize));
    write_f32(this + 0x4A30, (f64::from(global_5) * f64::from(fsubs(local_10, global_4))) as f32);
    write_f32(this + 0x4A34, (f64::from(global_6) * f64::from(fsubs(local_8_2, global_4))) as f32);
    let method_call = platform::guest_fn!(0x8006_20F0, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, ((field_4 >> 12) & 0xF).wrapping_add(3), (f64::from(global_7) * f64::from(fsubs(local_10_2, global_4))) as f32, (f64::from(global_7) * f64::from(fsubs(local_8_3, global_4))) as f32, (f64::from(global_6) * f64::from(fsubs(local_8_2, global_4))) as f32, (f64::from(global_5) * f64::from(fsubs(local_10, global_4))) as f32, global_4 as f32);
    call1(platform::rel(0x8072_CE80usize), this as u32);
    1
}

/// Calls `0x8072CE80`.
///
/// # Original (untabled)
/// - Address: `0x8072D0E0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8072ce80_8072d0e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8072_CE80usize), arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072D0F0` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_802dca98_8072d0f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4E0) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4FC), platform::rel(0x8071_7CF0u32), 0x2290, 2);
            call2(0x8006_9060, arg3.wrapping_add(0x4E0), 0xFFFF_FFFF);
        }
        if arg3 != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x4D0), platform::rel(0x8066_8CA0u32), 0x10, 1);
            call4(0x802D_CA98, arg3.wrapping_add(0x3EC), 0x8007_F810, 0xE4, 1);
            if arg3 != 0 {
                call2(0x8006_71B0, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072D330` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_8072d330(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x500) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x500) as u32, (this + 0xDC) as u32);
    let object_500 = read_u32(this + 0x500) as usize;
    let method = read_u32(object_500 + 0x14) as usize;
    call1(method, (this + 0x500) as u32);
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8072D510` (`d_basesNP`), 152 bytes.
pub unsafe fn create_8072d510() -> u32 {
    let result = call1(0x8016_28C0, 0x460);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_CA18u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8080_CA18u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        write_u32(result.wrapping_add(0x430) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x434) as usize, 0);
        write_u32(result.wrapping_add(0x438) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x43C));
        write_u32(result.wrapping_add(0x430) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x458) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072D5B0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_8072d7a0_8072d5b0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_D56Cusize));
    let global_2 = read_f32(platform::rel(0x807C_D568usize));
    write_f32(this + 0xB4, global_2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(platform::rel(0x8072_D7A0usize), fn(u32, f32) -> u32);
    method_call(this as u32, global_2);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_0998u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072D620` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8072d6c0_8072d620(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8072_D6C0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8072D680` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8072d680(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8072D6B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8072d6b0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072D8C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072d8c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072D8D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072d8d0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8072D8E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_8072d8e0(this: usize) -> u32 {
    let object_430 = read_u32(this + 0x430) as usize;
    let method = read_u32(object_430 + 0x14) as usize;
    let result = call1(method, (this + 0x430) as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072DAE0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8072dae0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8072DB70` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8072db70(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8072DCC0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8072dcc0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8072DF60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8072df60(this: usize) -> u32 {
    let object_3f8 = read_u32(this + 0x3F8) as usize;
    let method = read_u32(object_3f8 + 0x14) as usize;
    call1(method, (this + 0x3F8) as u32);
    1
}

/// Writes fixed values, starting at `+0x930`.
///
/// # Original (untabled)
/// - Address: `0x8072EBA0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_930_8072eba0(this: usize) {
    write_u32(this + 0x930, 0x18);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072EBB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072ebb0() {
}

/// Stores 3 fields, starting at `+0x930`.
///
/// # Original (untabled)
/// - Address: `0x8072EC50` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_930_8072ec50(this: usize) {
    let field_934 = read_u16(this + 0x934) as i16 as u32;
    write_u32(this + 0x930, 0x3C);
    write_u16(this + 0x942, 0);
    write_u16(this + 0x936, field_934 as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072EC70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072ec70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072ED10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072ed10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072ED20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072ed20() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072EDA0` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_802dca98_8072eda0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x8E0), platform::rel(0x8060_1CD0u32), 0xC, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x438), 0x8007_F810, 0xE4, 5);
        call2(0x8016_9D20, arg3.wrapping_add(0x3F8), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D8), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072EE50` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_8072ee50() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_CD00usize));
    let global_2 = read_u32(platform::rel(0x8080_CD04usize));
    let global_3 = read_u32(platform::rel(0x8080_CD08usize));
    let global_4 = read_u32(platform::rel(0x8080_CD0Cusize));
    let global_5 = read_u32(platform::rel(0x8080_CD10usize));
    let global_6 = read_u32(platform::rel(0x8080_CD14usize));
    let global_7 = read_u32(platform::rel(0x8080_CD18usize));
    let global_8 = read_u32(platform::rel(0x8080_CD1Cusize));
    let global_9 = read_u32(platform::rel(0x8080_CD20usize));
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
    method_call(platform::rel(0x8083_09D8u32), platform::rel(0x8080_CD6Cu32), platform::rel(0x8080_CD18u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_09D8usize), platform::rel(0x8080_CDE0u32));
    write_u32(platform::rel(0x8083_09E4usize), local_68);
    write_u32(platform::rel(0x8083_09E8usize), local_6c);
    write_u32(platform::rel(0x8083_09ECusize), local_70);
    write_u32(platform::rel(0x8083_09F0usize), local_5c);
    write_u32(platform::rel(0x8083_09F4usize), local_60);
    write_u32(platform::rel(0x8083_09F8usize), local_64);
    write_u32(platform::rel(0x8083_09FCusize), local_50);
    write_u32(platform::rel(0x8083_0A00usize), local_54);
    write_u32(platform::rel(0x8083_0A04usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_09D8u32), platform::rel(0x8072_F0D0u32), platform::rel(0x8083_09C8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8080_CD24usize));
    let global_11 = read_u32(platform::rel(0x8080_CD28usize));
    let global_12 = read_u32(platform::rel(0x8080_CD2Cusize));
    let global_13 = read_u32(platform::rel(0x8080_CD30usize));
    let global_14 = read_u32(platform::rel(0x8080_CD34usize));
    let global_15 = read_u32(platform::rel(0x8080_CD38usize));
    let global_16 = read_u32(platform::rel(0x8080_CD3Cusize));
    let global_17 = read_u32(platform::rel(0x8080_CD40usize));
    let global_18 = read_u32(platform::rel(0x8080_CD44usize));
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
    method_call(platform::rel(0x8083_0A18u32), platform::rel(0x8080_CD90u32), platform::rel(0x8080_CD3Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0A18usize), platform::rel(0x8080_CDE0u32));
    write_u32(platform::rel(0x8083_0A24usize), local_44);
    write_u32(platform::rel(0x8083_0A28usize), local_48);
    write_u32(platform::rel(0x8083_0A2Cusize), local_4c);
    write_u32(platform::rel(0x8083_0A30usize), local_38);
    write_u32(platform::rel(0x8083_0A34usize), local_3c);
    write_u32(platform::rel(0x8083_0A38usize), local_40);
    write_u32(platform::rel(0x8083_0A3Cusize), local_2c);
    write_u32(platform::rel(0x8083_0A40usize), local_30);
    write_u32(platform::rel(0x8083_0A44usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0A18u32), platform::rel(0x8072_F0D0u32), platform::rel(0x8083_0A08u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8080_CD48usize));
    let global_20 = read_u32(platform::rel(0x8080_CD4Cusize));
    let global_21 = read_u32(platform::rel(0x8080_CD50usize));
    let global_22 = read_u32(platform::rel(0x8080_CD54usize));
    let global_23 = read_u32(platform::rel(0x8080_CD58usize));
    let global_24 = read_u32(platform::rel(0x8080_CD5Cusize));
    let global_25 = read_u32(platform::rel(0x8080_CD60usize));
    let global_26 = read_u32(platform::rel(0x8080_CD64usize));
    let global_27 = read_u32(platform::rel(0x8080_CD68usize));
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
    method_call(platform::rel(0x8083_0A58u32), platform::rel(0x8080_CDB4u32), platform::rel(0x8080_CD60u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0A58usize), platform::rel(0x8080_CDE0u32));
    write_u32(platform::rel(0x8083_0A64usize), local_20);
    write_u32(platform::rel(0x8083_0A68usize), local_24);
    write_u32(platform::rel(0x8083_0A6Cusize), local_28);
    write_u32(platform::rel(0x8083_0A70usize), local_14);
    write_u32(platform::rel(0x8083_0A74usize), local_18);
    write_u32(platform::rel(0x8083_0A78usize), local_1c);
    write_u32(platform::rel(0x8083_0A7Cusize), global_19);
    write_u32(platform::rel(0x8083_0A80usize), local_c);
    write_u32(platform::rel(0x8083_0A84usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_0A58u32), platform::rel(0x8072_F0D0u32), platform::rel(0x8083_0A48u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072F130` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8072f130(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8072F1C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8072f1c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072F2D0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_8072f370_8072f2d0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x400, ((field_4 >> 12) & 0xF).wrapping_add(1));
    call2(platform::rel(0x8072_F370usize), this as u32, (field_4 >> 12) & 0xF);
    let global = read_f32(platform::rel(0x807C_D640usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call1(platform::rel(0x8072_F9D0usize), this as u32);
    call1(platform::rel(0x8072_FA90usize), this as u32);
    let result_4 = call1(platform::rel(0x8073_0440usize), this as u32);
    let chosen: u32;
    if result_4 == 0 {
        call1(0x8016_2510, this as u32);
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8083_0AD8u32));
        chosen = 1;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8072F570` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80064540_8072f570(this: usize) -> u32 {
    let result = call1(0x8006_4540, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8083_0B18u32));
        chosen = (0u32.wrapping_sub(result_3) | result_3) >> 31;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8072F920` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8072f920() {
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x807304B0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8007f950_807304b0(arg3: u32) -> u32 {
    let result = call1(0x8007_F950, arg3.wrapping_add(0x404));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807304C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807304c0() {
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80730550` (`d_basesNP`), 20 bytes.
pub unsafe fn forward_to_8007f950_80730550(arg3: u32) -> u32 {
    let result = call1(0x8007_F950, arg3.wrapping_add(0x404));
    result
}

/// Calls `0x807300C0`.
///
/// # Original (untabled)
/// - Address: `0x80730560` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807300c0_80730560(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8073_00C0usize), arg3);
    result
}

/// Calls `0x8007F900`.
///
/// # Original (untabled)
/// - Address: `0x807305C0` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_8007f900_807305c0(arg3: u32) -> u32 {
    let result = call1(0x8007_F900, arg3.wrapping_add(0x404));
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80730670` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80730670(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x404), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807309D0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807309d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80730A60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80730a60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80730EA0` (`d_basesNP`), 536 bytes.
pub unsafe fn step_through_80064af0_80730ea0(this: usize) -> u32 {
    // The original's frame of 0xf0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 58]);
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
    call2(0x8016_A170, (this + 0x418) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x418) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x418) as u32, 0);
    let object_418 = read_u32(this + 0x418) as usize;
    let method = read_u32(object_418 + 0x14) as usize;
    call1(method, (this + 0x418) as u32);
    call3(0x8016_8180, (this + 0x418) as u32, 1, (stack + 0xB0) as u32);
    let local_e4 = read_f32(stack + 0xDC);
    let local_d4 = read_f32(stack + 0xCC);
    let local_c4 = read_f32(stack + 0xBC);
    write_f32(this + 0x978, local_c4);
    write_f32(this + 0x97C, local_d4);
    write_f32(this + 0x980, local_e4);
    let method_call = platform::guest_fn!(0x8016_8180, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x418) as u32, 4, (stack + 0xB0) as u32, local_d4, local_e4);
    let global = read_f32(platform::rel(0x807C_D730usize));
    let global_2 = read_f32(platform::rel(0x807C_D734usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x80) as u32, global, global_2, global);
    call3(0x801C_0540, (stack + 0xB0) as u32, (stack + 0x80) as u32, (stack + 0xB0) as u32);
    let local_e4_2 = read_f32(stack + 0xDC);
    let local_d4_2 = read_f32(stack + 0xCC);
    let local_c4_2 = read_f32(stack + 0xBC);
    write_f32(this + 0x984, local_c4_2);
    write_f32(this + 0x988, local_d4_2);
    write_f32(this + 0x98C, local_e4_2);
    let method_call = platform::guest_fn!(0x8016_8180, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x418) as u32, 2, (stack + 0xB0) as u32, local_d4_2, local_e4_2);
    let global_3 = read_f32(platform::rel(0x807C_D730usize));
    let global_4 = read_f32(platform::rel(0x807C_D738usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global_4, global_3, global_3);
    call3(0x801C_0540, (stack + 0xB0) as u32, (stack + 0x50) as u32, (stack + 0xB0) as u32);
    let local_e4_3 = read_f32(stack + 0xDC);
    let local_d4_3 = read_f32(stack + 0xCC);
    let local_c4_3 = read_f32(stack + 0xBC);
    write_f32(this + 0x990, local_c4_3);
    write_f32(this + 0x994, local_d4_3);
    write_f32(this + 0x998, local_e4_3);
    let method_call = platform::guest_fn!(0x8016_8180, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x418) as u32, 3, (stack + 0xB0) as u32, local_d4_3, local_e4_3);
    let global_5 = read_f32(platform::rel(0x807C_D730usize));
    let global_6 = read_f32(platform::rel(0x807C_D734usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_6, global_5, global_5);
    call3(0x801C_0540, (stack + 0xB0) as u32, (stack + 0x20) as u32, (stack + 0xB0) as u32);
    let local_e4_4 = read_f32(stack + 0xDC);
    let local_d4_4 = read_f32(stack + 0xCC);
    let local_c4_4 = read_f32(stack + 0xBC);
    write_f32(this + 0x99C, local_c4_4);
    write_f32(this + 0x9A0, local_d4_4);
    write_f32(this + 0x9A4, local_e4_4);
    let method_call = platform::guest_fn!(platform::rel(0x8073_10C0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, local_d4_4, local_e4_4);
    1
}

/// Writes fixed values, starting at `+0x9D0`.
///
/// # Original (untabled)
/// - Address: `0x80731FF0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_9d0_80731ff0(this: usize) {
    write_u32(this + 0x9D0, 0x18);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732000` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732000() {
}

/// Stores 3 fields, starting at `+0x9D0`.
///
/// # Original (untabled)
/// - Address: `0x807320C0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_9d0_807320c0(this: usize) {
    let field_9d4 = read_u16(this + 0x9D4) as i16 as u32;
    write_u32(this + 0x9D0, 0x3C);
    write_u16(this + 0x9E2, 0);
    write_u16(this + 0x9D6, field_9d4 as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807320E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807320e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732210() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732220() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80732320` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_802dca98_80732320(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x4D8), 0x8007_F810, 0xE4, 5);
        call2(0x8016_9D20, arg3.wrapping_add(0x498), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x458), 0xFFFF_FFFF);
        call2(0x8016_9D20, arg3.wrapping_add(0x418), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3F4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D8), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807326B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807326b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80732740` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80732740(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80732A50` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80064f50_80732a50(this: usize) -> u32 {
    let field_440 = read_u32(this + 0x440);
    if field_440 != 0 {
        write_u32(this + 0x440, field_440.wrapping_sub(1));
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call2(method, (this + 0x394) as u32, field_440);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80732AB0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80732ab0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80732AC0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80732ac0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732C60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732c60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732C70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732c70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732CE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732ce0() {
}

/// Stores to `+0x440`.
///
/// # Original (untabled)
/// - Address: `0x80732CF0` (`d_basesNP`), 12 bytes.
pub unsafe fn set_440_80732cf0(this: usize) {
    let field_43c = read_u32(this + 0x43C);
    write_u32(this + 0x440, field_43c);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732D80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732d80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732D90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732d90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80732E00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80732e00() {
}

/// Stores to `+0x440`.
///
/// # Original (untabled)
/// - Address: `0x80732E10` (`d_basesNP`), 12 bytes.
pub unsafe fn set_440_80732e10(this: usize) {
    let field_43c = read_u32(this + 0x43C);
    write_u32(this + 0x440, field_43c);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80732EA0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80732ea0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80732F00` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80732f00() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_D420usize));
    let global_2 = read_u32(platform::rel(0x8080_D424usize));
    let global_3 = read_u32(platform::rel(0x8080_D428usize));
    let global_4 = read_u32(platform::rel(0x8080_D42Cusize));
    let global_5 = read_u32(platform::rel(0x8080_D430usize));
    let global_6 = read_u32(platform::rel(0x8080_D434usize));
    let global_7 = read_u32(platform::rel(0x8080_D438usize));
    let global_8 = read_u32(platform::rel(0x8080_D43Cusize));
    let global_9 = read_u32(platform::rel(0x8080_D440usize));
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
    method_call(platform::rel(0x8083_0D20u32), platform::rel(0x8080_D4B0u32), platform::rel(0x8080_D438u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_0D20usize), platform::rel(0x8080_D580u32));
    write_u32(platform::rel(0x8083_0D2Cusize), local_8c);
    write_u32(platform::rel(0x8083_0D30usize), local_90);
    write_u32(platform::rel(0x8083_0D34usize), local_94);
    write_u32(platform::rel(0x8083_0D38usize), local_80);
    write_u32(platform::rel(0x8083_0D3Cusize), local_84);
    write_u32(platform::rel(0x8083_0D40usize), local_88);
    write_u32(platform::rel(0x8083_0D44usize), local_74);
    write_u32(platform::rel(0x8083_0D48usize), local_78);
    write_u32(platform::rel(0x8083_0D4Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0D20u32), platform::rel(0x8073_3240u32), platform::rel(0x8083_0D10u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_D444usize));
    let global_11 = read_u32(platform::rel(0x8080_D448usize));
    let global_12 = read_u32(platform::rel(0x8080_D44Cusize));
    let global_13 = read_u32(platform::rel(0x8080_D450usize));
    let global_14 = read_u32(platform::rel(0x8080_D454usize));
    let global_15 = read_u32(platform::rel(0x8080_D458usize));
    let global_16 = read_u32(platform::rel(0x8080_D45Cusize));
    let global_17 = read_u32(platform::rel(0x8080_D460usize));
    let global_18 = read_u32(platform::rel(0x8080_D464usize));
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
    method_call(platform::rel(0x8083_0D60u32), platform::rel(0x8080_D4E4u32), platform::rel(0x8080_D45Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0D60usize), platform::rel(0x8080_D580u32));
    write_u32(platform::rel(0x8083_0D6Cusize), local_68);
    write_u32(platform::rel(0x8083_0D70usize), local_6c);
    write_u32(platform::rel(0x8083_0D74usize), local_70);
    write_u32(platform::rel(0x8083_0D78usize), local_5c);
    write_u32(platform::rel(0x8083_0D7Cusize), local_60);
    write_u32(platform::rel(0x8083_0D80usize), local_64);
    write_u32(platform::rel(0x8083_0D84usize), local_50);
    write_u32(platform::rel(0x8083_0D88usize), local_54);
    write_u32(platform::rel(0x8083_0D8Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0D60u32), platform::rel(0x8073_3240u32), platform::rel(0x8083_0D50u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_D468usize));
    let global_20 = read_u32(platform::rel(0x8080_D46Cusize));
    let global_21 = read_u32(platform::rel(0x8080_D470usize));
    let global_22 = read_u32(platform::rel(0x8080_D474usize));
    let global_23 = read_u32(platform::rel(0x8080_D478usize));
    let global_24 = read_u32(platform::rel(0x8080_D47Cusize));
    let global_25 = read_u32(platform::rel(0x8080_D480usize));
    let global_26 = read_u32(platform::rel(0x8080_D484usize));
    let global_27 = read_u32(platform::rel(0x8080_D488usize));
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
    method_call(platform::rel(0x8083_0DA0u32), platform::rel(0x8080_D518u32), platform::rel(0x8080_D480u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0DA0usize), platform::rel(0x8080_D580u32));
    write_u32(platform::rel(0x8083_0DACusize), local_44);
    write_u32(platform::rel(0x8083_0DB0usize), local_48);
    write_u32(platform::rel(0x8083_0DB4usize), local_4c);
    write_u32(platform::rel(0x8083_0DB8usize), local_38);
    write_u32(platform::rel(0x8083_0DBCusize), local_3c);
    write_u32(platform::rel(0x8083_0DC0usize), local_40);
    write_u32(platform::rel(0x8083_0DC4usize), local_2c);
    write_u32(platform::rel(0x8083_0DC8usize), local_30);
    write_u32(platform::rel(0x8083_0DCCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0DA0u32), platform::rel(0x8073_3240u32), platform::rel(0x8083_0D90u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_D48Cusize));
    let global_29 = read_u32(platform::rel(0x8080_D490usize));
    let global_30 = read_u32(platform::rel(0x8080_D494usize));
    let global_31 = read_u32(platform::rel(0x8080_D498usize));
    let global_32 = read_u32(platform::rel(0x8080_D49Cusize));
    let global_33 = read_u32(platform::rel(0x8080_D4A0usize));
    let global_34 = read_u32(platform::rel(0x8080_D4A4usize));
    let global_35 = read_u32(platform::rel(0x8080_D4A8usize));
    let global_36 = read_u32(platform::rel(0x8080_D4ACusize));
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
    method_call(platform::rel(0x8083_0DE0u32), platform::rel(0x8080_D54Cu32), platform::rel(0x8080_D4A4u32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0DE0usize), platform::rel(0x8080_D580u32));
    write_u32(platform::rel(0x8083_0DECusize), local_20);
    write_u32(platform::rel(0x8083_0DF0usize), local_24);
    write_u32(platform::rel(0x8083_0DF4usize), local_28);
    write_u32(platform::rel(0x8083_0DF8usize), local_14);
    write_u32(platform::rel(0x8083_0DFCusize), local_18);
    write_u32(platform::rel(0x8083_0E00usize), local_1c);
    write_u32(platform::rel(0x8083_0E04usize), global_28);
    write_u32(platform::rel(0x8083_0E08usize), local_c);
    write_u32(platform::rel(0x8083_0E0Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8083_0DE0u32), platform::rel(0x8073_3240u32), platform::rel(0x8083_0DD0u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807332A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807332a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80733330` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80733330(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80733450` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80733450(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807336F0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_807337d0_807336f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8073_37D0usize), this as u32);
    call1(platform::rel(0x8073_3F70usize), this as u32);
    call1(0x8007_FDA0, (this + 0x438) as u32);
    call1(0x8007_FDA0, (this + 0x51C) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80733760` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80733760(this: usize) -> u32 {
    let object_3f8 = read_u32(this + 0x3F8) as usize;
    let method = read_u32(object_3f8 + 0x14) as usize;
    call1(method, (this + 0x3F8) as u32);
    1
}

/// Writes fixed values, starting at `+0x63C`.
///
/// # Original (untabled)
/// - Address: `0x80734120` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_63c_80734120(this: usize) {
    write_u32(this + 0x63C, 4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734130` (`d_basesNP`), 20 bytes.
pub unsafe fn do_nothing_80734130() {
}

/// Calls `0x80733E20`.
///
/// # Original (untabled)
/// - Address: `0x80734140` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80733e20_80734140(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8073_3E20usize), arg3);
    result
}

/// Writes fixed values, starting at `+0x63C`.
///
/// # Original (untabled)
/// - Address: `0x80734150` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_63c_80734150(this: usize) {
    write_u32(this + 0x63C, 0x18);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734160` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734160() {
}

/// Stores 2 fields, starting at `+0x63C`.
///
/// # Original (untabled)
/// - Address: `0x80734210` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_63c_80734210(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u32(this + 0x63C, 0x3C);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734230() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734320` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734320() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734330` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734330() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80734490` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80734490() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_D738usize));
    let global_2 = read_u32(platform::rel(0x8080_D73Cusize));
    let global_3 = read_u32(platform::rel(0x8080_D740usize));
    let global_4 = read_u32(platform::rel(0x8080_D744usize));
    let global_5 = read_u32(platform::rel(0x8080_D748usize));
    let global_6 = read_u32(platform::rel(0x8080_D74Cusize));
    let global_7 = read_u32(platform::rel(0x8080_D750usize));
    let global_8 = read_u32(platform::rel(0x8080_D754usize));
    let global_9 = read_u32(platform::rel(0x8080_D758usize));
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
    method_call(platform::rel(0x8083_0E20u32), platform::rel(0x8080_D7C8u32), platform::rel(0x8080_D750u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_0E20usize), platform::rel(0x8080_D864u32));
    write_u32(platform::rel(0x8083_0E2Cusize), local_8c);
    write_u32(platform::rel(0x8083_0E30usize), local_90);
    write_u32(platform::rel(0x8083_0E34usize), local_94);
    write_u32(platform::rel(0x8083_0E38usize), local_80);
    write_u32(platform::rel(0x8083_0E3Cusize), local_84);
    write_u32(platform::rel(0x8083_0E40usize), local_88);
    write_u32(platform::rel(0x8083_0E44usize), local_74);
    write_u32(platform::rel(0x8083_0E48usize), local_78);
    write_u32(platform::rel(0x8083_0E4Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0E20u32), platform::rel(0x8073_47D0u32), platform::rel(0x8083_0E10u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x8080_D75Cusize));
    let global_11 = read_u32(platform::rel(0x8080_D760usize));
    let global_12 = read_u32(platform::rel(0x8080_D764usize));
    let global_13 = read_u32(platform::rel(0x8080_D768usize));
    let global_14 = read_u32(platform::rel(0x8080_D76Cusize));
    let global_15 = read_u32(platform::rel(0x8080_D770usize));
    let global_16 = read_u32(platform::rel(0x8080_D774usize));
    let global_17 = read_u32(platform::rel(0x8080_D778usize));
    let global_18 = read_u32(platform::rel(0x8080_D77Cusize));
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
    method_call(platform::rel(0x8083_0E60u32), platform::rel(0x8080_D7E8u32), platform::rel(0x8080_D774u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_0E60usize), platform::rel(0x8080_D864u32));
    write_u32(platform::rel(0x8083_0E6Cusize), local_68);
    write_u32(platform::rel(0x8083_0E70usize), local_6c);
    write_u32(platform::rel(0x8083_0E74usize), local_70);
    write_u32(platform::rel(0x8083_0E78usize), local_5c);
    write_u32(platform::rel(0x8083_0E7Cusize), local_60);
    write_u32(platform::rel(0x8083_0E80usize), local_64);
    write_u32(platform::rel(0x8083_0E84usize), local_50);
    write_u32(platform::rel(0x8083_0E88usize), local_54);
    write_u32(platform::rel(0x8083_0E8Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0E60u32), platform::rel(0x8073_47D0u32), platform::rel(0x8083_0E50u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x8080_D780usize));
    let global_20 = read_u32(platform::rel(0x8080_D784usize));
    let global_21 = read_u32(platform::rel(0x8080_D788usize));
    let global_22 = read_u32(platform::rel(0x8080_D78Cusize));
    let global_23 = read_u32(platform::rel(0x8080_D790usize));
    let global_24 = read_u32(platform::rel(0x8080_D794usize));
    let global_25 = read_u32(platform::rel(0x8080_D798usize));
    let global_26 = read_u32(platform::rel(0x8080_D79Cusize));
    let global_27 = read_u32(platform::rel(0x8080_D7A0usize));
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
    method_call(platform::rel(0x8083_0EA0u32), platform::rel(0x8080_D810u32), platform::rel(0x8080_D798u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_0EA0usize), platform::rel(0x8080_D864u32));
    write_u32(platform::rel(0x8083_0EACusize), local_44);
    write_u32(platform::rel(0x8083_0EB0usize), local_48);
    write_u32(platform::rel(0x8083_0EB4usize), local_4c);
    write_u32(platform::rel(0x8083_0EB8usize), local_38);
    write_u32(platform::rel(0x8083_0EBCusize), local_3c);
    write_u32(platform::rel(0x8083_0EC0usize), local_40);
    write_u32(platform::rel(0x8083_0EC4usize), local_2c);
    write_u32(platform::rel(0x8083_0EC8usize), local_30);
    write_u32(platform::rel(0x8083_0ECCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0EA0u32), platform::rel(0x8073_47D0u32), platform::rel(0x8083_0E90u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x8080_D7A4usize));
    let global_29 = read_u32(platform::rel(0x8080_D7A8usize));
    let global_30 = read_u32(platform::rel(0x8080_D7ACusize));
    let global_31 = read_u32(platform::rel(0x8080_D7B0usize));
    let global_32 = read_u32(platform::rel(0x8080_D7B4usize));
    let global_33 = read_u32(platform::rel(0x8080_D7B8usize));
    let global_34 = read_u32(platform::rel(0x8080_D7BCusize));
    let global_35 = read_u32(platform::rel(0x8080_D7C0usize));
    let global_36 = read_u32(platform::rel(0x8080_D7C4usize));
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
    method_call(platform::rel(0x8083_0EE0u32), platform::rel(0x8080_D838u32), platform::rel(0x8080_D7BCu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_0EE0usize), platform::rel(0x8080_D864u32));
    write_u32(platform::rel(0x8083_0EECusize), local_20);
    write_u32(platform::rel(0x8083_0EF0usize), local_24);
    write_u32(platform::rel(0x8083_0EF4usize), local_28);
    write_u32(platform::rel(0x8083_0EF8usize), local_14);
    write_u32(platform::rel(0x8083_0EFCusize), local_18);
    write_u32(platform::rel(0x8083_0F00usize), local_1c);
    write_u32(platform::rel(0x8083_0F04usize), global_28);
    write_u32(platform::rel(0x8083_0F08usize), local_c);
    write_u32(platform::rel(0x8083_0F0Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8083_0EE0u32), platform::rel(0x8073_47D0u32), platform::rel(0x8083_0ED0u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80734830` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80734830(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807348C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807348c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807349C0` (`d_basesNP`), 320 bytes.
pub unsafe fn step_through_80734d70_807349c0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D8C4usize));
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(platform::rel(0x807C_D8B8usize));
    let field_7f832754 = read_f32(((field_4.rotate_left(2) & 0x3C).wrapping_add(platform::rel(0x807C_D8ACu32))) as usize);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let global_3 = read_f32(platform::rel(0x807C_D8BCusize));
    write_u32(stack + 4, (field_4 >> 8) & 0xF);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_D8D8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_D8D8usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_5 = read_f32(platform::rel(0x807C_D8C0usize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xB4, global);
    write_u8(this + 0x348, ((field_4 >> 4) & 0xF) as u8);
    write_u32(this + 0x514, field_4 & 0xF);
    write_f32(this + 0x520, field_7f832754);
    write_u32(stack + 0xC, fctiwz((f64::from((f64::from(global_2) * f64::from((f64::from(global_3) / f64::from((f64::from(global_2) * f64::from(field_7f832754)) as f32)) as f32)) as f32) * f64::from((f64::from(global_5) * f64::from(fadds(f64::from(global_3), f64::from(fsubs(local_8, global_4))))) as f32)) as f32));
    let local_14 = read_u32(stack + 0xC);
    write_u16(this + 0x51C, local_14 as u16);
    if field_38f == 1 {
        let global_6 = read_f32(platform::rel(0x807C_D8C8usize));
        write_f32(this + 0xB4, global_6);
    }
    let method_call = platform::guest_fn!(platform::rel(0x8073_4D70usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, 0x4330_0000, (field_4 >> 8) & 0xF, field_4 & 0xF, (field_4 >> 4) & 0xF, field_4, global_5, fadds(f64::from(global_3), f64::from(fsubs(local_8, global_4))), (f64::from(global_2) * f64::from((f64::from(global_3) / f64::from((f64::from(global_2) * f64::from(field_7f832754)) as f32)) as f32)) as f32, (f64::from(global_3) / f64::from((f64::from(global_2) * f64::from(field_7f832754)) as f32)) as f32, global_3, global_2, field_7f832754);
    let global_7 = read_f32(platform::rel(0x807C_D8CCusize));
    let field_520 = read_f32(this + 0x520);
    let global_8 = read_f32(platform::rel(0x807C_D8D0usize));
    let field_38f_2 = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x430) as u32, this as u32, platform::rel(0x8073_4D00u32), 0, 0, 1, field_38f_2, global_8, global_8, (f64::from(global_7) * f64::from(field_520)) as f32);
    call1(0x8007_F900, (this + 0x430) as u32);
    let global_9 = read_f32(platform::rel(0x807C_D8D0usize));
    write_f32(this + 0xD0, global_9);
    write_f32(this + 0xD4, global_9);
    write_f32(this + 0xD8, global_9);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_0F20u32));
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80734BE0` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_801c0bd0_80734be0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_D8BCusize));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x20, field_ac);
    write_f32(stack + 0x24, field_b0);
    write_f32(stack + 0x28, field_b4);
    write_u16(stack + 0xC, field_100 as u16);
    write_u16(stack + 0xE, field_102 as u16);
    write_u16(stack + 0x10, field_104 as u16);
    write_f32(stack + 0x14, global);
    write_f32(stack + 0x18, global);
    write_f32(stack + 0x1C, global);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, platform::rel(0x807D_0000u32), field_102, field_100, field_ac, field_b0, field_b4);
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
    call2(0x8016_A150, (this + 0x3F0) as u32, (stack + 0x14) as u32);
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80734CD0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80734cd0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x430));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734F80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734f80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734F90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734f90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80734FA0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80734fa0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80734FB0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80734fb0(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807351A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_807351a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80735230` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80735230(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80735310` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80735310(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80735340` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80735340() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80735350` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80735350() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80735360` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80735360() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80735370` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80735370() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80735380` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80735380(arg3: u32, arg4: u32) {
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
/// - Address: `0x807353E0` (`d_basesNP`), 160 bytes.
pub unsafe fn create_807353e0() -> u32 {
    let result = call1(0x8016_28C0, 0x658);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_9CA8);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_9CA8);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        call1(0x8007_F7A0, result.wrapping_add(0x558));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_DB50u32));
    }
    result
}

/// Calls `0x8007FA40`.
///
/// # Original (untabled)
/// - Address: `0x80735480` (`d_basesNP`), 60 bytes.
pub unsafe fn call_8007fa40_80735480(this: usize) -> u32 {
    let field_644 = read_f32(this + 0x644);
    let global = read_f32(platform::rel(0x807C_D8E8usize));
    let global_2 = read_f32(platform::rel(0x807C_D8ECusize));
    let global_3 = read_f32(platform::rel(0x807C_D8F0usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x558) as u32, this as u32, 0, 0, 0, 1, 0, 0, global, field_644, global_2, global_3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80735C80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80735c80() {
}

/// Stores 2 fields, starting at `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80735C90` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_b0_80735c90(this: usize) -> u32 {
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(0x8042_BAC0);
    let field_550 = read_f32(this + 0x550);
    let field_648 = read_f32(this + 0x648);
    write_f32(this + 0xB0, fadds(f64::from(field_b0), f64::from(global)));
    if fadds(f64::from(field_b0), f64::from(global)) > fadds(f64::from(field_550), f64::from(field_648)) {
        write_f32(this + 0xB0, fadds(f64::from(field_550), f64::from(field_648)));
        return 1;
    }
    0
}

/// Stores 2 fields, starting at `+0x648`.
///
/// # Original (untabled)
/// - Address: `0x80735CD0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_648_80735cd0(this: usize) -> f32 {
    let field_64c = read_f32(this + 0x64C);
    let global = read_f32(platform::rel(0x807C_D8ECusize));
    write_f32(this + 0x648, global);
    if !(global > field_64c) {
        return global;
    }
    write_f32(this + 0x648, field_64c);
    global
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x80735CF0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_100_80735cf0(this: usize) {
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0x8000);
}

/// Stores to `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80735D10` (`d_basesNP`), 20 bytes.
pub unsafe fn set_b0_80735d10(this: usize) -> f32 {
    let field_b0 = read_f32(this + 0xB0);
    let field_644 = read_f32(this + 0x644);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(field_644)));
    field_b0
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80735D30` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8007f810_80735d30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80735DE0` (`d_basesNP`), 160 bytes.
pub unsafe fn create_80735de0() -> u32 {
    let result = call1(0x8016_28C0, 0x658);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_9CA8);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_9CA8);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        call1(0x8007_F7A0, result.wrapping_add(0x558));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_DC58u32));
    }
    result
}

/// Calls `0x8007FA40`.
///
/// # Original (untabled)
/// - Address: `0x80735E80` (`d_basesNP`), 60 bytes.
pub unsafe fn call_8007fa40_80735e80(this: usize) -> u32 {
    let field_644 = read_f32(this + 0x644);
    let global = read_f32(platform::rel(0x807C_D998usize));
    let global_2 = read_f32(platform::rel(0x807C_D99Cusize));
    let global_3 = read_f32(platform::rel(0x807C_D9A0usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x558) as u32, this as u32, 0, 0, 0, 1, 0, 0, global, global_2, field_644, global_3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80736680` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80736680() {
}

/// Stores 2 fields, starting at `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80736690` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_ac_80736690(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(0x8042_BAC0);
    let field_54c = read_f32(this + 0x54C);
    let field_648 = read_f32(this + 0x648);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global)));
    if fadds(f64::from(field_ac), f64::from(global)) > fadds(f64::from(field_54c), f64::from(field_648)) {
        write_f32(this + 0xAC, fadds(f64::from(field_54c), f64::from(field_648)));
        return 1;
    }
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807366D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807366d0() {
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x807366E0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_100_807366e0(this: usize) {
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0x4000);
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80736700` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8007f810_80736700(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807367B0` (`d_basesNP`), 160 bytes.
pub unsafe fn create_807367b0() -> u32 {
    let result = call1(0x8016_28C0, 0x658);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_9CA8);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_9CA8);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        call1(0x8007_F7A0, result.wrapping_add(0x558));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_DD60u32));
    }
    result
}

/// Calls `0x8007FA40`.
///
/// # Original (untabled)
/// - Address: `0x80736850` (`d_basesNP`), 64 bytes.
pub unsafe fn call_8007fa40_80736850(this: usize) -> u32 {
    let field_644 = read_f32(this + 0x644);
    let global = read_f32(platform::rel(0x807C_DA48usize));
    let global_2 = read_f32(platform::rel(0x807C_DA4Cusize));
    let global_3 = read_f32(platform::rel(0x807C_DA50usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x558) as u32, this as u32, 0, 0, 0, 1, 0, 0, -field_644, global, global_2, global_3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80737050` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80737050() {
}

/// Stores 2 fields, starting at `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80737060` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_ac_80737060(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(0x8042_BAC0);
    let field_54c = read_f32(this + 0x54C);
    let field_648 = read_f32(this + 0x648);
    write_f32(this + 0xAC, fsubs(f64::from(field_ac), f64::from(global)));
    if fsubs(f64::from(field_ac), f64::from(global)) < fsubs(f64::from(field_54c), f64::from(field_648)) {
        write_f32(this + 0xAC, fsubs(f64::from(field_54c), f64::from(field_648)));
        return 1;
    }
    0
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x807370A0` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_100_807370a0(this: usize) {
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0xC000);
}

/// Stores to `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x807370C0` (`d_basesNP`), 20 bytes.
pub unsafe fn set_ac_807370c0(this: usize) -> f32 {
    let field_ac = read_f32(this + 0xAC);
    let field_644 = read_f32(this + 0x644);
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(field_644)));
    field_ac
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807370E0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8007f810_807370e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80737190` (`d_basesNP`), 160 bytes.
pub unsafe fn create_80737190() -> u32 {
    let result = call1(0x8016_28C0, 0x658);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_9CA8);
        call2(0x8006_9020, result.wrapping_add(0x394), 0x8030_9CA8);
        write_u32(result.wrapping_add(0x3B0) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3B4));
        call5(0x802D_C9A0, result.wrapping_add(0x3C0), 0x8016_A2F0, 0x8016_A340, 0xC, 0x20);
        call1(0x8016_A2F0, result.wrapping_add(0x540));
        call1(0x8007_F7A0, result.wrapping_add(0x558));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_DE68u32));
    }
    result
}

/// Calls `0x8007FA40`.
///
/// # Original (untabled)
/// - Address: `0x80737230` (`d_basesNP`), 64 bytes.
pub unsafe fn call_8007fa40_80737230(this: usize) -> u32 {
    let field_644 = read_f32(this + 0x644);
    let global = read_f32(platform::rel(0x807C_DAF8usize));
    let global_2 = read_f32(platform::rel(0x807C_DAFCusize));
    let global_3 = read_f32(platform::rel(0x807C_DB00usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x558) as u32, this as u32, 0, 0, 0, 1, 0, 0, global, global_2, global_3, -field_644);
    result
}

/// Stores 2 fields, starting at `+0x648`.
///
/// # Original (untabled)
/// - Address: `0x80737390` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_648_80737390(this: usize) -> f32 {
    let field_64c = read_f32(this + 0x64C);
    let global = read_f32(platform::rel(0x807C_DB00usize));
    write_f32(this + 0x648, global);
    if !(global > field_64c) {
        return global;
    }
    write_f32(this + 0x648, field_64c);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80737A50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80737a50() {
}

/// Stores 2 fields, starting at `+0xB0`.
///
/// # Original (untabled)
/// - Address: `0x80737A60` (`d_basesNP`), 60 bytes.
pub unsafe fn copy_into_b0_80737a60(this: usize) -> u32 {
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(0x8042_BAC0);
    let field_550 = read_f32(this + 0x550);
    let field_648 = read_f32(this + 0x648);
    write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global)));
    if fsubs(f64::from(field_b0), f64::from(global)) < fsubs(f64::from(field_550), f64::from(field_648)) {
        write_f32(this + 0xB0, fsubs(f64::from(field_550), f64::from(field_648)));
        return 1;
    }
    0
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x80737AA0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_100_80737aa0(this: usize) {
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80737AC0` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_8007f810_80737ac0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x540), 0xFFFF_FFFF);
            call4(0x802D_CA98, arg3.wrapping_add(0x3C0), 0x8016_A340, 0xC, 0x20);
            call2(0x8016_A340, arg3.wrapping_add(0x3B4), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x394), 0xFFFF_FFFF);
            call2(0x8006_42B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80737B70` (`d_basesNP`), 628 bytes.
pub unsafe fn create_80737b70() -> u32 {
    let result = call1(0x8016_28C0, 0xDE0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_DF88u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8080_DF88u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        write_u32(result.wrapping_add(0x430) as usize, 0);
        write_u32(result.wrapping_add(0x434) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x438) as usize, 0);
        write_u32(result.wrapping_add(0x43C) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x440));
        write_u32(result.wrapping_add(0x434) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x45C) as usize, 0);
        call1(0x8007_F7A0, result.wrapping_add(0x4AC));
        write_u32(result.wrapping_add(0x590) as usize, 0);
        write_u32(result.wrapping_add(0x598) as usize, platform::rel(0x807E_EDD8u32));
        let global = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0x59C) as usize, global);
        write_f32(result.wrapping_add(0x5A0) as usize, global);
        write_f32(result.wrapping_add(0x5A4) as usize, global);
        write_u32(result.wrapping_add(0x598) as usize, platform::rel(0x807E_EDC8u32));
        call2(0x802D_7AA0, result.wrapping_add(0x5A8), platform::rel(0x807E_EDC8u32));
        write_u32(result.wrapping_add(0x5A8) as usize, platform::rel(0x807E_2740u32));
        let global_2 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0x6C0) as usize, global_2);
        write_f32(result.wrapping_add(0x6C4) as usize, global_2);
        write_f32(result.wrapping_add(0x6C8) as usize, global_2);
        write_u32(result.wrapping_add(0x6BC) as usize, platform::rel(0x807E_EDB8u32));
        call2(0x802D_7AA0, result.wrapping_add(0x6CC), platform::rel(0x807E_EDB8u32));
        write_u32(result.wrapping_add(0x6CC) as usize, 0x8032_9958);
        let global_3 = read_f32(platform::rel(0x807C_DBA8usize));
        write_u32(result.wrapping_add(0x7E0) as usize, 0);
        write_u32(result.wrapping_add(0x7E4) as usize, 0);
        write_u8(result.wrapping_add(0x7E8) as usize, 0);
        write_u8(result.wrapping_add(0x7E9) as usize, 0);
        write_u32(result.wrapping_add(0x7EC) as usize, 0);
        write_u32(result.wrapping_add(0x7F0) as usize, 0);
        write_f32(result.wrapping_add(0x7F8) as usize, global_3);
        write_f32(result.wrapping_add(0x7FC) as usize, global_3);
        write_f32(result.wrapping_add(0x800) as usize, global_3);
        write_u32(result.wrapping_add(0x7F4) as usize, platform::rel(0x807E_EDA8u32));
        call2(0x802D_7AA0, result.wrapping_add(0x804), platform::rel(0x807E_EDA8u32));
        write_u32(result.wrapping_add(0x804) as usize, platform::rel(0x807E_2740u32));
        let global_4 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0x91C) as usize, global_4);
        write_f32(result.wrapping_add(0x920) as usize, global_4);
        write_f32(result.wrapping_add(0x924) as usize, global_4);
        write_u32(result.wrapping_add(0x918) as usize, platform::rel(0x807E_ED98u32));
        call2(0x802D_7AA0, result.wrapping_add(0x928), platform::rel(0x807E_ED98u32));
        write_u32(result.wrapping_add(0x928) as usize, platform::rel(0x807E_2740u32));
        let global_5 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0xA40) as usize, global_5);
        write_f32(result.wrapping_add(0xA44) as usize, global_5);
        write_f32(result.wrapping_add(0xA48) as usize, global_5);
        write_u32(result.wrapping_add(0xA3C) as usize, platform::rel(0x807E_ED88u32));
        call2(0x802D_7AA0, result.wrapping_add(0xA4C), platform::rel(0x807E_ED88u32));
        write_u32(result.wrapping_add(0xA4C) as usize, platform::rel(0x807E_2740u32));
        let global_6 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0xB64) as usize, global_6);
        write_f32(result.wrapping_add(0xB68) as usize, global_6);
        write_f32(result.wrapping_add(0xB6C) as usize, global_6);
        write_u32(result.wrapping_add(0xB60) as usize, platform::rel(0x807E_ED78u32));
        call2(0x802D_7AA0, result.wrapping_add(0xB70), platform::rel(0x807E_ED78u32));
        write_u32(result.wrapping_add(0xB70) as usize, platform::rel(0x807E_2740u32));
        let global_7 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0xC88) as usize, global_7);
        write_f32(result.wrapping_add(0xC8C) as usize, global_7);
        write_f32(result.wrapping_add(0xC90) as usize, global_7);
        write_u32(result.wrapping_add(0xC84) as usize, platform::rel(0x807E_ED68u32));
        call2(0x802D_7AA0, result.wrapping_add(0xC94), platform::rel(0x807E_ED68u32));
        write_u32(result.wrapping_add(0xC94) as usize, platform::rel(0x807E_2740u32));
        let global_8 = read_f32(platform::rel(0x807C_DBA8usize));
        write_f32(result.wrapping_add(0xDAC) as usize, global_8);
        write_f32(result.wrapping_add(0xDB0) as usize, global_8);
        write_f32(result.wrapping_add(0xDB4) as usize, global_8);
        write_u32(result.wrapping_add(0xDA8) as usize, platform::rel(0x807E_ED58u32));
        write_u32(result.wrapping_add(0xDD8) as usize, result);
        write_u32(result.wrapping_add(0xDB8) as usize, result.wrapping_add(0x598));
        write_u32(result.wrapping_add(0xDBC) as usize, result.wrapping_add(0x6BC));
        write_u32(result.wrapping_add(0xDC0) as usize, result.wrapping_add(0x7F4));
        write_u32(result.wrapping_add(0xDC4) as usize, result.wrapping_add(0x918));
        write_u32(result.wrapping_add(0xDC8) as usize, result.wrapping_add(0xA3C));
        write_u32(result.wrapping_add(0xDCC) as usize, result.wrapping_add(0xB60));
        write_u32(result.wrapping_add(0xDD0) as usize, result.wrapping_add(0xC84));
        write_u32(result.wrapping_add(0xDD4) as usize, result.wrapping_add(0xDA8));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80737DF0` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_80737f30_80737df0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8073_7F30usize), this as u32);
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 4, field_4 & 3);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_DBE8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_DBE8usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, (field_4 >> 4) & 3);
    let global_2 = read_f32(platform::rel(0x807C_DBDCusize));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_DBD8usize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let global_4 = read_f32(platform::rel(0x807C_DBE0usize));
    let global_5 = read_f32(platform::rel(0x807C_DBA8usize));
    let global_6 = read_f32(platform::rel(0x807C_DBE4usize));
    write_f32(this + 0x464, fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)));
    write_f32(this + 0x468, fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32)));
    let global_7 = read_f32(platform::rel(0x8083_0F50usize));
    write_f32(this + 0xDC, (f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32))) / f64::from(global_7)) as f32);
    let global_8 = read_f32(platform::rel(0x8083_0F54usize));
    write_f32(this + 0xE4, global_5);
    write_f32(this + 0xD0, global_6);
    write_f32(this + 0xD4, (f64::from(global_4) * f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32)))) as f32);
    write_f32(this + 0xD8, global_6);
    write_f32(this + 0xE0, (f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32))) / f64::from(global_8)) as f32);
    let method_call = platform::guest_fn!(platform::rel(0x8073_82F0usize), fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x8083_0F50u32), platform::rel(0x8083_0000u32), 0x4330_0000, (f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32))) / f64::from(global_8)) as f32, global_5, fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32)), fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32)), (f64::from(global_4) * f64::from(fadds(f64::from(global_3), f64::from((f64::from(global_2) * f64::from(fsubs(local_10, global))) as f32)))) as f32, global_2);
    call3(0x800B_80E0, (this + 0x590) as u32, 0, 0);
    let global_9 = read_f32(platform::rel(0x807C_DBE4usize));
    let global_10 = read_f32(platform::rel(0x807C_DBD8usize));
    let global_11 = read_f32(0x8042_BB08);
    let global_12 = read_f32(0x8042_BB0C);
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_10);
    write_f32(this + 0x318, global_9);
    write_f32(this + 0x31C, global_9);
    write_f32(this + 0x328, global_11);
    write_f32(this + 0x32C, global_12);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8083_0F68u32), global_11, global_10, global_9);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807380F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807380f0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80738C30` (`d_basesNP`), 264 bytes.
pub unsafe fn step_through_80738780_80738c30(this: usize, arg4: usize) -> u32 {
    let field_2d = u32::from(read_u8(arg4 + 0x2D));
    let object_4 = read_u32(this + 4) as usize;
    let object_4_2 = read_u32(arg4 + 4) as usize;
    let chosen: u32;
    if field_2d == 0x14 {
        let result = call1(platform::rel(0x8073_8780usize), object_4 as u32);
        let field_a1 = u32::from(read_u8(this + 0xA1));
        write_u8(this + 0xA1, (field_a1 | 2) as u8);
        chosen = result;
    } else {
        let chosen_2: u32;
        if field_2d == 9 {
            let result_2 = call2(0x8006_5FC0, object_4_2 as u32, 0);
            if result_2 != 0 {
                return result_2;
            }
            let result_3 = call1(platform::rel(0x8073_8780usize), object_4 as u32);
            let field_a1_2 = u32::from(read_u8(this + 0xA1));
            write_u8(this + 0xA1, (field_a1_2 | 2) as u8);
            chosen_2 = result_3;
        } else {
            let field_38c = u32::from(read_u8(object_4_2 + 0x38C));
            if field_38c != 3 {
                if field_38c != 0 {
                    return object_4_2 as u32;
                }
            }
            let object_394 = read_u32(object_4 + 0x394) as usize;
            let method = read_u32(object_394 + 0x28) as usize;
            let result_4 = call1(method, (object_4 + 0x394) as u32);
            let vtable = read_u32(result_4 as usize) as usize;
            let method_2 = read_u32(vtable + 0x14) as usize;
            let result_5 = call2(method_2, result_4, platform::rel(0x8083_0FA8u32));
            let chosen_3: u32;
            if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
                let field_34 = read_u32(arg4 + 0x34);
                let chosen_4: u32;
                if field_34 & 0x200 != 0 {
                    let result_6 = call1(platform::rel(0x8073_8780usize), object_4 as u32);
                    let field_a1_3 = u32::from(read_u8(this + 0xA1));
                    write_u8(this + 0xA1, (field_a1_3 | 2) as u8);
                    chosen_4 = result_6;
                } else {
                    chosen_4 = result_5;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = result_5;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Stores 6 fields, starting at `+0x460`.
///
/// # Original (untabled)
/// - Address: `0x80738EB0` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_460_80738eb0(this: usize) -> f32 {
    write_u32(this + 0x460, 1);
    let global = read_f32(platform::rel(0x807C_DBE4usize));
    let global_2 = read_f32(platform::rel(0x807C_DBF8usize));
    let global_3 = read_f32(platform::rel(0x807C_DBFCusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xF8, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80738EF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80738ef0() {
}

/// Stores 7 fields, starting at `+0x47C`.
///
/// # Original (untabled)
/// - Address: `0x80739460` (`d_basesNP`), 72 bytes.
pub unsafe fn copy_into_47c_80739460(this: usize) {
    let field_46c = read_u32(this + 0x46C);
    let field_47c = read_u32(this + 0x47C);
    let field_48c = read_u32(this + 0x48C);
    write_u32(this + 0x47C, field_47c & 0xFF63_FFFF);
    write_u32(this + 0x46C, field_46c & 0xFFF3_FFFF);
    write_u32(this + 0x48C, field_48c & 0xFF63_FFFF);
    write_u8(this + 0x284, 0xFF);
    write_u32(this + 0x4E4, 0);
    write_u8(this + 0x175, 0);
    write_u8(this + 0x38D, 0xFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80739640` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80739640() {
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x807396A0` (`d_basesNP`), 60 bytes.
pub unsafe fn call_8008c380_807396a0(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x807C_DC38usize));
    let global_2 = read_f32(platform::rel(0x807C_DC3Cusize));
    let field_7f8323d0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_DC30u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_DBE4usize));
    write_f32(this + 0x114, global);
    write_f32(this + 0xE8, field_7f8323d0);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x148) as u32, platform::rel(0x807C_DC30u32), platform::rel(0x807C_DBA8u32), global_2, global, field_7f8323d0);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x807396E0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_807396e0(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80739790` (`d_basesNP`), 56 bytes.
pub unsafe fn call_8008c380_80739790(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x807C_DBE4usize));
    let global_2 = read_f32(platform::rel(0x807C_DC48usize));
    let field_7f8323c0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_DC40u32))) as usize);
    write_f32(this + 0x114, global_2);
    write_f32(this + 0xE8, field_7f8323c0);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    let method_call = platform::guest_fn!(0x8008_C380, fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x148) as u32, platform::rel(0x807C_DC40u32), platform::rel(0x807C_DBA8u32), global_2, field_7f8323c0);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x807397D0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_807397d0(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80739940` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80739940() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80739A00` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80739a00(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_0F68u32));
    ((0u32.wrapping_sub((0u32.wrapping_sub(result_2) | result_2) >> 31)) | ((0u32.wrapping_sub(result_2) | result_2) >> 31)) >> 31
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80739A60` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_802d7b20_80739a60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x590) as u32) != 0 {
            if ((this + 0xC84) as u32) != 0 {
                if ((this + 0xC94) as u32) != 0 {
                    if ((this + 0xC94) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xC94) as u32, 0);
                    }
                }
            }
            if ((this + 0xB60) as u32) != 0 {
                if ((this + 0xB70) as u32) != 0 {
                    if ((this + 0xB70) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xB70) as u32, 0);
                    }
                }
            }
            if ((this + 0xA3C) as u32) != 0 {
                if ((this + 0xA4C) as u32) != 0 {
                    if ((this + 0xA4C) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xA4C) as u32, 0);
                    }
                }
            }
            if ((this + 0x918) as u32) != 0 {
                if ((this + 0x928) as u32) != 0 {
                    if ((this + 0x928) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x928) as u32, 0);
                    }
                }
            }
            if ((this + 0x7F4) as u32) != 0 {
                if ((this + 0x804) as u32) != 0 {
                    if ((this + 0x804) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x804) as u32, 0);
                    }
                }
            }
            if ((this + 0x6BC) as u32) != 0 {
                if ((this + 0x6CC) as u32) != 0 {
                    write_u32(this + 0x6CC, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x6CC) as u32, 0x8032_9958);
                    if ((this + 0x6CC) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x6CC) as u32, 0);
                    }
                }
            }
            if ((this + 0x598) as u32) != 0 {
                if ((this + 0x5A8) as u32) != 0 {
                    if ((this + 0x5A8) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x5A8) as u32, 0);
                    }
                }
            }
        }
        call2(0x8007_F810, (this + 0x4AC) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80739BF0` (`d_basesNP`), 1408 bytes.
pub unsafe fn step_through_8015f7c0_80739bf0() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_DC54usize));
    let global_2 = read_u32(platform::rel(0x8080_E1B0usize));
    let global_3 = read_u32(platform::rel(0x8080_E1B4usize));
    let global_4 = read_u32(platform::rel(0x8080_E1B8usize));
    let global_5 = read_u32(platform::rel(0x8080_E1BCusize));
    let global_6 = read_u32(platform::rel(0x8080_E1C0usize));
    let global_7 = read_u32(platform::rel(0x8080_E1C4usize));
    let global_8 = read_u32(platform::rel(0x8080_E1C8usize));
    let global_9 = read_u32(platform::rel(0x8080_E1CCusize));
    let global_10 = read_u32(platform::rel(0x8080_E1D0usize));
    write_f32(platform::rel(0x8083_0F50usize), global);
    write_f32(platform::rel(0x8083_0F54usize), global);
    write_u32(stack + 0xD8, global_2);
    write_u32(stack + 0xDC, global_3);
    write_u32(stack + 0xE0, global_4);
    write_u32(stack + 0xE4, global_5);
    write_u32(stack + 0xE8, global_6);
    write_u32(stack + 0xEC, global_7);
    write_u32(stack + 0xF0, global_8);
    write_u32(stack + 0xF4, global_9);
    write_u32(stack + 0xF8, global_10);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0F68u32), platform::rel(0x8080_E2ACu32), platform::rel(0x8080_E1C8u32), global_9, global_8, global_7, global_6, global_5);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8083_0F68usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_0F74usize), local_f8);
    write_u32(platform::rel(0x8083_0F78usize), local_fc);
    write_u32(platform::rel(0x8083_0F7Cusize), local_100);
    write_u32(platform::rel(0x8083_0F80usize), local_ec);
    write_u32(platform::rel(0x8083_0F84usize), local_f0);
    write_u32(platform::rel(0x8083_0F88usize), local_f4);
    write_u32(platform::rel(0x8083_0F8Cusize), local_e0);
    write_u32(platform::rel(0x8083_0F90usize), local_e4);
    write_u32(platform::rel(0x8083_0F94usize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0F68u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_0F58u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_11 = read_u32(platform::rel(0x8080_E1D4usize));
    let global_12 = read_u32(platform::rel(0x8080_E1D8usize));
    let global_13 = read_u32(platform::rel(0x8080_E1DCusize));
    let global_14 = read_u32(platform::rel(0x8080_E1E0usize));
    let global_15 = read_u32(platform::rel(0x8080_E1E4usize));
    let global_16 = read_u32(platform::rel(0x8080_E1E8usize));
    let global_17 = read_u32(platform::rel(0x8080_E1ECusize));
    let global_18 = read_u32(platform::rel(0x8080_E1F0usize));
    let global_19 = read_u32(platform::rel(0x8080_E1F4usize));
    write_u32(stack + 0xB4, global_11);
    write_u32(stack + 0xB8, global_12);
    write_u32(stack + 0xBC, global_13);
    write_u32(stack + 0xC0, global_14);
    write_u32(stack + 0xC4, global_15);
    write_u32(stack + 0xC8, global_16);
    write_u32(stack + 0xCC, global_17);
    write_u32(stack + 0xD0, global_18);
    write_u32(stack + 0xD4, global_19);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0FA8u32), platform::rel(0x8080_E2CCu32), platform::rel(0x8080_E1ECu32), global_18, global_17, global_16, global_15, global_14);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8083_0FA8usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_0FB4usize), local_d4);
    write_u32(platform::rel(0x8083_0FB8usize), local_d8);
    write_u32(platform::rel(0x8083_0FBCusize), local_dc);
    write_u32(platform::rel(0x8083_0FC0usize), local_c8);
    write_u32(platform::rel(0x8083_0FC4usize), local_cc);
    write_u32(platform::rel(0x8083_0FC8usize), local_d0);
    write_u32(platform::rel(0x8083_0FCCusize), local_bc);
    write_u32(platform::rel(0x8083_0FD0usize), local_c0);
    write_u32(platform::rel(0x8083_0FD4usize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0FA8u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_0F98u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_20 = read_u32(platform::rel(0x8080_E1F8usize));
    let global_21 = read_u32(platform::rel(0x8080_E1FCusize));
    let global_22 = read_u32(platform::rel(0x8080_E200usize));
    let global_23 = read_u32(platform::rel(0x8080_E204usize));
    let global_24 = read_u32(platform::rel(0x8080_E208usize));
    let global_25 = read_u32(platform::rel(0x8080_E20Cusize));
    let global_26 = read_u32(platform::rel(0x8080_E210usize));
    let global_27 = read_u32(platform::rel(0x8080_E214usize));
    let global_28 = read_u32(platform::rel(0x8080_E218usize));
    write_u32(stack + 0x90, global_20);
    write_u32(stack + 0x94, global_21);
    write_u32(stack + 0x98, global_22);
    write_u32(stack + 0x9C, global_23);
    write_u32(stack + 0xA0, global_24);
    write_u32(stack + 0xA4, global_25);
    write_u32(stack + 0xA8, global_26);
    write_u32(stack + 0xAC, global_27);
    write_u32(stack + 0xB0, global_28);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0FE8u32), platform::rel(0x8080_E2ECu32), platform::rel(0x8080_E210u32), global_27, global_26, global_25, global_24, global_23);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8083_0FE8usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_0FF4usize), local_b0);
    write_u32(platform::rel(0x8083_0FF8usize), local_b4);
    write_u32(platform::rel(0x8083_0FFCusize), local_b8);
    write_u32(platform::rel(0x8083_1000usize), local_a4);
    write_u32(platform::rel(0x8083_1004usize), local_a8);
    write_u32(platform::rel(0x8083_1008usize), local_ac);
    write_u32(platform::rel(0x8083_100Cusize), local_98);
    write_u32(platform::rel(0x8083_1010usize), local_9c);
    write_u32(platform::rel(0x8083_1014usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_0FE8u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_0FD8u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_29 = read_u32(platform::rel(0x8080_E21Cusize));
    let global_30 = read_u32(platform::rel(0x8080_E220usize));
    let global_31 = read_u32(platform::rel(0x8080_E224usize));
    let global_32 = read_u32(platform::rel(0x8080_E228usize));
    let global_33 = read_u32(platform::rel(0x8080_E22Cusize));
    let global_34 = read_u32(platform::rel(0x8080_E230usize));
    let global_35 = read_u32(platform::rel(0x8080_E234usize));
    let global_36 = read_u32(platform::rel(0x8080_E238usize));
    let global_37 = read_u32(platform::rel(0x8080_E23Cusize));
    write_u32(stack + 0x6C, global_29);
    write_u32(stack + 0x70, global_30);
    write_u32(stack + 0x74, global_31);
    write_u32(stack + 0x78, global_32);
    write_u32(stack + 0x7C, global_33);
    write_u32(stack + 0x80, global_34);
    write_u32(stack + 0x84, global_35);
    write_u32(stack + 0x88, global_36);
    write_u32(stack + 0x8C, global_37);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1028u32), platform::rel(0x8080_E30Cu32), platform::rel(0x8080_E234u32), global_36, global_35, global_34, global_33, global_32);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8083_1028usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_1034usize), local_8c);
    write_u32(platform::rel(0x8083_1038usize), local_90);
    write_u32(platform::rel(0x8083_103Cusize), local_94);
    write_u32(platform::rel(0x8083_1040usize), local_80);
    write_u32(platform::rel(0x8083_1044usize), local_84);
    write_u32(platform::rel(0x8083_1048usize), local_88);
    write_u32(platform::rel(0x8083_104Cusize), local_74);
    write_u32(platform::rel(0x8083_1050usize), local_78);
    write_u32(platform::rel(0x8083_1054usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1028u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_1018u32), local_78, local_74, local_88, local_84, local_80);
    let global_38 = read_u32(platform::rel(0x8080_E240usize));
    let global_39 = read_u32(platform::rel(0x8080_E244usize));
    let global_40 = read_u32(platform::rel(0x8080_E248usize));
    let global_41 = read_u32(platform::rel(0x8080_E24Cusize));
    let global_42 = read_u32(platform::rel(0x8080_E250usize));
    let global_43 = read_u32(platform::rel(0x8080_E254usize));
    let global_44 = read_u32(platform::rel(0x8080_E258usize));
    let global_45 = read_u32(platform::rel(0x8080_E25Cusize));
    let global_46 = read_u32(platform::rel(0x8080_E260usize));
    write_u32(stack + 0x48, global_38);
    write_u32(stack + 0x4C, global_39);
    write_u32(stack + 0x50, global_40);
    write_u32(stack + 0x54, global_41);
    write_u32(stack + 0x58, global_42);
    write_u32(stack + 0x5C, global_43);
    write_u32(stack + 0x60, global_44);
    write_u32(stack + 0x64, global_45);
    write_u32(stack + 0x68, global_46);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1068u32), platform::rel(0x8080_E32Cu32), platform::rel(0x8080_E258u32), global_45, global_44, global_43, global_42, global_41);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_1068usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_1074usize), local_68);
    write_u32(platform::rel(0x8083_1078usize), local_6c);
    write_u32(platform::rel(0x8083_107Cusize), local_70);
    write_u32(platform::rel(0x8083_1080usize), local_5c);
    write_u32(platform::rel(0x8083_1084usize), local_60);
    write_u32(platform::rel(0x8083_1088usize), local_64);
    write_u32(platform::rel(0x8083_108Cusize), local_50);
    write_u32(platform::rel(0x8083_1090usize), local_54);
    write_u32(platform::rel(0x8083_1094usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1068u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_1058u32), local_54, local_50, local_64, local_60, local_5c);
    let global_47 = read_u32(platform::rel(0x8080_E264usize));
    let global_48 = read_u32(platform::rel(0x8080_E268usize));
    let global_49 = read_u32(platform::rel(0x8080_E26Cusize));
    let global_50 = read_u32(platform::rel(0x8080_E270usize));
    let global_51 = read_u32(platform::rel(0x8080_E274usize));
    let global_52 = read_u32(platform::rel(0x8080_E278usize));
    let global_53 = read_u32(platform::rel(0x8080_E27Cusize));
    let global_54 = read_u32(platform::rel(0x8080_E280usize));
    let global_55 = read_u32(platform::rel(0x8080_E284usize));
    write_u32(stack + 0x24, global_47);
    write_u32(stack + 0x28, global_48);
    write_u32(stack + 0x2C, global_49);
    write_u32(stack + 0x30, global_50);
    write_u32(stack + 0x34, global_51);
    write_u32(stack + 0x38, global_52);
    write_u32(stack + 0x3C, global_53);
    write_u32(stack + 0x40, global_54);
    write_u32(stack + 0x44, global_55);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_10A8u32), platform::rel(0x8080_E34Cu32), platform::rel(0x8080_E27Cu32), global_54, global_53, global_52, global_51, global_50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_10A8usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_10B4usize), local_44);
    write_u32(platform::rel(0x8083_10B8usize), local_48);
    write_u32(platform::rel(0x8083_10BCusize), local_4c);
    write_u32(platform::rel(0x8083_10C0usize), local_38);
    write_u32(platform::rel(0x8083_10C4usize), local_3c);
    write_u32(platform::rel(0x8083_10C8usize), local_40);
    write_u32(platform::rel(0x8083_10CCusize), local_2c);
    write_u32(platform::rel(0x8083_10D0usize), local_30);
    write_u32(platform::rel(0x8083_10D4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_10A8u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_1098u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_56 = read_u32(platform::rel(0x8080_E288usize));
    let global_57 = read_u32(platform::rel(0x8080_E28Cusize));
    let global_58 = read_u32(platform::rel(0x8080_E290usize));
    let global_59 = read_u32(platform::rel(0x8080_E294usize));
    let global_60 = read_u32(platform::rel(0x8080_E298usize));
    let global_61 = read_u32(platform::rel(0x8080_E29Cusize));
    let global_62 = read_u32(platform::rel(0x8080_E2A0usize));
    let global_63 = read_u32(platform::rel(0x8080_E2A4usize));
    let global_64 = read_u32(platform::rel(0x8080_E2A8usize));
    write_u32(stack, global_56);
    write_u32(stack + 4, global_57);
    write_u32(stack + 8, global_58);
    write_u32(stack + 0xC, global_59);
    write_u32(stack + 0x10, global_60);
    write_u32(stack + 0x14, global_61);
    write_u32(stack + 0x18, global_62);
    write_u32(stack + 0x1C, global_63);
    write_u32(stack + 0x20, global_64);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_10E8u32), platform::rel(0x8080_E36Cu32), platform::rel(0x8080_E2A0u32), global_63, global_62, global_61, global_60, global_59);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_10E8usize), platform::rel(0x8080_E38Cu32));
    write_u32(platform::rel(0x8083_10F4usize), local_20);
    write_u32(platform::rel(0x8083_10F8usize), local_24);
    write_u32(platform::rel(0x8083_10FCusize), local_28);
    write_u32(platform::rel(0x8083_1100usize), local_14);
    write_u32(platform::rel(0x8083_1104usize), local_18);
    write_u32(platform::rel(0x8083_1108usize), local_1c);
    write_u32(platform::rel(0x8083_110Cusize), global_56);
    write_u32(platform::rel(0x8083_1110usize), local_c);
    write_u32(platform::rel(0x8083_1114usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x8083_10E8u32), platform::rel(0x8073_A170u32), platform::rel(0x8083_10D8u32), local_c, global_56, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A1D0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073a1d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073A260` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073a260(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A410` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8073a360_8073a410(this: usize) -> u32 {
    call1(platform::rel(0x8073_A360usize), this as u32);
    let global = read_f32(platform::rel(0x807C_DC80usize));
    let global_2 = read_f32(platform::rel(0x807C_DC84usize));
    let global_3 = read_f32(platform::rel(0x807C_DC88usize));
    write_f32(this + 0xE8, global);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xEC, global);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xF0, global);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4, global_2, global);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1128u32));
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A4C0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_80064f50_8073a4c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8083_1128u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let result_3 = call2(0x8006_4F50, this as u32, 0);
        if result_3 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x10) as usize;
            call1(method_3, (this + 0x394) as u32);
            return 1;
        }
    } else {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_3 + 0x10) as usize;
        call1(method_4, (this + 0x394) as u32);
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A560` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8016a170_8073a560(this: usize) -> u32 {
    call2(0x8016_A170, (this + 0x3F0) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3F0) as u32, (this + 0xDC) as u32);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8073A5C0` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_18_8073a5c0(this: usize, arg4: u32) -> u32 {
    let field_7f832370 = read_f32(((arg4 << 2).wrapping_add(platform::rel(0x807C_DC90u32))) as usize);
    write_f32(this + 0xE8, field_7f832370);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call3(method, (this + 0x394) as u32, platform::rel(0x8083_1168u32), platform::rel(0x807C_DC90u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073A5F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073a5f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073A600` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073a600() {
}

/// Calls `0x8016F130`.
///
/// # Original (untabled)
/// - Address: `0x8073A610` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8016f130_8073a610(arg3: u32) -> u32 {
    let result = call2(0x8016_F130, arg3.wrapping_add(0x7C), arg3.wrapping_add(0xAC));
    result
}

/// Stores 21 fields, starting at `+0x430`.
///
/// # Original (untabled)
/// - Address: `0x8073A620` (`d_basesNP`), 168 bytes.
pub unsafe fn copy_into_430_8073a620(this: usize) -> f32 {
    let field_7c = read_f32(this + 0x7C);
    write_f32(this + 0x430, field_7c);
    let global = read_f32(platform::rel(0x807C_DC98usize));
    let field_80 = read_f32(this + 0x80);
    write_f32(this + 0x434, field_80);
    let global_2 = read_f32(platform::rel(0x807C_DC9Cusize));
    let field_84 = read_f32(this + 0x84);
    write_f32(this + 0x438, field_84);
    let global_3 = read_f32(platform::rel(0x807C_DC80usize));
    let field_88 = read_f32(this + 0x88);
    write_f32(this + 0x43C, field_88);
    let global_4 = read_f32(platform::rel(0x807C_DCA0usize));
    let field_8c = read_f32(this + 0x8C);
    write_f32(this + 0x440, field_8c);
    let global_5 = read_f32(platform::rel(0x807C_DCA4usize));
    let field_90 = read_f32(this + 0x90);
    write_f32(this + 0x444, field_90);
    let field_94 = read_f32(this + 0x94);
    write_f32(this + 0x448, field_94);
    let field_98 = read_f32(this + 0x98);
    write_f32(this + 0x44C, field_98);
    let field_9c = read_f32(this + 0x9C);
    write_f32(this + 0x450, field_9c);
    let field_a0 = read_f32(this + 0xA0);
    write_f32(this + 0x454, field_a0);
    let field_a4 = read_f32(this + 0xA4);
    write_f32(this + 0x458, field_a4);
    let field_a8 = read_f32(this + 0xA8);
    write_f32(this + 0x45C, field_a8);
    write_f32(this + 0xB4, global);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_4);
    write_f32(this + 0xFC, global_3);
    write_f32(this + 0x114, global_5);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    global_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073A6D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073a6d0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A7D0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_8073a7d0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073A850` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8073a850() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_E570usize));
    let global_2 = read_u32(platform::rel(0x8080_E574usize));
    let global_3 = read_u32(platform::rel(0x8080_E578usize));
    let global_4 = read_u32(platform::rel(0x8080_E57Cusize));
    let global_5 = read_u32(platform::rel(0x8080_E580usize));
    let global_6 = read_u32(platform::rel(0x8080_E584usize));
    let global_7 = read_u32(platform::rel(0x8080_E588usize));
    let global_8 = read_u32(platform::rel(0x8080_E58Cusize));
    let global_9 = read_u32(platform::rel(0x8080_E590usize));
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
    method_call(platform::rel(0x8083_1128u32), platform::rel(0x8080_E5B8u32), platform::rel(0x8080_E588u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1128usize), platform::rel(0x8080_E60Cu32));
    write_u32(platform::rel(0x8083_1134usize), local_44);
    write_u32(platform::rel(0x8083_1138usize), local_48);
    write_u32(platform::rel(0x8083_113Cusize), local_4c);
    write_u32(platform::rel(0x8083_1140usize), local_38);
    write_u32(platform::rel(0x8083_1144usize), local_3c);
    write_u32(platform::rel(0x8083_1148usize), local_40);
    write_u32(platform::rel(0x8083_114Cusize), local_2c);
    write_u32(platform::rel(0x8083_1150usize), local_30);
    write_u32(platform::rel(0x8083_1154usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1128u32), platform::rel(0x8073_AA10u32), platform::rel(0x8083_1118u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_E594usize));
    let global_11 = read_u32(platform::rel(0x8080_E598usize));
    let global_12 = read_u32(platform::rel(0x8080_E59Cusize));
    let global_13 = read_u32(platform::rel(0x8080_E5A0usize));
    let global_14 = read_u32(platform::rel(0x8080_E5A4usize));
    let global_15 = read_u32(platform::rel(0x8080_E5A8usize));
    let global_16 = read_u32(platform::rel(0x8080_E5ACusize));
    let global_17 = read_u32(platform::rel(0x8080_E5B0usize));
    let global_18 = read_u32(platform::rel(0x8080_E5B4usize));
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
    method_call(platform::rel(0x8083_1168u32), platform::rel(0x8080_E5E0u32), platform::rel(0x8080_E5ACu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1168usize), platform::rel(0x8080_E60Cu32));
    write_u32(platform::rel(0x8083_1174usize), local_20);
    write_u32(platform::rel(0x8083_1178usize), local_24);
    write_u32(platform::rel(0x8083_117Cusize), local_28);
    write_u32(platform::rel(0x8083_1180usize), local_14);
    write_u32(platform::rel(0x8083_1184usize), local_18);
    write_u32(platform::rel(0x8083_1188usize), local_1c);
    write_u32(platform::rel(0x8083_118Cusize), global_10);
    write_u32(platform::rel(0x8083_1190usize), local_c);
    write_u32(platform::rel(0x8083_1194usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8083_1168u32), platform::rel(0x8073_AA10u32), platform::rel(0x8083_1158u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073AA70` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073aa70(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073AB00` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073ab00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x8073ABE0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_8073abe0(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073AC10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073ac10() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073AC20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073ac20() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073AC30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073ac30() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073AC40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073ac40() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073AC50` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073ac50(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073ACB0` (`d_basesNP`), 236 bytes.
pub unsafe fn create_8073acb0() -> u32 {
    let result = call1(0x8016_28C0, 0x4C0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_E758u32));
        call2(0x8016_A740, result.wrapping_add(0x3D0), platform::rel(0x8080_E758u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        write_u32(result.wrapping_add(0x430) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x434) as usize, 0);
        write_u32(result.wrapping_add(0x438) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x43C));
        write_u32(result.wrapping_add(0x430) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x458) as usize, 0);
        write_u32(result.wrapping_add(0x45C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x460) as usize, 0);
        write_u32(result.wrapping_add(0x464) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x468));
        write_u32(result.wrapping_add(0x45C) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x484) as usize, 0);
        call1(0x8016_A740, result.wrapping_add(0x488));
        write_u32(result.wrapping_add(0x4A4) as usize, 0x8031_7860);
        let global = read_f32(platform::rel(0x807C_DCA8usize));
        write_f32(result.wrapping_add(0x4B4) as usize, global);
        write_u32(result.wrapping_add(0x4B8) as usize, 0);
        write_u32(result.wrapping_add(0x4BC) as usize, 0);
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073ADA0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8073b020_8073ada0(this: usize) -> u32 {
    call1(platform::rel(0x8073_B020usize), this as u32);
    let object_4a4 = read_u32(this + 0x4A4) as usize;
    let method = read_u32(object_4a4 + 8) as usize;
    call3(method, (this + 0x4A4) as u32, (this + 0x488) as u32, 2);
    let global = read_f32(platform::rel(0x807C_DCA8usize));
    let global_2 = read_f32(platform::rel(0x807C_DCACusize));
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_2);
    write_f32(this + 0xD8, global);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8083_11A8u32), global);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073AE30` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_8073b1b0_8073ae30(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8073_B1B0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073AE90` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_80064540_8073ae90(arg3: u32) -> u32 {
    let result = call1(0x8006_4540, arg3);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        call1(platform::rel(0x8073_AF20usize), arg3);
        chosen = 1;
    }
    chosen
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8073AEE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8073aee0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073AF10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073af10() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073B220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073b220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073B230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073b230() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073B330` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_8073b330() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_E84Cusize));
    let global_2 = read_u32(platform::rel(0x8080_E858usize));
    let global_3 = read_u32(platform::rel(0x8080_E850usize));
    let global_4 = read_u32(platform::rel(0x8080_E854usize));
    let global_5 = read_u32(platform::rel(0x8080_E85Cusize));
    let global_6 = read_u32(platform::rel(0x8080_E860usize));
    let global_7 = read_u32(platform::rel(0x8080_E864usize));
    let global_8 = read_u32(platform::rel(0x8080_E868usize));
    let global_9 = read_u32(platform::rel(0x8080_E86Cusize));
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
    method_call(platform::rel(0x8083_11A8u32), platform::rel(0x8080_E870u32), platform::rel(0x8080_E864u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_11A8usize), platform::rel(0x8080_E890u32));
    write_u32(platform::rel(0x8083_11B4usize), local_20);
    write_u32(platform::rel(0x8083_11B8usize), local_24);
    write_u32(platform::rel(0x8083_11BCusize), local_28);
    write_u32(platform::rel(0x8083_11C0usize), local_14);
    write_u32(platform::rel(0x8083_11C4usize), local_18);
    write_u32(platform::rel(0x8083_11C8usize), local_1c);
    write_u32(platform::rel(0x8083_11CCusize), local_8);
    write_u32(platform::rel(0x8083_11D0usize), local_c);
    write_u32(platform::rel(0x8083_11D4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_11A8u32), platform::rel(0x8073_B440u32), platform::rel(0x8083_1198u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073B4A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073b4a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073B530` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073b530(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073B650` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_virtual_8073b650(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x140) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x148) as usize;
    call1(method_2, this as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073B7D0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_800690c0_8073b7d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x3D0) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x8080_E8E8u32), platform::rel(0x8080_E8D4u32));
    write_u32(this + 0x400, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x400) as u32, platform::rel(0x8080_E8F8u32));
    write_u32(stack, result_3);
    call6(0x8016_A3A0, (this + 0x404) as u32, stack as u32, (this + 0x3D0) as u32, 0x20, 1, 0);
    call1(0x8006_4BD0, (this + 0x404) as u32);
    let result_6 = call1(0x8006_90E0, (this + 0x3D0) as u32);
    result_6
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8073B880` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8073b880(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x14) as usize;
    call1(method, (this + 0x404) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073B990` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80064f50_8073b990(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls `0x8073B8B0`.
///
/// # Original (untabled)
/// - Address: `0x8073B9E0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8073b8b0_8073b9e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8073_B8B0usize), arg3);
    result
}

/// Stores 13 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8073BAA0` (`d_basesNP`), 120 bytes.
pub unsafe fn copy_into_e8_8073baa0(this: usize, arg4: usize, arg5: u32) -> f32 {
    let field_0 = read_f32(arg4);
    let global = read_f32(platform::rel(0x807C_DCE8usize));
    let field_4 = read_f32(arg4 + 4);
    let field_8 = read_f32(arg4 + 8);
    let global_2 = read_f32(0x8042_B21C);
    let global_3 = read_f32(0x8042_B218);
    write_f32(this + 0xE8, field_0);
    write_f32(this + 0xEC, field_4);
    write_f32(this + 0xF0, field_8);
    write_f32(this + 0xF4, field_0);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x114, global_3);
    if field_0 >= global {
        write_u16(this + 0x3F8, 0);
        write_u16(this + 0x3FA, 0);
        write_u16(this + 0x3FC, 0u32.wrapping_sub(arg5) as u16);
        return global;
    }
    write_u16(this + 0x3F8, 0);
    write_u16(this + 0x3FA, 0);
    write_u16(this + 0x3FC, arg5 as u16);
    global
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8073BB20` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_8073bb20(this: usize) {
    let global = read_f32(platform::rel(0x807C_DCE8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073BB40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073bb40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073BCB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073bcb0() {
}

/// Stores 2 fields, starting at `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x8073BEA0` (`d_basesNP`), 56 bytes.
pub unsafe fn copy_into_104_8073bea0(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let global = read_f32(platform::rel(0x807C_DCE8usize));
    if field_e8 >= global {
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_u16(this + 0x104, field_104.wrapping_sub(0xC00) as u16);
        return field_e8;
    }
    let field_104_2 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x104, field_104_2.wrapping_add(0xC00) as u16);
    field_e8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073BEE0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_8073bee0(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073BF60` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8073bf60() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_EA78usize));
    let global_2 = read_u32(platform::rel(0x8080_EA7Cusize));
    let global_3 = read_u32(platform::rel(0x8080_EA80usize));
    let global_4 = read_u32(platform::rel(0x8080_EA84usize));
    let global_5 = read_u32(platform::rel(0x8080_EA88usize));
    let global_6 = read_u32(platform::rel(0x8080_EA8Cusize));
    let global_7 = read_u32(platform::rel(0x8080_EA90usize));
    let global_8 = read_u32(platform::rel(0x8080_EA94usize));
    let global_9 = read_u32(platform::rel(0x8080_EA98usize));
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
    method_call(platform::rel(0x8083_11E8u32), platform::rel(0x8080_EAC0u32), platform::rel(0x8080_EA90u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_11E8usize), platform::rel(0x8080_EAF0u32));
    write_u32(platform::rel(0x8083_11F4usize), local_44);
    write_u32(platform::rel(0x8083_11F8usize), local_48);
    write_u32(platform::rel(0x8083_11FCusize), local_4c);
    write_u32(platform::rel(0x8083_1200usize), local_38);
    write_u32(platform::rel(0x8083_1204usize), local_3c);
    write_u32(platform::rel(0x8083_1208usize), local_40);
    write_u32(platform::rel(0x8083_120Cusize), local_2c);
    write_u32(platform::rel(0x8083_1210usize), local_30);
    write_u32(platform::rel(0x8083_1214usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_11E8u32), platform::rel(0x8073_C120u32), platform::rel(0x8083_11D8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8080_EA9Cusize));
    let global_11 = read_u32(platform::rel(0x8080_EAA0usize));
    let global_12 = read_u32(platform::rel(0x8080_EAA4usize));
    let global_13 = read_u32(platform::rel(0x8080_EAA8usize));
    let global_14 = read_u32(platform::rel(0x8080_EAACusize));
    let global_15 = read_u32(platform::rel(0x8080_EAB0usize));
    let global_16 = read_u32(platform::rel(0x8080_EAB4usize));
    let global_17 = read_u32(platform::rel(0x8080_EAB8usize));
    let global_18 = read_u32(platform::rel(0x8080_EABCusize));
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
    method_call(platform::rel(0x8083_1228u32), platform::rel(0x8080_EAD8u32), platform::rel(0x8080_EAB4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1228usize), platform::rel(0x8080_EAF0u32));
    write_u32(platform::rel(0x8083_1234usize), local_20);
    write_u32(platform::rel(0x8083_1238usize), local_24);
    write_u32(platform::rel(0x8083_123Cusize), local_28);
    write_u32(platform::rel(0x8083_1240usize), local_14);
    write_u32(platform::rel(0x8083_1244usize), local_18);
    write_u32(platform::rel(0x8083_1248usize), local_1c);
    write_u32(platform::rel(0x8083_124Cusize), global_10);
    write_u32(platform::rel(0x8083_1250usize), local_c);
    write_u32(platform::rel(0x8083_1254usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8083_1228u32), platform::rel(0x8073_C120u32), platform::rel(0x8083_1218u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C180` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073c180(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073C210` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073c210(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C3F0` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_801c0bd0_8073c3f0(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x400) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x400) as u32, (this + 0xDC) as u32);
    let object_400 = read_u32(this + 0x400) as usize;
    let method = read_u32(object_400 + 0x14) as usize;
    call1(method, (this + 0x400) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C460` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_8073c310_8073c460(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_DD44usize));
    write_f32(this + 0xB4, global);
    call1(platform::rel(0x8073_C310usize), this as u32);
    call1(platform::rel(0x8073_C3C0usize), this as u32);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C4B0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_8073c4b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_A340, arg3.wrapping_add(0x400), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x3E0), 0xFFFF_FFFF);
        if arg3 != 0 {
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x8073C530` (`d_basesNP`), 108 bytes.
pub unsafe fn create_8073c530() -> u32 {
    let result = call1(0x8016_28C0, 0x518);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_ECA0u32));
        call2(0x8006_9020, result.wrapping_add(0x3D0), platform::rel(0x8080_ECA0u32));
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3F0));
        call1(0x8007_F7A0, result.wrapping_add(0x430));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C5A0` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_8073c810_8073c5a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_DD60usize));
    let global_2 = read_f32(platform::rel(0x807C_DD5Cusize));
    write_f32(this + 0xB4, global_2);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let method_call = platform::guest_fn!(platform::rel(0x8073_C810usize), fn(u32, f32) -> u32);
    method_call(this as u32, global_2);
    let field_ac = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807C_DD64usize));
    let global_4 = read_f32(platform::rel(0x807C_DD60usize));
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global_3)));
    write_f32(stack, global_4);
    write_f32(stack + 4, global_4);
    write_f32(stack + 8, global_4);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x430) as u32, this as u32, platform::rel(0x8083_1298u32), 3, field_38f, stack as u32, fadds(f64::from(field_ac), f64::from(global_3)), field_ac);
    write_u8(this + 0x50D, 3);
    call1(0x8007_F900, (this + 0x430) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1268u32));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C670` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_8007fda0_8073c670(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x430) as u32);
    call1(platform::rel(0x8073_C730usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8073C6D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8073c6d0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073C8C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073c8c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073C8D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073c8d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073C8E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073c8e0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073C8F0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_8073c8f0(arg3: u32, arg4: u32) {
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073CB20` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073cb20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073CBB0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073cbb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073CDA0` (`d_basesNP`), 552 bytes.
pub unsafe fn step_through_800b2ee0_8073cda0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x8E0, (field_4 >> 8) & 0xF);
    write_u32(this + 0x8E4, (field_4 >> 12) & 1);
    write_u32(this + 0x8E8, ((field_4 >> 16) & 0xF).wrapping_add(3));
    if field_4 >> 28 != 0 {
        let global = read_f32(platform::rel(0x807C_DE08usize));
        write_f32(this + 0x8D8, global);
    }
    let field_8e0 = read_u32(this + 0x8E0);
    if field_8e0 == 1 {
        let global_2 = read_f32(platform::rel(0x807C_DE0Cusize));
        write_f32(this + 0xB4, global_2);
    }
    if field_4 & 0xF == 0xF {
        let result = call5(0x800B_2EE0, 7, field_4 & 0xF, (field_4 >> 12) & 1, (field_4 >> 8) & 0xF, field_4);
        write_u32(this + 0x8DC, result);
    } else {
        let field_7f832238 = read_u32((((field_4 & 0xF) << 2).wrapping_add(platform::rel(0x807C_DDC8u32))) as usize);
        write_u32(this + 0x8DC, field_7f832238);
    }
    let field_8e0_2 = read_u32(this + 0x8E0);
    if field_8e0_2 == 0 {
        let field_8dc = read_u32(this + 0x8DC);
        call2(platform::rel(0x8073_D4D0usize), this as u32, field_8dc & 0xFFFF);
    }
    call1(platform::rel(0x8073_D340usize), this as u32);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_DDA4u32));
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807C_DD98u32), 0, 0);
    let global_3 = read_f32(platform::rel(0x807C_DE10usize));
    let global_4 = read_f32(platform::rel(0x807C_DE1Cusize));
    let global_5 = read_f32(platform::rel(0x807C_DE14usize));
    let global_6 = read_f32(platform::rel(0x807C_DE18usize));
    let field_8e0_3 = read_u32(this + 0x8E0);
    write_f32(this + 0xF4, global_3);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global_3);
    write_f32(this + 0x114, global_6);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0xE000);
    write_u16(this + 0x104, 0);
    write_u16(this + 0x8CC, 0);
    write_u16(this + 0x8CE, 0);
    write_u16(this + 0x8D0, 0);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_3);
    write_f32(this + 0xDC, global_4);
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0xE4, global_4);
    write_u8(this + 0x902, 0);
    write_u8(this + 0x905, 0);
    write_u8(this + 0x8FF, 0xFF);
    let global_7 = u32::from(read_u8(0x8042_9D19));
    write_u8(this + 0x903, global_7 as u8);
    write_u8(this + 0x901, 0);
    if field_8e0_3 == 1 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x394) as u32, platform::rel(0x8083_1308u32), 0xFFFF_E000, 0, global_6, global_5, global_3);
    } else {
        if global_7 != 0 {
            let pointer = read_u32(0x8042_A078) as usize;
            let global_8 = read_u32(0x8042_9D20);
            let field_0 = read_u32(pointer);
            let field_4_2 = read_u32(pointer + 4);
            let global_9 = read_u32(0x8042_9D24);
            if (field_4_2 & global_9) | (field_0 & global_8) != 0 {
                write_u8(this + 0x902, 1);
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_2 = read_u32(object_394_2 + 0x18) as usize;
                let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
                method_call((this + 0x394) as u32, platform::rel(0x8083_1348u32), field_4_2, 0, global_6, global_5, global_3);
                return 1;
            }
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_3 + 0x18) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call((this + 0x394) as u32, platform::rel(0x8083_12C8u32), field_4_2, 0, global_6, global_5, global_3);
        } else {
            write_u8(this + 0x902, 1);
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_4 = read_u32(object_394_4 + 0x18) as usize;
            let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call((this + 0x394) as u32, platform::rel(0x8083_1348u32), 0xFFFF_E000, 0, global_6, global_5, global_3);
        }
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073CFD0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_8073cfd0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073D020` (`d_basesNP`), 544 bytes.
pub unsafe fn step_through_801c0bd0_8073d020(this: usize) -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let field_904 = u32::from(read_u8(this + 0x904));
    if field_904 != 0 {
        let field_b0 = read_f32(this + 0xB0);
        let field_8d8 = read_f32(this + 0x8D8);
        let field_b4 = read_f32(this + 0xB4);
        let field_ac = read_f32(this + 0xAC);
        let field_100 = read_u16(this + 0x100) as i16 as u32;
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_104 = read_u16(this + 0x104) as i16 as u32;
        write_f32(stack + 0x2C, field_ac);
        write_f32(stack + 0x30, field_b0);
        write_f32(stack + 0x34, field_b4);
        write_u16(stack + 0x18, field_100 as u16);
        write_u16(stack + 0x1A, field_102 as u16);
        write_u16(stack + 0x1C, field_104 as u16);
        let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x7C) as u32, field_102, field_100, field_ac, fsubs(f64::from(field_b0), f64::from(field_8d8)), field_b4, field_b0);
        let local_20 = u32::from(read_u16(stack + 0x18));
        write_u16(stack + 0x14, local_20 as u16);
        call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 0x14) as u32);
        let local_22 = u32::from(read_u16(stack + 0x1A));
        write_u16(stack + 0x10, local_22 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0x10) as u32);
        let local_24 = u32::from(read_u16(stack + 0x1C));
        write_u16(stack + 0xC, local_24 as u16);
        call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 0xC) as u32);
        call2(0x8016_A170, (this + 0x410) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x410) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x410) as u32, 0);
        call3(0x8016_8180, (this + 0x410) as u32, 0, (stack + 0x68) as u32);
        let local_9c = read_f32(stack + 0x94);
        let local_8c = read_f32(stack + 0x84);
        let local_7c = read_f32(stack + 0x74);
        write_f32(this + 0x8C0, local_7c);
        write_f32(this + 0x8C4, local_8c);
        write_f32(this + 0x8C8, local_9c);
        let object_410 = read_u32(this + 0x410) as usize;
        let method = read_u32(object_410 + 0x14) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, f32, f32) -> u32);
        method_call((this + 0x410) as u32, local_8c, local_9c);
        let field_901 = u32::from(read_u8(this + 0x901));
        if field_901 != 0 {
            let field_8dc = read_u32(this + 0x8DC);
            let field_8a8 = read_f32(this + 0x8A8);
            let field_8ac = read_f32(this + 0x8AC);
            let field_8b0 = read_f32(this + 0x8B0);
            let field_8cc = read_u16(this + 0x8CC) as i16 as u32;
            let field_8ce = read_u16(this + 0x8CE) as i16 as u32;
            let field_8d0 = read_u16(this + 0x8D0) as i16 as u32;
            write_f32(stack + 0x2C, field_8a8);
            write_f32(stack + 0x30, field_8ac);
            write_f32(stack + 0x34, field_8b0);
            write_u16(stack + 0x18, field_8cc as u16);
            write_u16(stack + 0x1A, field_8ce as u16);
            write_u16(stack + 0x1C, field_8d0 as u16);
            if field_8dc == 4 {
                let global = read_f32(platform::rel(0x807C_DE20usize));
                write_f32(stack + 0x20, global);
                write_f32(stack + 0x24, global);
                write_f32(stack + 0x28, global);
            } else {
                let global_2 = read_f32(platform::rel(0x807C_DE1Cusize));
                write_f32(stack + 0x20, global_2);
                write_f32(stack + 0x24, global_2);
                write_f32(stack + 0x28, global_2);
            }
            let local_3c = read_f32(stack + 0x34);
            let local_38 = read_f32(stack + 0x30);
            let local_34 = read_f32(stack + 0x2C);
            let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32) -> u32);
            method_call((stack + 0x38) as u32, field_8cc, local_34, local_38, local_3c);
            let local_20_2 = u32::from(read_u16(stack + 0x18));
            write_u16(stack + 8, local_20_2 as u16);
            call2(0x8016_ECB0, (stack + 0x38) as u32, (stack + 8) as u32);
            let local_22_2 = u32::from(read_u16(stack + 0x1A));
            write_u16(stack + 4, local_22_2 as u16);
            call2(0x8016_EDD0, (stack + 0x38) as u32, (stack + 4) as u32);
            let local_24_2 = u32::from(read_u16(stack + 0x1C));
            write_u16(stack, local_24_2 as u16);
            call2(0x8016_EEF0, (stack + 0x38) as u32, stack as u32);
            call2(0x8016_A170, (this + 0x450) as u32, (stack + 0x38) as u32);
            call2(0x8016_A150, (this + 0x450) as u32, (stack + 0x20) as u32);
            call2(0x8016_A1A0, (this + 0x450) as u32, 0);
            let object_450 = read_u32(this + 0x450) as usize;
            let method_2 = read_u32(object_450 + 0x14) as usize;
            call1(method_2, (this + 0x450) as u32);
        }
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073D240` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073d240() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073D250` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_8006a4b0_8073d250(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg4 + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            let field_2d = u32::from(read_u8(arg4 + 0x2D));
            let chosen: u32;
            if field_2d == 1 {
                let global = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, (stack + 8) as u32, (object_4 + 0xAC) as u32);
                let result_2 = call4(0x8019_8C30, global, 0x266, (stack + 8) as u32, 0);
                chosen = result_2;
            } else {
                let chosen_2: u32;
                if field_2d == 2 {
                    let global_2 = read_u32(0x8042_9D60);
                    call2(0x8006_A4B0, stack as u32, (object_4 + 0xAC) as u32);
                    let result_4 = call4(0x8019_8C30, global_2, 0x269, stack as u32, 0);
                    chosen_2 = result_4;
                } else {
                    chosen_2 = this as u32;
                }
                chosen = chosen_2;
            }
            return chosen;
        }
    }
    let object_4_2 = read_u32(this + 4) as usize;
    let chosen_3: u32;
    if (object_4 as u32) != 0 {
        let result_5 = call1(0x8007_0CB0, (object_4 + 0x1EC) as u32);
        if result_5 != 0 {
            write_u8(object_4_2 + 0x905, 1);
            let object_60 = read_u32(object_4 + 0x60) as usize;
            let method = read_u32(object_60 + 0x6C) as usize;
            let result_6 = call1(method, object_4 as u32);
            let field_0 = u32::from(read_u8(result_6 as usize));
            write_u8(object_4_2 + 0x8FF, field_0 as u8);
            return result_6;
        }
        chosen_3 = result_5;
    } else {
        chosen_3 = this as u32;
    }
    chosen_3
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8073D8B0` (`d_basesNP`), 32 bytes.
pub unsafe fn copy_into_0_8073d8b0(this: usize, arg4: usize) -> f32 {
    let field_8ac = read_f32(arg4 + 0x8AC);
    let global = read_f32(platform::rel(0x807C_DE44usize));
    let field_8a8 = read_f32(arg4 + 0x8A8);
    write_f32(this, field_8a8);
    write_f32(this + 4, fadds(f64::from(global), f64::from(field_8ac)));
    global
}

/// Writes fixed values, starting at `+0x904`.
///
/// # Original (untabled)
/// - Address: `0x8073DAD0` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_904_8073dad0(this: usize) {
    write_u8(this + 0x904, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073DAE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073dae0() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x8073DAF0` (`d_basesNP`), 100 bytes.
pub unsafe fn call_slot_18_8073daf0(this: usize) -> u32 {
    let field_903 = u32::from(read_u8(this + 0x903));
    if field_903 == 0 {
        return this as u32;
    }
    let field_358 = read_u32(this + 0x358);
    let pointer = read_u32(0x8042_A078) as usize;
    let field_35c = read_u32(this + 0x35C);
    let field_0 = read_u32(pointer);
    let field_4 = read_u32(pointer + 4);
    if (field_4 & field_35c) | (field_0 & field_358) == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x807C_DE94usize));
    write_f32(this + 0xEC, global);
    write_u8(this + 0x902, 0);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call4(method, (this + 0x394) as u32, platform::rel(0x8083_1348u32), field_0, field_4);
    result
}

/// Writes fixed values, starting at `+0x904`.
///
/// # Original (untabled)
/// - Address: `0x8073DB60` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_904_8073db60(this: usize) {
    write_u8(this + 0x904, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073DB70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073db70() {
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x8073DC20` (`d_basesNP`), 32 bytes.
pub unsafe fn call_8008c330_8073dc20(this: usize) -> u32 {
    write_u32(this + 0x8EC, 0x3C);
    write_u8(this + 0x904, 1);
    write_u32(this + 0x8F0, 0);
    let result = call3(0x8008_C330, (this + 0x148) as u32, 1, 0x3C);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073DC40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073dc40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073DEC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073dec0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073E070` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073e070() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073E110` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073e110() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073E120` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073e120() {
}

/// Stores 9 fields, starting at `+0x901`.
///
/// # Original (untabled)
/// - Address: `0x8073E200` (`d_basesNP`), 112 bytes.
pub unsafe fn copy_into_901_8073e200(this: usize) -> f32 {
    let field_8dc = read_u32(this + 0x8DC);
    if (field_8dc as i32) < (7u32 as i32) {
        write_u8(this + 0x901, 1);
    }
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_DEB8usize));
    let field_b4 = read_f32(this + 0xB4);
    let global_2 = read_f32(platform::rel(0x807C_DEBCusize));
    let field_120 = read_u32(this + 0x120);
    let global_3 = read_f32(platform::rel(0x807C_DE10usize));
    let field_ac = read_f32(this + 0xAC);
    let global_4 = read_f32(platform::rel(0x807C_DE40usize));
    write_f32(this + 0x8A8, field_ac);
    write_f32(this + 0x8AC, fadds(f64::from(field_b0), f64::from(global)));
    write_f32(this + 0x8B0, fadds(f64::from(field_b4), f64::from(global_2)));
    write_f32(this + 0x8B4, global_3);
    write_f32(this + 0x8B8, global_4);
    write_f32(this + 0x8BC, global_3);
    write_u32(this + 0x380, 0);
    write_u32(this + 0x120, field_120 | 8);
    global_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073E270` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073e270() {
}

/// Writes fixed values, starting at `+0x8F8`.
///
/// # Original (untabled)
/// - Address: `0x8073E340` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_8f8_8073e340(this: usize) {
    write_u16(this + 0x8F8, 0xB4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8073E350` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8073e350() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073E410` (`d_basesNP`), 336 bytes.
pub unsafe fn step_through_8016d4b0_8073e410(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x780) as u32) != 0 {
            write_u32(this + 0x780, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x780) as u32, 0x8032_9958);
            if ((this + 0x780) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x780) as u32, 0);
            }
        }
        if ((this + 0x658) as u32) != 0 {
            write_u32(this + 0x658, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x658) as u32, 0x8032_9958);
            if ((this + 0x658) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x658) as u32, 0);
            }
        }
        if ((this + 0x530) as u32) != 0 {
            write_u32(this + 0x530, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x530) as u32, 0x8032_9958);
            if ((this + 0x530) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x530) as u32, 0);
            }
        }
        call2(0x8016_6A70, (this + 0x504) as u32, 0xFFFF_FFFF);
        if ((this + 0x4C8) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x4C8) as u32, 0);
        }
        if ((this + 0x490) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x490) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x450) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x410) as u32, 0xFFFF_FFFF);
        call2(0x8016_A780, (this + 0x3EC) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073EBF0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8073ebf0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8073EC80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8073ec80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073ED70` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800690c0_8073ed70(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x540, field_4 & 0xF);
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    call1(0x8006_90E0, (this + 0x524) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073EDD0` (`d_basesNP`), 316 bytes.
pub unsafe fn step_through_virtual_8073edd0(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let pointer = read_u32(0x8042_9DD0) as usize;
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_90118 = u32::from(read_u8(pointer + 0x0009_0118));
    if field_90118 == 0 {
        let field_540 = read_u32(this + 0x540);
        if field_540 == 0 {
            let field_8fe70 = read_f32(pointer + 0x0008_FE70);
            let field_4c = read_f32(pointer_2 + 0x4C);
            let pointer_3 = read_u32(0x8042_9D64) as usize;
            let vtable = read_u32(pointer_3) as usize;
            let method = read_u32(vtable + 0x2C) as usize;
            write_u32(stack + 4, fctiwz(fsubs(f64::from(field_8fe70), f64::from(field_4c))));
            let local_c = read_u32(stack + 4);
            let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32) -> u32);
            method_call(pointer_3 as u32, 0x30C, local_c as i16 as u32, 0, field_4c);
            return 1;
        }
        if field_540 == 2 {
            let pointer_4 = read_u32(0x8042_9D64) as usize;
            let vtable_2 = read_u32(pointer_4) as usize;
            let method_2 = read_u32(vtable_2 + 0x28) as usize;
            call3(method_2, pointer_4 as u32, 0x312, 0);
            return 1;
        }
        if field_540 == 3 {
            let pointer_5 = read_u32(0x8042_9D64) as usize;
            let vtable_3 = read_u32(pointer_5) as usize;
            let method_3 = read_u32(vtable_3 + 0x28) as usize;
            call3(method_3, pointer_5 as u32, 0x30D, 0);
            return 1;
        }
        if field_540 == 4 {
            let pointer_6 = read_u32(0x8042_9D64) as usize;
            let vtable_4 = read_u32(pointer_6) as usize;
            let method_4 = read_u32(vtable_4 + 0x28) as usize;
            call3(method_4, pointer_6 as u32, 0x30F, 0);
            return 1;
        }
        let pointer_7 = read_u32(0x8042_9D64) as usize;
        let vtable_5 = read_u32(pointer_7) as usize;
        let method_5 = read_u32(vtable_5 + 0x28) as usize;
        call3(method_5, pointer_7 as u32, 0x30E, 0);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073EF10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073ef10() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073EF20` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073ef20() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073EF30` (`d_basesNP`), 104 bytes.
pub unsafe fn step_through_80069060_8073ef30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x8073EFA0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8073efa0() -> u32 {
    let result = call1(0x8016_28C0, 0x3A0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_F5D4u32));
    }
    result
}

/// Writes fixed values, starting at `+0x398`.
///
/// # Original (untabled)
/// - Address: `0x8073EFF0` (`d_basesNP`), 16 bytes.
pub unsafe fn reset_398_8073eff0(this: usize) -> u32 {
    write_u16(this + 0x398, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073F080` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073f080() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073F090` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073f090(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073F0F0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8073f0f0() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_F6B4u32));
    }
    result
}

/// Stores 2 fields, starting at `+0x392`.
///
/// # Original (untabled)
/// - Address: `0x8073F140` (`d_basesNP`), 36 bytes.
pub unsafe fn copy_into_392_8073f140(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u16(this + 0x392, ((field_4 & 0xF).wrapping_mul(0x3C)) as u16);
    write_u16(this + 0x394, (((field_4 >> 4) & 0xF).wrapping_mul(0x3C)) as u16);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073F170` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073f170() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073F180` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073f180() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073F190` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073f190(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073F1F0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8073f1f0() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_F794u32));
    }
    result
}

/// Stores to `+0x8C0`.
///
/// # Original (untabled)
/// - Address: `0x8073F240` (`d_basesNP`), 124 bytes.
pub unsafe fn set_8c0_8073f240(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    write_u32(stack, 0x4330_0000);
    write_u32(stack + 4, field_4 >> 28);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_DEF0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_DEF0usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, (field_4 >> 24) & 0xF);
    let global_2 = read_f32(platform::rel(0x807C_DEE8usize));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x807C_DEECusize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let chosen: f32;
    if field_4 & 1 != 0 {
        chosen = -(fsubs(f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32), f64::from((f64::from(global_3) * f64::from(fsubs(local_10, global))) as f32)));
    } else {
        chosen = fsubs(f64::from((f64::from(global_2) * f64::from(fsubs(local_8, global))) as f32), f64::from((f64::from(global_3) * f64::from(fsubs(local_10, global))) as f32));
    }
    let pointer = read_u32(0x8042_A100) as usize;
    write_f32(pointer + 0x8C0, chosen);
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073F2C0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073f2c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073F320` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8073f320() -> u32 {
    let result = call1(0x8016_28C0, 0x3B8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_F874u32));
    }
    result
}

/// Stores 49 fields, starting at `+0x398`.
///
/// # Original (untabled)
/// - Address: `0x8073F370` (`d_basesNP`), 208 bytes.
pub unsafe fn copy_into_398_8073f370(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if field_4 & 0xF == 0 {
        let global = read_f32(platform::rel(0x807C_DEF8usize));
        write_f32(this + 0x398, global);
        let field_4_2 = read_u32(this + 4);
        let field_398 = read_f32(this + 0x398);
        write_f32(this + 0x394, field_398);
        write_u32(this + 0x3A8, (field_4_2 >> 28).wrapping_mul(0x3C));
        write_u32(this + 0x3AC, ((field_4_2 >> 24) & 0xF).wrapping_mul(0x3C));
        if (field_4_2 >> 20) & 1 == 0 {
            let global_2 = read_f32(platform::rel(0x807C_DF04usize));
            write_f32(this + 0x3A0, global_2);
        } else {
            let global_3 = read_f32(platform::rel(0x807C_DF08usize));
            write_f32(this + 0x3A0, global_3);
        }
        let field_3a8 = read_u32(this + 0x3A8);
        let global_4 = read_f32(platform::rel(0x807C_DF04usize));
        write_u32(this + 0x3B0, 1);
        write_u32(this + 0x3B4, 0);
        write_f32(this + 0x39C, global_4);
        if (field_3a8 as i32) <= 0 {
            let global_5 = read_f32(platform::rel(0x807C_DF0Cusize));
            write_f32(this + 0x39C, global_5);
        }
        return 1;
    }
    if field_4 & 0xF == 1 {
        let global_6 = read_f32(platform::rel(0x807C_DEFCusize));
        write_f32(this + 0x398, global_6);
        let field_4_3 = read_u32(this + 4);
        let field_398_2 = read_f32(this + 0x398);
        write_f32(this + 0x394, field_398_2);
        write_u32(this + 0x3A8, (field_4_3 >> 28).wrapping_mul(0x3C));
        write_u32(this + 0x3AC, ((field_4_3 >> 24) & 0xF).wrapping_mul(0x3C));
        if (field_4_3 >> 20) & 1 == 0 {
            let global_7 = read_f32(platform::rel(0x807C_DF04usize));
            write_f32(this + 0x3A0, global_7);
        } else {
            let global_8 = read_f32(platform::rel(0x807C_DF08usize));
            write_f32(this + 0x3A0, global_8);
        }
        let field_3a8_2 = read_u32(this + 0x3A8);
        let global_9 = read_f32(platform::rel(0x807C_DF04usize));
        write_u32(this + 0x3B0, 1);
        write_u32(this + 0x3B4, 0);
        write_f32(this + 0x39C, global_9);
        if (field_3a8_2 as i32) <= 0 {
            let global_10 = read_f32(platform::rel(0x807C_DF0Cusize));
            write_f32(this + 0x39C, global_10);
        }
        return 1;
    }
    if field_4 & 0xF == 2 {
        let global_11 = read_f32(platform::rel(0x807C_DF00usize));
        write_f32(this + 0x398, global_11);
        let field_4_4 = read_u32(this + 4);
        let field_398_3 = read_f32(this + 0x398);
        write_f32(this + 0x394, field_398_3);
        write_u32(this + 0x3A8, (field_4_4 >> 28).wrapping_mul(0x3C));
        write_u32(this + 0x3AC, ((field_4_4 >> 24) & 0xF).wrapping_mul(0x3C));
        if (field_4_4 >> 20) & 1 == 0 {
            let global_12 = read_f32(platform::rel(0x807C_DF04usize));
            write_f32(this + 0x3A0, global_12);
        } else {
            let global_13 = read_f32(platform::rel(0x807C_DF08usize));
            write_f32(this + 0x3A0, global_13);
        }
        let field_3a8_3 = read_u32(this + 0x3A8);
        let global_14 = read_f32(platform::rel(0x807C_DF04usize));
        write_u32(this + 0x3B0, 1);
        write_u32(this + 0x3B4, 0);
        write_f32(this + 0x39C, global_14);
        if (field_3a8_3 as i32) <= 0 {
            let global_15 = read_f32(platform::rel(0x807C_DF0Cusize));
            write_f32(this + 0x39C, global_15);
        }
        return 1;
    }
    if field_4 & 0xF == 3 {
        let global_16 = read_f32(platform::rel(0x807C_DF04usize));
        write_f32(this + 0x398, global_16);
        let field_4_5 = read_u32(this + 4);
        let field_398_4 = read_f32(this + 0x398);
        write_f32(this + 0x394, field_398_4);
        write_u32(this + 0x3A8, (field_4_5 >> 28).wrapping_mul(0x3C));
        write_u32(this + 0x3AC, ((field_4_5 >> 24) & 0xF).wrapping_mul(0x3C));
        if (field_4_5 >> 20) & 1 == 0 {
            let global_17 = read_f32(platform::rel(0x807C_DF04usize));
            write_f32(this + 0x3A0, global_17);
        } else {
            let global_18 = read_f32(platform::rel(0x807C_DF08usize));
            write_f32(this + 0x3A0, global_18);
        }
        let field_3a8_4 = read_u32(this + 0x3A8);
        let global_19 = read_f32(platform::rel(0x807C_DF04usize));
        write_u32(this + 0x3B0, 1);
        write_u32(this + 0x3B4, 0);
        write_f32(this + 0x39C, global_19);
        if (field_3a8_4 as i32) <= 0 {
            let global_20 = read_f32(platform::rel(0x807C_DF0Cusize));
            write_f32(this + 0x39C, global_20);
        }
        return 1;
    }
    let field_4_6 = read_u32(this + 4);
    let field_398_5 = read_f32(this + 0x398);
    write_f32(this + 0x394, field_398_5);
    write_u32(this + 0x3A8, (field_4_6 >> 28).wrapping_mul(0x3C));
    write_u32(this + 0x3AC, ((field_4_6 >> 24) & 0xF).wrapping_mul(0x3C));
    if (field_4_6 >> 20) & 1 == 0 {
        let global_21 = read_f32(platform::rel(0x807C_DF04usize));
        write_f32(this + 0x3A0, global_21);
    } else {
        let global_22 = read_f32(platform::rel(0x807C_DF08usize));
        write_f32(this + 0x3A0, global_22);
    }
    let field_3a8_5 = read_u32(this + 0x3A8);
    let global_23 = read_f32(platform::rel(0x807C_DF04usize));
    write_u32(this + 0x3B0, 1);
    write_u32(this + 0x3B4, 0);
    write_f32(this + 0x39C, global_23);
    if (field_3a8_5 as i32) <= 0 {
        let global_24 = read_f32(platform::rel(0x807C_DF0Cusize));
        write_f32(this + 0x39C, global_24);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8073F5E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8073f5e0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073F5F0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073f5f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073F650` (`d_basesNP`), 76 bytes.
pub unsafe fn create_8073f650() -> u32 {
    let result = call1(0x8016_28C0, 0x398);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_F954u32));
    }
    result
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x8073F6A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_8073f6a0() -> u32 {
    2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8073F6B0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8073f6b0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8073F710` (`d_basesNP`), 192 bytes.
pub unsafe fn create_8073f710() -> u32 {
    let result = call1(0x8016_28C0, 0x7F0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_FAD8u32));
        write_u32(result.wrapping_add(0x394) as usize, platform::rel(0x8080_FBB0u32));
        write_u32(result.wrapping_add(0x398) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x39C), platform::rel(0x8080_FBB0u32));
        write_u32(result.wrapping_add(0x3B8) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x3BC));
        write_u32(result.wrapping_add(0x3FC) as usize, platform::rel(0x807F_7A80u32));
        call1(0x800D_2390, result.wrapping_add(0x3FC));
        write_u32(result.wrapping_add(0x3FC) as usize, platform::rel(0x807F_7A70u32));
        call5(0x802D_C9A0, result.wrapping_add(0x6C0), platform::rel(0x8064_D780u32), platform::rel(0x8060_1D10u32), 8, 0x11);
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807406A0` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_8073f8e0_807406a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_DFD4usize));
    let global_2 = read_f32(platform::rel(0x807C_DFD8usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xB4, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x8073_F8E0usize), fn(u32, f32) -> u32);
    method_call(this as u32, global);
    let global_3 = read_f32(platform::rel(0x807C_DFC0usize));
    let global_4 = read_f32(platform::rel(0x807C_DFDCusize));
    let global_5 = read_f32(platform::rel(0x807C_DFE0usize));
    let global_6 = read_f32(platform::rel(0x807C_DFE4usize));
    write_f32(this + 0x320, global_3);
    write_f32(this + 0x324, global_4);
    write_f32(this + 0x318, global_5);
    write_f32(this + 0x31C, global_6);
    write_u32(stack, 0x20);
    let method_call = platform::guest_fn!(0x800D_F860, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x43C) as u32, 0x40, 0x200, 1, 0x200, 0, 0x40, 8, global_5, global_4, global_3);
    let global_7 = read_f32(platform::rel(0x807C_DFC0usize));
    write_f32(this + 0x748, global_7);
    call1(platform::rel(0x8073_F990usize), (this + 0x450) as u32);
    call1(platform::rel(0x8073_FAA0usize), this as u32);
    write_u32(stack, 0);
    let method_call = platform::guest_fn!(0x800D_2610, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call((this + 0x3FC) as u32, this as u32, 0x10, (this + 0x6C0) as u32, platform::rel(0x807C_DF70u32), (this + 0x74C) as u32, 0, 1);
    call1(0x800D_23B0, (this + 0x3FC) as u32);
    call2(0x8016_A000, (this + 0x3BC) as u32, (this + 0x394) as u32);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807407A0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80064f50_807407a0(this: usize) -> u32 {
    let field_40c = read_u32(this + 0x40C);
    if field_40c == 0 {
        let result = call2(0x8006_4F50, this as u32, 0);
        if result == 0 {
            call2(platform::rel(0x8073_F9E0usize), this as u32, (this + 0x450) as u32);
            call1(platform::rel(0x8074_01C0usize), this as u32);
            call1(platform::rel(0x8074_05A0usize), this as u32);
            call1(0x800D_2690, (this + 0x3FC) as u32);
            return 1;
        }
    } else {
        call2(platform::rel(0x8073_F9E0usize), this as u32, (this + 0x450) as u32);
        call1(platform::rel(0x8074_01C0usize), this as u32);
        call1(platform::rel(0x8074_05A0usize), this as u32);
        call1(0x800D_2690, (this + 0x3FC) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80740820` (`d_basesNP`), 108 bytes.
pub unsafe fn step_through_801c0bd0_80740820(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    call2(0x8016_A170, (this + 0x3BC) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x3BC) as u32, (this + 0xDC) as u32);
    let object_3bc = read_u32(this + 0x3BC) as usize;
    let method = read_u32(object_3bc + 0x14) as usize;
    call1(method, (this + 0x3BC) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80740890` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_802dca98_80740890(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call4(0x802D_CA98, (this + 0x6C0) as u32, platform::rel(0x8060_1D10u32), 8, 0x11);
        if ((this + 0x3FC) as u32) != 0 {
            if ((this + 0x3FC) as u32) != 0 {
                write_u32(this + 0x3FC, platform::rel(0x807F_7A80u32));
                call2(0x800D_2400, (this + 0x3FC) as u32, platform::rel(0x807F_7A80u32));
            }
        }
        call2(0x8016_9D20, (this + 0x3BC) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x39C) as u32, 0xFFFF_FFFF);
        call2(0x8006_42B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80740940` (`d_basesNP`), 216 bytes.
pub unsafe fn create_80740940() -> u32 {
    let result = call1(0x8016_28C0, 0x888);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_FC90u32));
        write_u32(result.wrapping_add(0x3F0) as usize, platform::rel(0x8080_FD68u32));
        write_u32(result.wrapping_add(0x3F4) as usize, result);
        call2(0x8006_9020, result.wrapping_add(0x3F8), platform::rel(0x8080_FD68u32));
        write_u32(result.wrapping_add(0x414) as usize, 0);
        call1(0x8016_8D10, result.wrapping_add(0x418));
        write_u32(result.wrapping_add(0x418) as usize, platform::rel(0x807E_3E98u32));
        call2(0x8016_9CD0, result.wrapping_add(0x450), platform::rel(0x807E_3E98u32));
        write_u32(result.wrapping_add(0x490) as usize, platform::rel(0x807F_7A80u32));
        call1(0x800D_2390, result.wrapping_add(0x490));
        write_u32(result.wrapping_add(0x490) as usize, platform::rel(0x807F_7A70u32));
        call5(0x802D_C9A0, result.wrapping_add(0x754), platform::rel(0x8064_D780u32), platform::rel(0x8060_1D10u32), 8, 0x11);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80740A20` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_80740a20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80740B30` (`d_basesNP`), 308 bytes.
pub unsafe fn step_through_800690c0_80740b30(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x3F8) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x8080_FC6Cu32), platform::rel(0x8080_FC54u32));
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x414, result_2);
    let chosen: u32;
    if field_4 & 1 != 0 {
        chosen = platform::rel(0x8080_FC78u32);
    } else {
        chosen = platform::rel(0x8080_FC6Cu32);
    }
    let result_3 = call2(0x8023_9E30, (this + 0x414) as u32, chosen);
    write_u32(stack + 8, result_3);
    call6(0x8016_9D90, (this + 0x450) as u32, (stack + 8) as u32, (this + 0x3F8) as u32, 0x20, 1, 0);
    call1(0x8006_4BF0, (this + 0x450) as u32);
    let result_6 = call2(0x8023_A0B0, (this + 0x414) as u32, platform::rel(0x8080_FC84u32));
    write_u32(stack, result_6);
    write_u32(stack + 4, result_3);
    call5(0x8016_50D0, (this + 0x418) as u32, (stack + 4) as u32, stack as u32, (this + 0x3F8) as u32, 0);
    write_u32(stack + 0xC, result_6);
    call4(0x8016_51F0, (this + 0x418) as u32, (this + 0x450) as u32, (stack + 0xC) as u32, 0);
    let global_3 = read_f32(platform::rel(0x807C_E08Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x450) as u32, (this + 0x418) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_E090usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x418) as u32, global_4);
    let result_11 = call1(0x8006_90E0, (this + 0x3F8) as u32);
    result_11
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80741FE0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80741fe0(this: usize) -> u32 {
    let object_450 = read_u32(this + 0x450) as usize;
    let method = read_u32(object_450 + 0x14) as usize;
    call1(method, (this + 0x450) as u32);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807420F0` (`d_basesNP`), 184 bytes.
pub unsafe fn step_through_802dca98_807420f0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call4(0x802D_CA98, (this + 0x754) as u32, platform::rel(0x8060_1D10u32), 8, 0x11);
        if ((this + 0x490) as u32) != 0 {
            if ((this + 0x490) as u32) != 0 {
                write_u32(this + 0x490, platform::rel(0x807F_7A80u32));
                call2(0x800D_2400, (this + 0x490) as u32, platform::rel(0x807F_7A80u32));
            }
        }
        call2(0x8016_9D20, (this + 0x450) as u32, 0xFFFF_FFFF);
        if ((this + 0x418) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x418) as u32, 0);
        }
        call2(0x8006_9060, (this + 0x3F8) as u32, 0xFFFF_FFFF);
        call2(0x8006_42B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807421B0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_807421b0() -> u32 {
    let result = call1(0x8016_28C0, 0x3F8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8080_FDE0u32));
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80742200` (`d_basesNP`), 120 bytes.
pub unsafe fn step_through_80742470_80742200(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3E0, field_4 & 0xF);
    write_u32(this + 0x3E4, (field_4 >> 4) & 0xF);
    write_u32(this + 0x3E8, (field_4 >> 8) & 0xF);
    write_u32(this + 0x3F0, (field_4 >> 12) & 0xF);
    write_u8(this + 0x348, (field_4 >> 31) as u8);
    call5(platform::rel(0x8074_2470usize), this as u32, field_4 & 0xF, (field_4 >> 12) & 0xF, (field_4 >> 8) & 0xF, (field_4 >> 4) & 0xF);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_14C8u32));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80742280` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_80742280(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807422B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807422b0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807422C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807422c0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807425E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807425e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807425F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807425f0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80742690` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80742690(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807426F0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_807426f0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8080_FEC0usize));
    let global_2 = read_u32(platform::rel(0x8080_FECCusize));
    let global_3 = read_u32(platform::rel(0x8080_FEC4usize));
    let global_4 = read_u32(platform::rel(0x8080_FEC8usize));
    let global_5 = read_u32(platform::rel(0x8080_FED0usize));
    let global_6 = read_u32(platform::rel(0x8080_FED4usize));
    let global_7 = read_u32(platform::rel(0x8080_FED8usize));
    let global_8 = read_u32(platform::rel(0x8080_FEDCusize));
    let global_9 = read_u32(platform::rel(0x8080_FEE0usize));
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
    method_call(platform::rel(0x8083_14C8u32), platform::rel(0x8080_FEE4u32), platform::rel(0x8080_FED8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_14C8usize), platform::rel(0x8080_FF08u32));
    write_u32(platform::rel(0x8083_14D4usize), local_20);
    write_u32(platform::rel(0x8083_14D8usize), local_24);
    write_u32(platform::rel(0x8083_14DCusize), local_28);
    write_u32(platform::rel(0x8083_14E0usize), local_14);
    write_u32(platform::rel(0x8083_14E4usize), local_18);
    write_u32(platform::rel(0x8083_14E8usize), local_1c);
    write_u32(platform::rel(0x8083_14ECusize), local_8);
    write_u32(platform::rel(0x8083_14F0usize), local_c);
    write_u32(platform::rel(0x8083_14F4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_14C8u32), platform::rel(0x8074_2800u32), platform::rel(0x8083_14B8u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80742860` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80742860(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807428F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807428f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80742A60` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_802dca98_80742a60(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x6F4), 0x8007_F810, 0xE4, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0x584), platform::rel(0x8069_48F0u32), 0x5C, 4);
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
/// - Address: `0x80742B10` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80742b10(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x28C) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x290) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8083_1504u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80743050` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80743050(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807430A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807430a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807430B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807430b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807430C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807430c0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807430D0` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_807429b0_807430d0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_0218usize));
    let global_2 = read_u32(platform::rel(0x8081_021Cusize));
    let global_3 = read_u32(platform::rel(0x8081_0220usize));
    let global_4 = read_u32(platform::rel(0x8081_0224usize));
    let global_5 = read_u32(platform::rel(0x8081_0228usize));
    let global_6 = read_u32(platform::rel(0x8081_022Cusize));
    let global_7 = read_u32(platform::rel(0x8081_0230usize));
    let global_8 = read_u32(platform::rel(0x8081_0234usize));
    let global_9 = read_u32(platform::rel(0x8081_0238usize));
    write_u32(stack, global);
    write_u32(stack + 4, global_2);
    write_u32(stack + 8, global_3);
    write_u32(stack + 0xC, global_4);
    write_u32(stack + 0x10, global_5);
    write_u32(stack + 0x14, global_6);
    write_u32(stack + 0x18, global_7);
    write_u32(stack + 0x1C, global_8);
    write_u32(stack + 0x20, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8074_29B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8081_0230u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8083_1504u32), platform::rel(0x8081_023Cu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1510usize), local_20);
    write_u32(platform::rel(0x8083_1514usize), local_24);
    write_u32(platform::rel(0x8083_1518usize), local_28);
    write_u32(platform::rel(0x8083_151Cusize), local_14);
    write_u32(platform::rel(0x8083_1520usize), local_18);
    write_u32(platform::rel(0x8083_1524usize), local_1c);
    write_u32(platform::rel(0x8083_1528usize), local_8);
    write_u32(platform::rel(0x8083_152Cusize), local_c);
    write_u32(platform::rel(0x8083_1530usize), local_10);
    write_u32(platform::rel(0x8083_1504usize), platform::rel(0x8081_0268u32));
    write_u32(platform::rel(0x8083_1534usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x8083_1504u32), platform::rel(0x8074_3260u32), platform::rel(0x8083_14F8u32), platform::rel(0x8081_0268u32), local_c, local_8, local_1c, local_18);
    result_3
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80743200` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_80743200(arg3: u32, arg4: u32) {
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
/// - Address: `0x807432C0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_807433a0_807432c0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8074_33A0usize), field_30);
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
/// - Address: `0x80743510` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80743510(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80743940` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80743af0_80743940(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8074_3AF0usize), this as u32);
    call1(platform::rel(0x8074_3A20usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807439A0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_807439a0(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    let object_5d0 = read_u32(this + 0x5D0) as usize;
    let method_2 = read_u32(object_5d0 + 0x10) as usize;
    call1(method_2, (this + 0x5D0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80743A00` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80743a00() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80743A10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80743a10() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80743B80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80743b80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80743B90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80743b90() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80743E30` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80743e30(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80743EC0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80743ec0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores to `+0x3E0`.
///
/// # Original (untabled)
/// - Address: `0x80743FB0` (`d_basesNP`), 16 bytes.
pub unsafe fn set_3e0_80743fb0(this: usize) {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3E0, field_4 & 0xF);
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80743FC0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80743fc0() -> u32 {
    1
}

/// Calls `0x80162D50`.
///
/// # Original (untabled)
/// - Address: `0x80743FD0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_80162d50_80743fd0(this: usize) -> u32 {
    let field_3e0 = read_u32(this + 0x3E0);
    let field_7f831ce8 = u32::from(read_u16(((field_3e0 << 1).wrapping_add(platform::rel(0x807C_E318u32))) as usize));
    let result = call2(0x8016_2D50, field_7f831ce8, 0);
    result
}

/// Calls `0x8019BC50`.
///
/// # Original (untabled)
/// - Address: `0x80743FF0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bc50_80743ff0() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BC50, global, 1);
    result
}

/// Calls `0x8019BD20`.
///
/// # Original (untabled)
/// - Address: `0x80744000` (`d_basesNP`), 16 bytes.
pub unsafe fn call_8019bd20_80744000() -> u32 {
    let global = read_u32(0x8042_A4A8);
    let result = call2(0x8019_BD20, global, 1);
    result
}

/// Writes fixed values, starting at `+0x15C`.
///
/// # Original (untabled)
/// - Address: `0x80744060` (`d_basesNP`), 24 bytes.
pub unsafe fn reset_15c_80744060(this: usize) {
    let pointer = read_u32(0x8042_9F10) as usize;
    write_u32(pointer + 0x15C, 1);
    write_u32(this + 0x360, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80744080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80744080() {
}

/// Calls `0x8001CD20`.
///
/// # Original (untabled)
/// - Address: `0x807442B0` (`d_basesNP`), 84 bytes.
pub unsafe fn call_8001cd20_807442b0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9D48) as usize;
    write_u8(pointer + 0xBCA, 1);
    let pointer_2 = read_u32(0x8042_9F10) as usize;
    write_u32(pointer_2 + 0x15C, 1);
    let result = call3(0x8001_CD20, this as u32, pointer_2 as u32, pointer as u32);
    write_u32(this + 0x360, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80744310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80744310() {
}

/// Calls the virtual method in slot `+0x8081048C`.
///
/// # Original (untabled)
/// - Address: `0x80744320` (`d_basesNP`), 480 bytes.
pub unsafe fn call_slot_8081048c_80744320(this: usize) {
    // A `switch` on the step word at `+0x360` (jump table `0x8081048C`).
    let actor = this as u32;
    let step = read_u32(this + 0x360);
    let global = read_u32(0x8042_9C94);
    let advance = || write_u32(this + 0x360, read_u32(this + 0x360).wrapping_add(1));
    match step {
        1 => {
            if call2(0x8005_CCD0, global, 2) != 0 {
                advance();
            }
        }
        2 => {
            if read_u32(this + 0x3E4) & 1 != 0 {
                write_u32(this + 0x360, step + 1);
            }
        }
        3 => {
            if call2(0x8005_CCD0, global, 3) != 0 {
                call2(0x8019_C250, read_u32(0x8042_A4A8), 0);
                write_u32(this + 0x3D0, 260);
                advance();
            }
        }
        4 | 6 | 8 => {
            let timer = read_u32(this + 0x3D0).wrapping_sub(1);
            write_u32(this + 0x3D0, timer);
            if timer as i32 > 0 {
                return;
            }
            if step == 4 {
                write_u8(read_u32(0x8042_A328) as usize + 0x44C, 1);
                call1(0x8001_CDB0, actor);
            } else if step == 8 {
                call2(0x8001_CE60, actor, 0);
            } else {
                let found = call1(0x8016_2D00, read_u32(this + 0x3D8));
                if found != 0 {
                    write_u32(found as usize + 0x380, 3);
                    let method = read_u32(read_u32(found as usize + 0x60) as usize + 0xD4);
                    call2(method as usize, found, 0x8035_8804);
                }
            }
            advance();
        }
        5 => {
            if read_u32(read_u32(0x8042_A328) as usize + 0x444) == 0 {
                write_u32(this + 0x3D0, 1);
                write_u32(this + 0x360, step + 1);
            }
        }
        7 => {
            if call2(0x8005_CCD0, global, 4) != 0 {
                write_u32(this + 0x3D0, 200);
                advance();
            }
        }
        9 => {
            call4(0x8010_2260, 3, 0, 0, 5);
        }
        _ => {}
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80744500` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80744500() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80744510` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_800671b0_80744510(arg3: u32, arg4: u32) {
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
/// - Address: `0x80744570` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_80744820_80744570() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_05F0usize));
    let global_2 = read_u32(platform::rel(0x8081_05F4usize));
    let global_3 = read_u32(platform::rel(0x8081_05F8usize));
    let global_4 = read_u32(platform::rel(0x8081_05FCusize));
    let global_5 = read_u32(platform::rel(0x8081_0600usize));
    let global_6 = read_u32(platform::rel(0x8081_0604usize));
    let global_7 = read_u32(platform::rel(0x8081_0608usize));
    let global_8 = read_u32(platform::rel(0x8081_060Cusize));
    let global_9 = read_u32(platform::rel(0x8081_0610usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x8074_4820usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x8081_0608u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8083_1584u32), platform::rel(0x8081_0638u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1590usize), local_44);
    write_u32(platform::rel(0x8083_1594usize), local_48);
    write_u32(platform::rel(0x8083_1598usize), local_4c);
    write_u32(platform::rel(0x8083_159Cusize), local_38);
    write_u32(platform::rel(0x8083_15A0usize), local_3c);
    write_u32(platform::rel(0x8083_15A4usize), local_40);
    write_u32(platform::rel(0x8083_15A8usize), local_2c);
    write_u32(platform::rel(0x8083_15ACusize), local_30);
    write_u32(platform::rel(0x8083_15B0usize), local_34);
    write_u32(platform::rel(0x8083_1584usize), platform::rel(0x8081_0690u32));
    write_u32(platform::rel(0x8083_15B4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1584u32), platform::rel(0x8074_47B0u32), platform::rel(0x8083_1578u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x8081_0614usize));
    let global_11 = read_u32(platform::rel(0x8081_0618usize));
    let global_12 = read_u32(platform::rel(0x8081_061Cusize));
    let global_13 = read_u32(platform::rel(0x8081_0620usize));
    let global_14 = read_u32(platform::rel(0x8081_0624usize));
    let global_15 = read_u32(platform::rel(0x8081_0628usize));
    let global_16 = read_u32(platform::rel(0x8081_062Cusize));
    let global_17 = read_u32(platform::rel(0x8081_0630usize));
    let global_18 = read_u32(platform::rel(0x8081_0634usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8074_4810usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8081_062Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8083_15C4u32), platform::rel(0x8081_0664u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_15D0usize), local_20);
    write_u32(platform::rel(0x8083_15D4usize), local_24);
    write_u32(platform::rel(0x8083_15D8usize), local_28);
    write_u32(platform::rel(0x8083_15DCusize), local_14);
    write_u32(platform::rel(0x8083_15E0usize), local_18);
    write_u32(platform::rel(0x8083_15E4usize), local_1c);
    write_u32(platform::rel(0x8083_15E8usize), local_8);
    write_u32(platform::rel(0x8083_15ECusize), local_c);
    write_u32(platform::rel(0x8083_15F0usize), local_10);
    write_u32(platform::rel(0x8083_15C4usize), platform::rel(0x8081_0690u32));
    write_u32(platform::rel(0x8083_15F4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_15C4u32), platform::rel(0x8074_47B0u32), platform::rel(0x8083_15B8u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80744830` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80744910_80744830(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8074_4910usize), field_30);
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
/// - Address: `0x80744A80` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80744a80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80744BB0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8016a960_80744bb0(arg3: u32) -> u32 {
    let global = read_u32(0x8042_AE10);
    call6(0x8016_A960, arg3.wrapping_add(0x128), 0x800, global, platform::rel(0x8081_0704u32), 0x20, 0);
    call1(platform::rel(0x8074_4CC0usize), arg3);
    call1(0x8016_A9B0, arg3.wrapping_add(0x128));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80744C10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80744c10() -> u32 {
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80744C20` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80744c20(this: usize) -> u32 {
    let object_144 = read_u32(this + 0x144) as usize;
    let method = read_u32(object_144 + 0x14) as usize;
    call1(method, (this + 0x144) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80744F30` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80166a70_80744f30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_6A70, arg3.wrapping_add(0x150), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x144), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x128), 0xFFFF_FFFF);
        call2(0x8006_C7F0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80744FF0` (`d_basesNP`), 92 bytes.
pub unsafe fn create_80744ff0() -> u32 {
    let result = call1(0x8016_28C0, 0x154);
    if result != 0 {
        call1(0x8006_C6D0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_0A58u32));
        call2(0x8006_9020, result.wrapping_add(0x128), platform::rel(0x8081_0A58u32));
        call1(0x8016_A2F0, result.wrapping_add(0x144));
    }
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80745050` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_8016a960_80745050(this: usize) -> u32 {
    let global = read_u32(0x8042_AE10);
    call6(0x8016_A960, (this + 0x128) as u32, 0x400, global, platform::rel(0x8081_0918u32), 0x20, 0);
    call1(platform::rel(0x8074_5270usize), this as u32);
    call1(0x8016_A9B0, (this + 0x128) as u32);
    let field_4 = read_u32(this + 4);
    let global_2 = read_u32(0x8042_9E24);
    if (((field_4 >> 8) & 0xF) as i32) >= 0 {
        if (((field_4 >> 8) & 0xF) as i32) <= (1u32 as i32) {
            let result_4 = call2(0x8008_9DE0, global_2, 0);
            let vtable = read_u32(result_4 as usize) as usize;
            let field_e4 = read_u32(result_4.wrapping_add(0xE4) as usize);
            let method = read_u32(vtable + 0x34) as usize;
            let field_148 = read_u32(this + 0x148);
            let result_5 = call3(method, result_4, field_e4, field_148);
            write_u8(this + 0x150, result_5 as u8);
            return 1;
        }
    }
    if (field_4 >> 8) & 0xF != 2 {
        return 1;
    }
    let result_6 = call2(0x8008_9DE0, global_2, 1);
    let vtable_2 = read_u32(result_6 as usize) as usize;
    let field_e4_2 = read_u32(result_6.wrapping_add(0xE4) as usize);
    let method_2 = read_u32(vtable_2 + 0x34) as usize;
    let field_148_2 = read_u32(this + 0x148);
    let result_7 = call3(method_2, result_6, field_e4_2, field_148_2);
    write_u8(this + 0x150, result_7 as u8);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80745130` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80745130() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80745140` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80745140() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80745150` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_8016a5d0_80745150(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_13c = read_u32(this + 0x13C);
    if field_13c != result {
        let object_144 = read_u32(this + 0x144) as usize;
        let method = read_u32(object_144 + 0x10) as usize;
        call1(method, (this + 0x144) as u32);
        call1(0x8016_A880, (this + 0x128) as u32);
    }
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807451B0` (`d_basesNP`), 188 bytes.
pub unsafe fn step_through_80089de0_807451b0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let global = read_u32(0x8042_9E24);
    if (((field_4 >> 8) & 0xF) as i32) >= 0 {
        if (((field_4 >> 8) & 0xF) as i32) <= (1u32 as i32) {
            let field_150 = u32::from(read_u8(this + 0x150));
            let chosen: u32;
            if field_150 != 0 {
                let result = call2(0x8008_9DE0, global, 0);
                if result != 0 {
                    let vtable = read_u32(result as usize) as usize;
                    let field_148 = read_u32(this + 0x148);
                    let method = read_u32(vtable + 0x3C) as usize;
                    let result_2 = call2(method, result, field_148);
                    return result_2;
                }
                chosen = result;
            } else {
                chosen = this as u32;
            }
            return chosen;
        }
    }
    if (field_4 >> 8) & 0xF != 2 {
        return this as u32;
    }
    let field_150_2 = u32::from(read_u8(this + 0x150));
    let chosen_2: u32;
    if field_150_2 != 0 {
        let result_3 = call2(0x8008_9DE0, global, 1);
        let chosen_3: u32;
        if result_3 != 0 {
            let vtable_2 = read_u32(result_3 as usize) as usize;
            let field_148_2 = read_u32(this + 0x148);
            let method_2 = read_u32(vtable_2 + 0x3C) as usize;
            let result_4 = call2(method_2, result_3, field_148_2);
            chosen_3 = result_4;
        } else {
            chosen_3 = result_3;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = this as u32;
    }
    chosen_2
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80746150` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_802dca98_80746150(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x474), 0x8007_F810, 0xE4, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x3F4), 0x8016_9D20, 0x40, 2);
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
/// - Address: `0x80746200` (`d_basesNP`), 104 bytes.
pub unsafe fn create_80746200() -> u32 {
    let result = call1(0x8016_28C0, 0x578);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_0BE0u32));
        let global = read_f32(platform::rel(0x807C_E3A8usize));
        write_u32(result.wrapping_add(0x3D0) as usize, 0xFFFF_FFFF);
        write_f32(result.wrapping_add(0x3D8) as usize, global);
        write_u32(result.wrapping_add(0x3DC) as usize, 0);
    }
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80746270` (`d_basesNP`), 68 bytes.
pub unsafe fn call_slot_18_80746270(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D0, field_4 & 0xF);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_1620u32));
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807462C0` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_80746400_807462c0(this: usize) -> u32 {
    let result = call1(platform::rel(0x8074_6400usize), this as u32);
    if result != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let result_2 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_2 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_3 = call2(method_2, result_2, platform::rel(0x8083_1620u32));
        if (0u32.wrapping_sub(result_3) | result_3) >> 31 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x10) as usize;
            call1(method_3, (this + 0x394) as u32);
            return 1;
        }
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_3 + 0x18) as usize;
        call2(method_4, (this + 0x394) as u32, platform::rel(0x8083_1660u32));
    } else {
        let object_394_4 = read_u32(this + 0x394) as usize;
        let method_5 = read_u32(object_394_4 + 0x28) as usize;
        let result_6 = call1(method_5, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_6 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_7 = call2(method_6, result_6, platform::rel(0x8083_1620u32));
        if (0u32.wrapping_sub(result_7) | result_7) >> 31 == 0 {
            let object_394_5 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_5 + 0x18) as usize;
            call2(method_7, (this + 0x394) as u32, platform::rel(0x8083_1620u32));
        }
    }
    let object_394_6 = read_u32(this + 0x394) as usize;
    let method_8 = read_u32(object_394_6 + 0x10) as usize;
    call1(method_8, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807463D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807463d0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807463E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807463e0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807463F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807463f0() -> u32 {
    1
}

/// Stores to `+0x3D8`.
///
/// # Original (untabled)
/// - Address: `0x807471E0` (`d_basesNP`), 16 bytes.
pub unsafe fn set_3d8_807471e0(this: usize) {
    let global = read_f32(platform::rel(0x807C_E3A8usize));
    write_f32(this + 0x3D8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807471F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807471f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80747200` (`d_basesNP`), 80 bytes.
pub unsafe fn do_nothing_80747200() {
}

/// Stores 2 fields, starting at `+0x3D8`.
///
/// # Original (untabled)
/// - Address: `0x80747210` (`d_basesNP`), 64 bytes.
pub unsafe fn copy_into_3d8_80747210(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_E3B0usize));
    let global_2 = read_f32(platform::rel(0x807C_E3B4usize));
    let pointer = read_u32(0x8042_9E00) as usize;
    let field_38 = read_f32(pointer + 0x38);
    write_f32(this + 0x3D8, field_38);
    write_u32(stack + 4, fctiwz((f64::from(global) / f64::from(global_2)) as f32));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0x3D4, local_c);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80747250` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80747250() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807472F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807472f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80747300` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80747300() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807473D0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_807473d0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80747430` (`d_basesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80747430() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_0CC0usize));
    let global_2 = read_u32(platform::rel(0x8081_0CC4usize));
    let global_3 = read_u32(platform::rel(0x8081_0CC8usize));
    let global_4 = read_u32(platform::rel(0x8081_0CCCusize));
    let global_5 = read_u32(platform::rel(0x8081_0CD0usize));
    let global_6 = read_u32(platform::rel(0x8081_0CD4usize));
    let global_7 = read_u32(platform::rel(0x8081_0CD8usize));
    let global_8 = read_u32(platform::rel(0x8081_0CDCusize));
    let global_9 = read_u32(platform::rel(0x8081_0CE0usize));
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
    method_call(platform::rel(0x8083_1620u32), platform::rel(0x8081_0D2Cu32), platform::rel(0x8081_0CD8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8083_1620usize), platform::rel(0x8081_0D84u32));
    write_u32(platform::rel(0x8083_162Cusize), local_68);
    write_u32(platform::rel(0x8083_1630usize), local_6c);
    write_u32(platform::rel(0x8083_1634usize), local_70);
    write_u32(platform::rel(0x8083_1638usize), local_5c);
    write_u32(platform::rel(0x8083_163Cusize), local_60);
    write_u32(platform::rel(0x8083_1640usize), local_64);
    write_u32(platform::rel(0x8083_1644usize), local_50);
    write_u32(platform::rel(0x8083_1648usize), local_54);
    write_u32(platform::rel(0x8083_164Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1620u32), platform::rel(0x8074_76B0u32), platform::rel(0x8083_1610u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x8081_0CE4usize));
    let global_11 = read_u32(platform::rel(0x8081_0CE8usize));
    let global_12 = read_u32(platform::rel(0x8081_0CECusize));
    let global_13 = read_u32(platform::rel(0x8081_0CF0usize));
    let global_14 = read_u32(platform::rel(0x8081_0CF4usize));
    let global_15 = read_u32(platform::rel(0x8081_0CF8usize));
    let global_16 = read_u32(platform::rel(0x8081_0CFCusize));
    let global_17 = read_u32(platform::rel(0x8081_0D00usize));
    let global_18 = read_u32(platform::rel(0x8081_0D04usize));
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
    method_call(platform::rel(0x8083_1660u32), platform::rel(0x8081_0D4Cu32), platform::rel(0x8081_0CFCu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8083_1660usize), platform::rel(0x8081_0D84u32));
    write_u32(platform::rel(0x8083_166Cusize), local_44);
    write_u32(platform::rel(0x8083_1670usize), local_48);
    write_u32(platform::rel(0x8083_1674usize), local_4c);
    write_u32(platform::rel(0x8083_1678usize), local_38);
    write_u32(platform::rel(0x8083_167Cusize), local_3c);
    write_u32(platform::rel(0x8083_1680usize), local_40);
    write_u32(platform::rel(0x8083_1684usize), local_2c);
    write_u32(platform::rel(0x8083_1688usize), local_30);
    write_u32(platform::rel(0x8083_168Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8083_1660u32), platform::rel(0x8074_76B0u32), platform::rel(0x8083_1650u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x8081_0D08usize));
    let global_20 = read_u32(platform::rel(0x8081_0D0Cusize));
    let global_21 = read_u32(platform::rel(0x8081_0D10usize));
    let global_22 = read_u32(platform::rel(0x8081_0D14usize));
    let global_23 = read_u32(platform::rel(0x8081_0D18usize));
    let global_24 = read_u32(platform::rel(0x8081_0D1Cusize));
    let global_25 = read_u32(platform::rel(0x8081_0D20usize));
    let global_26 = read_u32(platform::rel(0x8081_0D24usize));
    let global_27 = read_u32(platform::rel(0x8081_0D28usize));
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
    method_call(platform::rel(0x8083_16A0u32), platform::rel(0x8081_0D68u32), platform::rel(0x8081_0D20u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_16A0usize), platform::rel(0x8081_0D84u32));
    write_u32(platform::rel(0x8083_16ACusize), local_20);
    write_u32(platform::rel(0x8083_16B0usize), local_24);
    write_u32(platform::rel(0x8083_16B4usize), local_28);
    write_u32(platform::rel(0x8083_16B8usize), local_14);
    write_u32(platform::rel(0x8083_16BCusize), local_18);
    write_u32(platform::rel(0x8083_16C0usize), local_1c);
    write_u32(platform::rel(0x8083_16C4usize), global_19);
    write_u32(platform::rel(0x8083_16C8usize), local_c);
    write_u32(platform::rel(0x8083_16CCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8083_16A0u32), platform::rel(0x8074_76B0u32), platform::rel(0x8083_1690u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80747710` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80747710(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807477A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807477a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80747880` (`d_basesNP`), 92 bytes.
pub unsafe fn step_through_80747940_80747880(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3D4, field_4 & 0xF);
    if ((field_4 & 0xF) as i32) > 0 {
        call1(platform::rel(0x8074_7940usize), this as u32);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_16E0u32));
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x807478E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_807478e0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80747910` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80747910() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80747920` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80747920() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80747930` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80747930() -> u32 {
    1
}

/// Calls `0x80747AE0`.
///
/// # Original (untabled)
/// - Address: `0x80747C10` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80747ae0_80747c10(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8074_7AE0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80747C20` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80747c20() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80747CB0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80747cb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80747D10` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80747d10() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_0EA8usize));
    let global_2 = read_u32(platform::rel(0x8081_0EB4usize));
    let global_3 = read_u32(platform::rel(0x8081_0EACusize));
    let global_4 = read_u32(platform::rel(0x8081_0EB0usize));
    let global_5 = read_u32(platform::rel(0x8081_0EB8usize));
    let global_6 = read_u32(platform::rel(0x8081_0EBCusize));
    let global_7 = read_u32(platform::rel(0x8081_0EC0usize));
    let global_8 = read_u32(platform::rel(0x8081_0EC4usize));
    let global_9 = read_u32(platform::rel(0x8081_0EC8usize));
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
    method_call(platform::rel(0x8083_16E0u32), platform::rel(0x8081_0ECCu32), platform::rel(0x8081_0EC0u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_16E0usize), platform::rel(0x8081_0EE8u32));
    write_u32(platform::rel(0x8083_16ECusize), local_20);
    write_u32(platform::rel(0x8083_16F0usize), local_24);
    write_u32(platform::rel(0x8083_16F4usize), local_28);
    write_u32(platform::rel(0x8083_16F8usize), local_14);
    write_u32(platform::rel(0x8083_16FCusize), local_18);
    write_u32(platform::rel(0x8083_1700usize), local_1c);
    write_u32(platform::rel(0x8083_1704usize), local_8);
    write_u32(platform::rel(0x8083_1708usize), local_c);
    write_u32(platform::rel(0x8083_170Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_16E0u32), platform::rel(0x8074_7E20u32), platform::rel(0x8083_16D0u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80747E80` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80747e80(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80747F10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80747f10(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Writes fixed values, starting at `+0x394`.
///
/// # Original (untabled)
/// - Address: `0x80747FF0` (`d_basesNP`), 28 bytes.
pub unsafe fn reset_394_80747ff0(this: usize) -> u32 {
    write_u32(this + 0x394, platform::rel(0x8083_1710u32));
    write_u8(this + 0x398, 1);
    1
}

/// Calls `0x80064610`.
///
/// # Original (untabled)
/// - Address: `0x80748010` (`d_basesNP`), 140 bytes.
pub unsafe fn call_80064610_80748010(this: usize) -> u32 {
    let field_398 = u32::from(read_u8(this + 0x398));
    write_u8(this + 0x398, field_398.wrapping_sub(1) as u8);
    if field_398.wrapping_sub(1) & 0xFF == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let field_0 = read_u32(object_394);
        call5(0x8006_4610, 0x1C6, field_0, (this + 0xAC) as u32, 0, 0);
        let chosen: u32;
        if ((object_394 + 4) as u32) == platform::rel(0x8083_174Cu32) {
            chosen = platform::rel(0x8083_1710u32);
        } else {
            chosen = (object_394 + 4) as u32;
        }
        write_u32(this + 0x394, chosen);
        write_u8(this + 0x398, 0x90);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807480A0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_807480a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80748100` (`d_basesNP`), 88 bytes.
pub unsafe fn reset_0_80748100() -> u32 {
    write_u32(platform::rel(0x8083_1710usize), 0xB);
    write_u32(platform::rel(0x8083_1714usize), 0);
    write_u32(platform::rel(0x8083_1718usize), 3);
    write_u32(platform::rel(0x8083_171Cusize), 0xC);
    write_u32(platform::rel(0x8083_1720usize), 3);
    write_u32(platform::rel(0x8083_1724usize), 3);
    write_u32(platform::rel(0x8083_1728usize), 0);
    write_u32(platform::rel(0x8083_172Cusize), 0xC);
    write_u32(platform::rel(0x8083_1730usize), 0);
    write_u32(platform::rel(0x8083_1734usize), 0);
    write_u32(platform::rel(0x8083_1738usize), 3);
    write_u32(platform::rel(0x8083_173Cusize), 0xC);
    write_u32(platform::rel(0x8083_1740usize), 3);
    write_u32(platform::rel(0x8083_1744usize), 0);
    write_u32(platform::rel(0x8083_1748usize), 0);
    3
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80748160` (`d_basesNP`), 76 bytes.
pub unsafe fn create_80748160() -> u32 {
    let result = call1(0x8016_28C0, 0x3A8);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_100Cu32));
    }
    result
}

/// Calls `0x807481B0`.
///
/// # Original (untabled)
/// - Address: `0x80748260` (`d_basesNP`), 96 bytes.
pub unsafe fn call_807481b0_80748260(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_E498usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x394, field_ac);
    write_f32(this + 0x39C, field_b4);
    write_f32(this + 0x398, fsubs(f64::from(field_b0), f64::from(global)));
    write_u32(this + 0x3A0, platform::rel(0x8083_1750u32));
    write_u16(this + 0x3A4, 1);
    let method_call = platform::guest_fn!(platform::rel(0x8074_81B0usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, 0x200, platform::rel(0x8083_1750u32), field_b4, field_b0, field_ac);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807482F0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_807482f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_42B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80748350` (`d_basesNP`), 72 bytes.
pub unsafe fn reset_0_80748350() -> u32 {
    write_u32(platform::rel(0x8083_1750usize), 1);
    write_u32(platform::rel(0x8083_1754usize), 8);
    write_u32(platform::rel(0x8083_1758usize), 9);
    write_u32(platform::rel(0x8083_175Cusize), 8);
    write_u32(platform::rel(0x8083_1760usize), 9);
    write_u32(platform::rel(0x8083_1764usize), 1);
    write_u32(platform::rel(0x8083_1768usize), 9);
    write_u32(platform::rel(0x8083_176Cusize), 8);
    write_u32(platform::rel(0x8083_1770usize), 1);
    write_u32(platform::rel(0x8083_1774usize), 9);
    write_u32(platform::rel(0x8083_1778usize), 9);
    write_u32(platform::rel(0x8083_177Cusize), 1);
    platform::rel(0x8083_1750u32)
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807483A0` (`d_basesNP`), 88 bytes.
pub unsafe fn create_807483a0() -> u32 {
    let result = call1(0x8016_28C0, 0x3A0);
    if result != 0 {
        call1(0x8006_4110, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_10ECu32));
        write_u32(result.wrapping_add(0x398) as usize, 0);
        write_u16(result.wrapping_add(0x39C) as usize, 0);
    }
    result
}

/// Stores 8 fields, starting at `+0x394`.
///
/// # Original (untabled)
/// - Address: `0x80748400` (`d_basesNP`), 88 bytes.
pub unsafe fn copy_into_394_80748400(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let global = read_f32(platform::rel(0x807C_E4A0usize));
    let global_2 = read_f32(platform::rel(0x807C_E4A4usize));
    let global_3 = read_f32(0x8042_BB08);
    let global_4 = read_f32(0x8042_BB0C);
    write_u32(this + 0x394, field_4 & 0xF);
    write_u16(this + 0x39E, (((field_4 >> 4) & 0xF).wrapping_mul(0x3C)) as u16);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global);
    write_f32(this + 0x31C, global);
    write_f32(this + 0x328, global_3);
    write_f32(this + 0x32C, global_4);
    1
}

/// Calls `0x807484C0`.
///
/// # Original (untabled)
/// - Address: `0x80748460` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_807484c0_80748460(arg3: u32) -> u32 {
    call1(platform::rel(0x8074_84C0usize), arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80748490` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80748490() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x807484A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_807484a0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807484B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807484b0() -> u32 {
    1
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x807488A0` (`d_basesNP`), 76 bytes.
pub unsafe fn create_807488a0() -> u32 {
    let result = call1(0x8016_28C0, 0x3F0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x8081_11D0u32));
    }
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x807488F0` (`d_basesNP`), 120 bytes.
pub unsafe fn call_slot_18_807488f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x3E0, field_b0);
    write_u8(this + 0x3EA, (field_4 & 0xF) as u8);
    write_u32(this + 0x3E4, (field_4 >> 4) & 0xF);
    write_u8(this + 0x3EB, ((field_4 >> 8) & 0xFF) as u8);
    write_u8(this + 0x3EC, ((field_4 >> 16) & 3) as u8);
    write_u8(this + 0x3ED, ((field_4 >> 20) & 3) as u8);
    if (field_4 >> 4) & 0xF == 0 {
        write_u32(this + 0x3E4, 1);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call5(method, (this + 0x394) as u32, platform::rel(0x8083_1790u32), (field_4 >> 8) & 0xFF, (field_4 >> 4) & 0xF, field_4 & 0xF);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80748970` (`d_basesNP`), 72 bytes.
pub unsafe fn step_through_807489c0_80748970(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x8074_89C0usize), this as u32);
    1
}

/// Writes fixed values, starting at `+0x3E8`.
///
/// # Original (untabled)
/// - Address: `0x80748D30` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_3e8_80748d30(this: usize) {
    write_u16(this + 0x3E8, 0x1F);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80748D40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80748d40() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80748E90` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80748e90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80748EF0` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80748ef0() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x8081_12B0usize));
    let global_2 = read_u32(platform::rel(0x8081_12BCusize));
    let global_3 = read_u32(platform::rel(0x8081_12B4usize));
    let global_4 = read_u32(platform::rel(0x8081_12B8usize));
    let global_5 = read_u32(platform::rel(0x8081_12C0usize));
    let global_6 = read_u32(platform::rel(0x8081_12C4usize));
    let global_7 = read_u32(platform::rel(0x8081_12C8usize));
    let global_8 = read_u32(platform::rel(0x8081_12CCusize));
    let global_9 = read_u32(platform::rel(0x8081_12D0usize));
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
    method_call(platform::rel(0x8083_1790u32), platform::rel(0x8081_12D4u32), platform::rel(0x8081_12C8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8083_1790usize), platform::rel(0x8081_12F4u32));
    write_u32(platform::rel(0x8083_179Cusize), local_20);
    write_u32(platform::rel(0x8083_17A0usize), local_24);
    write_u32(platform::rel(0x8083_17A4usize), local_28);
    write_u32(platform::rel(0x8083_17A8usize), local_14);
    write_u32(platform::rel(0x8083_17ACusize), local_18);
    write_u32(platform::rel(0x8083_17B0usize), local_1c);
    write_u32(platform::rel(0x8083_17B4usize), local_8);
    write_u32(platform::rel(0x8083_17B8usize), local_c);
    write_u32(platform::rel(0x8083_17BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8083_1790u32), platform::rel(0x8074_9000u32), platform::rel(0x8083_1780u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80749060` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80749060(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x807490F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_807490f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x807491D0` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_80749510_807491d0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3EC, 0xFFFF_FFFF);
    write_u32(this + 0x3F0, 0xFFFF_FFFF);
    write_u32(this + 0x3F4, 0xFFFF_FFFF);
    write_u32(this + 0x3F8, 0xFFFF_FFFF);
    write_u32(this + 0x3FC, 0xFFFF_FFFF);
    write_u32(this + 0x404, (field_4 >> 4) & 0xF);
    if (((field_4 >> 4) & 0xF) as i32) > 0 {
        call2(platform::rel(0x8074_9510usize), this as u32, 0xFFFF_FFFF);
    }
    let field_4_2 = read_u32(this + 4);
    write_u32(this + 0x400, field_4_2 & 1);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8083_17D0u32));
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80749280` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80749280() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80749290` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80749290() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x807492A0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_807492a0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80749350` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_800b2ee0_80749350(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_2EE0, 5);
    let method_call = platform::guest_fn!(0x800B_30E0, fn(u32) -> f32);
    let result_2 = method_call(result);
    let field_4 = read_u32(arg4 + 4);
    if (field_4 >> 8) & 1 == 0 {
        let field_4_2 = read_f32(arg5 + 4);
        if !(field_4_2 < result_2) {
            let global = read_f32(platform::rel(0x807C_E520usize));
            write_f32(this + 4, fsubs(f64::from(result_2), f64::from(global)));
            write_u32(stack + 4, result.wrapping_sub(3) ^ 0x8000_0000);
            let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E530usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E530usize) + 4)));
            let pointer = read_u32(0x8042_9E00) as usize;
            write_u32(stack, 0x4330_0000);
            let field_40 = read_f32(pointer + 0x40);
            let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
            let field_38 = read_f32(pointer + 0x38);
            let global_3 = read_f32(platform::rel(0x807C_E528usize));
            let global_4 = read_f32(platform::rel(0x807C_E524usize));
            let field_4_3 = read_f32(this + 4);
            let global_5 = read_f32(platform::rel(0x807C_E52Cusize));
            write_f32(this + 8, global_5);
            write_f32(this, fadds(f64::from(global_4), f64::from(fadds(f64::from(field_38), f64::from(field_40)))));
            write_f32(this + 4, fadds(f64::from(field_4_3), f64::from((f64::from(global_3) * f64::from(fsubs(local_8, global_2))) as f32)));
            return pointer as u32;
        }
    }
    let global_6 = read_f32(platform::rel(0x807C_E520usize));
    write_f32(this + 4, fadds(f64::from(global_6), f64::from(result_2)));
    write_u32(stack + 4, result.wrapping_sub(3) ^ 0x8000_0000);
    let global_7 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E530usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E530usize) + 4)));
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    write_u32(stack, 0x4330_0000);
    let field_40_2 = read_f32(pointer_2 + 0x40);
    let local_8_2 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let field_38_2 = read_f32(pointer_2 + 0x38);
    let global_8 = read_f32(platform::rel(0x807C_E528usize));
    let global_9 = read_f32(platform::rel(0x807C_E524usize));
    let field_4_4 = read_f32(this + 4);
    let global_10 = read_f32(platform::rel(0x807C_E52Cusize));
    write_f32(this + 8, global_10);
    write_f32(this, fadds(f64::from(global_9), f64::from(fadds(f64::from(field_38_2), f64::from(field_40_2)))));
    write_f32(this + 4, fadds(f64::from(field_4_4), f64::from((f64::from(global_8) * f64::from(fsubs(local_8_2, global_7))) as f32)));
    pointer_2 as u32
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80749430` (`d_basesNP`), 216 bytes.
pub unsafe fn step_through_800b2ee0_80749430(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x800B_2EE0, 5);
    let method_call = platform::guest_fn!(0x800B_30C0, fn(u32) -> f32);
    let result_2 = method_call(result);
    let field_0 = read_f32(arg5);
    if field_0 >= result_2 {
        let global = read_f32(platform::rel(0x807C_E520usize));
        write_f32(this, fsubs(f64::from(result_2), f64::from(global)));
    } else {
        let global_2 = read_f32(platform::rel(0x807C_E520usize));
        write_f32(this, fadds(f64::from(global_2), f64::from(result_2)));
    }
    write_u32(stack + 4, result.wrapping_sub(3) ^ 0x8000_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_E530usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_E530usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let pointer = read_u32(0x8042_9E00) as usize;
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_4 = read_f32(platform::rel(0x807C_E538usize));
    let field_3c = read_f32(pointer + 0x3C);
    let global_5 = read_f32(platform::rel(0x807C_E524usize));
    let field_0_2 = read_f32(this);
    let global_6 = read_f32(platform::rel(0x807C_E52Cusize));
    write_f32(this + 8, global_6);
    write_f32(this + 4, fadds(f64::from(global_5), f64::from(field_3c)));
    write_f32(this, fadds(f64::from(field_0_2), f64::from((f64::from(global_4) * f64::from(fsubs(local_8, global_3))) as f32)));
    pointer as u32
}

/// Calls `0x807496E0`.
///
/// # Original (untabled)
/// - Address: `0x80749F40` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_807496e0_80749f40(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8074_96E0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80749F50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80749f50() {
}
