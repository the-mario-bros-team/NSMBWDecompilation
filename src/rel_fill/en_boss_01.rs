//! `d_en_bossNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C182B0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c18390_80c182b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C1_8390usize), field_30);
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
/// - Address: `0x80C18500` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c18500(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C187A0` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_800df180_80c187a0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C5_F180u32), platform::rel(0x80C5_F170u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_F180u32));
    write_u32(stack + 0x24, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x24) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_F188u32));
    write_u32(stack + 0x1C, result_5);
    write_u32(stack + 0x20, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x20) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C5_F190u32));
    write_u32(this + 0x6A8, result_7);
    write_u32(stack + 0x14, result_7);
    write_u32(stack + 0x18, result_2);
    call6(0x8016_6830, (this + 0x6AC) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0, 1);
    let field_6a8 = read_u32(this + 0x6A8);
    write_u32(stack + 0x28, field_6a8);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, (stack + 0x28) as u32, 0, 0);
    let result_10 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C5_F1A0u32));
    write_u32(stack + 0xC, result_10);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_14 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_F1A8u32));
    write_u32(stack + 8, result_14);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_17 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_F1B4u32));
    write_u32(stack, result_17);
    write_u32(stack + 4, result_14);
    let result_18 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_18
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C189C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c189c0() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C189E0` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c189e0(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7A20usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_7A34usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    result_12
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C18B20` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c18b20(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7A38usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_7A3Cusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x6D8) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x6D8) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x6D8) as u32, 0);
    result_12
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C18C60` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c18c60(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C18C70` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c18c70(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C18C80` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c18c80(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg4.wrapping_add(0x604));
    call3(0x8016_8180, arg4.wrapping_add(0x604), 0x11, stack as u32);
    let result_3 = call2(0x8016_F130, stack as u32, arg3);
    result_3
}

/// Stores 4 fields, starting at `+0x168`.
///
/// # Original (untabled)
/// - Address: `0x80C18CE0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn copy_into_168_80c18ce0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let object_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80C5_7A00usize));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack, 0x4330_0000);
    let global_2 = read_f32(platform::rel(0x80C5_7A04usize));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_3 = read_f32(platform::rel(0x80C5_7A08usize));
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7A40usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7A40usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0x168, global);
    let global_5 = read_f32(platform::rel(0x80C5_79FCusize));
    write_f32(this + 0x16C, global_2);
    write_f32(this + 0x170, global_3);
    write_f32(this + 0x164, (f64::from(fsubs(local_8, global_4)) * f64::from(global_5)) as f32);
    global_5
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C18DD0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c18dd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C5_F1C4u32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C18FC0` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_801690e0_80c18fc0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7A4Cusize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x644) as u32, global);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x24) as usize;
        let result_2 = call3(method, (this + 0x544) as u32, 0x508, 0);
        chosen = result_2;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_7A50usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_3 = method_call((this + 0x644) as u32, global_2);
        let chosen_2: u32;
        if result_3 != 0 {
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_2 = read_u32(object_544_2 + 0x24) as usize;
            let result_4 = call3(method_2, (this + 0x544) as u32, 0x568, 0);
            chosen_2 = result_4;
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_7A54usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_5 = method_call((this + 0x644) as u32, global_3);
            let chosen_3: u32;
            if result_5 != 0 {
                let object_544_3 = read_u32(this + 0x544) as usize;
                let method_3 = read_u32(object_544_3 + 0x24) as usize;
                let result_6 = call3(method_3, (this + 0x544) as u32, 0x568, 0);
                chosen_3 = result_6;
            } else {
                let global_4 = read_f32(platform::rel(0x80C5_7A58usize));
                let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                let result_7 = method_call((this + 0x644) as u32, global_4);
                let chosen_4: u32;
                if result_7 != 0 {
                    let object_544_4 = read_u32(this + 0x544) as usize;
                    let method_4 = read_u32(object_544_4 + 0x24) as usize;
                    let result_8 = call3(method_4, (this + 0x544) as u32, 0x508, 0);
                    chosen_4 = result_8;
                } else {
                    chosen_4 = result_7;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C190D0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn call_80064680_80c190d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_764 = read_u32(this + 0x764);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(0x106, this as u32, field_764 | 0x210, stack as u32, 0, 0, field_b0, field_ac);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19140` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80162d00_80c19140(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result = call1(0x8016_2D00, field_770);
        chosen = result;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let object_60 = read_u32(chosen.wrapping_add(0x60) as usize) as usize;
        let method = read_u32(object_60 + 0x11C) as usize;
        let result_2 = call1(method, chosen);
        chosen_2 = result_2;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C19190` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c19190() -> f32 {
    let global = read_f32(platform::rel(0x80C5_79DCusize));
    global
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C19230` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_8006d090_80c19230(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7A5Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let global_3 = read_f32(platform::rel(0x80C5_7A24usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global_3);
    write_f32(this + 0x170, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_78F4u32), platform::rel(0x80C5_78E8u32), platform::rel(0x80C5_7900u32), global, global_2);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C19270` (`d_en_bossNP`), 56 bytes.
pub unsafe fn call_8006d090_80c19270(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7A24usize));
    let global_2 = read_f32(platform::rel(0x80C5_7A1Cusize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    write_f32(this + 0x16C, global);
    write_f32(this + 0x170, global);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_7918u32), platform::rel(0x80C5_790Cu32), platform::rel(0x80C5_7930u32), global_2);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C192B0` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c192b0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    let chosen_3: u32;
    if chosen != 0 {
        chosen_3 = 0x28;
    } else {
        chosen_3 = 0x14;
    }
    chosen_3
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C19330` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c19330() -> u32 {
    0
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C19340` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c19340() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7A0Cusize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C19350` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c19350(this: usize) {
    let global = read_f32(platform::rel(0x80C5_7A10usize));
    write_f32(this + 0xACC, global);
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C19370` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c19370(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C5_79ECusize));
    let global_2 = read_f32(platform::rel(0x80C5_79F0usize));
    let global_3 = read_f32(platform::rel(0x80C5_79F4usize));
    write_f32(this, global);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global_3);
    global_2
}

/// Returns 20.
///
/// # Original (untabled)
/// - Address: `0x80C193A0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_20_80c193a0() -> u32 {
    0x14
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x80C193B0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_8192_80c193b0() -> u32 {
    0x2000
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C193C0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c193c0(this: usize) -> f32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    let chosen_3: f32;
    if chosen != 0 {
        let global = read_f32(platform::rel(0x80C5_79CCusize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_79D0usize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19460` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c19460(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x28) as usize;
        let result_2 = call3(method_2, (this + 0x544) as u32, 0x55F, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544_2 + 0x28) as usize;
        let result_3 = call3(method_3, (this + 0x544) as u32, 0x55E, 0);
        chosen = result_3;
    }
    chosen
}

/// Calls `0x800AC7A0`.
///
/// # Original (untabled)
/// - Address: `0x80C195A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac7a0_80c195a0(arg3: u32) -> u32 {
    let result = call1(0x800A_C7A0, arg3);
    result
}

/// Calls `0x800AC840`.
///
/// # Original (untabled)
/// - Address: `0x80C195B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac840_80c195b0(arg3: u32) -> u32 {
    let result = call1(0x800A_C840, arg3);
    result
}

/// Runs 17 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C195C0` (`d_en_bossNP`), 484 bytes.
pub unsafe fn step_through_8006cde0_80c195c0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result_5 = call1(0x8016_2D00, field_770);
        chosen = result_5;
    }
    if chosen == 0 {
        write_u32(this + 0x360, 2);
    }
    let field_360 = read_u32(this + 0x360);
    if field_360 != 1 {
        if field_360 == 2 {
            let result_6 = call1(0x8016_9020, (this + 0x644) as u32);
            if result_6 != 0 {
                let field_798 = read_u32(this + 0x798);
                write_u32(this + 0x798, field_798.wrapping_sub(1));
                if (field_798.wrapping_sub(1) as i32) > 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60 + 0xD4) as usize;
                    call2(method_2, this as u32, 0x8035_82C4);
                } else {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_3 = read_u32(object_60_2 + 0xD4) as usize;
                    call2(method_3, this as u32, 0x8035_8384);
                }
            }
            return;
        }
    } else {
        call2(0x800A_A6A0, this as u32, chosen);
        let result_10 = call1(0x800A_B700, this as u32);
        if result_10 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            write_u8(chosen.wrapping_add(0x348) as usize, field_348 as u8);
            call1(platform::rel(0x80C1_9560usize), this as u32);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_4 = read_u32(object_60_3 + 0x4EC) as usize;
            call1(method_4, this as u32);
            let object_60_4 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_4 + 0x4E8) as usize;
            call1(method_5, this as u32);
            let object_60_5 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_5 + 0x58C) as usize;
            call1(method_6, this as u32);
            write_u32(this + 0x770, 0);
            let object_758 = read_u32(this + 0x758) as usize;
            let field_10 = read_u32(object_758 + 0x10);
            if field_10 != 0 {
                let global_2 = read_f32(platform::rel(0x80C5_7A1Cusize));
                let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
                method_call((this + 0x67C) as u32, 1, global_2);
            }
            write_u32(this + 0x360, 2);
        } else {
            let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
            let result_16 = method_call((this + 0x644) as u32);
            let global_3 = read_f32(platform::rel(0x80C5_7A68usize));
            if result_16 <= global_3 {
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_7 = read_u32(object_60_6 + 0x578) as usize;
                call1(method_7, this as u32);
                return;
            }
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C197B0` (`d_en_bossNP`), 52 bytes.
pub unsafe fn step_through_800ac470_80c197b0(arg3: u32) -> u32 {
    call1(0x800A_C470, arg3);
    let result_2 = call1(platform::rel(0x80C1_94E0usize), arg3);
    result_2
}

/// Calls `0x800AC550`.
///
/// # Original (untabled)
/// - Address: `0x80C197F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac550_80c197f0(arg3: u32) -> u32 {
    let result = call1(0x800A_C550, arg3);
    result
}

/// Calls `0x800AC560`.
///
/// # Original (untabled)
/// - Address: `0x80C19800` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac560_80c19800(arg3: u32) -> u32 {
    let result = call1(0x800A_C560, arg3);
    result
}

/// Calls `0x80096240`.
///
/// # Original (untabled)
/// - Address: `0x80C19810` (`d_en_bossNP`), 132 bytes.
pub unsafe fn call_80096240_80c19810(this: usize) -> u32 {
    // The adapter has already spilled the incoming r31 at r1+0x1C.
    let saved = platform::GuestLocal::at_frame_unwritten(0x1C, [0u32; 1]);
    call_80096240_80c19810_with_r31(this, read_u32(saved.as_ptr() as usize))
}

/// The indexed load at r1+8 can select the saved r31 at r1+0x1c.
///
/// # Safety
/// The actor and guest frame must be valid as for [`call_80096240_80c19810`].
pub unsafe fn call_80096240_80c19810_with_r31(this: usize, r31: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(stack + 0x14, r31);
    let field_120 = read_u32(this + 0x120);
    write_u16(this + 0x500, 0x168);
    write_u32(this + 0x120, field_120 & 0xFFFF_FDFF);
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global = read_f32(platform::rel(0x80C5_7A70usize));
    let global_2 = read_f32(platform::rel(0x80C5_79E4usize));
    write_f32(stack, global_2);
    write_u8(this + 0x348, result as u8);
    write_f32(stack + 4, -global_2);
    let local_8 = read_f32(((stack as u32).wrapping_add(result.rotate_left(2) & 0x3FC)) as usize);
    write_f32(this + 0x11C, global);
    write_f32(this + 0xF4, local_8);
    write_u32(this + 0x360, 1);
    result
}

/// Stores to `+0x120`.
///
/// # Original (untabled)
/// - Address: `0x80C198A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn set_120_80c198a0(this: usize) {
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x200);
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80C19A50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_28_80c19a50(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x560, 0);
    result
}

/// Stores 3 fields, starting at `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C19A70` (`d_en_bossNP`), 88 bytes.
pub unsafe fn copy_into_f4_80c19a70(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let field_e8 = read_f32(this + 0xE8);
    write_u32(stack + 4, 0x28u32 ^ 0x8000_0000);
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    write_u32(stack, 0x4330_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7A40usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7A40usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xF4, global);
    write_u16(this + 0x104, 0);
    write_f32(this + 0x11C, (f64::from(field_e8.abs()) / f64::from(fsubs(local_8, global_2))) as f32);
    global_2 as f32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C19AD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c19ad0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19AE0` (`d_en_bossNP`), 424 bytes.
pub unsafe fn step_through_8006cd90_80c19ae0(this: usize) -> u32 {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
        if result_4 == 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60 + 0x564) as usize;
            call1(method, this as u32);
        }
    }
    let result_7 = call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    if result_7 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x24) as usize;
        call3(method_2, (this + 0x544) as u32, 0x561, 0);
        let field_e8 = read_f32(this + 0xE8);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        write_f32(this + 0xE8, -field_e8);
    }
    call2(platform::rel(0x80C1_8E40usize), this as u32, 0);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x570) as usize;
    call1(method_3, this as u32);
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    write_u16(this + 0xAC0, field_ac0.wrapping_sub(0x60) as u16);
    if ((field_ac0.wrapping_sub(0x60) as i16 as u32) as i32) < (0xE00u32 as i32) {
        write_u16(this + 0xAC0, 0xE00);
    }
    let field_e8_2 = read_f32(this + 0xE8);
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_ac0_2 = read_u16(this + 0xAC0) as i16 as u32;
    let global_2 = read_f32(platform::rel(0x80C5_79E8usize));
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0_2) as u16);
    let chosen: u32;
    if field_e8_2.abs() < global_2 {
        let global_3 = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xE8, global_3);
        let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
        let result_11 = method_call(this as u32, (this + 0xAC) as u32, field_e8_2.abs());
        write_u8(this + 0x348, result_11 as u8);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x520) as usize;
        let result_12 = call1(method_4, this as u32);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_12)) as u16);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0xD4) as usize;
        let result_13 = call3(method_5, this as u32, 0x8035_85C4, 0x8042_C1A0);
        chosen = result_13;
    } else {
        chosen = platform::rel(0x80C5_79ACu32);
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19C90` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800ab870_80c19c90(this: usize) -> u32 {
    call1(0x800A_B870, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_2 = call3(method, (this + 0x544) as u32, 0x499, 0);
    result_2
}

/// Calls `0x800AB910`.
///
/// # Original (untabled)
/// - Address: `0x80C19CE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ab910_80c19ce0(arg3: u32) -> u32 {
    let result = call1(0x800A_B910, arg3);
    result
}

/// Calls `0x800AB920`.
///
/// # Original (untabled)
/// - Address: `0x80C19CF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ab920_80c19cf0(arg3: u32) -> u32 {
    let result = call1(0x800A_B920, arg3);
    result
}

/// Calls `0x800AB9F0`.
///
/// # Original (untabled)
/// - Address: `0x80C19D00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ab9f0_80c19d00(arg3: u32) -> u32 {
    let result = call1(0x800A_B9F0, arg3);
    result
}

/// Calls `0x800ABB80`.
///
/// # Original (untabled)
/// - Address: `0x80C19D10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abb80_80c19d10(arg3: u32) -> u32 {
    let result = call1(0x800A_BB80, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19D20` (`d_en_bossNP`), 196 bytes.
pub unsafe fn step_through_8006cde0_80c19d20(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    call1(0x800A_A150, this as u32);
    call2(0x800A_A620, this as u32, 0x400);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let chosen: u32;
    if field_ec >= global {
        let method_call = platform::guest_fn!(0x8006_DB30, fn(u32, f32) -> u32);
        let result_7 = method_call((this + 0x1EC) as u32, field_ec);
        chosen = result_7;
    } else {
        let method_call = platform::guest_fn!(0x8007_2BC0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x1EC) as u32, field_ec);
        chosen = result_8;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let result_9 = call2(method_3, this as u32, 0x8035_8244);
        chosen_2 = result_9;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19DF0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn step_through_800abc30_80c19df0(this: usize) -> u32 {
    call1(0x800A_BC30, this as u32);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_2 = call3(method, (this + 0x544) as u32, 0x499, 0);
    result_2
}

/// Calls `0x800ABCD0`.
///
/// # Original (untabled)
/// - Address: `0x80C19E40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abcd0_80c19e40(arg3: u32) -> u32 {
    let result = call1(0x800A_BCD0, arg3);
    result
}

/// Calls `0x800ABCE0`.
///
/// # Original (untabled)
/// - Address: `0x80C19E50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abce0_80c19e50(arg3: u32) -> u32 {
    let result = call1(0x800A_BCE0, arg3);
    result
}

/// Calls `0x800ABDB0`.
///
/// # Original (untabled)
/// - Address: `0x80C19E60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abdb0_80c19e60(arg3: u32) -> u32 {
    let result = call1(0x800A_BDB0, arg3);
    result
}

/// Calls `0x800ABF20`.
///
/// # Original (untabled)
/// - Address: `0x80C19E70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800abf20_80c19e70(arg3: u32) -> u32 {
    let result = call1(0x800A_BF20, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C19E80` (`d_en_bossNP`), 196 bytes.
pub unsafe fn step_through_8006cde0_80c19e80(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x52C) as usize;
    call1(method_2, this as u32);
    call1(0x800A_A150, this as u32);
    call2(0x800A_A620, this as u32, 0x400);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let chosen: u32;
    if field_ec >= global {
        let method_call = platform::guest_fn!(0x8006_DB30, fn(u32, f32) -> u32);
        let result_7 = method_call((this + 0x1EC) as u32, field_ec);
        chosen = result_7;
    } else {
        let method_call = platform::guest_fn!(0x8007_2BC0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x1EC) as u32, field_ec);
        chosen = result_8;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        let result_9 = call2(method_3, this as u32, 0x8035_8244);
        chosen_2 = result_9;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A040` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a040() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A050` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8006cde0_80c1a050(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_7A74usize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_E3BCu32), global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A150` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a150() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A160` (`d_en_bossNP`), 196 bytes.
pub unsafe fn step_through_8006cde0_80c1a160(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x5DC) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x57C) as usize;
    call1(method_3, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x800A_A400, this as u32);
    let result_7 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_7 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
    let result_8 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_8 != 0 {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0xD4) as usize;
        let result_9 = call2(method_4, this as u32, platform::rel(0x80C6_E2FCu32));
        chosen = result_9;
    } else {
        chosen = result_8;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A230` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c1a230(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_8 = read_u32(object_760 + 8);
    let chosen: u32;
    if field_8 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_8);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_7A18usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, global_2);
        chosen = result_4;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A2B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a2b0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A2C0` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_8006cde0_80c1a2c0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x800A_A400, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A3D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a3d0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A540` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_8023a0b0_80c1a540(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_760 = read_u32(this + 0x760) as usize;
    let field_10 = read_u32(object_760 + 0x10);
    let chosen: u32;
    if field_10 != 0 {
        let result = call2(0x8023_A0B0, (this + 0x600) as u32, field_10);
        write_u32(stack, result);
        call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
        let global_2 = read_f32(platform::rel(0x80C5_7A18usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        let result_4 = method_call((this + 0x644) as u32, global_2);
        chosen = result_4;
    } else {
        chosen = this as u32;
    }
    let global_3 = read_f32(platform::rel(0x80C5_7A7Cusize));
    write_f32(this + 0x114, global_3);
    chosen
}

/// Writes fixed values, starting at `+0x792`.
///
/// # Original (untabled)
/// - Address: `0x80C1A5D0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_792_80c1a5d0(this: usize) {
    write_u16(this + 0x792, 0);
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A5E0` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_8006cde0_80c1a5e0(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x800A_A400, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A760` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a760() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A770` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8006cde0_80c1a770(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80C6_E3FCu32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A810` (`d_en_bossNP`), 320 bytes.
pub unsafe fn step_through_8023a0b0_80c1a810(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_F1E4u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_7A18usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C5_F1E4u32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_7A18usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_7A1Cusize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C5_7A18usize));
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x569, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let global_7 = read_f32(platform::rel(0x80C5_7A84usize));
    write_f32(this + 0xB4, global_7);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1A950` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1a950() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1A960` (`d_en_bossNP`), 412 bytes.
pub unsafe fn step_through_8006cde0_80c1a960(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x59C) as usize;
    call1(method_3, this as u32);
    let global = read_f32(platform::rel(0x80C5_7A88usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_6 = method_call((this + 0x644) as u32, global);
    if result_6 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_7A18usize));
        let method_4 = read_u32(object_60_2 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_4, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_5 = read_u32(object_544 + 0x24) as usize;
        call3(method_5, (this + 0x544) as u32, 0x56A, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_7A8Cusize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_3);
        if result_9 != 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_7A18usize));
            let method_6 = read_u32(object_60_3 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_7 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_7, (this + 0x544) as u32, 0x56B, 0);
        }
    }
    let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_12 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global_5);
    }
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_2: u32;
            if field_500 == 0 {
                let pointer = read_u32(0x8042_9D40) as usize;
                let object_18 = read_u32(pointer + 0x18) as usize;
                if (object_18 as u32) != 0 {
                    let field_3e4 = read_u32(object_18 + 0x3E4);
                    write_u32(object_18 + 0x3E4, field_3e4 | 1);
                }
                chosen_2 = object_18 as u32;
            } else {
                chosen_2 = result_12;
            }
            return chosen_2;
        }
        chosen = result_12;
    } else {
        let result_13 = call1(0x8016_9020, (this + 0x644) as u32);
        if result_13 != 0 {
            let result_14 = call1(0x800A_A5D0, this as u32);
            write_u16(this + 0x500, result_14 as u16);
            write_u32(this + 0x360, 2);
            return result_14;
        }
        chosen = result_13;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1AB00` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c1ab00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_F1F4u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7A1Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_7A18usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C5_F1F4u32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_7A18usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let field_120 = read_u32(this + 0x120);
    let global_5 = read_f32(platform::rel(0x80C5_7A1Cusize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_5);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
    write_u32(this + 0x360, 1);
    field_384 & 0xFFFF_FFFC
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1AC10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ac10() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1AC20` (`d_en_bossNP`), 304 bytes.
pub unsafe fn step_through_8006cde0_80c1ac20(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x584) as usize;
    call1(method_3, this as u32);
    let result_6 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_6 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0xD4) as usize;
        let result_8 = call2(method_4, this as u32, platform::rel(0x80C6_E47Cu32));
        chosen = result_8;
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_7A90usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_9 = method_call((this + 0x644) as u32, global_2);
        let chosen_2: u32;
        if result_9 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_5 = read_u32(object_544 + 0x24) as usize;
            let result_10 = call3(method_5, (this + 0x544) as u32, 0x56B, 0);
            chosen_2 = result_10;
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_7A94usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_11 = method_call((this + 0x644) as u32, global_3);
            let chosen_3: u32;
            if result_11 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let method_6 = read_u32(object_544_2 + 0x24) as usize;
                let result_12 = call3(method_6, (this + 0x544) as u32, 0x56C, 0);
                chosen_3 = result_12;
            } else {
                chosen_3 = result_11;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ADF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1adf0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1AE00` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c1ae00(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_7A1Cusize));
        write_f32(this + 0xEC, global);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x4C4) as usize;
    let result_5 = call1(method_2, this as u32);
    let result_6 = call2(0x800A_A620, this as u32, result_5 as i16 as u32);
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let chosen_2: u32;
        if result_6 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C6_E4BCu32));
            chosen_2 = result_8;
        } else {
            chosen_2 = result_7;
        }
        chosen = chosen_2;
    } else {
        chosen = result_7;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1B0C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1b0c0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1B0D0` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c1b0d0(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_7A8Cusize));
        let field_40 = read_f32(pointer + 0x40);
        let field_38 = read_f32(pointer + 0x38);
        let field_ac = read_f32(this + 0xAC);
        if field_ac >= fadds(f64::from(global), f64::from(fadds(f64::from(field_38), f64::from(field_40)))) {
            let field_360_2 = read_u32(this + 0x360);
            write_u32(this + 0x360, field_360_2.wrapping_add(1));
        }
        chosen = field_ac;
    } else {
        chosen = value1;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C1C220` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c1c220(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C1C3B0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c1c490_80c1c3b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C1_C490usize), field_30);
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
/// - Address: `0x80C1C600` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c1c600(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C1C800` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c1c800(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1C8A0` (`d_en_bossNP`), 372 bytes.
pub unsafe fn step_through_800df180_80c1c8a0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C5_FFBCu32), platform::rel(0x80C5_FFA8u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_FFBCu32));
    write_u32(stack + 0x1C, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_FFC4u32));
    write_u32(stack + 0x14, result_5);
    write_u32(stack + 0x18, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C5_FFCCu32));
    write_u32(stack + 0xC, result_7);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_11 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C5_FFD4u32));
    write_u32(stack + 8, result_11);
    call6(0x8016_9D90, (this + 0x1090) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x128, 1, 0);
    let result_13 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C5_FFE4u32));
    write_u32(stack, result_13);
    write_u32(stack + 4, result_11);
    let result_14 = call5(0x8016_50D0, (this + 0x10D0) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_14
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1CC20` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_80098830_80c1cc20(this: usize) -> u32 {
    let result = call1(0x8009_8830, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_5f8 = read_u32(this + 0x5F8) as usize;
        let field_4 = read_u32(object_5f8 + 4);
        if (field_4 as i32) > 0 {
            let field_792 = read_u16(this + 0x792) as i16 as u32;
            call3(0x8015_F4F0, (this + 0x790) as u32, field_792, 0x300);
        }
        chosen = 1;
    }
    chosen
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80C1CCD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80c1ccd0(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x800A8E10`.
///
/// # Original (untabled)
/// - Address: `0x80C1CEE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800a8e10_80c1cee0(arg3: u32) -> u32 {
    let result = call1(0x800A_8E10, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1CEF0` (`d_en_bossNP`), 92 bytes.
pub unsafe fn step_through_virtual_80c1cef0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    let field_1108 = u32::from(read_u8(this + 0x1108));
    let chosen: u32;
    if field_1108 != 0 {
        let object_1090 = read_u32(this + 0x1090) as usize;
        let method_2 = read_u32(object_1090 + 0x14) as usize;
        let result_2 = call1(method_2, (this + 0x1090) as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1CF50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1cf50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E644u32));
    result
}

/// Writes fixed values, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1CF70` (`d_en_bossNP`), 16 bytes.
pub unsafe fn reset_0_80c1cf70() {
    write_u32(platform::rel(0x8082_F76Cusize), 0);
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C1CF80` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c1cf80() -> u32 {
    1
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C1CF90` (`d_en_bossNP`), 132 bytes.
pub unsafe fn call_80064680_80c1cf90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = u32::from(read_u8(platform::rel(0x80C6_00D4usize)));
    let field_764 = read_u32(this + 0x764);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let chosen: u32;
    if global != 0 {
        let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result = method_call(0xD4, this as u32, field_764 | 0x10, stack as u32, 0, 0, field_b0, field_ac);
        chosen = result;
    } else {
        chosen = 0;
    }
    let chosen_2: u32;
    if chosen == 0 {
        chosen_2 = 0;
    } else {
        let field_0 = read_u32(chosen as usize);
        chosen_2 = field_0;
    }
    chosen_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1D020` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8005f900_80c1d020(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_764 = read_u32(this + 0x764);
    let result = call1(0x8005_F900, field_764);
    let chosen: u32;
    if result != 0 {
        let field_770 = read_u32(this + 0x770);
        let chosen_2: u32;
        if field_770 == 0 {
            chosen_2 = 0;
        } else {
            let result_2 = call1(0x8016_2D00, field_770);
            chosen_2 = result_2;
        }
        let chosen_3: u32;
        if chosen_2 != 0 {
            let field_b4 = read_f32(result.wrapping_add(0xB4) as usize);
            let field_b0 = read_f32(result.wrapping_add(0xB0) as usize);
            let field_ac = read_f32(result.wrapping_add(0xAC) as usize);
            write_f32(stack, field_ac);
            write_f32(stack + 4, field_b0);
            write_f32(stack + 8, field_b4);
            let object_60 = read_u32(chosen_2.wrapping_add(0x60) as usize) as usize;
            let method = read_u32(object_60 + 0x128) as usize;
            let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32) -> u32);
            let result_3 = method_call(chosen_2, stack as u32, field_b0, field_ac);
            chosen_3 = result_3;
        } else {
            chosen_3 = chosen_2;
        }
        chosen = chosen_3;
    } else {
        chosen = result;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D100` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d100() -> f32 {
    let global = read_f32(platform::rel(0x80C6_00D0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D110` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d110() -> u32 {
    let global = read_u16(platform::rel(0x80C6_00C6usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D120` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d120() -> u32 {
    let global = read_u16(platform::rel(0x80C6_00C8usize)) as i16 as u32;
    global
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D1D0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c1d1d0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C6_0128usize));
    let global_2 = read_f32(platform::rel(0x80C6_0124usize));
    let global_3 = read_f32(platform::rel(0x80C6_0120usize));
    write_f32(this, global_3);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global);
    global_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D200` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d200() -> u32 {
    let global = read_u16(platform::rel(0x80C6_00D6usize)) as i16 as u32;
    global
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D210` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c1d210(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C6_00E0usize));
    let global_2 = read_f32(platform::rel(0x80C6_00DCusize));
    let global_3 = read_f32(platform::rel(0x80C6_00D8usize));
    write_f32(this, global_3);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global);
    global_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1D240` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c1d240(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C5_FFF8u32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1D2B0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1d2b0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E6C4u32));
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D750` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c1d750() -> f32 {
    let global = read_f32(platform::rel(0x80C6_00C0usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D760` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d760() -> u32 {
    let global = read_u32(platform::rel(0x80C6_00E4usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D770` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c1d770() -> u32 {
    let global = read_u32(platform::rel(0x80C6_00ECusize));
    global
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80C1D820` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_8008c380_80c1d820(this: usize) -> u32 {
    let result = call1(0x8008_C380, (this + 0x148) as u32);
    let field_794 = read_u32(this + 0x794);
    write_u32(this + 0x794, field_794 & 0xFFFF_FFFE);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1D900` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1d900() {
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1D910` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c1d910(this: usize) {
    write_u32(platform::rel(0x8082_F76Cusize), 1);
    let field_794 = read_u32(this + 0x794);
    write_u32(this + 0x794, field_794 & 0xFFFF_FFFE);
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1D930` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1d930(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E604u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1D950` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1d950() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1D960` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1d960() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1D970` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1d970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1D980` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1d980() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1D990` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8023a0b0_80c1d990(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0004u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let field_acc = read_f32(this + 0xACC);
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, field_acc);
    let global_2 = read_f32(platform::rel(0x80C5_7BECusize));
    let global_3 = read_u32(platform::rel(0x80C6_00FCusize));
    write_u32(this + 0xE74, global_3);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    platform::rel(0x80C6_00C0u32)
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1DA30` (`d_en_bossNP`), 120 bytes.
pub unsafe fn step_through_80169020_80c1da30(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_2 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_2 == 0 {
        let result_3 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
        if result_3 != 0 {
            return result_3;
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0xD4) as usize;
    let result_4 = call2(method_2, this as u32, platform::rel(0x80C6_E684u32));
    result_4
}

/// Writes fixed values, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x80C1DAB0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_100_80c1dab0(this: usize) {
    write_u16(this + 0x100, 0);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1DAC0` (`d_en_bossNP`), 256 bytes.
pub unsafe fn step_through_8023a0b0_80c1dac0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0014u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let field_acc = read_f32(this + 0xACC);
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, field_acc);
    let global_2 = read_f32(platform::rel(0x80C5_7BECusize));
    let global_3 = read_u32(platform::rel(0x80C6_00FCusize));
    write_u32(this + 0xE74, global_3);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xE8, global_2);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xEC, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0xF0, global_2);
    write_f32(stack + 4, field_ac);
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4);
    let object_1114 = read_u32(this + 0x1114) as usize;
    let method = read_u32(object_1114 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x1114) as u32, platform::rel(0x80C6_0020u32), 0, (stack + 4) as u32, 0, 0, field_b4, field_b0, field_ac);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    let result_6 = call3(method_2, (this + 0x544) as u32, 0x58E, 0);
    write_u32(this + 0x1084, 0xFFFF_FFFF);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1DD20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1dd20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1E290` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1e290() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1E2A0` (`d_en_bossNP`), 384 bytes.
pub unsafe fn step_through_8023a0b0_80c1e2a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_002Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_7C08usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_5 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x520) as usize;
    let result_6 = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    let field_120 = read_u32(this + 0x120);
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_6)) as u16);
    let global_3 = read_u32(platform::rel(0x80C6_00F8usize));
    write_u32(this + 0xE74, global_3);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x380, 0);
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 != 0 {
        write_u32(this + 0x540, 0);
        call5(0x8016_6110, (this + 0x67C) as u32, 0, 0, platform::rel(0x80C6_00C0u32), field_7fbd3e60 as i8 as u32);
    }
    let object_6a4_2 = read_u32(this + 0x6A4) as usize;
    let field_3c = read_u32(object_6a4_2 + 0x3C);
    if field_3c != 0 {
        call2(0x8016_6110, (this + 0x67C) as u32, 1);
    }
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 4, field_ac);
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4);
    let object_1114 = read_u32(this + 0x1114) as usize;
    let method_2 = read_u32(object_1114 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x1114) as u32, platform::rel(0x80C6_0020u32), 0, (stack + 4) as u32, 0, 0, field_b0, field_ac);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_3 = read_u32(object_544 + 0x24) as usize;
    let result_10 = call3(method_3, (this + 0x544) as u32, 0x58F, 0);
    let field_794 = read_u32(this + 0x794);
    write_u32(this + 0x794, field_794 | 1);
    result_10
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1E5A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1e5a0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1E5B0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn step_through_800ac470_80c1e5b0(this: usize) -> u32 {
    call1(0x800A_C470, this as u32);
    let global = read_u32(platform::rel(0x80C6_00FCusize));
    write_u32(this + 0xE74, global);
    let result_2 = call2(0x8008_C330, (this + 0x148) as u32, platform::rel(0x80C6_00C0u32));
    result_2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1E600` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006db30_80c1e600(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    let method_call = platform::guest_fn!(0x8006_DB30, fn(u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, field_b0);
    if result != 0 {
        let result_2 = call3(platform::rel(0x80C1_D350usize), this as u32, stack as u32, 0x51);
        if result_2 != 0 {
            let result_3 = call2(platform::rel(0x80C1_D430usize), this as u32, stack as u32);
            if result_3 != 0 {
                let result_4 = call1(0x800A_C560, this as u32);
                return result_4;
            }
        }
    }
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result_5 = call1(0x8016_2D00, field_770);
        chosen = result_5;
    }
    if chosen != 0 {
        call1(0x8016_2510, chosen);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80C6_E684u32));
    let result_8 = call1(0x800A_C560, this as u32);
    result_8
}

/// Calls `0x800AC550`.
///
/// # Original (untabled)
/// - Address: `0x80C1E6C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac550_80c1e6c0(arg3: u32) -> u32 {
    let result = call1(0x800A_C550, arg3);
    result
}

/// Calls `0x800AC7A0`.
///
/// # Original (untabled)
/// - Address: `0x80C1E6D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac7a0_80c1e6d0(arg3: u32) -> u32 {
    let result = call1(0x800A_C7A0, arg3);
    result
}

/// Calls the virtual method in slot `+0x28`.
///
/// # Original (untabled)
/// - Address: `0x80C1E970` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_28_80c1e970(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x28) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x58C, 0);
    result
}

/// Calls `0x800AC840`.
///
/// # Original (untabled)
/// - Address: `0x80C1E990` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800ac840_80c1e990(arg3: u32) -> u32 {
    let result = call1(0x800A_C840, arg3);
    result
}

/// Calls `0x800ACA40`.
///
/// # Original (untabled)
/// - Address: `0x80C1E9A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800aca40_80c1e9a0(arg3: u32) -> u32 {
    let result = call1(0x800A_CA40, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1E9B0` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8006db30_80c1e9b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    let method_call = platform::guest_fn!(0x8006_DB30, fn(u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, field_b0);
    if result != 0 {
        let result_2 = call3(platform::rel(0x80C1_D350usize), this as u32, stack as u32, 0x51);
        if result_2 != 0 {
            let result_3 = call2(platform::rel(0x80C1_D430usize), this as u32, stack as u32);
            if result_3 != 0 {
                let result_4 = call1(0x800A_CB00, this as u32);
                return result_4;
            }
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80C6_E684u32));
    let result_6 = call1(0x800A_CB00, this as u32);
    result_6
}

/// Calls `0x800ACAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C1EA50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acaf0_80c1ea50(arg3: u32) -> u32 {
    let result = call1(0x800A_CAF0, arg3);
    result
}

/// Calls `0x800ACD60`.
///
/// # Original (untabled)
/// - Address: `0x80C1ECB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800acd60_80c1ecb0(arg3: u32) -> u32 {
    let result = call1(0x800A_CD60, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ECC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ecc0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1ECD0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_virtual_80c1ecd0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x53C) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0xD4) as usize;
    let result_2 = call2(method_2, this as u32, platform::rel(0x80C6_E804u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ED30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ed30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ED40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ed40() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1ED50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1ed50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E804u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ED70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ed70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1ED80` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ed80() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1ED90` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1ed90(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E804u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EDB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1edb0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EDC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1edc0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1EDD0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1edd0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E9C4u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EDF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1edf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EE00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ee00() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1EE10` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1ee10(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E9C4u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EE30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ee30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EE40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ee40() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1EE50` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1ee50(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_E9C4u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1EE70` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1ee70() {
}

/// Calls `0x80C1EA60`.
///
/// # Original (untabled)
/// - Address: `0x80C1EE80` (`d_en_bossNP`), 44 bytes.
pub unsafe fn call_80c1ea60_80c1ee80(arg3: u32) {
    call1(platform::rel(0x80C1_EA60usize), arg3);
    write_u32(platform::rel(0x8082_F76Cusize), 3);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F070` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f070() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F080` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f080() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1F090` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1f090(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_EA44u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F0B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f0b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F0C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f0c0() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C1F0D0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c1f0d0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_EA84u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F0F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f0f0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F100` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_8023a0b0_80c1f100(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0034u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let global_2 = read_f32(platform::rel(0x80C5_7C08usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    write_u32(object_18 + 0x3D4, 1);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 4, field_ac);
    write_f32(stack + 8, field_b0);
    write_f32(stack + 0xC, field_b4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80C6_0044u32), 0, (stack + 4) as u32, 0, 0, object_18 as u32, field_b0, field_ac);
    write_u16(this + 0x1234, 0);
    let global_3 = read_f32(platform::rel(0x80C5_7C10usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_3);
    let chosen: u32;
    if result_4 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x24) as usize;
        let result_5 = call3(method, (this + 0x544) as u32, 0x598, 0);
        chosen = result_5;
    } else {
        chosen = result_4;
    }
    write_u32(this + 0x360, 1);
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F210` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_801690e0_80c1f210(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let global = read_f32(platform::rel(0x80C5_7C10usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_2 = method_call((this + 0x644) as u32, global);
    let chosen: u32;
    if result_2 != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x24) as usize;
        let result_3 = call3(method_2, (this + 0x544) as u32, 0x598, 0);
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    let field_360 = read_u32(this + 0x360);
    let chosen_2: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let result_4 = call1(0x8006_DB30, (this + 0x1EC) as u32);
            let chosen_3: u32;
            if result_4 == 0 {
                let field_1234 = read_u16(this + 0x1234) as i16 as u32;
                let global_2 = read_u16(platform::rel(0x80C6_01B4usize)) as i16 as u32;
                write_u16(this + 0x1234, field_1234.wrapping_add(global_2) as u16);
                chosen_3 = platform::rel(0x80C6_00C0u32);
            } else {
                chosen_3 = result_4;
            }
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_4: u32;
            if field_500 == 0 {
                let pointer = read_u32(0x8042_9D40) as usize;
                let object_18 = read_u32(pointer + 0x18) as usize;
                let field_3e0 = read_u32(object_18 + 0x3E0);
                write_u32(object_18 + 0x3E0, field_3e0 | 1);
                chosen_4 = object_18 as u32;
            } else {
                chosen_4 = chosen_3;
            }
            return chosen_4;
        }
        chosen_2 = chosen;
    } else {
        let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
        if result_5 != 0 {
            write_u16(this + 0x500, 0x14);
            write_u32(this + 0x360, 2);
            return 0x14;
        }
        chosen_2 = result_5;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F310` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f310() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F320` (`d_en_bossNP`), 132 bytes.
pub unsafe fn step_through_8023a0b0_80c1f320(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0058u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let global_2 = read_f32(platform::rel(0x80C5_7C08usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    let field_120 = read_u32(this + 0x120);
    let field_384 = read_u32(this + 0x384);
    let field_794 = read_u32(this + 0x794);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    write_u32(this + 0x794, field_794 | 1);
    field_384 | 3
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F3B0` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8006db30_80c1f3b0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let result_2 = call1(0x8006_DB30, (this + 0x1EC) as u32);
    if result_2 == 0 {
        let field_1234 = read_u16(this + 0x1234) as i16 as u32;
        let global = read_u16(platform::rel(0x80C6_01B4usize)) as i16 as u32;
        write_u16(this + 0x1234, field_1234.wrapping_add(global) as u16);
    }
    let result_3 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_3 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_4 = call2(method_2, this as u32, platform::rel(0x80C6_EB04u32));
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F440` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f440() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F450` (`d_en_bossNP`), 324 bytes.
pub unsafe fn step_through_8023a0b0_80c1f450(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0068u32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    let global_2 = read_f32(platform::rel(0x80C5_7C08usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, (stack + 4) as u32, 0, global, global_2);
    let result_3 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_0078u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7BECusize));
    let global_4 = read_f32(platform::rel(0x80C5_7C08usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x1090) as u32, (this + 0x10D0) as u32, stack as u32, 0, global_3, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_7C14usize));
    write_f32(this + 0xB4, global_5);
    write_u16(this + 0x1234, 0);
    let global_6 = read_u16(platform::rel(0x80C6_0198usize)) as i16 as u32;
    write_u16(this + 0x102, global_6 as u16);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x104, 0);
    write_u8(this + 0x1108, 1);
    call4(0x8006_CED0, (stack + 0x14) as u32, this as u32, 0, global_6);
    call2(0x8006_CED0, (stack + 8) as u32, this as u32);
    let local_14 = read_f32(stack + 0xC);
    let local_1c = read_f32(stack + 0x14);
    let global_7 = read_f32(platform::rel(0x80C5_7C18usize));
    write_f32(stack + 0x20, local_1c);
    write_f32(stack + 0x24, local_14);
    write_f32(stack + 0x28, global_7);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80C6_0088u32), 0, (stack + 0x20) as u32, 0, 0, local_1c, local_14);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result_8 = call3(method, (this + 0x544) as u32, 0x599, 0);
    let global_8 = read_u32(platform::rel(0x80C6_0194usize));
    write_u16(this + 0x500, global_8 as u16);
    result_8
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F5A0` (`d_en_bossNP`), 120 bytes.
pub unsafe fn step_through_virtual_80c1f5a0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_1090 = read_u32(this + 0x1090) as usize;
    let method_2 = read_u32(object_1090 + 0x1C) as usize;
    let result_2 = call1(method_2, (this + 0x1090) as u32);
    let field_500 = u32::from(read_u16(this + 0x500));
    let chosen: u32;
    if field_500 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_3, this as u32, platform::rel(0x80C6_EB44u32));
        chosen = result_3;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F620` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f620() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1F630` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c1f630(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_009Cu32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7C1Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7BECusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, (stack + 4) as u32, 0, global, global_2);
    let result_3 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_00A0u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7C1Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_7BECusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x1090) as u32, (this + 0x10D0) as u32, stack as u32, 0, global_3, global_4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global_5 = read_f32(platform::rel(0x80C6_019Cusize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C6_01A4usize));
    write_f32(this + 0xF4, global_6);
    let global_7 = read_f32(platform::rel(0x80C6_01A0usize));
    write_f32(this + 0x11C, global_7);
    write_f32(this + 0x110C, field_ac);
    write_f32(this + 0x1110, field_b0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, 0x4DE, 0, platform::rel(0x80C6_00C0u32), field_ac, field_b0);
    let object_544_2 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544_2 + 0x28) as usize;
    let result_6 = call3(method_2, (this + 0x544) as u32, 0x594, 0);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F890` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f890() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1F9B0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c1f9b0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1F9C0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c1f9c0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7BECusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1F9D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1f9d0() {
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1F9E0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn copy_into_0_80c1f9e0(this: usize, arg4: usize) -> f32 {
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_b0 = read_f32(arg4 + 0xB0);
    let field_ac = read_f32(arg4 + 0xAC);
    write_f32(this, field_ac);
    write_f32(this + 4, field_b0);
    write_f32(this + 8, field_b4);
    field_b0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1FA00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1fa00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1FA10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1fa10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1FA20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1fa20() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C1FA30` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c1fa30() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1FA40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1fa40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C1FA50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c1fa50() {
}

/// Calls `0x80066A40`.
///
/// # Original (untabled)
/// - Address: `0x80C1FA60` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_80066a40_80c1fa60() -> u32 {
    let global = read_u32(0x8042_9D40);
    let result = call2(0x8006_6A40, global, 1);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1FA70` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c1fa70() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7C28usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C1FA80` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_0_80c1fa80() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7C0Cusize));
    global
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C1FA90` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_802dca98_80c1fa90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x1114), platform::rel(0x80C0_4CC0u32), 0x114, 1);
        if arg3.wrapping_add(0x10D0) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x10D0), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x1090), 0xFFFF_FFFF);
        call2(0x800A_8B10, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C1FB20` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c1fb20() -> u32 {
    0
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C21120` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c21120(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C212E0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c213c0_80c212e0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_13C0usize), field_30);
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
/// - Address: `0x80C21530` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c21530(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C219D0` (`d_en_bossNP`), 348 bytes.
pub unsafe fn step_through_800df180_80c219d0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C6_1148u32), platform::rel(0x80C6_1138u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_1148u32));
    write_u32(stack + 0x20, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x20) as u32, (this + 0x524) as u32, 0x32F, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1150u32));
    write_u32(stack + 0x18, result_5);
    write_u32(stack + 0x1C, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x1C) as u32, (stack + 0x18) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_1158u32));
    write_u32(stack + 0x10, result_7);
    write_u32(stack + 0x14, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x14) as u32, (stack + 0x10) as u32, (this + 0x524) as u32, 0, 2);
    let result_9 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_1150u32));
    write_u32(stack + 8, result_9);
    write_u32(stack + 0xC, result_2);
    call6(0x8016_6830, (this + 0x6A8) as u32, (stack + 0xC) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0, 1);
    let result_11 = call2(0x8023_A270, (this + 0x600) as u32, platform::rel(0x80C6_1164u32));
    write_u32(stack, result_11);
    write_u32(stack + 4, result_2);
    call6(0x8016_7420, (this + 0x6D4) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0, 1);
    let result_13 = call2(0x8016_A000, (this + 0x604) as u32, (this + 0x704) as u32);
    result_13
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C21B30` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_802b9210_80c21b30(this: usize) -> u32 {
    let result = call1(0x802B_9210, 8);
    if result != 0 {
        write_u32(result.wrapping_add(4) as usize, 0x1E);
        write_u32(result as usize, platform::rel(0x80C6_1DB0u32));
    }
    write_u32(this + 0x5F8, result);
    let global = read_u32(platform::rel(0x80C6_147Cusize));
    let result_2 = call2(0x802B_9250, global.wrapping_mul(0xA4).wrapping_add(0x10), platform::rel(0x80C6_13D8u32));
    let result_3 = call5(0x802D_C7E0, result_2, 0x8008_C200, 0x8008_C260, 0xA4, global);
    write_u32(this + 0xF94, result_3);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C22690` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_801621d0_80c22690(this: usize) -> u32 {
    let result = call1(0x8016_21D0, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_700 = u32::from(read_u8(this + 0x700));
        if field_700 != 0 {
            let object_604 = read_u32(this + 0x604) as usize;
            let method = read_u32(object_604 + 0x14) as usize;
            call1(method, (this + 0x604) as u32);
        }
        chosen = 1;
    }
    chosen
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80C226F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80c226f0(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C22700` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c22700() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C227A0` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_virtual_80c227a0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method, object_4 as u32);
    let chosen: u32;
    if result != 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x3F8) as usize;
        let result_2 = call3(method_2, object_4 as u32, arg3, 3);
        chosen = result_2;
    } else {
        let object_60_3 = read_u32(object_4 + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x3F8) as usize;
        let result_3 = call3(method_3, object_4 as u32, arg3, 2);
        chosen = result_3;
    }
    chosen
}

/// Calls the virtual method in slot `+0x3F8`.
///
/// # Original (untabled)
/// - Address: `0x80C22830` (`d_en_bossNP`), 104 bytes.
pub unsafe fn call_slot_3f8_80c22830(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F8) as usize;
    call3(method, object_4 as u32, arg3, 3);
    let field_4 = read_u32(object_4 + 4);
    write_u16(((arg3.wrapping_add(field_4.rotate_left(1) & 0x1E)).wrapping_add(0x504)) as usize, 0x23);
    1
}

/// Calls `0x80C23FD0`.
///
/// # Original (untabled)
/// - Address: `0x80C228D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c23fd0_80c228d0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C2_3FD0usize), arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C228E0` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_8023a190_80c228e0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, arg3.wrapping_add(0x600), platform::rel(0x80C6_1158u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7B10, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call(arg3.wrapping_add(0x604), arg3.wrapping_add(0x67C), stack as u32, 0, 0, global, global_2);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C22950` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c22950() -> u32 {
    let global = read_u32(platform::rel(0x80C6_1D6Cusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C22960` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c22960() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C22970` (`d_en_bossNP`), 340 bytes.
pub unsafe fn step_through_800e20a0_80c22970(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, arg4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    if (field_0 as i8 as u32) <= 3 {
        let global = read_f32(0x8042_CC88);
        let global_2 = read_f32(0x8042_CC8C);
        let global_3 = read_u32(0x8042_A050);
        let method_call = platform::guest_fn!(0x800E_20A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call(global_3, this as u32, 6, field_0 as i8 as u32, global, global_2);
    }
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x4F8, 0);
    let global_4 = read_u32(platform::rel(0x80C5_7D08usize));
    let field_ac = read_f32(this + 0xAC);
    let field_ac_2 = read_f32(arg4 + 0xAC);
    let global_5 = read_u32(platform::rel(0x80C5_7D0Cusize));
    let global_6 = read_u32(platform::rel(0x80C5_7D10usize));
    let global_7 = read_u32(platform::rel(0x80C5_7D14usize));
    let global_8 = read_u32(platform::rel(0x80C5_7D18usize));
    let global_9 = read_u32(platform::rel(0x80C5_7D1Cusize));
    let global_10 = read_u32(platform::rel(0x80C5_7D20usize));
    let global_11 = read_u32(platform::rel(0x80C5_7D24usize));
    write_u32(stack, global_4);
    write_u32(stack + 4, global_5);
    write_u32(stack + 8, global_6);
    write_u32(stack + 0xC, global_7);
    write_u32(stack + 0x10, global_8);
    write_u32(stack + 0x14, global_9);
    write_u32(stack + 0x18, global_10);
    write_u32(stack + 0x1C, global_11);
    let chosen: u32;
    if field_ac < field_ac_2 {
        chosen = 0;
    } else {
        chosen = 1;
    }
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
    write_u8(this + 0x430, chosen as u8);
    write_u8(this + 0x431, (field_0 as i8 as u32) as u8);
    write_u8(stack + 0x1D, (field_0 as i8 as u32) as u8);
    write_u8(stack + 0x1C, chosen as u8);
    local_1c
}

/// Calls the virtual method in slot `+0x24`.
///
/// # Original (untabled)
/// - Address: `0x80C22AD0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_24_80c22ad0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let result = call3(method, (this + 0x544) as u32, 0x4F6, 0);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C22AF0` (`d_en_bossNP`), 272 bytes.
pub unsafe fn step_through_800e23c0_80c22af0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_u32(0x8042_A050);
    let global_3 = read_f32(platform::rel(0x80C5_7D48usize));
    let method_call = platform::guest_fn!(0x800E_23C0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call(global_2, this as u32, 6, global, global_3);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x4F7, 0);
    let global_4 = read_u32(platform::rel(0x80C5_7D28usize));
    let global_5 = read_u32(platform::rel(0x80C5_7D2Cusize));
    let global_6 = read_u32(platform::rel(0x80C5_7D30usize));
    let global_7 = read_u32(platform::rel(0x80C5_7D34usize));
    let global_8 = read_u32(platform::rel(0x80C5_7D38usize));
    let global_9 = read_u32(platform::rel(0x80C5_7D3Cusize));
    let global_10 = read_u32(platform::rel(0x80C5_7D40usize));
    let global_11 = read_u32(platform::rel(0x80C5_7D44usize));
    write_u32(stack, global_4);
    write_u32(stack + 4, global_5);
    write_u32(stack + 8, global_6);
    write_u32(stack + 0xC, global_7);
    write_u32(stack + 0x10, global_8);
    write_u32(stack + 0x14, global_9);
    write_u32(stack + 0x18, global_10);
    write_u32(stack + 0x1C, global_11);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, global_10, global_9, global_8, global_7, global_6, platform::rel(0x80C5_7D28u32));
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let local_10 = read_f32(stack + 8);
    let local_14 = read_f32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_20 = read_u32(stack + 0x18);
    let local_25 = u32::from(read_u8(stack + 0x1D));
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, local_8);
    write_f32(this + 0x418, local_c);
    write_f32(this + 0x41C, local_10);
    write_f32(this + 0x420, local_14);
    write_u32(this + 0x424, local_18);
    write_u32(this + 0x428, local_1c);
    write_u32(this + 0x42C, local_20);
    write_u8(this + 0x430, result_3 as u8);
    write_u8(this + 0x431, local_25 as u8);
    write_u8(stack + 0x1C, result_3 as u8);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C22C00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c22c00() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C22C10` (`d_en_bossNP`), 56 bytes.
pub unsafe fn step_through_80162d50_80c22c10() -> u32 {
    let result = call2(0x8016_2D50, 0x17, 0);
    let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0x11C) as usize;
    let result_2 = call1(method, result);
    result_2
}

/// Calls `0x800E7880`.
///
/// # Original (untabled)
/// - Address: `0x80C22C50` (`d_en_bossNP`), 80 bytes.
pub unsafe fn call_800e7880_80c22c50(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call4(0x800E_7880, stack as u32, arg4.wrapping_add(0x604), 0x16, 0x8037_7DC8);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    write_f32(this, local_8);
    write_f32(this + 4, local_c);
    result
}

/// Writes fixed values, starting at `+0x774`.
///
/// # Original (untabled)
/// - Address: `0x80C23DA0` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_774_80c23da0(this: usize) {
    write_u32(this + 0x774, 4);
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C23DB0` (`d_en_bossNP`), 532 bytes.
pub unsafe fn step_through_virtual_80c23db0(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    let global = read_f32(platform::rel(0x80C6_1C94usize));
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x80C6_1C98usize));
    let field_758 = read_f32((((this as u32).wrapping_add(field_770 << 2)).wrapping_add(0x758)) as usize);
    let chosen: u32;
    if fadds(f64::from(global), f64::from(field_758)) < field_ac {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x28) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
        let result = method_call((this + 0x394) as u32, (this as u32).wrapping_add(field_770 << 2), platform::rel(0x80C6_13D8u32), field_ac, field_758, global_2);
        let vtable = read_u32(result as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_2 = call2(method_2, result, platform::rel(0x80C6_ECCCu32));
        if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x28) as usize;
            let result_3 = call1(method_3, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_3 as usize) as usize;
            let method_4 = read_u32(vtable_2 + 0x14) as usize;
            let result_4 = call2(method_4, result_3, platform::rel(0x80C6_EE8Cu32));
            if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
                write_u32(this + 0x774, 5);
                return result_4;
            }
        }
        let object_60 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60 + 0xD4) as usize;
        let result_5 = call2(method_5, this as u32, platform::rel(0x80C6_EF0Cu32));
        chosen = result_5;
    } else {
        let chosen_2: u32;
        if fadds(f64::from(global_2), f64::from(field_758)) < field_ac {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x28) as usize;
            let method_call = platform::guest_fn!(method_6, fn(u32, u32, u32, f32, f32, f32) -> u32);
            let result_6 = method_call((this + 0x394) as u32, (this as u32).wrapping_add(field_770 << 2), platform::rel(0x80C6_13D8u32), field_ac, field_758, global_2);
            let vtable_3 = read_u32(result_6 as usize) as usize;
            let method_7 = read_u32(vtable_3 + 0x14) as usize;
            let result_7 = call2(method_7, result_6, platform::rel(0x80C6_ECCCu32));
            if (0u32.wrapping_sub(result_7) | result_7) >> 31 == 0 {
                write_u32(this + 0x774, 5);
                return result_7;
            }
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_8 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_8, this as u32, platform::rel(0x80C6_EE8Cu32));
            chosen_2 = result_8;
        } else {
            let object_394_4 = read_u32(this + 0x394) as usize;
            let method_9 = read_u32(object_394_4 + 0x28) as usize;
            let method_call = platform::guest_fn!(method_9, fn(u32, u32, u32, f32, f32, f32) -> u32);
            let result_9 = method_call((this + 0x394) as u32, (this as u32).wrapping_add(field_770 << 2), platform::rel(0x80C6_13D8u32), field_ac, field_758, global_2);
            let vtable_4 = read_u32(result_9 as usize) as usize;
            let method_10 = read_u32(vtable_4 + 0x14) as usize;
            let result_10 = call2(method_10, result_9, platform::rel(0x80C6_ECCCu32));
            let chosen_3: u32;
            if (0u32.wrapping_sub(result_10) | result_10) >> 31 != 0 {
                let field_770_2 = read_u32(this + 0x770);
                write_u8(this + 0x718, 1);
                let field_758_2 = read_f32((((this as u32).wrapping_add(field_770_2 << 2)).wrapping_add(0x758)) as usize);
                write_f32(this + 0x71C, field_758_2);
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method_11 = read_u32(object_60_3 + 0xD4) as usize;
                let result_11 = call3(method_11, this as u32, platform::rel(0x80C6_EECCu32), (this as u32).wrapping_add(field_770_2 << 2));
                chosen_3 = result_11;
            } else {
                let object_394_5 = read_u32(this + 0x394) as usize;
                let method_12 = read_u32(object_394_5 + 0x28) as usize;
                let result_12 = call1(method_12, (this + 0x394) as u32);
                let vtable_5 = read_u32(result_12 as usize) as usize;
                let method_13 = read_u32(vtable_5 + 0x14) as usize;
                let result_13 = call2(method_13, result_12, platform::rel(0x80C6_EE8Cu32));
                let chosen_4: u32;
                if (0u32.wrapping_sub(result_13) | result_13) >> 31 != 0 {
                    let field_770_3 = read_u32(this + 0x770);
                    write_u8(this + 0x718, 1);
                    let field_758_3 = read_f32((((this as u32).wrapping_add(field_770_3 << 2)).wrapping_add(0x758)) as usize);
                    write_f32(this + 0x71C, field_758_3);
                    chosen_4 = (this as u32).wrapping_add(field_770_3 << 2);
                } else {
                    chosen_4 = result_13;
                }
                chosen_3 = chosen_4;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    write_u32(this + 0x774, 5);
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C24580` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_80c23b60_80c24580(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method_2 = read_u32(object_6a8 + 0x14) as usize;
    call1(method_2, (this + 0x6A8) as u32);
    let result_3 = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, result_3);
    write_u32(this + 0x780, result_3);
    write_u8(this + 0x746, 0);
    result_3
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C24670` (`d_en_bossNP`), 192 bytes.
pub unsafe fn step_through_8023a0b0_80c24670(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_11A4u32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7D50usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, (stack + 4) as u32, 1, global, global_2);
    let result_3 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_11A4u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7D50usize));
    let global_4 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x604) as u32, (this + 0x6A8) as u32, stack as u32, 1, 0, global_3, global_4);
    write_u32(this + 0x77C, 0);
    write_u32(this + 0x780, 0);
    write_u8(this + 0x746, 0);
    write_u32(this + 0x778, 0);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C24990` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c24990() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C24AB0` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_80c12790_80c24ab0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_778 = read_u32(this + 0x778);
    let chosen: u32;
    if field_778 == 0 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x28) as usize;
        call3(method_2, (this + 0x544) as u32, 0x5D1, 0);
        let global = u32::from(read_u8(0x8042_C1A0));
        write_u8(this + 0x348, 0);
        let global_2 = u32::from(read_u8(0x8042_C1A0));
        let global_3 = read_u16(platform::rel(0x80C6_13E0usize)) as i16 as u32;
        let global_4 = read_u16(platform::rel(0x80C6_13E2usize)) as i16 as u32;
        write_u16(stack, (global_3.wrapping_mul(global as i8 as u32)) as u16);
        let result_3 = call6(platform::rel(0x80C1_2790usize), (this + 0x102) as u32, stack as u32, (global_4.wrapping_mul(global_2 as i8 as u32)) as i16 as u32, global_3.wrapping_mul(global as i8 as u32), global_3, platform::rel(0x80C6_13D8u32));
        write_u16(this + 0x102, result_3 as u16);
        let local_8 = read_u16(stack) as i16 as u32;
        if local_8 != result_3 as i16 as u32 {
            return local_8;
        }
        write_u16(this + 0x102, local_8 as u16);
        write_u32(this + 0x778, 1);
        chosen = local_8;
    } else {
        let object_604_2 = read_u32(this + 0x604) as usize;
        let method_3 = read_u32(object_604_2 + 0x1C) as usize;
        call1(method_3, (this + 0x604) as u32);
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544_2 + 0x28) as usize;
        let result_5 = call3(method_4, (this + 0x544) as u32, 0x5D1, 0);
        chosen = result_5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C24BB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c24bb0() {
}

/// Calls `0x80C23B60`.
///
/// # Original (untabled)
/// - Address: `0x80C24BC0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn call_80c23b60_80c24bc0(this: usize) -> u32 {
    let result = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, result);
    write_u32(this + 0x780, result);
    write_u8(this + 0x746, 0);
    write_u32(this + 0x778, 0);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C24E90` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c24e90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C255A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c255a0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C255B0` (`d_en_bossNP`), 232 bytes.
pub unsafe fn step_through_8023a0b0_80c255b0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1218u32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7D50usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, (stack + 4) as u32, 1, global, global_2);
    let result_3 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_1218u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7D50usize));
    let global_4 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6A8) as u32, stack as u32, 1, 0, global_3, global_4);
    write_u32(this + 0x77C, 0);
    write_u32(this + 0x780, 0);
    write_u8(this + 0x746, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    call3(method, (this + 0x544) as u32, 0x501, 0);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    write_u32(this + 0x778, 3);
    0xFFFF_FFFF
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C25DC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c25dc0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C25DD0` (`d_en_bossNP`), 172 bytes.
pub unsafe fn step_through_8023a0b0_80c25dd0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, arg3.wrapping_add(0x600), platform::rel(0x80C6_1150u32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(arg3.wrapping_add(0x604), arg3.wrapping_add(0x644), (stack + 4) as u32, 1, global, global_2);
    let result_3 = call2(0x8023_A200, arg3.wrapping_add(0x600), platform::rel(0x80C6_1150u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_4 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_4 = method_call(arg3.wrapping_add(0x604), arg3.wrapping_add(0x6A8), stack as u32, 1, 0, global_3, global_4);
    result_4
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C25E80` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_80c23b60_80c25e80(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6a8 = read_u32(this + 0x6A8) as usize;
    let method_2 = read_u32(object_6a8 + 0x14) as usize;
    call1(method_2, (this + 0x6A8) as u32);
    let result_3 = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, result_3);
    write_u32(this + 0x780, result_3);
    write_u8(this + 0x746, 0);
    let result_4 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_4 != 0 {
        let result_5 = call1(platform::rel(0x80C2_3FD0usize), this as u32);
        chosen = result_5;
    } else {
        chosen = result_4;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C25F00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c25f00() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C25F10` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_8023a0b0_80c25f10(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1280u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_1D00usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 0, global, global_2);
    let result_3 = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x77C, result_3);
    write_u32(this + 0x780, result_3);
    write_u8(this + 0x746, 0);
    let chosen: u32;
    if result_3 != 0 {
        let field_ac = read_f32(result_3.wrapping_add(0xAC) as usize);
        let field_ac_2 = read_f32(this + 0xAC);
        let chosen_2: u32;
        if field_ac > field_ac_2 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    write_u8(this + 0x348, chosen as u8);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C26170` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c26170() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C26180` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_80c243f0_80c26180(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80C2_43F0usize), this as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u8(this + 0x78C, result as u8);
    let chosen: u32;
    if ((result & 0xFF) as i8 as u32) == field_348 {
        chosen = 1;
    } else {
        chosen = 3;
    }
    let result_2 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1280u32));
    write_u32(stack, result_2);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, chosen, global, global_2);
    let field_78c = u32::from(read_u8(this + 0x78C));
    let field_7fbd3e60 = u32::from(read_u8(((field_78c as i8 as u32).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7CF8usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7CF8usize) + 4)));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_4 = read_f32(platform::rel(0x80C6_1B78usize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let field_dc = read_f32(this + 0xDC);
    write_f32(this + 0xE8, (f64::from((f64::from(fsubs(local_10, global_3)) * f64::from(global_4)) as f32) * f64::from(field_dc)) as f32);
    let global_5 = read_f32(platform::rel(0x80C6_1C0Cusize));
    write_f32(this + 0xF8, global_5);
    let global_6 = read_f32(platform::rel(0x80C6_1C08usize));
    write_f32(this + 0x114, global_6);
    write_u8(this + 0x746, 0);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C264F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c264f0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C26500` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_80c243f0_80c26500(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(platform::rel(0x80C2_43F0usize), this as u32);
    write_u8(this + 0x78C, result as u8);
    let result_2 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_12B0u32));
    write_u32(stack, result_2);
    let global = read_f32(platform::rel(0x80C6_1BECusize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    let field_78c = u32::from(read_u8(this + 0x78C));
    let field_770 = read_u32(this + 0x770);
    let field_7fbd3e60 = u32::from(read_u8(((field_78c as i8 as u32).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7CF8usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7CF8usize) + 4)));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let field_dc = read_f32(this + 0xDC);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let field_7f39e460 = read_f32(((field_770 << 2).wrapping_add(platform::rel(0x80C6_1BA0u32))) as usize);
    write_f32(this + 0xE8, (f64::from((f64::from(fsubs(local_10, global_3)) * f64::from(field_7f39e460)) as f32) * f64::from(field_dc)) as f32);
    let global_4 = read_f32(platform::rel(0x80C6_1C0Cusize));
    write_f32(this + 0xF8, global_4);
    let global_5 = read_f32(platform::rel(0x80C6_1C08usize));
    write_f32(this + 0x114, global_5);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x24) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x544) as u32, 0x5CF, 0, (f64::from(fsubs(local_10, global_3)) * f64::from(field_7f39e460)) as f32, fsubs(local_10, global_3), global_3 as f32);
    write_u8(this + 0x746, 0);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C26980` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c26980() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C26990` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8023a0b0_80c26990(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_12DCu32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_1BFCusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u32(this + 0x77C, 0);
    let result_3 = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x780, result_3);
    write_u8(this + 0x746, 0);
    let global_3 = read_f32(platform::rel(0x80C6_1C08usize));
    write_f32(this + 0x114, global_3);
    write_u32(this + 0x778, 0);
    result_3
}

/// Runs 21 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C26A30` (`d_en_bossNP`), 728 bytes.
pub unsafe fn step_through_80169020_80c26a30(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_778 = read_u32(this + 0x778);
    let chosen: u32;
    if field_778 == 0 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        let result_2 = call1(0x8016_9020, (this + 0x644) as u32);
        if result_2 == 0 {
            return result_2;
        }
        let result_3 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_12E8u32));
        write_u32(stack + 4, result_3);
        let global = read_f32(platform::rel(0x80C5_7CE8usize));
        let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
        let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x604) as u32, (this + 0x644) as u32, (stack + 4) as u32, 1, global, global_2);
        let global_3 = read_f32(platform::rel(0x80C6_1C04usize));
        let global_4 = read_f32(platform::rel(0x80C6_1C00usize));
        write_f32(stack + 8, global_4);
        write_f32(stack + 0xC, global_3);
        let method_call = platform::guest_fn!(platform::rel(0x80C2_43F0usize), fn(u32, f32) -> u32);
        let result_5 = method_call(this as u32, global_4);
        let field_7fbd3e60 = u32::from(read_u8((((result_5 & 0xFF) as i8 as u32).wrapping_sub(0x7FBD_3E60)) as usize));
        let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7CF8usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7CF8usize) + 4)));
        write_u32(stack + 0x28, 0x4330_0000);
        let local_14 = read_f32(stack + 0xC);
        write_u32(stack + 0x2C, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
        let local_10 = read_f32(stack + 8);
        let local_30 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
        write_u8(this + 0x78C, result_5 as u8);
        let field_b4 = read_f32(this + 0xB4);
        write_f32(this + 0xEC, local_14);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(this + 0xE8, (f64::from(local_10) * f64::from(fsubs(local_30, global_5))) as f32);
        let global_6 = read_f32(platform::rel(0x80C6_1C0Cusize));
        write_f32(this + 0xF8, global_6);
        write_f32(stack + 0x1C, field_ac);
        write_f32(stack + 0x20, field_b0);
        write_f32(stack + 0x24, field_b4);
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call(platform::rel(0x80C6_12F0u32), 0, (stack + 0x1C) as u32, 0, 0, field_ac, field_b4, field_b0);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x24) as usize;
        let result_7 = call3(method_2, (this + 0x544) as u32, 0x4F5, 0);
        write_u32(this + 0x778, 1);
        chosen = result_7;
    } else {
        let chosen_2: u32;
        if field_778 == 1 {
            let object_604_2 = read_u32(this + 0x604) as usize;
            let method_3 = read_u32(object_604_2 + 0x1C) as usize;
            call1(method_3, (this + 0x604) as u32);
            call1(0x8006_CDE0, this as u32);
            call1(0x8009_55F0, this as u32);
            let result_11 = call2(0x8007_2CB0, (this + 0x1EC) as u32, 0);
            if result_11 != 0 {
                let global_7 = read_f32(platform::rel(0x80C5_7CE8usize));
                write_f32(this + 0xE8, global_7);
            }
            let result_12 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
            if result_12 == 0 {
                return result_12;
            }
            let global_8 = read_f32(platform::rel(0x80C5_7CE8usize));
            write_f32(this + 0xEC, global_8);
            let result_13 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1300u32));
            write_u32(stack, result_13);
            let global_9 = read_f32(platform::rel(0x80C5_7CE8usize));
            let global_10 = read_f32(platform::rel(0x80C6_1C18usize));
            let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global_9, global_10);
            let field_b4_2 = read_f32(this + 0xB4);
            let field_b0_2 = read_f32(this + 0xB0);
            let field_ac_2 = read_f32(this + 0xAC);
            write_f32(stack + 0x10, field_ac_2);
            write_f32(stack + 0x14, field_b0_2);
            write_f32(stack + 0x18, field_b4_2);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call(platform::rel(0x80C6_12F0u32), 0, (stack + 0x10) as u32, 0, 0, field_b0_2, field_ac_2);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_4 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_4, (this + 0x544) as u32, 0x5C7, 0);
            write_u32(this + 0x710, 0xFFFF_FFFF);
            write_u32(this + 0x778, 2);
            chosen_2 = 0xFFFF_FFFF;
        } else {
            let chosen_3: u32;
            if field_778 == 2 {
                let object_604_3 = read_u32(this + 0x604) as usize;
                let method_5 = read_u32(object_604_3 + 0x1C) as usize;
                call1(method_5, (this + 0x604) as u32);
                let global_11 = read_u32(platform::rel(0x80C6_1C10usize));
                let method_call = platform::guest_fn!(0x8016_8080, fn(u32, u32) -> f32);
                let result_18 = method_call((this + 0x644) as u32, platform::rel(0x80C6_13D8u32));
                write_u32(stack + 0x2C, fctiwz(result_18));
                let local_34 = read_u32(stack + 0x2C);
                if global_11 == local_34 {
                    let global_12 = read_u32(0x8042_A008);
                    call5(0x800D_8C60, global_12, 6, 1, 0, 0);
                }
                let result_20 = call1(0x8016_9020, (this + 0x644) as u32);
                let chosen_4: u32;
                if result_20 != 0 {
                    let result_21 = call1(platform::rel(0x80C2_3FD0usize), this as u32);
                    chosen_4 = result_21;
                } else {
                    chosen_4 = result_20;
                }
                chosen_3 = chosen_4;
            } else {
                chosen_3 = this as u32;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C26D10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c26d10() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C26D20` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8023a0b0_80c26d20(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1310u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C6_1C3Cusize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u32(this + 0x77C, 0);
    let result_3 = call1(platform::rel(0x80C2_3B60usize), this as u32);
    write_u32(this + 0x780, result_3);
    write_u8(this + 0x746, 0);
    let global_3 = read_f32(platform::rel(0x80C6_1C08usize));
    write_f32(this + 0x114, global_3);
    write_u32(this + 0x778, 0);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27190` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c27190() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C271A0` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8023a0b0_80c271a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_76c = read_u32(this + 0x76C);
    let chosen: u32;
    if field_76c == 0 {
        chosen = platform::rel(0x80C6_133Cu32);
    } else {
        let chosen_2: u32;
        if field_76c == 1 {
            chosen_2 = platform::rel(0x80C6_1348u32);
        } else {
            chosen_2 = platform::rel(0x80C6_1298u32);
        }
        chosen = chosen_2;
    }
    let result = call3(0x8023_A0B0, (this + 0x600) as u32, chosen, platform::rel(0x80C6_10E8u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27450` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c27450() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C27460` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a0b0_80c27460(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_1360u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_146Cusize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C277D0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c277d0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C277E0` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_8023a0b0_80c277e0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_11A4u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let global_2 = read_f32(platform::rel(0x80C6_13F0usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    write_u32(this + 0x77C, 0);
    write_u32(this + 0x780, 0);
    write_u8(this + 0x746, 0);
    write_u32(this + 0x714, 0);
    write_u32(this + 0x710, 0xFFFF_FFFF);
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27970` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c27970() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27CB0` (`d_en_bossNP`), 260 bytes.
pub unsafe fn do_nothing_80c27cb0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C27CC0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn step_through_80c27980_80c27cc0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C2_7980usize), arg3);
    call2(0x8006_CED0, stack as u32, arg3);
    let result_3 = call5(0x8016_C890, platform::rel(0x80C6_1388u32), 0, stack as u32, 0, 0);
    result_3
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C27D20` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_80c27ad0_80c27d20(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C2_7AD0usize), this as u32);
    call2(0x8006_CED0, stack as u32, this as u32);
    let object_790 = read_u32(this + 0x790) as usize;
    let method = read_u32(object_790 + 0xA0) as usize;
    call6(method, (this + 0x790) as u32, platform::rel(0x80C6_139Cu32), 0, stack as u32, 0, 0);
    let object_8b8 = read_u32(this + 0x8B8) as usize;
    let method_2 = read_u32(object_8b8 + 0xA0) as usize;
    let result_4 = call6(method_2, (this + 0x8B8) as u32, platform::rel(0x80C6_13B0u32), 0, stack as u32, 0, 0);
    result_4
}

/// Calls `0x80C27CB0`.
///
/// # Original (untabled)
/// - Address: `0x80C27DB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c27cb0_80c27db0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C2_7CB0usize), arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C27DC0` (`d_en_bossNP`), 280 bytes.
pub unsafe fn step_through_8023b300_80c27dc0(this: usize, _arg4: u32, arg5: u32, arg6: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_B300, arg6, _arg4);
    let field_8 = read_u32(result.wrapping_add(8) as usize);
    let chosen: u32;
    if field_8 != 0 {
        chosen = result.wrapping_add(field_8);
    } else {
        chosen = 0;
    }
    let result_2 = call2(0x802E_1AB4, chosen, platform::rel(0x80C6_13C4u32));
    let chosen_2: u32;
    if result_2 != 0 {
        let chosen_3: u32;
        if field_8 != 0 {
            chosen_3 = result.wrapping_add(field_8);
        } else {
            chosen_3 = 0;
        }
        let result_3 = call2(0x802E_1AB4, chosen_3, platform::rel(0x80C6_13CCu32));
        let chosen_4: u32;
        if result_3 == 0 {
            let object_4 = read_u32(this + 4) as usize;
            let field_744 = read_u16(object_4 + 0x744) as i16 as u32;
            write_u32(stack + 0x10, 0x4330_0000);
            let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7CF8usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7CF8usize) + 4)));
            write_u32(stack + 0x14, field_744 ^ 0x8000_0000);
            let global_2 = read_f32(platform::rel(0x80C5_7D68usize));
            let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
            let global_3 = read_f32(platform::rel(0x80C5_7D6Cusize));
            let method_call = platform::guest_fn!(0x8024_1710, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            method_call(arg5, stack as u32, platform::rel(0x80C5_0000u32), platform::rel(0x80C5_0000u32), field_744, (f64::from(global_2) * f64::from(fsubs(local_18, global))) as f32, fsubs(local_18, global), global as f32);
            let local_10 = read_f32(stack + 8);
            write_f32(stack + 8, fadds(f64::from(local_10), f64::from((f64::from((f64::from(global_2) * f64::from(fsubs(local_18, global))) as f32) / f64::from(global_3)) as f32)));
            let result_5 = call2(0x8024_1AA0, arg5, stack as u32);
            chosen_4 = result_5;
        } else {
            chosen_4 = result_3;
        }
        chosen_2 = chosen_4;
    } else {
        chosen_2 = result_2;
    }
    chosen_2
}

/// Returns 10.
///
/// # Original (untabled)
/// - Address: `0x80C27EE0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_10_80c27ee0() -> u32 {
    0xA
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27EF0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27ef0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F00` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f00() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F10` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f10() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F20` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f20() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F30` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f30() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F40` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f40() -> u32 {
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C27F50` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c27f50() -> u32 {
    1
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F60` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f60() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F70` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f70() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C27F80` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c27f80() -> u32 {
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C27F90` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c27f90() -> u32 {
    1
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C27FA0` (`d_en_bossNP`), 64 bytes.
pub unsafe fn destroy_80c27fa0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27FE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c27fe0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C27FF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c27ff0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28000` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28000() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28010` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28010() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28020` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28020() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C28030` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c28030() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28040` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28040() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28050` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28050() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28060` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28060() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C28070` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c28070() {
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x80C28080` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_40_80c28080() -> u32 {
    0x28
}

/// Calls `0x80098AD0`.
///
/// # Original (untabled)
/// - Address: `0x80C28090` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_80098ad0_80c28090(this: usize) -> u32 {
    let result = call1(0x8009_8AD0, this as u32);
    let chosen: u32;
    if result != 0 {
        let field_76c = read_u32(this + 0x76C);
        let chosen_2: u32;
        if field_76c == 0 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C280F0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c280f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C28100` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c28100() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C28110` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c28110() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C28120` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c28120() -> u32 {
    1
}

/// Calls `0x801662F0`.
///
/// # Original (untabled)
/// - Address: `0x80C28130` (`d_en_bossNP`), 20 bytes.
pub unsafe fn call_801662f0_80c28130(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80C5_7CE8usize));
    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
    let result = method_call(arg3.wrapping_add(0x67C), 0, global);
    result
}

/// Calls `0x80166280`.
///
/// # Original (untabled)
/// - Address: `0x80C28150` (`d_en_bossNP`), 12 bytes.
pub unsafe fn forward_to_80166280_80c28150(arg3: u32) -> u32 {
    let result = call2(0x8016_6280, arg3.wrapping_add(0x67C), 0);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C28160` (`d_en_bossNP`), 228 bytes.
pub unsafe fn step_through_802dca98_80c28160(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x10C0), platform::rel(0x80C2_1840u32), 0x140, 4);
        call4(0x802D_CA98, arg3.wrapping_add(0xE80), platform::rel(0x80C0_4CC0u32), 0x114, 1);
        call4(0x802D_CA98, arg3.wrapping_add(0x790), platform::rel(0x80C0_0630u32), 0x128, 6);
        call2(0x8016_76A0, arg3.wrapping_add(0x6D4), 0xFFFF_FFFF);
        call2(0x8016_6A70, arg3.wrapping_add(0x6A8), 0xFFFF_FFFF);
        call2(0x8016_5E70, arg3.wrapping_add(0x67C), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x644) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x644), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x604), 0xFFFF_FFFF);
        call2(0x8009_85B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C29210` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c29210(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C292E0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c293c0_80c292e0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_93C0usize), field_30);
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
/// - Address: `0x80C29530` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c29530(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C29680` (`d_en_bossNP`), 284 bytes.
pub unsafe fn step_through_80c297a0_80c29680(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C2_97A0usize), this as u32);
    let global = read_f32(platform::rel(0x80C5_7E4Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7E48usize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xB4, global);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_98F0usize), fn(u32, f32) -> u32);
    method_call(this as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_7E50usize));
    let global_4 = read_f32(platform::rel(0x80C5_7E54usize));
    let global_5 = read_f32(platform::rel(0x80C6_28E8usize));
    let global_6 = read_f32(platform::rel(0x80C6_28ECusize));
    write_f32(stack, global_5);
    let global_7 = read_f32(platform::rel(0x80C5_7E4Cusize));
    write_f32(stack + 4, global_6);
    let field_38f = u32::from(read_u8(this + 0x38F));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5C4) as u32, this as u32, 0, 0, 0, 3, field_38f, 0, (f64::from(global_3) * f64::from(global_5)) as f32, global_6, (f64::from(global_4) * f64::from(global_5)) as f32, global_7);
    let global_8 = read_f32(platform::rel(0x80C6_28FCusize));
    let global_9 = read_f32(platform::rel(0x80C6_28F8usize));
    let global_10 = read_f32(platform::rel(0x80C6_28F4usize));
    let global_11 = read_f32(platform::rel(0x80C6_28F0usize));
    write_f32(this + 0x320, global_11);
    write_f32(this + 0x324, global_10);
    write_f32(this + 0x318, global_9);
    write_f32(this + 0x31C, global_8);
    write_u8(this + 0x5C0, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80C6_EFD4u32), global_10, global_9, global_8);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80C29890` (`d_en_bossNP`), 76 bytes.
pub unsafe fn call_slot_10_80c29890(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_6a8 = read_u32(this + 0x6A8);
    write_u32(this + 0x6A8, field_6a8.wrapping_add(1));
    1
}

/// Calls `0x80C298F0`.
///
/// # Original (untabled)
/// - Address: `0x80C298E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c298f0_80c298e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C2_98F0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C299D0` (`d_en_bossNP`), 60 bytes.
pub unsafe fn call_slot_14_80c299d0(this: usize) -> u32 {
    let field_5c0 = u32::from(read_u8(this + 0x5C0));
    if field_5c0 != 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x14) as usize;
        call1(method, (this + 0x548) as u32);
    }
    1
}

/// Calls `0x80161E30`.
///
/// # Original (untabled)
/// - Address: `0x80C29A10` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_80161e30_80c29a10(arg3: u32) -> u32 {
    call1(0x8016_1E30, arg3);
    1
}

/// Writes fixed values, starting at `+0x5C0`.
///
/// # Original (untabled)
/// - Address: `0x80C29A40` (`d_en_bossNP`), 12 bytes.
pub unsafe fn reset_5c0_80c29a40(this: usize) {
    write_u8(this + 0x5C0, 1);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C29A50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c29a50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C29A60` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c29a60() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C29A70` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8007f950_80c29a70(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u8(this + 0x5C0, 0);
    call1(0x8007_F950, (this + 0x5C4) as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call(platform::rel(0x80C6_28C8u32), 0, stack as u32, 0, 0, field_b0, field_ac);
    result_2
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80C29AE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80162510_80c29ae0(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C29AF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c29af0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C29B00` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_8023a0b0_80c29b00(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u8(this + 0x5C0, 1);
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_28C0u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7E4Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_7E48usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x588) as u32, stack as u32, 1, global, global_2);
    call1(0x8007_F950, (this + 0x5C4) as u32);
    let global_3 = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    let result_5 = call4(0x8019_8C30, global_3, 0x301, (stack + 8) as u32, 0);
    write_u32(this + 0x540, 0);
    result_5
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C29BB0` (`d_en_bossNP`), 92 bytes.
pub unsafe fn step_through_80169020_80c29bb0(this: usize) -> u32 {
    let field_540 = read_u32(this + 0x540);
    let chosen: u32;
    if field_540 == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x1C) as usize;
        call1(method, (this + 0x548) as u32);
        let result_2 = call1(0x8016_9020, (this + 0x588) as u32);
        if result_2 != 0 {
            write_u32(this + 0x540, 1);
        }
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C29C10` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c29c10() {
}

/// Reads the field at `+0x274`.
///
/// # Original (untabled)
/// - Address: `0x80C29C20` (`d_en_bossNP`), 12 bytes.
pub unsafe fn get_274_80c29c20(this: usize) -> u32 {
    let field_274 = read_u32(this + 0x274);
    field_274 & 0x001F_E000
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C29C30` (`d_en_bossNP`), 144 bytes.
pub unsafe fn step_through_8007f810_80c29c30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x588) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C29FF0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c29ff0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C2A0B0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c2a190_80c2a0b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_A190usize), field_30);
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
/// - Address: `0x80C2A300` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c2a300(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2A4E0` (`d_en_bossNP`), 288 bytes.
pub unsafe fn step_through_80c2a600_80c2a4e0(this: usize) -> u32 {
    call1(platform::rel(0x80C2_A600usize), this as u32);
    let result_2 = call2(0x8016_2D50, 0x17, 0);
    let global = read_f32(platform::rel(0x80C5_7E70usize));
    write_f32(this + 0xDC, global);
    let global_2 = read_f32(platform::rel(0x80C5_7E74usize));
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    let global_3 = read_f32(platform::rel(0x80C6_2F00usize));
    write_f32(this + 0xD0, global_3);
    let global_4 = read_f32(platform::rel(0x80C6_2F04usize));
    write_f32(this + 0xD4, global_4);
    let global_5 = read_f32(platform::rel(0x80C6_2F08usize));
    write_f32(this + 0xD8, global_5);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_u16(this + 0x760, 0);
    write_f32(this + 0x764, global_2);
    let global_6 = read_f32(platform::rel(0x80C6_2F18usize));
    let global_7 = read_f32(platform::rel(0x80C6_2F14usize));
    let global_8 = read_f32(platform::rel(0x80C6_2F10usize));
    let global_9 = read_f32(platform::rel(0x80C6_2F0Cusize));
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_6);
    write_u8(this + 0x6B4, 0);
    write_u8(this + 0x6B5, 0);
    write_u8(this + 0x6B6, 0);
    write_u8(this + 0x390, 1);
    write_f32(this + 0x778, global_2);
    write_u32(this + 0x768, 0);
    let method_call = platform::guest_fn!(platform::rel(0x8065_DCA0usize), fn(u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call(result_2, 0, platform::rel(0x80C6_2EDCu32), global_9, global_8, global_7, global_6);
    if result_3 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80C6_F09Cu32));
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80C6_F0DCu32));
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80C2A830` (`d_en_bossNP`), 516 bytes.
pub unsafe fn call_slot_10_80c2a830(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_75c = read_u32(this + 0x75C);
    write_u32(this + 0x75C, field_75c.wrapping_add(1));
    1
}

/// Calls `0x80C2A890`.
///
/// # Original (untabled)
/// - Address: `0x80C2A880` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c2a890_80c2a880(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C2_A890usize), arg3);
    result
}

/// Calls `0x800645E0`.
///
/// # Original (untabled)
/// - Address: `0x80C2AAC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800645e0_80c2aac0(arg3: u32) -> u32 {
    let result = call1(0x8006_45E0, arg3);
    result
}

/// Calls `0x80161E30`.
///
/// # Original (untabled)
/// - Address: `0x80C2AAD0` (`d_en_bossNP`), 36 bytes.
pub unsafe fn forward_to_80161e30_80c2aad0(arg3: u32) -> u32 {
    call1(0x8016_1E30, arg3);
    1
}

/// Writes fixed values, starting at `+0x6B4`.
///
/// # Original (untabled)
/// - Address: `0x80C2AB00` (`d_en_bossNP`), 20 bytes.
pub unsafe fn reset_6b4_80c2ab00(this: usize) {
    write_u8(this + 0x6B4, 0);
    write_u8(this + 0x6B5, 0);
    write_u8(this + 0x6B6, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2AB20` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2ab20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2AB30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2ab30() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2AB40` (`d_en_bossNP`), 256 bytes.
pub unsafe fn step_through_8023a0b0_80c2ab40(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_2D48u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7E74usize));
    let global_2 = read_f32(platform::rel(0x80C5_7E70usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x54C) as u32, (this + 0x60C) as u32, stack as u32, 0, global, global_2);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let global_3 = read_u16(platform::rel(0x80C6_2EDEusize)) as i16 as u32;
    write_u16(this + 0x102, global_3 as u16);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x10, field_ac);
    write_f32(stack + 0x14, field_b0);
    write_f32(stack + 0x18, field_b4);
    let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_3 = method_call(0x267, 0, (stack + 0x10) as u32, 0, 0, field_b0, field_ac);
    let field_0 = read_u32(result_3 as usize);
    write_u32(this + 0x768, field_0);
    call4(0x800E_78E0, (stack + 4) as u32, result_3.wrapping_add(0x548), platform::rel(0x80C6_33D8u32), 0x8037_7DC8);
    let local_c = read_f32(stack + 4);
    write_f32(this + 0xAC, local_c);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xB0, local_10);
    let local_14 = read_f32(stack + 0xC);
    write_f32(this + 0xB4, local_14);
    write_f32(this + 0x76C, local_c);
    write_f32(this + 0x770, local_10);
    write_f32(this + 0x774, local_14);
    write_u8(this + 0x6B4, 1);
    write_u8(this + 0x6B5, 0);
    write_u8(this + 0x6B6, 0);
    1
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80C2AC40` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_1c_80c2ac40(this: usize) -> u32 {
    let object_54c = read_u32(this + 0x54C) as usize;
    let method = read_u32(object_54c + 0x1C) as usize;
    let result = call1(method, (this + 0x54C) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2AC50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2ac50() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2AE10` (`d_en_bossNP`), 2660 bytes.
pub unsafe fn step_through_virtual_80c2ae10(this: usize) {
    // A `switch` on the step word at `+0x540` (jump table `0x80C62E7C`).
    let actor = this as u32;
    let constant = |offset: u32| read_f32(platform::rel(0x80C5_7E70 + offset) as usize);
    let table = |offset: u32| platform::rel(0x80C6_2EDC + offset) as usize;
    let waited = |offset: u32| (read_u32(this + 0x75C) as i32) >= read_u32(table(offset)) as i32;
    let advance = |next: u32| {
        write_u32(this + 0x75C, u32::MAX);
        write_u32(this + 0x540, next);
    };
    // Virtual `+0x1C` of a member model or animation: its per-frame step.
    let play = |offset: usize| {
        let member = this + offset;
        let method = read_u32(read_u32(member) as usize + 0x1C);
        call1(method as usize, member as u32);
    };
    let play_pair = || {
        play(0x58C);
        play(0x5CC);
    };
    let finished = |offset: usize| call1(0x8016_9020, (this + offset) as u32) != 0;
    let pair_finished = || finished(0x644) && finished(0x67C);
    // Looks the named animation up in the resource holder at `resource`, then
    // binds it to `model` through the animation at `animation`.
    let bind = |resource: usize, name: u32, model: usize, animation: usize, slot: u32,
                rate: f32, start: f32, mode: u32| {
        let found = call2(
            0x8023_A0B0,
            (this + resource) as u32,
            platform::rel(0x80C6_2D10 + name) as u32,
        );
        let handle = platform::GuestLocal::at_frame(slot, found);
        platform::guest_fn!(0x800E_7970u32, fn(u32, u32, u32, f32, f32, u32))(
            (this + model) as u32,
            (this + animation) as u32,
            handle.as_ptr() as u32,
            rate,
            start,
            mode,
        );
    };
    // The actor's centre converted to a sound position, played as `sound`.
    let play_sound = |centre: u32, position: u32, sound: u32| {
        let centre = platform::GuestLocal::at_frame(centre, [0.0f32; 3]);
        call2(0x8006_CED0, centre.as_ptr() as u32, actor);
        let player = read_u32(0x8042_9D5C);
        let position = platform::GuestLocal::at_frame(position, [0.0f32; 2]);
        call2(0x8006_A4B0, position.as_ptr() as u32, centre.as_ptr() as u32);
        call4(0x8019_7F00, player, sound, position.as_ptr() as u32, 0);
    };
    let hold_sound = |centre: u32, position: u32, sound: u32| {
        let centre = platform::GuestLocal::at_frame(centre, [0.0f32; 3]);
        call2(0x8006_CED0, centre.as_ptr() as u32, actor);
        let id = read_u32(this);
        let player = read_u32(0x8042_9D5C);
        let position = platform::GuestLocal::at_frame(position, [0.0f32; 2]);
        call2(0x8006_A4B0, position.as_ptr() as u32, centre.as_ptr() as u32);
        call5(0x8019_8660, player, sound, id, position.as_ptr() as u32, 0);
    };
    // Moves the actor to the named node of the model at `+0x58C`.
    let follow_node = |slot: u32| {
        let node = platform::GuestLocal::at_frame(slot, [0.0f32; 3]);
        call4(
            0x800E_78E0,
            node.as_ptr() as u32,
            (this + 0x58C) as u32,
            platform::rel(0x80C6_2DFCu32) as u32,
            0x8037_7DC8,
        );
        for axis in 0..3 {
            let value = read_f32(node.as_ptr() as usize + axis * 4);
            write_f32(this + 0xAC + axis * 4, value);
        }
    };
    let players = |run: &dyn Fn(u32)| {
        for slot in 0..4u32 {
            if u32::from(read_u8(0x8042_9CA8)) & (1 << slot) != 0 {
                run(call1(0x8005_F900, slot));
            }
        }
    };
    let float_of = |address: u32| platform::guest_fn!(address, fn() -> f32)();

    match read_u32(this + 0x540) {
        0 => {
            play(0x54C);
            if !waited(0x40) {
                return;
            }
            let mut fewest = 4i32;
            let mut chosen = 0u32;
            for slot in 0..4u32 {
                if u32::from(read_u8(0x8042_9CA8)) & (1 << slot) != 0 {
                    let player = call1(0x8005_F900, slot);
                    let value = read_u32(player as usize + 0x14D4) as i32;
                    if fewest > value {
                        fewest = value;
                        chosen = player;
                    }
                }
            }
            if chosen != 0 {
                let method = read_u32(read_u32(chosen as usize + 0x60) as usize + 0x434);
                call3(method as usize, chosen, 67, 0);
            }
            advance(1);
        }
        1 => {
            play(0x54C);
            if waited(0x44) {
                advance(2);
            }
        }
        2 => {
            if waited(0x48) {
                bind(0x544, 124, 0x54C, 0x60C, 0x38, constant(0x8), read_f32(table(0x4C)), 1);
                advance(3);
            }
        }
        3 => {
            play(0x54C);
            if finished(0x60C) {
                bind(0x544, 136, 0x54C, 0x60C, 0x34, constant(0x4), read_f32(table(0x50)), 0);
                advance(4);
            }
        }
        4 => {
            play(0x54C);
            if waited(0x54) {
                players(&|player| {
                    let kind = if read_u8(player as usize + 0x348) == 0 { 147 } else { 146 };
                    call2(0x8005_2170, player, kind);
                });
                advance(5);
            }
        }
        5 => {
            play(0x54C);
            if waited(0x58) {
                bind(0x544, 156, 0x54C, 0x60C, 0x30, constant(0x4), constant(0x0), 1);
                play_sound(0xB8, 0x60, 1242);
                advance(6);
            }
        }
        6 => {
            play(0x54C);
            if !finished(0x60C) {
                return;
            }
            write_u8(this + 0x6B4, 0);
            write_u8(this + 0x6B5, 1);
            write_u8(this + 0x6B6, 1);
            bind(0x548, 168, 0x58C, 0x644, 0x2C, constant(0x4), constant(0x0), 0);
            bind(0x548, 184, 0x5CC, 0x67C, 0x28, constant(0x4), constant(0x0), 0);
            write_u16(this + 0x102, read_u16(table(0x8)));
            write_u16(this + 0x760, 0);
            write_f32(this + 0x764, constant(0x4));
            let found = call1(0x8016_2D00, read_u32(this + 0x768));
            let method = read_u32(read_u32(found as usize + 0x60) as usize + 0xD4);
            call2(method as usize, found, platform::rel(0x80C6_F014u32) as u32);
            play_sound(0xAC, 0x58, 1435);
            advance(7);
        }
        7 => {
            play_pair();
            if waited(0x5C) {
                bind(0x548, 200, 0x58C, 0x644, 0x24, constant(0xC), constant(0x0), 1);
                bind(0x548, 216, 0x5CC, 0x67C, 0x20, constant(0xC), constant(0x0), 1);
                advance(8);
            }
        }
        8 => {
            play_pair();
            follow_node(0xA0);
            hold_sound(0x94, 0x50, 1428);
            if !pair_finished() {
                return;
            }
            write_u8(this + 0x6B5, 0);
            write_u8(this + 0x6B6, 0);
            players(&|player| {
                if read_u8(player as usize + 0x348) != 1 {
                    call2(0x8005_1F30, player, 1);
                    call2(0x8005_2170, player, 146);
                }
            });
            advance(9);
        }
        9 => {
            let found = call2(0x8016_2D50, 23, 0);
            if !waited(0x60) && call1(platform::rel(0x8065_DCA0u32) as usize, found) == 0 {
                return;
            }
            let y = float_of(0x800B_30E0);
            let x = float_of(0x800B_30C0);
            let position = platform::GuestLocal::at_frame(0xC4, [x, y, constant(0x10)]);
            let made = call5(0x8006_4610, 30, 0, position.as_ptr() as u32, 0, 0);
            let method = read_u32(read_u32(made as usize + 0x60) as usize + 0xD4);
            call2(method as usize, made, platform::rel(0x8082_BD84u32) as u32);
            write_u32(this + 0x120, read_u32(this + 0x120) | 8);
            advance(10);
        }
        10 => {
            let found = call2(0x8016_2D50, 30, 0);
            for axis in 0..3 {
                let value = read_f32(found as usize + 0xAC + axis * 4);
                write_f32(this + 0xAC + axis * 4, value);
            }
            let height = platform::guest_fn!(platform::rel(0x806A_BC30u32), fn(u32) -> f32)(found);
            let highest = read_f32(this + 0x778);
            write_f32(this + 0x778, if highest < height { height } else { highest });
            if call1(platform::rel(0x806A_BBC0u32) as usize, found) == 0 {
                return;
            }
            call1(0x8016_2510, found);
            let other = call2(0x8016_2D50, 23, 0);
            call1(platform::rel(0x8065_DCB0u32) as usize, other);
            advance(11);
        }
        11 => {
            if !waited(0x64) {
                return;
            }
            write_u8(this + 0x6B5, 1);
            write_u8(this + 0x6B6, 1);
            bind(0x548, 244, 0x58C, 0x644, 0x1C, constant(0x4), constant(0x0), 1);
            bind(0x548, 260, 0x5CC, 0x67C, 0x18, constant(0x4), constant(0x0), 1);
            write_u16(this + 0x102, read_u16(table(0x70)));
            write_u16(this + 0x760, 0);
            write_f32(this + 0x764, constant(0x4));
            let offset_y = read_f32(table(0x6C));
            let offset_x = read_f32(table(0x68));
            let y = offset_y + float_of(0x800B_30E0);
            let x = offset_x + float_of(0x800B_30C0);
            let z = constant(0x14);
            write_f32(this + 0xB0, y);
            write_f32(this + 0xAC, x);
            write_f32(this + 0xB4, z);
            write_f32(this + 0x76C, x);
            write_f32(this + 0x770, y);
            write_f32(this + 0x774, z);
            advance(12);
        }
        12 => {
            play_pair();
            follow_node(0x88);
            hold_sound(0x7C, 0x48, 1427);
            if pair_finished() {
                bind(0x548, 280, 0x58C, 0x644, 0x14, constant(0x4), constant(0x0), 1);
                bind(0x548, 296, 0x5CC, 0x67C, 0x10, constant(0x4), constant(0x0), 1);
                advance(13);
            }
        }
        13 => {
            play_pair();
            if read_u32(this + 0x75C) == 100 {
                play_sound(0x70, 0x40, 1247);
            }
            if pair_finished() {
                bind(0x548, 316, 0x58C, 0x644, 0x0C, constant(0x4), constant(0x0), 0);
                bind(0x548, 336, 0x5CC, 0x67C, 0x08, constant(0x4), constant(0x0), 0);
                advance(14);
            }
        }
        _ => play_pair(),
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2B880` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2b880() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2B890` (`d_en_bossNP`), 404 bytes.
pub unsafe fn step_through_8023a0b0_80c2b890(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x548) as u32, platform::rel(0x80C6_2EB4u32));
    write_u32(stack, result);
    let global = read_f32(platform::rel(0x80C5_7E74usize));
    let global_2 = read_f32(platform::rel(0x80C5_7E70usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x58C) as u32, (this + 0x644) as u32, stack as u32, 1, global, global_2);
    let result_3 = call2(0x8023_9E30, (this + 0x548) as u32, platform::rel(0x80C6_2D60u32));
    write_u32(stack + 4, result_3);
    let result_4 = call2(0x8023_B200, (stack + 4) as u32, platform::rel(0x80C6_2EC0u32));
    let chosen: u32;
    if result_4 != 0 {
        let field_c = read_u32(result_4.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8000_D660, (this + 0x58C) as u32, chosen, 0);
    write_u8(this + 0x6B5, 1);
    let global_3 = read_f32(platform::rel(0x80C5_7E74usize));
    write_u8(this + 0x6B6, 1);
    let field_b4 = read_f32(this + 0xB4);
    let global_4 = read_u16(platform::rel(0x80C6_2F6Cusize)) as i16 as u32;
    write_u16(this + 0x102, global_4 as u16);
    let field_b0 = read_f32(this + 0xB0);
    write_u16(this + 0x760, 0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x764, global_3);
    write_u16(this + 0x100, 0);
    let global_5 = read_f32(platform::rel(0x80C6_2F50usize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C6_2F54usize));
    write_f32(this + 0xEC, global_6);
    let global_7 = read_f32(platform::rel(0x80C6_2F58usize));
    write_f32(this + 0xF0, global_7);
    let global_8 = read_f32(platform::rel(0x80C6_2F64usize));
    let global_9 = read_f32(platform::rel(0x80C6_2F60usize));
    let global_10 = read_f32(platform::rel(0x80C6_2F5Cusize));
    write_f32(this + 0xF4, global_10);
    write_f32(this + 0xF8, global_9);
    write_f32(this + 0xFC, global_8);
    let global_11 = read_f32(platform::rel(0x80C6_2F68usize));
    write_f32(this + 0x114, global_11);
    write_f32(this + 0x778, global_3);
    write_f32(stack + 0x1C, global_10);
    write_f32(stack + 0x20, global_9);
    write_f32(stack + 0x24, global_8);
    write_f32(stack + 0x28, field_ac);
    write_f32(stack + 0x2C, field_b0);
    write_f32(stack + 0x30, field_b4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call(platform::rel(0x80C6_2ECCu32), 0, (stack + 0x28) as u32, 0, 0, platform::rel(0x80C6_2EDCu32), global_3, global_9, global_10, global_11, field_b4, field_b0, field_ac);
    call2(0x8006_CED0, (stack + 0x10) as u32, this as u32);
    let global_12 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (stack + 0x10) as u32);
    let result_9 = call4(0x8019_7F00, global_12, 0x59C, (stack + 8) as u32, 0);
    let global_13 = read_f32(platform::rel(0x80C5_7E84usize));
    write_f32(this + 0xB4, global_13);
    result_9
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2BA30` (`d_en_bossNP`), 136 bytes.
pub unsafe fn step_through_8006cde0_80c2ba30(this: usize) -> u32 {
    let object_58c = read_u32(this + 0x58C) as usize;
    let method = read_u32(object_58c + 0x1C) as usize;
    call1(method, (this + 0x58C) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_ac = read_f32(this + 0xAC);
    let global = read_u16(platform::rel(0x80C6_2F6Eusize)) as i16 as u32;
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u16(this + 0x100, global.wrapping_add(field_100) as u16);
    write_f32(this + 0x76C, field_ac);
    write_f32(this + 0x770, field_b0);
    write_f32(this + 0x774, field_b4);
    let method_call = platform::guest_fn!(0x8006_4F50, fn(u32, u32, u32, f32, f32) -> u32);
    let result_4 = method_call(this as u32, 0, global, field_b0, field_ac);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2BAC0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2bac0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2BAD0` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_802dca98_80c2bad0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x60C), platform::rel(0x80C1_C840u32), 0x38, 3);
        call4(0x802D_CA98, arg3.wrapping_add(0x54C), 0x8016_9D20, 0x40, 3);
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
/// - Address: `0x80C2BB70` (`d_en_bossNP`), 1076 bytes.
pub unsafe fn step_through_80c2a4a0_80c2bb70() -> u32 {
    // The original's frame of 0x100 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 62]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C6_3238usize));
    let global_2 = read_u32(platform::rel(0x80C6_323Cusize));
    let global_3 = read_u32(platform::rel(0x80C6_3240usize));
    let global_4 = read_u32(platform::rel(0x80C6_3244usize));
    let global_5 = read_u32(platform::rel(0x80C6_3248usize));
    let global_6 = read_u32(platform::rel(0x80C6_324Cusize));
    let global_7 = read_u32(platform::rel(0x80C6_3250usize));
    let global_8 = read_u32(platform::rel(0x80C6_3254usize));
    let global_9 = read_u32(platform::rel(0x80C6_3258usize));
    write_u32(stack + 0xA8, global);
    write_u32(stack + 0xAC, global_2);
    write_u32(stack + 0xB0, global_3);
    write_u32(stack + 0xB4, global_4);
    write_u32(stack + 0xB8, global_5);
    write_u32(stack + 0xBC, global_6);
    write_u32(stack + 0xC0, global_7);
    write_u32(stack + 0xC4, global_8);
    write_u32(stack + 0xC8, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_A4A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80C6_3250u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80C6_F09Cu32), platform::rel(0x80C6_32C8u32));
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    write_u32(platform::rel(0x80C6_F0A8usize), local_c8);
    write_u32(platform::rel(0x80C6_F0ACusize), local_cc);
    write_u32(platform::rel(0x80C6_F0B0usize), local_d0);
    write_u32(platform::rel(0x80C6_F0B4usize), local_bc);
    write_u32(platform::rel(0x80C6_F0B8usize), local_c0);
    write_u32(platform::rel(0x80C6_F0BCusize), local_c4);
    write_u32(platform::rel(0x80C6_F0C0usize), local_b0);
    write_u32(platform::rel(0x80C6_F0C4usize), local_b4);
    write_u32(platform::rel(0x80C6_F0C8usize), local_b8);
    write_u32(platform::rel(0x80C6_F09Cusize), platform::rel(0x80C6_3370u32));
    write_u32(platform::rel(0x80C6_F0CCusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F09Cu32), platform::rel(0x80C2_C010u32), platform::rel(0x80C6_F090u32), local_b4, local_b0, local_c4, local_c0, local_bc);
    let global_10 = read_u32(platform::rel(0x80C6_325Cusize));
    let global_11 = read_u32(platform::rel(0x80C6_3260usize));
    let global_12 = read_u32(platform::rel(0x80C6_3264usize));
    let global_13 = read_u32(platform::rel(0x80C6_3268usize));
    let global_14 = read_u32(platform::rel(0x80C6_326Cusize));
    let global_15 = read_u32(platform::rel(0x80C6_3270usize));
    let global_16 = read_u32(platform::rel(0x80C6_3274usize));
    let global_17 = read_u32(platform::rel(0x80C6_3278usize));
    let global_18 = read_u32(platform::rel(0x80C6_327Cusize));
    write_u32(stack + 0x84, global_10);
    write_u32(stack + 0x88, global_11);
    write_u32(stack + 0x8C, global_12);
    write_u32(stack + 0x90, global_13);
    write_u32(stack + 0x94, global_14);
    write_u32(stack + 0x98, global_15);
    write_u32(stack + 0x9C, global_16);
    write_u32(stack + 0xA0, global_17);
    write_u32(stack + 0xA4, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_A4B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80C6_3274u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_F0DCu32), platform::rel(0x80C6_32F0u32));
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    write_u32(platform::rel(0x80C6_F0E8usize), local_a4);
    write_u32(platform::rel(0x80C6_F0ECusize), local_a8);
    write_u32(platform::rel(0x80C6_F0F0usize), local_ac);
    write_u32(platform::rel(0x80C6_F0F4usize), local_98);
    write_u32(platform::rel(0x80C6_F0F8usize), local_9c);
    write_u32(platform::rel(0x80C6_F0FCusize), local_a0);
    write_u32(platform::rel(0x80C6_F100usize), local_8c);
    write_u32(platform::rel(0x80C6_F104usize), local_90);
    write_u32(platform::rel(0x80C6_F108usize), local_94);
    write_u32(platform::rel(0x80C6_F0DCusize), platform::rel(0x80C6_3370u32));
    write_u32(platform::rel(0x80C6_F10Cusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F0DCu32), platform::rel(0x80C2_C010u32), platform::rel(0x80C6_F0D0u32), local_90, local_8c, local_a0, local_9c, local_98);
    let global_19 = read_u32(platform::rel(0x80C6_3280usize));
    let global_20 = read_u32(platform::rel(0x80C6_3284usize));
    let global_21 = read_u32(platform::rel(0x80C6_3288usize));
    let global_22 = read_u32(platform::rel(0x80C6_328Cusize));
    let global_23 = read_u32(platform::rel(0x80C6_3290usize));
    let global_24 = read_u32(platform::rel(0x80C6_3294usize));
    let global_25 = read_u32(platform::rel(0x80C6_3298usize));
    let global_26 = read_u32(platform::rel(0x80C6_329Cusize));
    let global_27 = read_u32(platform::rel(0x80C6_32A0usize));
    write_u32(stack + 0x60, global_19);
    write_u32(stack + 0x64, global_20);
    write_u32(stack + 0x68, global_21);
    write_u32(stack + 0x6C, global_22);
    write_u32(stack + 0x70, global_23);
    write_u32(stack + 0x74, global_24);
    write_u32(stack + 0x78, global_25);
    write_u32(stack + 0x7C, global_26);
    write_u32(stack + 0x80, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_A4C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80C6_3298u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80C6_F11Cu32), platform::rel(0x80C6_3318u32));
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    write_u32(platform::rel(0x80C6_F128usize), local_80);
    write_u32(platform::rel(0x80C6_F12Cusize), local_84);
    write_u32(platform::rel(0x80C6_F130usize), local_88);
    write_u32(platform::rel(0x80C6_F134usize), local_74);
    write_u32(platform::rel(0x80C6_F138usize), local_78);
    write_u32(platform::rel(0x80C6_F13Cusize), local_7c);
    write_u32(platform::rel(0x80C6_F140usize), local_68);
    write_u32(platform::rel(0x80C6_F144usize), local_6c);
    write_u32(platform::rel(0x80C6_F148usize), local_70);
    write_u32(platform::rel(0x80C6_F11Cusize), platform::rel(0x80C6_3370u32));
    write_u32(platform::rel(0x80C6_F14Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F11Cu32), platform::rel(0x80C2_C010u32), platform::rel(0x80C6_F110u32), local_6c, local_68, local_7c, local_78, local_74);
    let global_28 = read_u32(platform::rel(0x80C6_32A4usize));
    let global_29 = read_u32(platform::rel(0x80C6_32A8usize));
    let global_30 = read_u32(platform::rel(0x80C6_32ACusize));
    let global_31 = read_u32(platform::rel(0x80C6_32B0usize));
    let global_32 = read_u32(platform::rel(0x80C6_32B4usize));
    let global_33 = read_u32(platform::rel(0x80C6_32B8usize));
    let global_34 = read_u32(platform::rel(0x80C6_32BCusize));
    let global_35 = read_u32(platform::rel(0x80C6_32C0usize));
    let global_36 = read_u32(platform::rel(0x80C6_32C4usize));
    write_u32(stack + 0x3C, global_28);
    write_u32(stack + 0x40, global_29);
    write_u32(stack + 0x44, global_30);
    write_u32(stack + 0x48, global_31);
    write_u32(stack + 0x4C, global_32);
    write_u32(stack + 0x50, global_33);
    write_u32(stack + 0x54, global_34);
    write_u32(stack + 0x58, global_35);
    write_u32(stack + 0x5C, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_A4D0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80C6_32BCu32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_F15Cu32), platform::rel(0x80C6_3348u32));
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    write_u32(platform::rel(0x80C6_F168usize), local_5c);
    write_u32(platform::rel(0x80C6_F16Cusize), local_60);
    write_u32(platform::rel(0x80C6_F170usize), local_64);
    write_u32(platform::rel(0x80C6_F174usize), local_50);
    write_u32(platform::rel(0x80C6_F178usize), local_54);
    write_u32(platform::rel(0x80C6_F17Cusize), local_58);
    write_u32(platform::rel(0x80C6_F180usize), local_44);
    write_u32(platform::rel(0x80C6_F184usize), local_48);
    write_u32(platform::rel(0x80C6_F188usize), local_4c);
    write_u32(platform::rel(0x80C6_F15Cusize), platform::rel(0x80C6_3370u32));
    write_u32(platform::rel(0x80C6_F18Cusize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80C6_F15Cu32), platform::rel(0x80C2_C010u32), platform::rel(0x80C6_F150u32), local_48, local_44, local_58, local_54, local_50);
    let global_37 = u32::from(read_u8(platform::rel(0x80C6_F190usize)));
    let chosen: u32;
    if (global_37 as i8 as u32) == 0 {
        let global_38 = read_f32(platform::rel(0x80C5_7E74usize));
        let global_39 = read_f32(platform::rel(0x80C5_7E88usize));
        let global_40 = read_f32(platform::rel(0x80C5_7E94usize));
        let global_41 = read_f32(platform::rel(0x80C5_7E8Cusize));
        let global_42 = read_f32(platform::rel(0x80C5_7E90usize));
        let global_43 = read_f32(platform::rel(0x80C5_7E98usize));
        let global_44 = read_f32(platform::rel(0x80C5_7E9Cusize));
        let global_45 = read_f32(platform::rel(0x80C5_7E70usize));
        let global_46 = read_f32(platform::rel(0x80C5_7EA0usize));
        write_f32(stack + 0x30, global_38);
        write_f32(stack + 0x34, global_39);
        write_f32(stack + 0x38, global_38);
        write_f32(platform::rel(0x80C6_2F00usize), global_38);
        write_f32(platform::rel(0x80C6_2F04usize), global_39);
        write_f32(platform::rel(0x80C6_2F08usize), global_38);
        write_f32(stack + 0x10, global_38);
        write_f32(stack + 0x14, global_39);
        write_f32(platform::rel(0x80C6_2F0Cusize), global_38);
        write_f32(platform::rel(0x80C6_2F10usize), global_39);
        write_f32(stack + 8, global_41);
        write_f32(stack + 0xC, global_42);
        write_f32(platform::rel(0x80C6_2F14usize), global_41);
        write_f32(platform::rel(0x80C6_2F18usize), global_42);
        write_f32(stack, global_40);
        write_f32(stack + 4, global_40);
        write_f32(platform::rel(0x80C6_2F44usize), global_40);
        write_f32(platform::rel(0x80C6_2F48usize), global_40);
        write_f32(stack + 0x24, global_43);
        write_f32(stack + 0x28, global_44);
        write_f32(stack + 0x2C, global_38);
        write_f32(platform::rel(0x80C6_2F50usize), global_43);
        write_f32(platform::rel(0x80C6_2F54usize), global_44);
        write_f32(platform::rel(0x80C6_2F58usize), global_38);
        write_f32(stack + 0x18, global_45);
        write_f32(stack + 0x1C, global_46);
        write_f32(stack + 0x20, global_38);
        write_f32(platform::rel(0x80C6_2F5Cusize), global_45);
        write_f32(platform::rel(0x80C6_2F60usize), global_46);
        write_f32(platform::rel(0x80C6_2F64usize), global_38);
        write_u8(platform::rel(0x80C6_F190usize), 1);
        chosen = platform::rel(0x80C6_2EDCu32);
    } else {
        chosen = result_12;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C2BFB0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c2bfb0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C2C070` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c2c150_80c2c070(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_C150usize), field_30);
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
/// - Address: `0x80C2C2C0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c2c2c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2C490` (`d_en_bossNP`), 316 bytes.
pub unsafe fn step_through_80c2c5d0_80c2c490(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80C2_C5D0usize), this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0xC, field_ac);
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, field_b4);
    let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call(0x267, 0, (stack + 0xC) as u32, 0, 0, field_b0, field_ac);
    let field_0 = read_u32(result_2 as usize);
    write_u32(this + 0x630, field_0);
    call4(0x800E_78E0, stack as u32, result_2.wrapping_add(0x548), platform::rel(0x80C6_33D8u32), 0x8037_7DC8);
    let local_8 = read_f32(stack);
    write_f32(this + 0xAC, local_8);
    let local_c = read_f32(stack + 4);
    write_f32(this + 0xB0, local_c);
    let global = read_f32(platform::rel(0x80C5_7EC0usize));
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xB4, local_10);
    let global_2 = read_f32(platform::rel(0x80C6_34ACusize));
    write_f32(this + 0xD0, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_34B0usize));
    write_f32(this + 0xD4, global_3);
    let global_4 = read_f32(platform::rel(0x80C6_34B4usize));
    write_f32(this + 0xD8, global_4);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_u16(this + 0x628, 0);
    write_f32(this + 0x62C, global);
    let global_5 = read_f32(platform::rel(0x80C6_34A8usize));
    write_f32(this + 0xDC, global_5);
    write_f32(this + 0xE0, global_5);
    write_f32(this + 0xE4, global_5);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    let global_6 = read_f32(platform::rel(0x80C6_34C4usize));
    let global_7 = read_f32(platform::rel(0x80C6_34C0usize));
    let global_8 = read_f32(platform::rel(0x80C6_34BCusize));
    let global_9 = read_f32(platform::rel(0x80C6_34B8usize));
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_8);
    write_f32(this + 0x318, global_7);
    write_f32(this + 0x31C, global_6);
    write_u8(this + 0x634, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80C6_F1B0u32), platform::rel(0x80C5_0000u32), platform::rel(0x80C6_34A4u32), global_8, global_7, global_6);
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x80C2C6F0` (`d_en_bossNP`), 432 bytes.
pub unsafe fn call_slot_10_80c2c6f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_624 = read_u32(this + 0x624);
    write_u32(this + 0x624, field_624.wrapping_add(1));
    1
}

/// Calls `0x80C2C750`.
///
/// # Original (untabled)
/// - Address: `0x80C2C740` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80c2c750_80c2c740(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80C2_C750usize), arg3);
    result
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2C750` (`d_en_bossNP`), 336 bytes.
pub unsafe fn step_through_8016a150_80c2c750(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8016_A150, (this + 0x548) as u32, (this + 0xDC) as u32);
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
    let local_28 = read_f32(stack + 0x20);
    let local_2c = read_f32(stack + 0x24);
    let global = read_f32(platform::rel(0x80C6_34B4usize));
    let global_2 = read_f32(platform::rel(0x80C6_34B0usize));
    let global_3 = read_f32(platform::rel(0x80C6_34ACusize));
    write_f32(stack + 0x14, global_3);
    let local_30 = read_f32(stack + 0x28);
    write_f32(stack + 0x18, global_2);
    write_f32(stack + 0x1C, global);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x5F4) as u32, platform::rel(0x80C6_34A4u32), local_28, local_2c, local_30, global_2);
    let local_24 = read_f32(stack + 0x1C);
    let local_20 = read_f32(stack + 0x18);
    let local_1c = read_f32(stack + 0x14);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x60) as u32, local_1c, local_20, local_24);
    call3(0x801C_0540, (this + 0x5F4) as u32, (stack + 0x60) as u32, (this + 0x5F4) as u32);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack + 8, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x5F4) as u32, (stack + 8) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x5F4) as u32, (stack + 4) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x5F4) as u32, stack as u32);
    let local_24_2 = read_f32(stack + 0x1C);
    let local_20_2 = read_f32(stack + 0x18);
    let local_1c_2 = read_f32(stack + 0x14);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x30) as u32, -local_1c_2, -local_20_2, -local_24_2);
    call3(0x801C_0540, (this + 0x5F4) as u32, (stack + 0x30) as u32, (this + 0x5F4) as u32);
    call2(0x8016_A170, (this + 0x548) as u32, (this + 0x5F4) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x548) as u32, 0);
    result_12
}

/// Calls `0x800E78E0`.
///
/// # Original (untabled)
/// - Address: `0x80C2C900` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_800e78e0_80c2c900(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call4(0x800E_78E0, stack as u32, arg4.wrapping_add(0x548), platform::rel(0x80C6_3414u32), 0x8037_7DC8);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    write_f32(this, local_8);
    write_f32(this + 4, local_c);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2C960` (`d_en_bossNP`), 184 bytes.
pub unsafe fn step_through_8023a0b0_80c2c960(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_3408u32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7EC0usize));
    let global_2 = read_f32(platform::rel(0x80C5_7EC4usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x588) as u32, (stack + 4) as u32, 0, global, global_2);
    let result_3 = call2(0x8023_A200, (this + 0x544) as u32, platform::rel(0x80C6_3408u32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7EC0usize));
    let global_4 = read_f32(platform::rel(0x80C5_7EC4usize));
    let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x5C0) as u32, stack as u32, 0, 0, global_3, global_4);
    let global_5 = read_u16(platform::rel(0x80C6_34C8usize)) as i16 as u32;
    write_u16(this + 0x102, global_5 as u16);
    platform::rel(0x80C6_34A4u32)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2CA20` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_virtual_80c2ca20(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let object_5c0 = read_u32(this + 0x5C0) as usize;
    let method_2 = read_u32(object_5c0 + 0x14) as usize;
    call1(method_2, (this + 0x5C0) as u32);
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80C6_34CCusize));
    let field_38 = read_f32(pointer + 0x38);
    let field_40 = read_f32(pointer + 0x40);
    let field_ac = read_f32(this + 0xAC);
    let chosen: u32;
    if field_ac <= fadds(f64::from(global), f64::from(fadds(f64::from(field_38), f64::from(field_40)))) {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let field_634 = u32::from(read_u8(this + 0x634));
        let chosen_3: u32;
        if field_634 == 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60 + 0xD4) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32, f32, f32) -> u32);
            let result_3 = method_call(this as u32, platform::rel(0x80C6_F1F0u32), field_ac, field_40, global);
            chosen_3 = result_3;
        } else {
            chosen_3 = pointer as u32;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = pointer as u32;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2CAE0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2cae0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2CD00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2cd00() {
}

/// Stores 3 fields, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80C2CD10` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_102_80c2cd10(this: usize) {
    let global = read_u16(platform::rel(0x80C6_34C8usize)) as i16 as u32;
    write_u16(this + 0x102, global as u16);
    write_u32(this + 0x624, 0xFFFF_FFFF);
    write_u32(this + 0x540, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2CE40` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2ce40() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2CE50` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_80162d00_80c2ce50(this: usize) -> u32 {
    write_u16(this + 0x102, 0);
    let field_630 = read_u32(this + 0x630);
    let result = call1(0x8016_2D00, field_630);
    let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, result, platform::rel(0x80C6_F054u32));
    write_u8(this + 0x634, 1);
    write_u32(this + 0x624, 0xFFFF_FFFF);
    write_u32(this + 0x540, 0);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2CEC0` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_80162d00_80c2cec0(this: usize) -> u32 {
    let field_540 = read_u32(this + 0x540);
    let chosen: u32;
    if field_540 == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x1C) as usize;
        call1(method, (this + 0x548) as u32);
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0 + 0x14) as usize;
        call1(method_2, (this + 0x5C0) as u32);
        let field_630 = read_u32(this + 0x630);
        let result_3 = call1(0x8016_2D00, field_630);
        let object_394 = read_u32(result_3.wrapping_add(0x394) as usize) as usize;
        let method_3 = read_u32(object_394 + 0x28) as usize;
        let result_4 = call1(method_3, result_3.wrapping_add(0x394));
        let vtable = read_u32(result_4 as usize) as usize;
        let method_4 = read_u32(vtable + 0x14) as usize;
        let result_5 = call2(method_4, result_4, platform::rel(0x80C6_F054u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            let field_540_2 = read_u32(result_3.wrapping_add(0x540) as usize);
            let chosen_3: u32;
            if field_540_2 == 1 {
                chosen_3 = 1;
            } else {
                chosen_3 = 0;
            }
            chosen_2 = chosen_3;
        } else {
            chosen_2 = 0;
        }
        if chosen_2 == 0 {
            return result_5;
        }
        write_u32(this + 0x624, 0xFFFF_FFFF);
        write_u32(this + 0x540, 1);
        chosen = 0xFFFF_FFFF;
    } else {
        let object_548_2 = read_u32(this + 0x548) as usize;
        let method_5 = read_u32(object_548_2 + 0x1C) as usize;
        call1(method_5, (this + 0x548) as u32);
        let object_5c0_2 = read_u32(this + 0x5C0) as usize;
        let method_6 = read_u32(object_5c0_2 + 0x14) as usize;
        let result_7 = call1(method_6, (this + 0x5C0) as u32);
        chosen = result_7;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2CFD0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2cfd0() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2CFE0` (`d_en_bossNP`), 264 bytes.
pub unsafe fn step_through_8023a0b0_80c2cfe0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    write_u16(this + 0x102, 0);
    let result = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_342Cu32));
    write_u32(stack + 4, result);
    let global = read_f32(platform::rel(0x80C5_7EC0usize));
    let global_2 = read_f32(platform::rel(0x80C5_7EC4usize));
    let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x588) as u32, (stack + 4) as u32, 1, global, global_2);
    let result_3 = call2(0x8023_A200, (this + 0x544) as u32, platform::rel(0x80C6_342Cu32));
    write_u32(stack, result_3);
    let global_3 = read_f32(platform::rel(0x80C5_7EC0usize));
    let global_4 = read_f32(platform::rel(0x80C5_7EC4usize));
    let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (this + 0x5C0) as u32, stack as u32, 1, 0, global_3, global_4);
    let global_5 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_5, 0x302, (stack + 8) as u32, 0);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80C6_F198u32), 0, 0);
    call3(0x800D_98C0, (this + 0x2DC) as u32, this as u32, 1);
    write_u8(this + 0x634, 1);
    write_u32(this + 0x624, 0xFFFF_FFFF);
    write_u32(this + 0x540, 0);
    1
}

/// Runs 29 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2D0F0` (`d_en_bossNP`), 812 bytes.
pub unsafe fn step_through_80169020_80c2d0f0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_540 = read_u32(this + 0x540);
    let chosen: u32;
    if field_540 == 0 {
        let object_548 = read_u32(this + 0x548) as usize;
        let method = read_u32(object_548 + 0x1C) as usize;
        call1(method, (this + 0x548) as u32);
        let object_5c0 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0 + 0x14) as usize;
        call1(method_2, (this + 0x5C0) as u32);
        let result_3 = call1(0x8016_9020, (this + 0x588) as u32);
        if result_3 == 0 {
            return result_3;
        }
        let result_4 = call2(0x8016_6F20, (this + 0x5C0) as u32, 0);
        if result_4 == 0 {
            return result_4;
        }
        let result_5 = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_343Cu32));
        write_u32(stack + 0x14, result_5);
        let global = read_f32(platform::rel(0x80C5_7EC0usize));
        let global_2 = read_f32(platform::rel(0x80C5_7EC4usize));
        let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x548) as u32, (this + 0x588) as u32, (stack + 0x14) as u32, 1, global, global_2);
        let result_7 = call2(0x8023_A200, (this + 0x544) as u32, platform::rel(0x80C6_343Cu32));
        write_u32(stack + 0x10, result_7);
        let global_3 = read_f32(platform::rel(0x80C5_7EC0usize));
        let global_4 = read_f32(platform::rel(0x80C5_7EC4usize));
        let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        method_call((this + 0x548) as u32, (this + 0x5C0) as u32, (stack + 0x10) as u32, 1, 0, global_3, global_4);
        let global_5 = read_f32(platform::rel(0x80C5_7EC0usize));
        let global_6 = read_f32(platform::rel(0x80C6_34D8usize));
        write_f32(this + 0xEC, global_6);
        write_f32(this + 0xE8, global_5);
        write_f32(this + 0xF0, global_5);
        write_f32(this + 0xF8, global_6);
        write_u32(this + 0x540, 1);
        chosen = platform::rel(0x80C6_34A4u32);
    } else {
        let chosen_2: u32;
        if field_540 == 1 {
            let object_548_2 = read_u32(this + 0x548) as usize;
            let method_3 = read_u32(object_548_2 + 0x1C) as usize;
            call1(method_3, (this + 0x548) as u32);
            let object_5c0_2 = read_u32(this + 0x5C0) as usize;
            let method_4 = read_u32(object_5c0_2 + 0x14) as usize;
            call1(method_4, (this + 0x5C0) as u32);
            call1(0x8009_55F0, this as u32);
            let field_b4 = read_f32(this + 0xB4);
            let field_b0 = read_f32(this + 0xB0);
            let field_ac = read_f32(this + 0xAC);
            write_f32(stack + 0x20, field_ac);
            write_f32(stack + 0x24, field_b0);
            write_f32(stack + 0x28, field_b4);
            let object_638 = read_u32(this + 0x638) as usize;
            let method_5 = read_u32(object_638 + 0xA0) as usize;
            let method_call = platform::guest_fn!(method_5, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x638) as u32, platform::rel(0x80C6_344Cu32), 0, (stack + 0x20) as u32, 0, 0, field_b0, field_ac);
            let result_13 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
            if result_13 == 0 {
                return result_13;
            }
            let result_14 = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_3460u32));
            write_u32(stack + 0xC, result_14);
            let global_7 = read_f32(platform::rel(0x80C5_7EC0usize));
            let global_8 = read_f32(platform::rel(0x80C5_7EC4usize));
            let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x548) as u32, (this + 0x588) as u32, (stack + 0xC) as u32, 1, global_7, global_8);
            let result_16 = call2(0x8023_A200, (this + 0x544) as u32, platform::rel(0x80C6_3460u32));
            write_u32(stack + 8, result_16);
            let global_9 = read_f32(platform::rel(0x80C5_7EC0usize));
            let global_10 = read_f32(platform::rel(0x80C5_7EC4usize));
            let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
            method_call((this + 0x548) as u32, (this + 0x5C0) as u32, (stack + 8) as u32, 1, 0, global_9, global_10);
            let global_11 = read_u32(0x8042_9D5C);
            call2(0x8006_A4B0, (stack + 0x18) as u32, (this + 0xAC) as u32);
            let result_19 = call4(0x8019_7F00, global_11, 0x303, (stack + 0x18) as u32, 0);
            write_u32(this + 0x540, 2);
            chosen_2 = result_19;
        } else {
            let chosen_3: u32;
            if field_540 == 2 {
                let object_548_3 = read_u32(this + 0x548) as usize;
                let method_6 = read_u32(object_548_3 + 0x1C) as usize;
                call1(method_6, (this + 0x548) as u32);
                let object_5c0_3 = read_u32(this + 0x5C0) as usize;
                let method_7 = read_u32(object_5c0_3 + 0x14) as usize;
                call1(method_7, (this + 0x5C0) as u32);
                let result_22 = call1(0x8016_9020, (this + 0x588) as u32);
                if result_22 == 0 {
                    return result_22;
                }
                let result_23 = call2(0x8016_6F20, (this + 0x5C0) as u32, 0);
                if result_23 == 0 {
                    return result_23;
                }
                let result_24 = call2(0x8023_A0B0, (this + 0x544) as u32, platform::rel(0x80C6_3470u32));
                write_u32(stack + 4, result_24);
                let global_12 = read_f32(platform::rel(0x80C5_7EC0usize));
                let global_13 = read_f32(platform::rel(0x80C5_7EC4usize));
                let method_call = platform::guest_fn!(0x800E_7970, fn(u32, u32, u32, u32, f32, f32) -> u32);
                method_call((this + 0x548) as u32, (this + 0x588) as u32, (stack + 4) as u32, 0, global_12, global_13);
                let result_26 = call2(0x8023_A200, (this + 0x544) as u32, platform::rel(0x80C6_3470u32));
                write_u32(stack, result_26);
                let global_14 = read_f32(platform::rel(0x80C5_7EC0usize));
                let global_15 = read_f32(platform::rel(0x80C5_7EC4usize));
                let method_call = platform::guest_fn!(0x800E_79F0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
                let result_27 = method_call((this + 0x548) as u32, (this + 0x5C0) as u32, stack as u32, 0, 0, global_14, global_15);
                write_u32(this + 0x540, 3);
                chosen_3 = result_27;
            } else {
                let object_548_4 = read_u32(this + 0x548) as usize;
                let method_8 = read_u32(object_548_4 + 0x1C) as usize;
                call1(method_8, (this + 0x548) as u32);
                let object_5c0_4 = read_u32(this + 0x5C0) as usize;
                let method_9 = read_u32(object_5c0_4 + 0x14) as usize;
                let result_29 = call1(method_9, (this + 0x5C0) as u32);
                chosen_3 = result_29;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2D420` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2d420() {
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80C2D430` (`d_en_bossNP`), 24 bytes.
pub unsafe fn reset_102_80c2d430(this: usize) {
    write_u16(this + 0x102, 0);
    write_u32(this + 0x624, 0xFFFF_FFFF);
    write_u32(this + 0x540, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2DAB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2dab0() {
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2DAC0` (`d_en_bossNP`), 168 bytes.
pub unsafe fn step_through_802dca98_80c2dac0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x638), platform::rel(0x80C0_05B0u32), 0x128, 1);
        call2(0x8016_6A70, arg3.wrapping_add(0x5C0), 0xFFFF_FFFF);
        if arg3.wrapping_add(0x588) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2DB70` (`d_en_bossNP`), 1400 bytes.
pub unsafe fn step_through_80c2c430_80c2db70() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C6_37C8usize));
    let global_2 = read_u32(platform::rel(0x80C6_37CCusize));
    let global_3 = read_u32(platform::rel(0x80C6_37D0usize));
    let global_4 = read_u32(platform::rel(0x80C6_37D4usize));
    let global_5 = read_u32(platform::rel(0x80C6_37D8usize));
    let global_6 = read_u32(platform::rel(0x80C6_37DCusize));
    let global_7 = read_u32(platform::rel(0x80C6_37E0usize));
    let global_8 = read_u32(platform::rel(0x80C6_37E4usize));
    let global_9 = read_u32(platform::rel(0x80C6_37E8usize));
    write_u32(stack + 0xD0, global);
    write_u32(stack + 0xD4, global_2);
    write_u32(stack + 0xD8, global_3);
    write_u32(stack + 0xDC, global_4);
    write_u32(stack + 0xE0, global_5);
    write_u32(stack + 0xE4, global_6);
    write_u32(stack + 0xE8, global_7);
    write_u32(stack + 0xEC, global_8);
    write_u32(stack + 0xF0, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C430usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80C6_37E0u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80C6_F1B0u32), platform::rel(0x80C6_38A0u32));
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_f8 = read_u32(stack + 0xF0);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    let local_ec = read_u32(stack + 0xE4);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_e0 = read_u32(stack + 0xD8);
    write_u32(platform::rel(0x80C6_F1BCusize), local_f0);
    write_u32(platform::rel(0x80C6_F1C0usize), local_f4);
    write_u32(platform::rel(0x80C6_F1C4usize), local_f8);
    write_u32(platform::rel(0x80C6_F1C8usize), local_e4);
    write_u32(platform::rel(0x80C6_F1CCusize), local_e8);
    write_u32(platform::rel(0x80C6_F1D0usize), local_ec);
    write_u32(platform::rel(0x80C6_F1D4usize), local_d8);
    write_u32(platform::rel(0x80C6_F1D8usize), local_dc);
    write_u32(platform::rel(0x80C6_F1DCusize), local_e0);
    write_u32(platform::rel(0x80C6_F1B0usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F1E0usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F1B0u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F1A4u32), local_dc, local_d8, local_ec, local_e8, local_e4);
    let global_10 = read_u32(platform::rel(0x80C6_37ECusize));
    let global_11 = read_u32(platform::rel(0x80C6_37F0usize));
    let global_12 = read_u32(platform::rel(0x80C6_37F4usize));
    let global_13 = read_u32(platform::rel(0x80C6_37F8usize));
    let global_14 = read_u32(platform::rel(0x80C6_37FCusize));
    let global_15 = read_u32(platform::rel(0x80C6_3800usize));
    let global_16 = read_u32(platform::rel(0x80C6_3804usize));
    let global_17 = read_u32(platform::rel(0x80C6_3808usize));
    let global_18 = read_u32(platform::rel(0x80C6_380Cusize));
    write_u32(stack + 0xAC, global_10);
    write_u32(stack + 0xB0, global_11);
    write_u32(stack + 0xB4, global_12);
    write_u32(stack + 0xB8, global_13);
    write_u32(stack + 0xBC, global_14);
    write_u32(stack + 0xC0, global_15);
    write_u32(stack + 0xC4, global_16);
    write_u32(stack + 0xC8, global_17);
    write_u32(stack + 0xCC, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C440usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80C6_3804u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_F1F0u32), platform::rel(0x80C6_38C8u32));
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_d4 = read_u32(stack + 0xCC);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    let local_c8 = read_u32(stack + 0xC0);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_bc = read_u32(stack + 0xB4);
    write_u32(platform::rel(0x80C6_F1FCusize), local_cc);
    write_u32(platform::rel(0x80C6_F200usize), local_d0);
    write_u32(platform::rel(0x80C6_F204usize), local_d4);
    write_u32(platform::rel(0x80C6_F208usize), local_c0);
    write_u32(platform::rel(0x80C6_F20Cusize), local_c4);
    write_u32(platform::rel(0x80C6_F210usize), local_c8);
    write_u32(platform::rel(0x80C6_F214usize), local_b4);
    write_u32(platform::rel(0x80C6_F218usize), local_b8);
    write_u32(platform::rel(0x80C6_F21Cusize), local_bc);
    write_u32(platform::rel(0x80C6_F1F0usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F220usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F1F0u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F1E4u32), local_b8, local_b4, local_c8, local_c4, local_c0);
    let global_19 = read_u32(platform::rel(0x80C6_3810usize));
    let global_20 = read_u32(platform::rel(0x80C6_3814usize));
    let global_21 = read_u32(platform::rel(0x80C6_3818usize));
    let global_22 = read_u32(platform::rel(0x80C6_381Cusize));
    let global_23 = read_u32(platform::rel(0x80C6_3820usize));
    let global_24 = read_u32(platform::rel(0x80C6_3824usize));
    let global_25 = read_u32(platform::rel(0x80C6_3828usize));
    let global_26 = read_u32(platform::rel(0x80C6_382Cusize));
    let global_27 = read_u32(platform::rel(0x80C6_3830usize));
    write_u32(stack + 0x88, global_19);
    write_u32(stack + 0x8C, global_20);
    write_u32(stack + 0x90, global_21);
    write_u32(stack + 0x94, global_22);
    write_u32(stack + 0x98, global_23);
    write_u32(stack + 0x9C, global_24);
    write_u32(stack + 0xA0, global_25);
    write_u32(stack + 0xA4, global_26);
    write_u32(stack + 0xA8, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C450usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80C6_3828u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80C6_F230u32), platform::rel(0x80C6_38F0u32));
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    let local_a4 = read_u32(stack + 0x9C);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_98 = read_u32(stack + 0x90);
    write_u32(platform::rel(0x80C6_F23Cusize), local_a8);
    write_u32(platform::rel(0x80C6_F240usize), local_ac);
    write_u32(platform::rel(0x80C6_F244usize), local_b0);
    write_u32(platform::rel(0x80C6_F248usize), local_9c);
    write_u32(platform::rel(0x80C6_F24Cusize), local_a0);
    write_u32(platform::rel(0x80C6_F250usize), local_a4);
    write_u32(platform::rel(0x80C6_F254usize), local_90);
    write_u32(platform::rel(0x80C6_F258usize), local_94);
    write_u32(platform::rel(0x80C6_F25Cusize), local_98);
    write_u32(platform::rel(0x80C6_F230usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F260usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F230u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F224u32), local_94, local_90, local_a4, local_a0, local_9c);
    let global_28 = read_u32(platform::rel(0x80C6_3834usize));
    let global_29 = read_u32(platform::rel(0x80C6_3838usize));
    let global_30 = read_u32(platform::rel(0x80C6_383Cusize));
    let global_31 = read_u32(platform::rel(0x80C6_3840usize));
    let global_32 = read_u32(platform::rel(0x80C6_3844usize));
    let global_33 = read_u32(platform::rel(0x80C6_3848usize));
    let global_34 = read_u32(platform::rel(0x80C6_384Cusize));
    let global_35 = read_u32(platform::rel(0x80C6_3850usize));
    let global_36 = read_u32(platform::rel(0x80C6_3854usize));
    write_u32(stack + 0x64, global_28);
    write_u32(stack + 0x68, global_29);
    write_u32(stack + 0x6C, global_30);
    write_u32(stack + 0x70, global_31);
    write_u32(stack + 0x74, global_32);
    write_u32(stack + 0x78, global_33);
    write_u32(stack + 0x7C, global_34);
    write_u32(stack + 0x80, global_35);
    write_u32(stack + 0x84, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C460usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80C6_384Cu32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_F270u32), platform::rel(0x80C6_3918u32));
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_8c = read_u32(stack + 0x84);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    let local_80 = read_u32(stack + 0x78);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_74 = read_u32(stack + 0x6C);
    write_u32(platform::rel(0x80C6_F27Cusize), local_84);
    write_u32(platform::rel(0x80C6_F280usize), local_88);
    write_u32(platform::rel(0x80C6_F284usize), local_8c);
    write_u32(platform::rel(0x80C6_F288usize), local_78);
    write_u32(platform::rel(0x80C6_F28Cusize), local_7c);
    write_u32(platform::rel(0x80C6_F290usize), local_80);
    write_u32(platform::rel(0x80C6_F294usize), local_6c);
    write_u32(platform::rel(0x80C6_F298usize), local_70);
    write_u32(platform::rel(0x80C6_F29Cusize), local_74);
    write_u32(platform::rel(0x80C6_F270usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F2A0usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F270u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F264u32), local_70, local_6c, local_80, local_7c, local_78);
    let global_37 = read_u32(platform::rel(0x80C6_3858usize));
    let global_38 = read_u32(platform::rel(0x80C6_385Cusize));
    let global_39 = read_u32(platform::rel(0x80C6_3860usize));
    let global_40 = read_u32(platform::rel(0x80C6_3864usize));
    let global_41 = read_u32(platform::rel(0x80C6_3868usize));
    let global_42 = read_u32(platform::rel(0x80C6_386Cusize));
    let global_43 = read_u32(platform::rel(0x80C6_3870usize));
    let global_44 = read_u32(platform::rel(0x80C6_3874usize));
    let global_45 = read_u32(platform::rel(0x80C6_3878usize));
    write_u32(stack + 0x40, global_37);
    write_u32(stack + 0x44, global_38);
    write_u32(stack + 0x48, global_39);
    write_u32(stack + 0x4C, global_40);
    write_u32(stack + 0x50, global_41);
    write_u32(stack + 0x54, global_42);
    write_u32(stack + 0x58, global_43);
    write_u32(stack + 0x5C, global_44);
    write_u32(stack + 0x60, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C470usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x80C6_3870u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80C6_F2B0u32), platform::rel(0x80C6_3940u32));
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_68 = read_u32(stack + 0x60);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    let local_5c = read_u32(stack + 0x54);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_50 = read_u32(stack + 0x48);
    write_u32(platform::rel(0x80C6_F2BCusize), local_60);
    write_u32(platform::rel(0x80C6_F2C0usize), local_64);
    write_u32(platform::rel(0x80C6_F2C4usize), local_68);
    write_u32(platform::rel(0x80C6_F2C8usize), local_54);
    write_u32(platform::rel(0x80C6_F2CCusize), local_58);
    write_u32(platform::rel(0x80C6_F2D0usize), local_5c);
    write_u32(platform::rel(0x80C6_F2D4usize), local_48);
    write_u32(platform::rel(0x80C6_F2D8usize), local_4c);
    write_u32(platform::rel(0x80C6_F2DCusize), local_50);
    write_u32(platform::rel(0x80C6_F2B0usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F2E0usize), result_13);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F2B0u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F2A4u32), local_4c, local_48, local_5c, local_58, local_54);
    let global_46 = read_u32(platform::rel(0x80C6_387Cusize));
    let global_47 = read_u32(platform::rel(0x80C6_3880usize));
    let global_48 = read_u32(platform::rel(0x80C6_3884usize));
    let global_49 = read_u32(platform::rel(0x80C6_3888usize));
    let global_50 = read_u32(platform::rel(0x80C6_388Cusize));
    let global_51 = read_u32(platform::rel(0x80C6_3890usize));
    let global_52 = read_u32(platform::rel(0x80C6_3894usize));
    let global_53 = read_u32(platform::rel(0x80C6_3898usize));
    let global_54 = read_u32(platform::rel(0x80C6_389Cusize));
    write_u32(stack + 0x1C, global_46);
    write_u32(stack + 0x20, global_47);
    write_u32(stack + 0x24, global_48);
    write_u32(stack + 0x28, global_49);
    write_u32(stack + 0x2C, global_50);
    write_u32(stack + 0x30, global_51);
    write_u32(stack + 0x34, global_52);
    write_u32(stack + 0x38, global_53);
    write_u32(stack + 0x3C, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_C480usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80C6_3894u32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80C6_F2F0u32), platform::rel(0x80C6_3970u32));
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_44 = read_u32(stack + 0x3C);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    let local_38 = read_u32(stack + 0x30);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_2c = read_u32(stack + 0x24);
    write_u32(platform::rel(0x80C6_F2FCusize), local_3c);
    write_u32(platform::rel(0x80C6_F300usize), local_40);
    write_u32(platform::rel(0x80C6_F304usize), local_44);
    write_u32(platform::rel(0x80C6_F308usize), local_30);
    write_u32(platform::rel(0x80C6_F30Cusize), local_34);
    write_u32(platform::rel(0x80C6_F310usize), local_38);
    write_u32(platform::rel(0x80C6_F314usize), local_24);
    write_u32(platform::rel(0x80C6_F318usize), local_28);
    write_u32(platform::rel(0x80C6_F31Cusize), local_2c);
    write_u32(platform::rel(0x80C6_F2F0usize), platform::rel(0x80C6_3998u32));
    write_u32(platform::rel(0x80C6_F320usize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80C6_F2F0u32), platform::rel(0x80C2_E150u32), platform::rel(0x80C6_F2E4u32), local_28, local_24, local_38, local_34, local_30);
    let global_55 = u32::from(read_u8(platform::rel(0x80C6_F324usize)));
    let chosen: u32;
    if (global_55 as i8 as u32) == 0 {
        let global_56 = read_f32(platform::rel(0x80C5_7EC0usize));
        let global_57 = read_f32(platform::rel(0x80C5_7ED4usize));
        let global_58 = read_f32(platform::rel(0x80C5_7ED8usize));
        let global_59 = read_f32(platform::rel(0x80C5_7EDCusize));
        write_f32(stack + 0x10, global_56);
        write_f32(stack + 0x14, global_57);
        write_f32(stack + 0x18, global_56);
        write_f32(platform::rel(0x80C6_34ACusize), global_56);
        write_f32(platform::rel(0x80C6_34B0usize), global_57);
        write_f32(platform::rel(0x80C6_34B4usize), global_56);
        write_f32(stack + 8, global_56);
        write_f32(stack + 0xC, global_57);
        write_f32(platform::rel(0x80C6_34B8usize), global_56);
        write_f32(platform::rel(0x80C6_34BCusize), global_57);
        write_f32(stack, global_58);
        write_f32(stack + 4, global_59);
        write_f32(platform::rel(0x80C6_34C0usize), global_58);
        write_f32(platform::rel(0x80C6_34C4usize), global_59);
        write_u8(platform::rel(0x80C6_F324usize), 1);
        chosen = platform::rel(0x80C6_34A4u32);
    } else {
        chosen = result_18;
    }
    chosen
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C2E0F0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c2e0f0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C2E1B0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c2e290_80c2e1b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_E290usize), field_30);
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
/// - Address: `0x80C2E400` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c2e400(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80095950`.
///
/// # Original (untabled)
/// - Address: `0x80C2E4C0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_80095950_80c2e4c0(arg3: u32) -> u32 {
    let result = call1(0x8009_5950, arg3);
    result
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x80C2E7A0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn get_7a8_80c2e7a0(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Calls `0x8009B780`.
///
/// # Original (untabled)
/// - Address: `0x80C2E7B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009b780_80c2e7b0(arg3: u32) -> u32 {
    let result = call1(0x8009_B780, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2E7C0` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_800a42b0_80c2e7c0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7ac = read_u32(this + 0x7AC);
    let chosen: u32;
    if field_7ac != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F4) as usize;
        let result = call1(method, this as u32);
        call2(0x800A_42B0, (stack + 8) as u32, result);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0x7C, local_10);
        let local_14 = read_f32(stack + 0xC);
        write_f32(this + 0x80, local_14);
        let local_18 = read_f32(stack + 0x10);
        write_f32(this + 0x84, local_18);
        let local_1c = read_f32(stack + 0x14);
        write_f32(this + 0x88, local_1c);
        let local_20 = read_f32(stack + 0x18);
        write_f32(this + 0x8C, local_20);
        let local_24 = read_f32(stack + 0x1C);
        write_f32(this + 0x90, local_24);
        let local_28 = read_f32(stack + 0x20);
        write_f32(this + 0x94, local_28);
        let local_2c = read_f32(stack + 0x24);
        write_f32(this + 0x98, local_2c);
        let local_30 = read_f32(stack + 0x28);
        write_f32(this + 0x9C, local_30);
        let local_34 = read_f32(stack + 0x2C);
        write_f32(this + 0xA0, local_34);
        let local_38 = read_f32(stack + 0x30);
        write_f32(this + 0xA4, local_38);
        let local_3c = read_f32(stack + 0x34);
        write_f32(this + 0xA8, local_3c);
        let field_102 = u32::from(read_u16(this + 0x102));
        write_u16(stack, field_102 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x604) as u32, 0);
        let result_7 = call1(0x8009_BEB0, this as u32);
        chosen = result_7;
    } else {
        let result_8 = call1(0x8009_B5A0, this as u32);
        chosen = result_8;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C2E8C0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c2e8c0() -> u32 {
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2ECA0` (`d_en_bossNP`), 288 bytes.
pub unsafe fn step_through_80c2ef60_80c2eca0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x410) as usize;
    call1(method, this as u32);
    call2(platform::rel(0x80C2_EF60usize), this as u32, (this + 0xC54) as u32);
    call2(platform::rel(0x80C2_EDC0usize), stack as u32, this as u32);
    let local_8 = read_f32(stack);
    write_f32(this + 0xC3C, local_8);
    let field_7b0 = read_u32(this + 0x7B0);
    let local_c = read_f32(stack + 4);
    write_f32(this + 0xC40, local_c);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xC44, local_10);
    let chosen: u32;
    if field_7b0 == 0 {
        chosen = 0;
    } else {
        let result_4 = call1(0x8016_2D00, field_7b0);
        chosen = result_4;
    }
    let field_7a4 = read_u32(this + 0x7A4);
    let result_5 = call1(0x8005_F900, field_7a4);
    let chosen_2: u32;
    if chosen != 0 {
        let object_60_2 = read_u32(chosen.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0x11C) as usize;
        call1(method_2, chosen);
        write_u32(stack + 0x24, 0x30u32 ^ 0x8000_0000);
        write_u32(stack + 0x20, 0x4330_0000);
        let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_7FB8usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_7FB8usize) + 4)));
        let local_28 = f64::from_bits((u64::from(read_u32(stack + 0x20)) << 32) | u64::from(read_u32(stack + 0x20 + 4)));
        let global_2 = read_f32(platform::rel(0x80C5_7F64usize));
        write_u32(stack + 0xC, result_5.wrapping_add(0xAC));
        write_f32(stack + 0x10, global_2);
        write_u16(stack + 0x14, 0xA);
        write_u16(stack + 0x16, 0x14);
        write_u16(stack + 0x18, 0x12C);
        write_f32(stack + 0x1C, fsubs(local_28, global));
        let method_call = platform::guest_fn!(platform::rel(0x806A_7460usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
        let result_7 = method_call(chosen, (stack + 0xC) as u32, 0x14, 0xA, global as f32, global_2);
        chosen_2 = result_7;
    } else {
        chosen_2 = result_5;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2EEF0` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_80c2edc0_80c2eef0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(platform::rel(0x80C2_EDC0usize), stack as u32, this as u32);
    let result_2 = call6(0x8006_4680, 0x134, this as u32, 0, stack as u32, 0, 0);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        write_u16(result_2.wrapping_add(0x714) as usize, 0x4B0);
        let field_0 = read_u32(result_2 as usize);
        write_u32(this + 0x7B0, field_0);
        chosen = field_0;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F0B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f0b0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2F610` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c2f610(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_3A98u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_7FCCusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_7F84usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_4 = method_call((this + 0x644) as u32, global_2);
    write_u32(this + 0x7AC, 1);
    result_4
}

/// Calls `0x8009CC00`.
///
/// # Original (untabled)
/// - Address: `0x80C2F690` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009cc00_80c2f690(arg3: u32) -> u32 {
    let result = call1(0x8009_CC00, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2F6A0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_8009bad0_80c2f6a0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_644 = read_u32(this + 0x644) as usize;
    let method_2 = read_u32(object_644 + 0x14) as usize;
    call1(method_2, (this + 0x644) as u32);
    let result_3 = call1(0x8009_BAD0, this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F700` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f700() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F710` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f710() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F720` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f720() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2F730` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_80166110_80c2f730(this: usize) -> u32 {
    call2(0x8016_6110, (this + 0x67C) as u32, 0);
    let global = read_f32(platform::rel(0x80C5_7FD0usize));
    write_f32(this + 0xB4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    call1(0x8009_BA50, this as u32);
    write_u32(this + 0x360, 1);
    let object_c60 = read_u32(this + 0xC60) as usize;
    let method = read_u32(object_c60 + 0x10) as usize;
    let result_3 = call1(method, (this + 0xC60) as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F7A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f7a0() {
}

/// Calls `0x8009D980`.
///
/// # Original (untabled)
/// - Address: `0x80C2F7B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d980_80c2f7b0(arg3: u32) -> u32 {
    let result = call1(0x8009_D980, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C2F7C0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c2f7c0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C2F7D0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c2f7d0() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F7E0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f7e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F7F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f7f0() {
}

/// Returns 40.
///
/// # Original (untabled)
/// - Address: `0x80C2F800` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_40_80c2f800() -> u32 {
    0x28
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C2F810` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c2f810() {
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C2F820` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c2f820() -> u32 {
    let global = read_u16(0x802F_04C2) as i16 as u32;
    global
}

/// Returns 30.
///
/// # Original (untabled)
/// - Address: `0x80C2F830` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_30_80c2f830() -> u32 {
    0x1E
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C2F840` (`d_en_bossNP`), 32 bytes.
pub unsafe fn copy_into_0_80c2f840(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x80C5_7FD4usize));
    let global_2 = read_f32(platform::rel(0x80C5_7F8Cusize));
    write_f32(this, global);
    write_f32(this + 4, global_2);
    write_f32(this + 8, global);
    global
}

/// Calls `0x801662F0`.
///
/// # Original (untabled)
/// - Address: `0x80C2F860` (`d_en_bossNP`), 40 bytes.
pub unsafe fn call_801662f0_80c2f860(this: usize) -> u32 {
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C5_7F74usize));
    let method_call = platform::guest_fn!(0x8016_62F0, fn(u32, u32, f32) -> u32);
    let result = method_call((this + 0x67C) as u32, 0, global);
    result
}

/// Calls `0x80166280`.
///
/// # Original (untabled)
/// - Address: `0x80C2F890` (`d_en_bossNP`), 32 bytes.
pub unsafe fn call_80166280_80c2f890(this: usize) -> u32 {
    let object_6a4 = read_u32(this + 0x6A4) as usize;
    let field_4 = read_u32(object_6a4 + 4);
    if field_4 == 0 {
        return this as u32;
    }
    let result = call2(0x8016_6280, (this + 0x67C) as u32, 0);
    result
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x80C2F8B0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_2048_80c2f8b0() -> u32 {
    0x800
}

/// Calls the virtual method in slot `+0x404`.
///
/// # Original (untabled)
/// - Address: `0x80C2F8C0` (`d_en_bossNP`), 84 bytes.
pub unsafe fn call_slot_404_80c2f8c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x404) as usize;
    let result = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    ((field_7fbd3e60 as i8 as u32).wrapping_mul(result)) as i16 as u32
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x80C2F920` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_8192_80c2f920() -> u32 {
    0x2000
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C2F930` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c2f930() -> u32 {
    0
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x80C2F940` (`d_en_bossNP`), 8 bytes.
pub unsafe fn get_7a8_80c2f940(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C2F950` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c2f950() -> f32 {
    let global = read_f32(platform::rel(0x80C5_7F34usize));
    global
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C2F960` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c2f960(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_78F4);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2F980` (`d_en_bossNP`), 868 bytes.
pub unsafe fn step_through_8015f7c0_80c2f980() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C6_3F88usize));
    let global_2 = read_u32(platform::rel(0x80C6_3F8Cusize));
    let global_3 = read_u32(platform::rel(0x80C6_3F90usize));
    let global_4 = read_u32(platform::rel(0x80C6_3F94usize));
    let global_5 = read_u32(platform::rel(0x80C6_3F98usize));
    let global_6 = read_u32(platform::rel(0x80C6_3F9Cusize));
    let global_7 = read_u32(platform::rel(0x80C6_3FA0usize));
    let global_8 = read_u32(platform::rel(0x80C6_3FA4usize));
    let global_9 = read_u32(platform::rel(0x80C6_3FA8usize));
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
    method_call(platform::rel(0x80C6_F338u32), platform::rel(0x80C6_4018u32), platform::rel(0x80C6_3FA0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80C6_F338usize), platform::rel(0x80C6_40E0u32));
    write_u32(platform::rel(0x80C6_F344usize), local_8c);
    write_u32(platform::rel(0x80C6_F348usize), local_90);
    write_u32(platform::rel(0x80C6_F34Cusize), local_94);
    write_u32(platform::rel(0x80C6_F350usize), local_80);
    write_u32(platform::rel(0x80C6_F354usize), local_84);
    write_u32(platform::rel(0x80C6_F358usize), local_88);
    write_u32(platform::rel(0x80C6_F35Cusize), local_74);
    write_u32(platform::rel(0x80C6_F360usize), local_78);
    write_u32(platform::rel(0x80C6_F364usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F338u32), platform::rel(0x80C2_FCF0u32), platform::rel(0x80C6_F328u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80C6_3FACusize));
    let global_11 = read_u32(platform::rel(0x80C6_3FB0usize));
    let global_12 = read_u32(platform::rel(0x80C6_3FB4usize));
    let global_13 = read_u32(platform::rel(0x80C6_3FB8usize));
    let global_14 = read_u32(platform::rel(0x80C6_3FBCusize));
    let global_15 = read_u32(platform::rel(0x80C6_3FC0usize));
    let global_16 = read_u32(platform::rel(0x80C6_3FC4usize));
    let global_17 = read_u32(platform::rel(0x80C6_3FC8usize));
    let global_18 = read_u32(platform::rel(0x80C6_3FCCusize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_FDC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80C6_3FC4u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_F374u32), platform::rel(0x80C6_403Cu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80C6_F380usize), local_68);
    write_u32(platform::rel(0x80C6_F384usize), local_6c);
    write_u32(platform::rel(0x80C6_F388usize), local_70);
    write_u32(platform::rel(0x80C6_F38Cusize), local_5c);
    write_u32(platform::rel(0x80C6_F390usize), local_60);
    write_u32(platform::rel(0x80C6_F394usize), local_64);
    write_u32(platform::rel(0x80C6_F398usize), local_50);
    write_u32(platform::rel(0x80C6_F39Cusize), local_54);
    write_u32(platform::rel(0x80C6_F3A0usize), local_58);
    write_u32(platform::rel(0x80C6_F374usize), platform::rel(0x80C6_40ACu32));
    write_u32(platform::rel(0x80C6_F3A4usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F374u32), platform::rel(0x80C2_FD50u32), platform::rel(0x80C6_F368u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80C6_3FD0usize));
    let global_20 = read_u32(platform::rel(0x80C6_3FD4usize));
    let global_21 = read_u32(platform::rel(0x80C6_3FD8usize));
    let global_22 = read_u32(platform::rel(0x80C6_3FDCusize));
    let global_23 = read_u32(platform::rel(0x80C6_3FE0usize));
    let global_24 = read_u32(platform::rel(0x80C6_3FE4usize));
    let global_25 = read_u32(platform::rel(0x80C6_3FE8usize));
    let global_26 = read_u32(platform::rel(0x80C6_3FECusize));
    let global_27 = read_u32(platform::rel(0x80C6_3FF0usize));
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
    method_call(platform::rel(0x80C6_F3B8u32), platform::rel(0x80C6_4064u32), platform::rel(0x80C6_3FE8u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80C6_F3B8usize), platform::rel(0x80C6_40E0u32));
    write_u32(platform::rel(0x80C6_F3C4usize), local_44);
    write_u32(platform::rel(0x80C6_F3C8usize), local_48);
    write_u32(platform::rel(0x80C6_F3CCusize), local_4c);
    write_u32(platform::rel(0x80C6_F3D0usize), local_38);
    write_u32(platform::rel(0x80C6_F3D4usize), local_3c);
    write_u32(platform::rel(0x80C6_F3D8usize), local_40);
    write_u32(platform::rel(0x80C6_F3DCusize), local_2c);
    write_u32(platform::rel(0x80C6_F3E0usize), local_30);
    write_u32(platform::rel(0x80C6_F3E4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F3B8u32), platform::rel(0x80C2_FCF0u32), platform::rel(0x80C6_F3A8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80C6_3FF4usize));
    let global_29 = read_u32(platform::rel(0x80C6_3FF8usize));
    let global_30 = read_u32(platform::rel(0x80C6_3FFCusize));
    let global_31 = read_u32(platform::rel(0x80C6_4000usize));
    let global_32 = read_u32(platform::rel(0x80C6_4004usize));
    let global_33 = read_u32(platform::rel(0x80C6_4008usize));
    let global_34 = read_u32(platform::rel(0x80C6_400Cusize));
    let global_35 = read_u32(platform::rel(0x80C6_4010usize));
    let global_36 = read_u32(platform::rel(0x80C6_4014usize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C2_FDB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80C6_400Cu32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_F3F4u32), platform::rel(0x80C6_4088u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80C6_F400usize), local_20);
    write_u32(platform::rel(0x80C6_F404usize), local_24);
    write_u32(platform::rel(0x80C6_F408usize), local_28);
    write_u32(platform::rel(0x80C6_F40Cusize), local_14);
    write_u32(platform::rel(0x80C6_F410usize), local_18);
    write_u32(platform::rel(0x80C6_F414usize), local_1c);
    write_u32(platform::rel(0x80C6_F418usize), local_8);
    write_u32(platform::rel(0x80C6_F41Cusize), local_c);
    write_u32(platform::rel(0x80C6_F420usize), local_10);
    write_u32(platform::rel(0x80C6_F3F4usize), platform::rel(0x80C6_40ACu32));
    write_u32(platform::rel(0x80C6_F424usize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x80C6_F3F4u32), platform::rel(0x80C2_FD50u32), platform::rel(0x80C6_F3E8u32), local_c, local_8, local_1c, local_18, local_14);
    result_10
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C2FDD0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c2feb0_80c2fdd0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C2_FEB0usize), field_30);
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
/// - Address: `0x80C30020` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c30020(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C30360` (`d_en_bossNP`), 224 bytes.
pub unsafe fn step_through_800a4270_80c30360(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7ac = read_u32(this + 0x7AC);
    if field_7ac != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, this as u32);
        call2(0x800A_4270, stack as u32, result);
        let local_8 = read_f32(stack);
        write_f32(this + 0xAC, local_8);
        let local_c = read_f32(stack + 4);
        write_f32(this + 0xB0, local_c);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0xB4, local_10);
    }
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_3 = call1(method_2, object_5f8 as u32);
    if result_3 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x28) as usize;
        let result_4 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x18) as usize;
        let result_5 = call2(method_4, result_4, platform::rel(0x80C6_F62Cu32));
        if result_5 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0x3F0) as usize;
            let result_6 = call1(method_5, this as u32);
            let field_ddc = read_f32(result_6.wrapping_add(0xDDC) as usize);
            let method_call = platform::guest_fn!(0x8009_C8D0, fn(u32, f32) -> u32);
            method_call(this as u32, field_ddc);
        }
    }
    let result_8 = call1(0x8009_B540, this as u32);
    result_8
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x80C30440` (`d_en_bossNP`), 8 bytes.
pub unsafe fn get_7a8_80c30440(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C30450` (`d_en_bossNP`), 248 bytes.
pub unsafe fn step_through_800a42b0_80c30450(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7ac = read_u32(this + 0x7AC);
    let chosen: u32;
    if field_7ac != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, this as u32);
        call2(0x800A_42B0, (stack + 8) as u32, result);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0x7C, local_10);
        let local_14 = read_f32(stack + 0xC);
        write_f32(this + 0x80, local_14);
        let local_18 = read_f32(stack + 0x10);
        write_f32(this + 0x84, local_18);
        let local_1c = read_f32(stack + 0x14);
        write_f32(this + 0x88, local_1c);
        let local_20 = read_f32(stack + 0x18);
        write_f32(this + 0x8C, local_20);
        let local_24 = read_f32(stack + 0x1C);
        write_f32(this + 0x90, local_24);
        let local_28 = read_f32(stack + 0x20);
        write_f32(this + 0x94, local_28);
        let local_2c = read_f32(stack + 0x24);
        write_f32(this + 0x98, local_2c);
        let local_30 = read_f32(stack + 0x28);
        write_f32(this + 0x9C, local_30);
        let local_34 = read_f32(stack + 0x2C);
        write_f32(this + 0xA0, local_34);
        let local_38 = read_f32(stack + 0x30);
        write_f32(this + 0xA4, local_38);
        let local_3c = read_f32(stack + 0x34);
        write_f32(this + 0xA8, local_3c);
        let field_102 = u32::from(read_u16(this + 0x102));
        write_u16(stack, field_102 as u16);
        call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
        call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
        call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
        call2(0x8016_A1A0, (this + 0x604) as u32, 0);
        let result_7 = call1(0x8009_BEB0, this as u32);
        chosen = result_7;
    } else {
        let result_8 = call1(0x8009_B5A0, this as u32);
        chosen = result_8;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C30550` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c30550() -> u32 {
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C30B10` (`d_en_bossNP`), 284 bytes.
pub unsafe fn step_through_8009bee0_80c30b10(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let field_4 = read_u32(object_5f8 + 4);
    write_u32(object_5f8 + 4, field_4.wrapping_sub(6));
    if (field_4.wrapping_sub(6) as i32) > 0 {
        let vtable = read_u32(object_5f8) as usize;
        let method = read_u32(vtable + 0x3C) as usize;
        call2(method, object_5f8 as u32, 6);
    }
    let object_5f8_2 = read_u32(this + 0x5F8) as usize;
    let field_4_2 = read_u32(object_5f8_2 + 4);
    let chosen: u32;
    if (field_4_2 as i32) > 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x32C) as usize;
        call1(method_2, this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x3F0) as usize;
        let result_3 = call1(method_3, this as u32);
        let field_dd0 = read_u32(result_3.wrapping_add(0xDD0) as usize);
        let global = read_f32(platform::rel(0x80C5_80B8usize));
        let method_call = platform::guest_fn!(0x8009_BEE0, fn(u32, u32, f32) -> u32);
        let result_4 = method_call(this as u32, field_dd0 & 0xFF, global);
        chosen = result_4;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x330) as usize;
        call1(method_4, this as u32);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_4 + 0x3F0) as usize;
        let result_6 = call1(method_5, this as u32);
        let field_dd0_2 = read_u32(result_6.wrapping_add(0xDD0) as usize);
        if ((field_dd0_2 as i8 as u32) as i32) >= 0 {
            if ((field_dd0_2 as i8 as u32) as i32) < (4u32 as i32) {
                let global_2 = read_u32(0x8042_9FB0);
                call2(0x800C_EA20, global_2, field_dd0_2 as i8 as u32);
            }
        }
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_5 + 0x3F0) as usize;
        let result_8 = call1(method_6, this as u32);
        let field_dd0_3 = read_u32(result_8.wrapping_add(0xDD0) as usize);
        let global_3 = read_f32(platform::rel(0x80C5_80B8usize));
        let method_call = platform::guest_fn!(0x8009_BF20, fn(u32, u32, f32) -> u32);
        let result_9 = method_call(this as u32, field_dd0_3 & 0xFF, global_3);
        chosen = result_9;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C30D00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c30d00() {
}

/// Calls `0x8009CC00`.
///
/// # Original (untabled)
/// - Address: `0x80C31390` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009cc00_80c31390(arg3: u32) -> u32 {
    let result = call1(0x8009_CC00, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C313A0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_8009bad0_80c313a0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_644 = read_u32(this + 0x644) as usize;
    let method_2 = read_u32(object_644 + 0x14) as usize;
    call1(method_2, (this + 0x644) as u32);
    let result_3 = call1(0x8009_BAD0, this as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C31400` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c31400() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C31410` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c31410() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C31420` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c31420() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C31430` (`d_en_bossNP`), 124 bytes.
pub unsafe fn step_through_8023a0b0_80c31430(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, arg3.wrapping_add(0x600), platform::rel(0x80C6_418Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, arg3.wrapping_add(0x644), arg3.wrapping_add(0x604), stack as u32, 1);
    let global = read_f32(platform::rel(0x80C5_80C0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x604), arg3.wrapping_add(0x644), global);
    let global_2 = read_f32(platform::rel(0x80C5_8098usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x644), global_2);
    let result_5 = call1(0x8009_BA50, arg3);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C314B0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c314b0() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C314C0` (`d_en_bossNP`), 96 bytes.
pub unsafe fn step_through_8009b980_80c314c0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x40C) as usize;
    let result_2 = call1(method_2, this as u32);
    let result_3 = call2(0x8009_B980, this as u32, result_2 as i16 as u32);
    result_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C31610` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c31610() -> f32 {
    let global = read_f32(platform::rel(0x80C5_806Cusize));
    global
}

/// Calls `0x8009CEC0`.
///
/// # Original (untabled)
/// - Address: `0x80C31620` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009cec0_80c31620(arg3: u32) -> u32 {
    let result = call1(0x8009_CEC0, arg3);
    result
}

/// Calls `0x8009D010`.
///
/// # Original (untabled)
/// - Address: `0x80C31680` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d010_80c31680(arg3: u32) -> u32 {
    let result = call1(0x8009_D010, arg3);
    result
}

/// Calls `0x8009D190`.
///
/// # Original (untabled)
/// - Address: `0x80C317F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d190_80c317f0(arg3: u32) -> u32 {
    let result = call1(0x8009_D190, arg3);
    result
}

/// Calls `0x8009D220`.
///
/// # Original (untabled)
/// - Address: `0x80C31800` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d220_80c31800(arg3: u32) -> u32 {
    let result = call1(0x8009_D220, arg3);
    result
}

/// Calls `0x8009D230`.
///
/// # Original (untabled)
/// - Address: `0x80C31810` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d230_80c31810(arg3: u32) -> u32 {
    let result = call1(0x8009_D230, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C31820` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_80166110_80c31820(this: usize) -> u32 {
    call2(0x8016_6110, (this + 0x67C) as u32, 0);
    let global = read_f32(platform::rel(0x80C5_80C4usize));
    write_f32(this + 0xB4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    call1(0x8009_BA50, this as u32);
    write_u32(this + 0x360, 1);
    let object_c3c = read_u32(this + 0xC3C) as usize;
    let method = read_u32(object_c3c + 0x10) as usize;
    let result_3 = call1(method, (this + 0xC3C) as u32);
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C31890` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c31890() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C318A0` (`d_en_bossNP`), 68 bytes.
pub unsafe fn step_through_8009d980_80c318a0(this: usize) -> u32 {
    let result = call1(0x8009_D980, this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_7a0 = read_f32(this + 0x7A0);
    let chosen: u32;
    if field_b0 < field_7a0 {
        let method_call = platform::guest_fn!(platform::rel(0x80C3_0A00usize), fn(u32, f32) -> u32);
        let result_2 = method_call(this as u32, field_b0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C318F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c318f0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C31900` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c31900() -> u32 {
    0
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C31910` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c31910(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_78F4);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C31930` (`d_en_bossNP`), 1620 bytes.
pub unsafe fn step_through_8015f7c0_80c31930() -> u32 {
    // The original's frame of 0x150 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 82]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C6_4690usize));
    let global_2 = read_u32(platform::rel(0x80C6_4694usize));
    let global_3 = read_u32(platform::rel(0x80C6_4698usize));
    let global_4 = read_u32(platform::rel(0x80C6_469Cusize));
    let global_5 = read_u32(platform::rel(0x80C6_46A0usize));
    let global_6 = read_u32(platform::rel(0x80C6_46A4usize));
    let global_7 = read_u32(platform::rel(0x80C6_46A8usize));
    let global_8 = read_u32(platform::rel(0x80C6_46ACusize));
    let global_9 = read_u32(platform::rel(0x80C6_46B0usize));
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
    method_call(platform::rel(0x80C6_F470u32), platform::rel(0x80C6_47B0u32), platform::rel(0x80C6_46A8u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80C6_F470usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F47Cusize), local_11c);
    write_u32(platform::rel(0x80C6_F480usize), local_120);
    write_u32(platform::rel(0x80C6_F484usize), local_124);
    write_u32(platform::rel(0x80C6_F488usize), local_110);
    write_u32(platform::rel(0x80C6_F48Cusize), local_114);
    write_u32(platform::rel(0x80C6_F490usize), local_118);
    write_u32(platform::rel(0x80C6_F494usize), local_104);
    write_u32(platform::rel(0x80C6_F498usize), local_108);
    write_u32(platform::rel(0x80C6_F49Cusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F470u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F460u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80C6_46B4usize));
    let global_11 = read_u32(platform::rel(0x80C6_46B8usize));
    let global_12 = read_u32(platform::rel(0x80C6_46BCusize));
    let global_13 = read_u32(platform::rel(0x80C6_46C0usize));
    let global_14 = read_u32(platform::rel(0x80C6_46C4usize));
    let global_15 = read_u32(platform::rel(0x80C6_46C8usize));
    let global_16 = read_u32(platform::rel(0x80C6_46CCusize));
    let global_17 = read_u32(platform::rel(0x80C6_46D0usize));
    let global_18 = read_u32(platform::rel(0x80C6_46D4usize));
    write_u32(stack + 0xD8, global_10);
    write_u32(stack + 0xDC, global_11);
    write_u32(stack + 0xE0, global_12);
    write_u32(stack + 0xE4, global_13);
    write_u32(stack + 0xE8, global_14);
    write_u32(stack + 0xEC, global_15);
    write_u32(stack + 0xF0, global_16);
    write_u32(stack + 0xF4, global_17);
    write_u32(stack + 0xF8, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_2060usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x80C6_46CCu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x80C6_F4ACu32), platform::rel(0x80C6_47D4u32));
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80C6_F4B8usize), local_f8);
    write_u32(platform::rel(0x80C6_F4BCusize), local_fc);
    write_u32(platform::rel(0x80C6_F4C0usize), local_100);
    write_u32(platform::rel(0x80C6_F4C4usize), local_ec);
    write_u32(platform::rel(0x80C6_F4C8usize), local_f0);
    write_u32(platform::rel(0x80C6_F4CCusize), local_f4);
    write_u32(platform::rel(0x80C6_F4D0usize), local_e0);
    write_u32(platform::rel(0x80C6_F4D4usize), local_e4);
    write_u32(platform::rel(0x80C6_F4D8usize), local_e8);
    write_u32(platform::rel(0x80C6_F4ACusize), platform::rel(0x80C6_48F0u32));
    write_u32(platform::rel(0x80C6_F4DCusize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F4ACu32), platform::rel(0x80C3_1FF0u32), platform::rel(0x80C6_F4A0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80C6_46D8usize));
    let global_20 = read_u32(platform::rel(0x80C6_46DCusize));
    let global_21 = read_u32(platform::rel(0x80C6_46E0usize));
    let global_22 = read_u32(platform::rel(0x80C6_46E4usize));
    let global_23 = read_u32(platform::rel(0x80C6_46E8usize));
    let global_24 = read_u32(platform::rel(0x80C6_46ECusize));
    let global_25 = read_u32(platform::rel(0x80C6_46F0usize));
    let global_26 = read_u32(platform::rel(0x80C6_46F4usize));
    let global_27 = read_u32(platform::rel(0x80C6_46F8usize));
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
    method_call(platform::rel(0x80C6_F4F0u32), platform::rel(0x80C6_47FCu32), platform::rel(0x80C6_46F0u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80C6_F4F0usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F4FCusize), local_d4);
    write_u32(platform::rel(0x80C6_F500usize), local_d8);
    write_u32(platform::rel(0x80C6_F504usize), local_dc);
    write_u32(platform::rel(0x80C6_F508usize), local_c8);
    write_u32(platform::rel(0x80C6_F50Cusize), local_cc);
    write_u32(platform::rel(0x80C6_F510usize), local_d0);
    write_u32(platform::rel(0x80C6_F514usize), local_bc);
    write_u32(platform::rel(0x80C6_F518usize), local_c0);
    write_u32(platform::rel(0x80C6_F51Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F4F0u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F4E0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80C6_46FCusize));
    let global_29 = read_u32(platform::rel(0x80C6_4700usize));
    let global_30 = read_u32(platform::rel(0x80C6_4704usize));
    let global_31 = read_u32(platform::rel(0x80C6_4708usize));
    let global_32 = read_u32(platform::rel(0x80C6_470Cusize));
    let global_33 = read_u32(platform::rel(0x80C6_4710usize));
    let global_34 = read_u32(platform::rel(0x80C6_4714usize));
    let global_35 = read_u32(platform::rel(0x80C6_4718usize));
    let global_36 = read_u32(platform::rel(0x80C6_471Cusize));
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
    method_call(platform::rel(0x80C6_F530u32), platform::rel(0x80C6_4820u32), platform::rel(0x80C6_4714u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80C6_F530usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F53Cusize), local_b0);
    write_u32(platform::rel(0x80C6_F540usize), local_b4);
    write_u32(platform::rel(0x80C6_F544usize), local_b8);
    write_u32(platform::rel(0x80C6_F548usize), local_a4);
    write_u32(platform::rel(0x80C6_F54Cusize), local_a8);
    write_u32(platform::rel(0x80C6_F550usize), local_ac);
    write_u32(platform::rel(0x80C6_F554usize), local_98);
    write_u32(platform::rel(0x80C6_F558usize), local_9c);
    write_u32(platform::rel(0x80C6_F55Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F530u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F520u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80C6_4720usize));
    let global_38 = read_u32(platform::rel(0x80C6_4724usize));
    let global_39 = read_u32(platform::rel(0x80C6_4728usize));
    let global_40 = read_u32(platform::rel(0x80C6_472Cusize));
    let global_41 = read_u32(platform::rel(0x80C6_4730usize));
    let global_42 = read_u32(platform::rel(0x80C6_4734usize));
    let global_43 = read_u32(platform::rel(0x80C6_4738usize));
    let global_44 = read_u32(platform::rel(0x80C6_473Cusize));
    let global_45 = read_u32(platform::rel(0x80C6_4740usize));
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
    method_call(platform::rel(0x80C6_F570u32), platform::rel(0x80C6_4844u32), platform::rel(0x80C6_4738u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80C6_F570usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F57Cusize), local_8c);
    write_u32(platform::rel(0x80C6_F580usize), local_90);
    write_u32(platform::rel(0x80C6_F584usize), local_94);
    write_u32(platform::rel(0x80C6_F588usize), local_80);
    write_u32(platform::rel(0x80C6_F58Cusize), local_84);
    write_u32(platform::rel(0x80C6_F590usize), local_88);
    write_u32(platform::rel(0x80C6_F594usize), local_74);
    write_u32(platform::rel(0x80C6_F598usize), local_78);
    write_u32(platform::rel(0x80C6_F59Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F570u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F560u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80C6_4744usize));
    let global_47 = read_u32(platform::rel(0x80C6_4748usize));
    let global_48 = read_u32(platform::rel(0x80C6_474Cusize));
    let global_49 = read_u32(platform::rel(0x80C6_4750usize));
    let global_50 = read_u32(platform::rel(0x80C6_4754usize));
    let global_51 = read_u32(platform::rel(0x80C6_4758usize));
    let global_52 = read_u32(platform::rel(0x80C6_475Cusize));
    let global_53 = read_u32(platform::rel(0x80C6_4760usize));
    let global_54 = read_u32(platform::rel(0x80C6_4764usize));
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
    method_call(platform::rel(0x80C6_F5B0u32), platform::rel(0x80C6_4870u32), platform::rel(0x80C6_475Cu32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80C6_F5B0usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F5BCusize), local_68);
    write_u32(platform::rel(0x80C6_F5C0usize), local_6c);
    write_u32(platform::rel(0x80C6_F5C4usize), local_70);
    write_u32(platform::rel(0x80C6_F5C8usize), local_5c);
    write_u32(platform::rel(0x80C6_F5CCusize), local_60);
    write_u32(platform::rel(0x80C6_F5D0usize), local_64);
    write_u32(platform::rel(0x80C6_F5D4usize), local_50);
    write_u32(platform::rel(0x80C6_F5D8usize), local_54);
    write_u32(platform::rel(0x80C6_F5DCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F5B0u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F5A0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80C6_4768usize));
    let global_56 = read_u32(platform::rel(0x80C6_476Cusize));
    let global_57 = read_u32(platform::rel(0x80C6_4770usize));
    let global_58 = read_u32(platform::rel(0x80C6_4774usize));
    let global_59 = read_u32(platform::rel(0x80C6_4778usize));
    let global_60 = read_u32(platform::rel(0x80C6_477Cusize));
    let global_61 = read_u32(platform::rel(0x80C6_4780usize));
    let global_62 = read_u32(platform::rel(0x80C6_4784usize));
    let global_63 = read_u32(platform::rel(0x80C6_4788usize));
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
    method_call(platform::rel(0x80C6_F5F0u32), platform::rel(0x80C6_48A0u32), platform::rel(0x80C6_4780u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80C6_F5F0usize), platform::rel(0x80C6_4924u32));
    write_u32(platform::rel(0x80C6_F5FCusize), local_44);
    write_u32(platform::rel(0x80C6_F600usize), local_48);
    write_u32(platform::rel(0x80C6_F604usize), local_4c);
    write_u32(platform::rel(0x80C6_F608usize), local_38);
    write_u32(platform::rel(0x80C6_F60Cusize), local_3c);
    write_u32(platform::rel(0x80C6_F610usize), local_40);
    write_u32(platform::rel(0x80C6_F614usize), local_2c);
    write_u32(platform::rel(0x80C6_F618usize), local_30);
    write_u32(platform::rel(0x80C6_F61Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F5F0u32), platform::rel(0x80C3_1F90u32), platform::rel(0x80C6_F5E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80C6_478Cusize));
    let global_65 = read_u32(platform::rel(0x80C6_4790usize));
    let global_66 = read_u32(platform::rel(0x80C6_4794usize));
    let global_67 = read_u32(platform::rel(0x80C6_4798usize));
    let global_68 = read_u32(platform::rel(0x80C6_479Cusize));
    let global_69 = read_u32(platform::rel(0x80C6_47A0usize));
    let global_70 = read_u32(platform::rel(0x80C6_47A4usize));
    let global_71 = read_u32(platform::rel(0x80C6_47A8usize));
    let global_72 = read_u32(platform::rel(0x80C6_47ACusize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_2050usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80C6_47A4u32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80C6_F62Cu32), platform::rel(0x80C6_48CCu32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80C6_F638usize), local_20);
    write_u32(platform::rel(0x80C6_F63Cusize), local_24);
    write_u32(platform::rel(0x80C6_F640usize), local_28);
    write_u32(platform::rel(0x80C6_F644usize), local_14);
    write_u32(platform::rel(0x80C6_F648usize), local_18);
    write_u32(platform::rel(0x80C6_F64Cusize), local_1c);
    write_u32(platform::rel(0x80C6_F650usize), local_8);
    write_u32(platform::rel(0x80C6_F654usize), local_c);
    write_u32(platform::rel(0x80C6_F658usize), local_10);
    write_u32(platform::rel(0x80C6_F62Cusize), platform::rel(0x80C6_48F0u32));
    write_u32(platform::rel(0x80C6_F65Cusize), result_16);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80C6_F62Cu32), platform::rel(0x80C3_1FF0u32), platform::rel(0x80C6_F620u32), local_c, local_8, local_1c, local_18, local_14);
    result_18
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C32070` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c32150_80c32070(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C3_2150usize), field_30);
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
/// - Address: `0x80C322C0` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c322c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C323E0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_8009af40_80c323e0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8009_AF40, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C32440` (`d_en_bossNP`), 544 bytes.
pub unsafe fn step_through_8009b400_80c32440(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8009_B400, this as u32);
    let global = read_f32(platform::rel(0x80C5_81D8usize));
    let global_2 = read_f32(platform::rel(0x80C5_8180usize));
    write_f32(this + 0xC98, global);
    write_f32(this + 0xC94, global);
    write_f32(this + 0xC90, global);
    write_f32(this + 0xCA4, global);
    write_f32(this + 0xCA0, global);
    write_f32(this + 0xC9C, global);
    write_f32(this + 0xCB0, global);
    write_f32(this + 0xCAC, global);
    write_f32(this + 0xCA8, global);
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_2 = method_call(this as u32, (this + 0xAC) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80C5_81E0usize));
    let global_4 = read_f32(platform::rel(0x80C5_8188usize));
    let field_77c = read_f32(this + 0x77C);
    let field_ac = read_f32(this + 0xAC);
    let field_780 = read_f32(this + 0x780);
    let global_5 = read_f32(platform::rel(0x80C5_81DCusize));
    let field_784 = read_f32(this + 0x784);
    let global_6 = read_f32(0x8042_C230);
    write_u8(this + 0x348, result_2 as u8);
    write_f32(this + 0x788, field_77c);
    write_f32(this + 0x790, field_784);
    write_f32(this + 0x78C, fadds(f64::from(field_780), f64::from(global_5)));
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from((f64::from(global_3) * f64::from(global_4)) as f32)));
    write_f32(this + 0xB4, global_6);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_36F0usize), fn(u32, f32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, fadds(f64::from(field_ac), f64::from((f64::from(global_3) * f64::from(global_4)) as f32)), fadds(f64::from(field_780), f64::from(global_5)), field_784, field_780, field_77c);
    if result_3 != 0 {
        let global_7 = read_f32(platform::rel(0x80C5_81E0usize));
        let global_8 = read_f32(platform::rel(0x80C5_818Cusize));
        let field_ac_2 = read_f32(this + 0xAC);
        write_f32(this + 0xAC, fadds(f64::from(field_ac_2), f64::from((f64::from(global_7) * f64::from(global_8)) as f32)));
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    let result_4 = call2(0x8016_8400, (this + 0x604) as u32, 0x8042_C1A4);
    write_u32(stack, result_4);
    let result_5 = call2(0x8023_B200, stack as u32, platform::rel(0x80C6_4988u32));
    if result_5 != 0 {
        let field_14 = read_u32(result_5.wrapping_add(0x14) as usize);
        write_u32(result_5.wrapping_add(0x14) as usize, field_14 & 0xFFFF_FEFF);
    }
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80C5_8150u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8130u32), platform::rel(0x80C5_8120u32), platform::rel(0x80C5_8140u32));
    call1(platform::rel(0x80C3_2660usize), this as u32);
    let field_38f = u32::from(read_u8(this + 0x38F));
    call5(0x8007_57B0, (this + 0xAC) as u32, (this + 0x7A0) as u32, field_38f, 1, 0xFFFF_FFFF);
    let field_7a0 = read_f32(this + 0x7A0);
    write_f32(this + 0xB0, field_7a0);
    call1(platform::rel(0x80C3_2680usize), this as u32);
    call5(0x8006_4610, 0x136, 1, (this + 0x788) as u32, 0, 0);
    let field_7a0_2 = read_f32(this + 0x7A0);
    let global_9 = read_f32(platform::rel(0x80C5_81E0usize));
    let global_10 = read_f32(platform::rel(0x80C5_8198usize));
    let global_11 = read_f32(platform::rel(0x80C5_819Cusize));
    let global_12 = read_f32(platform::rel(0x80C5_81A0usize));
    let field_788 = read_f32(this + 0x788);
    let field_78c = read_f32(this + 0x78C);
    let global_13 = read_f32(0x8042_C230);
    write_f32(this + 0xC7C, field_7a0_2);
    write_f32(this + 0xC78, fadds(f64::from(field_788), f64::from((f64::from(global_9) * f64::from(global_10)) as f32)));
    write_f32(this + 0xC80, global_13);
    write_f32(this + 0xC84, fadds(f64::from(field_788), f64::from((f64::from(global_9) * f64::from(global_11)) as f32)));
    write_f32(this + 0xC88, fadds(f64::from(field_78c), f64::from((f64::from(global_9) * f64::from(global_12)) as f32)));
    write_f32(this + 0xC8C, global_13);
    write_u32(this + 0x7AC, 0);
    1
}

/// Reads the field at `+0x7A8`.
///
/// # Original (untabled)
/// - Address: `0x80C327D0` (`d_en_bossNP`), 8 bytes.
pub unsafe fn get_7a8_80c327d0(this: usize) -> u32 {
    let field_7a8 = read_u32(this + 0x7A8);
    field_7a8
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C327E0` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c327e0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80C6_F6B0u32));
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C33700` (`d_en_bossNP`), 260 bytes.
pub unsafe fn step_through_80c339a0_80c33700(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x410) as usize;
    call1(method, this as u32);
    call2(platform::rel(0x80C3_39A0usize), this as u32, (this + 0xCA8) as u32);
    call2(platform::rel(0x80C3_3880usize), stack as u32, this as u32);
    let local_8 = read_f32(stack);
    write_f32(this + 0xC90, local_8);
    let field_7b0 = read_u32(this + 0x7B0);
    let local_c = read_f32(stack + 4);
    write_f32(this + 0xC94, local_c);
    let local_10 = read_f32(stack + 8);
    write_f32(this + 0xC98, local_10);
    let chosen: u32;
    if field_7b0 == 0 {
        chosen = 0;
    } else {
        let result_4 = call1(0x8016_2D00, field_7b0);
        chosen = result_4;
    }
    let field_7a4 = read_u32(this + 0x7A4);
    let result_5 = call1(0x8005_F900, field_7a4);
    let chosen_2: u32;
    if chosen != 0 {
        let object_60_2 = read_u32(chosen.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0x11C) as usize;
        call1(method_2, chosen);
        let global = read_f32(platform::rel(0x80C5_81C4usize));
        let global_2 = read_f32(platform::rel(0x80C5_81D0usize));
        write_u32(stack + 0xC, result_5.wrapping_add(0xAC));
        write_f32(stack + 0x10, global);
        write_u16(stack + 0x14, 0xA);
        write_u16(stack + 0x16, 0x14);
        write_u16(stack + 0x18, 0xF0);
        write_f32(stack + 0x1C, global_2);
        let method_call = platform::guest_fn!(platform::rel(0x806A_7460usize), fn(u32, u32, u32, u32, f32) -> u32);
        let result_7 = method_call(chosen, (stack + 0xC) as u32, 0x14, 0xA, global);
        chosen_2 = result_7;
    } else {
        chosen_2 = result_5;
    }
    chosen_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C33810` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_80c33880_80c33810(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call2(platform::rel(0x80C3_3880usize), stack as u32, this as u32);
    let result_2 = call6(0x8006_4680, 0x134, this as u32, 0, stack as u32, 0, 0);
    let chosen: u32;
    if result_2 == 0 {
        chosen = 0;
    } else {
        write_u16(result_2.wrapping_add(0x714) as usize, 0x2BC);
        let field_0 = read_u32(result_2 as usize);
        write_u32(this + 0x7B0, field_0);
        chosen = field_0;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C33BC0` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_800a4270_80c33bc0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7ac = read_u32(this + 0x7AC);
    if field_7ac != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x3F0) as usize;
        let result = call1(method, this as u32);
        call2(0x800A_4270, stack as u32, result);
        let local_8 = read_f32(stack);
        write_f32(this + 0xAC, local_8);
        let local_c = read_f32(stack + 4);
        write_f32(this + 0xB0, local_c);
        let local_10 = read_f32(stack + 8);
        write_f32(this + 0xB4, local_10);
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x10) as usize;
    call1(method_2, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C33C40` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c33c40() -> u32 {
    1
}

/// Calls `0x8009B780`.
///
/// # Original (untabled)
/// - Address: `0x80C33C50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009b780_80c33c50(arg3: u32) -> u32 {
    let result = call1(0x8009_B780, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C33C60` (`d_en_bossNP`), 300 bytes.
pub unsafe fn step_through_8009bee0_80c33c60(this: usize, arg4: u32) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let field_4 = read_u32(object_5f8 + 4);
    write_u32(object_5f8 + 4, field_4.wrapping_sub(6));
    if (field_4.wrapping_sub(6) as i32) > 0 {
        let vtable = read_u32(object_5f8) as usize;
        let method = read_u32(vtable + 0x3C) as usize;
        call3(method, object_5f8 as u32, 6, object_5f8 as u32);
    }
    let object_5f8_2 = read_u32(this + 0x5F8) as usize;
    let field_4_2 = read_u32(object_5f8_2 + 4);
    let chosen: u32;
    if (field_4_2 as i32) > 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x32C) as usize;
        call1(method_2, this as u32);
        let global = read_f32(platform::rel(0x80C5_81C0usize));
        let method_call = platform::guest_fn!(0x8009_BEE0, fn(u32, u32, u32, f32) -> u32);
        method_call(this as u32, arg4 & 0xFF, platform::rel(0x80C5_817Cu32), global);
        let object_544 = read_u32(this + 0x544) as usize;
        let field_5f0 = read_u16(this + 0x5F0) as i16 as u32;
        let method_3 = read_u32(object_544 + 0x30) as usize;
        let result_4 = call4(method_3, (this + 0x544) as u32, 0x513, field_5f0, 0);
        chosen = result_4;
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0x330) as usize;
        call1(method_4, this as u32);
        let object_544_2 = read_u32(this + 0x544) as usize;
        let field_5f0_2 = read_u16(this + 0x5F0) as i16 as u32;
        let method_5 = read_u32(object_544_2 + 0x30) as usize;
        call4(method_5, (this + 0x544) as u32, 0x514, field_5f0_2, 0);
        if (arg4 as i32) >= 0 {
            if (arg4 as i32) < (4u32 as i32) {
                let global_2 = read_u32(0x8042_9FB0);
                call2(0x800C_EA20, global_2, arg4);
            }
        }
        let global_3 = read_f32(platform::rel(0x80C5_81C0usize));
        let method_call = platform::guest_fn!(0x8009_BF20, fn(u32, u32, u32, f32) -> u32);
        let result_8 = method_call(this as u32, arg4 & 0xFF, platform::rel(0x80C5_817Cu32), global_3);
        chosen = result_8;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C33D90` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8023a0b0_80c33d90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_4998u32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80C5_81F8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_81FCusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let global_3 = read_f32(0x8042_C230);
    let global_4 = read_f32(platform::rel(0x80C5_8228usize));
    let field_7fbd3e5c = read_u16(((result_5.rotate_left(1) & 0x1FE).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    write_u8(this + 0x348, result_5 as u8);
    write_u16(this + 0x102, field_7fbd3e5c as u16);
    write_f32(this + 0xB4, global_3);
    write_f32(this + 0x114, global_4);
    write_u32(this + 0x360, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C33E50` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c33e50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C34210` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c34210() {
}

/// Calls `0x8009CC00`.
///
/// # Original (untabled)
/// - Address: `0x80C34300` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009cc00_80c34300(arg3: u32) -> u32 {
    let result = call1(0x8009_CC00, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C34310` (`d_en_bossNP`), 80 bytes.
pub unsafe fn step_through_virtual_80c34310(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_644 = read_u32(this + 0x644) as usize;
    let method_2 = read_u32(object_644 + 0x14) as usize;
    let result_2 = call1(method_2, (this + 0x644) as u32);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C343E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c343e0() -> f32 {
    let global = read_f32(platform::rel(0x80C5_8180usize));
    global
}

/// Calls `0x8009CEC0`.
///
/// # Original (untabled)
/// - Address: `0x80C343F0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009cec0_80c343f0(arg3: u32) -> u32 {
    let result = call1(0x8009_CEC0, arg3);
    result
}

/// Calls `0x8009CED0`.
///
/// # Original (untabled)
/// - Address: `0x80C34400` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009ced0_80c34400(arg3: u32) -> u32 {
    let result = call1(0x8009_CED0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C34410` (`d_en_bossNP`), 92 bytes.
pub unsafe fn step_through_80166110_80c34410(this: usize) -> u32 {
    call2(0x8016_6110, (this + 0x67C) as u32, 0);
    let global = read_f32(platform::rel(0x80C5_822Cusize));
    write_f32(this + 0xB4, global);
    write_u16(this + 0x100, 0);
    write_u16(this + 0x102, 0);
    let result_2 = call1(0x8009_BA50, this as u32);
    write_u32(this + 0x360, 1);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C34470` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c34470() {
}

/// Calls `0x8009D980`.
///
/// # Original (untabled)
/// - Address: `0x80C34480` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_8009d980_80c34480(arg3: u32) -> u32 {
    let result = call1(0x8009_D980, arg3);
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80C34490` (`d_en_bossNP`), 24 bytes.
pub unsafe fn call_slot_d4_80c34490(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, 0x8035_78F4);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C344B0` (`d_en_bossNP`), 1088 bytes.
pub unsafe fn step_through_80c349e0_80c344b0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80C6_4E84usize));
    let global_2 = read_u32(platform::rel(0x80C6_4E88usize));
    let global_3 = read_u32(platform::rel(0x80C6_4E8Cusize));
    let global_4 = read_u32(platform::rel(0x80C6_4E90usize));
    let global_5 = read_u32(platform::rel(0x80C6_4E94usize));
    let global_6 = read_u32(platform::rel(0x80C6_4E98usize));
    let global_7 = read_u32(platform::rel(0x80C6_4E9Cusize));
    let global_8 = read_u32(platform::rel(0x80C6_4EA0usize));
    let global_9 = read_u32(platform::rel(0x80C6_4EA4usize));
    write_u32(stack + 0x90, global);
    write_u32(stack + 0x94, global_2);
    write_u32(stack + 0x98, global_3);
    write_u32(stack + 0x9C, global_4);
    write_u32(stack + 0xA0, global_5);
    write_u32(stack + 0xA4, global_6);
    write_u32(stack + 0xA8, global_7);
    write_u32(stack + 0xAC, global_8);
    write_u32(stack + 0xB0, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_49E0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x80C6_4E9Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x80C6_F66Cu32), platform::rel(0x80C6_4F38u32));
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80C6_F678usize), local_b0);
    write_u32(platform::rel(0x80C6_F67Cusize), local_b4);
    write_u32(platform::rel(0x80C6_F680usize), local_b8);
    write_u32(platform::rel(0x80C6_F684usize), local_a4);
    write_u32(platform::rel(0x80C6_F688usize), local_a8);
    write_u32(platform::rel(0x80C6_F68Cusize), local_ac);
    write_u32(platform::rel(0x80C6_F690usize), local_98);
    write_u32(platform::rel(0x80C6_F694usize), local_9c);
    write_u32(platform::rel(0x80C6_F698usize), local_a0);
    write_u32(platform::rel(0x80C6_F66Cusize), platform::rel(0x80C6_4FF8u32));
    write_u32(platform::rel(0x80C6_F69Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F66Cu32), platform::rel(0x80C3_4950u32), platform::rel(0x80C6_F660u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x80C6_4EA8usize));
    let global_11 = read_u32(platform::rel(0x80C6_4EACusize));
    let global_12 = read_u32(platform::rel(0x80C6_4EB0usize));
    let global_13 = read_u32(platform::rel(0x80C6_4EB4usize));
    let global_14 = read_u32(platform::rel(0x80C6_4EB8usize));
    let global_15 = read_u32(platform::rel(0x80C6_4EBCusize));
    let global_16 = read_u32(platform::rel(0x80C6_4EC0usize));
    let global_17 = read_u32(platform::rel(0x80C6_4EC4usize));
    let global_18 = read_u32(platform::rel(0x80C6_4EC8usize));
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
    method_call(platform::rel(0x80C6_F6B0u32), platform::rel(0x80C6_4F60u32), platform::rel(0x80C6_4EC0u32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80C6_F6B0usize), platform::rel(0x80C6_502Cu32));
    write_u32(platform::rel(0x80C6_F6BCusize), local_8c);
    write_u32(platform::rel(0x80C6_F6C0usize), local_90);
    write_u32(platform::rel(0x80C6_F6C4usize), local_94);
    write_u32(platform::rel(0x80C6_F6C8usize), local_80);
    write_u32(platform::rel(0x80C6_F6CCusize), local_84);
    write_u32(platform::rel(0x80C6_F6D0usize), local_88);
    write_u32(platform::rel(0x80C6_F6D4usize), local_74);
    write_u32(platform::rel(0x80C6_F6D8usize), local_78);
    write_u32(platform::rel(0x80C6_F6DCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F6B0u32), platform::rel(0x80C3_48F0u32), platform::rel(0x80C6_F6A0u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x80C6_4ECCusize));
    let global_20 = read_u32(platform::rel(0x80C6_4ED0usize));
    let global_21 = read_u32(platform::rel(0x80C6_4ED4usize));
    let global_22 = read_u32(platform::rel(0x80C6_4ED8usize));
    let global_23 = read_u32(platform::rel(0x80C6_4EDCusize));
    let global_24 = read_u32(platform::rel(0x80C6_4EE0usize));
    let global_25 = read_u32(platform::rel(0x80C6_4EE4usize));
    let global_26 = read_u32(platform::rel(0x80C6_4EE8usize));
    let global_27 = read_u32(platform::rel(0x80C6_4EECusize));
    write_u32(stack + 0x48, global_19);
    write_u32(stack + 0x4C, global_20);
    write_u32(stack + 0x50, global_21);
    write_u32(stack + 0x54, global_22);
    write_u32(stack + 0x58, global_23);
    write_u32(stack + 0x5C, global_24);
    write_u32(stack + 0x60, global_25);
    write_u32(stack + 0x64, global_26);
    write_u32(stack + 0x68, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_49D0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80C6_4EE4u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x80C6_F6ECu32), platform::rel(0x80C6_4F84u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80C6_F6F8usize), local_68);
    write_u32(platform::rel(0x80C6_F6FCusize), local_6c);
    write_u32(platform::rel(0x80C6_F700usize), local_70);
    write_u32(platform::rel(0x80C6_F704usize), local_5c);
    write_u32(platform::rel(0x80C6_F708usize), local_60);
    write_u32(platform::rel(0x80C6_F70Cusize), local_64);
    write_u32(platform::rel(0x80C6_F710usize), local_50);
    write_u32(platform::rel(0x80C6_F714usize), local_54);
    write_u32(platform::rel(0x80C6_F718usize), local_58);
    write_u32(platform::rel(0x80C6_F6ECusize), platform::rel(0x80C6_4FF8u32));
    write_u32(platform::rel(0x80C6_F71Cusize), result_6);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F6ECu32), platform::rel(0x80C3_4950u32), platform::rel(0x80C6_F6E0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x80C6_4EF0usize));
    let global_29 = read_u32(platform::rel(0x80C6_4EF4usize));
    let global_30 = read_u32(platform::rel(0x80C6_4EF8usize));
    let global_31 = read_u32(platform::rel(0x80C6_4EFCusize));
    let global_32 = read_u32(platform::rel(0x80C6_4F00usize));
    let global_33 = read_u32(platform::rel(0x80C6_4F04usize));
    let global_34 = read_u32(platform::rel(0x80C6_4F08usize));
    let global_35 = read_u32(platform::rel(0x80C6_4F0Cusize));
    let global_36 = read_u32(platform::rel(0x80C6_4F10usize));
    write_u32(stack + 0x24, global_28);
    write_u32(stack + 0x28, global_29);
    write_u32(stack + 0x2C, global_30);
    write_u32(stack + 0x30, global_31);
    write_u32(stack + 0x34, global_32);
    write_u32(stack + 0x38, global_33);
    write_u32(stack + 0x3C, global_34);
    write_u32(stack + 0x40, global_35);
    write_u32(stack + 0x44, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_49C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80C6_4F08u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x80C6_F72Cu32), platform::rel(0x80C6_4FACu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80C6_F738usize), local_44);
    write_u32(platform::rel(0x80C6_F73Cusize), local_48);
    write_u32(platform::rel(0x80C6_F740usize), local_4c);
    write_u32(platform::rel(0x80C6_F744usize), local_38);
    write_u32(platform::rel(0x80C6_F748usize), local_3c);
    write_u32(platform::rel(0x80C6_F74Cusize), local_40);
    write_u32(platform::rel(0x80C6_F750usize), local_2c);
    write_u32(platform::rel(0x80C6_F754usize), local_30);
    write_u32(platform::rel(0x80C6_F758usize), local_34);
    write_u32(platform::rel(0x80C6_F72Cusize), platform::rel(0x80C6_4FF8u32));
    write_u32(platform::rel(0x80C6_F75Cusize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80C6_F72Cu32), platform::rel(0x80C3_4950u32), platform::rel(0x80C6_F720u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x80C6_4F14usize));
    let global_38 = read_u32(platform::rel(0x80C6_4F18usize));
    let global_39 = read_u32(platform::rel(0x80C6_4F1Cusize));
    let global_40 = read_u32(platform::rel(0x80C6_4F20usize));
    let global_41 = read_u32(platform::rel(0x80C6_4F24usize));
    let global_42 = read_u32(platform::rel(0x80C6_4F28usize));
    let global_43 = read_u32(platform::rel(0x80C6_4F2Cusize));
    let global_44 = read_u32(platform::rel(0x80C6_4F30usize));
    let global_45 = read_u32(platform::rel(0x80C6_4F34usize));
    write_u32(stack, global_37);
    write_u32(stack + 4, global_38);
    write_u32(stack + 8, global_39);
    write_u32(stack + 0xC, global_40);
    write_u32(stack + 0x10, global_41);
    write_u32(stack + 0x14, global_42);
    write_u32(stack + 0x18, global_43);
    write_u32(stack + 0x1C, global_44);
    write_u32(stack + 0x20, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80C3_49B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80C6_4F2Cu32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80C6_F76Cu32), platform::rel(0x80C6_4FD4u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80C6_F778usize), local_20);
    write_u32(platform::rel(0x80C6_F77Cusize), local_24);
    write_u32(platform::rel(0x80C6_F780usize), local_28);
    write_u32(platform::rel(0x80C6_F784usize), local_14);
    write_u32(platform::rel(0x80C6_F788usize), local_18);
    write_u32(platform::rel(0x80C6_F78Cusize), local_1c);
    write_u32(platform::rel(0x80C6_F790usize), local_8);
    write_u32(platform::rel(0x80C6_F794usize), local_c);
    write_u32(platform::rel(0x80C6_F798usize), local_10);
    write_u32(platform::rel(0x80C6_F76Cusize), platform::rel(0x80C6_4FF8u32));
    write_u32(platform::rel(0x80C6_F79Cusize), result_12);
    let method_call = platform::guest_fn!(platform::rel(0x80C0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80C6_F76Cu32), platform::rel(0x80C3_4950u32), platform::rel(0x80C6_F760u32), local_c, local_8, local_1c, local_18, local_14);
    result_14
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C349F0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c34ad0_80c349f0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C3_4AD0usize), field_30);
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
/// - Address: `0x80C34C40` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c34c40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C35130` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c35130() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35150` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c35150(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let global = read_f32(platform::rel(0x80C5_8348usize));
    let global_2 = read_f32(platform::rel(0x80C5_8354usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8348usize));
    let global_4 = read_f32(platform::rel(0x80C5_8360usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    result_12
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35290` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c35290(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack + 8, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 8) as u32);
    let global = read_f32(platform::rel(0x80C5_8348usize));
    let global_2 = read_f32(platform::rel(0x80C5_8364usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_8348usize));
    let global_4 = read_f32(platform::rel(0x80C5_8368usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_16 = u32::from(read_u16(stack + 0xE));
    write_u16(stack, local_16 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x6D8) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x6D8) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x6D8) as u32, 0);
    result_12
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C353D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c353d0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C353E0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c353e0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C353F0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c353f0(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg4.wrapping_add(0x604));
    call3(0x8016_8180, arg4.wrapping_add(0x604), 0x11, stack as u32);
    let result_3 = call2(0x8016_F130, stack as u32, arg3);
    result_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35450` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c35450(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C6_546Cusize));
    let global_2 = read_f32(platform::rel(0x80C6_5468usize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C6_5474usize));
    let global_4 = read_f32(platform::rel(0x80C6_5470usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C6_5408u32)
}

/// Stores 8 fields, starting at `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C354F0` (`d_en_bossNP`), 116 bytes.
pub unsafe fn copy_into_14_80c354f0(this: usize) -> u32 {
    let object_754 = read_u32(this + 0x754) as usize;
    if (object_754 as u32) == 0 {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80C6_5408usize));
    write_f32(object_754 + 0x14, global);
    let object_754_2 = read_u32(this + 0x754) as usize;
    let global_2 = read_f32(platform::rel(0x80C6_540Cusize));
    write_f32(object_754_2 + 0x18, global_2);
    let object_754_3 = read_u32(this + 0x754) as usize;
    let global_3 = read_f32(platform::rel(0x80C6_5410usize));
    write_f32(object_754_3 + 0x1C, global_3);
    let object_754_4 = read_u32(this + 0x754) as usize;
    let global_4 = read_f32(platform::rel(0x80C6_5414usize));
    write_f32(object_754_4 + 0x20, global_4);
    let object_754_5 = read_u32(this + 0x754) as usize;
    let global_5 = read_f32(platform::rel(0x80C6_5418usize));
    write_f32(object_754_5 + 0x24, global_5);
    let object_754_6 = read_u32(this + 0x754) as usize;
    let global_6 = read_f32(platform::rel(0x80C6_541Cusize));
    write_f32(object_754_6 + 0x28, global_6);
    let object_754_7 = read_u32(this + 0x754) as usize;
    let global_7 = read_f32(platform::rel(0x80C6_5420usize));
    write_f32(object_754_7 + 0x2C, global_7);
    let object_754_8 = read_u32(this + 0x754) as usize;
    let global_8 = read_f32(platform::rel(0x80C6_5424usize));
    write_f32(object_754_8 + 0x30, global_8);
    object_754_8 as u32
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C35570` (`d_en_bossNP`), 100 bytes.
pub unsafe fn call_80064680_80c35570(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_764 = read_u32(this + 0x764);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(0x106, this as u32, field_764, stack as u32, 0, 0, field_b0, field_ac);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C355E0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80162d00_80c355e0(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    let chosen: u32;
    if field_770 == 0 {
        chosen = 0;
    } else {
        let result = call1(0x8016_2D00, field_770);
        chosen = result;
    }
    let chosen_2: u32;
    if chosen != 0 {
        let object_60 = read_u32(chosen.wrapping_add(0x60) as usize) as usize;
        let method = read_u32(object_60 + 0x11C) as usize;
        let result_2 = call1(method, chosen);
        chosen_2 = result_2;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35630` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35630() -> f32 {
    let global = read_f32(platform::rel(0x80C6_5438usize));
    global
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C356D0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c356d0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_546Cusize));
    let global_2 = read_f32(platform::rel(0x80C6_5468usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_5474usize));
    let global_4 = read_f32(platform::rel(0x80C6_5470usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_8294u32), platform::rel(0x80C5_8288u32), platform::rel(0x80C5_82A0u32), platform::rel(0x80C6_5408u32), global_3);
    result
}

/// Calls `0x8006D090`.
///
/// # Original (untabled)
/// - Address: `0x80C35720` (`d_en_bossNP`), 72 bytes.
pub unsafe fn call_8006d090_80c35720(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80C6_547Cusize));
    let global_2 = read_f32(platform::rel(0x80C6_5478usize));
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global);
    let global_3 = read_f32(platform::rel(0x80C6_5484usize));
    let global_4 = read_f32(platform::rel(0x80C6_5480usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80C5_82B8u32), platform::rel(0x80C5_82ACu32), platform::rel(0x80C5_82C8u32), platform::rel(0x80C6_5408u32), global_3);
    result
}

/// Stores 4 fields, starting at `+0x7B8`.
///
/// # Original (untabled)
/// - Address: `0x80C35770` (`d_en_bossNP`), 52 bytes.
pub unsafe fn copy_into_7b8_80c35770(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80C5_8378usize));
    let global_2 = read_f32(platform::rel(0x80C5_837Cusize));
    let field_7f3a7c90 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80C5_8370u32))) as usize);
    write_f32(this + 0x7B8, field_7f3a7c90);
    write_f32(this + 0x7BC, global);
    write_f32(this + 0x7C0, global_2);
    write_f32(this + 0x7C4, global);
    global
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C357B0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c357b0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    let chosen_3: u32;
    if chosen != 0 {
        let global = read_u16(platform::rel(0x80C6_5432usize)) as i16 as u32;
        chosen_3 = global;
    } else {
        let global_2 = read_u16(platform::rel(0x80C6_5434usize)) as i16 as u32;
        chosen_3 = global_2;
    }
    chosen_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35850` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35850() -> u32 {
    let global = read_u16(platform::rel(0x80C6_5430usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35860` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35860() -> f32 {
    let global = read_f32(platform::rel(0x80C6_544Cusize));
    global
}

/// Stores to `+0xACC`.
///
/// # Original (untabled)
/// - Address: `0x80C35870` (`d_en_bossNP`), 20 bytes.
pub unsafe fn set_acc_80c35870(this: usize) {
    let global = read_f32(platform::rel(0x80C6_5450usize));
    write_f32(this + 0xACC, global);
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80C35890` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_0_80c35890() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C358A0` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_virtual_80c358a0(this: usize) -> f32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result == 0 {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method_2, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    let chosen_3: f32;
    if chosen != 0 {
        let global = read_f32(platform::rel(0x80C6_5428usize));
        chosen_3 = global;
    } else {
        let global_2 = read_f32(platform::rel(0x80C6_542Cusize));
        chosen_3 = global_2;
    }
    chosen_3
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35940` (`d_en_bossNP`), 36 bytes.
pub unsafe fn copy_into_0_80c35940(this: usize) {
    let global = read_f32(platform::rel(0x80C6_543Cusize));
    write_f32(this, global);
    let global_2 = read_f32(platform::rel(0x80C6_5440usize));
    write_f32(this + 4, global_2);
    let global_3 = read_f32(platform::rel(0x80C6_5444usize));
    write_f32(this + 8, global_3);
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35970` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35970() -> u32 {
    let global = read_u16(platform::rel(0x80C6_5448usize)) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35980` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35980() -> u32 {
    let global = read_u16(platform::rel(0x80C6_5454usize)) as i16 as u32;
    global
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x80C35A80` (`d_en_bossNP`), 92 bytes.
pub unsafe fn call_slot_a0_80c35a80(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ad8 = read_f32(this + 0xAD8);
    write_f32(stack, field_ad8);
    let field_adc = read_f32(this + 0xADC);
    write_f32(stack + 4, field_adc);
    let field_ae0 = read_f32(this + 0xAE0);
    write_f32(stack + 8, field_ae0);
    let object_af4 = read_u32(this + 0xAF4) as usize;
    let method = read_u32(object_af4 + 0xA0) as usize;
    let result = call6(method, (this + 0xAF4) as u32, platform::rel(0x80C6_54DCu32), 0, stack as u32, 0, 0);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35AE0` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c35ae0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_54E8u32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35B50` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35b50() -> f32 {
    let global = read_f32(platform::rel(0x80C6_5458usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C35B60` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c35b60() -> f32 {
    let global = read_f32(platform::rel(0x80C6_545Cusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C35BF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c35bf0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35C00` (`d_en_bossNP`), 140 bytes.
pub unsafe fn step_through_8006cde0_80c35c00(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global);
    }
    let result_5 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x494) as usize;
        let result_6 = call1(method_2, this as u32);
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C35DF0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c35df0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35E00` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80c35e00(this: usize) {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let field_ec = read_f32(this + 0xEC);
    let global = read_f32(platform::rel(0x80C5_839Cusize));
    if field_ec <= global {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80C6_F82Cu32), global);
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35EA0` (`d_en_bossNP`), 268 bytes.
pub unsafe fn step_through_8023a0b0_80c35ea0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_83A0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_83A0usize) + 4)));
    let global_2 = read_u16(platform::rel(0x80C6_5488usize)) as i16 as u32;
    write_u32(stack + 8, 0x4330_0000);
    write_u32(stack + 0xC, global_2 ^ 0x8000_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let method_call = platform::guest_fn!(0x8023_A0B0, fn(u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0x600) as u32, platform::rel(0x80C6_54FCu32), global_2, global as f32);
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, fsubs(local_10, global));
    let global_3 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_3);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_54FCu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_4 = read_f32(platform::rel(0x80C5_8348usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    let result_8 = method_call((this + 0x6AC) as u32, 0, global_5);
    result_8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C35FB0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c35fb0() {
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C35FC0` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_8006cde0_80c35fc0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_6 = call2(method_3, this as u32, platform::rel(0x80C6_F86Cu32));
        chosen = result_6;
    } else {
        chosen = result_5;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36060` (`d_en_bossNP`), 320 bytes.
pub unsafe fn step_through_8023a0b0_80c36060(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_550Cu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8348usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_550Cu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8348usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let global_5 = read_f32(platform::rel(0x80C5_8348usize));
    write_f32(this + 0xE8, global_5);
    let global_6 = read_f32(platform::rel(0x80C5_83A8usize));
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x550) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global_6);
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x24) as usize;
    call3(method_2, (this + 0x544) as u32, 0x523, 0);
    let pointer = read_u32(0x8042_9D40) as usize;
    let object_18 = read_u32(pointer + 0x18) as usize;
    if (object_18 as u32) != 0 {
        write_u32(object_18 + 0x3D4, 1);
    }
    let global_7 = read_f32(platform::rel(0x80C5_83ACusize));
    write_f32(this + 0xB4, global_7);
    write_u32(this + 0x360, 1);
    object_18 as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C361A0` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c361a0() {
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C361B0` (`d_en_bossNP`), 392 bytes.
pub unsafe fn step_through_8006cde0_80c361b0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let global = read_f32(platform::rel(0x80C5_83B0usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x644) as u32, global);
    if result_5 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x80C5_83A8usize));
        let method_3 = read_u32(object_60 + 0x550) as usize;
        let method_call = platform::guest_fn!(method_3, fn(u32, f32) -> u32);
        method_call(this as u32, global_2);
        let object_544 = read_u32(this + 0x544) as usize;
        let method_4 = read_u32(object_544 + 0x24) as usize;
        call3(method_4, (this + 0x544) as u32, 0x524, 0);
    } else {
        let global_3 = read_f32(platform::rel(0x80C5_8350usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x644) as u32, global_3);
        if result_8 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let global_4 = read_f32(platform::rel(0x80C5_83A8usize));
            let method_5 = read_u32(object_60_2 + 0x550) as usize;
            let method_call = platform::guest_fn!(method_5, fn(u32, f32) -> u32);
            method_call(this as u32, global_4);
            let object_544_2 = read_u32(this + 0x544) as usize;
            let method_6 = read_u32(object_544_2 + 0x24) as usize;
            call3(method_6, (this + 0x544) as u32, 0x525, 0);
        }
    }
    let result_11 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_11 != 0 {
        let global_5 = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global_5);
    }
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let field_500 = u32::from(read_u16(this + 0x500));
            let chosen_2: u32;
            if field_500 == 0 {
                let pointer = read_u32(0x8042_9D40) as usize;
                let object_18 = read_u32(pointer + 0x18) as usize;
                if (object_18 as u32) != 0 {
                    let field_3e4 = read_u32(object_18 + 0x3E4);
                    write_u32(object_18 + 0x3E4, field_3e4 | 1);
                }
                chosen_2 = object_18 as u32;
            } else {
                chosen_2 = result_11;
            }
            return chosen_2;
        }
        chosen = result_11;
    } else {
        let result_12 = call1(0x8016_9020, (this + 0x644) as u32);
        if result_12 != 0 {
            let result_13 = call1(0x800A_A5D0, this as u32);
            write_u16(this + 0x500, result_13 as u16);
            write_u32(this + 0x360, 2);
            return result_13;
        }
        chosen = result_12;
    }
    chosen
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36340` (`d_en_bossNP`), 284 bytes.
pub unsafe fn step_through_8023a0b0_80c36340(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_551Cu32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x644) as u32, (this + 0x604) as u32, (stack + 4) as u32, 1);
    let global = read_f32(platform::rel(0x80C5_8348usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x644) as u32, global);
    let global_2 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x644) as u32, global_2);
    let result_5 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_551Cu32));
    write_u32(this + 0x6A8, result_5);
    write_u32(stack, result_5);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, stack as u32, 0, 1);
    let global_3 = read_f32(platform::rel(0x80C5_8348usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x604) as u32, (this + 0x6AC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x80C5_8344usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6AC) as u32, 0, global_4);
    let field_120 = read_u32(this + 0x120);
    let global_5 = read_f32(platform::rel(0x80C5_8348usize));
    let field_384 = read_u32(this + 0x384);
    write_f32(this + 0xE8, global_5);
    write_f32(this + 0xEC, global_5);
    write_f32(this + 0xF0, global_5);
    write_u32(this + 0x120, field_120 | 8);
    write_u32(this + 0x384, field_384 | 3);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x584) as usize;
    let result_9 = call2(method, this as u32, field_120 | 8);
    write_u32(this + 0x360, 1);
    result_9
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C36460` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c36460() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36470` (`d_en_bossNP`), 304 bytes.
pub unsafe fn step_through_8006cde0_80c36470(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    let object_6ac = read_u32(this + 0x6AC) as usize;
    let method_2 = read_u32(object_6ac + 0x14) as usize;
    call1(method_2, (this + 0x6AC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global);
    }
    let result_6 = call1(0x8016_9020, (this + 0x644) as u32);
    if result_6 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        call2(method_3, this as u32, platform::rel(0x80C6_F8ECu32));
    } else {
        let global_2 = read_f32(platform::rel(0x80C5_83B4usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_8 = method_call((this + 0x644) as u32, global_2);
        if result_8 != 0 {
            let object_544 = read_u32(this + 0x544) as usize;
            let method_4 = read_u32(object_544 + 0x24) as usize;
            call3(method_4, (this + 0x544) as u32, 0x526, 0);
        } else {
            let global_3 = read_f32(platform::rel(0x80C5_83B8usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_10 = method_call((this + 0x644) as u32, global_3);
            if result_10 != 0 {
                let object_544_2 = read_u32(this + 0x544) as usize;
                let method_5 = read_u32(object_544_2 + 0x24) as usize;
                call3(method_5, (this + 0x544) as u32, 0x527, 0);
            }
        }
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_6 = read_u32(object_60_2 + 0x584) as usize;
    let result_12 = call1(method_6, this as u32);
    result_12
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C36640` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c36640() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36650` (`d_en_bossNP`), 204 bytes.
pub unsafe fn step_through_8006cde0_80c36650(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x1C) as usize;
    call1(method, (this + 0x604) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_4 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_4 != 0 {
        let global = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global);
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x4C4) as usize;
    let result_5 = call1(method_2, this as u32);
    let result_6 = call2(0x800A_A620, this as u32, result_5 as i16 as u32);
    let result_7 = call1(0x8016_9020, (this + 0x644) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let chosen_2: u32;
        if result_6 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_2 + 0xD4) as usize;
            let result_8 = call2(method_3, this as u32, platform::rel(0x80C6_F92Cu32));
            chosen_2 = result_8;
        } else {
            chosen_2 = result_7;
        }
        chosen = chosen_2;
    } else {
        chosen = result_7;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C36900` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c36900() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36910` (`d_en_bossNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80c36910(this: usize, value1: f32) -> f32 {
    let field_360 = read_u32(this + 0x360);
    let chosen: f32;
    if field_360 == 1 {
        let object_604 = read_u32(this + 0x604) as usize;
        let method = read_u32(object_604 + 0x1C) as usize;
        call1(method, (this + 0x604) as u32);
        call1(0x8006_CDE0, this as u32);
        call1(0x8009_55F0, this as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x52C) as usize;
        call1(method_2, this as u32);
        let field_500 = u32::from(read_u16(this + 0x500));
        if field_500 == 0 {
            let field_384 = read_u32(this + 0x384);
            write_u32(this + 0x384, field_384 & 0xFFFF_FFFC);
        }
        let pointer = read_u32(0x8042_9E00) as usize;
        let global = read_f32(platform::rel(0x80C5_8400usize));
        let field_40 = read_f32(pointer + 0x40);
        let field_38 = read_f32(pointer + 0x38);
        let field_ac = read_f32(this + 0xAC);
        if field_ac >= fadds(f64::from(global), f64::from(fadds(f64::from(field_38), f64::from(field_40)))) {
            let field_360_2 = read_u32(this + 0x360);
            write_u32(this + 0x360, field_360_2.wrapping_add(1));
        }
        chosen = field_ac;
    } else {
        chosen = value1;
    }
    chosen
}

/// Calls `0x800ADAF0`.
///
/// # Original (untabled)
/// - Address: `0x80C36C00` (`d_en_bossNP`), 4 bytes.
pub unsafe fn forward_to_800adaf0_80c36c00(arg3: u32) -> u32 {
    let result = call1(0x800A_DAF0, arg3);
    result
}

/// Stores to `+0xF4`.
///
/// # Original (untabled)
/// - Address: `0x80C36E10` (`d_en_bossNP`), 28 bytes.
pub unsafe fn set_f4_80c36e10(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e7c = read_f32((((this as u32).wrapping_add((field_348 ^ 1) << 2)).wrapping_add(0xE7C)) as usize);
    write_f32(this + 0xF4, field_e7c);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C36E30` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c36e30() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C36E40` (`d_en_bossNP`), 288 bytes.
pub unsafe fn step_through_8006cd90_80c36e40(this: usize) {
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x548) as usize;
    call1(method, this as u32);
    let result_5 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_5 != 0 {
        let global = read_f32(platform::rel(0x80C5_8348usize));
        write_f32(this + 0xEC, global);
    }
    let field_ac0 = read_u16(this + 0xAC0) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0xAC0, field_ac0.wrapping_sub(0x60) as u16);
    write_u16(this + 0x102, field_102.wrapping_add(field_ac0) as u16);
    if ((field_ac0.wrapping_sub(0x60) as i16 as u32) as i32) < 0 {
        write_u16(this + 0xAC0, 0);
    }
    call3(0x8015_F4F0, (this + 0x104) as u32, 0, 0x80);
    let field_e8 = read_f32(this + 0xE8);
    let global_2 = read_f32(platform::rel(0x80C5_8348usize));
    let global_3 = read_f32(platform::rel(0x80C6_5460usize));
    let chosen: f32;
    if field_e8 > global_2 {
        chosen = field_e8;
    } else {
        chosen = -field_e8;
    }
    if chosen < global_3 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x520) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32) -> u32);
        let result_7 = method_call(this as u32, platform::rel(0x80C6_5408u32), chosen, global_3);
        let object_348 = u32::from(read_u8(this + 0x348));
        let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
        write_u16(this + 0x102, ((field_7fbd3e60 as i8 as u32).wrapping_mul(result_7)) as u16);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        call3(method_3, this as u32, 0x8035_85C4, 0x8042_C1A0);
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x80C378E0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn destroy_80c378e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80C379D0` (`d_en_bossNP`), 220 bytes.
pub unsafe fn step_through_80c37ab0_80c379d0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x80C3_7AB0usize), field_30);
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
/// - Address: `0x80C37C20` (`d_en_bossNP`), 48 bytes.
pub unsafe fn call_slot_0_80c37c20(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38060` (`d_en_bossNP`), 464 bytes.
pub unsafe fn step_through_800df180_80c38060(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80C6_6360u32), platform::rel(0x80C6_6350u32), global);
    write_u32(this + 0x600, result);
    let result_2 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_6360u32));
    write_u32(stack + 0x24, result_2);
    call6(0x8016_9D90, (this + 0x604) as u32, (stack + 0x24) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x604) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_6368u32));
    write_u32(stack + 0x1C, result_5);
    write_u32(stack + 0x20, result_2);
    call5(0x8016_50D0, (this + 0x644) as u32, (stack + 0x20) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0);
    let result_7 = call2(0x8023_A200, (this + 0x600) as u32, platform::rel(0x80C6_6370u32));
    write_u32(this + 0x6A8, result_7);
    write_u32(stack + 0x14, result_7);
    write_u32(stack + 0x18, result_2);
    call6(0x8016_6830, (this + 0x6AC) as u32, (stack + 0x18) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0, 1);
    let field_6a8 = read_u32(this + 0x6A8);
    write_u32(stack + 0x28, field_6a8);
    call5(0x8016_6BD0, (this + 0x6AC) as u32, (this + 0x604) as u32, (stack + 0x28) as u32, 0, 0);
    let result_10 = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_6380u32));
    write_u32(stack + 0xC, result_10);
    write_u32(stack + 0x10, result_2);
    call6(0x8016_5C30, (this + 0x67C) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0, 2);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    call3(0x8016_6340, (this + 0x67C) as u32, 0, 0);
    let result_14 = call2(0x8023_9E30, (this + 0x600) as u32, platform::rel(0x80C6_6388u32));
    write_u32(stack + 8, result_14);
    call6(0x8016_9D90, (this + 0x6D8) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4C00, (this + 0x6D8) as u32);
    let result_17 = call2(0x8023_A0B0, (this + 0x600) as u32, platform::rel(0x80C6_6394u32));
    write_u32(stack, result_17);
    write_u32(stack + 4, result_14);
    let result_18 = call5(0x8016_50D0, (this + 0x718) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_18
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80C38260` (`d_en_bossNP`), 4 bytes.
pub unsafe fn do_nothing_80c38260() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80C38270` (`d_en_bossNP`), 8 bytes.
pub unsafe fn return_1_80c38270() -> u32 {
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38340` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c38340(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let global = read_f32(platform::rel(0x80C5_859Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_85A4usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_85C8usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x604) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x604) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x604) as u32, 0);
    result_12
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38480` (`d_en_bossNP`), 308 bytes.
pub unsafe fn step_through_80064af0_80c38480(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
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
    let global = read_f32(platform::rel(0x80C5_859Cusize));
    let global_2 = read_f32(platform::rel(0x80C5_85CCusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x50) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x50) as u32, (this + 0x7C) as u32);
    let local_14 = u32::from(read_u16(stack + 0xC));
    write_u16(stack + 4, local_14 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global_3 = read_f32(platform::rel(0x80C5_859Cusize));
    let global_4 = read_f32(platform::rel(0x80C5_85D0usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
    let local_18 = u32::from(read_u16(stack + 0x10));
    write_u16(stack, local_18 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x6D8) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x6D8) as u32, (this + 0xDC) as u32);
    let result_12 = call2(0x8016_A1A0, (this + 0x6D8) as u32, 0);
    result_12
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C385C0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c385c0(this: usize) -> u32 {
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x14) as usize;
    let result = call1(method, (this + 0x604) as u32);
    result
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80C385D0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn call_slot_14_80c385d0(this: usize) -> u32 {
    let object_6d8 = read_u32(this + 0x6D8) as usize;
    let method = read_u32(object_6d8 + 0x14) as usize;
    let result = call1(method, (this + 0x6D8) as u32);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C385E0` (`d_en_bossNP`), 88 bytes.
pub unsafe fn step_through_80168400_80c385e0(arg3: u32, arg4: u32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, arg4.wrapping_add(0x604));
    call3(0x8016_8180, arg4.wrapping_add(0x604), 0x11, stack as u32);
    let result_3 = call2(0x8016_F130, stack as u32, arg3);
    result_3
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38640` (`d_en_bossNP`), 148 bytes.
pub unsafe fn step_through_80168400_80c38640(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8016_8400, (this + 0x604) as u32);
    call3(0x8016_8180, (this + 0x604) as u32, 8, (stack + 0x10) as u32);
    call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
    let local_c = read_f32(stack + 4);
    let local_8 = read_f32(stack);
    let global = read_f32(platform::rel(0x80C6_6330usize));
    let global_2 = read_f32(platform::rel(0x80C6_632Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x168, fsubs(f64::from(fadds(f64::from(local_c), f64::from(global))), f64::from(field_b0)));
    write_f32(this + 0x164, fsubs(f64::from(fadds(f64::from(local_8), f64::from(global_2))), f64::from(field_ac)));
    let global_3 = read_f32(platform::rel(0x80C6_6338usize));
    let global_4 = read_f32(platform::rel(0x80C6_6334usize));
    write_f32(this + 0x16C, global_4);
    write_f32(this + 0x170, global_3);
    platform::rel(0x80C6_62B0u32)
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C386E0` (`d_en_bossNP`), 152 bytes.
pub unsafe fn step_through_virtual_80c386e0(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0xC) as usize;
    let result = call1(method, object_5f8 as u32);
    if result != 0 {
        let global = read_u16(platform::rel(0x80C6_6304usize)) as i16 as u32;
        write_u32(this + 0x798, global);
    } else {
        let object_5f8_2 = read_u32(this + 0x5F8) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_2 = read_u32(vtable_2 + 0x10) as usize;
        let result_2 = call1(method_2, object_5f8_2 as u32);
        if result_2 != 0 {
            let global_2 = read_u16(platform::rel(0x80C6_6306usize)) as i16 as u32;
            write_u32(this + 0x798, global_2);
        } else {
            let global_3 = read_u16(platform::rel(0x80C6_6308usize)) as i16 as u32;
            write_u32(this + 0x798, global_3);
        }
    }
    platform::rel(0x80C6_62B0u32)
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38780` (`d_en_bossNP`), 180 bytes.
pub unsafe fn step_through_80064680_80c38780(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_7f3a7a28 = read_u32(((arg4 << 2).wrapping_add(platform::rel(0x80C5_85D8u32))) as usize);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    let field_e90 = read_f32(this + 0xE90);
    write_f32(stack + 4, field_e90);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(stack + 8, field_b4);
    let result = call6(0x8006_4680, 0x10A, this as u32, field_7f3a7a28, stack as u32, 0, 0);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let object_60 = read_u32(result.wrapping_add(0x60) as usize) as usize;
        let method = read_u32(object_60 + 0x288) as usize;
        let method_call = platform::guest_fn!(method, fn(u32) -> f32);
        let result_2 = method_call(result);
        let local_c = read_f32(stack + 4);
        let local_8 = read_f32(stack);
        write_f32(stack + 4, fadds(f64::from(local_c), f64::from(result_2)));
        write_f32(result.wrapping_add(0xAC) as usize, local_8);
        let local_c_2 = read_f32(stack + 4);
        write_f32(result.wrapping_add(0xB0) as usize, local_c_2);
        let local_10 = read_f32(stack + 8);
        write_f32(result.wrapping_add(0xB4) as usize, local_10);
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Calls `0x80064680`.
///
/// # Original (untabled)
/// - Address: `0x80C38840` (`d_en_bossNP`), 100 bytes.
pub unsafe fn call_80064680_80c38840(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_764 = read_u32(this + 0x764);
    let field_77c = read_f32(this + 0x77C);
    let field_778 = read_f32(this + 0x778);
    let field_774 = read_f32(this + 0x774);
    write_f32(stack, field_774);
    write_f32(stack + 4, field_778);
    write_f32(stack + 8, field_77c);
    let method_call = platform::guest_fn!(0x8006_4680, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(0x108, this as u32, field_764, stack as u32, 0, 0, field_778, field_774);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let field_0 = read_u32(result as usize);
        chosen = field_0;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C388B0` (`d_en_bossNP`), 76 bytes.
pub unsafe fn step_through_80162d00_80c388b0(this: usize) -> u32 {
    let field_770 = read_u32(this + 0x770);
    if field_770 == 0 {
        return 0;
    }
    // No instruction between bl and bctrl overwrites the lookup's r3 or r4.
    #[cfg(feature = "guest-memory")]
    let regs = platform::call_registers(0x8016_2D00, &[field_770], &[]).expect("guest call failed");
    #[cfg(feature = "guest-memory")]
    let chosen = regs.r3;
    #[cfg(not(feature = "guest-memory"))]
    let chosen = call1(0x8016_2D00, field_770);
    if chosen == 0 {
        return 0;
    }
    let object_60 = read_u32(chosen.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0x280) as usize;
    #[cfg(feature = "guest-memory")]
    let result = call2(method, chosen, regs.r4);
    #[cfg(not(feature = "guest-memory"))]
    let result = call1(method, chosen);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C389A0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c389a0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_62E0usize));
    global
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38A50` (`d_en_bossNP`), 108 bytes.
pub unsafe fn step_through_8023a190_80c38a50(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A190, (this + 0x600) as u32, platform::rel(0x80C6_63A4u32));
    write_u32(stack, result);
    call5(0x8016_5FD0, (this + 0x67C) as u32, (this + 0x604) as u32, stack as u32, 0, 0);
    let object_604 = read_u32(this + 0x604) as usize;
    let method = read_u32(object_604 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x604) as u32, (this + 0x67C) as u32);
    result_3
}

/// Calls `0x80162D00`.
///
/// # Original (untabled)
/// - Address: `0x80C38AC0` (`d_en_bossNP`), 28 bytes.
pub unsafe fn call_80162d00_80c38ac0(this: usize) -> u32 {
    let field_e74 = read_u32(this + 0xE74);
    if field_e74 == 0 {
        return 0;
    }
    let result = call1(0x8016_2D00, field_e74);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C38AE0` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c38ae0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_630Cusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C38AF0` (`d_en_bossNP`), 72 bytes.
pub unsafe fn get_0_80c38af0() -> f32 {
    let global = read_f32(platform::rel(0x80C6_6310usize));
    global
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80C38B00` (`d_en_bossNP`), 56 bytes.
pub unsafe fn query_0_80c38b00() -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u16(platform::rel(0x80C6_6318usize)) as i16 as u32;
    write_u32(stack, 0x4330_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80C5_85E0usize))) << 32) | u64::from(read_u32(platform::rel(0x80C5_85E0usize) + 4)));
    write_u32(stack + 4, global ^ 0x8000_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    fsubs(local_8, global_2)
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80C38B40` (`d_en_bossNP`), 16 bytes.
pub unsafe fn get_0_80c38b40() -> f32 {
    let global = read_f32(platform::rel(0x80C6_631Cusize));
    global
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38D90` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_800a9550_80c38d90(this: usize) -> u32 {
    call1(0x800A_9550, this as u32);
    call1(platform::rel(0x80C3_8FC0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_3 = call1(method, this as u32);
    let chosen: u32;
    if result_3 != 0 {
        let object_60_2 = read_u32(result_3.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x8082_CDC8u32));
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38E00` (`d_en_bossNP`), 104 bytes.
pub unsafe fn step_through_800a9720_80c38e00(this: usize) -> u32 {
    call1(0x800A_9720, this as u32);
    call1(platform::rel(0x80C3_8FC0usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_3 = call1(method, this as u32);
    let chosen: u32;
    if result_3 != 0 {
        let object_60_2 = read_u32(result_3.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x8082_CDC8u32));
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38E70` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_800a9810_80c38e70(this: usize) -> u32 {
    call1(0x800A_9810, this as u32);
    call1(platform::rel(0x80C3_8FC0usize), this as u32);
    write_u16(this + 0xEB8, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_3 = call1(method, this as u32);
    let chosen: u32;
    if result_3 != 0 {
        let object_60_2 = read_u32(result_3.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x8082_CDC8u32));
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C38F50` (`d_en_bossNP`), 112 bytes.
pub unsafe fn step_through_800a9a90_80c38f50(this: usize) -> u32 {
    call1(0x800A_9A90, this as u32);
    call1(platform::rel(0x80C3_8FC0usize), this as u32);
    write_u16(this + 0xEB8, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x658) as usize;
    let result_3 = call1(method, this as u32);
    let chosen: u32;
    if result_3 != 0 {
        let object_60_2 = read_u32(result_3.wrapping_add(0x60) as usize) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x8082_CDC8u32));
        chosen = result_4;
    } else {
        chosen = result_3;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80C39030` (`d_en_bossNP`), 128 bytes.
pub unsafe fn step_through_virtual_80c39030(this: usize) -> u32 {
    let object_5f8 = read_u32(this + 0x5F8) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result = call1(method, object_5f8 as u32);
    let chosen: u32;
    if result != 0 {
        let object_544 = read_u32(this + 0x544) as usize;
        let method_2 = read_u32(object_544 + 0x28) as usize;
        let result_2 = call3(method_2, (this + 0x544) as u32, 0x535, 0);
        chosen = result_2;
    } else {
        let object_544_2 = read_u32(this + 0x544) as usize;
        let method_3 = read_u32(object_544_2 + 0x28) as usize;
        let result_3 = call3(method_3, (this + 0x544) as u32, 0x534, 0);
        chosen = result_3;
    }
    chosen
}
