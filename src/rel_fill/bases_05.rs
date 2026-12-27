//! `d_basesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068DF90` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068df90(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 5, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068DFA0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068dfa0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 5, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DFB0` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068dfb0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 4, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068DFD0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068dfd0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 4, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068DFE0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068dfe0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 4, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068DFF0` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068dff0(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 3, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068E010` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068e010(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 3, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068E020` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068e020(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 3, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068E030` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068e030(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 2, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068E050` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068e050(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 2, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068E060` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068e060(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 2, arg3, arg4);
    result
}

/// Calls `0x8068E810`.
///
/// # Original (untabled)
/// - Address: `0x8068E070` (`d_basesNP`), 64 bytes.
pub unsafe fn forward_to_8068e810_8068e070(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call5(platform::rel(0x8068_E810usize), 1, arg3, arg4, arg5, arg3);
    result
}

/// Calls `0x8068E790`.
///
/// # Original (untabled)
/// - Address: `0x8068E090` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e790_8068e090(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E790usize), 1, arg3, arg4);
    result
}

/// Calls `0x8068E710`.
///
/// # Original (untabled)
/// - Address: `0x8068E0A0` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8068e710_8068e0a0(arg3: u32, arg4: u32) -> u32 {
    let result = call3(platform::rel(0x8068_E710usize), 1, arg3, arg4);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068E530` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_801c0bd0_8068e530(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_9C1Cusize));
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
    call2(0x8016_A170, (this + 0xBF4) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0xBF4) as u32, (stack + 0x14) as u32);
    call2(0x8016_A1A0, (this + 0xBF4) as u32, 0);
    let object_bf4 = read_u32(this + 0xBF4) as usize;
    let method = read_u32(object_bf4 + 0x14) as usize;
    call1(method, (this + 0xBF4) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068EB60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068eb60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068EB70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068eb70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068EC30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068ec30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068EC40` (`d_basesNP`), 184 bytes.
pub unsafe fn do_nothing_8068ec40() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068ED00` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_80169d20_8068ed00(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8016_9D20, arg3.wrapping_add(0xBF4), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0xBD4), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x3D0), 0x8007_F810, 0xE4, 9);
        call2(0x8006_71B0, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068ED90` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8068ed90() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_F598usize));
    let global_2 = read_u32(platform::rel(0x807E_F59Cusize));
    let global_3 = read_u32(platform::rel(0x807E_F5A0usize));
    let global_4 = read_u32(platform::rel(0x807E_F5A4usize));
    let global_5 = read_u32(platform::rel(0x807E_F5A8usize));
    let global_6 = read_u32(platform::rel(0x807E_F5ACusize));
    let global_7 = read_u32(platform::rel(0x807E_F5B0usize));
    let global_8 = read_u32(platform::rel(0x807E_F5B4usize));
    let global_9 = read_u32(platform::rel(0x807E_F5B8usize));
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
    method_call(platform::rel(0x8082_AE30u32), platform::rel(0x807E_F5E0u32), platform::rel(0x807E_F5B0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_AE30usize), platform::rel(0x807E_F624u32));
    write_u32(platform::rel(0x8082_AE3Cusize), local_44);
    write_u32(platform::rel(0x8082_AE40usize), local_48);
    write_u32(platform::rel(0x8082_AE44usize), local_4c);
    write_u32(platform::rel(0x8082_AE48usize), local_38);
    write_u32(platform::rel(0x8082_AE4Cusize), local_3c);
    write_u32(platform::rel(0x8082_AE50usize), local_40);
    write_u32(platform::rel(0x8082_AE54usize), local_2c);
    write_u32(platform::rel(0x8082_AE58usize), local_30);
    write_u32(platform::rel(0x8082_AE5Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AE30u32), platform::rel(0x8068_EF50u32), platform::rel(0x8082_AE20u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_F5BCusize));
    let global_11 = read_u32(platform::rel(0x807E_F5C0usize));
    let global_12 = read_u32(platform::rel(0x807E_F5C4usize));
    let global_13 = read_u32(platform::rel(0x807E_F5C8usize));
    let global_14 = read_u32(platform::rel(0x807E_F5CCusize));
    let global_15 = read_u32(platform::rel(0x807E_F5D0usize));
    let global_16 = read_u32(platform::rel(0x807E_F5D4usize));
    let global_17 = read_u32(platform::rel(0x807E_F5D8usize));
    let global_18 = read_u32(platform::rel(0x807E_F5DCusize));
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
    method_call(platform::rel(0x8082_AE70u32), platform::rel(0x807E_F604u32), platform::rel(0x807E_F5D4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_AE70usize), platform::rel(0x807E_F624u32));
    write_u32(platform::rel(0x8082_AE7Cusize), local_20);
    write_u32(platform::rel(0x8082_AE80usize), local_24);
    write_u32(platform::rel(0x8082_AE84usize), local_28);
    write_u32(platform::rel(0x8082_AE88usize), local_14);
    write_u32(platform::rel(0x8082_AE8Cusize), local_18);
    write_u32(platform::rel(0x8082_AE90usize), local_1c);
    write_u32(platform::rel(0x8082_AE94usize), global_10);
    write_u32(platform::rel(0x8082_AE98usize), local_c);
    write_u32(platform::rel(0x8082_AE9Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_AE70u32), platform::rel(0x8068_EF50u32), platform::rel(0x8082_AE60u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068EFB0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_8068efb0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x8068F040` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8068f040(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80064F50`.
///
/// # Original (untabled)
/// - Address: `0x8068F1E0` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_80064f50_8068f1e0(arg3: u32) -> u32 {
    call2(0x8006_4F50, arg3, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8068F210` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8068f210() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8068F4B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8068f4b0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068F4C0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_8068f4c0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8068F520` (`d_basesNP`), 140 bytes.
pub unsafe fn create_8068f520() -> u32 {
    let result = call1(0x8016_28C0, 0x458);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_17D0);
        call2(0x8006_9020, result.wrapping_add(0x3D0), 0x8030_17D0);
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        write_u32(result.wrapping_add(0x3F4) as usize, 0);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_F768u32));
        write_u32(result.wrapping_add(0x400) as usize, 0);
        call2(0x8016_A2F0, result.wrapping_add(0x404), platform::rel(0x807E_F768u32));
        write_u32(result.wrapping_add(0x420) as usize, 0);
        write_u16(result.wrapping_add(0x428) as usize, 0);
        write_u32(result.wrapping_add(0x450) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068F5B0` (`d_basesNP`), 408 bytes.
pub unsafe fn step_through_8008c3e0_8068f5b0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_9CA8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_9CA8usize) + 4)));
    let global_2 = read_f32(platform::rel(0x807C_9C94usize));
    let global_3 = read_f32(platform::rel(0x807C_9C90usize));
    let field_4 = read_u32(this + 4);
    let global_4 = read_f32(platform::rel(0x807C_9C60usize));
    write_u32(stack + 4, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    write_u32(stack, 0x4330_0000);
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_u32(stack + 0xC, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    write_u32(stack + 8, 0x4330_0000);
    write_u32(stack + 0x14, ((field_4 >> 16) & 0xFF) ^ 0x8000_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let field_7f83637c = read_u16(((field_4.rotate_left(1) & 2).wrapping_add(platform::rel(0x807C_9C84u32))) as usize) as i16 as u32;
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    let global_5 = read_u32(platform::rel(0x807C_9C80usize));
    let global_6 = read_f32(platform::rel(0x807C_9C64usize));
    let global_7 = read_f32(platform::rel(0x807C_9C68usize));
    let global_8 = read_f32(platform::rel(0x807C_9C6Cusize));
    write_u8(this + 0x348, (field_4 & 1) as u8);
    write_u16(this + 0x100, 0xE000);
    write_u16(this + 0x102, field_7f83637c as u16);
    write_u16(this + 0x104, 0);
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    write_u32(this + 0x41C, (field_4 >> 16) & 0xFF);
    write_f32(this + 0x410, (f64::from(global_2) / f64::from(fsubs(local_8, global))) as f32);
    write_f32(this + 0x414, (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32);
    write_f32(this + 0x418, (f64::from(global_2) / f64::from(fsubs(local_18, global))) as f32);
    write_u32(this + 0x424, 0);
    write_f32(this + 0x42C, global_4);
    write_f32(this + 0x430, global_6);
    write_f32(this + 0x434, global_7);
    write_f32(this + 0x438, global_8);
    write_u8(this + 0x43C, 3);
    write_u8(this + 0x43D, 0);
    write_u32(this + 0x440, 0x4F);
    write_u32(this + 0x444, 0x0008_8200);
    write_u16(this + 0x448, 0);
    write_u32(this + 0x44C, global_5);
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x148) as u32, this as u32, (this + 0x42C) as u32, 0x0008_8200, 0x4F, 3, platform::rel(0x807C_9C60u32), (field_4 >> 16) & 0xFF, global_7, global_6, global_4, (f64::from(global_2) / f64::from(fsubs(local_18, global))) as f32, (f64::from(global_2) / f64::from(fsubs(local_10, global))) as f32, (f64::from(global_2) / f64::from(fsubs(local_8, global))) as f32, global_2, global_3);
    let global_9 = read_f32(platform::rel(0x807C_9C8Cusize));
    let global_10 = read_f32(platform::rel(0x807C_9C98usize));
    let global_11 = read_f32(platform::rel(0x807C_9C9Cusize));
    let global_12 = read_f32(platform::rel(0x807C_9CA0usize));
    write_f32(this + 0xD0, global_9);
    write_f32(this + 0xD4, global_10);
    write_f32(this + 0xD8, global_9);
    write_u8(this + 0x36D, 1);
    write_f32(this + 0x320, global_9);
    write_f32(this + 0x324, global_9);
    write_f32(this + 0x318, global_11);
    write_f32(this + 0x31C, global_12);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x394) as u32, platform::rel(0x8082_AEB0u32), global_11, global_10, global_9);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068F750` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_800df180_8068f750(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x807E_F754u32), platform::rel(0x807E_F744u32), global);
    write_u32(this + 0x400, result);
    let result_2 = call2(0x8023_9E30, (this + 0x400) as u32, platform::rel(0x807E_F75Cu32));
    write_u32(stack, result_2);
    call6(0x8016_A3A0, (this + 0x404) as u32, stack as u32, (this + 0x3D0) as u32, 0x20, 1, 0);
    let result_4 = call1(0x8006_4BD0, (this + 0x404) as u32);
    result_4
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x8068F7E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_8068f7e0(this: usize) -> u32 {
    let object_404 = read_u32(this + 0x404) as usize;
    let method = read_u32(object_404 + 0x14) as usize;
    call1(method, (this + 0x404) as u32);
    1
}

/// Stores 13 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8068F9A0` (`d_basesNP`), 144 bytes.
pub unsafe fn copy_into_e8_8068f9a0(this: usize, arg4: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_e8 = read_f32(arg4 + 0xE8);
    let global = read_f32(platform::rel(0x807C_9CC8usize));
    let global_2 = read_f32(platform::rel(0x807C_9CD4usize));
    let field_7f836348 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_9CB8u32))) as usize);
    let global_3 = read_f32(platform::rel(0x807C_9CCCusize));
    let global_4 = read_f32(platform::rel(0x807C_9C8Cusize));
    let global_5 = read_f32(platform::rel(0x807C_9CD0usize));
    let field_7f836340 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x807C_9CC0u32))) as usize);
    let global_6 = read_f32(platform::rel(0x807C_9CD8usize));
    let field_7f83637c = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x807C_9C84u32))) as usize) as i16 as u32;
    write_f32(this + 0xE8, fadds(f64::from((f64::from(global) * f64::from(field_e8)) as f32), f64::from(field_7f836348)));
    write_f32(this + 0xEC, global_3);
    write_f32(this + 0xF0, global_4);
    write_u32(this + 0x424, 0);
    write_f32(this + 0x114, global_5);
    write_f32(this + 0xF4, field_7f836340);
    write_f32(this + 0x118, global_2);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0x11C, global_6);
    write_u16(this + 0x428, 0);
    write_u16(this + 0x100, 0xE000);
    write_u16(this + 0x102, field_7f83637c as u16);
    write_u16(this + 0x104, 0);
    global_2
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x8068FA30` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_e8_8068fa30(this: usize) {
    let global = read_f32(platform::rel(0x807C_9C8Cusize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068FA50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068fa50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8068FC30` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8068fc30() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068FCD0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_8006a4b0_8068fcd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, this as u32);
    let result_2 = call5(0x8019_8660, global, 0x1E9, field_0, stack as u32, 0);
    result_2
}

/// Stores 2 fields, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x8068FD30` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_100_8068fd30(this: usize) {
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_428 = read_u16(this + 0x428) as i16 as u32;
    write_u16(this + 0x100, field_100.wrapping_add(0x1400) as u16);
    write_u16(this + 0x428, field_428.wrapping_add(0x800) as u16);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068FD50` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_8068fd50(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x288, stack as u32, 0);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8068FDF0` (`d_basesNP`), 124 bytes.
pub unsafe fn step_through_8016a340_8068fdf0(arg3: u32, arg4: u32) {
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
/// - Address: `0x8068FE70` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_8068fe70() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_F8E0usize));
    let global_2 = read_u32(platform::rel(0x807E_F8E4usize));
    let global_3 = read_u32(platform::rel(0x807E_F8E8usize));
    let global_4 = read_u32(platform::rel(0x807E_F8ECusize));
    let global_5 = read_u32(platform::rel(0x807E_F8F0usize));
    let global_6 = read_u32(platform::rel(0x807E_F8F4usize));
    let global_7 = read_u32(platform::rel(0x807E_F8F8usize));
    let global_8 = read_u32(platform::rel(0x807E_F8FCusize));
    let global_9 = read_u32(platform::rel(0x807E_F900usize));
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
    method_call(platform::rel(0x8082_AEB0u32), platform::rel(0x807E_F928u32), platform::rel(0x807E_F8F8u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_AEB0usize), platform::rel(0x807E_F960u32));
    write_u32(platform::rel(0x8082_AEBCusize), local_44);
    write_u32(platform::rel(0x8082_AEC0usize), local_48);
    write_u32(platform::rel(0x8082_AEC4usize), local_4c);
    write_u32(platform::rel(0x8082_AEC8usize), local_38);
    write_u32(platform::rel(0x8082_AECCusize), local_3c);
    write_u32(platform::rel(0x8082_AED0usize), local_40);
    write_u32(platform::rel(0x8082_AED4usize), local_2c);
    write_u32(platform::rel(0x8082_AED8usize), local_30);
    write_u32(platform::rel(0x8082_AEDCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AEB0u32), platform::rel(0x8069_0030u32), platform::rel(0x8082_AEA0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807E_F904usize));
    let global_11 = read_u32(platform::rel(0x807E_F908usize));
    let global_12 = read_u32(platform::rel(0x807E_F90Cusize));
    let global_13 = read_u32(platform::rel(0x807E_F910usize));
    let global_14 = read_u32(platform::rel(0x807E_F914usize));
    let global_15 = read_u32(platform::rel(0x807E_F918usize));
    let global_16 = read_u32(platform::rel(0x807E_F91Cusize));
    let global_17 = read_u32(platform::rel(0x807E_F920usize));
    let global_18 = read_u32(platform::rel(0x807E_F924usize));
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
    method_call(platform::rel(0x8082_AEF0u32), platform::rel(0x807E_F944u32), platform::rel(0x807E_F91Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_AEF0usize), platform::rel(0x807E_F960u32));
    write_u32(platform::rel(0x8082_AEFCusize), local_20);
    write_u32(platform::rel(0x8082_AF00usize), local_24);
    write_u32(platform::rel(0x8082_AF04usize), local_28);
    write_u32(platform::rel(0x8082_AF08usize), local_14);
    write_u32(platform::rel(0x8082_AF0Cusize), local_18);
    write_u32(platform::rel(0x8082_AF10usize), local_1c);
    write_u32(platform::rel(0x8082_AF14usize), global_10);
    write_u32(platform::rel(0x8082_AF18usize), local_c);
    write_u32(platform::rel(0x8082_AF1Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_AEF0u32), platform::rel(0x8069_0030u32), platform::rel(0x8082_AEE0u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690090` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80690090(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80690120` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80690120(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80690200` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80690200() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80690210` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80690210() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80690220` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80690220() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80690230` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80690230() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80690240` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80690240() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690250` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_80690250(arg3: u32, arg4: u32) {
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
/// - Address: `0x806902B0` (`d_basesNP`), 312 bytes.
pub unsafe fn create_806902b0() -> u32 {
    let result = call1(0x8016_28C0, 0x5D8);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_FB10u32));
        call2(0x8006_9020, result.wrapping_add(0x3EC), platform::rel(0x807E_FB10u32));
        write_u32(result.wrapping_add(0x408) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x40C));
        write_u32(result.wrapping_add(0x44C) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x450) as usize, 0);
        write_u32(result.wrapping_add(0x454) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x458));
        write_u32(result.wrapping_add(0x44C) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x474) as usize, 0);
        write_u32(result.wrapping_add(0x478) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x47C) as usize, 0);
        write_u32(result.wrapping_add(0x480) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x484));
        write_u32(result.wrapping_add(0x478) as usize, 0x8032_9518);
        write_u32(result.wrapping_add(0x4A0) as usize, 0);
        call1(0x8016_A740, result.wrapping_add(0x4A4));
        write_u32(result.wrapping_add(0x4C0) as usize, 0x8031_7860);
        let global = read_f32(platform::rel(0x807C_9D00usize));
        write_f32(result.wrapping_add(0x4D0) as usize, global);
        write_u32(result.wrapping_add(0x4D4) as usize, 0);
        write_u32(result.wrapping_add(0x4D8) as usize, 0);
        call2(0x8016_A740, result.wrapping_add(0x4DC), 0x8031_7860);
        call1(0x800C_CD90, result.wrapping_add(0x4F8));
        call1(0x8016_A740, result.wrapping_add(0x530));
        write_u32(result.wrapping_add(0x54C) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x550));
        write_u32(result.wrapping_add(0x590) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x594) as usize, 0);
        write_u32(result.wrapping_add(0x598) as usize, 0);
        call1(0x8016_A5E0, result.wrapping_add(0x59C));
        write_u32(result.wrapping_add(0x590) as usize, 0x8032_9578);
        write_u32(result.wrapping_add(0x5B8) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, platform::rel(0x807E_FC00u32));
        write_u32(result.wrapping_add(0x5CC) as usize, result);
    }
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806903F0` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806903f0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690A80` (`d_basesNP`), 300 bytes.
pub unsafe fn step_through_80061820_80690a80(this: usize) -> u32 {
    let result = call1(0x8006_1820, this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        let global = read_f32(platform::rel(0x807C_9D00usize));
        let global_2 = read_f32(platform::rel(0x807C_9D38usize));
        write_f32(this + 0x320, global);
        write_f32(this + 0x324, global);
        write_f32(this + 0x318, global_2);
        write_f32(this + 0x31C, global_2);
        let method_call = platform::guest_fn!(platform::rel(0x8069_0850usize), fn(u32, f32) -> u32);
        method_call(this as u32, global);
        call2(0x8016_A000, (this + 0x40C) as u32, (this + 0x5C8) as u32);
        let object_4c0 = read_u32(this + 0x4C0) as usize;
        let method = read_u32(object_4c0 + 8) as usize;
        call3(method, (this + 0x4C0) as u32, (this + 0x4A4) as u32, 2);
        let global_3 = read_f32(platform::rel(0x807C_9D28usize));
        let global_4 = read_f32(platform::rel(0x807C_9D2Cusize));
        write_f32(this + 0x5BC, global_3);
        write_f32(this + 0x5C0, global_4);
        write_u8(this + 0x5C4, 0x28);
        let method_call = platform::guest_fn!(platform::rel(0x8069_0570usize), fn(u32, f32) -> u32);
        method_call((this + 0x4DC) as u32, global_4);
        let field_4 = read_u32(this + 4);
        write_u16(this + 0x5D0, (field_4.rotate_left(28) & 0xF000) as u16);
        if field_4 & 0x0010_0000 != 0 {
            write_u8(this + 0x5D2, 1);
        }
        let result_6 = call1(0x8006_1950, this as u32);
        if result_6 == 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_2 = read_u32(object_394 + 0x18) as usize;
            call2(method_2, (this + 0x394) as u32, 0x8035_5CD0);
        } else {
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_2 + 0x18) as usize;
            call2(method_3, (this + 0x394) as u32, platform::rel(0x8082_AF3Cu32));
        }
        call1(platform::rel(0x8069_09E0usize), this as u32);
        chosen = 1;
    }
    chosen
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690BB0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_800618f0_80690bb0(this: usize) -> u32 {
    let object_44c = read_u32(this + 0x44C) as usize;
    let method = read_u32(object_44c + 0x14) as usize;
    call1(method, (this + 0x44C) as u32);
    let object_478 = read_u32(this + 0x478) as usize;
    let method_2 = read_u32(object_478 + 0x14) as usize;
    call1(method_2, (this + 0x478) as u32);
    let field_3d0 = read_u32(this + 0x3D0);
    if field_3d0 != 0 {
        let result_3 = call1(0x8006_18F0, this as u32);
        if result_3 != 0 {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394 + 0x10) as usize;
            call1(method_3, (this + 0x394) as u32);
            call1(platform::rel(0x8069_09E0usize), this as u32);
            return 1;
        }
        call2(0x8006_4D10, this as u32, 1);
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x10) as usize;
        call1(method_4, (this + 0x394) as u32);
        call1(platform::rel(0x8069_09E0usize), this as u32);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80690CE0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80690ce0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690CF0` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_80690780_80690cf0(this: usize) -> u32 {
    let object_4c0 = read_u32(this + 0x4C0) as usize;
    let method = read_u32(object_4c0 + 0x10) as usize;
    call1(method, (this + 0x4C0) as u32);
    let result_2 = call1(platform::rel(0x8069_0780usize), (this + 0x4DC) as u32);
    result_2
}

/// Calls `0x800B5C50`.
///
/// # Original (untabled)
/// - Address: `0x80690D40` (`d_basesNP`), 156 bytes.
pub unsafe fn call_800b5c50_80690d40(this: usize) -> u32 {
    let field_3e4 = u32::from(read_u8(this + 0x3E4));
    let chosen: u32;
    if field_3e4.wrapping_sub(2) <= 1 {
        let field_5d0 = read_u16(this + 0x5D0) as i16 as u32;
        let field_3e0 = read_u16(this + 0x3E0) as i16 as u32;
        write_u16(this + 0x104, field_5d0.wrapping_sub(field_3e0) as u16);
        chosen = field_5d0.wrapping_sub(field_3e0);
    } else {
        let field_5d0_2 = read_u16(this + 0x5D0) as i16 as u32;
        write_u16(this + 0x104, field_5d0_2 as u16);
        chosen = field_3e4;
    }
    let field_5d2 = u32::from(read_u8(this + 0x5D2));
    let chosen_2: u32;
    if field_5d2 != 0 {
        let field_3e7 = u32::from(read_u8(this + 0x3E7));
        let chosen_3: u32;
        if (field_3e7 as i8 as u32) < 4 {
            let global = read_u32(0x8042_9F50);
            let field_4 = read_u32(((global.wrapping_add((field_3e7 as i8 as u32) << 2)).wrapping_add(4)) as usize);
            let result = call2(0x800B_5C50, field_4, chosen);
            let field_104 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, (field_104.wrapping_add((result >> 16) as i16 as u32)) as u16);
            chosen_3 = field_104;
        } else {
            chosen_3 = this as u32;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = this as u32;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80690DE0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80690de0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80690DF0` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_800619c0_80690df0(this: usize) -> u32 {
    call1(0x8006_19C0, this as u32);
    let field_3e4 = u32::from(read_u8(this + 0x3E4));
    let chosen: u32;
    if field_3e4.wrapping_sub(2) <= 1 {
        let field_5d0 = read_u16(this + 0x5D0) as i16 as u32;
        let field_3e0 = read_u16(this + 0x3E0) as i16 as u32;
        write_u16(this + 0x104, field_5d0.wrapping_sub(field_3e0) as u16);
        chosen = field_5d0.wrapping_sub(field_3e0);
    } else {
        let field_5d0_2 = read_u16(this + 0x5D0) as i16 as u32;
        write_u16(this + 0x104, field_5d0_2 as u16);
        chosen = field_3e4;
    }
    let field_5d2 = u32::from(read_u8(this + 0x5D2));
    let chosen_2: u32;
    if field_5d2 != 0 {
        let field_3e7 = u32::from(read_u8(this + 0x3E7));
        let chosen_3: u32;
        if (field_3e7 as i8 as u32) < 4 {
            let global = read_u32(0x8042_9F50);
            let field_4 = read_u32(((global.wrapping_add((field_3e7 as i8 as u32) << 2)).wrapping_add(4)) as usize);
            let result_2 = call1(0x800B_5C50, field_4);
            let field_104 = read_u16(this + 0x104) as i16 as u32;
            write_u16(this + 0x104, (field_104.wrapping_add((result_2 >> 16) as i16 as u32)) as u16);
            chosen_3 = field_104;
        } else {
            chosen_3 = chosen;
        }
        chosen_2 = chosen_3;
    } else {
        chosen_2 = chosen;
    }
    chosen_2
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806910A0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806910a0(arg3: u32, arg4: u32) {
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
/// - Address: `0x80691170` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80691250_80691170(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8069_1250usize), field_30);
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
/// - Address: `0x806913C0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806913c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691540` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_8006d090_80691540(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_9D70usize));
    let global_2 = read_f32(platform::rel(0x807C_9D6Cusize));
    let global_3 = read_u32(platform::rel(0x807C_9D50usize));
    let global_4 = read_u32(platform::rel(0x807C_9D48usize));
    write_u32(this + 0x4E4, global_4);
    write_u32(this + 0x4EC, global_3);
    write_u32(stack + 4, fctiwz((f64::from(global_2) * f64::from((f64::from(global) * f64::from(value1)) as f32)) as f32));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0x4F0, 0x4000);
    write_u32(stack + 0xC, fctiwz((f64::from(global_2) * f64::from((f64::from(global) * f64::from(value1)) as f32)) as f32));
    write_u32(this + 0x4F8, 0x8000);
    let local_14 = read_u32(stack + 0xC);
    write_u32(this + 0x4E8, local_c);
    write_u32(this + 0x4F4, local_14);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, (this + 0x4E4) as u32, 0, (this + 0x4F0) as u32, local_c, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4FC, value2);
    write_u16(this + 0x500, 0);
    call1(platform::rel(0x8069_14D0usize), this as u32);
    let global_5 = read_f32(platform::rel(0x807C_9D74usize));
    let global_6 = read_f32(platform::rel(0x807C_9D78usize));
    write_u8(this + 0x348, 1);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0x114, global_6);
    let global_7 = read_f32(platform::rel(0x8082_AF70usize));
    write_f32(this + 0xE8, global_7);
    let global_8 = read_f32(platform::rel(0x8082_AF74usize));
    write_f32(this + 0xEC, global_8);
    let global_9 = read_f32(platform::rel(0x8082_AF78usize));
    write_f32(this + 0xF0, global_9);
    platform::rel(0x8082_AF70u32)
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691650` (`d_basesNP`), 148 bytes.
pub unsafe fn step_through_8006cde0_80691650(this: usize) -> u32 {
    call1(0x8006_CDE0, this as u32);
    call1(0x8006_CD40, this as u32);
    let result_3 = call1(0x8006_DB30, (this + 0x1EC) as u32);
    if result_3 != 0 {
        let global = read_f32(platform::rel(0x807C_9D7Cusize));
        write_f32(this + 0xEC, global);
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    call1(platform::rel(0x8069_14D0usize), this as u32);
    let field_b0 = read_f32(this + 0xB0);
    let pointer = read_u32(0x8042_9DD0) as usize;
    let field_4fc = read_f32(this + 0x4FC);
    let field_9003c = read_f32(pointer + 0x0009_003C);
    let chosen: u32;
    if fadds(f64::from(field_b0), f64::from(field_4fc)) <= field_9003c {
        let method_call = platform::guest_fn!(0x8016_2510, fn(u32, f32) -> u32);
        let result_6 = method_call(this as u32, field_9003c);
        chosen = result_6;
    } else {
        chosen = (pointer + 0x0009_0000) as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806916F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806916f0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691700` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8007f810_80691700(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3FC), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
            call2(0x8006_71B0, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80691790` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_0_80691790() -> u32 {
    let global = read_f32(platform::rel(0x807C_9D80usize));
    let global_2 = read_f32(platform::rel(0x807C_9D7Cusize));
    write_f32(platform::rel(0x8082_AF70usize), global);
    write_f32(platform::rel(0x8082_AF74usize), global_2);
    write_f32(platform::rel(0x8082_AF78usize), global_2);
    platform::rel(0x8082_AF70u32)
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x806917C0` (`d_basesNP`), 148 bytes.
pub unsafe fn create_806917c0() -> u32 {
    let result = call1(0x8016_28C0, 0x538);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_6F78);
        call2(0x8006_9020, result.wrapping_add(0x3D0), 0x8030_6F78);
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3F0));
        call1(0x8007_F7A0, result.wrapping_add(0x3FC));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_FDF4u32));
        write_u32(result.wrapping_add(0x4E4) as usize, 0x8031_8D78);
        write_u32(result.wrapping_add(0x4E8) as usize, 0);
        write_u8(result.wrapping_add(0x514) as usize, 0);
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691980` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_800d9130_80691980(this: usize, value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x807C_9DA4usize));
    let global_2 = read_f32(platform::rel(0x807C_9DA0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_4 = read_u32(this + 4);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0xE8, global_2);
    write_f32(this + 0xEC, global_2);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0x10C, global_2);
    write_f32(this + 0x52C, value2);
    write_f32(this + 0x524, (f64::from(global) * f64::from(-value1)) as f32);
    write_f32(this + 0x528, value2);
    write_f32(this + 0x520, field_b4);
    write_f32(this + 0x518, fadds(f64::from(field_ac), f64::from((f64::from(global) * f64::from(-value1)) as f32)));
    write_f32(this + 0x51C, fadds(f64::from(field_b0), f64::from(value2)));
    let method_call = platform::guest_fn!(0x800D_9130, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x4E4) as u32, (field_4 >> 20) & 0xF, (this + 0x518) as u32, (this + 0xE8) as u32, (this + 0x10C) as u32, field_4 >> 24, (field_4 >> 16) & 1, fadds(f64::from(field_ac), f64::from((f64::from(global) * f64::from(-value1)) as f32)), value2, field_b4, (f64::from(global) * f64::from(-value1)) as f32, global_2);
    let field_518 = read_f32(this + 0x518);
    let field_524 = read_f32(this + 0x524);
    let field_51c = read_f32(this + 0x51C);
    let field_528 = read_f32(this + 0x528);
    let field_520 = read_f32(this + 0x520);
    write_f32(this + 0xB4, field_520);
    write_f32(this + 0xAC, fsubs(f64::from(field_518), f64::from(field_524)));
    write_f32(this + 0xB0, fsubs(f64::from(field_51c), f64::from(field_528)));
    write_u8(this + 0x536, ((field_4 >> 4) & 1) as u8);
    write_u16(this + 0x530, 0);
    write_u16(this + 0x532, 0);
    write_u16(this + 0x534, 0);
    let method_call = platform::guest_fn!(platform::rel(0x8069_1860usize), fn(u32, u32, f32, f32, f32) -> u32);
    let result_2 = method_call(this as u32, (field_4 >> 4) & 1, fsubs(f64::from(field_518), f64::from(field_524)), field_520, field_51c);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691A80` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_800d9560_80691a80(this: usize) -> u32 {
    call1(0x800D_9560, (this + 0x4E4) as u32);
    let field_518 = read_f32(this + 0x518);
    let field_524 = read_f32(this + 0x524);
    let field_51c = read_f32(this + 0x51C);
    let field_528 = read_f32(this + 0x528);
    let field_520 = read_f32(this + 0x520);
    write_f32(this + 0xB4, field_520);
    write_f32(this + 0xAC, fsubs(f64::from(field_518), f64::from(field_524)));
    write_f32(this + 0xB0, fsubs(f64::from(field_51c), f64::from(field_528)));
    let method_call = platform::guest_fn!(platform::rel(0x8069_1860usize), fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, fsubs(f64::from(field_518), f64::from(field_524)), field_520, field_51c);
    let field_b0 = read_f32(this + 0xB0);
    let pointer = read_u32(0x8042_9DD0) as usize;
    let field_52c = read_f32(this + 0x52C);
    let field_9003c = read_f32(pointer + 0x0009_003C);
    let chosen: u32;
    if fadds(f64::from(field_b0), f64::from(field_52c)) <= field_9003c {
        let method_call = platform::guest_fn!(0x8016_2510, fn(u32, f32) -> u32);
        let result_3 = method_call(this as u32, field_9003c);
        chosen = result_3;
    } else {
        chosen = (pointer + 0x0009_0000) as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80691B10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80691b10() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691B20` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8007f810_80691b20(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3FC), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x3D0), 0xFFFF_FFFF);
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
/// - Address: `0x80691BB0` (`d_basesNP`), 120 bytes.
pub unsafe fn create_80691bb0() -> u32 {
    let result = call1(0x8016_28C0, 0x508);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_6F78);
        call2(0x8006_9020, result.wrapping_add(0x3D0), 0x8030_6F78);
        write_u32(result.wrapping_add(0x3EC) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x3F0));
        call1(0x8007_F7A0, result.wrapping_add(0x3FC));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807E_FEECu32));
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80691E20` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_8006d090_80691e20(this: usize, value1: f32, value2: f32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_9DE8usize));
    let global_2 = read_f32(platform::rel(0x807C_9DFCusize));
    let global_3 = read_f32(platform::rel(0x807C_9DF8usize));
    let global_4 = read_f32(platform::rel(0x807C_9DF4usize));
    write_u32(this + 0x4E4, 0x8200_0001);
    write_u32(this + 0x4EC, 0x8000);
    write_f32(this + 0x4F8, fadds(f64::from(global_4), f64::from((f64::from(global) * f64::from(value1)) as f32)));
    write_u32(stack + 4, fctiwz((f64::from(global_3) * f64::from((f64::from(global) * f64::from(value1)) as f32)) as f32));
    write_u32(stack + 0xC, fctiwz((f64::from(global_3) * f64::from(fsubs(f64::from(value2), f64::from(global_2)))) as f32));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    write_u32(this + 0x4F0, local_c);
    write_u32(this + 0x4E8, local_14);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, 0, 0, (this + 0x4E4) as u32, local_c, 0.0, fadds(f64::from(global_4), f64::from((f64::from(global) * f64::from(value1)) as f32)), global_3, global_4, (f64::from(global) * f64::from(value1)) as f32);
    let global_5 = read_f32(platform::rel(0x807C_9E00usize));
    write_f32(this + 0x4FC, value2);
    write_u16(this + 0x500, 0);
    write_f32(this + 0x4F4, fadds(f64::from(global_5), f64::from(value2)));
    write_u16(this + 0x502, 0);
    write_u16(this + 0x504, 0);
    call1(platform::rel(0x8069_1D20usize), this as u32);
    write_u8(this + 0x348, 1);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result_3 = call2(method, (this + 0x394) as u32, platform::rel(0x8082_AF90u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80691F80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80691f80() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80692000` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80692000(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_9E04usize));
    let global_2 = read_f32(platform::rel(0x807C_9DE8usize));
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global_2);
    global
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80692020` (`d_basesNP`), 16 bytes.
pub unsafe fn set_e8_80692020(this: usize) {
    let global = read_f32(platform::rel(0x807C_9E08usize));
    write_f32(this + 0xE8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80692090` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80692090() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806920A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806920a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80692150` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80692150() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80692160` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80692160() {
}

/// Stores to `+0xAC`.
///
/// # Original (untabled)
/// - Address: `0x80692210` (`d_basesNP`), 12 bytes.
pub unsafe fn set_ac_80692210(this: usize) {
    let field_4f8 = read_f32(this + 0x4F8);
    write_f32(this + 0xAC, field_4f8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80692220` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80692220() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806922D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806922d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806922E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806922e0() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806922F0` (`d_basesNP`), 20 bytes.
pub unsafe fn call_80162510_806922f0(this: usize) -> u32 {
    let field_506 = u32::from(read_u8(this + 0x506));
    if field_506 != 0 {
        return this as u32;
    }
    let result = call1(0x8016_2510, this as u32);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80692310` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_8007f810_80692310(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8007_F810, arg3.wrapping_add(0x3FC), 0xFFFF_FFFF);
            call2(0x8016_A340, arg3.wrapping_add(0x3F0), 0xFFFF_FFFF);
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
/// - Address: `0x806923A0` (`d_basesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_806923a0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807E_FFD8usize));
    let global_2 = read_u32(platform::rel(0x807E_FFDCusize));
    let global_3 = read_u32(platform::rel(0x807E_FFE0usize));
    let global_4 = read_u32(platform::rel(0x807E_FFE4usize));
    let global_5 = read_u32(platform::rel(0x807E_FFE8usize));
    let global_6 = read_u32(platform::rel(0x807E_FFECusize));
    let global_7 = read_u32(platform::rel(0x807E_FFF0usize));
    let global_8 = read_u32(platform::rel(0x807E_FFF4usize));
    let global_9 = read_u32(platform::rel(0x807E_FFF8usize));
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
    method_call(platform::rel(0x8082_AF90u32), platform::rel(0x807F_008Cu32), platform::rel(0x807E_FFF0u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_AF90usize), platform::rel(0x807F_0170u32));
    write_u32(platform::rel(0x8082_AF9Cusize), local_b0);
    write_u32(platform::rel(0x8082_AFA0usize), local_b4);
    write_u32(platform::rel(0x8082_AFA4usize), local_b8);
    write_u32(platform::rel(0x8082_AFA8usize), local_a4);
    write_u32(platform::rel(0x8082_AFACusize), local_a8);
    write_u32(platform::rel(0x8082_AFB0usize), local_ac);
    write_u32(platform::rel(0x8082_AFB4usize), local_98);
    write_u32(platform::rel(0x8082_AFB8usize), local_9c);
    write_u32(platform::rel(0x8082_AFBCusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AF90u32), platform::rel(0x8069_27A0u32), platform::rel(0x8082_AF80u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x807E_FFFCusize));
    let global_11 = read_u32(platform::rel(0x807F_0000usize));
    let global_12 = read_u32(platform::rel(0x807F_0004usize));
    let global_13 = read_u32(platform::rel(0x807F_0008usize));
    let global_14 = read_u32(platform::rel(0x807F_000Cusize));
    let global_15 = read_u32(platform::rel(0x807F_0010usize));
    let global_16 = read_u32(platform::rel(0x807F_0014usize));
    let global_17 = read_u32(platform::rel(0x807F_0018usize));
    let global_18 = read_u32(platform::rel(0x807F_001Cusize));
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
    method_call(platform::rel(0x8082_AFD0u32), platform::rel(0x807F_00C0u32), platform::rel(0x807F_0014u32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_AFD0usize), platform::rel(0x807F_0170u32));
    write_u32(platform::rel(0x8082_AFDCusize), local_8c);
    write_u32(platform::rel(0x8082_AFE0usize), local_90);
    write_u32(platform::rel(0x8082_AFE4usize), local_94);
    write_u32(platform::rel(0x8082_AFE8usize), local_80);
    write_u32(platform::rel(0x8082_AFECusize), local_84);
    write_u32(platform::rel(0x8082_AFF0usize), local_88);
    write_u32(platform::rel(0x8082_AFF4usize), local_74);
    write_u32(platform::rel(0x8082_AFF8usize), local_78);
    write_u32(platform::rel(0x8082_AFFCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_AFD0u32), platform::rel(0x8069_27A0u32), platform::rel(0x8082_AFC0u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x807F_0020usize));
    let global_20 = read_u32(platform::rel(0x807F_0024usize));
    let global_21 = read_u32(platform::rel(0x807F_0028usize));
    let global_22 = read_u32(platform::rel(0x807F_002Cusize));
    let global_23 = read_u32(platform::rel(0x807F_0030usize));
    let global_24 = read_u32(platform::rel(0x807F_0034usize));
    let global_25 = read_u32(platform::rel(0x807F_0038usize));
    let global_26 = read_u32(platform::rel(0x807F_003Cusize));
    let global_27 = read_u32(platform::rel(0x807F_0040usize));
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
    method_call(platform::rel(0x8082_B010u32), platform::rel(0x807F_00ECu32), platform::rel(0x807F_0038u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_B010usize), platform::rel(0x807F_0170u32));
    write_u32(platform::rel(0x8082_B01Cusize), local_68);
    write_u32(platform::rel(0x8082_B020usize), local_6c);
    write_u32(platform::rel(0x8082_B024usize), local_70);
    write_u32(platform::rel(0x8082_B028usize), local_5c);
    write_u32(platform::rel(0x8082_B02Cusize), local_60);
    write_u32(platform::rel(0x8082_B030usize), local_64);
    write_u32(platform::rel(0x8082_B034usize), local_50);
    write_u32(platform::rel(0x8082_B038usize), local_54);
    write_u32(platform::rel(0x8082_B03Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B010u32), platform::rel(0x8069_27A0u32), platform::rel(0x8082_B000u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x807F_0044usize));
    let global_29 = read_u32(platform::rel(0x807F_0048usize));
    let global_30 = read_u32(platform::rel(0x807F_004Cusize));
    let global_31 = read_u32(platform::rel(0x807F_0050usize));
    let global_32 = read_u32(platform::rel(0x807F_0054usize));
    let global_33 = read_u32(platform::rel(0x807F_0058usize));
    let global_34 = read_u32(platform::rel(0x807F_005Cusize));
    let global_35 = read_u32(platform::rel(0x807F_0060usize));
    let global_36 = read_u32(platform::rel(0x807F_0064usize));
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
    method_call(platform::rel(0x8082_B050u32), platform::rel(0x807F_0118u32), platform::rel(0x807F_005Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B050usize), platform::rel(0x807F_0170u32));
    write_u32(platform::rel(0x8082_B05Cusize), local_44);
    write_u32(platform::rel(0x8082_B060usize), local_48);
    write_u32(platform::rel(0x8082_B064usize), local_4c);
    write_u32(platform::rel(0x8082_B068usize), local_38);
    write_u32(platform::rel(0x8082_B06Cusize), local_3c);
    write_u32(platform::rel(0x8082_B070usize), local_40);
    write_u32(platform::rel(0x8082_B074usize), local_2c);
    write_u32(platform::rel(0x8082_B078usize), local_30);
    write_u32(platform::rel(0x8082_B07Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B050u32), platform::rel(0x8069_27A0u32), platform::rel(0x8082_B040u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x807F_0068usize));
    let global_38 = read_u32(platform::rel(0x807F_006Cusize));
    let global_39 = read_u32(platform::rel(0x807F_0070usize));
    let global_40 = read_u32(platform::rel(0x807F_0074usize));
    let global_41 = read_u32(platform::rel(0x807F_0078usize));
    let global_42 = read_u32(platform::rel(0x807F_007Cusize));
    let global_43 = read_u32(platform::rel(0x807F_0080usize));
    let global_44 = read_u32(platform::rel(0x807F_0084usize));
    let global_45 = read_u32(platform::rel(0x807F_0088usize));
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
    method_call(platform::rel(0x8082_B090u32), platform::rel(0x807F_014Cu32), platform::rel(0x807F_0080u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B090usize), platform::rel(0x807F_0170u32));
    write_u32(platform::rel(0x8082_B09Cusize), local_20);
    write_u32(platform::rel(0x8082_B0A0usize), local_24);
    write_u32(platform::rel(0x8082_B0A4usize), local_28);
    write_u32(platform::rel(0x8082_B0A8usize), local_14);
    write_u32(platform::rel(0x8082_B0ACusize), local_18);
    write_u32(platform::rel(0x8082_B0B0usize), local_1c);
    write_u32(platform::rel(0x8082_B0B4usize), global_37);
    write_u32(platform::rel(0x8082_B0B8usize), local_c);
    write_u32(platform::rel(0x8082_B0BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8082_B090u32), platform::rel(0x8069_27A0u32), platform::rel(0x8082_B080u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80692800` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80692800(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80692890` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80692890(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80692BA0` (`d_basesNP`), 240 bytes.
pub unsafe fn step_through_80692c90_80692ba0(this: usize) -> u32 {
    call1(platform::rel(0x8069_2C90usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9E1Cusize));
    let global_2 = read_f32(platform::rel(0x807C_9E20usize));
    let global_3 = read_f32(platform::rel(0x807C_9E24usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    let method_call = platform::guest_fn!(0x800B_80E0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x554) as u32, 0, 0, global_2, global);
    call2(0x800B_8250, (this + 0x554) as u32, 1);
    let global_4 = read_f32(platform::rel(0x807C_9E28usize));
    let global_5 = read_f32(platform::rel(0x807C_9E2Cusize));
    let global_6 = read_f32(platform::rel(0x807C_9E24usize));
    let global_7 = read_f32(platform::rel(0x807C_9E20usize));
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x460) as u32, this as u32, platform::rel(0x8069_2F60u32), platform::rel(0x8069_2FA0u32), platform::rel(0x8069_2FE0u32), 1, 0, 0, global_4, global_5, global_6, global_7);
    let field_530 = read_u32(this + 0x530);
    write_u32(this + 0x530, field_530 | 0x24);
    call1(0x8007_F900, (this + 0x460) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_B0D0u32));
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80692DA0` (`d_basesNP`), 100 bytes.
pub unsafe fn step_through_8007fda0_80692da0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x460) as u32);
    call1(0x800B_8110, (this + 0x554) as u32);
    call1(platform::rel(0x8069_2E80usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80692E10` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80692e10(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Calls `0x800B81B0`.
///
/// # Original (untabled)
/// - Address: `0x80692E40` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_800b81b0_80692e40(arg3: u32) -> u32 {
    let result = call1(0x800B_81B0, arg3.wrapping_add(0x554));
    result
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x80692E50` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_80692e50(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x460));
    1
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80692F60` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80692f60(this: usize, arg4: usize) -> u32 {
    let field_8 = u32::from(read_u16(arg4 + 8));
    if field_8 != 0x69 {
        if field_8 != 0x6B {
            if field_8 != 0x13 {
                return this as u32;
            }
        }
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_B110u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80692FA0` (`d_basesNP`), 56 bytes.
pub unsafe fn call_slot_18_80692fa0(this: usize, arg4: usize) -> u32 {
    let field_8 = u32::from(read_u16(arg4 + 8));
    if field_8 != 0x69 {
        if field_8 != 0x6B {
            if field_8 != 0x13 {
                return this as u32;
            }
        }
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_B110u32));
    result
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80692FE0` (`d_basesNP`), 124 bytes.
pub unsafe fn call_slot_18_80692fe0(this: usize, arg4: usize) -> u32 {
    let field_8 = u32::from(read_u16(arg4 + 8));
    if field_8 != 0x69 {
        if field_8 != 0x6B {
            if field_8 != 0x13 {
                return this as u32;
            }
        }
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_B110u32));
    result
}

/// Calls `0x8007FBF0`.
///
/// # Original (untabled)
/// - Address: `0x80693020` (`d_basesNP`), 60 bytes.
pub unsafe fn call_8007fbf0_80693020(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_9E30usize));
    let field_dc = read_f32(this + 0xDC);
    let global_2 = read_f32(platform::rel(0x807C_9E34usize));
    let field_e0 = read_f32(this + 0xE0);
    let field_d4 = read_f32(this + 0xD4);
    let method_call = platform::guest_fn!(0x8007_FBF0, fn(u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x460) as u32, 0, -((f64::from(global) * f64::from(field_dc)) as f32), fadds(f64::from(field_d4), f64::from((f64::from(global_2) * f64::from(field_e0)) as f32)), (f64::from(global) * f64::from(field_dc)) as f32, fsubs(f64::from(field_d4), f64::from((f64::from(global_2) * f64::from(field_e0)) as f32)));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806930D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806930d0() {
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x806930E0` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_14_806930e0(this: usize) -> u32 {
    let object_434 = read_u32(this + 0x434) as usize;
    let method = read_u32(object_434 + 0x14) as usize;
    let result = call1(method, (this + 0x434) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80693180` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80693180() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80693190` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80693020_80693190(this: usize) -> u32 {
    let field_550 = read_u32(this + 0x550);
    write_u32(this + 0x550, field_550.wrapping_sub(1));
    if (field_550.wrapping_sub(1) as i32) > 0 {
        let field_dc = read_f32(this + 0xDC);
        let field_544 = read_f32(this + 0x544);
        let field_e0 = read_f32(this + 0xE0);
        let field_548 = read_f32(this + 0x548);
        let field_e4 = read_f32(this + 0xE4);
        let field_54c = read_f32(this + 0x54C);
        write_f32(this + 0xDC, fsubs(f64::from(field_dc), f64::from(field_544)));
        write_f32(this + 0xE0, fsubs(f64::from(field_e0), f64::from(field_548)));
        write_f32(this + 0xE4, fsubs(f64::from(field_e4), f64::from(field_54c)));
        let method_call = platform::guest_fn!(platform::rel(0x8069_3020usize), fn(u32, u32, f32, f32, f32, f32) -> u32);
        let result = method_call(this as u32, field_550, field_e4, fsubs(f64::from(field_e0), f64::from(field_548)), field_e0, fsubs(f64::from(field_dc), f64::from(field_544)));
        return result;
    }
    let result_2 = call2(0x8006_4D10, this as u32, 1);
    result_2
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806931E0` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_802d7b20_806931e0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x554) as u32) != 0 {
            if ((this + 0xC48) as u32) != 0 {
                if ((this + 0xC58) as u32) != 0 {
                    if ((this + 0xC58) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xC58) as u32, 0);
                    }
                }
            }
            if ((this + 0xB24) as u32) != 0 {
                if ((this + 0xB34) as u32) != 0 {
                    if ((this + 0xB34) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xB34) as u32, 0);
                    }
                }
            }
            if ((this + 0xA00) as u32) != 0 {
                if ((this + 0xA10) as u32) != 0 {
                    if ((this + 0xA10) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0xA10) as u32, 0);
                    }
                }
            }
            if ((this + 0x8DC) as u32) != 0 {
                if ((this + 0x8EC) as u32) != 0 {
                    if ((this + 0x8EC) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x8EC) as u32, 0);
                    }
                }
            }
            if ((this + 0x7B8) as u32) != 0 {
                if ((this + 0x7C8) as u32) != 0 {
                    if ((this + 0x7C8) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x7C8) as u32, 0);
                    }
                }
            }
            if ((this + 0x680) as u32) != 0 {
                if ((this + 0x690) as u32) != 0 {
                    write_u32(this + 0x690, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x690) as u32, 0x8032_9958);
                    if ((this + 0x690) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x690) as u32, 0);
                    }
                }
            }
            if ((this + 0x55C) as u32) != 0 {
                if ((this + 0x56C) as u32) != 0 {
                    if ((this + 0x56C) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x56C) as u32, 0);
                    }
                }
            }
        }
        call2(0x8007_F810, (this + 0x460) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80693370` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80693370() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_0400usize));
    let global_2 = read_u32(platform::rel(0x807F_0404usize));
    let global_3 = read_u32(platform::rel(0x807F_0408usize));
    let global_4 = read_u32(platform::rel(0x807F_040Cusize));
    let global_5 = read_u32(platform::rel(0x807F_0410usize));
    let global_6 = read_u32(platform::rel(0x807F_0414usize));
    let global_7 = read_u32(platform::rel(0x807F_0418usize));
    let global_8 = read_u32(platform::rel(0x807F_041Cusize));
    let global_9 = read_u32(platform::rel(0x807F_0420usize));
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
    method_call(platform::rel(0x8082_B0D0u32), platform::rel(0x807F_0448u32), platform::rel(0x807F_0418u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B0D0usize), platform::rel(0x807F_0480u32));
    write_u32(platform::rel(0x8082_B0DCusize), local_44);
    write_u32(platform::rel(0x8082_B0E0usize), local_48);
    write_u32(platform::rel(0x8082_B0E4usize), local_4c);
    write_u32(platform::rel(0x8082_B0E8usize), local_38);
    write_u32(platform::rel(0x8082_B0ECusize), local_3c);
    write_u32(platform::rel(0x8082_B0F0usize), local_40);
    write_u32(platform::rel(0x8082_B0F4usize), local_2c);
    write_u32(platform::rel(0x8082_B0F8usize), local_30);
    write_u32(platform::rel(0x8082_B0FCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B0D0u32), platform::rel(0x8069_3530u32), platform::rel(0x8082_B0C0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_0424usize));
    let global_11 = read_u32(platform::rel(0x807F_0428usize));
    let global_12 = read_u32(platform::rel(0x807F_042Cusize));
    let global_13 = read_u32(platform::rel(0x807F_0430usize));
    let global_14 = read_u32(platform::rel(0x807F_0434usize));
    let global_15 = read_u32(platform::rel(0x807F_0438usize));
    let global_16 = read_u32(platform::rel(0x807F_043Cusize));
    let global_17 = read_u32(platform::rel(0x807F_0440usize));
    let global_18 = read_u32(platform::rel(0x807F_0444usize));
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
    method_call(platform::rel(0x8082_B110u32), platform::rel(0x807F_0464u32), platform::rel(0x807F_043Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B110usize), platform::rel(0x807F_0480u32));
    write_u32(platform::rel(0x8082_B11Cusize), local_20);
    write_u32(platform::rel(0x8082_B120usize), local_24);
    write_u32(platform::rel(0x8082_B124usize), local_28);
    write_u32(platform::rel(0x8082_B128usize), local_14);
    write_u32(platform::rel(0x8082_B12Cusize), local_18);
    write_u32(platform::rel(0x8082_B130usize), local_1c);
    write_u32(platform::rel(0x8082_B134usize), global_10);
    write_u32(platform::rel(0x8082_B138usize), local_c);
    write_u32(platform::rel(0x8082_B13Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_B110u32), platform::rel(0x8069_3530u32), platform::rel(0x8082_B100u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80693590` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80693590(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80693620` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80693620(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80693780` (`d_basesNP`), 292 bytes.
pub unsafe fn step_through_806938b0_80693780(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8069_38B0usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9E4Cusize));
    let global_2 = read_f32(platform::rel(0x807C_9E64usize));
    let global_3 = read_f32(platform::rel(0x807C_9E50usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(platform::rel(0x807C_9E68usize));
    let global_6 = read_f32(0x8042_BB0C);
    let global_7 = read_f32(platform::rel(0x807C_9E5Cusize));
    let global_8 = read_f32(platform::rel(0x807C_9E60usize));
    let global_9 = read_f32(platform::rel(0x807C_9E58usize));
    let global_10 = read_f32(platform::rel(0x807C_9E54usize));
    write_f32(this + 0x4A4, global);
    write_f32(this + 0x4A8, global);
    write_f32(this + 0xDC, (f64::from(global) * f64::from(global_3)) as f32);
    write_f32(this + 0xE0, (f64::from(global) * f64::from(global_3)) as f32);
    write_f32(this + 0xE4, global_10);
    write_f32(stack, global_6);
    write_f32(stack + 4, global_6);
    write_f32(stack + 8, fadds(f64::from(global_9), f64::from(global_4)));
    write_f32(stack + 0xC, fadds(f64::from(global_9), f64::from(global_4)));
    write_f32(this + 0x320, global_7);
    write_f32(this + 0x324, global_7);
    write_f32(this + 0x318, global_8);
    write_f32(this + 0x31C, global_8);
    write_f32(this + 0x338, global_6);
    write_f32(this + 0x33C, global_6);
    write_f32(this + 0x340, fadds(f64::from(global_9), f64::from(global_4)));
    write_f32(this + 0x344, fadds(f64::from(global_9), f64::from(global_4)));
    write_f32(this + 0xD0, global_7);
    write_f32(this + 0xD4, (f64::from(global_2) * f64::from(global)) as f32);
    write_f32(this + 0xD8, global_7);
    let method_call = platform::guest_fn!(0x8007_FA40, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x4AC) as u32, this as u32, 0, 0, 0, 1, 0, 0, (f64::from(global_5) * f64::from(global)) as f32, global, (f64::from(global_2) * f64::from(global)) as f32, global_7, global_8, global_4, global_9, global_6);
    let field_57c = read_u32(this + 0x57C);
    write_u32(this + 0x57C, field_57c | 0x24);
    call1(0x8007_F900, (this + 0x4AC) as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_B150u32));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80693B90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80693b90() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80693BA0` (`d_basesNP`), 60 bytes.
pub unsafe fn step_through_8007f950_80693ba0(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x4AC));
    call1(platform::rel(0x8069_40A0usize), arg3);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80694190` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80694190() {
}

/// Writes fixed values, starting at `+0x4A0`.
///
/// # Original (untabled)
/// - Address: `0x806941F0` (`d_basesNP`), 20 bytes.
pub unsafe fn reset_4a0_806941f0(this: usize) {
    write_u32(this + 0x4A0, 1);
    write_u32(this + 0x590, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80694210` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80694210() {
}

/// Calls `0x80693BE0`.
///
/// # Original (untabled)
/// - Address: `0x80694220` (`d_basesNP`), 36 bytes.
pub unsafe fn call_80693be0_80694220(this: usize) -> u32 {
    let field_590 = read_u32(this + 0x590);
    write_u32(this + 0x590, field_590.wrapping_sub(1));
    if (field_590.wrapping_sub(1) as i32) > 0 {
        return this as u32;
    }
    let result = call2(platform::rel(0x8069_3BE0usize), this as u32, field_590);
    result
}

/// Calls `0x80693A50`.
///
/// # Original (untabled)
/// - Address: `0x80694240` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80693a50_80694240(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8069_3A50usize), arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80694250` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80694250() -> u32 {
    0
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694260` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_8007f810_80694260(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x4AC), 0xFFFF_FFFF);
        call2(0x8016_76A0, arg3.wrapping_add(0x474), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x3F0), 0x8016_9D20, 0x40, 2);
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
/// - Address: `0x80694300` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_80694300() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_0668usize));
    let global_2 = read_u32(platform::rel(0x807F_066Cusize));
    let global_3 = read_u32(platform::rel(0x807F_0670usize));
    let global_4 = read_u32(platform::rel(0x807F_0674usize));
    let global_5 = read_u32(platform::rel(0x807F_0678usize));
    let global_6 = read_u32(platform::rel(0x807F_067Cusize));
    let global_7 = read_u32(platform::rel(0x807F_0680usize));
    let global_8 = read_u32(platform::rel(0x807F_0684usize));
    let global_9 = read_u32(platform::rel(0x807F_0688usize));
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
    method_call(platform::rel(0x8082_B150u32), platform::rel(0x807F_06B0u32), platform::rel(0x807F_0680u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B150usize), platform::rel(0x807F_06E8u32));
    write_u32(platform::rel(0x8082_B15Cusize), local_44);
    write_u32(platform::rel(0x8082_B160usize), local_48);
    write_u32(platform::rel(0x8082_B164usize), local_4c);
    write_u32(platform::rel(0x8082_B168usize), local_38);
    write_u32(platform::rel(0x8082_B16Cusize), local_3c);
    write_u32(platform::rel(0x8082_B170usize), local_40);
    write_u32(platform::rel(0x8082_B174usize), local_2c);
    write_u32(platform::rel(0x8082_B178usize), local_30);
    write_u32(platform::rel(0x8082_B17Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B150u32), platform::rel(0x8069_44C0u32), platform::rel(0x8082_B140u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_068Cusize));
    let global_11 = read_u32(platform::rel(0x807F_0690usize));
    let global_12 = read_u32(platform::rel(0x807F_0694usize));
    let global_13 = read_u32(platform::rel(0x807F_0698usize));
    let global_14 = read_u32(platform::rel(0x807F_069Cusize));
    let global_15 = read_u32(platform::rel(0x807F_06A0usize));
    let global_16 = read_u32(platform::rel(0x807F_06A4usize));
    let global_17 = read_u32(platform::rel(0x807F_06A8usize));
    let global_18 = read_u32(platform::rel(0x807F_06ACusize));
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
    method_call(platform::rel(0x8082_B190u32), platform::rel(0x807F_06CCu32), platform::rel(0x807F_06A4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B190usize), platform::rel(0x807F_06E8u32));
    write_u32(platform::rel(0x8082_B19Cusize), local_20);
    write_u32(platform::rel(0x8082_B1A0usize), local_24);
    write_u32(platform::rel(0x8082_B1A4usize), local_28);
    write_u32(platform::rel(0x8082_B1A8usize), local_14);
    write_u32(platform::rel(0x8082_B1ACusize), local_18);
    write_u32(platform::rel(0x8082_B1B0usize), local_1c);
    write_u32(platform::rel(0x8082_B1B4usize), global_10);
    write_u32(platform::rel(0x8082_B1B8usize), local_c);
    write_u32(platform::rel(0x8082_B1BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_B190u32), platform::rel(0x8069_44C0u32), platform::rel(0x8082_B180u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694520` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80694520(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806945B0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806945b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694950` (`d_basesNP`), 276 bytes.
pub unsafe fn step_through_80694a70_80694950(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x8069_4A70usize), this as u32);
    let global = read_f32(platform::rel(0x807C_9F00usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_9EB8u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    call3(0x8008_C3E0, (this + 0x48C) as u32, this as u32, platform::rel(0x807C_9EDCu32));
    call1(0x8008_C330, (this + 0x48C) as u32);
    let field_530 = read_f32(this + 0x530);
    let global_2 = read_f32(platform::rel(0x807C_9F04usize));
    let global_3 = read_f32(platform::rel(0x807C_9F08usize));
    write_f32(stack + 8, global_2);
    write_f32(stack + 0xC, field_530);
    write_f32(stack, global_3);
    write_f32(stack + 4, field_530);
    let method_call = platform::guest_fn!(0x800D_B4A0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((this + 0x129C) as u32, this as u32, (stack + 8) as u32, stack as u32, global_2, field_530);
    write_u8(this + 0x12E1, 1);
    write_u8(this + 0x12E3, 0xC);
    call1(0x800D_AE80, (this + 0x129C) as u32);
    let global_4 = read_f32(platform::rel(0x807C_9E90usize));
    let global_5 = read_f32(platform::rel(0x807C_9F0Cusize));
    let global_6 = read_f32(0x8042_BB08);
    let global_7 = read_f32(0x8042_BB0C);
    write_f32(this + 0x320, global_4);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    write_f32(this + 0x328, global_6);
    write_f32(this + 0x32C, global_7);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x394) as u32, platform::rel(0x8082_B220u32), global_6, global_5, global_4);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694BC0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_806950f0_80694bc0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let field_12e0 = u32::from(read_u8(this + 0x12E0));
    if field_12e0 != 0 {
        call1(platform::rel(0x8069_50F0usize), this as u32);
    }
    call1(platform::rel(0x8069_4DC0usize), this as u32);
    call1(platform::rel(0x8069_5700usize), this as u32);
    let field_12e0_2 = u32::from(read_u8(this + 0x12E0));
    if field_12e0_2 != 0 {
        call1(platform::rel(0x8069_57B0usize), this as u32);
    }
    let field_544 = read_u32(this + 0x544);
    if (field_544 as i32) > 0 {
        call1(platform::rel(0x8069_52D0usize), this as u32);
    }
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80694C60` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_14_80694c60(this: usize) -> u32 {
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80694C90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80694c90() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694CA0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806954c0_80694ca0(this: usize) -> u32 {
    call1(platform::rel(0x8069_54C0usize), this as u32);
    write_u32(this + 0x544, 0);
    write_u32(this + 0x548, 0);
    let global = read_f32(platform::rel(0x807C_9E90usize));
    write_f32(this + 0x554, global);
    let global_2 = read_f32(platform::rel(0x807C_9E94usize));
    write_f32(this + 0x558, global_2);
    write_u32(this + 0x69C, 0);
    write_f32(this + 0x6A8, global);
    write_f32(this + 0x6AC, global_2);
    write_u32(this + 0x7F0, 0);
    write_f32(this + 0x7FC, global);
    write_f32(this + 0x800, global_2);
    write_u32(this + 0x944, 0);
    write_f32(this + 0x950, global);
    write_f32(this + 0x954, global_2);
    write_u32(this + 0xA98, 0);
    write_f32(this + 0xAA4, global);
    write_f32(this + 0xAA8, global_2);
    write_u32(this + 0xBEC, 0);
    write_f32(this + 0xBF8, global);
    write_f32(this + 0xBFC, global_2);
    write_u32(this + 0xD40, 0);
    write_f32(this + 0xD4C, global);
    write_f32(this + 0xD50, global_2);
    write_u32(this + 0xE94, 0);
    write_f32(this + 0xEA0, global);
    write_f32(this + 0xEA4, global_2);
    write_u32(this + 0xFE8, 0);
    write_f32(this + 0xFF4, global);
    write_f32(this + 0xFF8, global_2);
    write_u32(this + 0x113C, 0);
    write_f32(this + 0x1148, global);
    write_f32(this + 0x114C, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x98) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    method_call(this as u32, global);
    call1(0x800D_AED0, (this + 0x129C) as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80694D80` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_8008c380_80694d80(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x48C));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806950E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806950e0() {
}

/// Stores 3 fields, starting at `+0xE0`.
///
/// # Original (untabled)
/// - Address: `0x80695970` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_e0_80695970(this: usize) {
    let global = read_f32(platform::rel(0x807C_9E90usize));
    write_f32(this + 0xE0, global);
    write_f32(this + 0x530, global);
    write_u32(this + 0x534, 0x96);
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806959E0` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_8008c330_806959e0(arg3: u32) -> u32 {
    call1(0x8008_C330, arg3.wrapping_add(0x148));
    let result_2 = call1(0x8008_C330, arg3.wrapping_add(0x48C));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80695C10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80695c10() {
}

/// Stores 4 fields, starting at `+0x540`.
///
/// # Original (untabled)
/// - Address: `0x80695DC0` (`d_basesNP`), 48 bytes.
pub unsafe fn copy_into_540_80695dc0(this: usize) -> f32 {
    let global = read_f32(platform::rel(0x807C_9E90usize));
    let global_2 = read_f32(platform::rel(0x807C_9EA4usize));
    write_f32(this + 0x540, global);
    write_f32(this + 0x53C, global_2);
    write_u32(this + 0x534, 0x78);
    write_u32(this + 0x360, 1);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80695DF0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80695df0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806960E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806960e0() {
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806962D0` (`d_basesNP`), 344 bytes.
pub unsafe fn step_through_8016d4b0_806962d0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x1548) as u32) != 0 {
            write_u32(this + 0x1548, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x1548) as u32, 0x8032_9958);
            if ((this + 0x1548) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x1548) as u32, 0);
            }
        }
        if ((this + 0x1420) as u32) != 0 {
            write_u32(this + 0x1420, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x1420) as u32, 0x8032_9958);
            if ((this + 0x1420) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x1420) as u32, 0);
            }
        }
        if ((this + 0x12F8) as u32) != 0 {
            write_u32(this + 0x12F8, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x12F8) as u32, 0x8032_9958);
            if ((this + 0x12F8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x12F8) as u32, 0);
            }
        }
        if ((this + 0x129C) as u32) != 0 {
            call2(0x800D_AE00, (this + 0x129C) as u32, 0);
        }
        call4(0x802D_CA98, (this + 0x548) as u32, platform::rel(0x8069_4860u32), 0x154, 0xA);
        call2(0x8008_C260, (this + 0x48C) as u32, 0xFFFF_FFFF);
        call2(0x8016_5E70, (this + 0x460) as u32, 0xFFFF_FFFF);
        call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
        call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
        call2(0x8006_71B0, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80696430` (`d_basesNP`), 1012 bytes.
pub unsafe fn step_through_8015f7c0_80696430() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_08C0usize));
    let global_2 = read_u32(platform::rel(0x807F_08C4usize));
    let global_3 = read_u32(platform::rel(0x807F_08C8usize));
    let global_4 = read_u32(platform::rel(0x807F_08CCusize));
    let global_5 = read_u32(platform::rel(0x807F_08D0usize));
    let global_6 = read_u32(platform::rel(0x807F_08D4usize));
    let global_7 = read_u32(platform::rel(0x807F_08D8usize));
    let global_8 = read_u32(platform::rel(0x807F_08DCusize));
    let global_9 = read_u32(platform::rel(0x807F_08E0usize));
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
    method_call(platform::rel(0x8082_B220u32), platform::rel(0x807F_0974u32), platform::rel(0x807F_08D8u32), global_8, global_7, global_6, global_5, global_4);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_B220usize), platform::rel(0x807F_0A28u32));
    write_u32(platform::rel(0x8082_B22Cusize), local_b0);
    write_u32(platform::rel(0x8082_B230usize), local_b4);
    write_u32(platform::rel(0x8082_B234usize), local_b8);
    write_u32(platform::rel(0x8082_B238usize), local_a4);
    write_u32(platform::rel(0x8082_B23Cusize), local_a8);
    write_u32(platform::rel(0x8082_B240usize), local_ac);
    write_u32(platform::rel(0x8082_B244usize), local_98);
    write_u32(platform::rel(0x8082_B248usize), local_9c);
    write_u32(platform::rel(0x8082_B24Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B220u32), platform::rel(0x8069_6830u32), platform::rel(0x8082_B210u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_10 = read_u32(platform::rel(0x807F_08E4usize));
    let global_11 = read_u32(platform::rel(0x807F_08E8usize));
    let global_12 = read_u32(platform::rel(0x807F_08ECusize));
    let global_13 = read_u32(platform::rel(0x807F_08F0usize));
    let global_14 = read_u32(platform::rel(0x807F_08F4usize));
    let global_15 = read_u32(platform::rel(0x807F_08F8usize));
    let global_16 = read_u32(platform::rel(0x807F_08FCusize));
    let global_17 = read_u32(platform::rel(0x807F_0900usize));
    let global_18 = read_u32(platform::rel(0x807F_0904usize));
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
    method_call(platform::rel(0x8082_B260u32), platform::rel(0x807F_0998u32), platform::rel(0x807F_08FCu32), global_17, global_16, global_15, global_14, global_13);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_B260usize), platform::rel(0x807F_0A28u32));
    write_u32(platform::rel(0x8082_B26Cusize), local_8c);
    write_u32(platform::rel(0x8082_B270usize), local_90);
    write_u32(platform::rel(0x8082_B274usize), local_94);
    write_u32(platform::rel(0x8082_B278usize), local_80);
    write_u32(platform::rel(0x8082_B27Cusize), local_84);
    write_u32(platform::rel(0x8082_B280usize), local_88);
    write_u32(platform::rel(0x8082_B284usize), local_74);
    write_u32(platform::rel(0x8082_B288usize), local_78);
    write_u32(platform::rel(0x8082_B28Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B260u32), platform::rel(0x8069_6830u32), platform::rel(0x8082_B250u32), local_78, local_74, local_88, local_84, local_80);
    let global_19 = read_u32(platform::rel(0x807F_0908usize));
    let global_20 = read_u32(platform::rel(0x807F_090Cusize));
    let global_21 = read_u32(platform::rel(0x807F_0910usize));
    let global_22 = read_u32(platform::rel(0x807F_0914usize));
    let global_23 = read_u32(platform::rel(0x807F_0918usize));
    let global_24 = read_u32(platform::rel(0x807F_091Cusize));
    let global_25 = read_u32(platform::rel(0x807F_0920usize));
    let global_26 = read_u32(platform::rel(0x807F_0924usize));
    let global_27 = read_u32(platform::rel(0x807F_0928usize));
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
    method_call(platform::rel(0x8082_B2A0u32), platform::rel(0x807F_09B8u32), platform::rel(0x807F_0920u32), global_26, global_25, global_24, global_23, global_22);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_B2A0usize), platform::rel(0x807F_0A28u32));
    write_u32(platform::rel(0x8082_B2ACusize), local_68);
    write_u32(platform::rel(0x8082_B2B0usize), local_6c);
    write_u32(platform::rel(0x8082_B2B4usize), local_70);
    write_u32(platform::rel(0x8082_B2B8usize), local_5c);
    write_u32(platform::rel(0x8082_B2BCusize), local_60);
    write_u32(platform::rel(0x8082_B2C0usize), local_64);
    write_u32(platform::rel(0x8082_B2C4usize), local_50);
    write_u32(platform::rel(0x8082_B2C8usize), local_54);
    write_u32(platform::rel(0x8082_B2CCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B2A0u32), platform::rel(0x8069_6830u32), platform::rel(0x8082_B290u32), local_54, local_50, local_64, local_60, local_5c);
    let global_28 = read_u32(platform::rel(0x807F_092Cusize));
    let global_29 = read_u32(platform::rel(0x807F_0930usize));
    let global_30 = read_u32(platform::rel(0x807F_0934usize));
    let global_31 = read_u32(platform::rel(0x807F_0938usize));
    let global_32 = read_u32(platform::rel(0x807F_093Cusize));
    let global_33 = read_u32(platform::rel(0x807F_0940usize));
    let global_34 = read_u32(platform::rel(0x807F_0944usize));
    let global_35 = read_u32(platform::rel(0x807F_0948usize));
    let global_36 = read_u32(platform::rel(0x807F_094Cusize));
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
    method_call(platform::rel(0x8082_B2E0u32), platform::rel(0x807F_09E0u32), platform::rel(0x807F_0944u32), global_35, global_34, global_33, global_32, global_31);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B2E0usize), platform::rel(0x807F_0A28u32));
    write_u32(platform::rel(0x8082_B2ECusize), local_44);
    write_u32(platform::rel(0x8082_B2F0usize), local_48);
    write_u32(platform::rel(0x8082_B2F4usize), local_4c);
    write_u32(platform::rel(0x8082_B2F8usize), local_38);
    write_u32(platform::rel(0x8082_B2FCusize), local_3c);
    write_u32(platform::rel(0x8082_B300usize), local_40);
    write_u32(platform::rel(0x8082_B304usize), local_2c);
    write_u32(platform::rel(0x8082_B308usize), local_30);
    write_u32(platform::rel(0x8082_B30Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B2E0u32), platform::rel(0x8069_6830u32), platform::rel(0x8082_B2D0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_37 = read_u32(platform::rel(0x807F_0950usize));
    let global_38 = read_u32(platform::rel(0x807F_0954usize));
    let global_39 = read_u32(platform::rel(0x807F_0958usize));
    let global_40 = read_u32(platform::rel(0x807F_095Cusize));
    let global_41 = read_u32(platform::rel(0x807F_0960usize));
    let global_42 = read_u32(platform::rel(0x807F_0964usize));
    let global_43 = read_u32(platform::rel(0x807F_0968usize));
    let global_44 = read_u32(platform::rel(0x807F_096Cusize));
    let global_45 = read_u32(platform::rel(0x807F_0970usize));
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
    method_call(platform::rel(0x8082_B320u32), platform::rel(0x807F_0A04u32), platform::rel(0x807F_0968u32), global_44, global_43, global_42, global_41, global_40);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B320usize), platform::rel(0x807F_0A28u32));
    write_u32(platform::rel(0x8082_B32Cusize), local_20);
    write_u32(platform::rel(0x8082_B330usize), local_24);
    write_u32(platform::rel(0x8082_B334usize), local_28);
    write_u32(platform::rel(0x8082_B338usize), local_14);
    write_u32(platform::rel(0x8082_B33Cusize), local_18);
    write_u32(platform::rel(0x8082_B340usize), local_1c);
    write_u32(platform::rel(0x8082_B344usize), global_37);
    write_u32(platform::rel(0x8082_B348usize), local_c);
    write_u32(platform::rel(0x8082_B34Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x8082_B320u32), platform::rel(0x8069_6830u32), platform::rel(0x8082_B310u32), local_c, global_37, local_1c, local_18, local_14);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80696890` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80696890(this: usize, arg4: u32) -> u32 {
    // The virtual dispatch replaces r3 but leaves the search's r4 live.
    #[cfg(feature = "guest-memory")]
    let regs = platform::call_registers(0x802E_1C40, &[arg4, 0x3A], &[]).expect("guest call failed");
    #[cfg(feature = "guest-memory")]
    let result = regs.r3;
    #[cfg(not(feature = "guest-memory"))]
    let result = call2(0x802E_1C40, arg4, 0x3A);
    let chosen: u32;
    if result != 0 {
        chosen = result.wrapping_add(1);
    } else {
        chosen = arg4;
    }
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x20) as usize;
    #[cfg(feature = "guest-memory")]
    let result_2 = call2(method, this as u32, regs.r4);
    #[cfg(not(feature = "guest-memory"))]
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
/// - Address: `0x80696920` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80696920(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x6C`.
///
/// # Original (untabled)
/// - Address: `0x80696A20` (`d_basesNP`), 92 bytes.
pub unsafe fn call_slot_6c_80696a20(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    if field_38c != 1 {
        if field_38c != 2 {
            return this as u32;
        }
    }
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call2(method, object_4 as u32, object_4 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    write_u8(object_4_2 + 0x442, field_0 as u8);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80696A80` (`d_basesNP`), 332 bytes.
pub unsafe fn step_through_80077810_80696a80(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_u32(stack + 4, fctiwz(field_ac));
    write_u32(stack + 0xC, fctiwz(-field_b0));
    let local_c = read_u32(stack + 4);
    let local_14 = read_u32(stack + 0xC);
    write_f32(this + 0x430, field_ac_2);
    write_f32(this + 0x434, field_b0_2);
    write_f32(this + 0x438, field_b4);
    let global = read_u32(0x8042_9DD0);
    let global_2 = u32::from(read_u8(0x8042_9D28));
    let method_call = platform::guest_fn!(0x8007_7810, fn(u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result = method_call(global, local_c & 0xFFFF, local_14 & 0xFFFF, global_2, 0.0, field_b4, field_b0_2, field_ac_2);
    let chosen: u32;
    if result != 0 {
        let pointer = read_u32(0x8042_9D14) as usize;
        let field_0 = u32::from(read_u8(pointer));
        write_u8(pointer, (field_0 | 1) as u8);
        chosen = 2;
    } else {
        call4(0x8008_C440, (this + 0x148) as u32, this as u32, platform::rel(0x807C_9F6Cu32), 3);
        call1(0x8008_C330, (this + 0x148) as u32);
        call1(platform::rel(0x8069_6D50usize), this as u32);
        let global_3 = read_f32(platform::rel(0x807C_9F90usize));
        let global_4 = read_f32(platform::rel(0x807C_9F94usize));
        let global_5 = read_f32(platform::rel(0x807C_9F98usize));
        let global_6 = read_f32(platform::rel(0x807C_9F9Cusize));
        write_f32(this + 0xE8, global_3);
        write_f32(this + 0xEC, global_3);
        write_f32(this + 0xF0, global_3);
        write_f32(this + 0xF4, global_4);
        write_f32(this + 0xF8, global_5);
        write_f32(this + 0xFC, global_3);
        write_f32(this + 0x114, global_6);
        write_u8(this + 0x442, 0xFF);
        let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
        method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x807C_9F60u32), 0, 0, global_5, global_4, global_3);
        write_u32(this + 0x23C, (this + 0x2DC) as u32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_B360u32));
        chosen = 1;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80696BD0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_80064f50_80696bd0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    write_u8(this + 0x442, 0xFF);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80696C30` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_80064af0_80696c30(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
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
    let field_dc = read_f32(this + 0xDC);
    let field_e0 = read_f32(this + 0xE0);
    let field_e4 = read_f32(this + 0xE4);
    let method_call = platform::guest_fn!(0x801C_0C60, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, field_dc, field_e0, field_e4);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x20) as u32, (this + 0x7C) as u32);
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
    call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    let object_3f0 = read_u32(this + 0x3F0) as usize;
    let method = read_u32(object_3f0 + 0x14) as usize;
    call1(method, (this + 0x3F0) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80696D40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80696d40() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80696E80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80696e80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80696E90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80696e90() {
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80696F50` (`d_basesNP`), 16 bytes.
pub unsafe fn set_ec_80696f50(this: usize) {
    let global = read_f32(platform::rel(0x807C_9FA0usize));
    write_f32(this + 0xEC, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80696F60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80696f60() {
}

/// Writes fixed values, starting at `+0x440`.
///
/// # Original (untabled)
/// - Address: `0x80697000` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_440_80697000(this: usize) {
    write_u16(this + 0x440, 0x14);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80697010` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80697010() {
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x80697020` (`d_basesNP`), 72 bytes.
pub unsafe fn call_slot_18_80697020(this: usize) -> u32 {
    let field_440 = u32::from(read_u16(this + 0x440));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(0x2000) as u16);
    if field_440 != 0 {
        write_u16(this + 0x440, field_440.wrapping_sub(1) as u16);
    }
    let field_440_2 = u32::from(read_u16(this + 0x440));
    if field_440_2 != 0 {
        return this as u32;
    }
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call3(method, (this + 0x394) as u32, platform::rel(0x8082_B420u32), field_102);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80697070` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_102_80697070(this: usize) {
    write_u16(this + 0x102, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80697080` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80697080() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80697090` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_80170a00_80697090(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let local_18 = read_f32(stack + 0x10);
    let global = read_f32(platform::rel(0x807C_9FA8usize));
    let local_14 = read_f32(stack + 0xC);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x807C_9F90usize));
    write_f32(stack + 0x10, fsubs(f64::from(local_18), f64::from(global)));
    write_f32(stack, fsubs(f64::from(local_14), f64::from(field_ac)));
    write_f32(stack + 4, fsubs(f64::from(fsubs(f64::from(local_18), f64::from(global))), f64::from(field_b0)));
    write_f32(stack + 8, global_2);
    let method_call = platform::guest_fn!(0x8017_0A00, fn(u32, f32, f32, f32, f32) -> u32);
    let result = method_call(stack as u32, fsubs(f64::from(fsubs(f64::from(local_18), f64::from(global))), f64::from(field_b0)), fsubs(f64::from(local_14), f64::from(field_ac)), field_b0, fsubs(f64::from(local_18), f64::from(global)));
    let local_8 = read_f32(stack);
    let global_3 = read_f32(platform::rel(0x807C_9FACusize));
    let local_c = read_f32(stack + 4);
    let local_10 = read_f32(stack + 8);
    let local_14_2 = read_f32(stack + 0xC);
    write_f32(stack, (f64::from(local_8) * f64::from(global_3)) as f32);
    write_f32(stack + 4, (f64::from(local_c) * f64::from(global_3)) as f32);
    let local_18_2 = read_f32(stack + 0x10);
    write_f32(stack + 8, (f64::from(local_10) * f64::from(global_3)) as f32);
    let global_4 = read_f32(platform::rel(0x807C_9FB0usize));
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    write_f32(this + 0xAC, fadds(f64::from(field_ac_2), f64::from((f64::from(local_8) * f64::from(global_3)) as f32)));
    let local_c_2 = read_f32(stack + 4);
    write_f32(this + 0xB0, fadds(f64::from(field_b0_2), f64::from(local_c_2)));
    let chosen: u32;
    if ((fsubs(f64::from(local_14_2), f64::from(fadds(f64::from(field_ac_2), f64::from((f64::from(local_8) * f64::from(global_3)) as f32))))).abs()) < global_4 {
        let chosen_2: u32;
        if (fsubs(f64::from(local_18_2), f64::from(fadds(f64::from(field_b0_2), f64::from(local_c_2))))).abs() < global_4 {
            let method_call = platform::guest_fn!(0x8006_4D10, fn(u32, u32, f32, f32, f32, f32, f32) -> u32);
            let result_2 = method_call(this as u32, 1, (fsubs(f64::from(local_18_2), f64::from(fadds(f64::from(field_b0_2), f64::from(local_c_2))))).abs(), (fsubs(f64::from(local_14_2), f64::from(fadds(f64::from(field_ac_2), f64::from((f64::from(local_8) * f64::from(global_3)) as f32))))).abs(), (fsubs(f64::from(local_14_2), f64::from(fadds(f64::from(field_ac_2), f64::from((f64::from(local_8) * f64::from(global_3)) as f32))))).abs(), fsubs(f64::from(local_14_2), f64::from(fadds(f64::from(field_ac_2), f64::from((f64::from(local_8) * f64::from(global_3)) as f32)))), (f64::from(local_8) * f64::from(global_3)) as f32);
            chosen_2 = result_2;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80697190` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80169d20_80697190(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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
/// - Address: `0x80697210` (`d_basesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80697210() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_0B98usize));
    let global_2 = read_u32(platform::rel(0x807F_0B9Cusize));
    let global_3 = read_u32(platform::rel(0x807F_0BA0usize));
    let global_4 = read_u32(platform::rel(0x807F_0BA4usize));
    let global_5 = read_u32(platform::rel(0x807F_0BA8usize));
    let global_6 = read_u32(platform::rel(0x807F_0BACusize));
    let global_7 = read_u32(platform::rel(0x807F_0BB0usize));
    let global_8 = read_u32(platform::rel(0x807F_0BB4usize));
    let global_9 = read_u32(platform::rel(0x807F_0BB8usize));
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
    method_call(platform::rel(0x8082_B360u32), platform::rel(0x807F_0C28u32), platform::rel(0x807F_0BB0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_B360usize), platform::rel(0x807F_0CA8u32));
    write_u32(platform::rel(0x8082_B36Cusize), local_8c);
    write_u32(platform::rel(0x8082_B370usize), local_90);
    write_u32(platform::rel(0x8082_B374usize), local_94);
    write_u32(platform::rel(0x8082_B378usize), local_80);
    write_u32(platform::rel(0x8082_B37Cusize), local_84);
    write_u32(platform::rel(0x8082_B380usize), local_88);
    write_u32(platform::rel(0x8082_B384usize), local_74);
    write_u32(platform::rel(0x8082_B388usize), local_78);
    write_u32(platform::rel(0x8082_B38Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B360u32), platform::rel(0x8069_7550u32), platform::rel(0x8082_B350u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807F_0BBCusize));
    let global_11 = read_u32(platform::rel(0x807F_0BC0usize));
    let global_12 = read_u32(platform::rel(0x807F_0BC4usize));
    let global_13 = read_u32(platform::rel(0x807F_0BC8usize));
    let global_14 = read_u32(platform::rel(0x807F_0BCCusize));
    let global_15 = read_u32(platform::rel(0x807F_0BD0usize));
    let global_16 = read_u32(platform::rel(0x807F_0BD4usize));
    let global_17 = read_u32(platform::rel(0x807F_0BD8usize));
    let global_18 = read_u32(platform::rel(0x807F_0BDCusize));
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
    method_call(platform::rel(0x8082_B3A0u32), platform::rel(0x807F_0C44u32), platform::rel(0x807F_0BD4u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_B3A0usize), platform::rel(0x807F_0CA8u32));
    write_u32(platform::rel(0x8082_B3ACusize), local_68);
    write_u32(platform::rel(0x8082_B3B0usize), local_6c);
    write_u32(platform::rel(0x8082_B3B4usize), local_70);
    write_u32(platform::rel(0x8082_B3B8usize), local_5c);
    write_u32(platform::rel(0x8082_B3BCusize), local_60);
    write_u32(platform::rel(0x8082_B3C0usize), local_64);
    write_u32(platform::rel(0x8082_B3C4usize), local_50);
    write_u32(platform::rel(0x8082_B3C8usize), local_54);
    write_u32(platform::rel(0x8082_B3CCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B3A0u32), platform::rel(0x8069_7550u32), platform::rel(0x8082_B390u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807F_0BE0usize));
    let global_20 = read_u32(platform::rel(0x807F_0BE4usize));
    let global_21 = read_u32(platform::rel(0x807F_0BE8usize));
    let global_22 = read_u32(platform::rel(0x807F_0BECusize));
    let global_23 = read_u32(platform::rel(0x807F_0BF0usize));
    let global_24 = read_u32(platform::rel(0x807F_0BF4usize));
    let global_25 = read_u32(platform::rel(0x807F_0BF8usize));
    let global_26 = read_u32(platform::rel(0x807F_0BFCusize));
    let global_27 = read_u32(platform::rel(0x807F_0C00usize));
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
    method_call(platform::rel(0x8082_B3E0u32), platform::rel(0x807F_0C68u32), platform::rel(0x807F_0BF8u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B3E0usize), platform::rel(0x807F_0CA8u32));
    write_u32(platform::rel(0x8082_B3ECusize), local_44);
    write_u32(platform::rel(0x8082_B3F0usize), local_48);
    write_u32(platform::rel(0x8082_B3F4usize), local_4c);
    write_u32(platform::rel(0x8082_B3F8usize), local_38);
    write_u32(platform::rel(0x8082_B3FCusize), local_3c);
    write_u32(platform::rel(0x8082_B400usize), local_40);
    write_u32(platform::rel(0x8082_B404usize), local_2c);
    write_u32(platform::rel(0x8082_B408usize), local_30);
    write_u32(platform::rel(0x8082_B40Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B3E0u32), platform::rel(0x8069_7550u32), platform::rel(0x8082_B3D0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807F_0C04usize));
    let global_29 = read_u32(platform::rel(0x807F_0C08usize));
    let global_30 = read_u32(platform::rel(0x807F_0C0Cusize));
    let global_31 = read_u32(platform::rel(0x807F_0C10usize));
    let global_32 = read_u32(platform::rel(0x807F_0C14usize));
    let global_33 = read_u32(platform::rel(0x807F_0C18usize));
    let global_34 = read_u32(platform::rel(0x807F_0C1Cusize));
    let global_35 = read_u32(platform::rel(0x807F_0C20usize));
    let global_36 = read_u32(platform::rel(0x807F_0C24usize));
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
    method_call(platform::rel(0x8082_B420u32), platform::rel(0x807F_0C88u32), platform::rel(0x807F_0C1Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B420usize), platform::rel(0x807F_0CA8u32));
    write_u32(platform::rel(0x8082_B42Cusize), local_20);
    write_u32(platform::rel(0x8082_B430usize), local_24);
    write_u32(platform::rel(0x8082_B434usize), local_28);
    write_u32(platform::rel(0x8082_B438usize), local_14);
    write_u32(platform::rel(0x8082_B43Cusize), local_18);
    write_u32(platform::rel(0x8082_B440usize), local_1c);
    write_u32(platform::rel(0x8082_B444usize), global_28);
    write_u32(platform::rel(0x8082_B448usize), local_c);
    write_u32(platform::rel(0x8082_B44Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x8082_B420u32), platform::rel(0x8069_7550u32), platform::rel(0x8082_B410u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806975B0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806975b0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80697640` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80697640(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x80697720` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_80697720(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80697750` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80697750() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80697760` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80697760() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80697770` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80697770() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80697780` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_80697780() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80697790` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800671b0_80697790(arg3: u32, arg4: u32) {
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
/// - Address: `0x806977F0` (`d_basesNP`), 48 bytes.
pub unsafe fn create_806977f0() -> u32 {
    let result = call1(0x8016_28C0, 0xD88);
    let chosen: u32;
    if result != 0 {
        let result_2 = call1(platform::rel(0x8069_7840usize), result);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Calls `0x800A2BF0`.
///
/// # Original (untabled)
/// - Address: `0x80697820` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a2bf0_80697820(arg3: u32) -> u32 {
    let result = call1(0x800A_2BF0, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80697830` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80697830() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80697880` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800a2f40_80697880(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x800A_2F40, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806978E0` (`d_basesNP`), 660 bytes.
pub unsafe fn step_through_800a3430_806978e0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_3430, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x360) as usize;
    call2(method, this as u32, 0);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x364) as usize;
    call2(method_2, this as u32, 0);
    let field_b0 = read_f32(this + 0xB0);
    let global = read_f32(platform::rel(0x807C_A02Cusize));
    let field_ac = read_f32(this + 0xAC);
    let global_2 = read_f32(platform::rel(0x807C_A030usize));
    let field_ac_2 = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807C_9FBCusize));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0_2 = read_f32(this + 0xB0);
    let global_4 = read_f32(platform::rel(0x807C_A034usize));
    write_f32(this + 0x750, field_ac_2);
    write_f32(this + 0x754, field_b0);
    write_f32(this + 0x758, field_b4);
    write_f32(this + 0xD4C, fsubs(f64::from(field_b0), f64::from(global)));
    write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global_2)));
    write_f32(this + 0xB0, fadds(f64::from(field_b0_2), f64::from(global_4)));
    write_f32(this + 0xDC, global_3);
    write_f32(this + 0xE0, global_3);
    write_f32(this + 0xE4, global_3);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32, f32, f32, f32, f32, f32, f32, f32, f32) -> f32);
    let result_4 = method_call(this as u32, field_b0_2, fadds(f64::from(field_ac), f64::from(global_2)), field_ac, fsubs(f64::from(field_b0), f64::from(global)), field_b4, field_b0, field_ac_2, global_3);
    write_f32(platform::rel(0x807F_0DE4usize), result_4);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    write_f32(platform::rel(0x807F_0DE8usize), result_5);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807F_0DDCu32));
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_5 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_5, fn(u32) -> f32);
    let result_8 = method_call(this as u32);
    let global_5 = read_f32(platform::rel(0x807C_A03Cusize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let global_6 = read_f32(platform::rel(0x807C_A038usize));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x654) as u32, this as u32, platform::rel(0x8069_7830u32), 0, 0, 1, field_38f, global_6, global_6, (f64::from(global_5) * f64::from(result_8)) as f32);
    call1(0x8007_F900, (this + 0x654) as u32);
    write_u32(this + 0xD50, 0);
    write_u32(this + 0xD54, 0);
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_6 = read_u32(object_60_6 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_6, fn(u32) -> f32);
    let result_11 = method_call(this as u32);
    write_u32(this + 0xD5C, 0);
    write_u32(stack + 4, fctiwz(result_11));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0xD60, 0);
    write_u32(this + 0xD58, local_c << 12);
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60_7 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_7, fn(u32) -> f32);
    let result_12 = method_call(this as u32);
    write_u32(this + 0xD68, 0);
    write_u32(stack + 0xC, fctiwz(result_12));
    let local_14 = read_u32(stack + 0xC);
    write_u32(this + 0xD64, (0u32.wrapping_sub(local_14) << 12).wrapping_add(0x1000));
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_8 = read_u32(object_60_8 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_8, fn(u32, u32) -> f32);
    let result_13 = method_call(this as u32, 0u32.wrapping_sub(local_14) << 12);
    write_u32(this + 0xD70, 0);
    write_u32(stack + 0x14, fctiwz(result_13));
    let local_1c = read_u32(stack + 0x14);
    write_u32(this + 0xD6C, local_1c << 12);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0xD5C) as u32, (this + 0xD50) as u32, (this + 0xD68) as u32);
    let global_7 = read_f32(platform::rel(0x807C_A040usize));
    let global_8 = read_f32(platform::rel(0x807C_9FE4usize));
    let field_750 = read_f32(this + 0x750);
    let field_750_2 = read_f32(this + 0x750);
    let field_754 = read_f32(this + 0x754);
    let global_9 = read_f32(platform::rel(0x807C_A044usize));
    let field_754_2 = read_f32(this + 0x754);
    let field_758 = read_f32(this + 0x758);
    write_f32(this + 0x768, field_750);
    write_f32(this + 0x76C, field_754_2);
    write_f32(this + 0x770, field_758);
    write_f32(this + 0x77C, fsubs(f64::from(field_750_2), f64::from((f64::from(global_7) * f64::from(global_8)) as f32)));
    write_f32(this + 0x778, fadds(f64::from(field_750_2), f64::from((f64::from(global_7) * f64::from(global_8)) as f32)));
    write_f32(this + 0xD78, fsubs(f64::from(field_754), f64::from(global_9)));
    write_u32(this + 0xD74, 0);
    write_u32(this + 0x748, 0);
    write_u32(this + 0xD7C, 0x14);
    write_u32(this + 0xD20, 0);
    write_u32(this + 0xD10, 0);
    1
}

/// Calls `0x8000D660`.
///
/// # Original (untabled)
/// - Address: `0x80697B80` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8000d660_80697b80(arg3: u32, arg4: u32) -> u32 {
    let result = call3(0x8000_D660, arg3.wrapping_add(0x544), 2, arg4);
    result
}

/// Calls `0x8000D660`.
///
/// # Original (untabled)
/// - Address: `0x80697B90` (`d_basesNP`), 16 bytes.
pub unsafe fn forward_to_8000d660_80697b90(arg3: u32, arg4: u32) -> u32 {
    let result = call3(0x8000_D660, arg3.wrapping_add(0x544), 3, arg4);
    result
}

/// Calls `0x8007FDA0`.
///
/// # Original (untabled)
/// - Address: `0x80697BA0` (`d_basesNP`), 28 bytes.
pub unsafe fn call_8007fda0_80697ba0(this: usize) -> u32 {
    let field_d74 = read_u32(this + 0xD74);
    if (field_d74 as i32) > 0 {
        write_u32(this + 0xD74, field_d74.wrapping_sub(1));
    }
    let result = call2(0x8007_FDA0, (this + 0x654) as u32, field_d74);
    result
}

/// Calls `0x800A3D00`.
///
/// # Original (untabled)
/// - Address: `0x80697BC0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_800a3d00_80697bc0(arg3: u32) -> u32 {
    call1(0x800A_3D00, arg3);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80697BF0` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_800a3c80_80697bf0(arg3: u32) -> u32 {
    call1(0x800A_3C80, arg3);
    call1(0x8007_F950, arg3.wrapping_add(0x654));
    1
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x80698060` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_80698060() -> f32 {
    let global = read_f32(0x8042_C330);
    let global_2 = read_f32(platform::rel(0x807C_9FBCusize));
    (f64::from(global) * f64::from(global_2)) as f32
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698080` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698080() -> f32 {
    let global = read_f32(platform::rel(0x807C_9FE8usize));
    global
}

/// Calls `0x800A55C0`.
///
/// # Original (untabled)
/// - Address: `0x80698190` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800a55c0_80698190(this: usize) -> u32 {
    let result = call1(0x800A_55C0, this as u32);
    write_u16(this + 0x102, 0);
    result
}

/// Calls `0x800A5610`.
///
/// # Original (untabled)
/// - Address: `0x806981D0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5610_806981d0(arg3: u32) -> u32 {
    let result = call1(0x800A_5610, arg3);
    result
}

/// Calls `0x800A5620`.
///
/// # Original (untabled)
/// - Address: `0x806981E0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5620_806981e0(arg3: u32) -> u32 {
    let result = call1(0x800A_5620, arg3);
    result
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806981F0` (`d_basesNP`), 316 bytes.
pub unsafe fn step_through_800a5670_806981f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_5670, this as u32);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_0E00u32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x807C_A038usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A048usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807C_A054usize));
    write_f32(stack + 0x18, field_ac);
    write_f32(stack + 0x1C, field_b0);
    write_f32(stack + 0x20, global_3);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807F_0E08u32), 0, (stack + 0x18) as u32, 0, 0, field_b0, field_ac);
    let global_4 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_4, 0x59F, (stack + 0x10) as u32, 0);
    let global_5 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_5, 0x5A0, (stack + 8) as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let global_6 = read_f32(platform::rel(0x807C_9FF8usize));
    let method = read_u32(object_60 + 0x2E0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    let result_11 = method_call(this as u32, platform::rel(0x807C_9FB8u32), global_6);
    let global_7 = read_f32(platform::rel(0x807C_A038usize));
    let field_754 = read_f32(this + 0x754);
    write_f32(this + 0xEC, global_7);
    write_f32(this + 0x76C, field_754);
    result_11
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80698330` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80698330() {
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698340` (`d_basesNP`), 564 bytes.
pub unsafe fn step_through_80096240_80698340(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2DC) as usize;
    let result_2 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result_3 = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result_3 == 0 {
        let object_5f8_2 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_4 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_4 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_5, this as u32);
    }
    let result_6 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    write_u8(this + 0x348, result_6 as u8);
    if field_b0 < field_76c {
        let global = read_f32(platform::rel(0x807C_A058usize));
        let object_60_3 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x807C_9FF0usize));
        let method_6 = read_u32(object_60_3 + 0x2E0) as usize;
        let method_call = platform::guest_fn!(method_6, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x807C_9FB8u32), (f64::from((f64::from(fsubs(f64::from(field_76c), f64::from(field_b0))) * f64::from(global)) as f32) * f64::from(global_2)) as f32);
    } else {
        let global_3 = read_f32(platform::rel(0x807C_A05Cusize));
        write_f32(this + 0xB4, global_3);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_7 = read_u32(object_60_4 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_7, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x8082_B4DCu32), field_b0);
    }
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_8 = read_u32(object_60_5 + 0x33C) as usize;
    call1(method_8, this as u32);
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_9 = read_u32(object_60_6 + 0x340) as usize;
    call1(method_9, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_7 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_10, fn(u32) -> f32);
    let result_14 = method_call(this as u32);
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_8 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_11, fn(u32) -> f32);
    let result_15 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_15, result_14);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_9 + 0x344) as usize;
    call1(method_12, this as u32);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_13 = read_u32(object_60_10 + 0x374) as usize;
    let result_18 = call1(method_13, this as u32);
    let result_19 = call2(0x800A_4480, this as u32, result_18 as i16 as u32);
    result_19
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698550` (`d_basesNP`), 36 bytes.
pub unsafe fn get_0_80698550() -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(0x802F_083C);
    write_u32(stack + 4, fctiwz(global));
    let local_c = read_u32(stack + 4);
    local_c
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698580` (`d_basesNP`), 20 bytes.
pub unsafe fn get_0_80698580() -> f32 {
    let global = read_f32(platform::rel(0x807C_9FC0usize));
    -global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806985A0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806985a0() -> f32 {
    let global = read_f32(platform::rel(0x807C_9FC4usize));
    global
}

/// Returns 512.
///
/// # Original (untabled)
/// - Address: `0x806985B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_512_806985b0() -> u32 {
    0x200
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806985C0` (`d_basesNP`), 144 bytes.
pub unsafe fn step_through_virtual_806985c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result_2 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x378) as usize;
        let result_3 = call2(method_3, this as u32, 1);
        chosen = result_3;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x378) as usize;
        let result_4 = call2(method_4, this as u32, 0);
        chosen = result_4;
    }
    write_u16(this + 0x502, 0x14);
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80698650` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_80698650() {
}

/// Runs 27 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698660` (`d_basesNP`), 688 bytes.
pub unsafe fn step_through_800a4d70_80698660(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result_2 == 0 {
        let object_5f8_2 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_3 = read_u32(vtable_2 + 0x10) as usize;
        let result_3 = call1(method_3, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_3 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_4, this as u32);
    }
    let field_502 = u32::from(read_u16(this + 0x502));
    if field_502 == 0 {
        call1(0x800A_4D70, this as u32);
        let field_d10 = read_u32(this + 0xD10);
        if (field_d10 as i32) >= 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_3 + 0x2DC) as usize;
            let result_6 = call1(method_5, this as u32);
            write_u32(result_6.wrapping_add(0x7A4) as usize, field_d10);
        }
        write_u16(this + 0x502, 0x14);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    if field_b0 < field_76c {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_9FDCusize));
        if field_ec < global {
            let field_748 = read_u32(this + 0x748);
            if field_748 == 0 {
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_4 + 0x398) as usize;
                let method_call = platform::guest_fn!(method_6, fn(u32, f32) -> u32);
                method_call(this as u32, field_ec);
                let object_60_5 = read_u32(this + 0x60) as usize;
                let method_7 = read_u32(object_60_5 + 0x2E0) as usize;
                call1(method_7, this as u32);
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_8 = read_u32(object_60_6 + 0x39C) as usize;
                let result_9 = call1(method_8, this as u32);
                write_u32(this + 0x748, result_9 as i16 as u32);
            }
        }
    }
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_9 = read_u32(object_60_7 + 0x2E4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_9FCCusize));
    let global_3 = read_f32(platform::rel(0x807C_9FD4usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let method_call = platform::guest_fn!(method_9, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_348, global_2, global_3);
    let field_d74 = read_u32(this + 0xD74);
    if field_d74 == 0 {
        call1(platform::rel(0x8069_7C30usize), this as u32);
        write_u32(this + 0xD74, 0xA);
    }
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_8 + 0x33C) as usize;
    call1(method_10, this as u32);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_9 + 0x340) as usize;
    call1(method_11, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_10 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_12, fn(u32) -> f32);
    let result_17 = method_call(this as u32);
    let object_60_11 = read_u32(this + 0x60) as usize;
    let method_13 = read_u32(object_60_11 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_13, fn(u32) -> f32);
    let result_18 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_18, result_17);
    let object_60_12 = read_u32(this + 0x60) as usize;
    let method_14 = read_u32(object_60_12 + 0x344) as usize;
    call1(method_14, this as u32);
    let field_d20 = read_u32(this + 0xD20);
    if (field_d20 as i32) < 0 {
        let field_502_2 = u32::from(read_u16(this + 0x502));
        if field_502_2 != 1 {
            let field_d20_2 = read_u32(this + 0xD20);
            write_u32(this + 0xD20, field_d20_2.wrapping_sub(1));
            call1(platform::rel(0x8069_7F10usize), this as u32);
            let object_60_13 = read_u32(this + 0x60) as usize;
            let method_15 = read_u32(object_60_13 + 0x374) as usize;
            let result_22 = call1(method_15, this as u32);
            let result_23 = call2(0x800A_4480, this as u32, result_22 as i16 as u32);
            return result_23;
        }
        let object_60_14 = read_u32(this + 0x60) as usize;
        let method_16 = read_u32(object_60_14 + 0xD4) as usize;
        call2(method_16, this as u32, 0x8035_7F1C);
    } else {
        let field_d20_3 = read_u32(this + 0xD20);
        write_u32(this + 0xD20, field_d20_3.wrapping_sub(1));
    }
    call1(platform::rel(0x8069_7F10usize), this as u32);
    let object_60_15 = read_u32(this + 0x60) as usize;
    let method_17 = read_u32(object_60_15 + 0x374) as usize;
    let result_26 = call1(method_17, this as u32);
    let result_27 = call2(0x800A_4480, this as u32, result_26 as i16 as u32);
    result_27
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698910` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698910() -> f32 {
    let global = read_f32(platform::rel(0x807C_9FC8usize));
    global
}

/// Returns 20.
///
/// # Original (untabled)
/// - Address: `0x80698920` (`d_basesNP`), 8 bytes.
pub unsafe fn return_20_80698920() -> u32 {
    0x14
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698930` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80698930(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x5B6, stack as u32, 0);
    result_2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698980` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80698980() -> f32 {
    let global = read_f32(platform::rel(0x807C_A048usize));
    global
}

/// Calls `0x800B2EE0`.
///
/// # Original (untabled)
/// - Address: `0x80698990` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_800b2ee0_80698990() -> u32 {
    let result = call1(0x800B_2EE0, 3);
    0xFu32.wrapping_sub(result)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806989C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806989c0() {
}

/// Reads the field at `+0xD28`.
///
/// # Original (untabled)
/// - Address: `0x806989D0` (`d_basesNP`), 8 bytes.
pub unsafe fn get_d28_806989d0(this: usize) -> u32 {
    let field_d28 = u32::from(read_u8(this + 0xD28));
    field_d28
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x806989E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_806989e0() -> u32 {
    0
}

/// Returns 7.
///
/// # Original (untabled)
/// - Address: `0x806989F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_7_806989f0() -> u32 {
    7
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698A00` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698a00() -> u32 {
    let global = read_u16(0x802F_0850) as i16 as u32;
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698A10` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698a10() -> f32 {
    let global = read_f32(0x802F_0854);
    global
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x80698A80` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_80698a80() -> u32 {
    0x800
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698A90` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80698a90() -> f32 {
    let global = read_f32(platform::rel(0x807C_A060usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698AA0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80698aa0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A038usize));
    global
}

/// Reads the field at `+0x788`.
///
/// # Original (untabled)
/// - Address: `0x80698AB0` (`d_basesNP`), 20 bytes.
pub unsafe fn get_788_80698ab0(this: usize) -> u32 {
    let field_788 = read_u32(this + 0x788);
    (0u32.wrapping_sub(field_788) | field_788) >> 31
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698AD0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698ad0() -> f32 {
    let global = read_f32(0x802F_086C);
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698AE0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80698ae0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A048usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698AF0` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_80698af0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A064usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698B00` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698b00() -> f32 {
    let global = read_f32(0x802F_0830);
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698B10` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698b10() -> f32 {
    let global = read_f32(0x802F_082C);
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80698B20` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_80698b20() -> f32 {
    let global = read_f32(0x802F_0844);
    global
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80698B30` (`d_basesNP`), 8 bytes.
pub unsafe fn set_ec_80698b30(this: usize, value1: f32) {
    write_f32(this + 0xEC, value1);
}

/// Stores to `+0xEC`.
///
/// # Original (untabled)
/// - Address: `0x80698B40` (`d_basesNP`), 8 bytes.
pub unsafe fn set_ec_80698b40(this: usize, value1: f32) {
    write_f32(this + 0xEC, value1);
}

/// Reads the field at `+0x738`.
///
/// # Original (untabled)
/// - Address: `0x80698B50` (`d_basesNP`), 8 bytes.
pub unsafe fn get_738_80698b50(this: usize) -> u32 {
    let field_738 = read_u32(this + 0x738);
    field_738
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698B60` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_virtual_80698b60(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_7E9C);
    let chosen: u32;
    if result_2 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, 0x8035_7EDC);
        let chosen_2: u32;
        if result_4 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    chosen
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80698C10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_0_80698c10() -> u32 {
    0
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698C20` (`d_basesNP`), 704 bytes.
pub unsafe fn step_through_80698fc0_80698c20() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_11CCusize));
    let global_2 = read_u32(platform::rel(0x807F_11D0usize));
    let global_3 = read_f32(0x8042_C330);
    let global_4 = read_u32(platform::rel(0x807F_11D4usize));
    let global_5 = read_u32(platform::rel(0x807F_11D8usize));
    let global_6 = read_u32(platform::rel(0x807F_11DCusize));
    let global_7 = read_u32(platform::rel(0x807F_11E0usize));
    let global_8 = read_u32(platform::rel(0x807F_11E4usize));
    let global_9 = read_u32(platform::rel(0x807F_11E8usize));
    let global_10 = read_u32(platform::rel(0x807F_11ECusize));
    write_f32(platform::rel(0x807F_0DE4usize), global_3);
    write_f32(platform::rel(0x807F_0DE8usize), global_3);
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_4);
    write_u32(stack + 0x54, global_5);
    write_u32(stack + 0x58, global_6);
    write_u32(stack + 0x5C, global_7);
    write_u32(stack + 0x60, global_8);
    write_u32(stack + 0x64, global_9);
    write_u32(stack + 0x68, global_10);
    let method_call = platform::guest_fn!(platform::rel(0x8069_8FC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_11E4u32), global_9, global_8, global_7, global_6, global_5, global_4, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_B45Cu32), platform::rel(0x807F_1238u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_B468usize), local_68);
    write_u32(platform::rel(0x8082_B46Cusize), local_6c);
    write_u32(platform::rel(0x8082_B470usize), local_70);
    write_u32(platform::rel(0x8082_B474usize), local_5c);
    write_u32(platform::rel(0x8082_B478usize), local_60);
    write_u32(platform::rel(0x8082_B47Cusize), local_64);
    write_u32(platform::rel(0x8082_B480usize), local_50);
    write_u32(platform::rel(0x8082_B484usize), local_54);
    write_u32(platform::rel(0x8082_B488usize), local_58);
    write_u32(platform::rel(0x8082_B45Cusize), platform::rel(0x807F_1294u32));
    write_u32(platform::rel(0x8082_B48Cusize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B45Cu32), platform::rel(0x8069_8F40u32), platform::rel(0x8082_B450u32), local_54, local_50, local_64, local_60, local_5c);
    let global_11 = read_u32(platform::rel(0x807F_11F0usize));
    let global_12 = read_u32(platform::rel(0x807F_11F4usize));
    let global_13 = read_u32(platform::rel(0x807F_11F8usize));
    let global_14 = read_u32(platform::rel(0x807F_11FCusize));
    let global_15 = read_u32(platform::rel(0x807F_1200usize));
    let global_16 = read_u32(platform::rel(0x807F_1204usize));
    let global_17 = read_u32(platform::rel(0x807F_1208usize));
    let global_18 = read_u32(platform::rel(0x807F_120Cusize));
    let global_19 = read_u32(platform::rel(0x807F_1210usize));
    write_u32(stack + 0x24, global_11);
    write_u32(stack + 0x28, global_12);
    write_u32(stack + 0x2C, global_13);
    write_u32(stack + 0x30, global_14);
    write_u32(stack + 0x34, global_15);
    write_u32(stack + 0x38, global_16);
    write_u32(stack + 0x3C, global_17);
    write_u32(stack + 0x40, global_18);
    write_u32(stack + 0x44, global_19);
    let method_call = platform::guest_fn!(platform::rel(0x8069_8FB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_1208u32), global_18, global_17, global_16, global_15, global_14, global_13, global_12);
    call2(0x8015_F7C0, platform::rel(0x8082_B49Cu32), platform::rel(0x807F_1258u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B4A8usize), local_44);
    write_u32(platform::rel(0x8082_B4ACusize), local_48);
    write_u32(platform::rel(0x8082_B4B0usize), local_4c);
    write_u32(platform::rel(0x8082_B4B4usize), local_38);
    write_u32(platform::rel(0x8082_B4B8usize), local_3c);
    write_u32(platform::rel(0x8082_B4BCusize), local_40);
    write_u32(platform::rel(0x8082_B4C0usize), local_2c);
    write_u32(platform::rel(0x8082_B4C4usize), local_30);
    write_u32(platform::rel(0x8082_B4C8usize), local_34);
    write_u32(platform::rel(0x8082_B49Cusize), platform::rel(0x807F_1294u32));
    write_u32(platform::rel(0x8082_B4CCusize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B49Cu32), platform::rel(0x8069_8F40u32), platform::rel(0x8082_B490u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_20 = read_u32(platform::rel(0x807F_1214usize));
    let global_21 = read_u32(platform::rel(0x807F_1218usize));
    let global_22 = read_u32(platform::rel(0x807F_121Cusize));
    let global_23 = read_u32(platform::rel(0x807F_1220usize));
    let global_24 = read_u32(platform::rel(0x807F_1224usize));
    let global_25 = read_u32(platform::rel(0x807F_1228usize));
    let global_26 = read_u32(platform::rel(0x807F_122Cusize));
    let global_27 = read_u32(platform::rel(0x807F_1230usize));
    let global_28 = read_u32(platform::rel(0x807F_1234usize));
    write_u32(stack, global_20);
    write_u32(stack + 4, global_21);
    write_u32(stack + 8, global_22);
    write_u32(stack + 0xC, global_23);
    write_u32(stack + 0x10, global_24);
    write_u32(stack + 0x14, global_25);
    write_u32(stack + 0x18, global_26);
    write_u32(stack + 0x1C, global_27);
    write_u32(stack + 0x20, global_28);
    let method_call = platform::guest_fn!(platform::rel(0x8069_8FA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_122Cu32), global_27, global_26, global_25, global_24, global_23, global_22, global_21);
    call2(0x8015_F7C0, platform::rel(0x8082_B4DCu32), platform::rel(0x807F_1278u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B4E8usize), local_20);
    write_u32(platform::rel(0x8082_B4ECusize), local_24);
    write_u32(platform::rel(0x8082_B4F0usize), local_28);
    write_u32(platform::rel(0x8082_B4F4usize), local_14);
    write_u32(platform::rel(0x8082_B4F8usize), local_18);
    write_u32(platform::rel(0x8082_B4FCusize), local_1c);
    write_u32(platform::rel(0x8082_B500usize), local_8);
    write_u32(platform::rel(0x8082_B504usize), local_c);
    write_u32(platform::rel(0x8082_B508usize), local_10);
    write_u32(platform::rel(0x8082_B4DCusize), platform::rel(0x807F_1294u32));
    write_u32(platform::rel(0x8082_B50Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x8082_B4DCu32), platform::rel(0x8069_8F40u32), platform::rel(0x8082_B4D0u32), local_c, local_8, local_1c, local_18, local_14);
    result_9
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80698FD0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806990b0_80698fd0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8069_90B0usize), field_30);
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
/// - Address: `0x80699220` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_80699220(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 24 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806996F0` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_800a3060_806996f0(this: usize) -> u32 {
    let field_d4c = read_u32(this + 0xD4C);
    write_u32(this + 0xD4C, field_d4c.wrapping_add(1));
    call2(0x800A_3060, (this + 0xD30) as u32, field_d4c);
    let field_d84 = read_u32(this + 0xD84);
    if (field_d84 as i32) > 0 {
        write_u32(this + 0xD84, field_d84.wrapping_sub(1));
    }
    let field_db8 = read_u32(this + 0xDB8);
    if (field_db8 as i32) > 0 {
        write_u32(this + 0xDB8, field_db8.wrapping_sub(1));
    }
    let field_dbc = read_u32(this + 0xDBC);
    if (field_dbc as i32) > 0 {
        write_u32(this + 0xDBC, field_dbc.wrapping_sub(1));
    }
    let field_dd4 = read_u32(this + 0xDD4);
    if (field_dd4 as i32) > 0 {
        write_u32(this + 0xDD4, field_dd4.wrapping_sub(1));
    } else {
        if field_dd4 == 0 {
            write_u32(this + 0xDD0, 0xFFFF_FFFF);
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result_2 = call1(method, this as u32);
    let object_5f8 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x10) as usize;
    let result_3 = call1(method_2, object_5f8 as u32);
    if result_3 != 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394 + 0x28) as usize;
        let result_4 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x18) as usize;
        let result_5 = call2(method_4, result_4, platform::rel(0x8082_B66Cu32));
        if result_5 == 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0x2DC) as usize;
            let result_6 = call1(method_5, this as u32);
            let object_5f8_2 = read_u32(result_6.wrapping_add(0x5F8) as usize) as usize;
            let vtable_3 = read_u32(object_5f8_2) as usize;
            let method_6 = read_u32(vtable_3 + 0x14) as usize;
            let result_7 = call1(method_6, object_5f8_2 as u32);
            if result_7 != 0 {
                let field_ddc = read_f32(this + 0xDDC);
                let method_call = platform::guest_fn!(0x800A_5460, fn(u32, f32) -> u32);
                method_call(this as u32, field_ddc);
            }
            call1(0x8007_FDA0, (this + 0x654) as u32);
            let object_394_2 = read_u32(this + 0x394) as usize;
            let method_7 = read_u32(object_394_2 + 0x28) as usize;
            let result_10 = call1(method_7, (this + 0x394) as u32);
            let vtable_4 = read_u32(result_10 as usize) as usize;
            let method_8 = read_u32(vtable_4 + 0x18) as usize;
            let result_11 = call2(method_8, result_10, platform::rel(0x8082_B52Cu32));
            let chosen: u32;
            if result_11 != 0 {
                let object_394_3 = read_u32(this + 0x394) as usize;
                let method_9 = read_u32(object_394_3 + 0x28) as usize;
                let result_12 = call1(method_9, (this + 0x394) as u32);
                let vtable_5 = read_u32(result_12 as usize) as usize;
                let method_10 = read_u32(vtable_5 + 0x18) as usize;
                let result_13 = call2(method_10, result_12, platform::rel(0x8082_B56Cu32));
                let chosen_2: u32;
                if result_13 != 0 {
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let field_348 = u32::from(read_u8(this + 0x348));
                    let method_11 = read_u32(object_60_3 + 0x2DC) as usize;
                    let result_14 = call1(method_11, this as u32);
                    write_u8(result_14.wrapping_add(0x348) as usize, field_348 as u8);
                    chosen_2 = result_14;
                } else {
                    chosen_2 = result_13;
                }
                chosen = chosen_2;
            } else {
                chosen = result_11;
            }
            return chosen;
        }
        let global = read_f32(platform::rel(0x807C_A09Cusize));
        let method_call = platform::guest_fn!(0x800A_5460, fn(u32, f32) -> u32);
        method_call(this as u32, global);
    } else {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_12 = read_u32(object_60_4 + 0x2DC) as usize;
        let result_16 = call1(method_12, this as u32);
        let object_5f8_3 = read_u32(result_16.wrapping_add(0x5F8) as usize) as usize;
        let vtable_6 = read_u32(object_5f8_3) as usize;
        let method_13 = read_u32(vtable_6 + 0x14) as usize;
        let result_17 = call1(method_13, object_5f8_3 as u32);
        if result_17 != 0 {
            let field_ddc_2 = read_f32(this + 0xDDC);
            let method_call = platform::guest_fn!(0x800A_5460, fn(u32, f32) -> u32);
            method_call(this as u32, field_ddc_2);
        }
    }
    call1(0x8007_FDA0, (this + 0x654) as u32);
    let object_394_4 = read_u32(this + 0x394) as usize;
    let method_14 = read_u32(object_394_4 + 0x28) as usize;
    let result_20 = call1(method_14, (this + 0x394) as u32);
    let vtable_7 = read_u32(result_20 as usize) as usize;
    let method_15 = read_u32(vtable_7 + 0x18) as usize;
    let result_21 = call2(method_15, result_20, platform::rel(0x8082_B52Cu32));
    let chosen_3: u32;
    if result_21 != 0 {
        let object_394_5 = read_u32(this + 0x394) as usize;
        let method_16 = read_u32(object_394_5 + 0x28) as usize;
        let result_22 = call1(method_16, (this + 0x394) as u32);
        let vtable_8 = read_u32(result_22 as usize) as usize;
        let method_17 = read_u32(vtable_8 + 0x18) as usize;
        let result_23 = call2(method_17, result_22, platform::rel(0x8082_B56Cu32));
        let chosen_4: u32;
        if result_23 != 0 {
            let object_60_5 = read_u32(this + 0x60) as usize;
            let field_348_2 = u32::from(read_u8(this + 0x348));
            let method_18 = read_u32(object_60_5 + 0x2DC) as usize;
            let result_24 = call1(method_18, this as u32);
            write_u8(result_24.wrapping_add(0x348) as usize, field_348_2 as u8);
            chosen_4 = result_24;
        } else {
            chosen_4 = result_23;
        }
        chosen_3 = chosen_4;
    } else {
        chosen_3 = result_21;
    }
    chosen_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80699900` (`d_basesNP`), 56 bytes.
pub unsafe fn step_through_800a3c80_80699900(arg3: u32) -> u32 {
    call1(0x800A_3C80, arg3);
    call1(0x8007_F950, arg3.wrapping_add(0x654));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069A520` (`d_basesNP`), 196 bytes.
pub unsafe fn step_through_800b2ee0_8069a520(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x3B4) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    let chosen: u32;
    if result_2 != 0 {
        let result_3 = call1(0x800B_2EE0, 2);
        let global = read_f32(platform::rel(0x807C_A0A4usize));
        let field_ddc = read_f32(this + 0xDDC);
        let global_2 = read_f32(platform::rel(0x807C_A0C8usize));
        write_u32(stack + 4, result_3);
        let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A0D0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A0D0usize) + 4)));
        write_u32(stack, 0x4330_0000);
        let global_4 = read_f32(platform::rel(0x807C_A0C4usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        write_u32(stack + 0xC, fctiwz(fsubs(f64::from(fadds(f64::from(global_4), f64::from((f64::from(global_2) * f64::from((f64::from(fsubs(f64::from(global), f64::from(field_ddc))) / f64::from(global)) as f32)) as f32))), f64::from(fsubs(local_8, global_3)))));
        let local_14 = read_u32(stack + 0xC);
        chosen = local_14;
    } else {
        let result_4 = call1(0x800B_2EE0, 3);
        chosen = 0xFu32.wrapping_sub(result_4);
    }
    chosen
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x8069AA00` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_8069aa00() -> f32 {
    let global = read_f32(0x8042_C330);
    let global_2 = read_f32(platform::rel(0x807F_1344usize));
    (f64::from(global) * f64::from(global_2)) as f32
}

/// Calls the virtual method in slot `+0x2DC`.
///
/// # Original (untabled)
/// - Address: `0x8069AA20` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2dc_8069aa20(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069AA30` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_virtual_8069aa30(this: usize) -> f32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0xC) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    let chosen: f32;
    if result_2 != 0 {
        let global = read_f32(platform::rel(0x807F_1380usize));
        chosen = global;
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x2DC) as usize;
        let result_3 = call1(method_3, this as u32);
        let object_5f8_2 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_4 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: f32;
        if result_4 != 0 {
            let global_2 = read_f32(platform::rel(0x807F_1384usize));
            chosen_2 = global_2;
        } else {
            let field_ddc = read_f32(this + 0xDDC);
            let global_3 = read_f32(platform::rel(0x807C_A0A4usize));
            let global_4 = read_f32(platform::rel(0x807F_138Cusize));
            let global_5 = read_f32(platform::rel(0x807F_1388usize));
            chosen_2 = fadds(f64::from(global_5), f64::from((f64::from((f64::from(field_ddc) / f64::from(global_3)) as f32) * f64::from(fsubs(f64::from(global_4), f64::from(global_5)))) as f32));
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x800A5610`.
///
/// # Original (untabled)
/// - Address: `0x8069AD20` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5610_8069ad20(arg3: u32) -> u32 {
    let result = call1(0x800A_5610, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069AD30` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8016f130_8069ad30(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u16(platform::rel(0x807F_1398usize)) as i16 as u32;
    let global_2 = read_f32(platform::rel(0x807F_13A0usize));
    write_u16(this + 0x104, global as u16);
    write_f32(this + 0x774, global_2);
    call3(0x8016_F130, (this + 0x7C) as u32, (stack + 0x18) as u32, platform::rel(0x807F_1340u32));
    let local_20 = read_f32(stack + 0x18);
    let field_ac = read_f32(this + 0xAC);
    let local_28 = read_f32(stack + 0x20);
    let field_b4 = read_f32(this + 0xB4);
    let local_24 = read_f32(stack + 0x1C);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 8, fsubs(f64::from(local_28), f64::from(field_b4)));
    write_f32(stack + 4, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0xC, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 0x10, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0x14, fsubs(f64::from(local_28), f64::from(field_b4)));
    let method_call = platform::guest_fn!(0x8007_FCE0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x654) as u32, fsubs(f64::from(local_20), f64::from(field_ac)), local_24, fsubs(f64::from(local_28), f64::from(field_b4)));
    let local_18 = read_f32(stack + 0x10);
    let method_call = platform::guest_fn!(0x8007_FD10, fn(u32, f32) -> u32);
    method_call((this + 0x654) as u32, local_18);
    let result_4 = call1(0x800A_5620, this as u32);
    result_4
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069ADE0` (`d_basesNP`), 300 bytes.
pub unsafe fn step_through_800a5670_8069ade0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_5670, this as u32);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_1434u32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x807C_A08Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A098usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807C_A0F0usize));
    write_f32(stack + 0x18, field_ac);
    write_f32(stack + 0x1C, field_b0);
    write_f32(stack + 0x20, global_3);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807F_143Cu32), 0, (stack + 0x18) as u32, 0, 0, field_b0, field_ac);
    let global_4 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_4, 0x59F, (stack + 0x10) as u32, 0);
    let global_5 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_5, 0x5A0, (stack + 8) as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let global_6 = read_f32(platform::rel(0x807F_139Cusize));
    let method = read_u32(object_60 + 0x2E0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32) -> u32);
    let result_11 = method_call(this as u32, platform::rel(0x807F_1340u32), global_6);
    let global_7 = read_f32(platform::rel(0x807C_A08Cusize));
    let field_754 = read_f32(this + 0x754);
    write_f32(this + 0xEC, global_7);
    write_f32(this + 0x76C, field_754);
    result_11
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069AF10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069af10() {
}

/// Runs 25 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069AF20` (`d_basesNP`), 688 bytes.
pub unsafe fn step_through_80096240_8069af20(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2DC) as usize;
    let result_2 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result_3 = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result_3 == 0 {
        let object_5f8_2 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_4 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_4 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_5, this as u32);
    }
    let result_6 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_6 as u8);
    let global = read_u16(platform::rel(0x807F_139Ausize)) as i16 as u32;
    call3(0x8015_F4F0, (this + 0x104) as u32, 0, global);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_6 = read_u32(object_60_3 + 0x368) as usize;
    let result_8 = call1(method_6, this as u32);
    write_u32(stack + 0x2C, (result_8 as i16 as u32) ^ 0x8000_0000);
    let global_2 = read_f32(platform::rel(0x807F_13A4usize));
    write_u32(stack + 0x28, 0x4330_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A0B0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A0B0usize) + 4)));
    let local_30 = f64::from_bits((u64::from(read_u32(stack + 0x28)) << 32) | u64::from(read_u32(stack + 0x28 + 4)));
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x774) as u32, fsubs(local_30, global_3), global_2);
    call2(0x8016_F130, (this + 0x7C) as u32, (stack + 0x18) as u32);
    let local_20 = read_f32(stack + 0x18);
    let field_ac = read_f32(this + 0xAC);
    let local_28 = read_f32(stack + 0x20);
    let field_b4 = read_f32(this + 0xB4);
    let local_24 = read_f32(stack + 0x1C);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 8, fsubs(f64::from(local_28), f64::from(field_b4)));
    write_f32(stack + 4, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0xC, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 0x10, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0x14, fsubs(f64::from(local_28), f64::from(field_b4)));
    let method_call = platform::guest_fn!(0x8007_FCE0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x654) as u32, fsubs(f64::from(local_20), f64::from(field_ac)), local_24, fsubs(f64::from(local_28), f64::from(field_b4)));
    let local_18 = read_f32(stack + 0x10);
    let method_call = platform::guest_fn!(0x8007_FD10, fn(u32, f32) -> u32);
    method_call((this + 0x654) as u32, local_18);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    if field_b0_2 < field_76c {
        let global_4 = read_f32(platform::rel(0x807C_A0F4usize));
        let object_60_4 = read_u32(this + 0x60) as usize;
        let global_5 = read_f32(platform::rel(0x807F_1394usize));
        let method_7 = read_u32(object_60_4 + 0x2E0) as usize;
        let method_call = platform::guest_fn!(method_7, fn(u32, f32) -> u32);
        method_call(this as u32, (f64::from((f64::from(fsubs(f64::from(field_76c), f64::from(field_b0_2))) * f64::from(global_4)) as f32) * f64::from(global_5)) as f32);
    } else {
        let global_6 = read_f32(platform::rel(0x807C_A0F8usize));
        write_f32(this + 0xB4, global_6);
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_8 = read_u32(object_60_5 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_8, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x8082_B5ACu32), field_b0_2);
    }
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_9 = read_u32(object_60_6 + 0x33C) as usize;
    call1(method_9, this as u32);
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_7 + 0x340) as usize;
    call1(method_10, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_8 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_11, fn(u32) -> f32);
    let result_20 = method_call(this as u32);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_9 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_12, fn(u32) -> f32);
    let result_21 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_21, result_20);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_13 = read_u32(object_60_10 + 0x344) as usize;
    call1(method_13, this as u32);
    let object_60_11 = read_u32(this + 0x60) as usize;
    let method_14 = read_u32(object_60_11 + 0x374) as usize;
    let result_24 = call1(method_14, this as u32);
    let result_25 = call2(0x800A_4480, this as u32, result_24 as i16 as u32);
    result_25
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069B1D0` (`d_basesNP`), 20 bytes.
pub unsafe fn get_0_8069b1d0() -> f32 {
    let global = read_f32(platform::rel(0x807F_1348usize));
    -global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069B1F0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8069b1f0() -> f32 {
    let global = read_f32(platform::rel(0x807F_134Cusize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069B310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069b310() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069B740` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069b740() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069BE10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069be10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069C2B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069c2b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069C770` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069c770() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069CA70` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_virtual_8069ca70(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x378) as usize;
    call2(method, this as u32, 2);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x390) as usize;
    call1(method_2, this as u32);
    let global = read_f32(platform::rel(0x807C_A08Cusize));
    let global_2 = read_u16(platform::rel(0x807F_1356usize)) as i16 as u32;
    let global_3 = read_u16(platform::rel(0x807F_135Eusize)) as i16 as u32;
    write_f32(this + 0x11C, global);
    write_f32(this + 0x114, global);
    write_u16(this + 0x744, 0);
    write_f32(this + 0xEC, global);
    write_u32(this + 0xD7C, global_2);
    write_u32(this + 0xD80, global_3);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x3B4) as usize;
    let result_3 = call2(method_3, this as u32, global_2);
    let object_60_4 = read_u32(result_3.wrapping_add(0x60) as usize) as usize;
    let method_4 = read_u32(object_60_4 + 0xD4) as usize;
    let result_4 = call2(method_4, result_3, platform::rel(0x80C6_F570u32));
    let field_ac = read_f32(this + 0xAC);
    let field_750 = read_f32(this + 0x750);
    write_u32(this + 0x360, 1);
    let chosen: u32;
    if field_ac < field_750 {
        chosen = 0;
    } else {
        chosen = 1;
    }
    write_u8(this + 0x348, chosen as u8);
    result_4
}

/// Calls `0x800A5B50`.
///
/// # Original (untabled)
/// - Address: `0x8069CB50` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5b50_8069cb50(arg3: u32) -> u32 {
    let result = call1(0x800A_5B50, arg3);
    result
}

/// Returns 20.
///
/// # Original (untabled)
/// - Address: `0x8069D050` (`d_basesNP`), 8 bytes.
pub unsafe fn return_20_8069d050() -> u32 {
    0x14
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069D060` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8069d060() -> f32 {
    let global = read_f32(platform::rel(0x807C_A10Cusize));
    global
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x8069D070` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_8069d070() -> u32 {
    1
}

/// Runs 21 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069D080` (`d_basesNP`), 1804 bytes.
pub unsafe fn step_through_80600160_8069d080() -> u32 {
    // The original's frame of 0x160 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 86]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_A114usize));
    let global_2 = read_f32(platform::rel(0x807C_A118usize));
    let global_3 = read_f32(platform::rel(0x807C_A11Cusize));
    let global_4 = read_u32(0x8042_CF6C);
    write_u32(platform::rel(0x807F_131Cusize), global_4);
    write_f32(stack + 0x120, global);
    write_f32(stack + 0x124, global_2);
    write_f32(stack + 0x128, global_3);
    write_f32(platform::rel(0x807F_1328usize), global);
    write_f32(platform::rel(0x807F_132Cusize), global_2);
    write_f32(platform::rel(0x807F_1330usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x8069_D790u32), platform::rel(0x8082_B510u32), platform::rel(0x807F_1310u32), global_2, global);
    let global_5 = u32::from(read_u8(platform::rel(0x8082_B720usize)));
    let global_6 = read_u32(0x8042_CF84);
    write_u32(platform::rel(0x8082_B51Cusize), global_6);
    if (global_5 as i8 as u32) == 0 {
        let global_7 = read_f32(platform::rel(0x807C_A120usize));
        let global_8 = read_f32(platform::rel(0x807C_A0BCusize));
        write_f32(platform::rel(0x807F_13F0usize), global_7);
        write_f32(platform::rel(0x807F_13F4usize), global_8);
        write_u8(platform::rel(0x8082_B720usize), 1);
    }
    let global_9 = read_u32(platform::rel(0x807F_1808usize));
    let global_10 = read_f32(0x8042_C330);
    let global_11 = read_u32(platform::rel(0x807F_180Cusize));
    let global_12 = read_u32(platform::rel(0x807F_1810usize));
    let global_13 = read_u32(platform::rel(0x807F_1814usize));
    let global_14 = read_u32(platform::rel(0x807F_1818usize));
    let global_15 = read_u32(platform::rel(0x807F_181Cusize));
    let global_16 = read_u32(platform::rel(0x807F_1820usize));
    let global_17 = read_u32(platform::rel(0x807F_1824usize));
    let global_18 = read_u32(platform::rel(0x807F_1828usize));
    write_f32(platform::rel(0x807F_1410usize), global_10);
    write_f32(platform::rel(0x807F_1414usize), global_10);
    write_u32(stack + 0xFC, global_9);
    write_u32(stack + 0x100, global_11);
    write_u32(stack + 0x104, global_12);
    write_u32(stack + 0x108, global_13);
    write_u32(stack + 0x10C, global_14);
    write_u32(stack + 0x110, global_15);
    write_u32(stack + 0x114, global_16);
    write_u32(stack + 0x118, global_17);
    write_u32(stack + 0x11C, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x8069_D8A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x807F_1820u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_B52Cu32), platform::rel(0x807F_1928u32));
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x8082_B538usize), local_11c);
    write_u32(platform::rel(0x8082_B53Cusize), local_120);
    write_u32(platform::rel(0x8082_B540usize), local_124);
    write_u32(platform::rel(0x8082_B544usize), local_110);
    write_u32(platform::rel(0x8082_B548usize), local_114);
    write_u32(platform::rel(0x8082_B54Cusize), local_118);
    write_u32(platform::rel(0x8082_B550usize), local_104);
    write_u32(platform::rel(0x8082_B554usize), local_108);
    write_u32(platform::rel(0x8082_B558usize), local_10c);
    write_u32(platform::rel(0x8082_B52Cusize), platform::rel(0x807F_1A2Cu32));
    write_u32(platform::rel(0x8082_B55Cusize), result_2);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B52Cu32), platform::rel(0x8069_D810u32), platform::rel(0x8082_B520u32), local_108, local_104, local_118, local_114, local_110);
    let global_19 = read_u32(platform::rel(0x807F_182Cusize));
    let global_20 = read_u32(platform::rel(0x807F_1830usize));
    let global_21 = read_u32(platform::rel(0x807F_1834usize));
    let global_22 = read_u32(platform::rel(0x807F_1838usize));
    let global_23 = read_u32(platform::rel(0x807F_183Cusize));
    let global_24 = read_u32(platform::rel(0x807F_1840usize));
    let global_25 = read_u32(platform::rel(0x807F_1844usize));
    let global_26 = read_u32(platform::rel(0x807F_1848usize));
    let global_27 = read_u32(platform::rel(0x807F_184Cusize));
    write_u32(stack + 0xD8, global_19);
    write_u32(stack + 0xDC, global_20);
    write_u32(stack + 0xE0, global_21);
    write_u32(stack + 0xE4, global_22);
    write_u32(stack + 0xE8, global_23);
    write_u32(stack + 0xEC, global_24);
    write_u32(stack + 0xF0, global_25);
    write_u32(stack + 0xF4, global_26);
    write_u32(stack + 0xF8, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x8069_D890usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x807F_1844u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_B56Cu32), platform::rel(0x807F_1948u32));
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x8082_B578usize), local_f8);
    write_u32(platform::rel(0x8082_B57Cusize), local_fc);
    write_u32(platform::rel(0x8082_B580usize), local_100);
    write_u32(platform::rel(0x8082_B584usize), local_ec);
    write_u32(platform::rel(0x8082_B588usize), local_f0);
    write_u32(platform::rel(0x8082_B58Cusize), local_f4);
    write_u32(platform::rel(0x8082_B590usize), local_e0);
    write_u32(platform::rel(0x8082_B594usize), local_e4);
    write_u32(platform::rel(0x8082_B598usize), local_e8);
    write_u32(platform::rel(0x8082_B56Cusize), platform::rel(0x807F_1A2Cu32));
    write_u32(platform::rel(0x8082_B59Cusize), result_5);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B56Cu32), platform::rel(0x8069_D810u32), platform::rel(0x8082_B560u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_28 = read_u32(platform::rel(0x807F_1850usize));
    let global_29 = read_u32(platform::rel(0x807F_1854usize));
    let global_30 = read_u32(platform::rel(0x807F_1858usize));
    let global_31 = read_u32(platform::rel(0x807F_185Cusize));
    let global_32 = read_u32(platform::rel(0x807F_1860usize));
    let global_33 = read_u32(platform::rel(0x807F_1864usize));
    let global_34 = read_u32(platform::rel(0x807F_1868usize));
    let global_35 = read_u32(platform::rel(0x807F_186Cusize));
    let global_36 = read_u32(platform::rel(0x807F_1870usize));
    write_u32(stack + 0xB4, global_28);
    write_u32(stack + 0xB8, global_29);
    write_u32(stack + 0xBC, global_30);
    write_u32(stack + 0xC0, global_31);
    write_u32(stack + 0xC4, global_32);
    write_u32(stack + 0xC8, global_33);
    write_u32(stack + 0xCC, global_34);
    write_u32(stack + 0xD0, global_35);
    write_u32(stack + 0xD4, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x8069_D880usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x807F_1868u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_B5ACu32), platform::rel(0x807F_1968u32));
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x8082_B5B8usize), local_d4);
    write_u32(platform::rel(0x8082_B5BCusize), local_d8);
    write_u32(platform::rel(0x8082_B5C0usize), local_dc);
    write_u32(platform::rel(0x8082_B5C4usize), local_c8);
    write_u32(platform::rel(0x8082_B5C8usize), local_cc);
    write_u32(platform::rel(0x8082_B5CCusize), local_d0);
    write_u32(platform::rel(0x8082_B5D0usize), local_bc);
    write_u32(platform::rel(0x8082_B5D4usize), local_c0);
    write_u32(platform::rel(0x8082_B5D8usize), local_c4);
    write_u32(platform::rel(0x8082_B5ACusize), platform::rel(0x807F_1A2Cu32));
    write_u32(platform::rel(0x8082_B5DCusize), result_8);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B5ACu32), platform::rel(0x8069_D810u32), platform::rel(0x8082_B5A0u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_37 = read_u32(platform::rel(0x807F_1874usize));
    let global_38 = read_u32(platform::rel(0x807F_1878usize));
    let global_39 = read_u32(platform::rel(0x807F_187Cusize));
    let global_40 = read_u32(platform::rel(0x807F_1880usize));
    let global_41 = read_u32(platform::rel(0x807F_1884usize));
    let global_42 = read_u32(platform::rel(0x807F_1888usize));
    let global_43 = read_u32(platform::rel(0x807F_188Cusize));
    let global_44 = read_u32(platform::rel(0x807F_1890usize));
    let global_45 = read_u32(platform::rel(0x807F_1894usize));
    write_u32(stack + 0x90, global_37);
    write_u32(stack + 0x94, global_38);
    write_u32(stack + 0x98, global_39);
    write_u32(stack + 0x9C, global_40);
    write_u32(stack + 0xA0, global_41);
    write_u32(stack + 0xA4, global_42);
    write_u32(stack + 0xA8, global_43);
    write_u32(stack + 0xAC, global_44);
    write_u32(stack + 0xB0, global_45);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B5F0u32), platform::rel(0x807F_1984u32), platform::rel(0x807F_188Cu32), global_44, global_43, global_42, global_41, global_40);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_B5F0usize), platform::rel(0x807F_1A60u32));
    write_u32(platform::rel(0x8082_B5FCusize), local_b0);
    write_u32(platform::rel(0x8082_B600usize), local_b4);
    write_u32(platform::rel(0x8082_B604usize), local_b8);
    write_u32(platform::rel(0x8082_B608usize), local_a4);
    write_u32(platform::rel(0x8082_B60Cusize), local_a8);
    write_u32(platform::rel(0x8082_B610usize), local_ac);
    write_u32(platform::rel(0x8082_B614usize), local_98);
    write_u32(platform::rel(0x8082_B618usize), local_9c);
    write_u32(platform::rel(0x8082_B61Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B5F0u32), platform::rel(0x8069_D7B0u32), platform::rel(0x8082_B5E0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_46 = read_u32(platform::rel(0x807F_1898usize));
    let global_47 = read_u32(platform::rel(0x807F_189Cusize));
    let global_48 = read_u32(platform::rel(0x807F_18A0usize));
    let global_49 = read_u32(platform::rel(0x807F_18A4usize));
    let global_50 = read_u32(platform::rel(0x807F_18A8usize));
    let global_51 = read_u32(platform::rel(0x807F_18ACusize));
    let global_52 = read_u32(platform::rel(0x807F_18B0usize));
    let global_53 = read_u32(platform::rel(0x807F_18B4usize));
    let global_54 = read_u32(platform::rel(0x807F_18B8usize));
    write_u32(stack + 0x6C, global_46);
    write_u32(stack + 0x70, global_47);
    write_u32(stack + 0x74, global_48);
    write_u32(stack + 0x78, global_49);
    write_u32(stack + 0x7C, global_50);
    write_u32(stack + 0x80, global_51);
    write_u32(stack + 0x84, global_52);
    write_u32(stack + 0x88, global_53);
    write_u32(stack + 0x8C, global_54);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B630u32), platform::rel(0x807F_19A8u32), platform::rel(0x807F_18B0u32), global_53, global_52, global_51, global_50, global_49);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_B630usize), platform::rel(0x807F_1A60u32));
    write_u32(platform::rel(0x8082_B63Cusize), local_8c);
    write_u32(platform::rel(0x8082_B640usize), local_90);
    write_u32(platform::rel(0x8082_B644usize), local_94);
    write_u32(platform::rel(0x8082_B648usize), local_80);
    write_u32(platform::rel(0x8082_B64Cusize), local_84);
    write_u32(platform::rel(0x8082_B650usize), local_88);
    write_u32(platform::rel(0x8082_B654usize), local_74);
    write_u32(platform::rel(0x8082_B658usize), local_78);
    write_u32(platform::rel(0x8082_B65Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B630u32), platform::rel(0x8069_D7B0u32), platform::rel(0x8082_B620u32), local_78, local_74, local_88, local_84, local_80);
    let global_55 = read_u32(platform::rel(0x807F_18BCusize));
    let global_56 = read_u32(platform::rel(0x807F_18C0usize));
    let global_57 = read_u32(platform::rel(0x807F_18C4usize));
    let global_58 = read_u32(platform::rel(0x807F_18C8usize));
    let global_59 = read_u32(platform::rel(0x807F_18CCusize));
    let global_60 = read_u32(platform::rel(0x807F_18D0usize));
    let global_61 = read_u32(platform::rel(0x807F_18D4usize));
    let global_62 = read_u32(platform::rel(0x807F_18D8usize));
    let global_63 = read_u32(platform::rel(0x807F_18DCusize));
    write_u32(stack + 0x48, global_55);
    write_u32(stack + 0x4C, global_56);
    write_u32(stack + 0x50, global_57);
    write_u32(stack + 0x54, global_58);
    write_u32(stack + 0x58, global_59);
    write_u32(stack + 0x5C, global_60);
    write_u32(stack + 0x60, global_61);
    write_u32(stack + 0x64, global_62);
    write_u32(stack + 0x68, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x8069_D870usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x807F_18D4u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x8082_B66Cu32), platform::rel(0x807F_19C8u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_B678usize), local_68);
    write_u32(platform::rel(0x8082_B67Cusize), local_6c);
    write_u32(platform::rel(0x8082_B680usize), local_70);
    write_u32(platform::rel(0x8082_B684usize), local_5c);
    write_u32(platform::rel(0x8082_B688usize), local_60);
    write_u32(platform::rel(0x8082_B68Cusize), local_64);
    write_u32(platform::rel(0x8082_B690usize), local_50);
    write_u32(platform::rel(0x8082_B694usize), local_54);
    write_u32(platform::rel(0x8082_B698usize), local_58);
    write_u32(platform::rel(0x8082_B66Cusize), platform::rel(0x807F_1A2Cu32));
    write_u32(platform::rel(0x8082_B69Cusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B66Cu32), platform::rel(0x8069_D810u32), platform::rel(0x8082_B660u32), local_54, local_50, local_64, local_60, local_5c);
    let global_64 = read_u32(platform::rel(0x807F_18E0usize));
    let global_65 = read_u32(platform::rel(0x807F_18E4usize));
    let global_66 = read_u32(platform::rel(0x807F_18E8usize));
    let global_67 = read_u32(platform::rel(0x807F_18ECusize));
    let global_68 = read_u32(platform::rel(0x807F_18F0usize));
    let global_69 = read_u32(platform::rel(0x807F_18F4usize));
    let global_70 = read_u32(platform::rel(0x807F_18F8usize));
    let global_71 = read_u32(platform::rel(0x807F_18FCusize));
    let global_72 = read_u32(platform::rel(0x807F_1900usize));
    write_u32(stack + 0x24, global_64);
    write_u32(stack + 0x28, global_65);
    write_u32(stack + 0x2C, global_66);
    write_u32(stack + 0x30, global_67);
    write_u32(stack + 0x34, global_68);
    write_u32(stack + 0x38, global_69);
    write_u32(stack + 0x3C, global_70);
    write_u32(stack + 0x40, global_71);
    write_u32(stack + 0x44, global_72);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B6B0u32), platform::rel(0x807F_19E8u32), platform::rel(0x807F_18F8u32), global_71, global_70, global_69, global_68, global_67);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_B6B0usize), platform::rel(0x807F_1A60u32));
    write_u32(platform::rel(0x8082_B6BCusize), local_44);
    write_u32(platform::rel(0x8082_B6C0usize), local_48);
    write_u32(platform::rel(0x8082_B6C4usize), local_4c);
    write_u32(platform::rel(0x8082_B6C8usize), local_38);
    write_u32(platform::rel(0x8082_B6CCusize), local_3c);
    write_u32(platform::rel(0x8082_B6D0usize), local_40);
    write_u32(platform::rel(0x8082_B6D4usize), local_2c);
    write_u32(platform::rel(0x8082_B6D8usize), local_30);
    write_u32(platform::rel(0x8082_B6DCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B6B0u32), platform::rel(0x8069_D7B0u32), platform::rel(0x8082_B6A0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_73 = read_u32(platform::rel(0x807F_1904usize));
    let global_74 = read_u32(platform::rel(0x807F_1908usize));
    let global_75 = read_u32(platform::rel(0x807F_190Cusize));
    let global_76 = read_u32(platform::rel(0x807F_1910usize));
    let global_77 = read_u32(platform::rel(0x807F_1914usize));
    let global_78 = read_u32(platform::rel(0x807F_1918usize));
    let global_79 = read_u32(platform::rel(0x807F_191Cusize));
    let global_80 = read_u32(platform::rel(0x807F_1920usize));
    let global_81 = read_u32(platform::rel(0x807F_1924usize));
    write_u32(stack, global_73);
    write_u32(stack + 4, global_74);
    write_u32(stack + 8, global_75);
    write_u32(stack + 0xC, global_76);
    write_u32(stack + 0x10, global_77);
    write_u32(stack + 0x14, global_78);
    write_u32(stack + 0x18, global_79);
    write_u32(stack + 0x1C, global_80);
    write_u32(stack + 0x20, global_81);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B6F0u32), platform::rel(0x807F_1A08u32), platform::rel(0x807F_191Cu32), global_80, global_79, global_78, global_77, global_76);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B6F0usize), platform::rel(0x807F_1A60u32));
    write_u32(platform::rel(0x8082_B6FCusize), local_20);
    write_u32(platform::rel(0x8082_B700usize), local_24);
    write_u32(platform::rel(0x8082_B704usize), local_28);
    write_u32(platform::rel(0x8082_B708usize), local_14);
    write_u32(platform::rel(0x8082_B70Cusize), local_18);
    write_u32(platform::rel(0x8082_B710usize), local_1c);
    write_u32(platform::rel(0x8082_B714usize), local_8);
    write_u32(platform::rel(0x8082_B718usize), local_c);
    write_u32(platform::rel(0x8082_B71Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_21 = method_call(platform::rel(0x8082_B6F0u32), platform::rel(0x8069_D7B0u32), platform::rel(0x8082_B6E0u32), local_c, local_8, local_1c, local_18, local_14);
    result_21
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x8069D790` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_8069d790() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807F_1310u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069D8B0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_8069d990_8069d8b0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x8069_D990usize), field_30);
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
/// - Address: `0x8069DB00` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_8069db00(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x8069DC30` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_8069dc30(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069DF30` (`d_basesNP`), 568 bytes.
pub unsafe fn step_through_800a3430_8069df30(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_3430, this as u32);
    let field_ac = read_f32(this + 0xAC);
    let global = read_f32(platform::rel(0x807C_A200usize));
    let global_2 = read_f32(platform::rel(0x807C_A19Cusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x750, field_ac);
    write_f32(this + 0x754, field_b0);
    write_f32(this + 0x758, field_b4);
    write_f32(this + 0x768, field_ac);
    write_f32(this + 0x76C, field_b0);
    write_f32(this + 0x770, field_b4);
    write_f32(this + 0x77C, fsubs(f64::from(field_ac), f64::from((f64::from(global) * f64::from(global_2)) as f32)));
    write_f32(this + 0x778, fadds(f64::from(field_ac), f64::from((f64::from(global) * f64::from(global_2)) as f32)));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x314) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, f32, f32, f32, f32) -> f32);
    let result_2 = method_call(this as u32, platform::rel(0x807C_A160u32), fsubs(f64::from(field_ac), f64::from((f64::from(global) * f64::from(global_2)) as f32)), field_b4, field_b0, field_ac);
    let global_3 = read_f32(platform::rel(0x807C_A204usize));
    let field_38f = u32::from(read_u8(this + 0x38F));
    let global_4 = read_f32(platform::rel(0x807C_A1FCusize));
    let method_call = platform::guest_fn!(0x8007_FB80, fn(u32, u32, u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x654) as u32, this as u32, 0, 0, 0, 1, field_38f, global_4, global_4, (f64::from(global_3) * f64::from(result_2)) as f32);
    call1(0x8007_F900, (this + 0x654) as u32);
    write_u32(this + 0xD4C, 0);
    write_u32(this + 0xD50, 0);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_5 = method_call(this as u32);
    write_u32(this + 0xD58, 0);
    write_u32(stack + 4, fctiwz(result_5));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0xD5C, 0);
    write_u32(this + 0xD54, local_c << 12);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_3, fn(u32) -> f32);
    let result_6 = method_call(this as u32);
    write_u32(this + 0xD64, 0);
    write_u32(stack + 0xC, fctiwz(result_6));
    let local_14 = read_u32(stack + 0xC);
    write_u32(this + 0xD60, (0u32.wrapping_sub(local_14) << 12).wrapping_add(0x3000));
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32, u32) -> f32);
    let result_7 = method_call(this as u32, 0u32.wrapping_sub(local_14) << 12);
    write_u32(this + 0xD6C, 0);
    write_u32(stack + 0x14, fctiwz(result_7));
    let local_1c = read_u32(stack + 0x14);
    write_u32(this + 0xD68, local_1c << 12);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0xD58) as u32, (this + 0xD4C) as u32, (this + 0xD64) as u32);
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_5 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_5, fn(u32) -> f32);
    let result_9 = method_call(this as u32);
    write_f32(platform::rel(0x807F_1AACusize), result_9);
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_6 = read_u32(object_60_6 + 0x314) as usize;
    let method_call = platform::guest_fn!(method_6, fn(u32) -> f32);
    let result_10 = method_call(this as u32);
    write_f32(platform::rel(0x807F_1AB0usize), result_10);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807F_1AA4u32));
    write_u8(this + 0x1E6, 1);
    call1(0x8008_C330, (this + 0x148) as u32);
    write_u32(this + 0xD78, 0);
    write_u32(this + 0xD7C, 1);
    write_u8(this + 0x348, 1);
    write_u16(this + 0xD86, 0);
    write_u32(this + 0xD88, 0x3C);
    write_u32(this + 0xD8C, 0x28);
    let result_13 = call3(0x8009_6240, this as u32, (this + 0xAC) as u32, 0x3C);
    write_u32(this + 0xD90, result_13);
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60_7 + 0x370) as usize;
    let result_14 = call1(method_7, this as u32);
    write_u16(this + 0x102, result_14 as u16);
    let result_15 = call1(platform::rel(0x8069_E6C0usize), this as u32);
    write_u32(this + 0xD94, result_15);
    1
}

/// Calls `0x8007FDA0`.
///
/// # Original (untabled)
/// - Address: `0x8069E170` (`d_basesNP`), 28 bytes.
pub unsafe fn call_8007fda0_8069e170(this: usize) -> u32 {
    let field_d78 = read_u32(this + 0xD78);
    if (field_d78 as i32) > 0 {
        write_u32(this + 0xD78, field_d78.wrapping_sub(1));
    }
    let result = call2(0x8007_FDA0, (this + 0x654) as u32, field_d78);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069E190` (`d_basesNP`), 248 bytes.
pub unsafe fn step_through_801c0bd0_8069e190(this: usize) -> u32 {
    // The original's frame of 0x80 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 30]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 8, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 8) as u32);
    let field_774 = read_f32(this + 0x774);
    let global = read_f32(platform::rel(0x807C_A1FCusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x40) as u32, global, field_774, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x40) as u32, (this + 0x7C) as u32);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack + 4, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 4) as u32);
    let field_774_2 = read_f32(this + 0x774);
    let global_2 = read_f32(platform::rel(0x807C_A1FCusize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x10) as u32, global_2, -field_774_2, global_2);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x10) as u32, (this + 0x7C) as u32);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    let global_3 = read_f32(platform::rel(0x807C_A164usize));
    let method_call = platform::guest_fn!(0x8016_A130, fn(u32, u32, f32, f32, f32) -> u32);
    let result_10 = method_call((this + 0x544) as u32, platform::rel(0x807C_A160u32), global_3, global_3, global_3);
    result_10
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x8069E290` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_8069e290(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0x654));
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069E2C0` (`d_basesNP`), 164 bytes.
pub unsafe fn step_through_8023a200_8069e2c0(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A200, (this + 0x540) as u32, platform::rel(0x807F_1AF4u32));
    write_u32(this + 0x5E8, result);
    write_u32(stack, result);
    call5(0x8016_6BD0, (this + 0x5EC) as u32, (this + 0x544) as u32, stack as u32, 0, 1);
    write_u32(stack + 0xC, arg4 ^ 0x8000_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A208usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A208usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5EC) as u32, 0, fsubs(local_10, global));
    let global_2 = read_f32(platform::rel(0x807C_A1FCusize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    let result_4 = method_call((this + 0x5EC) as u32, 0, global_2);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069E590` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_800a4930_8069e590(this: usize) -> u32 {
    call1(0x800A_4930, this as u32);
    let result_2 = call1(platform::rel(0x8069_E370usize), this as u32);
    let field_d7c = read_u32(this + 0xD7C);
    let chosen: u32;
    if (result_2 as i32) < (field_d7c as i32) {
        let field_d94 = read_u32(this + 0xD94);
        if (field_d94 as i32) > 0 {
            write_u32(this + 0xD94, field_d94.wrapping_sub(1));
        }
        chosen = field_d94;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x8069E740` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_8069e740() -> f32 {
    let global = read_f32(platform::rel(0x807C_A218usize));
    let global_2 = read_f32(platform::rel(0x807C_A164usize));
    (f64::from(global) * f64::from(global_2)) as f32
}

/// Calls the virtual method in slot `+0x2DC`.
///
/// # Original (untabled)
/// - Address: `0x8069E760` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_2dc_8069e760(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069E770` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_800a4740_8069e770(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x35C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32) -> f32);
    let result = method_call(this as u32);
    let field_0 = read_f32(arg4);
    write_f32(this + 0xE8, (f64::from(field_0) / f64::from(result)) as f32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x35C) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32) -> f32);
    let result_2 = method_call(this as u32);
    let field_4 = read_f32(arg4 + 4);
    write_f32(this + 0xEC, (f64::from(field_4) / f64::from(result_2)) as f32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x2DC) as usize;
    let result_3 = call1(method_3, this as u32);
    let object_5f8 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_4 = read_u32(vtable + 0xC) as usize;
    let result_4 = call1(method_4, object_5f8 as u32);
    let chosen: u32;
    if result_4 == 0 {
        let object_5f8_2 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_5 = read_u32(vtable_2 + 0x10) as usize;
        let result_5 = call1(method_5, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_5 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_4 + 0x37C) as usize;
        call1(method_6, this as u32);
    }
    let result_7 = call1(0x800A_4740, this as u32);
    write_u8(this + 0xD28, 1);
    result_7
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069E870` (`d_basesNP`), 12 bytes.
pub unsafe fn get_0_8069e870() -> f32 {
    let global = read_f32(platform::rel(0x807C_A21Cusize));
    global
}

/// Calls `0x800A55C0`.
///
/// # Original (untabled)
/// - Address: `0x8069EB50` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800a55c0_8069eb50(this: usize) -> u32 {
    let result = call1(0x800A_55C0, this as u32);
    write_u16(this + 0x102, 0);
    result
}

/// Calls `0x800A5610`.
///
/// # Original (untabled)
/// - Address: `0x8069EB90` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5610_8069eb90(arg3: u32) -> u32 {
    let result = call1(0x800A_5610, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069EBA0` (`d_basesNP`), 140 bytes.
pub unsafe fn step_through_8016f130_8069eba0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8016_F130, (this + 0x7C) as u32, (stack + 0x18) as u32);
    let local_20 = read_f32(stack + 0x18);
    let field_ac = read_f32(this + 0xAC);
    let local_28 = read_f32(stack + 0x20);
    let field_b4 = read_f32(this + 0xB4);
    let local_24 = read_f32(stack + 0x1C);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 8, fsubs(f64::from(local_28), f64::from(field_b4)));
    write_f32(stack + 4, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0xC, fsubs(f64::from(local_20), f64::from(field_ac)));
    write_f32(stack + 0x10, fsubs(f64::from(local_24), f64::from(field_b0)));
    write_f32(stack + 0x14, fsubs(f64::from(local_28), f64::from(field_b4)));
    let method_call = platform::guest_fn!(0x8007_FCE0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x654) as u32, fsubs(f64::from(local_20), f64::from(field_ac)), local_24, fsubs(f64::from(local_28), f64::from(field_b4)));
    let local_18 = read_f32(stack + 0x10);
    let method_call = platform::guest_fn!(0x8007_FD10, fn(u32, f32) -> u32);
    method_call((this + 0x654) as u32, local_18);
    let result_4 = call1(0x800A_5620, this as u32);
    result_4
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069EC30` (`d_basesNP`), 340 bytes.
pub unsafe fn step_through_800a5670_8069ec30(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_5670, this as u32);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_1B04u32));
    write_u32(stack, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
    let global = read_f32(platform::rel(0x807C_A1FCusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A21Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x807C_A228usize));
    write_f32(stack + 0x24, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A22Cusize));
    write_f32(stack + 0x28, global_3);
    write_f32(stack + 0x2C, global_3);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack + 0x18, field_ac);
    write_f32(stack + 0x1C, field_b0);
    write_f32(stack + 0x20, global_4);
    let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x807F_1B0Cu32), 0, (stack + 0x18) as u32, 0, (stack + 0x24) as u32, field_b0, field_ac);
    let global_5 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_5, 0x5A9, (stack + 0x10) as u32, 0);
    let global_6 = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, (stack + 8) as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global_6, 0x5AA, (stack + 8) as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let global_7 = read_f32(platform::rel(0x807C_A178usize));
    let method = read_u32(object_60 + 0x2E0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result_11 = method_call(this as u32, global_7);
    let field_754 = read_f32(this + 0x754);
    let global_8 = read_f32(platform::rel(0x807C_A1A0usize));
    let global_9 = read_f32(platform::rel(0x807C_A1FCusize));
    write_f32(this + 0xEC, global_9);
    write_f32(this + 0x76C, fadds(f64::from(field_754), f64::from(global_8)));
    result_11
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069ED90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069ed90() {
}

/// Runs 25 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069EDA0` (`d_basesNP`), 688 bytes.
pub unsafe fn step_through_80166280_8069eda0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    call2(0x8016_6280, (this + 0x5BC) as u32, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2DC) as usize;
    let result_3 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result_4 = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result_4 == 0 {
        let object_5f8_2 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_5 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_5 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_5, this as u32);
    }
    let result_7 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let field_b0 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    write_u8(this + 0x348, result_7 as u8);
    if field_b0 < field_76c {
        let global = read_f32(platform::rel(0x807C_A230usize));
        let object_60_3 = read_u32(this + 0x60) as usize;
        let global_2 = read_f32(platform::rel(0x807C_A234usize));
        let method_6 = read_u32(object_60_3 + 0x2E0) as usize;
        let method_call = platform::guest_fn!(method_6, fn(u32, f32, f32) -> u32);
        method_call(this as u32, (f64::from(global_2) * f64::from((f64::from(fsubs(f64::from(field_76c), f64::from(field_b0))) * f64::from(global)) as f32)) as f32, fsubs(f64::from(field_76c), f64::from(field_b0)));
    } else {
        let global_3 = read_f32(platform::rel(0x807C_A238usize));
        write_f32(this + 0xB4, global_3);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_7 = read_u32(object_60_4 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_7, fn(u32, u32, f32) -> u32);
        method_call(this as u32, platform::rel(0x8082_B734u32), field_b0);
    }
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack, 0x4330_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A208usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A208usize) + 4)));
    write_u32(stack + 4, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = read_f32(platform::rel(0x807C_A23Cusize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_6 = read_f32(platform::rel(0x807C_A240usize));
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x740) as u32, field_7fbd3e60, (f64::from(global_5) * f64::from(fsubs(local_8, global_4))) as f32, global_6, global_4 as f32);
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_8 = read_u32(object_60_5 + 0x33C) as usize;
    call1(method_8, this as u32);
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_9 = read_u32(object_60_6 + 0x340) as usize;
    call1(method_9, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_7 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_10, fn(u32) -> f32);
    let result_16 = method_call(this as u32);
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_8 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_11, fn(u32) -> f32);
    let result_17 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_17, result_16);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_9 + 0x344) as usize;
    call1(method_12, this as u32);
    let result_20 = call1(0x8007_2BC0, (this + 0x1EC) as u32);
    if result_20 != 0 {
        let object_60_10 = read_u32(this + 0x60) as usize;
        let method_13 = read_u32(object_60_10 + 0xD4) as usize;
        call2(method_13, this as u32, platform::rel(0x8082_B734u32));
    }
    let result_22 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    if result_22 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global_7 = read_f32(platform::rel(0x807C_A1FCusize));
        if field_ec > global_7 {
            write_f32(this + 0xEC, global_7);
        }
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    let object_60_11 = read_u32(this + 0x60) as usize;
    let method_14 = read_u32(object_60_11 + 0x374) as usize;
    let result_24 = call1(method_14, this as u32);
    let result_25 = call2(0x800A_4480, this as u32, result_24 as i16 as u32);
    result_25
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069F050` (`d_basesNP`), 20 bytes.
pub unsafe fn get_0_8069f050() -> f32 {
    let global = read_f32(platform::rel(0x807C_A16Cusize));
    -global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069F070` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8069f070() -> f32 {
    let global = read_f32(platform::rel(0x807C_A170usize));
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069F170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069f170() {
}

/// Runs 34 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x8069F180` (`d_basesNP`), 960 bytes.
pub unsafe fn step_through_800a4d70_8069f180(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2DC) as usize;
    let result_2 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result_3 = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result_3 == 0 {
        let object_5f8_2 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_4 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_4 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_5, this as u32);
    }
    let field_502 = u32::from(read_u16(this + 0x502));
    if field_502 == 0 {
        call1(0x800A_4D70, this as u32);
        let field_d10 = read_u32(this + 0xD10);
        if (field_d10 as i32) >= 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_3 + 0x2DC) as usize;
            let result_7 = call1(method_6, this as u32);
            write_u32(result_7.wrapping_add(0x7A4) as usize, field_d10);
        }
        write_u16(this + 0x502, 0x14);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    if field_b0 < field_76c {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_A194usize));
        if field_ec < global {
            let field_748 = read_u32(this + 0x748);
            if field_748 == 0 {
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method_7 = read_u32(object_60_4 + 0x398) as usize;
                let method_call = platform::guest_fn!(method_7, fn(u32, f32) -> u32);
                method_call(this as u32, field_ec);
                let object_60_5 = read_u32(this + 0x60) as usize;
                let method_8 = read_u32(object_60_5 + 0x2E0) as usize;
                call1(method_8, this as u32);
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_9 = read_u32(object_60_6 + 0x39C) as usize;
                let result_10 = call1(method_9, this as u32);
                write_u32(this + 0x748, result_10 as i16 as u32);
            }
        }
    }
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_7 + 0x2E4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_A188usize));
    let global_3 = read_f32(platform::rel(0x807C_A190usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let method_call = platform::guest_fn!(method_10, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_348, global_2, global_3);
    let field_d78 = read_u32(this + 0xD78);
    if field_d78 == 0 {
        call1(platform::rel(0x8069_E880usize), this as u32);
        write_u32(this + 0xD78, 1);
    }
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_8 + 0x33C) as usize;
    call1(method_11, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x8069_EAE0usize), this as u32);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_9 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_12, fn(u32) -> f32);
    let result_18 = method_call(this as u32);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_13 = read_u32(object_60_10 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_13, fn(u32) -> f32);
    let result_19 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_19, result_18);
    let object_60_11 = read_u32(this + 0x60) as usize;
    let method_14 = read_u32(object_60_11 + 0x344) as usize;
    call1(method_14, this as u32);
    let result_22 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    if result_22 != 0 {
        let field_ec_2 = read_f32(this + 0xEC);
        let global_4 = read_f32(platform::rel(0x807C_A1FCusize));
        if field_ec_2 > global_4 {
            write_f32(this + 0xEC, global_4);
        }
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    let object_60_12 = read_u32(this + 0x60) as usize;
    let method_15 = read_u32(object_60_12 + 0x374) as usize;
    let result_24 = call1(method_15, this as u32);
    call2(0x800A_4480, this as u32, result_24 as i16 as u32);
    let result_26 = call1(platform::rel(0x8069_E3D0usize), this as u32);
    let chosen_3: u32;
    if result_26 != 0 {
        let object_60_13 = read_u32(this + 0x60) as usize;
        let method_16 = read_u32(object_60_13 + 0x2DC) as usize;
        let result_27 = call1(method_16, this as u32);
        let object_5f8_3 = read_u32(result_27.wrapping_add(0x5F8) as usize) as usize;
        let vtable_3 = read_u32(object_5f8_3) as usize;
        let method_17 = read_u32(vtable_3 + 0xC) as usize;
        let result_28 = call1(method_17, object_5f8_3 as u32);
        let chosen_4: u32;
        if result_28 == 0 {
            let object_5f8_4 = read_u32(result_27.wrapping_add(0x5F8) as usize) as usize;
            let vtable_4 = read_u32(object_5f8_4) as usize;
            let method_18 = read_u32(vtable_4 + 0x10) as usize;
            let result_29 = call1(method_18, object_5f8_4 as u32);
            let chosen_5: u32;
            if result_29 == 0 {
                chosen_5 = 0;
            } else {
                chosen_5 = 1;
            }
            chosen_4 = chosen_5;
        } else {
            chosen_4 = 1;
        }
        if chosen_4 != 0 {
            let object_60_14 = read_u32(this + 0x60) as usize;
            let method_19 = read_u32(object_60_14 + 0xD4) as usize;
            let result_30 = call2(method_19, this as u32, platform::rel(0x8082_B7F8u32));
            return result_30;
        }
        let object_60_15 = read_u32(this + 0x60) as usize;
        let method_20 = read_u32(object_60_15 + 0xD4) as usize;
        let result_31 = call2(method_20, this as u32, platform::rel(0x8082_B838u32));
        chosen_3 = result_31;
    } else {
        let object_60_16 = read_u32(this + 0x60) as usize;
        let method_21 = read_u32(object_60_16 + 0x2DC) as usize;
        let result_32 = call1(method_21, this as u32);
        let object_5f8_5 = read_u32(result_32.wrapping_add(0x5F8) as usize) as usize;
        let vtable_5 = read_u32(object_5f8_5) as usize;
        let method_22 = read_u32(vtable_5 + 0xC) as usize;
        let result_33 = call1(method_22, object_5f8_5 as u32);
        let chosen_6: u32;
        if result_33 == 0 {
            let field_d20 = read_u32(this + 0xD20);
            let chosen_7: u32;
            if (field_d20 as i32) < 0 {
                let object_60_17 = read_u32(this + 0x60) as usize;
                let method_23 = read_u32(object_60_17 + 0xD4) as usize;
                let result_34 = call2(method_23, this as u32, platform::rel(0x8082_B8F4u32));
                chosen_7 = result_34;
            } else {
                write_u32(this + 0xD20, field_d20.wrapping_sub(1));
                chosen_7 = field_d20;
            }
            chosen_6 = chosen_7;
        } else {
            chosen_6 = result_33;
        }
        chosen_3 = chosen_6;
    }
    chosen_3
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x8069F540` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_8069f540() -> f32 {
    let global = read_f32(platform::rel(0x807C_A184usize));
    global
}

/// Returns 20.
///
/// # Original (untabled)
/// - Address: `0x8069F550` (`d_basesNP`), 8 bytes.
pub unsafe fn return_20_8069f550() -> u32 {
    0x14
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x8069F630` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_8069f630() {
}

/// Returns 512.
///
/// # Original (untabled)
/// - Address: `0x8069F9C0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_512_8069f9c0() -> u32 {
    0x200
}

/// Calls `0x80166110`.
///
/// # Original (untabled)
/// - Address: `0x8069FAA0` (`d_basesNP`), 12 bytes.
pub unsafe fn forward_to_80166110_8069faa0(arg3: u32) -> u32 {
    let result = call2(0x8016_6110, arg3.wrapping_add(0x5BC), 0);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A0090` (`d_basesNP`), 388 bytes.
pub unsafe fn step_through_800a59d0_806a0090(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_59D0, this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x378) as usize;
    call2(method, this as u32, 2);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2DC) as usize;
    let result_3 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_3.wrapping_add(0x5F8) as usize) as usize;
    let field_4 = read_u32(object_5f8 + 4);
    if (field_4 as i32) > 0 {
        let result_4 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_1AFCu32));
        write_u32(stack, result_4);
        call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, stack as u32, 1);
        let global = read_f32(platform::rel(0x807C_A240usize));
        let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
        method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
        let global_2 = read_f32(platform::rel(0x807C_A21Cusize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        method_call((this + 0x584) as u32, global_2);
    }
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x390) as usize;
    call1(method_3, this as u32);
    let field_750 = read_f32(this + 0x750);
    let field_ac = read_f32(this + 0xAC);
    let global_3 = read_f32(platform::rel(0x807C_A1FCusize));
    write_f32(this + 0x11C, global_3);
    write_f32(this + 0x114, global_3);
    write_u16(this + 0x744, 0);
    write_f32(this + 0xEC, global_3);
    write_u32(this + 0xD88, 0x3C);
    write_u32(this + 0xD8C, 0x28);
    write_u32(this + 0x360, 1);
    let chosen: u32;
    if field_750 < field_ac {
        chosen = 1;
    } else {
        chosen = 0;
    }
    let field_7fbd3e60 = u32::from(read_u8(chosen.wrapping_sub(0x7FBD_3E60) as usize));
    write_u32(stack + 8, 0x4330_0000);
    let global_4 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A208usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A208usize) + 4)));
    write_u32(stack + 0xC, (field_7fbd3e60 as i8 as u32) ^ 0x8000_0000);
    let global_5 = read_f32(platform::rel(0x807C_A1D8usize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u8(this + 0x348, chosen as u8);
    write_f32(this + 0xE8, (f64::from(fsubs(local_10, global_4)) * f64::from(global_5)) as f32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x2DC) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32, u32, u32, u32, f32, f32) -> u32);
    let result_9 = method_call(this as u32, platform::rel(0x807C_A160u32), field_7fbd3e60, chosen, fsubs(local_10, global_4), global_4 as f32);
    let object_60_5 = read_u32(result_9.wrapping_add(0x60) as usize) as usize;
    let method_5 = read_u32(object_60_5 + 0xD4) as usize;
    let result_10 = call2(method_5, result_9, 0x8035_7974);
    result_10
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A0220` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_8019bc50_806a0220(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2D8) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    if result_2 != 0 {
        let global = read_u32(0x8042_A4A8);
        call2(0x8019_BC50, global, 0x800);
    }
    let result_4 = call1(platform::rel(0x8069_E6C0usize), this as u32);
    write_u32(this + 0xD94, result_4);
    result_4
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A0650` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_virtual_806a0650(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_A1FCusize));
    write_f32(this + 0x11C, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2DC) as usize;
    let result = call1(method, this as u32);
    let object_5f8 = read_u32(result.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call1(method_2, object_5f8 as u32);
    if result_2 != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x378) as usize;
        call2(method_3, this as u32, 1);
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x378) as usize;
        call2(method_4, this as u32, 0);
    }
    let field_754 = read_f32(this + 0x754);
    let global_2 = read_f32(platform::rel(0x807C_A218usize));
    write_f32(this + 0x76C, fadds(f64::from(global_2), f64::from(field_754)));
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_4 + 0x2DC) as usize;
    let method_call = platform::guest_fn!(method_5, fn(u32, f32) -> u32);
    let result_5 = method_call(this as u32, global_2);
    let object_60_5 = read_u32(result_5.wrapping_add(0x60) as usize) as usize;
    let method_6 = read_u32(object_60_5 + 0xD4) as usize;
    let result_6 = call2(method_6, result_5, 0x8035_7A34);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A0730` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a0730() {
}

/// Runs 25 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A0740` (`d_basesNP`), 680 bytes.
pub unsafe fn step_through_800a4d70_806a0740(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2DC) as usize;
    let result_2 = call1(method_2, this as u32);
    let object_5f8 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
    let vtable = read_u32(object_5f8) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result_3 = call1(method_3, object_5f8 as u32);
    let chosen: u32;
    if result_3 == 0 {
        let object_5f8_2 = read_u32(result_2.wrapping_add(0x5F8) as usize) as usize;
        let vtable_2 = read_u32(object_5f8_2) as usize;
        let method_4 = read_u32(vtable_2 + 0x10) as usize;
        let result_4 = call1(method_4, object_5f8_2 as u32);
        let chosen_2: u32;
        if result_4 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    if chosen != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_2 + 0x380) as usize;
        call1(method_5, this as u32);
    }
    let field_502 = u32::from(read_u16(this + 0x502));
    if field_502 == 0 {
        call1(0x800A_4D70, this as u32);
        let field_d10 = read_u32(this + 0xD10);
        if (field_d10 as i32) >= 0 {
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_6 = read_u32(object_60_3 + 0x2DC) as usize;
            let result_7 = call1(method_6, this as u32);
            write_u32(result_7.wrapping_add(0x7A4) as usize, field_d10);
        }
        write_u16(this + 0x502, 0x14);
    }
    let field_b0 = read_f32(this + 0xB0);
    let field_76c = read_f32(this + 0x76C);
    if field_b0 < field_76c {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_A194usize));
        if field_ec < global {
            let field_748 = read_u32(this + 0x748);
            if field_748 == 0 {
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method_7 = read_u32(object_60_4 + 0x398) as usize;
                let method_call = platform::guest_fn!(method_7, fn(u32, f32) -> u32);
                method_call(this as u32, field_ec);
                let object_60_5 = read_u32(this + 0x60) as usize;
                let method_8 = read_u32(object_60_5 + 0x2E0) as usize;
                call1(method_8, this as u32);
                let object_60_6 = read_u32(this + 0x60) as usize;
                let method_9 = read_u32(object_60_6 + 0x39C) as usize;
                let result_10 = call1(method_9, this as u32);
                write_u32(this + 0x748, result_10 as i16 as u32);
            }
        }
    }
    let object_60_7 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_7 + 0x2E4) as usize;
    let global_2 = read_f32(platform::rel(0x807C_A188usize));
    let global_3 = read_f32(platform::rel(0x807C_A190usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let method_call = platform::guest_fn!(method_10, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_348, global_2, global_3);
    let field_d78 = read_u32(this + 0xD78);
    if field_d78 == 0 {
        call1(platform::rel(0x8069_E880usize), this as u32);
        write_u32(this + 0xD78, 1);
    }
    let object_60_8 = read_u32(this + 0x60) as usize;
    let method_11 = read_u32(object_60_8 + 0x33C) as usize;
    call1(method_11, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(platform::rel(0x8069_EAE0usize), this as u32);
    let object_60_9 = read_u32(this + 0x60) as usize;
    let method_12 = read_u32(object_60_9 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_12, fn(u32) -> f32);
    let result_18 = method_call(this as u32);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_13 = read_u32(object_60_10 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_13, fn(u32) -> f32);
    let result_19 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_19, result_18);
    let object_60_11 = read_u32(this + 0x60) as usize;
    let method_14 = read_u32(object_60_11 + 0x344) as usize;
    call1(method_14, this as u32);
    let result_22 = call2(0x8006_EF40, (this + 0x1EC) as u32, 0);
    if result_22 != 0 {
        let field_ec_2 = read_f32(this + 0xEC);
        let global_4 = read_f32(platform::rel(0x807C_A1FCusize));
        if field_ec_2 > global_4 {
            write_f32(this + 0xEC, global_4);
        }
    }
    call2(0x8006_FA40, (this + 0x1EC) as u32, 0);
    let object_60_12 = read_u32(this + 0x60) as usize;
    let method_15 = read_u32(object_60_12 + 0x374) as usize;
    let result_24 = call1(method_15, this as u32);
    let result_25 = call2(0x800A_4480, this as u32, result_24 as i16 as u32);
    result_25
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A09F0` (`d_basesNP`), 212 bytes.
pub unsafe fn step_through_80241710_806a09f0(this: usize, arg4: u32, arg5: u32, value1: f32) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 == 9 {
        call2(0x8024_1710, arg5, (stack + 0xC) as u32);
        let object_4 = read_u32(this + 4) as usize;
        let field_73c = read_f32(object_4 + 0x73C);
        write_f32(stack + 0xC, field_73c);
        let result_2 = call3(0x8024_1AA0, arg5, (stack + 0xC) as u32, object_4 as u32);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if arg4 == 1 {
            call2(0x8024_1710, arg5, stack as u32);
            let local_8 = read_f32(stack);
            let global = read_f32(0x8042_DCDC);
            let object_4_2 = read_u32(this + 4) as usize;
            write_u32(stack + 0x1C, fctiwz((f64::from(local_8) * f64::from(global)) as f32));
            let local_24 = read_u32(stack + 0x1C);
            write_u16(object_4_2 + 0xD80, local_24 as u16);
            let local_c = read_f32(stack + 4);
            let object_4_3 = read_u32(this + 4) as usize;
            write_u32(stack + 0x24, fctiwz((f64::from(local_c) * f64::from(global)) as f32));
            let local_2c = read_u32(stack + 0x24);
            write_u16(object_4_3 + 0xD82, local_2c as u16);
            let local_10 = read_f32(stack + 8);
            let object_4_4 = read_u32(this + 4) as usize;
            write_u32(stack + 0x2C, fctiwz((f64::from(local_10) * f64::from(global)) as f32));
            let local_34 = read_u32(stack + 0x2C);
            write_u16(object_4_4 + 0xD84, local_34 as u16);
            chosen_2 = object_4_4 as u32;
        } else {
            chosen_2 = this as u32;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A0AD0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a0ad0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A1ECusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A0AE0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a0ae0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A1BCusize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A0AF0` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a0af0() -> f32 {
    let global = read_f32(platform::rel(0x807C_A1B8usize));
    global
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A0B00` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806a0b00() -> u32 {
    1
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x806A0B10` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_806a0b10() -> u32 {
    2
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A0B20` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a0b20() -> f32 {
    let global = read_f32(platform::rel(0x807C_A168usize));
    global
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A12E0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806a13c0_806a12e0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_13C0usize), field_30);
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
/// - Address: `0x806A1530` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a1530(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A1630` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80699320_806a1630(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(platform::rel(0x8069_9320usize), arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A1690` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a1690() {
}

/// Runs 21 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A16A0` (`d_basesNP`), 404 bytes.
pub unsafe fn step_through_80699380_806a16a0(this: usize) -> u32 {
    let result = call1(platform::rel(0x8069_9380usize), this as u32);
    write_u8(this + 0xDE1, 0);
    let result_2 = call2(0x800F_AE40, 3, 0x25);
    let chosen: u32;
    if result_2 != 0 {
        let field_de1 = u32::from(read_u8(this + 0xDE1));
        chosen = field_de1.wrapping_add(1);
    } else {
        let field_de1_2 = u32::from(read_u8(this + 0xDE1));
        chosen = field_de1_2;
    }
    write_u8(this + 0xDE1, chosen as u8);
    let result_3 = call2(0x800F_AE40, 5, 0x25);
    let chosen_2: u32;
    if result_3 != 0 {
        let field_de1_3 = u32::from(read_u8(this + 0xDE1));
        chosen_2 = field_de1_3.wrapping_add(1);
    } else {
        let field_de1_4 = u32::from(read_u8(this + 0xDE1));
        chosen_2 = field_de1_4;
    }
    write_u8(this + 0xDE1, chosen_2 as u8);
    let global = read_u32(0x8042_9F80);
    if global & 0x10 != 0 {
        write_u8(this + 0xDE1, 2);
    }
    let field_de1_5 = u32::from(read_u8(this + 0xDE1));
    if field_de1_5 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x360) as usize;
        call2(method, this as u32, 0);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x364) as usize;
        call2(method_2, this as u32, 0);
        call2(0x8016_A000, (this + 0x544) as u32, 0);
        call1(0x8007_F950, (this + 0x654) as u32);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0xD4) as usize;
        call2(method_3, this as u32, platform::rel(0x8082_B944u32));
        return result;
    }
    if field_de1_5 == 1 {
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_4 + 0x360) as usize;
        call2(method_4, this as u32, 1);
        let object_60_5 = read_u32(this + 0x60) as usize;
        let method_5 = read_u32(object_60_5 + 0x364) as usize;
        call2(method_5, this as u32, 0);
        call2(0x8016_A000, (this + 0x544) as u32, 0);
        call1(0x8007_F950, (this + 0x654) as u32);
        let object_60_6 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60_6 + 0xD4) as usize;
        call2(method_6, this as u32, platform::rel(0x8082_B944u32));
        return result;
    }
    if field_de1_5 == 2 {
        let object_60_7 = read_u32(this + 0x60) as usize;
        let method_7 = read_u32(object_60_7 + 0x360) as usize;
        call2(method_7, this as u32, 1);
        let object_60_8 = read_u32(this + 0x60) as usize;
        let method_8 = read_u32(object_60_8 + 0x364) as usize;
        call2(method_8, this as u32, 1);
        call2(0x8016_A000, (this + 0x544) as u32, 0);
        call1(0x8007_F950, (this + 0x654) as u32);
        let object_60_9 = read_u32(this + 0x60) as usize;
        let method_9 = read_u32(object_60_9 + 0xD4) as usize;
        call2(method_9, this as u32, platform::rel(0x8082_B944u32));
        return result;
    }
    call2(0x8016_A000, (this + 0x544) as u32, 0);
    call1(0x8007_F950, (this + 0x654) as u32);
    let object_60_10 = read_u32(this + 0x60) as usize;
    let method_10 = read_u32(object_60_10 + 0xD4) as usize;
    call2(method_10, this as u32, platform::rel(0x8082_B944u32));
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A1840` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806a1840() -> u32 {
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A18D0` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_8006d090_806a18d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    write_u32(this + 0xD60, 0);
    write_u32(this + 0xD64, 0);
    write_u32(this + 0xD68, 0xFFFF_3000);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0xD60) as u32, (this + 0xD54) as u32, (this + 0xD6C) as u32);
    let result_2 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_22C0u32));
    write_u32(stack + 4, result_2);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 0);
    let global = read_f32(platform::rel(0x807C_A294usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A298usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let result_6 = call2(0x8023_A190, (this + 0x540) as u32, platform::rel(0x807F_22C0u32));
    write_u32(stack, result_6);
    call5(0x8016_5FD0, (this + 0x5BC) as u32, (this + 0x544) as u32, stack as u32, 0, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x18) as usize;
    call2(method, (this + 0x544) as u32, (this + 0x5BC) as u32);
    let global_3 = read_f32(platform::rel(0x807C_A298usize));
    let method_call = platform::guest_fn!(0x8016_6310, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, 0, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A29Cusize));
    write_f32(this + 0x114, global_4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x378) as usize;
    let result_10 = call2(method_2, this as u32, 2);
    write_u16(this + 0x102, 0);
    write_u32(this + 0x360, 1);
    result_10
}

/// Calls `0x8069AD20`.
///
/// # Original (untabled)
/// - Address: `0x806A1A10` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_8069ad20_806a1a10(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x8069_AD20usize), arg3);
    result
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A1D20` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a1d20() -> f32 {
    let global = read_f32(platform::rel(0x807C_A288usize));
    global
}

/// Returns 4.
///
/// # Original (untabled)
/// - Address: `0x806A1D30` (`d_basesNP`), 8 bytes.
pub unsafe fn return_4_806a1d30() -> u32 {
    4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A1D40` (`d_basesNP`), 384 bytes.
pub unsafe fn step_through_80600160_806a1d40() -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_A2B8usize));
    let global_2 = read_f32(platform::rel(0x807C_A2BCusize));
    let global_3 = read_f32(platform::rel(0x807C_A2C0usize));
    let global_4 = read_u32(0x8042_CF6C);
    write_f32(stack + 0x24, global);
    write_u32(platform::rel(0x807F_228Cusize), global_4);
    write_f32(stack + 0x28, global_2);
    write_f32(stack + 0x2C, global_3);
    write_f32(platform::rel(0x807F_2298usize), global);
    write_f32(platform::rel(0x807F_229Cusize), global_2);
    write_f32(platform::rel(0x807F_22A0usize), global_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call(0, platform::rel(0x806A_1EC0u32), platform::rel(0x8082_B928u32), platform::rel(0x807F_2280u32), global_2, global);
    let global_5 = read_u32(0x8042_CF84);
    let global_6 = read_u32(platform::rel(0x807F_2698usize));
    let global_7 = read_u32(platform::rel(0x807F_269Cusize));
    let global_8 = read_u32(platform::rel(0x807F_26A0usize));
    let global_9 = read_u32(platform::rel(0x807F_26A4usize));
    let global_10 = read_u32(platform::rel(0x807F_26A8usize));
    let global_11 = read_u32(platform::rel(0x807F_26ACusize));
    let global_12 = read_u32(platform::rel(0x807F_26B0usize));
    let global_13 = read_u32(platform::rel(0x807F_26B4usize));
    let global_14 = read_u32(platform::rel(0x807F_26B8usize));
    write_u32(platform::rel(0x8082_B934usize), global_5);
    write_u32(stack, global_6);
    write_u32(stack + 4, global_7);
    write_u32(stack + 8, global_8);
    write_u32(stack + 0xC, global_9);
    write_u32(stack + 0x10, global_10);
    write_u32(stack + 0x14, global_11);
    write_u32(stack + 0x18, global_12);
    write_u32(stack + 0x1C, global_13);
    write_u32(stack + 0x20, global_14);
    let method_call = platform::guest_fn!(platform::rel(0x806A_1FA0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x807F_26B0u32), global_13, global_12, global_11, global_10, global_9, global_8, global_7);
    call2(0x8015_F7C0, platform::rel(0x8082_B944u32), platform::rel(0x807F_26C0u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_B950usize), local_20);
    write_u32(platform::rel(0x8082_B954usize), local_24);
    write_u32(platform::rel(0x8082_B958usize), local_28);
    write_u32(platform::rel(0x8082_B95Cusize), local_14);
    write_u32(platform::rel(0x8082_B960usize), local_18);
    write_u32(platform::rel(0x8082_B964usize), local_1c);
    write_u32(platform::rel(0x8082_B968usize), local_8);
    write_u32(platform::rel(0x8082_B96Cusize), local_c);
    write_u32(platform::rel(0x8082_B970usize), local_10);
    write_u32(platform::rel(0x8082_B944usize), platform::rel(0x807F_26E8u32));
    write_u32(platform::rel(0x8082_B974usize), result_2);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_B944u32), platform::rel(0x806A_1F40u32), platform::rel(0x8082_B938u32), platform::rel(0x807F_26E8u32), local_c, local_8, local_1c, local_18);
    result_4
}

/// Calls `0x802DCA98`.
///
/// # Original (untabled)
/// - Address: `0x806A1EC0` (`d_basesNP`), 28 bytes.
pub unsafe fn forward_to_802dca98_806a1ec0() -> u32 {
    let result = call4(0x802D_CA98, platform::rel(0x807F_2280u32), platform::rel(0x8060_89A0u32), 0x24, 1);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806A1EE0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806a1ee0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806A1FB0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806a2090_806a1fb0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_2090usize), field_30);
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
/// - Address: `0x806A2200` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a2200(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A2B50` (`d_basesNP`), 324 bytes.
pub unsafe fn step_through_80056cf0_806a2b50(this: usize, arg4: usize) -> u32 {
    let object_4 = read_u32(arg4 + 4) as usize;
    let object_4_2 = read_u32(this + 4) as usize;
    let field_38c = u32::from(read_u8(object_4 + 0x38C));
    let chosen: u32;
    if field_38c == 1 {
        let result = call2(0x8005_6CF0, object_4 as u32, 0x4F);
        if result != 0 {
            return result;
        }
        let field_10d4 = read_u32(object_4 + 0x10D4);
        if field_10d4 & 1 == 0 {
            return field_10d4;
        }
        if field_10d4 & 0x20 == 0 {
            return field_10d4;
        }
        if field_10d4 & 0x40 == 0 {
            return field_10d4;
        }
        let result_2 = call2(platform::rel(0x806A_23B0usize), object_4_2 as u32, object_4 as u32);
        chosen = result_2;
    } else {
        let field_8 = u32::from(read_u16(object_4 + 8));
        let chosen_2: u32;
        if field_8 == 0x12B {
            let field_0 = read_u32(object_4_2);
            let field_0_2 = read_u32(object_4);
            if (field_0 as i32) <= (field_0_2 as i32) {
                return field_0;
            }
            let result_3 = call2(platform::rel(0x806A_24F0usize), object_4_2 as u32, object_4 as u32);
            chosen_2 = result_3;
        } else {
            let chosen_3: u32;
            if field_8 == 0x129 {
                call2(platform::rel(0x806A_24F0usize), object_4_2 as u32, object_4 as u32);
                let object_738 = read_u32(object_4_2 + 0x738) as usize;
                if (object_738 as u32) == 0 {
                    return object_738 as u32;
                }
                let object_60 = read_u32(object_738 + 0x60) as usize;
                let method = read_u32(object_60 + 0x6C) as usize;
                let result_5 = call1(method, object_738 as u32);
                let field_0_3 = u32::from(read_u8(result_5 as usize));
                let result_6 = call2(platform::rel(0x8069_ACD0usize), object_4 as u32, field_0_3 as i8 as u32);
                chosen_3 = result_6;
            } else {
                let field_2c = u32::from(read_u8(arg4 + 0x2C));
                let chosen_4: u32;
                if field_2c == 5 {
                    let field_738 = read_u32(object_4_2 + 0x738);
                    if field_738 == 0 {
                        return field_8;
                    }
                    let result_7 = call2(platform::rel(0x80A8_4BA0usize), (object_4 + 0x148) as u32, field_738.wrapping_add(0x148));
                    chosen_4 = result_7;
                } else {
                    let chosen_5: u32;
                    if field_8 == 0x69 {
                        let result_8 = call1(0x8004_0EC0, object_4 as u32);
                        chosen_5 = result_8;
                    } else {
                        let chosen_6: u32;
                        if field_8 == 0x68 {
                            let result_9 = call1(0x8012_3A00, object_4 as u32);
                            write_u32(object_4 + 0x3D4, 1);
                            chosen_6 = result_9;
                        } else {
                            chosen_6 = field_8;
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

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806A2E80` (`d_basesNP`), 64 bytes.
pub unsafe fn destroy_806a2e80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A2F40` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_800690c0_806a2f40(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_27D4u32), platform::rel(0x807F_27B8u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_27D4u32));
    write_u32(stack + 8, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x16B, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    call2(0x8016_A000, (this + 0x544) as u32, (this + 0xFC0) as u32);
    let result_7 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_27E8u32));
    write_u32(stack, result_7);
    write_u32(stack + 4, result_3);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    write_u32(stack + 0x18, result_7);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 0x18) as u32, 1);
    let global_3 = read_f32(platform::rel(0x807C_A390usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A390usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_4);
    let result_12 = call2(0x8023_A200, (this + 0x540) as u32, platform::rel(0x807F_27F0u32));
    write_u32(this + 0x5E8, result_12);
    write_u32(stack + 0x10, result_12);
    write_u32(stack + 0x14, result_3);
    call6(0x8016_6830, (this + 0x5EC) as u32, (stack + 0x14) as u32, (stack + 0x10) as u32, (this + 0x524) as u32, 0, 1);
    let field_5e8 = read_u32(this + 0x5E8);
    write_u32(stack + 0xC, field_5e8);
    call5(0x8016_6BD0, (this + 0x5EC) as u32, (this + 0x544) as u32, (stack + 0xC) as u32, 0, 1);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x18) as usize;
    call2(method, (this + 0x544) as u32, (this + 0x5EC) as u32);
    let global_5 = read_f32(platform::rel(0x807C_A390usize));
    let method_call = platform::guest_fn!(0x8016_6F10, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5EC) as u32, 0, global_5);
    let global_6 = read_f32(platform::rel(0x807C_A390usize));
    let method_call = platform::guest_fn!(0x8016_6EF0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5EC) as u32, 0, global_6);
    let result_18 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_18
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A3340` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_806a3dd0_806a3340(this: usize, arg4: u32) -> u32 {
    let field_e95 = u32::from(read_u8(this + 0xE95));
    let chosen: u32;
    if field_e95 != 0 {
        let field_e98 = read_u32(this + 0xE98);
        write_u32(this + 0xE98, field_e98.wrapping_add(1));
        chosen = field_e98;
    } else {
        chosen = arg4;
    }
    let result = call2(platform::rel(0x806A_3DD0usize), this as u32, chosen);
    if result != 0 {
        let object_738 = read_u32(this + 0x738) as usize;
        let object_60 = read_u32(object_738 + 0x60) as usize;
        let method = read_u32(object_60 + 0x6C) as usize;
        let result_2 = call1(method, object_738 as u32);
        let field_0 = u32::from(read_u8(result_2 as usize));
        call3(0x800B_3720, field_0 as i8 as u32, 2, 0x3C);
    }
    let field_ea8 = u32::from(read_u8(this + 0xEA8));
    if field_ea8 != 0 {
        let field_b0 = read_f32(this + 0xB0);
        let field_ea4 = read_f32(this + 0xEA4);
        if field_b0 < field_ea4 {
            write_f32(this + 0xB0, field_ea4);
        }
    }
    let result_4 = call1(0x8007_FDA0, (this + 0xD78) as u32);
    result_4
}

/// Calls `0x800A3710`.
///
/// # Original (untabled)
/// - Address: `0x806A3500` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a3710_806a3500(arg3: u32) -> u32 {
    let result = call1(0x800A_3710, arg3);
    result
}

/// Calls `0x800A3D00`.
///
/// # Original (untabled)
/// - Address: `0x806A3510` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_800a3d00_806a3510(arg3: u32) -> u32 {
    call1(0x800A_3D00, arg3);
    1
}

/// Calls `0x8007F950`.
///
/// # Original (untabled)
/// - Address: `0x806A3540` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8007f950_806a3540(arg3: u32) -> u32 {
    call1(0x8007_F950, arg3.wrapping_add(0xD78));
    1
}

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806A3610` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_806a3610() -> f32 {
    let global = read_f32(platform::rel(0x807C_A3C0usize));
    let global_2 = read_f32(platform::rel(0x807C_A2E4usize));
    (f64::from(global) * f64::from(global_2)) as f32
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A3630` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_virtual_806a3630(this: usize) -> f32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_B984u32));
    if result_2 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x8082_BA08u32));
        if result_4 == 0 {
            let global = read_f32(platform::rel(0x807C_A310usize));
            return global;
        }
    }
    let global_2 = read_f32(platform::rel(0x807C_A314usize));
    global_2
}

/// Calls `0x800A4150`.
///
/// # Original (untabled)
/// - Address: `0x806A36E0` (`d_basesNP`), 32 bytes.
pub unsafe fn call_800a4150_806a36e0(this: usize, arg4: usize) -> u32 {
    let field_e8c = u32::from(read_u8(this + 0xE8C));
    if field_e8c != 0 {
        let field_0 = read_f32(arg4);
        write_f32(this + 0xE8, field_0);
        let field_4 = read_f32(arg4 + 4);
        write_f32(this + 0xEC, field_4);
    }
    let result = call1(0x800A_4150, this as u32);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A3E00` (`d_basesNP`), 312 bytes.
pub unsafe fn step_through_virtual_806a3e00(this: usize) -> u32 {
    let object_738 = read_u32(this + 0x738) as usize;
    let global = read_u32(0x8042_9F50);
    let object_60 = read_u32(object_738 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result = call1(method, object_738 as u32);
    let field_0 = u32::from(read_u8(result as usize));
    let object_738_2 = read_u32(this + 0x738) as usize;
    let object_4 = read_u32(((global.wrapping_add((field_0 as i8 as u32) << 2)).wrapping_add(4)) as usize) as usize;
    let field_8c = u32::from(read_u8(object_4 + 0x8C));
    write_u8(this + 0xD30, field_8c as u8);
    let object_60_2 = read_u32(object_738_2 + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x6C) as usize;
    let result_2 = call2(method_2, object_738_2 as u32, object_4 as u32);
    let field_0_2 = u32::from(read_u8(result_2 as usize));
    let object_738_3 = read_u32(this + 0x738) as usize;
    let object_4_2 = read_u32(((global.wrapping_add((field_0_2 as i8 as u32) << 2)).wrapping_add(4)) as usize) as usize;
    let field_14 = read_u32(object_4_2 + 0x14);
    write_u8(this + 0xD31, ((field_14 >> 3) & 1) as u8);
    let object_60_3 = read_u32(object_738_3 + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0x6C) as usize;
    let result_3 = call2(method_3, object_738_3 as u32, object_4_2 as u32);
    let field_0_3 = u32::from(read_u8(result_3 as usize));
    let object_738_4 = read_u32(this + 0x738) as usize;
    let object_4_3 = read_u32(((global.wrapping_add((field_0_3 as i8 as u32) << 2)).wrapping_add(4)) as usize) as usize;
    let field_14_2 = read_u32(object_4_3 + 0x14);
    write_u8(this + 0xD32, ((field_14_2 >> 2) & 1) as u8);
    let object_60_4 = read_u32(object_738_4 + 0x60) as usize;
    let method_4 = read_u32(object_60_4 + 0x6C) as usize;
    let result_4 = call2(method_4, object_738_4 as u32, object_4_3 as u32);
    let field_0_4 = u32::from(read_u8(result_4 as usize));
    let object_738_5 = read_u32(this + 0x738) as usize;
    let object_4_4 = read_u32(((global.wrapping_add((field_0_4 as i8 as u32) << 2)).wrapping_add(4)) as usize) as usize;
    let field_14_3 = read_u32(object_4_4 + 0x14);
    write_u8(this + 0xD33, ((field_14_3 >> 1) & 1) as u8);
    let object_60_5 = read_u32(object_738_5 + 0x60) as usize;
    let method_5 = read_u32(object_60_5 + 0x6C) as usize;
    let result_5 = call2(method_5, object_738_5 as u32, object_4_4 as u32);
    let field_0_5 = u32::from(read_u8(result_5 as usize));
    let object_4_5 = read_u32(((global.wrapping_add((field_0_5 as i8 as u32) << 2)).wrapping_add(4)) as usize) as usize;
    let field_14_4 = read_u32(object_4_5 + 0x14);
    write_u8(this + 0xD34, (field_14_4 & 1) as u8);
    object_4_5 as u32
}

/// Calls the virtual method in slot `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x806A3F40` (`d_basesNP`), 240 bytes.
pub unsafe fn call_slot_e8_806a3f40(this: usize) -> f32 {
    let object_738 = read_u32(this + 0x738) as usize;
    let chosen: f32;
    if (object_738 as u32) == 0 {
        let global = read_f32(platform::rel(0x807C_A390usize));
        chosen = global;
    } else {
        let object_60 = read_u32(object_738 + 0x60) as usize;
        let method = read_u32(object_60 + 0xE8) as usize;
        let result = call2(method, object_738 as u32, 0xFFFF_FFFF);
        if result & 0xFF == 0 {
            let global_2 = read_f32(platform::rel(0x807C_A318usize));
            return global_2;
        }
        if result & 0xFF == 1 {
            let field_14d4 = read_u32(object_738 + 0x14D4);
            if field_14d4 != 0 {
                if field_14d4 != 1 {
                    let global_3 = read_f32(platform::rel(0x807C_A324usize));
                    return global_3;
                }
            }
            let global_4 = read_f32(platform::rel(0x807C_A31Cusize));
            return global_4;
        }
        if result & 0xFF == 2 {
            let field_14d4_2 = read_u32(object_738 + 0x14D4);
            if field_14d4_2 != 0 {
                if field_14d4_2 != 1 {
                    let global_5 = read_f32(platform::rel(0x807C_A328usize));
                    return global_5;
                }
            }
            let global_6 = read_f32(platform::rel(0x807C_A320usize));
            return global_6;
        }
        let global_7 = read_f32(platform::rel(0x807C_A390usize));
        chosen = global_7;
    }
    chosen
}

/// Calls `0x800A55C0`.
///
/// # Original (untabled)
/// - Address: `0x806A4580` (`d_basesNP`), 52 bytes.
pub unsafe fn call_800a55c0_806a4580(this: usize) -> u32 {
    let result = call1(0x800A_55C0, this as u32);
    write_u16(this + 0xE8E, 0);
    result
}

/// Calls `0x800A5610`.
///
/// # Original (untabled)
/// - Address: `0x806A45C0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_800a5610_806a45c0(arg3: u32) -> u32 {
    let result = call1(0x800A_5610, arg3);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A45D0` (`d_basesNP`), 404 bytes.
pub unsafe fn step_through_8006cd90_806a45d0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x33C) as usize;
    call1(method_2, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_2 + 0x340) as usize;
    call1(method_3, this as u32);
    call1(0x8006_CD90, this as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60_3 + 0x350) as usize;
    let method_call = platform::guest_fn!(method_4, fn(u32) -> f32);
    let result_7 = method_call(this as u32);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_5 = read_u32(object_60_4 + 0x34C) as usize;
    let method_call = platform::guest_fn!(method_5, fn(u32) -> f32);
    let result_8 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x114) as u32, result_8, result_7);
    let object_60_5 = read_u32(this + 0x60) as usize;
    let method_6 = read_u32(object_60_5 + 0x358) as usize;
    let method_call = platform::guest_fn!(method_6, fn(u32) -> f32);
    let result_10 = method_call(this as u32);
    let object_60_6 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60_6 + 0x354) as usize;
    let method_call = platform::guest_fn!(method_7, fn(u32) -> f32);
    let result_11 = method_call(this as u32);
    let method_call = platform::guest_fn!(0x8015_F470, fn(u32, f32, f32) -> u32);
    method_call((this + 0x11C) as u32, result_11, result_10);
    let result_13 = call1(0x8006_DB30, (this + 0x1EC) as u32);
    if result_13 != 0 {
        let field_ec = read_f32(this + 0xEC);
        let global = read_f32(platform::rel(0x807C_A390usize));
        if field_ec < global {
            write_f32(this + 0xEC, global);
        }
        let field_744 = read_u16(this + 0x744) as i16 as u32;
        write_u32(stack, 0x4330_0000);
        let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A3B0usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A3B0usize) + 4)));
        write_u32(stack + 4, field_744 ^ 0x8000_0000);
        let global_3 = read_f32(platform::rel(0x807C_A378usize));
        let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
        let field_740 = read_f32(this + 0x740);
        let global_4 = read_f32(platform::rel(0x807C_A3E8usize));
        let field_e8 = read_f32(this + 0xE8);
        let global_5 = read_f32(platform::rel(0x807C_A374usize));
        write_f32(this + 0x740, (f64::from(field_740) * f64::from(global_4)) as f32);
        write_f32(this + 0xE8, (f64::from(field_e8) * f64::from(global_5)) as f32);
        write_u32(stack + 0xC, fctiwz((f64::from(fsubs(local_8, global_2)) * f64::from(global_3)) as f32));
        let local_14 = read_u32(stack + 0xC);
        write_u16(this + 0x744, local_14 as u16);
    }
    let result_14 = call1(platform::rel(0x806A_3BE0usize), this as u32);
    result_14
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A4770` (`d_basesNP`), 20 bytes.
pub unsafe fn get_0_806a4770() -> f32 {
    let global = read_f32(platform::rel(0x807C_A2E8usize));
    -global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A4790` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a4790() -> f32 {
    let global = read_f32(platform::rel(0x807C_A2ECusize));
    global
}

/// Calls the virtual method in slot `+0x2E0`.
///
/// # Original (untabled)
/// - Address: `0x806A47A0` (`d_basesNP`), 52 bytes.
pub unsafe fn call_slot_2e0_806a47a0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_A390usize));
    write_f32(this + 0x11C, global);
    let global_2 = read_f32(platform::rel(0x807C_A3F0usize));
    write_f32(this + 0x114, global);
    write_f32(this + 0xEC, global);
    write_u32(this + 0xE90, 0);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2E0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result = method_call(this as u32, global_2);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A47E0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a47e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A4C90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a4c90() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A4EA0` (`d_basesNP`), 172 bytes.
pub unsafe fn step_through_8006a4b0_806a4ea0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x807C_A390usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    write_f32(this + 0x11C, global);
    write_f32(this + 0x114, global);
    write_u16(this + 0x744, 0);
    write_f32(this + 0xEC, global);
    write_u32(this + 0xD50, 0x3C);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_u32(this + 0x360, 1);
    let global_2 = read_u32(0x8042_9D5C);
    call6(0x8006_A4B0, stack as u32, (this + 0xAC) as u32, 0x8043_0000, field_348 ^ 1, 0x3C, 0);
    call4(0x8019_7F00, global_2, 0x13C, stack as u32, 0);
    let object_738 = read_u32(this + 0x738) as usize;
    let object_60 = read_u32(object_738 + 0x60) as usize;
    let method = read_u32(object_60 + 0x434) as usize;
    let result_3 = call3(method, object_738 as u32, 0x30, 0);
    result_3
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806A4F50` (`d_basesNP`), 16 bytes.
pub unsafe fn call_slot_10_806a4f50(this: usize) -> u32 {
    let object_eac = read_u32(this + 0xEAC) as usize;
    let method = read_u32(object_eac + 0x10) as usize;
    let result = call1(method, (this + 0xEAC) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A53D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a53d0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A57B0` (`d_basesNP`), 96 bytes.
pub unsafe fn step_through_80241710_806a57b0(this: usize, arg4: u32, arg5: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 == 3 {
        call2(0x8024_1710, arg5, stack as u32);
        let object_4 = read_u32(this + 4) as usize;
        let field_73c = read_f32(object_4 + 0x73C);
        write_f32(stack, field_73c);
        let result_2 = call3(0x8024_1AA0, arg5, stack as u32, object_4 as u32);
        chosen = result_2;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A5860` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a5860() -> f32 {
    let global = read_f32(platform::rel(0x807C_A358usize));
    global
}

/// Reads the field at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A5870` (`d_basesNP`), 16 bytes.
pub unsafe fn get_0_806a5870() -> f32 {
    let global = read_f32(platform::rel(0x807C_A354usize));
    global
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x806A5880` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2_806a5880() -> u32 {
    2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A5890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a5890() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A58A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a58a0() {
}

/// Returns 3.
///
/// # Original (untabled)
/// - Address: `0x806A58B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_3_806a58b0() -> u32 {
    3
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A58C0` (`d_basesNP`), 1092 bytes.
pub unsafe fn step_through_806a5df0_806a58c0() -> u32 {
    // The original's frame of 0xe0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 54]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_2D08usize));
    let global_2 = read_u32(platform::rel(0x807F_2D0Cusize));
    let global_3 = read_f32(platform::rel(0x807C_A3B8usize));
    let global_4 = read_u32(platform::rel(0x807F_2D10usize));
    let global_5 = read_u32(platform::rel(0x807F_2D14usize));
    let global_6 = read_u32(platform::rel(0x807F_2D18usize));
    let global_7 = read_u32(platform::rel(0x807F_2D1Cusize));
    let global_8 = read_u32(platform::rel(0x807F_2D20usize));
    let global_9 = read_u32(platform::rel(0x807F_2D24usize));
    let global_10 = read_u32(platform::rel(0x807F_2D28usize));
    write_f32(platform::rel(0x807F_2764usize), global_3);
    write_f32(platform::rel(0x807F_2768usize), global_3);
    write_u32(stack + 0x90, global);
    write_u32(stack + 0x94, global_2);
    write_u32(stack + 0x98, global_4);
    write_u32(stack + 0x9C, global_5);
    write_u32(stack + 0xA0, global_6);
    write_u32(stack + 0xA4, global_7);
    write_u32(stack + 0xA8, global_8);
    write_u32(stack + 0xAC, global_9);
    write_u32(stack + 0xB0, global_10);
    let method_call = platform::guest_fn!(platform::rel(0x806A_5DF0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_2D20u32), global_9, global_8, global_7, global_6, global_5, global_4, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_B984u32), platform::rel(0x807F_2DBCu32));
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x8082_B990usize), local_b0);
    write_u32(platform::rel(0x8082_B994usize), local_b4);
    write_u32(platform::rel(0x8082_B998usize), local_b8);
    write_u32(platform::rel(0x8082_B99Cusize), local_a4);
    write_u32(platform::rel(0x8082_B9A0usize), local_a8);
    write_u32(platform::rel(0x8082_B9A4usize), local_ac);
    write_u32(platform::rel(0x8082_B9A8usize), local_98);
    write_u32(platform::rel(0x8082_B9ACusize), local_9c);
    write_u32(platform::rel(0x8082_B9B0usize), local_a0);
    write_u32(platform::rel(0x8082_B984usize), platform::rel(0x807F_2E7Cu32));
    write_u32(platform::rel(0x8082_B9B4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B984u32), platform::rel(0x806A_5D70u32), platform::rel(0x8082_B978u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_11 = read_u32(platform::rel(0x807F_2D2Cusize));
    let global_12 = read_u32(platform::rel(0x807F_2D30usize));
    let global_13 = read_u32(platform::rel(0x807F_2D34usize));
    let global_14 = read_u32(platform::rel(0x807F_2D38usize));
    let global_15 = read_u32(platform::rel(0x807F_2D3Cusize));
    let global_16 = read_u32(platform::rel(0x807F_2D40usize));
    let global_17 = read_u32(platform::rel(0x807F_2D44usize));
    let global_18 = read_u32(platform::rel(0x807F_2D48usize));
    let global_19 = read_u32(platform::rel(0x807F_2D4Cusize));
    write_u32(stack + 0x6C, global_11);
    write_u32(stack + 0x70, global_12);
    write_u32(stack + 0x74, global_13);
    write_u32(stack + 0x78, global_14);
    write_u32(stack + 0x7C, global_15);
    write_u32(stack + 0x80, global_16);
    write_u32(stack + 0x84, global_17);
    write_u32(stack + 0x88, global_18);
    write_u32(stack + 0x8C, global_19);
    let method_call = platform::guest_fn!(platform::rel(0x806A_5DE0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_2D44u32), global_18, global_17, global_16, global_15, global_14, global_13, global_12);
    call2(0x8015_F7C0, platform::rel(0x8082_B9C4u32), platform::rel(0x807F_2DE4u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_B9D0usize), local_8c);
    write_u32(platform::rel(0x8082_B9D4usize), local_90);
    write_u32(platform::rel(0x8082_B9D8usize), local_94);
    write_u32(platform::rel(0x8082_B9DCusize), local_80);
    write_u32(platform::rel(0x8082_B9E0usize), local_84);
    write_u32(platform::rel(0x8082_B9E4usize), local_88);
    write_u32(platform::rel(0x8082_B9E8usize), local_74);
    write_u32(platform::rel(0x8082_B9ECusize), local_78);
    write_u32(platform::rel(0x8082_B9F0usize), local_7c);
    write_u32(platform::rel(0x8082_B9C4usize), platform::rel(0x807F_2E7Cu32));
    write_u32(platform::rel(0x8082_B9F4usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_B9C4u32), platform::rel(0x806A_5D70u32), platform::rel(0x8082_B9B8u32), local_78, local_74, local_88, local_84, local_80);
    let global_20 = read_u32(platform::rel(0x807F_2D50usize));
    let global_21 = read_u32(platform::rel(0x807F_2D54usize));
    let global_22 = read_u32(platform::rel(0x807F_2D58usize));
    let global_23 = read_u32(platform::rel(0x807F_2D5Cusize));
    let global_24 = read_u32(platform::rel(0x807F_2D60usize));
    let global_25 = read_u32(platform::rel(0x807F_2D64usize));
    let global_26 = read_u32(platform::rel(0x807F_2D68usize));
    let global_27 = read_u32(platform::rel(0x807F_2D6Cusize));
    let global_28 = read_u32(platform::rel(0x807F_2D70usize));
    write_u32(stack + 0x48, global_20);
    write_u32(stack + 0x4C, global_21);
    write_u32(stack + 0x50, global_22);
    write_u32(stack + 0x54, global_23);
    write_u32(stack + 0x58, global_24);
    write_u32(stack + 0x5C, global_25);
    write_u32(stack + 0x60, global_26);
    write_u32(stack + 0x64, global_27);
    write_u32(stack + 0x68, global_28);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BA08u32), platform::rel(0x807F_2E08u32), platform::rel(0x807F_2D68u32), global_27, global_26, global_25, global_24, global_23);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_BA08usize), platform::rel(0x807F_2EB0u32));
    write_u32(platform::rel(0x8082_BA14usize), local_68);
    write_u32(platform::rel(0x8082_BA18usize), local_6c);
    write_u32(platform::rel(0x8082_BA1Cusize), local_70);
    write_u32(platform::rel(0x8082_BA20usize), local_5c);
    write_u32(platform::rel(0x8082_BA24usize), local_60);
    write_u32(platform::rel(0x8082_BA28usize), local_64);
    write_u32(platform::rel(0x8082_BA2Cusize), local_50);
    write_u32(platform::rel(0x8082_BA30usize), local_54);
    write_u32(platform::rel(0x8082_BA34usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BA08u32), platform::rel(0x806A_5D10u32), platform::rel(0x8082_B9F8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_29 = read_u32(platform::rel(0x807F_2D74usize));
    let global_30 = read_u32(platform::rel(0x807F_2D78usize));
    let global_31 = read_u32(platform::rel(0x807F_2D7Cusize));
    let global_32 = read_u32(platform::rel(0x807F_2D80usize));
    let global_33 = read_u32(platform::rel(0x807F_2D84usize));
    let global_34 = read_u32(platform::rel(0x807F_2D88usize));
    let global_35 = read_u32(platform::rel(0x807F_2D8Cusize));
    let global_36 = read_u32(platform::rel(0x807F_2D90usize));
    let global_37 = read_u32(platform::rel(0x807F_2D94usize));
    write_u32(stack + 0x24, global_29);
    write_u32(stack + 0x28, global_30);
    write_u32(stack + 0x2C, global_31);
    write_u32(stack + 0x30, global_32);
    write_u32(stack + 0x34, global_33);
    write_u32(stack + 0x38, global_34);
    write_u32(stack + 0x3C, global_35);
    write_u32(stack + 0x40, global_36);
    write_u32(stack + 0x44, global_37);
    let method_call = platform::guest_fn!(platform::rel(0x806A_5DD0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x807F_2D8Cu32), global_36, global_35, global_34, global_33, global_32, global_31, global_30);
    call2(0x8015_F7C0, platform::rel(0x8082_BA44u32), platform::rel(0x807F_2E2Cu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BA50usize), local_44);
    write_u32(platform::rel(0x8082_BA54usize), local_48);
    write_u32(platform::rel(0x8082_BA58usize), local_4c);
    write_u32(platform::rel(0x8082_BA5Cusize), local_38);
    write_u32(platform::rel(0x8082_BA60usize), local_3c);
    write_u32(platform::rel(0x8082_BA64usize), local_40);
    write_u32(platform::rel(0x8082_BA68usize), local_2c);
    write_u32(platform::rel(0x8082_BA6Cusize), local_30);
    write_u32(platform::rel(0x8082_BA70usize), local_34);
    write_u32(platform::rel(0x8082_BA44usize), platform::rel(0x807F_2E7Cu32));
    write_u32(platform::rel(0x8082_BA74usize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BA44u32), platform::rel(0x806A_5D70u32), platform::rel(0x8082_BA38u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_38 = read_u32(platform::rel(0x807F_2D98usize));
    let global_39 = read_u32(platform::rel(0x807F_2D9Cusize));
    let global_40 = read_u32(platform::rel(0x807F_2DA0usize));
    let global_41 = read_u32(platform::rel(0x807F_2DA4usize));
    let global_42 = read_u32(platform::rel(0x807F_2DA8usize));
    let global_43 = read_u32(platform::rel(0x807F_2DACusize));
    let global_44 = read_u32(platform::rel(0x807F_2DB0usize));
    let global_45 = read_u32(platform::rel(0x807F_2DB4usize));
    let global_46 = read_u32(platform::rel(0x807F_2DB8usize));
    write_u32(stack, global_38);
    write_u32(stack + 4, global_39);
    write_u32(stack + 8, global_40);
    write_u32(stack + 0xC, global_41);
    write_u32(stack + 0x10, global_42);
    write_u32(stack + 0x14, global_43);
    write_u32(stack + 0x18, global_44);
    write_u32(stack + 0x1C, global_45);
    write_u32(stack + 0x20, global_46);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BA88u32), platform::rel(0x807F_2E54u32), platform::rel(0x807F_2DB0u32), global_45, global_44, global_43, global_42, global_41);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BA88usize), platform::rel(0x807F_2EB0u32));
    write_u32(platform::rel(0x8082_BA94usize), local_20);
    write_u32(platform::rel(0x8082_BA98usize), local_24);
    write_u32(platform::rel(0x8082_BA9Cusize), local_28);
    write_u32(platform::rel(0x8082_BAA0usize), local_14);
    write_u32(platform::rel(0x8082_BAA4usize), local_18);
    write_u32(platform::rel(0x8082_BAA8usize), local_1c);
    write_u32(platform::rel(0x8082_BAACusize), local_8);
    write_u32(platform::rel(0x8082_BAB0usize), local_c);
    write_u32(platform::rel(0x8082_BAB4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_13 = method_call(platform::rel(0x8082_BA88u32), platform::rel(0x806A_5D10u32), platform::rel(0x8082_BA78u32), local_c, local_8, local_1c, local_18, local_14);
    result_13
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A5E00` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806a5ee0_806a5e00(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_5EE0usize), field_30);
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
/// - Address: `0x806A6050` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a6050(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806A6320` (`d_basesNP`), 120 bytes.
pub unsafe fn destroy_806a6320(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        let field_8 = read_u32(this + 8);
        write_u32(this, platform::rel(0x807F_30F0u32));
        if field_8 != 0 {
            call2(0x802B_9290, field_8, platform::rel(0x807F_30F0u32));
            write_u32(this + 8, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, this as u32);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806A63A0` (`d_basesNP`), 176 bytes.
pub unsafe fn destroy_806a63a0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xC) as u32) != 0 {
            let field_14 = read_u32(this + 0x14);
            write_u32(this + 0xC, platform::rel(0x807E_E144u32));
            if field_14 != 0 {
                if field_14 != 0 {
                    call3(0x802B_9290, field_14.wrapping_sub(0x10), platform::rel(0x807E_E144u32), field_14);
                }
                write_u32(this + 0x14, 0);
            }
        }
        if (this as u32) != 0 {
            let field_8 = read_u32(this + 8);
            write_u32(this, platform::rel(0x807F_30F0u32));
            if field_8 != 0 {
                call2(0x802B_9290, field_8, platform::rel(0x807F_30F0u32));
                write_u32(this + 8, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, this as u32);
        }
    }
}

/// Calls the virtual method in slot `+0x18`.
///
/// # Original (untabled)
/// - Address: `0x806A6540` (`d_basesNP`), 24 bytes.
pub unsafe fn call_slot_18_806a6540(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    let result = call2(method, (this + 0x394) as u32, platform::rel(0x8082_CBC4u32));
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A6560` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_806c1820_806a6560(this: usize) -> u32 {
    call1(platform::rel(0x806C_1820usize), this as u32);
    write_u32(this + 0x184, platform::rel(0x806A_6450u32));
    let result_2 = call2(0x8016_2590, this as u32, platform::rel(0x806A_6450u32));
    let object_60 = read_u32(result_2.wrapping_add(0x60) as usize) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result_3 = call1(method, result_2);
    write_u32(this + 0x240, result_3);
    let object_718 = read_u32(this + 0x718) as usize;
    let method_2 = read_u32(object_718 + 0xC) as usize;
    call3(method_2, (this + 0x718) as u32, 0x20, 0);
    let global = read_f32(platform::rel(0x807C_A454usize));
    write_u32(this + 0x6D8, 0);
    write_u32(this + 0x6DC, 0);
    write_f32(this + 0x6E8, global);
    write_f32(this + 0x6E4, global);
    write_f32(this + 0x6E0, global);
    write_f32(this + 0x6F4, global);
    write_f32(this + 0x6F0, global);
    write_f32(this + 0x6EC, global);
    write_u32(this + 0x6F8, 0);
    write_u32(this + 0x6FC, 0);
    write_f32(this + 0x700, global);
    write_u16(this + 0x704, 0);
    write_u16(this + 0x706, 0);
    write_u16(this + 0x708, 0);
    write_u16(this + 0x70A, 0);
    write_u16(this + 0x70C, 0);
    write_f32(this + 0x710, global);
    write_u16(this + 0x714, 0x4B0);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A6630` (`d_basesNP`), 304 bytes.
pub unsafe fn step_through_800690c0_806a6630(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x3D0) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_2F10u32), platform::rel(0x807F_2EF4u32));
    write_u32(this + 0x3EC, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x3EC) as u32, platform::rel(0x807F_2F20u32));
    write_u32(stack + 8, result_3);
    call6(0x8016_9D90, (this + 0x3F0) as u32, (stack + 8) as u32, (this + 0x3D0) as u32, 0x224, 1, 0);
    call1(0x8006_4BE0, (this + 0x3F0) as u32);
    let result_6 = call2(0x8023_A270, (this + 0x3EC) as u32, platform::rel(0x807F_2F20u32));
    write_u32(this + 0x430, result_6);
    write_u32(stack, result_6);
    write_u32(stack + 4, result_3);
    call6(0x8016_7420, (this + 0x434) as u32, (stack + 4) as u32, stack as u32, (this + 0x3D0) as u32, 0, 1);
    let field_430 = read_u32(this + 0x430);
    write_u32(stack + 0xC, field_430);
    call5(0x8016_7800, (this + 0x434) as u32, (this + 0x3F0) as u32, (stack + 0xC) as u32, 0, 0);
    call3(0x8016_7B60, (this + 0x434) as u32, 0, 0);
    let global_3 = read_f32(platform::rel(0x807C_A458usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x3F0) as u32, (this + 0x434) as u32, global_3);
    let result_11 = call1(0x8006_90E0, (this + 0x3D0) as u32);
    result_11
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A6760` (`d_basesNP`), 72 bytes.
pub unsafe fn return_1_806a6760() -> u32 {
    1
}

/// Calls `0x806C1AA0`.
///
/// # Original (untabled)
/// - Address: `0x806A6770` (`d_basesNP`), 56 bytes.
pub unsafe fn call_806c1aa0_806a6770(this: usize) -> u32 {
    let field_6d8 = read_u32(this + 0x6D8);
    if (field_6d8 as i32) > 0 {
        write_u32(this + 0x6D8, field_6d8.wrapping_sub(1));
    }
    let field_6dc = read_u32(this + 0x6DC);
    if (field_6dc as i32) > 0 {
        write_u32(this + 0x6DC, field_6dc.wrapping_sub(1));
    }
    let field_6f8 = read_u32(this + 0x6F8);
    write_u32(this + 0x6F8, field_6f8.wrapping_add(1));
    let result = call2(platform::rel(0x806C_1AA0usize), this as u32, field_6f8);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A67B0` (`d_basesNP`), 252 bytes.
pub unsafe fn step_through_80064af0_806a67b0(this: usize) -> u32 {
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
    let field_70a = read_u16(this + 0x70A) as i16 as u32;
    write_u16(stack + 0x10, field_70a.wrapping_sub(0x4000) as u16);
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x14) as u32, (stack + 0xC) as u32, 1, field_70a, field_b0, field_ac);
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
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x138) as usize;
    let result_9 = call1(method, this as u32);
    result_9
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A68B0` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_80168400_806a68b0(arg3: u32) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, arg3.wrapping_add(0x3F0));
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x807F_2F20u32));
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8180, arg3.wrapping_add(0x3F0), chosen, (stack + 8) as u32);
    let result_4 = call2(0x8016_F130, (stack + 8) as u32, arg3.wrapping_add(0x474));
    result_4
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x806A6920` (`d_basesNP`), 44 bytes.
pub unsafe fn call_slot_a0_806a6920(this: usize) -> u32 {
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0xA0) as usize;
    let result = call6(method, (this + 0x5B0) as u32, platform::rel(0x807F_2F30u32), 0, (this + 0x474) as u32, 0, (this + 0xDC) as u32);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A6950` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a6950() {
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x806A6960` (`d_basesNP`), 32 bytes.
pub unsafe fn forward_to_8016c890_806a6960(arg3: u32) -> u32 {
    let result = call5(0x8016_C890, platform::rel(0x807F_2F44u32), 0, arg3.wrapping_add(0xAC), 0, 0);
    result
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x806A69D0` (`d_basesNP`), 156 bytes.
pub unsafe fn call_8016c890_806a69d0(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 <= 2 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 8, field_ac);
        write_f32(stack + 0xC, field_b0);
        write_f32(stack + 0x10, field_b4);
        write_u16(stack, 0);
        write_u16(stack + 2, 0);
        write_u16(stack + 4, 0);
        let chosen_2: f32;
        if arg4 == 2 {
            let field_e8 = read_f32(this + 0xE8);
            let global = read_f32(platform::rel(0x807C_A454usize));
            if field_e8 >= global {
                write_u16(stack + 4, 0x4000);
            } else {
                write_u16(stack + 4, 0xC000);
            }
            chosen_2 = field_e8;
        } else {
            chosen_2 = field_b0;
        }
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result = method_call(platform::rel(0x807F_2F44u32), 0, (stack + 8) as u32, stack as u32, 0, chosen_2, field_ac);
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A6C40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a6c40() {
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x806A70D0` (`d_basesNP`), 72 bytes.
pub unsafe fn test_state_806a70d0(arg3: u32, arg4: u32) -> u32 {
    let object_244 = read_u32(((arg3.wrapping_add(arg4 << 2)).wrapping_add(0x244)) as usize) as usize;
    if (object_244 as u32) != 0 {
        let vtable = read_u32(object_244) as usize;
        if (vtable as u32) != 0 {
            let field_8 = u32::from(read_u16(vtable + 8));
            if field_8.wrapping_add(0xFED8) & 0xFFFF <= 2 {
                return 1;
            }
        }
    }
    0
}

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x806A7120` (`d_basesNP`), 72 bytes.
pub unsafe fn test_state_806a7120(arg3: u32, arg4: u32) -> u32 {
    let object_244 = read_u32(((arg3.wrapping_add(arg4 << 2)).wrapping_add(0x244)) as usize) as usize;
    if (object_244 as u32) != 0 {
        let vtable = read_u32(object_244) as usize;
        if (vtable as u32) != 0 {
            let field_8 = u32::from(read_u16(vtable + 8));
            if field_8.wrapping_add(0xFED4) & 0xFFFF <= 2 {
                return 1;
            }
        }
    }
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A7170` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a7170() {
}

/// Stores 6 fields, starting at `+0x6FC`.
///
/// # Original (untabled)
/// - Address: `0x806A7460` (`d_basesNP`), 52 bytes.
pub unsafe fn copy_into_6fc_806a7460(this: usize, arg4: usize) -> f32 {
    let field_0 = read_u32(arg4);
    let field_4 = read_f32(arg4 + 4);
    let field_8 = read_u16(arg4 + 8) as i16 as u32;
    let field_a = read_u16(arg4 + 0xA) as i16 as u32;
    let field_c = read_u16(arg4 + 0xC) as i16 as u32;
    let field_10 = read_f32(arg4 + 0x10);
    write_u32(this + 0x6FC, field_0);
    write_f32(this + 0x700, field_4);
    write_u16(this + 0x704, field_8 as u16);
    write_u16(this + 0x706, field_a as u16);
    write_u16(this + 0x70C, field_c as u16);
    write_f32(this + 0x710, field_10);
    field_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A7550` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_806a7550(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x5B1, stack as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A75A0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a75a0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A7740` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_806a6a80_806a7740(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x148) as usize;
    call1(method, this as u32);
    let field_706 = read_u16(this + 0x706) as i16 as u32;
    write_u32(this + 0x6DC, field_706);
    let global = read_f32(platform::rel(0x807C_A450usize));
    write_u32(stack + 4, fctiwz(global));
    let local_c = read_u32(stack + 4);
    write_u32(this + 0x6D8, local_c & 0xFFFF);
    let result_2 = call1(platform::rel(0x806A_6A80usize), this as u32);
    let field_70c = read_u16(this + 0x70C) as i16 as u32;
    write_u16(this + 0x708, result_2 as u16);
    write_u16(this + 0x70A, result_2 as u16);
    write_u16(this + 0x70E, field_70c as u16);
    write_u32(this + 0x360, 1);
    result_2
}

/// Calls `0x806C25B0`.
///
/// # Original (untabled)
/// - Address: `0x806A77C0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c25b0_806a77c0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_25B0usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A7AC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a7ac0() {
}

/// Stores 3 fields, starting at `+0x468`.
///
/// # Original (untabled)
/// - Address: `0x806A7AD0` (`d_basesNP`), 28 bytes.
pub unsafe fn copy_into_468_806a7ad0(this: usize, arg4: usize) {
    let field_0 = read_f32(arg4);
    write_f32(this + 0x468, field_0);
    let field_4 = read_f32(arg4 + 4);
    write_f32(this + 0x46C, field_4);
    let field_8 = read_f32(arg4 + 8);
    write_f32(this + 0x470, field_8);
}

/// Stores to `+0x464`.
///
/// # Original (untabled)
/// - Address: `0x806A7AF0` (`d_basesNP`), 8 bytes.
pub unsafe fn set_464_806a7af0(this: usize, arg4: u32) {
    write_u32(this + 0x464, arg4);
}

/// Reads the field at `+0x460`.
///
/// # Original (untabled)
/// - Address: `0x806A7B00` (`d_basesNP`), 8 bytes.
pub unsafe fn get_460_806a7b00(this: usize) -> u32 {
    let field_460 = read_u32(this + 0x460);
    field_460
}

/// Writes fixed values, starting at `+0x460`.
///
/// # Original (untabled)
/// - Address: `0x806A7B10` (`d_basesNP`), 12 bytes.
pub unsafe fn reset_460_806a7b10(this: usize) {
    write_u32(this + 0x460, 1);
}

/// Reads the field at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x806A7B20` (`d_basesNP`), 12 bytes.
pub unsafe fn get_4_806a7b20(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    (field_4 >> 8) & 7
}

/// Reads the field at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x806A7B30` (`d_basesNP`), 12 bytes.
pub unsafe fn get_4_806a7b30(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    (field_4 >> 4) & 1
}

/// Reads the field at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x806A7B40` (`d_basesNP`), 12 bytes.
pub unsafe fn get_4_806a7b40(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    field_4 & 3
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A7B50` (`d_basesNP`), 368 bytes.
pub unsafe fn step_through_802b9290_806a7b50(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x718) as u32) != 0 {
            if ((this + 0x724) as u32) != 0 {
                let field_72c = read_u32(this + 0x72C);
                write_u32(this + 0x724, platform::rel(0x807E_E144u32));
                if field_72c != 0 {
                    if field_72c != 0 {
                        call2(0x802B_9290, field_72c.wrapping_sub(0x10), field_72c);
                    }
                    write_u32(this + 0x72C, 0);
                }
            }
            if ((this + 0x718) as u32) != 0 {
                let field_720 = read_u32(this + 0x720);
                write_u32(this + 0x718, platform::rel(0x807F_30F0u32));
                if field_720 != 0 {
                    call2(0x802B_9290, field_720, platform::rel(0x807F_30F0u32));
                    write_u32(this + 0x720, 0);
                }
            }
        }
        call4(0x802D_CA98, (this + 0x6E0) as u32, platform::rel(0x8060_1CD0u32), 0xC, 2);
        if (this as u32) != 0 {
            if ((this + 0x5B0) as u32) != 0 {
                write_u32(this + 0x5B0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5B0) as u32, 0x8032_9958);
                if ((this + 0x5B0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5B0) as u32, 0);
                }
            }
            if ((this + 0x488) as u32) != 0 {
                write_u32(this + 0x488, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x488) as u32, 0x8032_9958);
                if ((this + 0x488) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x488) as u32, 0);
                }
            }
            call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
            call2(0x8006_71B0, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A7EE0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_802b9250_806a7ee0(this: usize, arg4: u32) -> u32 {
    write_u32(this + 4, arg4);
    let result = call1(0x802B_9250, arg4 << 2);
    write_u32(this + 8, result);
    let vtable = read_u32(this) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method, this as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A7FB0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a7fb0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A7FC0` (`d_basesNP`), 492 bytes.
pub unsafe fn step_through_8015f7c0_806a7fc0() -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_3128usize));
    let global_2 = read_u32(platform::rel(0x807F_312Cusize));
    let global_3 = read_u32(platform::rel(0x807F_3130usize));
    let global_4 = read_u32(platform::rel(0x807F_3134usize));
    let global_5 = read_u32(platform::rel(0x807F_3138usize));
    let global_6 = read_u32(platform::rel(0x807F_313Cusize));
    let global_7 = read_u32(platform::rel(0x807F_3140usize));
    let global_8 = read_u32(platform::rel(0x807F_3144usize));
    let global_9 = read_u32(platform::rel(0x807F_3148usize));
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
    method_call(platform::rel(0x8082_BAC8u32), platform::rel(0x807F_3170u32), platform::rel(0x807F_3140u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BAC8usize), platform::rel(0x807F_31E0u32));
    write_u32(platform::rel(0x8082_BAD4usize), local_44);
    write_u32(platform::rel(0x8082_BAD8usize), local_48);
    write_u32(platform::rel(0x8082_BADCusize), local_4c);
    write_u32(platform::rel(0x8082_BAE0usize), local_38);
    write_u32(platform::rel(0x8082_BAE4usize), local_3c);
    write_u32(platform::rel(0x8082_BAE8usize), local_40);
    write_u32(platform::rel(0x8082_BAECusize), local_2c);
    write_u32(platform::rel(0x8082_BAF0usize), local_30);
    write_u32(platform::rel(0x8082_BAF4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BAC8u32), platform::rel(0x806A_81B0u32), platform::rel(0x8082_BAB8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_314Cusize));
    let global_11 = read_u32(platform::rel(0x807F_3150usize));
    let global_12 = read_u32(platform::rel(0x807F_3154usize));
    let global_13 = read_u32(platform::rel(0x807F_3158usize));
    let global_14 = read_u32(platform::rel(0x807F_315Cusize));
    let global_15 = read_u32(platform::rel(0x807F_3160usize));
    let global_16 = read_u32(platform::rel(0x807F_3164usize));
    let global_17 = read_u32(platform::rel(0x807F_3168usize));
    let global_18 = read_u32(platform::rel(0x807F_316Cusize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806A_8270usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_3 = method_call(platform::rel(0x807F_3164u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_BB04u32), platform::rel(0x807F_3190u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BB10usize), local_20);
    write_u32(platform::rel(0x8082_BB14usize), local_24);
    write_u32(platform::rel(0x8082_BB18usize), local_28);
    write_u32(platform::rel(0x8082_BB1Cusize), local_14);
    write_u32(platform::rel(0x8082_BB20usize), local_18);
    write_u32(platform::rel(0x8082_BB24usize), local_1c);
    write_u32(platform::rel(0x8082_BB28usize), local_8);
    write_u32(platform::rel(0x8082_BB2Cusize), local_c);
    write_u32(platform::rel(0x8082_BB30usize), local_10);
    write_u32(platform::rel(0x8082_BB04usize), platform::rel(0x807F_31ACu32));
    write_u32(platform::rel(0x8082_BB34usize), result_3);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_5 = method_call(platform::rel(0x8082_BB04u32), platform::rel(0x806A_8210u32), platform::rel(0x8082_BAF8u32), platform::rel(0x807F_31ACu32), local_c, local_8, local_1c, local_18);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A8280` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806a8360_806a8280(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_8360usize), field_30);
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
/// - Address: `0x806A84D0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a84d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A8750` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80067270_806a8750(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8006_7270, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806A8940` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806a8940(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A8970` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806a8970() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A8B60` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a8b60() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A8B70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a8b70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A8B80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a8b80() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A8C30` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80161d80_806a8c30(this: usize) -> u32 {
    call1(0x8016_1D80, this as u32);
    let global = read_f32(platform::rel(0x807C_A49Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807C_A470u32));
    let global_2 = read_f32(platform::rel(0x807C_A4A0usize));
    write_f32(this + 0x16C, global_2);
    write_f32(this + 0x170, global_2);
    write_u32(this + 0x184, platform::rel(0x806A_8B90u32));
    write_u32(this + 0x77C, 0);
    write_u32(this + 0x774, 0);
    write_u32(this + 0x778, 0xA);
    write_u32(this + 0x780, 0);
    write_u32(this + 0x784, 0);
    write_u32(this + 0x788, 0);
    call7(0x8006_D090, (this + 0x1EC) as u32, this as u32, (this + 0x780) as u32, 0, 0, 0, platform::rel(0x806A_8B90u32));
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x8082_BB88u32));
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x80);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A8D10` (`d_basesNP`), 68 bytes.
pub unsafe fn step_through_801620d0_806a8d10(this: usize) -> u32 {
    call1(0x8016_20D0, this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x806A8D60` (`d_basesNP`), 40 bytes.
pub unsafe fn forward_to_8008c380_806a8d60(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x148));
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806A8D90` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_806a8d90(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    1
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806A8DC0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_806a8dc0(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Stores 3 fields, starting at `+0x774`.
///
/// # Original (untabled)
/// - Address: `0x806A8EA0` (`d_basesNP`), 40 bytes.
pub unsafe fn copy_into_774_806a8ea0(this: usize) -> f32 {
    let field_77c = read_u32(this + 0x77C);
    let global = read_f32(platform::rel(0x807C_A4E0usize));
    let global_2 = read_f32(platform::rel(0x807C_A4ACusize));
    write_u32(this + 0x774, field_77c);
    write_f32(this + 0xEC, global);
    write_f32(this + 0x114, global_2);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A8ED0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a8ed0() {
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806A9020` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80162510_806a9020(arg3: u32) -> u32 {
    let result = call1(0x8016_2510, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A9030` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a9030() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A9040` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a9040() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806A9050` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806a9050() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A9060` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806a9060() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9070` (`d_basesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_806a9070(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x64C) as u32) != 0 {
            if ((this + 0x64C) as u32) != 0 {
                write_u32(this + 0x64C, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x64C) as u32, 0x8032_9958);
                if ((this + 0x64C) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x64C) as u32, 0);
                }
            }
        }
        if ((this + 0x524) as u32) != 0 {
            if ((this + 0x524) as u32) != 0 {
                write_u32(this + 0x524, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x524) as u32, 0x8032_9958);
                if ((this + 0x524) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x524) as u32, 0);
                }
            }
        }
        call2(0x8009_5130, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9140` (`d_basesNP`), 648 bytes.
pub unsafe fn step_through_8015f7c0_806a9140() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_3780usize));
    let global_2 = read_u32(platform::rel(0x807F_3784usize));
    let global_3 = read_u32(platform::rel(0x807F_3788usize));
    let global_4 = read_u32(platform::rel(0x807F_378Cusize));
    let global_5 = read_u32(platform::rel(0x807F_3790usize));
    let global_6 = read_u32(platform::rel(0x807F_3794usize));
    let global_7 = read_u32(platform::rel(0x807F_3798usize));
    let global_8 = read_u32(platform::rel(0x807F_379Cusize));
    let global_9 = read_u32(platform::rel(0x807F_37A0usize));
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
    method_call(platform::rel(0x8082_BB48u32), platform::rel(0x807F_37ECu32), platform::rel(0x807F_3798u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_BB48usize), platform::rel(0x807F_3850u32));
    write_u32(platform::rel(0x8082_BB54usize), local_68);
    write_u32(platform::rel(0x8082_BB58usize), local_6c);
    write_u32(platform::rel(0x8082_BB5Cusize), local_70);
    write_u32(platform::rel(0x8082_BB60usize), local_5c);
    write_u32(platform::rel(0x8082_BB64usize), local_60);
    write_u32(platform::rel(0x8082_BB68usize), local_64);
    write_u32(platform::rel(0x8082_BB6Cusize), local_50);
    write_u32(platform::rel(0x8082_BB70usize), local_54);
    write_u32(platform::rel(0x8082_BB74usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BB48u32), platform::rel(0x806A_93D0u32), platform::rel(0x8082_BB38u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_37A4usize));
    let global_11 = read_u32(platform::rel(0x807F_37A8usize));
    let global_12 = read_u32(platform::rel(0x807F_37ACusize));
    let global_13 = read_u32(platform::rel(0x807F_37B0usize));
    let global_14 = read_u32(platform::rel(0x807F_37B4usize));
    let global_15 = read_u32(platform::rel(0x807F_37B8usize));
    let global_16 = read_u32(platform::rel(0x807F_37BCusize));
    let global_17 = read_u32(platform::rel(0x807F_37C0usize));
    let global_18 = read_u32(platform::rel(0x807F_37C4usize));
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
    method_call(platform::rel(0x8082_BB88u32), platform::rel(0x807F_3810u32), platform::rel(0x807F_37BCu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BB88usize), platform::rel(0x807F_3884u32));
    write_u32(platform::rel(0x8082_BB94usize), local_44);
    write_u32(platform::rel(0x8082_BB98usize), local_48);
    write_u32(platform::rel(0x8082_BB9Cusize), local_4c);
    write_u32(platform::rel(0x8082_BBA0usize), local_38);
    write_u32(platform::rel(0x8082_BBA4usize), local_3c);
    write_u32(platform::rel(0x8082_BBA8usize), local_40);
    write_u32(platform::rel(0x8082_BBACusize), local_2c);
    write_u32(platform::rel(0x8082_BBB0usize), local_30);
    write_u32(platform::rel(0x8082_BBB4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BB88u32), platform::rel(0x806A_9430u32), platform::rel(0x8082_BB78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_37C8usize));
    let global_20 = read_u32(platform::rel(0x807F_37CCusize));
    let global_21 = read_u32(platform::rel(0x807F_37D0usize));
    let global_22 = read_u32(platform::rel(0x807F_37D4usize));
    let global_23 = read_u32(platform::rel(0x807F_37D8usize));
    let global_24 = read_u32(platform::rel(0x807F_37DCusize));
    let global_25 = read_u32(platform::rel(0x807F_37E0usize));
    let global_26 = read_u32(platform::rel(0x807F_37E4usize));
    let global_27 = read_u32(platform::rel(0x807F_37E8usize));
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
    method_call(platform::rel(0x8082_BBC8u32), platform::rel(0x807F_3830u32), platform::rel(0x807F_37E0u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BBC8usize), platform::rel(0x807F_3884u32));
    write_u32(platform::rel(0x8082_BBD4usize), local_20);
    write_u32(platform::rel(0x8082_BBD8usize), local_24);
    write_u32(platform::rel(0x8082_BBDCusize), local_28);
    write_u32(platform::rel(0x8082_BBE0usize), local_14);
    write_u32(platform::rel(0x8082_BBE4usize), local_18);
    write_u32(platform::rel(0x8082_BBE8usize), local_1c);
    write_u32(platform::rel(0x8082_BBECusize), global_19);
    write_u32(platform::rel(0x8082_BBF0usize), local_c);
    write_u32(platform::rel(0x8082_BBF4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_BBC8u32), platform::rel(0x806A_9430u32), platform::rel(0x8082_BBB8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9490` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806a9490(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806A9520` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a9520(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806A9640` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806a9640(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9A00` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_virtual_806a9a00(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x2B4) as usize;
    call1(method_2, this as u32);
    let object_60_3 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60_3 + 0xD4) as usize;
    call2(method_3, this as u32, platform::rel(0x8082_BC04u32));
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x1C) as usize;
    call1(method_4, (this + 0x394) as u32);
    write_u32(this + 0x360, 1);
    1
}

/// Runs 24 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9A90` (`d_basesNP`), 612 bytes.
pub unsafe fn step_through_800690c0_806a9a90(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_38D8u32), platform::rel(0x807F_38C4u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_38D8u32));
    write_u32(stack + 0x24, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 0x24) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x544) as u32);
    let result_6 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_38E0u32));
    write_u32(stack + 0x1C, result_6);
    write_u32(stack + 0x20, result_3);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 0x20) as u32, (stack + 0x1C) as u32, (this + 0x524) as u32, 0);
    let result_8 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_38ECu32));
    write_u32(stack + 0x18, result_8);
    call6(0x8016_9D90, (this + 0x5BC) as u32, (stack + 0x18) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x5BC) as u32);
    let result_11 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3900u32));
    write_u32(stack + 0x10, result_11);
    write_u32(stack + 0x14, result_8);
    call5(0x8016_50D0, (this + 0x5FC) as u32, (stack + 0x14) as u32, (stack + 0x10) as u32, (this + 0x524) as u32, 0);
    let global_3 = read_u32(0x8042_A038);
    let result_13 = call3(0x800D_F180, global_3.wrapping_add(4), platform::rel(0x807F_3928u32), platform::rel(0x807F_3910u32));
    write_u32(this + 0x634, result_13);
    let result_14 = call2(0x8023_9E30, (this + 0x634) as u32, platform::rel(0x807F_3928u32));
    write_u32(stack + 0xC, result_14);
    call6(0x8016_9D90, (this + 0x638) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0x16B, 1, 0);
    let object_63c = read_u32(this + 0x63C) as usize;
    let chosen: u32;
    if (object_63c as u32) != 0 {
        write_u32(stack + 8, 0x802F_8FF0);
        let vtable = read_u32(object_63c) as usize;
        let method = read_u32(vtable + 8) as usize;
        let result_16 = call2(method, object_63c as u32, (stack + 8) as u32);
        let chosen_2: u32;
        if result_16 != 0 {
            chosen_2 = 1;
        } else {
            chosen_2 = 0;
        }
        chosen = chosen_2;
    } else {
        chosen = 0;
    }
    let chosen_3: u32;
    if chosen != 0 {
        chosen_3 = object_63c as u32;
    } else {
        chosen_3 = 0;
    }
    let vtable_2 = read_u32(chosen_3 as usize) as usize;
    let method_2 = read_u32(vtable_2 + 0x20) as usize;
    call3(method_2, chosen_3, 0x0003_0001, 0);
    let result_18 = call1(0x8016_8400, (this + 0x638) as u32);
    write_u32(stack + 0x28, result_18);
    let result_19 = call2(0x8023_B200, (stack + 0x28) as u32, platform::rel(0x807F_3930u32));
    let chosen_4: u32;
    if result_19 != 0 {
        let field_c = read_u32(result_19.wrapping_add(0xC) as usize);
        chosen_4 = field_c;
    } else {
        chosen_4 = 0;
    }
    call3(0x8000_D660, (this + 0x638) as u32, chosen_4, 0);
    call1(0x8006_4C00, (this + 0x638) as u32);
    let result_22 = call2(0x8023_A0B0, (this + 0x634) as u32, platform::rel(0x807F_3938u32));
    write_u32(stack, result_22);
    write_u32(stack + 4, result_14);
    call5(0x8016_50D0, (this + 0x678) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    let result_24 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_24
}

/// Stores 12 fields, starting at `+0x6B0`.
///
/// # Original (untabled)
/// - Address: `0x806A9D00` (`d_basesNP`), 100 bytes.
pub unsafe fn copy_into_6b0_806a9d00(this: usize) -> u32 {
    let field_ac = read_f32(this + 0xAC);
    let field_120 = read_u32(this + 0x120);
    let global = read_f32(platform::rel(0x807C_A4ECusize));
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x6B0, field_ac);
    write_f32(this + 0x6B4, field_b0);
    write_f32(this + 0x6B8, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u32(this + 0x380, 3);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u16(this + 0x6BC, 0);
    write_u32(this + 0x6C0, 0);
    write_u32(this + 0x6C4, 0xFFFF_FFFF);
    write_f32(this + 0x858, field_ac);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9D70` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806a9d70(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2B8) as usize;
    call1(method_2, this as u32);
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806A9DD0` (`d_basesNP`), 208 bytes.
pub unsafe fn step_through_801c0bd0_806a9dd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack + 8, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 8) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A170, (this + 0x5BC) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x5BC) as u32, (this + 0xDC) as u32);
    call2(0x8016_A170, (this + 0x638) as u32, (this + 0x7C) as u32);
    let global = read_f32(platform::rel(0x807C_A4F4usize));
    let method_call = platform::guest_fn!(0x8016_A130, fn(u32, u32, f32, f32, f32) -> u32);
    let result_10 = method_call((this + 0x638) as u32, platform::rel(0x807C_A4E8u32), global, global, global);
    result_10
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806A9F40` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806a9f40() -> u32 {
    1
}

/// Calls `0x80168230`.
///
/// # Original (untabled)
/// - Address: `0x806AA140` (`d_basesNP`), 72 bytes.
pub unsafe fn call_80168230_806aa140(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call3(0x8016_8230, arg4.wrapping_add(0x544), 1, stack as u32);
    let local_8 = read_f32(stack);
    write_f32(this, local_8);
    let local_c = read_f32(stack + 4);
    write_f32(this + 4, local_c);
    result
}

/// Calls the virtual method in slot `+0x2BC`.
///
/// # Original (untabled)
/// - Address: `0x806AA1F0` (`d_basesNP`), 84 bytes.
pub unsafe fn call_slot_2bc_806aa1f0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2BC) as usize;
    let result = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    ((field_7fbd3e60 as i8 as u32).wrapping_mul(result)) as i16 as u32
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x806AA250` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8192_806aa250() -> u32 {
    0x2000
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AA260` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8023a0b0_806aa260(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_38E0u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 0);
    let global = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3900u32));
    write_u32(stack, result_5);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, stack as u32, 0);
    let global_3 = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x5FC) as u32, global_4);
    let result_9 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let field_120 = read_u32(this + 0x120);
    write_u8(this + 0x348, result_9 as u8);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u8(this + 0x124, 0);
    field_120 & 0xFFFF_FFF7
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AA350` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806aa350() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AA360` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_806aa190_806aa360(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x1C) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x2C4) as usize;
    let result_3 = call1(method_3, this as u32);
    let result_4 = call2(platform::rel(0x806A_A190usize), this as u32, result_3 as i16 as u32);
    result_4
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x806AA3E0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_806aa3e0() -> u32 {
    0x800
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AA3F0` (`d_basesNP`), 392 bytes.
pub unsafe fn step_through_8023a0b0_806aa3f0(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3938u32));
    write_u32(stack + 8, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 8) as u32, 1);
    let global = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3948u32));
    write_u32(stack + 4, result_5);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, (stack + 4) as u32, 1);
    let global_3 = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x5FC) as u32, global_4);
    let result_9 = call2(0x8023_A0B0, (this + 0x634) as u32, platform::rel(0x807F_3938u32));
    write_u32(stack, result_9);
    call4(0x8016_51F0, (this + 0x678) as u32, (this + 0x638) as u32, stack as u32, 1);
    let global_5 = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x638) as u32, (this + 0x678) as u32, global_5);
    let global_6 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x678) as u32, global_6);
    let global_7 = read_f32(platform::rel(0x807C_A514usize));
    let field_6b8 = read_f32(this + 0x6B8);
    let global_8 = read_f32(platform::rel(0x807C_A53Cusize));
    let global_9 = read_f32(platform::rel(0x807C_A540usize));
    let field_6b4 = read_f32(this + 0x6B4);
    let field_6b0 = read_f32(this + 0x6B0);
    let field_120 = read_u32(this + 0x120);
    let global_10 = read_u16(0x8042_C1A4) as i16 as u32;
    write_u16(this + 0x500, 0x78);
    write_f32(this + 0xAC, fadds(f64::from(field_6b0), f64::from(global_8)));
    write_f32(this + 0xB0, fadds(f64::from(field_6b4), f64::from(global_9)));
    write_f32(this + 0xB4, fadds(f64::from(field_6b8), f64::from(global_7)));
    write_u8(this + 0x348, 0);
    write_u16(this + 0x102, global_10 as u16);
    write_u8(this + 0x124, 1);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u32(this + 0x360, 1);
    write_f32(stack + 0x18, global_8);
    write_f32(stack + 0x1C, global_9);
    write_f32(stack + 0x20, global_7);
    write_f32(stack + 0xC, fadds(f64::from(field_6b0), f64::from(global_8)));
    write_f32(stack + 0x10, fadds(f64::from(field_6b4), f64::from(global_9)));
    write_f32(stack + 0x14, fadds(f64::from(field_6b8), f64::from(global_7)));
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AA580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806aa580() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AA770` (`d_basesNP`), 280 bytes.
pub unsafe fn step_through_8023a0b0_806aa770(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3960u32));
    write_u32(stack + 8, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 8) as u32, 1);
    let global = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3970u32));
    write_u32(stack + 4, result_5);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, (stack + 4) as u32, 1);
    let global_3 = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x5FC) as u32, global_4);
    let result_9 = call2(0x8023_A0B0, (this + 0x634) as u32, platform::rel(0x807F_3960u32));
    write_u32(stack, result_9);
    call4(0x8016_51F0, (this + 0x678) as u32, (this + 0x638) as u32, stack as u32, 1);
    let global_5 = read_f32(platform::rel(0x807C_A514usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x638) as u32, (this + 0x678) as u32, global_5);
    let global_6 = read_f32(platform::rel(0x807C_A52Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result_12 = method_call((this + 0x678) as u32, global_6);
    write_u32(this + 0x360, 1);
    result_12
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AA890` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806aa890() {
}

/// Runs 32 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AA8A0` (`d_basesNP`), 752 bytes.
pub unsafe fn step_through_8016a1a0_806aa8a0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x1C) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    let object_638 = read_u32(this + 0x638) as usize;
    let method_3 = read_u32(object_638 + 0x1C) as usize;
    call1(method_3, (this + 0x638) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_4 = read_u32(object_60 + 0x2B8) as usize;
    call1(method_4, this as u32);
    let result_5 = call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let field_360 = read_u32(this + 0x360);
    let chosen: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let field_500 = u32::from(read_u16(this + 0x500));
            if field_500 == 0 {
                let field_6c4 = read_u32(this + 0x6C4);
                if field_6c4 == 0 {
                    let result_6 = call2(0x8016_2D50, 0x131, 0);
                    call1(platform::rel(0x80C2_EBE0usize), result_6);
                } else {
                    if field_6c4 == 1 {
                        let result_8 = call2(0x8016_2D50, 0x132, 0);
                        call1(platform::rel(0x80C3_0940usize), result_8);
                    }
                }
                let global = read_u32(0x8042_9D60);
                call2(0x8006_A4B0, (stack + 0x10) as u32, (this + 0x6B0) as u32);
                call4(0x8019_8C30, global, 0x5AB, (stack + 0x10) as u32, 0);
                let field_360_2 = read_u32(this + 0x360);
                write_u16(this + 0x500, 0x64);
                write_u32(this + 0x360, field_360_2.wrapping_add(1));
                return field_360_2;
            }
            return result_5;
        }
        if field_360 == 3 {
            let field_500_2 = u32::from(read_u16(this + 0x500));
            if field_500_2 == 0 {
                write_u32(this + 0x6C0, 1);
            }
            return result_5;
        }
        chosen = result_5;
    } else {
        let global_2 = read_f32(platform::rel(0x807C_A544usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_12 = method_call((this + 0x678) as u32, global_2);
        if result_12 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0x70) as usize;
            call2(method_5, (stack + 0x30) as u32, this as u32);
            let global_3 = read_u32(0x8042_9D5C);
            call2(0x8006_A3F0, (stack + 0x20) as u32, (stack + 0x30) as u32);
            call4(0x8019_7F00, global_3, 0x4E7, (stack + 0x20) as u32, 0);
        } else {
            let global_4 = read_f32(platform::rel(0x807C_A548usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_16 = method_call((this + 0x678) as u32, global_4);
            if result_16 != 0 {
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method_6 = read_u32(object_60_3 + 0x70) as usize;
                call2(method_6, (stack + 0x28) as u32, this as u32);
                let global_5 = read_u32(0x8042_9D5C);
                call2(0x8006_A3F0, (stack + 0x18) as u32, (stack + 0x28) as u32);
                call4(0x8019_7F00, global_5, 0x4E6, (stack + 0x18) as u32, 0);
            }
        }
        let result_20 = call1(0x8016_9020, (this + 0x584) as u32);
        if result_20 != 0 {
            let result_21 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3988u32));
            write_u32(stack + 8, result_21);
            call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 8) as u32, 0);
            let global_6 = read_f32(platform::rel(0x807C_A514usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x544) as u32, (this + 0x584) as u32, global_6);
            let global_7 = read_f32(platform::rel(0x807C_A52Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x584) as u32, global_7);
            let result_25 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_399Cu32));
            write_u32(stack + 4, result_25);
            call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, (stack + 4) as u32, 0);
            let global_8 = read_f32(platform::rel(0x807C_A514usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_8);
            let global_9 = read_f32(platform::rel(0x807C_A52Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x5FC) as u32, global_9);
            let result_29 = call2(0x8023_A0B0, (this + 0x634) as u32, platform::rel(0x807F_3988u32));
            write_u32(stack, result_29);
            call4(0x8016_51F0, (this + 0x678) as u32, (this + 0x638) as u32, stack as u32, 0);
            let global_10 = read_f32(platform::rel(0x807C_A514usize));
            let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
            method_call((this + 0x638) as u32, (this + 0x678) as u32, global_10);
            let global_11 = read_f32(platform::rel(0x807C_A52Cusize));
            let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
            method_call((this + 0x678) as u32, global_11);
            let field_360_3 = read_u32(this + 0x360);
            write_u16(this + 0x500, 0xF);
            write_u32(this + 0x360, field_360_3.wrapping_add(1));
            return field_360_3;
        }
        chosen = result_20;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AAD10` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806aad10() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AAF60` (`d_basesNP`), 888 bytes.
pub unsafe fn step_through_806a9700_806aaf60() -> u32 {
    // The original's frame of 0xc0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 46]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_3D84usize));
    let global_2 = read_u32(platform::rel(0x807F_3D88usize));
    let global_3 = read_u32(platform::rel(0x807F_3D8Cusize));
    let global_4 = read_u32(platform::rel(0x807F_3D90usize));
    let global_5 = read_u32(platform::rel(0x807F_3D94usize));
    let global_6 = read_u32(platform::rel(0x807F_3D98usize));
    let global_7 = read_u32(platform::rel(0x807F_3D9Cusize));
    let global_8 = read_u32(platform::rel(0x807F_3DA0usize));
    let global_9 = read_u32(platform::rel(0x807F_3DA4usize));
    write_u32(stack + 0x6C, global);
    write_u32(stack + 0x70, global_2);
    write_u32(stack + 0x74, global_3);
    write_u32(stack + 0x78, global_4);
    write_u32(stack + 0x7C, global_5);
    write_u32(stack + 0x80, global_6);
    write_u32(stack + 0x84, global_7);
    write_u32(stack + 0x88, global_8);
    write_u32(stack + 0x8C, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806A_9700usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_3D9Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_BC04u32), platform::rel(0x807F_3E14u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x8082_BC10usize), local_8c);
    write_u32(platform::rel(0x8082_BC14usize), local_90);
    write_u32(platform::rel(0x8082_BC18usize), local_94);
    write_u32(platform::rel(0x8082_BC1Cusize), local_80);
    write_u32(platform::rel(0x8082_BC20usize), local_84);
    write_u32(platform::rel(0x8082_BC24usize), local_88);
    write_u32(platform::rel(0x8082_BC28usize), local_74);
    write_u32(platform::rel(0x8082_BC2Cusize), local_78);
    write_u32(platform::rel(0x8082_BC30usize), local_7c);
    write_u32(platform::rel(0x8082_BC04usize), platform::rel(0x807F_3ED0u32));
    write_u32(platform::rel(0x8082_BC34usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BC04u32), platform::rel(0x806A_B340u32), platform::rel(0x8082_BBF8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x807F_3DA8usize));
    let global_11 = read_u32(platform::rel(0x807F_3DACusize));
    let global_12 = read_u32(platform::rel(0x807F_3DB0usize));
    let global_13 = read_u32(platform::rel(0x807F_3DB4usize));
    let global_14 = read_u32(platform::rel(0x807F_3DB8usize));
    let global_15 = read_u32(platform::rel(0x807F_3DBCusize));
    let global_16 = read_u32(platform::rel(0x807F_3DC0usize));
    let global_17 = read_u32(platform::rel(0x807F_3DC4usize));
    let global_18 = read_u32(platform::rel(0x807F_3DC8usize));
    write_u32(stack + 0x48, global_10);
    write_u32(stack + 0x4C, global_11);
    write_u32(stack + 0x50, global_12);
    write_u32(stack + 0x54, global_13);
    write_u32(stack + 0x58, global_14);
    write_u32(stack + 0x5C, global_15);
    write_u32(stack + 0x60, global_16);
    write_u32(stack + 0x64, global_17);
    write_u32(stack + 0x68, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806A_9710usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_3DC0u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_BC44u32), platform::rel(0x807F_3E40u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_BC50usize), local_68);
    write_u32(platform::rel(0x8082_BC54usize), local_6c);
    write_u32(platform::rel(0x8082_BC58usize), local_70);
    write_u32(platform::rel(0x8082_BC5Cusize), local_5c);
    write_u32(platform::rel(0x8082_BC60usize), local_60);
    write_u32(platform::rel(0x8082_BC64usize), local_64);
    write_u32(platform::rel(0x8082_BC68usize), local_50);
    write_u32(platform::rel(0x8082_BC6Cusize), local_54);
    write_u32(platform::rel(0x8082_BC70usize), local_58);
    write_u32(platform::rel(0x8082_BC44usize), platform::rel(0x807F_3ED0u32));
    write_u32(platform::rel(0x8082_BC74usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BC44u32), platform::rel(0x806A_B340u32), platform::rel(0x8082_BC38u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x807F_3DCCusize));
    let global_20 = read_u32(platform::rel(0x807F_3DD0usize));
    let global_21 = read_u32(platform::rel(0x807F_3DD4usize));
    let global_22 = read_u32(platform::rel(0x807F_3DD8usize));
    let global_23 = read_u32(platform::rel(0x807F_3DDCusize));
    let global_24 = read_u32(platform::rel(0x807F_3DE0usize));
    let global_25 = read_u32(platform::rel(0x807F_3DE4usize));
    let global_26 = read_u32(platform::rel(0x807F_3DE8usize));
    let global_27 = read_u32(platform::rel(0x807F_3DECusize));
    write_u32(stack + 0x24, global_19);
    write_u32(stack + 0x28, global_20);
    write_u32(stack + 0x2C, global_21);
    write_u32(stack + 0x30, global_22);
    write_u32(stack + 0x34, global_23);
    write_u32(stack + 0x38, global_24);
    write_u32(stack + 0x3C, global_25);
    write_u32(stack + 0x40, global_26);
    write_u32(stack + 0x44, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806A_9720usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_3DE4u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_BC84u32), platform::rel(0x807F_3E70u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BC90usize), local_44);
    write_u32(platform::rel(0x8082_BC94usize), local_48);
    write_u32(platform::rel(0x8082_BC98usize), local_4c);
    write_u32(platform::rel(0x8082_BC9Cusize), local_38);
    write_u32(platform::rel(0x8082_BCA0usize), local_3c);
    write_u32(platform::rel(0x8082_BCA4usize), local_40);
    write_u32(platform::rel(0x8082_BCA8usize), local_2c);
    write_u32(platform::rel(0x8082_BCACusize), local_30);
    write_u32(platform::rel(0x8082_BCB0usize), local_34);
    write_u32(platform::rel(0x8082_BC84usize), platform::rel(0x807F_3ED0u32));
    write_u32(platform::rel(0x8082_BCB4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BC84u32), platform::rel(0x806A_B340u32), platform::rel(0x8082_BC78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x807F_3DF0usize));
    let global_29 = read_u32(platform::rel(0x807F_3DF4usize));
    let global_30 = read_u32(platform::rel(0x807F_3DF8usize));
    let global_31 = read_u32(platform::rel(0x807F_3DFCusize));
    let global_32 = read_u32(platform::rel(0x807F_3E00usize));
    let global_33 = read_u32(platform::rel(0x807F_3E04usize));
    let global_34 = read_u32(platform::rel(0x807F_3E08usize));
    let global_35 = read_u32(platform::rel(0x807F_3E0Cusize));
    let global_36 = read_u32(platform::rel(0x807F_3E10usize));
    write_u32(stack, global_28);
    write_u32(stack + 4, global_29);
    write_u32(stack + 8, global_30);
    write_u32(stack + 0xC, global_31);
    write_u32(stack + 0x10, global_32);
    write_u32(stack + 0x14, global_33);
    write_u32(stack + 0x18, global_34);
    write_u32(stack + 0x1C, global_35);
    write_u32(stack + 0x20, global_36);
    let method_call = platform::guest_fn!(platform::rel(0x806A_9730usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_10 = method_call(platform::rel(0x807F_3E08u32), global_35, global_34, global_33, global_32, global_31, global_30, global_29);
    call2(0x8015_F7C0, platform::rel(0x8082_BCC4u32), platform::rel(0x807F_3EA0u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BCD0usize), local_20);
    write_u32(platform::rel(0x8082_BCD4usize), local_24);
    write_u32(platform::rel(0x8082_BCD8usize), local_28);
    write_u32(platform::rel(0x8082_BCDCusize), local_14);
    write_u32(platform::rel(0x8082_BCE0usize), local_18);
    write_u32(platform::rel(0x8082_BCE4usize), local_1c);
    write_u32(platform::rel(0x8082_BCE8usize), local_8);
    write_u32(platform::rel(0x8082_BCECusize), local_c);
    write_u32(platform::rel(0x8082_BCF0usize), local_10);
    write_u32(platform::rel(0x8082_BCC4usize), platform::rel(0x807F_3ED0u32));
    write_u32(platform::rel(0x8082_BCF4usize), result_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x8082_BCC4u32), platform::rel(0x806A_B340u32), platform::rel(0x8082_BCB8u32), local_c, local_8, local_1c, local_18, local_14);
    result_12
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806AB2E0` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806ab2e0(arg3: u32, arg4: u32) {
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
/// - Address: `0x806AB3A0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806ab480_806ab3a0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_B480usize), field_30);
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
/// - Address: `0x806AB5F0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ab5f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Stores 2 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x806AB8C0` (`d_basesNP`), 24 bytes.
pub unsafe fn copy_into_0_806ab8c0(this: usize) {
    let global = read_f32(platform::rel(0x807C_A59Cusize));
    write_u32(this, 0);
    write_f32(this + 4, global);
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806AB940` (`d_basesNP`), 116 bytes.
pub unsafe fn destroy_806ab940(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x806A_B8E0u32), 8, 6);
        call2(0x8019_7380, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806AB9C0` (`d_basesNP`), 124 bytes.
pub unsafe fn destroy_806ab9c0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3 != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x74), platform::rel(0x806A_B8E0u32), 8, 6);
                call2(0x8019_7380, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x802B_9280, arg3);
        }
    }
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ABA40` (`d_basesNP`), 384 bytes.
pub unsafe fn step_through_802dca98_806aba40(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x8B4) != 0 {
            if arg3.wrapping_add(0x8B4) != 0 {
                if arg3.wrapping_add(0x8B4) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x928), platform::rel(0x806A_B8E0u32), 8, 6);
                    call2(0x8019_7380, arg3.wrapping_add(0x8B4), 0);
                }
            }
        }
        if arg3.wrapping_add(0x79C) != 0 {
            if arg3.wrapping_add(0x79C) != 0 {
                call2(0x802D_7B20, arg3.wrapping_add(0x79C), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x784), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x6DC), platform::rel(0x8068_5BA0u32), 0x18, 7);
        if arg3.wrapping_add(0x6C0) != 0 {
            if arg3.wrapping_add(0x6C0) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x6CC), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x6C0), 0);
            }
        }
        call2(0x800E_8160, arg3.wrapping_add(0x6A8), 0xFFFF_FFFF);
        call4(0x802D_CA98, arg3.wrapping_add(0x660), platform::rel(0x8068_5BA0u32), 0x18, 3);
        if arg3.wrapping_add(0x644) != 0 {
            if arg3.wrapping_add(0x644) != 0 {
                call2(0x802B_E7C0, arg3.wrapping_add(0x650), 0xFFFF_FFFF);
                call2(0x802B_E7C0, arg3.wrapping_add(0x644), 0);
            }
        }
        if arg3.wrapping_add(0x5FC) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x5FC), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x5BC), 0xFFFF_FFFF);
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

/// Computes a result from memory.
///
/// # Original (untabled)
/// - Address: `0x806ABC10` (`d_basesNP`), 28 bytes.
pub unsafe fn query_0_806abc10(this: usize) -> u32 {
    let field_784 = read_f32(this + 0x784);
    let global = read_f32(platform::rel(0x807C_A5A4usize));
    u32::from(field_784 > global)
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ABC30` (`d_basesNP`), 160 bytes.
pub unsafe fn step_through_800e85a0_806abc30(this: usize) -> f32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, platform::rel(0x8082_BD84u32));
    let chosen: f32;
    if result_2 != 0 {
        let field_784 = read_f32(this + 0x784);
        let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, f32) -> f32);
        let result_3 = method_call((this + 0x6C0) as u32, field_784);
        let global = read_f32(platform::rel(0x807C_A5A0usize));
        write_f32(this + 0x8B0, result_3);
        if !(result_3 < global) {
            let _ = read_f32(platform::rel(0x807C_A59Cusize));
        }
        let field_8b0 = read_f32(this + 0x8B0);
        chosen = field_8b0;
    } else {
        let global_3 = read_f32(platform::rel(0x807C_A5A0usize));
        chosen = global_3;
    }
    chosen
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ABD60` (`d_basesNP`), 328 bytes.
pub unsafe fn step_through_800690c0_806abd60(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8037_7C48);
    call5(0x8006_90C0, (this + 0x524) as u32, 0xFFFF_FFFF, global, 0, 0x20);
    let global_2 = read_u32(0x8042_A038);
    let result_2 = call3(0x800D_F180, global_2.wrapping_add(4), platform::rel(0x807F_3F58u32), platform::rel(0x807F_3F44u32));
    write_u32(this + 0x540, result_2);
    let result_3 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_3F58u32));
    write_u32(stack + 0x14, result_3);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 0x14) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x544) as u32);
    let result_6 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3F60u32));
    write_u32(stack + 0xC, result_6);
    write_u32(stack + 0x10, result_3);
    call5(0x8016_50D0, (this + 0x584) as u32, (stack + 0x10) as u32, (stack + 0xC) as u32, (this + 0x524) as u32, 0);
    let result_8 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x807F_3F6Cu32));
    write_u32(stack + 8, result_8);
    call6(0x8016_9D90, (this + 0x5BC) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x12B, 1, 0);
    call1(0x8006_4C00, (this + 0x5BC) as u32);
    let result_11 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3F80u32));
    write_u32(stack, result_11);
    write_u32(stack + 4, result_8);
    call5(0x8016_50D0, (this + 0x5FC) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    let result_13 = call1(0x8006_90E0, (this + 0x524) as u32);
    result_13
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ABEB0` (`d_basesNP`), 156 bytes.
pub unsafe fn step_through_806ac260_806abeb0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_A58Cusize));
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    write_f32(this + 0x634, field_ac);
    write_f32(this + 0x638, field_b0);
    write_f32(this + 0x63C, field_b4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u32(this + 0x380, 3);
    let method_call = platform::guest_fn!(platform::rel(0x806A_C260usize), fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x807C_A588u32), field_b0, field_ac, global);
    let field_120 = read_u32(this + 0x120);
    let global_2 = read_f32(platform::rel(0x807C_A5A0usize));
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u16(this + 0x640, 0);
    write_f32(this + 0x8B0, global_2);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B0) as usize;
    call2(method, this as u32, field_120);
    1
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ABF50` (`d_basesNP`), 300 bytes.
pub unsafe fn step_through_801c0bd0_806abf50(this: usize) -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack + 8, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 8) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 4) as u32);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    write_u16(stack + 0xC, 0);
    write_u16(stack + 0xE, 0);
    write_u16(stack + 0x10, 0);
    call3(0x8016_8180, (this + 0x544) as u32, 0xF, (stack + 0x50) as u32);
    let global = read_f32(platform::rel(0x807C_A5A0usize));
    let global_2 = read_f32(platform::rel(0x807C_A5A8usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global, global_2, global);
    call3(0x801C_0540, (stack + 0x50) as u32, (stack + 0x20) as u32, (stack + 0x50) as u32);
    call2(0x8016_F130, (stack + 0x50) as u32, (stack + 0x14) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    if field_348 == 0 {
        chosen = 0x4000;
    } else {
        chosen = 0xFFFF_C000;
    }
    write_u16(stack + 0xE, chosen as u16);
    let object_79c = read_u32(this + 0x79C) as usize;
    let method = read_u32(object_79c + 0xB0) as usize;
    let result_12 = call4(method, (this + 0x79C) as u32, (stack + 0x14) as u32, (stack + 0xC) as u32, 0);
    result_12
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC080` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806ac080(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x2B0) as usize;
    call1(method_2, this as u32);
    1
}

/// Runs 13 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC0E0` (`d_basesNP`), 260 bytes.
pub unsafe fn step_through_801c0bd0_806ac0e0(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let field_b4 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_ac, field_b0, field_b4);
    let field_104 = u32::from(read_u16(this + 0x104));
    write_u16(stack + 0x14, field_104 as u16);
    call2(0x8016_EEF0, (this + 0x7C) as u32, (stack + 0x14) as u32);
    let field_100 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 0x10, field_100 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, (stack + 0x10) as u32);
    let field_102 = u32::from(read_u16(this + 0x102));
    write_u16(stack + 0xC, field_102 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 0xC) as u32);
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let field_ac_2 = read_f32(this + 0xAC);
    let field_b0_2 = read_f32(this + 0xB0);
    let field_b4_2 = read_f32(this + 0xB4);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x18) as u32, field_ac_2, field_b0_2, field_b4_2);
    let field_104_2 = u32::from(read_u16(this + 0x104));
    write_u16(stack + 8, field_104_2 as u16);
    call2(0x8016_EEF0, (stack + 0x18) as u32, (stack + 8) as u32);
    let field_100_2 = u32::from(read_u16(this + 0x100));
    write_u16(stack + 4, field_100_2 as u16);
    call2(0x8016_ECB0, (stack + 0x18) as u32, (stack + 4) as u32);
    let field_102_2 = u32::from(read_u16(this + 0x102));
    write_u16(stack, field_102_2 as u16);
    call2(0x8016_EDD0, (stack + 0x18) as u32, stack as u32);
    call2(0x8016_A170, (this + 0x5BC) as u32, (stack + 0x18) as u32);
    let result_13 = call2(0x8016_A150, (this + 0x5BC) as u32, (this + 0xDC) as u32);
    result_13
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC1F0` (`d_basesNP`), 84 bytes.
pub unsafe fn step_through_virtual_806ac1f0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x14) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806AC250` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806ac250() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC3B0` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_80168180_806ac3b0(this: usize, arg4: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let field_360 = read_u32(arg4 + 0x360);
    let chosen: u32;
    if field_360 == 1 {
        call3(0x8016_8180, (arg4 + 0x544) as u32, 1, (stack + 0x10) as u32);
        let result_2 = call2(0x8016_F130, (stack + 0x10) as u32, stack as u32);
        let local_8 = read_f32(stack);
        write_f32(this, local_8);
        let local_c = read_f32(stack + 4);
        write_f32(this + 4, local_c);
        chosen = result_2;
    } else {
        let field_ac = read_f32(arg4 + 0xAC);
        write_f32(this, field_ac);
        let field_b0 = read_f32(arg4 + 0xB0);
        write_f32(this + 4, field_b0);
        chosen = this as u32;
    }
    chosen
}

/// Calls the virtual method in slot `+0x2B4`.
///
/// # Original (untabled)
/// - Address: `0x806AC490` (`d_basesNP`), 84 bytes.
pub unsafe fn call_slot_2b4_806ac490(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2B4) as usize;
    let result = call1(method, this as u32);
    let object_348 = u32::from(read_u8(this + 0x348));
    let field_7fbd3e60 = u32::from(read_u8(object_348.wrapping_sub(0x7FBD_3E60) as usize));
    ((field_7fbd3e60 as i8 as u32).wrapping_mul(result)) as i16 as u32
}

/// Returns 8192.
///
/// # Original (untabled)
/// - Address: `0x806AC4F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_8192_806ac4f0() -> u32 {
    0x2000
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC500` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8023a0b0_806ac500(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3F60u32));
    write_u32(stack + 4, result);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 0);
    let global = read_f32(platform::rel(0x807C_A5A0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global);
    let global_2 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_2);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3F80u32));
    write_u32(stack, result_5);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, stack as u32, 0);
    let global_3 = read_f32(platform::rel(0x807C_A5A0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x5FC) as u32, global_4);
    let result_9 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let field_120 = read_u32(this + 0x120);
    write_u8(this + 0x348, result_9 as u8);
    write_u32(this + 0x120, field_120 & 0xFFFF_FFF7);
    write_u8(this + 0x124, 0);
    field_120 & 0xFFFF_FFF7
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AC5F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ac5f0() {
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC600` (`d_basesNP`), 116 bytes.
pub unsafe fn step_through_806ac430_806ac600(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x1C) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method_3 = read_u32(object_60 + 0x2BC) as usize;
    let result_3 = call1(method_3, this as u32);
    let result_4 = call2(platform::rel(0x806A_C430usize), this as u32, result_3 as i16 as u32);
    result_4
}

/// Returns 2048.
///
/// # Original (untabled)
/// - Address: `0x806AC680` (`d_basesNP`), 8 bytes.
pub unsafe fn return_2048_806ac680() -> u32 {
    0x800
}

/// Calls `0x801977A0`.
///
/// # Original (untabled)
/// - Address: `0x806AC890` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_801977a0_806ac890(arg3: u32) -> u32 {
    let result = call1(0x8019_77A0, arg3);
    result
}

/// Calls `0x80197650`.
///
/// # Original (untabled)
/// - Address: `0x806AC8A0` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_80197650_806ac8a0(arg3: u32) -> u32 {
    let result = call1(0x8019_7650, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AC8B0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806ac8b0() {
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AC8C0` (`d_basesNP`), 324 bytes.
pub unsafe fn step_through_80168080_806ac8c0(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x1C) as usize;
    call1(method, (this + 0x544) as u32);
    let object_5bc = read_u32(this + 0x5BC) as usize;
    let method_2 = read_u32(object_5bc + 0x1C) as usize;
    call1(method_2, (this + 0x5BC) as u32);
    let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let result_3 = method_call((this + 0x584) as u32);
    let global = read_f32(platform::rel(0x807C_A5DCusize));
    if result_3 < global {
        let object_8b4 = read_u32(this + 0x8B4) as usize;
        let method_3 = read_u32(object_8b4 + 0x28) as usize;
        call3(method_3, (this + 0x8B4) as u32, 0x593, 0);
    }
    let global_2 = read_f32(platform::rel(0x807C_A5E0usize));
    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
    let result_5 = method_call((this + 0x584) as u32, global_2);
    if result_5 != 0 {
        let object_8b4_2 = read_u32(this + 0x8B4) as usize;
        let method_4 = read_u32(object_8b4_2 + 0x24) as usize;
        call3(method_4, (this + 0x8B4) as u32, 0x4DA, 0);
    }
    let method_call = platform::guest_fn!(0x8016_8080, fn(u32) -> f32);
    let result_7 = method_call((this + 0x584) as u32);
    let global_3 = read_f32(platform::rel(0x807C_A5E4usize));
    if result_7 >= global_3 {
        let object_8b4_3 = read_u32(this + 0x8B4) as usize;
        let method_5 = read_u32(object_8b4_3 + 0x28) as usize;
        call3(method_5, (this + 0x8B4) as u32, 0x594, 0);
    }
    let result_9 = call1(0x8016_9020, (this + 0x584) as u32);
    if result_9 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_6 = read_u32(object_60 + 0xD4) as usize;
        call2(method_6, this as u32, platform::rel(0x8082_BD84u32));
    }
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_7 = read_u32(object_60_2 + 0x2BC) as usize;
    let result_11 = call1(method_7, this as u32);
    let result_12 = call2(platform::rel(0x806A_C430usize), this as u32, result_11 as i16 as u32);
    result_12
}

/// Runs 19 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ACA10` (`d_basesNP`), 684 bytes.
pub unsafe fn step_through_800e81a0_806aca10(this: usize) -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let field_674 = read_f32(this + 0x674);
    let field_6a4 = read_f32(this + 0x6A4);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x6A8) as u32, field_674, field_6a4);
    let field_6f0 = read_f32(this + 0x6F0);
    let field_780 = read_f32(this + 0x780);
    let method_call = platform::guest_fn!(0x800E_81A0, fn(u32, f32, f32) -> u32);
    method_call((this + 0x784) as u32, field_6f0, field_780);
    write_u32(stack + 0x84, 5u32 ^ 0x8000_0000);
    write_u32(stack + 0x80, 0x4330_0000);
    let global = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A5E8usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A5E8usize) + 4)));
    let local_88 = f64::from_bits((u64::from(read_u32(stack + 0x80)) << 32) | u64::from(read_u32(stack + 0x80 + 4)));
    write_u32(stack + 0x8C, 2u32 ^ 0x8000_0000);
    let global_2 = read_f32(platform::rel(0x807C_A5D8usize));
    write_u32(stack + 0x88, 0x4330_0000);
    let field_634 = read_f32(this + 0x634);
    let local_90 = f64::from_bits((u64::from(read_u32(stack + 0x88)) << 32) | u64::from(read_u32(stack + 0x88 + 4)));
    let field_638 = read_f32(this + 0x638);
    let field_63c = read_f32(this + 0x63C);
    write_f32(this + 0xB4, field_63c);
    write_f32(this + 0xAC, fadds(f64::from(field_634), f64::from((f64::from(global_2) * f64::from(fsubs(local_88, global))) as f32)));
    write_u32(this + 0x360, 1);
    write_f32(this + 0xB0, fadds(f64::from(field_638), f64::from((f64::from(global_2) * f64::from(fsubs(local_90, global))) as f32)));
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call(this as u32, (this + 0xAC) as u32, 0x4330_0000, fadds(f64::from(field_634), f64::from((f64::from(global_2) * f64::from(fsubs(local_88, global))) as f32)), global_2, field_63c, field_638, field_634);
    let field_120 = read_u32(this + 0x120);
    write_u8(this + 0x348, result_3 as u8);
    let field_7fbd3e60 = u32::from(read_u8(((result_3 & 0xFF).wrapping_sub(0x7FBD_3E60)) as usize));
    write_u32(this + 0x120, field_120 | 8);
    write_u16(this + 0x102, (field_7fbd3e60 as i8 as u32) as u16);
    write_u8(this + 0x124, 1);
    let result_4 = call3(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3FB4u32), result_3 & 0xFF);
    write_u32(stack + 4, result_4);
    call4(0x8016_51F0, (this + 0x584) as u32, (this + 0x544) as u32, (stack + 4) as u32, 0);
    let global_3 = read_f32(platform::rel(0x807C_A5A0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x544) as u32, (this + 0x584) as u32, global_3);
    let global_4 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x584) as u32, global_4);
    let result_8 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x807F_3FC4u32));
    write_u32(stack, result_8);
    call4(0x8016_51F0, (this + 0x5FC) as u32, (this + 0x5BC) as u32, stack as u32, 0);
    let global_5 = read_f32(platform::rel(0x807C_A5A0usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x5BC) as u32, (this + 0x5FC) as u32, global_5);
    let global_6 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x5FC) as u32, global_6);
    write_u16(this + 0x640, 0x19);
    let global_7 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x6A8) as u32, 2, global_7);
    let global_8 = read_f32(platform::rel(0x807C_A59Cusize));
    let method_call = platform::guest_fn!(0x800E_81C0, fn(u32, u32, f32) -> u32);
    method_call((this + 0x784) as u32, 0, global_8);
    let field_6b4 = read_f32(this + 0x6B4);
    let global_9 = read_f32(platform::rel(0x807C_A5A0usize));
    let chosen: u32;
    if field_6b4 >= global_9 {
        chosen = 0;
    } else {
        chosen = 1;
    }
    write_u8(this + 0x348, chosen as u8);
    let global_10 = read_f32(platform::rel(0x807C_A5D4usize));
    let pointer = read_u32(0x8042_9E00) as usize;
    let global_11 = read_f32(platform::rel(0x807C_A5B8usize));
    let field_40 = read_f32(pointer + 0x40);
    let field_6a8 = read_f32(this + 0x6A8);
    let field_634_2 = read_f32(this + 0x634);
    write_f32(this + 0xAC, fadds(f64::from(field_634_2), f64::from(-(fadds(f64::from(global_11), f64::from((f64::from(global_10) * f64::from(field_40)) as f32))))));
    let method_call = platform::guest_fn!(0x800E_85A0, fn(u32, u32, f32, f32, f32) -> f32);
    let result_14 = method_call((this + 0x644) as u32, pointer as u32, field_6a8, -(fadds(f64::from(global_11), f64::from((f64::from(global_10) * f64::from(field_40)) as f32))), (f64::from(global_10) * f64::from(field_40)) as f32);
    let field_638_2 = read_f32(this + 0x638);
    write_f32(this + 0xB0, fadds(f64::from(field_638_2), f64::from(result_14)));
    write_u16(stack + 8, 0);
    write_u16(stack + 0xA, 0);
    write_u16(stack + 0xC, 0);
    call3(0x8016_8180, (this + 0x544) as u32, 0xF, (stack + 0x50) as u32);
    let global_12 = read_f32(platform::rel(0x807C_A5A0usize));
    let global_13 = read_f32(platform::rel(0x807C_A5A8usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x20) as u32, global_12, global_13, global_12);
    call3(0x801C_0540, (stack + 0x50) as u32, (stack + 0x20) as u32, (stack + 0x50) as u32);
    call2(0x8016_F130, (stack + 0x50) as u32, (stack + 0x10) as u32);
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen_2: u32;
    if field_348 == 0 {
        chosen_2 = 0x4000;
    } else {
        chosen_2 = 0xFFFF_C000;
    }
    write_u16(stack + 0xA, chosen_2 as u16);
    let object_79c = read_u32(this + 0x79C) as usize;
    let method = read_u32(object_79c + 0xA0) as usize;
    let result_19 = call6(method, (this + 0x79C) as u32, platform::rel(0x807F_3FD8u32), 0, (this + 0xAC) as u32, (stack + 8) as u32, 0);
    result_19
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806ACCC0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806accc0() {
}

/// Calls `0x80197A70`.
///
/// # Original (untabled)
/// - Address: `0x806AD270` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_80197a70_806ad270(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_7A70, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Calls `0x801978F0`.
///
/// # Original (untabled)
/// - Address: `0x806AD280` (`d_basesNP`), 8 bytes.
pub unsafe fn forward_to_801978f0_806ad280(arg3: u32, arg4: u32, arg5: u32) -> u32 {
    let result = call3(0x8019_78F0, arg3, arg4, arg5 as i16 as u32);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806ADAE0` (`d_basesNP`), 684 bytes.
pub unsafe fn step_through_806ab6b0_806adae0() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_4424usize));
    let global_2 = read_u32(platform::rel(0x807F_4428usize));
    let global_3 = read_u32(platform::rel(0x807F_442Cusize));
    let global_4 = read_u32(platform::rel(0x807F_4430usize));
    let global_5 = read_u32(platform::rel(0x807F_4434usize));
    let global_6 = read_u32(platform::rel(0x807F_4438usize));
    let global_7 = read_u32(platform::rel(0x807F_443Cusize));
    let global_8 = read_u32(platform::rel(0x807F_4440usize));
    let global_9 = read_u32(platform::rel(0x807F_4444usize));
    write_u32(stack + 0x48, global);
    write_u32(stack + 0x4C, global_2);
    write_u32(stack + 0x50, global_3);
    write_u32(stack + 0x54, global_4);
    write_u32(stack + 0x58, global_5);
    write_u32(stack + 0x5C, global_6);
    write_u32(stack + 0x60, global_7);
    write_u32(stack + 0x64, global_8);
    write_u32(stack + 0x68, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806A_B6B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_443Cu32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_BD04u32), platform::rel(0x807F_4490u32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x8082_BD10usize), local_68);
    write_u32(platform::rel(0x8082_BD14usize), local_6c);
    write_u32(platform::rel(0x8082_BD18usize), local_70);
    write_u32(platform::rel(0x8082_BD1Cusize), local_5c);
    write_u32(platform::rel(0x8082_BD20usize), local_60);
    write_u32(platform::rel(0x8082_BD24usize), local_64);
    write_u32(platform::rel(0x8082_BD28usize), local_50);
    write_u32(platform::rel(0x8082_BD2Cusize), local_54);
    write_u32(platform::rel(0x8082_BD30usize), local_58);
    write_u32(platform::rel(0x8082_BD04usize), platform::rel(0x807F_4514u32));
    write_u32(platform::rel(0x8082_BD34usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BD04u32), platform::rel(0x806A_DDF0u32), platform::rel(0x8082_BCF8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x807F_4448usize));
    let global_11 = read_u32(platform::rel(0x807F_444Cusize));
    let global_12 = read_u32(platform::rel(0x807F_4450usize));
    let global_13 = read_u32(platform::rel(0x807F_4454usize));
    let global_14 = read_u32(platform::rel(0x807F_4458usize));
    let global_15 = read_u32(platform::rel(0x807F_445Cusize));
    let global_16 = read_u32(platform::rel(0x807F_4460usize));
    let global_17 = read_u32(platform::rel(0x807F_4464usize));
    let global_18 = read_u32(platform::rel(0x807F_4468usize));
    write_u32(stack + 0x24, global_10);
    write_u32(stack + 0x28, global_11);
    write_u32(stack + 0x2C, global_12);
    write_u32(stack + 0x30, global_13);
    write_u32(stack + 0x34, global_14);
    write_u32(stack + 0x38, global_15);
    write_u32(stack + 0x3C, global_16);
    write_u32(stack + 0x40, global_17);
    write_u32(stack + 0x44, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806A_B6C0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_4460u32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_BD44u32), platform::rel(0x807F_44C0u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BD50usize), local_44);
    write_u32(platform::rel(0x8082_BD54usize), local_48);
    write_u32(platform::rel(0x8082_BD58usize), local_4c);
    write_u32(platform::rel(0x8082_BD5Cusize), local_38);
    write_u32(platform::rel(0x8082_BD60usize), local_3c);
    write_u32(platform::rel(0x8082_BD64usize), local_40);
    write_u32(platform::rel(0x8082_BD68usize), local_2c);
    write_u32(platform::rel(0x8082_BD6Cusize), local_30);
    write_u32(platform::rel(0x8082_BD70usize), local_34);
    write_u32(platform::rel(0x8082_BD44usize), platform::rel(0x807F_4514u32));
    write_u32(platform::rel(0x8082_BD74usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BD44u32), platform::rel(0x806A_DDF0u32), platform::rel(0x8082_BD38u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x807F_446Cusize));
    let global_20 = read_u32(platform::rel(0x807F_4470usize));
    let global_21 = read_u32(platform::rel(0x807F_4474usize));
    let global_22 = read_u32(platform::rel(0x807F_4478usize));
    let global_23 = read_u32(platform::rel(0x807F_447Cusize));
    let global_24 = read_u32(platform::rel(0x807F_4480usize));
    let global_25 = read_u32(platform::rel(0x807F_4484usize));
    let global_26 = read_u32(platform::rel(0x807F_4488usize));
    let global_27 = read_u32(platform::rel(0x807F_448Cusize));
    write_u32(stack, global_19);
    write_u32(stack + 4, global_20);
    write_u32(stack + 8, global_21);
    write_u32(stack + 0xC, global_22);
    write_u32(stack + 0x10, global_23);
    write_u32(stack + 0x14, global_24);
    write_u32(stack + 0x18, global_25);
    write_u32(stack + 0x1C, global_26);
    write_u32(stack + 0x20, global_27);
    let method_call = platform::guest_fn!(platform::rel(0x806A_B6D0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x807F_4484u32), global_26, global_25, global_24, global_23, global_22, global_21, global_20);
    call2(0x8015_F7C0, platform::rel(0x8082_BD84u32), platform::rel(0x807F_44E8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BD90usize), local_20);
    write_u32(platform::rel(0x8082_BD94usize), local_24);
    write_u32(platform::rel(0x8082_BD98usize), local_28);
    write_u32(platform::rel(0x8082_BD9Cusize), local_14);
    write_u32(platform::rel(0x8082_BDA0usize), local_18);
    write_u32(platform::rel(0x8082_BDA4usize), local_1c);
    write_u32(platform::rel(0x8082_BDA8usize), local_8);
    write_u32(platform::rel(0x8082_BDACusize), local_c);
    write_u32(platform::rel(0x8082_BDB0usize), local_10);
    write_u32(platform::rel(0x8082_BD84usize), platform::rel(0x807F_4514u32));
    write_u32(platform::rel(0x8082_BDB4usize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x8082_BD84u32), platform::rel(0x806A_DDF0u32), platform::rel(0x8082_BD78u32), local_c, local_8, local_1c, local_18, local_14);
    result_9
}

/// Destructor: releases what the object holds and frees it when asked to.
///
/// # Original (untabled)
/// - Address: `0x806ADD90` (`d_basesNP`), 88 bytes.
pub unsafe fn destroy_806add90(arg3: u32, arg4: u32) {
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
/// - Address: `0x806ADE50` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806adf30_806ade50(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_DF30usize), field_30);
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
/// - Address: `0x806AE0A0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806ae0a0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE240` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_8008c3e0_806ae240(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x130) as usize;
    call1(method, this as u32);
    let global = read_f32(platform::rel(0x807C_A618usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x807F_45B0u32));
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x807F_4598u32), platform::rel(0x807F_458Cu32), platform::rel(0x807F_45A4u32));
    let field_120 = read_u32(this + 0x120);
    write_u32(this + 0x120, field_120 | 0x80);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x18) as usize;
    call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_BDC4u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE3A0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_806ae3a0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE3F0` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_80064490_806ae3f0(this: usize, arg4: u32) -> u32 {
    if arg4 == 2 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x134) as usize;
        call1(method, this as u32);
    }
    let result_2 = call2(0x8006_4490, this as u32, arg4);
    result_2
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE450` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_80064af0_806ae450(this: usize) -> u32 {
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
    let local_1c = read_f32(stack + 0x14);
    let local_20 = read_f32(stack + 0x18);
    let local_24 = read_f32(stack + 0x1C);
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
    let result_8 = call2(0x8016_A1A0, (this + 0x3F0) as u32, 0);
    result_8
}

/// Calls `0x806C1B80`.
///
/// # Original (untabled)
/// - Address: `0x806AE530` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_806c1b80_806ae530(arg3: u32) -> u32 {
    call1(platform::rel(0x806C_1B80usize), arg3);
    1
}

/// Calls `0x806C1BB0`.
///
/// # Original (untabled)
/// - Address: `0x806AE560` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1bb0_806ae560(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1BB0usize), arg3);
    result
}

/// Calls `0x806C1BC0`.
///
/// # Original (untabled)
/// - Address: `0x806AE570` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c1bc0_806ae570(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_1BC0usize), arg3);
    result
}

/// Calls `0x8016C890`.
///
/// # Original (untabled)
/// - Address: `0x806AE6A0` (`d_basesNP`), 152 bytes.
pub unsafe fn call_8016c890_806ae6a0(this: usize, arg4: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let chosen: u32;
    if arg4 <= 2 {
        let field_b4 = read_f32(this + 0xB4);
        let field_b0 = read_f32(this + 0xB0);
        let field_ac = read_f32(this + 0xAC);
        write_f32(stack + 8, field_ac);
        write_f32(stack + 0xC, field_b0);
        write_f32(stack + 0x10, field_b4);
        write_u16(stack, 0);
        write_u16(stack + 2, 0);
        write_u16(stack + 4, 0);
        let chosen_2: f32;
        if arg4 == 2 {
            let field_e8 = read_f32(this + 0xE8);
            let global = read_f32(platform::rel(0x807C_A620usize));
            let chosen_3: u32;
            if field_e8 >= global {
                chosen_3 = 0x4000;
            } else {
                chosen_3 = 0xFFFF_C000;
            }
            write_u16(stack + 4, chosen_3 as u16);
            chosen_2 = field_e8;
        } else {
            chosen_2 = field_b0;
        }
        let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
        let result = method_call(platform::rel(0x807F_4610u32), 0, (stack + 8) as u32, stack as u32, 0, chosen_2, field_ac);
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE740` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_800e78e0_806ae740(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call4(0x800E_78E0, (stack + 0xC) as u32, (this + 0x3F0) as u32, platform::rel(0x807F_4600u32), 0x8037_7DC8);
    let field_e4 = read_f32(this + 0xE4);
    let field_e0 = read_f32(this + 0xE0);
    let field_dc = read_f32(this + 0xDC);
    write_f32(stack, field_dc);
    write_f32(stack + 4, field_e0);
    write_f32(stack + 8, field_e4);
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x5B0) as u32, platform::rel(0x807F_4624u32), 0, (stack + 0xC) as u32, 0, stack as u32, field_e0, field_dc);
    result_2
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x806AE7D0` (`d_basesNP`), 92 bytes.
pub unsafe fn call_slot_a0_806ae7d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x5B0) as u32, platform::rel(0x807F_4638u32), 0, stack as u32, 0, 0, field_b0, field_ac);
    result
}

/// Calls the virtual method in slot `+0xA0`.
///
/// # Original (untabled)
/// - Address: `0x806AE830` (`d_basesNP`), 92 bytes.
pub unsafe fn call_slot_a0_806ae830(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let object_5b0 = read_u32(this + 0x5B0) as usize;
    let method = read_u32(object_5b0 + 0xA0) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x5B0) as u32, platform::rel(0x807F_4650u32), 0, stack as u32, 0, 0, field_b0, field_ac);
    result
}

/// Calls `0x806C2450`.
///
/// # Original (untabled)
/// - Address: `0x806AE890` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c2450_806ae890(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_2450usize), arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE8A0` (`d_basesNP`), 176 bytes.
pub unsafe fn step_through_80162590_806ae8a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x140) as usize;
    call1(method, this as u32);
    let result_2 = call1(0x8016_2590, this as u32);
    if result_2 != 0 {
        let field_390 = u32::from(read_u8(result_2.wrapping_add(0x390) as usize));
        if field_390 == 0 {
            let field_460 = read_u32(this + 0x460);
            let chosen: u32;
            if field_460 != 0 {
                let object_394 = read_u32(this + 0x394) as usize;
                let method_2 = read_u32(object_394 + 0x18) as usize;
                call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_BE04u32));
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_2 + 0x134) as usize;
                call1(method_3, this as u32);
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_4 = read_u32(object_394_2 + 0x1C) as usize;
                let result_5 = call1(method_4, (this + 0x394) as u32);
                chosen = result_5;
            } else {
                chosen = result_2;
            }
            return chosen;
        }
    }
    let result_6 = call1(0x8016_2510, this as u32);
    result_6
}

/// Calls `0x806C2470`.
///
/// # Original (untabled)
/// - Address: `0x806AE950` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c2470_806ae950(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_2470usize), arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AE960` (`d_basesNP`), 112 bytes.
pub unsafe fn step_through_8006a4b0_806ae960(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_0 = read_u32(this);
    let global = read_u32(0x8042_9D60);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call5(0x8019_9390, global, 0x58D, field_0, stack as u32, 0);
    let result_3 = call1(platform::rel(0x806C_2530usize), this as u32);
    result_3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AEAC0` (`d_basesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_806aeac0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x51E, stack as u32, 0);
    result_2
}

/// Calls `0x806C25B0`.
///
/// # Original (untabled)
/// - Address: `0x806AEB10` (`d_basesNP`), 4 bytes.
pub unsafe fn forward_to_806c25b0_806aeb10(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x806C_25B0usize), arg3);
    result
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AEB20` (`d_basesNP`), 236 bytes.
pub unsafe fn step_through_8016d4b0_806aeb20(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if (this as u32) != 0 {
            if ((this + 0x5B0) as u32) != 0 {
                write_u32(this + 0x5B0, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5B0) as u32, 0x8032_9958);
                if ((this + 0x5B0) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5B0) as u32, 0);
                }
            }
            if ((this + 0x488) as u32) != 0 {
                write_u32(this + 0x488, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x488) as u32, 0x8032_9958);
                if ((this + 0x488) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x488) as u32, 0);
                }
            }
            call2(0x8016_76A0, (this + 0x434) as u32, 0xFFFF_FFFF);
            call2(0x8016_9D20, (this + 0x3F0) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x3D0) as u32, 0xFFFF_FFFF);
            call2(0x8006_71B0, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AEC10` (`d_basesNP`), 480 bytes.
pub unsafe fn step_through_806aeec0_806aec10() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_47D0usize));
    let global_2 = read_u32(platform::rel(0x807F_47D4usize));
    let global_3 = read_u32(platform::rel(0x807F_47D8usize));
    let global_4 = read_u32(platform::rel(0x807F_47DCusize));
    let global_5 = read_u32(platform::rel(0x807F_47E0usize));
    let global_6 = read_u32(platform::rel(0x807F_47E4usize));
    let global_7 = read_u32(platform::rel(0x807F_47E8usize));
    let global_8 = read_u32(platform::rel(0x807F_47ECusize));
    let global_9 = read_u32(platform::rel(0x807F_47F0usize));
    write_u32(stack + 0x24, global);
    write_u32(stack + 0x28, global_2);
    write_u32(stack + 0x2C, global_3);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x34, global_5);
    write_u32(stack + 0x38, global_6);
    write_u32(stack + 0x3C, global_7);
    write_u32(stack + 0x40, global_8);
    write_u32(stack + 0x44, global_9);
    let method_call = platform::guest_fn!(platform::rel(0x806A_EEC0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result = method_call(platform::rel(0x807F_47E8u32), global_8, global_7, global_6, global_5, global_4, global_3, global_2);
    call2(0x8015_F7C0, platform::rel(0x8082_BDC4u32), platform::rel(0x807F_4818u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BDD0usize), local_44);
    write_u32(platform::rel(0x8082_BDD4usize), local_48);
    write_u32(platform::rel(0x8082_BDD8usize), local_4c);
    write_u32(platform::rel(0x8082_BDDCusize), local_38);
    write_u32(platform::rel(0x8082_BDE0usize), local_3c);
    write_u32(platform::rel(0x8082_BDE4usize), local_40);
    write_u32(platform::rel(0x8082_BDE8usize), local_2c);
    write_u32(platform::rel(0x8082_BDECusize), local_30);
    write_u32(platform::rel(0x8082_BDF0usize), local_34);
    write_u32(platform::rel(0x8082_BDC4usize), platform::rel(0x807F_4858u32));
    write_u32(platform::rel(0x8082_BDF4usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BDC4u32), platform::rel(0x806A_EE50u32), platform::rel(0x8082_BDB8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_47F4usize));
    let global_11 = read_u32(platform::rel(0x807F_47F8usize));
    let global_12 = read_u32(platform::rel(0x807F_47FCusize));
    let global_13 = read_u32(platform::rel(0x807F_4800usize));
    let global_14 = read_u32(platform::rel(0x807F_4804usize));
    let global_15 = read_u32(platform::rel(0x807F_4808usize));
    let global_16 = read_u32(platform::rel(0x807F_480Cusize));
    let global_17 = read_u32(platform::rel(0x807F_4810usize));
    let global_18 = read_u32(platform::rel(0x807F_4814usize));
    write_u32(stack, global_10);
    write_u32(stack + 4, global_11);
    write_u32(stack + 8, global_12);
    write_u32(stack + 0xC, global_13);
    write_u32(stack + 0x10, global_14);
    write_u32(stack + 0x14, global_15);
    write_u32(stack + 0x18, global_16);
    write_u32(stack + 0x1C, global_17);
    write_u32(stack + 0x20, global_18);
    let method_call = platform::guest_fn!(platform::rel(0x806A_EEB0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x807F_480Cu32), global_17, global_16, global_15, global_14, global_13, global_12, global_11);
    call2(0x8015_F7C0, platform::rel(0x8082_BE04u32), platform::rel(0x807F_4838u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BE10usize), local_20);
    write_u32(platform::rel(0x8082_BE14usize), local_24);
    write_u32(platform::rel(0x8082_BE18usize), local_28);
    write_u32(platform::rel(0x8082_BE1Cusize), local_14);
    write_u32(platform::rel(0x8082_BE20usize), local_18);
    write_u32(platform::rel(0x8082_BE24usize), local_1c);
    write_u32(platform::rel(0x8082_BE28usize), local_8);
    write_u32(platform::rel(0x8082_BE2Cusize), local_c);
    write_u32(platform::rel(0x8082_BE30usize), local_10);
    write_u32(platform::rel(0x8082_BE04usize), platform::rel(0x807F_4858u32));
    write_u32(platform::rel(0x8082_BE34usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x8082_BE04u32), platform::rel(0x806A_EE50u32), platform::rel(0x8082_BDF8u32), local_c, local_8, local_1c, local_18, local_14);
    result_6
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AEED0` (`d_basesNP`), 220 bytes.
pub unsafe fn step_through_806aefb0_806aeed0(this: usize) -> u32 {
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
                        let result_6 = call1(platform::rel(0x806A_EFB0usize), field_30);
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
/// - Address: `0x806AF120` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806af120(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF240` (`d_basesNP`), 168 bytes.
pub unsafe fn step_through_806af450_806af240(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 1 != 0 {
        let global = read_f32(platform::rel(0x807C_A634usize));
        write_f32(this + 0xB4, global);
    } else {
        let global_2 = read_f32(platform::rel(0x807C_A638usize));
        write_f32(this + 0xB4, global_2);
    }
    write_u32(stack + 4, field_4 & 7);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x807C_A640usize))) << 32) | u64::from(read_u32(platform::rel(0x807C_A640usize) + 4)));
    write_u32(stack, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x807C_A63Cusize));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    write_f32(this + 0xDC, global_4);
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0x468, fsubs(local_8, global_3));
    write_f32(this + 0xE4, global_4);
    let method_call = platform::guest_fn!(platform::rel(0x806A_F450usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(this as u32, field_4 & 7, platform::rel(0x807C_A630u32), fsubs(local_8, global_3), global_3 as f32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x18) as usize;
    call2(method, (this + 0x394) as u32, platform::rel(0x8082_BE48u32));
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF2F0` (`d_basesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_806af2f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF340` (`d_basesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_806af340(this: usize) -> u32 {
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

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806AF440` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806af440() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AF570` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806af570() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AF580` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806af580() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AF590` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806af590() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF5A0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_806af5a0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF630` (`d_basesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_806af630() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_49F8usize));
    let global_2 = read_u32(platform::rel(0x807F_4A04usize));
    let global_3 = read_u32(platform::rel(0x807F_49FCusize));
    let global_4 = read_u32(platform::rel(0x807F_4A00usize));
    let global_5 = read_u32(platform::rel(0x807F_4A08usize));
    let global_6 = read_u32(platform::rel(0x807F_4A0Cusize));
    let global_7 = read_u32(platform::rel(0x807F_4A10usize));
    let global_8 = read_u32(platform::rel(0x807F_4A14usize));
    let global_9 = read_u32(platform::rel(0x807F_4A18usize));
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
    method_call(platform::rel(0x8082_BE48u32), platform::rel(0x807F_4A1Cu32), platform::rel(0x807F_4A10u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BE48usize), platform::rel(0x807F_4A3Cu32));
    write_u32(platform::rel(0x8082_BE54usize), local_20);
    write_u32(platform::rel(0x8082_BE58usize), local_24);
    write_u32(platform::rel(0x8082_BE5Cusize), local_28);
    write_u32(platform::rel(0x8082_BE60usize), local_14);
    write_u32(platform::rel(0x8082_BE64usize), local_18);
    write_u32(platform::rel(0x8082_BE68usize), local_1c);
    write_u32(platform::rel(0x8082_BE6Cusize), local_8);
    write_u32(platform::rel(0x8082_BE70usize), local_c);
    write_u32(platform::rel(0x8082_BE74usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x8082_BE48u32), platform::rel(0x806A_F740u32), platform::rel(0x8082_BE38u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AF7A0` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806af7a0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806AF830` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806af830(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AFBF0` (`d_basesNP`), 272 bytes.
pub unsafe fn step_through_806af930_806afbf0(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x807C_A658usize));
    let global_2 = read_f32(platform::rel(0x807C_A65Cusize));
    let global_3 = read_f32(platform::rel(0x807C_A660usize));
    let field_4 = read_u32(this + 4);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    write_f32(this + 0x318, global_3);
    write_f32(this + 0x31C, global_3);
    let method_call = platform::guest_fn!(platform::rel(0x806A_F930usize), fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (field_4 >> 8) & 1, global_2, global);
    write_u32(this + 0x430, 0);
    write_u8(this + 0x494, field_4 as u8);
    let result_2 = call2(platform::rel(0x806A_FB70usize), this as u32, field_4 & 0xFF);
    if result_2 == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_BE88u32));
    }
    let field_7f8359b0 = read_f32(((((field_4 >> 8) & 1) << 2).wrapping_add(platform::rel(0x807C_A650u32))) as usize);
    let global_4 = read_f32(platform::rel(0x807C_A65Cusize));
    let global_5 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x47E, global_5 as u8);
    let global_6 = read_f32(platform::rel(0x807C_A664usize));
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x434) as u32, this as u32, field_104, 1, 0, global_4, global_4, global_6, field_7f8359b0, -field_7f8359b0);
    write_u32(this + 0x470, 4);
    call1(0x800D_AE80, (this + 0x434) as u32);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AFD90` (`d_basesNP`), 128 bytes.
pub unsafe fn step_through_801c0bd0_806afd90(this: usize) -> u32 {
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
/// - Address: `0x806AFE40` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806afe40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AFE50` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806afe50() {
}

/// Calls `0x806AFB70`.
///
/// # Original (untabled)
/// - Address: `0x806AFE60` (`d_basesNP`), 8 bytes.
pub unsafe fn call_806afb70_806afe60(this: usize) -> u32 {
    let field_494 = u32::from(read_u8(this + 0x494));
    let result = call2(platform::rel(0x806A_FB70usize), this as u32, field_494);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AFE70` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806afe70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AFE80` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806afe80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806AFE90` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806afe90() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806AFEA0` (`d_basesNP`), 132 bytes.
pub unsafe fn step_through_800dae00_806afea0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x434) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x434), 0);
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
/// - Address: `0x806AFF30` (`d_basesNP`), 448 bytes.
pub unsafe fn step_through_8015f7c0_806aff30() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x807F_4BB8usize));
    let global_2 = read_u32(platform::rel(0x807F_4BBCusize));
    let global_3 = read_u32(platform::rel(0x807F_4BC0usize));
    let global_4 = read_u32(platform::rel(0x807F_4BC4usize));
    let global_5 = read_u32(platform::rel(0x807F_4BC8usize));
    let global_6 = read_u32(platform::rel(0x807F_4BCCusize));
    let global_7 = read_u32(platform::rel(0x807F_4BD0usize));
    let global_8 = read_u32(platform::rel(0x807F_4BD4usize));
    let global_9 = read_u32(platform::rel(0x807F_4BD8usize));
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
    method_call(platform::rel(0x8082_BE88u32), platform::rel(0x807F_4C00u32), platform::rel(0x807F_4BD0u32), global_8, global_7, global_6, global_5, global_4);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x8082_BE88usize), platform::rel(0x807F_4C44u32));
    write_u32(platform::rel(0x8082_BE94usize), local_44);
    write_u32(platform::rel(0x8082_BE98usize), local_48);
    write_u32(platform::rel(0x8082_BE9Cusize), local_4c);
    write_u32(platform::rel(0x8082_BEA0usize), local_38);
    write_u32(platform::rel(0x8082_BEA4usize), local_3c);
    write_u32(platform::rel(0x8082_BEA8usize), local_40);
    write_u32(platform::rel(0x8082_BEACusize), local_2c);
    write_u32(platform::rel(0x8082_BEB0usize), local_30);
    write_u32(platform::rel(0x8082_BEB4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x8082_BE88u32), platform::rel(0x806B_00F0u32), platform::rel(0x8082_BE78u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_10 = read_u32(platform::rel(0x807F_4BDCusize));
    let global_11 = read_u32(platform::rel(0x807F_4BE0usize));
    let global_12 = read_u32(platform::rel(0x807F_4BE4usize));
    let global_13 = read_u32(platform::rel(0x807F_4BE8usize));
    let global_14 = read_u32(platform::rel(0x807F_4BECusize));
    let global_15 = read_u32(platform::rel(0x807F_4BF0usize));
    let global_16 = read_u32(platform::rel(0x807F_4BF4usize));
    let global_17 = read_u32(platform::rel(0x807F_4BF8usize));
    let global_18 = read_u32(platform::rel(0x807F_4BFCusize));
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
    method_call(platform::rel(0x8082_BEC8u32), platform::rel(0x807F_4C24u32), platform::rel(0x807F_4BF4u32), global_17, global_16, global_15, global_14, global_13);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x8082_BEC8usize), platform::rel(0x807F_4C44u32));
    write_u32(platform::rel(0x8082_BED4usize), local_20);
    write_u32(platform::rel(0x8082_BED8usize), local_24);
    write_u32(platform::rel(0x8082_BEDCusize), local_28);
    write_u32(platform::rel(0x8082_BEE0usize), local_14);
    write_u32(platform::rel(0x8082_BEE4usize), local_18);
    write_u32(platform::rel(0x8082_BEE8usize), local_1c);
    write_u32(platform::rel(0x8082_BEECusize), global_10);
    write_u32(platform::rel(0x8082_BEF0usize), local_c);
    write_u32(platform::rel(0x8082_BEF4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x8060_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x8082_BEC8u32), platform::rel(0x806B_00F0u32), platform::rel(0x8082_BEB8u32), local_c, global_10, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B0150` (`d_basesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_806b0150(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x806B01E0` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_0_806b01e0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Calls `0x80162510`.
///
/// # Original (untabled)
/// - Address: `0x806B02C0` (`d_basesNP`), 36 bytes.
pub unsafe fn forward_to_80162510_806b02c0(arg3: u32) -> u32 {
    call1(0x8016_2510, arg3);
    0
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B02F0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b02f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B0300` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b0300() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B0310` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b0310() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B0320` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b0320() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B0330` (`d_basesNP`), 88 bytes.
pub unsafe fn step_through_800642b0_806b0330(arg3: u32, arg4: u32) {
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
/// - Address: `0x806B0390` (`d_basesNP`), 76 bytes.
pub unsafe fn create_806b0390() -> u32 {
    let result = call1(0x8016_28C0, 0x3F0);
    if result != 0 {
        call1(0x8006_6FC0, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x807F_4D68u32));
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x806B03E0` (`d_basesNP`), 152 bytes.
pub unsafe fn step_through_80162510_806b03e0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x3E0, field_4 & 0xF);
    if ((field_4 & 0xF) as i32) > 0 {
        write_u32(this + 0x3E8, 0);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x18) as usize;
        call2(method, (this + 0x394) as u32, platform::rel(0x8082_BF08u32));
    } else {
        let pointer = read_u32(0x8042_9D40) as usize;
        let field_1c = read_u32(pointer + 0x1C);
        if field_1c != 0 {
            call2(0x8016_2510, this as u32, pointer as u32);
            return 0;
        }
        write_u32(pointer + 0x1C, this as u32);
        write_u32(this + 0x3E8, 1);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x18) as usize;
        call2(method_2, (this + 0x394) as u32, platform::rel(0x8082_C048u32));
    }
    1
}

/// Calls the virtual method in slot `+0x10`.
///
/// # Original (untabled)
/// - Address: `0x806B0480` (`d_basesNP`), 48 bytes.
pub unsafe fn call_slot_10_806b0480(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B04B0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b04b0() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B04C0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b04c0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x806B04D0` (`d_basesNP`), 8 bytes.
pub unsafe fn return_1_806b04d0() -> u32 {
    1
}

/// Writes fixed values, starting at `+0x30`.
///
/// # Original (untabled)
/// - Address: `0x806B0790` (`d_basesNP`), 56 bytes.
pub unsafe fn reset_30_806b0790() -> u32 {
    let pointer = read_u32(0x8042_9D40) as usize;
    write_u32(pointer + 0x30, 0);
    let pointer_2 = read_u32(0x8042_9D40) as usize;
    let object_1c = read_u32(pointer_2 + 0x1C) as usize;
    if (object_1c as u32) == 0 {
        return object_1c as u32;
    }
    let field_3e8 = read_u32(object_1c + 0x3E8);
    if field_3e8 != 0 {
        return object_1c as u32;
    }
    write_u32(object_1c + 0x3E8, 1);
    object_1c as u32
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B07D0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b07d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x806B08F0` (`d_basesNP`), 4 bytes.
pub unsafe fn do_nothing_806b08f0() {
}
