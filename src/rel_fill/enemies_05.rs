//! `d_enemiesNP` functions reached only through tables, translated from the listings by
//! script (straight-line code and forward branches). Regenerate instead of editing.

#![allow(clippy::unnecessary_cast, unused_parens)]

use crate::platform;
use crate::platform::{call1, call2, call3, call4, call5, call6, call7, fadds, fsubs, read_f32, read_u16, read_u32, read_u8, write_f32, write_u16, write_u32, write_u8};
use crate::runtime::cpp::{ptmf_scall_target, Descriptor};
use super::fctiwz;

/// Computes a result from the object's state.
///
/// # Original (untabled)
/// - Address: `0x80AC4EC0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn test_state_80ac4ec0(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    if field_77c == 2 {
        return 1;
    }
    let field_274 = read_u32(this + 0x274);
    field_274 & 0x001F_E000
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5030` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800387d0_80ac5030(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    let chosen: u32;
    if field_77c == 0 {
        let result = call1(0x8003_87D0, this as u32);
        chosen = result;
    } else {
        let object_7fc = read_u32(this + 0x7FC) as usize;
        let method = read_u32(object_7fc + 0x14) as usize;
        call1(method, (this + 0x7FC) as u32);
        chosen = 1;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC5080` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac5080() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5090` (`d_enemiesNP`), 400 bytes.
pub unsafe fn step_through_8016a5d0_80ac5090(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_7f0 = read_u32(this + 0x7F0);
    if field_7f0 != result {
        let object_83c = read_u32(this + 0x83C) as usize;
        let method_2 = read_u32(object_83c + 0x10) as usize;
        call1(method_2, (this + 0x83C) as u32);
        let object_7fc = read_u32(this + 0x7FC) as usize;
        let method = read_u32(object_7fc + 0x10) as usize;
        call1(method, (this + 0x7FC) as u32);
    }
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5100` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80038360_80ac5100(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8003_8360, this as u32);
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_100 = read_u16(this + 0x100) as i16 as u32;
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, field_b0);
    write_f32(stack + 0x24, field_b4);
    write_u16(stack + 8, field_100 as u16);
    write_u16(stack + 0xA, field_102 as u16);
    write_u16(stack + 0xC, field_104 as u16);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, field_102, field_100, field_ac, field_b0, field_b4);
    let local_12 = u32::from(read_u16(stack + 0xA));
    write_u16(stack + 4, local_12 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global = read_f32(platform::rel(0x80B3_03F4usize));
    let global_2 = read_f32(platform::rel(0x80B3_0410usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x58) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x58) as u32, (this + 0x7C) as u32);
    let local_10 = u32::from(read_u16(stack + 8));
    write_u16(stack, local_10 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, stack as u32);
    let global_3 = read_f32(platform::rel(0x80B3_03F4usize));
    let global_4 = read_f32(platform::rel(0x80B3_0414usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x28) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x28) as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x7FC) as u32, (this + 0x7C) as u32);
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x10, field_464);
    write_f32(stack + 0x14, field_468);
    write_f32(stack + 0x18, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x7FC) as u32, (stack + 0x10) as u32, field_468, field_46c);
    let result_11 = call2(0x8016_A1A0, (this + 0x7FC) as u32, 0);
    result_11
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5290` (`d_enemiesNP`), 336 bytes.
pub unsafe fn step_through_802de514_80ac5290(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd3e58 = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E58)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_102.wrapping_add(field_7fbd3e58) as u16);
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call3(method_2, (this + 0x394) as u32, 0x8042_C1A8, field_102);
    let vtable = read_u32(result as usize) as usize;
    let method = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method, result, platform::rel(0x80B7_5BF0u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x80B7_5C70u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let field_348_2 = u32::from(read_u8(this + 0x348));
            let field_7fbd3e5c = read_u16(((field_348_2 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
            let result_5 = call1(0x802D_E514, field_7fbd3e5c);
            let field_102_2 = read_u16(this + 0x102) as i16 as u32;
            let result_6 = call1(0x802D_E514, field_102_2);
            let chosen: u32;
            if (result_6 as i32) >= (result_5 as i32) {
                write_u16(this + 0x102, field_7fbd3e5c as u16);
                chosen = 1;
            } else {
                chosen = 0;
            }
            return chosen;
        }
    }
    let field_348_3 = u32::from(read_u8(this + 0x348));
    let field_7f4cfc24 = read_u16(((field_348_3 << 1).wrapping_add(platform::rel(0x80B3_03DCu32))) as usize) as i16 as u32;
    let result_7 = call1(0x802D_E514, field_7f4cfc24);
    let field_102_3 = read_u16(this + 0x102) as i16 as u32;
    let result_8 = call1(0x802D_E514, field_102_3);
    if (result_8 as i32) <= (result_7 as i32) {
        write_u16(this + 0x102, field_7f4cfc24 as u16);
        return 1;
    }
    0
}

/// Calls `0x8003B3E0`.
///
/// # Original (untabled)
/// - Address: `0x80AC5550` (`d_enemiesNP`), 56 bytes.
pub unsafe fn call_8003b3e0_80ac5550(this: usize) -> u32 {
    call1(0x8003_B3E0, this as u32);
    let global = read_f32(platform::rel(0x80B3_0404usize));
    write_f32(this + 0x118, global);
    platform::rel(0x80B3_0000u32)
}

/// Calls `0x8003B6F0`.
///
/// # Original (untabled)
/// - Address: `0x80AC5590` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003b6f0_80ac5590(arg3: u32) -> u32 {
    let result = call1(0x8003_B6F0, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC55A0` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_8003b830_80ac55a0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8003_B830, this as u32);
    let global = read_f32(platform::rel(0x80B3_03F4usize));
    let field_f4 = read_f32(this + 0xF4);
    let chosen: u32;
    if global == field_f4 {
        let method_call = platform::guest_fn!(0x8007_0CB0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x1EC) as u32, global);
        let chosen_2: u32;
        if result_2 != 0 {
            let field_348 = u32::from(read_u8(this + 0x348));
            let field_b0 = read_f32(this + 0xB0);
            let field_ac = read_f32(this + 0xAC);
            let field_7f4cfc18 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_03E8u32))) as usize);
            write_f32(this + 0xE8, field_7f4cfc18);
            let global_2 = read_f32(platform::rel(0x80B3_0430usize));
            write_f32(this + 0xF4, field_7f4cfc18);
            write_f32(stack, field_ac);
            write_f32(stack + 4, field_b0);
            write_f32(stack + 8, global_2);
            let method_call = platform::guest_fn!(0x8016_C890, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
            let result_3 = method_call(platform::rel(0x80B5_9294u32), 0, stack as u32, 0, 0, field_7f4cfc18, field_ac, field_b0);
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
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
/// - Address: `0x80AC57D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac57d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC5A20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac5a20() {
}

/// Stores 2 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AC5B90` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_348_80ac5b90(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_03F4usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC5BB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac5bb0() {
}

/// Stores 2 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AC5CD0` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_348_80ac5cd0(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_03F4usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC5CF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac5cf0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5DD0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8023a0b0_80ac5dd0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x7F8) as u32, platform::rel(0x80B5_928Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x83C) as u32, (this + 0x7FC) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_042Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x7FC) as u32, (this + 0x83C) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B3_03F8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x83C) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80B3_03F4usize));
    let global_4 = read_f32(platform::rel(0x80B3_042Cusize));
    write_u32(this + 0x77C, 1);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, global_3);
    write_u8(this + 0x348, result_5 as u8);
    write_u32(this + 0x360, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC5E90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac5e90() {
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5EA0` (`d_enemiesNP`), 328 bytes.
pub unsafe fn step_through_8006cde0_80ac5ea0(this: usize) -> u32 {
    let object_7fc = read_u32(this + 0x7FC) as usize;
    let method_2 = read_u32(object_7fc + 0x1C) as usize;
    call1(method_2, (this + 0x7FC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x8009_6F60, this as u32);
    let field_274 = read_u32(this + 0x274);
    call2(0x8006_EF40, (this + 0x1EC) as u32, field_274);
    call1(0x8009_7050, this as u32);
    let result_7 = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    let chosen: u32;
    let chosen_2: u32;
    if result_7 != 0 {
        let global = read_f32(platform::rel(0x80B3_03F4usize));
        write_f32(this + 0xEC, global);
        chosen = platform::rel(0x80B3_0000u32);
        chosen_2 = 1;
    } else {
        chosen = result_7;
        chosen_2 = 0;
    }
    let field_360 = read_u32(this + 0x360);
    let chosen_3: u32;
    if field_360 != 1 {
        if field_360 == 2 {
            let chosen_4: u32;
            if chosen_2 != 0 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                let result_8 = call2(method, this as u32, platform::rel(0x80B7_5BB0u32));
                chosen_4 = result_8;
            } else {
                chosen_4 = chosen;
            }
            return chosen_4;
        }
        chosen_3 = chosen;
    } else {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
        if (field_102 as i32) > (field_7fbd3e5c as i32) {
            write_u16(this + 0x102, field_102.wrapping_sub(0xC00) as u16);
            if ((field_102.wrapping_sub(0xC00) as i16 as u32) as i32) > (field_7fbd3e5c as i32) {
                return field_7fbd3e5c;
            }
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            write_u32(this + 0x360, 2);
        } else {
            if (field_102 as i32) >= (field_7fbd3e5c as i32) {
                write_u32(this + 0x360, 2);
                return field_7fbd3e5c;
            }
            write_u16(this + 0x102, field_102.wrapping_add(0xC00) as u16);
            if ((field_102.wrapping_add(0xC00) as i16 as u32) as i32) < (field_7fbd3e5c as i32) {
                return field_7fbd3e5c;
            }
            write_u16(this + 0x102, field_7fbd3e5c as u16);
            write_u32(this + 0x360, 2);
        }
        chosen_3 = field_7fbd3e5c;
    }
    chosen_3
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC5FF0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8023a0b0_80ac5ff0(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, arg3.wrapping_add(0x7F8), platform::rel(0x80B5_928Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, arg3.wrapping_add(0x83C), arg3.wrapping_add(0x7FC), stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_03F8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x83C), global);
    let global_2 = read_f32(platform::rel(0x80B3_03F8usize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call(arg3.wrapping_add(0x7FC), arg3.wrapping_add(0x83C), global_2);
    let result_5 = call1(0x8003_BC30, arg3);
    result_5
}

/// Calls `0x8003BC70`.
///
/// # Original (untabled)
/// - Address: `0x80AC6070` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003bc70_80ac6070(arg3: u32) -> u32 {
    let result = call1(0x8003_BC70, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC6080` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_8003bc80_80ac6080(this: usize) -> u32 {
    let object_7fc = read_u32(this + 0x7FC) as usize;
    let method = read_u32(object_7fc + 0x1C) as usize;
    call1(method, (this + 0x7FC) as u32);
    let result_2 = call1(0x8003_BC80, this as u32);
    result_2
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC60D0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8023a0b0_80ac60d0(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call2(0x8023_A0B0, (this + 0x7F8) as u32, platform::rel(0x80B5_928Cu32));
    write_u32(stack, result);
    call4(0x8016_51F0, (this + 0x83C) as u32, (this + 0x7FC) as u32, stack as u32, 0);
    let global = read_f32(platform::rel(0x80B3_042Cusize));
    let method_call = platform::guest_fn!(0x8016_9F80, fn(u32, u32, f32) -> u32);
    method_call((this + 0x7FC) as u32, (this + 0x83C) as u32, global);
    let global_2 = read_f32(platform::rel(0x80B3_03F8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    method_call((this + 0x83C) as u32, global_2);
    let global_3 = read_f32(platform::rel(0x80B3_03F4usize));
    let global_4 = read_f32(platform::rel(0x80B3_0444usize));
    write_u32(this + 0x77C, 1);
    write_f32(this + 0xE8, global_3);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_3);
    let method_call = platform::guest_fn!(0x8009_6240, fn(u32, u32, f32) -> u32);
    let result_5 = method_call(this as u32, (this + 0xAC) as u32, global_3);
    write_u8(this + 0x348, result_5 as u8);
    write_u32(this + 0x360, 1);
    result_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC6190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac6190() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC61A0` (`d_enemiesNP`), 380 bytes.
pub unsafe fn step_through_8006cde0_80ac61a0(this: usize) -> u32 {
    let object_7fc = read_u32(this + 0x7FC) as usize;
    let method_4 = read_u32(object_7fc + 0x1C) as usize;
    call1(method_4, (this + 0x7FC) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    call1(0x8009_6F60, this as u32);
    let field_274 = read_u32(this + 0x274);
    call2(0x8006_EF40, (this + 0x1EC) as u32, field_274);
    call1(0x8009_7050, this as u32);
    let result_7 = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result_7 != 0 {
        let global = read_f32(platform::rel(0x80B3_03F4usize));
        write_f32(this + 0xEC, global);
        chosen = 1;
    } else {
        chosen = 0;
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_102 = read_u16(this + 0x102) as i16 as u32;
    let field_7fbd3e5c = read_u16(((field_348 << 1).wrapping_sub(0x7FBD_3E5C)) as usize) as i16 as u32;
    if (field_102 as i32) > (field_7fbd3e5c as i32) {
        write_u16(this + 0x102, field_102.wrapping_sub(0x400) as u16);
        if ((field_102.wrapping_sub(0x400) as i16 as u32) as i32) > (field_7fbd3e5c as i32) {
            let field_360 = read_u32(this + 0x360);
            let chosen_2: u32;
            if field_360 != 1 {
                if field_360 == 2 {
                    let chosen_3: u32;
                    if chosen != 0 {
                        let chosen_4: u32;
                        if 0 != 0 {
                            write_u8(this + 0x7C4, 0);
                            let object_60 = read_u32(this + 0x60) as usize;
                            let method_3 = read_u32(object_60 + 0xD4) as usize;
                            let result_8 = call3(method_3, this as u32, platform::rel(0x80B7_5BB0u32), 0);
                            chosen_4 = result_8;
                        } else {
                            chosen_4 = field_7fbd3e5c;
                        }
                        chosen_3 = chosen_4;
                    } else {
                        chosen_3 = field_7fbd3e5c;
                    }
                    return chosen_3;
                }
                chosen_2 = field_7fbd3e5c;
            } else {
                let field_100 = read_u16(this + 0x100) as i16 as u32;
                write_u16(this + 0x100, field_100.wrapping_add(0xC00) as u16);
                if (field_100 as i32) < 0 {
                    if ((field_100.wrapping_add(0xC00) as i16 as u32) as i32) >= 0 {
                        write_u16(this + 0x100, 0);
                        write_u32(this + 0x360, 2);
                        return 0;
                    }
                }
                chosen_2 = field_100;
            }
            return chosen_2;
        }
        write_u16(this + 0x102, field_7fbd3e5c as u16);
    } else {
        if (field_102 as i32) < (field_7fbd3e5c as i32) {
            write_u16(this + 0x102, field_102.wrapping_add(0x400) as u16);
            if ((field_102.wrapping_add(0x400) as i16 as u32) as i32) < (field_7fbd3e5c as i32) {
                let field_360_2 = read_u32(this + 0x360);
                let chosen_5: u32;
                if field_360_2 != 1 {
                    if field_360_2 == 2 {
                        let chosen_6: u32;
                        if chosen != 0 {
                            let chosen_7: u32;
                            if 0 != 0 {
                                write_u8(this + 0x7C4, 0);
                                let object_60_2 = read_u32(this + 0x60) as usize;
                                let method = read_u32(object_60_2 + 0xD4) as usize;
                                let result_9 = call3(method, this as u32, platform::rel(0x80B7_5BB0u32), 0);
                                chosen_7 = result_9;
                            } else {
                                chosen_7 = field_7fbd3e5c;
                            }
                            chosen_6 = chosen_7;
                        } else {
                            chosen_6 = field_7fbd3e5c;
                        }
                        return chosen_6;
                    }
                    chosen_5 = field_7fbd3e5c;
                } else {
                    let field_100_2 = read_u16(this + 0x100) as i16 as u32;
                    write_u16(this + 0x100, field_100_2.wrapping_add(0xC00) as u16);
                    if (field_100_2 as i32) < 0 {
                        if ((field_100_2.wrapping_add(0xC00) as i16 as u32) as i32) >= 0 {
                            write_u16(this + 0x100, 0);
                            write_u32(this + 0x360, 2);
                            return 0;
                        }
                    }
                    chosen_5 = field_100_2;
                }
                return chosen_5;
            }
            write_u16(this + 0x102, field_7fbd3e5c as u16);
        }
    }
    let field_360_3 = read_u32(this + 0x360);
    let chosen_8: u32;
    if field_360_3 != 1 {
        if field_360_3 == 2 {
            let chosen_9: u32;
            if chosen != 0 {
                let chosen_10: u32;
                if 1 != 0 {
                    write_u8(this + 0x7C4, 0);
                    let object_60_3 = read_u32(this + 0x60) as usize;
                    let method_2 = read_u32(object_60_3 + 0xD4) as usize;
                    let result_10 = call3(method_2, this as u32, platform::rel(0x80B7_5BB0u32), 1);
                    chosen_10 = result_10;
                } else {
                    chosen_10 = field_7fbd3e5c;
                }
                chosen_9 = chosen_10;
            } else {
                chosen_9 = field_7fbd3e5c;
            }
            return chosen_9;
        }
        chosen_8 = field_7fbd3e5c;
    } else {
        let field_100_3 = read_u16(this + 0x100) as i16 as u32;
        write_u16(this + 0x100, field_100_3.wrapping_add(0xC00) as u16);
        if (field_100_3 as i32) < 0 {
            if ((field_100_3.wrapping_add(0xC00) as i16 as u32) as i32) >= 0 {
                write_u16(this + 0x100, 0);
                write_u32(this + 0x360, 2);
                return 0;
            }
        }
        chosen_8 = field_100_3;
    }
    chosen_8
}

/// Calls `0x80039590`.
///
/// # Original (untabled)
/// - Address: `0x80AC6320` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80039590_80ac6320(arg3: u32) -> u32 {
    let result = call1(0x8003_9590, arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AC6330` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ac6330() -> u32 {
    0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC6340` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac6340() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC6350` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac6350() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AC6360` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ac6360() -> u32 {
    1
}

/// Calls `0x8008F9F0`.
///
/// # Original (untabled)
/// - Address: `0x80AC6370` (`d_enemiesNP`), 28 bytes.
pub unsafe fn forward_to_8008f9f0_80ac6370(_arg3: u32, arg4: u32) -> u32 {
    let result = call5(0x8008_F9F0, platform::rel(0x80B5_9834u32), 0, arg4, 0, 0);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AC6390` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ac6390() -> u32 {
    0
}

/// Calls the virtual method in slot `+0x2D4`.
///
/// # Original (untabled)
/// - Address: `0x80AC63A0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_2d4_80ac63a0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x2D4) as usize;
    let result = call1(method, this as u32);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AC63B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ac63b0() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC63C0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80ac63c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_39E4);
    ((0u32.wrapping_sub((0u32.wrapping_sub(result_2) | result_2) >> 31)) | ((0u32.wrapping_sub(result_2) | result_2) >> 31)) >> 31
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC6420` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac6420() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AC6430` (`d_enemiesNP`), 36 bytes.
pub unsafe fn call_slot_d4_80ac6430(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_5BB0u32));
    result
}

/// Calls `0x80AC5100`.
///
/// # Original (untabled)
/// - Address: `0x80AC6450` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ac5100_80ac6450(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AC_5100usize), arg3);
    result
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AC6460` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80ac6460(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC6490` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_80168d80_80ac6490(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x83C) != 0 {
            call2(0x8016_8D80, arg3.wrapping_add(0x83C), 0);
        }
        call2(0x8016_9D20, arg3.wrapping_add(0x7FC), 0xFFFF_FFFF);
        call2(0x8006_9060, arg3.wrapping_add(0x7DC), 0xFFFF_FFFF);
        call2(0x8003_8080, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC6520` (`d_enemiesNP`), 1652 bytes.
pub unsafe fn step_through_8015f7c0_80ac6520() -> u32 {
    // The original's frame of 0x150 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 82]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_95C0usize));
    let global_2 = read_u32(platform::rel(0x80B5_95C4usize));
    let global_3 = read_u32(platform::rel(0x80B5_95C8usize));
    let global_4 = read_u32(platform::rel(0x80B5_95CCusize));
    let global_5 = read_u32(platform::rel(0x80B5_95D0usize));
    let global_6 = read_u32(platform::rel(0x80B5_95D4usize));
    let global_7 = read_u32(platform::rel(0x80B5_95D8usize));
    let global_8 = read_u32(platform::rel(0x80B5_95DCusize));
    let global_9 = read_u32(platform::rel(0x80B5_95E0usize));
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
    method_call(platform::rel(0x80B7_5BB0u32), platform::rel(0x80B5_96E0u32), platform::rel(0x80B5_95D8u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_5BB0usize), platform::rel(0x80B5_9800u32));
    write_u32(platform::rel(0x80B7_5BBCusize), local_11c);
    write_u32(platform::rel(0x80B7_5BC0usize), local_120);
    write_u32(platform::rel(0x80B7_5BC4usize), local_124);
    write_u32(platform::rel(0x80B7_5BC8usize), local_110);
    write_u32(platform::rel(0x80B7_5BCCusize), local_114);
    write_u32(platform::rel(0x80B7_5BD0usize), local_118);
    write_u32(platform::rel(0x80B7_5BD4usize), local_104);
    write_u32(platform::rel(0x80B7_5BD8usize), local_108);
    write_u32(platform::rel(0x80B7_5BDCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5BB0u32), platform::rel(0x80AC_6BA0u32), platform::rel(0x80B7_5BA0u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B5_95E4usize));
    let global_11 = read_u32(platform::rel(0x80B5_95E8usize));
    let global_12 = read_u32(platform::rel(0x80B5_95ECusize));
    let global_13 = read_u32(platform::rel(0x80B5_95F0usize));
    let global_14 = read_u32(platform::rel(0x80B5_95F4usize));
    let global_15 = read_u32(platform::rel(0x80B5_95F8usize));
    let global_16 = read_u32(platform::rel(0x80B5_95FCusize));
    let global_17 = read_u32(platform::rel(0x80B5_9600usize));
    let global_18 = read_u32(platform::rel(0x80B5_9604usize));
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
    method_call(platform::rel(0x80B7_5BF0u32), platform::rel(0x80B5_96F8u32), platform::rel(0x80B5_95FCu32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_5BF0usize), platform::rel(0x80B5_9800u32));
    write_u32(platform::rel(0x80B7_5BFCusize), local_f8);
    write_u32(platform::rel(0x80B7_5C00usize), local_fc);
    write_u32(platform::rel(0x80B7_5C04usize), local_100);
    write_u32(platform::rel(0x80B7_5C08usize), local_ec);
    write_u32(platform::rel(0x80B7_5C0Cusize), local_f0);
    write_u32(platform::rel(0x80B7_5C10usize), local_f4);
    write_u32(platform::rel(0x80B7_5C14usize), local_e0);
    write_u32(platform::rel(0x80B7_5C18usize), local_e4);
    write_u32(platform::rel(0x80B7_5C1Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5BF0u32), platform::rel(0x80AC_6BA0u32), platform::rel(0x80B7_5BE0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B5_9608usize));
    let global_20 = read_u32(platform::rel(0x80B5_960Cusize));
    let global_21 = read_u32(platform::rel(0x80B5_9610usize));
    let global_22 = read_u32(platform::rel(0x80B5_9614usize));
    let global_23 = read_u32(platform::rel(0x80B5_9618usize));
    let global_24 = read_u32(platform::rel(0x80B5_961Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_9620usize));
    let global_26 = read_u32(platform::rel(0x80B5_9624usize));
    let global_27 = read_u32(platform::rel(0x80B5_9628usize));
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
    method_call(platform::rel(0x80B7_5C30u32), platform::rel(0x80B5_9718u32), platform::rel(0x80B5_9620u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_5C30usize), platform::rel(0x80B5_9800u32));
    write_u32(platform::rel(0x80B7_5C3Cusize), local_d4);
    write_u32(platform::rel(0x80B7_5C40usize), local_d8);
    write_u32(platform::rel(0x80B7_5C44usize), local_dc);
    write_u32(platform::rel(0x80B7_5C48usize), local_c8);
    write_u32(platform::rel(0x80B7_5C4Cusize), local_cc);
    write_u32(platform::rel(0x80B7_5C50usize), local_d0);
    write_u32(platform::rel(0x80B7_5C54usize), local_bc);
    write_u32(platform::rel(0x80B7_5C58usize), local_c0);
    write_u32(platform::rel(0x80B7_5C5Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5C30u32), platform::rel(0x80AC_6BA0u32), platform::rel(0x80B7_5C20u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B5_962Cusize));
    let global_29 = read_u32(platform::rel(0x80B5_9630usize));
    let global_30 = read_u32(platform::rel(0x80B5_9634usize));
    let global_31 = read_u32(platform::rel(0x80B5_9638usize));
    let global_32 = read_u32(platform::rel(0x80B5_963Cusize));
    let global_33 = read_u32(platform::rel(0x80B5_9640usize));
    let global_34 = read_u32(platform::rel(0x80B5_9644usize));
    let global_35 = read_u32(platform::rel(0x80B5_9648usize));
    let global_36 = read_u32(platform::rel(0x80B5_964Cusize));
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
    method_call(platform::rel(0x80B7_5C70u32), platform::rel(0x80B5_9730u32), platform::rel(0x80B5_9644u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_5C70usize), platform::rel(0x80B5_9800u32));
    write_u32(platform::rel(0x80B7_5C7Cusize), local_b0);
    write_u32(platform::rel(0x80B7_5C80usize), local_b4);
    write_u32(platform::rel(0x80B7_5C84usize), local_b8);
    write_u32(platform::rel(0x80B7_5C88usize), local_a4);
    write_u32(platform::rel(0x80B7_5C8Cusize), local_a8);
    write_u32(platform::rel(0x80B7_5C90usize), local_ac);
    write_u32(platform::rel(0x80B7_5C94usize), local_98);
    write_u32(platform::rel(0x80B7_5C98usize), local_9c);
    write_u32(platform::rel(0x80B7_5C9Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5C70u32), platform::rel(0x80AC_6BA0u32), platform::rel(0x80B7_5C60u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B5_9650usize));
    let global_38 = read_u32(platform::rel(0x80B5_9654usize));
    let global_39 = read_u32(platform::rel(0x80B5_9658usize));
    let global_40 = read_u32(platform::rel(0x80B5_965Cusize));
    let global_41 = read_u32(platform::rel(0x80B5_9660usize));
    let global_42 = read_u32(platform::rel(0x80B5_9664usize));
    let global_43 = read_u32(platform::rel(0x80B5_9668usize));
    let global_44 = read_u32(platform::rel(0x80B5_966Cusize));
    let global_45 = read_u32(platform::rel(0x80B5_9670usize));
    write_u32(stack + 0x6C, global_37);
    write_u32(stack + 0x70, global_38);
    write_u32(stack + 0x74, global_39);
    write_u32(stack + 0x78, global_40);
    write_u32(stack + 0x7C, global_41);
    write_u32(stack + 0x80, global_42);
    write_u32(stack + 0x84, global_43);
    write_u32(stack + 0x88, global_44);
    write_u32(stack + 0x8C, global_45);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_6C90usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B5_9668u32), global_44, global_43, global_42, global_41, global_40, global_39, global_38);
    call2(0x8015_F7C0, platform::rel(0x80B7_5CACu32), platform::rel(0x80B5_9750u32));
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_5CB8usize), local_8c);
    write_u32(platform::rel(0x80B7_5CBCusize), local_90);
    write_u32(platform::rel(0x80B7_5CC0usize), local_94);
    write_u32(platform::rel(0x80B7_5CC4usize), local_80);
    write_u32(platform::rel(0x80B7_5CC8usize), local_84);
    write_u32(platform::rel(0x80B7_5CCCusize), local_88);
    write_u32(platform::rel(0x80B7_5CD0usize), local_74);
    write_u32(platform::rel(0x80B7_5CD4usize), local_78);
    write_u32(platform::rel(0x80B7_5CD8usize), local_7c);
    write_u32(platform::rel(0x80B7_5CACusize), platform::rel(0x80B5_97CCu32));
    write_u32(platform::rel(0x80B7_5CDCusize), result_9);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5CACu32), platform::rel(0x80AC_6C00u32), platform::rel(0x80B7_5CA0u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B5_9674usize));
    let global_47 = read_u32(platform::rel(0x80B5_9678usize));
    let global_48 = read_u32(platform::rel(0x80B5_967Cusize));
    let global_49 = read_u32(platform::rel(0x80B5_9680usize));
    let global_50 = read_u32(platform::rel(0x80B5_9684usize));
    let global_51 = read_u32(platform::rel(0x80B5_9688usize));
    let global_52 = read_u32(platform::rel(0x80B5_968Cusize));
    let global_53 = read_u32(platform::rel(0x80B5_9690usize));
    let global_54 = read_u32(platform::rel(0x80B5_9694usize));
    write_u32(stack + 0x48, global_46);
    write_u32(stack + 0x4C, global_47);
    write_u32(stack + 0x50, global_48);
    write_u32(stack + 0x54, global_49);
    write_u32(stack + 0x58, global_50);
    write_u32(stack + 0x5C, global_51);
    write_u32(stack + 0x60, global_52);
    write_u32(stack + 0x64, global_53);
    write_u32(stack + 0x68, global_54);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_6C80usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_12 = method_call(platform::rel(0x80B5_968Cu32), global_53, global_52, global_51, global_50, global_49, global_48, global_47);
    call2(0x8015_F7C0, platform::rel(0x80B7_5CECu32), platform::rel(0x80B5_976Cu32));
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_5CF8usize), local_68);
    write_u32(platform::rel(0x80B7_5CFCusize), local_6c);
    write_u32(platform::rel(0x80B7_5D00usize), local_70);
    write_u32(platform::rel(0x80B7_5D04usize), local_5c);
    write_u32(platform::rel(0x80B7_5D08usize), local_60);
    write_u32(platform::rel(0x80B7_5D0Cusize), local_64);
    write_u32(platform::rel(0x80B7_5D10usize), local_50);
    write_u32(platform::rel(0x80B7_5D14usize), local_54);
    write_u32(platform::rel(0x80B7_5D18usize), local_58);
    write_u32(platform::rel(0x80B7_5CECusize), platform::rel(0x80B5_97CCu32));
    write_u32(platform::rel(0x80B7_5D1Cusize), result_12);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5CECu32), platform::rel(0x80AC_6C00u32), platform::rel(0x80B7_5CE0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B5_9698usize));
    let global_56 = read_u32(platform::rel(0x80B5_969Cusize));
    let global_57 = read_u32(platform::rel(0x80B5_96A0usize));
    let global_58 = read_u32(platform::rel(0x80B5_96A4usize));
    let global_59 = read_u32(platform::rel(0x80B5_96A8usize));
    let global_60 = read_u32(platform::rel(0x80B5_96ACusize));
    let global_61 = read_u32(platform::rel(0x80B5_96B0usize));
    let global_62 = read_u32(platform::rel(0x80B5_96B4usize));
    let global_63 = read_u32(platform::rel(0x80B5_96B8usize));
    write_u32(stack + 0x24, global_55);
    write_u32(stack + 0x28, global_56);
    write_u32(stack + 0x2C, global_57);
    write_u32(stack + 0x30, global_58);
    write_u32(stack + 0x34, global_59);
    write_u32(stack + 0x38, global_60);
    write_u32(stack + 0x3C, global_61);
    write_u32(stack + 0x40, global_62);
    write_u32(stack + 0x44, global_63);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_6C70usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B5_96B0u32), global_62, global_61, global_60, global_59, global_58, global_57, global_56);
    call2(0x8015_F7C0, platform::rel(0x80B7_5D2Cu32), platform::rel(0x80B5_9788u32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_5D38usize), local_44);
    write_u32(platform::rel(0x80B7_5D3Cusize), local_48);
    write_u32(platform::rel(0x80B7_5D40usize), local_4c);
    write_u32(platform::rel(0x80B7_5D44usize), local_38);
    write_u32(platform::rel(0x80B7_5D48usize), local_3c);
    write_u32(platform::rel(0x80B7_5D4Cusize), local_40);
    write_u32(platform::rel(0x80B7_5D50usize), local_2c);
    write_u32(platform::rel(0x80B7_5D54usize), local_30);
    write_u32(platform::rel(0x80B7_5D58usize), local_34);
    write_u32(platform::rel(0x80B7_5D2Cusize), platform::rel(0x80B5_97CCu32));
    write_u32(platform::rel(0x80B7_5D5Cusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5D2Cu32), platform::rel(0x80AC_6C00u32), platform::rel(0x80B7_5D20u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B5_96BCusize));
    let global_65 = read_u32(platform::rel(0x80B5_96C0usize));
    let global_66 = read_u32(platform::rel(0x80B5_96C4usize));
    let global_67 = read_u32(platform::rel(0x80B5_96C8usize));
    let global_68 = read_u32(platform::rel(0x80B5_96CCusize));
    let global_69 = read_u32(platform::rel(0x80B5_96D0usize));
    let global_70 = read_u32(platform::rel(0x80B5_96D4usize));
    let global_71 = read_u32(platform::rel(0x80B5_96D8usize));
    let global_72 = read_u32(platform::rel(0x80B5_96DCusize));
    write_u32(stack, global_64);
    write_u32(stack + 4, global_65);
    write_u32(stack + 8, global_66);
    write_u32(stack + 0xC, global_67);
    write_u32(stack + 0x10, global_68);
    write_u32(stack + 0x14, global_69);
    write_u32(stack + 0x18, global_70);
    write_u32(stack + 0x1C, global_71);
    write_u32(stack + 0x20, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_6C60usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B5_96D4u32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_5D6Cu32), platform::rel(0x80B5_97A8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5D78usize), local_20);
    write_u32(platform::rel(0x80B7_5D7Cusize), local_24);
    write_u32(platform::rel(0x80B7_5D80usize), local_28);
    write_u32(platform::rel(0x80B7_5D84usize), local_14);
    write_u32(platform::rel(0x80B7_5D88usize), local_18);
    write_u32(platform::rel(0x80B7_5D8Cusize), local_1c);
    write_u32(platform::rel(0x80B7_5D90usize), local_8);
    write_u32(platform::rel(0x80B7_5D94usize), local_c);
    write_u32(platform::rel(0x80B7_5D98usize), local_10);
    write_u32(platform::rel(0x80B7_5D6Cusize), platform::rel(0x80B5_97CCu32));
    write_u32(platform::rel(0x80B7_5D9Cusize), result_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B7_5D6Cu32), platform::rel(0x80AC_6C00u32), platform::rel(0x80B7_5D60u32), local_c, local_8, local_1c, local_18, local_14);
    result_20
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC6CA0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80ac6d80_80ac6ca0(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_3, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_5 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_5, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_2 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_2, object_30_5 as u32);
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
                    let method = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x80AC_6D80usize), field_30);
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
/// - Address: `0x80AC6EF0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ac6ef0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7080` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_8006d090_80ac7080(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_046Cusize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call5(0x8006_D090, (this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_0450u32), 0, platform::rel(0x80B3_0460u32));
    let field_4 = read_u32(this + 4);
    let global_2 = read_f32(platform::rel(0x80B3_0470usize));
    let field_391 = u32::from(read_u8(this + 0x391));
    let global_3 = read_f32(platform::rel(0x80B3_0474usize));
    let global_4 = read_f32(platform::rel(0x80B3_0478usize));
    let global_5 = read_f32(platform::rel(0x80B3_047Cusize));
    let global_6 = read_f32(0x8042_BB08);
    let global_7 = read_f32(0x8042_BB0C);
    let field_7fbd44e0 = read_f32(((field_391 << 2).wrapping_sub(0x7FBD_44E0)) as usize);
    let global_8 = read_f32(platform::rel(0x80B3_0480usize));
    write_f32(this + 0xD0, global_2);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global_2);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_4);
    write_f32(this + 0x31C, global_4);
    write_f32(this + 0x328, global_6);
    write_f32(this + 0x32C, global_7);
    write_f32(this + 0xB4, field_7fbd44e0);
    write_u16(this + 0x748, 2);
    write_u32(this + 0x518, 2);
    write_f32(this + 0x164, global_2);
    write_f32(this + 0x168, global_5);
    write_f32(this + 0x16C, global_8);
    write_f32(this + 0x170, global_5);
    let chosen: u32;
    if (field_4 >> 28) & 1 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result_2 = method_call(this as u32, platform::rel(0x80B7_5DD8u32), field_391, global_5, field_7fbd44e0, global_7, global_6, global_4, global_3, global_2);
        chosen = result_2;
    } else {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32, f32, f32, f32, f32, f32, f32) -> u32);
        let result_3 = method_call(this as u32, 0x8035_35EC, field_391, global_5, field_7fbd44e0, global_7, global_6, global_4, global_3, global_2);
        chosen = result_3;
    }
    chosen
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC71B0` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_virtual_80ac71b0(this: usize, arg4: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_5c = read_f32(arg4 + 0x5C);
    if field_348 == 1 {
        let global = read_f32(platform::rel(0x80B3_0470usize));
        if field_5c > global {
            let object_394 = read_u32(this + 0x394) as usize;
            let method_10 = read_u32(object_394 + 0x28) as usize;
            let method_call = platform::guest_fn!(method_10, fn(u32, f32) -> u32);
            let result = method_call((this + 0x394) as u32, field_5c);
            let vtable = read_u32(result as usize) as usize;
            let method_9 = read_u32(vtable + 0x14) as usize;
            let result_2 = call2(method_9, result, platform::rel(0x80B7_5DD8u32));
            let chosen: u32;
            if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
                let field_e8 = read_f32(this + 0xE8);
                write_f32(this + 0xE8, -field_e8);
                chosen = result_2;
            } else {
                let object_394_2 = read_u32(this + 0x394) as usize;
                let method_7 = read_u32(object_394_2 + 0x28) as usize;
                let result_3 = call1(method_7, (this + 0x394) as u32);
                let vtable_2 = read_u32(result_3 as usize) as usize;
                let method_4 = read_u32(vtable_2 + 0x14) as usize;
                let result_4 = call2(method_4, result_3, 0x8035_362C);
                let chosen_2: u32;
                if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
                    let object_60 = read_u32(this + 0x60) as usize;
                    let method_8 = read_u32(object_60 + 0xD4) as usize;
                    let result_5 = call2(method_8, this as u32, 0x8035_362C);
                    chosen_2 = result_5;
                } else {
                    chosen_2 = result_4;
                }
                chosen = chosen_2;
            }
            return chosen;
        }
    }
    let chosen_3: u32;
    if field_348 == 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0470usize));
        let chosen_4: u32;
        if field_5c < global_2 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_3 = read_u32(object_394_3 + 0x28) as usize;
            let method_call = platform::guest_fn!(method_3, fn(u32, f32) -> u32);
            let result_6 = method_call((this + 0x394) as u32, field_5c);
            let vtable_3 = read_u32(result_6 as usize) as usize;
            let method_6 = read_u32(vtable_3 + 0x14) as usize;
            let result_7 = call2(method_6, result_6, platform::rel(0x80B7_5DD8u32));
            let chosen_5: u32;
            if (0u32.wrapping_sub(result_7) | result_7) >> 31 != 0 {
                let field_e8_2 = read_f32(this + 0xE8);
                write_f32(this + 0xE8, -field_e8_2);
                chosen_5 = result_7;
            } else {
                let object_394_4 = read_u32(this + 0x394) as usize;
                let method = read_u32(object_394_4 + 0x28) as usize;
                let result_8 = call1(method, (this + 0x394) as u32);
                let vtable_4 = read_u32(result_8 as usize) as usize;
                let method_2 = read_u32(vtable_4 + 0x14) as usize;
                let result_9 = call2(method_2, result_8, 0x8035_362C);
                let chosen_6: u32;
                if (0u32.wrapping_sub(result_9) | result_9) >> 31 == 0 {
                    let object_60_2 = read_u32(this + 0x60) as usize;
                    let method_5 = read_u32(object_60_2 + 0xD4) as usize;
                    let result_10 = call2(method_5, this as u32, 0x8035_362C);
                    chosen_6 = result_10;
                } else {
                    chosen_6 = result_9;
                }
                chosen_5 = chosen_6;
            }
            chosen_4 = chosen_5;
        } else {
            chosen_4 = this as u32;
        }
        chosen_3 = chosen_4;
    } else {
        chosen_3 = this as u32;
    }
    chosen_3
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80AC72C0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_e8_80ac72c0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_7f4cfb78 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0488u32))) as usize);
    let global = read_f32(platform::rel(0x80B3_0470usize));
    write_f32(this + 0xE8, field_7f4cfb78);
    write_f32(this + 0xEC, global);
    field_7f4cfb78
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC72F0` (`d_enemiesNP`), 396 bytes.
pub unsafe fn step_through_80070cb0_80ac72f0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0490usize));
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    let result = call1(0x8007_0CB0, (this + 0x1EC) as u32);
    let chosen: u32;
    if result != 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0494usize));
        let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
        let result_2 = method_call((this + 0x584) as u32, global_2);
        if result_2 == 0 {
            let global_3 = read_f32(platform::rel(0x80B3_0498usize));
            let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
            let result_3 = method_call((this + 0x584) as u32, global_3);
            if result_3 == 0 {
                let global_4 = read_f32(platform::rel(0x80B3_04A0usize));
                let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                let result_4 = method_call((this + 0x584) as u32, global_4);
                if result_4 == 0 {
                    let global_5 = read_f32(platform::rel(0x80B3_04A4usize));
                    let method_call = platform::guest_fn!(0x8016_90E0, fn(u32, f32) -> u32);
                    let result_5 = method_call((this + 0x584) as u32, global_5);
                    if result_5 == 0 {
                        return result_5;
                    }
                }
                let field_728 = read_f32(this + 0x728);
                let global_6 = read_f32(platform::rel(0x80B3_049Cusize));
                let field_72c = read_f32(this + 0x72C);
                let field_724 = read_f32(this + 0x724);
                write_f32(stack + 0xC, field_724);
                write_f32(stack + 0x10, fsubs(f64::from(field_728), f64::from(global_6)));
                write_f32(stack + 0x14, field_72c);
                let method_call = platform::guest_fn!(0x8007_0720, fn(u32, f32, f32, f32) -> u32);
                let result_6 = method_call((this + 0x1EC) as u32, field_728, field_724, field_72c);
                let chosen_2: u32;
                if result_6 & 0xFFFF == 0xC {
                    let result_7 = call5(0x8016_C890, platform::rel(0x80B5_9854u32), 0, (stack + 0xC) as u32, 0, stack as u32);
                    chosen_2 = result_7;
                } else {
                    let result_8 = call5(0x8016_C890, platform::rel(0x80B5_9868u32), 0, (stack + 0xC) as u32, 0, stack as u32);
                    chosen_2 = result_8;
                }
                return chosen_2;
            }
        }
        let field_71c = read_f32(this + 0x71C);
        let global_7 = read_f32(platform::rel(0x80B3_049Cusize));
        let field_720 = read_f32(this + 0x720);
        let field_718 = read_f32(this + 0x718);
        write_f32(stack + 0xC, field_718);
        write_f32(stack + 0x10, fsubs(f64::from(field_71c), f64::from(global_7)));
        write_f32(stack + 0x14, field_720);
        let method_call = platform::guest_fn!(0x8007_0720, fn(u32, f32, f32, f32) -> u32);
        let result_9 = method_call((this + 0x1EC) as u32, field_71c, field_718, field_720);
        if result_9 & 0xFFFF != 0xC {
            let result_10 = call5(0x8016_C890, platform::rel(0x80B5_9868u32), 0, (stack + 0xC) as u32, 0, stack as u32);
            return result_10;
        }
        let result_11 = call5(0x8016_C890, platform::rel(0x80B5_9854u32), 0, (stack + 0xC) as u32, 0, stack as u32);
        chosen = result_11;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7480` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_8006ced0_80ac7480(arg3: u32) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    call2(0x8006_CED0, (stack + 0xC) as u32, arg3);
    let global = read_f32(platform::rel(0x80B3_04A8usize));
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global);
    call5(0x8016_C890, platform::rel(0x80B5_9878u32), 0, (stack + 0xC) as u32, 0, stack as u32);
    call5(0x8016_C890, platform::rel(0x80B5_9890u32), 0, (stack + 0xC) as u32, 0, stack as u32);
    let result_4 = call5(0x8016_C890, platform::rel(0x80B5_98A8u32), 0, (stack + 0xC) as u32, 0, 0);
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7520` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80064610_80ac7520(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_04ACusize));
    let field_ac = read_f32(this + 0xAC);
    let field_391 = u32::from(read_u8(this + 0x391));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0xC, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(global)));
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(0x33, (field_391 << 16) | 4, (stack + 0xC) as u32, 0, 0, global, fadds(f64::from(global), f64::from(field_ac)), field_b0, field_b4);
    let result_2 = call5(0x8006_4610, 0x33, ((field_391 << 16) | 0x0100_0000) | 4, stack as u32, 0, 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC75C0` (`d_enemiesNP`), 148 bytes.
pub unsafe fn step_through_80064610_80ac75c0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_04B0usize));
    let field_ac = read_f32(this + 0xAC);
    let field_391 = u32::from(read_u8(this + 0x391));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0xC, fadds(f64::from(global), f64::from(field_ac)));
    write_f32(stack + 0x14, field_b4);
    write_f32(stack, fsubs(f64::from(field_ac), f64::from(global)));
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let method_call = platform::guest_fn!(0x8006_4610, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call(0x33, (field_391 << 16) | 5, (stack + 0xC) as u32, 0, 0, global, fadds(f64::from(global), f64::from(field_ac)), field_b0, field_b4);
    let result_2 = call5(0x8006_4610, 0x33, ((field_391 << 16) | 0x0100_0000) | 5, stack as u32, 0, 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7660` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_800b8700_80ac7660(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_04C4usize));
    let global_2 = read_f32(platform::rel(0x80B3_04C0usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_7f4cfb48 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_04B8u32))) as usize);
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B3_04C8usize));
    write_u32(stack + 0x1C, 0);
    let global_4 = read_f32(platform::rel(0x80B3_04CCusize));
    write_u32(stack + 0x24, 0);
    let global_5 = read_f32(platform::rel(0x80B3_0470usize));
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
    write_f32(stack + 0xC, fadds(f64::from(field_ac), f64::from(field_7f4cfb48)));
    write_f32(stack + 0x10, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x14, field_b4);
    write_u32(stack + 0x18, 3);
    write_f32(stack + 0x1C, fadds(f64::from(field_ac), f64::from(field_7f4cfb48)));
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
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, platform::rel(0x80B3_0450u32), global_4, global_3, global, fadds(f64::from(field_ac), f64::from(field_7f4cfb48)), fsubs(f64::from(field_b0), f64::from(global_2)), field_b4);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC78F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac78f0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7AC0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_80034260_80ac7ac0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_047Cusize));
    let method_call = platform::guest_fn!(0x8003_4260, fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B5_9C58u32), 0, global);
    let result_2 = call3(0x8003_42F0, arg3, platform::rel(0x80B5_9C4Cu32), 0);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7B20` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80ac7b20(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_7F00, global, 0x1FE, stack as u32, 0);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC7C10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac7c10() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7C20` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80034260_80ac7c20(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0470usize));
    let method_call = platform::guest_fn!(0x8003_4260, fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B5_9C64u32), 0, global);
    let global_2 = read_f32(platform::rel(0x80B3_04ECusize));
    let method_call = platform::guest_fn!(0x8016_8FE0, fn(u32, f32) -> u32);
    let result_2 = method_call(arg3.wrapping_add(0x584), global_2);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7D40` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80ac7d40() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_9BD0usize));
    let global_2 = read_u32(platform::rel(0x80B5_9BDCusize));
    let global_3 = read_u32(platform::rel(0x80B5_9BD4usize));
    let global_4 = read_u32(platform::rel(0x80B5_9BD8usize));
    let global_5 = read_u32(platform::rel(0x80B5_9BE0usize));
    let global_6 = read_u32(platform::rel(0x80B5_9BE4usize));
    let global_7 = read_u32(platform::rel(0x80B5_9BE8usize));
    let global_8 = read_u32(platform::rel(0x80B5_9BECusize));
    let global_9 = read_u32(platform::rel(0x80B5_9BF0usize));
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
    method_call(platform::rel(0x80B7_5DD8u32), platform::rel(0x80B5_9BF4u32), platform::rel(0x80B5_9BE8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5DD8usize), platform::rel(0x80B5_9C18u32));
    write_u32(platform::rel(0x80B7_5DE4usize), local_20);
    write_u32(platform::rel(0x80B7_5DE8usize), local_24);
    write_u32(platform::rel(0x80B7_5DECusize), local_28);
    write_u32(platform::rel(0x80B7_5DF0usize), local_14);
    write_u32(platform::rel(0x80B7_5DF4usize), local_18);
    write_u32(platform::rel(0x80B7_5DF8usize), local_1c);
    write_u32(platform::rel(0x80B7_5DFCusize), local_8);
    write_u32(platform::rel(0x80B7_5E00usize), local_c);
    write_u32(platform::rel(0x80B7_5E04usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_5DD8u32), platform::rel(0x80AC_7E50u32), platform::rel(0x80B7_5DC8u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC7EB0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ac7eb0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AC7F40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ac7f40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8430` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80064f50_80ac8430(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AC8480` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80ac8480(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC84B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac84b0() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AC84C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ac84c0() -> u32 {
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AC85D0` (`d_enemiesNP`), 112 bytes.
pub unsafe fn call_slot_d4_80ac85d0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0544usize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    if field_e8 >= global {
        write_u8(this + 0x480, 0);
    } else {
        write_u8(this + 0x480, 1);
    }
    write_u32(this + 0x5F4, 1);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, 0x8035_8004, object_4 as u32, field_e8);
    1
}

/// Calls `0x80AC9020`.
///
/// # Original (untabled)
/// - Address: `0x80AC8750` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_80ac9020_80ac8750(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0544usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_9020usize), fn(u32, u32, u32, f32) -> u32);
    let result = method_call(arg3, platform::rel(0x80B5_9C94u32), 0, global);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8770` (`d_enemiesNP`), 212 bytes.
pub unsafe fn step_through_8006a4b0_80ac8770(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0544usize));
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_e8 = read_f32(object_4 + 0xE8);
    let global_2 = read_u32(0x8042_9D5C);
    let method_call = platform::guest_fn!(0x8006_A4B0, fn(u32, u32, f32) -> u32);
    method_call(stack as u32, arg3.wrapping_add(0xAC), field_e8);
    call4(0x8019_7F00, global_2, 0x17B, stack as u32, 0);
    call2(0x8006_CED0, (stack + 8) as u32, arg3);
    let global_3 = read_u32(0x8042_9D40);
    call5(0x8006_6630, global_3, (stack + 8) as u32, (((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF, 1, 0);
    let result_5 = call1(0x8009_F6D0, arg3.wrapping_add(0x510));
    call3(platform::rel(0x80AC_8980usize), arg3, object_4 as u32, result_5);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8B90` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_800964a0_80ac8b90(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 2);
    if result == 1 {
        let field_4 = read_u32(arg5 + 4);
        let result_2 = call3(platform::rel(0x80AC_8A90usize), arg3, field_4, 0);
        return result_2;
    }
    if result == 3 {
        let field_4_2 = read_u32(arg5 + 4);
        let result_3 = call3(platform::rel(0x80AC_8A90usize), arg3, field_4_2, 0);
        return result_3;
    }
    if result == 0 {
        let result_4 = call3(0x8009_5C20, arg3, arg4, arg5 as u32);
        return result_4;
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8C20` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800964a0_80ac8c20(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    if result == 1 {
        let field_4 = read_u32(arg5 + 4);
        let result_2 = call2(0x800A_0FB0, arg3, field_4);
        return result_2;
    }
    if result == 3 {
        let field_4_2 = read_u32(arg5 + 4);
        let result_3 = call2(0x800A_0FB0, arg3, field_4_2);
        return result_3;
    }
    if result == 0 {
        let result_4 = call3(0x8009_5C80, arg3, arg4, arg5 as u32);
        return result_4;
    }
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8CB0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80ac8a90_80ac8cb0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let field_4 = read_u32(arg5 + 4);
    let method = read_u32(object_60 + 0x250) as usize;
    call2(method, this as u32, field_4);
    call3(platform::rel(0x80AC_8A90usize), this as u32, field_4, 0);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8D10` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80ac8a90_80ac8d10(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let field_4 = read_u32(arg5 + 4);
    let method = read_u32(object_60 + 0x250) as usize;
    call2(method, this as u32, field_4);
    call3(platform::rel(0x80AC_8A90usize), this as u32, field_4, 0);
    1
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8D70` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80065b80_80ac8d70(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3E8) as usize;
    let result = call1(method, object_4 as u32);
    call3(0x8006_5B80, object_4 as u32, result as i8 as u32, 0);
    let result_3 = call1(0x8009_F630, object_4 as u32);
    let global = read_f32(platform::rel(0x80B3_05C8usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_8850usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, object_4 as u32, result_3, global);
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8DF0` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_8009f690_80ac8df0(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let field_4 = read_u32(arg5 + 4);
    let method = read_u32(object_60 + 0x160) as usize;
    call2(method, this as u32, field_4);
    let result_2 = call1(0x8009_F690, field_4);
    let global = read_f32(platform::rel(0x80B3_05C8usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_8850usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, field_4, result_2, global);
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AC8E60` (`d_enemiesNP`), 264 bytes.
pub unsafe fn step_through_80064a30_80ac8e60(this: usize, _arg4: u32, arg5: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let object_4 = read_u32(arg5 + 4) as usize;
    let field_ac = read_f32(this + 0xAC);
    let field_d0 = read_f32(this + 0xD0);
    let field_ac_2 = read_f32(object_4 + 0xAC);
    let field_d0_2 = read_f32(object_4 + 0xD0);
    let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, f32, f32, f32) -> u32);
    method_call(this as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result_2 = call1(method, object_4 as u32);
    let field_0 = u32::from(read_u8(result_2 as usize));
    let chosen: u32;
    if field_0 <= 3 {
        let field_134 = read_u32(object_4 + 0x134);
        call3(0x8006_5B80, object_4 as u32, field_134, 0);
        let field_134_2 = read_u32(object_4 + 0x134);
        write_u32(object_4 + 0x134, field_134_2.wrapping_add(1));
        if (field_134_2.wrapping_add(1) as i32) >= (8u32 as i32) {
            write_u32(object_4 + 0x134, 8);
        }
        let field_134_3 = read_u32(object_4 + 0x134);
        let result_4 = call2(0x8009_F710, (this + 0x510) as u32, field_134_3);
        chosen = result_4;
    } else {
        let global = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global, 0x17B, stack as u32, 0);
        chosen = 0xFFFF_FFFF;
    }
    let global_2 = read_f32(platform::rel(0x80B3_05C8usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_8850usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, object_4 as u32, chosen, global_2);
    1
}

/// Calls `0x800A8170`.
///
/// # Original (untabled)
/// - Address: `0x80AC9140` (`d_enemiesNP`), 236 bytes.
pub unsafe fn call_800a8170_80ac9140(this: usize) -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x800A_8170, this as u32);
    let field_459 = u32::from(read_u8(this + 0x459));
    let global = read_u32(platform::rel(0x80B3_05D0usize));
    let global_2 = read_u32(platform::rel(0x80B3_05E0usize));
    let global_3 = read_u32(platform::rel(0x80B3_05E8usize));
    let global_4 = read_u32(platform::rel(0x80B3_05D4usize));
    let global_5 = read_u32(platform::rel(0x80B3_05D8usize));
    let global_6 = read_u32(platform::rel(0x80B3_05DCusize));
    let global_7 = read_u32(platform::rel(0x80B3_05ECusize));
    write_u32(stack + 0x1C, global_7);
    let field_38d = u32::from(read_u8(this + 0x38D));
    let field_7fbd3e50 = read_f32(((field_459 << 2).wrapping_sub(0x7FBD_3E50)) as usize);
    let global_8 = read_f32(0x8042_C2D4);
    let global_9 = read_f32(0x8042_C2D8);
    let global_10 = read_f32(0x8042_C2D0);
    write_u32(stack, global);
    write_u32(stack + 4, global_4);
    write_u32(stack + 8, global_5);
    write_u32(stack + 0xC, global_6);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, field_7fbd3e50);
    write_f32(this + 0x418, global_8);
    write_f32(this + 0x41C, global_9);
    write_f32(this + 0x420, global_10);
    write_u32(this + 0x424, global_2);
    write_u32(stack + 0x10, global_2);
    write_u32(this + 0x428, 0xFFFF_FFFF);
    write_u32(this + 0x42C, global_3);
    write_u8(this + 0x430, field_459 as u8);
    write_u8(this + 0x431, field_38d as u8);
    write_u32(stack + 0x18, global_3);
    write_f32(stack, field_7fbd3e50);
    write_f32(stack + 4, global_8);
    write_f32(stack + 8, global_9);
    write_f32(stack + 0xC, global_10);
    write_u32(stack + 0x14, 0xFFFF_FFFF);
    write_u8(stack + 0x1C, field_459 as u8);
    write_u8(stack + 0x1D, field_38d as u8);
    field_38d
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC93D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac93d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC95C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac95c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC9860` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac9860() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC9A90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac9a90() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC9CF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac9cf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AC9F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ac9f00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACA1C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aca1c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACA260` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aca260() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACA270` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aca270() {
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80ACA280` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80aca280(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_5E30u32));
    result
}

/// Calls `0x80AC84D0`.
///
/// # Original (untabled)
/// - Address: `0x80ACA2A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ac84d0_80aca2a0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AC_84D0usize), arg3);
    result
}

/// Calls the virtual method in slot `+0x104`.
///
/// # Original (untabled)
/// - Address: `0x80ACA2B0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_104_80aca2b0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x104) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 15 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACA2C0` (`d_enemiesNP`), 364 bytes.
pub unsafe fn step_through_802d7b20_80aca2c0(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xAC8) as u32) != 0 {
            if ((this + 0xAC8) as u32) != 0 {
                call2(0x802D_7B20, (this + 0xAC8) as u32, 0);
            }
        }
        if ((this + 0x9A0) as u32) != 0 {
            write_u32(this + 0x9A0, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x9A0) as u32, 0x8032_9958);
            if ((this + 0x9A0) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x9A0) as u32, 0);
            }
        }
        if ((this + 0x878) as u32) != 0 {
            write_u32(this + 0x878, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x878) as u32, 0x8032_9958);
            if ((this + 0x878) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x878) as u32, 0);
            }
        }
        if ((this + 0x750) as u32) != 0 {
            write_u32(this + 0x750, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x750) as u32, 0x8032_9958);
            if ((this + 0x750) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x750) as u32, 0);
            }
        }
        if ((this + 0x628) as u32) != 0 {
            write_u32(this + 0x628, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x628) as u32, 0x8032_9958);
            if ((this + 0x628) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x628) as u32, 0);
            }
        }
        call2(0x8016_5E70, (this + 0x5BC) as u32, 0xFFFF_FFFF);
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

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACA430` (`d_enemiesNP`), 1388 bytes.
pub unsafe fn step_through_8015f7c0_80aca430() -> u32 {
    // The original's frame of 0x120 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 70]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_A0D8usize));
    let global_2 = read_u32(platform::rel(0x80B5_A0DCusize));
    let global_3 = read_u32(platform::rel(0x80B5_A0E0usize));
    let global_4 = read_u32(platform::rel(0x80B5_A0E4usize));
    let global_5 = read_u32(platform::rel(0x80B5_A0E8usize));
    let global_6 = read_u32(platform::rel(0x80B5_A0ECusize));
    let global_7 = read_u32(platform::rel(0x80B5_A0F0usize));
    let global_8 = read_u32(platform::rel(0x80B5_A0F4usize));
    let global_9 = read_u32(platform::rel(0x80B5_A0F8usize));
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
    method_call(platform::rel(0x80B7_5E30u32), platform::rel(0x80B5_A1D4u32), platform::rel(0x80B5_A0F0u32), global_8, global_7, global_6, global_5, global_4);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_5E30usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5E3Cusize), local_f8);
    write_u32(platform::rel(0x80B7_5E40usize), local_fc);
    write_u32(platform::rel(0x80B7_5E44usize), local_100);
    write_u32(platform::rel(0x80B7_5E48usize), local_ec);
    write_u32(platform::rel(0x80B7_5E4Cusize), local_f0);
    write_u32(platform::rel(0x80B7_5E50usize), local_f4);
    write_u32(platform::rel(0x80B7_5E54usize), local_e0);
    write_u32(platform::rel(0x80B7_5E58usize), local_e4);
    write_u32(platform::rel(0x80B7_5E5Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5E30u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5E20u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_10 = read_u32(platform::rel(0x80B5_A0FCusize));
    let global_11 = read_u32(platform::rel(0x80B5_A100usize));
    let global_12 = read_u32(platform::rel(0x80B5_A104usize));
    let global_13 = read_u32(platform::rel(0x80B5_A108usize));
    let global_14 = read_u32(platform::rel(0x80B5_A10Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_A110usize));
    let global_16 = read_u32(platform::rel(0x80B5_A114usize));
    let global_17 = read_u32(platform::rel(0x80B5_A118usize));
    let global_18 = read_u32(platform::rel(0x80B5_A11Cusize));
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
    method_call(platform::rel(0x80B7_5E70u32), platform::rel(0x80B5_A1F0u32), platform::rel(0x80B5_A114u32), global_17, global_16, global_15, global_14, global_13);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_5E70usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5E7Cusize), local_d4);
    write_u32(platform::rel(0x80B7_5E80usize), local_d8);
    write_u32(platform::rel(0x80B7_5E84usize), local_dc);
    write_u32(platform::rel(0x80B7_5E88usize), local_c8);
    write_u32(platform::rel(0x80B7_5E8Cusize), local_cc);
    write_u32(platform::rel(0x80B7_5E90usize), local_d0);
    write_u32(platform::rel(0x80B7_5E94usize), local_bc);
    write_u32(platform::rel(0x80B7_5E98usize), local_c0);
    write_u32(platform::rel(0x80B7_5E9Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5E70u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5E60u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_19 = read_u32(platform::rel(0x80B5_A120usize));
    let global_20 = read_u32(platform::rel(0x80B5_A124usize));
    let global_21 = read_u32(platform::rel(0x80B5_A128usize));
    let global_22 = read_u32(platform::rel(0x80B5_A12Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_A130usize));
    let global_24 = read_u32(platform::rel(0x80B5_A134usize));
    let global_25 = read_u32(platform::rel(0x80B5_A138usize));
    let global_26 = read_u32(platform::rel(0x80B5_A13Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_A140usize));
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
    method_call(platform::rel(0x80B7_5EB0u32), platform::rel(0x80B5_A210u32), platform::rel(0x80B5_A138u32), global_26, global_25, global_24, global_23, global_22);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_5EB0usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5EBCusize), local_b0);
    write_u32(platform::rel(0x80B7_5EC0usize), local_b4);
    write_u32(platform::rel(0x80B7_5EC4usize), local_b8);
    write_u32(platform::rel(0x80B7_5EC8usize), local_a4);
    write_u32(platform::rel(0x80B7_5ECCusize), local_a8);
    write_u32(platform::rel(0x80B7_5ED0usize), local_ac);
    write_u32(platform::rel(0x80B7_5ED4usize), local_98);
    write_u32(platform::rel(0x80B7_5ED8usize), local_9c);
    write_u32(platform::rel(0x80B7_5EDCusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5EB0u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5EA0u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_28 = read_u32(platform::rel(0x80B5_A144usize));
    let global_29 = read_u32(platform::rel(0x80B5_A148usize));
    let global_30 = read_u32(platform::rel(0x80B5_A14Cusize));
    let global_31 = read_u32(platform::rel(0x80B5_A150usize));
    let global_32 = read_u32(platform::rel(0x80B5_A154usize));
    let global_33 = read_u32(platform::rel(0x80B5_A158usize));
    let global_34 = read_u32(platform::rel(0x80B5_A15Cusize));
    let global_35 = read_u32(platform::rel(0x80B5_A160usize));
    let global_36 = read_u32(platform::rel(0x80B5_A164usize));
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
    method_call(platform::rel(0x80B7_5EF0u32), platform::rel(0x80B5_A22Cu32), platform::rel(0x80B5_A15Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_5EF0usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5EFCusize), local_8c);
    write_u32(platform::rel(0x80B7_5F00usize), local_90);
    write_u32(platform::rel(0x80B7_5F04usize), local_94);
    write_u32(platform::rel(0x80B7_5F08usize), local_80);
    write_u32(platform::rel(0x80B7_5F0Cusize), local_84);
    write_u32(platform::rel(0x80B7_5F10usize), local_88);
    write_u32(platform::rel(0x80B7_5F14usize), local_74);
    write_u32(platform::rel(0x80B7_5F18usize), local_78);
    write_u32(platform::rel(0x80B7_5F1Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5EF0u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5EE0u32), local_78, local_74, local_88, local_84, local_80);
    let global_37 = read_u32(platform::rel(0x80B5_A168usize));
    let global_38 = read_u32(platform::rel(0x80B5_A16Cusize));
    let global_39 = read_u32(platform::rel(0x80B5_A170usize));
    let global_40 = read_u32(platform::rel(0x80B5_A174usize));
    let global_41 = read_u32(platform::rel(0x80B5_A178usize));
    let global_42 = read_u32(platform::rel(0x80B5_A17Cusize));
    let global_43 = read_u32(platform::rel(0x80B5_A180usize));
    let global_44 = read_u32(platform::rel(0x80B5_A184usize));
    let global_45 = read_u32(platform::rel(0x80B5_A188usize));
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
    method_call(platform::rel(0x80B7_5F30u32), platform::rel(0x80B5_A24Cu32), platform::rel(0x80B5_A180u32), global_44, global_43, global_42, global_41, global_40);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_5F30usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5F3Cusize), local_68);
    write_u32(platform::rel(0x80B7_5F40usize), local_6c);
    write_u32(platform::rel(0x80B7_5F44usize), local_70);
    write_u32(platform::rel(0x80B7_5F48usize), local_5c);
    write_u32(platform::rel(0x80B7_5F4Cusize), local_60);
    write_u32(platform::rel(0x80B7_5F50usize), local_64);
    write_u32(platform::rel(0x80B7_5F54usize), local_50);
    write_u32(platform::rel(0x80B7_5F58usize), local_54);
    write_u32(platform::rel(0x80B7_5F5Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5F30u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5F20u32), local_54, local_50, local_64, local_60, local_5c);
    let global_46 = read_u32(platform::rel(0x80B5_A18Cusize));
    let global_47 = read_u32(platform::rel(0x80B5_A190usize));
    let global_48 = read_u32(platform::rel(0x80B5_A194usize));
    let global_49 = read_u32(platform::rel(0x80B5_A198usize));
    let global_50 = read_u32(platform::rel(0x80B5_A19Cusize));
    let global_51 = read_u32(platform::rel(0x80B5_A1A0usize));
    let global_52 = read_u32(platform::rel(0x80B5_A1A4usize));
    let global_53 = read_u32(platform::rel(0x80B5_A1A8usize));
    let global_54 = read_u32(platform::rel(0x80B5_A1ACusize));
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
    method_call(platform::rel(0x80B7_5F70u32), platform::rel(0x80B5_A26Cu32), platform::rel(0x80B5_A1A4u32), global_53, global_52, global_51, global_50, global_49);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_5F70usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5F7Cusize), local_44);
    write_u32(platform::rel(0x80B7_5F80usize), local_48);
    write_u32(platform::rel(0x80B7_5F84usize), local_4c);
    write_u32(platform::rel(0x80B7_5F88usize), local_38);
    write_u32(platform::rel(0x80B7_5F8Cusize), local_3c);
    write_u32(platform::rel(0x80B7_5F90usize), local_40);
    write_u32(platform::rel(0x80B7_5F94usize), local_2c);
    write_u32(platform::rel(0x80B7_5F98usize), local_30);
    write_u32(platform::rel(0x80B7_5F9Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5F70u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5F60u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_55 = read_u32(platform::rel(0x80B5_A1B0usize));
    let global_56 = read_u32(platform::rel(0x80B5_A1B4usize));
    let global_57 = read_u32(platform::rel(0x80B5_A1B8usize));
    let global_58 = read_u32(platform::rel(0x80B5_A1BCusize));
    let global_59 = read_u32(platform::rel(0x80B5_A1C0usize));
    let global_60 = read_u32(platform::rel(0x80B5_A1C4usize));
    let global_61 = read_u32(platform::rel(0x80B5_A1C8usize));
    let global_62 = read_u32(platform::rel(0x80B5_A1CCusize));
    let global_63 = read_u32(platform::rel(0x80B5_A1D0usize));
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
    method_call(platform::rel(0x80B7_5FB0u32), platform::rel(0x80B5_A290u32), platform::rel(0x80B5_A1C8u32), global_62, global_61, global_60, global_59, global_58);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_5FB0usize), platform::rel(0x80B5_A2B0u32));
    write_u32(platform::rel(0x80B7_5FBCusize), local_20);
    write_u32(platform::rel(0x80B7_5FC0usize), local_24);
    write_u32(platform::rel(0x80B7_5FC4usize), local_28);
    write_u32(platform::rel(0x80B7_5FC8usize), local_14);
    write_u32(platform::rel(0x80B7_5FCCusize), local_18);
    write_u32(platform::rel(0x80B7_5FD0usize), local_1c);
    write_u32(platform::rel(0x80B7_5FD4usize), global_55);
    write_u32(platform::rel(0x80B7_5FD8usize), local_c);
    write_u32(platform::rel(0x80B7_5FDCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_14 = method_call(platform::rel(0x80B7_5FB0u32), platform::rel(0x80AC_A9A0u32), platform::rel(0x80B7_5FA0u32), local_c, global_55, local_1c, local_18, local_14);
    result_14
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACAA00` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80acaa00(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ACAA90` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80acaa90(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACABB0` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_800b8700_80acabb0(this: usize) -> u32 {
    // The original's frame of 0x60 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 22]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_06A8usize));
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: f32;
    if field_348 == 0 {
        chosen = -global;
    } else {
        chosen = global;
    }
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(platform::rel(0x80B3_06ACusize));
    write_u32(stack + 0x10, 0);
    let global_3 = read_f32(platform::rel(0x80B7_5FE0usize));
    write_u32(stack + 0x14, 0);
    let global_4 = read_f32(platform::rel(0x80B7_5FE8usize));
    write_u32(stack + 0x18, 0);
    let global_5 = read_f32(platform::rel(0x80B7_5FE4usize));
    write_u32(stack + 0x1C, 0);
    let global_6 = read_f32(platform::rel(0x80B3_06B0usize));
    write_u32(stack + 0x20, 0);
    write_u32(stack + 0x24, 0);
    write_u32(stack + 0x28, 0);
    write_u32(stack + 0x2C, 0);
    write_u32(stack + 0x30, 0);
    write_u32(stack + 0x34, 0);
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_f32(stack, fadds(f64::from(field_ac), f64::from(chosen)));
    write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 8, field_b4);
    write_u32(stack + 0xC, 2);
    write_f32(stack + 0x10, fadds(f64::from(field_ac), f64::from(chosen)));
    write_f32(stack + 0x14, fsubs(f64::from(field_b0), f64::from(global_2)));
    write_f32(stack + 0x18, field_b4);
    write_f32(stack + 0x1C, global_3);
    write_f32(stack + 0x20, global_5);
    write_f32(stack + 0x24, global_4);
    write_f32(stack + 0x28, global_6);
    write_f32(stack + 0x2C, global_6);
    write_f32(stack + 0x30, global_6);
    write_f32(stack + 0x34, global_6);
    write_f32(stack + 0x38, global_6);
    write_f32(stack + 0x3C, global_6);
    write_f32(stack + 0x40, global_6);
    write_f32(stack + 0x44, global_6);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0xC) as u32, 1, 0, platform::rel(0x80B3_0628u32), fsubs(f64::from(field_b0), f64::from(global_2)), global_4, fadds(f64::from(field_ac), f64::from(chosen)), field_b4, global_5, global_3);
    call4(0x802D_CA98, (stack + 0xC) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACB7F0` (`d_enemiesNP`), 416 bytes.
pub unsafe fn step_through_80acace0_80acb7f0(this: usize) -> u32 {
    write_u32(this + 0x518, 7);
    call1(platform::rel(0x80AC_ACE0usize), this as u32);
    let global = read_f32(platform::rel(0x80B3_06B0usize));
    let global_2 = read_f32(platform::rel(0x80B3_069Cusize));
    let global_3 = read_f32(platform::rel(0x80B3_06F4usize));
    let global_4 = read_f32(platform::rel(0x80B3_06A0usize));
    let global_5 = read_f32(platform::rel(0x80B3_06F0usize));
    let global_6 = read_f32(platform::rel(0x80B3_06F8usize));
    let global_7 = read_f32(platform::rel(0x80B3_06FCusize));
    write_f32(this + 0xDC, global_2);
    write_f32(this + 0xE0, global_4);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global);
    write_f32(this + 0x320, global);
    write_f32(this + 0x324, global_3);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_7);
    write_f32(this + 0xD0, global);
    write_f32(this + 0xD4, global_3);
    write_f32(this + 0xD8, global);
    write_u8(this + 0x36D, 2);
    let method_call = platform::guest_fn!(0x8006_D090, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x1EC) as u32, this as u32, platform::rel(0x80B3_0658u32), platform::rel(0x80B3_064Cu32), platform::rel(0x80B3_0664u32), global_6, global_3, global_5, global, global_4, global_2);
    let field_ac = read_f32(this + 0xAC);
    write_f32(this + 0x238, field_ac);
    call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_0670u32));
    call1(0x8008_C330, (this + 0x148) as u32);
    let field_4 = read_u32(this + 4);
    let field_0 = read_u32(this);
    write_u32(this + 0x5C0, field_0);
    write_u32(this + 0x5C8, 0);
    write_u32(this + 0x5C4, 0);
    write_u32(this + 0x5CC, 0);
    if field_4 & 0xF == 0 {
        write_u8(this + 0x348, 0);
        let field_348 = u32::from(read_u8(this + 0x348));
        write_u16(this + 0x5D2, 0u32.wrapping_sub(0x4000) as u16);
        write_u16(this + 0x5D0, 0x4000);
        let field_5d0 = read_u16((((this as u32).wrapping_add(field_348 << 1)).wrapping_add(0x5D0)) as usize) as i16 as u32;
        write_u16(this + 0x102, field_5d0 as u16);
        write_u16(this + 0x5D4, 0);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60 + 0xD4) as usize;
        call3(method_4, this as u32, platform::rel(0x80B7_6078u32), field_5d0);
        let field_4_2 = read_u32(this + 4);
        call2(platform::rel(0x80AC_B4B0usize), this as u32, (field_4_2 >> 4) & 3);
        return 1;
    }
    if field_4 & 0xF == 1 {
        write_u8(this + 0x348, 1);
        let field_348_2 = u32::from(read_u8(this + 0x348));
        write_u16(this + 0x5D2, 0u32.wrapping_sub(0x4000) as u16);
        write_u16(this + 0x5D0, 0x4000);
        let field_5d0_2 = read_u16((((this as u32).wrapping_add(field_348_2 << 1)).wrapping_add(0x5D0)) as usize) as i16 as u32;
        write_u16(this + 0x102, field_5d0_2 as u16);
        write_u16(this + 0x5D4, 0);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0xD4) as usize;
        call3(method_3, this as u32, platform::rel(0x80B7_6078u32), field_5d0_2);
        let field_4_3 = read_u32(this + 4);
        call2(platform::rel(0x80AC_B4B0usize), this as u32, (field_4_3 >> 4) & 3);
        return 1;
    }
    if field_4 & 0xF == 2 {
        let result_9 = call2(0x800B_2EE0, 2, field_0);
        write_u8(this + 0x348, result_9 as u8);
        let field_348_3 = u32::from(read_u8(this + 0x348));
        write_u16(this + 0x5D2, 0u32.wrapping_sub(0x4000) as u16);
        write_u16(this + 0x5D0, 0x4000);
        let field_5d0_3 = read_u16((((this as u32).wrapping_add(field_348_3 << 1)).wrapping_add(0x5D0)) as usize) as i16 as u32;
        write_u16(this + 0x102, field_5d0_3 as u16);
        write_u16(this + 0x5D4, 0);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_3 + 0xD4) as usize;
        call3(method, this as u32, platform::rel(0x80B7_6078u32), field_5d0_3);
        let field_4_4 = read_u32(this + 4);
        call2(platform::rel(0x80AC_B4B0usize), this as u32, (field_4_4 >> 4) & 3);
        return 1;
    }
    let result_12 = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result_12 as u8);
    let field_348_4 = u32::from(read_u8(this + 0x348));
    write_u16(this + 0x5D2, 0u32.wrapping_sub(0x4000) as u16);
    write_u16(this + 0x5D0, 0x4000);
    let field_5d0_4 = read_u16((((this as u32).wrapping_add(field_348_4 << 1)).wrapping_add(0x5D0)) as usize) as i16 as u32;
    write_u16(this + 0x102, field_5d0_4 as u16);
    write_u16(this + 0x5D4, 0);
    let object_60_4 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_4 + 0xD4) as usize;
    call3(method_2, this as u32, platform::rel(0x80B7_6078u32), field_5d0_4);
    let field_4_5 = read_u32(this + 4);
    call2(platform::rel(0x80AC_B4B0usize), this as u32, (field_4_5 >> 4) & 3);
    1
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACBAB0` (`d_enemiesNP`), 324 bytes.
pub unsafe fn step_through_80064af0_80acbab0(this: usize) -> u32 {
    // The original's frame of 0xa0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 38]);
    let stack = locals.as_mut_ptr() as usize;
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
    let method_call = platform::guest_fn!(0x8006_4AF0, fn(u32, u32, u32, f32, f32) -> u32);
    method_call((stack + 0x1C) as u32, (stack + 8) as u32, 1, field_b0, field_ac);
    let local_2c = read_f32(stack + 0x24);
    let local_28 = read_f32(stack + 0x20);
    let local_24 = read_f32(stack + 0x1C);
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((this + 0x7C) as u32, local_24, local_28, local_2c);
    let local_12 = u32::from(read_u16(stack + 0xA));
    write_u16(stack + 4, local_12 as u16);
    call2(0x8016_EDD0, (this + 0x7C) as u32, (stack + 4) as u32);
    let global = read_f32(platform::rel(0x80B3_06B0usize));
    let global_2 = read_f32(platform::rel(0x80B3_06F4usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x58) as u32, global, global_2, global);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x58) as u32, (this + 0x7C) as u32);
    let local_10 = u32::from(read_u16(stack + 8));
    write_u16(stack, local_10 as u16);
    call2(0x8016_ECB0, (this + 0x7C) as u32, stack as u32);
    let global_3 = read_f32(platform::rel(0x80B3_06B0usize));
    let global_4 = read_f32(platform::rel(0x80B3_0700usize));
    let method_call = platform::guest_fn!(0x801C_0BD0, fn(u32, f32, f32, f32) -> u32);
    method_call((stack + 0x28) as u32, global_3, global_4, global_3);
    call3(0x801C_0540, (this + 0x7C) as u32, (stack + 0x28) as u32, (this + 0x7C) as u32);
    call2(0x8016_A170, (this + 0x548) as u32, (this + 0x7C) as u32);
    let field_46c = read_f32(this + 0x46C);
    let field_468 = read_f32(this + 0x468);
    let field_464 = read_f32(this + 0x464);
    write_f32(stack + 0x10, field_464);
    write_f32(stack + 0x14, field_468);
    write_f32(stack + 0x18, field_46c);
    let method_call = platform::guest_fn!(0x8016_A150, fn(u32, u32, f32, f32) -> u32);
    method_call((this + 0x548) as u32, (stack + 0x10) as u32, field_468, field_46c);
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x14) as usize;
    call1(method, (this + 0x548) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ACBC00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80acbc00() -> u32 {
    1
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80ACBC10` (`d_enemiesNP`), 88 bytes.
pub unsafe fn call_800b56e0_80acbc10(this: usize, value1: f32) -> u32 {
    let global = u32::from(read_u8(platform::rel(0x80B7_61A8usize)));
    let chosen: f32;
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0718usize));
        let global_3 = read_f32(platform::rel(0x80B3_071Cusize));
        write_f32(platform::rel(0x80B7_61B0usize), global_2);
        write_f32(platform::rel(0x80B7_61B4usize), global_2);
        write_f32(platform::rel(0x80B7_61B8usize), global_3);
        write_f32(platform::rel(0x80B7_61BCusize), global_3);
        write_u8(platform::rel(0x80B7_61A8usize), 1);
        chosen = global_2;
    } else {
        chosen = value1;
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, platform::rel(0x80B3_0708u32), platform::rel(0x80B7_61B0u32), field_349, platform::rel(0x80B3_0628u32), chosen);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC200` (`d_enemiesNP`), 132 bytes.
pub unsafe fn step_through_800964a0_80acc200(arg3: u32, arg4: u32, arg5: usize) -> u32 {
    let field_4 = read_u32(arg5 + 4);
    let result = call4(0x8009_64A0, arg3, arg4, arg5 as u32, 0);
    let chosen: u32;
    if result == 0 {
        let result_2 = call3(0x8009_5C80, arg3, arg4, arg5 as u32);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if result == 1 {
            let result_3 = call2(0x800A_0FB0, arg3, field_4);
            chosen_2 = result_3;
        } else {
            chosen_2 = result;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC290` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_virtual_80acc290(this: usize, _arg4: u32, arg5: usize) -> u32 {
    let field_490 = read_u32(this + 0x490);
    if field_490 == 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_0 = read_u32(this);
        write_u32(this + 0x5C0, field_0);
        write_u32(this + 0x5C4, 0);
        write_u32(this + 0x5C8, 0);
        write_u16(this + 0x5D4, 0);
        write_u8(this + 0x348, (field_348 ^ 1) as u8);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        call4(method_3, this as u32, platform::rel(0x80B7_60B8u32), 0, field_0);
        let object_4 = read_u32(arg5 + 4) as usize;
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x6C) as usize;
        let result_2 = call1(method_2, object_4 as u32);
        let field_0_2 = u32::from(read_u8(result_2 as usize));
        write_u32(this + 0x4B4, field_0_2 as i8 as u32);
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x30) as usize;
        call2(method, (this + 0x394) as u32, 0x8035_8004);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC350` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80acadd0_80acc350(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0648usize));
    let global_2 = read_f32(platform::rel(0x80B3_0644usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_ADD0usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(arg3, 1, 0, global, global_2);
    let result_2 = call1(0x800A_1470, arg3);
    result_2
}

/// Calls `0x800A15F0`.
///
/// # Original (untabled)
/// - Address: `0x80ACC3A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a15f0_80acc3a0(arg3: u32) -> u32 {
    let result = call1(0x800A_15F0, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC3B0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1600_80acc3b0(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1600, this as u32);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC400` (`d_enemiesNP`), 76 bytes.
pub unsafe fn step_through_80acadd0_80acc400(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0648usize));
    let global_2 = read_f32(platform::rel(0x80B3_0644usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AC_ADD0usize), fn(u32, u32, u32, f32, f32) -> u32);
    method_call(arg3, 1, 0, global, global_2);
    let result_2 = call1(0x800A_16A0, arg3);
    result_2
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80ACC450` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80acc450(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACC460` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_800a1830_80acc460(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    call1(method, (this + 0x548) as u32);
    let result_2 = call1(0x800A_1830, this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACC510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acc510() {
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80ACC710` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_e8_80acc710(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_06B0usize));
    write_f32(this + 0xE8, global);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACC730` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acc730() {
}

/// Stores to `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80ACC8D0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_e8_80acc8d0(this: usize) {
    let global = read_f32(platform::rel(0x80B3_06B0usize));
    write_f32(this + 0xE8, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACC8E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acc8e0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACCBF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80accbf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACCE10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acce10() {
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACD020` (`d_enemiesNP`), 1468 bytes.
pub unsafe fn step_through_80acd6b0_80acd020() -> u32 {
    // The original's frame of 0x130 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 74]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_072Cusize));
    let global_2 = read_u32(platform::rel(0x80B5_A5B8usize));
    let global_3 = read_f32(platform::rel(0x80B3_06ECusize));
    let global_4 = read_f32(platform::rel(0x80B3_0730usize));
    let global_5 = read_u32(platform::rel(0x80B5_A5BCusize));
    let global_6 = read_u32(platform::rel(0x80B5_A5C0usize));
    let global_7 = read_u32(platform::rel(0x80B5_A5C4usize));
    let global_8 = read_u32(platform::rel(0x80B5_A5C8usize));
    let global_9 = read_u32(platform::rel(0x80B5_A5CCusize));
    let global_10 = read_u32(platform::rel(0x80B5_A5D0usize));
    let global_11 = read_u32(platform::rel(0x80B5_A5D4usize));
    let global_12 = read_u32(platform::rel(0x80B5_A5D8usize));
    write_f32(platform::rel(0x80B7_5FE0usize), global);
    write_f32(platform::rel(0x80B7_5FE4usize), global_3);
    write_f32(platform::rel(0x80B7_5FE8usize), global_4);
    write_u32(stack + 0xD8, global_2);
    write_u32(stack + 0xDC, global_5);
    write_u32(stack + 0xE0, global_6);
    write_u32(stack + 0xE4, global_7);
    write_u32(stack + 0xE8, global_8);
    write_u32(stack + 0xEC, global_9);
    write_u32(stack + 0xF0, global_10);
    write_u32(stack + 0xF4, global_11);
    write_u32(stack + 0xF8, global_12);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_D6B0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(platform::rel(0x80B5_A5D0u32), global_11, global_10, global_9, global_8, global_7, global_6, global_5, global_3, global);
    call2(0x8015_F7C0, platform::rel(0x80B7_5FF8u32), platform::rel(0x80B5_A6B4u32));
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_6004usize), local_f8);
    write_u32(platform::rel(0x80B7_6008usize), local_fc);
    write_u32(platform::rel(0x80B7_600Cusize), local_100);
    write_u32(platform::rel(0x80B7_6010usize), local_ec);
    write_u32(platform::rel(0x80B7_6014usize), local_f0);
    write_u32(platform::rel(0x80B7_6018usize), local_f4);
    write_u32(platform::rel(0x80B7_601Cusize), local_e0);
    write_u32(platform::rel(0x80B7_6020usize), local_e4);
    write_u32(platform::rel(0x80B7_6024usize), local_e8);
    write_u32(platform::rel(0x80B7_5FF8usize), platform::rel(0x80B5_A788u32));
    write_u32(platform::rel(0x80B7_6028usize), result);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_5FF8u32), platform::rel(0x80AC_D640u32), platform::rel(0x80B7_5FECu32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_13 = read_u32(platform::rel(0x80B5_A5DCusize));
    let global_14 = read_u32(platform::rel(0x80B5_A5E0usize));
    let global_15 = read_u32(platform::rel(0x80B5_A5E4usize));
    let global_16 = read_u32(platform::rel(0x80B5_A5E8usize));
    let global_17 = read_u32(platform::rel(0x80B5_A5ECusize));
    let global_18 = read_u32(platform::rel(0x80B5_A5F0usize));
    let global_19 = read_u32(platform::rel(0x80B5_A5F4usize));
    let global_20 = read_u32(platform::rel(0x80B5_A5F8usize));
    let global_21 = read_u32(platform::rel(0x80B5_A5FCusize));
    write_u32(stack + 0xB4, global_13);
    write_u32(stack + 0xB8, global_14);
    write_u32(stack + 0xBC, global_15);
    write_u32(stack + 0xC0, global_16);
    write_u32(stack + 0xC4, global_17);
    write_u32(stack + 0xC8, global_18);
    write_u32(stack + 0xCC, global_19);
    write_u32(stack + 0xD0, global_20);
    write_u32(stack + 0xD4, global_21);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_D6A0usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B5_A5F4u32), global_20, global_19, global_18, global_17, global_16, global_15, global_14);
    call2(0x8015_F7C0, platform::rel(0x80B7_6038u32), platform::rel(0x80B5_A6D4u32));
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_6044usize), local_d4);
    write_u32(platform::rel(0x80B7_6048usize), local_d8);
    write_u32(platform::rel(0x80B7_604Cusize), local_dc);
    write_u32(platform::rel(0x80B7_6050usize), local_c8);
    write_u32(platform::rel(0x80B7_6054usize), local_cc);
    write_u32(platform::rel(0x80B7_6058usize), local_d0);
    write_u32(platform::rel(0x80B7_605Cusize), local_bc);
    write_u32(platform::rel(0x80B7_6060usize), local_c0);
    write_u32(platform::rel(0x80B7_6064usize), local_c4);
    write_u32(platform::rel(0x80B7_6038usize), platform::rel(0x80B5_A788u32));
    write_u32(platform::rel(0x80B7_6068usize), result_4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6038u32), platform::rel(0x80AC_D640u32), platform::rel(0x80B7_602Cu32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_22 = read_u32(platform::rel(0x80B5_A600usize));
    let global_23 = read_u32(platform::rel(0x80B5_A604usize));
    let global_24 = read_u32(platform::rel(0x80B5_A608usize));
    let global_25 = read_u32(platform::rel(0x80B5_A60Cusize));
    let global_26 = read_u32(platform::rel(0x80B5_A610usize));
    let global_27 = read_u32(platform::rel(0x80B5_A614usize));
    let global_28 = read_u32(platform::rel(0x80B5_A618usize));
    let global_29 = read_u32(platform::rel(0x80B5_A61Cusize));
    let global_30 = read_u32(platform::rel(0x80B5_A620usize));
    write_u32(stack + 0x90, global_22);
    write_u32(stack + 0x94, global_23);
    write_u32(stack + 0x98, global_24);
    write_u32(stack + 0x9C, global_25);
    write_u32(stack + 0xA0, global_26);
    write_u32(stack + 0xA4, global_27);
    write_u32(stack + 0xA8, global_28);
    write_u32(stack + 0xAC, global_29);
    write_u32(stack + 0xB0, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6078u32), platform::rel(0x80B5_A6F4u32), platform::rel(0x80B5_A618u32), global_29, global_28, global_27, global_26, global_25);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_6078usize), platform::rel(0x80B5_A7BCu32));
    write_u32(platform::rel(0x80B7_6084usize), local_b0);
    write_u32(platform::rel(0x80B7_6088usize), local_b4);
    write_u32(platform::rel(0x80B7_608Cusize), local_b8);
    write_u32(platform::rel(0x80B7_6090usize), local_a4);
    write_u32(platform::rel(0x80B7_6094usize), local_a8);
    write_u32(platform::rel(0x80B7_6098usize), local_ac);
    write_u32(platform::rel(0x80B7_609Cusize), local_98);
    write_u32(platform::rel(0x80B7_60A0usize), local_9c);
    write_u32(platform::rel(0x80B7_60A4usize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6078u32), platform::rel(0x80AC_D5E0u32), platform::rel(0x80B7_606Cu32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_31 = read_u32(platform::rel(0x80B5_A624usize));
    let global_32 = read_u32(platform::rel(0x80B5_A628usize));
    let global_33 = read_u32(platform::rel(0x80B5_A62Cusize));
    let global_34 = read_u32(platform::rel(0x80B5_A630usize));
    let global_35 = read_u32(platform::rel(0x80B5_A634usize));
    let global_36 = read_u32(platform::rel(0x80B5_A638usize));
    let global_37 = read_u32(platform::rel(0x80B5_A63Cusize));
    let global_38 = read_u32(platform::rel(0x80B5_A640usize));
    let global_39 = read_u32(platform::rel(0x80B5_A644usize));
    write_u32(stack + 0x6C, global_31);
    write_u32(stack + 0x70, global_32);
    write_u32(stack + 0x74, global_33);
    write_u32(stack + 0x78, global_34);
    write_u32(stack + 0x7C, global_35);
    write_u32(stack + 0x80, global_36);
    write_u32(stack + 0x84, global_37);
    write_u32(stack + 0x88, global_38);
    write_u32(stack + 0x8C, global_39);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_60B8u32), platform::rel(0x80B5_A710u32), platform::rel(0x80B5_A63Cu32), global_38, global_37, global_36, global_35, global_34);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_60B8usize), platform::rel(0x80B5_A7BCu32));
    write_u32(platform::rel(0x80B7_60C4usize), local_8c);
    write_u32(platform::rel(0x80B7_60C8usize), local_90);
    write_u32(platform::rel(0x80B7_60CCusize), local_94);
    write_u32(platform::rel(0x80B7_60D0usize), local_80);
    write_u32(platform::rel(0x80B7_60D4usize), local_84);
    write_u32(platform::rel(0x80B7_60D8usize), local_88);
    write_u32(platform::rel(0x80B7_60DCusize), local_74);
    write_u32(platform::rel(0x80B7_60E0usize), local_78);
    write_u32(platform::rel(0x80B7_60E4usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_60B8u32), platform::rel(0x80AC_D5E0u32), platform::rel(0x80B7_60A8u32), local_78, local_74, local_88, local_84, local_80);
    let global_40 = read_u32(platform::rel(0x80B5_A648usize));
    let global_41 = read_u32(platform::rel(0x80B5_A64Cusize));
    let global_42 = read_u32(platform::rel(0x80B5_A650usize));
    let global_43 = read_u32(platform::rel(0x80B5_A654usize));
    let global_44 = read_u32(platform::rel(0x80B5_A658usize));
    let global_45 = read_u32(platform::rel(0x80B5_A65Cusize));
    let global_46 = read_u32(platform::rel(0x80B5_A660usize));
    let global_47 = read_u32(platform::rel(0x80B5_A664usize));
    let global_48 = read_u32(platform::rel(0x80B5_A668usize));
    write_u32(stack + 0x48, global_40);
    write_u32(stack + 0x4C, global_41);
    write_u32(stack + 0x50, global_42);
    write_u32(stack + 0x54, global_43);
    write_u32(stack + 0x58, global_44);
    write_u32(stack + 0x5C, global_45);
    write_u32(stack + 0x60, global_46);
    write_u32(stack + 0x64, global_47);
    write_u32(stack + 0x68, global_48);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_60F8u32), platform::rel(0x80B5_A72Cu32), platform::rel(0x80B5_A660u32), global_47, global_46, global_45, global_44, global_43);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_60F8usize), platform::rel(0x80B5_A7BCu32));
    write_u32(platform::rel(0x80B7_6104usize), local_68);
    write_u32(platform::rel(0x80B7_6108usize), local_6c);
    write_u32(platform::rel(0x80B7_610Cusize), local_70);
    write_u32(platform::rel(0x80B7_6110usize), local_5c);
    write_u32(platform::rel(0x80B7_6114usize), local_60);
    write_u32(platform::rel(0x80B7_6118usize), local_64);
    write_u32(platform::rel(0x80B7_611Cusize), local_50);
    write_u32(platform::rel(0x80B7_6120usize), local_54);
    write_u32(platform::rel(0x80B7_6124usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_60F8u32), platform::rel(0x80AC_D5E0u32), platform::rel(0x80B7_60E8u32), local_54, local_50, local_64, local_60, local_5c);
    let global_49 = read_u32(platform::rel(0x80B5_A66Cusize));
    let global_50 = read_u32(platform::rel(0x80B5_A670usize));
    let global_51 = read_u32(platform::rel(0x80B5_A674usize));
    let global_52 = read_u32(platform::rel(0x80B5_A678usize));
    let global_53 = read_u32(platform::rel(0x80B5_A67Cusize));
    let global_54 = read_u32(platform::rel(0x80B5_A680usize));
    let global_55 = read_u32(platform::rel(0x80B5_A684usize));
    let global_56 = read_u32(platform::rel(0x80B5_A688usize));
    let global_57 = read_u32(platform::rel(0x80B5_A68Cusize));
    write_u32(stack + 0x24, global_49);
    write_u32(stack + 0x28, global_50);
    write_u32(stack + 0x2C, global_51);
    write_u32(stack + 0x30, global_52);
    write_u32(stack + 0x34, global_53);
    write_u32(stack + 0x38, global_54);
    write_u32(stack + 0x3C, global_55);
    write_u32(stack + 0x40, global_56);
    write_u32(stack + 0x44, global_57);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6138u32), platform::rel(0x80B5_A748u32), platform::rel(0x80B5_A684u32), global_56, global_55, global_54, global_53, global_52);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6138usize), platform::rel(0x80B5_A7BCu32));
    write_u32(platform::rel(0x80B7_6144usize), local_44);
    write_u32(platform::rel(0x80B7_6148usize), local_48);
    write_u32(platform::rel(0x80B7_614Cusize), local_4c);
    write_u32(platform::rel(0x80B7_6150usize), local_38);
    write_u32(platform::rel(0x80B7_6154usize), local_3c);
    write_u32(platform::rel(0x80B7_6158usize), local_40);
    write_u32(platform::rel(0x80B7_615Cusize), local_2c);
    write_u32(platform::rel(0x80B7_6160usize), local_30);
    write_u32(platform::rel(0x80B7_6164usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6138u32), platform::rel(0x80AC_D5E0u32), platform::rel(0x80B7_6128u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_58 = read_u32(platform::rel(0x80B5_A690usize));
    let global_59 = read_u32(platform::rel(0x80B5_A694usize));
    let global_60 = read_u32(platform::rel(0x80B5_A698usize));
    let global_61 = read_u32(platform::rel(0x80B5_A69Cusize));
    let global_62 = read_u32(platform::rel(0x80B5_A6A0usize));
    let global_63 = read_u32(platform::rel(0x80B5_A6A4usize));
    let global_64 = read_u32(platform::rel(0x80B5_A6A8usize));
    let global_65 = read_u32(platform::rel(0x80B5_A6ACusize));
    let global_66 = read_u32(platform::rel(0x80B5_A6B0usize));
    write_u32(stack, global_58);
    write_u32(stack + 4, global_59);
    write_u32(stack + 8, global_60);
    write_u32(stack + 0xC, global_61);
    write_u32(stack + 0x10, global_62);
    write_u32(stack + 0x14, global_63);
    write_u32(stack + 0x18, global_64);
    write_u32(stack + 0x1C, global_65);
    write_u32(stack + 0x20, global_66);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6178u32), platform::rel(0x80B5_A768u32), platform::rel(0x80B5_A6A8u32), global_65, global_64, global_63, global_62, global_61);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6178usize), platform::rel(0x80B5_A7BCu32));
    write_u32(platform::rel(0x80B7_6184usize), local_20);
    write_u32(platform::rel(0x80B7_6188usize), local_24);
    write_u32(platform::rel(0x80B7_618Cusize), local_28);
    write_u32(platform::rel(0x80B7_6190usize), local_14);
    write_u32(platform::rel(0x80B7_6194usize), local_18);
    write_u32(platform::rel(0x80B7_6198usize), local_1c);
    write_u32(platform::rel(0x80B7_619Cusize), local_8);
    write_u32(platform::rel(0x80B7_61A0usize), local_c);
    write_u32(platform::rel(0x80B7_61A4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B7_6178u32), platform::rel(0x80AC_D5E0u32), platform::rel(0x80B7_6168u32), local_c, local_8, local_1c, local_18, local_14);
    result_16
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACD6C0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80acd7a0_80acd6c0(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_3, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_5 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_5, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_2 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_2, object_30_5 as u32);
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
                    let method = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x80AC_D7A0usize), field_30);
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
/// - Address: `0x80ACD910` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80acd910(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACDA70` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_80096240_80acda70(this: usize) -> u32 {
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result as u8);
    let global = read_f32(platform::rel(0x80B3_0748usize));
    write_u8(this + 0x5F8, result as u8);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_DB00usize), fn(u32, f32) -> u32);
    method_call(this as u32, global);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_3 = call2(method, this as u32, platform::rel(0x80B7_61E0u32));
    result_3
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACDAE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acdae0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACDAF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acdaf0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACDBA0` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_800b8700_80acdba0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0768usize));
    let field_391 = u32::from(read_u8(this + 0x391));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_7f4cf8a0 = read_f32(((field_391.rotate_left(2) & 4).wrapping_add(platform::rel(0x80B3_0760u32))) as usize);
    write_u32(stack + 0x1C, 0);
    let global_2 = read_f32(platform::rel(0x80B3_0758usize));
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B3_0748usize));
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
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, fadds(f64::from(field_b4), f64::from(field_7f4cf8a0)));
    write_u32(stack + 0x18, 1);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, field_b0);
    write_f32(stack + 0x24, fadds(f64::from(field_b4), f64::from(field_7f4cf8a0)));
    write_f32(stack, global);
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, global);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global_2);
    write_f32(stack + 0x30, global);
    write_f32(stack + 0x34, global_3);
    write_f32(stack + 0x38, global_3);
    write_f32(stack + 0x3C, global_3);
    write_f32(stack + 0x40, global_3);
    write_f32(stack + 0x44, global_3);
    write_f32(stack + 0x48, global_3);
    write_f32(stack + 0x4C, global_3);
    write_f32(stack + 0x50, global_3);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, global_2, global, field_ac, field_b0, fadds(f64::from(field_b4), f64::from(field_7f4cf8a0)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACDDF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acddf0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACDFF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acdff0() {
}

/// Calls the virtual method in slot `+0x1C`.
///
/// # Original (untabled)
/// - Address: `0x80ACE110` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_1c_80ace110(this: usize) -> u32 {
    let object_548 = read_u32(this + 0x548) as usize;
    let method = read_u32(object_548 + 0x1C) as usize;
    let result = call1(method, (this + 0x548) as u32);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ACE120` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ace120() -> u32 {
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE130` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80166a70_80ace130(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_6A70, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x588) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE1D0` (`d_enemiesNP`), 488 bytes.
pub unsafe fn step_through_8015f7c0_80ace1d0() -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0774usize));
    let global_2 = read_u32(platform::rel(0x80B5_AAD0usize));
    let global_3 = read_f32(platform::rel(0x80B3_0748usize));
    let global_4 = read_f32(platform::rel(0x80B3_0778usize));
    let global_5 = read_u32(platform::rel(0x80B5_AAD4usize));
    let global_6 = read_u32(platform::rel(0x80B5_AAD8usize));
    let global_7 = read_u32(platform::rel(0x80B5_AADCusize));
    let global_8 = read_u32(platform::rel(0x80B5_AAE0usize));
    let global_9 = read_u32(platform::rel(0x80B5_AAE4usize));
    let global_10 = read_u32(platform::rel(0x80B5_AAE8usize));
    let global_11 = read_u32(platform::rel(0x80B5_AAECusize));
    let global_12 = read_u32(platform::rel(0x80B5_AAF0usize));
    write_f32(platform::rel(0x80B7_61C0usize), global);
    write_f32(platform::rel(0x80B7_61C4usize), global_3);
    write_f32(platform::rel(0x80B7_61C8usize), global_4);
    write_f32(platform::rel(0x80B7_61CCusize), global_3);
    write_u32(stack + 0x24, global_2);
    write_u32(stack + 0x28, global_5);
    write_u32(stack + 0x2C, global_6);
    write_u32(stack + 0x30, global_7);
    write_u32(stack + 0x34, global_8);
    write_u32(stack + 0x38, global_9);
    write_u32(stack + 0x3C, global_10);
    write_u32(stack + 0x40, global_11);
    write_u32(stack + 0x44, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_61E0u32), platform::rel(0x80B5_AB18u32), platform::rel(0x80B5_AAE8u32), global_11, global_10, global_9, global_8, global_7, global_3, global);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_61E0usize), platform::rel(0x80B5_AB58u32));
    write_u32(platform::rel(0x80B7_61ECusize), local_44);
    write_u32(platform::rel(0x80B7_61F0usize), local_48);
    write_u32(platform::rel(0x80B7_61F4usize), local_4c);
    write_u32(platform::rel(0x80B7_61F8usize), local_38);
    write_u32(platform::rel(0x80B7_61FCusize), local_3c);
    write_u32(platform::rel(0x80B7_6200usize), local_40);
    write_u32(platform::rel(0x80B7_6204usize), local_2c);
    write_u32(platform::rel(0x80B7_6208usize), local_30);
    write_u32(platform::rel(0x80B7_620Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_61E0u32), platform::rel(0x80AC_E3C0u32), platform::rel(0x80B7_61D0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_13 = read_u32(platform::rel(0x80B5_AAF4usize));
    let global_14 = read_u32(platform::rel(0x80B5_AAF8usize));
    let global_15 = read_u32(platform::rel(0x80B5_AAFCusize));
    let global_16 = read_u32(platform::rel(0x80B5_AB00usize));
    let global_17 = read_u32(platform::rel(0x80B5_AB04usize));
    let global_18 = read_u32(platform::rel(0x80B5_AB08usize));
    let global_19 = read_u32(platform::rel(0x80B5_AB0Cusize));
    let global_20 = read_u32(platform::rel(0x80B5_AB10usize));
    let global_21 = read_u32(platform::rel(0x80B5_AB14usize));
    write_u32(stack, global_13);
    write_u32(stack + 4, global_14);
    write_u32(stack + 8, global_15);
    write_u32(stack + 0xC, global_16);
    write_u32(stack + 0x10, global_17);
    write_u32(stack + 0x14, global_18);
    write_u32(stack + 0x18, global_19);
    write_u32(stack + 0x1C, global_20);
    write_u32(stack + 0x20, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6220u32), platform::rel(0x80B5_AB38u32), platform::rel(0x80B5_AB0Cu32), global_20, global_19, global_18, global_17, global_16);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6220usize), platform::rel(0x80B5_AB58u32));
    write_u32(platform::rel(0x80B7_622Cusize), local_20);
    write_u32(platform::rel(0x80B7_6230usize), local_24);
    write_u32(platform::rel(0x80B7_6234usize), local_28);
    write_u32(platform::rel(0x80B7_6238usize), local_14);
    write_u32(platform::rel(0x80B7_623Cusize), local_18);
    write_u32(platform::rel(0x80B7_6240usize), local_1c);
    write_u32(platform::rel(0x80B7_6244usize), global_13);
    write_u32(platform::rel(0x80B7_6248usize), local_c);
    write_u32(platform::rel(0x80B7_624Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_4 = method_call(platform::rel(0x80B7_6220u32), platform::rel(0x80AC_E3C0u32), platform::rel(0x80B7_6210u32), local_c, global_13, local_1c, local_18, local_14);
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE420` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ace420(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ACE4B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ace4b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE610` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_800962a0_80ace610(this: usize) -> u32 {
    let result = call2(0x8009_62A0, this as u32, (this + 0xAC) as u32);
    write_u8(this + 0x348, result as u8);
    write_u8(this + 0x5F8, result as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_2 = call2(method, this as u32, platform::rel(0x80B7_6270u32));
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACE670` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ace670() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACE680` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ace680() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE740` (`d_enemiesNP`), 284 bytes.
pub unsafe fn step_through_800b8700_80ace740(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_07A0usize));
    let field_391 = u32::from(read_u8(this + 0x391));
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let field_7f4cf868 = read_f32(((field_391.rotate_left(2) & 4).wrapping_add(platform::rel(0x80B3_0798u32))) as usize);
    write_u32(stack + 0x1C, 0);
    let global_2 = read_f32(platform::rel(0x80B3_07A4usize));
    write_u32(stack + 0x20, 0);
    let global_3 = read_f32(platform::rel(0x80B3_07A8usize));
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
    write_f32(stack + 0x10, field_b0);
    write_f32(stack + 0x14, fadds(f64::from(field_b4), f64::from(field_7f4cf868)));
    write_u32(stack + 0x18, 1);
    write_f32(stack + 0x1C, field_ac);
    write_f32(stack + 0x20, field_b0);
    write_f32(stack + 0x24, fadds(f64::from(field_b4), f64::from(field_7f4cf868)));
    write_f32(stack, global);
    write_f32(stack + 4, global);
    write_f32(stack + 8, global_2);
    write_f32(stack + 0x28, global);
    write_f32(stack + 0x2C, global);
    write_f32(stack + 0x30, global_2);
    write_f32(stack + 0x34, global_3);
    write_f32(stack + 0x38, global_3);
    write_f32(stack + 0x3C, global_3);
    write_f32(stack + 0x40, global_3);
    write_f32(stack + 0x44, global_3);
    write_f32(stack + 0x48, global_3);
    write_f32(stack + 0x4C, global_3);
    write_f32(stack + 0x50, global_3);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, 0, global_2, global, field_ac, field_b0, fadds(f64::from(field_b4), f64::from(field_7f4cf868)));
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACE860` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_virtual_80ace860(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x2C) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_62B0u32));
    let chosen: u32;
    if result_2 == 0 {
        let vtable_2 = read_u32(result as usize) as usize;
        let method_3 = read_u32(vtable_2 + 0x14) as usize;
        let result_3 = call2(method_3, result, platform::rel(0x80B7_62F0u32));
        let chosen_2: u32;
        if result_3 == 0 {
            let object_548 = read_u32(this + 0x548) as usize;
            let method = read_u32(object_548 + 0x1C) as usize;
            let result_4 = call1(method, (this + 0x548) as u32);
            chosen_2 = result_4;
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACEA30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acea30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACECA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80aceca0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACEE30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acee30() {
}

/// Calls `0x80044B80`.
///
/// # Original (untabled)
/// - Address: `0x80ACEFC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80044b80_80acefc0(arg3: u32) -> u32 {
    let result = call1(0x8004_4B80, arg3);
    result
}

/// Stores 5 fields, starting at `+0x391`.
///
/// # Original (untabled)
/// - Address: `0x80ACEFD0` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_391_80acefd0(this: usize) {
    let field_391 = u32::from(read_u8(this + 0x391));
    let field_7fbd44e8 = u32::from(read_u8(((field_391 ^ 1).wrapping_sub(0x7FBD_44E8)) as usize));
    let field_7fbd44e0 = read_f32((((field_391 ^ 1) << 2).wrapping_sub(0x7FBD_44E0)) as usize);
    write_u8(this + 0x391, (field_391 ^ 1) as u8);
    write_f32(this + 0xB4, field_7fbd44e0);
    write_u8(this + 0x2D1, field_7fbd44e8 as u8);
    write_u8(this + 0x1E7, field_7fbd44e8 as u8);
    write_u32(this + 0x184, 0x8009_5950);
}

/// Calls `0x80044BF0`.
///
/// # Original (untabled)
/// - Address: `0x80ACF020` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80044bf0_80acf020(arg3: u32) -> u32 {
    let result = call1(0x8004_4BF0, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACF030` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80166a70_80acf030(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            call2(0x8016_6A70, arg3.wrapping_add(0x5C4), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x588) != 0 {
                call2(0x8016_8D80, arg3.wrapping_add(0x588), 0);
            }
            call2(0x8016_9D20, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x528), 0xFFFF_FFFF);
            if arg3 != 0 {
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACF0D0` (`d_enemiesNP`), 892 bytes.
pub unsafe fn step_through_8015f7c0_80acf0d0() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_07A8usize));
    let global_2 = read_f32(platform::rel(0x80B3_07ACusize));
    let global_3 = read_f32(platform::rel(0x80B3_07B0usize));
    let global_4 = read_u32(platform::rel(0x80B5_AE88usize));
    let global_5 = read_u32(platform::rel(0x80B5_AE8Cusize));
    let global_6 = read_u32(platform::rel(0x80B5_AE90usize));
    let global_7 = read_u32(platform::rel(0x80B5_AE94usize));
    let global_8 = read_u32(platform::rel(0x80B5_AE98usize));
    let global_9 = read_u32(platform::rel(0x80B5_AE9Cusize));
    let global_10 = read_u32(platform::rel(0x80B5_AEA0usize));
    let global_11 = read_u32(platform::rel(0x80B5_AEA4usize));
    let global_12 = read_u32(platform::rel(0x80B5_AEA8usize));
    write_f32(platform::rel(0x80B7_6250usize), global);
    write_f32(platform::rel(0x80B7_6254usize), global_2);
    write_f32(platform::rel(0x80B7_6258usize), global);
    write_f32(platform::rel(0x80B7_625Cusize), global_3);
    write_u32(stack + 0x6C, global_4);
    write_u32(stack + 0x70, global_5);
    write_u32(stack + 0x74, global_6);
    write_u32(stack + 0x78, global_7);
    write_u32(stack + 0x7C, global_8);
    write_u32(stack + 0x80, global_9);
    write_u32(stack + 0x84, global_10);
    write_u32(stack + 0x88, global_11);
    write_u32(stack + 0x8C, global_12);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32) -> u32);
    method_call(platform::rel(0x80B7_6270u32), platform::rel(0x80B5_AF18u32), platform::rel(0x80B5_AEA0u32), global_11, global_10, global_9, global_8, global_7, global_2, global);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_6270usize), platform::rel(0x80B5_AFD8u32));
    write_u32(platform::rel(0x80B7_627Cusize), local_8c);
    write_u32(platform::rel(0x80B7_6280usize), local_90);
    write_u32(platform::rel(0x80B7_6284usize), local_94);
    write_u32(platform::rel(0x80B7_6288usize), local_80);
    write_u32(platform::rel(0x80B7_628Cusize), local_84);
    write_u32(platform::rel(0x80B7_6290usize), local_88);
    write_u32(platform::rel(0x80B7_6294usize), local_74);
    write_u32(platform::rel(0x80B7_6298usize), local_78);
    write_u32(platform::rel(0x80B7_629Cusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6270u32), platform::rel(0x80AC_F450u32), platform::rel(0x80B7_6260u32), local_78, local_74, local_88, local_84, local_80);
    let global_13 = read_u32(platform::rel(0x80B5_AEACusize));
    let global_14 = read_u32(platform::rel(0x80B5_AEB0usize));
    let global_15 = read_u32(platform::rel(0x80B5_AEB4usize));
    let global_16 = read_u32(platform::rel(0x80B5_AEB8usize));
    let global_17 = read_u32(platform::rel(0x80B5_AEBCusize));
    let global_18 = read_u32(platform::rel(0x80B5_AEC0usize));
    let global_19 = read_u32(platform::rel(0x80B5_AEC4usize));
    let global_20 = read_u32(platform::rel(0x80B5_AEC8usize));
    let global_21 = read_u32(platform::rel(0x80B5_AECCusize));
    write_u32(stack + 0x48, global_13);
    write_u32(stack + 0x4C, global_14);
    write_u32(stack + 0x50, global_15);
    write_u32(stack + 0x54, global_16);
    write_u32(stack + 0x58, global_17);
    write_u32(stack + 0x5C, global_18);
    write_u32(stack + 0x60, global_19);
    write_u32(stack + 0x64, global_20);
    write_u32(stack + 0x68, global_21);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_62B0u32), platform::rel(0x80B5_AF38u32), platform::rel(0x80B5_AEC4u32), global_20, global_19, global_18, global_17, global_16);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_62B0usize), platform::rel(0x80B5_AFD8u32));
    write_u32(platform::rel(0x80B7_62BCusize), local_68);
    write_u32(platform::rel(0x80B7_62C0usize), local_6c);
    write_u32(platform::rel(0x80B7_62C4usize), local_70);
    write_u32(platform::rel(0x80B7_62C8usize), local_5c);
    write_u32(platform::rel(0x80B7_62CCusize), local_60);
    write_u32(platform::rel(0x80B7_62D0usize), local_64);
    write_u32(platform::rel(0x80B7_62D4usize), local_50);
    write_u32(platform::rel(0x80B7_62D8usize), local_54);
    write_u32(platform::rel(0x80B7_62DCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_62B0u32), platform::rel(0x80AC_F450u32), platform::rel(0x80B7_62A0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_22 = read_u32(platform::rel(0x80B5_AED0usize));
    let global_23 = read_u32(platform::rel(0x80B5_AED4usize));
    let global_24 = read_u32(platform::rel(0x80B5_AED8usize));
    let global_25 = read_u32(platform::rel(0x80B5_AEDCusize));
    let global_26 = read_u32(platform::rel(0x80B5_AEE0usize));
    let global_27 = read_u32(platform::rel(0x80B5_AEE4usize));
    let global_28 = read_u32(platform::rel(0x80B5_AEE8usize));
    let global_29 = read_u32(platform::rel(0x80B5_AEECusize));
    let global_30 = read_u32(platform::rel(0x80B5_AEF0usize));
    write_u32(stack + 0x24, global_22);
    write_u32(stack + 0x28, global_23);
    write_u32(stack + 0x2C, global_24);
    write_u32(stack + 0x30, global_25);
    write_u32(stack + 0x34, global_26);
    write_u32(stack + 0x38, global_27);
    write_u32(stack + 0x3C, global_28);
    write_u32(stack + 0x40, global_29);
    write_u32(stack + 0x44, global_30);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_62F0u32), platform::rel(0x80B5_AF5Cu32), platform::rel(0x80B5_AEE8u32), global_29, global_28, global_27, global_26, global_25);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_62F0usize), platform::rel(0x80B5_AFD8u32));
    write_u32(platform::rel(0x80B7_62FCusize), local_44);
    write_u32(platform::rel(0x80B7_6300usize), local_48);
    write_u32(platform::rel(0x80B7_6304usize), local_4c);
    write_u32(platform::rel(0x80B7_6308usize), local_38);
    write_u32(platform::rel(0x80B7_630Cusize), local_3c);
    write_u32(platform::rel(0x80B7_6310usize), local_40);
    write_u32(platform::rel(0x80B7_6314usize), local_2c);
    write_u32(platform::rel(0x80B7_6318usize), local_30);
    write_u32(platform::rel(0x80B7_631Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_62F0u32), platform::rel(0x80AC_F450u32), platform::rel(0x80B7_62E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_31 = read_u32(platform::rel(0x80B5_AEF4usize));
    let global_32 = read_u32(platform::rel(0x80B5_AEF8usize));
    let global_33 = read_u32(platform::rel(0x80B5_AEFCusize));
    let global_34 = read_u32(platform::rel(0x80B5_AF00usize));
    let global_35 = read_u32(platform::rel(0x80B5_AF04usize));
    let global_36 = read_u32(platform::rel(0x80B5_AF08usize));
    let global_37 = read_u32(platform::rel(0x80B5_AF0Cusize));
    let global_38 = read_u32(platform::rel(0x80B5_AF10usize));
    let global_39 = read_u32(platform::rel(0x80B5_AF14usize));
    write_u32(stack, global_31);
    write_u32(stack + 4, global_32);
    write_u32(stack + 8, global_33);
    write_u32(stack + 0xC, global_34);
    write_u32(stack + 0x10, global_35);
    write_u32(stack + 0x14, global_36);
    write_u32(stack + 0x18, global_37);
    write_u32(stack + 0x1C, global_38);
    write_u32(stack + 0x20, global_39);
    let method_call = platform::guest_fn!(platform::rel(0x80AC_F510usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_7 = method_call(platform::rel(0x80B5_AF0Cu32), global_38, global_37, global_36, global_35, global_34, global_33, global_32);
    call2(0x8015_F7C0, platform::rel(0x80B7_632Cu32), platform::rel(0x80B5_AF80u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6338usize), local_20);
    write_u32(platform::rel(0x80B7_633Cusize), local_24);
    write_u32(platform::rel(0x80B7_6340usize), local_28);
    write_u32(platform::rel(0x80B7_6344usize), local_14);
    write_u32(platform::rel(0x80B7_6348usize), local_18);
    write_u32(platform::rel(0x80B7_634Cusize), local_1c);
    write_u32(platform::rel(0x80B7_6350usize), local_8);
    write_u32(platform::rel(0x80B7_6354usize), local_c);
    write_u32(platform::rel(0x80B7_6358usize), local_10);
    write_u32(platform::rel(0x80B7_632Cusize), platform::rel(0x80B5_AFA4u32));
    write_u32(platform::rel(0x80B7_635Cusize), result_7);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_9 = method_call(platform::rel(0x80B7_632Cu32), platform::rel(0x80AC_F4B0u32), platform::rel(0x80B7_6320u32), platform::rel(0x80B5_AFA4u32), local_c, local_8, local_1c, local_18);
    result_9
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACF520` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80acf600_80acf520(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_3, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_5 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_5, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_2 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_2, object_30_5 as u32);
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
                    let method = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x80AC_F600usize), field_30);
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
/// - Address: `0x80ACF770` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80acf770(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ACFD70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80acfd70() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACFD80` (`d_enemiesNP`), 224 bytes.
pub unsafe fn step_through_80096240_80acfd80(this: usize) -> u32 {
    let result = call2(0x8009_6240, this as u32, (this + 0xAC) as u32);
    let field_4 = read_u32(this + 4);
    write_u8(this + 0x348, result as u8);
    let chosen: u32;
    if (field_4 >> 4) & 1 == 1 {
        let global = read_f32(platform::rel(0x80B3_0824usize));
        write_f32(this + 0xEC, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_2 = call2(method_2, this as u32, 0x8035_39E4);
        chosen = result_2;
    } else {
        let chosen_2: u32;
        if (field_4 >> 28) & 1 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let result_3 = call2(method, this as u32, platform::rel(0x80B7_6370u32));
            chosen_2 = result_3;
        } else {
            let chosen_3: u32;
            if (field_4 >> 29) & 1 != 0 {
                let object_60_3 = read_u32(this + 0x60) as usize;
                let method_3 = read_u32(object_60_3 + 0xD4) as usize;
                let result_4 = call2(method_3, this as u32, platform::rel(0x80B7_6470u32));
                chosen_3 = result_4;
            } else {
                let object_60_4 = read_u32(this + 0x60) as usize;
                let method_4 = read_u32(object_60_4 + 0xD4) as usize;
                let result_5 = call2(method_4, this as u32, platform::rel(0x80B7_63B0u32));
                chosen_3 = result_5;
            }
            chosen_2 = chosen_3;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ACFF40` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80039e50_80acff40(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x10) as usize;
    call1(method_4, (this + 0x394) as u32);
    let result_2 = call1(0x8003_9E50, this as u32);
    if result_2 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method, (this + 0x394) as u32);
        let vtable = read_u32(result_3 as usize) as usize;
        let method_2 = read_u32(vtable + 0x14) as usize;
        let result_4 = call2(method_2, result_3, platform::rel(0x80B7_64B0u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 != 0 {
            write_u16(this + 0x8A8, 0);
        } else {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60 + 0x31C) as usize;
            call1(method_3, this as u32);
        }
        let field_390 = u32::from(read_u8(this + 0x390));
        if field_390 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394_3 + 0x28) as usize;
            let result_6 = call1(method_5, (this + 0x394) as u32);
            let vtable_2 = read_u32(result_6 as usize) as usize;
            let method_6 = read_u32(vtable_2 + 0x14) as usize;
            let result_7 = call2(method_6, result_6, 0x8035_8004);
            if (0u32.wrapping_sub(result_7) | result_7) >> 31 == 0 {
                call1(platform::rel(0x80AD_0960usize), this as u32);
                call1(platform::rel(0x80AD_0920usize), this as u32);
                let result_10 = call1(platform::rel(0x80AD_01B0usize), this as u32);
                if result_10 != 0 {
                    call1(platform::rel(0x80AD_0240usize), this as u32);
                }
            }
        }
    }
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD0110` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_8016a5d0_80ad0110(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_7f0 = read_u32(this + 0x7F0);
    if field_7f0 != result {
        let object_83c = read_u32(this + 0x83C) as usize;
        let method_3 = read_u32(object_83c + 0x10) as usize;
        call1(method_3, (this + 0x83C) as u32);
        let object_7fc = read_u32(this + 0x7FC) as usize;
        let method = read_u32(object_7fc + 0x10) as usize;
        call1(method, (this + 0x7FC) as u32);
        let object_878 = read_u32(this + 0x878) as usize;
        let method_4 = read_u32(object_878 + 0x10) as usize;
        call1(method_4, (this + 0x878) as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0x32C) as usize;
        call1(method_2, this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD01A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad01a0() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD02C0` (`d_enemiesNP`), 348 bytes.
pub unsafe fn step_through_virtual_80ad02c0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_4 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_4, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_6 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_6, result, platform::rel(0x80B7_63B0u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_5 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_5, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_7 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_7, result_3, platform::rel(0x80B7_63F0u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_9 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_9, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_8 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_8, result_5, platform::rel(0x80B7_6430u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let object_394_4 = read_u32(this + 0x394) as usize;
                let method_10 = read_u32(object_394_4 + 0x28) as usize;
                let result_7 = call1(method_10, (this + 0x394) as u32);
                let vtable_4 = read_u32(result_7 as usize) as usize;
                let method = read_u32(vtable_4 + 0x14) as usize;
                let result_8 = call2(method, result_7, platform::rel(0x80B7_64B0u32));
                if (0u32.wrapping_sub(result_8) | result_8) >> 31 == 0 {
                    let object_394_5 = read_u32(this + 0x394) as usize;
                    let method_3 = read_u32(object_394_5 + 0x28) as usize;
                    let result_9 = call1(method_3, (this + 0x394) as u32);
                    let vtable_5 = read_u32(result_9 as usize) as usize;
                    let method_2 = read_u32(vtable_5 + 0x14) as usize;
                    let result_10 = call2(method_2, result_9, platform::rel(0x80B7_64F0u32));
                    if (0u32.wrapping_sub(result_10) | result_10) >> 31 == 0 {
                        return 0;
                    }
                }
            }
        }
    }
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AD0420` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_slot_d4_80ad0420(this: usize, arg4: u32) -> u32 {
    write_u32(this + 0x8D4, arg4);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_64B0u32));
    result
}

/// Stores 3 fields, starting at `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AD0530` (`d_enemiesNP`), 28 bytes.
pub unsafe fn copy_into_0_80ad0530(this: usize, arg4: usize) -> f32 {
    let field_b4 = read_f32(arg4 + 0xB4);
    let field_b0 = read_f32(arg4 + 0xB0);
    let field_ac = read_f32(arg4 + 0xAC);
    write_f32(this, field_ac);
    write_f32(this + 4, field_b0);
    write_f32(this + 8, field_b4);
    field_b0
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD0550` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80168400_80ad0550(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let result = call1(0x8016_8400, (this + 0x548) as u32);
    write_u32(stack, result);
    let result_2 = call2(0x8023_B200, stack as u32, platform::rel(0x80B5_B078u32));
    let chosen: u32;
    if result_2 != 0 {
        let field_c = read_u32(result_2.wrapping_add(0xC) as usize);
        chosen = field_c;
    } else {
        chosen = 0;
    }
    call3(0x8016_8180, (this + 0x548) as u32, chosen, (stack + 8) as u32);
    let result_4 = call2(0x8016_F130, (stack + 8) as u32, (this + 0x780) as u32);
    let field_7c4 = u32::from(read_u8(this + 0x7C4));
    let chosen_2: u32;
    if field_7c4 != 0 {
        let field_784 = read_f32(this + 0x784);
        let global = read_f32(platform::rel(0x80B3_082Cusize));
        write_f32(this + 0x784, fsubs(f64::from(field_784), f64::from(global)));
        chosen_2 = platform::rel(0x80B3_0000u32);
    } else {
        chosen_2 = result_4;
    }
    chosen_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD05F0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80ad0690_80ad05f0(this: usize, arg4: usize) -> u32 {
    let object_60 = read_u32(arg4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x3F4) as usize;
    let result = call3(method, arg4 as u32, this as u32, 0);
    let chosen: u32;
    if result != 0 {
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x308) as usize;
        let result_2 = call1(method_2, this as u32);
        if result_2 == 0 {
            return 0;
        }
        call2(platform::rel(0x80AD_0690usize), this as u32, arg4 as u32);
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AD0680` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ad0680() -> u32 {
    1
}

/// Calls `0x8003AA60`.
///
/// # Original (untabled)
/// - Address: `0x80AD0C70` (`d_enemiesNP`), 32 bytes.
pub unsafe fn call_8003aa60_80ad0c70(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    if (field_4 >> 4) & 1 == 1 {
        return 0;
    }
    let result = call1(0x8003_AA60, this as u32);
    result
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AD0DA0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn call_801680e0_80ad0da0(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    write_u32(this + 0x8A4, 0);
    let chosen: u32;
    if field_77c != 0 {
        let global = read_f32(platform::rel(0x80B3_0820usize));
        let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
        let result = method_call((this + 0x83C) as u32, global);
        let field_8b8 = read_f32(this + 0x8B8);
        write_f32(this + 0xE8, field_8b8);
        chosen = result;
    } else {
        chosen = this as u32;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1230` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1230() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD1420` (`d_enemiesNP`), 112 bytes.
pub unsafe fn step_through_80ad0e40_80ad1420(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0824usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AD_0E40usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B5_B0B8u32), 1, global);
    let global_2 = read_f32(platform::rel(0x80B3_0824usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AD_0EB0usize), fn(u32, u32, u32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B5_B0C0u32), 1, global_2);
    write_u32(this + 0x77C, 1);
    let result_3 = call1(0x8003_BB40, this as u32);
    result_3
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD14F0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8006cde0_80ad14f0(this: usize) -> u32 {
    let object_7fc = read_u32(this + 0x7FC) as usize;
    let method = read_u32(object_7fc + 0x1C) as usize;
    call1(method, (this + 0x7FC) as u32);
    let object_548 = read_u32(this + 0x548) as usize;
    let method_2 = read_u32(object_548 + 0x1C) as usize;
    call1(method_2, (this + 0x548) as u32);
    call1(0x8006_CDE0, this as u32);
    call1(0x8009_55F0, this as u32);
    let result_5 = call1(0x8009_6E60, this as u32);
    if result_5 & 1 != 0 {
        let global = read_f32(platform::rel(0x80B3_0824usize));
        write_f32(this + 0xEC, global);
    }
    if result_5 & 4 != 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0824usize));
        write_f32(this + 0xE8, global_2);
    }
    let result_6 = call1(0x8016_9020, (this + 0x83C) as u32);
    let chosen: u32;
    if result_6 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result_7 = call2(method_3, this as u32, 0x8035_3B24);
        chosen = result_7;
    } else {
        chosen = result_6;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD15B0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80ad0e40_80ad15b0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0820usize));
    let method_call = platform::guest_fn!(platform::rel(0x80AD_0E40usize), fn(u32, u32, u32, f32) -> u32);
    method_call(arg3, platform::rel(0x80B5_B060u32), 0, global);
    let result_2 = call1(0x8003_BC30, arg3);
    result_2
}

/// Calls `0x8003BC70`.
///
/// # Original (untabled)
/// - Address: `0x80AD1600` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003bc70_80ad1600(arg3: u32) -> u32 {
    let result = call1(0x8003_BC70, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD1610` (`d_enemiesNP`), 68 bytes.
pub unsafe fn step_through_8003bc80_80ad1610(this: usize) -> u32 {
    let object_7fc = read_u32(this + 0x7FC) as usize;
    let method = read_u32(object_7fc + 0x1C) as usize;
    call1(method, (this + 0x7FC) as u32);
    let result_2 = call1(0x8003_BC80, this as u32);
    result_2
}

/// Stores 5 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AD1660` (`d_enemiesNP`), 48 bytes.
pub unsafe fn copy_into_348_80ad1660(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_0824usize));
    let global_2 = read_f32(platform::rel(0x80B3_088Cusize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1690` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1690() {
}

/// Stores 5 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AD1760` (`d_enemiesNP`), 48 bytes.
pub unsafe fn copy_into_348_80ad1760(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_0824usize));
    let global_2 = read_f32(platform::rel(0x80B3_088Cusize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global);
    global
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1790` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1790() {
}

/// Calls `0x8008C330`.
///
/// # Original (untabled)
/// - Address: `0x80AD18B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c330_80ad18b0(arg3: u32) -> u32 {
    let result = call1(0x8008_C330, arg3.wrapping_add(0x148));
    result
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AD18C0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_slot_d4_80ad18c0(this: usize) -> u32 {
    let field_500 = u32::from(read_u16(this + 0x500));
    if field_500 != 0 {
        return this as u32;
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_63B0u32));
    result
}

/// Writes fixed values, starting at `+0x504`.
///
/// # Original (untabled)
/// - Address: `0x80AD18F0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn reset_504_80ad18f0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u16((((this as u32).wrapping_add(field_4.rotate_left(9) & 6)).wrapping_add(0x504)) as usize, 0x10);
    (this as u32).wrapping_add(field_4.rotate_left(9) & 6)
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1910() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1a40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1BA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1ba0() {
}

/// Reads the field at `+0x8A4`.
///
/// # Original (untabled)
/// - Address: `0x80AD1D30` (`d_enemiesNP`), 8 bytes.
pub unsafe fn get_8a4_80ad1d30(this: usize) -> u32 {
    let field_8a4 = read_u32(this + 0x8A4);
    field_8a4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD1D40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad1d40() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD1D50` (`d_enemiesNP`), 100 bytes.
pub unsafe fn step_through_virtual_80ad1d50(this: usize) -> u32 {
    let field_8aa = u32::from(read_u8(this + 0x8AA));
    if field_8aa == 0 {
        let object_650 = read_u32(this + 0x650) as usize;
        let method_2 = read_u32(object_650 + 0xA0) as usize;
        let result = call6(method_2, (this + 0x650) as u32, platform::rel(0x80B5_B764u32), 0, (this + 0x780) as u32, 0, 0);
        return result;
    }
    let object_650_2 = read_u32(this + 0x650) as usize;
    let method = read_u32(object_650_2 + 0xA0) as usize;
    let result_2 = call6(method, (this + 0x650) as u32, platform::rel(0x80B5_B750u32), 0, (this + 0x780) as u32, 0, 0);
    result_2
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AD1DC0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80ad1dc0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_63B0u32));
    result
}

/// Calls `0x80097170`.
///
/// # Original (untabled)
/// - Address: `0x80AD1DE0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_80097170_80ad1de0(arg3: u32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_0820usize));
    let method_call = platform::guest_fn!(0x8009_7170, fn(u32, u32, f32) -> u32);
    let result = method_call(arg3, arg3.wrapping_add(0xAC), global);
    result
}

/// Calls the virtual method in slot `+0x310`.
///
/// # Original (untabled)
/// - Address: `0x80AD1E70` (`d_enemiesNP`), 16 bytes.
pub unsafe fn call_slot_310_80ad1e70(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x310) as usize;
    let result = call1(method, this as u32);
    result
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD1E80` (`d_enemiesNP`), 204 bytes.
pub unsafe fn step_through_8016d4b0_80ad1e80(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x8D8) as u32) != 0 {
            if ((this + 0x8D8) as u32) != 0 {
                write_u32(this + 0x8D8, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x8D8) as u32, 0x8032_9958);
                if ((this + 0x8D8) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x8D8) as u32, 0);
                }
            }
        }
        call2(0x8016_6A70, (this + 0x878) as u32, 0xFFFF_FFFF);
        if ((this + 0x83C) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x83C) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x7FC) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x7DC) as u32, 0xFFFF_FFFF);
        call2(0x8003_8080, this as u32, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 20 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD1F50` (`d_enemiesNP`), 1808 bytes.
pub unsafe fn step_through_8015f7c0_80ad1f50() -> u32 {
    // The original's frame of 0x170 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 90]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_B488usize));
    let global_2 = read_u32(platform::rel(0x80B5_B48Cusize));
    let global_3 = read_u32(platform::rel(0x80B5_B490usize));
    let global_4 = read_u32(platform::rel(0x80B5_B494usize));
    let global_5 = read_u32(platform::rel(0x80B5_B498usize));
    let global_6 = read_u32(platform::rel(0x80B5_B49Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_B4A0usize));
    let global_8 = read_u32(platform::rel(0x80B5_B4A4usize));
    let global_9 = read_u32(platform::rel(0x80B5_B4A8usize));
    write_u32(stack + 0x120, global);
    write_u32(stack + 0x124, global_2);
    write_u32(stack + 0x128, global_3);
    write_u32(stack + 0x12C, global_4);
    write_u32(stack + 0x130, global_5);
    write_u32(stack + 0x134, global_6);
    write_u32(stack + 0x138, global_7);
    write_u32(stack + 0x13C, global_8);
    write_u32(stack + 0x140, global_9);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6370u32), platform::rel(0x80B5_B5D0u32), platform::rel(0x80B5_B4A0u32), global_8, global_7, global_6, global_5, global_4);
    let local_140 = read_u32(stack + 0x138);
    let local_144 = read_u32(stack + 0x13C);
    let local_148 = read_u32(stack + 0x140);
    let local_134 = read_u32(stack + 0x12C);
    let local_138 = read_u32(stack + 0x130);
    let local_13c = read_u32(stack + 0x134);
    let local_128 = read_u32(stack + 0x120);
    let local_12c = read_u32(stack + 0x124);
    let local_130 = read_u32(stack + 0x128);
    write_u32(platform::rel(0x80B7_6370usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_637Cusize), local_140);
    write_u32(platform::rel(0x80B7_6380usize), local_144);
    write_u32(platform::rel(0x80B7_6384usize), local_148);
    write_u32(platform::rel(0x80B7_6388usize), local_134);
    write_u32(platform::rel(0x80B7_638Cusize), local_138);
    write_u32(platform::rel(0x80B7_6390usize), local_13c);
    write_u32(platform::rel(0x80B7_6394usize), local_128);
    write_u32(platform::rel(0x80B7_6398usize), local_12c);
    write_u32(platform::rel(0x80B7_639Cusize), local_130);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6370u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_6360u32), local_12c, local_128, local_13c, local_138, local_134);
    let global_10 = read_u32(platform::rel(0x80B5_B4ACusize));
    let global_11 = read_u32(platform::rel(0x80B5_B4B0usize));
    let global_12 = read_u32(platform::rel(0x80B5_B4B4usize));
    let global_13 = read_u32(platform::rel(0x80B5_B4B8usize));
    let global_14 = read_u32(platform::rel(0x80B5_B4BCusize));
    let global_15 = read_u32(platform::rel(0x80B5_B4C0usize));
    let global_16 = read_u32(platform::rel(0x80B5_B4C4usize));
    let global_17 = read_u32(platform::rel(0x80B5_B4C8usize));
    let global_18 = read_u32(platform::rel(0x80B5_B4CCusize));
    write_u32(stack + 0xFC, global_10);
    write_u32(stack + 0x100, global_11);
    write_u32(stack + 0x104, global_12);
    write_u32(stack + 0x108, global_13);
    write_u32(stack + 0x10C, global_14);
    write_u32(stack + 0x110, global_15);
    write_u32(stack + 0x114, global_16);
    write_u32(stack + 0x118, global_17);
    write_u32(stack + 0x11C, global_18);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_63B0u32), platform::rel(0x80B5_B5F0u32), platform::rel(0x80B5_B4C4u32), global_17, global_16, global_15, global_14, global_13);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_63B0usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_63BCusize), local_11c);
    write_u32(platform::rel(0x80B7_63C0usize), local_120);
    write_u32(platform::rel(0x80B7_63C4usize), local_124);
    write_u32(platform::rel(0x80B7_63C8usize), local_110);
    write_u32(platform::rel(0x80B7_63CCusize), local_114);
    write_u32(platform::rel(0x80B7_63D0usize), local_118);
    write_u32(platform::rel(0x80B7_63D4usize), local_104);
    write_u32(platform::rel(0x80B7_63D8usize), local_108);
    write_u32(platform::rel(0x80B7_63DCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_63B0u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_63A0u32), local_108, local_104, local_118, local_114, local_110);
    let global_19 = read_u32(platform::rel(0x80B5_B4D0usize));
    let global_20 = read_u32(platform::rel(0x80B5_B4D4usize));
    let global_21 = read_u32(platform::rel(0x80B5_B4D8usize));
    let global_22 = read_u32(platform::rel(0x80B5_B4DCusize));
    let global_23 = read_u32(platform::rel(0x80B5_B4E0usize));
    let global_24 = read_u32(platform::rel(0x80B5_B4E4usize));
    let global_25 = read_u32(platform::rel(0x80B5_B4E8usize));
    let global_26 = read_u32(platform::rel(0x80B5_B4ECusize));
    let global_27 = read_u32(platform::rel(0x80B5_B4F0usize));
    write_u32(stack + 0xD8, global_19);
    write_u32(stack + 0xDC, global_20);
    write_u32(stack + 0xE0, global_21);
    write_u32(stack + 0xE4, global_22);
    write_u32(stack + 0xE8, global_23);
    write_u32(stack + 0xEC, global_24);
    write_u32(stack + 0xF0, global_25);
    write_u32(stack + 0xF4, global_26);
    write_u32(stack + 0xF8, global_27);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_63F0u32), platform::rel(0x80B5_B60Cu32), platform::rel(0x80B5_B4E8u32), global_26, global_25, global_24, global_23, global_22);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_63F0usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_63FCusize), local_f8);
    write_u32(platform::rel(0x80B7_6400usize), local_fc);
    write_u32(platform::rel(0x80B7_6404usize), local_100);
    write_u32(platform::rel(0x80B7_6408usize), local_ec);
    write_u32(platform::rel(0x80B7_640Cusize), local_f0);
    write_u32(platform::rel(0x80B7_6410usize), local_f4);
    write_u32(platform::rel(0x80B7_6414usize), local_e0);
    write_u32(platform::rel(0x80B7_6418usize), local_e4);
    write_u32(platform::rel(0x80B7_641Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_63F0u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_63E0u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_28 = read_u32(platform::rel(0x80B5_B4F4usize));
    let global_29 = read_u32(platform::rel(0x80B5_B4F8usize));
    let global_30 = read_u32(platform::rel(0x80B5_B4FCusize));
    let global_31 = read_u32(platform::rel(0x80B5_B500usize));
    let global_32 = read_u32(platform::rel(0x80B5_B504usize));
    let global_33 = read_u32(platform::rel(0x80B5_B508usize));
    let global_34 = read_u32(platform::rel(0x80B5_B50Cusize));
    let global_35 = read_u32(platform::rel(0x80B5_B510usize));
    let global_36 = read_u32(platform::rel(0x80B5_B514usize));
    write_u32(stack + 0xB4, global_28);
    write_u32(stack + 0xB8, global_29);
    write_u32(stack + 0xBC, global_30);
    write_u32(stack + 0xC0, global_31);
    write_u32(stack + 0xC4, global_32);
    write_u32(stack + 0xC8, global_33);
    write_u32(stack + 0xCC, global_34);
    write_u32(stack + 0xD0, global_35);
    write_u32(stack + 0xD4, global_36);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6430u32), platform::rel(0x80B5_B628u32), platform::rel(0x80B5_B50Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_6430usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_643Cusize), local_d4);
    write_u32(platform::rel(0x80B7_6440usize), local_d8);
    write_u32(platform::rel(0x80B7_6444usize), local_dc);
    write_u32(platform::rel(0x80B7_6448usize), local_c8);
    write_u32(platform::rel(0x80B7_644Cusize), local_cc);
    write_u32(platform::rel(0x80B7_6450usize), local_d0);
    write_u32(platform::rel(0x80B7_6454usize), local_bc);
    write_u32(platform::rel(0x80B7_6458usize), local_c0);
    write_u32(platform::rel(0x80B7_645Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6430u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_6420u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_37 = read_u32(platform::rel(0x80B5_B518usize));
    let global_38 = read_u32(platform::rel(0x80B5_B51Cusize));
    let global_39 = read_u32(platform::rel(0x80B5_B520usize));
    let global_40 = read_u32(platform::rel(0x80B5_B524usize));
    let global_41 = read_u32(platform::rel(0x80B5_B528usize));
    let global_42 = read_u32(platform::rel(0x80B5_B52Cusize));
    let global_43 = read_u32(platform::rel(0x80B5_B530usize));
    let global_44 = read_u32(platform::rel(0x80B5_B534usize));
    let global_45 = read_u32(platform::rel(0x80B5_B538usize));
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
    method_call(platform::rel(0x80B7_6470u32), platform::rel(0x80B5_B648u32), platform::rel(0x80B5_B530u32), global_44, global_43, global_42, global_41, global_40);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_6470usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_647Cusize), local_b0);
    write_u32(platform::rel(0x80B7_6480usize), local_b4);
    write_u32(platform::rel(0x80B7_6484usize), local_b8);
    write_u32(platform::rel(0x80B7_6488usize), local_a4);
    write_u32(platform::rel(0x80B7_648Cusize), local_a8);
    write_u32(platform::rel(0x80B7_6490usize), local_ac);
    write_u32(platform::rel(0x80B7_6494usize), local_98);
    write_u32(platform::rel(0x80B7_6498usize), local_9c);
    write_u32(platform::rel(0x80B7_649Cusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6470u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_6460u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_46 = read_u32(platform::rel(0x80B5_B53Cusize));
    let global_47 = read_u32(platform::rel(0x80B5_B540usize));
    let global_48 = read_u32(platform::rel(0x80B5_B544usize));
    let global_49 = read_u32(platform::rel(0x80B5_B548usize));
    let global_50 = read_u32(platform::rel(0x80B5_B54Cusize));
    let global_51 = read_u32(platform::rel(0x80B5_B550usize));
    let global_52 = read_u32(platform::rel(0x80B5_B554usize));
    let global_53 = read_u32(platform::rel(0x80B5_B558usize));
    let global_54 = read_u32(platform::rel(0x80B5_B55Cusize));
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
    method_call(platform::rel(0x80B7_64B0u32), platform::rel(0x80B5_B66Cu32), platform::rel(0x80B5_B554u32), global_53, global_52, global_51, global_50, global_49);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_64B0usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_64BCusize), local_8c);
    write_u32(platform::rel(0x80B7_64C0usize), local_90);
    write_u32(platform::rel(0x80B7_64C4usize), local_94);
    write_u32(platform::rel(0x80B7_64C8usize), local_80);
    write_u32(platform::rel(0x80B7_64CCusize), local_84);
    write_u32(platform::rel(0x80B7_64D0usize), local_88);
    write_u32(platform::rel(0x80B7_64D4usize), local_74);
    write_u32(platform::rel(0x80B7_64D8usize), local_78);
    write_u32(platform::rel(0x80B7_64DCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_64B0u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_64A0u32), local_78, local_74, local_88, local_84, local_80);
    let global_55 = read_u32(platform::rel(0x80B5_B560usize));
    let global_56 = read_u32(platform::rel(0x80B5_B564usize));
    let global_57 = read_u32(platform::rel(0x80B5_B568usize));
    let global_58 = read_u32(platform::rel(0x80B5_B56Cusize));
    let global_59 = read_u32(platform::rel(0x80B5_B570usize));
    let global_60 = read_u32(platform::rel(0x80B5_B574usize));
    let global_61 = read_u32(platform::rel(0x80B5_B578usize));
    let global_62 = read_u32(platform::rel(0x80B5_B57Cusize));
    let global_63 = read_u32(platform::rel(0x80B5_B580usize));
    write_u32(stack + 0x48, global_55);
    write_u32(stack + 0x4C, global_56);
    write_u32(stack + 0x50, global_57);
    write_u32(stack + 0x54, global_58);
    write_u32(stack + 0x58, global_59);
    write_u32(stack + 0x5C, global_60);
    write_u32(stack + 0x60, global_61);
    write_u32(stack + 0x64, global_62);
    write_u32(stack + 0x68, global_63);
    let method_call = platform::guest_fn!(0x8015_F7C0, fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_64F0u32), platform::rel(0x80B5_B68Cu32), platform::rel(0x80B5_B578u32), global_62, global_61, global_60, global_59, global_58);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_64F0usize), platform::rel(0x80B5_B71Cu32));
    write_u32(platform::rel(0x80B7_64FCusize), local_68);
    write_u32(platform::rel(0x80B7_6500usize), local_6c);
    write_u32(platform::rel(0x80B7_6504usize), local_70);
    write_u32(platform::rel(0x80B7_6508usize), local_5c);
    write_u32(platform::rel(0x80B7_650Cusize), local_60);
    write_u32(platform::rel(0x80B7_6510usize), local_64);
    write_u32(platform::rel(0x80B7_6514usize), local_50);
    write_u32(platform::rel(0x80B7_6518usize), local_54);
    write_u32(platform::rel(0x80B7_651Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_64F0u32), platform::rel(0x80AD_2660u32), platform::rel(0x80B7_64E0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_64 = read_u32(platform::rel(0x80B5_B584usize));
    let global_65 = read_u32(platform::rel(0x80B5_B588usize));
    let global_66 = read_u32(platform::rel(0x80B5_B58Cusize));
    let global_67 = read_u32(platform::rel(0x80B5_B590usize));
    let global_68 = read_u32(platform::rel(0x80B5_B594usize));
    let global_69 = read_u32(platform::rel(0x80B5_B598usize));
    let global_70 = read_u32(platform::rel(0x80B5_B59Cusize));
    let global_71 = read_u32(platform::rel(0x80B5_B5A0usize));
    let global_72 = read_u32(platform::rel(0x80B5_B5A4usize));
    write_u32(stack + 0x24, global_64);
    write_u32(stack + 0x28, global_65);
    write_u32(stack + 0x2C, global_66);
    write_u32(stack + 0x30, global_67);
    write_u32(stack + 0x34, global_68);
    write_u32(stack + 0x38, global_69);
    write_u32(stack + 0x3C, global_70);
    write_u32(stack + 0x40, global_71);
    write_u32(stack + 0x44, global_72);
    let method_call = platform::guest_fn!(platform::rel(0x80AD_2730usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_15 = method_call(platform::rel(0x80B5_B59Cu32), global_71, global_70, global_69, global_68, global_67, global_66, global_65);
    call2(0x8015_F7C0, platform::rel(0x80B7_652Cu32), platform::rel(0x80B5_B6ACu32));
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6538usize), local_44);
    write_u32(platform::rel(0x80B7_653Cusize), local_48);
    write_u32(platform::rel(0x80B7_6540usize), local_4c);
    write_u32(platform::rel(0x80B7_6544usize), local_38);
    write_u32(platform::rel(0x80B7_6548usize), local_3c);
    write_u32(platform::rel(0x80B7_654Cusize), local_40);
    write_u32(platform::rel(0x80B7_6550usize), local_2c);
    write_u32(platform::rel(0x80B7_6554usize), local_30);
    write_u32(platform::rel(0x80B7_6558usize), local_34);
    write_u32(platform::rel(0x80B7_652Cusize), platform::rel(0x80B5_B6E8u32));
    write_u32(platform::rel(0x80B7_655Cusize), result_15);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_652Cu32), platform::rel(0x80AD_26C0u32), platform::rel(0x80B7_6520u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_73 = read_u32(platform::rel(0x80B5_B5A8usize));
    let global_74 = read_u32(platform::rel(0x80B5_B5ACusize));
    let global_75 = read_u32(platform::rel(0x80B5_B5B0usize));
    let global_76 = read_u32(platform::rel(0x80B5_B5B4usize));
    let global_77 = read_u32(platform::rel(0x80B5_B5B8usize));
    let global_78 = read_u32(platform::rel(0x80B5_B5BCusize));
    let global_79 = read_u32(platform::rel(0x80B5_B5C0usize));
    let global_80 = read_u32(platform::rel(0x80B5_B5C4usize));
    let global_81 = read_u32(platform::rel(0x80B5_B5C8usize));
    write_u32(stack, global_73);
    write_u32(stack + 4, global_74);
    write_u32(stack + 8, global_75);
    write_u32(stack + 0xC, global_76);
    write_u32(stack + 0x10, global_77);
    write_u32(stack + 0x14, global_78);
    write_u32(stack + 0x18, global_79);
    write_u32(stack + 0x1C, global_80);
    write_u32(stack + 0x20, global_81);
    let method_call = platform::guest_fn!(platform::rel(0x80AD_2720usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_18 = method_call(platform::rel(0x80B5_B5C0u32), global_80, global_79, global_78, global_77, global_76, global_75, global_74);
    call2(0x8015_F7C0, platform::rel(0x80B7_656Cu32), platform::rel(0x80B5_B6C8u32));
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6578usize), local_20);
    write_u32(platform::rel(0x80B7_657Cusize), local_24);
    write_u32(platform::rel(0x80B7_6580usize), local_28);
    write_u32(platform::rel(0x80B7_6584usize), local_14);
    write_u32(platform::rel(0x80B7_6588usize), local_18);
    write_u32(platform::rel(0x80B7_658Cusize), local_1c);
    write_u32(platform::rel(0x80B7_6590usize), local_8);
    write_u32(platform::rel(0x80B7_6594usize), local_c);
    write_u32(platform::rel(0x80B7_6598usize), local_10);
    write_u32(platform::rel(0x80B7_656Cusize), platform::rel(0x80B5_B6E8u32));
    write_u32(platform::rel(0x80B7_659Cusize), result_18);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_20 = method_call(platform::rel(0x80B7_656Cu32), platform::rel(0x80AD_26C0u32), platform::rel(0x80B7_6560u32), local_c, local_8, local_1c, local_18, local_14);
    result_20
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD2740` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_80ad2820_80ad2740(this: usize) -> u32 {
    let object_30 = read_u32(this + 0x30) as usize;
    let vtable = read_u32(object_30) as usize;
    let method_3 = read_u32(vtable + 0xC) as usize;
    let result = call1(method_3, object_30 as u32);
    let chosen: u32;
    if result == 0 {
        let object_30_2 = read_u32(this + 0x30) as usize;
        let object_30_3 = read_u32(object_30_2 + 0x30) as usize;
        let vtable_2 = read_u32(object_30_3) as usize;
        let method_5 = read_u32(vtable_2 + 0xC) as usize;
        let result_2 = call1(method_5, object_30_3 as u32);
        let chosen_2: u32;
        if result_2 == 0 {
            let object_30_4 = read_u32(object_30_2 + 0x30) as usize;
            let object_30_5 = read_u32(object_30_4 + 0x30) as usize;
            let vtable_3 = read_u32(object_30_5) as usize;
            let method_2 = read_u32(vtable_3 + 0xC) as usize;
            let result_3 = call1(method_2, object_30_5 as u32);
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
                    let method = read_u32(vtable_5 + 0xC) as usize;
                    let result_5 = call1(method, object_30_9 as u32);
                    let chosen_5: u32;
                    if result_5 != 0 {
                        chosen_5 = object_30_8 as u32;
                    } else {
                        let field_30 = read_u32(object_30_8 + 0x30);
                        let result_6 = call1(platform::rel(0x80AD_2820usize), field_30);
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
/// - Address: `0x80AD2990` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ad2990(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD2AC0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80ad2ac0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B5_B7B8u32), platform::rel(0x80B5_B79Cu32), global);
    write_u32(this + 0x540, result);
    let result_2 = call2(0x8023_9E30, (this + 0x540) as u32, platform::rel(0x80B5_B7C8u32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x544) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BF0, (this + 0x544) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x540) as u32, platform::rel(0x80B5_B7C8u32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x584) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_6
}

/// Calls `0x8008C3E0`.
///
/// # Original (untabled)
/// - Address: `0x80AD2C00` (`d_enemiesNP`), 20 bytes.
pub unsafe fn forward_to_8008c3e0_80ad2c00(arg3: u32) -> u32 {
    let result = call3(0x8008_C3E0, arg3.wrapping_add(0x148), arg3, platform::rel(0x80B3_08A0u32));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD2C20` (`d_enemiesNP`), 28 bytes.
pub unsafe fn step_through_8008c330_80ad2c20(this: usize) -> u32 {
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    if field_104 == 0 {
        let result = call1(0x8008_C330, (this + 0x148) as u32);
        return result;
    }
    let result_2 = call1(0x8008_C380, (this + 0x148) as u32);
    result_2
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AD2C40` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_801680e0_80ad2c40(this: usize) -> u32 {
    let global = read_f32(platform::rel(0x80B3_08C8usize));
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, global);
    write_u8(this + 0x5B8, 1);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD2D10` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_8006a4b0_80ad2d10(arg3: u32) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D60);
    call3(0x8006_A4B0, stack as u32, arg3.wrapping_add(0xAC), arg3);
    let result_2 = call4(0x8019_8C30, global, 0x28E, stack as u32, 0);
    result_2
}

/// Reads the field at `+0x4`.
///
/// # Original (untabled)
/// - Address: `0x80AD2DB0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn get_4_80ad2db0(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    (field_4 >> 16) & 1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD2DC0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_virtual_80ad2dc0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_2 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_2, result, 0x8035_3090);
    (0u32.wrapping_sub(result_2) | result_2) >> 31
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD2EA0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad2ea0() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD2F30` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad2f30() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD2FC0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad2fc0() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD3050` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad3050() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD30E0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad30e0() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD3170` (`d_enemiesNP`), 136 bytes.
pub unsafe fn create_80ad3170() -> u32 {
    let result = call1(0x8016_28C0, 0x860);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B3_A828u32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B3_A828u32));
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_BAF0u32));
        call2(0x800C_0D70, result.wrapping_add(0x728), platform::rel(0x80B5_BAF0u32));
        write_u32(result.wrapping_add(0x814) as usize, 0);
        write_u32(result.wrapping_add(0x818) as usize, 0);
    }
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD3BB0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_80078520_80ad3bb0(this: usize) -> u32 {
    let field_84c = read_u32(this + 0x84C);
    if field_84c != 4 {
        let field_814 = read_u32(this + 0x814);
        if field_814 != 0 {
            let result = call2(0x8007_8520, field_814, 0);
            call2(0x8001_4860, result, (this + 0x698) as u32);
        }
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AD45C0` (`d_enemiesNP`), 24 bytes.
pub unsafe fn call_slot_d4_80ad45c0(this: usize) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result = call2(method, this as u32, platform::rel(0x80B7_6630u32));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD47C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad47c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD47D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad47d0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD4830` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad4830() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD4840` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad4840() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD48A0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad48a0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD48B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad48b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD4910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad4910() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD4920` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad4920() {
}

/// Calls `0x80AD3D50`.
///
/// # Original (untabled)
/// - Address: `0x80AD4930` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ad3d50_80ad4930(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AD_3D50usize), arg3);
    result
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AD4940` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ad4940() -> u32 {
    0
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD4950` (`d_enemiesNP`), 292 bytes.
pub unsafe fn step_through_80161800_80ad4950(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x814) as u32) != 0 {
            let field_814 = read_u32(this + 0x814);
            if field_814 != 0 {
                let chosen: u32;
                if field_814.wrapping_add(0x64) != 0 {
                    chosen = field_814;
                } else {
                    chosen = field_814.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_814.wrapping_add(0x64), (this + 0x814) as u32, chosen);
            }
        }
        if ((this + 0x728) as u32) != 0 {
            if ((this + 0x794) as u32) != 0 {
                if ((this + 0x794) as u32) != 0 {
                    if ((this + 0x7D4) as u32) != 0 {
                        if ((this + 0x7D4) as u32) != 0 {
                            if ((this + 0x7EC) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x7EC) as u32, 0);
                            }
                        }
                    }
                    if ((this + 0x798) as u32) != 0 {
                        if ((this + 0x798) as u32) != 0 {
                            if ((this + 0x7B0) as u32) != 0 {
                                call2(0x8015_F9F0, (this + 0x7B0) as u32, 0);
                            }
                        }
                    }
                }
            }
            call4(0x802D_CA98, (this + 0x728) as u32, platform::rel(0x80A0_0240u32), 8, 7);
        }
        if (this as u32) != 0 {
            call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
                call2(0x8009_5130, this as u32, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD4A80` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80ad4a80() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_C0C8usize));
    let global_2 = read_u32(platform::rel(0x80B5_C0CCusize));
    let global_3 = read_u32(platform::rel(0x80B5_C0D0usize));
    let global_4 = read_u32(platform::rel(0x80B5_C0D4usize));
    let global_5 = read_u32(platform::rel(0x80B5_C0D8usize));
    let global_6 = read_u32(platform::rel(0x80B5_C0DCusize));
    let global_7 = read_u32(platform::rel(0x80B5_C0E0usize));
    let global_8 = read_u32(platform::rel(0x80B5_C0E4usize));
    let global_9 = read_u32(platform::rel(0x80B5_C0E8usize));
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
    method_call(platform::rel(0x80B7_65B0u32), platform::rel(0x80B5_C158u32), platform::rel(0x80B5_C0E0u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_65B0usize), platform::rel(0x80B5_C1E8u32));
    write_u32(platform::rel(0x80B7_65BCusize), local_8c);
    write_u32(platform::rel(0x80B7_65C0usize), local_90);
    write_u32(platform::rel(0x80B7_65C4usize), local_94);
    write_u32(platform::rel(0x80B7_65C8usize), local_80);
    write_u32(platform::rel(0x80B7_65CCusize), local_84);
    write_u32(platform::rel(0x80B7_65D0usize), local_88);
    write_u32(platform::rel(0x80B7_65D4usize), local_74);
    write_u32(platform::rel(0x80B7_65D8usize), local_78);
    write_u32(platform::rel(0x80B7_65DCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_65B0u32), platform::rel(0x80AD_4DC0u32), platform::rel(0x80B7_65A0u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_C0ECusize));
    let global_11 = read_u32(platform::rel(0x80B5_C0F0usize));
    let global_12 = read_u32(platform::rel(0x80B5_C0F4usize));
    let global_13 = read_u32(platform::rel(0x80B5_C0F8usize));
    let global_14 = read_u32(platform::rel(0x80B5_C0FCusize));
    let global_15 = read_u32(platform::rel(0x80B5_C100usize));
    let global_16 = read_u32(platform::rel(0x80B5_C104usize));
    let global_17 = read_u32(platform::rel(0x80B5_C108usize));
    let global_18 = read_u32(platform::rel(0x80B5_C10Cusize));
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
    method_call(platform::rel(0x80B7_65F0u32), platform::rel(0x80B5_C17Cu32), platform::rel(0x80B5_C104u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_65F0usize), platform::rel(0x80B5_C1E8u32));
    write_u32(platform::rel(0x80B7_65FCusize), local_68);
    write_u32(platform::rel(0x80B7_6600usize), local_6c);
    write_u32(platform::rel(0x80B7_6604usize), local_70);
    write_u32(platform::rel(0x80B7_6608usize), local_5c);
    write_u32(platform::rel(0x80B7_660Cusize), local_60);
    write_u32(platform::rel(0x80B7_6610usize), local_64);
    write_u32(platform::rel(0x80B7_6614usize), local_50);
    write_u32(platform::rel(0x80B7_6618usize), local_54);
    write_u32(platform::rel(0x80B7_661Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_65F0u32), platform::rel(0x80AD_4DC0u32), platform::rel(0x80B7_65E0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_C110usize));
    let global_20 = read_u32(platform::rel(0x80B5_C114usize));
    let global_21 = read_u32(platform::rel(0x80B5_C118usize));
    let global_22 = read_u32(platform::rel(0x80B5_C11Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_C120usize));
    let global_24 = read_u32(platform::rel(0x80B5_C124usize));
    let global_25 = read_u32(platform::rel(0x80B5_C128usize));
    let global_26 = read_u32(platform::rel(0x80B5_C12Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_C130usize));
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
    method_call(platform::rel(0x80B7_6630u32), platform::rel(0x80B5_C1A4u32), platform::rel(0x80B5_C128u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6630usize), platform::rel(0x80B5_C1E8u32));
    write_u32(platform::rel(0x80B7_663Cusize), local_44);
    write_u32(platform::rel(0x80B7_6640usize), local_48);
    write_u32(platform::rel(0x80B7_6644usize), local_4c);
    write_u32(platform::rel(0x80B7_6648usize), local_38);
    write_u32(platform::rel(0x80B7_664Cusize), local_3c);
    write_u32(platform::rel(0x80B7_6650usize), local_40);
    write_u32(platform::rel(0x80B7_6654usize), local_2c);
    write_u32(platform::rel(0x80B7_6658usize), local_30);
    write_u32(platform::rel(0x80B7_665Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6630u32), platform::rel(0x80AD_4DC0u32), platform::rel(0x80B7_6620u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_C134usize));
    let global_29 = read_u32(platform::rel(0x80B5_C138usize));
    let global_30 = read_u32(platform::rel(0x80B5_C13Cusize));
    let global_31 = read_u32(platform::rel(0x80B5_C140usize));
    let global_32 = read_u32(platform::rel(0x80B5_C144usize));
    let global_33 = read_u32(platform::rel(0x80B5_C148usize));
    let global_34 = read_u32(platform::rel(0x80B5_C14Cusize));
    let global_35 = read_u32(platform::rel(0x80B5_C150usize));
    let global_36 = read_u32(platform::rel(0x80B5_C154usize));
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
    method_call(platform::rel(0x80B7_6670u32), platform::rel(0x80B5_C1C8u32), platform::rel(0x80B5_C14Cu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6670usize), platform::rel(0x80B5_C1E8u32));
    write_u32(platform::rel(0x80B7_667Cusize), local_20);
    write_u32(platform::rel(0x80B7_6680usize), local_24);
    write_u32(platform::rel(0x80B7_6684usize), local_28);
    write_u32(platform::rel(0x80B7_6688usize), local_14);
    write_u32(platform::rel(0x80B7_668Cusize), local_18);
    write_u32(platform::rel(0x80B7_6690usize), local_1c);
    write_u32(platform::rel(0x80B7_6694usize), global_28);
    write_u32(platform::rel(0x80B7_6698usize), local_c);
    write_u32(platform::rel(0x80B7_669Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_6670u32), platform::rel(0x80AD_4DC0u32), platform::rel(0x80B7_6660u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD4E20` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ad4e20(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AD4EB0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ad4eb0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD5260` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80056370_80ad5260(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_5d9 = u32::from(read_u8(this + 0x5D9));
    if field_5d9 == 0 {
        return this as u32;
    }
    let field_5c4 = read_f32(this + 0x5C4);
    let global = read_f32(platform::rel(0x80B3_0958usize));
    if field_5c4 > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_5c4);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_5c4);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD52C0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80056370_80ad52c0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_5d9 = u32::from(read_u8(this + 0x5D9));
    if field_5d9 == 0 {
        return this as u32;
    }
    let field_5c4 = read_f32(this + 0x5C4);
    let global = read_f32(platform::rel(0x80B3_0958usize));
    if field_5c4 < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_5c4);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_5c4);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD5320` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80056370_80ad5320(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_5d9 = u32::from(read_u8(this + 0x5D9));
    if field_5d9 == 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_5c4 = read_f32(this + 0x5C4);
        let global = read_f32(platform::rel(0x80B3_0958usize));
        if field_5c4 > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_5c4);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_5c4);
        return result_2;
    }
    let field_5c4_2 = read_f32(this + 0x5C4);
    let global_2 = read_f32(platform::rel(0x80B3_0958usize));
    if field_5c4_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_5c4_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_5c4_2);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5960` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5960() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AD5970` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ad5970() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80AD5980` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ad5980() -> u32 {
    0
}

/// Runs 18 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD5990` (`d_enemiesNP`), 304 bytes.
pub unsafe fn step_through_80064f50_80ad5990(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let field_560 = read_u32(this + 0x560);
        if field_560 == 0 {
            let field_4 = read_u32(this + 4);
            if (field_4 >> 28) & 1 != 0 {
                let field_358 = read_u32(this + 0x358);
                let pointer = read_u32(0x8042_A078) as usize;
                let field_35c = read_u32(this + 0x35C);
                let field_0 = read_u32(pointer);
                let field_4_2 = read_u32(pointer + 4);
                if (field_35c & field_4_2) | (field_358 & field_0) != 0 {
                    call3(platform::rel(0x80AD_55A0usize), this as u32, field_358, field_35c);
                    call1(platform::rel(0x80AD_5630usize), this as u32);
                    write_u32(this + 0x560, 1);
                    let object_394 = read_u32(this + 0x394) as usize;
                    let method_4 = read_u32(object_394 + 0x10) as usize;
                    call1(method_4, (this + 0x394) as u32);
                    let object_394_2 = read_u32(this + 0x394) as usize;
                    let method_2 = read_u32(object_394_2 + 0x28) as usize;
                    let result_5 = call1(method_2, (this + 0x394) as u32);
                    let vtable = read_u32(result_5 as usize) as usize;
                    let method_5 = read_u32(vtable + 0x14) as usize;
                    let result_6 = call2(method_5, result_5, platform::rel(0x80B7_66F0u32));
                    if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                        call1(platform::rel(0x80AD_5690usize), this as u32);
                        let object_60 = read_u32(this + 0x60) as usize;
                        let method = read_u32(object_60 + 0x284) as usize;
                        call1(method, this as u32);
                    }
                    call1(platform::rel(0x80AD_5630usize), this as u32);
                    return 1;
                }
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_8 = read_u32(object_60_2 + 0xD4) as usize;
                call3(method_8, this as u32, platform::rel(0x80B7_66F0u32), field_35c);
            } else {
                call1(platform::rel(0x80AD_55A0usize), this as u32);
            }
            call1(platform::rel(0x80AD_5630usize), this as u32);
            write_u32(this + 0x560, 1);
        }
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_6 = read_u32(object_394_3 + 0x10) as usize;
        call1(method_6, (this + 0x394) as u32);
        let object_394_4 = read_u32(this + 0x394) as usize;
        let method_7 = read_u32(object_394_4 + 0x28) as usize;
        let result_14 = call1(method_7, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_14 as usize) as usize;
        let method_9 = read_u32(vtable_2 + 0x14) as usize;
        let result_15 = call2(method_9, result_14, platform::rel(0x80B7_66F0u32));
        if (0u32.wrapping_sub(result_15) | result_15) >> 31 == 0 {
            call1(platform::rel(0x80AD_5690usize), this as u32);
            let object_60_3 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60_3 + 0x284) as usize;
            call1(method_3, this as u32);
        }
        call1(platform::rel(0x80AD_5630usize), this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5AC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5ac0() {
}

/// Calls `0x800BFD80`.
///
/// # Original (untabled)
/// - Address: `0x80AD5AD0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_800bfd80_80ad5ad0(arg3: u32) -> u32 {
    let result = call1(0x800B_FD80, arg3.wrapping_add(0x6DC));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD5AE0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_8007f950_80ad5ae0(this: usize) -> u32 {
    call1(0x8007_F950, (this + 0x5DC) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x288) as usize;
    call1(method, this as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5B30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5b30() {
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80AD5B40` (`d_enemiesNP`), 200 bytes.
pub unsafe fn call_800b56e0_80ad5b40(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_b4 = read_f32(this + 0xB4);
    let field_b0 = read_f32(this + 0xB0);
    let field_ac = read_f32(this + 0xAC);
    write_f32(stack, field_ac);
    write_f32(stack + 4, field_b0);
    write_f32(stack + 8, field_b4);
    let field_5d9 = u32::from(read_u8(this + 0x5D9));
    let field_5c0 = read_f32(this + 0x5C0);
    if field_5d9 == 0 {
        write_f32(stack, fadds(f64::from(field_ac), f64::from(field_5c0)));
    } else {
        write_f32(stack + 4, fadds(f64::from(field_b0), f64::from(field_5c0)));
    }
    let global = u32::from(read_u8(platform::rel(0x80B7_6760usize)));
    let chosen: f32;
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0980usize));
        let global_3 = read_f32(platform::rel(0x80B3_0984usize));
        write_f32(platform::rel(0x80B7_6768usize), global_2);
        write_f32(platform::rel(0x80B7_676Cusize), global_2);
        write_f32(platform::rel(0x80B7_6770usize), global_3);
        write_f32(platform::rel(0x80B7_6774usize), global_3);
        write_u8(platform::rel(0x80B7_6760usize), 1);
        chosen = global_2;
    } else {
        chosen = field_b0;
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, u32, f32, f32) -> u32);
    let result = method_call(stack as u32, (this + 0x6C0) as u32, platform::rel(0x80B7_6768u32), field_349, this as u32, chosen, field_ac);
    let chosen_2: u32;
    if result != 0 {
        chosen_2 = 1;
    } else {
        chosen_2 = 0;
    }
    chosen_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5C10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5c10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5C20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5c20() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5C30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5c30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5CA0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5ca0() {
}

/// Stores 3 fields, starting at `+0x6D4`.
///
/// # Original (untabled)
/// - Address: `0x80AD5CB0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_6d4_80ad5cb0(this: usize) {
    let global = read_u32(platform::rel(0x80B5_C244usize));
    let global_2 = read_u32(platform::rel(0x80B5_C248usize));
    write_u32(this + 0x6D4, global_2);
    write_u32(this + 0x6D0, global);
    let global_3 = read_u32(platform::rel(0x80B5_C24Cusize));
    write_u32(this + 0x6D8, global_3);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5E10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5e10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD5E20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad5e20() {
}

/// Calls `0x800D7820`.
///
/// # Original (untabled)
/// - Address: `0x80AD5E30` (`d_enemiesNP`), 64 bytes.
pub unsafe fn call_800d7820_80ad5e30(this: usize, arg4: u32, arg5: u32, arg6: u32) -> u32 {
    let field_4 = read_u32(this + 4);
    let chosen: u32;
    let chosen_2: u32;
    let chosen_3: u32;
    if (field_4 >> 29) & 1 != 0 {
        let field_358 = read_u32(this + 0x358);
        let pointer = read_u32(0x8042_A078) as usize;
        let field_35c = read_u32(this + 0x35C);
        let field_0 = read_u32(pointer);
        let field_4_2 = read_u32(pointer + 4);
        if (field_35c & field_4_2) | (field_358 & field_0) != 0 {
            return this as u32;
        }
        chosen = field_35c & field_4_2;
        chosen_2 = field_358;
        chosen_3 = field_35c;
    } else {
        chosen = arg4;
        chosen_2 = arg5;
        chosen_3 = arg6;
    }
    let result = call4(0x800D_7820, (this + 0x564) as u32, chosen, chosen_2, chosen_3);
    result
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80AD5F50` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_0_80ad5f50(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x6D0) as usize));
    call1(member, receiver as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD5F80` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80ad5f80() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_C5F8usize));
    let global_2 = read_u32(platform::rel(0x80B5_C5FCusize));
    let global_3 = read_u32(platform::rel(0x80B5_C600usize));
    let global_4 = read_u32(platform::rel(0x80B5_C604usize));
    let global_5 = read_u32(platform::rel(0x80B5_C608usize));
    let global_6 = read_u32(platform::rel(0x80B5_C60Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_C610usize));
    let global_8 = read_u32(platform::rel(0x80B5_C614usize));
    let global_9 = read_u32(platform::rel(0x80B5_C618usize));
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
    method_call(platform::rel(0x80B7_66B0u32), platform::rel(0x80B5_C668u32), platform::rel(0x80B5_C610u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_66B0usize), platform::rel(0x80B5_C6BCu32));
    write_u32(platform::rel(0x80B7_66BCusize), local_68);
    write_u32(platform::rel(0x80B7_66C0usize), local_6c);
    write_u32(platform::rel(0x80B7_66C4usize), local_70);
    write_u32(platform::rel(0x80B7_66C8usize), local_5c);
    write_u32(platform::rel(0x80B7_66CCusize), local_60);
    write_u32(platform::rel(0x80B7_66D0usize), local_64);
    write_u32(platform::rel(0x80B7_66D4usize), local_50);
    write_u32(platform::rel(0x80B7_66D8usize), local_54);
    write_u32(platform::rel(0x80B7_66DCusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_66B0u32), platform::rel(0x80AD_6200u32), platform::rel(0x80B7_66A0u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_C61Cusize));
    let global_11 = read_u32(platform::rel(0x80B5_C620usize));
    let global_12 = read_u32(platform::rel(0x80B5_C624usize));
    let global_13 = read_u32(platform::rel(0x80B5_C628usize));
    let global_14 = read_u32(platform::rel(0x80B5_C62Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_C630usize));
    let global_16 = read_u32(platform::rel(0x80B5_C634usize));
    let global_17 = read_u32(platform::rel(0x80B5_C638usize));
    let global_18 = read_u32(platform::rel(0x80B5_C63Cusize));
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
    method_call(platform::rel(0x80B7_66F0u32), platform::rel(0x80B5_C680u32), platform::rel(0x80B5_C634u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_66F0usize), platform::rel(0x80B5_C6BCu32));
    write_u32(platform::rel(0x80B7_66FCusize), local_44);
    write_u32(platform::rel(0x80B7_6700usize), local_48);
    write_u32(platform::rel(0x80B7_6704usize), local_4c);
    write_u32(platform::rel(0x80B7_6708usize), local_38);
    write_u32(platform::rel(0x80B7_670Cusize), local_3c);
    write_u32(platform::rel(0x80B7_6710usize), local_40);
    write_u32(platform::rel(0x80B7_6714usize), local_2c);
    write_u32(platform::rel(0x80B7_6718usize), local_30);
    write_u32(platform::rel(0x80B7_671Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_66F0u32), platform::rel(0x80AD_6200u32), platform::rel(0x80B7_66E0u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_C640usize));
    let global_20 = read_u32(platform::rel(0x80B5_C644usize));
    let global_21 = read_u32(platform::rel(0x80B5_C648usize));
    let global_22 = read_u32(platform::rel(0x80B5_C64Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_C650usize));
    let global_24 = read_u32(platform::rel(0x80B5_C654usize));
    let global_25 = read_u32(platform::rel(0x80B5_C658usize));
    let global_26 = read_u32(platform::rel(0x80B5_C65Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_C660usize));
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
    method_call(platform::rel(0x80B7_6730u32), platform::rel(0x80B5_C69Cu32), platform::rel(0x80B5_C658u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6730usize), platform::rel(0x80B5_C6BCu32));
    write_u32(platform::rel(0x80B7_673Cusize), local_20);
    write_u32(platform::rel(0x80B7_6740usize), local_24);
    write_u32(platform::rel(0x80B7_6744usize), local_28);
    write_u32(platform::rel(0x80B7_6748usize), local_14);
    write_u32(platform::rel(0x80B7_674Cusize), local_18);
    write_u32(platform::rel(0x80B7_6750usize), local_1c);
    write_u32(platform::rel(0x80B7_6754usize), global_19);
    write_u32(platform::rel(0x80B7_6758usize), local_c);
    write_u32(platform::rel(0x80B7_675Cusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_6730u32), platform::rel(0x80AD_6200u32), platform::rel(0x80B7_6720u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6260` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ad6260(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AD62F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ad62f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD64B0` (`d_enemiesNP`), 296 bytes.
pub unsafe fn create_80ad64b0() -> u32 {
    let result = call1(0x8016_28C0, 0x4D40);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_C250u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_C250u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x560) as usize, 0);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_75B8u32));
        write_u32(result.wrapping_add(0x568) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x56C) as usize, platform::rel(0x80B5_75E8u32));
        write_u32(result.wrapping_add(0x570) as usize, platform::rel(0x80B5_7600u32));
        write_u32(result.wrapping_add(0x574) as usize, result.wrapping_add(0x564));
        write_u32(result.wrapping_add(0x578) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x57C), result.wrapping_add(0x568), result.wrapping_add(0x56C), 0x8037_7A04);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_7588u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5DC), platform::rel(0x80B5_7588u32));
        call1(0x8006_9020, result.wrapping_add(0x6DC));
        call5(0x802D_C9A0, result.wrapping_add(0x6F8), platform::rel(0x80AD_5050u32), platform::rel(0x80AD_51C0u32), 0x2290, 2);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_D1E8u32));
        call2(0x8008_C200, result.wrapping_add(0x4C30), platform::rel(0x80B5_D1E8u32));
        call1(0x800D_B130, result.wrapping_add(0x4CD4));
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD65E0` (`d_enemiesNP`), 376 bytes.
pub unsafe fn create_80ad65e0() -> u32 {
    let result = call1(0x8016_28C0, 0x4E48);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_C250u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_C250u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x560) as usize, 0);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_75B8u32));
        write_u32(result.wrapping_add(0x568) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x56C) as usize, platform::rel(0x80B5_75E8u32));
        write_u32(result.wrapping_add(0x570) as usize, platform::rel(0x80B5_7600u32));
        write_u32(result.wrapping_add(0x574) as usize, result.wrapping_add(0x564));
        write_u32(result.wrapping_add(0x578) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x57C), result.wrapping_add(0x568), result.wrapping_add(0x56C), 0x8037_7A04);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_7588u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5DC), platform::rel(0x80B5_7588u32));
        call1(0x8006_9020, result.wrapping_add(0x6DC));
        call5(0x802D_C9A0, result.wrapping_add(0x6F8), platform::rel(0x80AD_5050u32), platform::rel(0x80AD_51C0u32), 0x2290, 2);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_CF3Cu32));
        call5(0x802D_C9A0, result.wrapping_add(0x4C30), 0x8008_C200, 0x8008_C260, 0xA4, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x4D78), 0x800D_B130, platform::rel(0x80A0_84D0u32), 0x60, 2);
        call5(0x802D_C9A0, result.wrapping_add(0x4E38), platform::rel(0x80A2_FC30u32), platform::rel(0x80A0_0240u32), 8, 2);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD6760` (`d_enemiesNP`), 288 bytes.
pub unsafe fn create_80ad6760() -> u32 {
    let result = call1(0x8016_28C0, 0x4CE0);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_C250u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B5_C250u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_A2F0, result.wrapping_add(0x544));
        write_u32(result.wrapping_add(0x560) as usize, 0);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_75B8u32));
        write_u32(result.wrapping_add(0x568) as usize, platform::rel(0x80B5_6E48u32));
        write_u32(result.wrapping_add(0x56C) as usize, platform::rel(0x80B5_75E8u32));
        write_u32(result.wrapping_add(0x570) as usize, platform::rel(0x80B5_7600u32));
        write_u32(result.wrapping_add(0x574) as usize, result.wrapping_add(0x564));
        write_u32(result.wrapping_add(0x578) as usize, 0);
        call4(0x8015_FC90, result.wrapping_add(0x57C), result.wrapping_add(0x568), result.wrapping_add(0x56C), 0x8037_7A04);
        write_u32(result.wrapping_add(0x564) as usize, platform::rel(0x80B5_7588u32));
        call2(0x8007_F7A0, result.wrapping_add(0x5DC), platform::rel(0x80B5_7588u32));
        call1(0x8006_9020, result.wrapping_add(0x6DC));
        call5(0x802D_C9A0, result.wrapping_add(0x6F8), platform::rel(0x80AD_5050u32), platform::rel(0x80AD_51C0u32), 0x2290, 2);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_CC90u32));
        call2(0x8008_C200, result.wrapping_add(0x4C30), platform::rel(0x80B5_CC90u32));
    }
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6B00` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_virtual_80ad6b00(this: usize) -> u32 {
    let field_5d9 = u32::from(read_u8(this + 0x5D9));
    let chosen: u32;
    if field_5d9 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60 + 0x29C) as usize;
        call1(method_4, this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0x2A4) as usize;
        let result_2 = call1(method_2, this as u32);
        chosen = result_2;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_3 + 0x2A0) as usize;
        call1(method_3, this as u32);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_4 + 0x2A8) as usize;
        let result_4 = call1(method, this as u32);
        chosen = result_4;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD6B80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad6b80() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD6B90` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad6b90() {
}

/// Calls `0x80AD5760`.
///
/// # Original (untabled)
/// - Address: `0x80AD6BA0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn call_80ad5760_80ad6ba0(this: usize) -> u32 {
    let field_b4 = read_f32(this + 0xB4);
    let result = call1(platform::rel(0x80AD_5760usize), this as u32);
    let chosen: u32;
    if result == 0 {
        chosen = 0;
    } else {
        write_f32(this + 0xB4, field_b4);
        chosen = 1;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6C00` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_8008c3e0_80ad6c00(this: usize, _value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09B4usize));
    call3(0x8008_C3E0, (this + 0x4C30) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_2 = read_f32(platform::rel(0x80B3_09BCusize));
    let global_3 = read_f32(platform::rel(0x80B3_09B8usize));
    let global_4 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4C4C, global_3);
    write_f32(this + 0x4C50, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))));
    write_f32(this + 0x4C54, global_4);
    write_f32(this + 0x4C58, fsubs(f64::from((f64::from(global) * f64::from(value2)) as f32), f64::from(global_2)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x4C30) as u32, global_4, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))), -((f64::from(global) * f64::from(value2)) as f32), global_3);
    let global_5 = read_f32(platform::rel(0x80B3_09B8usize));
    write_f32(this + 0x4D34, global_5);
    write_f32(this + 0x4D38, -((f64::from(global) * f64::from(value2)) as f32));
    result_2
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AD6D10` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_slot_c_80ad6d10(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_09C4usize));
    let field_5c0 = read_f32(this + 0x5C0);
    write_f32(this + 0x4D20, field_5c0);
    write_f32(this + 0x4D24, global);
    let object_4cd4 = read_u32(this + 0x4CD4) as usize;
    write_f32(stack, field_5c0);
    let method = read_u32(object_4cd4 + 0xC) as usize;
    write_f32(stack + 4, global);
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result = method_call((this + 0x4CD4) as u32, field_5c0);
    result
}

/// Calls the virtual method in slot `+0xC`.
///
/// # Original (untabled)
/// - Address: `0x80AD6D60` (`d_enemiesNP`), 72 bytes.
pub unsafe fn call_slot_c_80ad6d60(this: usize) -> u32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_09C4usize));
    let field_5c0 = read_f32(this + 0x5C0);
    write_f32(this + 0x4D20, global);
    write_f32(this + 0x4D24, field_5c0);
    let object_4cd4 = read_u32(this + 0x4CD4) as usize;
    write_f32(stack, global);
    let method = read_u32(object_4cd4 + 0xC) as usize;
    write_f32(stack + 4, field_5c0);
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result = method_call((this + 0x4CD4) as u32, field_5c0);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6DB0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn step_through_8008c3e0_80ad6db0(this: usize, value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09B4usize));
    call3(0x8008_C3E0, (this + 0x4C30) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_2 = read_f32(platform::rel(0x80B3_09BCusize));
    let global_3 = read_f32(platform::rel(0x80B3_09CCusize));
    let global_4 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4C54, global_4);
    write_f32(this + 0x4C4C, fadds(f64::from(global_3), f64::from(value1)));
    write_f32(this + 0x4C50, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))));
    write_f32(this + 0x4C58, fsubs(f64::from((f64::from(global) * f64::from(value2)) as f32), f64::from(global_2)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x4C30) as u32, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))), global_2, -((f64::from(global) * f64::from(value2)) as f32), fadds(f64::from(global_3), f64::from(value1)));
    let global_5 = read_f32(platform::rel(0x80B3_09CCusize));
    write_f32(this + 0x4D38, -((f64::from(global) * f64::from(value2)) as f32));
    write_f32(this + 0x4D34, fadds(f64::from(global_5), f64::from(value1)));
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6E70` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_800db180_80ad6e70(arg3: u32, value1: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09C4usize));
    let global_2 = read_f32(platform::rel(0x80B3_09D0usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(arg3.wrapping_add(0x4CD4), arg3, 0, 1, 0, value1, global, global, global_2, global);
    let result_2 = call1(0x800D_AE80, arg3.wrapping_add(0x4CD4));
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD6FD0` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8008c3e0_80ad6fd0(this: usize, value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09B4usize));
    call3(0x8008_C3E0, (this + 0x4C30) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_2 = read_f32(platform::rel(0x80B3_09BCusize));
    let global_3 = read_f32(platform::rel(0x80B3_09B8usize));
    let global_4 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4C4C, global_3);
    write_f32(this + 0x4C50, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))));
    write_f32(this + 0x4C54, global_4);
    write_f32(this + 0x4C58, fsubs(f64::from((f64::from(global) * f64::from(value2)) as f32), f64::from(global_2)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x4C30) as u32, global_4, fadds(f64::from(global_2), f64::from(-((f64::from(global) * f64::from(value2)) as f32))), -((f64::from(global) * f64::from(value2)) as f32), global_3);
    let global_5 = read_f32(platform::rel(0x80B3_09B8usize));
    write_f32(this + 0x4E38, global_5);
    write_f32(this + 0x4E3C, -((f64::from(global) * f64::from(value2)) as f32));
    let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
    method_call((this + 0x4CD4) as u32, this as u32, platform::rel(0x80B3_0988u32), global_5);
    let global_6 = read_f32(platform::rel(0x80B3_09BCusize));
    let global_7 = read_f32(platform::rel(0x80B3_09CCusize));
    let global_8 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4CF8, global_8);
    write_f32(this + 0x4CF0, fadds(f64::from(global_7), f64::from(value1)));
    write_f32(this + 0x4CF4, fadds(f64::from(global_6), f64::from(-((f64::from(global) * f64::from(value2)) as f32))));
    write_f32(this + 0x4CFC, fsubs(f64::from((f64::from(global) * f64::from(value2)) as f32), f64::from(global_6)));
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x4CD4) as u32, fadds(f64::from(global_6), f64::from(-((f64::from(global) * f64::from(value2)) as f32))), global_6, -((f64::from(global) * f64::from(value2)) as f32), fadds(f64::from(global_7), f64::from(value1)));
    let global_9 = read_f32(platform::rel(0x80B3_09CCusize));
    write_f32(this + 0x4E44, -((f64::from(global) * f64::from(value2)) as f32));
    write_f32(this + 0x4E40, fadds(f64::from(global_9), f64::from(value1)));
    result_4
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD70E0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_800db180_80ad70e0(arg3: u32, value1: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09C4usize));
    let global_2 = read_f32(platform::rel(0x80B3_09C8usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(arg3.wrapping_add(0x4D78), arg3, 0, 1, 0, global, global, global, global, global_2);
    call1(0x800D_AE80, arg3.wrapping_add(0x4D78));
    let global_3 = read_f32(platform::rel(0x80B3_09C4usize));
    let global_4 = read_f32(platform::rel(0x80B3_09D0usize));
    let method_call = platform::guest_fn!(0x800D_B180, fn(u32, u32, u32, u32, u32, f32, f32, f32, f32, f32) -> u32);
    method_call(arg3.wrapping_add(0x4DD8), arg3, 0, 1, 0, value1, global_3, global_3, global_4, global_3);
    let result_4 = call1(0x800D_AE80, arg3.wrapping_add(0x4DD8));
    result_4
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD71A0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_virtual_80ad71a0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_09C4usize));
    let field_5c0 = read_f32(this + 0x5C0);
    write_f32(this + 0x4DC4, field_5c0);
    write_f32(this + 0x4DC8, global);
    let object_4d78 = read_u32(this + 0x4D78) as usize;
    write_f32(stack + 8, field_5c0);
    let method_2 = read_u32(object_4d78 + 0xC) as usize;
    write_f32(stack + 0xC, global);
    let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
    method_call((this + 0x4D78) as u32, field_5c0);
    let field_4c2c = u32::from(read_u8(this + 0x4C2C));
    let global_2 = read_f32(platform::rel(0x80B3_09C4usize));
    write_u32(stack + 0x14, (field_4c2c as i8 as u32) ^ 0x8000_0000);
    let global_3 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_09D8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_09D8usize) + 4)));
    write_u32(stack + 0x10, 0x4330_0000);
    let global_4 = read_f32(platform::rel(0x80B3_09D4usize));
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_f32(this + 0x4E28, global_2);
    let field_5c0_2 = read_f32(this + 0x5C0);
    write_f32(stack + 4, global_2);
    write_f32(this + 0x4E24, fadds(f64::from((f64::from(global_4) * f64::from(fsubs(local_18, global_3))) as f32), f64::from(field_5c0_2)));
    let object_4dd8 = read_u32(this + 0x4DD8) as usize;
    write_f32(stack, fadds(f64::from((f64::from(global_4) * f64::from(fsubs(local_18, global_3))) as f32), f64::from(field_5c0_2)));
    let method = read_u32(object_4dd8 + 0xC) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x4DD8) as u32, global_4, fsubs(local_18, global_3), global_3 as f32, field_5c0_2);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD73B0` (`d_enemiesNP`), 180 bytes.
pub unsafe fn step_through_8008c3e0_80ad73b0(this: usize, value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09B4usize));
    call3(0x8008_C3E0, (this + 0x4C30) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_2 = read_f32(platform::rel(0x80B3_09E0usize));
    let global_3 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4C4C, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4C54, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_2)));
    write_f32(this + 0x4C50, fsubs(f64::from(-value2), f64::from(global_2)));
    write_f32(this + 0x4C58, global_3);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_2 = method_call((this + 0x4C30) as u32, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_2)), fsubs(f64::from(-value2), f64::from(global_2)), -value2);
    let global_4 = read_f32(platform::rel(0x80B3_09E0usize));
    write_f32(this + 0x4CD4, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4CD8, fsubs(f64::from(-value2), f64::from(global_4)));
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7470` (`d_enemiesNP`), 248 bytes.
pub unsafe fn step_through_8008c3e0_80ad7470(this: usize, value1: f32, value2: f32) -> u32 {
    let global = read_f32(platform::rel(0x80B3_09B4usize));
    call3(0x8008_C3E0, (this + 0x4C30) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_2 = read_f32(platform::rel(0x80B3_09E0usize));
    let global_3 = read_f32(platform::rel(0x80B3_09CCusize));
    let global_4 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4C4C, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4C50, global_3);
    write_f32(this + 0x4C54, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_2)));
    write_f32(this + 0x4C58, global_4);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32) -> u32);
    method_call((this + 0x4C30) as u32, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_2)), global_3);
    let global_5 = read_f32(platform::rel(0x80B3_09CCusize));
    write_f32(this + 0x4D78, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4D7C, global_5);
    call3(0x8008_C3E0, (this + 0x4CD4) as u32, this as u32, platform::rel(0x80B3_0988u32));
    let global_6 = read_f32(platform::rel(0x80B3_09E0usize));
    let global_7 = read_f32(platform::rel(0x80B3_09C0usize));
    write_f32(this + 0x4CF0, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4CF8, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_6)));
    write_f32(this + 0x4CF4, fsubs(f64::from(-value2), f64::from(global_6)));
    write_f32(this + 0x4CFC, global_7);
    let method_call = platform::guest_fn!(0x8008_C330, fn(u32, f32, f32, f32) -> u32);
    let result_4 = method_call((this + 0x4CD4) as u32, fsubs(f64::from((f64::from(global) * f64::from(value1)) as f32), f64::from(global_6)), fsubs(f64::from(-value2), f64::from(global_6)), -value2);
    let global_8 = read_f32(platform::rel(0x80B3_09E0usize));
    write_f32(this + 0x4D80, (f64::from(global) * f64::from(value1)) as f32);
    write_f32(this + 0x4D84, fsubs(f64::from(-value2), f64::from(global_8)));
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD7570` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad7570() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7580` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80ad7580(this: usize, value1: f32) -> u32 {
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x294) as usize;
    call1(method, this as u32);
    let object_60_2 = read_u32(this + 0x60) as usize;
    let method_2 = read_u32(object_60_2 + 0x298) as usize;
    let method_call = platform::guest_fn!(method_2, fn(u32, f32) -> u32);
    let result_2 = method_call(this as u32, value1);
    result_2
}

/// Returns 12.
///
/// # Original (untabled)
/// - Address: `0x80AD75E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_12_80ad75e0() -> u32 {
    0xC
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD75F0` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c380_80ad75f0(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x4CD4));
    result_2
}

/// Stores 2 fields, starting at `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD7630` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4c50_80ad7630(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d7c = read_f32(this + 0x4D7C);
    let field_4d84 = read_f32(this + 0x4D84);
    write_f32(this + 0x4C50, fadds(f64::from(field_4d7c), f64::from(field_5c0)));
    write_f32(this + 0x4CF4, fadds(f64::from(field_4d84), f64::from(field_5c0)));
    fadds(f64::from(field_4d7c), f64::from(field_5c0))
}

/// Stores 2 fields, starting at `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD7650` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4c4c_80ad7650(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d78 = read_f32(this + 0x4D78);
    let field_4d80 = read_f32(this + 0x4D80);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4d78), f64::from(field_5c0)));
    write_f32(this + 0x4CF0, fadds(f64::from(field_4d80), f64::from(field_5c0)));
    fadds(f64::from(field_4d78), f64::from(field_5c0))
}

/// Returns 4.
///
/// # Original (untabled)
/// - Address: `0x80AD7670` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_4_80ad7670() -> u32 {
    4
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AD7680` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80ad7680(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    result
}

/// Stores to `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD7690` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c50_80ad7690(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4cd8 = read_f32(this + 0x4CD8);
    write_f32(this + 0x4C50, fadds(f64::from(field_4cd8), f64::from(field_5c0)));
    field_5c0
}

/// Stores to `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD76B0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c4c_80ad76b0(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4cd4 = read_f32(this + 0x4CD4);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4cd4), f64::from(field_5c0)));
    field_5c0
}

/// Returns 8.
///
/// # Original (untabled)
/// - Address: `0x80AD76D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_8_80ad76d0() -> u32 {
    8
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AD76E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80ad76e0(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    result
}

/// Stores to `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD76F0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c50_80ad76f0(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4cd8 = read_f32(this + 0x4CD8);
    write_f32(this + 0x4C50, fadds(f64::from(field_4cd8), f64::from(field_5c0)));
    field_5c0
}

/// Stores to `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD7710` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c4c_80ad7710(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4cd4 = read_f32(this + 0x4CD4);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4cd4), f64::from(field_5c0)));
    field_5c0
}

/// Returns 3.
///
/// # Original (untabled)
/// - Address: `0x80AD7730` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_3_80ad7730() -> u32 {
    3
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7740` (`d_enemiesNP`), 56 bytes.
pub unsafe fn step_through_8008c380_80ad7740(arg3: u32) -> u32 {
    call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    let result_2 = call1(0x8008_C380, arg3.wrapping_add(0x4CD4));
    result_2
}

/// Stores 2 fields, starting at `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD7780` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4c50_80ad7780(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4e3c = read_f32(this + 0x4E3C);
    let field_4e44 = read_f32(this + 0x4E44);
    write_f32(this + 0x4C50, fadds(f64::from(field_4e3c), f64::from(field_5c0)));
    write_f32(this + 0x4CF4, fadds(f64::from(field_4e44), f64::from(field_5c0)));
    fadds(f64::from(field_4e3c), f64::from(field_5c0))
}

/// Stores 2 fields, starting at `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD77A0` (`d_enemiesNP`), 32 bytes.
pub unsafe fn copy_into_4c4c_80ad77a0(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4e38 = read_f32(this + 0x4E38);
    let field_4e40 = read_f32(this + 0x4E40);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4e38), f64::from(field_5c0)));
    write_f32(this + 0x4CF0, fadds(f64::from(field_4e40), f64::from(field_5c0)));
    fadds(f64::from(field_4e38), f64::from(field_5c0))
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AD77C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ad77c0() -> u32 {
    1
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AD77D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80ad77d0(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    result
}

/// Stores to `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD77E0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c50_80ad77e0(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d38 = read_f32(this + 0x4D38);
    write_f32(this + 0x4C50, fadds(f64::from(field_4d38), f64::from(field_5c0)));
    field_5c0
}

/// Stores to `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD7800` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c4c_80ad7800(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d34 = read_f32(this + 0x4D34);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4d34), f64::from(field_5c0)));
    field_5c0
}

/// Returns 2.
///
/// # Original (untabled)
/// - Address: `0x80AD7820` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_2_80ad7820() -> u32 {
    2
}

/// Calls `0x8008C380`.
///
/// # Original (untabled)
/// - Address: `0x80AD7830` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_8008c380_80ad7830(arg3: u32) -> u32 {
    let result = call1(0x8008_C380, arg3.wrapping_add(0x4C30));
    result
}

/// Stores to `+0x4C50`.
///
/// # Original (untabled)
/// - Address: `0x80AD7840` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c50_80ad7840(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d38 = read_f32(this + 0x4D38);
    write_f32(this + 0x4C50, fadds(f64::from(field_4d38), f64::from(field_5c0)));
    field_5c0
}

/// Stores to `+0x4C4C`.
///
/// # Original (untabled)
/// - Address: `0x80AD7860` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_4c4c_80ad7860(this: usize) -> f32 {
    let field_5c0 = read_f32(this + 0x5C0);
    let field_4d34 = read_f32(this + 0x4D34);
    write_f32(this + 0x4C4C, fadds(f64::from(field_4d34), f64::from(field_5c0)));
    field_5c0
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7880` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_800dae00_80ad7880(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4CD4) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x4CD4), 0);
        }
        call2(0x8008_C260, arg3.wrapping_add(0x4C30), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7980` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_800dae00_80ad7980(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x4CD4) != 0 {
            call2(0x800D_AE00, arg3.wrapping_add(0x4CD4), 0);
        }
        call2(0x8008_C260, arg3.wrapping_add(0x4C30), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 11 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7A80` (`d_enemiesNP`), 296 bytes.
pub unsafe fn step_through_802dca98_80ad7a80(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x4E38), platform::rel(0x80A0_0240u32), 8, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x4D78), platform::rel(0x80A0_84D0u32), 0x60, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x4C30), 0x8008_C260, 0xA4, 2);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7BB0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_8008c260_80ad7bb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x4C30), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7CA0` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_8008c260_80ad7ca0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8008_C260, arg3.wrapping_add(0x4C30), 0xFFFF_FFFF);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7D90` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_802dca98_80ad7d90(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call4(0x802D_CA98, arg3.wrapping_add(0x4D78), platform::rel(0x80A0_0240u32), 8, 2);
        call4(0x802D_CA98, arg3.wrapping_add(0x4C30), 0x8008_C260, 0xA4, 2);
        if arg3 != 0 {
            if arg3 != 0 {
                if arg3.wrapping_add(0x6DC) != 0 {
                    call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                    call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
                }
                call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x564) != 0 {
                            if arg3.wrapping_add(0x57C) != 0 {
                                call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                            }
                        }
                    }
                }
                call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
                call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
                call2(0x8009_5130, arg3, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AD7FC0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ad7fc0() -> u32 {
    1
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD7FD0` (`d_enemiesNP`), 216 bytes.
pub unsafe fn step_through_802dca98_80ad7fd0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x6DC) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x6F8), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x6DC), 0xFFFF_FFFF);
            }
            call2(0x8007_F810, arg3.wrapping_add(0x5DC), 0xFFFF_FFFF);
            if arg3.wrapping_add(0x564) != 0 {
                if arg3.wrapping_add(0x564) != 0 {
                    if arg3.wrapping_add(0x564) != 0 {
                        if arg3.wrapping_add(0x57C) != 0 {
                            call2(0x8015_F9F0, arg3.wrapping_add(0x57C), 0);
                        }
                    }
                }
            }
            call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
            call2(0x8006_9060, arg3.wrapping_add(0x524), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AD80B0` (`d_enemiesNP`), 116 bytes.
pub unsafe fn create_80ad80b0() -> u32 {
    let result = call1(0x8016_28C0, 0x710);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, 0x8030_1EA8);
        call2(0x8007_F7A0, result.wrapping_add(0x534), 0x8030_1EA8);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_D9ECu32));
        call2(0x8001_45B0, result.wrapping_add(0x698), platform::rel(0x80B5_D9ECu32));
        write_u32(result.wrapping_add(0x6BC) as usize, 0);
        write_u32(result.wrapping_add(0x6C0) as usize, 0);
    }
    result
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8130` (`d_enemiesNP`), 624 bytes.
pub unsafe fn step_through_80021690_80ad8130(this: usize) -> u32 {
    let global = u32::from(read_u8(0x8042_9D19));
    write_u8(this + 0x6FA, global as u8);
    if global != 0 {
        write_u16(this + 0x6F8, global.wrapping_sub(1) as u16);
    } else {
        write_u16(this + 0x6F8, 0);
    }
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x6FC, 0);
    write_u8(this + 0x708, field_4 as u8);
    write_u32(this + 0x6EC, (field_4 >> 8) & 0xF);
    if (field_4 >> 8) & 0xF == 0 {
        write_u32(this + 0x6EC, 0xFFFF_FFFF);
    }
    let global_2 = read_f32(platform::rel(0x80B3_09E8usize));
    let global_3 = read_f32(platform::rel(0x80B3_09ECusize));
    let global_4 = read_f32(platform::rel(0x80B3_09F0usize));
    write_f32(this + 0xDC, global_2);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0xE0, global_2);
    write_f32(this + 0xE4, global_2);
    write_f32(this + 0xD0, global_3);
    write_f32(this + 0xD4, global_4);
    let method_call = platform::guest_fn!(0x8002_1690, fn(u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, field_4, field_b0, global_3, global_2);
    let global_5 = read_f32(platform::rel(0x80B3_09E8usize));
    let global_6 = read_f32(platform::rel(0x80B3_09F4usize));
    let global_7 = read_f32(platform::rel(0x80B3_09F8usize));
    let global_8 = read_f32(platform::rel(0x80B3_09F0usize));
    let global_9 = read_f32(platform::rel(0x80B3_09ECusize));
    write_f32(this + 0x6E0, global_5);
    let field_38f = u32::from(read_u8(this + 0x38F));
    write_f32(this + 0x6E4, global_5);
    write_f32(this + 0x6E8, global_5);
    write_f32(this + 0x6C4, global_6);
    write_f32(this + 0x6C8, global_7);
    write_f32(this + 0x6CC, global_8);
    write_f32(this + 0x6D0, global_9);
    write_u32(this + 0x6D4, 0x8002_0BF0);
    write_u32(this + 0x6D8, 0x8002_0E70);
    write_u32(this + 0x6DC, 0x8002_1010);
    let method_call = platform::guest_fn!(0x8007_FB10, fn(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    method_call((this + 0x534) as u32, this as u32, (this + 0x6C4) as u32, 3, field_38f, (this + 0x6E0) as u32, 0x8002_1010, 0x8002_0E70, global_8, global_7, global_6, global_5);
    write_u32(this + 0x604, 0x261);
    call1(0x8007_F900, (this + 0x534) as u32);
    let field_6bc = read_u32(this + 0x6BC);
    let global_10 = read_u32(0x8042_9DD0);
    if global_10 != field_6bc {
        if field_6bc != 0 {
            let chosen: u32;
            if field_6bc.wrapping_add(0x64) != 0 {
                chosen = field_6bc;
            } else {
                chosen = field_6bc.wrapping_add(0x64);
            }
            call3(0x8016_1800, field_6bc.wrapping_add(0x64), (this + 0x6BC) as u32, chosen);
        }
        if global_10 != 0 {
            let chosen_2: u32;
            if global_10.wrapping_add(0x64) != 0 {
                chosen_2 = global_10;
            } else {
                chosen_2 = global_10.wrapping_add(0x64);
            }
            call3(0x8016_1750, global_10.wrapping_add(0x64), (this + 0x6BC) as u32, chosen_2);
        }
    }
    let field_6bc_2 = read_u32(this + 0x6BC);
    let result_6 = call2(0x8007_8520, field_6bc_2, 0);
    call2(0x8001_4820, result_6, (this + 0x698) as u32);
    let global_11 = read_f32(platform::rel(0x80B3_09F8usize));
    let field_b0_2 = read_f32(this + 0xB0);
    let field_6fa = u32::from(read_u8(this + 0x6FA));
    let field_ac = read_f32(this + 0xAC);
    let global_12 = read_f32(platform::rel(0x80B3_09F0usize));
    let field_b4 = read_f32(this + 0xB4);
    write_u16(this + 0x6A0, 0x31);
    write_f32(this + 0x6A4, fsubs(f64::from(field_ac), f64::from(global_12)));
    write_f32(this + 0x6A8, -(fadds(f64::from(global_11), f64::from(field_b0_2))));
    write_f32(this + 0x6AC, field_b4);
    if field_6fa != 0 {
        let method_call = platform::guest_fn!(platform::rel(0x80AD_8790usize), fn(u32, f32, f32, f32) -> u32);
        let result_8 = method_call(this as u32, -(fadds(f64::from(global_11), f64::from(field_b0_2))), fsubs(f64::from(field_ac), f64::from(global_12)), field_ac);
        if result_8 == 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60 + 0xD4) as usize;
            call2(method_3, this as u32, platform::rel(0x80B7_6788u32));
            return 1;
        }
        call2(platform::rel(0x80AD_8820usize), this as u32, result_8);
        call1(platform::rel(0x80AD_8900usize), this as u32);
        call1(platform::rel(0x80AD_8720usize), this as u32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_2 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_67C8u32));
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_3 + 0xD4) as usize;
        let method_call = platform::guest_fn!(method_2, fn(u32, u32, f32, f32, f32) -> u32);
        method_call(this as u32, platform::rel(0x80B7_67C8u32), -(fadds(f64::from(global_11), f64::from(field_b0_2))), fsubs(f64::from(field_ac), f64::from(global_12)), field_ac);
    }
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AD84B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ad84b0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD84C0` (`d_enemiesNP`), 596 bytes.
pub unsafe fn step_through_80078520_80ad84c0(this: usize) -> u32 {
    let field_6bc = read_u32(this + 0x6BC);
    if field_6bc != 0 {
        let result = call2(0x8007_8520, field_6bc, 0);
        call2(0x8001_4860, result, (this + 0x698) as u32);
    }
    call1(0x8007_F950, (this + 0x534) as u32);
    1
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8520` (`d_enemiesNP`), 260 bytes.
pub unsafe fn step_through_800212c0_80ad8520(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_3 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_3, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_67C8u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let result_3 = call1(0x8002_12C0, this as u32);
        let chosen_2: u32;
        if result_3 & 0xFF != 0 {
            if result_3 & 0xFF == 1 {
                let object_60 = read_u32(this + 0x60) as usize;
                let method = read_u32(object_60 + 0xD4) as usize;
                call2(method, this as u32, 0x8035_2AF4);
                write_u8(this + 0x68A, 2);
                write_u8(this + 0x689, 0);
            } else {
                let object_60_2 = read_u32(this + 0x60) as usize;
                let method_2 = read_u32(object_60_2 + 0xD4) as usize;
                call2(method_2, this as u32, 0x8035_2B34);
                write_u8(this + 0x68A, 1);
                write_u8(this + 0x689, 1);
            }
            write_u32(this + 0x6F0, 3);
            let field_6f8 = u32::from(read_u16(this + 0x6F8));
            let global = read_u32(0x8042_A078);
            let result_6 = call7(0x800E_41C0, global, field_6f8 & 0xFF, 0, 1, 0, 0, 0);
            chosen_2 = result_6;
        } else {
            chosen_2 = result_3;
        }
        chosen = chosen_2;
    } else {
        chosen = result_2;
    }
    chosen
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8630` (`d_enemiesNP`), 208 bytes.
pub unsafe fn step_through_virtual_80ad8630(this: usize) -> u32 {
    let field_6ec = read_u32(this + 0x6EC);
    let chosen: u32;
    if field_6ec != 0xFFFF_FFFF {
        if field_6ec != 0 {
            write_u32(this + 0x6EC, field_6ec.wrapping_sub(1));
        }
        let field_6ec_2 = read_u32(this + 0x6EC);
        if field_6ec_2 != 0 {
            let object_60 = read_u32(this + 0x60) as usize;
            let method_3 = read_u32(object_60 + 0xD4) as usize;
            let result = call2(method_3, this as u32, platform::rel(0x80B7_67C8u32));
            write_u8(this + 0x68A, 0);
            return result;
        }
        let field_604 = read_u32(this + 0x604);
        write_u32(this + 0x6D4, 0);
        write_u32(this + 0x6D8, 0);
        write_u32(this + 0x6DC, 0);
        write_u32(this + 0x574, 0);
        write_u32(this + 0x578, 0);
        write_u32(this + 0x57C, 0);
        write_u32(this + 0x604, field_604 | 0x40);
        write_u16(this + 0x6A0, 0x32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60_2 + 0xD4) as usize;
        let result_2 = call3(method_2, this as u32, platform::rel(0x80B7_6808u32), field_604 | 0x40);
        write_u8(this + 0x68A, 0);
        chosen = result_2;
    } else {
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_3 + 0xD4) as usize;
        let result_3 = call2(method, this as u32, platform::rel(0x80B7_67C8u32));
        write_u8(this + 0x68A, 0);
        chosen = result_3;
    }
    chosen
}

/// Calls `0x80AD8630`.
///
/// # Original (untabled)
/// - Address: `0x80AD8700` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ad8630_80ad8700(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AD_8630usize), arg3);
    result
}

/// Calls `0x80AD8630`.
///
/// # Original (untabled)
/// - Address: `0x80AD8710` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80ad8630_80ad8710(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80AD_8630usize), arg3);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8a40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8A50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8a50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8AC0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8ac0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8AD0` (`d_enemiesNP`), 88 bytes.
pub unsafe fn do_nothing_80ad8ad0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8AE0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80ad8520_80ad8ae0(this: usize) -> u32 {
    let field_6fc = read_u32(this + 0x6FC);
    if field_6fc != 0 {
        let field_6f6 = read_u16(this + 0x6F6) as i16 as u32;
        let field_6f4 = read_u16(this + 0x6F4) as i16 as u32;
        if field_6f4 != field_6f6 {
            return this as u32;
        }
        if field_6f6 != 0 {
            if field_6f6 != 0x4000 {
                if field_6f6 != 0xFFFF_C000 {
                    if field_6f6 != 0xFFFF_8000 {
                        return this as u32;
                    }
                }
            }
        }
        let result = call2(platform::rel(0x80AD_8520usize), this as u32, field_6f6);
        return result;
    }
    let result_2 = call1(platform::rel(0x80AD_8520usize), this as u32);
    result_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8B30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8b30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8B40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8b40() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD8B50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad8b50() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8B60` (`d_enemiesNP`), 168 bytes.
pub unsafe fn step_through_80161800_80ad8b60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x6BC) as u32) != 0 {
            let field_6bc = read_u32(this + 0x6BC);
            if field_6bc != 0 {
                let chosen: u32;
                if field_6bc.wrapping_add(0x64) != 0 {
                    chosen = field_6bc;
                } else {
                    chosen = field_6bc.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_6bc.wrapping_add(0x64), (this + 0x6BC) as u32, chosen);
            }
        }
        call2(0x8001_45F0, (this + 0x698) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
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
/// - Address: `0x80AD8C10` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80ad8c10() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_DCD8usize));
    let global_2 = read_u32(platform::rel(0x80B5_DCDCusize));
    let global_3 = read_u32(platform::rel(0x80B5_DCE0usize));
    let global_4 = read_u32(platform::rel(0x80B5_DCE4usize));
    let global_5 = read_u32(platform::rel(0x80B5_DCE8usize));
    let global_6 = read_u32(platform::rel(0x80B5_DCECusize));
    let global_7 = read_u32(platform::rel(0x80B5_DCF0usize));
    let global_8 = read_u32(platform::rel(0x80B5_DCF4usize));
    let global_9 = read_u32(platform::rel(0x80B5_DCF8usize));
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
    method_call(platform::rel(0x80B7_6788u32), platform::rel(0x80B5_DD44u32), platform::rel(0x80B5_DCF0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_6788usize), platform::rel(0x80B5_DDC0u32));
    write_u32(platform::rel(0x80B7_6794usize), local_68);
    write_u32(platform::rel(0x80B7_6798usize), local_6c);
    write_u32(platform::rel(0x80B7_679Cusize), local_70);
    write_u32(platform::rel(0x80B7_67A0usize), local_5c);
    write_u32(platform::rel(0x80B7_67A4usize), local_60);
    write_u32(platform::rel(0x80B7_67A8usize), local_64);
    write_u32(platform::rel(0x80B7_67ACusize), local_50);
    write_u32(platform::rel(0x80B7_67B0usize), local_54);
    write_u32(platform::rel(0x80B7_67B4usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6788u32), platform::rel(0x80AD_8E90u32), platform::rel(0x80B7_6778u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_DCFCusize));
    let global_11 = read_u32(platform::rel(0x80B5_DD00usize));
    let global_12 = read_u32(platform::rel(0x80B5_DD04usize));
    let global_13 = read_u32(platform::rel(0x80B5_DD08usize));
    let global_14 = read_u32(platform::rel(0x80B5_DD0Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_DD10usize));
    let global_16 = read_u32(platform::rel(0x80B5_DD14usize));
    let global_17 = read_u32(platform::rel(0x80B5_DD18usize));
    let global_18 = read_u32(platform::rel(0x80B5_DD1Cusize));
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
    method_call(platform::rel(0x80B7_67C8u32), platform::rel(0x80B5_DD70u32), platform::rel(0x80B5_DD14u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_67C8usize), platform::rel(0x80B5_DDC0u32));
    write_u32(platform::rel(0x80B7_67D4usize), local_44);
    write_u32(platform::rel(0x80B7_67D8usize), local_48);
    write_u32(platform::rel(0x80B7_67DCusize), local_4c);
    write_u32(platform::rel(0x80B7_67E0usize), local_38);
    write_u32(platform::rel(0x80B7_67E4usize), local_3c);
    write_u32(platform::rel(0x80B7_67E8usize), local_40);
    write_u32(platform::rel(0x80B7_67ECusize), local_2c);
    write_u32(platform::rel(0x80B7_67F0usize), local_30);
    write_u32(platform::rel(0x80B7_67F4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_67C8u32), platform::rel(0x80AD_8E90u32), platform::rel(0x80B7_67B8u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_DD20usize));
    let global_20 = read_u32(platform::rel(0x80B5_DD24usize));
    let global_21 = read_u32(platform::rel(0x80B5_DD28usize));
    let global_22 = read_u32(platform::rel(0x80B5_DD2Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_DD30usize));
    let global_24 = read_u32(platform::rel(0x80B5_DD34usize));
    let global_25 = read_u32(platform::rel(0x80B5_DD38usize));
    let global_26 = read_u32(platform::rel(0x80B5_DD3Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_DD40usize));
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
    method_call(platform::rel(0x80B7_6808u32), platform::rel(0x80B5_DD98u32), platform::rel(0x80B5_DD38u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6808usize), platform::rel(0x80B5_DDC0u32));
    write_u32(platform::rel(0x80B7_6814usize), local_20);
    write_u32(platform::rel(0x80B7_6818usize), local_24);
    write_u32(platform::rel(0x80B7_681Cusize), local_28);
    write_u32(platform::rel(0x80B7_6820usize), local_14);
    write_u32(platform::rel(0x80B7_6824usize), local_18);
    write_u32(platform::rel(0x80B7_6828usize), local_1c);
    write_u32(platform::rel(0x80B7_682Cusize), global_19);
    write_u32(platform::rel(0x80B7_6830usize), local_c);
    write_u32(platform::rel(0x80B7_6834usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_6808u32), platform::rel(0x80AD_8E90u32), platform::rel(0x80B7_67F8u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD8EF0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ad8ef0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AD8F80` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ad8f80(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD9080` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80ad9130_80ad9080(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x550, field_4 & 3);
    write_u8(this + 0x348, ((field_4 >> 4) & 1) as u8);
    call2(platform::rel(0x80AD_9130usize), this as u32, field_4 & 3);
    let global = read_f32(platform::rel(0x80B3_0A00usize));
    let global_2 = read_f32(platform::rel(0x80B3_0A08usize));
    let global_3 = read_f32(platform::rel(0x80B3_0A04usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_f32(this + 0xB4, global_3);
    write_f32(this + 0x320, global_2);
    write_f32(this + 0x324, global_2);
    let method_call = platform::guest_fn!(platform::rel(0x80AD_93C0usize), fn(u32, f32, f32) -> u32);
    method_call(this as u32, global_3, global);
    call1(platform::rel(0x80AD_9450usize), this as u32);
    call1(platform::rel(0x80AD_9470usize), this as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_6848u32));
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD91F0` (`d_enemiesNP`), 84 bytes.
pub unsafe fn step_through_8007fda0_80ad91f0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x558) as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD9250` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80064af0_80ad9250(this: usize) -> u32 {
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
    call2(0x8016_A170, (this + 0x544) as u32, (this + 0x7C) as u32);
    call2(0x8016_A150, (this + 0x544) as u32, (this + 0xDC) as u32);
    call2(0x8016_A1A0, (this + 0x544) as u32, 0);
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD9350` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad9350() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD9360` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_8016a5d0_80ad9360(this: usize) -> u32 {
    let result = call1(0x8016_A5D0, this as u32);
    let field_538 = read_u32(this + 0x538);
    if field_538 != result {
        let object_544 = read_u32(this + 0x544) as usize;
        let method = read_u32(object_544 + 0x10) as usize;
        call1(method, (this + 0x544) as u32);
    }
    call1(0x8007_F950, (this + 0x558) as u32);
    1
}

/// Stores 2 fields, starting at `+0x628`.
///
/// # Original (untabled)
/// - Address: `0x80AD9AD0` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_628_80ad9ad0(this: usize) {
    let field_550 = read_u32(this + 0x550);
    if field_550 == 2 {
        let field_348 = u32::from(read_u8(this + 0x348));
        if field_348 == 0 {
            let field_628 = read_u32(this + 0x628);
            write_u32(this + 0x628, (field_628 & 0xF7FF_FFFF) | 0x1000_0000);
            return;
        }
    }
    if field_550 != 3 {
        return;
    }
    let field_348_2 = u32::from(read_u8(this + 0x348));
    if field_348_2 != 1 {
        return;
    }
    let field_628_2 = read_u32(this + 0x628);
    write_u32(this + 0x628, (field_628_2 & 0xF7FF_FFFF) | 0x1000_0000);
}

/// Stores to `+0x628`.
///
/// # Original (untabled)
/// - Address: `0x80AD9B10` (`d_enemiesNP`), 20 bytes.
pub unsafe fn set_628_80ad9b10(this: usize) {
    let field_628 = read_u32(this + 0x628);
    write_u32(this + 0x628, (field_628 | 0x0800_0000) & 0xEFFF_FFFF);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD9B30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad9b30() {
}

/// Stores 2 fields, starting at `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80AD9B40` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_554_80ad9b40(this: usize) {
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x554, field_104 as u16);
    write_u16(this + 0x556, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD9B60` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad9b60() {
}

/// Stores 2 fields, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80AD9C40` (`d_enemiesNP`), 36 bytes.
pub unsafe fn copy_into_500_80ad9c40(this: usize) {
    let field_550 = read_u32(this + 0x550);
    write_u16(this + 0x500, 0x78);
    if field_550 > 1 {
        return;
    }
    let field_628 = read_u32(this + 0x628);
    write_u32(this + 0x628, field_628 & 0xF7FF_FFFF);
}

/// Stores to `+0x628`.
///
/// # Original (untabled)
/// - Address: `0x80AD9C70` (`d_enemiesNP`), 16 bytes.
pub unsafe fn set_628_80ad9c70(this: usize) {
    let field_628 = read_u32(this + 0x628);
    write_u32(this + 0x628, field_628 | 0x0800_0000);
}

/// Stores 2 fields, starting at `+0x554`.
///
/// # Original (untabled)
/// - Address: `0x80AD9CE0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_554_80ad9ce0(this: usize) {
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x554, field_104 as u16);
    write_u16(this + 0x556, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AD9D00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ad9d00() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AD9DE0` (`d_enemiesNP`), 128 bytes.
pub unsafe fn step_through_8007f810_80ad9de0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        call2(0x8007_F810, arg3.wrapping_add(0x558), 0xFFFF_FFFF);
        call2(0x8016_A340, arg3.wrapping_add(0x544), 0xFFFF_FFFF);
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
/// - Address: `0x80ADA200` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ada200(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADA290` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ada290(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADA350` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80056370_80ada350(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_4b99 = u32::from(read_u8(this + 0x4B99));
    if field_4b99 == 0 {
        return this as u32;
    }
    let field_544 = read_f32(this + 0x544);
    let global = read_f32(platform::rel(0x80B3_0A48usize));
    if field_544 > global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 1, this as u32, field_544);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 9, this as u32, field_544);
    result_2
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADA3B0` (`d_enemiesNP`), 96 bytes.
pub unsafe fn step_through_80056370_80ada3b0(this: usize, arg4: usize) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_4b99 = u32::from(read_u8(this + 0x4B99));
    if field_4b99 == 0 {
        return this as u32;
    }
    let field_544 = read_f32(this + 0x544);
    let global = read_f32(platform::rel(0x80B3_0A48usize));
    if field_544 < global {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result = method_call(arg4 as u32, this as u32, 2, this as u32, field_544);
        return result;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_2 = method_call(arg4 as u32, this as u32, 0xA, this as u32, field_544);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADA410` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_80056370_80ada410(this: usize, arg4: usize, arg5: u32) -> u32 {
    let field_38c = u32::from(read_u8(arg4 + 0x38C));
    if field_38c == 3 {
        return this as u32;
    }
    if field_38c != 1 {
        return this as u32;
    }
    let field_4b99 = u32::from(read_u8(this + 0x4B99));
    if field_4b99 == 1 {
        return this as u32;
    }
    if arg5 != 0 {
        let field_544 = read_f32(this + 0x544);
        let global = read_f32(platform::rel(0x80B3_0A48usize));
        if field_544 > global {
            let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
            let result = method_call(arg4 as u32, this as u32, 6, this as u32, field_544);
            return result;
        }
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_2 = method_call(arg4 as u32, this as u32, 0xC, this as u32, field_544);
        return result_2;
    }
    let field_544_2 = read_f32(this + 0x544);
    let global_2 = read_f32(platform::rel(0x80B3_0A48usize));
    if field_544_2 < global_2 {
        let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
        let result_3 = method_call(arg4 as u32, this as u32, 5, this as u32, field_544_2);
        return result_3;
    }
    let method_call = platform::guest_fn!(0x8005_6370, fn(u32, u32, u32, u32, f32) -> u32);
    let result_4 = method_call(arg4 as u32, this as u32, 0xB, this as u32, field_544_2);
    result_4
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADA630` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ada630() {
}

/// Runs 9 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADA7E0` (`d_enemiesNP`), 500 bytes.
pub unsafe fn step_through_80ada600_80ada7e0(this: usize) -> u32 {
    // The original's frame of 0x50 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 18]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0A68usize));
    let field_4 = read_u32(this + 4);
    let field_b4 = read_f32(this + 0xB4);
    let field_ac = read_f32(this + 0xAC);
    let field_b0 = read_f32(this + 0xB0);
    write_f32(this + 0x528, field_ac);
    write_f32(this + 0x52C, field_b0);
    write_f32(this + 0x530, field_b4);
    write_f32(this + 0xB4, global);
    write_u32(this + 0x524, 0);
    write_u8(this + 0x4B98, (field_4 >> 24) as u8);
    let chosen: u32;
    if (((field_4 & 0xF).wrapping_add(1)) as i32) < (2u32 as i32) {
        chosen = 2;
    } else {
        chosen = (field_4 & 0xF).wrapping_add(1);
    }
    let field_4_2 = read_u32(this + 4);
    write_u8(this + 0x4B9A, chosen as u8);
    let chosen_2: u32;
    if ((((field_4_2 >> 4) & 0xF).wrapping_add(1)) as i32) < (2u32 as i32) {
        chosen_2 = 2;
    } else {
        chosen_2 = ((field_4_2 >> 4) & 0xF).wrapping_add(1);
    }
    write_u32(stack + 0xC, chosen ^ 0x8000_0000);
    let global_2 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_0A70usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_0A70usize) + 4)));
    write_u32(stack + 8, 0x4330_0000);
    let global_3 = read_f32(platform::rel(0x80B3_0A6Cusize));
    let local_10 = f64::from_bits((u64::from(read_u32(stack + 8)) << 32) | u64::from(read_u32(stack + 8 + 4)));
    write_u32(stack + 0x14, chosen_2 ^ 0x8000_0000);
    write_u32(stack + 0x10, 0x4330_0000);
    let local_18 = f64::from_bits((u64::from(read_u32(stack + 0x10)) << 32) | u64::from(read_u32(stack + 0x10 + 4)));
    write_u8(this + 0x4B9B, chosen_2 as u8);
    let method_call = platform::guest_fn!(platform::rel(0x80AD_A600usize), fn(u32, u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, 0x4330_0000, chosen ^ 0x8000_0000, chosen_2, (f64::from(global_3) * f64::from(fsubs(local_10, global_2))) as f32, (f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32, global_2 as f32);
    let global_4 = read_u32(platform::rel(0x80B5_E21Cusize));
    let global_5 = read_u32(platform::rel(0x80B5_E220usize));
    write_u32(this + 0x640, global_5);
    write_u32(this + 0x63C, global_4);
    let global_6 = read_u32(platform::rel(0x80B5_E224usize));
    write_u32(this + 0x644, global_6);
    let result_2 = call3(platform::rel(0x80AD_A570usize), this as u32, global_4, platform::rel(0x80B5_E21Cu32));
    if result_2 == 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        call2(method_2, this as u32, platform::rel(0x80B7_6A50u32));
    } else {
        call3(platform::rel(0x80AD_A5D0usize), this as u32, result_2, stack as u32);
        let local_8 = read_u32(stack);
        let method_call = platform::guest_fn!(platform::rel(0x80AD_A6F0usize), fn(u32, u32, f32, f32) -> u32);
        method_call(this as u32, local_8, (f64::from(global_3) * f64::from(fsubs(local_10, global_2))) as f32, (f64::from(global_3) * f64::from(fsubs(local_18, global_2))) as f32);
        let object_60_2 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60_2 + 0x294) as usize;
        let result_6 = call1(method_3, this as u32);
        let object_60_3 = read_u32(this + 0x60) as usize;
        let method_4 = read_u32(object_60_3 + 0x290) as usize;
        let result_7 = call1(method_4, this as u32);
        let field_4b9a = u32::from(read_u8(this + 0x4B9A));
        let field_4b9b = u32::from(read_u8(this + 0x4B9B));
        let global_7 = read_f32(platform::rel(0x80B3_0A48usize));
        let method_call = platform::guest_fn!(0x800B_FC60, fn(u32, u32, u32, u32, u32, f32) -> u32);
        method_call((this + 0x648) as u32, field_4b9a as i8 as u32, field_4b9b as i8 as u32, result_7 & 0xFFFF, result_6, global_7);
        let object_60_4 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60_4 + 0xD4) as usize;
        call2(method, this as u32, platform::rel(0x80B7_6A90u32));
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADA9E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ada9e0() {
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80ADA9F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80ada9f0() -> u32 {
    0
}

/// Returns 0.
///
/// # Original (untabled)
/// - Address: `0x80ADAA00` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_0_80adaa00() -> u32 {
    0
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADAA10` (`d_enemiesNP`), 88 bytes.
pub unsafe fn step_through_80064f50_80adaa10(this: usize) -> u32 {
    let result = call2(0x8006_4F50, this as u32, 0);
    if result == 0 {
        let object_394 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
    }
    1
}

/// Calls the virtual method in slot `+0x0`.
///
/// # Original (untabled)
/// - Address: `0x80ADAA70` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_slot_0_80adaa70(arg3: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg3 as usize, Descriptor::new(arg3.wrapping_add(0x63C) as usize));
    call1(member, receiver as u32);
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADAAA0` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_8007f950_80adaaa0(this: usize) -> u32 {
    let field_524 = read_u32(this + 0x524);
    if field_524 != 0 {
        call1(0x8007_F950, (this + 0x548) as u32);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0x28C) as usize;
        call1(method, this as u32);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAB00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adab00() {
}

/// Calls `0x800B56E0`.
///
/// # Original (untabled)
/// - Address: `0x80ADAB10` (`d_enemiesNP`), 112 bytes.
pub unsafe fn call_800b56e0_80adab10(this: usize, value1: f32) -> u32 {
    let field_524 = read_u32(this + 0x524);
    if field_524 == 0 {
        return 1;
    }
    let global = u32::from(read_u8(platform::rel(0x80B7_6B00usize)));
    let chosen: f32;
    if (global as i8 as u32) == 0 {
        let global_2 = read_f32(platform::rel(0x80B3_0A78usize));
        let global_3 = read_f32(platform::rel(0x80B3_0A7Cusize));
        write_f32(platform::rel(0x80B7_6B08usize), global_2);
        write_f32(platform::rel(0x80B7_6B0Cusize), global_2);
        write_f32(platform::rel(0x80B7_6B10usize), global_3);
        write_f32(platform::rel(0x80B7_6B14usize), global_3);
        write_u8(platform::rel(0x80B7_6B00usize), 1);
        chosen = global_2;
    } else {
        chosen = value1;
    }
    let field_349 = u32::from(read_u8(this + 0x349));
    let method_call = platform::guest_fn!(0x800B_56E0, fn(u32, u32, u32, u32, f32) -> u32);
    let result = method_call((this + 0xAC) as u32, (this + 0x62C) as u32, platform::rel(0x80B7_6B08u32), field_349, chosen);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAC00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adac00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAC10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adac10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAD70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adad70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAE30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adae30() {
}

/// Calls `0x800BFD80`.
///
/// # Original (untabled)
/// - Address: `0x80ADAE40` (`d_enemiesNP`), 8 bytes.
pub unsafe fn forward_to_800bfd80_80adae40(arg3: u32) -> u32 {
    let result = call1(0x800B_FD80, arg3.wrapping_add(0x648));
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAE50` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adae50() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADAFB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adafb0() {
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADB0B0` (`d_enemiesNP`), 156 bytes.
pub unsafe fn step_through_802dca98_80adb0b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x648) != 0 {
            call4(0x802D_CA98, arg3.wrapping_add(0x664), platform::rel(0x80AD_51C0u32), 0x2290, 2);
            call2(0x8006_9060, arg3.wrapping_add(0x648), 0xFFFF_FFFF);
        }
        call2(0x8007_F810, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADB150` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80adb150() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_E4D8usize));
    let global_2 = read_u32(platform::rel(0x80B5_E4DCusize));
    let global_3 = read_u32(platform::rel(0x80B5_E4E0usize));
    let global_4 = read_u32(platform::rel(0x80B5_E4E4usize));
    let global_5 = read_u32(platform::rel(0x80B5_E4E8usize));
    let global_6 = read_u32(platform::rel(0x80B5_E4ECusize));
    let global_7 = read_u32(platform::rel(0x80B5_E4F0usize));
    let global_8 = read_u32(platform::rel(0x80B5_E4F4usize));
    let global_9 = read_u32(platform::rel(0x80B5_E4F8usize));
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
    method_call(platform::rel(0x80B7_6A50u32), platform::rel(0x80B5_E544u32), platform::rel(0x80B5_E4F0u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_6A50usize), platform::rel(0x80B5_E5B8u32));
    write_u32(platform::rel(0x80B7_6A5Cusize), local_68);
    write_u32(platform::rel(0x80B7_6A60usize), local_6c);
    write_u32(platform::rel(0x80B7_6A64usize), local_70);
    write_u32(platform::rel(0x80B7_6A68usize), local_5c);
    write_u32(platform::rel(0x80B7_6A6Cusize), local_60);
    write_u32(platform::rel(0x80B7_6A70usize), local_64);
    write_u32(platform::rel(0x80B7_6A74usize), local_50);
    write_u32(platform::rel(0x80B7_6A78usize), local_54);
    write_u32(platform::rel(0x80B7_6A7Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6A50u32), platform::rel(0x80AD_B3D0u32), platform::rel(0x80B7_6A40u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_E4FCusize));
    let global_11 = read_u32(platform::rel(0x80B5_E500usize));
    let global_12 = read_u32(platform::rel(0x80B5_E504usize));
    let global_13 = read_u32(platform::rel(0x80B5_E508usize));
    let global_14 = read_u32(platform::rel(0x80B5_E50Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_E510usize));
    let global_16 = read_u32(platform::rel(0x80B5_E514usize));
    let global_17 = read_u32(platform::rel(0x80B5_E518usize));
    let global_18 = read_u32(platform::rel(0x80B5_E51Cusize));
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
    method_call(platform::rel(0x80B7_6A90u32), platform::rel(0x80B5_E570u32), platform::rel(0x80B5_E514u32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6A90usize), platform::rel(0x80B5_E5B8u32));
    write_u32(platform::rel(0x80B7_6A9Cusize), local_44);
    write_u32(platform::rel(0x80B7_6AA0usize), local_48);
    write_u32(platform::rel(0x80B7_6AA4usize), local_4c);
    write_u32(platform::rel(0x80B7_6AA8usize), local_38);
    write_u32(platform::rel(0x80B7_6AACusize), local_3c);
    write_u32(platform::rel(0x80B7_6AB0usize), local_40);
    write_u32(platform::rel(0x80B7_6AB4usize), local_2c);
    write_u32(platform::rel(0x80B7_6AB8usize), local_30);
    write_u32(platform::rel(0x80B7_6ABCusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6A90u32), platform::rel(0x80AD_B3D0u32), platform::rel(0x80B7_6A80u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_E520usize));
    let global_20 = read_u32(platform::rel(0x80B5_E524usize));
    let global_21 = read_u32(platform::rel(0x80B5_E528usize));
    let global_22 = read_u32(platform::rel(0x80B5_E52Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_E530usize));
    let global_24 = read_u32(platform::rel(0x80B5_E534usize));
    let global_25 = read_u32(platform::rel(0x80B5_E538usize));
    let global_26 = read_u32(platform::rel(0x80B5_E53Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_E540usize));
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
    method_call(platform::rel(0x80B7_6AD0u32), platform::rel(0x80B5_E594u32), platform::rel(0x80B5_E538u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6AD0usize), platform::rel(0x80B5_E5B8u32));
    write_u32(platform::rel(0x80B7_6ADCusize), local_20);
    write_u32(platform::rel(0x80B7_6AE0usize), local_24);
    write_u32(platform::rel(0x80B7_6AE4usize), local_28);
    write_u32(platform::rel(0x80B7_6AE8usize), local_14);
    write_u32(platform::rel(0x80B7_6AECusize), local_18);
    write_u32(platform::rel(0x80B7_6AF0usize), local_1c);
    write_u32(platform::rel(0x80B7_6AF4usize), global_19);
    write_u32(platform::rel(0x80B7_6AF8usize), local_c);
    write_u32(platform::rel(0x80B7_6AFCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_6AD0u32), platform::rel(0x80AD_B3D0u32), platform::rel(0x80B7_6AC0u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADB430` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80adb430(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADB4C0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80adb4c0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80ADB5A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80adb5a0() -> u32 {
    1
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADB5B0` (`d_enemiesNP`), 160 bytes.
pub unsafe fn step_through_802dca98_80adb5b0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3 != 0 {
            if arg3.wrapping_add(0x648) != 0 {
                call4(0x802D_CA98, arg3.wrapping_add(0x664), platform::rel(0x80AD_51C0u32), 0x2290, 2);
                call2(0x8006_9060, arg3.wrapping_add(0x648), 0xFFFF_FFFF);
            }
            call2(0x8007_F810, arg3.wrapping_add(0x548), 0xFFFF_FFFF);
            call2(0x8009_5130, arg3, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADB840` (`d_enemiesNP`), 172 bytes.
pub unsafe fn step_through_80adb720_80adb840(this: usize) -> u32 {
    let field_5a4 = u32::from(read_u8(this + 0x5A4));
    if field_5a4 == 0 {
        let field_4 = read_u32(this + 4);
        if (field_4 >> 20) & 1 != 0 {
            let field_358 = read_u32(this + 0x358);
            let pointer = read_u32(0x8042_A078) as usize;
            let field_35c = read_u32(this + 0x35C);
            let field_0 = read_u32(pointer);
            let field_4_2 = read_u32(pointer + 4);
            if (field_35c & field_4_2) | (field_358 & field_0) != 0 {
                call4(platform::rel(0x80AD_B720usize), this as u32, field_35c & field_4_2, field_358, field_35c);
                write_u8(this + 0x5A4, 1);
                let object_394 = read_u32(this + 0x394) as usize;
                let method_3 = read_u32(object_394 + 0x10) as usize;
                call1(method_3, (this + 0x394) as u32);
                return 1;
            }
            let object_60 = read_u32(this + 0x60) as usize;
            let method_2 = read_u32(object_60 + 0xD4) as usize;
            call4(method_2, this as u32, platform::rel(0x80B7_6B68u32), field_358, field_35c);
        } else {
            call1(platform::rel(0x80AD_B720usize), this as u32);
        }
        write_u8(this + 0x5A4, 1);
    }
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394_2 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADB8F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adb8f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADB900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adb900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADB910` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adb910() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADB920` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adb920() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADB930` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adb930() {
}

/// Stores 3 fields, starting at `+0x524`.
///
/// # Original (untabled)
/// - Address: `0x80ADBA30` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_524_80adba30(this: usize) -> f32 {
    let field_4 = read_u32(this + 4);
    let field_7fd0d3b8 = read_f32(((field_4.rotate_left(2) & 0xC).wrapping_sub(0x7FD0_D3B8)) as usize);
    let global = read_f32(platform::rel(0x80B3_0A80usize));
    write_f32(this + 0x524, global);
    if (field_4 >> 16) & 3 != 1 {
        if (field_4 >> 16) & 3 != 3 {
            write_f32(this + 0x528, field_7fd0d3b8);
            return field_7fd0d3b8;
        }
    }
    write_f32(this + 0x528, -field_7fd0d3b8);
    -field_7fd0d3b8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADBA70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adba70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADBB10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adbb10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADBB20` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adbb20() {
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADBBB0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_8015f9f0_80adbbb0(arg3: u32, arg4: u32) {
    if arg3 != 0 {
        if arg3.wrapping_add(0x52C) != 0 {
            if arg3.wrapping_add(0x52C) != 0 {
                if arg3.wrapping_add(0x52C) != 0 {
                    if arg3.wrapping_add(0x544) != 0 {
                        call2(0x8015_F9F0, arg3.wrapping_add(0x544), 0);
                    }
                }
            }
        }
        call2(0x8009_5130, arg3, 0);
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, arg3);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADBC30` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80adbc30() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_EC38usize));
    let global_2 = read_u32(platform::rel(0x80B5_EC3Cusize));
    let global_3 = read_u32(platform::rel(0x80B5_EC40usize));
    let global_4 = read_u32(platform::rel(0x80B5_EC44usize));
    let global_5 = read_u32(platform::rel(0x80B5_EC48usize));
    let global_6 = read_u32(platform::rel(0x80B5_EC4Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_EC50usize));
    let global_8 = read_u32(platform::rel(0x80B5_EC54usize));
    let global_9 = read_u32(platform::rel(0x80B5_EC58usize));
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
    method_call(platform::rel(0x80B7_6B28u32), platform::rel(0x80B5_ECC8u32), platform::rel(0x80B5_EC50u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_6B28usize), platform::rel(0x80B5_ED68u32));
    write_u32(platform::rel(0x80B7_6B34usize), local_8c);
    write_u32(platform::rel(0x80B7_6B38usize), local_90);
    write_u32(platform::rel(0x80B7_6B3Cusize), local_94);
    write_u32(platform::rel(0x80B7_6B40usize), local_80);
    write_u32(platform::rel(0x80B7_6B44usize), local_84);
    write_u32(platform::rel(0x80B7_6B48usize), local_88);
    write_u32(platform::rel(0x80B7_6B4Cusize), local_74);
    write_u32(platform::rel(0x80B7_6B50usize), local_78);
    write_u32(platform::rel(0x80B7_6B54usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6B28u32), platform::rel(0x80AD_BF70u32), platform::rel(0x80B7_6B18u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_EC5Cusize));
    let global_11 = read_u32(platform::rel(0x80B5_EC60usize));
    let global_12 = read_u32(platform::rel(0x80B5_EC64usize));
    let global_13 = read_u32(platform::rel(0x80B5_EC68usize));
    let global_14 = read_u32(platform::rel(0x80B5_EC6Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_EC70usize));
    let global_16 = read_u32(platform::rel(0x80B5_EC74usize));
    let global_17 = read_u32(platform::rel(0x80B5_EC78usize));
    let global_18 = read_u32(platform::rel(0x80B5_EC7Cusize));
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
    method_call(platform::rel(0x80B7_6B68u32), platform::rel(0x80B5_ECECu32), platform::rel(0x80B5_EC74u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_6B68usize), platform::rel(0x80B5_ED68u32));
    write_u32(platform::rel(0x80B7_6B74usize), local_68);
    write_u32(platform::rel(0x80B7_6B78usize), local_6c);
    write_u32(platform::rel(0x80B7_6B7Cusize), local_70);
    write_u32(platform::rel(0x80B7_6B80usize), local_5c);
    write_u32(platform::rel(0x80B7_6B84usize), local_60);
    write_u32(platform::rel(0x80B7_6B88usize), local_64);
    write_u32(platform::rel(0x80B7_6B8Cusize), local_50);
    write_u32(platform::rel(0x80B7_6B90usize), local_54);
    write_u32(platform::rel(0x80B7_6B94usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6B68u32), platform::rel(0x80AD_BF70u32), platform::rel(0x80B7_6B58u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_EC80usize));
    let global_20 = read_u32(platform::rel(0x80B5_EC84usize));
    let global_21 = read_u32(platform::rel(0x80B5_EC88usize));
    let global_22 = read_u32(platform::rel(0x80B5_EC8Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_EC90usize));
    let global_24 = read_u32(platform::rel(0x80B5_EC94usize));
    let global_25 = read_u32(platform::rel(0x80B5_EC98usize));
    let global_26 = read_u32(platform::rel(0x80B5_EC9Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_ECA0usize));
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
    method_call(platform::rel(0x80B7_6BA8u32), platform::rel(0x80B5_ED10u32), platform::rel(0x80B5_EC98u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6BA8usize), platform::rel(0x80B5_ED68u32));
    write_u32(platform::rel(0x80B7_6BB4usize), local_44);
    write_u32(platform::rel(0x80B7_6BB8usize), local_48);
    write_u32(platform::rel(0x80B7_6BBCusize), local_4c);
    write_u32(platform::rel(0x80B7_6BC0usize), local_38);
    write_u32(platform::rel(0x80B7_6BC4usize), local_3c);
    write_u32(platform::rel(0x80B7_6BC8usize), local_40);
    write_u32(platform::rel(0x80B7_6BCCusize), local_2c);
    write_u32(platform::rel(0x80B7_6BD0usize), local_30);
    write_u32(platform::rel(0x80B7_6BD4usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6BA8u32), platform::rel(0x80AD_BF70u32), platform::rel(0x80B7_6B98u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_ECA4usize));
    let global_29 = read_u32(platform::rel(0x80B5_ECA8usize));
    let global_30 = read_u32(platform::rel(0x80B5_ECACusize));
    let global_31 = read_u32(platform::rel(0x80B5_ECB0usize));
    let global_32 = read_u32(platform::rel(0x80B5_ECB4usize));
    let global_33 = read_u32(platform::rel(0x80B5_ECB8usize));
    let global_34 = read_u32(platform::rel(0x80B5_ECBCusize));
    let global_35 = read_u32(platform::rel(0x80B5_ECC0usize));
    let global_36 = read_u32(platform::rel(0x80B5_ECC4usize));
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
    method_call(platform::rel(0x80B7_6BE8u32), platform::rel(0x80B5_ED40u32), platform::rel(0x80B5_ECBCu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6BE8usize), platform::rel(0x80B5_ED68u32));
    write_u32(platform::rel(0x80B7_6BF4usize), local_20);
    write_u32(platform::rel(0x80B7_6BF8usize), local_24);
    write_u32(platform::rel(0x80B7_6BFCusize), local_28);
    write_u32(platform::rel(0x80B7_6C00usize), local_14);
    write_u32(platform::rel(0x80B7_6C04usize), local_18);
    write_u32(platform::rel(0x80B7_6C08usize), local_1c);
    write_u32(platform::rel(0x80B7_6C0Cusize), global_28);
    write_u32(platform::rel(0x80B7_6C10usize), local_c);
    write_u32(platform::rel(0x80B7_6C14usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_6BE8u32), platform::rel(0x80AD_BF70u32), platform::rel(0x80B7_6BD8u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADBFD0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80adbfd0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADC060` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80adc060(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADC230` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80adc230(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B5_EDC0u32), platform::rel(0x80B5_EDACu32), global);
    write_u32(this + 0x760, result);
    let result_2 = call2(0x8023_9E30, (this + 0x760) as u32, platform::rel(0x80B5_EDC8u32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x764) as u32, (stack + 8) as u32, (this + 0x528) as u32, 0x20, 1, 0);
    call1(0x8006_4BD0, (this + 0x764) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x760) as u32, platform::rel(0x80B5_EDD4u32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x7A4) as u32, (stack + 4) as u32, stack as u32, (this + 0x528) as u32, 0);
    result_6
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80ADC2F0` (`d_enemiesNP`), 252 bytes.
pub unsafe fn call_slot_d4_80adc2f0(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9E00) as usize;
    let global = read_f32(platform::rel(0x80B3_0A9Cusize));
    let field_3c = read_f32(pointer + 0x3C);
    let field_ac = read_f32(this + 0xAC);
    let field_b4 = read_f32(this + 0xB4);
    let global_2 = read_f32(platform::rel(0x80B3_0AA0usize));
    write_f32(this + 0xB0, fadds(f64::from(global), f64::from(field_3c)));
    let field_104 = read_u16(this + 0x104) as i16 as u32;
    write_f32(this + 0x824, field_ac);
    write_f32(this + 0x828, fadds(f64::from(global), f64::from(field_3c)));
    write_f32(this + 0x82C, field_b4);
    write_u16(this + 0x7E4, 0x1000);
    write_f32(this + 0x814, global_2);
    write_u16(this + 0x7EC, field_104 as u16);
    let field_104_2 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7EE, field_104_2 as u16);
    let field_104_3 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7F0, field_104_3 as u16);
    let field_104_4 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7F2, field_104_4 as u16);
    let field_104_5 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7F4, field_104_5 as u16);
    let field_104_6 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7F6, field_104_6 as u16);
    let field_104_7 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7F8, field_104_7 as u16);
    let field_104_8 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7FA, field_104_8 as u16);
    let field_104_9 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7FC, field_104_9 as u16);
    let field_104_10 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x7FE, field_104_10 as u16);
    let field_104_11 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x800, field_104_11 as u16);
    let field_104_12 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x802, field_104_12 as u16);
    let field_104_13 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x804, field_104_13 as u16);
    let field_104_14 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x806, field_104_14 as u16);
    let field_104_15 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x808, field_104_15 as u16);
    let field_104_16 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x80A, field_104_16 as u16);
    let field_104_17 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x80C, field_104_17 as u16);
    let field_104_18 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x80E, field_104_18 as u16);
    let field_104_19 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x810, field_104_19 as u16);
    let field_104_20 = read_u16(this + 0x104) as i16 as u32;
    write_u16(this + 0x812, field_104_20 as u16);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, u32, u32, u32, u32, f32, f32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x80B7_6C28u32), platform::rel(0x80B3_0000u32), 0x1000, pointer as u32, field_b4, field_ac, fadds(f64::from(global), f64::from(field_3c)));
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADC3F0` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_80a26740_80adc3f0(this: usize) -> u32 {
    call1(platform::rel(0x80A2_6740usize), this as u32);
    let field_7dc = read_u32(this + 0x7DC);
    if field_7dc != 0 {
        let object_764 = read_u32(this + 0x764) as usize;
        let method = read_u32(object_764 + 0x14) as usize;
        call1(method, (this + 0x764) as u32);
    }
    1
}

/// Calls `0x80A27AE0`.
///
/// # Original (untabled)
/// - Address: `0x80ADC5B0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn call_80a27ae0_80adc5b0(this: usize) -> u32 {
    write_u32(this + 0x7DC, 0);
    call1(platform::rel(0x80A2_7AE0usize), this as u32);
    1
}

/// Calls `0x80A27C10`.
///
/// # Original (untabled)
/// - Address: `0x80ADC5E0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a27c10_80adc5e0(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_7C10usize), arg3);
    result
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80ADC9E0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_102_80adc9e0(this: usize) {
    write_u16(this + 0x102, 0);
    write_u16(this + 0x104, 0);
    write_u32(this + 0x7DC, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADCBB0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adcbb0() {
}

/// Writes fixed values, starting at `+0x7DC`.
///
/// # Original (untabled)
/// - Address: `0x80ADCD30` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_7dc_80adcd30(this: usize) {
    write_u32(this + 0x7DC, 0);
}

/// Calls `0x80A28860`.
///
/// # Original (untabled)
/// - Address: `0x80ADCD40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_80a28860_80adcd40(arg3: u32) -> u32 {
    let result = call1(platform::rel(0x80A2_8860usize), arg3);
    result
}

/// Writes fixed values, starting at `+0x7DC`.
///
/// # Original (untabled)
/// - Address: `0x80ADCD50` (`d_enemiesNP`), 12 bytes.
pub unsafe fn reset_7dc_80adcd50(this: usize) {
    write_u32(this + 0x7DC, 0);
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADCD60` (`d_enemiesNP`), 244 bytes.
pub unsafe fn step_through_80168d80_80adcd60(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x7A4) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x7A4) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x764) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if ((this + 0x638) as u32) != 0 {
                write_u32(this + 0x638, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x638) as u32, 0x8032_9958);
                if ((this + 0x638) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x638) as u32, 0);
                }
            }
            call2(0x8016_5E70, (this + 0x5C0) as u32, 0xFFFF_FFFF);
            if ((this + 0x588) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x588) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x548) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x528) as u32, 0xFFFF_FFFF);
            if (this as u32) != 0 {
                call2(0x8009_5130, this as u32, 0);
            }
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADCE60` (`d_enemiesNP`), 636 bytes.
pub unsafe fn step_through_8015f7c0_80adce60() -> u32 {
    // The original's frame of 0x90 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 34]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_F0C0usize));
    let global_2 = read_u32(platform::rel(0x80B5_F0C4usize));
    let global_3 = read_u32(platform::rel(0x80B5_F0C8usize));
    let global_4 = read_u32(platform::rel(0x80B5_F0CCusize));
    let global_5 = read_u32(platform::rel(0x80B5_F0D0usize));
    let global_6 = read_u32(platform::rel(0x80B5_F0D4usize));
    let global_7 = read_u32(platform::rel(0x80B5_F0D8usize));
    let global_8 = read_u32(platform::rel(0x80B5_F0DCusize));
    let global_9 = read_u32(platform::rel(0x80B5_F0E0usize));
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
    method_call(platform::rel(0x80B7_6C28u32), platform::rel(0x80B5_F12Cu32), platform::rel(0x80B5_F0D8u32), global_8, global_7, global_6, global_5, global_4);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_6C28usize), platform::rel(0x80B5_F194u32));
    write_u32(platform::rel(0x80B7_6C34usize), local_68);
    write_u32(platform::rel(0x80B7_6C38usize), local_6c);
    write_u32(platform::rel(0x80B7_6C3Cusize), local_70);
    write_u32(platform::rel(0x80B7_6C40usize), local_5c);
    write_u32(platform::rel(0x80B7_6C44usize), local_60);
    write_u32(platform::rel(0x80B7_6C48usize), local_64);
    write_u32(platform::rel(0x80B7_6C4Cusize), local_50);
    write_u32(platform::rel(0x80B7_6C50usize), local_54);
    write_u32(platform::rel(0x80B7_6C54usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6C28u32), platform::rel(0x80AD_D0E0u32), platform::rel(0x80B7_6C18u32), local_54, local_50, local_64, local_60, local_5c);
    let global_10 = read_u32(platform::rel(0x80B5_F0E4usize));
    let global_11 = read_u32(platform::rel(0x80B5_F0E8usize));
    let global_12 = read_u32(platform::rel(0x80B5_F0ECusize));
    let global_13 = read_u32(platform::rel(0x80B5_F0F0usize));
    let global_14 = read_u32(platform::rel(0x80B5_F0F4usize));
    let global_15 = read_u32(platform::rel(0x80B5_F0F8usize));
    let global_16 = read_u32(platform::rel(0x80B5_F0FCusize));
    let global_17 = read_u32(platform::rel(0x80B5_F100usize));
    let global_18 = read_u32(platform::rel(0x80B5_F104usize));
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
    method_call(platform::rel(0x80B7_6C68u32), platform::rel(0x80B5_F14Cu32), platform::rel(0x80B5_F0FCu32), global_17, global_16, global_15, global_14, global_13);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6C68usize), platform::rel(0x80B5_F194u32));
    write_u32(platform::rel(0x80B7_6C74usize), local_44);
    write_u32(platform::rel(0x80B7_6C78usize), local_48);
    write_u32(platform::rel(0x80B7_6C7Cusize), local_4c);
    write_u32(platform::rel(0x80B7_6C80usize), local_38);
    write_u32(platform::rel(0x80B7_6C84usize), local_3c);
    write_u32(platform::rel(0x80B7_6C88usize), local_40);
    write_u32(platform::rel(0x80B7_6C8Cusize), local_2c);
    write_u32(platform::rel(0x80B7_6C90usize), local_30);
    write_u32(platform::rel(0x80B7_6C94usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6C68u32), platform::rel(0x80AD_D0E0u32), platform::rel(0x80B7_6C58u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_19 = read_u32(platform::rel(0x80B5_F108usize));
    let global_20 = read_u32(platform::rel(0x80B5_F10Cusize));
    let global_21 = read_u32(platform::rel(0x80B5_F110usize));
    let global_22 = read_u32(platform::rel(0x80B5_F114usize));
    let global_23 = read_u32(platform::rel(0x80B5_F118usize));
    let global_24 = read_u32(platform::rel(0x80B5_F11Cusize));
    let global_25 = read_u32(platform::rel(0x80B5_F120usize));
    let global_26 = read_u32(platform::rel(0x80B5_F124usize));
    let global_27 = read_u32(platform::rel(0x80B5_F128usize));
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
    method_call(platform::rel(0x80B7_6CA8u32), platform::rel(0x80B5_F170u32), platform::rel(0x80B5_F120u32), global_26, global_25, global_24, global_23, global_22);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6CA8usize), platform::rel(0x80B5_F194u32));
    write_u32(platform::rel(0x80B7_6CB4usize), local_20);
    write_u32(platform::rel(0x80B7_6CB8usize), local_24);
    write_u32(platform::rel(0x80B7_6CBCusize), local_28);
    write_u32(platform::rel(0x80B7_6CC0usize), local_14);
    write_u32(platform::rel(0x80B7_6CC4usize), local_18);
    write_u32(platform::rel(0x80B7_6CC8usize), local_1c);
    write_u32(platform::rel(0x80B7_6CCCusize), global_19);
    write_u32(platform::rel(0x80B7_6CD0usize), local_c);
    write_u32(platform::rel(0x80B7_6CD4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_6 = method_call(platform::rel(0x80B7_6CA8u32), platform::rel(0x80AD_D0E0u32), platform::rel(0x80B7_6C98u32), local_c, global_19, local_1c, local_18, local_14);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADD140` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80add140(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADD1D0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80add1d0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADD690` (`d_enemiesNP`), 104 bytes.
pub unsafe fn step_through_8007fda0_80add690(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(0x8007_FDA0, (this + 0x790) as u32);
    call1(platform::rel(0x80AD_D930usize), this as u32);
    let field_4 = read_u32(this + 4);
    if (field_4 >> 28) & 1 == 0 {
        call2(0x8006_4F50, this as u32, 0);
    }
    1
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADD700` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_virtual_80add700(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, 0x8035_2A34);
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, 0x8035_2A74);
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_6, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_5 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_5, result_5, platform::rel(0x80B7_6DA8u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let object_6b8 = read_u32(this + 0x6B8) as usize;
                let method_7 = read_u32(object_6b8 + 0x14) as usize;
                call1(method_7, (this + 0x6B8) as u32);
                return 1;
            }
        }
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADD800` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80add800() {
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADD810` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80162d00_80add810(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, 0x8035_2A34);
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, 0x8035_2A74);
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x28) as usize;
            let result_5 = call1(method_6, (this + 0x394) as u32);
            let vtable_3 = read_u32(result_5 as usize) as usize;
            let method_5 = read_u32(vtable_3 + 0x14) as usize;
            let result_6 = call2(method_5, result_5, platform::rel(0x80B7_6DA8u32));
            if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
                let field_874 = read_u32(this + 0x874);
                if field_874 != 0 {
                    let result_7 = call1(0x8016_2D00, field_874);
                    if result_7 != 0 {
                        call1(0x8016_2510, result_7);
                    }
                }
                call1(0x8007_F950, (this + 0x790) as u32);
                return 1;
            }
        }
    }
    let field_784 = read_u32(this + 0x784);
    if field_784 != 0 {
        let result_10 = call2(0x8007_8520, field_784, 0);
        call2(0x8001_4860, result_10, (this + 0x760) as u32);
    }
    let field_874_2 = read_u32(this + 0x874);
    if field_874_2 != 0 {
        let result_12 = call1(0x8016_2D00, field_874_2);
        if result_12 != 0 {
            call1(0x8016_2510, result_12);
        }
    }
    call1(0x8007_F950, (this + 0x790) as u32);
    1
}

/// Stores 3 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80ADE2C0` (`d_enemiesNP`), 44 bytes.
pub unsafe fn copy_into_e8_80ade2c0(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_0B38usize));
    let field_7f4cf518 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0AE8u32))) as usize);
    write_f32(this + 0xE8, field_7f4cf518);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    field_7f4cf518
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE2F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade2f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE380` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade380() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE390` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade390() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE430` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE440` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade440() {
}

/// Stores 9 fields, starting at `+0x770`.
///
/// # Original (untabled)
/// - Address: `0x80ADE4A0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn copy_into_770_80ade4a0(this: usize) -> f32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0B44usize));
    let field_b0 = read_f32(this + 0xB0);
    let global_2 = read_f32(0x8042_BB0C);
    let global_3 = read_f32(platform::rel(0x80B3_0B58usize));
    let global_4 = read_f32(0x8042_BB08);
    let global_5 = read_f32(platform::rel(0x80B3_0B38usize));
    let global_6 = read_f32(platform::rel(0x80B3_0B5Cusize));
    write_f32(stack, global_2);
    write_f32(this + 0x770, -(fadds(f64::from(global), f64::from(field_b0))));
    write_f32(stack + 4, global_2);
    write_f32(stack + 8, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(stack + 0xC, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(this + 0x320, global_5);
    write_f32(this + 0x324, global_5);
    write_f32(this + 0x318, global_6);
    write_f32(this + 0x31C, global_6);
    write_f32(this + 0x338, global_2);
    write_f32(this + 0x33C, global_2);
    write_f32(this + 0x340, fadds(f64::from(global_3), f64::from(global_4)));
    write_f32(this + 0x344, fadds(f64::from(global_3), f64::from(global_4)));
    global_5
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE520` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade520() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADE530` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ade530() {
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADE540` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_8007f810_80ade540(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        call2(0x8007_F810, (this + 0x790) as u32, 0xFFFF_FFFF);
        if ((this + 0x784) as u32) != 0 {
            let field_784 = read_u32(this + 0x784);
            if field_784 != 0 {
                let chosen: u32;
                if field_784.wrapping_add(0x64) != 0 {
                    chosen = field_784;
                } else {
                    chosen = field_784.wrapping_add(0x64);
                }
                call3(0x8016_1800, field_784.wrapping_add(0x64), (this + 0x784) as u32, chosen);
            }
        }
        call2(0x8001_45F0, (this + 0x760) as u32, 0xFFFF_FFFF);
        call2(0x8016_6A70, (this + 0x734) as u32, 0xFFFF_FFFF);
        if ((this + 0x6F8) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x6F8) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x6B8) as u32, 0xFFFF_FFFF);
        call2(0x8006_9060, (this + 0x698) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            call2(0x8007_F810, (this + 0x534) as u32, 0xFFFF_FFFF);
            call2(0x8009_5130, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 8 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADE630` (`d_enemiesNP`), 824 bytes.
pub unsafe fn step_through_8015f7c0_80ade630() -> u32 {
    // The original's frame of 0xb0 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 42]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_F528usize));
    let global_2 = read_u32(platform::rel(0x80B5_F52Cusize));
    let global_3 = read_u32(platform::rel(0x80B5_F530usize));
    let global_4 = read_u32(platform::rel(0x80B5_F534usize));
    let global_5 = read_u32(platform::rel(0x80B5_F538usize));
    let global_6 = read_u32(platform::rel(0x80B5_F53Cusize));
    let global_7 = read_u32(platform::rel(0x80B5_F540usize));
    let global_8 = read_u32(platform::rel(0x80B5_F544usize));
    let global_9 = read_u32(platform::rel(0x80B5_F548usize));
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
    method_call(platform::rel(0x80B7_6CE8u32), platform::rel(0x80B5_F5B8u32), platform::rel(0x80B5_F540u32), global_8, global_7, global_6, global_5, global_4);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_6CE8usize), platform::rel(0x80B5_F644u32));
    write_u32(platform::rel(0x80B7_6CF4usize), local_8c);
    write_u32(platform::rel(0x80B7_6CF8usize), local_90);
    write_u32(platform::rel(0x80B7_6CFCusize), local_94);
    write_u32(platform::rel(0x80B7_6D00usize), local_80);
    write_u32(platform::rel(0x80B7_6D04usize), local_84);
    write_u32(platform::rel(0x80B7_6D08usize), local_88);
    write_u32(platform::rel(0x80B7_6D0Cusize), local_74);
    write_u32(platform::rel(0x80B7_6D10usize), local_78);
    write_u32(platform::rel(0x80B7_6D14usize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6CE8u32), platform::rel(0x80AD_E970u32), platform::rel(0x80B7_6CD8u32), local_78, local_74, local_88, local_84, local_80);
    let global_10 = read_u32(platform::rel(0x80B5_F54Cusize));
    let global_11 = read_u32(platform::rel(0x80B5_F550usize));
    let global_12 = read_u32(platform::rel(0x80B5_F554usize));
    let global_13 = read_u32(platform::rel(0x80B5_F558usize));
    let global_14 = read_u32(platform::rel(0x80B5_F55Cusize));
    let global_15 = read_u32(platform::rel(0x80B5_F560usize));
    let global_16 = read_u32(platform::rel(0x80B5_F564usize));
    let global_17 = read_u32(platform::rel(0x80B5_F568usize));
    let global_18 = read_u32(platform::rel(0x80B5_F56Cusize));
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
    method_call(platform::rel(0x80B7_6D28u32), platform::rel(0x80B5_F5DCu32), platform::rel(0x80B5_F564u32), global_17, global_16, global_15, global_14, global_13);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_6D28usize), platform::rel(0x80B5_F644u32));
    write_u32(platform::rel(0x80B7_6D34usize), local_68);
    write_u32(platform::rel(0x80B7_6D38usize), local_6c);
    write_u32(platform::rel(0x80B7_6D3Cusize), local_70);
    write_u32(platform::rel(0x80B7_6D40usize), local_5c);
    write_u32(platform::rel(0x80B7_6D44usize), local_60);
    write_u32(platform::rel(0x80B7_6D48usize), local_64);
    write_u32(platform::rel(0x80B7_6D4Cusize), local_50);
    write_u32(platform::rel(0x80B7_6D50usize), local_54);
    write_u32(platform::rel(0x80B7_6D54usize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6D28u32), platform::rel(0x80AD_E970u32), platform::rel(0x80B7_6D18u32), local_54, local_50, local_64, local_60, local_5c);
    let global_19 = read_u32(platform::rel(0x80B5_F570usize));
    let global_20 = read_u32(platform::rel(0x80B5_F574usize));
    let global_21 = read_u32(platform::rel(0x80B5_F578usize));
    let global_22 = read_u32(platform::rel(0x80B5_F57Cusize));
    let global_23 = read_u32(platform::rel(0x80B5_F580usize));
    let global_24 = read_u32(platform::rel(0x80B5_F584usize));
    let global_25 = read_u32(platform::rel(0x80B5_F588usize));
    let global_26 = read_u32(platform::rel(0x80B5_F58Cusize));
    let global_27 = read_u32(platform::rel(0x80B5_F590usize));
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
    method_call(platform::rel(0x80B7_6D68u32), platform::rel(0x80B5_F600u32), platform::rel(0x80B5_F588u32), global_26, global_25, global_24, global_23, global_22);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_6D68usize), platform::rel(0x80B5_F644u32));
    write_u32(platform::rel(0x80B7_6D74usize), local_44);
    write_u32(platform::rel(0x80B7_6D78usize), local_48);
    write_u32(platform::rel(0x80B7_6D7Cusize), local_4c);
    write_u32(platform::rel(0x80B7_6D80usize), local_38);
    write_u32(platform::rel(0x80B7_6D84usize), local_3c);
    write_u32(platform::rel(0x80B7_6D88usize), local_40);
    write_u32(platform::rel(0x80B7_6D8Cusize), local_2c);
    write_u32(platform::rel(0x80B7_6D90usize), local_30);
    write_u32(platform::rel(0x80B7_6D94usize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6D68u32), platform::rel(0x80AD_E970u32), platform::rel(0x80B7_6D58u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_28 = read_u32(platform::rel(0x80B5_F594usize));
    let global_29 = read_u32(platform::rel(0x80B5_F598usize));
    let global_30 = read_u32(platform::rel(0x80B5_F59Cusize));
    let global_31 = read_u32(platform::rel(0x80B5_F5A0usize));
    let global_32 = read_u32(platform::rel(0x80B5_F5A4usize));
    let global_33 = read_u32(platform::rel(0x80B5_F5A8usize));
    let global_34 = read_u32(platform::rel(0x80B5_F5ACusize));
    let global_35 = read_u32(platform::rel(0x80B5_F5B0usize));
    let global_36 = read_u32(platform::rel(0x80B5_F5B4usize));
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
    method_call(platform::rel(0x80B7_6DA8u32), platform::rel(0x80B5_F624u32), platform::rel(0x80B5_F5ACu32), global_35, global_34, global_33, global_32, global_31);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6DA8usize), platform::rel(0x80B5_F644u32));
    write_u32(platform::rel(0x80B7_6DB4usize), local_20);
    write_u32(platform::rel(0x80B7_6DB8usize), local_24);
    write_u32(platform::rel(0x80B7_6DBCusize), local_28);
    write_u32(platform::rel(0x80B7_6DC0usize), local_14);
    write_u32(platform::rel(0x80B7_6DC4usize), local_18);
    write_u32(platform::rel(0x80B7_6DC8usize), local_1c);
    write_u32(platform::rel(0x80B7_6DCCusize), global_28);
    write_u32(platform::rel(0x80B7_6DD0usize), local_c);
    write_u32(platform::rel(0x80B7_6DD4usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_8 = method_call(platform::rel(0x80B7_6DA8u32), platform::rel(0x80AD_E970u32), platform::rel(0x80B7_6D98u32), local_c, global_28, local_1c, local_18, local_14);
    result_8
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADE9D0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ade9d0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADEA60` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80adea60(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADED20` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80aded20(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B5_F694u32), platform::rel(0x80B5_F684u32), global);
    write_u32(this + 0x85C, result);
    let result_2 = call2(0x8023_9E30, (this + 0x85C) as u32, platform::rel(0x80B5_F694u32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0x860) as u32, (stack + 8) as u32, (this + 0x524) as u32, 0x20, 1, 0);
    call1(0x8006_4BD0, (this + 0x860) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0x85C) as u32, platform::rel(0x80B5_F69Cu32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0x8A0) as u32, (stack + 4) as u32, stack as u32, (this + 0x524) as u32, 0);
    result_6
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADF1E0` (`d_enemiesNP`), 424 bytes.
pub unsafe fn step_through_800b8700_80adf1e0(this: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8e0 = read_u32(this + 0x8E0);
    if field_8e0 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let global = read_f32(platform::rel(0x80B3_0BB0usize));
        let global_2 = read_f32(platform::rel(0x80B3_0BB4usize));
        let global_3 = read_f32(platform::rel(0x80B3_0BB8usize));
        write_f32(stack + 0xC, global);
        write_f32(stack + 0x10, global_2);
        write_f32(stack + 0x14, global_3);
        if field_348 == 1 {
            let field_b0 = read_f32(this + 0xB0);
            let global_4 = read_f32(platform::rel(0x80B3_0BBCusize));
            let global_5 = read_f32(platform::rel(0x80B3_0BC0usize));
            let field_ac = read_f32(this + 0xAC);
            let field_b4 = read_f32(this + 0xB4);
            write_f32(stack + 4, fsubs(f64::from(field_b0), f64::from(global_4)));
            write_f32(stack, fadds(f64::from(global_5), f64::from(field_ac)));
            write_f32(stack + 8, field_b4);
            write_u32(stack + 0x1C, 0);
            let local_8 = read_f32(stack);
            write_u32(stack + 0x20, 0);
            let local_c = read_f32(stack + 4);
            write_u32(stack + 0x24, 0);
            let local_10 = read_f32(stack + 8);
            write_u32(stack + 0x28, 0);
            let local_14 = read_f32(stack + 0xC);
            write_u32(stack + 0x2C, 0);
            let local_18 = read_f32(stack + 0x10);
            write_u32(stack + 0x30, 0);
            let local_1c = read_f32(stack + 0x14);
            write_u32(stack + 0x34, 0);
            let global_6 = read_f32(platform::rel(0x80B3_0BA4usize));
            write_u32(stack + 0x38, 0);
            write_u32(stack + 0x3C, 0);
            write_u32(stack + 0x40, 0);
            write_u32(stack + 0x44, 0);
            write_u32(stack + 0x48, 0);
            write_u32(stack + 0x4C, 0);
            write_u32(stack + 0x50, 0);
            write_u32(stack + 0x18, 0);
            write_f32(stack + 0x1C, local_8);
            write_f32(stack + 0x20, local_c);
            write_f32(stack + 0x24, local_10);
            write_f32(stack + 0x28, local_14);
            write_f32(stack + 0x2C, local_18);
            write_f32(stack + 0x30, local_1c);
            write_f32(stack + 0x34, global_6);
            write_f32(stack + 0x38, global_6);
            write_f32(stack + 0x3C, global_6);
            write_f32(stack + 0x40, global_6);
            write_f32(stack + 0x44, global_6);
            write_f32(stack + 0x48, global_6);
            write_f32(stack + 0x4C, global_6);
            write_f32(stack + 0x50, global_6);
            let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
            let result = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_0B60u32), local_10, local_c, local_8, local_1c, local_18, local_14);
            call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
            return result;
        }
        let field_b0_2 = read_f32(this + 0xB0);
        let global_7 = read_f32(platform::rel(0x80B3_0BBCusize));
        let field_ac_2 = read_f32(this + 0xAC);
        let global_8 = read_f32(platform::rel(0x80B3_0BC0usize));
        let field_b4_2 = read_f32(this + 0xB4);
        write_f32(stack + 4, fsubs(f64::from(field_b0_2), f64::from(global_7)));
        write_f32(stack, fsubs(f64::from(field_ac_2), f64::from(global_8)));
        write_f32(stack + 8, field_b4_2);
    } else {
        let field_b0_3 = read_f32(this + 0xB0);
        let global_9 = read_f32(platform::rel(0x80B3_0BBCusize));
        let global_10 = read_f32(platform::rel(0x80B3_0BB8usize));
        let field_b4_3 = read_f32(this + 0xB4);
        let field_ac_3 = read_f32(this + 0xAC);
        write_f32(stack + 0xC, global_10);
        write_f32(stack + 0x10, global_10);
        write_f32(stack + 0x14, global_10);
        write_f32(stack, field_ac_3);
        write_f32(stack + 4, fsubs(f64::from(field_b0_3), f64::from(global_9)));
        write_f32(stack + 8, field_b4_3);
    }
    write_u32(stack + 0x1C, 0);
    let local_8_2 = read_f32(stack);
    write_u32(stack + 0x20, 0);
    let local_c_2 = read_f32(stack + 4);
    write_u32(stack + 0x24, 0);
    let local_10_2 = read_f32(stack + 8);
    write_u32(stack + 0x28, 0);
    let local_14_2 = read_f32(stack + 0xC);
    write_u32(stack + 0x2C, 0);
    let local_18_2 = read_f32(stack + 0x10);
    write_u32(stack + 0x30, 0);
    let local_1c_2 = read_f32(stack + 0x14);
    write_u32(stack + 0x34, 0);
    let global_11 = read_f32(platform::rel(0x80B3_0BA4usize));
    write_u32(stack + 0x38, 0);
    write_u32(stack + 0x3C, 0);
    write_u32(stack + 0x40, 0);
    write_u32(stack + 0x44, 0);
    write_u32(stack + 0x48, 0);
    write_u32(stack + 0x4C, 0);
    write_u32(stack + 0x50, 0);
    write_u32(stack + 0x18, 0);
    write_f32(stack + 0x1C, local_8_2);
    write_f32(stack + 0x20, local_c_2);
    write_f32(stack + 0x24, local_10_2);
    write_f32(stack + 0x28, local_14_2);
    write_f32(stack + 0x2C, local_18_2);
    write_f32(stack + 0x30, local_1c_2);
    write_f32(stack + 0x34, global_11);
    write_f32(stack + 0x38, global_11);
    write_f32(stack + 0x3C, global_11);
    write_f32(stack + 0x40, global_11);
    write_f32(stack + 0x44, global_11);
    write_f32(stack + 0x48, global_11);
    write_f32(stack + 0x4C, global_11);
    write_f32(stack + 0x50, global_11);
    let method_call = platform::guest_fn!(0x800B_8700, fn(u32, u32, u32, u32, f32, f32, f32, f32, f32, f32) -> u32);
    let result_3 = method_call((this + 0x484) as u32, (stack + 0x18) as u32, 1, platform::rel(0x80B3_0B60u32), local_10_2, local_c_2, local_8_2, local_1c_2, local_18_2, local_14_2);
    call4(0x802D_CA98, (stack + 0x18) as u32, platform::rel(0x80A0_B5A0u32), 0x3C, 1);
    result_3
}

/// Stores 2 fields, starting at `+0xE8`.
///
/// # Original (untabled)
/// - Address: `0x80ADF390` (`d_enemiesNP`), 68 bytes.
pub unsafe fn copy_into_e8_80adf390(this: usize) {
    let field_8e0 = read_u32(this + 0x8E0);
    if field_8e0 != 0 {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_7f4cf470 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0B90u32))) as usize);
        write_f32(this + 0xE8, field_7f4cf470);
        return;
    }
    let field_348_2 = u32::from(read_u8(this + 0x348));
    let field_7f4cf468 = read_f32(((field_348_2 << 2).wrapping_add(platform::rel(0x80B3_0B98u32))) as usize);
    write_f32(this + 0xE8, field_7f4cf468);
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADF3E0` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_virtual_80adf3e0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x3C) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_6DE8u32));
    if result_2 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x3C) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_5 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_5, result_3, platform::rel(0x80B7_6E28u32));
        if result_4 == 0 {
            let object_394_3 = read_u32(this + 0x394) as usize;
            let method_6 = read_u32(object_394_3 + 0x34) as usize;
            let result_5 = call1(method_6, (this + 0x394) as u32);
            return result_5;
        }
    }
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    let result_6 = call2(method, this as u32, 0x8035_34EC);
    result_6
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADF610` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adf610() {
}

/// Stores 5 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80ADF800` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_348_80adf800(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(0x8042_B4CC);
    let global_2 = read_f32(0x8042_B4D0);
    let global_3 = read_f32(platform::rel(0x80B3_0BA4usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, -field_e8);
    write_f32(this + 0xF4, global);
    write_f32(this + 0xF8, global_2);
    write_f32(this + 0xFC, global_3);
    global_2
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80ADF840` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80adf840() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADF910` (`d_enemiesNP`), 92 bytes.
pub unsafe fn step_through_virtual_80adf910(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method_2 = read_u32(object_544 + 0x14) as usize;
    let result = call1(method_2, (this + 0x544) as u32);
    let field_8e0 = read_u32(this + 0x8E0);
    let chosen: u32;
    if field_8e0 != 0 {
        let object_860 = read_u32(this + 0x860) as usize;
        let method = read_u32(object_860 + 0x14) as usize;
        let result_2 = call1(method, (this + 0x860) as u32);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 12 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADF970` (`d_enemiesNP`), 288 bytes.
pub unsafe fn step_through_80168d80_80adf970(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x8A0) as u32) != 0 {
            call2(0x8016_8D80, (this + 0x8A0) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0x860) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if ((this + 0x720) as u32) != 0 {
                if ((this + 0x720) as u32) != 0 {
                    write_u32(this + 0x720, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x720) as u32, 0x8032_9958);
                    if ((this + 0x720) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x720) as u32, 0);
                    }
                }
            }
            if ((this + 0x5F8) as u32) != 0 {
                write_u32(this + 0x5F8, 0x8032_9958);
                call2(0x8016_D4B0, (this + 0x5F8) as u32, 0x8032_9958);
                if ((this + 0x5F8) as u32) != 0 {
                    call2(0x802D_7B20, (this + 0x5F8) as u32, 0);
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

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADFCB0` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80adfcb0(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80ADFD40` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80adfd40(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80ADFEB0` (`d_enemiesNP`), 212 bytes.
pub unsafe fn create_80adfeb0() -> u32 {
    let result = call1(0x8016_28C0, 0x838);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B5_FB48u32));
        call2(0x8006_9020, result.wrapping_add(0x528), platform::rel(0x80B5_FB48u32));
        write_u32(result.wrapping_add(0x544) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x548));
        call1(0x8016_8D10, result.wrapping_add(0x588));
        write_u32(result.wrapping_add(0x588) as usize, platform::rel(0x80B3_30E0u32));
        call2(0x800D_B450, result.wrapping_add(0x5C0), platform::rel(0x80B3_30E0u32));
        call1(0x800D_B450, result.wrapping_add(0x61C));
        call1(0x800D_B450, result.wrapping_add(0x678));
        call1(0x802D_7AA0, result.wrapping_add(0x6D4));
        write_u32(result.wrapping_add(0x6D4) as usize, 0x8032_9958);
        write_u32(result.wrapping_add(0x7E8) as usize, 0);
        write_u32(result.wrapping_add(0x7EC) as usize, 0);
        write_u8(result.wrapping_add(0x7F0) as usize, 0);
        write_u8(result.wrapping_add(0x7F1) as usize, 0);
        write_u32(result.wrapping_add(0x7F4) as usize, 0);
        write_u32(result.wrapping_add(0x7F8) as usize, 0);
    }
    result
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80ADFF90` (`d_enemiesNP`), 664 bytes.
pub unsafe fn step_through_80ae0560_80adff90(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let field_8 = u32::from(read_u16(this + 8));
    if field_8 == 0x21C {
        let global = read_f32(platform::rel(0x80B3_0CB0usize));
        let global_2 = read_f32(platform::rel(0x80B3_0CACusize));
        write_u32(this + 0x818, 0);
        write_f32(this + 0x80C, global_2);
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
    } else {
        let global_3 = read_f32(platform::rel(0x80B3_0CB8usize));
        let global_4 = read_f32(platform::rel(0x80B3_0CB4usize));
        write_u32(this + 0x818, 1);
        write_f32(this + 0x80C, global_4);
        write_f32(this + 0xDC, global_3);
        write_f32(this + 0xE0, global_3);
        write_f32(this + 0xE4, global_3);
    }
    let field_4 = read_u32(this + 4);
    let field_b0 = read_f32(this + 0xB0);
    write_u32(stack + 4, (field_4 >> 8) & 0xF);
    write_u32(stack, 0x4330_0000);
    let global_5 = f64::from_bits((u64::from(read_u32(platform::rel(0x80B3_0CE8usize))) << 32) | u64::from(read_u32(platform::rel(0x80B3_0CE8usize) + 4)));
    let local_8 = f64::from_bits((u64::from(read_u32(stack)) << 32) | u64::from(read_u32(stack + 4)));
    let global_6 = read_f32(platform::rel(0x80B3_0CBCusize));
    write_u8(this + 0x348, (field_4 & 0xF) as u8);
    write_u32(this + 0x810, (field_4 >> 4) & 0xF);
    write_f32(this + 0x808, field_b0);
    write_f32(this + 0x834, (f64::from(global_6) * f64::from(fsubs(local_8, global_5))) as f32);
    if (field_4 >> 4) & 0xF != 0 {
        write_f32(this + 0x834, -((f64::from(global_6) * f64::from(fsubs(local_8, global_5))) as f32));
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let global_7 = read_f32(platform::rel(0x80B3_0CC0usize));
    let field_834 = read_f32(this + 0x834);
    let field_7f4cf358 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_0CA8u32))) as usize) as i16 as u32;
    write_f32(this + 0xE8, field_834);
    write_f32(this + 0xEC, global_7);
    write_f32(this + 0xF0, global_7);
    write_u8(this + 0x36D, 0);
    write_u16(this + 0x102, field_7f4cf358 as u16);
    let method_call = platform::guest_fn!(platform::rel(0x80AE_0560usize), fn(u32, u32, u32, f32, f32, f32) -> u32);
    method_call(this as u32, platform::rel(0x80B3_0CA8u32), 0, field_834, global_5 as f32, field_b0);
    let field_818 = read_u32(this + 0x818);
    let global_8 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x60A, global_8 as u8);
    write_u8(this + 0x605, 3);
    if field_818 == 0 {
        let global_9 = read_f32(platform::rel(0x80B3_0CC8usize));
        let global_10 = read_f32(platform::rel(0x80B3_0CC4usize));
        let global_11 = read_f32(platform::rel(0x80B3_0CCCusize));
        let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
        method_call((this + 0x5C0) as u32, this as u32, global_10, global_9, global_11, global_9);
        call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_0C3Cu32));
    } else {
        let field_348_2 = u32::from(read_u8(this + 0x348));
        if field_348_2 == 0 {
            let global_12 = read_f32(platform::rel(0x80B3_0CD0usize));
            let global_13 = read_f32(platform::rel(0x80B3_0CB4usize));
            let global_14 = read_f32(platform::rel(0x80B3_0CD4usize));
            let global_15 = read_f32(platform::rel(0x80B3_0CD8usize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x61C) as u32, this as u32, global_12, global_13, global_14, global_15);
            let global_16 = read_f32(platform::rel(0x80B3_0CDCusize));
            let global_17 = read_f32(platform::rel(0x80B3_0CD8usize));
            let global_18 = read_f32(platform::rel(0x80B3_0CE0usize));
            let global_19 = read_f32(platform::rel(0x80B3_0CB4usize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x678) as u32, this as u32, global_16, global_17, global_18, global_19);
            let global_20 = read_f32(platform::rel(0x80B3_0CD8usize));
            let global_21 = read_f32(platform::rel(0x80B3_0CD4usize));
            let global_22 = read_f32(platform::rel(0x80B3_0CDCusize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x5C0) as u32, this as u32, global_21, global_20, global_22, global_20);
            call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_0C60u32));
        } else {
            let global_23 = read_f32(platform::rel(0x80B3_0CE0usize));
            let global_24 = read_f32(platform::rel(0x80B3_0CB4usize));
            let global_25 = read_f32(platform::rel(0x80B3_0CDCusize));
            let global_26 = read_f32(platform::rel(0x80B3_0CD8usize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x61C) as u32, this as u32, global_23, global_24, global_25, global_26);
            let global_27 = read_f32(platform::rel(0x80B3_0CD4usize));
            let global_28 = read_f32(platform::rel(0x80B3_0CD8usize));
            let global_29 = read_f32(platform::rel(0x80B3_0CD0usize));
            let global_30 = read_f32(platform::rel(0x80B3_0CB4usize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x678) as u32, this as u32, global_27, global_28, global_29, global_30);
            let global_31 = read_f32(platform::rel(0x80B3_0CD8usize));
            let global_32 = read_f32(platform::rel(0x80B3_0CDCusize));
            let global_33 = read_f32(platform::rel(0x80B3_0CD4usize));
            let method_call = platform::guest_fn!(0x800D_B530, fn(u32, u32, f32, f32, f32, f32) -> u32);
            method_call((this + 0x5C0) as u32, this as u32, global_32, global_31, global_33, global_31);
            call3(0x8008_C3E0, (this + 0x148) as u32, this as u32, platform::rel(0x80B3_0C84u32));
        }
        let global_34 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x666, global_34 as u8);
        write_u8(this + 0x661, 3);
        let global_35 = u32::from(read_u8(0x8042_9D28));
        write_u8(this + 0x6C2, global_35 as u8);
        write_u8(this + 0x6BD, 3);
        call2(0x800D_AE80, (this + 0x678) as u32, 3);
        call1(0x800D_AE80, (this + 0x61C) as u32);
    }
    call1(0x800D_AE80, (this + 0x5C0) as u32);
    call1(0x8008_C330, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_6E68u32));
    1
}

/// Runs 14 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE0230` (`d_enemiesNP`), 328 bytes.
pub unsafe fn step_through_80ae0a20_80ae0230(this: usize) -> u32 {
    let pointer = read_u32(0x8042_9DD0) as usize;
    let pointer_2 = read_u32(0x8042_9E00) as usize;
    let field_900c6 = u32::from(read_u8(pointer + 0x0009_00C6));
    if field_900c6 != 0 {
        let field_38 = read_f32(pointer_2 + 0x38);
        let global = read_f32(platform::rel(0x80B3_0CB4usize));
        let field_ac = read_f32(this + 0xAC);
        if !(field_ac < fsubs(f64::from(field_38), f64::from(global))) {
            let field_814 = read_u32(this + 0x814);
            if field_814 != 0 {
                write_u32(this + 0x814, field_814.wrapping_sub(1));
            }
            let field_348 = u32::from(read_u8(this + 0x348));
            let chosen: u32;
            if field_348 != 0 {
                let field_7f4cf358 = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0CA8u32))) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7f4cf358.wrapping_add(0x744) as u16);
                chosen = field_7f4cf358;
            } else {
                let field_7f4cf358_2 = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0CA8u32))) as usize) as i16 as u32;
                write_u16(this + 0x102, field_7f4cf358_2.wrapping_sub(0x744) as u16);
                chosen = field_7f4cf358_2;
            }
            let method_call = platform::guest_fn!(platform::rel(0x80AE_0A20usize), fn(u32, u32, u32, f32, f32) -> u32);
            method_call(this as u32, chosen, pointer_2 as u32, field_ac, field_38);
            let object_394 = read_u32(this + 0x394) as usize;
            let method_5 = read_u32(object_394 + 0x10) as usize;
            call1(method_5, (this + 0x394) as u32);
            let object_5c0 = read_u32(this + 0x5C0) as usize;
            let method_7 = read_u32(object_5c0 + 0xC) as usize;
            call1(method_7, (this + 0x5C0) as u32);
            let field_818 = read_u32(this + 0x818);
            if field_818 == 1 {
                let object_61c = read_u32(this + 0x61C) as usize;
                let method_3 = read_u32(object_61c + 0xC) as usize;
                call1(method_3, (this + 0x61C) as u32);
                let object_678 = read_u32(this + 0x678) as usize;
                let method_4 = read_u32(object_678 + 0xC) as usize;
                call1(method_4, (this + 0x678) as u32);
            }
            let result_6 = call2(0x8006_4F50, this as u32, 6);
            if result_6 != 0 {
                let field_390 = u32::from(read_u8(this + 0x390));
                call2(0x8006_4D10, this as u32, field_390);
            }
            return 1;
        }
    } else {
        let field_814_2 = read_u32(this + 0x814);
        if field_814_2 != 0 {
            write_u32(this + 0x814, field_814_2.wrapping_sub(1));
        }
        let field_348_2 = u32::from(read_u8(this + 0x348));
        let chosen_2: u32;
        if field_348_2 != 0 {
            let field_7f4cf358_3 = read_u16(((field_348_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0CA8u32))) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7f4cf358_3.wrapping_add(0x744) as u16);
            chosen_2 = field_7f4cf358_3;
        } else {
            let field_7f4cf358_4 = read_u16(((field_348_2.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0CA8u32))) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7f4cf358_4.wrapping_sub(0x744) as u16);
            chosen_2 = field_7f4cf358_4;
        }
        call3(platform::rel(0x80AE_0A20usize), this as u32, chosen_2, pointer_2 as u32);
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method = read_u32(object_394_2 + 0x10) as usize;
        call1(method, (this + 0x394) as u32);
        let object_5c0_2 = read_u32(this + 0x5C0) as usize;
        let method_2 = read_u32(object_5c0_2 + 0xC) as usize;
        call1(method_2, (this + 0x5C0) as u32);
        let field_818_2 = read_u32(this + 0x818);
        if field_818_2 == 1 {
            let object_61c_2 = read_u32(this + 0x61C) as usize;
            let method_6 = read_u32(object_61c_2 + 0xC) as usize;
            call1(method_6, (this + 0x61C) as u32);
            let object_678_2 = read_u32(this + 0x678) as usize;
            let method_8 = read_u32(object_678_2 + 0xC) as usize;
            call1(method_8, (this + 0x678) as u32);
        }
        let result_13 = call2(0x8006_4F50, this as u32, 6);
        if result_13 != 0 {
            let field_390_2 = u32::from(read_u8(this + 0x390));
            call2(0x8006_4D10, this as u32, field_390_2);
        }
    }
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE0510` (`d_enemiesNP`), 80 bytes.
pub unsafe fn step_through_800daed0_80ae0510(this: usize) -> u32 {
    call1(0x800D_AED0, (this + 0x5C0) as u32);
    let field_818 = read_u32(this + 0x818);
    if field_818 == 1 {
        call1(0x800D_AED0, (this + 0x61C) as u32);
        call1(0x800D_AED0, (this + 0x678) as u32);
    }
    1
}

/// Stores 2 fields, starting at `+0xF8`.
///
/// # Original (untabled)
/// - Address: `0x80AE1050` (`d_enemiesNP`), 20 bytes.
pub unsafe fn copy_into_f8_80ae1050(this: usize) {
    let global = read_f32(platform::rel(0x80B3_0CC0usize));
    write_f32(this + 0xF8, global);
    write_f32(this + 0x114, global);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE1070` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae1070() {
}

/// Calls `0x80097EA0`.
///
/// # Original (untabled)
/// - Address: `0x80AE1120` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097ea0_80ae1120(arg3: u32) -> u32 {
    call1(0x8009_7EA0, arg3);
    1
}

/// Calls `0x80097E50`.
///
/// # Original (untabled)
/// - Address: `0x80AE1150` (`d_enemiesNP`), 36 bytes.
pub unsafe fn forward_to_80097e50_80ae1150(arg3: u32) -> u32 {
    call1(0x8009_7E50, arg3);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE1180` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae1180() -> u32 {
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE1190` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae1190() {
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11A0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11a0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11B0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11b0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11c0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11D0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11d0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11E0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11e0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE11F0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae11f0() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE1200` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae1200() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE1210` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae1210() -> u32 {
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE1220` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae1220() -> u32 {
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE1230` (`d_enemiesNP`), 236 bytes.
pub unsafe fn step_through_8016d4b0_80ae1230(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0x6D4) as u32) != 0 {
            write_u32(this + 0x6D4, 0x8032_9958);
            call2(0x8016_D4B0, (this + 0x6D4) as u32, 0x8032_9958);
            if ((this + 0x6D4) as u32) != 0 {
                call2(0x802D_7B20, (this + 0x6D4) as u32, 0);
            }
        }
        if ((this + 0x678) as u32) != 0 {
            call2(0x800D_AE00, (this + 0x678) as u32, 0);
        }
        if ((this + 0x61C) as u32) != 0 {
            call2(0x800D_AE00, (this + 0x61C) as u32, 0);
        }
        if ((this + 0x5C0) as u32) != 0 {
            call2(0x800D_AE00, (this + 0x5C0) as u32, 0);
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

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE1320` (`d_enemiesNP`), 268 bytes.
pub unsafe fn step_through_8015f7c0_80ae1320() -> u32 {
    // The original's frame of 0x40 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 14]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B5_FDE0usize));
    let global_2 = read_u32(platform::rel(0x80B5_FDECusize));
    let global_3 = read_u32(platform::rel(0x80B5_FDE4usize));
    let global_4 = read_u32(platform::rel(0x80B5_FDE8usize));
    let global_5 = read_u32(platform::rel(0x80B5_FDF0usize));
    let global_6 = read_u32(platform::rel(0x80B5_FDF4usize));
    let global_7 = read_u32(platform::rel(0x80B5_FDF8usize));
    let global_8 = read_u32(platform::rel(0x80B5_FDFCusize));
    let global_9 = read_u32(platform::rel(0x80B5_FE00usize));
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
    method_call(platform::rel(0x80B7_6E68u32), platform::rel(0x80B5_FE04u32), platform::rel(0x80B5_FDF8u32), global_8, global_7, global_6, global_5, global_2);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_8 = read_u32(stack);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_6E68usize), platform::rel(0x80B5_FE20u32));
    write_u32(platform::rel(0x80B7_6E74usize), local_20);
    write_u32(platform::rel(0x80B7_6E78usize), local_24);
    write_u32(platform::rel(0x80B7_6E7Cusize), local_28);
    write_u32(platform::rel(0x80B7_6E80usize), local_14);
    write_u32(platform::rel(0x80B7_6E84usize), local_18);
    write_u32(platform::rel(0x80B7_6E88usize), local_1c);
    write_u32(platform::rel(0x80B7_6E8Cusize), local_8);
    write_u32(platform::rel(0x80B7_6E90usize), local_c);
    write_u32(platform::rel(0x80B7_6E94usize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_2 = method_call(platform::rel(0x80B7_6E68u32), platform::rel(0x80AE_1430u32), platform::rel(0x80B7_6E58u32), local_c, local_8, local_1c, local_18, local_14);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE1490` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ae1490(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AE1520` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ae1520(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE18F0` (`d_enemiesNP`), 192 bytes.
pub unsafe fn step_through_800df180_80ae18f0(this: usize) -> u32 {
    // The original's frame of 0x30 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 10]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_A038);
    let result = call4(0x800D_F180, global.wrapping_add(4), platform::rel(0x80B5_FE74u32), platform::rel(0x80B5_FE64u32), global);
    write_u32(this + 0xA18, result);
    let result_2 = call2(0x8023_9E30, (this + 0xA18) as u32, platform::rel(0x80B5_FE74u32));
    write_u32(stack + 8, result_2);
    call6(0x8016_9D90, (this + 0xA1C) as u32, (stack + 8) as u32, (this + 0x7DC) as u32, 0x20, 1, 0);
    call1(0x8006_4BD0, (this + 0xA1C) as u32);
    let result_5 = call2(0x8023_A0B0, (this + 0xA18) as u32, platform::rel(0x80B5_FE7Cu32));
    write_u32(stack, result_5);
    write_u32(stack + 4, result_2);
    let result_6 = call5(0x8016_50D0, (this + 0xA5C) as u32, (stack + 4) as u32, stack as u32, (this + 0x7DC) as u32, 0);
    result_6
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE1DC0` (`d_enemiesNP`), 220 bytes.
pub unsafe fn step_through_virtual_80ae1dc0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_6F50u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 != 0 {
        let object_60 = read_u32(this + 0x60) as usize;
        let method_2 = read_u32(object_60 + 0xD4) as usize;
        let result_3 = call2(method_2, this as u32, platform::rel(0x80B7_6F90u32));
        chosen = result_3;
    } else {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_4 = read_u32(object_394_2 + 0x28) as usize;
        let result_4 = call1(method_4, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_4 as usize) as usize;
        let method_6 = read_u32(vtable_2 + 0x14) as usize;
        let result_5 = call2(method_6, result_4, platform::rel(0x80B7_63B0u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_5) | result_5) >> 31 != 0 {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method_5 = read_u32(object_60_2 + 0xD4) as usize;
            let result_6 = call2(method_5, this as u32, platform::rel(0x80B7_63F0u32));
            chosen_2 = result_6;
        } else {
            chosen_2 = result_5;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls the virtual method in slot `+0xD4`.
///
/// # Original (untabled)
/// - Address: `0x80AE1EA0` (`d_enemiesNP`), 100 bytes.
pub unsafe fn call_slot_d4_80ae1ea0(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    let chosen: u32;
    if (field_77c as i32) >= (2u32 as i32) {
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_7f4cf7e4 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_081Cu32))) as usize) as i16 as u32;
        write_u16(this + 0x102, field_7f4cf7e4 as u16);
        let object_60 = read_u32(this + 0x60) as usize;
        let method = read_u32(object_60 + 0xD4) as usize;
        call3(method, this as u32, platform::rel(0x80B7_63B0u32), platform::rel(0x80B3_081Cu32));
        chosen = 1;
    } else {
        chosen = 0;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE1F10` (`d_enemiesNP`), 232 bytes.
pub unsafe fn step_through_80ad0900_80ae1f10(this: usize, arg4: usize, arg5: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x28) as usize;
    let result = call1(method, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_3, result, platform::rel(0x80B7_6ED0u32));
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_2, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method_4, result_3, platform::rel(0x80B7_6F10u32));
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            let result_5 = call3(platform::rel(0x80AD_0900usize), this as u32, arg4 as u32, arg5 as u32);
            return result_5;
        }
    }
    let field_a94 = u32::from(read_u8(this + 0xA94));
    write_u32(arg4, field_a94);
    let field_7f4cf298 = read_u16(((field_a94 << 1).wrapping_add(platform::rel(0x80B3_0D68u32))) as usize) as i16 as u32;
    write_u16(arg5, field_7f4cf298 as u16);
    platform::rel(0x80B3_0D68u32)
}

/// Calls `0x80AD0E40`.
///
/// # Original (untabled)
/// - Address: `0x80AE2170` (`d_enemiesNP`), 40 bytes.
pub unsafe fn call_80ad0e40_80ae2170(this: usize) -> u32 {
    let field_a9c = read_u32(this + 0xA9C);
    if (field_a9c as i32) < (2u32 as i32) {
        return this as u32;
    }
    let global = read_f32(platform::rel(0x80B3_0D9Cusize));
    let method_call = platform::guest_fn!(platform::rel(0x80AD_0E40usize), fn(u32, u32, u32, f32) -> u32);
    let result = method_call(this as u32, platform::rel(0x80B5_FE98u32), 0, global);
    result
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE21A0` (`d_enemiesNP`), 164 bytes.
pub unsafe fn step_through_virtual_80ae21a0(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    let chosen: u32;
    if field_77c == 0 {
        let global = read_f32(platform::rel(0x80B3_0D9Cusize));
        write_u8(this + 0x38D, 0xFF);
        write_f32(this + 0xE8, global);
        write_f32(this + 0xEC, global);
        write_f32(this + 0xF0, global);
        let object_60 = read_u32(this + 0x60) as usize;
        let method_3 = read_u32(object_60 + 0xD4) as usize;
        let result = call2(method_3, this as u32, 0x8035_39E4);
        chosen = result;
    } else {
        let object_394 = read_u32(this + 0x394) as usize;
        let method_2 = read_u32(object_394 + 0x34) as usize;
        let result_2 = call1(method_2, (this + 0x394) as u32);
        let field_a9c = read_u32(this + 0xA9C);
        let chosen_2: u32;
        if (field_a9c as i32) >= (2u32 as i32) {
            let object_60_2 = read_u32(this + 0x60) as usize;
            let method = read_u32(object_60_2 + 0xD4) as usize;
            let result_3 = call2(method, this as u32, platform::rel(0x80B7_63B0u32));
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    }
    chosen
}

/// Calls `0x80AD02C0`.
///
/// # Original (untabled)
/// - Address: `0x80AE2480` (`d_enemiesNP`), 28 bytes.
pub unsafe fn call_80ad02c0_80ae2480(this: usize) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    if (field_77c as i32) >= (2u32 as i32) {
        return 1;
    }
    let result = call1(platform::rel(0x80AD_02C0usize), this as u32);
    result
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE24A0` (`d_enemiesNP`), 72 bytes.
pub unsafe fn step_through_80ad0e40_80ae24a0(this: usize, arg4: u32) -> u32 {
    let field_77c = read_u32(this + 0x77C);
    if (field_77c as i32) >= (2u32 as i32) {
        write_u32(this + 0x8D4, arg4);
        let field_7f4a0140 = read_u32(((arg4 << 2).wrapping_add(platform::rel(0x80B5_FEC0u32))) as usize);
        write_u32(this + 0xAA0, 1);
        let global = read_f32(platform::rel(0x80B3_0D98usize));
        write_u32(this + 0xAA4, 1);
        let method_call = platform::guest_fn!(platform::rel(0x80AD_0E40usize), fn(u32, u32, u32, u32, u32, f32) -> u32);
        let result = method_call(this as u32, field_7f4a0140, 1, platform::rel(0x80B3_0000u32), 1, global);
        return result;
    }
    write_u32(this + 0xAA0, 0);
    let result_2 = call1(platform::rel(0x80AD_0420usize), this as u32);
    result_2
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE24F0` (`d_enemiesNP`), 124 bytes.
pub unsafe fn step_through_80ad0a90_80ae24f0(this: usize) -> u32 {
    let field_aa0 = read_u32(this + 0xAA0);
    let chosen: u32;
    if field_aa0 != 0 {
        let field_77c = read_u32(this + 0x77C);
        if (field_77c as i32) < (2u32 as i32) {
            let result = call1(platform::rel(0x80AD_0A90usize), this as u32);
            return result;
        }
        let field_348 = u32::from(read_u8(this + 0x348));
        let field_7f4cf250 = read_u16(((field_348 << 1).wrapping_add(platform::rel(0x80B3_0DB0u32))) as usize) as i16 as u32;
        let result_2 = call3(0x8015_F4F0, (this + 0x8A8) as u32, field_7f4cf250, 0x1000);
        if result_2 == 0 {
            return result_2;
        }
        write_u32(this + 0xAA0, 0);
        chosen = result_2;
    } else {
        let result_3 = call1(platform::rel(0x80AD_0A90usize), this as u32);
        chosen = result_3;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE26B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae26b0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE2900` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae2900() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE2B40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae2b40() {
}

/// Stores 3 fields, starting at `+0x348`.
///
/// # Original (untabled)
/// - Address: `0x80AE2CC0` (`d_enemiesNP`), 40 bytes.
pub unsafe fn copy_into_348_80ae2cc0(this: usize) -> f32 {
    let field_e8 = read_f32(this + 0xE8);
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_0D88usize));
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
    write_f32(this + 0xE8, -field_e8);
    write_f32(this + 0x168, global);
    -field_e8
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE2CF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae2cf0() {
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE2E80` (`d_enemiesNP`), 52 bytes.
pub unsafe fn step_through_8003a570_80ae2e80(arg3: u32) -> u32 {
    call1(0x8003_A570, arg3);
    let result_2 = call1(platform::rel(0x80AD_0740usize), arg3);
    result_2
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE2EC0` (`d_enemiesNP`), 184 bytes.
pub unsafe fn step_through_virtual_80ae2ec0(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394 + 0x28) as usize;
    let result = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result as usize) as usize;
    let method_4 = read_u32(vtable + 0x14) as usize;
    let result_2 = call2(method_4, result, platform::rel(0x80B7_6ED0u32));
    let chosen: u32;
    if (0u32.wrapping_sub(result_2) | result_2) >> 31 == 0 {
        let object_394_2 = read_u32(this + 0x394) as usize;
        let method_3 = read_u32(object_394_2 + 0x28) as usize;
        let result_3 = call1(method_3, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_3 as usize) as usize;
        let method = read_u32(vtable_2 + 0x14) as usize;
        let result_4 = call2(method, result_3, platform::rel(0x80B7_6F10u32));
        let chosen_2: u32;
        if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
            chosen_2 = 0;
        } else {
            chosen_2 = 1;
        }
        chosen = chosen_2;
    } else {
        chosen = 1;
    }
    chosen.leading_zeros() >> 5
}

/// Calls `0x8003AA60`.
///
/// # Original (untabled)
/// - Address: `0x80AE2F80` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_8003aa60_80ae2f80(arg3: u32) -> u32 {
    let result = call1(0x8003_AA60, arg3);
    result
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE2F90` (`d_enemiesNP`), 240 bytes.
pub unsafe fn step_through_80168d80_80ae2f90(this: usize, arg4: u32) {
    if (this as u32) != 0 {
        if ((this + 0xA5C) as u32) != 0 {
            call2(0x8016_8D80, (this + 0xA5C) as u32, 0);
        }
        call2(0x8016_9D20, (this + 0xA1C) as u32, 0xFFFF_FFFF);
        if (this as u32) != 0 {
            if ((this + 0x8D8) as u32) != 0 {
                if ((this + 0x8D8) as u32) != 0 {
                    write_u32(this + 0x8D8, 0x8032_9958);
                    call2(0x8016_D4B0, (this + 0x8D8) as u32, 0x8032_9958);
                    if ((this + 0x8D8) as u32) != 0 {
                        call2(0x802D_7B20, (this + 0x8D8) as u32, 0);
                    }
                }
            }
            call2(0x8016_6A70, (this + 0x878) as u32, 0xFFFF_FFFF);
            if ((this + 0x83C) as u32) != 0 {
                call2(0x8016_8D80, (this + 0x83C) as u32, 0);
            }
            call2(0x8016_9D20, (this + 0x7FC) as u32, 0xFFFF_FFFF);
            call2(0x8006_9060, (this + 0x7DC) as u32, 0xFFFF_FFFF);
            call2(0x8003_8080, this as u32, 0);
        }
        if (arg4 as i32) > 0 {
            call1(0x8016_2920, this as u32);
        }
    }
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3420` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ae3420(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AE34B0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ae34b0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3650` (`d_enemiesNP`), 252 bytes.
pub unsafe fn step_through_80ae3c60_80ae3650(this: usize) -> u32 {
    let field_4 = read_u32(this + 4);
    write_u32(this + 0x6B0, field_4 & 0xF);
    if field_4 & 0xF != 0 {
        write_u32(this + 0x6B0, 1);
    }
    let global = read_f32(platform::rel(0x80B3_0E70usize));
    write_u32(this + 0x6B4, (field_4 >> 4) & 0xFF);
    write_u16(this + 0x6C0, ((field_4.rotate_left(22) & 0x3FC).wrapping_add((field_4 >> 12) & 0xFF)) as u16);
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    call3(platform::rel(0x80AE_3C60usize), this as u32, (field_4 >> 12) & 0xFF, (field_4 >> 4) & 0xFF);
    let field_6b0 = read_u32(this + 0x6B0);
    if field_6b0 == 0 {
        let field_b0 = read_f32(this + 0xB0);
        let global_2 = read_f32(platform::rel(0x80B3_0E74usize));
        write_f32(this + 0xB0, fsubs(f64::from(field_b0), f64::from(global_2)));
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_0E28u32), field_b0);
    } else {
        let field_ac = read_f32(this + 0xAC);
        let global_3 = read_f32(platform::rel(0x80B3_0E74usize));
        write_f32(this + 0xAC, fadds(f64::from(field_ac), f64::from(global_3)));
        let method_call = platform::guest_fn!(0x8008_C3E0, fn(u32, u32, u32, f32) -> u32);
        method_call((this + 0x148) as u32, this as u32, platform::rel(0x80B3_0E4Cu32), field_ac);
    }
    let global_4 = u32::from(read_u8(0x8042_9D28));
    write_u8(this + 0x1E8, global_4 as u8);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0xD4) as usize;
    call2(method, this as u32, platform::rel(0x80B7_6FD0u32));
    1
}

/// Runs 10 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3750` (`d_enemiesNP`), 272 bytes.
pub unsafe fn step_through_80ae44c0_80ae3750(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    call1(platform::rel(0x80AE_44C0usize), this as u32);
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    let object_394_2 = read_u32(this + 0x394) as usize;
    let method_2 = read_u32(object_394_2 + 0x28) as usize;
    let result_3 = call1(method_2, (this + 0x394) as u32);
    let vtable = read_u32(result_3 as usize) as usize;
    let method_3 = read_u32(vtable + 0x14) as usize;
    let result_4 = call2(method_3, result_3, platform::rel(0x80B7_6FD0u32));
    if (0u32.wrapping_sub(result_4) | result_4) >> 31 == 0 {
        let object_394_3 = read_u32(this + 0x394) as usize;
        let method_5 = read_u32(object_394_3 + 0x28) as usize;
        let result_5 = call1(method_5, (this + 0x394) as u32);
        let vtable_2 = read_u32(result_5 as usize) as usize;
        let method_4 = read_u32(vtable_2 + 0x14) as usize;
        let result_6 = call2(method_4, result_5, platform::rel(0x80B7_7010u32));
        if (0u32.wrapping_sub(result_6) | result_6) >> 31 == 0 {
            let field_0 = read_u32(this);
            let global = read_u32(0x8042_9D60);
            call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
            call5(0x8019_9390, global, 0x2EE, field_0, stack as u32, 0);
        }
    }
    call1(platform::rel(0x80AE_38D0usize), this as u32);
    call2(0x8006_4F50, this as u32, 0);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE38C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae38c0() -> u32 {
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3A70` (`d_enemiesNP`), 108 bytes.
pub unsafe fn step_through_virtual_80ae3a70(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method_2, object_4 as u32);
    let chosen: u32;
    if result == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        let result_2 = call3(method, object_4 as u32, arg3, 0);
        chosen = result_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3AE0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80ae3ae0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method_2, object_4 as u32);
    if result == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3B60` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80ae3b60(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method_2, object_4 as u32);
    if result == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 0);
    }
    1
}

/// Runs 2 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE3BE0` (`d_enemiesNP`), 120 bytes.
pub unsafe fn step_through_virtual_80ae3be0(arg3: u32, _arg4: u32, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method_2, object_4 as u32);
    if result == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        call3(method, object_4 as u32, arg3, 0);
    }
    1
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4510` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4510() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4520` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4520() {
}

/// Stores to `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80AE45E0` (`d_enemiesNP`), 12 bytes.
pub unsafe fn set_500_80ae45e0(this: usize) {
    let field_6c0 = u32::from(read_u16(this + 0x6C0));
    write_u16(this + 0x500, field_6c0 as u16);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE45F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae45f0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4780` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4780() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE48C0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae48c0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE48D0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae48d0() {
}

/// Stores 7 fields, starting at `+0x6BA`.
///
/// # Original (untabled)
/// - Address: `0x80AE49B0` (`d_enemiesNP`), 132 bytes.
pub unsafe fn copy_into_6ba_80ae49b0(this: usize) -> f32 {
    // The original's frame of 0x10 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 2]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_f32(platform::rel(0x80B3_0E74usize));
    let field_688 = read_f32(this + 0x688);
    let field_6b0 = read_u32(this + 0x6B0);
    write_u16(this + 0x6BA, 0xC000);
    write_u16(this + 0x6BC, 0);
    write_f32(this + 0x6A0, fadds(f64::from(global), f64::from(field_688)));
    let chosen: f32;
    if field_6b0 == 0 {
        let field_ac = read_f32(this + 0xAC);
        let global_2 = read_f32(platform::rel(0x80B3_0E98usize));
        write_u16(this + 0x500, 0x78);
        write_f32(this + 0x69C, fsubs(f64::from(field_ac), f64::from(global_2)));
        chosen = field_ac;
    } else {
        let field_ac_2 = read_f32(this + 0xAC);
        let global_3 = read_f32(platform::rel(0x80B3_0E04usize));
        let global_4 = read_f32(platform::rel(0x80B3_0E08usize));
        write_u32(stack + 4, fctiwz(global_3));
        let local_c = read_u32(stack + 4);
        write_u16(this + 0x500, local_c as u16);
        write_f32(this + 0x69C, fsubs(f64::from(field_ac_2), f64::from(global_4)));
        chosen = field_ac_2;
    }
    chosen
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4A40` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4a40() {
}

/// Writes fixed values, starting at `+0x500`.
///
/// # Original (untabled)
/// - Address: `0x80AE4CF0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_500_80ae4cf0(this: usize) {
    write_u16(this + 0x500, 0x3C);
    write_u16(this + 0x6B8, 0x200);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4D10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4d10() {
}

/// Writes fixed values, starting at `+0x6A8`.
///
/// # Original (untabled)
/// - Address: `0x80AE4DF0` (`d_enemiesNP`), 20 bytes.
pub unsafe fn reset_6a8_80ae4df0(this: usize) {
    write_u32(this + 0x6A8, 0);
    write_u16(this + 0x500, 0x1E);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE4E10` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae4e10() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE5010` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae5010() {
}

/// Runs 16 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE51D0` (`d_enemiesNP`), 1576 bytes.
pub unsafe fn step_through_8015f7c0_80ae51d0() -> u32 {
    // The original's frame of 0x140 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 78]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(platform::rel(0x80B6_0700usize));
    let global_2 = read_u32(platform::rel(0x80B6_0704usize));
    let global_3 = read_u32(platform::rel(0x80B6_0708usize));
    let global_4 = read_u32(platform::rel(0x80B6_070Cusize));
    let global_5 = read_u32(platform::rel(0x80B6_0710usize));
    let global_6 = read_u32(platform::rel(0x80B6_0714usize));
    let global_7 = read_u32(platform::rel(0x80B6_0718usize));
    let global_8 = read_u32(platform::rel(0x80B6_071Cusize));
    let global_9 = read_u32(platform::rel(0x80B6_0720usize));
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
    method_call(platform::rel(0x80B7_6FD0u32), platform::rel(0x80B6_0820u32), platform::rel(0x80B6_0718u32), global_8, global_7, global_6, global_5, global_4);
    let local_11c = read_u32(stack + 0x114);
    let local_120 = read_u32(stack + 0x118);
    let local_124 = read_u32(stack + 0x11C);
    let local_110 = read_u32(stack + 0x108);
    let local_114 = read_u32(stack + 0x10C);
    let local_118 = read_u32(stack + 0x110);
    let local_104 = read_u32(stack + 0xFC);
    let local_108 = read_u32(stack + 0x100);
    let local_10c = read_u32(stack + 0x104);
    write_u32(platform::rel(0x80B7_6FD0usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_6FDCusize), local_11c);
    write_u32(platform::rel(0x80B7_6FE0usize), local_120);
    write_u32(platform::rel(0x80B7_6FE4usize), local_124);
    write_u32(platform::rel(0x80B7_6FE8usize), local_110);
    write_u32(platform::rel(0x80B7_6FECusize), local_114);
    write_u32(platform::rel(0x80B7_6FF0usize), local_118);
    write_u32(platform::rel(0x80B7_6FF4usize), local_104);
    write_u32(platform::rel(0x80B7_6FF8usize), local_108);
    write_u32(platform::rel(0x80B7_6FFCusize), local_10c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_6FD0u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_6FC0u32), local_108, local_104, local_118, local_114, local_110);
    let global_10 = read_u32(platform::rel(0x80B6_0724usize));
    let global_11 = read_u32(platform::rel(0x80B6_0728usize));
    let global_12 = read_u32(platform::rel(0x80B6_072Cusize));
    let global_13 = read_u32(platform::rel(0x80B6_0730usize));
    let global_14 = read_u32(platform::rel(0x80B6_0734usize));
    let global_15 = read_u32(platform::rel(0x80B6_0738usize));
    let global_16 = read_u32(platform::rel(0x80B6_073Cusize));
    let global_17 = read_u32(platform::rel(0x80B6_0740usize));
    let global_18 = read_u32(platform::rel(0x80B6_0744usize));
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
    method_call(platform::rel(0x80B7_7010u32), platform::rel(0x80B6_083Cu32), platform::rel(0x80B6_073Cu32), global_17, global_16, global_15, global_14, global_13);
    let local_f8 = read_u32(stack + 0xF0);
    let local_fc = read_u32(stack + 0xF4);
    let local_100 = read_u32(stack + 0xF8);
    let local_ec = read_u32(stack + 0xE4);
    let local_f0 = read_u32(stack + 0xE8);
    let local_f4 = read_u32(stack + 0xEC);
    let local_e0 = read_u32(stack + 0xD8);
    let local_e4 = read_u32(stack + 0xDC);
    let local_e8 = read_u32(stack + 0xE0);
    write_u32(platform::rel(0x80B7_7010usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_701Cusize), local_f8);
    write_u32(platform::rel(0x80B7_7020usize), local_fc);
    write_u32(platform::rel(0x80B7_7024usize), local_100);
    write_u32(platform::rel(0x80B7_7028usize), local_ec);
    write_u32(platform::rel(0x80B7_702Cusize), local_f0);
    write_u32(platform::rel(0x80B7_7030usize), local_f4);
    write_u32(platform::rel(0x80B7_7034usize), local_e0);
    write_u32(platform::rel(0x80B7_7038usize), local_e4);
    write_u32(platform::rel(0x80B7_703Cusize), local_e8);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7010u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7000u32), local_e4, local_e0, local_f4, local_f0, local_ec);
    let global_19 = read_u32(platform::rel(0x80B6_0748usize));
    let global_20 = read_u32(platform::rel(0x80B6_074Cusize));
    let global_21 = read_u32(platform::rel(0x80B6_0750usize));
    let global_22 = read_u32(platform::rel(0x80B6_0754usize));
    let global_23 = read_u32(platform::rel(0x80B6_0758usize));
    let global_24 = read_u32(platform::rel(0x80B6_075Cusize));
    let global_25 = read_u32(platform::rel(0x80B6_0760usize));
    let global_26 = read_u32(platform::rel(0x80B6_0764usize));
    let global_27 = read_u32(platform::rel(0x80B6_0768usize));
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
    method_call(platform::rel(0x80B7_7050u32), platform::rel(0x80B6_085Cu32), platform::rel(0x80B6_0760u32), global_26, global_25, global_24, global_23, global_22);
    let local_d4 = read_u32(stack + 0xCC);
    let local_d8 = read_u32(stack + 0xD0);
    let local_dc = read_u32(stack + 0xD4);
    let local_c8 = read_u32(stack + 0xC0);
    let local_cc = read_u32(stack + 0xC4);
    let local_d0 = read_u32(stack + 0xC8);
    let local_bc = read_u32(stack + 0xB4);
    let local_c0 = read_u32(stack + 0xB8);
    let local_c4 = read_u32(stack + 0xBC);
    write_u32(platform::rel(0x80B7_7050usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_705Cusize), local_d4);
    write_u32(platform::rel(0x80B7_7060usize), local_d8);
    write_u32(platform::rel(0x80B7_7064usize), local_dc);
    write_u32(platform::rel(0x80B7_7068usize), local_c8);
    write_u32(platform::rel(0x80B7_706Cusize), local_cc);
    write_u32(platform::rel(0x80B7_7070usize), local_d0);
    write_u32(platform::rel(0x80B7_7074usize), local_bc);
    write_u32(platform::rel(0x80B7_7078usize), local_c0);
    write_u32(platform::rel(0x80B7_707Cusize), local_c4);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7050u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7040u32), local_c0, local_bc, local_d0, local_cc, local_c8);
    let global_28 = read_u32(platform::rel(0x80B6_076Cusize));
    let global_29 = read_u32(platform::rel(0x80B6_0770usize));
    let global_30 = read_u32(platform::rel(0x80B6_0774usize));
    let global_31 = read_u32(platform::rel(0x80B6_0778usize));
    let global_32 = read_u32(platform::rel(0x80B6_077Cusize));
    let global_33 = read_u32(platform::rel(0x80B6_0780usize));
    let global_34 = read_u32(platform::rel(0x80B6_0784usize));
    let global_35 = read_u32(platform::rel(0x80B6_0788usize));
    let global_36 = read_u32(platform::rel(0x80B6_078Cusize));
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
    method_call(platform::rel(0x80B7_7090u32), platform::rel(0x80B6_087Cu32), platform::rel(0x80B6_0784u32), global_35, global_34, global_33, global_32, global_31);
    let local_b0 = read_u32(stack + 0xA8);
    let local_b4 = read_u32(stack + 0xAC);
    let local_b8 = read_u32(stack + 0xB0);
    let local_a4 = read_u32(stack + 0x9C);
    let local_a8 = read_u32(stack + 0xA0);
    let local_ac = read_u32(stack + 0xA4);
    let local_98 = read_u32(stack + 0x90);
    let local_9c = read_u32(stack + 0x94);
    let local_a0 = read_u32(stack + 0x98);
    write_u32(platform::rel(0x80B7_7090usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_709Cusize), local_b0);
    write_u32(platform::rel(0x80B7_70A0usize), local_b4);
    write_u32(platform::rel(0x80B7_70A4usize), local_b8);
    write_u32(platform::rel(0x80B7_70A8usize), local_a4);
    write_u32(platform::rel(0x80B7_70ACusize), local_a8);
    write_u32(platform::rel(0x80B7_70B0usize), local_ac);
    write_u32(platform::rel(0x80B7_70B4usize), local_98);
    write_u32(platform::rel(0x80B7_70B8usize), local_9c);
    write_u32(platform::rel(0x80B7_70BCusize), local_a0);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7090u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7080u32), local_9c, local_98, local_ac, local_a8, local_a4);
    let global_37 = read_u32(platform::rel(0x80B6_0790usize));
    let global_38 = read_u32(platform::rel(0x80B6_0794usize));
    let global_39 = read_u32(platform::rel(0x80B6_0798usize));
    let global_40 = read_u32(platform::rel(0x80B6_079Cusize));
    let global_41 = read_u32(platform::rel(0x80B6_07A0usize));
    let global_42 = read_u32(platform::rel(0x80B6_07A4usize));
    let global_43 = read_u32(platform::rel(0x80B6_07A8usize));
    let global_44 = read_u32(platform::rel(0x80B6_07ACusize));
    let global_45 = read_u32(platform::rel(0x80B6_07B0usize));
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
    method_call(platform::rel(0x80B7_70D0u32), platform::rel(0x80B6_08A4u32), platform::rel(0x80B6_07A8u32), global_44, global_43, global_42, global_41, global_40);
    let local_8c = read_u32(stack + 0x84);
    let local_90 = read_u32(stack + 0x88);
    let local_94 = read_u32(stack + 0x8C);
    let local_80 = read_u32(stack + 0x78);
    let local_84 = read_u32(stack + 0x7C);
    let local_88 = read_u32(stack + 0x80);
    let local_74 = read_u32(stack + 0x6C);
    let local_78 = read_u32(stack + 0x70);
    let local_7c = read_u32(stack + 0x74);
    write_u32(platform::rel(0x80B7_70D0usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_70DCusize), local_8c);
    write_u32(platform::rel(0x80B7_70E0usize), local_90);
    write_u32(platform::rel(0x80B7_70E4usize), local_94);
    write_u32(platform::rel(0x80B7_70E8usize), local_80);
    write_u32(platform::rel(0x80B7_70ECusize), local_84);
    write_u32(platform::rel(0x80B7_70F0usize), local_88);
    write_u32(platform::rel(0x80B7_70F4usize), local_74);
    write_u32(platform::rel(0x80B7_70F8usize), local_78);
    write_u32(platform::rel(0x80B7_70FCusize), local_7c);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_70D0u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_70C0u32), local_78, local_74, local_88, local_84, local_80);
    let global_46 = read_u32(platform::rel(0x80B6_07B4usize));
    let global_47 = read_u32(platform::rel(0x80B6_07B8usize));
    let global_48 = read_u32(platform::rel(0x80B6_07BCusize));
    let global_49 = read_u32(platform::rel(0x80B6_07C0usize));
    let global_50 = read_u32(platform::rel(0x80B6_07C4usize));
    let global_51 = read_u32(platform::rel(0x80B6_07C8usize));
    let global_52 = read_u32(platform::rel(0x80B6_07CCusize));
    let global_53 = read_u32(platform::rel(0x80B6_07D0usize));
    let global_54 = read_u32(platform::rel(0x80B6_07D4usize));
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
    method_call(platform::rel(0x80B7_7110u32), platform::rel(0x80B6_08C4u32), platform::rel(0x80B6_07CCu32), global_53, global_52, global_51, global_50, global_49);
    let local_68 = read_u32(stack + 0x60);
    let local_6c = read_u32(stack + 0x64);
    let local_70 = read_u32(stack + 0x68);
    let local_5c = read_u32(stack + 0x54);
    let local_60 = read_u32(stack + 0x58);
    let local_64 = read_u32(stack + 0x5C);
    let local_50 = read_u32(stack + 0x48);
    let local_54 = read_u32(stack + 0x4C);
    let local_58 = read_u32(stack + 0x50);
    write_u32(platform::rel(0x80B7_7110usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_711Cusize), local_68);
    write_u32(platform::rel(0x80B7_7120usize), local_6c);
    write_u32(platform::rel(0x80B7_7124usize), local_70);
    write_u32(platform::rel(0x80B7_7128usize), local_5c);
    write_u32(platform::rel(0x80B7_712Cusize), local_60);
    write_u32(platform::rel(0x80B7_7130usize), local_64);
    write_u32(platform::rel(0x80B7_7134usize), local_50);
    write_u32(platform::rel(0x80B7_7138usize), local_54);
    write_u32(platform::rel(0x80B7_713Cusize), local_58);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7110u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7100u32), local_54, local_50, local_64, local_60, local_5c);
    let global_55 = read_u32(platform::rel(0x80B6_07D8usize));
    let global_56 = read_u32(platform::rel(0x80B6_07DCusize));
    let global_57 = read_u32(platform::rel(0x80B6_07E0usize));
    let global_58 = read_u32(platform::rel(0x80B6_07E4usize));
    let global_59 = read_u32(platform::rel(0x80B6_07E8usize));
    let global_60 = read_u32(platform::rel(0x80B6_07ECusize));
    let global_61 = read_u32(platform::rel(0x80B6_07F0usize));
    let global_62 = read_u32(platform::rel(0x80B6_07F4usize));
    let global_63 = read_u32(platform::rel(0x80B6_07F8usize));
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
    method_call(platform::rel(0x80B7_7150u32), platform::rel(0x80B6_08E8u32), platform::rel(0x80B6_07F0u32), global_62, global_61, global_60, global_59, global_58);
    let local_44 = read_u32(stack + 0x3C);
    let local_48 = read_u32(stack + 0x40);
    let local_4c = read_u32(stack + 0x44);
    let local_38 = read_u32(stack + 0x30);
    let local_3c = read_u32(stack + 0x34);
    let local_40 = read_u32(stack + 0x38);
    let local_2c = read_u32(stack + 0x24);
    let local_30 = read_u32(stack + 0x28);
    let local_34 = read_u32(stack + 0x2C);
    write_u32(platform::rel(0x80B7_7150usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_715Cusize), local_44);
    write_u32(platform::rel(0x80B7_7160usize), local_48);
    write_u32(platform::rel(0x80B7_7164usize), local_4c);
    write_u32(platform::rel(0x80B7_7168usize), local_38);
    write_u32(platform::rel(0x80B7_716Cusize), local_3c);
    write_u32(platform::rel(0x80B7_7170usize), local_40);
    write_u32(platform::rel(0x80B7_7174usize), local_2c);
    write_u32(platform::rel(0x80B7_7178usize), local_30);
    write_u32(platform::rel(0x80B7_717Cusize), local_34);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    method_call(platform::rel(0x80B7_7150u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7140u32), local_30, local_2c, local_40, local_3c, local_38);
    let global_64 = read_u32(platform::rel(0x80B6_07FCusize));
    let global_65 = read_u32(platform::rel(0x80B6_0800usize));
    let global_66 = read_u32(platform::rel(0x80B6_0804usize));
    let global_67 = read_u32(platform::rel(0x80B6_0808usize));
    let global_68 = read_u32(platform::rel(0x80B6_080Cusize));
    let global_69 = read_u32(platform::rel(0x80B6_0810usize));
    let global_70 = read_u32(platform::rel(0x80B6_0814usize));
    let global_71 = read_u32(platform::rel(0x80B6_0818usize));
    let global_72 = read_u32(platform::rel(0x80B6_081Cusize));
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
    method_call(platform::rel(0x80B7_7190u32), platform::rel(0x80B6_0908u32), platform::rel(0x80B6_0814u32), global_71, global_70, global_69, global_68, global_67);
    let local_20 = read_u32(stack + 0x18);
    let local_24 = read_u32(stack + 0x1C);
    let local_28 = read_u32(stack + 0x20);
    let local_14 = read_u32(stack + 0xC);
    let local_18 = read_u32(stack + 0x10);
    let local_1c = read_u32(stack + 0x14);
    let local_c = read_u32(stack + 4);
    let local_10 = read_u32(stack + 8);
    write_u32(platform::rel(0x80B7_7190usize), platform::rel(0x80B6_092Cu32));
    write_u32(platform::rel(0x80B7_719Cusize), local_20);
    write_u32(platform::rel(0x80B7_71A0usize), local_24);
    write_u32(platform::rel(0x80B7_71A4usize), local_28);
    write_u32(platform::rel(0x80B7_71A8usize), local_14);
    write_u32(platform::rel(0x80B7_71ACusize), local_18);
    write_u32(platform::rel(0x80B7_71B0usize), local_1c);
    write_u32(platform::rel(0x80B7_71B4usize), global_64);
    write_u32(platform::rel(0x80B7_71B8usize), local_c);
    write_u32(platform::rel(0x80B7_71BCusize), local_10);
    let method_call = platform::guest_fn!(platform::rel(0x80A0_0160usize), fn(u32, u32, u32, u32, u32, u32, u32, u32) -> u32);
    let result_16 = method_call(platform::rel(0x80B7_7190u32), platform::rel(0x80AE_5800u32), platform::rel(0x80B7_7180u32), local_c, global_64, local_1c, local_18, local_14);
    result_16
}

/// Runs 4 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE5860` (`d_enemiesNP`), 136 bytes.
pub unsafe fn step_through_802e1c40_80ae5860(this: usize, arg4: u32) -> u32 {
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
/// - Address: `0x80AE58F0` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_0_80ae58f0(arg3: u32, arg4: u32) -> u32 {
    let (member, receiver) =
        ptmf_scall_target(arg4 as usize, Descriptor::new(arg3.wrapping_add(0xC) as usize));
    let result = call3(member, receiver as u32, arg4, arg3);
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AE5A40` (`d_enemiesNP`), 188 bytes.
pub unsafe fn create_80ae5a40() -> u32 {
    let result = call1(0x8016_28C0, 0xEC8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_09E0u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_09E0u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5CC), 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AE5B00` (`d_enemiesNP`), 188 bytes.
pub unsafe fn create_80ae5b00() -> u32 {
    let result = call1(0x8016_28C0, 0xEC8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_09E0u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_09E0u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5CC), 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
    }
    result
}

/// Allocates an object and constructs it.
///
/// # Original (untabled)
/// - Address: `0x80AE5BC0` (`d_enemiesNP`), 188 bytes.
pub unsafe fn create_80ae5bc0() -> u32 {
    let result = call1(0x8016_28C0, 0xEC8);
    if result != 0 {
        call1(0x8009_4E80, result);
        write_u32(result.wrapping_add(0x60) as usize, platform::rel(0x80B6_09E0u32));
        call2(0x8006_9020, result.wrapping_add(0x524), platform::rel(0x80B6_09E0u32));
        write_u32(result.wrapping_add(0x540) as usize, 0);
        call1(0x8016_9CD0, result.wrapping_add(0x544));
        call1(0x8016_8D10, result.wrapping_add(0x584));
        write_u32(result.wrapping_add(0x584) as usize, platform::rel(0x80B3_30E0u32));
        write_u32(result.wrapping_add(0x5BC) as usize, 0);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C4) as usize, 0);
        write_u32(result.wrapping_add(0x5C8) as usize, 0);
        call2(0x8016_A5E0, result.wrapping_add(0x5CC), 0x8032_95D8);
        write_u32(result.wrapping_add(0x5C0) as usize, 0x8032_9548);
        write_u32(result.wrapping_add(0x5E8) as usize, 0);
    }
    result
}

/// Runs 6 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE6300` (`d_enemiesNP`), 140 bytes.
pub unsafe fn step_through_80ae7720_80ae6300(this: usize) -> u32 {
    let object_394 = read_u32(this + 0x394) as usize;
    let method = read_u32(object_394 + 0x10) as usize;
    call1(method, (this + 0x394) as u32);
    call1(platform::rel(0x80AE_7720usize), this as u32);
    call1(platform::rel(0x80AE_7620usize), this as u32);
    call1(platform::rel(0x80AE_63D0usize), this as u32);
    let result_5 = call2(0x8006_4F50, this as u32, 0);
    if result_5 != 0 {
        let field_e68 = read_u32(this + 0xE68);
        if field_e68.wrapping_sub(4) <= 1 {
            call1(platform::rel(0x80AE_76B0usize), this as u32);
        }
    }
    write_u16(this + 0xEA0, 0);
    1
}

/// Calls the virtual method in slot `+0x14`.
///
/// # Original (untabled)
/// - Address: `0x80AE6390` (`d_enemiesNP`), 48 bytes.
pub unsafe fn call_slot_14_80ae6390(this: usize) -> u32 {
    let object_544 = read_u32(this + 0x544) as usize;
    let method = read_u32(object_544 + 0x14) as usize;
    call1(method, (this + 0x544) as u32);
    1
}

/// Returns 1.
///
/// # Original (untabled)
/// - Address: `0x80AE63C0` (`d_enemiesNP`), 8 bytes.
pub unsafe fn return_1_80ae63c0() -> u32 {
    1
}

/// Runs 3 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE6620` (`d_enemiesNP`), 196 bytes.
pub unsafe fn step_through_80064a30_80ae6620(this: usize, arg4: usize, arg5: usize) -> u32 {
    let object_4 = read_u32(arg5 + 4) as usize;
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method_2 = read_u32(object_60 + 0x3F0) as usize;
    let result = call1(method_2, object_4 as u32);
    let chosen: u32;
    if result == 0 {
        let object_60_2 = read_u32(object_4 + 0x60) as usize;
        let method = read_u32(object_60_2 + 0x3F4) as usize;
        let result_2 = call3(method, object_4 as u32, this as u32, 0);
        let chosen_2: u32;
        if result_2 != 0 {
            let object_4_2 = read_u32(arg5 + 4) as usize;
            let object_4_3 = read_u32(arg4 + 4) as usize;
            let field_ac = read_f32(object_4_2 + 0xAC);
            let field_d0 = read_f32(object_4_2 + 0xD0);
            let field_ac_2 = read_f32(object_4_3 + 0xAC);
            let field_d0_2 = read_f32(object_4_3 + 0xD0);
            let method_call = platform::guest_fn!(0x8006_4A30, fn(u32, u32, f32, f32, f32) -> u32);
            let result_3 = method_call(object_4_2 as u32, object_4_3 as u32, fadds(f64::from(field_ac), f64::from(field_d0)), fadds(f64::from(field_ac_2), f64::from(field_d0_2)), field_ac_2);
            let field_7f4cf0f0 = read_u16(((result_3.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0F10u32))) as usize) as i16 as u32;
            write_u16(this + 0xEA4, field_7f4cf0f0 as u16);
            chosen_2 = result_3;
        } else {
            chosen_2 = result_2;
        }
        chosen = chosen_2;
    } else {
        chosen = result;
    }
    chosen
}

/// Runs 5 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE6930` (`d_enemiesNP`), 176 bytes.
pub unsafe fn step_through_8006a4b0_80ae6930(this: usize) -> u32 {
    // The original's frame of 0x20 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 6]);
    let stack = locals.as_mut_ptr() as usize;
    let global = read_u32(0x8042_9D5C);
    call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
    call4(0x8019_7F00, global, 0x17B, stack as u32, 0);
    call1(0x8008_C380, (this + 0x148) as u32);
    let object_60 = read_u32(this + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let result_4 = call1(method, this as u32);
    let field_458 = u32::from(read_u8(this + 0x458));
    let field_0 = u32::from(read_u8(result_4 as usize));
    let global_2 = read_f32(0x8042_C1B8);
    let field_7f4cf0e8 = read_f32(((field_458 << 2).wrapping_add(platform::rel(0x80B3_0F18u32))) as usize);
    let global_3 = read_f32(0x8042_C1BC);
    let global_4 = read_f32(0x8042_C1C0);
    let field_348 = u32::from(read_u8(this + 0x348));
    let method_call = platform::guest_fn!(platform::rel(0x80AE_6880usize), fn(u32, u32, u32, u32, u32, u32, f32, f32, f32, f32) -> u32);
    let result_5 = method_call(this as u32, field_0, field_348, 0x8043_0000, 0x8043_0000, platform::rel(0x80B3_0F18u32), field_7f4cf0e8, global_3, global_4, global_2);
    result_5
}

/// Runs 7 calls in turn.
///
/// # Original (untabled)
/// - Address: `0x80AE6BA0` (`d_enemiesNP`), 464 bytes.
pub unsafe fn step_through_8008c380_80ae6ba0(this: usize, arg4: usize, arg5: usize) -> u32 {
    // The original's frame of 0x70 bytes; `stack` is its `r1 + 8`.
    let locals = platform::GuestLocal::at_frame_unwritten(8, [0u32; 26]);
    let stack = locals.as_mut_ptr() as usize;
    call1(0x8008_C380, (this + 0x148) as u32);
    let object_4 = read_u32(arg5 + 4) as usize;
    let global = read_f32(platform::rel(0x80B3_0FD8usize));
    let field_e8 = read_f32(object_4 + 0xE8);
    let object_60 = read_u32(object_4 + 0x60) as usize;
    let method = read_u32(object_60 + 0x6C) as usize;
    let method_call = platform::guest_fn!(method, fn(u32, f32) -> u32);
    let result_2 = method_call(object_4 as u32, field_e8);
    let field_0 = u32::from(read_u8(result_2 as usize));
    let field_94 = read_f32(arg4 + 0x94);
    let field_90 = read_f32(arg4 + 0x90);
    let global_2 = read_f32(platform::rel(0x80B3_1058usize));
    write_f32(stack + 8, field_90);
    write_f32(stack + 0xC, field_94);
    write_f32(stack + 0x10, field_90);
    write_f32(stack + 0x14, field_94);
    write_f32(stack + 0x18, global_2);
    let method_call = platform::guest_fn!(0x8009_54D0, fn(u32, u32, f32, f32) -> u32);
    method_call(this as u32, (stack + 0x10) as u32, field_94, field_90);
    let chosen: u32;
    if field_0 <= 3 {
        let field_134 = read_u32(object_4 + 0x134);
        call3(0x8006_5B80, object_4 as u32, field_134, 0);
        let field_134_2 = read_u32(object_4 + 0x134);
        write_u32(object_4 + 0x134, field_134_2.wrapping_add(1));
        if (field_134_2.wrapping_add(1) as i32) >= (8u32 as i32) {
            write_u32(object_4 + 0x134, 8);
        }
        let field_134_3 = read_u32(object_4 + 0x134);
        let result_5 = call2(0x8009_F710, (this + 0x510) as u32, field_134_3);
        chosen = result_5;
    } else {
        let global_3 = read_u32(0x8042_9D5C);
        call2(0x8006_A4B0, stack as u32, (this + 0xAC) as u32);
        call4(0x8019_7F00, global_3, 0x17B, stack as u32, 0);
        chosen = 0xFFFF_FFFF;
    }
    let global_4 = read_u32(platform::rel(0x80B3_1070usize));
    let global_5 = read_u32(platform::rel(0x80B3_1078usize));
    let global_6 = read_u32(platform::rel(0x80B3_1060usize));
    let global_7 = read_u32(platform::rel(0x80B3_1064usize));
    let global_8 = read_u32(platform::rel(0x80B3_1068usize));
    let global_9 = read_u32(platform::rel(0x80B3_106Cusize));
    let global_10 = read_u32(platform::rel(0x80B3_107Cusize));
    write_u32(stack + 0x3C, global_10);
    let field_7f4cf0e8 = read_f32((((((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF).rotate_left(2)) & 0x3FC).wrapping_add(platform::rel(0x80B3_0F18u32))) as usize);
    let global_11 = read_f32(0x8042_C1BC);
    let global_12 = read_f32(0x8042_C1C0);
    let global_13 = read_f32(0x8042_C1B8);
    write_u32(stack + 0x2C, global_9);
    write_u32(stack + 0x20, global_6);
    write_u32(stack + 0x24, global_7);
    write_u32(stack + 0x28, global_8);
    write_u8(this + 0x432, 1);
    write_f32(this + 0x414, field_7f4cf0e8);
    write_f32(this + 0x418, global_11);
    write_f32(this + 0x41C, global_12);
    write_f32(this + 0x420, global_13);
    write_u32(this + 0x424, global_4);
    write_u32(this + 0x428, chosen);
    write_u32(this + 0x42C, global_5);
    write_u8(this + 0x430, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(this + 0x431, field_0 as u8);
    write_u32(stack + 0x30, global_4);
    write_u32(stack + 0x38, global_5);
    write_f32(stack + 0x20, field_7f4cf0e8);
    write_f32(stack + 0x24, global_11);
    write_f32(stack + 0x28, global_12);
    write_f32(stack + 0x2C, global_13);
    write_u32(stack + 0x34, chosen);
    write_u8(stack + 0x3C, ((((u32::from(field_e8 >= global)).leading_zeros()) >> 5) & 0xFF) as u8);
    write_u8(stack + 0x3D, field_0 as u8);
    1
}

/// Calls `0x80097D30`.
///
/// # Original (untabled)
/// - Address: `0x80AE6EC0` (`d_enemiesNP`), 60 bytes.
pub unsafe fn call_80097d30_80ae6ec0(this: usize) -> u32 {
    call1(0x8009_7D30, this as u32);
    let global = read_f32(platform::rel(0x80B3_0FE0usize));
    write_f32(this + 0xE54, global);
    1
}

/// Stores 11 fields, starting at `+0x100`.
///
/// # Original (untabled)
/// - Address: `0x80AE70D0` (`d_enemiesNP`), 140 bytes.
pub unsafe fn copy_into_100_80ae70d0(this: usize) {
    let field_e84 = read_u32(this + 0xE84);
    if field_e84 != 2 {
        return;
    }
    let field_e9a = u32::from(read_u16(this + 0xE9A));
    write_u16(this + 0x100, 0);
    let global = read_f32(platform::rel(0x80B3_0FE8usize));
    write_f32(this + 0xDC, global);
    write_f32(this + 0xE0, global);
    write_f32(this + 0xE4, global);
    write_u16(this + 0x104, 0);
    if field_e9a == 0 {
        return;
    }
    let field_348 = u32::from(read_u8(this + 0x348));
    let chosen: u32;
    if field_348 != 0 {
        let field_102 = read_u16(this + 0x102) as i16 as u32;
        if (field_102 as i32) <= 0 {
            write_u8(this + 0x348, field_348 as u8);
            let field_7f4cf0f0 = read_u16(((field_348.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0F10u32))) as usize) as i16 as u32;
            write_u16(this + 0x102, field_7f4cf0f0 as u16);
            write_u16(this + 0xE9A, 0);
            return;
        }
        chosen = field_348 ^ 1;
    } else {
        let field_102_2 = read_u16(this + 0x102) as i16 as u32;
        let chosen_2: u32;
        if (field_102_2 as i32) < 0 {
            chosen_2 = field_348 ^ 1;
        } else {
            chosen_2 = field_348;
        }
        chosen = chosen_2;
    }
    write_u8(this + 0x348, chosen as u8);
    let field_7f4cf0f0_2 = read_u16(((chosen.rotate_left(1) & 0x1FE).wrapping_add(platform::rel(0x80B3_0F10u32))) as usize) as i16 as u32;
    write_u16(this + 0x102, field_7f4cf0f0_2 as u16);
    write_u16(this + 0xE9A, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE7EF0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae7ef0() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE7F00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae7f00() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8120` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8120() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8130` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8130() {
}

/// Writes fixed values, starting at `+0xEC0`.
///
/// # Original (untabled)
/// - Address: `0x80AE8410` (`d_enemiesNP`), 28 bytes.
pub unsafe fn reset_ec0_80ae8410(this: usize) {
    write_u32(this + 0xEC0, 8);
    write_u32(this + 0xE5C, 0);
    write_u32(this + 0xEC4, 0xB4);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8430` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8430() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8600` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8600() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8760` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8760() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8770` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8770() {
}

/// Writes fixed values, starting at `+0x102`.
///
/// # Original (untabled)
/// - Address: `0x80AE89F0` (`d_enemiesNP`), 16 bytes.
pub unsafe fn reset_102_80ae89f0(this: usize) {
    write_u16(this + 0x102, 0);
    write_u16(this + 0xE9A, 0);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8A00` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8a00() {
}

/// Stores 6 fields, starting at `+0xE9A`.
///
/// # Original (untabled)
/// - Address: `0x80AE8B30` (`d_enemiesNP`), 64 bytes.
pub unsafe fn copy_into_e9a_80ae8b30(this: usize) -> f32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_0FD8usize));
    let global_2 = read_f32(platform::rel(0x80B3_1120usize));
    let field_7f4cf0c0 = read_f32(((field_348 << 2).wrapping_add(platform::rel(0x80B3_0F40u32))) as usize);
    write_u16(this + 0xE9A, 1);
    write_f32(this + 0xE8, global);
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global);
    write_f32(this + 0xF4, field_7f4cf0c0);
    write_f32(this + 0x11C, global_2);
    field_7f4cf0c0
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8B70` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8b70() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8CE0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8ce0() {
}

/// Stores 2 fields, starting at `+0xE9A`.
///
/// # Original (untabled)
/// - Address: `0x80AE8E10` (`d_enemiesNP`), 24 bytes.
pub unsafe fn copy_into_e9a_80ae8e10(this: usize) {
    let field_348 = u32::from(read_u8(this + 0x348));
    write_u16(this + 0xE9A, 1);
    write_u8(this + 0x348, (field_348 ^ 1) as u8);
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8E30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8e30() {
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE8F30` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae8f30() {
}

/// Calls `0x801680E0`.
///
/// # Original (untabled)
/// - Address: `0x80AE9060` (`d_enemiesNP`), 80 bytes.
pub unsafe fn call_801680e0_80ae9060(this: usize) -> u32 {
    let field_348 = u32::from(read_u8(this + 0x348));
    if field_348 != 1 {
        write_u8(this + 0x348, 1);
        write_u16(this + 0xE9A, 1);
    }
    let field_348_2 = u32::from(read_u8(this + 0x348));
    let global = read_f32(platform::rel(0x80B3_1128usize));
    let global_2 = read_f32(platform::rel(0x80B3_0FD8usize));
    let field_7f4cf0b0 = read_f32(((field_348_2 << 2).wrapping_add(platform::rel(0x80B3_0F50u32))) as usize);
    write_f32(this + 0xE8, field_7f4cf0b0);
    let global_3 = read_f32(platform::rel(0x80B3_0FDCusize));
    write_f32(this + 0xEC, global);
    write_f32(this + 0xF0, global_2);
    let method_call = platform::guest_fn!(0x8016_80E0, fn(u32, u32, u32, f32, f32) -> u32);
    let result = method_call((this + 0x584) as u32, platform::rel(0x80B3_0F50u32), platform::rel(0x80B3_0EB0u32), global_3, global);
    result
}

/// Does nothing.
///
/// # Original (untabled)
/// - Address: `0x80AE90B0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn do_nothing_80ae90b0() {
}

/// Calls `0x800A16A0`.
///
/// # Original (untabled)
/// - Address: `0x80AE9160` (`d_enemiesNP`), 144 bytes.
pub unsafe fn call_800a16a0_80ae9160(this: usize, arg4: u32) -> u32 {
    let field_e84 = read_u32(this + 0xE84);
    let chosen: u32;
    if field_e84 == 2 {
        let global = read_f32(platform::rel(0x80B3_0FE8usize));
        write_f32(this + 0xDC, global);
        write_f32(this + 0xE0, global);
        write_f32(this + 0xE4, global);
        chosen = platform::rel(0x80B3_0000u32);
    } else {
        chosen = arg4;
    }
    call2(0x800A_16A0, this as u32, chosen);
    let global_2 = read_f32(platform::rel(0x80B3_0FD8usize));
    let global_3 = read_f32(0x8042_C1B8);
    let field_414 = read_f32(this + 0x414);
    let global_4 = read_f32(0x8042_C1BC);
    let global_5 = read_f32(0x8042_C1C0);
    write_f32(this + 0xE8, field_414);
    write_f32(this + 0xEC, global_4);
    write_f32(this + 0xF0, global_2);
    write_f32(this + 0xF4, global_2);
    write_f32(this + 0xF8, global_5);
    write_f32(this + 0xFC, global_2);
    write_f32(this + 0x114, global_3);
    0x8043_0000
}

/// Calls `0x800A1820`.
///
/// # Original (untabled)
/// - Address: `0x80AE91F0` (`d_enemiesNP`), 4 bytes.
pub unsafe fn forward_to_800a1820_80ae91f0(arg3: u32) -> u32 {
    let result = call1(0x800A_1820, arg3);
    result
}
